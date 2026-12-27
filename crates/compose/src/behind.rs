//! What is behind the glass of one monitor, as visuals on no window, for the lens (lens.rs) to take
//! its picture of: a live picture of each window there. Windows keeps what is in them up to date;
//! where they are, and which there are, is told by [`Watch`]. All of it on the lens' thread.
//! From v1's `platform/backdrop.rs`, where it was debugged. (Windows' own picture of several windows
//! at once, dwmapi's 163, goes blank for a frame each time one moves.)
use crate::thumbs::{Print, how};
use lumbak_core::edge::Edge;
use std::cell::RefCell;
use std::time::{Duration, Instant};
use windows::UI::Composition::{Compositor, ContainerVisual};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute, DwmUpdateThumbnailProperties};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Result, w};
use windows_numerics::{Vector2, Vector3};

/// A window, where it is and how much of it shows (0: a glass, ours or another program's, only here
/// to know what is under it).
type Seen = (HWND, RECT, u8);

pub struct Scene {
    /// The showing window: only what is under it counts.
    glass: HWND,
    comp: Compositor,
    /// As big as the part of the monitor it shows: from one row to another, the whole width. (From one column to
    /// another, where the bar stands.)
    pub holder: ContainerVisual,
    /// The whole monitor, inside.
    all: ContainerVisual,
    monitor: RECT,
    edge: Edge,
    rows: (i32, i32),
    /// The parts of the screens that are seen through a glass: a window in none of them is not in the picture.
    through: Vec<RECT>,
    /// What there was the last time: through what, all the screens, and the windows.
    seen: (Vec<RECT>, RECT, Vec<Seen>),
    /// From the front.
    shots: Vec<Shot>,
    desktop: Option<Shot>,
}

struct Shot {
    of: HWND,
    print: Print,
    at: RECT,
    opacity: u8,
    shown: bool,
}

impl Scene {
    pub fn new(comp: &Compositor, glass: HWND, monitor: RECT, edge: Edge, rows: (i32, i32)) -> Result<Self> {
        let (holder, all) = (comp.CreateContainerVisual()?, comp.CreateContainerVisual()?);
        holder.Children()?.InsertAtTop(&all)?;
        let mut s = Scene { glass, comp: comp.clone(), holder, all, monitor, edge, rows, through: Vec::new(), seen: Default::default(), shots: Vec::new(), desktop: None };
        s.fit(rows)?;
        s.through = vec![s.whole()];
        s.look(&there());
        Ok(s)
    }

    /// Show from this row of the monitor to that one.
    pub fn fit(&mut self, rows: (i32, i32)) -> Result<()> {
        self.rows = rows;
        let p = part(self.edge, &self.monitor, rows);
        self.all.SetOffset(Vector3 { X: -p.left as f32, Y: -p.top as f32, Z: 0.0 })?;
        self.holder.SetSize(Vector2 { X: (p.right - p.left) as f32, Y: (p.bottom - p.top) as f32 })
    }

    /// Only what is seen through these parts of the screens counts (None: all that is shown of the monitor): the rest
    /// would have the picture taken again for all it paints.
    pub fn through(&mut self, parts: Option<Vec<RECT>>) {
        let parts = parts.unwrap_or_else(|| vec![self.whole()]);
        if parts != self.through {
            self.through = parts;
            let windows = std::mem::take(&mut self.seen.2);
            self.lay(windows);
        }
    }

    /// The part shown, in px of the screens.
    fn whole(&self) -> RECT {
        let p = self.part();
        RECT { left: self.monitor.left + p.left, top: self.monitor.top + p.top, right: self.monitor.left + p.right, bottom: self.monitor.top + p.bottom }
    }

    pub fn monitor(&self) -> &RECT {
        &self.monitor
    }

    pub fn rows(&self) -> (i32, i32) {
        self.rows
    }

    /// Those, as a part of the monitor.
    pub fn part(&self) -> RECT {
        part(self.edge, &self.monitor, self.rows)
    }

