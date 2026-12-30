use super::*;

fn keys(list: &[&str]) -> Vec<String> {
    list.iter().map(|x| x.to_string()).collect()
}

/// Once, and only to who is new: not to somebody with settings, whatever the state says, nor again once it was closed.
#[test]
fn the_tour_comes_once_and_to_who_is_new() {
    let dir = store::default_dir().join("tour");
    _ = std::fs::remove_dir_all(&dir);
    let asked = || (State::load(&dir).wants_tour(crate::settings::Settings::are_there(&dir)), crate::settings::Settings::are_there(&dir));
    assert_eq!(asked(), (true, false));
    // (Pins alone are nothing chosen.)
    State { pins: keys(&["a"]), ..State::default() }.save(&dir).unwrap();
    assert_eq!(asked(), (true, false));
    State { welcomed: true, ..State::default() }.save(&dir).unwrap();
    assert_eq!(asked(), (false, false));
    State::default().save(&dir).unwrap();
    crate::settings::Settings::default().save(&dir).unwrap();
    assert_eq!(asked(), (false, true));
}

#[test]
fn what_another_bar_has_is_added_and_nothing_taken() {
    let pair = |app: &str, file: &str| (app.to_string(), file.to_string());
    let mut s = State { pins: keys(&["b", r"C:\d.exe"]), ..State::default() };
    assert_eq!(bring(&mut s, &[pair("a", "a"), pair("B", "b"), pair("Desk", r"c:\D.exe"), pair("c", "c"), pair("a", "a")]), 2);
    assert_eq!(s.pins, ["b", r"C:\d.exe", "a", "c"]);
    assert_eq!(bring(&mut s, &[pair("c", "c")]), 0);
}

#[test]
fn saved_and_loaded() {
    let dir = store::default_dir().join("state");
    _ = std::fs::remove_dir_all(&dir);
    assert_eq!(State::load(&dir), State::default());
    let mut s = State { pins: keys(&[r"shell:AppsFolder\Some.App_x!App", r"C:\Año\a.exe"]), tray_shown: keys(&["7820AE73-23E3-4229-82C1-E41CB67D5B9C"]), tray_hidden: keys(&[r"C:\t.exe:3"]), tray_gone: keys(&[r"C:\u.exe:1"]), tile_sizes: vec![(r"C:\Año\a.exe".into(), (2, 2))], windows: vec![("Acme.A".into(), r"C:\a.exe".into()), ("x".into(), "x".into())], windows_off: keys(&["x"]), icons: vec![(r"C:\Año\a.exe".into(), r"D:\a.png".into())], plain: keys(&["MSEdge"]), looks: vec![("MSEdge".into(), IconLook { glow: 30, ..IconLook::NONE })], tiles_unfolded: true, hooks_learnt: 2, calendar_folded: true, update_asked: 1_800_000_000, update_sought: 1_800_000_060, update_tried: "1.2.3".into(), update_told: "1.2.4".into(), welcomed: true, moved: true, talk_muted: keys(&[r"microphone|C:\Año\a.exe"]), mail_marks: vec![Some(Mark { valid: 1_797_868_506, last: 4_294_967_295 }), None, Some(Mark { valid: 1, last: 0 })], ..State::default() };
    let area = |left, top, right, bottom| Area { left, top, right, bottom };
    s.float = Float { on: true, at: Some(Place { area: area(-900, 40, -540, 620), monitor: area(-1920, 0, 0, 1080), dpi: 144, ..Place::default() }) };
    s.vault = Float { on: false, ..s.float.clone() };
    s.save(&dir).unwrap();
    assert_eq!(State::load(&dir), s);
    let clean = s.clone();
    s.pins.push(r"c:\Año\A.EXE".into());
    s.save(&dir).unwrap();
    assert_eq!(State::load(&dir), clean);
}

/// Whoever wrote it: a place that is none is no place.
#[test]
fn a_place_that_makes_no_sense_is_none() {
    for line in [&["1", "2", "3"][..], &["0"; 9], &["9", "9", "1", "1", "0", "0", "9", "9", "96"], &["0", "0", "9", "9", "0", "0", "x", "9", "96"], &["0", "0", "9", "999999", "0", "0", "9", "9", "96"]] {
        assert_eq!(Float::from_line(true, &keys(line)), Float { on: true, at: None }, "{line:?}");
    }
}

