//! lumbak's little character (`assets/brand`): a bar with two eyes and a line under it, five shapes of the compositor's that
//! its gestures move. No picture of it is painted nor kept: it is as sharp at any size, and nothing of ours runs while it
//! moves. (Its eyes are cut out in the drawings; here they are of the colour of what is behind.)
use crate::{Painter, Plate, Shape, Surface};
use lumbak_core::gesture::{Gesture, Key};
use windows::Foundation::TimeSpan;
use windows::UI::Color;
use windows::UI::Composition::{AnimationDelayBehavior, AnimationIterationBehavior, CompositionEasingFunction, CompositionStrokeCap, Compositor, ContainerVisual, KeyFrameAnimation};
use windows::core::{HSTRING, Interface, Result, h};
use windows_numerics::{Vector2, Vector3};

pub struct Puppet {
    /// What takes it from one place to another, whatever it is doing.
    bearer: ContainerVisual,
    side: f32,
    ground: Color,
    figure: Figure,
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

/// Where the line under it ends, in the drawing's units.
const FOOT: f32 = 22.9;

impl Puppet {
    /// How long it is in the air from one place to another, ms.
    pub const HOP: u32 = 460;

    /// At `at`, white with eyes of `ground`, making those gestures one after another from now on: the last may be one that
    /// never ends, and with none it is still. `side`: the most px across it will be (it is drawn for that).
    pub fn new(painter: &Painter, side: f32, ground: Color, at: Foothold, gestures: &[Gesture]) -> Result<Puppet> {
        let bearer = painter.comp.CreateContainerVisual()?;
        let figure = Figure::new(painter, side, ground, gestures)?;
        bearer.Children()?.InsertAtTop(figure.stage.visual())?;
        let k = at.side / side;
        bearer.SetOffset(Vector3 { X: (at.mid - at.side / 2.0).round(), Y: (at.foot - FOOT / 32.0 * at.side).round(), Z: 0.0 })?;
        bearer.SetScale(Vector3 { X: k, Y: k, Z: 1.0 })?;
        Ok(Puppet { bearer, side, ground, figure })
    }

    /// Those gestures from now on, in place of what it was doing. What it was, to be kept until it has gone.
    pub fn play(&mut self, painter: &Painter, gestures: &[Gesture]) -> Result<impl Sized + use<>> {
        let new = Figure::new(painter, self.side, self.ground, gestures)?;
        self.bearer.Children()?.InsertAtTop(new.stage.visual())?;
        // (One through the other: it may have been looking elsewhere.)
        new.stage.cross(&self.figure.stage, 140)?;
        Ok(std::mem::replace(&mut self.figure, new))
    }

    /// Hop to the first of those places from wherever it is, and from each to the next after `stay` ms there.
    pub fn hop(&self, stops: &[Foothold], stay: u32) -> Result<()> {
        let comp = self.bearer.Compositor()?;
        let bezier = |a: (f32, f32), b: (f32, f32)| comp.CreateCubicBezierEasingFunction(Vector2 { X: a.0, Y: a.1 }, Vector2 { X: b.0, Y: b.1 });
        let (even, up, down) = (bezier((0.4, 0.0), (0.3, 1.0))?, bezier((0.2, 0.6), (0.5, 1.0))?, bezier((0.5, 0.0), (0.8, 0.5))?);
        let all = (stops.len() as u32 * (Self::HOP + stay)).saturating_sub(stay).max(1);
        let when = |ms: u32| ms as f32 / all as f32;
        let (x, y, size) = (comp.CreateScalarKeyFrameAnimation()?, comp.CreateScalarKeyFrameAnimation()?, comp.CreateVector3KeyFrameAnimation()?);
        let mut before = None;
        for (n, stop) in stops.iter().enumerate() {
            let (from, k) = (n as u32 * (Self::HOP + stay), stop.side / self.side);
            let to = ((stop.mid - stop.side / 2.0).round(), (stop.foot - FOOT / 32.0 * stop.side).round(), Vector3 { X: k, Y: k, Z: 1.0 });
            let (top, land) = (when(from + Self::HOP * 2 / 5), when(from + Self::HOP));
            let rise = stop.side * 0.3;
            if let Some((was_x, was_y, was)) = before.replace(to) {
                x.InsertKeyFrame(when(from), was_x)?;
                y.InsertKeyFrame(when(from), was_y)?;
                size.InsertKeyFrame(when(from), was)?;
                y.InsertKeyFrameWithEasingFunction(top, to.1.min(was_y) - rise, &up)?;
            } else {
                // (Only the compositor knows where it is now.)
                y.InsertExpressionKeyFrameWithEasingFunction(top, &HSTRING::from(format!("Min(this.StartingValue, {:.1}) - {rise:.1}", to.1)), &up)?;
            }
            x.InsertKeyFrameWithEasingFunction(land, to.0, &even)?;
            y.InsertKeyFrameWithEasingFunction(land, to.1, &down)?;
            size.InsertKeyFrameWithEasingFunction(land, to.2, &even)?;
        }
        let time = TimeSpan { Duration: i64::from(all) * 10_000 };
        x.SetDuration(time)?;
        y.SetDuration(time)?;
        size.SetDuration(time)?;
        self.bearer.StartAnimation(h!("Offset.X"), &x)?;
        self.bearer.StartAnimation(h!("Offset.Y"), &y)?;
        self.bearer.StartAnimation(h!("Scale"), &size)
    }

