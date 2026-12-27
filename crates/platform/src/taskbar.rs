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

use lumbak_core::edge::Edge;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::{self, ErrorKind, Write as _};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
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

/// What must be put back.
#[derive(Clone, Debug, PartialEq)]
struct State {
    /// The process that hid the taskbar. Its guard acts only on its own file: a new lumbak may have
    /// taken over (and rewritten it) by the time an old one's guard gets to it.
    owner: u32,
    /// `ABM_GETSTATE`'s answer before we touched it: the user's own auto-hide choice.
    autohide: u32,
    /// Our windows registered as app bars.
    bars: Vec<isize>,
    /// Work areas we set ourselves (`keep_work_areas`): Explorer doesn't take those back.
    work: Vec<Forced>,
}

/// Monitor `monitor`'s work area was made to end at `edge` on side `at`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Forced {
    monitor: RECT,
    at: Edge,
    edge: i32,
}

impl Default for State {
    /// Windows' own default, when what was saved can't be read.
    fn default() -> Self {
        State { owner: 0, autohide: ABS_ALWAYSONTOP, bars: Vec::new(), work: Vec::new() }
    }
}

fn state_file(dir: &Path) -> PathBuf {
    dir.join("taskbar.txt")
}

fn format_state(s: &State) -> String {
    let mut out = format!("owner {}\nautohide {}\n", s.owner, s.autohide);
    for b in &s.bars {
        _ = writeln!(out, "bar {b}");
    }
    for Forced { monitor: m, at, edge } in &s.work {
        _ = writeln!(out, "work {} {} {} {} {} {edge}", m.left, m.top, m.right, m.bottom, abe(*at));
    }
    out
}

/// None: not a state file. Lines it doesn't know (a newer lumbak's) are skipped.
fn parse_state(text: &str) -> Option<State> {
    let (mut owner, mut autohide, mut bars, mut work) = (None, None, Vec::new(), Vec::new());
    for line in text.lines() {
        let (key, value) = line.split_once(' ')?;
        match key {
            "owner" => owner = Some(value.parse().ok()?),
            "autohide" => autohide = Some(value.parse().ok()?),
            "bar" => bars.push(value.parse().ok()?),
            "work" => {
                let n = value.split(' ').map(|n| n.parse().ok()).collect::<Option<Vec<i32>>>()?;
                let [left, top, right, bottom, at, edge] = n[..] else { return None };
                let at = [Edge::Bottom, Edge::Top, Edge::Left, Edge::Right].into_iter().find(|&e| abe(e) as i32 == at)?;
                work.push(Forced { monitor: RECT { left, top, right, bottom }, at, edge });
            }
            _ => {}
        }
    }
    Some(State { owner: owner?, autohide: autohide?, bars, work })
}

