//! lumbak's little character (`assets/brand`): a bar with two eyes and a line under it, five shapes of the compositor's that
//! its gestures move. No picture of it is painted nor kept: it is as sharp at any size, and nothing of ours runs while it
//! moves. (Its eyes are cut out in the drawings; here they are of the colour of what is behind.)
use crate::{Halo, Painter, Plate, Shape, Surface, Swing, Tint};
use lumbak_core::gesture::{Gesture, Key};
use lumbak_core::spring::Spring;
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};
use windows::Foundation::{IReference, PropertyValue, TimeSpan};
use windows::UI::Color;
use windows::UI::Composition::{AnimationDelayBehavior, AnimationIterationBehavior, CompositionEasingFunction, CompositionStrokeCap, Compositor, ContainerVisual, KeyFrameAnimation};
use windows::core::{HSTRING, Interface, Result, h};
use windows_numerics::{Vector2, Vector3};

pub struct Puppet {
    /// What takes it from one place to another, whatever it is doing.
    bearer: ContainerVisual,
    side: f32,
    figure: Figure,
    /// Where it looks, and in Z how much it does. How opaque this is (nothing shows it) is how awake it is.
    aim: ContainerVisual,
    last: Cell<Option<(f32, f32)>>,
    /// Since when, as far as the compositor was told; and until when the eyes are on their way to something far from the last.
    since: Cell<Option<Instant>>,
    goes: Cell<Option<Instant>>,
    /// It dozes off when it is left alone, by itself. Else whoever has it says when ([`Puppet::tended`]).
    alone: bool,
    /// Where its eyes were told to be, then, and what goes on for ever in what it plays.
    gaze: Cell<[f32; 3]>,
    loops: RefCell<Vec<ContainerVisual>>,
}

/// Where it stands: the middle of its foot, and how many px across its drawing is there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foothold {
    pub mid: f32,
    pub foot: f32,
    pub side: f32,
}

impl Foothold {
    /// What it takes when it is still: left, top, right, bottom.
    pub fn takes(&self) -> [f32; 4] {
        let k = self.side / 32.0;
        [self.mid - 12.0 * k, self.foot - (FOOT - 10.0) * k, self.mid + 12.0 * k, self.foot]
    }
}

/// It by itself, still, as an outline for [`logo`](crate::logo): `static.svg`'s five shapes, in the middle of 24 by 24.
pub const HEAD: &str = "M2.7 5.55H21.3A2.7 2.7 0 0 1 24 8.25V12.85A2.7 2.7 0 0 1 21.3 15.55H2.7A2.7 2.7 0 0 1 0 12.85V8.25A2.7 2.7 0 0 1 2.7 5.55Z\
    M12.5 9.45A1 1 0 0 1 14.5 9.45V11.65A1 1 0 0 1 12.5 11.65ZM17.5 9.45A1 1 0 0 1 19.5 9.45V11.65A1 1 0 0 1 17.5 11.65Z\
    M12.75 16.95H19.25A0.75 0.75 0 0 1 19.25 18.45H12.75A0.75 0.75 0 0 1 12.75 16.95Z";

/// Where the line under it ends, in the drawing's units.
const FOOT: f32 = 22.9;

impl Puppet {
    /// How long it is in the air from one place to another, ms.
    pub const HOP: u32 = 460;
    /// How long it is left alone before it dozes off, ms; and a pointer still, before it looks elsewhere.
    pub const DOZE: u32 = 10_000;
    const BORED: u32 = 3000;
    /// How long how much it looks is left as it was told; and how long its eyes take to something else.
    const HELD: Duration = Duration::from_millis(500);
    const TURN: Duration = Duration::from_millis(180);
    /// From its leap to where it lands, and until it is out of sight.
    pub const LANDS: u32 = 540;
    pub const LEAP: u32 = 900;

    /// The origin stays at its foot, even as the character changes size. `life`: how it is left to itself, and how it sleeps.
    /// Without it, it is still.
    pub fn new(painter: &Painter, side: f32, ground: Color, at: Foothold, life: Option<(&Gesture, &Gesture)>) -> Result<Puppet> {
        Self::made(painter, side, ground, at, life, life.is_some())
    }

    /// One that whoever has it looks after: it is still until it is told to [look](Puppet::look), to [doze](Puppet::doze) or to
    /// do something, and between two of those nothing is drawn.
    pub fn tended(painter: &Painter, side: f32, ground: Color, at: Foothold, sleep: &Gesture) -> Result<Puppet> {
        const STILL: &[Key] = &[Key::new(0.0, (0.0, 0.0), 0.0, (1.0, 1.0))];
        let still = Gesture::made(1000, true, &["face", "eyes", "lids", "line"].map(|part| (part, STILL)));
        Self::made(painter, side, ground, at, Some((&still, sleep)), false)
    }

    fn made(painter: &Painter, side: f32, ground: Color, at: Foothold, life: Option<(&Gesture, &Gesture)>, alone: bool) -> Result<Puppet> {
        let comp = &painter.comp;
        let (bearer, aim) = (comp.CreateContainerVisual()?, comp.CreateContainerVisual()?);
        bearer.Children()?.InsertAtBottom(&aim)?;
        let figure = Figure::new(painter, side, ground, life, alone, &aim, &bearer)?;
        let foot = Vector3 { X: side / 2.0, Y: FOOT / 32.0 * side, Z: 0.0 };
        figure.stage.visual().SetCenterPoint(foot)?;
        figure.stage.visual().SetOffset(Vector3 { X: -foot.X, Y: -foot.Y, Z: 0.0 })?;
        bearer.Children()?.InsertAtTop(figure.stage.visual())?;
        let k = at.side / side;
        bearer.SetOffset(Vector3 { X: at.mid, Y: at.foot, Z: 0.0 })?;
        bearer.SetScale(Vector3 { X: k, Y: k, Z: 1.0 })?;
        let puppet = Puppet { bearer, side, figure, aim, last: Cell::new(None), since: Cell::new(None), goes: Cell::new(None), alone, gaze: Cell::default(), loops: RefCell::default() };
        puppet.stir()?;
        Ok(puppet)
    }

