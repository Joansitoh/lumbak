//! Hide the Windows taskbar while lumbak runs and always put it back.
//! We only flip auto-hide and window visibility, register app bars and, where Explorer doesn't, set
//! work areas; Windows files and the registry are untouched.
//!
//! **What must be put back is on disk before it is changed** (`taskbar.txt` in the folder the app
//! gives). The rule everything here follows: Explorer's taskbar is hidden only while that file is
//! there, and the file goes only once the taskbar is back. Whoever finds it can put things right:
//! this process on its way out (`restore`), the guard process (`guard`), the next start (`hide`
//! keeps what it says), or `--restore`, even with lumbak running (which then stops hiding).
//!
//! **Who may wait on Explorer**, for good if it hangs: `hide`, `restore`, `session_end`,
//! `sync_explorer`, `end_display_change`, `keep_work_areas`, `reserve`, `unreserve`. The app calls
//! them from its `taskbar` thread, and the ones on the way out inside `within`. `spawn_guard` waits
//! for a process to start: that thread too. The rest answers at once: `explorer_tray`,
//! `begin_display_change`, `strip`, `strip_of`, `on_a_monitor`.

mod state;
pub use state::*;
mod guard;
pub use guard::*;
mod strips;
pub use strips::*;

use lumbak_core::held;
use lumbak_core::line_up::LineUp;
use lumbak_core::edge::Edge;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::{self, ErrorKind, Write as _};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};
use std::{fs, thread};
use windows::Win32::Foundation::{COLORREF, HANDLE, HWND, LPARAM, RECT, WAIT_ABANDONED, WAIT_OBJECT_0};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL, MONITORINFO, MonitorFromRect, MonitorFromWindow,
};
use windows::Win32::System::Threading::{
    CREATE_BREAKAWAY_FROM_JOB, CreateMutexW, DETACHED_PROCESS, GetExitCodeProcess, INFINITE, OpenProcess,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, ReleaseMutex, WaitForSingleObject,
};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
use windows::Win32::UI::Shell::{
    ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_GETSTATE, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, ABM_SETSTATE,
    ABS_ALWAYSONTOP, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, EVENT_OBJECT_SHOW, FindWindowExW, GWL_EXSTYLE, GetLayeredWindowAttributes, GetMessageW, GetShellWindow,
    GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible, LWA_ALPHA, MSG, OBJID_WINDOW,
    SPI_SETWORKAREA, SPIF_SENDCHANGE, SW_SHOW, SWP_HIDEWINDOW, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
    SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos, ShowWindow, SystemParametersInfoW, WINEVENT_OUTOFCONTEXT,
    WM_USER, WS_EX_LAYERED,
};
use windows::core::{Owned, PCWSTR, w};

// ---------------------------------------------------------------------------------------------
// The state file
// ---------------------------------------------------------------------------------------------

/// Explorer's real taskbar. Our tray registers a window of the same class, and so may another
/// taskbar program: the one of the process that has the desktop, or else the first that isn't ours.
pub fn explorer_tray() -> Option<HWND> {
    let pid_of = |h: HWND| {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
        pid
    };
    let shell = pid_of(unsafe { GetShellWindow() });
    let (mut prev, mut other) = (None, None);
    while let Ok(h) = unsafe { FindWindowExW(None, prev, w!("Shell_TrayWnd"), None) } {
        let pid = pid_of(h);
        if pid != std::process::id() {
            if pid == shell {
                return Some(h);
            }
            other = other.or(Some(h));
        }
        prev = Some(h);
    }
    other
}

/// The desktop is another program's, and Explorer makes no taskbar: there is none to wait for, and the bar's room and the tray are ours
/// to give. (While Explorer starts, at sign-in, nobody has the desktop.)
fn another_shell() -> bool {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(GetShellWindow(), Some(&mut pid)) };
    pid != 0 && crate::wins::process_exe(pid).is_some_and(|exe| !of_explorer(&exe))
}

fn of_explorer(exe: &str) -> bool {
    exe.rsplit('\\').next().is_some_and(|name| name.eq_ignore_ascii_case("explorer.exe"))
}

