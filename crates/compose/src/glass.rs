//! A sheet of glass: what is behind it blurred, a tint, a rim of light, and (later) content.
//! Every part is tied by expressions to five numbers in one property set, so the parts cannot
//! drift apart while the shape changes: none of them has a size of its own.
pub mod behind;
pub mod bend;
pub mod cloth;
pub mod cloud;
pub mod coat;
pub mod ground;
pub mod halo;
pub mod lens;
pub mod lit;
pub mod plate;
pub mod stem;
pub mod tint;
pub mod under;
pub mod veil;
pub mod water;

use crate::cloth::Cloth;
use crate::coat::{Coat, Shade, Sheet, pour};
use crate::bend::{Bend, Of};
use crate::lens::{Lens, Pane, REACH};
use crate::{Engine, Painter, Screen, Slide, Swell, effect};
use lumbak_core::edge::Edge;
use lumbak_core::spring::Motion;
use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::Foundation::{IReference, PropertyValue, TimeSpan};
use windows::UI::Color;
use windows::UI::Composition::{CompositionAnimation, CompositionColorSpace, CompositionObject, CompositionPathGeometry, CompositionPropertySet, CompositionSpriteShape, Compositor, ContainerVisual, LayerVisual, CubicBezierEasingFunction, ShapeVisual, SpriteVisual, Visual, VisualCollection};
use windows::core::{HSTRING, Interface, Param, Result, h};
use windows_numerics::{Vector2, Vector3};

/// Where a glass is, in px of its screen's window, and how round its corners are.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Shape {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub r: f32,
}

impl Shape {
    pub(crate) fn numbers(&self) -> [(&'static str, f32); 5] {
        [("x", self.x), ("y", self.y), ("w", self.w), ("h", self.h), ("r", self.r)]
    }

    /// Whether that point is in it, its corners as if they were square.
    pub fn has(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// What a glass is made of.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Look {
    /// What is behind, blurred. The compositor does it alone.
    #[default]
    Glass,
    /// Thick and frosted: what is behind is blurred, and bent where the edge curves. The compositor's alone too (bend.rs).
    Liquid,
}

/// What the liquid look adds: the monitor's lens, the glass's own bend, with the shadow under it.
type Liquid = (Rc<Lens>, Rc<Bend>);

pub struct Glass {
    comp: Compositor,
    /// What it is dyed with, if it is one of our own.
    cloth: Option<Rc<Cloth>>,
    /// x, y, w, h, r: what the springs run on.
    props: CompositionPropertySet,
    body: ContainerVisual,
    /// The blur, and the tint over it.
    behind: SpriteVisual,
    colour: SpriteVisual,
    /// How blurred and how vivid what is behind is; none, and there is no blur.
    blur: Option<(f32, f32)>,
    /// What it slides in with its row, if it is in one. Its x (or its y) counts from there, and whoever asks or tells
    /// is answered in px of the screen.
    slide: OnceCell<Rc<Slide>>,
    /// While it fades at the edges of the screen: what holds all it has but the blur, masked.
    veil: RefCell<Option<LayerVisual>>,
    /// The shadow under one that has a coat.
    shade: Option<SpriteVisual>,
    /// Only in the liquid look.
    liquid: RefCell<Option<Liquid>>,
    /// The top part: content goes under it.
    rim: ShapeVisual,
    /// A model of each number's spring: the compositor answers a frame late, so a movement that
    /// is interrupted reads here where it is and how fast it goes.
    moves: RefCell<[Motion; 5]>,
    to: Cell<Shape>,
    swing: Cell<Swing>,
    /// It goes to its place and stops there, with no bounce.
    still: bool,
    /// Faded to nothing: on its way out, and the blur's until it is faded in again.
    out: Cell<bool>,
    /// Another shows what it is made of ([`Glass::lend`]).
    lent: Cell<bool>,
    /// It is no box but what several look as while they are one: the line around it, and where each is of two pills that run together
    /// (`crate::Water`). Said before its look.
    pub(crate) water: OnceCell<(Option<CompositionPropertySet>, CompositionPathGeometry)>,
    /// What it looks as, if it is [hooked](Glass::hook): the same numbers, of a box that goes on past the edge.
    hooked: OnceCell<CompositionPropertySet>,
    /// What it is made of is in here and not in its body, with its line, if things grow in it ([`Glass::swell`]); and how much longer that makes it, at each end.
    pane: OnceCell<(ContainerVisual, ShapeVisual, f32)>,
    /// The edge its [screen](Screen::edge) has it at: what it holds counts from its foot, or from its top in one that
    /// [hangs](Screen::hangs).
    pub edge: Edge,
    /// How high it was made (how wide, if its row stands): a pill's row, which stays at the top of one that hangs.
    pub(crate) row: f32,
    /// Its screen's.
    scale: f32,
}

/// How a glass is made, besides where it is: see [`Glass::new`], [`Glass::flat`], [`Glass::bare`] and [`Glass::coated`].
struct Make<'a> {
    /// Over what is behind; none, and there is no blur either: only a box that cuts what it holds.
    tint: Option<Color>,
    /// How much more vivid what is behind is (1: as it is).
    vivid: f32,
    rim: Option<Color>,
    still: bool,
    /// How blurred what is behind is, px at 100 % (0: seen as it is); what goes over the tint, its lines in place of the rim; and its shadow.
    blur: f32,
    coat: Option<&'static Coat>,
    shade: Option<&'a Shade>,
    /// What dyes that tint, whatever it is then.
    cloth: Option<&'a Rc<Cloth>>,
}

impl Make<'_> {
    const PLAIN: Self = Make { tint: None, vivid: 1.0, rim: None, still: true, blur: BLUR, coat: None, shade: None, cloth: None };

    /// Our own.
    fn cloud(tint: Color) -> Self {
        Make { tint: Some(tint), vivid: 1.5, rim: Some(Color { A: 46, R: 255, G: 255, B: 255 }), still: false, ..Make::PLAIN }
    }
}

