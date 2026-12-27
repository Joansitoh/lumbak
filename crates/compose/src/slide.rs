//! What a row of glasses is in when it can be wider than its monitor: one box that moves all of them at once, so
//! that going along the row is one number on a spring, and no glass is told anything.
//!
//! Where there is more row past an edge, what is near that edge fades. The row can't be faded whole: a glass shows
//! what is behind the window blurred, and in a layer that could be masked it would only see the layer. So each part
//! of each glass has the same two masks, one for each edge, laid by expressions where the edge is on the monitor
//! whatever moves. How far a mask comes in is how much row there is past it, up to its own width: it comes and goes
//! with the row itself, and nothing of ours runs for it.
//!
//! The row of a bar that stands goes up and down: the same numbers, on the other axis.
use crate::glass::{DAMPING, PERIOD};
use crate::{Painter, Screen, Shape, Surface, Swing, fill};
use lumbak_core::edge::Edge;
use lumbak_core::spring::Motion;
use std::cell::{Cell, OnceCell};
use windows::UI::Color;
use windows::UI::Composition::{CompositionEffectBrush, CompositionGraphicsDevice, CompositionPropertySet, CompositionStretch, Compositor, ContainerVisual};
use windows::core::{HSTRING, Result, h};
use windows_numerics::Vector2;

/// How far from the edge the row starts to fade, px at 100 %.
const FADE: f32 = 40.0;
/// The mask is painted a few px high (or wide, in a row that stands) and stretched this many times: no glass is higher.
const STRETCH: f32 = 1000.0;
const HIGH: f32 = 8.0;

pub struct Slide {
    comp: Compositor,
    surfaces: CompositionGraphicsDevice,
    holder: ContainerVisual,
    /// "s": how far to the left the row has gone (or up). "m": how far it can go.
    props: CompositionPropertySet,
    edge: Edge,
    moves: Cell<[Motion; 2]>,
    to: Cell<[f32; 2]>,
    /// The monitor's width (or height), and [`FADE`] on it.
    wide: f32,
    fade: f32,
    /// Clear to solid, solid for a monitor's width and more, and to clear again. Painted when it is first needed.
    mask: OnceCell<Surface>,
}

impl Slide {
    /// Over all there is on `screen` until now.
    pub fn new(painter: &Painter, screen: &Screen) -> Result<Self> {
        let slide = Self::of(painter, screen.edge, screen.long(), screen.scale)?;
        screen.over(&slide.holder)?;
        Ok(slide)
    }

    fn of(painter: &Painter, edge: Edge, wide: f32, scale: f32) -> Result<Self> {
        let comp = painter.comp.clone();
        let (holder, props) = (comp.CreateContainerVisual()?, comp.CreatePropertySet()?);
        props.InsertScalar(h!("s"), 0.0)?;
        props.InsertScalar(h!("m"), 0.0)?;
        let e = comp.CreateExpressionAnimationWithExpression(if edge.stands() { h!("Vector3(0, -s.s, 0)") } else { h!("Vector3(-s.s, 0, 0)") })?;
        e.SetReferenceParameter(h!("s"), &props)?;
        holder.StartAnimation(h!("Offset"), &e)?;
        Ok(Slide { comp, surfaces: painter.surfaces.clone(), holder, props, edge, moves: Cell::new([Motion::rest(0.0); 2]), to: Cell::new([0.0; 2]), wide, fade: (FADE * scale).round(), mask: OnceCell::new() })
    }

    /// Go to `to` px along the row, of `most` it can go. From wherever it is, at the speed it has.
    pub fn go(&self, to: f32, most: f32) -> Result<()> {
        let was = self.to.replace([to, most]);
        let (swing, mut moves) = (Swing::new(DAMPING, PERIOD), self.moves.get());
        for (i, name) in [h!("s"), h!("m")].into_iter().enumerate() {
            let end = [to, most][i];
            if end != was[i] {
                self.props.StartAnimation(name, &swing.spring(&self.comp, &mut moves[i], end, 1.0)?)?;
            }
        }
        self.moves.set(moves);
        Ok(())
    }

