//! What tells how much of a hundred: a ring that fills, which is a shape of the compositor's and is never
//! painted, and the line of how it has been, which is.
use crate::paint::colour;
use crate::{Context, Painter, Shape, Tint};
use std::cell::Cell;
use std::time::Duration;
use windows::Foundation::{IReference, PropertyValue, TimeSpan};
use windows::UI::Color;
use windows::UI::Composition::{AnimationIterationBehavior, CompositionEllipseGeometry, CompositionPropertySet, CompositionStrokeCap, ShapeVisual, SpringScalarNaturalMotionAnimation, SpriteVisual};
use windows::Win32::Graphics::Direct2D::Common::{D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN};
use windows::Win32::Graphics::Direct2D::{D2D1_CAP_STYLE_ROUND, D2D1_LINE_JOIN_ROUND, D2D1_STROKE_STYLE_PROPERTIES, ID2D1PathGeometry};
use windows::core::{HSTRING, Interface, Result, h};
use windows_numerics::{Vector2, Vector3};

/// How much of a whole something is, 0 to 1. One for all the rings that show it, on every monitor: it moves
/// once and they follow. (An animation is most of what a new number costs.)
pub struct Level {
    /// "v".
    props: CompositionPropertySet,
    /// What moves it, kept: it is told where to each time.
    spring: SpringScalarNaturalMotionAnimation,
    to: Cell<f32>,
}

impl Level {
    pub fn new(painter: &Painter) -> Result<Self> {
        let props = painter.comp.CreatePropertySet()?;
        props.InsertScalar(h!("v"), 0.0)?;
        let spring = painter.comp.CreateSpringScalarAnimation()?;
        spring.SetDampingRatio(1.0)?;
        spring.SetPeriod(TimeSpan { Duration: 700_000 })?;
        Ok(Level { props, spring, to: Cell::new(0.0) })
    }

    /// Be at `part` now.
    pub fn put(&self, part: f32) -> Result<()> {
        self.to.set(part);
        crate::rest(&self.props.Compositor()?, &self.props, h!("v"), part)
    }

    /// Go to `part` on a spring that doesn't swing past.
    pub fn go(&self, part: f32) -> Result<()> {
        if self.to.replace(part) == part {
            return Ok(()); // (a spring to where it already is makes the compositor draw for nothing)
        }
        self.spring.SetFinalValue(&PropertyValue::CreateSingle(part)?.cast::<IReference<f32>>()?)?;
        self.props.StartAnimation(h!("v"), &self.spring)
    }

    /// Fill, from wherever it is, and empty evenly for as long as is left. One animation of the compositor's, and nobody
    /// counts.
    pub fn drain(&self, left: Duration) -> Result<()> {
        const FILLS: f32 = 240.0;
        self.to.set(0.0);
        let comp = self.props.Compositor()?;
        let ms = (left.as_millis() as f32).max(2.0 * FILLS);
        let (full, even) = (FILLS / ms, comp.CreateLinearEasingFunction()?);
        let way = comp.CreateScalarKeyFrameAnimation()?;
        way.InsertExpressionKeyFrame(0.0, h!("this.StartingValue"))?;
        way.InsertKeyFrameWithEasingFunction(full, 1.0 - full, &even)?;
        way.InsertKeyFrameWithEasingFunction(1.0, 0.0, &even)?;
        way.SetDuration(TimeSpan { Duration: (ms * 10_000.0) as i64 })?;
        self.props.StartAnimation(h!("v"), &way)
    }
}

pub struct Ring {
    visual: ShapeVisual,
}

impl Ring {
    /// `side` px across and its line `thick`, filled in `tint` as far as `level` is; the rest in `rest`.
    pub fn new(painter: &Painter, level: &Level, side: f32, thick: f32, tint: Tint, rest: Tint) -> Result<Self> {
        Self::of(painter, level, (side, thick), [tint, rest], 1.0)
    }

    /// The same open at its foot, as a dial: three quarters of a ring.
    pub fn dial(painter: &Painter, level: &Level, side: f32, thick: f32, tint: Tint, rest: Tint) -> Result<Self> {
        let ring = Self::of(painter, level, (side, thick), [tint, rest], 0.75)?;
        ring.visual.SetCenterPoint(Vector3 { X: side / 2.0, Y: side / 2.0, Z: 0.0 })?;
        ring.visual.SetRotationAngleInDegrees(225.0)?;
        Ok(ring)
    }