    /// Somebody is there: it wakes up, if it had dozed off, and will doze when it is left alone. All of it is told to the
    /// compositor now, so nobody has to come back for it.
    fn stir(&self) -> Result<()> {
        if !self.alone {
            return Ok(());
        }
        let comp = self.bearer.Compositor()?;
        let way = comp.CreateScalarKeyFrameAnimation()?;
        let all = Self::DOZE + 1100;
        let ease = comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.42, Y: 0.0 }, Vector2 { X: 0.58, Y: 1.0 })?;
        for (ms, awake) in [(220, 1.0), (Self::DOZE, 1.0), (all, 0.0)] {
            way.InsertKeyFrameWithEasingFunction(ms as f32 / all as f32, awake, &ease)?;
        }
        way.SetDuration(TimeSpan { Duration: i64::from(all) * 10_000 })?;
        self.aim.StartAnimation(h!("Opacity"), &way)
    }

    /// The eyes lead the line. The compositor knows where the character is, even in mid-air. (One that stays where it is
    /// is looked at for a while, and then it goes back to its own things.)
    ///
    /// A pointer that moves is where it is, with no animation of ours: one begun again at each of its moves never gets past its
    /// first frame, and the eyes would wait for it to stop.
    pub fn watch(&self, point: Option<(f32, f32)>) -> Result<()> {
        let now = Instant::now();
        if point.is_some() && self.goes.get().is_some_and(|until| now < until) {
            return Ok(());
        }
        let was = self.last.replace(point);
        if was == point {
            return Ok(());
        }
        let comp = self.bearer.Compositor()?;
        let ease = comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.12, Y: 0.7 }, Vector2 { X: 0.25, Y: 1.0 })?;
        if let Some((x, y)) = point {
            let to = Vector3 { X: x, Y: y, Z: 0.0 };
            // (Something else to look at, and not a pointer on its way.)
            let far = was.is_some_and(|(a, b)| (x - a).abs().max(y - b).abs() > self.side) && self.since.get().is_none_or(|at| now - at > Self::HELD);
            if self.goes.replace(far.then(|| now + Self::TURN)).is_some() {
                self.aim.StopAnimation(h!("CenterPoint"))?;
            }
            if far {
                let way = comp.CreateVector3KeyFrameAnimation()?;
                way.InsertKeyFrameWithEasingFunction(1.0, to, &ease)?;
                way.SetDuration(TimeSpan { Duration: Self::TURN.as_nanos() as i64 / 100 })?;
                self.aim.StartAnimation(h!("CenterPoint"), &way)?;
            } else {
                self.aim.SetCenterPoint(to)?;
            }
        }
        // How much it looks: told again now and then while the pointer moves, for the same reason.
        if point.is_some() && self.since.get().is_some_and(|at| now - at < Self::HELD) {
            return Ok(());
        }
        self.since.set(point.map(|_| now));
        let way = comp.CreateScalarKeyFrameAnimation()?;
        let key = |ms: u32, z| way.InsertKeyFrameWithEasingFunction(ms as f32 / (Self::BORED + 500) as f32, z, &ease);
        if point.is_some() {
            key(160, 1.0)?;
            key(Self::BORED, 1.0)?;
            self.stir()?;
        } else {
            key(240, 0.0)?;
        }
        key(Self::BORED + 500, 0.0)?;
        way.SetDuration(TimeSpan { Duration: i64::from(Self::BORED + 500) * 10_000 })?;
        self.aim.StartAnimation(h!("Offset.Z"), &way)
    }

    /// The eyes of a [tended](Puppet::tended) one go there and stay, whatever it stands on does: -1 to 1 of their way, to the
    /// right and down. None: it looks ahead.
    pub fn look(&self, to: Option<(f32, f32)>) -> Result<()> {
        let was = self.gaze.get();
        let goes = to.map_or([was[0], was[1], 0.0], |(x, y)| [x, y, 1.0]);
        self.gaze.set(goes);
        for (n, name) in [h!("Offset.X"), h!("Offset.Y"), h!("Offset.Z")].into_iter().enumerate().filter(|(n, _)| goes[*n] != was[*n]) {
            let spring = self.bearer.Compositor()?.CreateSpringScalarAnimation()?;
            spring.SetFinalValue(&PropertyValue::CreateSingle(goes[n])?.cast::<IReference<f32>>()?)?;
            spring.SetDampingRatio(0.95)?;
            spring.SetPeriod(TimeSpan { Duration: 600_000 })?;
            self.aim.StartAnimation(name, &spring)?;
        }
        Ok(())
    }

    /// A tended one goes to sleep, or wakes.
    pub fn doze(&self, asleep: bool) -> Result<()> {
        let way = self.bearer.Compositor()?.CreateScalarKeyFrameAnimation()?;
        way.InsertKeyFrame(1.0, if asleep { 0.0 } else { 1.0 })?;
        way.SetDuration(TimeSpan { Duration: if asleep { 11_000_000 } else { 2_600_000 } })?;
        self.aim.StartAnimation(h!("Opacity"), &way)
    }

    /// Its head is somewhere else from `wait` ms on, or here again. The line it stands on stays.
    pub fn lend(&self, out: bool, wait: u32) -> Result<()> {
        let way = self.bearer.Compositor()?.CreateScalarKeyFrameAnimation()?;
        way.InsertKeyFrame(1.0, if out { 0.0 } else { 1.0 })?;
        way.SetDelayTime(TimeSpan { Duration: i64::from(wait) * 10_000 })?;
        way.SetDuration(TimeSpan { Duration: 10_000 })?;
        self.figure.parts.iter().filter(|(name, _)| *name == "face").try_for_each(|(_, face)| face.StartAnimation(h!("Opacity"), &way))
    }

    /// A light at the corner of its face, that many px across, which goes with it. Not to be seen until it is told.
    pub fn lamp(&self, painter: &Painter, px: f32, tint: Tint) -> Result<Halo> {
        let k = self.side / 32.0;
        let lamp = Halo::new(painter, (27.0 * k, 11.0 * k), (px, px, px / 2.0), px / 2.0, tint)?;
        self.figure.stage.visual().Children()?.InsertAtTop(lamp.visual())?;
        Ok(lamp)
    }

    /// An edge of that many px around its face and its line, each of its own shape, so that it is seen over anything: not to be
    /// seen until each is faded in.
    pub fn rim(&self, painter: &Painter, px: f32, tint: Color) -> Result<Vec<Plate>> {
        let k = self.side / 32.0;
        [("line", (8.0, 1.5), 0.75), ("face", (24.0, 10.0), 2.7)]
            .into_iter()
            .filter_map(|(name, size, r)| Some((&self.figure.parts.iter().find(|part| part.0 == name)?.1, size, r)))
            .map(|(on, (w, h), r)| {
                let (w, h) = (w * k + 2.0 * px, h * k + 2.0 * px);
                let plate = Plate::new(painter, Shape { x: -w / 2.0, y: -h / 2.0, w, h, r: r * k + px }, tint)?.hidden()?;
                on.Children()?.InsertAtBottom(plate.visual())?;
                Ok(plate)
            })
            .collect()
    }

    /// Play once on top of the breathing and the gaze, without replacing any shape.
    pub fn react(&self, gesture: &Gesture, wait: u32) -> Result<()> {
        self.stir()?;
        let comp = self.bearer.Compositor()?;
        let mover = Mover::new(&comp, self.side / 32.0)?;
        for (name, part) in &self.figure.parts {
            if let Some(keys) = gesture.part(name) {
                mover.go(part, gesture, keys, wait)?;
            }
        }
        Ok(())
    }

    /// That from now on, in place of the last one, which may have been going on for ever; none, and it is left to itself.
    pub fn play(&self, gesture: Option<&Gesture>) -> Result<()> {
        let comp = self.bearer.Compositor()?;
        for (name, part) in &self.figure.parts {
            let size = if *name == "happy" { 0.01 } else { 1.0 };
            for (what, to) in [(h!("Offset"), Vector3::default()), (h!("Scale"), Vector3 { X: size, Y: size, Z: 1.0 })] {
                let way = comp.CreateVector3KeyFrameAnimation()?;
                way.InsertKeyFrame(1.0, to)?;
                way.SetDuration(TimeSpan { Duration: 1_800_000 })?;
                part.StartAnimation(what, &way)?;
            }
            let way = comp.CreateScalarKeyFrameAnimation()?;
            way.InsertKeyFrame(1.0, 0.0)?;
            way.SetDuration(TimeSpan { Duration: 1_800_000 })?;
            part.StartAnimation(h!("RotationAngleInDegrees"), &way)?;
        }
        let all = self.aim.Children()?;
        for old in self.loops.take() {
            for what in [h!("Offset"), h!("Scale"), h!("RotationAngleInDegrees")] {
                _ = old.StopAnimation(what);
            }
            all.Remove(&old)?;
        }
        // (What it moves takes over from that, from wherever it was.)
        match gesture {
            Some(gesture) if gesture.loops => self.go_on(gesture),
            Some(gesture) => self.react(gesture, 0),
            None => Ok(()),
        }
    }

    /// What goes on for ever starts at its own first pose: it goes on out of sight, and each part comes to it from where it is.
    fn go_on(&self, gesture: &Gesture) -> Result<()> {
        self.stir()?;
        let comp = self.bearer.Compositor()?;
        let mover = Mover::new(&comp, self.side / 32.0)?;
        let way = comp.CreateScalarKeyFrameAnimation()?;
        way.InsertKeyFrame(1.0, 1.0)?;
        way.SetDuration(TimeSpan { Duration: 2_600_000 })?;
        for (name, part) in &self.figure.parts {
            let Some(keys) = gesture.part(name) else { continue };
            let goes = comp.CreateContainerVisual()?;
            self.aim.Children()?.InsertAtTop(&goes)?;
            goes.Properties()?.InsertScalar(h!("mix"), 0.0)?;
            goes.Properties()?.StartAnimation(h!("mix"), &way)?;
            mover.go(&goes, gesture, keys, 0)?;
            for (what, says, does) in [
                (h!("Offset"), h!("Lerp(this.StartingValue, goes.Offset, goes.mix)"), keys.iter().any(|key| key.by != (0.0, 0.0))),
                (h!("Scale"), h!("Lerp(this.StartingValue, goes.Scale, goes.mix)"), keys.iter().any(|key| key.size != (1.0, 1.0))),
                (h!("RotationAngleInDegrees"), h!("Lerp(this.StartingValue, goes.RotationAngleInDegrees, goes.mix)"), keys.iter().any(|key| key.turn != 0.0)),
            ] {
                if does {
                    let e = comp.CreateExpressionAnimationWithExpression(says)?;
                    e.SetReferenceParameter(h!("goes"), &goes)?;
                    part.StartAnimation(what, &e)?;
                }
            }
            self.loops.borrow_mut().push(goes);
        }
        Ok(())
    }

    /// Hop to the first of those places from wherever it is, and from each to the next after `stay` ms there.
    pub fn hop(&self, stops: &[Foothold], stay: u32) -> Result<()> {
        let comp = self.bearer.Compositor()?;
        let bezier = |a: (f32, f32), b: (f32, f32)| comp.CreateCubicBezierEasingFunction(Vector2 { X: a.0, Y: a.1 }, Vector2 { X: b.0, Y: b.1 });
        let (even, up, down) = (bezier((0.4, 0.0), (0.25, 1.0))?, bezier((0.2, 0.6), (0.5, 1.0))?, bezier((0.5, 0.0), (0.8, 0.5))?);
        let all = (stops.len() as u32 * (Self::HOP + stay)).saturating_sub(stay).max(1);
        let when = |ms: u32| ms as f32 / all as f32;
        let (travel, size) = (comp.CreateVector3KeyFrameAnimation()?, comp.CreateVector3KeyFrameAnimation()?);
        let (lift, squash) = (comp.CreateScalarKeyFrameAnimation()?, comp.CreateVector3KeyFrameAnimation()?);
        let vector = |x, y| Vector3 { X: x, Y: y, Z: 1.0 };
        let mut before = None;
        for (n, stop) in stops.iter().enumerate() {
            let (from, k) = (n as u32 * (Self::HOP + stay), stop.side / self.side);
            let to = Vector3 { X: stop.mid, Y: stop.foot, Z: 0.0 };
            let at = |t| when(from + t);
            if let Some((was, scale)) = before.replace((to, vector(k, k))) {
                travel.InsertKeyFrame(at(0), was)?;
                size.InsertKeyFrame(at(0), scale)?;
                lift.InsertKeyFrame(at(0), 0.0)?;
                squash.InsertKeyFrame(at(0), vector(1.0, 1.0))?;
            }
            travel.InsertKeyFrameWithEasingFunction(at(380), to, &even)?;
            size.InsertKeyFrameWithEasingFunction(at(380), vector(k, k), &even)?;
            lift.InsertKeyFrame(at(58), 0.0)?;
            lift.InsertKeyFrameWithEasingFunction(at(208), -self.side * 0.135, &up)?;
            lift.InsertKeyFrameWithEasingFunction(at(358), 0.0, &down)?;
            for (ms, x, y) in [(58, 1.09, 0.84), (150, 0.91, 1.13), (290, 1.0, 1.0), (370, 1.08, 0.87), (Self::HOP, 1.0, 1.0)] {
                squash.InsertKeyFrame(at(ms), vector(x, y))?;
            }
        }
        let time = TimeSpan { Duration: i64::from(all) * 10_000 };
        travel.SetDuration(time)?;
        size.SetDuration(time)?;
        lift.SetDuration(time)?;
        squash.SetDuration(time)?;
        self.bearer.StartAnimation(h!("Offset"), &travel)?;
        self.bearer.StartAnimation(h!("Scale"), &size)?;
        self.figure.stage.visual().StartAnimation(h!("TransformMatrix._42"), &lift)?;
        self.figure.stage.visual().StartAnimation(h!("Scale"), &squash)
    }

    /// Go there as what it stands on goes with `swing`: its foot never leaves it.
    pub fn ride(&self, to: Foothold, swing: Swing) -> Result<()> {
        let (comp, k) = (self.bearer.Compositor()?, to.side / self.side);
        let (damping, period) = swing.feel();
        // (Key frames, and not the compositor's own spring: they take over from a hop that is still in the air.)
        let (spring, long) = (Spring { from: 0.0, to: 1.0, velocity: 0.0, damping, period }, period * 9.0);
        let even = comp.CreateLinearEasingFunction()?;
        for (name, end) in [(h!("Offset"), Vector3 { X: to.mid, Y: to.foot, Z: 0.0 }), (h!("Scale"), Vector3 { X: k, Y: k, Z: 1.0 })] {
            let way = comp.CreateVector3KeyFrameAnimation()?;
            way.SetVector3Parameter(h!("to"), end)?;
            for i in 1..=48 {
                let at = i as f32 / 48.0;
                let done = if i == 48 { 1.0 } else { spring.at(long * at).0 };
                way.InsertExpressionKeyFrameWithEasingFunction(at, &HSTRING::from(format!("this.StartingValue + (to - this.StartingValue) * {done:.4}")), &even)?;
            }
            way.SetDuration(TimeSpan { Duration: (long * 1e7) as i64 })?;
            self.bearer.StartAnimation(name, &way)?;
        }
        Ok(())
    }

    /// A crouch, a leap (from `from` px across, `high` times as high as its drawing) that lands on `on`, and from there down
    /// into what it stands on, where it is gone. In [`Puppet::LEAP`] ms.
    pub fn leap(&self, from: f32, high: f32, on: Foothold, into: Foothold) -> Result<()> {
        let comp = self.bearer.Compositor()?;
        let bezier = |a: (f32, f32), b: (f32, f32)| comp.CreateCubicBezierEasingFunction(Vector2 { X: a.0, Y: a.1 }, Vector2 { X: b.0, Y: b.1 });
        let (away, up, down, soft) = (bezier((0.5, 0.0), (0.7, 0.8))?, bezier((0.2, 0.6), (0.5, 1.0))?, bezier((0.6, 0.0), (0.9, 0.6))?, bezier((0.4, 0.0), (0.4, 1.0))?);
        let at = |ms: u32| ms as f32 / Self::LEAP as f32;
        let vector = |x, y| Vector3 { X: x, Y: y, Z: 1.0 };
        let (travel, size) = (comp.CreateVector3KeyFrameAnimation()?, comp.CreateVector3KeyFrameAnimation()?);
        let (lift, turn, squash) = (comp.CreateScalarKeyFrameAnimation()?, comp.CreateScalarKeyFrameAnimation()?, comp.CreateVector3KeyFrameAnimation()?);
        for way in [&travel, &size] {
            way.InsertExpressionKeyFrame(at(110), h!("this.StartingValue"))?;
        }
        for (ms, to, ease) in [(Self::LANDS, on, &away), (Self::LANDS + 130, on, &soft), (Self::LEAP, into, &down)] {
            travel.InsertKeyFrameWithEasingFunction(at(ms), Vector3 { X: to.mid, Y: to.foot, Z: 0.0 }, ease)?;
            size.InsertKeyFrameWithEasingFunction(at(ms), vector(to.side / self.side, to.side / self.side), ease)?;
        }
        for (ms, y, ease) in [(110, 0.0, &soft), (300, -self.side * high, &up), (Self::LANDS, 0.0, &down)] {
            lift.InsertKeyFrameWithEasingFunction(at(ms), y, ease)?;
        }
        // (It leans the way it goes, and stands up to land.)
        let lean = if on.mid < from { -9.0 } else { 9.0 };
        for (ms, by) in [(110, 0.0), (270, lean), (Self::LANDS, 0.0)] {
            turn.InsertKeyFrameWithEasingFunction(at(ms), by, &soft)?;
        }
        for (ms, x, y) in [(110, 1.16, 0.68), (230, 0.86, 1.2), (400, 1.0, 1.0), (Self::LANDS - 20, 0.94, 1.1), (Self::LANDS + 55, 1.24, 0.6), (Self::LANDS + 140, 0.92, 1.14), (Self::LEAP, 1.0, 1.0)] {
            squash.InsertKeyFrameWithEasingFunction(at(ms), vector(x, y), &soft)?;
        }
        let time = TimeSpan { Duration: i64::from(Self::LEAP) * 10_000 };
        for way in [&travel, &size, &squash] {
            way.SetDuration(time)?;
        }
        for way in [&lift, &turn] {
            way.SetDuration(time)?;
        }
        self.bearer.StartAnimation(h!("Offset"), &travel)?;
        self.bearer.StartAnimation(h!("Scale"), &size)?;
        let stage = self.figure.stage.visual();
        stage.StartAnimation(h!("TransformMatrix._42"), &lift)?;
        stage.StartAnimation(h!("RotationAngleInDegrees"), &turn)?;
        stage.StartAnimation(h!("Scale"), &squash)
    }

    /// Out of the window it was in, with all it is doing: whoever takes it puts it somewhere else.
    pub fn uproot(&self) -> Result<()> {
        self.bearer.Parent()?.Children()?.Remove(&self.bearer)
    }

    pub fn visual(&self) -> &ContainerVisual {
        &self.bearer
    }
}

