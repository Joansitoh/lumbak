//! Clicks and the pointer, told to the program that owns the icon the way Explorer does.

use lumbak_core::held;
use super::{ICONS, NOTIFY, OURS, pid_of, point};
use crate::wins;
use std::sync::atomic::Ordering::Relaxed;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, FindWindowW, GWL_EXSTYLE, GetCursorPos, GetForegroundWindow, GetShellWindow, GetWindowLongPtrW,
    GetWindowThreadProcessId, IsWindowVisible, PostMessageW, SWP_NOACTIVATE, SWP_NOZORDER, SetForegroundWindow, SetWindowPos,
    WM_CONTEXTMENU, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONDOWN,
    WM_RBUTTONUP, WM_USER, WS_EX_TOPMOST,
};
use windows::core::w;

const NIN_SELECT: u32 = WM_USER;
const NIN_POPUPOPEN: u32 = WM_USER + 6;
const NIN_POPUPCLOSE: u32 = WM_USER + 7;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Button {
    Left,
    Right,
    /// The second press of a double click.
    Double,
    Middle,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hover {
    /// The pointer moved over it. Not at the mouse's own rate: every 50 ms will do.
    Over,
    /// It has rested there: time for its tooltip.
    Rest,
    /// It left, after a `Rest` the program took.
    Leave,
}

fn cursor() -> POINT {
    let mut pt = POINT::default();
    _ = unsafe { GetCursorPos(&mut pt) };
    pt
}

/// Tell the program that owns icon `key` it was clicked, the way Explorer would. `at`: the icon's box on screen
/// (physical px), which programs that ask `Shell_NotifyIconGetRect` get (None: around the pointer).
///
/// Call it on a thread of its own: it borrows the foreground, which can wait on a busy program.
pub fn click(key: &str, button: Button, at: Option<RECT>) {
    let pt = cursor();
    // Copied out, the lock let go: the program may ask for the rect (our window, on its thread) meanwhile.
    let (hwnd, version, uid, callback) = {
        let mut icons = held(&ICONS);
        let Some(i) = icons.iter_mut().find(|i| i.key() == key) else { return };
        i.rect = Some(at.unwrap_or(RECT { left: pt.x - 12, top: pt.y - 12, right: pt.x + 12, bottom: pt.y + 12 }));
        (i.hwnd, i.version, i.uid, i.callback)
    };
    // Let the program bring its own window or menu to the front.
    _ = unsafe { AllowSetForegroundWindow(pid_of(hwnd)) };
    place_near(pt);
    // The bar never takes focus, so the allowance above is void (only the foreground process may grant it). Without
    // the foreground, a program's tray menu can't close when you click elsewhere.
    force_foreground(HWND(hwnd as _));
    for msg in presses(button, version) {
        let (w, l) = pack(version, uid, pt, *msg);
        _ = unsafe { PostMessageW(Some(HWND(hwnd as _)), callback, w, l) };
    }
}

/// Tell the program that owns icon `key` about the pointer, as Explorer does: some write their tooltip only then.
/// `at` as in `click` (None: where it was). `Rest`: true when the program shows something of its own there, so no
/// tooltip of ours. Only posts, never waits on the program.
pub fn hover(key: &str, what: Hover, at: Option<RECT>) -> bool {
    let mut icons = held(&ICONS);
    let Some(i) = icons.iter_mut().find(|i| i.key() == key) else { return false };
    let msg = match what {
        Hover::Over => WM_MOUSEMOVE,
        _ if !i.own_tip() => return false,
        Hover::Rest => NIN_POPUPOPEN,
        Hover::Leave => NIN_POPUPCLOSE,
    };
    i.rect = at.or(i.rect);
    let (w, l) = pack(i.version, i.uid, cursor(), msg);
    i.callback != 0 && unsafe { PostMessageW(Some(HWND(i.hwnd as _)), i.callback, w, l) }.is_ok()
}

/// What an icon hears for a click.
pub(super) fn presses(button: Button, version: u32) -> &'static [u32] {
    match button {
        Button::Right => &[WM_RBUTTONDOWN, WM_RBUTTONUP, WM_CONTEXTMENU],
        // Same as a real double click on the taskbar: the second press arrives as DBLCLK.
        Button::Double => &[WM_LBUTTONDBLCLK, WM_LBUTTONUP],
        Button::Middle => &[WM_MBUTTONDOWN, WM_MBUTTONUP],
        Button::Left if version >= 4 => &[WM_LBUTTONDOWN, WM_LBUTTONUP, NIN_SELECT],
        Button::Left => &[WM_LBUTTONDOWN, WM_LBUTTONUP],
    }
}

/// The two parameters of an icon's callback. Version 4: the point, and the message with the icon's number beside it.
/// Before: the number, and the message.
pub(super) fn pack(version: u32, uid: u32, pt: POINT, msg: u32) -> (WPARAM, LPARAM) {
    let xy = point(pt.x, pt.y) as usize;
    let (w, l) = if version >= 4 {
        (xy, msg & 0xffff | (uid & 0xffff) << 16)
    } else if msg == WM_CONTEXTMENU {
        // Old icons too: Epic (version 0) opens its menu on this, at the point in wParam (with the number there it
        // opened at the screen's top left). Tried by hand.
        (xy, msg)
    } else {
        (uid as usize, msg)
    };
    (WPARAM(w), LPARAM(l as isize))
}

/// Give our Shell_TrayWnd a believable rect for a click at `pt`: a strip across that monitor as tall as a taskbar,
/// around the pointer, and its TrayNotifyWnd as the icon under it.
fn place_near(pt: POINT) {
    let (h, c) = (HWND(OURS.load(Relaxed) as _), HWND(NOTIFY.load(Relaxed) as _));
    let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    if h.is_invalid() || !unsafe { GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), &mut mi) }.as_bool() {
        return;
    }
    let m = mi.rcMonitor;
    let top = (pt.y - 24).clamp(m.top, (m.bottom - 48).max(m.top));
    unsafe {
        _ = SetWindowPos(h, None, m.left, top, m.right - m.left, 48, SWP_NOZORDER | SWP_NOACTIVATE);
        if !c.is_invalid() {
            _ = SetWindowPos(c, None, (pt.x - 12 - m.left).max(0), pt.y - 12 - top, 24, 24, SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
}

/// SetForegroundWindow from a process that isn't in front: borrow the foreground thread's input state for the call.
fn force_foreground(hwnd: HWND) {
    unsafe {
        let fg = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let me = GetCurrentThreadId();
        let attached = fg != me && AttachThreadInput(me, fg, true).as_bool();
        _ = SetForegroundWindow(hwnd);
        if attached {
            _ = AttachThreadInput(me, fg, false);
        }
    }
}

/// Close a program's open tray menu: menus close when they lose the foreground, and a click on the bar (which never
/// takes it) doesn't take it from them. Hand it to the desktop instead. On a thread of its own, as `click`.
pub fn dismiss_menu() {
    if menu_open() {
        force_foreground(unsafe { GetShellWindow() });
    }
}

/// Is a tray icon's menu still up? Either a classic popup menu (#32768) or one the program draws itself (Steam's comes
/// from another process, steamwebhelper): a topmost window in front that is no app's. Picking an item or clicking
/// elsewhere moves the foreground away from it. Ask only after a `click`: other things look the same.
pub fn menu_open() -> bool {
    unsafe {
        if FindWindowW(w!("#32768"), None).is_ok_and(|h| IsWindowVisible(h).as_bool()) {
            return true;
        }
        let fg = GetForegroundWindow();
        GetWindowLongPtrW(fg, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0 && !wins::is_app_window(fg)
    }
}
