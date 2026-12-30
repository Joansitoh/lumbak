//! A row whose things grow under the pointer and push the others aside, as a Dock's do. Everything goes by three numbers in one property set
//! and by where each thing is at rest: where the pointer is along the row, how much there is of it, and the curve (`lumbak_core::mac::Growth`).
//! The compositor does the rest: nothing is told anything as the pointer goes along but where that is.
use crate::glass::sprung;
use crate::{Painter, Surface};
use lumbak_core::edge::Edge;
use lumbak_core::mac::Growth;
use std::cell::Cell;
use windows::UI::Composition::{CompositionObject, CompositionPropertySet, Compositor, Visual};
use windows::core::{HSTRING, Interface, Result, h};
use windows_numerics::{Vector2, Vector3};

/// How it comes and goes: with no bounce, or the row would shake as the pointer enters.
const FEEL: (f32, f32) = (1.0, 0.032);
/// How big the big picture of each thing is, times what it is at rest: the most one can grow.
pub const BIG: f32 = 2.0;
/// How long a hop is, ms.
pub const HOP: u32 = 560;

pub struct Swell {
    comp: Compositor,
    /// "at": the pointer along the row, px from its start. "much": how much what is under it grows, in parts of its size.
    pub(crate) props: CompositionPropertySet,
    pub(crate) growth: Growth,
    edge: Edge,
    much: Cell<f32>,
}

impl Swell {
    pub fn new(painter: &Painter, edge: Edge, growth: Growth) -> Result<Swell> {
        let props = painter.comp.CreatePropertySet()?;
        [h!("at"), h!("much")].into_iter().try_for_each(|name| props.InsertScalar(name, 0.0))?;
        Ok(Swell { comp: painter.comp.clone(), props, growth, edge, much: Cell::new(0.0) })
    }

    /// The pointer is there along the row, and what is under it grows by that part of its size. None: all is as it was.
    pub fn point(&self, at: Option<f32>, much: f32) -> Result<()> {
        if let Some(at) = at {
            self.props.InsertScalar(h!("at"), at)?;
        }
        let much = if at.is_some() { much } else { 0.0 };
        if self.much.replace(much) != much {
            self.props.StartAnimation(h!("much"), &sprung(&self.comp, None, much, FEEL)?)?;
        }
        Ok(())
    }

    /// How much what is under the pointer grows now, or is going to.
    pub fn much(&self) -> f32 {
        self.much.get()
    }

    fn tie(&self, what: &CompositionObject, property: &str, own: Option<&Visual>, to: &str) -> Result<()> {
        let e = self.comp.CreateExpressionAnimationWithExpression(&HSTRING::from(to))?;
        e.SetReferenceParameter(h!("g"), &self.props)?;
        if let Some(own) = own {
            e.SetReferenceParameter(h!("v"), own)?;
            e.SetReferenceParameter(h!("o"), &own.Properties()?)?;
        }
        what.StartAnimation(&HSTRING::from(property), &e)
    }

    /// What `d` is called in the expressions, for what has its middle `half` px after its start, wherever that is.
    fn far(&self, half: f32) -> String {
        format!("(v.Offset.{} + {half} - g.at)", if self.edge.stands() { "Y" } else { "X" })
    }

    /// `tile`, which takes `long` px of the row, grows with it from now on. It stands on `foot`: so far from its top (its left, in a row that
    /// stands) is what stays where it is.
    pub fn grow(&self, tile: &Surface, long: f32, foot: f32) -> Result<()> {
        let (visual, half) = (tile.visual().cast::<Visual>()?, long / 2.0);
        let (own, d) = (visual.Properties()?, self.far(half));
        own.InsertScalar(h!("size"), 1.0)?;
        own.InsertScalar(h!("hop"), 0.0)?;
        self.tie(&own.cast()?, "size", Some(&visual), &self.growth.size_said(&d, half, "g.much"))?;
        let along = format!("{half} * (1 - o.size) + {}", self.growth.push_said(&d, "g.much"));
        let off = format!("{foot} * (1 - o.size) {} o.hop", if matches!(self.edge, Edge::Bottom | Edge::Right) { "-" } else { "+" });
        let (x, y) = if self.edge.stands() { (off, along) } else { (along, off) };
        for (cell, to) in [("_11", "o.size"), ("_22", "o.size"), ("_41", &x), ("_42", &y)] {
            self.tie(&visual.cast()?, &format!("TransformMatrix.{cell}"), Some(&visual), to)?;
        }
        Ok(())
    }

    /// `picture` is what `tile` shows, [`BIG`] times as big: it is seen in its place as that grows, so that it is as sharp. (Nobody has to
    /// keep it, but who is to paint it again.) `alone`: `tile` has none of its own, and it is seen always; what can be seen through is not to be
    /// over itself.
    pub fn sharpen(&self, tile: &Surface, picture: &Surface, alone: bool) -> Result<()> {
        let (visual, (w, h)) = (self.comp.CreateSpriteVisual()?, picture.size());
        visual.SetBrush(&self.comp.CreateSurfaceBrushWithSurface(&picture.surface)?)?;
        visual.SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
        visual.SetScale(Vector3 { X: 1.0 / BIG, Y: 1.0 / BIG, Z: 1.0 })?;
        tile.visual().Children()?.InsertAtBottom(&visual)?;
        if alone {
            return Ok(());
        }
        self.tie(&visual.cast()?, "Opacity", Some(&tile.visual().cast()?), "Clamp((o.size - 1) * 12, 0, 1)")
    }

    /// `what`, with its middle `half` px after its start, goes with what is over it and stays as big as it is.
    pub fn carry(&self, what: &impl Interface, half: f32) -> Result<()> {
        let what: Visual = what.cast()?;
        let to = self.growth.push_said(&self.far(half), "g.much");
        self.tie(&what.cast()?, if self.edge.stands() { "TransformMatrix._42" } else { "TransformMatrix._41" }, Some(&what), &to)
    }

    /// `tile` ([grown](Self::grow)) hops from its place so many times, `high` px each; with none, it falls to it from wherever it is.
    pub fn hop(&self, tile: &Surface, high: f32, times: u32) -> Result<()> {
        let own = tile.visual().Properties()?;
        if times == 0 {
            return own.StartAnimation(h!("hop"), &sprung(&self.comp, None, 0.0, FEEL)?);
        }
        let way = self.comp.CreateScalarKeyFrameAnimation()?;
        // (Up as a thing that is thrown, and down as one that falls.)
        let up = self.comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.2, Y: 0.6 }, Vector2 { X: 0.4, Y: 1.0 })?;
        let down = self.comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.6, Y: 0.0 }, Vector2 { X: 0.8, Y: 0.4 })?;
        way.InsertKeyFrame(0.0, 0.0)?;
        way.InsertKeyFrameWithEasingFunction(0.5, high, &up)?;
        way.InsertKeyFrameWithEasingFunction(1.0, 0.0, &down)?;
        way.SetDuration(windows::Foundation::TimeSpan { Duration: i64::from(HOP) * 10_000 })?;
        way.SetIterationCount(times as i32)?;
        own.StartAnimation(h!("hop"), &way)
    }
}
