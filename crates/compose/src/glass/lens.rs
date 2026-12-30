//! What the liquid glasses of one monitor share: what is behind them (behind.rs) and what they are bent with (bend.rs). It is made with the first of them and goes with the last, and nothing of it is kept while none is seen.
//!
//! The compositor does all of it. What runs here is told by who moves a glass, and once more when that one has stopped: which part of
//! the monitor is seen through glass, and how much room each needs. Whatever fails, the glass goes on showing the blur.
use crate::Shape;
use crate::behind::{Scene, Seen, listen};
use crate::bend::{Bend, NEAR, Tools};
use crate::cloth::Cloth;
use lumbak_core::edge::Edge;
use lumbak_core::spring::Motion;
use lumbak_core::tint::Dye;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Instant;
use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::System::{DispatcherQueue, DispatcherQueueTimer};
use windows::UI::Composition::{CompositionPropertySet, Compositor, ContainerVisual};
use windows::Win32::Foundation::{E_FAIL, HWND, RECT};
use windows::core::{Result, h};
use windows_numerics::Vector2;

/// How far a shadow reaches out of its glass, px at 100 %.
pub const REACH: f32 = 24.0;
/// How long the bend takes to come over the blur: a picture of a window is empty for a frame.
const COMES: i64 = 160;
/// While something moves, how often it is seen whether it has stopped.
const REST: i64 = 120;

pub struct Lens {
    showing: HWND,
    comp: Compositor,
    queue: DispatcherQueue,
    monitor: RECT,
    edge: Edge,
    scale: f32,
    pub tools: Tools,
    /// As big as the monitor, on no window.
    pub source: ContainerVisual,
    /// While something is seen through one of the glasses.
    scene: RefCell<Option<Scene>>,
    panes: RefCell<Vec<Pane>>,
    /// "on": 1 once there is something behind, 0 before and if it fails. And the pointer the edges shine by: see `Of::state`.
    pub state: CompositionPropertySet,
    on: Cell<bool>,
    /// Where the pointer was last said to be.
    lit: Cell<Option<(f32, f32)>>,
    /// The monitor is ours, and not a full-screen app's; and all of the glass lets nothing through.
    ours: Cell<bool>,
    solid: Cell<bool>,
    rest: DispatcherQueueTimer,
    /// The windows there were when last told, and whether something of ours is over them all.
    told: RefCell<Vec<Seen>>,
    hidden: Cell<bool>,
}

/// A glass: where it is at any time and where it will stop, and how far its row goes to the left, and will be. (Up, if it stands.)
pub struct Pane {
    pub bend: Rc<Bend>,
    pub moves: [Motion; 5],
    pub to: Shape,
    pub slid: Option<(Motion, f32)>,
    /// If it is on its way out: when nothing is seen of it any more.
    pub gone: Option<Instant>,
    /// The edge it is [hooked](crate::Glass::hook) to: it goes on past that by as much as it is round.
    pub hooked: Option<Edge>,
    /// How much further along its row it may go, at each end, by what grows in it ([`crate::Swell`]).
    pub more: f32,
}

impl Pane {
    fn moving(&self, now: Instant) -> bool {
        let going = |m: &Motion, end: f32| (m.value(now) - end).abs() > 0.4 || m.velocity(now).abs() > 15.0;
        self.gone.is_some() || self.moves.iter().zip(self.to.numbers()).any(|(m, (_, end))| going(m, end)) || self.slid.is_some_and(|(m, end)| going(&m, end))
    }

    /// The part of the screens seen through it, once it is still.
    fn part(&self, monitor: &RECT, edge: Edge, near: f32) -> RECT {
        let (back, up) = edge.pair((self.slid.map_or(0.0, |(_, end)| end), 0.0));
        let (x, y) = (monitor.left as f32 + self.to.x - back, monitor.top as f32 + self.to.y - up);
        let (dx, dy) = edge.pair((near + self.more, near));
        RECT { left: (x - dx) as i32, top: (y - dy) as i32, right: (x + self.to.w + dx).ceil() as i32, bottom: (y + self.to.h + dy).ceil() as i32 }
    }

