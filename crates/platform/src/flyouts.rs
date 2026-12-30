//! Windows' own flyouts (Quick Settings, the notification center with its calendar, Start and search):
//! opening them, and presses on lumbak. A flyout closes when it loses the focus, as when its user clicks
//! another window; lumbak's windows never take it, so Windows doesn't see a click on them and the flyout
//! stays open (and holds the focus: an app clicked on the bar couldn't come to the front either).
//! So a press on lumbak closes the one in front ([`press`]), with Escape, as Windows' own taskbar
//! does; what the click then does asks [`pressed`], so the same click doesn't open it again.

use crate::wins::{SENT, exe_path};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Input::KeyboardAndMouse::{KEYBD_EVENT_FLAGS, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, VK_ESCAPE, VK_LWIN, keybd_event};
use windows::Win32::UI::Shell::{SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow, SW_SHOWNORMAL};
use windows::core::{PCWSTR, w};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flyout {
    /// Windows 11's Quick Settings, on any of its pages (Wi-Fi, Bluetooth, sound outputs).
    QuickSettings,
    /// The notification center and the calendar (Windows 10's network and sound flyouts too: the
    /// same host).
    Notifications,
    /// Start or search.
    Start,
}

/// What the last press closed, and when.
static PRESSED: Mutex<Option<(Flyout, Instant)>> = Mutex::new(None);
/// A click is over well within this: later, what the press closed no longer matters.
const CLICK: Duration = Duration::from_secs(2);

/// Quick Settings, as a click on Windows' network, sound or battery icon. A second click closes it (the
/// press did: [`press`]).
pub fn quick_settings() {
    open(Flyout::QuickSettings, w!("ms-controlcenter:"));
}

/// The notification center. A second click closes it, as [`quick_settings`].
///
/// By its URI, never Win+N typed as keys: where the shell doesn't take that chord (Windows 10 has none,
/// or Explorer is busy) the "n" went to the app in front.
// ponytail: Explorer opens it on the primary monitor while its taskbars are hidden.
pub fn notification_center() {
    open(Flyout::Notifications, w!("ms-actioncenter:"));
}

/// Windows' own Start, as a click on its button. A second click closes it, as [`quick_settings`].
///
/// It has no address: the Windows key, typed, is how it is asked for (v1's way). Our own hook knows the key
/// for ours and lets it by.
pub fn start() {
    if pressed() == Some(Flyout::Start) {
        return;
    }
    unsafe {
        keybd_event(VK_LWIN.0 as u8, 0, KEYEVENTF_EXTENDEDKEY, SENT);
        keybd_event(VK_LWIN.0 as u8, 0, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP, SENT);
    }
}

/// Windows' own search, by its keys, Win+S.
pub fn search() {
    chord(b'S');
}

/// The desktop, with every window out of the way; asked for again, all of them back. By its keys, Win+D: Explorer's
/// own order for it does nothing while its taskbars are hidden.
pub fn desktop() {
    chord(b'D');
}

/// Win and that key, typed.
fn chord(key: u8) {
    let (win, key) = (VK_LWIN.0 as u32, key as u32);
    crate::keys::send([(win, false), (key, false), (key, true), (win, true)]);
}

/// The calendar, as a click on Windows' clock: on Windows 11 it is part of the notification center.
pub fn calendar() {
    notification_center();
}

/// Open `uri`, unless this click's press has just closed `flyout`. On a thread that ends: the shell may
/// take its time to answer.
fn open(flyout: Flyout, uri: PCWSTR) {
    if pressed() == Some(flyout) {
        return;
    }
    let uri = uri.0 as usize; // a literal: it lives for ever
    std::thread::spawn(move || unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).is_ok();
        let mut info = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOASYNC, // this thread ends right after
            lpVerb: w!("open"),
            lpFile: PCWSTR(uri as *const u16),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        _ = ShellExecuteExW(&mut info);
        if com {
            CoUninitialize();
        }
    });
}

/// The flyout that has the focus, if one does.
pub fn in_front() -> Option<Flyout> {
    let h = unsafe { GetForegroundWindow() };
    if h.is_invalid() {
        return None;
    }
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut buf) } as usize;
    let class = String::from_utf16_lossy(&buf[..n.min(buf.len())]);
    of(&class, &exe_path(h).unwrap_or_default())
}

/// A window of class `class` owned by `exe`, as a flyout.
fn of(class: &str, exe: &str) -> Option<Flyout> {
    if class == "ControlCenterWindow" {
        return Some(Flyout::QuickSettings);
    }
    let exe = exe.rsplit('\\').next().unwrap_or_default().to_ascii_lowercase();
    match exe.as_str() {
        // The host has other windows (toasts): only its flyouts take the focus as a core window.
        "shellexperiencehost.exe" if class == "Windows.UI.Core.CoreWindow" => Some(Flyout::Notifications),
        "startmenuexperiencehost.exe" | "searchhost.exe" | "searchapp.exe" | "searchui.exe" => Some(Flyout::Start),
        _ => None,
    }
}

/// A mouse button went down on a lumbak window: close the flyout in front.
pub fn press() {
    let open = in_front();
    *PRESSED.lock().unwrap() = open.map(|f| (f, Instant::now()));
    if open.is_some() {
        unsafe {
            keybd_event(VK_ESCAPE.0 as u8, 0, KEYBD_EVENT_FLAGS(0), SENT);
            keybd_event(VK_ESCAPE.0 as u8, 0, KEYEVENTF_KEYUP, SENT);
        }
    }
}

/// The flyout the press of the click being handled closed.
pub fn pressed() -> Option<Flyout> {
    PRESSED.lock().unwrap().filter(|(_, at)| at.elapsed() < CLICK).map(|(f, _)| f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn which_flyout() {
        let host = |n: &str| format!("C:\\Windows\\SystemApps\\{n}");
        assert_eq!(of("ControlCenterWindow", &host("ShellHost.exe")), Some(Flyout::QuickSettings));
        assert_eq!(of("Windows.UI.Core.CoreWindow", &host("ShellExperienceHost.exe")), Some(Flyout::Notifications));
        assert_eq!(of("Windows.UI.Core.CoreWindow", &host("StartMenuExperienceHost.exe")), Some(Flyout::Start));
        assert_eq!(of("Windows.UI.Core.CoreWindow", &host("SearchHost.exe")), Some(Flyout::Start));
        // Any other app's window is no flyout.
        assert_eq!(of("Windows.UI.Core.CoreWindow", &host("Calculator.exe")), None);
        assert_eq!(of("Chrome_WidgetWin_1", &host("ShellExperienceHost.exe")), None);
    }
}
