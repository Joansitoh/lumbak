//! How what is glass moves: springs, curves and changes of colour.

use super::*;

/// How the springs feel: a little bounce, quick to arrive.
pub(crate) const DAMPING: f32 = 0.82;
/// 1/ω in seconds (see `lumbak_core::spring`), not the time of a swing.
pub(crate) const PERIOD: f32 = 0.045;
/// How much less a swing takes when things move lightly, and what a glass that changes there does ([`Glass::turn`]): the ms in which
/// it is there, how much of it is seen at once (a click is answered in the next frame), the px it comes from, and the ms in which it goes.
pub(super) const QUICKER: f32 = 0.55;
/// How long everything takes of what its spring says: all of the program goes quicker or slower by this one number.
pub(super) const PACE: f32 = 0.75;
pub(super) const TURNS: i64 = 130;
pub(super) const AT_ONCE: f32 = 0.35;
pub(super) const FROM: f32 = 8.0;
pub(super) const GOES: u32 = 80;
/// The two of a glass that grows.
pub(super) const GROWS: (f32, f32) = (0.8, 1.0 / 19.0);

/// How one change moves: its spring, and the moment it was told. Two things given the same one move as
/// one, also when they were already moving.
#[derive(Clone, Copy, Debug)]
pub struct Swing {
    damping: f32,
    period: f32,
    /// From when it moves: later than it was told, in one that [waits](Swing::after).
    now: Instant,
    wait: Duration,
}

impl Swing {
    pub(crate) fn new(damping: f32, period: f32) -> Self {
        crate::beat::stir();
        let (damping, period) = if crate::light() { (1.0, period * QUICKER) } else { (damping, period * PACE) };
        Swing { damping, period, now: Instant::now(), wait: Duration::ZERO }
    }

    /// As that spring says: its damping and its period (1/ω, in seconds).
    pub fn like((damping, period): (f32, f32)) -> Self {
        Swing::new(damping, period)
    }

    /// The very spring that moves something else already ([`Motion::feel`]), to go with it.
    pub(crate) fn with((damping, period): (f32, f32)) -> Self {
        Swing { damping, period, ..Swing::new(damping, period) }
    }

    /// The same, so many seconds later. For what is still when it is told.
    pub fn after(self, wait: f32) -> Self {
        let wait = Duration::from_secs_f32(wait);
        Swing { now: self.now + wait, wait, ..self }
    }

    pub(crate) fn between(was: Shape, to: Shape) -> Self {
        // Growing swings a little past its size; shrinking never does (a bounce on the way out
        // looks like a mistake); only moving is in between.
        let (damping, period) = match (to.w > was.w || to.h > was.h, to.w < was.w || to.h < was.h) {
            (true, _) => GROWS,
            (false, true) => (1.0, 1.0 / 24.0),
            (false, false) => (DAMPING, PERIOD),
        };
        Swing::new(damping, period)
    }

    /// As a glass that grows does, for what has to look as one: a little past its size, and back.
    pub fn grows() -> Self {
        Swing::new(GROWS.0, GROWS.1)
    }

    /// That slow, and never past its place: `period` is 1/ω in seconds, and it is there in some seven of them.
    pub fn slow(period: f32) -> Self {
        Swing::new(1.0, period)
    }

    /// Its damping and its period, for a spring with no model.
    pub(crate) fn feel(&self) -> (f32, f32) {
        (self.damping, self.period)
    }

    /// For what moves in a glass that stays as it is.
    pub fn alone() -> Self {
        Swing::new(DAMPING, PERIOD)
    }

    /// One that never goes past its place: there in some 180 ms.
    pub(super) fn still() -> Self {
        Swing::new(1.0, 1.0 / 32.0)
    }

