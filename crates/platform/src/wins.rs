//! The open windows a taskbar shows, the app each belongs to, acting on them, and hearing about
//! changes. From v1's `shell/apps.rs`.

use crate::admin;
use lumbak_core::admin::Do;
use lumbak_core::sounds::Process;
use lumbak_core::wins::{Area, Monitor, dropped};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, PoisonError};
use std::{path::Path, thread, time::Duration};
use windows::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED, HWND, LPARAM, POINT, PROPERTYKEY, RECT, SetLastError, WIN32_ERROR, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{DISPLAY_DEVICEW, EnumDisplayDevicesW, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO, MONITORINFOEXW, MonitorFromPoint, MonitorFromRect, MonitorFromWindow};
use windows::Win32::Storage::EnhancedStorage::{PKEY_AppUserModel_ID, PKEY_AppUserModel_RelaunchCommand, PKEY_FileDescription, PKEY_Link_Arguments, PKEY_Link_TargetParsingPath};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile, STGM_READ,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, QueryFullProcessImageNameW,
    TerminateProcess,
};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{IsWindowEnabled, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VK_ESCAPE, keybd_event};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::Shell::{IShellItem, IShellItem2, IShellLinkW, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE, EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_UNCLOAKED,
    EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, EnumWindows, FindWindowExW, GW_OWNER, GWL_EXSTYLE, GWL_STYLE,
    GetClassNameW, GetCursorPos, GetForegroundWindow, GetLastActivePopup, GetWindow, GetWindowLongPtrW, GetWindowPlacement, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId,
    IsIconic, IsWindowVisible, IsZoomed, KillTimer, OBJID_WINDOW, PostMessageW, SC_CLOSE, SC_MAXIMIZE, SC_MINIMIZE, SC_RESTORE, SW_MINIMIZE, SW_RESTORE, SW_SHOWNORMAL, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOZORDER,
    SetTimer, SetWindowPlacement, SetWindowPos, ShowWindowAsync, SwitchToThisWindow,
    WINDOWPLACEMENT, WINEVENT_OUTOFCONTEXT, WM_CLOSE, WM_SYSCOMMAND, WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
    WPF_ASYNCWINDOWPLACEMENT, WS_THICKFRAME,
};
use windows::core::{BOOL, HSTRING, Interface, PCWSTR, PWSTR, Result, w};

/// An open window.
#[derive(Clone, Debug, PartialEq)]
pub struct Win {
    pub hwnd: isize,
    pub title: String,
    /// What groups windows and matches a pin: `shell:AppsFolder\<AUMID>` or the exe path
    /// (`app_key`), else `proc:<name>` or `hwnd:<n>` (`fallback_key`). Compare with `same_key`.
    pub app: String,
    pub minimized: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    /// Front-most first, as Windows keeps them: the first of an app's is its last used. `buttons`
    /// gives the order that doesn't move.
    pub windows: Vec<Win>,
    /// The window in front, whether it is in the list or not (0: none).
    pub active: isize,
}

// ---- Which windows, and the list of them

/// Same rules the real taskbar uses to decide a window gets a button.
pub fn is_app_window(h: HWND) -> bool {
    shown(h) && !owned(h)
}

/// An owned window (dialogs, tool palettes) has no button of its own... unless it asks for one
/// with WS_EX_APPWINDOW: Delphi apps (MobaXterm) own their main form by a hidden TApplication
/// window and mark the form like that, and the real taskbar lists it.
fn owned(h: HWND) -> bool {
    unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_APPWINDOW.0 == 0 && GetWindow(h, GW_OWNER).is_ok_and(|o| !o.is_invalid()) }
}

/// A window of some app is on the screen, whether it has a button of its own or not (a dialog).
pub(crate) fn shown(h: HWND) -> bool {
    visible(h) && !cloaked(h) // suspended Store apps and windows on other virtual desktops
}

/// The same, whether Windows keeps it off the screen or not.
fn visible(h: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(h).as_bool() {
            return false;
        }
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        if ex & WS_EX_TOOLWINDOW.0 != 0 && ex & WS_EX_APPWINDOW.0 == 0 {
            return false;
        }
        // Never list the bar itself (our no-activate windows); Settings does get a button.
        ex & WS_EX_NOACTIVATE.0 == 0 || pid_of(h) != GetCurrentProcessId()
    }
}

/// Windows keeps it off the screen, though it counts as visible.
fn cloaked(h: HWND) -> bool {
    let mut by = 0u32;
    unsafe { DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut by as *mut _ as _, 4) }.is_ok() && by != 0
}

