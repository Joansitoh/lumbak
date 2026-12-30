//! What Windows says and does for `lumbak_core::resume`: which session this is, where a window is and whether it can be
//! opened as it was, and a window put back in its place.
use crate::install::full;
use crate::wins::{area, in_apps_folder, monitor_of, monitors, pid_of};
use lumbak_core::resume::{Place, put};
use std::path::Path;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromRect, MonitorFromWindow};
use windows::Win32::System::RemoteDesktop::{WTS_CURRENT_SESSION, WTSFreeMemory, WTSINFOW, WTSQuerySessionInformationW, WTSSessionInfo};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetSystemMetrics, GetWindowLongPtrW, GetWindowPlacement, GetWindowRect, IsIconic, IsZoomed, SHOW_WINDOW_CMD, SM_SHUTTINGDOWN, SW_SHOWMAXIMIZED, SW_SHOWMINNOACTIVE,
    SW_SHOWNOACTIVATE, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPlacement, SetWindowPos, ShowWindowAsync, WINDOWPLACEMENT, WPF_ASYNCWINDOWPLACEMENT,
    WPF_RESTORETOMAXIMIZED, WS_THICKFRAME,
};
use windows::core::{Owned, PWSTR};

/// What tells this session from the others: when the user signed in to it, by Windows' clock. Another each time, also when a
/// shutdown only put the kernel to sleep (fast startup); and the same if the screen is locked, or lumbak starts again.
pub fn session() -> Option<i64> {
    let (mut said, mut size) = (PWSTR::null(), 0);
    unsafe {
        WTSQuerySessionInformationW(None, WTS_CURRENT_SESSION, WTSSessionInfo, &mut said, &mut size).ok()?;
        let since = (size as usize >= size_of::<WTSINFOW>()).then(|| said.0.cast::<WTSINFOW>().read_unaligned().LogonTime);
        WTSFreeMemory(said.0.cast());
        since.filter(|at| *at != 0)
    }
}

/// The session has begun to end.
pub fn ending() -> bool {
    unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) != 0 }
}

/// Where a window is.
pub fn place(hwnd: isize) -> Option<Place> {
    let h = HWND(hwnd as _);
    unsafe {
        let on = monitor_of(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST))?;
        let (minimised, zoomed) = (IsIconic(h).as_bool(), IsZoomed(h).as_bool());
        if !minimised && !zoomed {
            // (As it is seen: at a side of the screen too, where Windows keeps another box to go back to.)
            let mut r = RECT::default();
            GetWindowRect(h, &mut r).ok()?;
            return Some(Place { area: area(r), maximised: false, minimised, monitor: on.all, dpi: on.dpi });
        }
        let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        GetWindowPlacement(h, &mut p).ok()?;
        // Windows counts this box from what the taskbars leave free.
        let (dx, dy, r) = (on.work.left - on.all.left, on.work.top - on.all.top, p.rcNormalPosition);
        let area = area(RECT { left: r.left + dx, top: r.top + dy, right: r.right + dx, bottom: r.bottom + dy });
        Some(Place { area, maximised: zoomed || p.flags.contains(WPF_RESTORETOMAXIMIZED), minimised, monitor: on.all, dpi: on.dpi })
    }
}

/// Its program runs as administrator, or Windows won't say: it isn't one to open again by ourselves.
pub fn raised(hwnd: isize) -> bool {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid_of(HWND(hwnd as _)));
        process.map(|p| Owned::new(p)).ok().and_then(|p| full(*p)).unwrap_or(true)
    }
}

/// That app is still in this PC. Asks the shell, and the disk: not for the loop.
pub fn exists(id: &str) -> bool {
    if id.starts_with("shell:") { in_apps_folder(id) } else { Path::new(id).is_file() }
}

/// That window goes where it was, or as near as the monitors there are now allow. It is asked and not waited for, and it
/// doesn't take the keyboard.
// ponytail: but to be maximised a window has to be activated: one whose app the user left while it opened may come
// forward, if Windows lets it.
pub fn put_back(hwnd: isize, at: &Place) {
    let h = HWND(hwnd as _);
    let Some(to) = put(at, &monitors()) else { return };
    // (There already, it isn't touched: to be maximised again would bring it forward.)
    if place(hwnd).is_some_and(|is| (is.maximised, is.minimised, is.area) == (at.maximised, at.minimised, to)) {
        return;
    }
    unsafe {
        let show = match at {
            Place { minimised: true, .. } => SW_SHOWMINNOACTIVE,
            Place { maximised: true, .. } => SW_SHOWMAXIMIZED,
            _ => SW_SHOWNOACTIVATE,
        };
        let resizes = GetWindowLongPtrW(h, GWL_STYLE) as u32 & WS_THICKFRAME.0 != 0;
        if resizes {
            let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            if GetWindowPlacement(h, &mut p).is_err() {
                return;
            }
            let r = RECT { left: to.left, top: to.top, right: to.right, bottom: to.bottom };
            let on = MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST);
            let (dx, dy) = monitor_of(on).map_or((0, 0), |m| (m.work.left - m.all.left, m.work.top - m.all.top));
            p.flags = WPF_ASYNCWINDOWPLACEMENT;
            if at.maximised && at.minimised {
                p.flags |= WPF_RESTORETOMAXIMIZED;
            }
            p.rcNormalPosition = RECT { left: r.left - dx, top: r.top - dy, right: r.right - dx, bottom: r.bottom - dy };
            // One that opens maximised on another monitor stays on it unless it is first given back its size.
            if at.maximised && IsZoomed(h).as_bool() && MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) != on {
                p.showCmd = SW_SHOWNOACTIVATE.0 as u32;
                _ = SetWindowPlacement(h, &p);
            }
            p.showCmd = show.0 as u32;
            _ = SetWindowPlacement(h, &p);
        } else if at.minimised {
            _ = ShowWindowAsync(h, SHOW_WINDOW_CMD(show.0));
        }
        if at.minimised || at.maximised && resizes {
            return;
        }
        // (Twice, as `wins::drop_at` does: an app that hears that its monitor's scale is another resizes its window by itself.)
        let keeps = if resizes { Default::default() } else { SWP_NOSIZE };
        for _ in 0..2 {
            _ = SetWindowPos(h, None, to.left, to.top, to.right - to.left, to.bottom - to.top, keeps | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{CW_USEDEFAULT, CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_OVERLAPPEDWINDOW};
    use windows::core::w;

    #[test]
    fn a_session_is_told_and_is_always_the_same() {
        let now = session();
        assert!(now.is_some() && now == session());
    }

    /// (A window of the test's that is never shown.)
    #[test]
    fn a_window_goes_to_a_place_and_is_found_there() {
        let h = unsafe { CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), None, WS_OVERLAPPEDWINDOW, CW_USEDEFAULT, 0, 500, 400, None, None, None, None) }.unwrap();
        let hwnd = h.0 as isize;
        let was = place(hwnd).unwrap();
        assert!(!was.maximised && !was.minimised && was.dpi >= 48);
        // (Only moved: putting it back would show it.)
        assert_eq!(put(&was, &monitors()), Some(was.area));
        assert!(!raised(hwnd) || crate::install::elevated());
        unsafe { DestroyWindow(h) }.unwrap();
        assert!(raised(hwnd), "nobody's window: not one to open");
    }

    #[test]
    fn what_is_not_there_does_not_exist() {
        assert!(!exists("C:\\Made up\\nothing.exe") && !exists("shell:AppsFolder\\Made.Up_nothing!App"));
    }
}