    /// Of which there is only `all`, from its top on.
    fn of(painter: &Painter, level: &Level, (side, thick): (f32, f32), [tint, rest]: [Tint; 2], all: f32) -> Result<Self> {
        let comp = &painter.comp;
        let visual = comp.CreateShapeVisual()?;
        visual.SetSize(Vector2 { X: side, Y: side })?;
        let (middle, radius) = (Vector2 { X: side / 2.0, Y: side / 2.0 }, (side - thick) / 2.0);
        let circle = |colour: Tint| -> Result<CompositionEllipseGeometry> {
            let line = comp.CreateEllipseGeometry()?;
            line.SetCenter(middle)?;
            line.SetRadius(Vector2 { X: radius, Y: radius })?;
            let shape = comp.CreateSpriteShapeWithGeometry(&line)?;
            shape.SetStrokeBrush(&painter.brush(colour)?)?;
            shape.SetStrokeThickness(thick)?;
            shape.SetStrokeStartCap(CompositionStrokeCap::Round)?;
            shape.SetStrokeEndCap(CompositionStrokeCap::Round)?;
            visual.Shapes()?.Append(&shape)?;
            Ok(line)
        };
        circle(rest)?.SetTrimEnd(all)?;
        let filled = comp.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("l.v * {all}")))?;
        filled.SetReferenceParameter(h!("l"), &level.props)?;
        circle(tint)?.StartAnimation(h!("TrimEnd"), &filled)?;
        Ok(Ring { visual })
    }

    /// A piece of a ring that goes round and round over `ground`, for `ms` and no longer: it comes, turns and goes by itself, and from
    /// then on costs nothing. For what is awaited, and may never come.
    pub fn turning(painter: &Painter, side: f32, thick: f32, tint: Tint, ground: Color, ms: u32) -> Result<Self> {
        const TURN: u32 = 900;
        let comp = &painter.comp;
        let visual = comp.CreateShapeVisual()?;
        visual.SetSize(Vector2 { X: side, Y: side })?;
        visual.SetCenterPoint(Vector3 { X: side / 2.0, Y: side / 2.0, Z: 0.0 })?;
        let circle = |radius: f32| -> Result<(CompositionEllipseGeometry, _)> {
            let line = comp.CreateEllipseGeometry()?;
            line.SetCenter(Vector2 { X: side / 2.0, Y: side / 2.0 })?;
            line.SetRadius(Vector2 { X: radius, Y: radius })?;
            let shape = comp.CreateSpriteShapeWithGeometry(&line)?;
            visual.Shapes()?.Append(&shape)?;
            Ok((line, shape))
        };
        circle(side / 2.0)?.1.SetFillBrush(&painter.brush(ground.into())?)?;
        let (line, shape) = circle(side / 2.0 - 1.5 * thick)?;
        line.SetTrimEnd(0.3)?;
        shape.SetStrokeBrush(&painter.brush(tint)?)?;
        shape.SetStrokeThickness(thick)?;
        shape.SetStrokeStartCap(CompositionStrokeCap::Round)?;
        shape.SetStrokeEndCap(CompositionStrokeCap::Round)?;
        let turn = comp.CreateScalarKeyFrameAnimation()?;
        turn.InsertKeyFrame(0.0, 0.0)?;
        turn.InsertKeyFrameWithEasingFunction(1.0, 360.0, &comp.CreateLinearEasingFunction()?)?;
        turn.SetDuration(TimeSpan { Duration: i64::from(TURN) * 10_000 })?;
        turn.SetIterationBehavior(AnimationIterationBehavior::Count)?;
        turn.SetIterationCount(ms.div_ceil(TURN) as i32)?;
        visual.StartAnimation(h!("RotationAngleInDegrees"), &turn)?;
        let seen = comp.CreateScalarKeyFrameAnimation()?;
        let soon = 180.0 / ms as f32;
        for (at, opacity) in [(0.0, 0.0), (soon, 1.0), (1.0 - soon, 1.0), (1.0, 0.0)] {
            seen.InsertKeyFrame(at, opacity)?;
        }
        seen.SetDuration(TimeSpan { Duration: i64::from(ms) * 10_000 })?;
        visual.StartAnimation(h!("Opacity"), &seen)?;
        Ok(Ring { visual })
    }

    /// It goes before its time.
    pub fn leave(&self) -> Result<()> {
        let fade = self.visual.Compositor()?.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, 0.0)?;
        fade.SetDuration(TimeSpan { Duration: 1_800_000 })?;
        self.visual.StartAnimation(h!("Opacity"), &fade)
    }

    pub fn visual(&self) -> &ShapeVisual {
        &self.visual
    }

    /// Its top left corner within what holds it.
    pub fn place(&self, x: f32, y: f32) -> Result<()> {
        self.visual.SetOffset(Vector3 { X: x.round(), Y: y.round(), Z: 0.0 })
    }
}

/// What something painted shows of itself from its left, or from its foot, as far as a level is: notches that light up, a ruler's.
pub struct Reveal {
    visual: SpriteVisual,
}

impl Reveal {
    pub fn new(painter: &Painter, level: &Level, painted: &crate::Surface) -> Result<Self> {
        Self::from(painter, level, painted, (h!("RightInset"), painted.size().0))
    }

    pub fn up(painter: &Painter, level: &Level, painted: &crate::Surface) -> Result<Self> {
        Self::from(painter, level, painted, (h!("TopInset"), painted.size().1))
    }