/// Whether a window with an empty title still represents an open app window for the taskbar.
/// Skips desktop/taskbar chrome, see-through overlays, and zero-sized helper windows.
fn show_without_title(h: HWND) -> bool {
    if matches!(class(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
        return false;
    }
    unsafe {
        if IsIconic(h).as_bool() {
            return true;
        }
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        if ex & WS_EX_APPWINDOW.0 != 0 {
            return true;
        }
        if ex & WS_EX_LAYERED.0 != 0 && ex & (WS_EX_TRANSPARENT.0 | WS_EX_NOACTIVATE.0) != 0 {
            return false;
        }
        let mut r = RECT::default();
        GetWindowRect(h, &mut r).is_ok() && r.right > r.left && r.bottom > r.top
    }
}

/// The windows the last snapshot listed: `watch` tells by it whether a window that is going away
/// was one of them (by then nothing can be asked of the window itself).
static LISTED: Mutex<Vec<isize>> = Mutex::new(Vec::new());

/// Those that asked for the user (Windows' taskbar flashes them) and haven't been in front since.
// ponytail: an app that takes its question back without being looked at keeps its mark, as Windows says that with the same
// notice as a new title.
static ASKING: Mutex<Vec<isize>> = Mutex::new(Vec::new());

/// The windows that ask for the user, as of the last snapshot.
pub fn asking() -> Vec<isize> {
    ASKING.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// The windows the last snapshot listed.
pub(crate) fn listed() -> Vec<isize> {
    LISTED.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Window `h` flashed. (It does so many times: only the first is news.)
pub(crate) fn asked(h: isize) {
    let mut all = ASKING.lock().unwrap_or_else(PoisonError::into_inner);
    if !all.contains(&h) && LISTED.lock().unwrap_or_else(PoisonError::into_inner).contains(&h) {
        all.push(h);
        drop(all);
        tell();
    }
}

/// The windows the taskbar would show, with the app key lookup supplied (None leaves the window
/// out). `list_windows` is the one to use.
pub fn list_windows_with(mut key: impl FnMut(HWND) -> Option<String>) -> Snapshot {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        let out = unsafe { &mut *(out.0 as *mut Vec<HWND>) };
        if is_app_window(h) {
            out.push(h);
        }
        true.into()
    }
    let mut hwnds: Vec<HWND> = Vec::new();
    unsafe { _ = EnumWindows(Some(each), LPARAM(&mut hwnds as *mut _ as isize)) };
    let windows: Vec<Win> = hwnds
        .into_iter()
        .filter_map(|h| {
            let title = text(h);
            if title.is_empty() && !show_without_title(h) {
                return None;
            }
            Some(Win { hwnd: h.0 as isize, app: key(h)?, title, minimized: unsafe { IsIconic(h).as_bool() } })
        })
        .collect();
    let (listed, active) = (windows.iter().map(|w| w.hwnd).collect::<Vec<_>>(), crate::keys::front().0 as isize);
    lumbak_core::wins::still_asking(&mut ASKING.lock().unwrap_or_else(PoisonError::into_inner), &listed, active);
    *LISTED.lock().unwrap_or_else(PoisonError::into_inner) = listed;
    Snapshot { windows, active }
}

/// The windows the taskbar would show. `keys` is the caller's to keep between calls (start with an
/// empty one): each window's app is looked up once, ~ms each, and the list is read on every title
/// change. Closed windows leave it.
pub fn list_windows(keys: &mut HashMap<isize, String>) -> Snapshot {
    let snap = list_windows_with(|h| {
        let known = keys.get(&(h.0 as isize));
        if let Some(k) = known.filter(|k| !k.starts_with("proc:") && !k.starts_with("hwnd:")) {
            return Some(k.clone());
        }
        // A fallback is kept too, but the app is asked for again: the refusal may have been a passing one.
        let k = app_key(h).or_else(|| known.cloned()).unwrap_or_else(|| fallback_key(h));
        keys.insert(h.0 as isize, k.clone());
        Some(k)
    });
    keys.retain(|k, _| snap.windows.iter().any(|w| w.hwnd == *k));
    snap
}

/// Each pin that goes by another name than its program's file, and that file: None if it isn't only that (it passes arguments).
type Programs = HashMap<String, Option<String>>;

/// A window that says no name of its own goes by its program's file, and its pin may go by its shortcut, as those of Windows' taskbar do:
/// it takes the pin's name, and they are one button. The shell is asked for each pin once, on another thread, and then `learned` is
/// called, for the list to be read again: it must only leave word.
pub fn join_pins(windows: &mut [Win], pins: &[String], learned: fn()) {
    static KNOWN: Mutex<Option<Programs>> = Mutex::new(None);
    static ASKING: AtomicBool = AtomicBool::new(false);
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    let known = known.get_or_insert_default();
    let named = |pin: &str| pin.starts_with(APPS) && !pin.contains('!') || pin.to_ascii_lowercase().ends_with(".lnk");
    let new: Vec<String> = pins.iter().filter(|pin| named(pin) && !known.contains_key(*pin)).cloned().collect();
    for w in windows.iter_mut() {
        if let Some(pin) = pin_of(&w.app, pins, known) {
            w.app = pin.clone();
        }
    }
    if !new.is_empty() && !ASKING.swap(true, Relaxed) {
        thread::spawn(move || {
            let ask = |pin: String| {
                let plain = !pin.starts_with(APPS) || entry_says(&pin, &PKEY_Link_Arguments).is_none();
                let program = if plain { program_of(&pin) } else { None };
                (pin, program)
            };
            let asked: Programs = new.into_iter().map(ask).collect();
            KNOWN.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_default().extend(asked);
            ASKING.store(false, Relaxed);
            learned();
        });
    }
}

/// The pin of that program file, if it is none by its own name.
fn pin_of<'a>(app: &str, pins: &'a [String], known: &Programs) -> Option<&'a String> {
    if !Path::new(app).is_absolute() || pins.iter().any(|pin| same_key(pin, app)) {
        return None;
    }
    let file = app.to_ascii_lowercase();
    pins.iter().find(|pin| known.get(*pin).and_then(Option::as_ref).is_some_and(|program| same_program(program, &file)))
}

fn text(h: HWND) -> String {
    let mut buf = [0u16; 512];
    let n = unsafe { GetWindowTextW(h, &mut buf) } as usize;
    // (In one line, whatever the program has put in it.)
    lumbak_core::mail::header::clean(&String::from_utf16_lossy(&buf[..n]), 512)
}

pub(crate) fn class(h: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

pub(crate) fn pid_of(h: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
    pid
}

// ---- The app a window belongs to

/// The program file of the process that owns the window. None when Windows won't say.
pub fn exe_path(h: HWND) -> Option<String> {
    process_exe(pid_of(h))
}

/// The key of the app whose first process (`sounds::root`) is that one, for an app that may have no window.
pub(crate) fn key_of(processes: &[Process], root: u32) -> String {
    let named = || processes.iter().find(|p| p.id == root).map_or_else(|| format!("proc:{root}"), |p| format!("proc:{}", p.name));
    process_exe(root).map_or_else(named, |exe| canonical_app(&exe))
}

pub(crate) fn process_exe(pid: u32) -> Option<String> {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let r = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        _ = CloseHandle(p);
        r.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

/// The app a window belongs to (`Win::app`). Takes ~ms and may ask the shell: `list_windows` keeps it.
///
/// Windows with their own AppUserModelID (Store apps, whose frame carries the app's, and programs
/// that set one) are their own app, as on Windows' taskbar: each Edge or Chrome profile has one.
/// That holds when the Apps folder lists the id or the window says how to start it again (Chromium
/// sets both with several profiles: `MSEdge.UserData.Profile1`, `msedge.exe
/// --profile-directory="Profile 1"`). Without either (Steam's windows, drawn by steamwebhelper.exe)
/// the id names nothing that can be drawn or started: such a window goes by its process instead, or
/// by the program that started it when it's that program's helper (its exe in that program's folder).
pub fn app_key(h: HWND) -> Option<String> {
    let exe = || exe_path(h).map(|p| canonical_app(&p));
    let Some((id, relaunch)) = window_id(h) else { return exe() };
    let known = format!("{APPS}{id}");
    if in_apps_folder(&known) || relaunch.is_some_and(|c| Path::new(command_exe(&c)).is_file()) {
        return Some(known);
    }
    helper_of(h).or_else(exe).or(Some(known))
}

/// A window's own AppUserModelID and, when it sets one, the command that starts it again.
fn window_id(h: HWND) -> Option<(String, Option<String>)> {
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(h).ok()?;
        let get = |k| store.GetValue(k).ok().map(|v| v.to_string()).filter(|s| !s.is_empty());
        Some((get(&PKEY_AppUserModel_ID)?, get(&PKEY_AppUserModel_RelaunchCommand)))
    }
}

/// Grouping key for a window whose `app_key` returned `None` (an anti-cheat game, a protected
/// process, a passing refusal of `OpenProcess`), so the window is never dropped from the taskbar.
pub fn fallback_key(h: HWND) -> String {
    process_entry(pid_of(h)).map_or_else(|| format!("hwnd:{}", h.0 as isize), |(_, name)| format!("proc:{name}"))
}

/// Window `h`'s process is a helper of the program that started it (that program's key): its exe
/// lies in the folder of its parent's exe, or below it.
fn helper_of(h: HWND) -> Option<String> {
    let exe = exe_path(h)?;
    let parent_exe = process_exe(process_entry(pid_of(h))?.0)?;
    let dir = parent_exe.rsplit_once('\\')?.0.to_ascii_lowercase();
    // Not Windows' own (explorer.exe, svchost.exe start half the programs there are).
    (!dir.starts_with(&windows_dir()) && exe.to_ascii_lowercase().starts_with(&format!("{dir}\\"))).then(|| canonical_app(&parent_exe))
}

/// Process `pid`'s parent and exe file name.
fn process_entry(pid: u32) -> Option<(u32, String)> {
    processes().into_iter().find(|p| p.id == pid && pid != 0 && !p.name.is_empty()).map(|p| (p.parent, p.name))
}

/// Every process that runs, from Toolhelp32: it works even when `OpenProcess` is denied (protected and anti-cheat
/// processes). Takes some ms.
pub(crate) fn processes() -> Vec<Process> {
    let mut all = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return all };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = Process32FirstW(snap, &mut e).is_ok();
        while ok {
            let len = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
            all.push(Process { id: e.th32ProcessID, parent: e.th32ParentProcessID, name: String::from_utf16_lossy(&e.szExeFile[..len]) });
            ok = Process32NextW(snap, &mut e).is_ok();
        }
        _ = CloseHandle(snap);
    }
    all
}

