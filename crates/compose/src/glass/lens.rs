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
pub(crate) mod tests {
    use super::*;
    use crate::{Engine, Glass, Look, Painter, Screen, Shot, Slide, Stem, Swing, Water, shot};
    use lumbak_core::melt::Rest;
    use windows::UI::Color;
    use windows_numerics::Vector3;

    const TINT: Color = Color { A: 120, R: 22, G: 26, B: 34 };
    const PANE: Color = Color { A: 176, R: 18, G: 20, B: 28 };
    const SIZE: (i32, i32) = (640, 420);

    /// Stripes both ways, made up: a window placed off the desktop has no picture.
    pub(crate) fn stripes(comp: &Compositor) -> Result<ContainerVisual> {
        let all = comp.CreateContainerVisual()?;
        let part = |at: [i32; 4], [r, g, b]: [u8; 3]| -> Result<()> {
            let v = comp.CreateSpriteVisual()?;
            v.SetOffset(Vector3 { X: at[0] as f32, Y: at[1] as f32, Z: 0.0 })?;
            v.SetSize(Vector2 { X: at[2] as f32, Y: at[3] as f32 })?;
            v.SetBrush(&comp.CreateColorBrushWithColor(Color { A: 255, R: r, G: g, B: b })?)?;
            all.Children()?.InsertAtTop(&v)
        };
        let tints = [[230, 90, 60], [240, 240, 240], [60, 180, 80], [30, 35, 40], [60, 150, 230], [240, 200, 40]];
        (0..16).try_for_each(|n| part([n * 40, 0, 40, SIZE.1], tints[n as usize % 6]))?;
        (0..14).try_for_each(|n| part([0, n * 30, SIZE.0, 6], [20; 3]))?;
        all.SetComment(h!("wall"))?;
        Ok(all)
    }

    /// The shadow of a glass goes under all there is on its screen. For it to be seen the wall goes under that again.
    fn wall_down(screen: &Screen) -> Result<()> {
        let all = screen.root().Children()?;
        let Some(wall) = (&all).into_iter().find(|one| one.Comment().is_ok_and(|name| name == *h!("wall"))) else { return Ok(()) };
        all.Remove(&wall)?;
        all.InsertAtBottom(&wall)
    }

    /// A monitor that isn't there with stripes on it, and the same behind its liquid glass once there is some.
    fn wall(engine: &Engine, edge: Edge, scale: f32) -> Result<Screen> {
        _ = Painter::new(engine)?;
        let mut screen = Screen::unseen(engine, SIZE.0, SIZE.1, scale)?;
        screen.edge = edge;
        screen.under(&stripes(&engine.comp)?)?;
        Ok(screen)
    }

    /// Liquid, and seen to be.
    fn liquid(engine: &Engine, screen: &Screen, glass: &Glass) -> Result<()> {
        glass.look(screen, Look::Liquid)?;
        wall_down(screen)?;
        let lens = screen.lens(&engine.cloth)?;
        if lens.source.Children()?.Count()? == 0 {
            lens.source.Children()?.InsertAtTop(&stripes(&engine.comp)?)?;
        }
        lens.turn(true);
        Ok(())
    }

    /// The most two pictures differ in a px, and how much they do in all of `at` on average.
    fn apart(a: &Shot, b: &Shot, at: Shape) -> (u8, f32) {
        let px = (at.y as i32..(at.y + at.h) as i32).flat_map(|y| (at.x as i32..(at.x + at.w) as i32).map(move |x| (x, y)));
        let all: Vec<u8> = px.flat_map(|(x, y)| a.at(x, y).into_iter().zip(b.at(x, y)).take(3).map(|(a, b)| a.abs_diff(b)).collect::<Vec<_>>()).collect();
        (all.iter().copied().max().unwrap_or(0), all.iter().map(|v| f32::from(*v)).sum::<f32>() / all.len() as f32)
    }