    /// Over all there is in what holds it: something came after it.
    pub fn rise(&self) -> Result<()> {
        let all = self.bearer.Parent()?.Children()?;
        all.Remove(&self.bearer)?;
        all.InsertAtTop(&self.bearer)
    }

    pub fn visual(&self) -> &ContainerVisual {
        &self.bearer
    }
}

/// Its shapes, making the gestures they were made with.
struct Figure {
    /// What holds them, clear.
    stage: Surface,
    _boxes: Vec<Plate>,
}

impl Figure {
    fn new(painter: &Painter, side: f32, ground: Color, gestures: &[Gesture]) -> Result<Figure> {
        let stage = Surface::new(painter, side as u32, side as u32)?;
        let k = side / 32.0;
        let mover = Mover { comp: &painter.comp, ease: painter.comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.42, Y: 0.0 }, Vector2 { X: 0.58, Y: 1.0 })?.cast()?, k, gestures };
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
        let line = mover.part("line", &stage_there, (20.0, 22.15))?;
        put(&line, (8.0, 1.5), 0.75, white)?;
        let face = mover.part("face", &stage_there, (16.0, 15.0))?;
        put(&face, (24.0, 10.0), 2.7, white)?;
        let eyes = mover.part("eyes", &face, (4.0, 0.0))?;
        for x in [-2.5, 2.5] {
            put(&mover.part("lids", &eyes, (x, 0.0))?, (2.0, 4.2), 1.0, ground)?;
        }
        if gestures.iter().any(|g| g.part("happy").is_some()) {
            smile(painter, &mover.part("happy", &eyes, (0.0, 0.0))?, k, ground)?;
        }
        Ok(Figure { stage, _boxes: boxes })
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
    gestures: &'a [Gesture<'a>],
}

impl Mover<'_> {
    /// A part of it at `at` within `under`: what goes in there moves as that part does. A gesture starts and ends with all
    /// in its place, so each has a visual of its own, one in another, and the next only waits for the ones before: nobody
    /// has to be told that one ended.
    fn part(&self, name: &str, under: &ContainerVisual, (x, y): (f32, f32)) -> Result<ContainerVisual> {
        let mut inner = self.comp.CreateContainerVisual()?;
        inner.SetOffset(Vector3 { X: x * self.k, Y: y * self.k, Z: 0.0 })?;
        under.Children()?.InsertAtTop(&inner)?;
        let mut wait = 0;
        for gesture in self.gestures {
            if let Some(keys) = gesture.part(name) {
                let moves = self.comp.CreateContainerVisual()?;
                inner.Children()?.InsertAtTop(&moves)?;
                self.go(&moves, gesture, keys, wait)?;
                inner = moves;
            }
            wait += gesture.ms;
        }
        Ok(inner)
    }

    fn go(&self, visual: &ContainerVisual, gesture: &Gesture, keys: &[Key], wait: u32) -> Result<()> {
        let timed = |way: &KeyFrameAnimation| -> Result<()> {
            way.SetDuration(TimeSpan { Duration: i64::from(gesture.ms) * 10_000 })?;
            way.SetDelayTime(TimeSpan { Duration: i64::from(wait) * 10_000 })?;
            way.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
            if gesture.loops { way.SetIterationBehavior(AnimationIterationBehavior::Forever) } else { Ok(()) }
        };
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
