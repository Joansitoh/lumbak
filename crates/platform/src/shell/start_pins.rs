//! What is pinned to Windows 11's own Start, and to Windows' taskbar. Only read: nothing of Windows' is ever written.
//!
//! Its Start keeps the pins in `start2.bin`, in a form nobody documents. They are not read from there: Windows is asked for
//! them, with the object its own `Export-StartLayout` command asks (`StartTileData.dll`, in this process: no program is
//! started). That one has Start itself say what it has pinned, and writes the list that Microsoft does document to a file of
//! ours. The date of `start2.bin` tells when to ask again.
//!
//! The taskbar's are in the registry, in an order that is nowhere else, and that nobody documents either: if they aren't as they have been
//! since Windows 7, the shortcuts it makes for them are read, by name.

use lumbak_core::line_up::LineUp;
use crate::programs::{self, APPS};
use crate::{drops, wins};
use lumbak_core::search::Item;
use lumbak_core::start_pins::{Pin, listed, on_taskbar};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::{env, fs, process};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RegGetValueW};
use windows::Win32::UI::Shell::{IShellItem, SHCreateItemFromParsingName, SHGetNameFromIDList, SIGDN_DESKTOPABSOLUTEPARSING, SIGDN_NORMALDISPLAY};
use windows::core::{GUID, HRESULT, HSTRING, IUnknown, IUnknown_Vtbl, PCWSTR, interface, w};

const START: &str = r"Packages\Microsoft.Windows.StartMenuExperienceHost_cw5n1h2txyewy\LocalState";
/// A site pinned from Edge brings its pictures with it.
const BIGGEST: u64 = 16 << 20;

/// `Microsoft.Windows.StartLayout.Commands.CLSID_StartLayoutCmdlet`, and what it does, as that library of Windows' own
/// PowerShell module declares them.
const STARTS_LAYOUT: GUID = GUID::from_u128(0x75ab852c_0441_46d4_a205_ef0a33f98255);

#[interface("0bac4102-61e9-48a5-93dd-d295aba65369")]
unsafe trait IStartLayoutCmdlet: IUnknown {
    fn export(&self, to: PCWSTR) -> HRESULT;
}

/// Changes when Windows' pins may have. None: this Windows keeps none there (Windows 10).
pub fn stamp() -> Option<u64> {
    let folder = Path::new(&env::var_os("LOCALAPPDATA")?).join(START);
    // (`start.bin` in the first Windows 11.)
    let known = ["start2.bin", "start.bin"].into_iter().find_map(|file| fs::metadata(folder.join(file)).ok())?;
    let mut h = DefaultHasher::new();
    (known.len(), known.modified().ok()).hash(&mut h);
    Some(h.finish())
}

/// The pins, in Windows' order: the key of each app, and the program it starts (or the key again), as
/// `lumbak_core::state::State::windows` has them. Those of apps that are gone are left out. None: Windows didn't say.
///
/// Blocks, tens of ms, and asks the shell for each app: for a worker thread.
pub fn read() -> Option<Vec<(String, String)>> {
    let pins = listed(&told()?)?;
    let apps = programs::apps(HashMap::new()).ok()?;
    Some(pins.iter().filter_map(|pin| known(pin, &apps)).collect())
}

/// What is pinned to Windows' taskbar, in its order, as [`read`] gives Start's. None: Windows didn't say.
///
/// Blocks as that one: for a worker thread.
pub fn of_taskbar() -> Option<Vec<(String, String)>> {
    unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let kept = favourites();
    let pins = match on_taskbar(&kept) {
        Some(lists) => lists.into_iter().filter_map(item).collect(),
        None => shortcuts()?,
    };
    let apps = programs::apps(HashMap::new()).ok()?;
    Some(pins.iter().filter_map(|pin| known(pin, &apps)).collect())
}

fn favourites() -> Vec<u8> {
    let (key, value) = (w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Taskband"), w!("Favorites"));
    let mut size = 0;
    _ = unsafe { RegGetValueW(HKEY_CURRENT_USER, key, value, RRF_RT_REG_BINARY, None, None, Some(&mut size)) };
    let mut data = vec![0u8; if u64::from(size) <= BIGGEST { size as usize } else { 0 }];
    let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, key, value, RRF_RT_REG_BINARY, None, Some(data.as_mut_ptr().cast()), Some(&mut size)) };
    data.truncate(if read.is_ok() { size as usize } else { 0 });
    data
}

/// The shell's name for that item: a shortcut's file, or an app of its Apps folder. (`list` is whole: see [`on_taskbar`].)
fn item(list: &[u8]) -> Option<Pin> {
    let name = programs::taken(unsafe { SHGetNameFromIDList(list.as_ptr().cast(), SIGDN_DESKTOPABSOLUTEPARSING) })?;
    let name = drops::named(name);
    Some(match name.strip_prefix(APPS) {
        Some(id) => Pin::App(id.into()),
        None => Pin::Link(name),
    })
}