impl Drop for Puppet {
    fn drop(&mut self) {
        _ = self.uproot();
    }
}

/// Its shapes, making the gestures they were made with.
struct Figure {
    /// What holds them, clear.
    stage: Surface,
    _boxes: Vec<Plate>,
    parts: Vec<(&'static str, ContainerVisual)>,
}

impl Figure {
    fn new(painter: &Painter, side: f32, ground: Color, life: Option<(&Gesture, &Gesture)>, alone: bool, aim: &ContainerVisual, bearer: &ContainerVisual) -> Result<Figure> {
        let stage = Surface::new(painter, 1, 1)?;
        let k = side / 32.0;
        let mover = Mover::new(&painter.comp, k)?;
        let mut parts = Vec::new();
        let mut part = |name, parent: &ContainerVisual, x, y| -> Result<ContainerVisual> {
            let base = painter.comp.CreateContainerVisual()?;
            base.SetOffset(Vector3 { X: x * k, Y: y * k, Z: 0.0 })?;
            parent.Children()?.InsertAtTop(&base)?;
            let on = painter.comp.CreateContainerVisual()?;
            if let Some((idle, sleep)) = life && let (Some(keys), Some([asleep, ..])) = (idle.part(name), sleep.part(name)) {
                let rest = painter.comp.CreateContainerVisual()?;
                mover.go(&rest, idle, keys, 0)?;
                base.Children()?.InsertAtBottom(&rest)?;
                // (There is room left for a gesture's own eye movements on top of the gaze.)
                let awake = match name {
                    // (A tended one is told the place itself.)
                    "eyes" if !alone => "Lerp(rest.Offset, Vector3(aim.Offset.X*5-4, aim.Offset.Y*1.7, 0)*k, aim.Offset.Z)",
                    "line" if !alone => "Lerp(rest.Offset, Vector3(aim.Offset.X*4-4, 0, 0)*k, aim.Offset.Z)",
                    "eyes" => "Lerp(rest.Offset, Vector3(Clamp((aim.CenterPoint.X-body.Offset.X)*0.035,-3,5)-4, Clamp((aim.CenterPoint.Y-body.Offset.Y+8*k*body.Scale.Y)*0.018,-1.7,1.7), 0)*k, aim.Offset.Z)",
                    "line" => "Lerp(rest.Offset, Vector3(Clamp((aim.CenterPoint.X-body.Offset.X)*0.021,-4,4)-4,0,0)*k, aim.Offset.Z)",
                    _ => "rest.Offset",
                };
                // Asleep it breathes deeper, and neither blinks nor looks around.
                let deep = if name == "face" { 3.0 } else { 0.0 };
                for (what, says) in [
                    (h!("Offset"), format!("Lerp(asleep*k + rest.Offset*{deep}, {awake}, aim.Opacity)")),
                    (h!("Scale"), format!("Lerp(shut + (rest.Scale - Vector3(1,1,1))*{deep}, rest.Scale, aim.Opacity)")),
                ] {
                    let e = painter.comp.CreateExpressionAnimationWithExpression(&HSTRING::from(says))?;
                    e.SetReferenceParameter(h!("rest"), &rest)?;
                    e.SetReferenceParameter(h!("aim"), aim)?;
                    e.SetReferenceParameter(h!("body"), bearer)?;
                    e.SetVector3Parameter(h!("asleep"), Vector3 { X: asleep.by.0, Y: asleep.by.1, Z: 0.0 })?;
                    e.SetVector3Parameter(h!("shut"), Vector3 { X: asleep.size.0, Y: asleep.size.1, Z: 1.0 })?;
                    e.SetScalarParameter(h!("k"), k)?;
                    on.StartAnimation(what, &e)?;
                }
            }
            base.Children()?.InsertAtTop(&on)?;
            let action = painter.comp.CreateContainerVisual()?;
            on.Children()?.InsertAtTop(&action)?;
            parts.push((name, action.clone()));
            Ok(action)
        };
        let white = Color { A: 255, R: 255, G: 255, B: 255 };
        let mut boxes = Vec::new();
        // (A box around the middle of what holds it.)
        let mut put = |on: &ContainerVisual, (w, h): (f32, f32), r: f32, tint: Color| -> Result<()> {
            let plate = Plate::new(painter, Shape { x: -w / 2.0 * k, y: -h / 2.0 * k, w: w * k, h: h * k, r: r * k }, tint)?;
            on.Children()?.InsertAtTop(plate.visual())?;
            boxes.push(plate);
            Ok(())
        };
        let stage_there: ContainerVisual = stage.visual().cast()?;
        let line = part("line", &stage_there, 20.0, 22.15)?;
        put(&line, (8.0, 1.5), 0.75, white)?;
        let face = part("face", &stage_there, 16.0, 15.0)?;
        put(&face, (24.0, 10.0), 2.7, white)?;
        let eyes = part("eyes", &face, 4.0, 0.0)?;
        for x in [-2.5, 2.5] {
            put(&part("lids", &eyes, x, 0.0)?, (2.0, 4.2), 1.0, ground)?;
        }
        let happy = part("happy", &eyes, 0.0, 0.0)?;
        happy.SetScale(Vector3 { X: 0.01, Y: 0.01, Z: 1.0 })?;
        smile(painter, &happy, k, ground)?;
        Ok(Figure { stage, _boxes: boxes, parts })
    }
}

/// Its eyes when it smiles: two arches.
fn smile(painter: &Painter, on: &ContainerVisual, k: f32, tint: Color) -> Result<()> {
    let comp = &painter.comp;
    let visual = comp.CreateShapeVisual()?;
    visual.SetSize(Vector2 { X: 10.0 * k, Y: 4.0 * k })?;
    visual.SetOffset(Vector3 { X: -5.0 * k, Y: -2.0 * k, Z: 0.0 })?;
    for x in [2.5, 7.5] {
        let arch = comp.CreateEllipseGeometry()?;
        arch.SetCenter(Vector2 { X: x * k, Y: 2.7 * k })?;
        arch.SetRadius(Vector2 { X: 1.5 * k, Y: 1.6 * k })?;
        // (An ellipse starts at its top, and goes as a clock does.)
        arch.SetTrimEnd(0.5)?;
        arch.SetTrimOffset(-0.25)?;
        let shape = comp.CreateSpriteShapeWithGeometry(&arch)?;
        shape.SetStrokeBrush(&comp.CreateColorBrushWithColor(tint)?)?;
        shape.SetStrokeThickness(1.45 * k)?;
        shape.SetStrokeStartCap(CompositionStrokeCap::Round)?;
        shape.SetStrokeEndCap(CompositionStrokeCap::Round)?;
        visual.Shapes()?.Append(&shape)?;
    }
    on.Children()?.InsertAtTop(&visual)
}

struct Mover<'a> {
    comp: &'a Compositor,
    ease: CompositionEasingFunction,
    k: f32,
}