/// How the springs feel: a little bounce, quick to arrive.
pub(crate) const DAMPING: f32 = 0.82;
/// 1/ω in seconds (see `lumbak_core::spring`), not the time of a swing.
pub(crate) const PERIOD: f32 = 0.045;
/// How much less a swing takes when things move lightly, and what a glass that changes there does ([`Glass::turn`]): the ms in which
/// it is there, how much of it is seen at once (a click is answered in the next frame), the px it comes from, and the ms in which it goes.
const QUICKER: f32 = 0.55;
/// How long everything takes of what its spring says: all of the program goes quicker or slower by this one number.
const PACE: f32 = 0.75;
const TURNS: i64 = 130;
const AT_ONCE: f32 = 0.35;
const FROM: f32 = 8.0;
const GOES: u32 = 80;
/// The two of a glass that grows.
const GROWS: (f32, f32) = (0.8, 1.0 / 19.0);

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
    fn still() -> Self {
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
fn soft(comp: &Compositor) -> Result<CubicBezierEasingFunction> {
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

/// The blur's standard deviation, px at 100 %.
const BLUR: f32 = 30.0;
/// That of one of many (`Glass::pane`).
const PANE: f32 = 10.0;
/// The longest a glass takes to go ([`Glass::sink`]), and a little more.
const GONE: Duration = Duration::from_millis(300);
/// How long one takes to be [pressed together](Glass::pack), ms; and its spring.
pub const PACKS: u32 = 230;
const PACK: f32 = 0.034;

impl Glass {
    /// One of our own: on `screen`, at `at`, with `tint` over what is behind, or what the dye there is makes of it
    /// ([`Painter::dye`]), which it follows by itself. (Never told another tint: its brush is that of all of them.)
    pub fn new(engine: &Engine, screen: &Screen, at: Shape, tint: Color) -> Result<Self> {
        Self::clouded(&engine.comp, Some(&engine.cloth), screen, at, tint)
    }

    /// One of those that is no bar's: on `on`, in a window of ours, and of no dye but the one `tint` may have.
    pub fn within(painter: &Painter, on: &SpriteVisual, scale: f32, at: Shape, tint: Color) -> Result<Self> {
        Self::made(&painter.comp, &on.cast()?, (scale, Edge::Bottom), at, Make::cloud(tint))
    }

    /// The same, one of several together, that `blurs` what is behind as little as `PANE`: what each reads around it for that costs far more than
    /// what is seen of it. (Or not at all: it is solid, or over a [`Cloud`](crate::Cloud).) It goes to its place and stops there.
    pub fn pane(painter: &Painter, on: &SpriteVisual, scale: f32, at: Shape, tint: Color, blurs: bool) -> Result<Self> {
        Ok(Self::made(&painter.comp, &on.cast()?, (scale, Edge::Bottom), at, Make { blur: if blurs { PANE } else { 0.0 }, ..Make::cloud(tint) })?.steady())
    }

    /// Another of those, on the same screen as this.
    pub fn another_new(&self, screen: &Screen, at: Shape, tint: Color) -> Result<Self> {
        Self::clouded(&self.comp, self.cloth.as_ref(), screen, at, tint)
    }

    fn clouded(comp: &Compositor, cloth: Option<&Rc<Cloth>>, screen: &Screen, at: Shape, tint: Color) -> Result<Self> {
        Self::made(comp, screen.root(), (screen.scale, screen.edge), at, Make { cloth, ..Make::cloud(tint) })
    }

    /// One that lets nothing through, of that colour: what floats on its own over the screen. Its shadow is there once it is
    /// [lifted](Glass::lift).
    pub fn solid(engine: &Engine, screen: &Screen, at: Shape, tint: Color, shade: &Shade) -> Result<Self> {
        let glass = Self::made(&engine.comp, screen.root(), (screen.scale, screen.edge), at, Make { shade: Some(shade), ..Make::cloud(tint) })?;
        glass.props.InsertScalar(h!("lift"), 0.0)?;
        Ok(glass)
    }

    /// The same, but it goes to its place and stops there, as [`Glass::flat`] does.
    pub fn steady(mut self) -> Self {
        self.still = true;
        self
    }

    /// With no line of light around it.
    pub fn unlined(self) -> Result<Self> {
        self.rim.Shapes()?.Clear()?;
        Ok(self)
    }

    /// It is all the screen: the blur reads nothing past its edges, for there is nothing there, and what is behind would show through at them.
    pub fn whole(self) -> Result<Self> {
        self.behind.SetSize(Vector2::default())?;
        self.behind.SetOffset(Vector3::default())?;
        Ok(self)
    }

    /// It is against its edge of the screen, hooked to it, from now on: flat there, with no line, and round on the other side. (What it looks as
    /// goes on past the edge by as much as its corners are round; what it holds goes by its own box, as ever. And it never goes past its place
    /// and back: something would show between it and the edge.) Said before its [`look`](Self::look).
    pub fn hook(&mut self) -> Result<()> {
        if self.hooked.get().is_some() {
            return Ok(());
        }
        self.still = true;
        let all = self.comp.CreatePropertySet()?;
        let [x, y, w, h] = match self.edge {
            Edge::Bottom => ["p.x", "p.y", "p.w", "p.h + p.r"],
            Edge::Top => ["p.x", "p.y - p.r", "p.w", "p.h + p.r"],
            Edge::Left => ["p.x - p.r", "p.y", "p.w + p.r", "p.h"],
            Edge::Right => ["p.x", "p.y", "p.w + p.r", "p.h"],
        };
        let tie = |what: &CompositionObject, property: &str, to: &str| -> Result<()> {
            let e = self.comp.CreateExpressionAnimationWithExpression(&HSTRING::from(to))?;
            e.SetReferenceParameter(h!("p"), &self.props)?;
            e.SetReferenceParameter(h!("a"), &all)?;
            what.StartAnimation(&HSTRING::from(property), &e)
        };
        for (name, to) in [("x", x), ("y", y), ("w", w), ("h", h), ("r", "p.r"), ("shade", "p.shade"), ("own", "p.own")] {
            all.InsertScalar(&HSTRING::from(name), 0.0)?;
            tie(&all.cast()?, name, to)?;
        }
        let box_of = |in_by: f32| -> Result<_> {
            let outline = self.comp.CreateRoundedRectangleGeometry()?;
            tie(&outline.cast()?, "Offset", &format!("Vector2(a.x - p.x + {in_by}, a.y - p.y + {in_by})"))?;
            tie(&outline.cast()?, "Size", &format!("Vector2(a.w - {0}, a.h - {0})", 2.0 * in_by))?;
            tie(&outline.cast()?, "CornerRadius", &format!("Vector2(Max(a.r - {in_by}, 0), Max(a.r - {in_by}, 0))"))?;
            Ok(outline)
        };
        self.body.SetClip(&self.comp.CreateGeometricClipWithGeometry(&box_of(0.0)?)?)?;
        let lines = self.rim.Shapes()?;
        if lines.Size()? > 0 {
            lines.GetAt(0)?.cast::<CompositionSpriteShape>()?.SetGeometry(&box_of(0.5)?)?;
        }
        self.colour.SetRelativeSizeAdjustment(Vector2::default())?;
        tie(&self.colour.cast()?, "Size", "Vector2(a.w, a.h)")?;
        tie(&self.colour.cast()?, "Offset", "Vector3(a.x - p.x, a.y - p.y, 0)")?;
        _ = self.hooked.set(all);
        Ok(())
    }

    /// What it holds grows under the pointer, from now on, and stands out of it: it is as long as that makes its row, and cuts nothing but itself.
    /// (What it holds still goes by its own box.) Said before its [`look`](Self::look).
    pub fn swell(&self, swell: &Swell) -> Result<()> {
        let (all, stands) = (self.comp.CreatePropertySet()?, self.edge.stands());
        let tie = |what: &CompositionObject, property: &str, to: &str| -> Result<()> {
            let e = self.comp.CreateExpressionAnimationWithExpression(&HSTRING::from(to))?;
            e.SetReferenceParameter(h!("p"), &self.props)?;
            e.SetReferenceParameter(h!("a"), &all)?;
            e.SetReferenceParameter(h!("g"), &swell.props)?;
            what.StartAnimation(&HSTRING::from(property), &e)
        };
        let (from, long) = if stands { ("y", "h") } else { ("x", "w") };
        let first = swell.growth.push_said("(-g.at)", "g.much");
        let last = swell.growth.push_said(&format!("(p.{long} - g.at)"), "g.much");
        for name in ["x", "y", "w", "h", "r", "shade", "own"] {
            all.InsertScalar(&HSTRING::from(name), 0.0)?;
            let more = if name == from { format!(" + {first}") } else if name == long { format!(" + {last} - {first}") } else { String::new() };
            tie(&all.cast()?, name, &format!("p.{name}{more}"))?;
        }
        let box_of = |in_by: f32| -> Result<_> {
            let outline = self.comp.CreateRoundedRectangleGeometry()?;
            outline.SetOffset(Vector2 { X: in_by, Y: in_by })?;
            tie(&outline.cast()?, "Size", &format!("Vector2(a.w - {0}, a.h - {0})", 2.0 * in_by))?;
            tie(&outline.cast()?, "CornerRadius", &format!("Vector2(Max(a.r - {in_by}, 0), Max(a.r - {in_by}, 0))"))?;
            Ok(outline)
        };
        let (pane, line) = (self.comp.CreateContainerVisual()?, self.comp.CreateShapeVisual()?);
        tie(&pane.cast()?, "Offset", "Vector3(a.x - p.x, a.y - p.y, 0)")?;
        tie(&pane.cast()?, "Size", "Vector2(a.w, a.h)")?;
        pane.SetClip(&self.comp.CreateGeometricClipWithGeometry(&box_of(0.0)?)?)?;
        let own = self.body.Children()?;
        for part in [&self.behind, &self.colour] {
            own.Remove(part)?;
            pane.Children()?.InsertAtTop(part)?;
        }
        let lines = self.rim.Shapes()?;
        if lines.Size()? > 0 {
            let stroke = lines.GetAt(0)?.cast::<CompositionSpriteShape>()?;
            lines.Clear()?;
            stroke.SetGeometry(&box_of(0.5)?)?;
            line.Shapes()?.Append(&stroke)?;
        }
        line.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
        pane.Children()?.InsertAtTop(&line)?;
        own.InsertAtBottom(&pane)?;
        self.body.SetClip(None)?;
        _ = self.hooked.set(all);
        _ = self.pane.set((pane, line, swell.growth.push(f32::MAX, crate::BIG - 1.0)));
        Ok(())
    }

    /// A plain sheet: what is behind blurred and no more vivid than it is, with `rim` as its line or none. It
    /// never goes past its place and back.
    pub fn flat(engine: &Engine, screen: &Screen, at: Shape, tint: Color, rim: Option<Color>) -> Result<Self> {
        Self::made(&engine.comp, screen.root(), (screen.scale, screen.edge), at, Make { tint: Some(tint), rim, ..Make::PLAIN })
    }

    /// One of Windows 7's: as [`Glass::flat`], with the finish of `sheet`.
    pub fn coated(engine: &Engine, screen: &Screen, at: Shape, sheet: Sheet) -> Result<Self> {
        Self::made(&engine.comp, screen.root(), (screen.scale, screen.edge), at, Make { tint: Some(sheet.tint), blur: sheet.blur, coat: Some(sheet.coat), shade: sheet.shade, ..Make::PLAIN })
    }

    /// Another of those, on the same screen as this.
    pub fn another_coated(&self, screen: &Screen, at: Shape, sheet: Sheet) -> Result<Self> {
        Self::made(&self.comp, screen.root(), (screen.scale, screen.edge), at, Make { tint: Some(sheet.tint), blur: sheet.blur, coat: Some(sheet.coat), shade: sheet.shade, ..Make::PLAIN })
    }

    /// A sheet of `tint` with what is behind as it is, not blurred. It moves as [`Glass::flat`] does.
    pub fn clear(engine: &Engine, screen: &Screen, at: Shape, tint: Color) -> Result<Self> {
        Self::made(&engine.comp, screen.root(), (screen.scale, screen.edge), at, Make { tint: Some(tint), blur: 0.0, ..Make::PLAIN })
    }

    /// Not a glass to be seen: only a box that moves as [`Glass::flat`] does and holds things, to go over one.
    pub fn bare(engine: &Engine, screen: &Screen, at: Shape) -> Result<Self> {
        Self::made(&engine.comp, screen.root(), (screen.scale, screen.edge), at, Make::PLAIN)
    }

    /// Another box of those, for what is on `on` and not on a screen: a picture that goes from big to small, say.
    pub fn slot(painter: &Painter, on: &SpriteVisual, at: Shape) -> Result<Self> {
        Self::made(&painter.comp, &on.cast()?, (1.0, Edge::Bottom), at, Make::PLAIN)
    }

    /// Another flat one, on the same screen as this.
    pub fn another(&self, screen: &Screen, at: Shape, tint: Color, rim: Option<Color>) -> Result<Self> {
        Self::made(&self.comp, screen.root(), (screen.scale, screen.edge), at, Make { tint: Some(tint), rim, ..Make::PLAIN })
    }

    /// One on no screen, for the tests that look at what the compositor makes of it.
    #[cfg(test)]
    pub(crate) fn on(comp: &Compositor, root: &ContainerVisual, at: Shape) -> Result<Self> {
        Self::made(comp, root, (0.1, Edge::Bottom), at, Make { tint: Some(Color { A: 128, R: 120, G: 120, B: 120 }), still: false, ..Make::PLAIN })
    }

    fn made(comp: &Compositor, root: &ContainerVisual, (scale, edge): (f32, Edge), at: Shape, make: Make) -> Result<Self> {
        let comp = comp.clone();
        let props = comp.CreatePropertySet()?;
        for (name, v) in at.numbers() {
            props.InsertScalar(&HSTRING::from(name), v)?;
        }
        // (How much there is of the liquid look's shadow; and how much is seen of all it is made of.)
        ["shade", "own"].iter().try_for_each(|name| props.InsertScalar(&HSTRING::from(*name), 1.0))?;
        let tie = |what: &CompositionObject, property: &HSTRING, to: &HSTRING| -> Result<()> {
            let e = comp.CreateExpressionAnimationWithExpression(to)?;
            e.SetReferenceParameter(h!("p"), &props)?;
            what.StartAnimation(property, &e)
        };
        let whole = Vector2 { X: 1.0, Y: 1.0 };

        // The body is the shape: everything in it is cut to its box and corners.
        let body = comp.CreateContainerVisual()?;
        tie(&body.cast()?, h!("Offset"), h!("Vector3(p.x, p.y, 0)"))?;
        tie(&body.cast()?, h!("Size"), h!("Vector2(p.w, p.h)"))?;
        let outline = comp.CreateRoundedRectangleGeometry()?;
        tie(&outline.cast()?, h!("Size"), h!("Vector2(p.w, p.h)"))?;
        tie(&outline.cast()?, h!("CornerRadius"), h!("Vector2(p.r, p.r)"))?;
        let clip = comp.CreateGeometricClipWithGeometry(&outline)?;
        body.SetClip(&clip)?;
        let parts = body.Children()?;

        // What is behind, past the body's edges for the blur to have something to read there.
        let pad = (3.0 * make.blur * scale).ceil();
        let behind = comp.CreateSpriteVisual()?;
        // (Under a tint that lets nothing through there is nothing to blur.)
        let blur = make.tint.is_some_and(|tint| tint.A < 255 && make.blur > 0.0).then_some((make.blur * scale, make.vivid));
        if let Some((blur, vivid)) = blur {
            let brush = effect::behind(&comp, blur, vivid)?;
            behind.SetBrush(&brush)?;
            make.cloth.map_or(Ok(()), |cloth| cloth.over(&behind.cast()?).and_then(|()| cloth.blurs(&brush.cast()?, blur)))?;
        }
        behind.SetRelativeSizeAdjustment(whole)?;
        behind.SetSize(Vector2 { X: 2.0 * pad, Y: 2.0 * pad })?;
        behind.SetOffset(Vector3 { X: -pad, Y: -pad, Z: 0.0 })?;
        parts.InsertAtTop(&behind)?;

        let colour = comp.CreateSpriteVisual()?;
        let tint = make.tint.unwrap_or_default();
        match make.cloth {
            Some(cloth) => colour.SetBrush(&cloth.brush(tint)?)?,
            None if tint.A > 0 => colour.SetBrush(&comp.CreateColorBrushWithColor(tint)?)?,
            None => {}
        }
        colour.SetRelativeSizeAdjustment(whole)?;
        parts.InsertAtTop(&colour)?;
        if let Some(coat) = make.coat {
            let sheen = comp.CreateSpriteVisual()?;
            sheen.SetBrush(&pour(&comp, coat.ramp, coat.to)?)?;
            sheen.SetRelativeSizeAdjustment(whole)?;
            parts.InsertAtTop(&sheen)?;
        }

        // The rim: a line of light, half a px in so that it is sharp.
        let line = comp.CreateRoundedRectangleGeometry()?;
        line.SetOffset(Vector2 { X: 0.5, Y: 0.5 })?;
        tie(&line.cast()?, h!("Size"), h!("Vector2(p.w - 1, p.h - 1)"))?;
        tie(&line.cast()?, h!("CornerRadius"), h!("Vector2(p.r - 0.5, p.r - 0.5)"))?;
        let stroke = comp.CreateSpriteShapeWithGeometry(&line)?;
        stroke.SetStrokeBrush(&comp.CreateColorBrushWithColor(make.rim.unwrap_or_default())?)?;
        stroke.SetStrokeThickness(1.0)?;
        let rim = comp.CreateShapeVisual()?;
        if make.rim.is_some() {
            rim.Shapes()?.Append(&stroke)?;
        }
        if let Some(coat) = make.coat {
            coat.lines(&comp, &props, &rim)?;
            if coat.page.is_some() {
                let sheet = comp.CreateShapeVisual()?;
                coat.sheet(&comp, &props, &sheet, scale)?;
                sheet.SetRelativeSizeAdjustment(whole)?;
                parts.InsertAtTop(&sheet)?;
            }
        }
        rim.SetRelativeSizeAdjustment(whole)?;
        parts.InsertAtTop(&rim)?;

        let shade = make.shade.map(|shade| shade.under(&comp, &props, &body)).transpose()?;
        if let Some(shade) = &shade {
            root.Children()?.InsertAtTop(shade)?;
        }
        root.Children()?.InsertAtTop(&body)?;
        let moves = RefCell::new(at.numbers().map(|(_, v)| Motion::rest(v)));
        Ok(Glass { comp, cloth: make.cloth.cloned(), props, body, behind, colour, blur, slide: OnceCell::new(), veil: RefCell::default(), shade, liquid: RefCell::default(), rim, moves, to: Cell::new(at), swing: Cell::new(Swing::between(at, at)), still: make.still, out: Cell::new(false), lent: Cell::new(false), water: OnceCell::new(), hooked: OnceCell::new(), pane: OnceCell::new(), edge, row: edge.pair((at.w, at.h)).1, scale })
    }

    /// Be one of a row that slides: from now on it moves with it, and is over what else is in it. Said before anything
    /// else is asked of it.
    pub fn ride(&self, slide: &Rc<Slide>) -> Result<()> {
        let at = self.to();
        if self.slide.set(slide.clone()).is_ok() {
            self.body.Parent()?.Children()?.Remove(&self.body)?;
            slide.holder().Children()?.InsertAtTop(&self.body)?;
            self.carry(if slide.stands() { at.y } else { at.x })?;
        }
        Ok(())
    }

    /// In the row `other` is in, right under it: said before anything else is asked of it.
    pub(crate) fn beneath(&self, other: &Glass) -> Result<()> {
        if let Some(slide) = other.slide.get() {
            self.ride(slide)?;
        }
        let all = other.body.Parent()?.Children()?;
        all.Remove(&self.body)?;
        all.InsertBelow(&self.body, &other.body)
    }

    /// Cut to `whole` from now on, with `line` as its line, and no longer to its box. Both count from its top left corner.
    pub(crate) fn outlined(&self, whole: &CompositionPathGeometry, line: &CompositionPathGeometry) -> Result<()> {
        self.body.SetClip(&self.comp.CreateGeometricClipWithGeometry(whole)?)?;
        let shapes = self.rim.Shapes()?;
        shapes.GetAt(0)?.cast::<CompositionSpriteShape>()?.SetGeometry(line)
    }

    /// Fade, or not, near the edges of the screen past which there is more of its row (slide.rs). Only while there is:
    /// it takes two more pictures of the glass at every frame that is drawn.
    pub fn veil(&self, on: bool) -> Result<()> {
        // (What things grow in would have to be cut for that.)
        let Some(slide) = self.slide.get().filter(|_| on != self.veil.borrow().is_some() && self.pane.get().is_none()) else { return Ok(()) };
        let all = self.body.Children()?;
        if !on {
            let Some(layer) = self.veil.take() else { return Ok(()) };
            all.Remove(&layer)?;
            move_all(&layer.Children()?, &all)?;
            if let Some((blur, vivid)) = self.blur {
                let brush = effect::behind(&self.comp, blur, vivid)?;
                self.cloth.as_ref().map_or(Ok(()), |cloth| cloth.blurs(&brush.cast()?, blur))?;
                self.behind.SetBrush(&brush)?;
            }
        } else {
            let (layer, masked) = (self.comp.CreateLayerVisual()?, effect::any_masked(&self.comp)?);
            layer.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
            slide.veil(&masked, &self.props, 0.0)?;
            layer.SetEffect(&masked)?;
            all.Remove(&self.behind)?;
            move_all(&all, &layer.Children()?)?;
            all.InsertAtTop(&self.behind)?;
            all.InsertAtTop(&layer)?;
            if let Some((blur, vivid)) = self.blur {
                let masked = effect::behind_masked(&self.comp, blur, vivid)?;
                self.cloth.as_ref().map_or(Ok(()), |cloth| cloth.blurs(&masked.cast()?, blur))?;
                slide.veil(&masked, &self.props, self.behind.Offset()?.X)?;
                self.behind.SetBrush(&masked)?;
            }
            self.veil.replace(Some(layer));
        }
        self.veil_shade()
    }

    /// The liquid look's shadow, which is outside of the glass, as the glass is.
    fn veil_shade(&self) -> Result<()> {
        let (liquid, Some(slide)) = (self.liquid.borrow(), self.slide.get()) else { return Ok(()) };
        let Some((_, bend)) = &*liquid else { return Ok(()) };
        let (ink, all) = (&bend.ink, bend.shade.Children()?);
        ink.Parent()?.Children()?.Remove(ink)?;
        all.RemoveAll()?;
        if self.veil.borrow().is_none() {
            return all.InsertAtTop(ink);
        }
        let (layer, masked) = (self.comp.CreateLayerVisual()?, effect::any_masked(&self.comp)?);
        layer.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
        slide.veil(&masked, &self.props, -(REACH * self.scale).round())?;
        layer.SetEffect(&masked)?;
        layer.Children()?.InsertAtTop(ink)?;
        all.InsertAtTop(&layer)
    }

    /// How far its row has gone, or is going: as x and y.
    pub(crate) fn along(&self) -> (f32, f32) {
        self.slide.get().map_or((0.0, 0.0), |s| s.way())
    }

    /// `at`, counted from the start of its row.
    fn in_row(&self, at: Shape) -> Shape {
        let (x, y) = self.along();
        Shape { x: at.x + x, y: at.y + y, ..at }
    }

    /// Go to `to` on springs. Windows moves it; nothing of ours runs meanwhile.
    pub fn go(&self, to: Shape) -> Result<()> {
        let swing = if self.still { Swing::still() } else { Swing::between(self.to.get(), self.in_row(to)) };
        self.go_as(to, swing)
    }

    /// The same, as `swing` says and not as a glass does by itself.
    pub fn go_as(&self, to: Shape, swing: Swing) -> Result<()> {
        self.go_each(to, [swing; 2])
    }

    /// The same, along the bar as the first of them and off it as the second.
    pub fn go_each(&self, to: Shape, [along, off]: [Swing; 2]) -> Result<()> {
        let to = self.in_row(to);
        let was = self.to.replace(to);
        self.swing.set(off);
        if crate::light() && !self.still && self.turns(was, to) {
            return self.turn(to);
        }
        for (i, ((name, end), (_, before))) in to.numbers().into_iter().zip(was.numbers()).enumerate() {
            if end == before {
                continue; // a spring to where it already goes makes the compositor draw for nothing
            }
            let swing = if i < 4 && (i % 2 == 1) == self.edge.stands() { along } else { off };
            let spring = swing.spring(&self.comp, &mut self.moves.borrow_mut()[i], end, 1.0)?;
            self.props.StartAnimation(&HSTRING::from(name), &spring)?;
        }
        self.tell_lens();
        Ok(())
    }

    /// From one to the other it is another thing: a pill that is a panel now, or the other way.
    fn turns(&self, was: Shape, to: Shape) -> bool {
        let off = |s: Shape| if self.edge.stands() { s.w } else { s.h };
        let (was, to) = (off(was), off(to));
        was > 0.0 && to > 0.0 && (to > 1.5 * was || was > 1.5 * to)
    }

    /// It is there whole as `to`, a little nearer its bar and on its way, and fades in: what is behind it is blurred in one size and
    /// not in one for each frame. The compositor does it all.
    fn turn(&self, to: Shape) -> Result<()> {
        let comes = TURNS * 10_000;
        let grows = self.moves.borrow()[if self.edge.stands() { 2 } else { 3 }].value(Instant::now()) < if self.edge.stands() { to.w } else { to.h };
        let by = if grows { FROM * self.scale } else { 0.0 };
        let from = match self.edge {
            Edge::Bottom => Shape { y: to.y + by, ..to },
            Edge::Top => Shape { y: to.y - by, ..to },
            Edge::Left => Shape { x: to.x - by, ..to },
            Edge::Right => Shape { x: to.x + by, ..to },
        };
        let ease = soft(&self.comp)?;
        for (i, ((name, end), (_, start))) in to.numbers().into_iter().zip(from.numbers()).enumerate() {
            let way = self.comp.CreateScalarKeyFrameAnimation()?;
            way.InsertKeyFrame(0.0, start)?;
            way.InsertKeyFrameWithEasingFunction(1.0, end, &ease)?;
            way.SetDuration(TimeSpan { Duration: if start == end { 10_000 } else { comes } })?;
            self.props.StartAnimation(&HSTRING::from(name), &way)?;
            self.moves.borrow_mut()[i] = Motion::rest(end);
        }
        if !self.out.get() {
            let seen = self.comp.CreateScalarKeyFrameAnimation()?;
            seen.InsertKeyFrame(0.0, AT_ONCE)?;
            seen.InsertKeyFrameWithEasingFunction(1.0, 1.0, &ease)?;
            seen.SetDuration(TimeSpan { Duration: comes })?;
            self.body.StartAnimation(h!("Opacity"), &seen)?;
        }
        self.tell_lens();
        Ok(())
    }

    /// Be at `to` now, with no spring: for what follows the pointer.
    pub fn put(&self, to: Shape) -> Result<()> {
        let to = self.in_row(to);
        self.to.replace(to);
        for (i, (name, v)) in to.numbers().into_iter().enumerate() {
            let name = HSTRING::from(name);
            self.props.StopAnimation(&name)?;
            self.props.InsertScalar(&name, v)?;
            self.moves.borrow_mut()[i] = Motion::rest(v);
        }
        self.tell_lens();
        Ok(())
    }

    /// The same, whatever it was told in this same frame (`crate::rest`).
    pub fn be(&self, to: Shape) -> Result<()> {
        self.put(to)?;
        self.in_row(to).numbers().into_iter().try_for_each(|(name, v)| crate::rest(&self.comp, &self.props, &HSTRING::from(name), v))
    }

    /// Go to `to`, but be as wide as that, and there across, at once: a side of it is in the hand.
    pub fn follow(&self, to: Shape) -> Result<()> {
        self.go(to)?;
        for (i, (name, v)) in self.in_row(to).numbers().into_iter().enumerate().filter(|(_, (name, _))| matches!(*name, "x" | "w")) {
            self.moves.borrow_mut()[i] = Motion::rest(v);
            crate::rest(&self.comp, &self.props, &HSTRING::from(name), v)?;
        }
        self.tell_lens();
        Ok(())
    }

    /// Have its left at `at` now (its top, in a row that stands), for one that follows the pointer along its row. The
    /// rest of it goes on as told.
    pub fn carry(&self, at: f32) -> Result<()> {
        let stands = self.slide.get().is_some_and(|s| s.stands());
        let (x, y) = self.along();
        let (name, at) = if stands { (h!("y"), at + y) } else { (h!("x"), at + x) };
        let to = self.to.get();
        self.to.set(if stands { Shape { y: at, ..to } } else { Shape { x: at, ..to } });
        self.moves.borrow_mut()[stands as usize] = Motion::rest(at);
        self.props.StopAnimation(name)?;
        self.props.InsertScalar(name, at)?;
        self.tell_lens();
        Ok(())
    }

    /// Have its corner there now, for one that is in the hand; as big as that it gets on springs.
    pub fn hold_at(&self, to: Shape) -> Result<()> {
        let ends = self.in_row(to);
        self.to.set(Shape { x: ends.x, y: ends.y, ..self.to.get() });
        // (Rested, not put: it may have been on its way in this same frame.)
        for (i, (name, v)) in [(h!("x"), ends.x), (h!("y"), ends.y)].into_iter().enumerate() {
            self.moves.borrow_mut()[i] = Motion::rest(v);
            crate::rest(&self.comp, &self.props, name, v)?;
        }
        if self.to.get() != ends { self.go(to) } else { self.tell_lens(); Ok(()) }
    }

    /// Go from one of those shapes to the next, each at its part of `lasts` (0 to 1); `most` is all that any of them takes.
    pub(crate) fn goes(&self, frames: &[(f32, Shape)], lasts: Duration, most: Shape) -> Result<()> {
        self.be(most)?;
        let even = self.comp.CreateLinearEasingFunction()?;
        for (i, name) in ["x", "y", "w", "h", "r"].into_iter().enumerate() {
            let goes = self.comp.CreateScalarKeyFrameAnimation()?;
            frames.iter().try_for_each(|(part, at)| goes.InsertKeyFrameWithEasingFunction(*part, at.numbers()[i].1, &even))?;
            goes.SetDuration(lasts.into())?;
            self.props.StartAnimation(&HSTRING::from(name), &goes)?;
        }
        Ok(())
    }

    /// Right under `other`, or under the row that slides with that one in it, which this one stays out of.
    pub fn under(&self, other: &Glass) -> Result<()> {
        let (all, over) = (self.body.Parent()?.Children()?, other.slide.get().map_or(&other.body, |slide| slide.holder()));
        all.Remove(&self.body)?;
        all.InsertBelow(&self.body, over)
    }

    /// Under all there is on its screen.
    pub fn to_bottom(&self) -> Result<()> {
        let all = self.body.Parent()?.Children()?;
        all.Remove(&self.body)?;
        all.InsertAtBottom(&self.body)
    }

    /// All of it, as what it is in has it.
    pub(crate) fn top(&self) -> &ContainerVisual {
        &self.body
    }

    /// Over all there is on its screen, with the row it slides in if it is in one.
    pub fn raise(&self) -> Result<()> {
        for one in [Some(&self.body), self.slide.get().map(|s| s.holder())].into_iter().flatten() {
            let all = one.Parent()?.Children()?;
            all.Remove(one)?;
            all.InsertAtTop(one)?;
        }
        if let Some(shade) = &self.shade {
            let all = self.body.Parent()?.Children()?;
            all.Remove(shade)?;
            all.InsertBelow(shade, &self.body)?;
        }
        Ok(())
    }

    /// Fade all of it to `opacity` (0 to 1), a short one: before it is dropped, so that it doesn't
    /// just go.
    pub fn fade(&self, opacity: f32) -> Result<()> {
        self.out.set(opacity == 0.0);
        let fade = self.comp.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, opacity)?;
        fade.SetDuration(TimeSpan { Duration: if crate::light() { 800_000 } else { 1_100_000 } })?;
        self.body.StartAnimation(h!("Opacity"), &fade)?;
        self.tell_lens();
        Ok(())
    }

    /// Go back into `to`, seen all the way, and fade as it gets there: for a big one, that in the time of a small one would
    /// be gone in a cut. Keep it half a second.
    pub fn sink(&self, to: Shape) -> Result<()> {
        self.out.set(true);
        if crate::light() {
            return self.goes_after(0.0, GOES);
        }
        self.go(to)?;
        self.goes_after(0.35, 240)
    }

    /// Be pressed together into `to`: seen all the way, and gone only once it is small, [`PACKS`] from now. One that is out of sight, or on its way
    /// there, stays so.
    pub fn pack(&self, to: Shape) -> Result<()> {
        if self.out.replace(true) {
            return Ok(());
        }
        if crate::light() {
            return self.goes_after(0.0, GOES);
        }
        self.go_as(to, Swing::slow(PACK))?;
        self.goes_after(0.7, PACKS)
    }

    /// All there for that part of `ms`, and nothing of it at the end.
    fn goes_after(&self, part: f32, ms: u32) -> Result<()> {
        let fade = self.comp.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(part, 1.0)?;
        fade.InsertKeyFrame(1.0, 0.0)?;
        fade.SetDuration(TimeSpan { Duration: i64::from(ms) * 10_000 })?;
        self.body.StartAnimation(h!("Opacity"), &fade)
    }

    /// Come in: all of it fades in from nothing, for one just made where nothing hides its start, or one that was [hidden](Glass::hide).
    pub fn appear(&self) -> Result<()> {
        self.body.SetIsVisible(true)?;
        self.body.SetOpacity(0.0)?;
        self.fade(1.0)
    }

    /// Only what it holds is seen of it, over another glass that has come under it; or all of it again (say its [`look`](Self::look) after).
    /// In a moment, or, `at_once`, where nobody would see it change.
    pub fn shed(&self, on: bool, at_once: bool) -> Result<()> {
        self.out.set(on);
        self.shown()?;
        let fade = self.comp.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, if on { 0.0 } else { 1.0 })?;
        fade.SetDuration(TimeSpan { Duration: if at_once { 10_000 } else { 2_200_000 } })?;
        if at_once {
            fade.InsertKeyFrame(0.0, if on { 0.0 } else { 1.0 })?;
        }
        self.props.StartAnimation(h!("own"), &fade)?;
        self.tell_lens();
        Ok(())
    }

    /// What it is made of is another's to show for now, or its own again, with nothing to be seen of the change: it goes on
    /// holding what it holds, and with its shadow.
    pub(crate) fn lend(&self, on: bool) -> Result<()> {
        self.lent.set(on);
        if let Some((lens, bend)) = &*self.liquid.borrow() {
            bend.show(!on)?;
            if on {
                lens.forget(bend);
            }
        }
        self.shown()?;
        self.tell_lens();
        Ok(())
    }

    /// The shadow of the liquid look comes, or goes, in `ms`.
    pub fn shadow(&self, on: bool, ms: u32) -> Result<()> {
        let goes = self.comp.CreateScalarKeyFrameAnimation()?;
        goes.InsertKeyFrame(1.0, if on { 1.0 } else { 0.0 })?;
        goes.SetDuration(TimeSpan { Duration: i64::from(ms.max(1)) * 10_000 })?;
        self.props.StartAnimation(h!("shade"), &goes)
    }

    /// Not seen from the next frame on, nor its shadow.
    pub fn hide(&self) -> Result<()> {
        self.body.SetIsVisible(false)?;
        self.liquid.borrow().as_ref().map_or(Ok(()), |(_, bend)| bend.shade.SetIsVisible(false))?;
        self.shade.as_ref().map_or(Ok(()), |shade| shade.SetIsVisible(false))
    }

    /// Away from what is under it, or back on it: its shadow comes, or goes, in `ms`.
    pub fn lift(&self, on: bool, ms: u32) -> Result<()> {
        let lift = self.comp.CreateScalarKeyFrameAnimation()?;
        lift.InsertKeyFrame(1.0, if on { 1.0 } else { 0.0 })?;
        lift.SetDuration(TimeSpan { Duration: i64::from(ms) * 10_000 })?;
        self.props.StartAnimation(h!("lift"), &lift)
    }

    /// Here it is: it swells a little and goes back, or, `still`, only dims and is back.
    pub fn nudge(&self, still: bool) -> Result<()> {
        let time = TimeSpan { Duration: 4_200_000 };
        if still {
            let dims = self.comp.CreateScalarKeyFrameAnimation()?;
            dims.InsertKeyFrame(0.4, 0.55)?;
            dims.InsertKeyFrame(1.0, 1.0)?;
            dims.SetDuration(time)?;
            return self.body.StartAnimation(h!("Opacity"), &dims);
        }
        let to = self.to.get();
        self.body.SetCenterPoint(Vector3 { X: to.w / 2.0, Y: to.h / 2.0, Z: 0.0 })?;
        let swells = self.comp.CreateVector3KeyFrameAnimation()?;
        swells.InsertKeyFrame(0.35, Vector3 { X: 1.03, Y: 1.03, Z: 1.0 })?;
        swells.InsertKeyFrame(1.0, Vector3 { X: 1.0, Y: 1.0, Z: 1.0 })?;
        swells.SetDuration(time)?;
        self.body.StartAnimation(h!("Scale"), &swells)
    }

    /// Take another tint, not in a cut.
    pub fn tint(&self, to: Color) -> Result<()> {
        // (One that was made with none has nothing to colour yet.)
        if self.colour.Brush().is_err() {
            self.colour.SetBrush(&self.comp.CreateColorBrushWithColor(Color { A: 0, ..to })?)?;
        }
        recolour(&self.comp, &self.colour.Brush()?.cast()?, to)
    }

    /// Go through those tints, each at its part of `ms` (0 to 1).
    pub fn cool(&self, tints: &[(f32, Color)], ms: u32) -> Result<()> {
        through(&self.comp, &self.colour.Brush()?.cast()?, tints, ms.into())
    }

    pub(crate) fn tell_lens(&self) {
        if self.lent.get() {
            return;
        }
        if let Some((lens, bend)) = &*self.liquid.borrow() {
            let gone = self.out.get().then(|| Instant::now() + GONE);
            lens.lay(Pane { bend: bend.clone(), moves: *self.moves.borrow(), to: self.to.get(), slid: self.slide.get().map(|s| s.moving()), gone, hooked: self.hooked.get().filter(|_| self.pane.get().is_none()).map(|_| self.edge), more: self.pane.get().map_or(0.0, |pane| pane.2) });
        }
    }

    /// Change what it is made of, at any time. `screen` is the one it was made on. It answers at once;
    /// the liquid look comes once there are pictures of what is behind (the blur until then, and for good
    /// where they can't be had).
    pub fn look(&self, screen: &Screen, look: Look) -> Result<()> {
        if (look == Look::Liquid) == self.liquid.borrow().is_some() {
            return Ok(());
        }
        if look == Look::Glass || self.out.get() {
            self.unlens()?;
            return self.still_lent();
        }
        let Some(cloth) = &self.cloth else { return Ok(()) };
        let bent = screen.lens(cloth).and_then(|lens| {
            let of = Of { p: self.hooked.get().unwrap_or(&self.props), slide: self.slide.get().map(|s| s.props()), water: self.water.get(), state: &lens.state, stands: self.edge.stands(), scale: screen.scale };
            Ok((Bend::new(&self.comp, &lens.tools, &lens.source.cast()?, &of)?, lens))
        });
        let Ok((bend, lens)) = bent else { return Ok(()) }; // (Windows won't: it is the blur)
        if let Some(all) = self.hooked.get().filter(|_| self.pane.get().is_none()) {
            for part in [&bend.glass, &bend.light] {
                let e = self.comp.CreateExpressionAnimationWithExpression(h!("Vector3(a.x - p.x, a.y - p.y, 0)"))?;
                e.SetReferenceParameter(h!("p"), &self.props)?;
                e.SetReferenceParameter(h!("a"), all)?;
                part.StartAnimation(h!("Offset"), &e)?;
            }
        }
        cloth.over(&bend.glass.cast()?)?;
        let parts = self.colour.Parent()?.Children()?;
        parts.InsertBelow(&bend.glass, &self.colour)?;
        parts.InsertAbove(&bend.light, &self.colour)?;
        // (The shadow is under all of them.)
        self.body.Parent()?.Children()?.InsertAtBottom(&bend.shade)?;
        self.liquid.replace(Some((lens, bend.into())));
        self.shown()?;
        self.veil_shade()?;
        self.tell_lens();
        self.still_lent()
    }

    /// Of another look now, it goes on showing nothing of it if it is [lent](Glass::lend).
    fn still_lent(&self) -> Result<()> {
        if self.lent.get() { self.lend(true) } else { Ok(()) }
    }

    /// How much is seen of what it is made of: what there is of it ("own"), or nothing while it is [lent](Glass::lend). In the liquid look the line of the
    /// blur goes as the bend comes, and the blur itself once that has come: under what is half there. And its shadow, which is
    /// out of its body, fades as that does, and is as little as the glass: a panel that comes out of its pill begins as nothing.
    fn shown(&self) -> Result<()> {
        let (liquid, own) = (self.liquid.borrow(), if self.lent.get() { "0" } else { "p.own" });
        let [blur, line] = if liquid.is_some() { ["l.on < 1 ? 1 : 0", "1 - l.on"] } else { ["1"; 2] };
        let tie = |what: &Visual, seen: &str| -> Result<()> {
            let e = self.comp.CreateExpressionAnimationWithExpression(&HSTRING::from(seen))?;
            e.SetReferenceParameter(h!("p"), &self.props)?;
            e.SetReferenceParameter(h!("b"), &self.body)?;
            liquid.as_ref().map_or(Ok(()), |(lens, _)| e.SetReferenceParameter(h!("l"), &lens.state))?;
            what.StartAnimation(h!("Opacity"), &e)
        };
        tie(&self.behind.cast()?, &format!("{own} * ({blur})"))?;
        for rim in [Some(&self.rim), self.pane.get().map(|pane| &pane.1)].into_iter().flatten() {
            tie(&rim.cast()?, &format!("{own} * ({line})"))?;
        }
        tie(&self.colour.cast()?, own)?;
        liquid.as_ref().map_or(Ok(()), |(_, bend)| tie(&bend.shade.cast()?, &format!("p.own * p.shade * l.on * b.Opacity * Min(Min(p.w, p.h) / {}, 1)", REACH * self.scale)))
    }

    /// Out of the liquid look, if it is in it: the lens forgets it, and its own parts show again.
    fn unlens(&self) -> Result<()> {
        if self.liquid.borrow().is_none() {
            return Ok(());
        }
        self.leave_lens();
        self.shown()
    }

    fn leave_lens(&self) {
        if let Some((lens, bend)) = self.liquid.take() {
            lens.forget(&bend);
            for part in [&bend.glass, &bend.light, &bend.shade].map(|part| part.cast::<Visual>()).into_iter().flatten() {
                _ = part.Parent().and_then(|p| p.Children()).and_then(|c| c.Remove(&part));
            }
        }
    }

    /// Where it is going.
    pub fn to(&self) -> Shape {
        let (to, (x, y)) = (self.to.get(), self.along());
        Shape { x: to.x - x, y: to.y - y, ..to }
    }

    /// Where it is now, on its way.
    pub fn now(&self) -> Shape {
        self.at(Instant::now())
    }

    /// Where it will be then, if it is told nothing else.
    pub(crate) fn at(&self, now: Instant) -> Shape {
        let ([x, y, w, h, r], (along, down)) = (self.moves.borrow().map(|motion| motion.value(now)), self.along());
        Shape { x: x - along, y: y - down, w, h, r }
    }

    /// How it was last told to go: for what has to move as one with it.
    pub fn swing(&self) -> Swing {
        self.swing.get()
    }

    pub(crate) fn compositor(&self) -> &Compositor {
        &self.comp
    }

    pub(crate) fn props(&self) -> &CompositionPropertySet {
        &self.props
    }
}

