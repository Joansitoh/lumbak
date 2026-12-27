//! The waves of what is sounding: a row of thin bars that stretch from their middle. Nothing is painted
//! for them but one bar, once. How strong each is stands in one set of numbers for every row on every
//! monitor ([`Sound`]): the last few steps of the sound and a clock that runs by itself. The program
//! gives it new steps a few times a second, as plain numbers, and the compositor takes the bars from
//! one to the next at the display's rate.
//!
//! (Measured: an animation started for each new step costs more than twice what the numbers do. So
//! only the clock is one, started when the sound is.)
use crate::{Painter, Shape, Surface, fill};
use lumbak_core::waves::{BARS, Levels};
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};
use windows::Foundation::TimeSpan;
use windows::UI::Color;
use windows::UI::Composition::{CompositionColorBrush, CompositionPropertySet, CompositionStretch, Compositor, LinearEasingFunction, SpriteVisual};
use windows::core::{HSTRING, Interface, Result, h};
use windows_numerics::{Vector2, Vector3, Vector4};

/// The bars' strengths, four to a number of the compositor's.
const FOURS: [&str; BARS / 4] = ["a", "b", "c", "d"];
/// The steps the compositor knows of at a time: the bars go through them as the clock does.
const KNOTS: usize = 4;
/// The clock is started again before it gets here, in seconds: its numbers would grow coarse.
const LONG: f32 = 600.0;

/// How strong each bar is. One for the program.
pub struct Sound {
    comp: Compositor,
    props: CompositionPropertySet,
    /// From one step to the next at an even pace: the steps are close enough for the eye to round
    /// them, and an easing would stop at each.
    even: LinearEasingFunction,
    way: RefCell<Way>,
}

/// What the compositor was last given.
#[derive(Default)]
struct Way {
    /// When the clock was last started from zero, and whether it still runs.
    since: Option<Instant>,
    runs: bool,
    /// The steps, the clock's time at the first of them, and the seconds from each to the next.
    knots: [Levels; KNOTS],
    at: f32,
    each: f32,
}

impl Way {
    /// What the bars show when the clock says `now`.
    fn shown(&self, now: f32) -> Levels {
        let along = if self.each > 0.0 { ((now - self.at) / self.each).clamp(0.0, (KNOTS - 1) as f32) } else { 0.0 };
        let from = (along as usize).min(KNOTS - 2);
        let (a, b, part) = (&self.knots[from], &self.knots[from + 1], along - from as f32);
        std::array::from_fn(|bar| a[bar] + (b[bar] - a[bar]) * part)
    }
}

impl Sound {
    pub fn new(painter: &Painter) -> Result<Self> {
        let props = painter.comp.CreatePropertySet()?;
        for name in FOURS {
            for knot in 0..KNOTS {
                props.InsertVector4(&HSTRING::from(format!("{name}{knot}")), Vector4::default())?;
            }
        }
        // The clock, its time at the first step, and the steps a second.
        props.InsertScalar(h!("c"), 0.0)?;
        props.InsertScalar(h!("t"), 0.0)?;
        props.InsertScalar(h!("r"), 1.0)?;
        Ok(Sound { comp: painter.comp.clone(), props, even: painter.comp.CreateLinearEasingFunction()?, way: RefCell::default() })
    }

    /// Go through `steps`, `each` that long after the one before, from wherever the bars are now. They
    /// are a step behind: what comes next is already there when the bars get to it.
    pub fn play(&self, steps: &[Levels], each: Duration) -> Result<()> {
        if steps.is_empty() {
            return Ok(());
        }
        let (mut way, each) = (self.way.borrow_mut(), each.as_secs_f32());
        let mut now = way.since.map_or(0.0, |s| s.elapsed().as_secs_f32());
        if !way.runs || now > LONG - 60.0 {
            let from = way.shown(now);
            self.run(Some(0.0), LONG, LONG)?;
            *way = Way { since: Some(Instant::now()), runs: true, knots: [from; KNOTS], at: -each * (1 + steps.len()) as f32, each };
            now = 0.0;
        }
        for step in steps {
            way.knots.rotate_left(1);
            way.knots[KNOTS - 1] = *step;
            way.at += each;
        }
        // The steps come at about their pace, not at it: the clock is kept one step past the first, a
        // little at a time (nobody sees a ms), or at once when it is far off.
        let off = now - each - way.at;
        way.at += if off.abs() > 2.0 * each { off } else { off * 0.1 };
        self.tell(&way)
    }