/// Main taskbar plus one secondary taskbar per extra monitor.
pub(crate) fn taskbars() -> Vec<HWND> {
    let mut out: Vec<HWND> = explorer_tray().into_iter().collect();
    let mut prev = None;
    while let Ok(h) = unsafe { FindWindowExW(None, prev, w!("Shell_SecondaryTrayWnd"), None) } {
        out.push(h);
        prev = Some(h);
    }
    out
}

/// How to run something with our own tray window out of FindWindow's way.
static BYPASS: OnceLock<fn(&mut dyn FnMut())> = OnceLock::new();

/// Once our own `Shell_TrayWnd` exists, whoever owns it says how to get it out of the way:
/// SHAppBarMessage goes to the first "Shell_TrayWnd" it finds, and through a forwarder Explorer
/// mishandles appbar size/edge changes (the reserved strip stops updating). `f` must run what it is
/// given, once, also after that window is gone. Never called inside itself.
pub fn set_bypass(f: fn(&mut dyn FnMut())) {
    _ = BYPASS.set(f);
}

fn bypass(mut f: impl FnMut()) {
    match BYPASS.get() {
        Some(around) => around(&mut f),
        None => f(),
    }
}

/// A message about the taskbar itself. Inside `bypass`.
fn appbar(msg: u32, state: u32) -> u32 {
    let mut data = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: explorer_tray().unwrap_or_default(),
        lParam: LPARAM(state as isize),
        ..Default::default()
    };
    unsafe { SHAppBarMessage(msg, &mut data) as u32 }
}

fn autohide_now() -> u32 {
    let mut now = 0;
    bypass(|| now = appbar(ABM_GETSTATE, 0));
    now
}

/// The auto-hide to put back: what was `left` written down by one that died, or what Explorer says `now` (None: it isn't there).
fn before(left: Option<u32>, now: Option<u32>) -> u32 {
    left.filter(|&left| left != UNSEEN).or(now).unwrap_or(UNSEEN)
}

/// Give the taskbar this auto-hide state; whether an Explorer was there to take it.
fn set_autohide(state: u32) -> bool {
    let tray = explorer_tray();
    let mut now = 0;
    bypass(|| {
        appbar(ABM_SETSTATE, state);
        now = appbar(ABM_GETSTATE, 0);
    });
    tray.is_some() && explorer_tray() == tray && now & ABS_AUTOHIDE == state & ABS_AUTOHIDE
}

fn monitor_info(m: windows::Win32::Graphics::Gdi::HMONITOR) -> Option<MONITORINFO> {
    let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(m, &mut mi) }.as_bool().then_some(mi)
}

/// Hide a taskbar, where auto-hide parks it, 2 px left on screen at its edge. Explorer shows it
/// again on every work-area or appbar change, and a secondary taskbar came back in full, over the
/// bar, until our hide got through (Explorer busy: up to 200 ms). Parked, a show has nothing to
/// show; Explorer lays it out again itself when auto-hide is turned off (`restore`).
fn tuck(h: HWND) {
    unsafe {
        let mut rc = RECT::default();
        if GetWindowRect(h, &mut rc).is_err() {
            return;
        }
        let Some(mi) = monitor_info(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST)) else { return };
        // ponytail: top and bottom only, the edges Windows 11 puts its taskbar at.
        let (mut y, outside) = parking_area(rc, mi.rcMonitor);
        // A monitor above or below this one can occupy the "off-screen" strip. Moving
        // Explorer there would make MonitorFromWindow pick that other monitor next time.
        if on_a_monitor(outside) {
            y = rc.top;
        }
        if rc.top != y || IsWindowVisible(h).as_bool() {
            _ = SetWindowPos(h, None, rc.left, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_HIDEWINDOW);
        }
    }
}

/// Some monitor shows part of `r`.
pub fn on_a_monitor(r: RECT) -> bool {
    !unsafe { MonitorFromRect(&r, MONITOR_DEFAULTTONULL) }.is_invalid()
}

