//! A plate: a box of one colour with round corners that goes where it is told on springs. What
//! marks the thing chosen, a switch's knob, the line under an open app. Nothing is painted, ever:
//! the compositor draws the shape, and moves it.
use crate::coat::{self, Coat, pour};
use crate::glass::Swing;
use crate::{Painter, Shape, Tint};
use std::cell::Cell;
use windows::Foundation::{IReference, PropertyValue, TimeSpan};
use windows::UI::Color;
use windows::UI::Composition::{AnimationIterationBehavior, CompositionColorBrush, CompositionGradientBrush, CompositionMappingMode, CompositionObject, CompositionPropertySet, CompositionSpriteShape, Compositor, ShapeVisual, SpriteVisual};
use windows::Win32::UI::WindowsAndMessaging::GetCaretBlinkTime;
use windows::core::{HSTRING, Interface, Result, h};
use windows_numerics::Vector2;

pub struct Plate {
    comp: Compositor,
    /// x, y, w, h, r: what the springs run on.
    props: CompositionPropertySet,
    visual: ShapeVisual,
    to: Cell<Shape>,
    brush: CompositionColorBrush,
    /// It is an accent's, shared by all that is of it.
    live: bool,
    /// What [`Plate::show`] was last asked for.
    seen: Cell<f32>,
    /// The last of its shapes is its line ([`Plate::edge`]).
    lined: Cell<bool>,
    coat: Cell<Option<&'static Coat>>,
}

impl Plate {
    /// At `at` within what will hold it ([`Plate::visual`] goes into a glass or under a surface).
    /// With an accent for `tint` it follows that by itself: it is not to be [`tinted`](Plate::tint) then.
    pub fn new(painter: &Painter, at: Shape, tint: impl Into<Tint>) -> Result<Self> {
        let tint = tint.into();
        Self::made(painter.comp.clone(), at, painter.brush(tint)?, matches!(tint, Tint::Live(..)))
    }

    /// Another of the same colour, at `at`; or of the same coat.
    pub fn another(&self, at: Shape) -> Result<Self> {
        let brush = if self.live { self.brush.clone() } else { self.comp.CreateColorBrushWithColor(self.brush.Color()?)? };
        let plate = Self::made(self.comp.clone(), at, brush, self.live)?;
        match self.coat.get() {
            Some(coat) => plate.coated(coat),
            None => Ok(plate),
        }
    }

    /// With that finish in place of its colour: its gradient, and its two lines.
    pub fn coated(self, coat: &'static Coat) -> Result<Self> {
        let shapes = self.visual.Shapes()?;
        shapes.GetAt(0)?.cast::<CompositionSpriteShape>()?.SetFillBrush(&pour(&self.comp, coat.ramp, coat.to)?)?;
        coat.lines(&self.comp, &self.props, &self.visual)?;
        self.coat.set(Some(coat));
        Ok(self)
    }

    fn made(comp: Compositor, at: Shape, brush: CompositionColorBrush, live: bool) -> Result<Self> {
        let props = comp.CreatePropertySet()?;
        for (name, v) in at.numbers() {
            props.InsertScalar(&HSTRING::from(name), v)?;
        }
        let tie = |what: &CompositionObject, property: &HSTRING, to: &HSTRING| -> Result<()> {
            let e = comp.CreateExpressionAnimationWithExpression(to)?;
            e.SetReferenceParameter(h!("p"), &props)?;
            what.StartAnimation(property, &e)
        };
        let outline = comp.CreateRoundedRectangleGeometry()?;
        tie(&outline.cast()?, h!("Size"), h!("Vector2(p.w, p.h)"))?;
        tie(&outline.cast()?, h!("CornerRadius"), h!("Vector2(Min(p.r, Min(p.w, p.h) / 2), Min(p.r, Min(p.w, p.h) / 2))"))?;
        let shape = comp.CreateSpriteShapeWithGeometry(&outline)?;
        shape.SetFillBrush(&brush)?;
        let visual = comp.CreateShapeVisual()?;
        visual.Shapes()?.Append(&shape)?;
        tie(&visual.cast()?, h!("Offset"), h!("Vector3(p.x, p.y, 0)"))?;
        tie(&visual.cast()?, h!("Size"), h!("Vector2(p.w, p.h)"))?;
        Ok(Plate { comp, props, visual, to: Cell::new(at), brush, live, seen: Cell::new(1.0), lined: Cell::new(false), coat: Cell::new(None) })
    }

    pub fn visual(&self) -> &ShapeVisual {
        &self.visual
    }