/// The process whose app is in that window. A Store app's frame is Windows' own, with the app's window inside (but not
/// while it is minimised: then it is the frame's).
pub(crate) fn process_in(hwnd: isize) -> u32 {
    let h = HWND(hwnd as _);
    pid_of(unsafe { FindWindowExW(Some(h), None, w!("Windows.UI.Core.CoreWindow"), None) }.unwrap_or(h))
}

/// An app key as it's made now, from an exe path, a shortcut or a key kept from before. Packaged
/// apps (MSIX: the new Teams, WhatsApp...) run from `...\WindowsApps\<package>\`: keyed by that path
/// they changed with every update (the version is in it), and their windows carry their AUMID only
/// sometimes (Teams sets it on some windows and not others), so one app split into two buttons.
/// Their key is their AUMID, from the package's manifest, as Explorer groups them:
/// `shell:AppsFolder\<family>!<app>`. File Explorer's windows carry no AUMID: keyed by explorer.exe
/// they never met its pin (the Apps folder's File Explorer), so it's that one's key too. A shortcut
/// that carries an AUMID (Edge's own, a browser profile's) is that app. Anything else comes back as
/// it is. The manifest is read once per path.
pub fn canonical_app(app: &str) -> String {
    let lower = app.to_ascii_lowercase();
    let root = windows_dir();
    if lower == format!(r"{root}\explorer.exe") || lower == format!(r"{root}\syswow64\explorer.exe") {
        return format!("{APPS}Microsoft.Windows.Explorer");
    }
    if lower.ends_with(".lnk") {
        return link(app).and_then(|l| l.id).map_or_else(|| app.to_string(), |id| format!("{APPS}{id}"));
    }
    if lower.starts_with("shell:") || !lower.contains(PACKAGES) {
        return app.to_string();
    }
    static CACHE: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);
    let id = CACHE.lock().unwrap().get_or_insert_default().entry(lower).or_insert_with(|| packaged_aumid(app)).clone();
    id.map_or_else(|| app.to_string(), |id| format!("{APPS}{id}"))
}

/// `<family>!<app>` of an exe inside a package folder (Name_Version_Arch_ResourceId_PublisherId).
fn packaged_aumid(exe: &str) -> Option<String> {
    let i = exe.to_ascii_lowercase().find(PACKAGES)? + PACKAGES.len();
    let (pkg, rel) = exe[i..].split_once('\\')?;
    let parts: Vec<&str> = pkg.split('_').collect();
    if parts.len() < 5 {
        return None;
    }
    let (name, publisher) = (parts[0], parts[parts.len() - 1]);
    let xml = std::fs::read_to_string(Path::new(&exe[..i]).join(pkg).join("AppxManifest.xml")).ok()?;
    Some(format!("{name}_{publisher}!{}", manifest_app(&xml, name, rel)?))
}

/// The program app `key` starts, for `same_program`: to tell a window and a pin that name one app
/// two ways (a pin by its Apps-folder entry, its window by its program file). Its exe, lowercase; a
/// shortcut's target when it passes no arguments (a profile's does: it stays apart); a Store app's
/// package (`pkg:<name>_<publisher>`), from its AUMID or its exe's folder. None: no program to tell
/// (a profile, a document, an entry without a file). May block (it asks the shell): keep the answer.
pub fn program_of(key: &str) -> Option<String> {
    let low = key.to_ascii_lowercase();
    if let Some(id) = low.strip_prefix(r"shell:appsfolder\") {
        if let Some((family, _)) = id.split_once('!').filter(|(f, _)| f.contains('_')) {
            return Some(format!("pkg:{family}"));
        }
        return program_of_file(&entry_target(key)?);
    }
    program_of_file(key)
}

fn program_of_file(path: &str) -> Option<String> {
    let mut exe = path.to_ascii_lowercase();
    if exe.ends_with(".lnk") {
        exe = link(path).filter(|l| !l.args)?.target.to_ascii_lowercase();
    }
    if !exe.ends_with(".exe") {
        return None;
    }
    Some(package_of(&exe).unwrap_or(exe))
}

/// What a shortcut says: the file it points to ("" when it's not a file), whether it passes
/// arguments, and the AUMID it carries.
pub(crate) struct Link {
    pub target: String,
    pub args: bool,
    pub id: Option<String>,
}

pub(crate) fn link(lnk: &str) -> Option<Link> {
    com();
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(lnk), STGM_READ).ok()?;
        let (mut path, mut args) = ([0u16; 1024], [0u16; 1024]);
        _ = l.GetPath(&mut path, std::ptr::null_mut(), 0);
        let n = path.iter().position(|&c| c == 0).unwrap_or(0);
        let id = l.cast::<IPropertyStore>().and_then(|s| s.GetValue(&PKEY_AppUserModel_ID)).ok().map(|v| v.to_string());
        Some(Link {
            target: String::from_utf16_lossy(&path[..n]),
            args: l.GetArguments(&mut args).is_ok() && args[0] != 0,
            id: id.filter(|s| !s.is_empty()),
        })
    }
}

/// The first question to the Apps folder takes some 70 ms, once for the whole process (Windows loads its list of apps):
/// asked from a thread of its own as the program starts, the first list of windows finds half of that done.
pub fn warm() {
    std::thread::spawn(|| in_apps_folder(&format!("{APPS}Microsoft.Windows.Explorer")));
}

/// The Apps folder has an entry for `key` (`shell:AppsFolder\<AUMID>`).
pub(crate) fn in_apps_folder(key: &str) -> bool {
    com();
    unsafe { SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(key), None).is_ok() }
}

