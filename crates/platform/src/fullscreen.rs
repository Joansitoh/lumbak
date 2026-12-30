//! Whether a full-screen app has a monitor, and hearing about it. From v1's `shell/apps.rs`; each rule
//! here is a bar that once hid when it shouldn't have, or stayed over a game.
//!
//! Nobody is believed: Explorer's `ABN_FULLSCREENAPP` and Windows' own notices only say when to look.

use crate::flyouts;
use crate::wins::{class, is_app_window, shown};
use lumbak_core::hide::Monitor;
use std::cell::Cell;
use std::sync::OnceLock;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect, MonitorFromWindow,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, EVENT_OBJECT_REORDER, EnumWindows, GWL_EXSTYLE, GWL_STYLE, GetClientRect, GetDesktopWindow, GetForegroundWindow, GetPropW, GetWindowLongPtrW,
    GetWindowRect, IsIconic, IsZoomed, RegisterClassW, RegisterShellHookWindow, RegisterWindowMessageW, WINEVENT_OUTOFCONTEXT, WM_CLOSE, WNDCLASSW, WS_CAPTION,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP, WS_THICKFRAME,
};
use windows::core::{BOOL, w};

/// Who has the monitor that `on` is (or was: it is compared with the bounds it has now, which a game
/// may have changed). A few calls to Windows, a list of the windows at most.
pub fn monitor(on: RECT) -> Monitor {
    let here = unsafe { MonitorFromRect(&on, MONITOR_DEFAULTTONEAREST) };
    let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    if !unsafe { GetMonitorInfoW(here, &mut m) }.as_bool() {
        return Monitor::Free;
    }
    let front = unsafe { GetForegroundWindow() };
    // The app with the keyboard is the one in front on its monitor, though a game often stays above
    // the rest for good (always on top) after another app was brought. With the keyboard on another
    // monitor, or in something that is no app (a game's dialog, the shell), the order of the windows
    // says who is in front here: a video goes on hiding this bar while its user works on the other.
    let focused = Some(front).filter(|&h| !h.is_invalid() && is_app_window(h)).and_then(|h| seen(h, here, m.rcMonitor));
    let below = || windows().into_iter().filter(|&h| shown(h)).filter_map(|h| seen(h, here, m.rcMonitor));
    match taken(focused, std::iter::once_with(below).flatten()) {
        false => Monitor::Free,
        true if called(front, here) => Monitor::Called,
        true => Monitor::Taken,
    }
}

/// Whether the window of some app is over any of `on`, whichever is over which.
pub fn covered(on: RECT) -> bool {
    let over = |r: RECT| r.left < on.right && r.right > on.left && r.top < on.bottom && r.bottom > on.top;
    windows().into_iter().filter(|h| is_app_window(*h) && !unsafe { IsIconic(*h) }.as_bool()).filter(|h| !matches!(class(*h).as_str(), "Progman" | "WorkerW")).any(|h| crate::wins::place(h.0 as isize).is_some_and(over))
}

/// The window in front and where it is: while both are the same, nobody has moved it.
pub fn front() -> (isize, RECT) {
    let (h, mut r) = (unsafe { GetForegroundWindow() }, RECT::default());
    _ = unsafe { GetWindowRect(h, &mut r) };
    (h.0 as isize, r)
}

/// The shell has the keyboard: the window switcher anywhere, or on that monitor Windows' Start,
/// search, quick settings or notifications, or its taskbar.
fn called(front: HWND, here: HMONITOR) -> bool {
    if front.is_invalid() {
        return false;
    }
    match class(front).as_str() {
        // Alt+Tab, Win+Tab, Snap's choices.
        "XamlExplorerHostIslandWindow" | "MultitaskingViewFrame" | "TaskSwitcherWnd" | "TaskSwitcherOverlayWnd" => true,
        class => {
            nearest(front) == here && (matches!(class, "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") || flyouts::in_front().is_some())
        }
    }
}

fn nearest(h: HWND) -> HMONITOR {
    unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) }
}

/// Every top-level window, the front-most first.
fn windows() -> Vec<HWND> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        unsafe { (*(out.0 as *mut Vec<HWND>)).push(h) };
        true.into()
    }
    let mut all: Vec<HWND> = Vec::new();
    unsafe { _ = EnumWindows(Some(each), LPARAM(&raw mut all as isize)) };
    all
}