    /// A box that is as this one, wherever it goes and however big: what is put in it is cut to its shape.
    pub fn within(&self) -> Result<SpriteVisual> {
        let inside = self.comp.CreateSpriteVisual()?;
        inside.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
        let outline = self.visual.Shapes()?.GetAt(0)?.cast::<CompositionSpriteShape>()?.Geometry()?;
        inside.SetClip(&self.comp.CreateGeometricClipWithGeometry(&outline)?)?;
        self.visual.Children()?.InsertAtTop(&inside)?;
        Ok(inside)
    }

    /// Where it is going.
    pub fn to(&self) -> Shape {
        self.to.get()
    }

    /// With a light of that colour over its own, from its top down so many px: within its shape, wherever that goes. (Before any line.)
    pub fn shine(&self, colour: Color, high: f32) -> Result<()> {
        let shapes = self.visual.Shapes()?;
        let of = |part: f32| Color { A: (f32::from(colour.A) * part) as u8, ..colour };
        let light = pour(&self.comp, &[(0.0, of(1.0)), (0.4, of(0.5)), (0.75, of(0.12)), (1.0, of(0.0))], (0.0, high))?;
        light.cast::<CompositionGradientBrush>()?.SetMappingMode(CompositionMappingMode::Absolute)?;
        let shape = self.comp.CreateSpriteShapeWithGeometry(&shapes.GetAt(0)?.cast::<CompositionSpriteShape>()?.Geometry()?)?;
        shape.SetFillBrush(&light)?;
        shapes.Append(&shape)
    }

    /// With a line of that many px along its edge, inside it.
    pub fn edge(&self, px: f32, colour: Color) -> Result<()> {
        self.line(px, &self.comp.CreateColorBrushWithColor(colour)?)
    }

    /// The same of an accent, which it follows by itself.
    pub fn edge_of(&self, painter: &Painter, px: f32, tint: Tint) -> Result<()> {
        self.line(px, &painter.brush(tint)?)
    }

    fn line(&self, px: f32, brush: &CompositionColorBrush) -> Result<()> {
        let shapes = self.visual.Shapes()?;
        if self.lined.replace(true) {
            shapes.RemoveAtEnd()?;
        }
        shapes.Append(&coat::line(&self.comp, &self.props, 0.0, px, brush)?)
    }

    /// Go to `to` on springs that don't swing past: Windows moves it, nothing of ours runs.
    pub fn go(&self, to: Shape) -> Result<()> {
        self.go_as(to, Swing::like((0.92, 0.038)))
    }

    /// The same as `swing` says: that of the glass it is in, for what goes across it.
    pub fn go_as(&self, to: Shape, swing: Swing) -> Result<()> {
        let (was, (damping, period)) = (self.to.replace(to), swing.feel());
        for ((name, end), (_, before)) in to.numbers().into_iter().zip(was.numbers()) {
            if end == before {
                continue;
            }
            // From wherever it is now: a spring with no start takes the value it finds.
            let spring = self.comp.CreateSpringScalarAnimation()?;
            spring.SetFinalValue(&PropertyValue::CreateSingle(end)?.cast::<IReference<f32>>()?)?;
            spring.SetDampingRatio(damping)?;
            spring.SetPeriod(TimeSpan { Duration: (period * 1e7).round() as i64 })?;
            self.props.StartAnimation(&HSTRING::from(name), &spring)?;
        }
        Ok(())
    }

    /// Be at `to` now.
    pub fn put(&self, to: Shape) -> Result<()> {
        self.to.set(to);
        for (name, v) in to.numbers() {
            let name = HSTRING::from(name);
            crate::rest(&self.comp, &self.props, &name, v)?;
        }
        Ok(())
    }

    /// Fade to `opacity` (0 to 1), a short one.
    pub fn fade(&self, opacity: f32) -> Result<()> {
        self.fade_after(0, opacity)
    }