    /// What is behind, from where it is now to where it will stop, and what a spring may go past that.
    fn fit(&self, tools: &Tools, now: Instant, moving: bool, stands: bool) -> Result<()> {
        let ends = |of: &dyn Fn(usize) -> f32, slid: f32| {
            let (back, up) = if stands { (0.0, slid) } else { (slid, 0.0) };
            let (x, y) = (of(0) - back, of(1) - up);
            let r = of(4);
            let [left, top, right, foot] = match self.hooked {
                Some(Edge::Bottom) => [0.0, 0.0, 0.0, r],
                Some(Edge::Top) => [0.0, r, 0.0, 0.0],
                Some(Edge::Left) => [r, 0.0, 0.0, 0.0],
                Some(Edge::Right) => [0.0, 0.0, r, 0.0],
                None => [0.0; 4],
            };
            let (dx, dy) = if stands { (0.0, self.more) } else { (self.more, 0.0) };
            [x - left - dx, y - top - dy, x + of(2) + right + dx, y + of(3) + foot + dy]
        };
        let (to, slid) = (self.to.numbers(), self.slid.map_or(0.0, |(_, end)| end));
        let to = ends(&|i| to[i].1, slid);
        if !moving {
            return self.bend.fit(tools, to, to, self.to.r, false);
        }
        let is = ends(&|i| self.moves[i].value(now), self.slid.map_or(0.0, |(m, _)| m.value(now)));
        let past = |i: usize, low: bool| {
            let more = 0.04 * (is[i] - to[i]).abs();
            if low { is[i].min(to[i]) - more } else { is[i].max(to[i]) + more }
        };
        self.bend.fit(tools, [past(0, true), past(1, true), past(2, false), past(3, false)], to, self.to.r, true)
    }
}

thread_local! {
    /// All there are on this thread.
    static ALL: RefCell<Vec<Weak<Lens>>> = const { RefCell::new(Vec::new()) };
}

fn each(job: impl Fn(&Lens)) {
    let all: Vec<_> = ALL.with_borrow(|all| all.iter().filter_map(Weak::upgrade).collect());
    all.iter().for_each(|lens| job(lens));
}

/// All of the glass goes to that dye.
pub fn dye(to: Dye) {
    each(|lens| {
        lens.solid.set(to.is_solid());
        // (Solid, it is seen through until the dye has covered it.)
        if to.is_solid() { _ = lens.rest.Start() } else { lens.step() }
    });
}

/// What is behind all of it is so many times more blurred than it is by itself.
pub fn blur(to: f32) {
    each(|lens| _ = crate::cloth::fade(&lens.comp, &lens.state, to));
}

/// These are the windows there are, for the glass on that one.
pub fn look(showing: isize, windows: &[Seen]) {
    each(|lens| {
        if lens.showing.0 as isize == showing {
            lens.look(windows);
        }
    });
}

impl Lens {
    pub fn new(cloth: &Cloth, showing: HWND, monitor: RECT, scale: f32, edge: Edge) -> Result<Rc<Self>> {
        let (comp, queue) = (&cloth.comp, DispatcherQueue::GetForCurrentThread()?);
        let tools = Tools::new(comp, cloth.surfaces.get().ok_or(E_FAIL)?, scale, edge.stands())?;
        let (source, state, rest) = (comp.CreateContainerVisual()?, comp.CreatePropertySet()?, queue.CreateTimer()?);
        // (Cut to the monitor: the blur would have the next one's in it.)
        source.SetSize(Vector2 { X: (monitor.right - monitor.left) as f32, Y: (monitor.bottom - monitor.top) as f32 })?;
        source.SetClip(&comp.CreateInsetClip()?)?;
        [h!("on"), h!("lit"), h!("lx"), h!("ly")].into_iter().try_for_each(|name| state.InsertScalar(name, 0.0))?;
        state.InsertScalar(h!("blur"), cloth.liquid())?;
        rest.SetInterval(TimeSpan { Duration: REST * 10_000 })?;
        rest.SetIsRepeating(false)?;
        let of = showing.0 as isize;
        rest.Tick(&TypedEventHandler::new(move |_, _| {
            each(|lens| if lens.showing.0 as isize == of { lens.step() });
            Ok(())
        }))?;
        let lens = Rc::new(Lens { showing, comp: comp.clone(), queue, monitor, edge, scale, tools, source, scene: RefCell::default(), panes: RefCell::default(), state, on: Cell::new(false), lit: Cell::default(), ours: Cell::new(true), solid: Cell::new(cloth.dye().is_solid()), rest, told: RefCell::default(), hidden: Cell::new(false) });
        ALL.with_borrow_mut(|all| {
            all.retain(|one| one.strong_count() > 0);
            all.push(Rc::downgrade(&lens));
        });
        Ok(lens)
    }

    /// This glass moves like this from now on.
    pub fn lay(&self, pane: Pane) {
        let mut panes = self.panes.borrow_mut();
        match panes.iter_mut().find(|p| Rc::ptr_eq(&p.bend, &pane.bend)) {
            Some(p) => *p = pane,
            None => panes.push(pane),
        }
        drop(panes);
        self.step();
    }

    pub fn forget(&self, bend: &Rc<Bend>) {
        self.panes.borrow_mut().retain(|p| !Rc::ptr_eq(&p.bend, bend));
        self.step();
    }

    /// The monitor is somebody else's (a full-screen app), or ours again.
    pub fn show(&self, on: bool) {
        self.ours.set(on);
        self.step();
    }