/// The file an Apps-folder entry starts (none for Store apps).
pub(crate) fn entry_target(key: &str) -> Option<String> {
    entry_says(key, &PKEY_Link_TargetParsingPath)
}

fn entry_says(key: &str, what: &PROPERTYKEY) -> Option<String> {
    com();
    unsafe {
        let item: IShellItem2 = SHCreateItemFromParsingName(&HSTRING::from(key), None).ok()?;
        let p = item.GetString(what).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s.filter(|s| !s.is_empty())
    }
}

/// What people call `app`: what the Apps folder says; else what the program's file says of itself (of
/// `window`'s program, for a key that names no file: a browser's profile); else the key's last part.
/// The first time for each app it asks the shell (a few ms); then it is kept.
// ponytail: on the calling thread. A program on a disk that sleeps would hold it: ask on a worker if
// that ever shows.
pub fn name(app: &str, window: Option<isize>) -> String {
    static KNOWN: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
    if let Some(name) = KNOWN.lock().unwrap().as_ref().and_then(|k| k.get(app)) {
        return name.clone();
    }
    com();
    let said = |p: PWSTR| {
        let s = unsafe { p.to_string() }.unwrap_or_default().trim().to_string();
        unsafe { CoTaskMemFree(Some(p.0 as _)) };
        Some(s).filter(|s| !s.is_empty())
    };
    let item = |key: &str| unsafe { SHCreateItemFromParsingName::<_, _, IShellItem2>(&HSTRING::from(key), None).ok() };
    let shown = || said(unsafe { item(app)?.GetDisplayName(SIGDN_NORMALDISPLAY) }.ok()?);
    let of_file = |exe: &str| said(unsafe { item(exe)?.GetString(&PKEY_FileDescription) }.ok()?);
    // (A shortcut, a document or a folder is called as the user sees it, whatever its program says of itself.)
    let listed = app.starts_with("shell:") || app.starts_with("::{") || Path::new(app).is_absolute() && !app.to_ascii_lowercase().ends_with(".exe");
    let name = if listed { shown() } else { of_file(app) }.or_else(|| of_file(&exe_path(HWND(window? as _))?));
    // (With no window to ask there may be a better answer later.)
    let sure = name.is_some() || window.is_some();
    let name = name.unwrap_or_else(|| last_part(app).to_string());
    if sure {
        KNOWN.lock().unwrap().get_or_insert_default().insert(app.to_string(), name.clone());
    }
    name
}

/// COM on the calling thread, for the shell. Nothing happens where it's already up.
fn com() {
    unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
}

/// `C:\Windows`, lowercase.
pub(crate) fn windows_dir() -> String {
    std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()).to_ascii_lowercase()
}

// ---- Acting on a window

/// What the keys lumbak types itself carry (`dwExtraInfo`), "LMBK" as in v1: a Win key hook lets
/// these through untouched.
pub const SENT: usize = 0x4C4D_424B;

/// Where a window is, in screen px: what is seen of it (its own box has borders nobody draws).
/// Minimised: where it goes back to.
pub fn place(hwnd: isize) -> Option<RECT> {
    let h = HWND(hwnd as _);
    unsafe {
        if IsIconic(h).as_bool() {
            let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            GetWindowPlacement(h, &mut p).ok()?;
            // ponytail: this box is in px of the work area, which are the screen's unless a taskbar
            // is at the top or the left. Taken away when a bar of ours can be there.
            if p.flags.0 & 2 == 0 {
                return Some(p.rcNormalPosition);
            }
            // It was filling its monitor, and will again.
            let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            return GetMonitorInfoW(MonitorFromRect(&p.rcNormalPosition, MONITOR_DEFAULTTONEAREST), &mut m).as_bool().then_some(m.rcWork);
        }
        let mut r = RECT::default();
        DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as _, size_of::<RECT>() as u32).ok()?;
        Some(r)
    }
}

/// The window in front, or the one it belongs to that is `listed` (a dialog in front is its app's window for a
/// switcher). None: the desktop, a panel of the shell's or of ours.
pub fn front(listed: impl Fn(isize) -> bool) -> Option<isize> {
    let mut h = crate::keys::front();
    while !h.is_invalid() {
        if listed(h.0 as isize) {
            return Some(h.0 as isize);
        }
        h = unsafe { GetWindow(h, GW_OWNER) }.ok()?;
    }
    None
}

/// The monitor a window is on, by its number; minimised, the one it goes back to.
pub fn monitor(hwnd: isize) -> isize {
    unsafe { MonitorFromWindow(HWND(hwnd as _), MONITOR_DEFAULTTONEAREST) }.0 as isize
}

/// And the one the pointer is on.
pub fn monitor_pointed() -> isize {
    let mut at = POINT::default();
    unsafe {
        _ = GetCursorPos(&mut at);
        MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST).0 as isize
    }
}

/// Bring a window to the front (restoring it if minimized).
pub fn activate(hwnd: isize) {
    // One that waits for a dialog of its own can't take the keyboard: the dialog can. (Minimised, the dialog is
    // hidden with it, and it is the window that comes back.)
    let h = HWND(hwnd as _);
    let itself = unsafe { IsWindowEnabled(h).as_bool() || IsIconic(h).as_bool() };
    let hwnd = if itself { hwnd } else { unsafe { GetLastActivePopup(h) }.0 as isize };
    let front = || unsafe { GetForegroundWindow() };
    let start = is_start_host(front());
    // A minimised one is put back by Windows itself, and brought once it is back. Brought as it is, it is told to come
    // back by a message of its own, and one program was seen to stay minimised with the keyboard, with Windows' error
    // sound, until a second click.
    if unsafe { IsIconic(HWND(hwnd as _)).as_bool() } {
        if told(hwnd, |h| unsafe { ShowWindowAsync(h, SW_RESTORE).ok() }, SC_RESTORE, Do::Bring) {
            thread::spawn(move || {
                for _ in 0..20 {
                    if !unsafe { IsIconic(HWND(hwnd as _)).as_bool() } {
                        break;
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                unsafe { SwitchToThisWindow(HWND(hwnd as _), true) };
            });
        }
    } else {
        // Unlike SetForegroundWindow this isn't blocked for a non-foreground caller.
        unsafe { SwitchToThisWindow(HWND(hwnd as _), true) };
    }
    // ...but it does nothing while Windows' Start holds the focus: it is closed with Escape. Then
    // retry until the window has the focus (Start gives it back to the previous window a moment later).
    // ponytail: only Start and search. Quick Settings and notifications hold the focus the same way;
    // v1 closes them on the press (`flyouts::press`), and once that file is here a press that closed
    // one must take this path too (v1: `flyouts::pressed`).
    if start {
        unsafe {
            keybd_event(VK_ESCAPE.0 as u8, 0, KEYBD_EVENT_FLAGS(0), SENT);
            keybd_event(VK_ESCAPE.0 as u8, 0, KEYEVENTF_KEYUP, SENT);
        }
        thread::spawn(move || {
            for _ in 0..20 {
                thread::sleep(Duration::from_millis(50));
                unsafe {
                    SwitchToThisWindow(HWND(hwnd as _), true);
                    if GetForegroundWindow() == HWND(hwnd as _) {
                        return;
                    }
                }
            }
        });
    }
}

/// `h` is Windows' Start or its search: Windows 11's hosts, Windows 10's two (SearchUI before 2004).
/// Windows' Start or its search has the keyboard: [`activate`] would have to close it.
pub fn start_in_front() -> bool {
    is_start_host(unsafe { GetForegroundWindow() })
}

fn is_start_host(h: HWND) -> bool {
    let exe = exe_path(h).unwrap_or_default().to_ascii_lowercase();
    ["\\startmenuexperiencehost.exe", "\\searchhost.exe", "\\searchapp.exe", "\\searchui.exe"].iter().any(|s| exe.ends_with(*s))
}

/// Those that would have a button if Windows didn't keep them off the screen, from the front, without the minimised: most are of another
/// desktop, and some of a Store app that sleeps.
pub(crate) fn elsewhere() -> Vec<HWND> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        if visible(h) && !owned(h) && cloaked(h) && !unsafe { IsIconic(h) }.as_bool() {
            unsafe { (*(out.0 as *mut Vec<HWND>)).push(h) };
        }
        true.into()
    }
    let mut all: Vec<HWND> = Vec::new();
    unsafe { _ = EnumWindows(Some(each), LPARAM(&raw mut all as isize)) };
    all
}

