//! What is behind many small glasses at once, blurred in one go and cut to their shapes: each of them reads what is around it to blur it, and
//! that is most of what a small one costs. The glasses over it only have their colour and their line ([`Glass::pane`](crate::Glass::pane)).
use crate::paint::Painter;
use crate::{Shape, effect, water};
use std::cell::RefCell;
use windows::UI::Composition::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::core::Result;
use windows_numerics::{Vector2, Vector3};

pub struct Cloud {
    visual: SpriteVisual,
    cut: CompositionPathGeometry,
    factory: ID2D1Factory,
    /// The blur's deviation, px.
    blur: f32,
    told: RefCell<Vec<Shape>>,
}

impl Cloud {
    /// Of nothing yet, in `on`, whose top left corner the shapes count from.
    pub fn new(painter: &Painter, on: &SpriteVisual, blur: f32) -> Result<Cloud> {
        let (visual, cut) = (painter.comp.CreateSpriteVisual()?, painter.comp.CreatePathGeometry()?);
        visual.SetBrush(&effect::behind(&painter.comp, blur, 1.5)?)?;
        visual.SetClip(&painter.comp.CreateGeometricClipWithGeometry(&cut)?)?;
        on.Children()?.InsertAtTop(&visual)?;
        Ok(Cloud { visual, cut, factory: unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_MULTI_THREADED, None)? }, blur, told: RefCell::default() })
    }

    /// Under all the rest there is in that.
    pub fn lowest(&self, on: &SpriteVisual) -> Result<()> {
        let all = on.Children()?;
        all.Remove(&self.visual)?;
        all.InsertAtBottom(&self.visual)
    }

    /// Under these, and nowhere else. At once. Whether they are others than they were.
    // ponytail: a shape that moves has its blur where it goes from the first moment. Tied to each, if one is seen to.
    pub fn be(&self, shapes: Vec<Shape>) -> Result<bool> {
        if *self.told.borrow() == shapes {
            return Ok(false);
        }
        // (With so much around them for the blur to read.)
        let pad = (3.0 * self.blur).ceil();
        let far = |of: &dyn Fn(&Shape) -> f32| shapes.iter().map(of).fold(f32::MIN, f32::max);
        let (x, y) = (-far(&|s| -s.x) - pad, -far(&|s| -s.y) - pad);
        let size = Vector2 { X: (far(&|s| s.x + s.w) + pad - x).max(0.0), Y: (far(&|s| s.y + s.h) + pad - y).max(0.0) };
        self.visual.SetIsVisible(!shapes.is_empty())?;
        if !shapes.is_empty() {
            let around: Vec<Vec<Vector2>> = shapes.iter().map(|s| rounded(Shape { x: s.x - x, y: s.y - y, ..*s })).collect();
            self.cut.SetPath(&water::path(&self.factory, &around.iter().map(Vec::as_slice).collect::<Vec<_>>(), true)?)?;
            self.visual.SetOffset(Vector3 { X: x, Y: y, Z: 0.0 })?;
            self.visual.SetSize(size)?;
        }
        *self.told.borrow_mut() = shapes;
        Ok(true)
    }
}

impl Drop for Cloud {
    fn drop(&mut self) {
        crate::let_go(&self.visual);
    }
}

/// Its outline, as curves: where it begins, and three points for each.
fn rounded(at: Shape) -> Vec<Vector2> {
    // (From a corner's end to the handle of the curve that is nearest to a quarter of a circle.)
    const HANDLE: f32 = 0.5523;
    let (r, k) = (at.r, at.r * HANDLE);
    let (left, top, right, foot) = (at.x, at.y, at.x + at.w, at.y + at.h);
    let mut all = vec![(left + r, top)];
    for (line, corner) in [
        ((right - r, top), [(right - r + k, top), (right, top + r - k), (right, top + r)]),
        ((right, foot - r), [(right, foot - r + k), (right - r + k, foot), (right - r, foot)]),
        ((left + r, foot), [(left + r - k, foot), (left, foot - r + k), (left, foot - r)]),
        ((left, top + r), [(left, top + r - k), (left + r - k, top), (left + r, top)]),
    ] {
        let from = all[all.len() - 1];
        all.extend([from, line, line]);
        all.extend(corner);
    }
    all.into_iter().map(|(x, y)| Vector2 { X: x, Y: y }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_outline_goes_all_around_and_ends_where_it_began() {
        let all = rounded(Shape { x: 10.0, y: 20.0, w: 100.0, h: 60.0, r: 30.0 });
        assert_eq!((all.len(), all[0]), (25, all[24]));
        assert!(all.iter().all(|p| p.X >= 10.0 && p.X <= 110.0 && p.Y >= 20.0 && p.Y <= 80.0));
    }
}
