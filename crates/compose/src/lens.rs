//! What the liquid glasses of one monitor share: what is behind them (behind.rs) and what they are bent with (bend.rs). It is made with the first of them and goes with the last, and nothing of it is kept while none is seen.
//!
//! The compositor does all of it. What runs here is told by who moves a glass, and once more when that one has stopped: which part of
//! the monitor is seen through glass, and how much room each needs. Whatever fails, the glass goes on showing the blur.
use crate::Shape;
use crate::behind::{Scene, Seen, listen};
use crate::bend::{Bend, NEAR, Tools};
use crate::coat::tie;
use lumbak_core::edge::Edge;
use lumbak_core::spring::Motion;
use lumbak_core::tint::Dye;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Instant;
use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::System::{DispatcherQueue, DispatcherQueueTimer};
use windows::UI::Color;
use windows::UI::Composition::{CompositionPropertySet, Compositor, ContainerVisual, ShapeVisual};
use windows::Win32::Foundation::{HWND, RECT};
use windows::core::{Interface, Result, h};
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
}

impl Pane {
    fn moving(&self, now: Instant) -> bool {
        // (So near that nobody sees the rest: its edge comes back then.)
        let going = |m: &Motion, end: f32| (m.value(now) - end).abs() > 0.4 || m.velocity(now).abs() > 15.0;
        self.moves.iter().zip(self.to.numbers()).any(|(m, (_, end))| going(m, end)) || self.slid.is_some_and(|(m, end)| going(&m, end))
    }

    /// The part of the screens seen through it, once it is still.
    fn part(&self, monitor: &RECT, edge: Edge, near: f32) -> RECT {
        let (back, up) = edge.pair((self.slid.map_or(0.0, |(_, end)| end), 0.0));
        let (x, y) = (monitor.left as f32 + self.to.x - back, monitor.top as f32 + self.to.y - up);
        RECT { left: (x - near) as i32, top: (y - near) as i32, right: (x + self.to.w + near).ceil() as i32, bottom: (y + self.to.h + near).ceil() as i32 }
    }