    /// Where it is going.
    pub fn to(&self) -> f32 {
        self.to.get()[0]
    }

    /// The same, as x and y.
    pub(crate) fn way(&self) -> (f32, f32) {
        self.edge.pair((self.to(), 0.0))
    }

    /// It goes up and down.
    pub(crate) fn stands(&self) -> bool {
        self.edge.stands()
    }

    /// How near an edge the row is not wholly seen, px.
    pub fn fade(&self) -> f32 {
        self.fade
    }

    pub(crate) fn moving(&self) -> (Motion, f32) {
        (self.moves.get()[0], self.to())
    }

    /// None of its row is ever to be seen: of a bar that has only something loose.
    pub fn hide(&self) -> Result<()> {
        self.holder.SetIsVisible(false)
    }

    pub(crate) fn holder(&self) -> &ContainerVisual {
        &self.holder
    }

    pub(crate) fn props(&self) -> &CompositionPropertySet {
        &self.props
    }

    fn paint(&self, mask: &Surface) -> Result<()> {
        let (wide, fade) = (self.edge.pair(mask.size()).0 as f32, self.fade);
        mask.paint(|dc| {
            let box_of = |x: f32, w: f32| {
                let ((x, y), (w, h)) = (self.edge.pair((x, 0.0)), self.edge.pair((w, HIGH)));
                Shape { x, y, w, h, r: 0.0 }
            };
            let column = |x: f32, w: f32, a: f32| fill(dc, box_of(x, w), Color { A: (a * 255.0).round() as u8, R: 255, G: 255, B: 255 });
            column(fade, wide - 2.0 * fade, 1.0)?;
            (0..fade as u32).try_for_each(|i| {
                let t = (i as f32 + 0.5) / fade;
                let a = t * t * (3.0 - 2.0 * t); // no corner where it starts nor where it ends
                column(i as f32, 1.0, a)?;
                column(wide - 1.0 - i as f32, 1.0, a)
            })
        })
    }

    /// Give a masked brush its two masks, for what starts `own` px right of a glass's left (and under its top);
    /// `glass` is that glass's numbers.
    pub(crate) fn veil(&self, brush: &CompositionEffectBrush, glass: &CompositionPropertySet, own: f32) -> Result<()> {
        let (wide, fade) = (self.wide, self.fade);
        let mask = match self.mask.get() {
            Some(mask) => mask,
            None => {
                let (w, h) = self.edge.pair(((wide + 3.0 * fade) as u32, HIGH as u32));
                let mask = Surface::of(&self.comp, &self.surfaces, w, h)?;
                self.paint(&mask)?;
                self.mask.get_or_init(|| mask)
            }
        };
        // (Each is solid over all the monitor where the other one is at work.)
        let left = format!("Clamp(s.s, 0, {fade}) - {fade}");
        let right = format!("{} - Clamp(s.m - s.s, 0, {fade})", -2.0 * fade);
        for (name, at) in [(h!("left"), left), (h!("right"), right)] {
            let ink = self.comp.CreateSurfaceBrushWithSurface(&mask.surface)?;
            ink.SetStretch(CompositionStretch::None)?;
            ink.SetHorizontalAlignmentRatio(0.0)?;
            ink.SetVerticalAlignmentRatio(0.0)?;
            let (x, y) = self.edge.pair((1.0, STRETCH));
            ink.SetScale(Vector2 { X: x, Y: y })?;
            let (x, y) = self.edge.pair((format!("{at} - (p.{} - s.s + ({own}))", self.edge.pair(("x", "y")).0), (-STRETCH * HIGH / 2.0).to_string()));
            let e = self.comp.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("Vector2({x}, {y})")))?;
            e.SetReferenceParameter(h!("s"), &self.props)?;
            e.SetReferenceParameter(h!("p"), glass)?;
            ink.StartAnimation(h!("Offset"), &e)?;
            brush.SetSourceParameter(name, &ink)?;
        }
        Ok(())
    }
}

