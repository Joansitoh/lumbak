//! Hide the Windows taskbar while the dock runs and always put it back.
//! We only flip auto-hide and window visibility; Windows files and the registry are untouched.

use std::collections::BTreeMap;
use std::{fs, path::PathBuf, sync::Mutex};
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::UI::Shell::{
    ABE_BOTTOM, ABE_TOP, ABM_GETSTATE, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, ABM_SETSTATE,
    ABS_ALWAYSONTOP, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_OBJECT_SHOW, FindWindowExW, GetWindowThreadProcessId, IsWindowVisible, OBJID_WINDOW, SW_HIDE, SW_SHOW,
    ShowWindow, WINEVENT_OUTOFCONTEXT, WM_USER,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::core::w;

/// True while we own the taskbar. Guards hide/show against the watcher thread.
static HIDDEN: Mutex<bool> = Mutex::new(false);

/// The user's original auto-hide state lives on disk so a crash or kill can still restore it.
fn state_file() -> PathBuf {
    std::env::temp_dir().join("lumbak-taskbar-state")
}

/// Explorer's real taskbar. Our tray (tray.rs) registers a window of the same class,
/// so skip anything that belongs to this process.
pub fn explorer_tray() -> Option<HWND> {
    let mut prev = None;
    unsafe {
        while let Ok(h) = FindWindowExW(None, prev, w!("Shell_TrayWnd"), None) {
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            if pid != GetCurrentProcessId() {
                return Some(h);
            }
            prev = Some(h);
        }
    }
    None
}

/// Main taskbar plus one secondary taskbar per extra monitor.
fn taskbars() -> Vec<HWND> {
    let mut out: Vec<HWND> = explorer_tray().into_iter().collect();
    unsafe {
        let mut prev = None;
        while let Ok(h) = FindWindowExW(None, prev, w!("Shell_SecondaryTrayWnd"), None) {
            out.push(h);
            prev = Some(h);
        }
    }
    out
}

fn appbar(msg: u32, state: u32) -> u32 {
    let mut data = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: taskbars().first().copied().unwrap_or_default(),
        lParam: LPARAM(state as isize),
        ..Default::default()
    };
    unsafe { SHAppBarMessage(msg, &mut data) as u32 }
}

fn show_all(cmd: windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD) {
    for h in taskbars() {
        // Only touch it when needed so Explorer doesn't flicker.
        if unsafe { IsWindowVisible(h).as_bool() } != (cmd == SW_SHOW) {
            unsafe { _ = ShowWindow(h, cmd) };
        }
    }
}

pub fn hide() {
    let mut hidden = HIDDEN.lock().unwrap();
    if *hidden {
        return;
    }
    // A leftover file means a previous run died: keep its saved state, it's the real original.
    if !state_file().exists() {
        _ = fs::write(state_file(), appbar(ABM_GETSTATE, 0).to_string());
    }
    // Auto-hide frees the work area so maximized windows reach the bottom edge.
    appbar(ABM_SETSTATE, ABS_AUTOHIDE);
    show_all(SW_HIDE);
    *hidden = true;

    // Explorer re-shows the taskbar on hover at the screen edge and on the Win key:
    // hide it the instant it appears. Runs on this (main, message-pumping) thread, which must be
    // the one that calls `hide`.
    unsafe {
        SetWinEventHook(
            EVENT_OBJECT_SHOW,
            EVENT_OBJECT_SHOW,
            None,
            Some(on_show),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
    }
}

/// Explorer (re)started ("TaskbarCreated"): hide its new taskbars. Its appbar list is gone too:
/// the caller registers its docks again (`unreserve` + `reserve`).
pub fn explorer_restarted() {
    crate::shell::tray::raise(); // its new Shell_TrayWnd may sit above ours
    if HIDDEN.try_lock().is_ok_and(|h| *h) {
        show_all(SW_HIDE);
    }
}

unsafe extern "system" fn on_show(
    _: HWINEVENTHOOK,
    _: u32,
    hwnd: HWND,
    id_object: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    // try_lock: hide()/restore() hold HIDDEN while they show or hide the taskbars, and this event
    // can arrive on this same thread during that (out-of-context hooks run while it waits on
    // Explorer). Waiting there would deadlock the dock; skipping is right (restore wants it shown,
    // hide is hiding it anyway).
    if id_object == OBJID_WINDOW.0 && HIDDEN.try_lock().is_ok_and(|h| *h) && taskbars().contains(&hwnd) {
        unsafe { _ = ShowWindow(hwnd, SW_HIDE) };
    }
}

/// Message Explorer sends a dock's window about its appbar (wParam = ABN_*), e.g.
/// ABN_FULLSCREENAPP (lParam != 0: a fullscreen app opened on that monitor).
pub const APPBAR_MSG: u32 = WM_USER + 1;

/// Docks registered as AppBars (one per monitor), by HWND, with their current strip.
static BARS: Mutex<BTreeMap<isize, (bool, i32)>> = Mutex::new(BTreeMap::new());

fn dock_bar(dock: HWND, monitor: RECT, at_top: bool, thickness: i32) -> APPBARDATA {
    APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: dock,
        uCallbackMessage: APPBAR_MSG,
        uEdge: if at_top { ABE_TOP } else { ABE_BOTTOM },
        rc: if at_top {
            RECT { bottom: monitor.top + thickness, ..monitor }
        } else {
            RECT { top: monitor.bottom - thickness, ..monitor }
        },
        ..Default::default()
    }
}