    /// What is behind, from where it is now to where it will stop, and what a spring may go past that.
    fn fit(&self, now: Instant, moving: bool, stands: bool) -> Result<()> {
        let ends = |of: &dyn Fn(usize) -> f32, slid: f32| {
            let (back, up) = if stands { (0.0, slid) } else { (slid, 0.0) };
            let (x, y) = (of(0) - back, of(1) - up);
            [x, y, x + of(2), y + of(3)]
        };
        let (to, slid) = (self.to.numbers(), self.slid.map_or(0.0, |(_, end)| end));
        let to = ends(&|i| to[i].1, slid);
        if !moving {
            return self.bend.fit(to, to, self.to.r, false);
        }
        let is = ends(&|i| self.moves[i].value(now), self.slid.map_or(0.0, |(m, _)| m.value(now)));
        let past = |i: usize, low: bool| {
            let more = 0.04 * (is[i] - to[i]).abs();
            if low { is[i].min(to[i]) - more } else { is[i].max(to[i]) + more }
        };
        self.bend.fit([past(0, true), past(1, true), past(2, false), past(3, false)], to, self.to.r, true)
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

/// These are the windows there are, for the glass on that one.
pub fn look(showing: isize, windows: &[Seen]) {
    each(|lens| {
        if lens.showing.0 as isize == showing {
            lens.look(windows);
        }
    });
}

impl Lens {
    pub fn new(comp: &Compositor, showing: HWND, monitor: RECT, scale: f32, edge: Edge, dye: Dye) -> Result<Rc<Self>> {
        let queue = DispatcherQueue::GetForCurrentThread()?;
        let (source, state, rest) = (comp.CreateContainerVisual()?, comp.CreatePropertySet()?, queue.CreateTimer()?);
        // (Cut to the monitor: the blur would have the next one's in it.)
        source.SetSize(Vector2 { X: (monitor.right - monitor.left) as f32, Y: (monitor.bottom - monitor.top) as f32 })?;
        source.SetClip(&comp.CreateInsetClip()?)?;
        [h!("on"), h!("lit"), h!("lx"), h!("ly")].into_iter().try_for_each(|name| state.InsertScalar(name, 0.0))?;
        rest.SetInterval(TimeSpan { Duration: REST * 10_000 })?;
        rest.SetIsRepeating(false)?;
        let of = showing.0 as isize;
        rest.Tick(&TypedEventHandler::new(move |_, _| {
            each(|lens| if lens.showing.0 as isize == of { lens.step() });
            Ok(())
        }))?;
        let lens = Rc::new(Lens { showing, comp: comp.clone(), queue, monitor, edge, scale, tools: Tools::new(comp)?, source, scene: RefCell::default(), panes: RefCell::default(), state, on: Cell::new(false), lit: Cell::default(), ours: Cell::new(true), solid: Cell::new(dye.is_solid()), rest, told: RefCell::default(), hidden: Cell::new(false) });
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
        _ = bend.free();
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
        let panes = self.panes.borrow();
        let mut moving = false;
        for pane in &*panes {
            let goes = pane.moving(now);
            moving |= goes;
            _ = pane.fit(now, goes, self.edge.stands());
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

/// The shadow of a glass with those numbers, on something as big as that and as far as it reaches: lines around it, each wider than the
/// one before and very faint. (What of them is in the glass, it covers.)
pub fn shade(comp: &Compositor, p: &CompositionPropertySet, scale: f32) -> Result<ShapeVisual> {
    const LINES: usize = 12;
    let (all, outline, reach) = (comp.CreateShapeVisual()?, comp.CreateRoundedRectangleGeometry()?, (REACH * scale).round());
    all.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
    outline.SetOffset(Vector2 { X: reach, Y: reach })?;
    tie(comp, p, &outline.cast()?, h!("Size"), "Vector2(p.w, p.h)")?;
    tie(comp, p, &outline.cast()?, h!("CornerRadius"), "Vector2(1, 1) * Min(p.r, Min(p.w, p.h) / 2)")?;
    // How dark it is there, from the glass (0) to its end (1): less and less, as the square.
    let dark = |at: f32| 0.15 * (1.0 - at).max(0.0).powi(2);
    for n in 0..LINES {
        let [here, next] = [0.5, 1.5].map(|half| dark((n as f32 + half) / LINES as f32));
        let line = comp.CreateSpriteShapeWithGeometry(&outline)?;
        line.SetStrokeBrush(&comp.CreateColorBrushWithColor(Color { A: ((here - next) * 255.0).round().max(1.0) as u8, R: 0, G: 0, B: 0 })?)?;
        line.SetStrokeThickness(2.0 * reach * (n + 1) as f32 / LINES as f32)?;
        all.Shapes()?.Append(&line)?;
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Glass, Look, Screen, Shot, Slide, Stem, Water, shot};
    use lumbak_core::melt::Rest;
    use windows_numerics::Vector3;

    const TINT: Color = Color { A: 120, R: 22, G: 26, B: 34 };
    const PANE: Color = Color { A: 176, R: 18, G: 20, B: 28 };
    const SIZE: (i32, i32) = (640, 420);

    /// Stripes both ways, made up: a window placed off the desktop has no picture.
    fn stripes(comp: &Compositor) -> Result<ContainerVisual> {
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
        Ok(all)
    }

    /// A monitor that isn't there with stripes on it, and the same behind its liquid glass once there is some.
    fn wall(engine: &Engine, edge: Edge, scale: f32) -> Result<Screen> {
        let mut screen = Screen::unseen(engine, SIZE.0, SIZE.1, scale)?;
        screen.edge = edge;
        screen.under(&stripes(&engine.comp)?)?;
        Ok(screen)
    }

    /// Liquid, and seen to be.
    fn liquid(engine: &Engine, screen: &Screen, glass: &Glass) -> Result<()> {
        glass.look(screen, Look::Liquid)?;
        let lens = screen.lens(&engine.comp, Dye::default())?;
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
        let painter = crate::Painter::new(&engine)?;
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
            // (Its edge comes back once it has stopped, which on a busy PC is seen late.)
            shot(&screen, 1500)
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

    /// Where Windows makes no pictures of windows the liquid look is the blur, px for px; and so is it while nobody sees it.
    #[test]
    fn with_nothing_to_bend_it_is_the_blur() -> Result<()> {
        let ours = Engine::new()?;
        let refused = Engine { _queue: ours._queue.clone(), cloth: crate::cloth::Cloth::new(&Compositor::new()?)?.into(), comp: Compositor::new()? };
        for (engine, hidden) in [(&refused, false), (&ours, true)] {
            let of = |look: Look| -> Result<Shot> {
                let screen = wall(engine, Edge::Bottom, 1.0)?;
                let glass = Glass::flat(engine, &screen, PILL, TINT, None)?;
                glass.look(&screen, look)?;
                if hidden {
                    screen.lens(&engine.comp, Dye::default())?.show(false);
                }
                shot(&screen, 500)
            };
            let inside = Shape { x: PILL.x + 4.0, y: PILL.y + 4.0, w: PILL.w - 8.0, h: PILL.h - 8.0, r: 0.0 };
            let (most, _) = apart(&of(Look::Glass)?, &of(Look::Liquid)?, inside);
            assert!(most <= 1, "hidden {hidden}: {most}");
        }
        Ok(())
    }

    /// Darkest at the glass and nothing where it ends; a little lower than the glass.
    #[test]
    fn there_is_a_shadow_around_it() -> Result<()> {
        let engine = Engine::new()?;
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
        let lens = screen.lens(&engine.comp, Dye::default())?;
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
            starts.keep(&format!("stem-{edge:?}-starts"))?;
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
            for (name, seen, most) in [("starts", &starts, 12), ("back", &back, 12), ("ends", &ends, 2)] {
                assert!(apart(&before, seen, inside).0 <= most && apart(&before, seen, pill).1 < 0.6, "{edge:?} {name}: {:?}", apart(&before, seen, pill));
            }
            // (Where the two meet, that is not the wall; beside it, it is.)
            let at = |along: f32| screen.turn(Shape { x: long / 2.0 + along, y: deep - 53.0, w: 1.0, h: 1.0, r: 0.0 });
            assert!(apart(&before, &out, at(0.0)).0 > 20 && apart(&before, &out, at(130.0)).0 <= 24, "{edge:?}");
        }
        Ok(())
    }

    /// Solid, it is of its dye and lets nothing through but the light on its edge; undyed again it bends as before.
    #[test]
    fn solid_liquid_glass_shows_nothing_of_what_is_behind() -> Result<()> {
        let engine = Engine::new()?;
        let (painter, screen) = (crate::Painter::new(&engine)?, wall(&engine, Edge::Bottom, 1.0)?);
        let glasses = [Glass::new(&engine, &screen, PILL, TINT)?, Glass::new(&engine, &screen, Shape { x: 320.0, ..PANEL }, PANE)?];
        glasses.iter().try_for_each(|glass| liquid(&engine, &screen, glass))?;
        let before = shot(&screen, 700)?;
        painter.dye(Dye::new(Some([88, 22, 40]), 100))?;
        let solid = shot(&screen, 900)?;
        solid.keep("liquid-solid")?;
        assert!((60..260).all(|x| solid.at(x, 392)[..3].iter().zip([40, 22, 88]).all(|(a, b)| a.abs_diff(b) <= 4)), "{:?}", solid.at(100, 392));
        // Nor are the pictures of the windows made again for one that moves.
        glasses[1].go(Shape { x: 300.0, ..PANEL })?;
        assert!(screen.lens(&engine.comp, Dye::default())?.scene.borrow().is_none());
        glasses[1].put(Shape { x: 320.0, ..PANEL })?;
        painter.dye(Dye::default())?;
        assert!(apart(&before, &shot(&screen, 900)?, PILL).0 <= 2);
        Ok(())
    }
}