/// What there is to know of window `h`, which shows. None if it isn't on monitor `here` (whose bounds
/// are `m`), is minimised, or is the desktop or a see-through overlay (a screen tint, a recorder's
/// frame), which covers the monitor and shows nothing.
fn seen(h: HWND, here: HMONITOR, m: RECT) -> Option<Seen> {
    unsafe {
        let (ex, style) = (GetWindowLongPtrW(h, GWL_EXSTYLE) as u32, GetWindowLongPtrW(h, GWL_STYLE) as u32);
        let overlay = ex & WS_EX_LAYERED.0 != 0 && ex & (WS_EX_TRANSPARENT.0 | WS_EX_NOACTIVATE.0) != 0;
        if overlay || IsIconic(h).as_bool() || nearest(h) != here || matches!(class(h).as_str(), "Progman" | "WorkerW") {
            return None;
        }
        let titled = style & WS_CAPTION.0 == WS_CAPTION.0;
        let mut whole = RECT::default();
        GetWindowRect(h, &mut whole).ok()?;
        let inside = || {
            let (mut r, mut corner) = (RECT::default(), POINT::default());
            GetClientRect(h, &mut r).ok()?;
            ClientToScreen(h, &mut corner).as_bool().then_some(RECT { left: corner.x, top: corner.y, right: r.right + corner.x, bottom: r.bottom + corner.y })
        };
        Some(Seen {
            app: is_app_window(h),
            topmost: ex & WS_EX_TOPMOST.0 != 0,
            never: !GetPropW(h, w!("NonRudeHWND")).is_invalid(),
            maximised: IsZoomed(h).as_bool() && (titled || style & WS_THICKFRAME.0 != 0),
            covers: covers(m, whole, titled, inside),
        })
    }
}

thread_local! {
    static CHANGED: Cell<Option<fn()>> = const { Cell::new(None) };
    static SHELLHOOK: Cell<u32> = const { Cell::new(0) };
}

/// Call `changed` when a window may have taken a whole monitor or let go of it with nothing else to
/// tell of it: a borderless game that sizes itself, a browser's F11, a window sent to another monitor.
/// (That another window came to the front, opened or closed is `wins::watch`'s to say.) False if
/// Windows refused. The same notices say which windows ask for the user: that goes to `wins::watch`'s.
///
/// Call it once, from the thread with the message loop. `changed` must post a message and nothing
/// else, as `wins::watch`'s.
// ponytail: the window stays for the life of the process.
pub fn watch(changed: fn()) -> bool {
    unsafe {
        let Ok(module) = GetModuleHandleW(None) else { return false };
        let name = w!("lumbak2-shellhook");
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(told), hInstance: module.into(), lpszClassName: name, ..Default::default() });
        // Never shown, and top-level: Windows tells no other kind.
        let Ok(h) = CreateWindowExW(WS_EX_TOOLWINDOW, name, w!("lumbak"), WS_POPUP, 0, 0, 0, 0, None, None, Some(module.into()), None) else { return false };
        CHANGED.set(Some(changed));
        SHELLHOOK.set(RegisterWindowMessageW(w!("SHELLHOOK")));
        RegisterShellHookWindow(h).as_bool()
    }
}

static REORDERED: OnceLock<fn()> = OnceLock::new();

/// Call `changed` when the windows of the desktop change their order. Once, from the thread with the message loop;
/// `changed` must only leave word, as `watch`'s. False if Windows refused.
pub fn watch_order(changed: fn()) -> bool {
    unsafe extern "system" fn heard(_: HWINEVENTHOOK, _: u32, h: HWND, _: i32, _: i32, _: u32, _: u32) {
        // (Lists and the like tell of their own insides too.)
        if let Some(changed) = REORDERED.get().filter(|_| h == unsafe { GetDesktopWindow() }) {
            changed();
        }
    }
    _ = REORDERED.set(changed);
    !unsafe { SetWinEventHook(EVENT_OBJECT_REORDER, EVENT_OBJECT_REORDER, None, Some(heard), 0, 0, WINEVENT_OUTOFCONTEXT) }.is_invalid()
}

unsafe extern "system" fn told(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // The HSHELL_* codes. The last two are not documented (since Windows 8).
    const REPLACED: usize = 13;
    const MONITOR_CHANGED: usize = 16;
    const FULLSCREEN_ENTER: usize = 0x35;
    const FULLSCREEN_EXIT: usize = 0x36;
    const FLASH: usize = 0x8006;
    if msg == WM_CLOSE {
        return LRESULT(0); // (from a program that closes all it finds)
    }
    if msg != SHELLHOOK.get() || msg == 0 {
        return unsafe { DefWindowProcW(h, msg, w, l) };
    }
    if w.0 == FLASH {
        crate::wins::asked(l.0);
    }
    if let (REPLACED | MONITOR_CHANGED | FULLSCREEN_ENTER | FULLSCREEN_EXIT, Some(changed)) = (w.0, CHANGED.get()) {
        changed();
    }
    LRESULT(0)
}