    /// The bars lie down, softly, and stay so.
    pub fn rest(&self) -> Result<()> {
        const SOFTLY: f32 = 0.35;
        let mut way = self.way.borrow_mut();
        // (Never played: they are down.)
        let Some(since) = way.since else { return Ok(()) };
        let now = since.elapsed().as_secs_f32();
        let mut knots = [[0.0; BARS]; KNOTS];
        knots[0] = way.shown(now);
        *way = Way { since: Some(since), runs: false, knots, at: now, each: SOFTLY };
        // The clock goes on for as long as that takes, and stops: nothing is left running.
        self.run(None, now + SOFTLY + 0.1, SOFTLY + 0.1)?;
        self.tell(&way)
    }

    /// The clock goes (from `from`, or from where it is) to `to` in so many seconds.
    fn run(&self, from: Option<f32>, to: f32, seconds: f32) -> Result<()> {
        let clock = self.comp.CreateScalarKeyFrameAnimation()?;
        if let Some(from) = from {
            clock.InsertKeyFrame(0.0, from)?;
        }
        clock.InsertKeyFrameWithEasingFunction(1.0, to, &self.even)?;
        clock.SetDuration(TimeSpan { Duration: (seconds * 1e7) as i64 })?;
        self.props.StartAnimation(h!("c"), &clock)
    }

    fn tell(&self, way: &Way) -> Result<()> {
        for (four, name) in FOURS.into_iter().enumerate() {
            for (knot, levels) in way.knots.iter().enumerate() {
                let l = &levels[four * 4..];
                self.props.InsertVector4(&HSTRING::from(format!("{name}{knot}")), Vector4 { X: l[0], Y: l[1], Z: l[2], W: l[3] })?;
            }
        }
        self.props.InsertScalar(h!("t"), way.at)?;
        self.props.InsertScalar(h!("r"), 1.0 / way.each)
    }
}

/// A px of air around the dot: a bar's ends are soft because its picture's are, wherever between
/// two px they fall. Two px more in its middle, to stretch.
const AIR: f32 = 1.0;

/// One row of bars. Out of sight until it is told to [`fade`](Waves::fade) in.
pub struct Waves {
    row: SpriteVisual,
    size: (f32, f32),
    /// What every bar shows: a dot, whose middle stretches. It is only their form: the colour is poured through it.
    _dot: Surface,
    colour: CompositionColorBrush,
    tint: Cell<Color>,
}

impl Waves {
    /// Bars `thick` px wide with `gap` px between them, `high` px at their strongest and a dot at rest.
    /// Whole px, all three.
    pub fn new(painter: &Painter, sound: &Sound, thick: f32, gap: f32, high: f32, tint: Color) -> Result<Self> {
        Self::few(painter, sound, BARS, thick, gap, high, tint)
    }

    /// Only so many bars: as many of the bands, as far from each other, low notes still on the left.
    pub fn few(painter: &Painter, sound: &Sound, bars: usize, thick: f32, gap: f32, high: f32, tint: Color) -> Result<Self> {
        let comp = &painter.comp;
        // A dot in the middle of the row falls between two px if one is odd and the other even.
        let high = if (high - thick) % 2.0 == 0.0 { high } else { high + 1.0 };

        let dot = Surface::new(painter, (thick + 2.0 * AIR) as u32, (thick + 2.0 + 2.0 * AIR) as u32)?;
        dot.paint(|dc| fill(dc, Shape { x: AIR, y: AIR, w: thick, h: thick + 2.0, r: thick / 2.0 }, Color { A: 255, R: 255, G: 255, B: 255 }))?;
        let stretch = comp.CreateNineGridBrush()?;
        let cap = AIR + thick / 2.0;
        stretch.SetInsetsWithValues(0.0, cap, 0.0, cap)?;
        let source = comp.CreateSurfaceBrushWithSurface(&dot.surface)?;
        source.SetStretch(CompositionStretch::Fill)?;
        stretch.SetSource(&source)?;
        let (colour, poured) = (comp.CreateColorBrushWithColor(tint)?, comp.CreateMaskBrush()?);
        poured.SetMask(&stretch)?;
        poured.SetSource(&colour)?;

        let row = comp.CreateSpriteVisual()?;
        let size = ((thick + gap) * bars as f32 - gap, high);
        row.SetSize(Vector2 { X: size.0, Y: size.1 })?;
        row.SetOpacity(0.0)?;
        for bar in 0..bars.min(BARS) {
            let one = comp.CreateSpriteVisual()?;
            one.SetBrush(&poured)?;
            one.SetAnchorPoint(Vector2 { X: 0.0, Y: 0.5 })?;
            one.SetOffset(Vector3 { X: (thick + gap) * bar as f32 - AIR, Y: high / 2.0, Z: 0.0 })?;
            one.SetSize(Vector2 { X: thick + 2.0 * AIR, Y: thick + 2.0 * AIR })?;
            // Between which two steps the clock is, and how far: the first and the last stand for
            // all that is before and after.
            let band = (bar * BARS + BARS / 2) / bars;
            let step = |knot: usize| format!("s.{}{knot}.{}", FOURS[band / 4], ["X", "Y", "Z", "W"][band % 4]);
            let along = "((s.c - s.t) * s.r)";
            let level = format!(
                "({along} < 1 ? Lerp({}, {}, Clamp({along}, 0, 1)) : ({along} < 2 ? Lerp({}, {}, {along} - 1) : Lerp({}, {}, Clamp({along} - 2, 0, 1))))",
                step(0), step(1), step(1), step(2), step(2), step(3)
            );
            let e = comp.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("{} + {} * {level}", thick + 2.0 * AIR, high - thick)))?;
            e.SetReferenceParameter(h!("s"), &sound.props)?;
            one.StartAnimation(h!("Size.Y"), &e)?;
            row.Children()?.InsertAtTop(&one)?;
        }
        Ok(Waves { row, size, _dot: dot, colour, tint: Cell::new(tint) })
    }

    /// Go to another colour.
    pub fn tint(&self, to: Color) -> Result<()> {
        if self.tint.replace(to) == to { Ok(()) } else { crate::glass::recolour(&self.row.Compositor()?, &self.colour.cast()?, to) }
    }

    pub fn visual(&self) -> &SpriteVisual {
        &self.row
    }

    pub fn size(&self) -> (f32, f32) {
        self.size
    }

    /// Fade to `opacity` (0 to 1) in `ms`.
    pub fn fade(&self, opacity: f32, ms: u32) -> Result<()> {
        let fade = self.row.Compositor()?.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, opacity)?;
        fade.SetDuration(TimeSpan { Duration: ms as i64 * 10_000 })?;
        self.row.StartAnimation(h!("Opacity"), &fade)
    }
}