    fn shoot(&self, of: HWND) -> Result<Shot> {
        let print = Print::new(&self.comp, self.glass, of, (1.0, 1.0))?;
        print.holder.SetIsVisible(false)?; // until it is placed
        Ok(Shot { of, print, at: RECT::default(), opacity: 255, shown: false })
    }

    /// The windows as they are now, each picture in its place. False: as they were.
    fn look(&mut self, windows: &[Seen]) -> bool {
        // All of the monitor's, not only those behind the glass: a new picture takes a frame to have
        // something in it, so not when the window is already here.
        let below = windows.iter().position(|w| w.0 == self.glass).map_or(0, |i| i + 1); // (not shown yet: all)
        self.lay(windows[below..].iter().filter(|w| w.2 > 0 && meet(&w.1, &self.monitor)).copied().collect())
    }

    fn lay(&mut self, there: Vec<Seen>) -> bool {
        // The desktop's window, every screen big: there may be none yet at login, and Explorer makes another when it restarts.
        let mut new = false;
        if self.desktop.as_ref().is_none_or(|d| !unsafe { IsWindow(Some(d.of)) }.as_bool()) {
            self.desktop = unsafe { FindWindowW(w!("Progman"), None) }.and_then(|h| self.shoot(h)).ok();
            if let Some(d) = &self.desktop {
                new = self.all.Children().and_then(|k| k.InsertAtBottom(&d.print.holder)).is_ok();
            }
        }
        let size = |n| unsafe { GetSystemMetrics(n) };
        let (x, y) = (size(SM_XVIRTUALSCREEN), size(SM_YVIRTUALSCREEN));
        let screens = RECT { left: x, top: y, right: x + size(SM_CXVIRTUALSCREEN), bottom: y + size(SM_CYVIRTUALSCREEN) };
        let now = (self.through.clone(), screens, there);
        if self.seen == now && !new {
            return false;
        }
        let moved = (&self.seen.0, self.seen.1) != (&now.0, now.1);
        let monitor = self.monitor;
        let Ok(kids) = self.all.Children() else { return false };
        let mut old = std::mem::take(&mut self.shots);
        let same = old.len() == now.2.len() && old.iter().zip(&now.2).all(|(s, t)| s.of == t.0);
        for &(h, at, opacity) in &now.2 {
            let kept = old.iter().position(|s| s.of == h).map(|i| old.remove(i));
            let Some(mut s) = kept.or_else(|| self.shoot(h).ok()) else { continue };
            if moved || (s.at, s.opacity) != (at, opacity) {
                s.place(at, opacity, &monitor, &now.0);
            }
            self.shots.push(s);
        }
        if !same {
            for s in self.shots.iter().rev() {
                if s.print.holder.Parent().is_ok() {
                    _ = kids.Remove(&s.print.holder);
                }
                _ = kids.InsertAtTop(&s.print.holder);
            }
        }
        if let Some(d) = self.desktop.as_mut().filter(|d| moved || new || d.at != screens) {
            d.place(screens, 255, &monitor, &now.0);
        }
        self.seen = now;
        true
    }
}

impl Shot {
    fn place(&mut self, at: RECT, opacity: u8, monitor: &RECT, through: &[RECT]) {
        let (w, h) = (at.right - at.left, at.bottom - at.top);
        if (w, h, opacity) != (self.at.right - self.at.left, self.at.bottom - self.at.top, self.opacity) {
            unsafe { _ = DwmUpdateThumbnailProperties(self.print.id, &how((w, h), opacity)) };
        }
        // One that isn't seen is kept but not drawn: the picture would be taken again for all it paints. Nor is it
        // moved then, for Windows to have nothing to do.
        let shown = through.iter().any(|part| meet(&at, part));
        if shown {
            _ = self.print.holder.SetOffset(Vector3 { X: (at.left - monitor.left) as f32, Y: (at.top - monitor.top) as f32, Z: 0.0 });
        }
        if shown != self.shown {
            _ = self.print.holder.SetIsVisible(shown);
        }
        (self.at, self.opacity, self.shown) = (at, opacity, shown);
    }
}