/// Register the dock as an AppBar on the top or bottom edge so maximized windows stop at it,
/// like they do with the real taskbar. `thickness` = reserved strip height in px.
pub fn reserve(dock: HWND, monitor: RECT, at_top: bool, thickness: i32) {
    let mut bars = BARS.lock().unwrap();
    let last = bars.insert(dock.0 as isize, (at_top, thickness));
    let first = last.is_none();
    let changed = last != Some((at_top, thickness));
    let mut data = dock_bar(dock, monitor, at_top, thickness);
    crate::shell::tray::bypass(|| unsafe {
        // Explorer ignores a SETPOS that changes an appbar's size or edge: re-register it.
        if !first && changed {
            SHAppBarMessage(ABM_REMOVE, &mut data);
        }
        if first || changed {
            SHAppBarMessage(ABM_NEW, &mut data);
        }
        SHAppBarMessage(ABM_QUERYPOS, &mut data);
        if at_top {
            data.rc.bottom = data.rc.top + thickness;
        } else {
            data.rc.top = data.rc.bottom - thickness;
        }
        SHAppBarMessage(ABM_SETPOS, &mut data);
    });
}

/// The strip a dock reserved: (at the top, thickness px), or None when it reserves none.
pub fn strip(dock: HWND) -> Option<(bool, i32)> {
    BARS.lock().ok()?.get(&(dock.0 as isize)).copied()
}

/// Drop one dock's appbar (its window is going away, or Explorer restarted and it re-registers).
pub fn unreserve(dock: HWND) {
    if BARS.lock().unwrap().remove(&(dock.0 as isize)).is_some() {
        let mut data = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: dock, ..Default::default() };
        crate::shell::tray::bypass(|| unsafe { SHAppBarMessage(ABM_REMOVE, &mut data) });
    }
}

/// Safe to call any number of times: exit, panic, `--restore-taskbar`.
pub fn restore() {
    let bars = BARS.lock().map(|mut b| std::mem::take(&mut *b)).unwrap_or_default();
    for dock in bars.into_keys() {
        let mut data = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: HWND(dock as _), ..Default::default() };
        crate::shell::tray::bypass(|| unsafe { SHAppBarMessage(ABM_REMOVE, &mut data) });
    }
    let Ok(mut hidden) = HIDDEN.lock() else { return };
    let state = fs::read_to_string(state_file())
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(ABS_ALWAYSONTOP); // Windows default when nothing was saved
    appbar(ABM_SETSTATE, state);
    show_all(SW_SHOW);
    _ = fs::remove_file(state_file());
    *hidden = false;
}