impl Drop for Waves {
    fn drop(&mut self) {
        if let Ok(p) = self.row.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.row));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Engine;
    use std::time::Instant;

    /// The strong bars are high and the others a dot, each of its band; and all of the last colour they were told.
    #[test]
    fn they_stretch_in_their_colour() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let sound = Sound::new(&painter)?;
        let few = Waves::few(&painter, &sound, 5, 4.0, 4.0, 24.0, Color { A: 255, R: 0, G: 0, B: 255 })?;
        few.fade(1.0, 1)?;
        few.tint(Color { A: 255, R: 255, G: 0, B: 0 })?;
        let low = std::array::from_fn(|band| if band < BARS / 2 { 1.0 } else { 0.0 });
        sound.play(&[low; KNOTS], Duration::from_millis(33))?;
        let seen = crate::shot::seen(few.visual(), 36, 24, 700)?;
        for bar in 0..5 {
            let (x, high) = (8 * bar + 2, bar < 2);
            let ([b, _, r, _], [_, _, top, _]) = (seen.at(x, 12), seen.at(x, 4));
            assert!(r > 200 && b < 40, "{bar}: {:?}", seen.at(x, 12));
            assert_eq!(top > 200, high, "{bar}");
            assert!(bar == 4 || seen.at(x + 4, 12)[2] < 40, "{bar}: there is a gap");
        }
        Ok(())
    }

    /// The compositor refuses a wrong expression, property or animation where it is given. Also what
    /// a second of waves takes on our side: `cargo test --release -p lumbak-compose waves -- --nocapture`.
    #[test]
    fn the_compositor_takes_it_all() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let sound = Sound::new(&painter)?;
        let blue = Color { A: 255, R: 122, G: 162, B: 247 };
        let rows = [(2.0, 20.0), (3.0, 25.0), (3.0, 30.0), (4.0, 40.0)].map(|(thick, high)| Waves::new(&painter, &sound, thick, thick, high, blue));
        for row in rows {
            let row = row?;
            assert_eq!((row.size().1 - row._dot.size().0 as f32) % 2.0, 0.0, "a bar at rest is in whole px");
            row.fade(1.0, 250)?;
            row.tint(Color { A: 255, R: 224, G: 100, B: 164 })?;
        }
        let few = Waves::few(&painter, &sound, 5, 2.0, 2.0, 12.0, blue)?;
        assert_eq!((few.size(), few.visual().Children()?.Count()?), ((18.0, 12.0), 5));
        sound.play(&[], Duration::from_millis(33))?;
        let start = Instant::now();
        for i in 0..150 {
            sound.play(&[[i as f32 / 150.0; BARS], [0.5; BARS]], Duration::from_millis(33))?;
        }
        println!("a second of waves told: {:?}", start.elapsed() / 10);
        sound.rest()
    }
}