    /// The same, `wait` ms from now: the compositor waits, not a timer. Another fade before that is instead of it.
    pub fn fade_after(&self, wait: u32, opacity: f32) -> Result<()> {
        let fade = self.comp.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, opacity)?;
        fade.SetDelayTime(TimeSpan { Duration: wait as i64 * 10_000 })?;
        fade.SetDuration(TimeSpan { Duration: 1_600_000 })?;
        self.visual.StartAnimation(h!("Opacity"), &fade)
    }

    /// Be out of sight now, for one just made that [`Plate::show`] will bring.
    pub fn hidden(self) -> Result<Self> {
        self.seen.set(0.0);
        self.visual.SetOpacity(0.0)?;
        Ok(self)
    }

    /// The opacity it was last told to have by [`Plate::show`].
    pub fn seen(&self) -> f32 {
        self.seen.get()
    }

    /// Have `opacity` in `ms`. Asked for the same again it does nothing: whoever lays things out anew needs not
    /// know what they were. (Not to be mixed with [`Plate::fade`], which it doesn't hear of.)
    pub fn show(&self, opacity: f32, ms: i64) -> Result<()> {
        if self.seen.replace(opacity) == opacity {
            return Ok(());
        }
        let fade = self.comp.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, opacity)?;
        fade.SetDuration(TimeSpan { Duration: ms * 10_000 })?;
        self.visual.StartAnimation(h!("Opacity"), &fade)
    }

    /// Light up that many times, softly, and stay with `rest` ([`Plate::show`] takes it from there).
    pub fn pulse(&self, times: u32, rest: f32) -> Result<()> {
        self.seen.set(rest);
        let pulse = self.comp.CreateScalarKeyFrameAnimation()?;
        let steps = 2 * times.max(1);
        for n in 1..=steps {
            let opacity = if n % 2 == 1 { 1.0 } else if n == steps { rest } else { rest * 0.4 };
            pulse.InsertKeyFrame(n as f32 / steps as f32, opacity)?;
        }
        pulse.SetDuration(TimeSpan { Duration: steps as i64 * 4_000_000 })?;
        self.visual.StartAnimation(h!("Opacity"), &pulse)
    }

    /// Run along `track` from one end to the other again and again, as something does that nobody knows when it ends. Windows
    /// does it until this is told to be somewhere with [`Plate::put`].
    pub fn sweep(&self, track: Shape) -> Result<()> {
        let stands = track.h > track.w;
        let (place, size, from, long) = if stands { (h!("y"), h!("h"), track.y, track.h) } else { (h!("x"), h!("w"), track.x, track.w) };
        self.put(if stands { Shape { h: 0.0, ..track } } else { Shape { w: 0.0, ..track } })?;
        // (It grows as it leaves and shrinks as it arrives: never out of the track, with nothing to cut it.)
        for (name, steps) in [(place, [(0.35, from), (1.0, from + long)]), (size, [(0.5, 0.45 * long), (1.0, 0.0)])] {
            let run = self.comp.CreateScalarKeyFrameAnimation()?;
            let even = self.comp.CreateLinearEasingFunction()?;
            run.InsertKeyFrame(0.0, if name == place { from } else { 0.0 })?;
            for (at, v) in steps {
                run.InsertKeyFrameWithEasingFunction(at, v, &even)?;
            }
            run.SetDuration(TimeSpan { Duration: 16_000_000 })?;
            run.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
            self.props.StartAnimation(name, &run)?;
        }
        Ok(())
    }

    /// Set a private brush when motion is off.
    pub fn tint_now(&self, to: Color) -> Result<()> {
        self.brush.SetColor(to)
    }

    /// Take another colour, not in a cut.
    pub fn tint(&self, to: Color) -> Result<()> {
        crate::glass::recolour(&self.comp, &self.brush.cast()?, to)
    }

    /// Blink as a caret does, as fast as the user has Windows' (or not at all), from lit. Windows does it
    /// for as long as this is on screen; said again, it starts again: a caret stays lit while one types.
    pub fn blink(&self) -> Result<()> {
        let half = unsafe { GetCaretBlinkTime() };
        let blink = self.comp.CreateScalarKeyFrameAnimation()?;
        // (0 is an error, and the most there is means never.)
        let steps: &[(f32, f32)] = if half == 0 || half == u32::MAX { &[(0.0, 1.0), (1.0, 1.0)] } else { &[(0.0, 1.0), (0.5, 1.0), (0.6, 0.0), (0.9, 0.0), (1.0, 1.0)] };
        for (at, opacity) in steps {
            blink.InsertKeyFrame(*at, *opacity)?;
        }
        blink.SetDuration(TimeSpan { Duration: 2 * i64::from(half.clamp(200, 2000)) * 10_000 })?;
        if steps.len() > 2 {
            blink.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
        }
        self.visual.StartAnimation(h!("Opacity"), &blink)
    }
}

#[cfg(test)]
impl Plate {
    pub(crate) fn shares(&self, other: &Plate) -> bool {
        self.brush == other.brush
    }
}

impl Drop for Plate {
    fn drop(&mut self) {
        if let Ok(p) = self.visual.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.visual));
        }
    }
}
