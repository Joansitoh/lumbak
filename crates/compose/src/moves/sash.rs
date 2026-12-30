//! A card that shows its first part, and all of it when asked: painted once, whole, behind a window with round corners that grows and
//! shrinks from its top.
use crate::glass::{Shape, Swing};
use lumbak_core::spring::Motion;
use std::cell::RefCell;
use std::time::Instant;
use windows::UI::Composition::{CompositionRoundedRectangleGeometry, SpriteVisual};
use windows::core::{Result, h};
use windows_numerics::Vector2;

pub struct Sash {
    outline: CompositionRoundedRectangleGeometry,
    wide: f32,
    high: RefCell<(f32, Motion)>,
}

impl Sash {
    /// `card` shows only that much of itself.
    pub fn new(card: &SpriteVisual, at: Shape) -> Result<Self> {
        let comp = card.Compositor()?;
        let outline = comp.CreateRoundedRectangleGeometry()?;
        outline.SetOffset(Vector2 { X: at.x, Y: at.y })?;
        outline.SetSize(Vector2 { X: at.w, Y: at.h })?;
        outline.SetCornerRadius(Vector2 { X: at.r, Y: at.r })?;
        card.SetClip(&comp.CreateGeometricClipWithGeometry(&outline)?)?;
        Ok(Sash { outline, wide: at.w, high: RefCell::new((at.h, Motion::rest(at.h))) })
    }

    /// How high it is now, on its way or not.
    pub fn is_high(&self) -> f32 {
        self.high.borrow().1.value(Instant::now())
    }

    /// So high, as `swing` says: what is under the card makes room on the same one.
    pub fn go(&self, high: f32, swing: Swing) -> Result<()> {
        let (to, motion) = &mut *self.high.borrow_mut();
        if std::mem::replace(to, high) == high {
            return Ok(());
        }
        let comp = self.outline.Compositor()?;
        self.outline.SetSize(Vector2 { X: self.wide, Y: high })?;
        self.outline.StartAnimation(h!("Size.Y"), &swing.spring(&comp, motion, high, 1.0)?)
    }
}