impl Glass {
    /// Puts `content` inside: over the tint and what it already holds, under the rim. It moves with
    /// the glass and is cut to its shape; its offset counts from the glass's top left corner.
    pub fn hold(&self, content: impl Param<Visual>) -> Result<()> {
        self.rim.Parent()?.Children()?.InsertBelow(content, &self.rim)
    }

    /// Whether `content` is in it by itself, not in something it holds.
    pub fn holds(&self, content: &SpriteVisual) -> bool {
        content.Parent().is_ok_and(|it| self.rim.Parent().is_ok_and(|own| it == own))
    }

    /// Puts `ground` over its tint and under all it holds, as big as it is at each moment.
    pub fn floor(&self, ground: &SpriteVisual) -> Result<()> {
        if let Ok(last) = ground.Parent().and_then(|p| p.Children()) {
            _ = last.Remove(ground);
        }
        ground.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
        self.colour.Parent()?.Children()?.InsertAbove(ground, &self.colour)
    }

    /// Keeps `content` (already held) standing on the glass's foot, in the middle. While the glass
    /// grows or shrinks around it, it stays where it is on the screen: uncovered, never moved. (In one that
    /// hangs, at its top; in a pill of a row that stands, at its left, in the middle of its height.)
    pub fn rest(&self, content: &SpriteVisual) -> Result<()> {
        let e = self.comp.CreateExpressionAnimationWithExpression(match self.edge {
            Edge::Bottom => h!("Vector3(Floor((p.w - this.Target.Size.X) / 2), Floor(p.h - this.Target.Size.Y), 0)"),
            Edge::Top => h!("Vector3(Floor((p.w - this.Target.Size.X) / 2), 0, 0)"),
            Edge::Left | Edge::Right => h!("Vector3(0, Floor((p.h - this.Target.Size.Y) / 2), 0)"),
        })?;
        e.SetReferenceParameter(h!("p"), &self.props)?;
        content.StartAnimation(h!("Offset"), &e)
    }
}

impl Drop for Glass {
    fn drop(&mut self) {
        self.leave_lens();
        if let Ok(all) = self.body.Parent().and_then(|p| p.Children()) {
            _ = all.Remove(&self.body);
            if let Some(shade) = &self.shade {
                _ = all.Remove(shade);
            }
        }
        if let Ok(all) = self.rim.Parent() {
            crate::empty(&all); // (what it held may be somebody's still)
        }
    }
}