/// The dialogs and the like that are on the screen: of some app, with no button of their own.
pub fn loose() -> Vec<isize> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        if shown(h) && !is_app_window(h) && !unsafe { IsIconic(h) }.as_bool() {
            unsafe { (*(out.0 as *mut Vec<isize>)).push(h.0 as isize) };
        }
        true.into()
    }
    let mut all: Vec<isize> = Vec::new();
    unsafe { _ = EnumWindows(Some(each), LPARAM(&raw mut all as isize)) };
    all
}

/// Minimize a window, without waiting for it: it may hang.
pub fn minimize(hwnd: isize) {
    told(hwnd, |h| unsafe { ShowWindowAsync(h, SW_MINIMIZE).ok() }, SC_MINIMIZE, Do::Minimize);
}

/// As the button of its frame does: as big as its monitor, or back to the size it had.
pub fn grow(hwnd: isize) {
    let h = HWND(hwnd as _);
    unsafe { _ = PostMessageW(Some(h), WM_SYSCOMMAND, WPARAM(if IsZoomed(h).as_bool() { SC_RESTORE } else { SC_MAXIMIZE } as usize), LPARAM(0)) };
}

/// Back from minimised.
pub fn bring_back(hwnd: isize) {
    unsafe { _ = PostMessageW(Some(HWND(hwnd as _)), WM_SYSCOMMAND, WPARAM(SC_RESTORE as usize), LPARAM(0)) };
}

/// `tell` tells a window something, and whether it was told. Windows keeps from the bar those of an administrator (UIPI: "access
/// denied"). What the buttons of its own frame send it has been seen to come through, so that is what it is sent then; and if it
/// doesn't, the helper is asked (`crate::admin`).
fn told(hwnd: isize, tell: impl Fn(HWND) -> Result<()>, button: u32, what: Do) -> bool {
    let h = HWND(hwnd as _);
    let refused = |r: Result<()>| r.is_err_and(|e| e.code() == ERROR_ACCESS_DENIED.to_hresult());
    // (It may fail for no reason said: then the last one would be somebody else's.)
    unsafe { SetLastError(WIN32_ERROR(0)) };
    if !refused(tell(h)) || !refused(unsafe { PostMessageW(Some(h), WM_SYSCOMMAND, WPARAM(button as usize), LPARAM(0)) }) {
        return true;
    }
    admin::instead(what, hwnd);
    false
}

/// Whether this process made that window: all a trial may touch.
pub fn ours(hwnd: isize) -> bool {
    pid_of(HWND(hwnd as _)) == unsafe { GetCurrentProcessId() }
}

/// The monitors there are, for `core` to choose among.
pub(crate) fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, to: LPARAM) -> BOOL {
        unsafe { (*(to.0 as *mut Vec<Monitor>)).extend(monitor_of(m)) };
        true.into()
    }
    let mut all = Vec::new();
    unsafe { _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&raw mut all as isize)) };
    all
}

/// A monitor, for the user to choose one: what it is known by, which stays while it is plugged where it is; the number Windows gives
/// it; and where it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub id: String,
    pub number: u32,
    pub at: Area,
}

/// The monitors there are, by where they stand. Asks each its name: a millisecond or two.
pub fn places() -> Vec<Place> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, to: LPARAM) -> BOOL {
        unsafe { (*(to.0 as *mut Vec<HMONITOR>)).push(m) };
        true.into()
    }
    let mut all = Vec::new();
    unsafe { _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&raw mut all as isize)) };
    let mut all: Vec<Place> = all.into_iter().filter_map(place_of).collect();
    lumbak_core::order::few(&mut all, |p| (p.at.left, p.at.top));
    all
}

fn place_of(m: HMONITOR) -> Option<Place> {
    const INTERFACE: u32 = 1; // (EDD_GET_DEVICE_INTERFACE_NAME)
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    let mut device = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
    unsafe {
        GetMonitorInfoW(m, (&raw mut info).cast()).ok().ok()?;
        _ = EnumDisplayDevicesW(PCWSTR(info.szDevice.as_ptr()), 0, &mut device, INTERFACE);
    }
    let long = |text: &[u16]| text.iter().position(|c| *c == 0).unwrap_or(text.len());
    // (Its make and its number are nobody's business: only a sum of them is kept. One that says nothing goes by its place.)
    let name = if device.DeviceID[0] == 0 { &info.szDevice[..] } else { &device.DeviceID[..] };
    let sum = name[..long(name)].iter().fold(0x811C_9DC5u32, |sum, c| (sum ^ u32::from(*c)).wrapping_mul(0x0100_0193));
    let number = String::from_utf16_lossy(&info.szDevice[..long(&info.szDevice)]).chars().filter(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0);
    Some(Place { id: format!("{sum:08x}"), number, at: area(info.monitorInfo.rcMonitor) })
}

pub(crate) fn monitor_of(m: HMONITOR) -> Option<Monitor> {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let (mut dpi, mut _y) = (96, 96);
    unsafe {
        GetMonitorInfoW(m, &mut info).ok().ok()?;
        _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dpi, &mut _y);
    }
    Some(Monitor { all: area(info.rcMonitor), work: area(info.rcWork), dpi })
}

pub(crate) fn area(r: RECT) -> Area {
    Area { left: r.left, top: r.top, right: r.right, bottom: r.bottom }
}

