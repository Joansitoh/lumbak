//! What the Start menu finds: the installed apps, as Windows' own Start lists them, and the pages of
//! Windows' settings. From v1's `shell/apps.rs` and `shell/winsettings.rs`.
//!
//! The apps come from the shell's Apps folder: the shortcuts of both Start Menu folders and the
//! packaged apps, already put together. Reading it asks the shell for each one, so it is for a worker
//! thread, and only when something was installed or removed since ([`stamp`]).

use crate::icons::{self, Icon};
use crate::wins::{self, canonical_app};
use lumbak_core::offers::{self, Can};
use lumbak_core::search::{self, Item, LINK, PAGE, PANEL};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::{env, fs};
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, HLOCAL, HWND, LocalFree, PROPERTYKEY};
use windows::Win32::Security::Authentication::Identity::{GetUserNameExW, NameDisplay};
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows::Win32::Storage::EnhancedStorage::PKEY_Link_TargetParsingPath;
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoAllowSetForegroundWindow, CoCreateInstance, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CLASSES_ROOT, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, REG_DWORD, REG_VALUE_TYPE, RRF_RT_ANY, RRF_RT_REG_SZ, RegCloseKey, RegGetValueW, RegOpenKeyExW,
    RegQueryInfoKeyW,
};
use windows::Win32::System::SystemServices::SFGAO_FOLDER;
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    AO_NONE, ApplicationActivationManager, BHID_EnumItems, FOLDERID_AppsFolder, FOLDERID_CommonPrograms, FOLDERID_Programs,
    IApplicationActivationManager, IEnumShellItems, ILFree, IOpenControlPanel, OpenControlPanel, IShellItem, IShellItem2, KF_FLAG_DEFAULT, SEE_MASK_FLAG_NO_UI, SEE_MASK_INVOKEIDLIST,
    SEE_MASK_NOASYNC, SHCreateItemFromParsingName, SHELLEXECUTEINFOW, SHEmptyRecycleBinW, SHGetKnownFolderItem, SHGetKnownFolderPath, SHOpenFolderAndSelectItems, SHParseDisplayName,
    SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING, ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_DIGITIZER, SW_SHOWNORMAL};
use windows::core::{GUID, HSTRING, Interface, PCWSTR, PWSTR, Result, w};