fn shortcuts() -> Option<Vec<Pin>> {
    let folder = Path::new(&env::var_os("APPDATA")?).join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar");
    let mut all: Vec<String> = fs::read_dir(folder).ok()?.flatten().filter_map(|file| file.path().to_str().map(String::from)).collect();
    all.line_up_by_key(|file| file.to_lowercase());
    Some(all.into_iter().map(Pin::Link).collect())
}

/// What Windows writes. The file is ours, in the user's temporary folder, and goes at once.
fn told() -> Option<String> {
    unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    // (Not v1's name for the same.)
    let file = env::temp_dir().join(format!("lumbak-pins-{}.json", process::id()));
    let done = unsafe {
        CoCreateInstance::<_, IStartLayoutCmdlet>(&STARTS_LAYOUT, None, CLSCTX_INPROC_SERVER).and_then(|layout| layout.export(PCWSTR(HSTRING::from(&*file).as_ptr())).ok())
    };
    let small = fs::metadata(&file).is_ok_and(|about| about.len() <= BIGGEST);
    let text = if done.is_ok() && small { fs::read_to_string(&file).ok() } else { None };
    _ = fs::remove_file(&file);
    text
}

fn known(pin: &Pin, apps: &[Item]) -> Option<(String, String)> {
    match pin {
        Pin::App(id) => {
            let whole = format!("{APPS}{id}");
            // (One that isn't in the shell's list may be there by its file, or not at all: then it isn't installed.)
            let key = if apps.iter().any(|a| wins::same_key(&a.key, &whole)) { whole } else { programs::key(id, &wins::entry_target(&whole)?) };
            Some((key.clone(), key))
        }
        Pin::Link(path) => {
            let path = placed(path, |name| env::var(name).ok()).filter(|p| p.is_file())?;
            let path = path.to_str()?;
            let link = wins::link(path);
            // (A folder is itself, whatever app has its name.)
            if let Some(folder) = link.as_ref().map(|l| &l.target).filter(|target| programs::is_folder(target)) {
                return Some((folder.clone(), folder.clone()));
            }
            // With arguments it is another thing that its program does: a browser's profile.
            let file = link.filter(|l| !l.args && !l.target.is_empty()).map(|l| wins::canonical_app(&l.target));
            // The id it carries, if it has one of its own that the shell knows.
            let carried = Some(wins::canonical_app(path)).filter(|key| apps.iter().any(|a| wins::same_key(&a.key, key)));
            let key = carried.or_else(|| listed_as(&called(path)?, file.as_deref(), apps)).unwrap_or_else(|| path.to_string());
            let file = file.unwrap_or_else(|| key.clone());
            Some((key, file))
        }
    }
}

/// The key of the app that shortcut is of: the shell's list has it by the same name, and of several, the one that starts the
/// same program. It may not be there (two shortcuts to one program are one app): then it is its program's.
fn listed_as(name: &str, file: Option<&str>, apps: &[Item]) -> Option<String> {
    let starts = |a: &&Item| file.is_some_and(|f| !a.target.is_empty() && wins::same_key(&wins::canonical_app(&a.target), f));
    let named = |a: &&Item| a.name.to_lowercase() == name.to_lowercase();
    let found = apps.iter().find(|a| named(a) && starts(a)).or_else(|| apps.iter().find(starts)).or_else(|| apps.iter().find(named));
    found.map(|a| a.key.clone())
}

/// A file's name as the user reads it: Windows' own shortcuts have one in each language.
fn called(path: &str) -> Option<String> {
    programs::taken(unsafe { SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(path), None).ok()?.GetDisplayName(SIGDN_NORMALDISPLAY) })
}