    fn from(painter: &Painter, level: &Level, painted: &crate::Surface, (side, long): (&HSTRING, u32)) -> Result<Self> {
        let (comp, (w, h)) = (&painter.comp, painted.size());
        let visual = comp.CreateSpriteVisual()?;
        visual.SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
        visual.Children()?.InsertAtTop(painted.visual())?;
        let clip = comp.CreateInsetClip()?;
        let hidden = comp.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("{long} * (1 - l.v)")))?;
        hidden.SetReferenceParameter(h!("l"), &level.props)?;
        clip.StartAnimation(side, &hidden)?;
        visual.SetClip(&clip)?;
        Ok(Reveal { visual })
    }

    /// `mark` goes along with it: from `x`, `y`, as far as `long` px.
    pub fn along(painter: &Painter, level: &Level, mark: &crate::Surface, (x, y): (f32, f32), long: f32) -> Result<()> {
        let e = painter.comp.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("Vector3({x} + {long} * l.v, {y}, 0)")))?;
        e.SetReferenceParameter(h!("l"), &level.props)?;
        mark.visual().StartAnimation(h!("Offset"), &e)
    }

    pub fn visual(&self) -> &SpriteVisual {
        &self.visual
    }

    pub fn place(&self, x: f32, y: f32) -> Result<()> {
        self.visual.SetOffset(Vector3 { X: x, Y: y, Z: 0.0 })
    }
}

impl Drop for Reveal {
    fn drop(&mut self) {
        if let Ok(p) = self.visual.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.visual));
        }
    }
}

impl Drop for Ring {
    fn drop(&mut self) {
        if let Ok(p) = self.visual.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.visual));
        }
    }
}

/// Part of a circle, from one turn of it to another (0 is its top, 1 all of it round), painted `thick` px wide with round ends.
pub fn arc(dc: &Context, (x, y): (f32, f32), radius: f32, (from, to): (f32, f32), thick: f32, tint: Color) -> Result<()> {
    // (In so many straight steps that none is seen: an arc of Direct2D's has two answers at half a turn.)
    const STEPS: usize = 48;
    let point = |n: usize| {
        let turn = (from + (to - from) * n as f32 / STEPS as f32) * std::f32::consts::TAU;
        Vector2 { X: x + radius * turn.sin(), Y: y - radius * turn.cos() }
    };
    unsafe {
        let factory = dc.GetFactory()?;
        let path = factory.CreatePathGeometry()?;
        let pen = path.Open()?;
        pen.BeginFigure(point(0), D2D1_FIGURE_BEGIN_HOLLOW);
        (1..=STEPS).for_each(|n| pen.AddLine(point(n)));
        pen.EndFigure(D2D1_FIGURE_END_OPEN);
        pen.Close()?;
        let round = D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, ..Default::default() };
        dc.DrawGeometry(&path, &dc.CreateSolidColorBrush(&colour(tint), None)?, thick, &factory.CreateStrokeStyle(&round, None)?);
    }
    Ok(())
}

/// How something has been, across all of `at`: each of `parts` (0 to 1 of its height) a step further on, and none a hole
/// in the line. `thick` px, and under it the same colour, faint.
pub fn line(dc: &Context, parts: impl ExactSizeIterator<Item = Option<f32>>, at: Shape, thick: f32, tint: Color) -> Result<()> {
    let step = at.w / parts.len().saturating_sub(1).max(1) as f32;
    // A line for each stretch without a hole; a point alone is a dot.
    let mut stretch = Vec::new();
    for (i, part) in parts.chain([None]).enumerate() {
        if let Some(part) = part {
            let point = (at.x + step * i as f32, at.y + 0.5 + (at.h - 1.0) * (1.0 - part));
            if stretch.is_empty() {
                stretch.push((point.0 - 0.1, point.1));
            }
            stretch.push(point);
        } else {
            graph(dc, &stretch, at.y + at.h - 1.0, thick, tint)?;
            stretch.clear();
        }
    }
    Ok(())
}

/// A line through `points`, `thick` px, and under it down to `foot` the same colour, faint.
fn graph(dc: &Context, points: &[(f32, f32)], foot: f32, thick: f32, tint: Color) -> Result<()> {
    let (Some(first), Some(last)) = (points.first(), points.last()) else { return Ok(()) };
    unsafe {
        let factory = dc.GetFactory()?;
        let path = |closed: bool| -> Result<ID2D1PathGeometry> {
            let path = factory.CreatePathGeometry()?;
            let pen = path.Open()?;
            let to = |(x, y): (f32, f32)| Vector2 { X: x, Y: y };
            pen.BeginFigure(to(if closed { (first.0, foot) } else { *first }), if closed { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
            points.iter().for_each(|p| pen.AddLine(to(*p)));
            if closed {
                pen.AddLine(to((last.0, foot)));
            }
            pen.EndFigure(if closed { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
            pen.Close()?;
            Ok(path)
        };
        let round = D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, ..Default::default() };
        let round = factory.CreateStrokeStyle(&round, None)?;
        let faint = Color { A: tint.A / 6, ..tint };
        dc.FillGeometry(&path(true)?, &dc.CreateSolidColorBrush(&colour(faint), None)?, None);
        dc.DrawGeometry(&path(false)?, &dc.CreateSolidColorBrush(&colour(tint), None)?, thick, &round);
    }
    Ok(())
}