/// `Ok(None)`: no file, nothing to put back. `Err`: there is one and it can't be read.
fn read_state(dir: &Path) -> io::Result<Option<State>> {
    match fs::read_to_string(state_file(dir)) {
        Ok(text) => parse_state(&text).map(Some).ok_or_else(|| ErrorKind::InvalidData.into()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Whether somebody who used this folder left Windows' taskbar to be given back, or has it now.
pub fn taken(dir: &Path) -> bool {
    state_file(dir).exists()
}

/// Written next to the old one, on the disk for real (Explorer remembers auto-hide through a power
/// cut, so this has to as well), and swapped in.
fn write_state(dir: &Path, s: &State) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let new = dir.join("taskbar.txt.new");
    let mut f = fs::File::create(&new)?;
    f.write_all(format_state(s).as_bytes())?;
    f.sync_all()?;
    drop(f);
    fs::rename(new, state_file(dir))
}

/// The file is gone (it may have been already).
fn remove_state(dir: &Path) -> bool {
    fs::remove_file(state_file(dir)).map_or_else(|e| e.kind() == ErrorKind::NotFound, |()| true)
}

/// While we own the taskbar: the folder of the state file and what it says.
static LIVE: Mutex<Option<(PathBuf, State)>> = Mutex::new(None);

/// We own the taskbar. Not once the file is gone: someone (`--restore`) gave it back.
fn owned() -> bool {
    lock(&LIVE).as_ref().is_some_and(|(dir, _)| state_file(dir).exists())
}

/// Change what must be put back, on disk first. False: it couldn't be written down.
fn record(change: impl FnOnce(&mut State)) -> bool {
    let mut live = lock(&LIVE);
    let Some((dir, state)) = live.as_mut().filter(|(dir, _)| state_file(dir).exists()) else { return false };
    let mut new = state.clone();
    change(&mut new);
    if new != *state {
        if write_state(dir, &new).is_err() {
            return false;
        }
        *state = new;
    }
    true
}

// ---------------------------------------------------------------------------------------------
// Locks. None of the process's own is ever held over a call to Explorer: it may be waiting on the
// thread that wants it.
// ---------------------------------------------------------------------------------------------

/// A panic elsewhere doesn't make the taskbar ours for good: poison is ignored.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `lock`, for `restore`: a panic's hook comes there, maybe on the very thread that holds it. Half a
/// second, then on without it.
fn grab<T>(m: &Mutex<T>) -> Option<MutexGuard<'_, T>> {
    for _ in 0..50 {
        match m.try_lock() {
            Ok(g) => return Some(g),
            Err(std::sync::TryLockError::Poisoned(p)) => return Some(p.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(10)),
        }
    }
    None
}

/// Whose turn it is to hide or show Explorer's taskbars, between threads and between processes (an
/// old lumbak's guard putting back while a new lumbak hides). Windows frees it if its holder dies,
/// and the same thread may take it twice, so a panic inside `hide` can still `restore`.
pub(crate) struct Turn(Owned<HANDLE>);
/// The one for the taskbars.
const TURN: PCWSTR = w!(r"Local\lumbak2-taskbar");

impl Turn {
    pub(crate) fn take(name: PCWSTR, most: Duration) -> Option<Turn> {
        unsafe {
            let m = Owned::new(CreateMutexW(None, false, name).ok()?);
            let got = WaitForSingleObject(*m, most.as_millis() as u32);
            (got == WAIT_OBJECT_0 || got == WAIT_ABANDONED).then_some(Turn(m))
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        unsafe { _ = ReleaseMutex(*self.0) };
    }
}

// ---------------------------------------------------------------------------------------------
// Explorer's taskbars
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
    let running = lock(&VEIL).replace(Instant::now() + Duration::from_secs(3)).is_some();
    see_through_all(true);
    if !owned() {
        // `restore` went by on another thread (a panic's hook): it may have cleared them before we were done.
        see_through_all(false);
    }
    if running {
        return; // its thread waits the new time
    }
    let wait = thread::Builder::new().name("veil".into()).spawn(|| {
        loop {
            let mut until = lock(&VEIL);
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
        *lock(&VEIL) = None;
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
/// Again does nothing.
pub fn hide(state_dir: &Path) -> io::Result<()> {
    let _turn = Turn::take(TURN, Duration::from_secs(10)).ok_or(ErrorKind::TimedOut)?;
    if owned() {
        return Ok(());
    }
    if explorer_tray().is_none() {
        return Err(io::Error::new(ErrorKind::NotFound, "Explorer has no taskbar"));
    }
    // A leftover file means a previous run died: keep its saved state, it's the real original (what
    // Explorer says now is ours). Its strips, though, went with its windows.
    let autohide = match read_state(state_dir) {
        Ok(None) => {
            let mut now = 0;
            bypass(|| now = appbar(ABM_GETSTATE, 0));
            now
        }
        left => {
            let left = left.ok().flatten().unwrap_or_default();
            release(&left.bars, &left.work);
            left.autohide
        }
    };
    let state = State { owner: std::process::id(), autohide, bars: Vec::new(), work: Vec::new() };
    write_state(state_dir, &state)?;
    *lock(&LIVE) = Some((state_dir.to_path_buf(), state));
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
        _ = thread::Builder::new().name("taskbar watch".into()).spawn(|| unsafe {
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
        lock(&BARS).clear();
        bypass(|| {
            if appbar(ABM_GETSTATE, 0) & ABS_AUTOHIDE == 0 {
                appbar(ABM_SETSTATE, ABS_AUTOHIDE);
            }
        });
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
    if explorer_tray().is_none() {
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
        bars.sort();
        bars.dedup();
    }
    release(&bars, state.as_ref().map_or(&[], |s| &s.work));
    see_through_all(false);
    let back = state.is_none_or(|s| set_autohide(s.autohide));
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
    if set_autohide(state.autohide) {
        remove_state(state_dir);
    }
}

/// Do it on another thread, waiting for it no longer than `most`. False: it isn't done.
pub fn within(most: Duration, f: impl FnOnce() + Send + 'static) -> bool {
    let (done, wait) = std::sync::mpsc::channel();
    let run = thread::Builder::new().spawn(move || {
        f();
        _ = done.send(());
    });
    run.is_ok() && wait.recv_timeout(most).is_ok()
}

// ---------------------------------------------------------------------------------------------
// The guard: another process of the same exe that outlives us
// ---------------------------------------------------------------------------------------------

/// Starts the guard and ends at once: the guard's parent is gone, so "End process tree" on lumbak
/// doesn't find it.
const LAUNCH: &str = "--guard-launch";
/// The guard itself.
const GUARD: &str = "--guard";

#[derive(Debug, PartialEq)]
struct GuardArgs {
    launch: bool,
    pid: u32,
    dir: PathBuf,
}

/// The arguments after the exe's name. `Ok(None)`: not a guard's. `Err`: meant to be, and wrong.
fn parse_guard(args: &[OsString]) -> Result<Option<GuardArgs>, &'static str> {
    let launch = match args.first() {
        Some(a) if a == LAUNCH => true,
        Some(a) if a == GUARD => false,
        _ => return Ok(None),
    };
    let [_, pid, dir] = args else { return Err("expected a process id and a folder") };
    let pid = pid.to_str().and_then(|p| p.parse().ok()).filter(|&p| p != 0).ok_or("not a process id")?;
    let dir = PathBuf::from(dir);
    if !dir.is_absolute() {
        return Err("the folder must be absolute");
    }
    Ok(Some(GuardArgs { launch, pid, dir }))
}

/// The first line of `main`, before anything else: if this process was started to be the guard, do
/// its job and give the exit code to leave with. None: this is lumbak.
pub fn guard_main() -> Option<i32> {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let done = match parse_guard(&args) {
        Ok(None) => return None,
        Ok(Some(g)) if g.launch => start(GUARD, g.pid, &g.dir).is_ok(),
        Ok(Some(g)) => guard(g.pid, &g.dir),
        Err(_) => false,
    };
    Some(if done { 0 } else { 1 })
}

/// Before `hide`: a guard for this process. Back once it's running (two process starts).
pub fn spawn_guard(state_dir: &Path) -> io::Result<()> {
    let dir = std::path::absolute(state_dir)?;
    let launched = start(LAUNCH, std::process::id(), &dir)?.wait()?;
    launched.success().then_some(()).ok_or_else(|| io::Error::other("the guard didn't start"))
}

/// Another process of this exe, in that role (`crate::update` has one too).
pub(crate) fn start(role: &str, pid: u32, dir: &Path) -> io::Result<Child> {
    apart(Command::new(std::env::current_exe()?).arg(role).arg(pid.to_string()).arg(dir))
}

/// It outlives us, and has none of our output.
fn apart(command: &mut Command) -> io::Result<Child> {
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let mut run = |flags: u32| command.creation_flags(flags).spawn();
    // Out of the job we may be in as well (a terminal's, an installer's), which would take the guard
    // down with us. Not every job allows it.
    run(DETACHED_PROCESS.0 | CREATE_BREAKAWAY_FROM_JOB.0).or_else(|_| run(DETACHED_PROCESS.0))
}

/// Wait for process `pid` to end, for whatever reason, and put back what it left. With Explorer down
/// at that moment, keep trying for ten minutes; after that the file stays for the next start. The same for
/// the banners it turned off. A taskbar that fell is started again (`again`). True: nothing left to put back.
pub fn guard(pid: u32, state_dir: &Path) -> bool {
    // Can't be opened: it has already ended. Held to the end, so no other process gets its id.
    let process = unsafe { OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid).map(|h| Owned::new(h)) };
    let (began, mut code) = (Instant::now(), 0);
    if let Ok(p) = &process {
        unsafe {
            WaitForSingleObject(**p, INFINITE);
            _ = GetExitCodeProcess(**p, &mut code);
        }
    }
    let lived = began.elapsed();
    let until = Instant::now() + Duration::from_secs(600);
    loop {
        // (The banners don't wait for Explorer to be there.)
        let banners = crate::banners::left_by(state_dir, pid);
        if put_back(state_dir, Some(pid)) && banners {
            // (One with a folder of its own is a trial.)
            if state_dir == lumbak_core::store::default_dir() {
                again(code, lived);
            }
            return true;
        }
        if Instant::now() > until {
            return false;
        }
        // ponytail: a look a second, ten minutes at most, only with Explorer down. The event would be
        // `TaskbarCreated`, which needs a window and a message loop here.
        thread::sleep(Duration::from_secs(1));
    }
}

/// The exit code of a lumbak that couldn't go on.
pub const FELL: u32 = 70;

/// How many times in a row it has fallen: each guard has it from the lumbak it guards.
const FALLS: &str = "LUMBAK_FALLS";
const MOST_FALLS: u32 = 20;

/// How many times in a row the one before this fell, for this one to be here. 0: it wasn't started for that.
pub fn falls() -> u32 {
    std::env::var(FALLS).ok().and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// How long before starting it again after so many falls: what brought it down may not be over. A user with no taskbar is worse off
/// than one whose taskbar comes late: it goes on trying for two hours.
fn rest(falls: u32) -> Duration {
    Duration::from_secs(match falls {
        ..=4 => falls.into(),
        5..=10 => 60,
        _ => 600,
    })
}

/// Whether an exit code is a fall: ours, a panic's, or what Windows ends a crashed program with. Quitting is 0, and
/// who ends a program from outside (Task Manager, a script) leaves 1 or -1: those meant it.
fn fell(code: u32) -> bool {
    const CTRL_C: u32 = 0xC000_013A;
    matches!(code, FELL | 101 | 0xC000_0000..=0xCFFF_FFFF | 0xE06D_7363) && code != CTRL_C
}

/// The falls in a row with this one, or None: it isn't started again. One that lasted a minute starts the count.
fn count(code: u32, before: u32, lived: Duration) -> Option<u32> {
    let falls = if lived < Duration::from_secs(60) { before + 1 } else { 1 };
    (fell(code) && falls <= MOST_FALLS).then_some(falls)
}

/// The taskbar ended with that code: if it fell, another. It is looked after until its own guard surely does.
fn again(mut code: u32, mut lived: Duration) {
    let mut falls = falls();
    while let Some(n) = count(code, falls, lived) {
        falls = n;
        thread::sleep(rest(n));
        let Ok(exe) = std::env::current_exe() else { return };
        let Ok(mut child) = apart(Command::new(exe).arg("--take").env(FALLS, n.to_string())) else { return };
        let began = Instant::now();
        while began.elapsed() < Duration::from_secs(10) && matches!(child.try_wait(), Ok(None)) {
            thread::sleep(Duration::from_millis(500));
        }
        let Ok(Some(ended)) = child.try_wait() else { return };
        (code, lived) = (ended.code().unwrap_or(0) as u32, began.elapsed());
    }
}

// ---------------------------------------------------------------------------------------------
// The reserved strip
// ---------------------------------------------------------------------------------------------

/// Message Explorer sends a bar's window about its appbar (wParam = ABN_*), e.g.
/// ABN_FULLSCREENAPP (lParam != 0: a fullscreen app opened on that monitor).
pub const APPBAR_MSG: u32 = WM_USER + 1;

/// Windows registered as AppBars (one per monitor), by HWND, with their current strip.
static BARS: Mutex<BTreeMap<isize, (Edge, i32)>> = Mutex::new(BTreeMap::new());

/// Per bar: its monitor and the work-area edge its strip needs (x px at the left or right, y px at
/// the top or bottom), the strip Explorer gave it (`unstack`), and when lumbak last set that
/// monitor's work area itself and how many times in a row (`keep_work_areas`).
struct Work {
    want: Forced,
    strip: RECT,
    forced: Option<Instant>,
    tries: u32,
}
static WORK: Mutex<BTreeMap<isize, Work>> = Mutex::new(BTreeMap::new());

// During a mode switch the old windows can temporarily all be on the primary display.
// Neither the watcher nor a half-finished batch of appbars should resize anything then.
static CHANGING: AtomicBool = AtomicBool::new(false);

pub fn begin_display_change() {
    CHANGING.store(true, Ordering::Release);
}

pub fn end_display_change() {
    CHANGING.store(false, Ordering::Release);
    keep_work_areas();
}

/// Explorer doesn't always shrink a monitor's work area for an appbar: on some PCs a secondary
/// monitor's stays the whole monitor, and windows maximize under the bar (Chromium even grows
/// back to it when moved). There lumbak sets the work area itself, and again when something (a
/// display change) puts it back; something that keeps putting it back wins after 5 tries in a
/// minute, no fight. Cheap: one GetMonitorInfo per bar. Called after every reserve; the app calls it
/// when the open windows change and on `APPBAR_MSG` (another bar moved or left).
pub fn keep_work_areas() {
    if CHANGING.load(Ordering::Acquire) {
        return;
    }
    unstack();
    let mut set = Vec::new();
    for w in lock(&WORK).values_mut() {
        let mi = monitor_info(unsafe { MonitorFromRect(&w.want.monitor, MONITOR_DEFAULTTONEAREST) });
        let Some(mi) = mi.filter(|mi| mi.rcMonitor == w.want.monitor) else {
            continue; // the monitor changed: the bar is being rebuilt
        };
        let mut rc = mi.rcWork;
        if !shrink(&mut rc, w.want.at, w.want.edge) {
            continue;
        }
        let last = w.forced.map(|t| t.elapsed());
        if last.is_some_and(|t| t < Duration::from_secs(2)) {
            continue;
        }
        w.tries = if last.is_some_and(|t| t < Duration::from_secs(60)) { w.tries + 1 } else { 1 };
        if w.tries > 5 {
            continue;
        }
        w.forced = Some(Instant::now());
        set.push((w.want, rc));
    }
    // Written down first, or not done.
    let noted = !set.is_empty()
        && record(|s| {
            for (want, _) in &set {
                if !s.work.contains(want) {
                    s.work.push(*want);
                }
            }
        });
    if noted {
        veil();
        for (_, rc) in set {
            set_work_area(rc);
        }
    }
}

/// How far strip `r` is from side `at` of monitor `m`: 0 flush with the screen's edge, more when
/// stacked over another bar.
fn gap(r: RECT, m: RECT, at: Edge) -> i32 {
    match at {
        Edge::Top => r.top - m.top,
        Edge::Bottom => m.bottom - r.bottom,
        Edge::Left => r.left - m.left,
        Edge::Right => m.right - r.right,
    }
}

/// A strip reserved while another bar held the edge stays stacked over it after that one leaves,
/// with an empty band between maximized windows and the bar: Windows' taskbar, back for a moment
/// while lumbak restarts (an update). Explorer never moves an appbar by itself, so a bar off its
/// edge asks again, and registers anew when there is room further out (only ever closer to the
/// edge: it ends).
fn unstack() {
    let stacked: Vec<(isize, RECT, Edge, RECT)> = lock(&WORK)
        .iter()
        .filter(|(_, w)| gap(w.strip, w.want.monitor, w.want.at) > 0)
        .map(|(&bar, w)| (bar, w.want.monitor, w.want.at, w.strip))
        .collect();
    // Outside the locks: the appbar messages go to Explorer, which may send back to the bars.
    for (bar, monitor, at, strip) in stacked {
        let Some((_, thickness)) = lock(&BARS).get(&bar).copied() else { continue };
        let hwnd = HWND(bar as _);
        let mut moved = None;
        bypass(|| unsafe {
            let mut data = bar_data(hwnd, monitor, at, thickness);
            SHAppBarMessage(ABM_QUERYPOS, &mut data);
            if gap(strip_of(data.rc, at, thickness), monitor, at) >= gap(strip, monitor, at) {
                return;
            }
            veil();
            SHAppBarMessage(ABM_REMOVE, &mut data);
            data = bar_data(hwnd, monitor, at, thickness);
            SHAppBarMessage(ABM_NEW, &mut data);
            moved = Some(place(&mut data, at, thickness));
        });
        if let (Some(rc), Some(w)) = (moved, lock(&WORK).get_mut(&bar)) {
            w.strip = rc;
        }
    }
}

/// Work area `rc` without the strip that ends at `edge` on side `at` (true if it changed).
fn shrink(rc: &mut RECT, at: Edge, edge: i32) -> bool {
    match at {
        Edge::Top if rc.top < edge => rc.top = edge,
        Edge::Bottom if rc.bottom > edge => rc.bottom = edge,
        Edge::Left if rc.left < edge => rc.left = edge,
        Edge::Right if rc.right > edge => rc.right = edge,
        _ => return false,
    }
    true
}

/// The opposite: work area `rc` with the strip we took back in it, if it still ends where we put it
/// (true if it changed).
fn give_back(rc: &mut RECT, w: &Forced) -> bool {
    match w.at {
        Edge::Top if rc.top == w.edge => rc.top = w.monitor.top,
        Edge::Bottom if rc.bottom == w.edge => rc.bottom = w.monitor.bottom,
        Edge::Left if rc.left == w.edge => rc.left = w.monitor.left,
        Edge::Right if rc.right == w.edge => rc.right = w.monitor.right,
        _ => return false,
    }
    true
}

/// The strip `thickness` px deep along side `at` of `r`.
pub fn strip_of(r: RECT, at: Edge, thickness: i32) -> RECT {
    match at {
        Edge::Top => RECT { bottom: r.top + thickness, ..r },
        Edge::Bottom => RECT { top: r.bottom - thickness, ..r },
        Edge::Left => RECT { right: r.left + thickness, ..r },
        Edge::Right => RECT { left: r.right - thickness, ..r },
    }
}

/// Where the work area ends once a strip `thickness` px deep is out of `monitor`.
fn inner_edge(monitor: RECT, at: Edge, thickness: i32) -> i32 {
    let s = strip_of(monitor, at, thickness);
    match at {
        Edge::Top => s.bottom,
        Edge::Bottom => s.top,
        Edge::Left => s.right,
        Edge::Right => s.left,
    }
}

fn abe(at: Edge) -> u32 {
    match at {
        Edge::Top => ABE_TOP,
        Edge::Bottom => ABE_BOTTOM,
        Edge::Left => ABE_LEFT,
        Edge::Right => ABE_RIGHT,
    }
}

fn bar_data(bar: HWND, monitor: RECT, at: Edge, thickness: i32) -> APPBARDATA {
    APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: bar,
        uCallbackMessage: APPBAR_MSG,
        uEdge: abe(at),
        rc: strip_of(monitor, at, thickness),
        ..Default::default()
    }
}

/// Ask Explorer where a registered bar can go and put it there. Inside `bypass`.
fn place(data: &mut APPBARDATA, at: Edge, thickness: i32) -> RECT {
    unsafe {
        SHAppBarMessage(ABM_QUERYPOS, data);
        data.rc = strip_of(data.rc, at, thickness);
        SHAppBarMessage(ABM_SETPOS, data);
    }
    data.rc
}

/// Register the bar's window as an AppBar on edge `at` of its monitor so maximized windows stop at
/// it, like they do with the real taskbar. `thickness` = how deep the reserved strip is, in px. A bar
/// that hides by itself reserves 0: windows reach the edge, and it still hears of full-screen apps.
pub fn reserve(bar: HWND, monitor: RECT, at: Edge, thickness: i32) {
    let key = bar.0 as isize;
    // Not written down (disk full), it still goes ahead: Explorer drops dead windows' bars itself.
    record(|s| {
        if !s.bars.contains(&key) {
            s.bars.push(key);
        }
    });
    let last = lock(&BARS).insert(key, (at, thickness));
    let first = last.is_none();
    let changed = last != Some((at, thickness));
    if changed {
        veil();
    }
    let mut strip = RECT::default();
    bypass(|| unsafe {
        let mut data = bar_data(bar, monitor, at, thickness);
        // Explorer ignores a SETPOS that changes an appbar's size or edge: re-register it.
        if !first && changed {
            SHAppBarMessage(ABM_REMOVE, &mut data);
        }
        if changed {
            SHAppBarMessage(ABM_NEW, &mut data);
        }
        strip = place(&mut data, at, thickness);
    });
    let want = Forced { monitor, at, edge: inner_edge(monitor, at, thickness) };
    // A work area we set ourselves is ours to give back: Explorer leaves it as it is, and with a
    // thinner strip (none, once the bar hides by itself) windows would go on stopping short.
    if !first && changed {
        let set: Vec<Forced> = forced(monitor, at).into_iter().filter(|f| *f != want).collect();
        release(&[], &set);
        record(|s| s.work.retain(|f| !set.contains(f)));
    }
    {
        let mut work = lock(&WORK);
        let (forced, tries) = work.get(&key).filter(|w| w.want == want).map_or((None, 0), |w| (w.forced, w.tries));
        work.insert(key, Work { want, strip, forced, tries });
    }
    keep_work_areas();
}

/// The strip a bar reserved: (its edge, thickness px), or None when it reserves none.
pub fn strip(bar: HWND) -> Option<(Edge, i32)> {
    if CHANGING.load(Ordering::Acquire) {
        return None;
    }
    lock(&BARS).get(&(bar.0 as isize)).copied()
}

/// The work areas we set on that side of that monitor: a bar that changed thickness left more than one.
fn forced(monitor: RECT, at: Edge) -> Vec<Forced> {
    let live = lock(&LIVE);
    live.iter().flat_map(|(_, s)| &s.work).filter(|f| f.monitor == monitor && f.at == at).copied().collect()
}

/// Drop one bar's appbar when its window is going away.
pub fn unreserve(bar: HWND) {
    let key = bar.0 as isize;
    let registered = lock(&BARS).remove(&key).is_some();
    let work = lock(&WORK).remove(&key);
    let set = work.map_or_else(Vec::new, |w| forced(w.want.monitor, w.want.at));
    release(if registered { std::slice::from_ref(&key) } else { &[] }, &set);
    // Done, and only now off the list.
    record(|s| {
        s.bars.retain(|&b| b != key);
        s.work.retain(|f| !set.contains(f));
    });
}

/// Only what never reaches Explorer: on a PC where lumbak runs, the rest would take its taskbar away.
#[cfg(test)]
mod tests {
    use super::*;

    const EDGES: [Edge; 4] = [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom];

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
        let args = |launch| Ok(Some(GuardArgs { launch, pid: 42, dir: dir.into() }));
        assert_eq!(parse(&[GUARD, "42", dir]), args(false));
        assert_eq!(parse(&[LAUNCH, "42", dir]), args(true));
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