    /// See to what is behind, as the glasses are now: while one moves all there is counts, and once they are still only what is
    /// under one (the rest would have the glass drawn again for all it paints).
    fn step(&self) {
        let (now, near, all) = (Instant::now(), NEAR * self.scale, self.monitor);
        let mut panes = self.panes.borrow_mut();
        panes.retain(|pane| pane.gone.is_none_or(|then| now < then));
        let mut moving = false;
        for pane in &*panes {
            let goes = pane.moving(now);
            moving |= goes;
            _ = pane.fit(&self.tools, now, goes, self.edge.stands());
        }
        if moving {
            _ = self.rest.Start();
        }
        let parts: Vec<RECT> = if moving { vec![all] } else { panes.iter().map(|p| p.part(&all, self.edge, near)).filter(|p| meet(p, &all)).collect() };
        let seen = self.ours.get() && !parts.is_empty();
        let mut scene = self.scene.borrow_mut();
        if !seen || self.solid.get() && (!moving || scene.is_none()) {
            if scene.take().is_some() {
                listen(self.showing.0 as isize, None);
            }
            // (Through solid glass nothing is seen: its light stays.)
            drop(scene);
            return self.turn(seen);
        }
        match &mut *scene {
            Some(scene) => scene.through(parts),
            None => {
                *scene = Some(Scene::new(&self.comp, self.showing, self.source.clone(), all, parts));
                listen(self.showing.0 as isize, Some(self.queue.clone()));
            }
        }
    }

    fn look(&self, windows: &[Seen]) {
        self.told.replace(windows.to_vec());
        self.see();
    }

    /// Something of ours hides the windows there are: only the desktop is seen; or not any more.
    pub fn hide(&self, on: bool) {
        if self.hidden.replace(on) != on {
            self.see();
        }
    }

    fn see(&self) {
        let told = self.told.borrow();
        let windows: &[Seen] = if self.hidden.get() { &[] } else { &told };
        let there = self.scene.borrow_mut().as_mut().is_some_and(|scene| scene.look(windows));
        if there {
            self.turn(true);
        }
    }

    /// The pointer is there, px of the monitor, or on nothing of ours: the edges near it shine. (A few px are nothing to follow.)
    pub fn light(&self, at: Option<(f32, f32)>) -> Result<()> {
        const GOES: i64 = 140;
        let was = self.lit.get();
        if at.is_none() && was.is_none() || at.zip(was).is_some_and(|(at, was)| (at.0 - was.0).hypot(at.1 - was.1) < 3.0 * self.scale) {
            return Ok(());
        }
        self.lit.set(at);
        let go = |name, to: f32| -> Result<()> {
            let way = self.comp.CreateScalarKeyFrameAnimation()?;
            way.InsertKeyFrame(1.0, to)?;
            way.SetDuration(TimeSpan { Duration: GOES * 10_000 })?;
            self.state.StartAnimation(name, &way)
        };
        if let Some((x, y)) = at {
            // (It comes where the pointer is, and only then goes with it.)
            for (name, to) in [(h!("lx"), x), (h!("ly"), y)] {
                if was.is_some() { go(name, to)? } else { crate::rest(&self.comp, &self.state, name, to)? }
            }
        }
        if at.is_some() != was.is_some() { go(h!("lit"), if at.is_some() { 1.0 } else { 0.0 }) } else { Ok(()) }
    }

    /// For measuring: that is all there is behind, and nobody asks what windows there are.
    #[cfg(test)]
    pub(crate) fn only(&self, what: &ContainerVisual) -> Result<()> {
        self.solid.set(true);
        self.step();
        self.source.Children()?.InsertAtTop(what)?;
        self.turn(true);
        Ok(())
    }

    /// The bend comes over the blur; or it is gone at once, seen by nobody.
    pub(crate) fn turn(&self, on: bool) {
        if self.on.replace(on) == on {
            return;
        }
        _ = if on { self.comes() } else { crate::rest(&self.comp, &self.state, h!("on"), 0.0) };
    }

    fn comes(&self) -> Result<()> {
        let comes = self.comp.CreateScalarKeyFrameAnimation()?;
        comes.InsertKeyFrame(0.0, 0.0)?;
        comes.InsertKeyFrame(1.0, 1.0)?;
        comes.SetDuration(TimeSpan { Duration: COMES * 10_000 })?;
        self.state.StartAnimation(h!("on"), &comes)
    }
}

impl Drop for Lens {
    fn drop(&mut self) {
        _ = self.rest.Stop();
        listen(self.showing.0 as isize, None);
    }
}

pub(crate) fn meet(a: &RECT, b: &RECT) -> bool {
    a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top
}

#[cfg(test)]
pub(crate) mod tests;