fn parking_area(rc: RECT, m: RECT) -> (i32, RECT) {
    let height = rc.bottom - rc.top;
    if rc.top + rc.bottom > m.top + m.bottom {
        let y = m.bottom - 2;
        (y, RECT { top: m.bottom, bottom: y + height, ..rc })
    } else {
        let y = m.top + 2 - height;
        (y, RECT { top: y, bottom: m.top, ..rc })
    }
}

/// Until when Windows' taskbars are see-through (`veil`).
static VEIL: Mutex<Option<Instant>> = Mutex::new(None);

/// About to move a reserved strip: Explorer answers by showing its taskbar again and again for
/// about a second, a secondary one sliding up whole over the bar before `tuck` gets through. See-
/// through meanwhile, there's nothing to see. Only for a moment: were lumbak killed, a taskbar left
/// like that would be there and not show, until the guard gets to it.
fn veil() {
    if !owned() {
        return;
    }
    let running = held(&VEIL).replace(Instant::now() + Duration::from_secs(3)).is_some();
    see_through_all(true);
    if !owned() {
        // `restore` went by on another thread (a panic's hook): it may have cleared them before we were done.
        see_through_all(false);
    }
    if running {
        return; // its thread waits the new time
    }
    let wait = lumbak_core::aside::begin("veil", || {
        loop {
            let mut until = held(&VEIL);
            let Some(left) = until.map(|t| t.saturating_duration_since(Instant::now())) else { return };
            if left.is_zero() {
                *until = None;
                break;
            }
            drop(until);
            thread::sleep(left);
        }
        see_through_all(false);
    });
    if wait.is_err() {
        *held(&VEIL) = None;
        see_through_all(false);
    }
}

fn see_through_all(on: bool) {
    for h in taskbars() {
        see_through(h, on);
    }
}

