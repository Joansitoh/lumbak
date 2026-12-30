use super::*;
use std::fs;
use std::path::PathBuf;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile};
use windows::Win32::UI::Shell::{BHID_DataObject, IShellItem, IShellLinkW, SHCreateItemFromParsingName, SHCreateShellItemArrayFromIDLists, SHGetIDListFromObject, ShellLink};
use windows::core::{HSTRING, Interface};

/// A folder of the test's own, with those empty files.
fn made(name: &str, files: &[&str]) -> (PathBuf, Vec<String>) {
    let dir = std::env::temp_dir().join(format!("lumbak2-drops-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    // (By its long name, which is the one the shell gives: Windows may have the folder of the temporary files by its short one.)
    let dir = PathBuf::from(fs::canonicalize(&dir).unwrap().to_str().unwrap().trim_start_matches(r"\\?\"));
    let all = files.iter().map(|f| dir.join(f)).inspect(|f| fs::write(f, "").unwrap()).map(|f| f.to_string_lossy().into_owned()).collect();
    (dir, all)
}

fn shortcut(at: &Path, to: &str, args: &str) -> String {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
        link.SetPath(&HSTRING::from(to)).unwrap();
        link.SetArguments(&HSTRING::from(args)).unwrap();
        link.cast::<IPersistFile>().unwrap().Save(&HSTRING::from(at), true).unwrap();
    }
    at.to_string_lossy().into_owned()
}

/// Those as Explorer drags them.
fn dragged(names: &[String]) -> IDataObject {
    unsafe {
        let ids: Vec<_> = names.iter().map(|n| SHGetIDListFromObject(&SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(n), None).unwrap()).unwrap().cast_const()).collect();
        SHCreateShellItemArrayFromIDLists(&ids).unwrap().BindToHandler(None, &BHID_DataObject).unwrap()
    }
}

thread_local! {
    static HEARD: RefCell<Vec<Drag>> = const { RefCell::new(Vec::new()) };
}

/// What is heard of a drag that comes at 5, 5 and is let go at 6, 5, and the pointer Windows is told to show.
fn play(data: &IDataObject, allowed: DROPEFFECT) -> (Vec<Drag>, DROPEFFECT) {
    let target: IDropTarget = Target { window: HWND::default(), on: |_, drag| HEARD.with_borrow_mut(|all| all.push(drag)), things: RefCell::default(), files: Cell::new(false), at: Cell::new(None) }.into();
    let (keys, from, to) = (MODIFIERKEYS_FLAGS(0), POINTL { x: 5, y: 5 }, POINTL { x: 6, y: 5 });
    let mut effect = allowed;
    unsafe {
        target.DragEnter(data, keys, from, &mut effect).unwrap();
        let shown = effect;
        target.DragOver(keys, from, &mut effect).unwrap();
        effect = allowed;
        if shown == DROPEFFECT_NONE { target.DragLeave().unwrap() } else { target.Drop(data, keys, to, &mut effect).unwrap() }
        (HEARD.take(), shown)
    }
}

const ALL: DROPEFFECT = DROPEFFECT(7);

#[test]
fn a_program_dragged_as_explorer_does_is_heard_and_let_go() {
    unsafe { OleInitialize(None) }.unwrap();
    let (dir, files) = made("program", &["tool.exe"]);
    let (heard, shown) = play(&dragged(&files), ALL);
    assert_eq!((&heard[..], shown), (&[Drag::Over { x: 5, y: 5, pins: true, files: true }, Drag::Drop { x: 6, y: 5, things: files.clone() }][..], DROPEFFECT_LINK));
    assert!(Path::new(&files[0]).is_file());
    _ = fs::remove_dir_all(dir);
}

#[test]
fn a_source_that_only_moves_is_told_no() {
    unsafe { OleInitialize(None) }.unwrap();
    let (dir, files) = made("moves", &["tool.exe"]);
    assert_eq!(play(&dragged(&files), DROPEFFECT(2)).1, DROPEFFECT_NONE);
    assert_eq!(play(&dragged(&files), DROPEFFECT(3)).1, DROPEFFECT_COPY);
    _ = fs::remove_dir_all(dir);
}

#[test]
fn a_program_is_refused_where_the_bar_says_so_and_only_in_that_drag() {
    unsafe { OleInitialize(None) }.unwrap();
    let (dir, files) = made("refused", &["tool.exe"]);
    let data = dragged(&files);
    let target: IDropTarget = Target { window: HWND::default(), on: |_, _| (), things: RefCell::default(), files: Cell::new(false), at: Cell::new(None) }.into();
    let (keys, at) = (MODIFIERKEYS_FLAGS(0), POINTL { x: 5, y: 5 });
    let over = || {
        let mut effect = ALL;
        unsafe { target.DragOver(keys, at, &mut effect) }.unwrap();
        effect
    };
    let enter = || unsafe { target.DragEnter(&data, keys, at, &mut { ALL }) }.unwrap();
    enter();
    refuse(true);
    assert_eq!(over(), DROPEFFECT_NONE);
    refuse(false);
    assert_eq!(over(), DROPEFFECT_LINK);
    refuse(true);
    enter();
    assert_eq!(over(), DROPEFFECT_LINK);
    _ = fs::remove_dir_all(dir);
}

/// Over the bin files move, however many, and it is all of them that are told; but the source hears that nothing did, for it would delete
/// them itself. Nothing is done to them here.
#[test]
fn files_let_go_on_the_bin_are_all_told_and_stay_where_they_are() {
    unsafe { OleInitialize(None) }.unwrap();
    let names: Vec<String> = (0..=MOST).map(|n| format!("{n}.txt")).collect();
    let (dir, files) = made("bin", &names.iter().map(|n| &n[..]).collect::<Vec<_>>());
    let data = dragged(&files);
    let target: IDropTarget = Target { window: HWND::default(), on: |_, drag| HEARD.with_borrow_mut(|all| all.push(drag)), things: RefCell::default(), files: Cell::new(false), at: Cell::new(None) }.into();
    let (keys, at) = (MODIFIERKEYS_FLAGS(0), POINTL { x: 5, y: 5 });
    let mut effect = ALL;
    unsafe { target.DragEnter(&data, keys, at, &mut effect) }.unwrap();
    assert_eq!(effect, DROPEFFECT_NONE);
    to_bin(true);
    effect = ALL;
    unsafe { target.DragOver(keys, at, &mut effect) }.unwrap();
    assert_eq!(effect, DROPEFFECT_MOVE);
    effect = ALL;
    unsafe { target.Drop(&data, keys, at, &mut effect) }.unwrap();
    assert_eq!(effect, DROPEFFECT_NONE);
    assert_eq!(HEARD.take().pop(), Some(Drag::Bin { x: 5, y: 5, files: files.clone() }));
    assert!(files.iter().all(|file| Path::new(file).is_file()));
    to_bin(false);
    _ = fs::remove_dir_all(dir);
}

#[test]
fn a_document_is_pinned_as_a_program_is_and_a_whole_folder_of_them_is_not() {
    unsafe { OleInitialize(None) }.unwrap();
    let (dir, files) = made("document", &["tool.exe", "notes.txt"]);
    for some in [&files[1..], &files[..]] {
        assert!(matches!(&play(&dragged(some), ALL).0[..], [Drag::Over { pins: true, .. }, Drag::Drop { things, .. }] if things == some));
    }
    let many: Vec<String> = (0..=MOST).map(|n| format!("{}{n}.txt", files[1])).collect();
    many.iter().for_each(|file| fs::write(file, "").unwrap());
    assert_eq!(play(&dragged(&many), ALL), (vec![Drag::Over { x: 5, y: 5, pins: false, files: true }, Drag::Leave], DROPEFFECT_NONE));
    _ = fs::remove_dir_all(dir);
}

#[test]
fn by_its_name_only_what_has_a_path_or_an_app_is_pinned() {
    for yes in [r"C:\Tools\a.exe", r"C:\Tools\A.EXE", r"D:\b c.lnk", r"\\server\tools\a.exe", r"C:\Tools", r"C:\a.txt", r"C:\a.exe.png", r"shell:AppsFolder\MSEdge", r"shell:AppsFolder\Some.App_x!App"] {
        assert!(pinnable(yes), "{yes}");
    }
    for no in ["", "a.exe", r"Tools\a.txt", "C:\\a.exe\nC:\\b.exe", "folder:1\nC:\\a.exe", "proc:a.exe", "https://example.com/a.exe", r"shell:AppsFolder\", r"shell:AppsFolder\{x}\readme.txt", "::{645FF040-5081-101B-9F08-00AA002F954E}"] {
        assert!(!pinnable(no), "{no}");
    }
}

#[test]
fn an_app_of_the_apps_folder_has_the_name_the_bar_gives_it() {
    assert_eq!(named(r"::{4234D49B-0245-4DF3-B780-3893943456E1}\MSEdge".into()), r"shell:AppsFolder\MSEdge");
    assert_eq!(named(r"shell:::{4234d49b-0245-4df3-b780-3893943456e1}\Some.App_x!App".into()), r"shell:AppsFolder\Some.App_x!App");
    assert_eq!(named("::{645FF040-5081-101B-9F08-00AA002F954E}".into()), "::{645FF040-5081-101B-9F08-00AA002F954E}");
}

#[test]
fn a_shortcut_is_the_program_it_goes_to_unless_it_does_more() {
    unsafe { OleInitialize(None) }.unwrap();
    let (dir, files) = made("shortcut", &["tool.exe", "notes.txt"]);
    let plain = shortcut(&dir.join("Tool.lnk"), &files[0], "");
    let more = shortcut(&dir.join("Tool at work.lnk"), &files[0], "--work");
    let elsewhere = shortcut(&dir.join("Notes.lnk"), &files[1], "");
    assert_eq!(keys(&[plain, files[0].clone(), more.clone(), elsewhere.clone()], &[]), [files[0].clone(), more, elsewhere]);
    // A document and a folder are themselves, called as Explorer has them.
    let folder = dir.to_string_lossy().into_owned();
    assert_eq!(keys(&[files[1].clone(), folder.clone()], &[]), [files[1].clone(), folder.clone()]);
    assert!(wins::name(&files[1], None).starts_with("notes") && wins::name(&folder, None) == dir.file_name().unwrap().to_string_lossy());
    _ = fs::remove_dir_all(dir);
}

#[test]
fn what_is_not_there_is_nothing() {
    let (dir, _) = made("gone", &[]);
    let inside = |name: &str| dir.join(name).to_string_lossy().into_owned();
    fs::create_dir_all(inside("folder.exe")).unwrap();
    assert!(keys(&[inside("gone.exe"), inside("gone.lnk"), inside("folder.exe"), r"shell:AppsFolder\Nobody.Has.This_x!App".into()], &[]).is_empty());
    _ = fs::remove_dir_all(dir);
}

#[test]
fn a_program_the_bar_has_by_another_name_keeps_that_one() {
    let known = [r"C:\Other\a.exe".to_string(), r"C:\Acme\Notes.exe".into()];
    assert_eq!(known_as(r"C:\Acme\app-1.2\notes.exe".into(), &known), known[1]);
    assert_eq!(known_as(r"C:\New\b.exe".into(), &known), r"C:\New\b.exe");
}
