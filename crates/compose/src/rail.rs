//! A rail: a thin line filled as far as something has gone, with a knob there. Where that is belongs to one number of the
//! compositor's, which takes it to the end by itself over the time there is left: nothing is painted, and nothing of ours
//! runs meanwhile.
use crate::{Painter, Tint};
use std::cell::Cell;
use std::time::Duration;
use windows::Foundation::TimeSpan;
use windows::UI::Composition::{CompositionEllipseGeometry, CompositionObject, CompositionPropertySet, CompositionRoundedRectangleGeometry, Compositor, ShapeVisual};
use windows::core::{HSTRING, Interface, Result, h};
use windows_numerics::{Vector2, Vector3};

/// How long it takes to where it has to be, when it doesn't go there at once.
const SOFT: Duration = Duration::from_millis(260);
/// How much bigger the knob is in the hand.
const GROWN: f32 = 1.35;

pub struct Rail {
    comp: Compositor,
    /// "v": how far along, 0 to 1; and "w": how far it can go, px.
    props: CompositionPropertySet,
    visual: ShapeVisual,
    knob: CompositionEllipseGeometry,
    /// All of the line, filled or not.
    whole: CompositionRoundedRectangleGeometry,
    /// How high it all is with the knob, and the knob's radius.
    high: f32,
    round: f32,
    grown: Cell<bool>,
}

impl Rail {
    /// A line `wide` px long and `thick`, filled in `tint` and the rest of it in `rest`, and a knob of that radius, whose
    /// edge is the line's end at both ends. (A flat bar's line has `square` ones.)
    pub fn new(painter: &Painter, wide: f32, thick: f32, round: f32, square: bool, [tint, rest, knob]: [Tint; 3]) -> Result<Self> {
        let comp = &painter.comp;
        let (props, visual) = (comp.CreatePropertySet()?, comp.CreateShapeVisual()?);
        props.InsertScalar(h!("v"), 0.0)?;
        // Room around it for the knob at its biggest, at both ends too.
        let high = 2.0 * (round * GROWN).ceil();
        let middle = high / 2.0;
        props.InsertScalar(h!("w"), 0.0)?;
        let tie = |what: &CompositionObject, property: &HSTRING, to: String| -> Result<()> {
            let e = comp.CreateExpressionAnimationWithExpression(&HSTRING::from(to))?;
            e.SetReferenceParameter(h!("p"), &props)?;
            what.StartAnimation(property, &e)
        };
        let line = |colour: Tint| -> Result<_> {
            let line = comp.CreateRoundedRectangleGeometry()?;
            line.SetOffset(Vector2 { X: middle - round, Y: middle - thick / 2.0 })?;
            line.SetSize(Vector2 { X: 0.0, Y: thick })?;
            let end = if square { 0.0 } else { thick / 2.0 };
            line.SetCornerRadius(Vector2 { X: end, Y: end })?;
            let shape = comp.CreateSpriteShapeWithGeometry(&line)?;
            shape.SetFillBrush(&painter.brush(colour)?)?;
            visual.Shapes()?.Append(&shape)?;
            Ok(line)
        };
        let whole = line(rest)?;
        tie(&line(tint)?.cast()?, h!("Size"), format!("Vector2({round} + p.w * p.v, {thick})"))?;
        let ball = comp.CreateEllipseGeometry()?;
        ball.SetRadius(Vector2 { X: round, Y: round })?;
        tie(&ball.cast()?, h!("Center"), format!("Vector2({middle} + p.w * p.v, {middle})"))?;
        let shape = comp.CreateSpriteShapeWithGeometry(&ball)?;
        shape.SetFillBrush(&painter.brush(knob)?)?;
        visual.Shapes()?.Append(&shape)?;
        let rail = Rail { comp: comp.clone(), props, visual, knob: ball, whole, high, round, grown: Cell::new(false) };
        rail.resize(wide)?;
        Ok(rail)
    }

    /// Its line is `wide` px long from now on.
    pub fn resize(&self, wide: f32) -> Result<()> {
        let way = wide - 2.0 * self.round;
        self.props.InsertScalar(h!("w"), way)?;
        self.visual.SetSize(Vector2 { X: way + self.high, Y: self.high })?;
        self.whole.SetSize(Vector2 { X: wide, Y: self.whole.Size()?.Y })
    }

    pub fn visual(&self) -> &ShapeVisual {
        &self.visual
    }

    /// It is there, or it isn't: in a moment if it is `soft`, or at once.
    pub fn show(&self, on: bool, soft: bool) -> Result<()> {
        crate::flight::show(&self.comp, &self.visual.cast()?, None, if on { 1.0 } else { 0.0 }, 0, if soft { 160 } else { 0 })
    }

    /// Its line begins at `x` and runs along `y`, within what holds it.
    pub fn place(&self, x: f32, y: f32) -> Result<()> {
        self.visual.SetOffset(Vector3 { X: x + self.round - self.high / 2.0, Y: y - self.high / 2.0, Z: 0.0 })
    }