#[test]
fn a_file_from_before_an_app_had_a_look_reads_the_same() {
    let dir = store::default_dir().join("state-old");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(FILE), "plain_icons = [\"MSEdge\"]\n").unwrap();
    let s = State::load(&dir);
    assert_eq!(own_icons::look(IconLook { scale: 70, ..IconLook::NONE }, &s.plain, &s.looks, "MSEdge"), IconLook::NONE);
}

#[test]
fn folders_are_saved_and_loaded() {
    let dir = store::default_dir().join("state-folders");
    _ = std::fs::remove_dir_all(&dir);
    let of = |id, name: &str, apps: &[&str]| Folder { id, name: name.into(), sign: (id == 3).then_some(folders::SIGNS[0]), apps: keys(apps) };
    let mut s = State { pins: keys(&["a", "b", "c", "d", "e"]), folders: vec![of(1, "", &["a", "b"]), of(3, "The \"work\" \\ año", &["d", "e"])], ..State::default() };
    let key = s.folders[1].key();
    own_icons::choose(&mut s.icons, &key, Some(r"D:\a.png"));
    own_icons::give(&mut s.looks, &key, IconLook { glow: 30, ..IconLook::NONE });
    s.save(&dir).unwrap();
    assert_eq!(State::load(&dir), s);
    // (As they have always been: an older lumbak finds its folders.)
    let text = std::fs::read_to_string(dir.join(FILE)).unwrap();
    assert!(text.contains("folder_2 = [\"d\", \"e\"]\n"));
    assert_eq!(store::load(&dir, FILE).lists("folder_").count(), 2);
}

#[test]
fn folders_from_before_they_had_names_read_the_same() {
    let dir = store::default_dir().join("state-old-folders");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(FILE), "pins = [\"x\", \"a\", \"b\", \"c\", \"d\"]\nfolder_1 = [\"a\", \"b\"]\nfolder_2 = [\"c\", \"d\"]\n").unwrap();
    let s = State::load(&dir);
    let of = |id, apps: &[&str]| Folder { id, apps: keys(apps), ..Folder::default() };
    assert_eq!((&s.pins, &s.folders), (&keys(&["x", "a", "b", "c", "d"]), &vec![of(1, &["a", "b"]), of(2, &["c", "d"])]));
    s.save(&dir).unwrap();
    assert_eq!(State::load(&dir), s);
}

#[test]
fn a_folder_of_the_file_that_is_none_takes_nothing_from_the_next() {
    let dir = store::default_dir().join("state-odd-folders");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(FILE), "folder_1 = [\"a\"]\nfolder_2 = [\"c\", \"d\"]\nfolders = [\"1||One\", \"2||Two\"]\n").unwrap();
    assert_eq!(State::load(&dir).folders, [Folder { id: 2, name: "Two".into(), apps: keys(&["c", "d"]), ..Folder::default() }]);
}

#[test]
fn pins() {
    let mut s = State::default();
    for (app, at) in [("a", None), ("b", None), ("c", Some(0)), ("d", Some(99)), ("A", None)] {
        pin(&mut s, app, at);
    }
    assert_eq!(s.pins, ["c", "a", "b", "d"]);
    pin(&mut s, "C", Some(2));
    assert_eq!(s.pins, ["a", "b", "c", "d"]);
    move_pin(&mut s, 3, 0);
    move_pin(&mut s, 1, 99);
    move_pin(&mut s, 4, 0);
    assert_eq!(s.pins, ["d", "b", "c", "a"]);
    unpin(&mut s, "B");
    unpin(&mut s, "not there");
    assert_eq!(s.pins, ["d", "c", "a"]);
    assert!(is_pinned(&s, "D") && !is_pinned(&s, "b"));
}