// ---- pure: nothing below needs Windows

/// A window on the monitor asked about.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    /// It has a button on a taskbar. (A dialog, a note over the rest hasn't.)
    app: bool,
    topmost: bool,
    /// Its app says it is never full-screen (Windows' own mark, "NonRudeHWND").
    never: bool,
    /// Maximised, with a frame.
    maximised: bool,
    /// It covers the whole monitor.
    covers: bool,
}

/// Whether a full-screen app has the monitor, given the app there with the keyboard (none if it is
/// elsewhere) and the windows on it, the front-most first.
fn taken(focused: Option<Seen>, mut windows: impl Iterator<Item = Seen>) -> bool {
    // What floats over the rest (a dialog, picture in picture, a counter of frames) counts only when it
    // covers the monitor itself (a slide show, a player): what is under it decides otherwise.
    let front = focused.or_else(|| windows.find(|w| !w.never && ((w.app && !w.topmost) || w.covers)));
    // One maximised with its frame is never full-screen, though its borders spill past the monitor and
    // it fills it where there is no strip.
    front.is_some_and(|w| w.covers && !w.maximised && !w.never)
}

/// Whether a window covers all of monitor `m`. One with a title bar only by what is `inside` its frame,
/// or when it is the monitor exactly: one just dragged to fill the screen spills its unseen borders
/// past it, and a game that keeps its frame puts it outside, or is the monitor to the px.
fn covers(m: RECT, whole: RECT, titled: bool, inside: impl FnOnce() -> Option<RECT>) -> bool {
    let fills = |r: RECT| r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom;
    fills(whole) && (!titled || whole == m || inside().is_some_and(fills))
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP: Seen = Seen { app: true, topmost: false, never: false, maximised: false, covers: false };
    const GAME: Seen = Seen { covers: true, ..APP };
    const M: RECT = RECT { left: 1920, top: 0, right: 3840, bottom: 1080 };

    fn on(focused: Option<Seen>, windows: &[Seen]) -> bool {
        taken(focused, windows.iter().copied())
    }

    #[test]
    fn a_game_with_the_keyboard_has_it() {
        assert!(on(Some(GAME), &[]));
    }

    #[test]
    fn a_game_goes_on_having_it_while_the_keyboard_is_elsewhere() {
        assert!(on(None, &[GAME, APP]));
    }

    #[test]
    fn another_app_brought_to_the_front_ends_it_though_the_game_stays_on_top() {
        assert!(!on(Some(APP), &[Seen { topmost: true, ..GAME }, APP]));
    }

    #[test]
    fn a_window_over_the_game_ends_it() {
        assert!(!on(None, &[APP, GAME]));
    }

    #[test]
    fn what_floats_over_the_game_does_not() {
        let dialog = Seen { app: false, ..APP };
        let note = Seen { topmost: true, ..APP };
        assert!(on(None, &[dialog, note, GAME]));
    }

    #[test]
    fn a_slide_show_has_it_though_it_has_no_button() {
        assert!(on(None, &[Seen { app: false, ..GAME }, APP]));
    }

    #[test]
    fn a_maximised_window_never_has_it() {
        assert!(!on(Some(Seen { maximised: true, ..GAME }), &[]));
        assert!(!on(None, &[Seen { maximised: true, ..GAME }]));
    }

    #[test]
    fn nor_one_that_says_it_never_is() {
        let marked = Seen { never: true, ..GAME };
        assert!(!on(Some(marked), &[GAME]));
        assert!(on(None, &[marked, GAME])); // it only doesn't count
    }

    #[test]
    fn nor_an_empty_desktop() {
        assert!(!on(None, &[]));
    }

    #[test]
    fn a_window_without_a_title_covers_by_its_box() {
        assert!(covers(M, M, false, || None));
        assert!(!covers(M, RECT { bottom: 1079, ..M }, false, || None));
    }

    #[test]
    fn one_dragged_to_fill_the_screen_does_not_cover_it() {
        let spilt = RECT { left: M.left - 8, top: M.top, right: M.right + 8, bottom: M.bottom + 8 };
        assert!(!covers(M, spilt, true, || Some(RECT { top: 31, ..M })));
    }

    #[test]
    fn a_game_with_its_title_off_the_screen_covers_it() {
        assert!(covers(M, RECT { top: -31, ..M }, true, || Some(M)));
        assert!(covers(M, M, true, || Some(RECT { top: 31, ..M }))); // or that is the monitor exactly
    }
}