/// Put a window where its picture was dropped (`lumbak_core::wins::dropped`): back from minimised or maximised first,
/// and to the front. Where it goes, as it is seen there. It waits for nothing: the window may hang. (One of an
/// administrator's stays where it is: Windows lets nobody below move it.)
pub fn drop_at(hwnd: isize, grip: (f32, f32), pointer: (i32, i32)) -> Option<RECT> {
    let to = put(hwnd, |seen, resizes| dropped(&monitors(), seen, grip, pointer, resizes))?;
    activate(hwnd);
    Some(to)
}

/// The same, to where `to` says, by where it is seen now and whether it can be another size; and not to the front.
pub(crate) fn put(hwnd: isize, to: impl FnOnce(Area, bool) -> Option<Area>) -> Option<RECT> {
    let h = HWND(hwnd as _);
    unsafe {
        // Its size when it is neither, and the borders around what is seen of it, that nobody draws.
        // ponytail: a window that comes back from either is taken to have none (some 7 px).
        let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        let back = IsIconic(h).as_bool() || IsZoomed(h).as_bool();
        let (seen, borders) = if back {
            GetWindowPlacement(h, &mut p).ok()?;
            (p.rcNormalPosition, RECT::default())
        } else {
            let (seen, mut whole) = (place(hwnd)?, RECT::default());
            GetWindowRect(h, &mut whole).ok()?;
            (seen, RECT { left: seen.left - whole.left, top: seen.top - whole.top, right: whole.right - seen.right, bottom: whole.bottom - seen.bottom })
        };
        let resizes = GetWindowLongPtrW(h, GWL_STYLE) as u32 & WS_THICKFRAME.0 != 0;
        let to = to(area(seen), resizes)?;
        if back {
            // Straight to its place there, and no longer to be maximised when it comes back.
            p.flags = WPF_ASYNCWINDOWPLACEMENT;
            p.showCmd = SW_SHOWNORMAL.0 as u32;
            p.rcNormalPosition = RECT { left: to.left, top: to.top, right: to.right, bottom: to.bottom };
            _ = SetWindowPlacement(h, &p);
        }
        // Twice: an app that hears that its monitor's scale is another resizes its window by itself, and the first may be
        // what tells it. (It also says a placement in the screen's px, which Windows takes as the work area's.)
        for _ in 0..2 {
            _ = SetWindowPos(h, None, to.left - borders.left, to.top - borders.top, to.right - to.left + borders.left + borders.right, to.bottom - to.top + borders.top + borders.bottom, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
        }
        Some(RECT { left: to.left, top: to.top, right: to.right, bottom: to.bottom })
    }
}

/// Ask a window to close, as its X does: the app may ask to save first.
pub fn close_window(hwnd: isize) {
    told(hwnd, |h| unsafe { PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)) }, SC_CLOSE, Do::Close);
}

/// Which of those windows' processes are cut, each once, and which windows are only asked to close: those of a
/// process that is `spared`, and those whose process is not known (0).
fn cut(owners: &[u32], spared: &[u32]) -> (Vec<u32>, Vec<usize>) {
    let (mut cut, mut asked) = (Vec::new(), Vec::new());
    for (n, pid) in owners.iter().enumerate() {
        if *pid == 0 || spared.contains(pid) {
            asked.push(n);
        } else if !cut.contains(pid) {
            cut.push(*pid);
        }
    }
    (cut, asked)
}

/// End the task of those windows: their processes are cut with nothing asked of them, as Task Manager does, so what
/// they had not saved is lost. Never this process nor the shell's (the desktop is its window), nor Windows' frame
/// of a Store app when the app in it can't be told (minimised): those are asked to close, as their X does. A
/// process Windows won't let us cut (one run as administrator) stays as it is.
pub fn end_task(windows: &[isize]) {
    use windows::Win32::UI::WindowsAndMessaging::GetShellWindow;
    let owner = |hwnd: &isize| {
        let pid = process_in(*hwnd);
        let frame = class(HWND(*hwnd as _)) == "ApplicationFrameWindow" && pid == pid_of(HWND(*hwnd as _));
        if frame { 0 } else { pid }
    };
    let owners: Vec<u32> = windows.iter().map(owner).collect();
    let (cut, asked) = cut(&owners, &[unsafe { GetCurrentProcessId() }, pid_of(unsafe { GetShellWindow() })]);
    asked.into_iter().for_each(|n| close_window(windows[n]));
    for pid in cut {
        unsafe {
            if let Ok(process) = OpenProcess(PROCESS_TERMINATE, false, pid) {
                _ = TerminateProcess(process, 1);
                _ = CloseHandle(process);
            }
        }
    }
}

/// The folder an app is started in: its file's own, as Explorer does, for the programs that look for the rest of theirs there. (With none
/// said it would be lumbak's. A shortcut, and what isn't a file, says its own.)
fn starts_in(app: &str) -> Option<&std::path::Path> {
    let file = std::path::Path::new(app);
    if !file.is_absolute() || file.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) { None } else { file.parent() }
}

/// Start an app from its key (an exe's path or `shell:AppsFolder\...`), as a double click on it
/// would. Off the calling thread: the shell may read a slow disk or wait for the app.
pub fn launch(app: &str) {
    if app.starts_with("proc:") || app.starts_with("hwnd:") {
        return; // names a running process, nothing that can be started
    }
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let what: Vec<u16> = app.encode_utf16().chain([0]).collect();
    let folder = starts_in(app).map(|folder| HSTRING::from(folder.as_os_str()));
    thread::spawn(move || unsafe {
        _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        ShellExecuteW(None, windows::core::w!("open"), windows::core::PCWSTR(what.as_ptr()), None, folder.as_ref().map_or(PCWSTR::null(), |folder| PCWSTR(folder.as_ptr())), SW_SHOWNORMAL);
    });
}

// ---- Hearing about changes

/// Bursts become one notification per this long: opening a window fires a dozen events, some apps
/// retitle constantly (a game's title with its fps).
const CALM_MS: u32 = 200;

thread_local! {
    static CHANGED: Cell<Option<fn()>> = const { Cell::new(None) };
    static BURST: RefCell<Burst> = const { RefCell::new(Burst { waiting: false, dirty: false }) };
}