/// The pins, and the bar as it is arranged from them, after `apps` land on `bar`; `x` and `y` are open and not pinned.
fn landed(pins: &[&str], apps: &[&str], bar: &[&str]) -> (String, String) {
    let mut s = State { pins: keys(pins), ..State::default() };
    let order = land(&mut s, &keys(apps), &keys(bar));
    assert_eq!(arrange(&s.pins, &keys(&["x", "y"]), &order), order);
    (s.pins.concat(), order.concat())
}

#[test]
fn what_is_let_go_on_the_bar_is_pinned_where_it_was() {
    let all = ["a", "b", "c", "x", "y"];
    let bar = |at: usize| [&all[..at], &[COMING], &all[at..]].concat();
    let on = |apps: &[&str], at| landed(&all[..3], apps, &bar(at));
    let is = |pins: &str, order: &str| (pins.to_string(), order.to_string());
    assert_eq!(on(&["n"], 0), is("nabc", "nabcxy"));
    assert_eq!(on(&["n"], 1), is("anbc", "anbcxy"));
    assert_eq!(on(&["n"], 4), is("abcn", "abcxny"));
    assert_eq!(on(&["n", "m"], 2), is("abnmc", "abnmcxy"));
    // One that was pinned moves, both ways, and isn't there twice; one that was only open is pinned.
    assert_eq!(on(&["C"], 0), is("Cab", "Cabxy"));
    assert_eq!(on(&["a"], 5), is("bca", "bcxya"));
    assert_eq!(on(&["a"], 1), is("abc", "abcxy"));
    assert_eq!(landed(&all[..3], &["n"], &all), is("abcn", "abcxyn"));
}

#[test]
fn an_open_app_let_go_among_the_pins_is_one() {
    let mut s = State { pins: keys(&["a", "b"]), ..State::default() };
    assert_eq!(land(&mut s, &keys(&["x"]), &keys(&["a", COMING, "b", "x"])), ["a", "x", "b"]);
    assert_eq!(s.pins, ["a", "x", "b"]);
}

#[test]
fn let_go_on_the_bar_it_is_out_of_its_folder() {
    let folder = |apps: &[&str]| Folder { id: 1, apps: keys(apps), ..Folder::default() };
    let mut s = State { pins: keys(&["a", "b", "c", "d"]), folders: vec![folder(&["a", "b", "c"])], ..State::default() };
    assert_eq!(land(&mut s, &keys(&["b"]), &keys(&["a", "b", "c", "d", COMING])), ["a", "c", "d", "b"]);
    assert_eq!((&s.pins, &s.folders), (&keys(&["a", "c", "d", "b"]), &vec![folder(&["a", "c"])]));
}

#[test]
fn start_has_the_bars_pins_until_they_are_changed_there() {
    let mut s = State { pins: keys(&["a", "b"]), ..State::default() };
    pin(&mut s, "c", None);
    assert_eq!(s.start_pins(), ["a", "b", "c"]);
    pin_to_start(&mut s, "B", false);
    pin_to_start(&mut s, "d", true);
    pin_to_start(&mut s, "D", true);
    unpin(&mut s, "a");
    assert_eq!((s.start_pins(), s.pins.clone()), (keys(&["a", "c", "d"]), keys(&["b", "c"])));
    assert!(is_on_start(&s, "A") && !is_on_start(&s, "b"));
}

/// A bar with two pins, and a Windows' Start with three: one is the bar's, known there by an id of its own.
fn with_windows() -> State {
    let of = |app: &str, file: &str| (app.to_string(), file.to_string());
    State { pins: keys(&[r"C:\a.exe", "b"]), windows: vec![of("x", "x"), of("Acme.A", r"c:\A.exe"), of("B", "B"), of("y", "y")], ..State::default() }
}

#[test]
fn windows_pins_follow_starts_own_each_app_once() {
    assert_eq!(with_windows().start_pins(), [r"C:\a.exe", "b", "x", "y"]);
}

fn order_start(s: &mut State, order: &[String]) {
    on_start(s, |own| own.pins = order.to_vec());
}