/// What is of a monitor from one of its rows to another, or from one column to another where the bar stands: in px of
/// the monitor.
pub fn part(edge: Edge, monitor: &RECT, (from, to): (i32, i32)) -> RECT {
    let (right, bottom) = (monitor.right - monitor.left, monitor.bottom - monitor.top);
    if edge.stands() { RECT { left: from, top: 0, right: to, bottom } } else { RECT { left: 0, top: from, right, bottom: to } }
}

fn meet(a: &RECT, b: &RECT) -> bool {
    a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top
}

/// What is seen of a window: without the border that only takes the pointer.
fn bounds(h: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    unsafe { DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut r).cast(), size_of::<RECT>() as u32) }.ok().map(|_| r)
}

/// The windows that can be seen, from the front. Once for all the monitors.
fn there() -> Vec<Seen> {
    let mut all = Vec::new();
    let mut next = unsafe { GetTopWindow(None) };
    for _ in 0..5000 {
        let Ok(h) = next else { break };
        next = unsafe { GetWindow(h, GW_HWNDNEXT) };
        let mut r = RECT::default();
        unsafe {
            if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || GetWindowRect(h, &mut r).is_err() {
                continue;
            }
            let (mut cloaked, mut kept) = (0u32, 0);
            _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4);
            if cloaked != 0 {
                continue;
            }
            let ex = WINDOW_EX_STYLE(GetWindowLongPtrW(h, GWL_EXSTYLE) as u32);
            if ex.contains(WS_EX_LAYERED | WS_EX_TRANSPARENT) {
                all.push((h, r, 0)); // a glass, or what an app lays over the whole screen, click-through
                continue;
            }
            if no_picture(h) || GetWindowDisplayAffinity(h, &mut kept).is_ok() && kept != 0 {
                continue; // (kept from pictures, as a password manager does: it would be black)
            }
            r = bounds(h).unwrap_or(r);
            let (mut opacity, mut how) = (255, Default::default());
            if ex.contains(WS_EX_LAYERED) && GetLayeredWindowAttributes(h, None, Some(&mut opacity), Some(&mut how)).is_ok() && how & LWA_ALPHA != LWA_ALPHA {
                opacity = 255;
            }
            if opacity > 0 {
                all.push((h, r, opacity));
            }
        }
    }
    all
}

/// The desktop, which is there already, and our windows that only take the pointer.
fn no_picture(h: HWND) -> bool {
    let mut name = [0u16; 16];
    let n = unsafe { GetClassNameW(h, &mut name) } as usize;
    matches!(String::from_utf16_lossy(&name[..n]).as_str(), "Progman" | "WorkerW" | "lumbak2-input")
}