pub(crate) const APPS: &str = r"shell:AppsFolder\";
const SETTINGS: &str = "windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel";
/// Under `%LOCALAPPDATA%`: what Settings keeps for Windows' search.
const SETTINGS_CACHE: &str = r"Packages\windows.immersivecontrolpanel_cw5n1h2txyewy\LocalState\DeviceSearchCache\SettingsCache.txt";
/// `System.AppUserModel.RunFlags` of an entry of the Apps folder: 1 where Windows' own Start offers to run it as
/// administrator. (Not in the `windows` crate.)
const RUN_FLAGS: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3), pid: 25 };
const PACKAGES: PCWSTR =
    w!(r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages");

/// The apps and the settings; with `shelved`, the apps with the folder each is in, for which the shell is asked as much
/// again. Blocks, tens of ms: for a worker thread.
pub fn read(shelved: bool) -> Vec<Item> {
    unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let mut items = apps(if shelved { folders() } else { HashMap::new() }).unwrap_or_default();
    items.extend(settings(false));
    items
}

/// The pages of Windows' settings; or, with `parts`, what is inside them and out of them (`search::settings`). None
/// where Windows keeps no such list, before Windows 11. Blocks, as [`read`].
pub fn settings(parts: bool) -> Vec<Item> {
    let json = settings_cache().and_then(|p| fs::read_to_string(p).ok()).unwrap_or_default();
    search::settings(json.trim_start_matches('\u{feff}'), parts, holds)
}

/// Whether what Windows says of a setting is so on this PC: `shcond://v1#<what>;<1: if not>;<name>;<value>…`. What can't be told
/// from here is taken as so: the setting shows.
fn holds(condition: &str) -> bool {
    let Some(condition) = condition.strip_prefix("shcond://v1#") else { return true };
    let mut parts = condition.split(';');
    let (what, not) = (parts.next().unwrap_or_default(), parts.next() == Some("1"));
    let given: Vec<&str> = parts.collect();
    let of = |name: &str| given.chunks_exact(2).find(|pair| pair[0].eq_ignore_ascii_case(name)).map_or("", |pair| pair[1]);
    let value = || registry_text(of("Regkey"), of("Regval"));
    let is = match what {
        "IsServer" => registry_text(r"HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\ProductOptions", "ProductType").is_some_and(|kind| !kind.eq_ignore_ascii_case("WinNT")),
        "IsMachineOnDomain" => registry_text(r"HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters", "Domain").is_some_and(|name| !name.is_empty()),
        "IsMobilePC" | "IsMobilityCenterEnabled" | "IsPresentationSettingsEnabled" => {
            let mut power = SYSTEM_POWER_STATUS::default();
            unsafe { GetSystemPowerStatus(&mut power) }.is_ok() && power.BatteryFlag < 128 // (no battery, or it isn't known)
        }
        // (A screen for fingers, and one for a pen, by their bits.)
        "IsTouchAvailable" => (unsafe { GetSystemMetrics(SM_DIGITIZER) }) & 0x03 != 0,
        "IsPenAvailable" => (unsafe { GetSystemMetrics(SM_DIGITIZER) }) & 0x0C != 0,
        // What hardly any PC has.
        "IsIrDASupported" | "IsProximityProviderAvailable" | "IsOfflineFilesEnabled" => false,
        "RegkeyExists" => registry_key(of("Regkey")).is_some_and(|(root, sub)| {
            let mut key = HKEY::default();
            let there = unsafe { RegOpenKeyExW(root, &HSTRING::from(sub), None, KEY_READ, &mut key) }.is_ok();
            if there {
                _ = unsafe { RegCloseKey(key) };
            }
            there
        }),
        "RegvalExists" => value().is_some(),
        "RegvalEquals" => value().is_some_and(|has| has.eq_ignore_ascii_case(of("RegvalExpected"))),
        // (The home editions are "Core" and its like.)
        "SkuEquals" => of("Sku") == "anyhome" && registry_text(r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion", "EditionID").is_some_and(|kind| kind.starts_with("Core")),
        _ => return true,
    };
    is != not
}

/// The root of a key written whole, and the rest of it.
fn registry_key(key: &str) -> Option<(HKEY, &str)> {
    let (root, sub) = key.split_once('\\')?;
    let roots = [("HKEY_LOCAL_MACHINE", HKEY_LOCAL_MACHINE), ("HKEY_CURRENT_USER", HKEY_CURRENT_USER), ("HKEY_CLASSES_ROOT", HKEY_CLASSES_ROOT)];
    Some((roots.iter().find(|r| r.0.eq_ignore_ascii_case(root))?.1, sub))
}

/// What a value says, a number in decimals; none if it isn't there, or is far too long to be compared with anything.
fn registry_text(key: &str, name: &str) -> Option<String> {
    let (root, sub) = registry_key(key)?;
    let (mut text, mut kind) = ([0u16; 512], REG_VALUE_TYPE::default());
    let mut size = size_of_val(&text) as u32;
    unsafe { RegGetValueW(root, &HSTRING::from(sub), &HSTRING::from(name), RRF_RT_ANY, Some(&mut kind), Some(text.as_mut_ptr().cast()), Some(&mut size)) }.ok().ok()?;
    if kind == REG_DWORD {
        return Some((u32::from(text[0]) | u32::from(text[1]) << 16).to_string());
    }
    Some(String::from_utf16_lossy(&text[..(size as usize / 2).min(text.len())]).trim_end_matches('\0').to_string())
}

fn settings_cache() -> Option<PathBuf> {
    Some(Path::new(&env::var_os("LOCALAPPDATA")?).join(SETTINGS_CACHE))
}

/// A string the shell gave, freed.
pub(crate) fn taken(p: Result<PWSTR>) -> Option<String> {
    let p = p.ok()?;
    let s = unsafe { p.to_string() }.ok();
    unsafe { CoTaskMemFree(Some(p.0 as _)) };
    s.filter(|s| !s.is_empty())
}

/// What is in a folder of the shell's.
fn inside(folder: &IShellItem) -> Result<impl Iterator<Item = IShellItem>> {
    let list: IEnumShellItems = unsafe { folder.BindToHandler(None, &BHID_EnumItems)? };
    Ok(std::iter::from_fn(move || {
        let mut one = [None];
        unsafe { list.Next(&mut one, None) }.ok()?;
        let [entry] = one;
        entry
    }))
}

/// The folder of the Start menu each shortcut is in, by its name in small letters, both as the user reads them: the
/// outermost, and none for one that is also in no folder.
// ponytail: known by the name, as the Apps folder doesn't say which shortcut an entry is of; of two with the same name in
// two folders, the first is told.
fn folders() -> HashMap<String, String> {
    // (No deeper than so: a link to a folder may lead to itself.)
    fn within(folder: &IShellItem, called: &str, deeper: u8, all: &mut HashMap<String, String>) {
        for entry in inside(folder).into_iter().flatten() {
            let Some(name) = taken(unsafe { entry.GetDisplayName(SIGDN_NORMALDISPLAY) }) else { continue };
            if unsafe { entry.GetAttributes(SFGAO_FOLDER) }.is_ok_and(|is| is == SFGAO_FOLDER) {
                if deeper > 0 {
                    within(&entry, if called.is_empty() { &name } else { called }, deeper - 1, all);
                }
            } else if called.is_empty() {
                all.insert(name.to_lowercase(), String::new());
            } else {
                all.entry(name.to_lowercase()).or_insert_with(|| called.to_string());
            }
        }
    }
    let mut all = HashMap::new();
    for id in [FOLDERID_Programs, FOLDERID_CommonPrograms] {
        if let Ok(top) = unsafe { SHGetKnownFolderItem(&id, KF_FLAG_DEFAULT, None) } {
            within(&top, "", 5, &mut all);
        }
    }
    all
}

pub(crate) fn apps(mut folders: HashMap<String, String>) -> Result<Vec<Item>> {
    let folder: IShellItem = unsafe { SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)? };
    let mut items = Vec::new();
    let windows = wins::windows_dir();
    for entry in inside(&folder)? {
        let (name, id) = unsafe { (taken(entry.GetDisplayName(SIGDN_NORMALDISPLAY)), taken(entry.GetDisplayName(SIGDN_PARENTRELATIVEPARSING))) };
        let (Some(name), Some(id)) = (name, id) else { continue };
        if !hidden(&name, &id) {
            let entry = entry.cast::<IShellItem2>().ok();
            let target = entry.as_ref().and_then(|e| taken(unsafe { e.GetString(&PKEY_Link_TargetParsingPath) })).unwrap_or_default();
            let elevates = entry.is_some_and(|e| unsafe { e.GetUInt32(&RUN_FLAGS) }.is_ok_and(|flags| flags == 1));
            let key = key(&id, &target);
            items.push(Item { can: Can::of(&key, &target, elevates, &windows), folder: folders.remove(&name.to_lowercase()).unwrap_or_default(), key, name, target, ..Default::default() });
        }
    }
    Ok(items)
}

/// An entry's key as the bar has it for that app's windows: one listed by its file (`{folder}\x.exe`)
/// is that file, any other its own id.
pub(crate) fn key(id: &str, target: &str) -> String {
    let by_file = id.starts_with('{') && target.to_ascii_lowercase().ends_with(".exe");
    if by_file { canonical_app(target) } else { format!("{APPS}{id}") }
}

/// Entries that aren't apps for whoever looks for one: links to the web, documents, uninstallers, and
/// two parts of Windows its own Start hides.
pub(crate) fn hidden(name: &str, id: &str) -> bool {
    let (name, id) = (name.to_lowercase(), id.to_lowercase());
    [".url", ".html", ".htm", ".chm", ".txt", ".pdf", ".md", ".rtf"].iter().any(|e| id.ends_with(e))
        || ["http://", "https://"].iter().any(|p| id.starts_with(p))
        || ["uninstall ", "desinstalar "].iter().any(|p| name.starts_with(p))
        || ["clicktodoapp", "webexperiencehost"].iter().any(|p| id.contains(p))
}

/// Changes when what [`read`] gives may have: something came, went or was renamed in a Start Menu
/// folder, a package was installed or removed, or Windows wrote its settings again. The times of some
/// folders, a file and a registry key; no shell.
// ponytail: a shortcut edited in place doesn't move it; the next install does.
pub fn stamp() -> u64 {
    fn folder(at: &Path, h: &mut DefaultHasher) {
        fs::metadata(at).and_then(|m| m.modified()).ok().hash(h);
        for e in fs::read_dir(at).into_iter().flatten().flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                folder(&e.path(), h);
            }
        }
    }
    let mut h = DefaultHasher::new();
    for at in start_folders() {
        folder(&at, &mut h);
    }
    settings_cache().and_then(|p| fs::metadata(p).and_then(|m| m.modified()).ok()).hash(&mut h);
    packages_changed().hash(&mut h);
    h.finish()
}