/// Call `changed` when a window opens, closes, retitles, minimizes or comes back, or another comes
/// to the front: time to `list_windows` again. False if Windows refused a hook.
///
/// Call it once, from the thread with the message loop: `changed` runs on it. It runs inside
/// `GetMessageW` or `DispatchMessageW`, and `GetMessageW` does not return because of it, so it must
/// post a message (or the loop sleeps on) and do nothing else. The first change of a burst and a
/// change of the window in front are told at once, the rest together 200 ms later; at rest there is
/// no timer.
// ponytail: the hooks stay for the life of the process; an `unwatch` when something needs one.
pub fn watch(changed: fn()) -> bool {
    CHANGED.set(Some(changed));
    [
        (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
        (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
        (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE), // and EVENT_OBJECT_SHOW, between them
        (EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_NAMECHANGE),
        (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
    ]
    .into_iter()
    // Not WINEVENT_SKIPOWNPROCESS: Settings has a button too.
    .all(|(lo, hi)| !unsafe { SetWinEventHook(lo, hi, None, Some(on_event), 0, 0, WINEVENT_OUTOFCONTEXT) }.is_invalid())
}

unsafe extern "system" fn on_event(_: HWINEVENTHOOK, event: u32, h: HWND, object: i32, child: i32, _: u32, _: u32) {
    let front = event == EVENT_SYSTEM_FOREGROUND;
    if front && matches!(class(h).as_str(), "XamlExplorerHostIslandWindow" | "MultitaskingViewFrame" | "TaskSwitcherWnd") {
        crate::keys::theirs_came();
    }
    // Every control, tooltip and menu fires these too: only a window with a button counts, or one
    // that had it (closed, hidden or cloaked, it no longer passes for one).
    let ours = || object == OBJID_WINDOW.0 && child == CHILDID_SELF as i32 && (LISTED.lock().unwrap().contains(&(h.0 as isize)) || is_app_window(h));
    if !(front || ours()) {
        return;
    }
    let was_calm = BURST.with_borrow(|b| !b.waiting);
    if BURST.with_borrow_mut(|b| b.event(front)) {
        tell();
    }
    if was_calm {
        // It repeats until `on_calm` ends it. With no window its id is Windows' to choose.
        unsafe { SetTimer(None, 0, CALM_MS, Some(on_calm)) };
    }
}

unsafe extern "system" fn on_calm(_: HWND, _: u32, id: usize, _: u32) {
    if BURST.with_borrow_mut(Burst::pause_over) {
        tell();
    } else {
        unsafe { _ = KillTimer(None, id) };
    }
}

fn tell() {
    if let Some(f) = CHANGED.get() {
        f();
    }
}

// ---- pure: nothing below needs Windows (bound for `core`)

/// The Apps folder, where Start's entries live: `shell:AppsFolder\<AUMID>`.
pub(crate) const APPS: &str = r"shell:AppsFolder\";
/// Where packaged apps are installed, lowercase.
const PACKAGES: &str = r"\windowsapps\";

/// Which changes to tell now and which to leave for the end of the pause.
struct Burst {
    waiting: bool,
    dirty: bool,
}

impl Burst {
    /// A change came; `urgent` ones don't wait. True: tell it now.
    fn event(&mut self, urgent: bool) -> bool {
        let now = urgent || !self.waiting;
        self.waiting = true;
        self.dirty = !now;
        now
    }

    /// The pause ended. True: tell what came during it, and pause again. False: all is quiet.
    fn pause_over(&mut self) -> bool {
        self.waiting = self.dirty;
        std::mem::take(&mut self.dirty)
    }
}

/// One app on the bar and its open windows.
#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub app: String,
    /// In an order that doesn't change as they are used.
    pub windows: Vec<Win>,
    /// The one last used.
    pub recent: isize,
}

/// App keys are file names and ids: the same in any case.
pub fn same_key(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// The windows of a snapshot (front-most first) grouped by app. The apps in `before` (the keys as
/// they were last shown, or the pins) keep that order, new ones go at the end; an app in `before`
/// without a window gets no button here.
pub fn buttons(windows: Vec<Win>, before: &[String]) -> Vec<Button> {
    let mut out: Vec<Button> = Vec::new();
    for w in windows {
        match out.iter_mut().find(|b| same_key(&b.app, &w.app)) {
            Some(b) => b.windows.push(w),
            None => out.push(Button { app: w.app.clone(), recent: w.hwnd, windows: vec![w] }),
        }
    }
    for b in &mut out {
        b.windows.sort_by_key(|w| w.hwnd);
    }
    // The sort is stable: the new ones, all `usize::MAX`, stay as they came.
    out.sort_by_key(|b| before.iter().position(|k| same_key(k, &b.app)).unwrap_or(usize::MAX));
    out
}

/// `program_of` results that are one program: the same, or a launcher stub and the program it
/// starts from a folder under it (Squirrel's `App\app.exe` and `App\app-1.2.3\app.exe`).
pub fn same_program(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    if a.starts_with("pkg:") || b.starts_with("pkg:") {
        return false;
    }
    let (Some((da, fa)), Some((db, fb))) = (a.rsplit_once('\\'), b.rsplit_once('\\')) else { return false };
    fa == fb && (da.starts_with(&format!("{db}\\")) || db.starts_with(&format!("{da}\\")))
}

/// A Store app's package from a file in it (lowercase): `...\windowsapps\<name>_<version>_<arch>__<publisher>\...`.
fn package_of(exe: &str) -> Option<String> {
    let folder = exe.split_once(PACKAGES)?.1.split('\\').next()?;
    let (name, publisher) = (folder.split_once('_')?.0, folder.rsplit_once("__")?.1);
    Some(format!("pkg:{name}_{publisher}"))
}

/// The last part of an app key, for one that has no better name: `C:\x\app.exe` -> `app`.
fn last_part(app: &str) -> &str {
    let app = app.strip_prefix("proc:").unwrap_or(app);
    let end = app.rsplit(['\\', '/', '!']).next().unwrap_or(app);
    end.strip_suffix(".exe").filter(|s| !s.is_empty()).unwrap_or(end)
}

/// The program of a command line: `"C:\x y\app.exe" --a "b c"` -> `C:\x y\app.exe`.
fn command_exe(c: &str) -> &str {
    let c = c.trim_start();
    match c.strip_prefix('"') {
        Some(r) => r.split('"').next().unwrap_or(r),
        None => c.split(' ').next().unwrap_or(c),
    }
}

/// The `<Application Id>` whose `Executable` is `rel` (the exe's path in the package). Several may
/// share one (Teams: the app and a "remote module" container): the one named like the package,
/// else the full-trust one, else the first.
fn manifest_app(xml: &str, name: &str, rel: &str) -> Option<String> {
    let mut found: Vec<(String, bool)> = Vec::new();
    for tag in xml.split("<Application").skip(1) {
        if !tag.starts_with(char::is_whitespace) {
            continue; // <Applications>
        }
        let tag = format!(" {}", tag.split('>').next().unwrap_or("").replace(['\r', '\n', '\t'], " "));
        let attr = |k: &str| {
            let pat = format!(" {k}=\"");
            let at = tag.find(&pat)? + pat.len();
            tag[at..].split('"').next().map(str::to_string)
        };
        let exe = attr("Executable").unwrap_or_default().replace('/', "\\");
        if exe.eq_ignore_ascii_case(rel)
            && let Some(id) = attr("Id")
        {
            found.push((id, attr("EntryPoint").as_deref() == Some("Windows.FullTrustApplication")));
        }
    }
    found.iter().find(|(id, _)| id == name).or_else(|| found.iter().find(|(_, ft)| *ft)).or(found.first()).map(|(id, _)| id.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_starts_in_the_folder_of_its_file() {
        assert_eq!(starts_in(r"C:\Games\A game\bin\game.exe"), Some(std::path::Path::new(r"C:\Games\A game\bin")));
        assert!([r"C:\Menu\Game.LNK", r"shell:AppsFolder\MSEdge", "ms-settings:bluetooth", "https://example.com/a", "taskmgr.exe"].iter().all(|app| starts_in(app).is_none()));
    }

    #[test]
    fn a_task_is_cut_once_and_never_ours_the_shells_or_an_unknown_one() {
        assert_eq!(cut(&[7, 7, 9], &[1, 2]), (vec![7, 9], vec![]));
        assert_eq!(cut(&[1, 7, 0, 2], &[1, 2]), (vec![7], vec![0, 2, 3]));
        assert_eq!(cut(&[], &[1]), (vec![], vec![]));
    }

    #[test]
    fn one_program_named_two_ways() {
        // A Store app's AUMID and an exe in its package folder: one package.
        let pkg = program_of(r"shell:AppsFolder\Acme.Notes_abc123xyz!App").unwrap();
        assert_eq!(pkg, "pkg:acme.notes_abc123xyz");
        assert_eq!(program_of(r"C:\Program Files\WindowsApps\Acme.Notes_1.2.3.0_x64__abc123xyz\app\notes.exe").as_deref(), Some(pkg.as_str()));
        // A launcher stub and the version folder's program under it; not two programs that share a name.
        assert!(same_program(r"c:\u\acme\notes.exe", r"c:\u\acme\app-1.2.3\notes.exe"));
        assert!(!same_program(r"c:\u\acme\notes.exe", r"c:\u\other\notes.exe"));
        assert!(!same_program("pkg:acme.notes_abc123xyz", r"c:\u\acme\notes.exe"));
        // A document names no program.
        assert_eq!(program_of(r"C:\u\notes.txt"), None);
    }

    #[test]
    fn a_window_is_its_pins_by_the_program_they_start() {
        let [entry, own, profile] = [r"shell:AppsFolder\Acme.Notes", r"C:\u\own.exe", r"C:\u\profile.lnk"].map(String::from);
        let known: Programs = [(entry.clone(), Some(r"c:\u\acme\notes.exe".into())), (profile.clone(), None)].into();
        let pins = [own, profile, entry.clone()];
        let of = |app| pin_of(app, &pins, &known);
        assert_eq!(of(r"C:\U\Acme\Notes.exe"), Some(&entry));
        for other in [r"C:\u\own.exe", r"C:\u\other.exe", r"shell:AppsFolder\Acme.Other", "proc:notes.exe"] {
            assert_eq!(of(other), None, "{other}");
        }
    }

    #[test]
    fn packaged_apps() {
        // Teams' manifest: two applications share its exe.
        let xml = r#"<Applications>
    <Application Id="MSTeamsRemoteModuleContainer" Executable="ms-teams.exe" EntryPoint="Windows.PartialTrustApplication">
    <Application Id="MSTeams" Executable="ms-teams.exe" EntryPoint="Windows.FullTrustApplication">
    <Application
        Id="Updater" Executable="app/update.exe">
  </Applications>"#;
        assert_eq!(manifest_app(xml, "MSTeams", "ms-teams.exe").as_deref(), Some("MSTeams"));
        assert_eq!(manifest_app(xml, "Other", "ms-teams.exe").as_deref(), Some("MSTeams")); // the full-trust one
        assert_eq!(manifest_app(xml, "MSTeams", r"app\update.exe").as_deref(), Some("Updater")); // attributes on new lines, / or \
        assert_eq!(manifest_app(xml, "MSTeams", "nope.exe"), None);
        // Not packaged, or already an AUMID: as they are.
        assert_eq!(canonical_app(r"C:\Program Files\App\app.exe"), r"C:\Program Files\App\app.exe");
        assert_eq!(canonical_app(r"shell:AppsFolder\MSEdge"), r"shell:AppsFolder\MSEdge");
        // File Explorer's windows (explorer.exe, any case) and its pin are one app.
        let root = std::env::var("SystemRoot").unwrap();
        assert_eq!(canonical_app(&format!(r"{root}\explorer.exe")), r"shell:AppsFolder\Microsoft.Windows.Explorer");
        assert_eq!(canonical_app(&format!(r"{}\EXPLORER.EXE", root.to_uppercase())), r"shell:AppsFolder\Microsoft.Windows.Explorer");
        assert_eq!(canonical_app(r"C:\Games\explorer.exe"), r"C:\Games\explorer.exe"); // not Windows'
        // Packaged but unreadable: as it is too.
        let gone = r"C:\Program Files\WindowsApps\Gone_1.0.0.0_x64__abc\gone.exe";
        assert_eq!(canonical_app(gone), gone);
    }

    #[test]
    fn last_part_is_the_file_without_its_exe() {
        assert_eq!(last_part(r"C:\Program Files\App\app.exe"), "app");
        assert_eq!(last_part("proc:game.exe"), "game");
        assert_eq!(last_part(r"shell:AppsFolder\MSEdge"), "MSEdge");
    }

    #[test]
    fn relaunch_command() {
        // Chromium's, on a profile's window.
        assert_eq!(command_exe(r#""C:\E x\msedge.exe" --profile-directory="Profile 1""#), r"C:\E x\msedge.exe");
        assert_eq!(command_exe(r" C:\x.exe  -a b"), r"C:\x.exe");
        assert_eq!(command_exe(""), "");
    }

    #[test]
    fn buttons_stay_where_they_are() {
        let w = |hwnd: isize, app: &str| Win { hwnd, title: String::new(), app: app.into(), minimized: false };
        let apps = |b: &[Button]| b.iter().map(|b| b.app.clone()).collect::<Vec<_>>();
        let first = buttons(vec![w(9, "edge"), w(3, "code"), w(2, "EDGE")], &[]);
        assert_eq!(apps(&first), ["edge", "code"]);
        assert_eq!(first[0].windows.iter().map(|w| w.hwnd).collect::<Vec<_>>(), [2, 9]);
        assert_eq!(first[0].recent, 9);
        // Another window comes to the front and a new app opens: nothing already there moves.
        let next = buttons(vec![w(5, "new"), w(3, "code"), w(2, "edge"), w(9, "edge")], &apps(&first));
        assert_eq!(apps(&next), ["edge", "code", "new"]);
        assert_eq!((next[0].windows.len(), next[0].recent), (2, 2));
        // An app that closed is gone.
        assert_eq!(apps(&buttons(vec![w(3, "code")], &apps(&next))), ["code"]);
    }

    #[test]
    fn a_burst_is_told_twice() {
        let mut b = Burst { waiting: false, dirty: false };
        assert!(b.event(false)); // the first at once
        assert!(!b.event(false) && !b.event(false));
        assert!(b.pause_over()); // the rest together
        assert!(!b.pause_over()); // then quiet, and the timer ends
        assert!(b.event(false));
        assert!(!b.event(false) && b.event(true)); // the window in front doesn't wait, and tells the rest
        assert!(!b.pause_over());
    }
}