/// The file of a shortcut on a disk of this PC, with the variable it begins with in its place. None for anything else: what
/// is on another computer is not even looked at.
fn placed(path: &str, variable: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let whole = match path.strip_prefix('%').and_then(|p| p.split_once('%')) {
        Some((name, rest)) => variable(name)? + rest,
        None => path.to_string(),
    };
    let on_a_disk = whole.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && whole.as_bytes().get(1..3) == Some(br":\");
    let ends = whole.to_ascii_lowercase();
    (on_a_disk && (ends.ends_with(".lnk") || ends.ends_with(".url"))).then(|| PathBuf::from(whole))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::IPersistFile;
    use windows::Win32::UI::Shell::{ILGetSize, IShellLinkW, SHGetIDListFromObject, ShellLink};
    use windows::core::Interface;

    fn app(name: &str, key: &str, target: &str) -> Item {
        Item { name: name.into(), key: key.into(), target: target.into(), ..Item::default() }
    }

    #[test]
    fn a_shortcut_is_the_app_of_its_name_and_program() {
        let apps = [app("Acme", "store", ""), app("Acme", "desk", r"C:\Acme\acme.exe"), app("Other", "other", r"C:\Other\o.exe")];
        let key = |name, file| listed_as(name, file, &apps);
        assert_eq!(key("ACME", Some(r"c:\acme\ACME.exe")).as_deref(), Some("desk"));
        assert_eq!(key("Other (2)", Some(r"C:\Other\o.exe")).as_deref(), Some("other"));
        assert_eq!(key("Acme", None).as_deref(), Some("store"));
        assert_eq!(key("Unknown", None), None);
    }

    /// A made-up shortcut, as the shell writes it in a list of items.
    #[test]
    fn an_item_of_the_taskbar_is_its_shortcut() {
        let file = env::temp_dir().join(format!("lumbak-pinned-{}.lnk", process::id()));
        fs::write(&file, "").unwrap();
        // (By its long name, which is the one the shell gives.)
        let name = fs::canonicalize(&file).unwrap().to_str().unwrap().trim_start_matches(r"\\?\").to_string();
        let list = unsafe {
            _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let ids = SHGetIDListFromObject(&SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(&*name), None).unwrap()).unwrap();
            std::slice::from_raw_parts(ids.cast::<u8>(), ILGetSize(Some(ids)) as usize).to_vec()
        };
        let kept = [&[0][..], &(list.len() as u32).to_le_bytes(), &list, &[0xFF]].concat();
        let found: Vec<Pin> = on_taskbar(&kept).unwrap().into_iter().filter_map(item).collect();
        fs::remove_file(&file).unwrap();
        assert_eq!(found, [Pin::Link(name)]);
    }

    #[test]
    fn only_a_shortcut_on_this_pc_is_looked_at() {
        let at = |path| placed(path, |name| (name == "APPDATA").then(|| r"C:\u\Roaming".into()));
        assert_eq!(at(r"%APPDATA%\Start\Acme.lnk"), Some(PathBuf::from(r"C:\u\Roaming\Start\Acme.lnk")));
        assert_eq!(at(r"C:\Games\Acme.URL"), Some(PathBuf::from(r"C:\Games\Acme.URL")));
        for other in [r"\\server\a.lnk", r"%NOBODY%\a.lnk", r"%APPDATA%\a.exe", "a.lnk", r"%\a.lnk", "", r"C:a.lnk", "https://a.lnk"] {
            assert_eq!(at(other), None, "{other}");
        }
    }

    #[test]
    fn an_app_that_is_gone_is_left_out() {
        assert_eq!(known(&Pin::Link(r"C:\no such folder of lumbak's\a.lnk".into()), &[]), None);
        assert_eq!(known(&Pin::App("Lumbak.NoSuchApp_0000000000000!App".into()), &[]), None);
    }

    /// As Explorer's "Pin to Start" leaves one: a shortcut to it. With an app of its name, and without.
    #[test]
    fn a_folder_is_that_folder() {
        let folder = env::temp_dir().join(format!("lumbak-pinned-folder-{}", process::id())).join("Acme");
        fs::create_dir_all(&folder).unwrap();
        // (By its long name, which is the one the shell gives.)
        let folder = PathBuf::from(fs::canonicalize(&folder).unwrap().to_str().unwrap().trim_start_matches(r"\\?\"));
        let (file, folder) = (folder.with_extension("lnk"), folder.to_str().unwrap().to_string());
        unsafe {
            _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            link.SetPath(&HSTRING::from(&*folder)).unwrap();
            link.cast::<IPersistFile>().unwrap().Save(&HSTRING::from(&*file), true).unwrap();
        }
        let pin = Pin::Link(file.to_str().unwrap().into());
        let found = [vec![], vec![app("Acme", "store", "")]].map(|apps| known(&pin, &apps));
        fs::remove_file(&file).unwrap();
        fs::remove_dir(&folder).unwrap();
        fs::remove_dir(file.parent().unwrap()).unwrap();
        for found in found {
            assert!(found.is_some_and(|(key, of)| wins::same_key(&key, &folder) && key == of));
        }
    }

    /// Looks at this PC and says how many, never which: `cargo test -p lumbak-platform this_pcs -- --ignored --nocapture`.
    #[test]
    #[ignore = "it reads this PC's own pins"]
    fn this_pcs_own_pins() {
        for turn in 1..=3 {
            let begun = std::time::Instant::now();
            let told = told().and_then(|text| listed(&text)).map(|pins| pins.len());
            let asked = begun.elapsed();
            let read = read().map(|pins| (pins.len(), pins.iter().filter(|p| p.0.ends_with(".lnk") || p.0.ends_with(".url")).count(), pins.iter().filter(|p| programs::is_folder(&p.0)).count()));
            eprintln!("{turn}: stamp {}, {told:?} pinned in {asked:.1?}; {read:?} of them known (by their file alone, and folders), {:.1?} in all", stamp().is_some(), begun.elapsed() - asked);
        }
    }
}