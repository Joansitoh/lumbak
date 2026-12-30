//! The open windows a taskbar shows, the app each belongs to, acting on them, and hearing about
//! changes. From v1's `shell/apps.rs`.

mod apps;
pub use apps::*;
mod acts;
pub use acts::*;
mod watch;
pub use watch::*;
mod buttons;
pub use buttons::*;

use lumbak_core::line_up::LineUp;
use crate::admin;
use lumbak_core::admin::Do;
use lumbak_core::sounds::Process;
use lumbak_core::wins::{Area, Monitor, dropped};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Mutex;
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
    lumbak_core::held(&ASKING).clone()
}

/// The windows the last snapshot listed.
pub(crate) fn listed() -> Vec<isize> {
    lumbak_core::held(&LISTED).clone()
}

/// Window `h` flashed. (It does so many times: only the first is news.)
pub(crate) fn asked(h: isize) {
    let mut all = lumbak_core::held(&ASKING);
    if !all.contains(&h) && lumbak_core::held(&LISTED).contains(&h) {
        all.push(h);
        drop(all);
        tell();
    }
}

/// Every top-level window, the front-most first.
pub(crate) fn every() -> Vec<HWND> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        unsafe { &mut *(out.0 as *mut Vec<HWND>) }.push(h);
        true.into()
    }
    let mut all: Vec<HWND> = Vec::new();
    unsafe { _ = EnumWindows(Some(each), LPARAM(&raw mut all as isize)) };
    all
}

/// The windows the taskbar would show, with the app key lookup supplied (None leaves the window
/// out). `list_windows` is the one to use.
pub fn list_windows_with(mut key: impl FnMut(HWND) -> Option<String>) -> Snapshot {
    let windows: Vec<Win> = every()
        .into_iter()
        .filter(|h| is_app_window(*h))
        .filter_map(|h| {
            let title = text(h);
            if title.is_empty() && !show_without_title(h) {
                return None;
            }
            Some(Win { hwnd: h.0 as isize, app: key(h)?, title, minimized: unsafe { IsIconic(h).as_bool() } })
        })
        .collect();
    let (listed, active) = (windows.iter().map(|w| w.hwnd).collect::<Vec<_>>(), crate::keys::front().0 as isize);
    lumbak_core::wins::still_asking(&mut lumbak_core::held(&ASKING), &listed, active);
    *lumbak_core::held(&LISTED) = listed;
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
