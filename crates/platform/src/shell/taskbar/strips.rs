//! The room of each bar at its edge of the screen, kept free of windows.

use super::*;

/// Message Explorer sends a bar's window about its appbar (wParam = ABN_*), e.g.
/// ABN_FULLSCREENAPP (lParam != 0: a fullscreen app opened on that monitor).
pub const APPBAR_MSG: u32 = WM_USER + 1;

/// Windows registered as AppBars (one per monitor), by HWND, with their current strip.
pub(super) static BARS: Mutex<BTreeMap<isize, (Edge, i32)>> = Mutex::new(BTreeMap::new());

/// Per bar: its monitor and the work-area edge its strip needs (x px at the left or right, y px at
/// the top or bottom), the strip Explorer gave it (`unstack`), and when lumbak last set that
/// monitor's work area itself and how many times in a row (`keep_work_areas`).
pub(super) struct Work {
    pub(super) want: Forced,
    pub(super) strip: RECT,
    pub(super) forced: Option<Instant>,
    pub(super) tries: u32,
}
pub(super) static WORK: Mutex<BTreeMap<isize, Work>> = Mutex::new(BTreeMap::new());

// During a mode switch the old windows can temporarily all be on the primary display.
// Neither the watcher nor a half-finished batch of appbars should resize anything then.
pub(super) static CHANGING: AtomicBool = AtomicBool::new(false);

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
    for w in held(&WORK).values_mut() {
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
pub(super) fn gap(r: RECT, m: RECT, at: Edge) -> i32 {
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
pub(super) fn unstack() {
    let stacked: Vec<(isize, RECT, Edge, RECT)> = held(&WORK)
        .iter()
        .filter(|(_, w)| gap(w.strip, w.want.monitor, w.want.at) > 0)
        .map(|(&bar, w)| (bar, w.want.monitor, w.want.at, w.strip))
        .collect();
    // Outside the locks: the appbar messages go to Explorer, which may send back to the bars.
    for (bar, monitor, at, strip) in stacked {
        let Some((_, thickness)) = held(&BARS).get(&bar).copied() else { continue };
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
        if let (Some(rc), Some(w)) = (moved, held(&WORK).get_mut(&bar)) {
            w.strip = rc;
        }
    }
}

/// Work area `rc` without the strip that ends at `edge` on side `at` (true if it changed).
pub(super) fn shrink(rc: &mut RECT, at: Edge, edge: i32) -> bool {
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
pub(super) fn give_back(rc: &mut RECT, w: &Forced) -> bool {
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
pub(super) fn inner_edge(monitor: RECT, at: Edge, thickness: i32) -> i32 {
    let s = strip_of(monitor, at, thickness);
    match at {
        Edge::Top => s.bottom,
        Edge::Bottom => s.top,
        Edge::Left => s.right,
        Edge::Right => s.left,
    }
}

pub(super) fn abe(at: Edge) -> u32 {
    match at {
        Edge::Top => ABE_TOP,
        Edge::Bottom => ABE_BOTTOM,
        Edge::Left => ABE_LEFT,
        Edge::Right => ABE_RIGHT,
    }
}

pub(super) fn bar_data(bar: HWND, monitor: RECT, at: Edge, thickness: i32) -> APPBARDATA {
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
pub(super) fn place(data: &mut APPBARDATA, at: Edge, thickness: i32) -> RECT {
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
    let last = held(&BARS).insert(key, (at, thickness));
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
        let mut work = held(&WORK);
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
    held(&BARS).get(&(bar.0 as isize)).copied()
}

/// The work areas we set on that side of that monitor: a bar that changed thickness left more than one.
pub(super) fn forced(monitor: RECT, at: Edge) -> Vec<Forced> {
    let live = held(&LIVE);
    live.iter().flat_map(|(_, s)| &s.work).filter(|f| f.monitor == monitor && f.at == at).copied().collect()
}

/// Drop one bar's appbar when its window is going away.
pub fn unreserve(bar: HWND) {
    let key = bar.0 as isize;
    let registered = held(&BARS).remove(&key).is_some();
    let work = held(&WORK).remove(&key);
    let set = work.map_or_else(Vec::new, |w| forced(w.want.monitor, w.want.at));
    release(if registered { std::slice::from_ref(&key) } else { &[] }, &set);
    // Done, and only now off the list.
    record(|s| {
        s.bars.retain(|&b| b != key);
        s.work.retain(|f| !set.contains(f));
    });
}