/// The bar's stay as they are, and those of Windows' that are last as they were still are Windows'.
#[test]
fn put_in_order_they_are_starts_own_but_for_those_that_would_be_there_anyway() {
    let mut s = with_windows();
    order_start(&mut s, &keys(&[r"C:\a.exe", "b", "x", "y"]));
    assert_eq!(s.start, None, "nothing was moved");
    order_start(&mut s, &keys(&["b", r"C:\a.exe", "x", "y"]));
    assert_eq!((s.start_pins(), &s.start, s.pins.len()), (keys(&["b", r"C:\a.exe", "x", "y"]), &Some(keys(&["b", r"C:\a.exe"])), 2));
    order_start(&mut s, &keys(&["y", "b"]));
    assert_eq!(s.start_pins(), ["y", "b", r"C:\a.exe", "x"], "one that wasn't said stays");
    assert_eq!(s.start, Some(keys(&["y", "b", r"C:\a.exe"])));
}

#[test]
fn one_of_windows_taken_off_leaves_start_following_the_bar() {
    let mut s = with_windows();
    pin_to_start(&mut s, "X", false);
    assert_eq!((s.start_pins(), &s.start, s.windows.len()), (keys(&[r"C:\a.exe", "b", "y"]), &None, 4));
}

#[test]
fn one_that_is_in_both_is_taken_off_both() {
    let mut s = with_windows();
    pin_to_start(&mut s, r"C:\a.exe", false);
    pin_to_start(&mut s, "b", false);
    assert_eq!(s.start_pins(), ["x", "y"]);
}

#[test]
fn one_taken_off_can_be_pinned_again_and_is_starts_own() {
    let mut s = with_windows();
    pin_to_start(&mut s, "x", false);
    pin_to_start(&mut s, "x", true);
    assert_eq!(s.start_pins(), [r"C:\a.exe", "b", "x", "y"]);
    assert_eq!(s.start, Some(keys(&[r"C:\a.exe", "b", "x"])));
}

#[test]
fn one_taken_off_here_and_in_windows_shows_if_it_is_pinned_there_again() {
    let mut s = with_windows();
    let had = s.windows.clone();
    pin_to_start(&mut s, "x", false);
    assert!(!s.windows_has(had.clone()));
    assert!(!is_on_start(&s, "x"));
    assert!(s.windows_has(Vec::new()) && s.windows_has(had));
    assert!(is_on_start(&s, "x"));
}

fn named(folders: &[Folder]) -> Vec<String> {
    folders.iter().map(|f| format!("{}:{}", f.name, f.apps.concat())).collect()
}

/// Its folders are the bar's until something is changed in either place from Start; and from then on each has its own.
#[test]
fn starts_folders_are_the_bars_until_they_are_changed_there() {
    let mut s = State { pins: keys(&["a", "b", "c", "d"]), folders: vec![Folder { id: 4, name: "Bar".into(), apps: keys(&["b", "c"]), ..Folder::default() }], ..State::default() };
    assert_eq!(s.start_buttons(), ["a", "folder:4\nb\nc", "d"]);
    on_start(&mut s, |own| folders::rename(own, "folder:4", "Start"));
    assert_eq!((named(&s.folders), named(&s.start_folders)), (keys(&["Bar:bc"]), keys(&["Start:bc"])));
    let bar = s.start_buttons();
    on_start(&mut s, |own| folders::put(own, "d", "a", &bar));
    assert_eq!((s.start_pins().concat(), s.pins.concat()), ("adbc".to_string(), "abcd".to_string()));
    folders::undo(&mut s, "folder:4");
    assert_eq!((named(&s.folders), named(&s.start_folders)), (vec![], keys(&["Start:bc", ":ad"])));
    // Taken off Start, it is out of its folder; and one alone is none.
    pin_to_start(&mut s, "B", false);
    assert_eq!((named(&s.start_folders), s.start_pins().concat()), (keys(&[":ad"]), "adc".to_string()));
}

/// One of Windows' own Start, in a folder, is lumbak's from then on: gone there, the folder is whole.
#[test]
fn one_of_windows_put_in_a_folder_is_starts_own() {
    let mut s = with_windows();
    let bar = s.start_buttons();
    on_start(&mut s, |own| folders::put(own, "x", "b", &bar));
    assert_eq!((&s.start, s.start_pins()), (&Some(keys(&[r"C:\a.exe", "b", "x"])), keys(&[r"C:\a.exe", "b", "x", "y"])));
    s.windows_has(Vec::new());
    assert_eq!(s.start_buttons(), [r"C:\a.exe", "folder:1\nb\nx"]);
    // Undone, nothing moves.
    on_start(&mut s, |own| folders::undo(own, "folder:1"));
    assert_eq!((s.start_folders().len(), s.start_buttons().len()), (0, 3));
}