impl<'a> Mover<'a> {
    fn new(comp: &'a Compositor, k: f32) -> Result<Self> {
        let ease = comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.42, Y: 0.0 }, Vector2 { X: 0.58, Y: 1.0 })?.cast()?;
        Ok(Self { comp, ease, k })
    }

    fn go(&self, visual: &ContainerVisual, gesture: &Gesture, keys: &[Key], wait: u32) -> Result<()> {
        let timed = |way: &KeyFrameAnimation| -> Result<()> {
            way.SetDuration(TimeSpan { Duration: i64::from(gesture.ms) * 10_000 })?;
            way.SetDelayTime(TimeSpan { Duration: i64::from(wait) * 10_000 })?;
            if gesture.loops {
                way.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
            }
            if gesture.loops { way.SetIterationBehavior(AnimationIterationBehavior::Forever) } else { Ok(()) }
        };
        // A new reaction starts at the current pose. Only the sleeping face starts with closed eyes.
        let Some(first) = keys.first() else { return Ok(()) };
        let keys = if !gesture.loops && first.by == (0.0, 0.0) && (first.size == (1.0, 1.0) || first.size == (0.01, 0.01)) { &keys[1..] } else { keys };
        // (Only what changes: most parts do one thing.)
        if keys.iter().any(|key| key.by != (0.0, 0.0)) {
            let way = self.comp.CreateVector3KeyFrameAnimation()?;
            keys.iter().try_for_each(|key| way.InsertKeyFrameWithEasingFunction(key.at, Vector3 { X: key.by.0 * self.k, Y: key.by.1 * self.k, Z: 0.0 }, &self.ease))?;
            timed(&way.cast()?)?;
            visual.StartAnimation(h!("Offset"), &way)?;
        }
        if keys.iter().any(|key| key.size != (1.0, 1.0)) {
            let way = self.comp.CreateVector3KeyFrameAnimation()?;
            keys.iter().try_for_each(|key| way.InsertKeyFrameWithEasingFunction(key.at, Vector3 { X: key.size.0, Y: key.size.1, Z: 1.0 }, &self.ease))?;
            timed(&way.cast()?)?;
            visual.StartAnimation(h!("Scale"), &way)?;
        }
        if keys.iter().any(|key| key.turn != 0.0) {
            let way = self.comp.CreateScalarKeyFrameAnimation()?;
            keys.iter().try_for_each(|key| way.InsertKeyFrameWithEasingFunction(key.at, key.turn, &self.ease))?;
            timed(&way.cast()?)?;
            visual.StartAnimation(h!("RotationAngleInDegrees"), &way)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, shot::seen};

    #[test]
    fn both_eyes_follow_the_pointer() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let all = engine.comp.CreateContainerVisual()?;
        all.SetSize(Vector2 { X: 400.0, Y: 180.0 })?;
        let ground = Color { A: 255, R: 0, G: 0, B: 0 };
        let at = Foothold { mid: 200.0, foot: 140.0, side: 192.0 };
        let idle = lumbak_core::gesture::read(include_str!("../../../assets/brand/transparent/idle.svg"));
        let sleep = lumbak_core::gesture::read(include_str!("../../../assets/brand/transparent/sleep.svg"));
        let puppet = Puppet::new(&painter, at.side, ground, at, idle.as_ref().zip(sleep.as_ref()))?;
        all.Children()?.InsertAtTop(puppet.visual())?;
        let eyes = |x, name| -> Result<i32> {
            puppet.watch(Some((x, 92.0)))?;
            let frame = seen(&all, 400, 180, 400)?;
            frame.keep(name).map_err(windows::core::Error::from)?;
            let dark = (138..262).filter(|x| frame.at(*x, 92)[2] < 64).collect::<Vec<_>>();
            assert!(dark.len() >= 16 && dark.len() <= 30, "{name} {dark:?}");
            Ok(dark.iter().sum::<i32>() / dark.len() as i32)
        };
        let left = eyes(10.0, "eyes-left")?;
        let right = eyes(390.0, "eyes-right")?;
        assert!(left < 195 && right > 220, "{left} {right}");
        // On its way, a move every few ms, they are with it and not where it began.
        eyes(10.0, "eyes-left-again")?;
        for x in (10..=390).step_by(10) {
            puppet.watch(Some((x as f32, 92.0)))?;
            std::thread::sleep(Duration::from_millis(5));
        }
        let going = seen(&all, 400, 180, 1)?;
        let dark = (138..262).filter(|x| going.at(*x, 92)[2] < 64).collect::<Vec<_>>();
        assert!(dark.iter().sum::<i32>() / dark.len() as i32 > 220, "they waited for it to stop: {dark:?}");
        // Its foot ends where it is taken, from the middle of a hop too: the line is there, and nothing where it was.
        puppet.hop(&[Foothold { mid: 90.0, ..at }], 0)?;
        seen(&all, 400, 180, 150)?;
        puppet.ride(Foothold { mid: 300.0, foot: 120.0, side: 96.0 }, Swing::alone())?;
        let there = seen(&all, 400, 180, 700)?;
        there.keep("ridden").map_err(windows::core::Error::from)?;
        let white = |x: i32, y: i32| there.at(x, y)[2] > 200;
        assert!((290..335).any(|x| white(x, 117)) && white(270, 96) && !white(225, 96) && !(0..200).any(|x| white(x, 92)));
        // And out of the leap nothing of it is left to see.
        puppet.leap(300.0, 0.62, Foothold { mid: 120.0, foot: 100.0, side: 60.0 }, Foothold { mid: 120.0, foot: 130.0, side: 0.0 })?;
        seen(&all, 400, 180, 260)?.keep("leap").map_err(windows::core::Error::from)?;
        let gone = seen(&all, 400, 180, 1000)?;
        assert!(gone.px.iter().all(|px| px[2] < 40));
        Ok(())
    }

    /// The head by itself is the brand's own: the same boxes, at the same places.
    #[test]
    fn the_sign_is_the_drawing_of_the_brand() {
        let svg = include_str!("../../../assets/brand/transparent/static.svg");
        for what in ["translate(16 15)", r#"x="-12" y="-5" width="24" height="10" rx="2.7""#, "translate(4 0)", "translate(-2.5 0)", "translate(2.5 0)", r#"x="-1" y="-2.1" width="2" height="4.2" rx="1""#, "translate(20 22.15)", r#"x="-4" y="-.75" width="8" height="1.5" rx=".75""#] {
            assert!(svg.contains(what), "{what}: HEAD and Figure are of another drawing");
        }
        assert_eq!(lumbak_core::svg::path(HEAD).unwrap().iter().filter(|step| matches!(step, lumbak_core::svg::Step::Close)).count(), 4);
    }

    /// A tended one looks where it is told, plays what goes on for ever from the pose it is in, and dozes when it is told. Its
    /// head can go, but not what it stands on.
    #[test]
    fn a_tended_one_does_as_it_is_told() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let all = engine.comp.CreateContainerVisual()?;
        all.SetSize(Vector2 { X: 400.0, Y: 180.0 })?;
        let at = Foothold { mid: 200.0, foot: 140.0, side: 192.0 };
        let (sleep, loading) = (lumbak_core::gesture::read(include_str!("../../../assets/brand/transparent/sleep.svg")).unwrap(), lumbak_core::gesture::read(include_str!("../../../assets/brand/transparent/loading.svg")).unwrap());
        let puppet = Puppet::tended(&painter, at.side, Color { A: 255, R: 0, G: 0, B: 0 }, at, &sleep)?;
        all.Children()?.InsertAtTop(puppet.visual())?;
        let shot = |name: &str, ms| -> Result<crate::Shot> {
            let frame = seen(&all, 400, 180, ms)?;
            frame.keep(name).map_err(windows::core::Error::from)?;
            Ok(frame)
        };
        let eyes = |frame: &crate::Shot| {
            let dark = (138..262).filter(|x| frame.at(*x, 92)[2] < 64).collect::<Vec<_>>();
            dark.iter().sum::<i32>() / dark.len().max(1) as i32
        };
        let ahead = shot("tended-ahead", 400)?;
        puppet.look(Some((-1.0, 0.0)))?;
        let left = shot("tended-left", 500)?;
        assert!(eyes(&ahead) > 215 && eyes(&left) < 185, "{} {}", eyes(&ahead), eyes(&left));
        // (Loading starts at the far left: from ahead, it isn't there at once.)
        // (On a busy PC the picture may be taken late, with them on their way: three times at the most.)
        let mut first = 0;
        for _ in 0..3 {
            puppet.play(None)?;
            puppet.look(None)?;
            shot("tended-back", 500)?;
            puppet.play(Some(&loading))?;
            first = eyes(&shot("tended-loading", 1)?);
            if first > 195 {
                break;
            }
        }
        assert!(first > 195, "it jumped: {first}");
        let went = (0..7).map(|_| Ok(eyes(&shot("tended-goes-on", 230)?))).collect::<Result<Vec<_>>>()?;
        assert!(went.iter().max().unwrap() - went.iter().min().unwrap() > 30, "it doesn't go on: {went:?}");
        puppet.play(None)?;
        puppet.doze(true)?;
        let asleep = shot("tended-asleep", 1300)?;
        let high = |frame: &crate::Shot| (140..260).map(|x| (72..120).filter(|y| frame.at(x, *y)[2] < 64).count()).max().unwrap_or(0);
        assert!(high(&asleep) < 14 && high(&ahead) > 18, "{} {}", high(&asleep), high(&ahead));
        puppet.doze(false)?;
        puppet.lend(true, 0)?;
        let lent = shot("tended-lent", 500)?;
        let white = |frame: &crate::Shot, y| (100..300).filter(|x| frame.at(*x, y)[1] > 200).count();
        assert!(white(&lent, 92) == 0 && white(&lent, 135) > 20, "{} {}", white(&lent, 92), white(&lent, 135));
        Ok(())
    }

    /// Left alone it dozes off, by itself; and wakes at the first move of the pointer. (Told as if it had been left long ago.)
    #[test]
    fn it_dozes_off_and_wakes() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let all = engine.comp.CreateContainerVisual()?;
        all.SetSize(Vector2 { X: 400.0, Y: 180.0 })?;
        let at = Foothold { mid: 200.0, foot: 140.0, side: 192.0 };
        let idle = lumbak_core::gesture::read(include_str!("../../../assets/brand/transparent/idle.svg"));
        let sleep = lumbak_core::gesture::read(include_str!("../../../assets/brand/transparent/sleep.svg"));
        let puppet = Puppet::new(&painter, at.side, Color { A: 255, R: 0, G: 0, B: 0 }, at, idle.as_ref().zip(sleep.as_ref()))?;
        all.Children()?.InsertAtTop(puppet.visual())?;
        // How high an eye is: the most dark there is in a column of the face.
        let high = |name| -> Result<usize> {
            let frame = seen(&all, 400, 180, 420)?;
            frame.keep(name).map_err(windows::core::Error::from)?;
            Ok((140..260).map(|x| (72..120).filter(|y| frame.at(x, *y)[2] < 64).count()).max().unwrap_or(0))
        };
        puppet.aim.StopAnimation(h!("Opacity"))?;
        puppet.aim.SetOpacity(0.0)?;
        let shut = high("asleep")?;
        puppet.watch(Some((200.0, 92.0)))?;
        // (It may be blinking just then, or the compositor busy: looked at up to three times.)
        let mut open = 0;
        for _ in 0..3 {
            open = open.max(high("awake")?);
            if open > 18 {
                break;
            }
        }
        assert!(shut < 12 && open > 18, "{shut} {open}");
        Ok(())
    }
}