    const PILL: Shape = Shape { x: 30.0, y: 374.0, w: 260.0, h: 36.0, r: 18.0 };
    const PANEL: Shape = Shape { x: 200.0, y: 60.0, w: 300.0, h: 340.0, r: 26.0 };

    /// A pill that grew into a panel is as a panel made there, and back a pill as one made there. `slid`: in a row that has gone
    /// that far.
    fn goes(edge: Edge, scale: f32, slid: f32) -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let pill = if edge.stands() { Shape { x: 10.0, y: 80.0, w: 44.0, h: 260.0, r: 20.0 } } else { PILL };
        let seen = |from: Shape, to: Shape| -> Result<Shot> {
            let screen = wall(&engine, edge, scale)?;
            let glass = Glass::new(&engine, &screen, from, TINT)?;
            if slid > 0.0 {
                let slide = Rc::new(Slide::new(&painter, &screen)?);
                glass.ride(&slide)?;
                slide.go(slid, slid)?;
                glass.put(from)?;
            }
            liquid(&engine, &screen, &glass)?;
            glass.go(to)?;
            shot(&screen, 900)
        };
        for (from, to, name) in [(pill, PANEL, "panel"), (PANEL, pill, "pill")] {
            let (moved, made) = (seen(from, to)?, seen(to, to)?);
            moved.keep(&format!("liquid-{edge:?}-{slid}-{name}"))?;
            let (most, all) = apart(&moved, &made, to);
            assert!(most <= 12 && all < 0.5, "{edge:?} at {scale}, {name}: {most} {all}");
        }
        Ok(())
    }

    #[test]
    fn the_bend_goes_with_its_glass_at_the_bottom() -> Result<()> {
        goes(Edge::Bottom, 1.0, 0.0)
    }

    #[test]
    fn the_bend_goes_with_its_glass_at_the_top_of_a_monitor_at_150() -> Result<()> {
        goes(Edge::Top, 1.5, 0.0)
    }

    #[test]
    fn the_bend_goes_with_its_glass_at_the_left() -> Result<()> {
        goes(Edge::Left, 1.0, 0.0)
    }

    #[test]
    fn the_bend_goes_with_its_glass_at_the_right_of_a_monitor_at_150() -> Result<()> {
        goes(Edge::Right, 1.5, 0.0)
    }

    #[test]
    fn the_bend_goes_with_its_glass_in_a_row_that_slid() -> Result<()> {
        goes(Edge::Bottom, 1.0, 70.0)
    }

    #[test]
    fn the_bend_goes_with_its_glass_in_a_row_that_stands_and_slid() -> Result<()> {
        goes(Edge::Left, 1.0, 70.0)
    }

    const LOW: Shape = Shape { x: 180.0, y: 370.0, w: 240.0, h: 40.0, r: 20.0 };
    const HIGH: Shape = Shape { x: 110.0, y: 60.0, w: 380.0, h: 350.0, r: 26.0 };

    /// A glass on its way, wherever it is going, is px for px the one that is still there: told to go and held where it is, for it to be seen. So its rim,
    /// its light, what it bends and its shadow are its shape's alone, at any point of its way: as it leaves, half way, told to go back, and there.
    fn looks_the_same(edge: Edge, scale: f32) -> Result<()> {
        let engine = Engine::new()?;
        let (low, high) = if edge.stands() {
            (Shape { x: 20.0, y: 90.0, w: LOW.h * scale, h: LOW.w, r: LOW.r * scale }, Shape { x: 20.0, y: 40.0, w: 380.0, h: 340.0, r: HIGH.r * scale })
        } else {
            (Shape { y: LOW.y + LOW.h * (1.0 - scale), h: LOW.h * scale, r: LOW.r * scale, ..LOW }, Shape { r: HIGH.r * scale, ..HIGH })
        };
        let part = |much: f32| {
            let [x, y, w, h, r] = std::array::from_fn(|i| low.numbers()[i].1 + (high.numbers()[i].1 - low.numbers()[i].1) * much);
            Shape { x: x.round(), y: y.round(), w: w.round(), h: h.round(), r }
        };
        let aside = |at: Shape| if edge.stands() { Shape { y: at.y - 40.0, ..at } } else { Shape { x: at.x + 90.0, ..at } };
        let screen = wall(&engine, edge, scale)?;
        let glass = Glass::new(&engine, &screen, low, TINT)?;
        liquid(&engine, &screen, &glass)?;
        for (much, name) in [(0.0, "pill"), (0.12, "leaves"), (0.5, "half"), (1.0, "panel")] {
            let at = part(much);
            glass.be(at)?;
            let still = shot(&screen, 700)?;
            still.keep(&format!("way-{edge:?}-{name}-still"))?;
            for (n, to) in [aside(at), high, low].into_iter().filter(|to| *to != at).enumerate() {
                glass.go_as(to, Swing::alone().after(5.0))?;
                let goes = shot(&screen, 400)?;
                goes.keep(&format!("way-{edge:?}-{name}-{n}"))?;
                let (most, all) = apart(&still, &goes, Shape { x: 0.0, y: 0.0, w: SIZE.0 as f32, h: SIZE.1 as f32, r: 0.0 });
                // (What is behind is blurred with more around it: a hair apart in all of it.)
                assert!(most <= 8 && all < 0.4, "{edge:?} at {scale}, {name}, on its way to {to:?}: {most} {all}");
            }
        }
        Ok(())
    }

    #[test]
    fn a_glass_on_its_way_looks_as_one_that_is_there() -> Result<()> {
        looks_the_same(Edge::Bottom, 1.0)
    }

    #[test]
    fn a_glass_on_its_way_looks_as_one_that_is_there_at_a_side_of_a_monitor_at_150() -> Result<()> {
        looks_the_same(Edge::Left, 1.5)
    }

    /// As the springs take it, from there to there and, if it is told so 80 ms later, somewhere else: at each moment of its way the rim is as bright and
    /// what is behind as bent as in the one that was still, or in the one that will be.
    fn never_dips(name: &str, from: Shape, to: Shape, then: Option<Shape>) -> Result<Vec<Shot>> {
        let engine = Engine::new()?;
        _ = Painter::new(&engine)?;
        // At the left one colour; at the right white, that ends 12 px over the foot of the glass, and black.
        let ground = || -> Result<ContainerVisual> {
            let all = engine.comp.CreateContainerVisual()?;
            for ([x, y, w, h], [r, g, b]) in [([0.0, 0.0, 300.0, 420.0], [30, 60, 140]), ([300.0, 0.0, 340.0, 420.0], [0; 3]), ([300.0, 0.0, 340.0, 398.0], [255; 3])] {
                let v = engine.comp.CreateSpriteVisual()?;
                v.SetOffset(Vector3 { X: x, Y: y, Z: 0.0 })?;
                v.SetSize(Vector2 { X: w, Y: h })?;
                v.SetBrush(&engine.comp.CreateColorBrushWithColor(Color { A: 255, R: r, G: g, B: b })?)?;
                all.Children()?.InsertAtTop(&v)?;
            }
            all.SetComment(h!("wall"))?;
            Ok(all)
        };
        let times: Vec<u64> = std::iter::once(700).chain((1..=30).map(|n| 700 + n * 16)).chain([1900]).collect();
        let screen = Screen::unseen(&engine, SIZE.0, SIZE.1, 1.0)?;
        screen.under(&ground()?)?;
        let glass = Glass::new(&engine, &screen, from, TINT)?;
        glass.look(&screen, Look::Liquid)?;
        wall_down(&screen)?;
        screen.lens(&engine.cloth)?.only(&ground()?)?;
        let film = crate::shot::film(&screen, &times, |n| match (n, then) {
            (0, _) => glass.go(to),
            (5, Some(then)) => glass.go(then),
            _ => Ok(()),
        })?;
        for (n, one) in film.iter().enumerate() {
            one.keep(&format!("film-{name}-{n:02}"))?;
        }
        // How much light there is in the last px of the glass over its foot, in each half: the rim's own, and what is bent into it.
        let rim = |shot: &Shot, x: i32| (404..410).flat_map(|y| shot.at(x, y)).map(f32::from).sum::<f32>();
        let ends = [&film[0], &film[film.len() - 1]];
        for (n, one) in film.iter().enumerate() {
            for x in [270, 340] {
                let least = ends.map(|end| rim(end, x)).into_iter().fold(f32::MAX, f32::min);
                assert!(rim(one, x) > 0.93 * least, "{name}, {} ms, at {x}: {} and not {least}", times[n], rim(one, x));
            }
        }
        Ok(film)
    }

    const BESIDE: Shape = Shape { x: LOW.x + 50.0, ..LOW };

    /// And one that only slides is the same all the way.
    #[test]
    fn the_rim_never_dips_as_it_slides() -> Result<()> {
        let film = never_dips("slides", LOW, BESIDE, None)?;
        // (Two columns that are always under it.)
        let most = |one: &Shot| [270.0, 340.0].map(|x| apart(one, &film[0], Shape { x, y: 360.0, w: 1.0, h: 60.0, r: 0.0 }).0);
        assert!(film.iter().flat_map(most).all(|most| most <= 3), "{:?}", film.iter().map(most).collect::<Vec<_>>());
        Ok(())
    }

    #[test]
    fn the_rim_never_dips_as_it_grows() -> Result<()> {
        never_dips("grows", LOW, HIGH, None).map(drop)
    }

    #[test]
    fn the_rim_never_dips_as_it_shrinks() -> Result<()> {
        never_dips("shrinks", HIGH, LOW, None).map(drop)
    }

    #[test]
    fn the_rim_never_dips_as_it_turns_back() -> Result<()> {
        never_dips("turns", LOW, HIGH, Some(LOW)).map(drop)
    }

    #[test]
    fn the_rim_never_dips_told_to_grow_as_it_slides() -> Result<()> {
        never_dips("again", LOW, BESIDE, Some(HIGH)).map(drop)
    }

    /// In a row too long for its screen, veiled, it is as it was; and it stays so as the row slides.
    #[test]
    fn it_is_the_same_veiled_and_as_its_row_slides() -> Result<()> {
        let engine = Engine::new()?;
        let (painter, screen) = (Painter::new(&engine)?, wall(&engine, Edge::Bottom, 1.0)?);
        let slide = Rc::new(Slide::new(&painter, &screen)?);
        let glass = Glass::new(&engine, &screen, PILL, TINT)?;
        glass.ride(&slide)?;
        slide.go(0.0, 300.0)?;
        liquid(&engine, &screen, &glass)?;
        let before = shot(&screen, 700)?;
        glass.veil(true)?;
        let times: Vec<u64> = (0..=20).map(|n| 700 + n * 16).chain([1700]).collect();
        let film = crate::shot::film(&screen, &times, |n| if n == 0 { slide.go(60.0, 300.0) } else { Ok(()) })?;
        film.iter().enumerate().try_for_each(|(n, one)| one.keep(&format!("veil-{n:02}")))?;
        // (Its round ends are smoothed once more: a hair in the very outline.)
        let all = apart(&before, &film[0], Shape { x: 0.0, y: 340.0, w: 330.0, h: 80.0, r: 0.0 }).1;
        assert!(all < 0.15, "{all}");
        // (A piece of it that is always under it, with the rim and the shadow over and under that.)
        for (one, ms) in film.iter().zip(&times) {
            let most = apart(&before, one, Shape { x: 90.0, y: 350.0, w: 100.0, h: 70.0, r: 0.0 }).0;
            assert!(most <= 3, "{ms} ms: {most}");
        }
        Ok(())
    }

    /// Each of its corners is the mirror of the others, whatever hair of a px a spring stopped at: Windows leaves some in steps if one of the pieces the edge is
    /// painted in ends right where the curve begins, or is next to nothing.
    #[test]
    fn its_corners_are_alike() -> Result<()> {
        let engine = Engine::new()?;
        _ = Painter::new(&engine)?;
        let ground = || -> Result<ContainerVisual> {
            let (all, v) = (engine.comp.CreateContainerVisual()?, engine.comp.CreateSpriteVisual()?);
            v.SetSize(Vector2 { X: SIZE.0 as f32, Y: SIZE.1 as f32 })?;
            v.SetBrush(&engine.comp.CreateColorBrushWithColor(Color { A: 255, R: 90, G: 110, B: 130 })?)?;
            all.Children()?.InsertAtTop(&v)?;
            Ok(all)
        };
        for (edge, at) in [(Edge::Bottom, LOW), (Edge::Bottom, PANEL), (Edge::Left, Shape { x: 60.0, y: 60.0, w: 40.0, h: 260.0, r: 20.0 })] {
            for by in [0.0, 3e-5, -3e-5] {
                let mut screen = Screen::unseen(&engine, SIZE.0, SIZE.1, 1.0)?;
                screen.edge = edge;
                screen.under(&ground()?)?;
                let glass = Glass::new(&engine, &screen, Shape { x: at.x + by, y: at.y - by, w: at.w - 2.0 * by, h: at.h + by, r: at.r }, TINT)?;
                glass.look(&screen, Look::Liquid)?;
                glass.shadow(false, 1)?;
                let lens = screen.lens(&engine.cloth)?;
                lens.only(&ground()?)?;
                // (The light comes from one side.)
                lens.panes.borrow().iter().try_for_each(|pane| pane.bend.light.SetIsVisible(false))?;
                let seen = shot(&screen, 400)?;
                let ([l, t], [w, h]) = ([at.x as i32, at.y as i32], [at.w as i32, at.h as i32]);
                for (x, y) in (0..20).flat_map(|y| (0..20).map(move |x| (x, y))) {
                    let all = [seen.at(l + x, t + y), seen.at(l + w - 1 - x, t + y), seen.at(l + x, t + h - 1 - y), seen.at(l + w - 1 - x, t + h - 1 - y)];
                    assert!(all.iter().flat_map(|one| one.iter().zip(all[0])).all(|(a, b)| a.abs_diff(b) <= 8), "{edge:?} {at:?} {by}, {x}, {y} in: {all:?}");
                }
            }
        }
        Ok(())
    }

    /// One that leaves goes as one from the first frame on: what it bends, its rim and its shadow, none of them before the others.
    #[test]
    fn it_leaves_with_its_edge() -> Result<()> {
        let engine = Engine::new()?;
        for name in ["fades", "sheds"] {
            let goes = |glass: &Glass| if name == "fades" { glass.fade(0.0) } else { glass.shed(true, false) };
            let screen = wall(&engine, Edge::Bottom, 1.0)?;
            let nothing = shot(&screen, 300)?;
            let glass = Glass::new(&engine, &screen, HIGH, TINT)?;
            liquid(&engine, &screen, &glass)?;
            let times = [700, 716, 732, 748, 764, 780, 796, 1300];
            let film = crate::shot::film(&screen, &times, |n| if n == 0 { goes(&glass) } else { Ok(()) })?;
            for (n, one) in film.iter().enumerate() {
                one.keep(&format!("leaves-{name}-{n}"))?;
                // How much of the way to nothing each has gone.
                let line = |y: f32, h: f32| Shape { x: HIGH.x + 40.0, y, w: HIGH.w - 80.0, h, r: 0.0 };
                let gone = [line(200.0, 60.0), line(HIGH.y, 3.0), line(HIGH.y + HIGH.h + 1.0, 6.0)].map(|at| apart(one, &film[0], at).1 / apart(&nothing, &film[0], at).1);
                let apart = gone.into_iter().fold(0.0, f32::max) - gone.into_iter().fold(1.0, f32::min);
                assert!(apart < 0.2, "{name}, {} ms: middle, rim and shadow {gone:?}", times[n] - 700);
            }
            assert!(apart(&nothing, &film[film.len() - 1], HIGH).0 <= 3, "{name}");
        }
        Ok(())
    }

    /// Where Windows makes no pictures of windows the liquid look is the blur, px for px; and so is it while nobody sees it.
    #[test]
    fn with_nothing_to_bend_it_is_the_blur() -> Result<()> {
        let ours = Engine::new()?;
        let comp = Compositor::new()?;
        let refused = Engine { _queue: ours._queue.clone(), cloth: crate::cloth::Cloth::new(&comp)?.into(), comp };
        for (engine, hidden) in [(&refused, false), (&ours, true)] {
            let of = |look: Look| -> Result<Shot> {
                let screen = wall(engine, Edge::Bottom, 1.0)?;
                let glass = Glass::new(engine, &screen, PILL, TINT)?;
                glass.look(&screen, look)?;
                if hidden {
                    screen.lens(&engine.cloth)?.show(false);
                }
                shot(&screen, 500)
            };
            let inside = Shape { x: PILL.x + 4.0, y: PILL.y + 4.0, w: PILL.w - 8.0, h: PILL.h - 8.0, r: 0.0 };
            let (most, _) = apart(&of(Look::Glass)?, &of(Look::Liquid)?, inside);
            // (With other pictures being made Windows' own blur isn't the same each time.)
            assert!(most <= 3, "hidden {hidden}: {most}");
        }
        Ok(())
    }

    /// Darkest at the glass and nothing where it ends; a little lower than the glass.
    #[test]
    fn there_is_a_shadow_around_it() -> Result<()> {
        let engine = Engine::new()?;
        _ = Painter::new(&engine)?;
        let screen = Screen::unseen(&engine, SIZE.0, SIZE.1, 1.0)?;
        let glass = Glass::new(&engine, &screen, PANEL, PANE)?;
        liquid(&engine, &screen, &glass)?;
        let seen = shot(&screen, 700)?;
        let dark = |x: i32, y: i32| seen.at(x, y)[3];
        assert!((30..45).contains(&dark(199, 230)) && dark(188, 230) < dark(195, 230) && dark(174, 230) == 0, "{} {}", dark(199, 230), dark(188, 230));
        assert!(dark(350, 401) > dark(350, 58) && seen.at(199, 230)[..3] == [0; 3]);
        Ok(())
    }

    /// Out of the monitor, or with a full-screen app on it, no picture of a window is kept; and back they come.
    #[test]
    fn nothing_is_kept_while_nobody_sees_it() -> Result<()> {
        let engine = Engine::new()?;
        let screen = wall(&engine, Edge::Bottom, 1.0)?;
        let glass = Glass::new(&engine, &screen, PILL, TINT)?;
        glass.look(&screen, Look::Liquid)?;
        let lens = screen.lens(&engine.cloth)?;
        let kept = || lens.scene.borrow().is_some();
        assert!(kept());
        glass.put(Shape { y: SIZE.1 as f32 + 30.0, ..PILL })?;
        assert!(!kept() && !lens.on.get());
        glass.put(PILL)?;
        assert!(kept());
        screen.show(false);
        assert!(!kept());
        drop(glass);
        assert!(lens.panes.borrow().is_empty());
        Ok(())
    }

    /// Two that run together begin as the two they were and end as the one they are, with nothing to be seen of the change.
    #[test]
    fn two_that_run_together_begin_and_end_as_glasses() -> Result<()> {
        let engine = Engine::new()?;
        let [one, two] = [Shape { w: 150.0, ..PILL }, Shape { x: 188.0, w: 200.0, ..PILL }];
        let whole = Shape { w: 358.0, ..PILL };
        let (apart_, joined) = (Rest::two((30.0, 180.0), (188.0, 388.0)), Rest::one((30.0, 388.0), 184.0, 36.0));
        let screen = wall(&engine, Edge::Bottom, 1.0)?;
        let glasses = [Glass::new(&engine, &screen, one, TINT)?, Glass::new(&engine, &screen, two, TINT)?];
        glasses.iter().try_for_each(|glass| liquid(&engine, &screen, glass))?;
        glasses.iter().try_for_each(|glass| glass.shadow(false, 1))?;
        let before = shot(&screen, 700)?;
        let mut water = Water::new(&screen, [&glasses[0], &glasses[1]], apart_, TINT, Look::Liquid, 1.0)?;
        let starts = shot(&screen, 700)?;
        starts.keep("water-starts")?;
        water.go(joined)?;
        for ms in [60, 110] {
            shot(&screen, ms)?.keep(&format!("water-{ms}"))?;
        }
        let ends = shot(&screen, 900)?;
        ends.keep("water-ends")?;
        let other = wall(&engine, Edge::Bottom, 1.0)?;
        let glass = Glass::new(&engine, &other, whole, TINT)?;
        liquid(&engine, &other, &glass)?;
        glass.shadow(false, 1)?;
        let single = shot(&other, 700)?;
        for (name, a, b) in [("starts", &before, &starts), ("ends", &ends, &single)] {
            // (Their very edge is cut by a path there and by a round box here, which Windows smooths each in its way; so it does in the blur.)
            let inside = |at: Shape| apart(a, b, Shape { x: at.x + at.r, w: at.w - 2.0 * at.r, ..at }).0;
            let (most, all) = (inside(one).max(inside(two)), apart(a, b, whole).1);
            assert!(most <= 12 && all < 0.4, "{name}: {most} {all}");
        }
        Ok(())
    }

    /// A panel that comes out of its pill begins as nothing and leaves the pill as it was, at each edge; and out, there is one glass
    /// from the panel through where they meet to the pill, with no line across.
    #[test]
    fn a_panel_comes_out_of_its_pill_and_goes_back() -> Result<()> {
        let engine = Engine::new()?;
        for edge in Edge::ALL {
            let screen = wall(&engine, edge, 1.0)?;
            let (deep, long) = (screen.deep(), screen.long());
            let pill = screen.turn(Shape { x: long / 2.0 - 90.0, y: deep - 48.0, w: 180.0, h: 36.0, r: 18.0 });
            let panel = screen.turn(Shape { x: long / 2.0 - 160.0, y: deep - 298.0, w: 320.0, h: 240.0, r: 26.0 });
            let small = Glass::new(&engine, &screen, pill, TINT)?;
            liquid(&engine, &screen, &small)?;
            let before = shot(&screen, 700)?;
            let big = small.another_new(&screen, Stem::begins(&screen, pill), TINT)?;
            big.under(&small)?;
            liquid(&engine, &screen, &big)?;
            assert!(Stem::joins(&screen, pill, panel));
            let mut stem = Stem::new(&screen, [&small, &big], TINT, Look::Liquid)?;
            let starts = shot(&screen, 700)?;
            big.go(panel)?;
            stem.follow(&screen, [&small, &big])?;
            shot(&screen, 70)?.keep(&format!("stem-{edge:?}-goes"))?;
            let out = shot(&screen, 900)?;
            out.keep(&format!("stem-{edge:?}-out"))?;
            big.go(Stem::begins(&screen, pill))?;
            stem.follow(&screen, [&small, &big])?;
            let back = shot(&screen, 1500)?;
            assert!(stem.over(), "{edge:?}");
            stem.ends(&small)?;
            drop(big);
            let ends = shot(&screen, 700)?;
            let inside = screen.turn(Shape { x: long / 2.0 - 72.0, y: deep - 48.0, w: 144.0, h: 36.0, r: 0.0 });
            before.keep(&format!("stem-{edge:?}-before"))?;
            // (While the two are joined it has no shadow, which is seen around its corners.)
            for (name, seen, most, all) in [("starts", &starts, 12, 1.5), ("back", &back, 12, 1.5), ("ends", &ends, 2, 0.1)] {
                seen.keep(&format!("stem-{edge:?}-{name}"))?;
                assert!(apart(&before, seen, inside).0 <= most && apart(&before, seen, pill).1 < all, "{edge:?} {name}: {:?}", apart(&before, seen, pill));
            }
            // (Where the two meet, that is not the wall; beside it, it is, in the shadow of the panel.)
            let at = |along: f32| screen.turn(Shape { x: long / 2.0 + along, y: deep - 53.0, w: 1.0, h: 1.0, r: 0.0 });
            assert!(apart(&before, &out, at(0.0)).0 > 20 && apart(&before, &out, at(130.0)).0 <= 40, "{edge:?}");
        }
        Ok(())
    }

    /// Solid, it is of its dye and lets nothing through but the light on its edge; undyed again it bends as before.
    #[test]
    fn solid_liquid_glass_shows_nothing_of_what_is_behind() -> Result<()> {
        let engine = Engine::new()?;
        let (painter, screen) = (Painter::new(&engine)?, wall(&engine, Edge::Bottom, 1.0)?);
        let glasses = [Glass::new(&engine, &screen, PILL, TINT)?, Glass::new(&engine, &screen, Shape { x: 320.0, ..PANEL }, PANE)?];
        glasses.iter().try_for_each(|glass| liquid(&engine, &screen, glass))?;
        let before = shot(&screen, 700)?;
        painter.dye(Dye::new(Some([88, 22, 40]), 100))?;
        let solid = shot(&screen, 900)?;
        solid.keep("liquid-solid")?;
        assert!((60..260).all(|x| solid.at(x, 392)[..3].iter().zip([40, 22, 88]).all(|(a, b)| a.abs_diff(b) <= 4)), "{:?}", solid.at(100, 392));
        // Nor are the pictures of the windows made again for one that moves.
        glasses[1].go(Shape { x: 300.0, ..PANEL })?;
        assert!(screen.lens(&engine.cloth)?.scene.borrow().is_none());
        glasses[1].put(Shape { x: 320.0, ..PANEL })?;
        painter.dye(Dye::default())?;
        assert!(apart(&before, &shot(&screen, 900)?, PILL).0 <= 2);
        Ok(())
    }

    /// More or less blurred is what is behind, as the user has it, in the glass there is and in that made later; and it is as it was again.
    #[test]
    fn liquid_glass_is_as_blurred_as_it_is_told() -> Result<()> {
        let engine = Engine::new()?;
        let (painter, screen) = (Painter::new(&engine)?, wall(&engine, Edge::Bottom, 1.0)?);
        let pill = Glass::new(&engine, &screen, PILL, TINT)?;
        liquid(&engine, &screen, &pill)?;
        let before = shot(&screen, 700)?;
        before.keep("liquid-blur-50")?;
        // How much it changes from each px to the next, along the middle of the pill.
        let sharp = |seen: &Shot| (60..260).map(|x| u32::from(seen.at(x, 384)[1].abs_diff(seen.at(x + 1, 384)[1]))).max().unwrap_or_default();
        let mut all = Vec::new();
        for chosen in [0, 100] {
            painter.blur(chosen)?;
            let panel = Glass::new(&engine, &screen, Shape { x: 320.0, ..PANEL }, PANE)?;
            liquid(&engine, &screen, &panel)?;
            let seen = shot(&screen, 900)?;
            seen.keep(&format!("liquid-blur-{chosen}"))?;
            all.push(sharp(&seen));
        }
        assert!(all[0] > sharp(&before) && sharp(&before) > all[1], "{all:?} {}", sharp(&before));
        painter.blur(Dye::OWN)?;
        assert!(apart(&before, &shot(&screen, 900)?, PILL).0 <= 2);
        Ok(())
    }
}