#[test]
fn starts_folders_are_saved_apart_and_an_odd_one_takes_only_itself() {
    let dir = store::default_dir().join("state-start-folders");
    _ = std::fs::remove_dir_all(&dir);
    let of = |id, name: &str, apps: &[&str]| Folder { id, name: name.into(), apps: keys(apps), ..Folder::default() };
    let s = State { pins: keys(&["a", "b", "c"]), folders: vec![of(1, "Bar", &["a", "b"])], start: Some(keys(&["c", "b", "x"])), start_folders: vec![of(1, "Start", &["b", "x"])], ..State::default() };
    s.save(&dir).unwrap();
    assert_eq!(State::load(&dir), s);
    assert_eq!(store::load(&dir, FILE).lists("folder_").count(), 1, "an older lumbak finds the bar's alone");
    let odd = "pins = [\"a\", \"b\"]\nstart_pins = [\"c\", \"d\"]\nstart_folder_1 = [\"c\"]\nstart_folder_2 = [\"d\", \"e\"]\nstart_folders = [\"x\", \"|zz|Two\"]\n";
    std::fs::write(dir.join(FILE), odd).unwrap();
    let s = State::load(&dir);
    assert_eq!((named(&s.start_folders), s.start_pins().concat(), s.folders.len()), (keys(&["Two:de"]), "cde".to_string(), 0));
    // (With no pins of its own they mean nothing.)
    std::fs::write(dir.join(FILE), odd.replace("start_pins", "other")).unwrap();
    assert_eq!((State::load(&dir).start_folders.len(), State::load(&dir).start_buttons().concat()), (0, "ab".to_string()));
}

#[test]
fn a_start_with_nothing_pinned_is_told_from_one_that_follows_the_bar() {
    let dir = store::default_dir().join("state-start");
    let mut s = State { pins: keys(&["a"]), ..State::default() };
    pin_to_start(&mut s, "a", false);
    s.save(&dir).unwrap();
    assert_eq!((State::load(&dir).start, State::load(&dir).pins), (Some(Vec::new()), keys(&["a"])));
}

#[test]
fn order_of_the_buttons() {
    assert_eq!(arrange(&keys(&["p1", "p2", "P1"]), &keys(&["x", "P2", "y", "X"]), &[]), ["p1", "p2", "x", "y"]);
    assert_eq!(arrange(&[], &keys(&["b", "a"]), &[]), ["b", "a"]);
    assert!(arrange(&[], &[], &[]).is_empty());
}

#[test]
fn an_app_that_is_not_pinned_keeps_its_place_among_the_pins() {
    let before = keys(&["x", "p1", "y", "z", "p2"]);
    assert_eq!(arrange(&keys(&["p1", "p2"]), &keys(&["x", "Y", "z", "new"]), &before), ["x", "p1", "y", "z", "p2", "new"]);
}

#[test]
fn what_it_came_after_may_have_closed() {
    let before = keys(&["p1", "gone", "x", "p2"]);
    assert_eq!(arrange(&keys(&["p1", "p2"]), &keys(&["x"]), &before), ["p1", "x", "p2"]);
}

#[test]
fn one_pinned_or_unpinned_where_it_is_does_not_move() {
    let before = keys(&["p1", "x", "p2"]);
    assert_eq!(arrange(&keys(&["p1", "x", "p2"]), &keys(&["x"]), &before), before);
    assert_eq!(arrange(&keys(&["p2"]), &keys(&["p1", "x"]), &before), before);
}

#[test]
fn the_pins_follow_the_bar() {
    let mut s = State { pins: keys(&["a", "b", "c"]), ..State::default() };
    order_pins(&mut s, &keys(&["C", "x", "a", "b"]));
    assert_eq!(s.pins, ["c", "a", "b"]);
}