/// One already layered isn't ours to touch (another tool's), unless it's fully see-through: `veil`'s.
fn see_through(h: HWND, on: bool) {
    unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
        let bit = WS_EX_LAYERED.0 as isize;
        let mut alpha = 255u8;
        if on && ex & bit == 0 {
            SetWindowLongPtrW(h, GWL_EXSTYLE, ex | bit);
            _ = SetLayeredWindowAttributes(h, COLORREF(0), 0, LWA_ALPHA);
        } else if !on
            && ex & bit != 0
            && GetLayeredWindowAttributes(h, None, Some(&mut alpha), None).is_ok()
            && alpha == 0
        {
            _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
            SetWindowLongPtrW(h, GWL_EXSTYLE, ex & !bit);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Taking it and giving it back
// ---------------------------------------------------------------------------------------------

/// Take the taskbar's place. `Err`: nothing was hidden, because what must be put back couldn't be
/// written down in `state_dir`, or there is no Explorer taskbar yet (ask again on `TaskbarCreated`).
/// Again does nothing. Under another shell nothing is hidden, and the strips are ours to keep free
/// (`keep_work_areas`); should Explorer make its taskbar later, `sync_explorer` hides it.
pub fn hide(state_dir: &Path) -> io::Result<()> {
    let _turn = Turn::take(TURN, Duration::from_secs(10)).ok_or(ErrorKind::TimedOut)?;
    if owned() {
        return Ok(());
    }
    let explorer = explorer_tray().is_some();
    if !explorer && !another_shell() {
        return Err(io::Error::new(ErrorKind::NotFound, "Explorer has no taskbar"));
    }
    // A leftover file means a previous run died: keep its saved state, it's the real original (what
    // Explorer says now is ours). Its strips, though, went with its windows.
    let left = match read_state(state_dir) {
        Ok(None) => None,
        left => Some(left.ok().flatten().unwrap_or_default()),
    };
    if let Some(left) = &left {
        release(&left.bars, &left.work);
    }
    let autohide = before(left.map(|left| left.autohide), explorer.then(autohide_now));
    let state = State { owner: std::process::id(), autohide, bars: Vec::new(), work: Vec::new() };
    write_state(state_dir, &state)?;
    *held(&LIVE) = Some((state_dir.to_path_buf(), state));
    watch();
    // Auto-hide frees the work area so maximized windows reach the bottom edge.
    set_autohide(ABS_AUTOHIDE);
    taskbars().into_iter().for_each(tuck);
    Ok(())
}

/// Explorer re-shows the taskbar on hover at the screen edge, on the Win key and after every
/// display change: hide it the instant it appears. On a thread of its own that only pumps this
/// hook: on a busy one its events would wait, and the taskbar stay on screen meanwhile.
fn watch() {
    static HOOK: std::sync::Once = std::sync::Once::new();
    HOOK.call_once(|| {
        _ = lumbak_core::aside::begin("taskbar watch", || unsafe {
            SetWinEventHook(EVENT_OBJECT_SHOW, EVENT_OBJECT_SHOW, None, Some(on_show), 0, 0, WINEVENT_OUTOFCONTEXT);
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() {
                DispatchMessageW(&m);
            }
        });
    });
}

unsafe extern "system" fn on_show(_: HWINEVENTHOOK, _: u32, hwnd: HWND, id_object: i32, _: i32, _: u32, _: u32) {
    if id_object != OBJID_WINDOW.0 || !taskbars().contains(&hwnd) {
        return;
    }
    // Wait for a hide or a restore under way, here or in another process, and only then ask whether
    // the taskbar is still ours: after a restore it isn't. Nobody waits on this thread.
    if let Some(_turn) = Turn::take(TURN, Duration::from_secs(5))
        && owned()
    {
        tuck(hwnd);
    }
}

/// The displays changed or `TaskbarCreated` arrived. `recreated`: `explorer_tray()` is another window
/// than before (the message alone is also sent on DPI changes). A recreated tray may have lost the
/// appbars. Forget registrations locally: removing them from the new Explorer would release working
/// strips during a DPI change. The app reserves again afterwards, and puts its own tray window back
/// in front: Explorer's new one may sit above it.
pub fn sync_explorer(recreated: bool) {
    if !owned() {
        return;
    }
    if recreated {
        held(&BARS).clear();
        if explorer_tray().is_some() {
            let now = autohide_now();
            // (The first one it makes, under another shell until now.)
            record(|s| s.autohide = before(Some(s.autohide), Some(now)));
            if now & ABS_AUTOHIDE == 0 {
                bypass(|| _ = appbar(ABM_SETSTATE, ABS_AUTOHIDE));
            }
        }
    }
    if let Some(_turn) = Turn::take(TURN, Duration::from_secs(5))
        && owned()
    {
        taskbars().into_iter().for_each(tuck);
    }
}

/// Give the taskbar back, from the state file. Any number of times, from any thread or process:
/// exit, panic hook, `--restore`. False: not all of it (no Explorer right now, or another thread is
/// stuck halfway); the file stays, for the guard or the next start.
///
/// From a panic hook: our own locks are waited for half a second each at most, so a panic while
/// holding one doesn't hang. What can't be made safe is Explorer never answering: call it inside
/// `within`, and end the process anyway. Our own tray window goes first (`set_bypass` has a lock too).
///
/// Shows Explorer's taskbars even with no state file (someone asked for them), but then leaves
/// auto-hide alone. So not on the way out of a run that never called `hide`.
pub fn restore(state_dir: &Path) -> bool {
    put_back(state_dir, None)
}

/// `restore`; for the guard of process `guards`, only what that process left behind.
fn put_back(dir: &Path, guards: Option<u32>) -> bool {
    // First: from here on `on_show` and `veil` leave the taskbars alone.
    let live = grab(&LIVE).and_then(|mut l| l.take()).map(|(_, s)| s);
    let mut bars: Vec<isize> = grab(&BARS).map(|mut b| std::mem::take(&mut *b).into_keys().collect()).unwrap_or_default();
    if let Some(mut w) = grab(&WORK) {
        w.clear();
    }
    if let Some(mut until) = grab(&VEIL) {
        *until = None;
    }

    let turn = Turn::take(TURN, Duration::from_secs(2));
    let saved = read_state(dir);
    if let Some(pid) = guards {
        if !left_by(&saved, pid) {
            return true;
        }
        if turn.is_none() {
            return false;
        }
    }
    // (Under another shell there never was a taskbar to put back: only the work areas.)
    let unseen = matches!(&saved, Ok(Some(s)) if s.autohide == UNSEEN);
    if !unseen && explorer_tray().is_none() {
        return false;
    }
    // Work areas are compared in real pixels, whatever process this runs in.
    let dpi = unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let state = match saved {
        Ok(Some(s)) => Some(s),
        Ok(None) => live,
        Err(_) => Some(live.unwrap_or_default()),
    };
    if let Some(s) = &state {
        bars.extend(&s.bars);
        bars.line_up();
        bars.dedup();
    }
    release(&bars, state.as_ref().map_or(&[], |s| &s.work));
    see_through_all(false);
    let back = unseen || state.is_none_or(|s| set_autohide(s.autohide));
    for h in taskbars() {
        // Only touch it when needed so Explorer doesn't flicker.
        if !unsafe { IsWindowVisible(h).as_bool() } {
            unsafe { _ = ShowWindow(h, SW_SHOW) };
        }
    }
    unsafe { SetThreadDpiAwarenessContext(dpi) };
    crate::calls::give_back();
    // Without the turn, whoever has it may hide them again after us: the file stays.
    turn.is_some() && back && remove_state(dir)
}

/// Whether process `pid`'s guard has something to do. A file that can't be read is taken for its own:
/// showing a taskbar too many beats leaving none.
fn left_by(saved: &io::Result<Option<State>>, pid: u32) -> bool {
    match saved {
        Ok(None) => false,
        Ok(Some(s)) => s.owner == pid,
        Err(_) => true,
    }
}

/// Take our app bars off Explorer's list and give work areas we set their strip back (Explorer's own
/// taskbar, shown again after this, takes its room on its own).
fn release(bars: &[isize], work: &[Forced]) {
    if !bars.is_empty() {
        bypass(|| {
            for &b in bars {
                let mut data = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: HWND(b as _), ..Default::default() };
                unsafe { SHAppBarMessage(ABM_REMOVE, &mut data) };
            }
        });
    }
    for w in work {
        let mi = monitor_info(unsafe { MonitorFromRect(&w.monitor, MONITOR_DEFAULTTONEAREST) });
        if let Some(mi) = mi.filter(|mi| mi.rcMonitor == w.monitor) {
            let mut rc = mi.rcWork;
            if give_back(&mut rc, w) {
                set_work_area(rc);
            }
        }
    }
}

/// SPIF_SENDCHANGE sends WM_SETTINGCHANGE to every window, ours too: never with a lock held.
fn set_work_area(mut rc: RECT) {
    unsafe { _ = SystemParametersInfoW(SPI_SETWORKAREA, 0, Some((&raw mut rc).cast()), SPIF_SENDCHANGE) };
}

/// Windows is shutting down (`WM_ENDSESSION`): whether its taskbar hides by itself, as the user had
/// it (Explorer keeps that; the rest goes with the session). May wait on Explorer for good, and past
/// 5 s Windows tells the user that lumbak doesn't let it shut down: `within` a second. Not got
/// through, the file stays, for the next lumbak.
pub fn session_end(state_dir: &Path) {
    let state = match read_state(state_dir) {
        Ok(None) => return,
        saved => saved.ok().flatten().unwrap_or_default(),
    };
    if state.autohide == UNSEEN || set_autohide(state.autohide) {
        remove_state(state_dir);
    }
}

/// Do it on another thread, waiting for it no longer than `most`. False: it isn't done.
pub fn within(most: Duration, f: impl FnOnce() + Send + 'static) -> bool {
    let (done, wait) = std::sync::mpsc::channel();
    let run = lumbak_core::aside::begin("", move || {
        f();
        _ = done.send(());
    });
    run.is_ok() && wait.recv_timeout(most).is_ok()
}

// ---------------------------------------------------------------------------------------------
// The guard: another process of the same exe that outlives us
// ---------------------------------------------------------------------------------------------

/// Only what never reaches Explorer: on a PC where lumbak runs, the rest would take its taskbar away.
#[cfg(test)]
mod tests {
    use super::*;

    const EDGES: [Edge; 4] = [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom];

    #[test]
    fn under_another_shell_there_is_no_autohide_until_explorer_comes() {
        assert!(of_explorer(r"C:\Windows\Explorer.EXE") && !of_explorer(r"C:\Apps\myexplorer.exe") && !of_explorer(r"C:\explorer.exe\shell.exe"));
        assert_eq!(before(None, None), UNSEEN);
        assert_eq!(before(Some(UNSEEN), Some(ABS_ALWAYSONTOP)), ABS_ALWAYSONTOP);
        // What one that died wrote down is the real one, whatever Explorer says now.
        assert_eq!(before(Some(ABS_ALWAYSONTOP), Some(ABS_AUTOHIDE)), ABS_ALWAYSONTOP);
        assert_eq!(before(Some(ABS_ALWAYSONTOP), None), ABS_ALWAYSONTOP);
        let unseen = State { owner: 1, autohide: UNSEEN, ..State::default() };
        assert_eq!(parse_state(&format_state(&unseen)), Some(unseen));
    }

    #[test]
    fn a_strip_lies_along_each_side() {
        let m = RECT { left: -1920, top: 100, right: 0, bottom: 1180 };
        assert_eq!(strip_of(m, Edge::Bottom, 48), RECT { top: 1132, ..m });
        assert_eq!(strip_of(m, Edge::Top, 48), RECT { bottom: 148, ..m });
        assert_eq!(strip_of(m, Edge::Left, 48), RECT { right: -1872, ..m });
        assert_eq!(strip_of(m, Edge::Right, 48), RECT { left: -48, ..m });
    }

    #[test]
    fn parking_checks_the_space_beyond_the_edge_in_virtual_coordinates() {
        let m = RECT { left: -2560, top: -1440, right: 0, bottom: 0 };
        let bottom = RECT { top: -72, ..m };
        assert_eq!(parking_area(bottom, m), (-2, RECT { top: 0, bottom: 70, ..m }));
        let top = RECT { bottom: -1368, ..m };
        assert_eq!(parking_area(top, m), (-1510, RECT { top: -1510, bottom: -1440, ..m }));
    }

    #[test]
    fn a_strip_stacked_over_another_bar_is_told_apart_from_a_flush_one() {
        let m = RECT { left: 1280, top: 0, right: 3200, bottom: 1080 };
        for at in EDGES {
            assert_eq!(gap(strip_of(m, at, 66), m, at), 0);
            // Reserved while a 48 px taskbar held the edge.
            let mut above = m;
            assert!(shrink(&mut above, at, inner_edge(m, at, 48)));
            assert_eq!(gap(strip_of(above, at, 66), m, at), 48);
        }
    }

    #[test]
    fn work_area_respects_each_display_and_other_appbars() {
        let m = RECT { left: -3840, top: -1080, right: 0, bottom: 1080 };
        for at in EDGES {
            let edge = inner_edge(m, at, 99); // 66 logical px at 150%
            let mut work = m;
            assert!(shrink(&mut work, at, edge));
            assert!(!shrink(&mut work, at, edge));
            let room = |r: RECT| (r.right - r.left) * (r.bottom - r.top);
            assert_eq!(room(work) + room(strip_of(m, at, 99)), room(m));
            let mut smaller = RECT { left: -3650, top: -900, right: -200, bottom: 900 };
            assert!(!shrink(&mut smaller, at, edge));
            // And back; one that no longer ends where we put it is somebody else's.
            let ours = Forced { monitor: m, at, edge };
            assert!(give_back(&mut work, &ours));
            assert_eq!(work, m);
            assert!(!give_back(&mut smaller, &ours));
        }
    }

    /// A folder of its own under the temp one, gone at the end.
    struct Temp(PathBuf);
    impl Temp {
        fn new(name: &str) -> Temp {
            let dir = std::env::temp_dir().join(format!("lumbak2-test-{name}-{}", std::process::id()));
            _ = fs::remove_dir_all(&dir);
            Temp(dir)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_state_file_comes_back_as_written() {
        let t = Temp::new("round");
        let monitor = RECT { left: -1920, top: -5, right: 0, bottom: 1075 };
        let work = EDGES.map(|at| Forced { monitor, at, edge: inner_edge(monitor, at, 48) }).to_vec();
        let mut s = State { owner: 4242, autohide: ABS_AUTOHIDE, bars: vec![65792, -7], work };
        write_state(&t.0, &s).unwrap(); // makes the folder
        assert_eq!(read_state(&t.0).unwrap(), Some(s.clone()));
        s.autohide = 0;
        s.bars.clear();
        s.work.clear();
        write_state(&t.0, &s).unwrap(); // over the old one
        assert_eq!(read_state(&t.0).unwrap(), Some(s));
        assert_eq!(fs::read_dir(&t.0).unwrap().count(), 1); // nothing left beside it
        assert!(remove_state(&t.0));
        assert!(remove_state(&t.0)); // already gone is gone
    }

    #[test]
    fn no_state_file_and_a_broken_one_are_different_things() {
        let t = Temp::new("broken");
        assert_eq!(read_state(&t.0).unwrap(), None);
        fs::create_dir_all(&t.0).unwrap();
        for bad in ["", "\0\0\0\0", "owner 1\n", "owner 1\nautohide x\n", "owner 1\nautohide 1\nwork 1 2 3\n", "owner 1\nautohide 1\nwork 0 0 9 9 7 1\n"] {
            fs::write(state_file(&t.0), bad).unwrap();
            assert!(read_state(&t.0).is_err(), "{bad:?}");
        }
        fs::write(state_file(&t.0), [0xff, 0xfe, 0x00]).unwrap();
        assert!(read_state(&t.0).is_err());
        fs::write(state_file(&t.0), "owner 1\nautohide 1\nfrom-the-future 3\n").unwrap();
        assert_eq!(read_state(&t.0).unwrap().unwrap().autohide, 1);
    }

    #[test]
    fn a_guard_only_puts_back_what_its_own_process_left() {
        let of = |owner| Ok(Some(State { owner, ..State::default() }));
        assert!(left_by(&of(7), 7));
        assert!(!left_by(&of(8), 7)); // a new lumbak took over
        assert!(!left_by(&Ok(None), 7)); // put back on the way out
        assert!(left_by(&Err(ErrorKind::InvalidData.into()), 7));
    }

    #[test]
    fn only_a_fall_is_started_again_and_not_for_ever() {
        let (soon, late) = (Duration::from_secs(3), Duration::from_secs(3600));
        for meant in [0, 1, u32::MAX, 0xC000_013A] {
            assert_eq!(count(meant, 0, late), None, "{meant:#x}");
        }
        for fall in [FELL, 101, 0xC000_0005, 0xC000_0409] {
            assert_eq!(count(fall, 0, soon), Some(1), "{fall:#x}");
        }
        assert_eq!(count(FELL, MOST_FALLS - 1, soon), Some(MOST_FALLS));
        assert_eq!(count(FELL, MOST_FALLS, soon), None);
        assert_eq!(count(FELL, MOST_FALLS, late), Some(1));
        let waits: Vec<u64> = (1..=MOST_FALLS).map(|n| rest(n).as_secs()).collect();
        assert!(waits.is_sorted() && waits[0] == 1 && waits[..4].iter().sum::<u64>() <= 10, "at once at first, and then less and less");
    }

    #[test]
    fn guard_arguments() {
        let parse = |a: &[&str]| parse_guard(&a.iter().map(OsString::from).collect::<Vec<_>>());
        let dir = r"C:\Some one\lumbak";
        assert_eq!(parse(&[GUARD, "42", dir]), Ok(Some(GuardArgs { pid: 42, dir: dir.into() })));
        assert_eq!(parse(&[]), Ok(None));
        assert_eq!(parse(&["--restore"]), Ok(None));
        for bad in [&[GUARD][..], &[GUARD, "42"], &[GUARD, "x", dir], &[GUARD, "0", dir], &[GUARD, "42", "here"], &[GUARD, "42", dir, "more"]] {
            assert!(parse(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn the_way_out_waits_for_nobody() {
        let t = Instant::now();
        assert!(within(Duration::from_secs(5), || ()));
        assert!(!within(Duration::from_millis(50), || thread::sleep(Duration::from_secs(60)))); // Explorer hung
        assert!(t.elapsed() < Duration::from_secs(8));
    }
}
