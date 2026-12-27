//! The user's own folders, and the last files they opened: what Windows knows of them, read when somebody asks and not kept.
//!
//! Their names and paths are the user's: nothing here writes one down, nor says it anywhere. And no server is waited for: what is
//! on another PC is told by its path alone, as one that is off takes many seconds to say so.
use crate::{programs::taken, wins};
use std::collections::HashSet;
use std::path::Path;
use std::time::SystemTime;
use windows::Win32::Storage::FileSystem::GetDriveTypeW;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::WindowsProgramming::DRIVE_REMOTE;
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music, FOLDERID_Pictures, FOLDERID_Recent, FOLDERID_Videos, KF_FLAG_DONT_VERIFY,
    SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, SHGetKnownFolderPath, ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{GUID, HSTRING, PCWSTR};

/// "This PC", as the shell names it.
pub const THIS_PC: &str = "::{20D04FE0-3AEA-1069-A2D8-08002B30309D}";

/// A file that was opened, and when.
pub struct File {
    pub path: String,
    pub when: SystemTime,
}

/// Desktop, Documents, Downloads, Pictures, Music and Videos, in that order and wherever they were moved to; none for one that
/// isn't there. Blocks: for a worker thread.
pub fn folders() -> [Option<String>; 6] {
    [FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Pictures, FOLDERID_Music, FOLDERID_Videos].map(|id| known(&id).filter(|at| far(at) || Path::new(at).is_dir()))
}

/// The last files opened, the newest first and `most` of them: none if Windows was told to keep none. Blocks, as [`folders`].
pub fn files(most: usize) -> Vec<File> {
    known(&FOLDERID_Recent).map(|at| files_of(Path::new(&at), most)).unwrap_or_default()
}

fn files_of(recent: &Path, most: usize) -> Vec<File> {
    let mut links: Vec<_> = std::fs::read_dir(recent).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")))
        .filter_map(|p| Some((p.metadata().ok()?.modified().ok()?, p))).collect();
    links.sort_by(|a, b| b.cmp(a));
    let mut seen = HashSet::new();
    // (Many are folders, or gone: a few times as many are looked at, not the hundreds Windows keeps.)
    links.into_iter().take(most * 6)
        .filter_map(|(when, link)| Some(File { path: wins::link(link.to_str()?)?.target, when }))
        .filter(|file| is_file(&file.path) && seen.insert(file.path.to_lowercase())).take(most).collect()
}

/// Whether that is a file somebody opened: not a folder, nor a program.
// ponytail: of what is far only its name is known: one that is gone shows, and a folder with a dot in its name. The shortcut keeps
// what it was (`WIN32_FIND_DATAW`), if that is ever seen.
fn is_file(path: &str) -> bool {
    let kind = Path::new(path).extension().unwrap_or_default();
    let program = ["exe", "lnk", "url", "msi", "bat", "cmd"].iter().any(|x| kind.eq_ignore_ascii_case(x));
    !program && if far(path) { !kind.is_empty() } else { Path::new(path).is_file() }
}

/// It is on another PC.
pub fn far(path: &str) -> bool {
    path.starts_with(r"\\") || path.get(..3).is_some_and(|drive| unsafe { GetDriveTypeW(&HSTRING::from(drive)) } == DRIVE_REMOTE)
}

/// Where that folder of Windows' is, there or not.
fn known(id: &GUID) -> Option<String> {
    taken(unsafe { SHGetKnownFolderPath(id, KF_FLAG_DONT_VERIFY, None) })
}

/// Open that file or folder as a double click on it does, off this thread. The path is data: it goes as it is, whole, and never on
/// a command line.
pub fn open(path: &str) {
    let at = Path::new(path);
    if path != THIS_PC && !at.is_absolute() {
        return;
    }
    let (file, folder) = (HSTRING::from(path), HSTRING::from(at.parent().unwrap_or(Path::new(""))));
    std::thread::spawn(move || unsafe {
        _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        // (With no verb, the one it has by default. What can't be opened, Windows says.)
        let mut asked = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOASYNC,
            lpFile: PCWSTR(file.as_ptr()),
            lpDirectory: PCWSTR(folder.as_ptr()),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        _ = ShellExecuteExW(&mut asked);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile};
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
    use windows::core::Interface;

    /// On a folder made here, never the user's.
    #[test]
    fn the_newest_files_come_first_and_only_those_that_are_there() {
        let top = std::env::temp_dir().join(format!("lumbak-recent-{}", std::process::id()));
        let recent = top.join("Recent");
        std::fs::create_dir_all(top.join("A folder")).unwrap();
        std::fs::create_dir_all(&recent).unwrap();
        unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let link = |name: &str, to: &str, ago: u64| unsafe {
            let at = recent.join(name);
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            link.SetPath(&HSTRING::from(to)).unwrap();
            link.cast::<IPersistFile>().unwrap().Save(&HSTRING::from(at.as_os_str()), true).unwrap();
            std::fs::File::options().write(true).open(&at).unwrap().set_modified(SystemTime::now() - Duration::from_secs(ago)).unwrap();
        };
        let at = |name: &str| top.join(name).to_string_lossy().into_owned();
        for name in ["Notes.txt", "Budget.xlsx", "Setup.exe", "LICENSE"] {
            std::fs::write(at(name), "").unwrap();
        }
        for (n, name) in ["A folder", "Setup.exe", "Budget.xlsx", "Gone.txt", "Notes.txt", "BUDGET.XLSX", "LICENSE"].into_iter().enumerate() {
            link(&format!("{n}.lnk"), &at(name), 60 * n as u64);
        }
        std::fs::write(recent.join("desktop.ini"), "").unwrap();
        let names = |most| files_of(&recent, most).iter().map(|f| Path::new(&f.path).file_name().unwrap().to_string_lossy().to_lowercase()).collect::<Vec<_>>();
        let (all, one, none) = (names(20), names(1), files_of(&top.join("None"), 20).len());
        std::fs::remove_dir_all(&top).unwrap();
        assert_eq!(all, ["budget.xlsx", "notes.txt", "license"]);
        assert_eq!((one, none), (vec!["budget.xlsx".to_string()], 0));
    }

    #[test]
    fn what_is_on_another_pc_is_not_looked_for() {
        let begun = Instant::now();
        assert!(is_file(r"\\nobody.invalid\share\Notes.txt") && !is_file(r"\\nobody.invalid\share\Setup.exe") && !is_file(r"\\nobody.invalid\share"));
        assert!(begun.elapsed() < Duration::from_secs(1));
    }
}