thread_local! {
    /// What Windows said since the last [`Watch::step`].
    static HEARD: RefCell<Vec<(u32, HWND)>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "system" fn heard(_: HWINEVENTHOOK, event: u32, h: HWND, object: i32, child: i32, _: u32, _: u32) {
    if event == EVENT_SYSTEM_FOREGROUND || object == OBJID_WINDOW.0 && child == 0 && unsafe { GetAncestor(h, GA_ROOT) } == h {
        HEARD.with_borrow_mut(|all| all.push((event, h)));
    }
}

/// Tells the scenes when the windows change. It hears of windows that come and go and of the front one
/// moving, never of every move on the screen: the pointer's come with those. A window that moves
/// says so up to a thousand times a second, and hearing it costs more than looking: from the first
/// time on nobody listens, and it is looked at as often as the lens takes pictures.
// ponytail: a window that moves by itself while another is in front is seen at the next change.
#[derive(Default)]
pub struct Watch {
    /// The windows as of the last look.
    windows: Vec<Seen>,
    hooks: Vec<HWINEVENTHOOK>,
    /// The moves of the front window's thread, until one of its windows moves.
    front: Option<HWINEVENTHOOK>,
    /// The window that is moving and its thread's others (some apps draw their shadow with a few), the
    /// only ones to look at; and that the next look is at all of them anyway.
    moving: Vec<HWND>,
    whole: bool,
    /// When to look again (None: with the next change).
    next: Option<Instant>,
    last: Option<Instant>,
    /// Looks since something last moved.
    still: u32,
}

/// Go on looking this many times once nothing moves: what Windows slides into place by itself says
/// little along the way.
const LOOKS: u32 = 12;
/// The least time between two looks: no more than the lens takes pictures while something moves (120 a second).
pub const PACE: Duration = Duration::from_micros(8333);

impl Watch {
    /// Whether a window is being moved.
    pub fn moving(&self) -> bool {
        !self.moving.is_empty()
    }

    /// Listen while there is a scene, and only then.
    pub fn listen(&mut self, on: bool) {
        if on == !self.hooks.is_empty() {
            return;
        }
        if on {
            let events = [EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND, EVENT_OBJECT_SHOW, EVENT_OBJECT_HIDE, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED];
            self.hooks = events.map(|e| unsafe { SetWinEventHook(e, e, None, Some(heard), 0, 0, WINEVENT_OUTOFCONTEXT) }).into();
            self.hear_front();
        } else {
            let was = std::mem::take(self);
            was.hooks.into_iter().chain(was.front).for_each(|h| unsafe { _ = UnhookWinEvent(h) });
            HEARD.take();
        }
    }

    /// Take in what was heard and look, if it is time to. Whether to call again at the next refresh.
    pub fn step<'a>(&mut self, scenes: impl Iterator<Item = &'a mut Scene>) -> bool {
        for (event, h) in HEARD.take() {
            if event == EVENT_SYSTEM_FOREGROUND {
                self.hear_front();
            }
            self.stir((event == EVENT_OBJECT_LOCATIONCHANGE).then_some(h));
        }
        let now = Instant::now();
        let Some(due) = self.next else { return false };
        if due > now {
            return true;
        }
        self.still = if self.look(scenes) { 0 } else { self.still + 1 };
        if self.still < LOOKS {
            // (From when it was due, not from when it woke up: a little late each time adds up.)
            self.next = Some((due + if self.moving.is_empty() { 2 * PACE } else { PACE }).max(now));
        } else if !self.moving.is_empty() {
            self.hear_front(); // it stopped: listen again, and see that all is in its place
            (self.still, self.next) = (0, Some(now + PACE));
        } else {
            self.next = None;
        }
        self.next.is_some()
    }

    /// At all the windows, or only at the ones that are moving (asking Windows about each takes a while).
    /// Whether anything had moved.
    fn look<'a>(&mut self, scenes: impl Iterator<Item = &'a mut Scene>) -> bool {
        self.last = Some(Instant::now());
        if self.moving.is_empty() || std::mem::take(&mut self.whole) {
            self.windows = there();
        } else {
            for w in self.windows.iter_mut().filter(|w| self.moving.contains(&w.0)) {
                w.1 = bounds(w.0).unwrap_or(w.1);
            }
        }
        scenes.fold(false, |moved, s| s.look(&self.windows) || moved)
    }

    fn hear_front(&mut self) {
        self.moving.clear();
        unsafe {
            if let Some(h) = self.front.take() {
                _ = UnhookWinEvent(h);
            }
            let mut pid = 0;
            let thread = GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
            if thread != 0 {
                self.front = Some(SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE, None, Some(heard), pid, thread, WINEVENT_OUTOFCONTEXT));
            }
        }
    }

    /// Something changed (`moved`: only where this window is): look, and for a moment more.
    fn stir(&mut self, moved: Option<HWND>) {
        self.still = 0;
        if let Some(h) = moved.filter(|_| self.moving.is_empty()) {
            let thread = |h| unsafe { GetWindowThreadProcessId(h, None) };
            // (Itself first: the list leaves some out, such as those kept from pictures.)
            self.moving = std::iter::once(h).chain(self.windows.iter().map(|w| w.0).filter(|&w| thread(w) == thread(h))).collect();
            if let Some(hook) = self.front.take() {
                unsafe { _ = UnhookWinEvent(hook) };
            }
        }
        self.whole = true;
        let now = Instant::now();
        self.next = Some(self.last.map_or(now, |t| (t + PACE).max(now)));
    }
}