/// Where the shortcuts of Start are: the user's and everybody's.
fn start_folders() -> impl Iterator<Item = PathBuf> {
    [FOLDERID_Programs, FOLDERID_CommonPrograms].into_iter().filter_map(|id| taken(unsafe { SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None) }).map(PathBuf::from))
}

/// Every shortcut in them.
pub(crate) fn shortcuts() -> Vec<PathBuf> {
    let (mut folders, mut links) = (start_folders().collect::<Vec<_>>(), Vec::new());
    while let Some(folder) = folders.pop() {
        for e in fs::read_dir(folder).into_iter().flatten().flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                folders.push(e.path());
            } else if e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")) {
                links.push(e.path());
            }
        }
    }
    links
}

/// When a package was last installed or removed for this user; 0 if there is no telling.
fn packages_changed() -> u64 {
    let (mut key, mut when) = (HKEY::default(), FILETIME::default());
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, PACKAGES, None, KEY_READ, &mut key).is_err() {
            return 0;
        }
        _ = RegQueryInfoKeyW(key, None, None, None, None, None, None, None, None, None, None, Some(&mut when));
        _ = RegCloseKey(key);
    }
    u64::from(when.dwHighDateTime) << 32 | u64::from(when.dwLowDateTime)
}

/// The user's name as Windows shows it, else the account's. It may ask a company's server: for a
/// worker thread.
pub fn user() -> String {
    let mut name = [0u16; 256];
    let mut n = name.len() as u32;
    let known = unsafe { GetUserNameExW(NameDisplay, Some(PWSTR(name.as_mut_ptr())), &mut n) };
    let name = String::from_utf16_lossy(&name[..(n as usize).min(name.len())]);
    if known && !name.trim().is_empty() { name } else { env::var("USERNAME").unwrap_or_default() }
}