impl Drop for Slide {
    fn drop(&mut self) {
        if let Ok(p) = self.holder.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.holder));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Glass};
    use std::rc::Rc;

    /// What the compositor makes of `visual`, `w` x `h` px, on no window: its picture `ms` from now.
    fn seen(visual: &ContainerVisual, w: i32, h: i32, ms: u64) -> Result<impl Fn(i32, i32) -> [u8; 4]> {
        let shot = crate::shot::seen(visual, w, h, ms)?;
        Ok(move |x, y| shot.at(x, y))
    }

    /// A row of two glasses on a blue wall, 400 px of it to be seen: what is near an edge past which there is more is the
    /// wall's, of the glass and of what it holds, and nothing is lost where the row ends. What is held keeps its order.
    #[test]
    fn a_row_fades_where_there_is_more_of_it() -> Result<()> {
        fades(Edge::Bottom)
    }

    /// The same row on its end: the same picture, on its side.
    #[test]
    fn a_row_that_stands_fades_up_and_down() -> Result<()> {
        fades(Edge::Left)
    }

    fn fades(edge: Edge) -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let box_of = |x: f32, w: f32| {
            let ((x, y), (w, h)) = (edge.pair((x, 0.0)), edge.pair((w, 60.0)));
            Shape { x, y, w, h, r: 0.0 }
        };
        let two = |a: f32, b: f32| {
            let (x, y) = edge.pair((a, b));
            Vector2 { X: x, Y: y }
        };

        let (comp, whole) = (&engine.comp, two(400.0, 60.0));
        let sheet = |size, r, g, b| -> Result<_> {
            let v = comp.CreateSpriteVisual()?;
            v.SetSize(size)?;
            v.SetBrush(&comp.CreateColorBrushWithColor(Color { A: 255, R: r, G: g, B: b })?)?;
            Ok(v)
        };
        let all = comp.CreateContainerVisual()?;
        all.SetSize(whole)?;
        let seen = |ms: u64| -> Result<_> {
            let (w, h) = edge.pair((400, 60));
            let px = seen(&all, w, h, ms)?;
            Ok(move |a: i32, b: i32| {
                let (x, y) = edge.pair((a, b));
                px(x, y)
            })
        };
        all.Children()?.InsertAtTop(&sheet(whole, 0, 0, 200)?)?;
        let slide = Rc::new(Slide::of(&painter, edge, 400.0, 1.0)?);
        all.Children()?.InsertAtTop(&slide.holder)?;
        // The first shows green over red in its upper half, and in the lower one only what is behind it, a little greyer.
        let glass = |x: f32| Glass::on(comp, &all, box_of(x, 290.0));
        let half = two(290.0, 30.0);
        let (one, two) = (glass(0.0)?, glass(300.0)?);
        one.hold(&sheet(half, 200, 0, 0)?)?;
        one.hold(&sheet(half, 0, 200, 0)?)?;
        for glass in [&one, &two] {
            glass.ride(&slide)?;
            glass.veil(true)?;
        }
        slide.go(0.0, 190.0)?;
        let px = seen(700)?;
        let blue = |[b, g, r, _]: [u8; 4]| b > 195 && g < 5 && r < 5;
        assert_eq!([px(0, 10), px(200, 10)], [[0, 200, 0, 255]; 2], "the start is whole");
        assert!(!blue(px(0, 45)) && !blue(px(350, 45)) && blue(px(295, 45)), "a glass is not the wall");
        assert!(blue(px(399, 45)) && !blue(px(380, 45)), "the far edge fades");
        // At the other end: one is 190 px to the left, and it is asked in px of the screen.
        slide.go(190.0, 190.0)?;
        let at = |glass: &Glass| edge.pair((glass.to().x, glass.to().y)).0;
        assert_eq!((at(&one), at(&two)), (-190.0, 110.0));
        let px = seen(700)?;
        assert!(blue(px(0, 10)) && px(20, 10)[1] > 80 && px(20, 10)[0] > 80 && px(60, 10) == [0, 200, 0, 255], "the near edge fades");
        assert!(!blue(px(399, 45)), "the end is whole");
        // And without them all is as it was.
        for glass in [&one, &two] {
            glass.veil(false)?;
        }
        let px = seen(400)?;
        assert!(px(0, 10) == [0, 200, 0, 255] && !blue(px(1, 45)));
        Ok(())
    }
}