    /// Its line begins at `y` and goes up along `x`.
    pub fn stand(&self, x: f32, y: f32) -> Result<()> {
        self.visual.SetRotationAngleInDegrees(-90.0)?;
        self.visual.SetOffset(Vector3 { X: x - self.high / 2.0, Y: y + self.high / 2.0 - self.round, Z: 0.0 })
    }

    /// Be `part` of the way along now, or soon if it is `soft`; and from there go on to the end, to be there in `left`.
    /// None: it stays.
    pub fn go(&self, part: f32, left: Option<Duration>, soft: bool) -> Result<()> {
        let Some(steps) = steps(part, left, soft) else { return crate::rest(&self.comp, &self.props, h!("v"), part) };
        let way = self.comp.CreateScalarKeyFrameAnimation()?;
        let (ease, even) = (self.comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.33, Y: 1.0 }, Vector2 { X: 0.68, Y: 1.0 })?, self.comp.CreateLinearEasingFunction()?);
        let (first, there) = steps.first;
        // (With no first step it begins wherever it is.)
        if first == 0.0 { way.InsertKeyFrame(0.0, there)? } else { way.InsertKeyFrameWithEasingFunction(first, there, &ease)? }
        if first < 1.0 {
            way.InsertKeyFrameWithEasingFunction(1.0, 1.0, &even)?;
        }
        way.SetDuration(TimeSpan { Duration: i64::try_from(steps.time.as_nanos() / 100).unwrap_or(i64::MAX) })?;
        self.props.StartAnimation(h!("v"), &way)
    }

    /// The knob is under the pointer, or in the hand: it grows a little.
    pub fn grow(&self, on: bool) -> Result<()> {
        if self.grown.replace(on) == on {
            return Ok(());
        }
        let r = if on { self.round * GROWN } else { self.round };
        let way = self.comp.CreateVector2KeyFrameAnimation()?;
        way.InsertKeyFrame(1.0, Vector2 { X: r, Y: r })?;
        way.SetDuration(TimeSpan { Duration: 1_400_000 })?;
        self.knob.StartAnimation(h!("Radius"), &way)
    }
}

impl Drop for Rail {
    fn drop(&mut self) {
        crate::let_go(&self.visual);
    }
}


/// An animation in one or two steps: when the first ends, as a part of it all, and where; the second, if there is one, goes
/// from there to the end at an even pace.
#[derive(PartialEq, Debug)]
struct Steps {
    first: (f32, f32),
    time: Duration,
}

/// None: there is nothing to move, it is at `part`.
fn steps(part: f32, left: Option<Duration>, soft: bool) -> Option<Steps> {
    Some(match (left, soft) {
        (None, false) => return None,
        (None, true) => Steps { first: (1.0, part), time: SOFT },
        (Some(left), false) => Steps { first: (0.0, part), time: left.max(Duration::from_millis(1)) },
        (Some(left), true) if left <= SOFT => Steps { first: (1.0, 1.0), time: SOFT },
        (Some(left), true) => {
            // Where it will be by then, so that it doesn't fall behind.
            let gone = SOFT.div_duration_f32(left);
            Steps { first: (gone, part + (1.0 - part) * gone), time: left }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Engine;

    const MIN: Duration = Duration::from_secs(60);


    /// Softly or at once, it ends at the end when the track does, and on its way there is where the track is.
    #[test]
    fn it_is_at_the_end_when_the_track_is() {
        assert_eq!(steps(0.25, Some(MIN), false), Some(Steps { first: (0.0, 0.25), time: MIN }));
        let soft = steps(0.25, Some(MIN), true).unwrap();
        let gone = 0.26 / 60.0;
        assert!((soft.first.0 - gone).abs() < 1e-6 && (soft.first.1 - (0.25 + 0.75 * gone)).abs() < 1e-6 && soft.time == MIN, "{soft:?}");
        assert_eq!(steps(0.999, Some(Duration::from_millis(40)), true), Some(Steps { first: (1.0, 1.0), time: SOFT }));
    }

    #[test]
    fn what_is_paused_goes_there_and_stays() {
        assert_eq!((steps(0.4, None, false), steps(0.4, None, true)), (None, Some(Steps { first: (1.0, 0.4), time: SOFT })));
    }

    /// The compositor takes the shapes, what ties them, and every way of going.
    #[test]
    fn the_compositor_takes_it() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let white = Tint::Is(windows::UI::Color { A: 255, R: 255, G: 255, B: 255 });
        let rail = Rail::new(&painter, 290.0, 4.0, 5.0, false, [white; 3])?;
        rail.place(140.0, 60.0)?;
        for (left, soft) in [(None, false), (None, true), (Some(MIN), false), (Some(MIN), true)] {
            rail.go(0.5, left, soft)?;
        }
        rail.grow(true)?;
        rail.grow(false)?;
        Ok(())
    }
}