/// The picture of the user's account, `px` pixels on its side; none if they have chosen none. Blocks, as `icons::icon`.
pub fn face(px: u32) -> Option<Icon> {
    // Windows keeps it in these sizes, and says where: under the account's own number.
    const SIZES: [u32; 7] = [32, 40, 48, 64, 96, 192, 448];
    let size = SIZES.into_iter().find(|s| *s >= px).unwrap_or(448);
    let key = HSTRING::from(format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\AccountPicture\Users\{}", sid().ok()?));
    let (mut file, mut bytes) = ([0u16; 1024], 2048);
    unsafe {
        _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        RegGetValueW(HKEY_LOCAL_MACHINE, &key, &HSTRING::from(format!("Image{size}")), RRF_RT_REG_SZ, None, Some(file.as_mut_ptr().cast()), Some(&mut bytes)).ok().ok()?;
    }
    icons::picture(&String::from_utf16_lossy(&file[..(bytes as usize / 2).saturating_sub(1)]), px)
}

/// The number of the user's account, written out.
pub(crate) fn sid() -> Result<String> {
    // (A `TOKEN_USER` and the number after it, which is 68 bytes at the most.)
    let (mut token, mut about, mut long) = (HANDLE::default(), [0u64; 16], 0);
    unsafe {
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
        let read = GetTokenInformation(token, TokenUser, Some(about.as_mut_ptr().cast()), size_of_val(&about) as u32, &mut long);
        _ = CloseHandle(token);
        read?;
        let (user, mut text) = (&*about.as_ptr().cast::<TOKEN_USER>(), PWSTR::null());
        ConvertSidToStringSidW(user.User.Sid, &mut text)?;
        let sid = text.to_string();
        _ = LocalFree(Some(HLOCAL(text.0.cast())));
        Ok(sid?)
    }
}

/// Start what `key` is, off the calling thread.
pub fn start(key: &str) {
    if let Some(link) = key.strip_prefix(LINK) {
        return wins::launch(link);
    }
    if let Some(item) = key.strip_prefix(PANEL) {
        return panel(item);
    }
    let Some(page) = key.strip_prefix(PAGE) else { return wins::launch(key) };
    // What Windows' own search passes for a page, and for something in it.
    let page = HSTRING::from(format!("page={page}{}", if page.contains("&group=") { "" } else { "&ActivationType=Search" }));
    lumbak_core::aside::spawn(move || unsafe {
        _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let open = || {
            let manager: IApplicationActivationManager = CoCreateInstance(&ApplicationActivationManager, None, CLSCTX_ALL)?;
            _ = CoAllowSetForegroundWindow(&manager, None);
            manager.ActivateApplication(&HSTRING::from(SETTINGS), &page, AO_NONE)
        };
        if open().is_err() {
            wins::launch("ms-settings:");
        }
    });
}

/// Open one of the old Control Panel by its canonical name, and the page of it that comes after a `\`. Off the calling thread.
fn panel(item: &str) {
    let item = item.to_string();
    lumbak_core::aside::spawn(move || unsafe {
        _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let (name, page) = item.split_once('\\').unwrap_or((&item, ""));
        if let Ok(panels) = CoCreateInstance::<_, IOpenControlPanel>(&OpenControlPanel, None, CLSCTX_ALL) {
            _ = panels.Open(&HSTRING::from(name), &HSTRING::from(page), None);
        }
    });
}

/// Whether what is pinned by that key is a folder. (One on another PC isn't asked for: it may take long to say.)
pub fn is_folder(key: &str) -> bool {
    key.get(1..3) == Some(r":\") && !crate::recent::far(key) && Path::new(key).is_dir()
}

/// What the shell can do with an app that isn't among those read, by its key.
pub fn can(key: &str) -> Can {
    // (Windows pins the recycle bin by a shortcut, which is no app of the list.)
    let bin = || {
        let link: IShellItem2 = unsafe { SHCreateItemFromParsingName(&HSTRING::from(key), None) }.ok()?;
        taken(unsafe { link.GetString(&PKEY_Link_TargetParsingPath) }).filter(|to| offers::is_bin(to))
    };
    if key.to_ascii_lowercase().ends_with(".lnk") && bin().is_some() {
        return Can { empty: true, ..Can::default() };
    }
    Can::guess(key, &wins::windows_dir())
}

/// Start the app `key` is as administrator: what [`start`] would open, asked for with the shell's own verb. Windows
/// asks the user for their consent, in front of `owner`, and does the rest: nothing here is elevated, and if they say
/// no nothing happens. Only ever from the user's own click or key. Off the calling thread, which would wait for the
/// answer.
pub fn elevate(key: &str, owner: isize) {
    ask(key, w!("runas"), owner);
}

/// Empty the recycle bin of every drive, once the user has said yes to Windows' own question, over `owner`. Off the calling
/// thread, which would wait for the answer.
pub fn empty_bin(owner: isize) {
    lumbak_core::aside::spawn(move || {
        unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        // (With no flags it asks, and shows how it goes. An empty one is an error, and nothing happens.)
        _ = unsafe { SHEmptyRecycleBinW(Some(HWND(owner as _)), None, 0) };
    });
}

/// Open the folder an app's shortcut is in, with it chosen; without one, that of its exe. Off the calling thread.
pub fn show_place(key: &str) {
    if key.starts_with(APPS) {
        return ask(key, w!("OpenFileLocation"), 0);
    }
    if !opens(key) {
        return;
    }
    let key = key.to_string();
    lumbak_core::aside::spawn(move || {
        unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        with(&file_of(&key), |item| _ = unsafe { SHOpenFolderAndSelectItems(item, None, 0) });
    });
}

/// Windows' own window with what there is to say of an app: of its shortcut, as its taskbar has it; without one, of its
/// exe. (The Apps folder has no such window of its own.) Off the calling thread.
pub fn details_of(key: &str) {
    if !opens(key) {
        return;
    }
    let key = key.to_string();
    lumbak_core::aside::spawn(move || {
        unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        details(&file_of(&key));
    });
}

/// The shortcut that starts that app, in the Start menu's folders; without one, its exe. Reads the disk.
fn file_of(key: &str) -> String {
    let id = key.strip_prefix(APPS);
    let its = |lnk: &PathBuf| lnk.to_str().and_then(wins::link).is_some_and(|l| match id {
        Some(id) => l.id.is_some_and(|own| own.eq_ignore_ascii_case(id)),
        // (One with arguments is another thing that this exe does: a console's many.)
        None => !l.args && canonical_app(&l.target).eq_ignore_ascii_case(key),
    });
    if let Some(lnk) = shortcuts().into_iter().find(its) {
        return lnk.to_string_lossy().into_owned();
    }
    let target = || {
        let item: IShellItem2 = unsafe { SHCreateItemFromParsingName(&HSTRING::from(key), None) }.ok()?;
        taken(unsafe { item.GetString(&PKEY_Link_TargetParsingPath) })
    };
    id.and_then(|_| target()).unwrap_or_else(|| key.to_string())
}

/// Open the folder that file or folder is in, with it chosen. Off the calling thread.
pub fn show_file(path: &str) {
    let path = path.to_string();
    lumbak_core::aside::spawn(move || {
        unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        with(&path, |item| _ = unsafe { SHOpenFolderAndSelectItems(item, None, 0) });
    });
}

/// Windows' own question of which program opens that file.
pub fn open_with(path: &str) {
    ask(path, w!("openas"), 0);
}

/// Windows' own window with what there is to say of that file or folder.
pub fn details(path: &str) {
    ask(path, w!("properties"), 0);
}

/// It names an app, and not a running process, nor a page of the settings.
fn opens(key: &str) -> bool {
    !key.is_empty() && !["proc:", "hwnd:", PAGE].iter().any(|p| key.starts_with(p))
}

/// The shell does `verb` to the item `key` names, as from its own menu of that item. There is no command line in it:
/// the item is found by its name in the shell, as a whole, or nothing is done. Its errors, and the user's no, are quiet.
fn ask(key: &str, verb: PCWSTR, owner: isize) {
    if !opens(key) {
        return;
    }
    let key = key.to_string();
    let verb = verb.0 as usize; // (a pointer to a constant, for the other thread)
    lumbak_core::aside::spawn(move || {
        unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        with(&key, |item| {
            let mut asked = SHELLEXECUTEINFOW {
                cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
                fMask: SEE_MASK_INVOKEIDLIST | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
                hwnd: HWND(owner as _),
                lpVerb: PCWSTR(verb as _),
                lpIDList: item as _,
                nShow: SW_SHOWNORMAL.0,
                ..Default::default()
            };
            _ = unsafe { ShellExecuteExW(&mut asked) };
        });
    });
}

/// With the shell's item of that name, if there is one.
fn with(name: &str, act: impl FnOnce(*const ITEMIDLIST)) {
    let mut item = std::ptr::null_mut();
    if unsafe { SHParseDisplayName(&HSTRING::from(name), None, &mut item, 0, None) }.is_ok() {
        act(item);
        unsafe { ILFree(Some(item)) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_isnt_an_app_is_left_out() {
        for (name, id) in [("Visit us", "https://example.com"), ("Manual", r"{x}\a\manual.PDF"), ("Uninstall Example", "x"), ("Desinstalar Ejemplo", "x")] {
            assert!(hidden(name, id), "{name}");
        }
        assert!(!hidden("Uninstaller Pro", r"{x}\pro.exe") && !hidden("Example", "Example.App_x!App"));
    }

    #[test]
    fn what_a_setting_is_for_is_looked_up_here() {
        assert!(holds("") && holds("shcond://v1#SomethingNew;0") && !holds("shcond://v1#IsIrDASupported;0") && holds("shcond://v1#IsIrDASupported;1"));
        let windows = r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion";
        assert!(holds(&format!("shcond://v1#RegkeyExists;0;Regkey;{windows}")) && !holds(&format!("shcond://v1#RegkeyExists;0;Regkey;{windows}\\Nobody")));
        assert!(holds(&format!("shcond://v1#RegvalExists;0;Regkey;{windows};Regval;EditionID")) && !holds(&format!("shcond://v1#RegvalEquals;0;Regkey;{windows};Regval;EditionID;RegvalExpected;None")));
    }

    #[test]
    fn only_what_names_an_app_is_ever_asked_of_the_shell() {
        assert!(opens(r"C:\Tools\a.exe") && opens(r"shell:AppsFolder\MSEdge"));
        assert!(!opens("proc:a.exe") && !opens("hwnd:7") && !opens("page:SettingsPageDisplay") && !opens(""));
    }

    #[test]
    fn an_app_with_no_shortcut_is_its_own_file() {
        assert_eq!(file_of(r"C:\Made up\a.exe"), r"C:\Made up\a.exe");
    }

    #[test]
    fn an_app_listed_by_its_file_has_its_windows_key() {
        assert_eq!(key(r"{1AC14E77}\cmd.exe", r"C:\Windows\system32\cmd.exe"), r"C:\Windows\system32\cmd.exe");
        assert_eq!(key("MSEdge", r"C:\Edge\msedge.exe"), r"shell:AppsFolder\MSEdge");
        assert_eq!(key(r"{1AC14E77}\a.msc", r"C:\Windows\a.msc"), r"shell:AppsFolder\{1AC14E77}\a.msc");
    }
}