    /// The compositor's spring that takes `motion` to `end` from where the model says it is, at the
    /// speed it has: a change of mind halfway turns around smoothly. `times` turns the model's numbers
    /// into the compositor's.
    pub(crate) fn spring(&self, comp: &Compositor, motion: &mut Motion, end: f32, times: f32) -> Result<CompositionAnimation> {
        let number = |v: f32| PropertyValue::CreateSingle(v * times)?.cast::<IReference<f32>>();
        let from = motion.go(self.now, end, self.damping, self.period);
        if crate::light() {
            // (From wherever it is, and over when it is said: a spring has the compositor draw for a good while after it is seen to stop.)
            let way = comp.CreateScalarKeyFrameAnimation()?;
            way.InsertKeyFrameWithEasingFunction(1.0, end * times, &soft(comp)?)?;
            way.SetDuration(TimeSpan { Duration: TURNS * 10_000 })?;
            if !self.wait.is_zero() {
                way.SetDelayTime((self.wait / 3).into())?;
            }
            return way.cast();
        }
        let spring = comp.CreateSpringScalarAnimation()?;
        spring.SetInitialValue(&number(from.from)?)?;
        spring.SetInitialVelocity(from.velocity * times)?;
        spring.SetFinalValue(&number(end)?)?;
        spring.SetDampingRatio(self.damping)?;
        spring.SetPeriod(TimeSpan { Duration: (self.period * 1e7) as i64 })?;
        if !self.wait.is_zero() {
            spring.SetDelayTime(self.wait.into())?;
        }
        spring.cast()
    }
}

/// The compositor's spring to `to` from there, or from wherever it is found, with that damping and that period in s. Moving
/// lightly, a way that ends when it is said.
pub(crate) fn sprung(comp: &Compositor, from: Option<f32>, to: f32, (damping, period): (f32, f32)) -> Result<CompositionAnimation> {
    if crate::light() {
        let way = comp.CreateScalarKeyFrameAnimation()?;
        if let Some(from) = from {
            way.InsertKeyFrame(0.0, from)?;
        }
        way.InsertKeyFrameWithEasingFunction(1.0, to, &soft(comp)?)?;
        way.SetDuration(TimeSpan { Duration: TURNS * 10_000 })?;
        return way.cast();
    }
    let number = |v: f32| PropertyValue::CreateSingle(v)?.cast::<IReference<f32>>();
    let spring = comp.CreateSpringScalarAnimation()?;
    if let Some(from) = from {
        spring.SetInitialValue(&number(from)?)?;
    }
    spring.SetFinalValue(&number(to)?)?;
    spring.SetDampingRatio(damping)?;
    spring.SetPeriod(TimeSpan { Duration: (period * 1e7).round() as i64 })?;
    spring.cast()
}

/// Fast at first, and slower as it gets there.
pub(super) fn soft(comp: &Compositor) -> Result<CubicBezierEasingFunction> {
    comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.1, Y: 0.9 }, Vector2 { X: 0.2, Y: 1.0 })
}

/// A colour goes to another, in a moment.
pub(crate) fn recolour(comp: &Compositor, what: &CompositionObject, to: Color) -> Result<()> {
    let change = comp.CreateColorKeyFrameAnimation()?;
    change.InsertKeyFrame(1.0, to)?;
    change.SetDuration(TimeSpan { Duration: 1_600_000 })?;
    what.StartAnimation(h!("Color"), &change)
}

/// A colour goes through those, each at its part of `ms` (0 to 1).
pub(crate) fn through(comp: &Compositor, what: &CompositionObject, tints: &[(f32, Color)], ms: i64) -> Result<()> {
    let change = comp.CreateColorKeyFrameAnimation()?;
    // (Left to itself it goes from white to a blue by way of purple.)
    change.SetInterpolationColorSpace(CompositionColorSpace::Rgb)?;
    tints.iter().try_for_each(|(at, tint)| change.InsertKeyFrame(*at, *tint))?;
    change.SetDuration(TimeSpan { Duration: ms * 10_000 })?;
    what.StartAnimation(h!("Color"), &change)
}

/// All that is in one goes to the other, in its order and over what is there.
pub(crate) fn move_all(from: &VisualCollection, to: &VisualCollection) -> Result<()> {
    let all: Vec<Visual> = from.into_iter().collect();
    all.iter().try_for_each(|visual| {
        from.Remove(visual)?;
        to.InsertAtTop(visual)
    })
}
