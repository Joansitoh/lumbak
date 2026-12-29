//! A small desk with a soft light in some place of it, behind what is on it: the compositor's own, with nothing painted for it.
use crate::{Painter, Shape};
use windows::UI::Color;
use windows::UI::Composition::{ContainerVisual, Visual};
use windows::core::{Param, Result};
use windows_numerics::{Vector2, Vector3};

pub struct Lit {
    visual: ContainerVisual,
}

/// How big the light is in parts of the desk's width.
const WIDE: f32 = 1.3;

impl Lit {
    /// At `at` of what will hold it, of the colour `ground`; the light's middle is `place`, in parts of its size.
    pub fn new(painter: &Painter, at: Shape, ground: Color, light: Color, place: (f32, f32)) -> Result<Self> {
        let comp = &painter.comp;
        let visual = comp.CreateContainerVisual()?;
        visual.SetOffset(Vector3 { X: at.x, Y: at.y, Z: 0.0 })?;
        visual.SetSize(Vector2 { X: at.w, Y: at.h })?;
        let r = Vector2 { X: at.r, Y: at.r };
        visual.SetClip(&comp.CreateRectangleClipWithSidesAndRadius(0.0, 0.0, at.w, at.h, r, r, r, r)?)?;
        let inside = visual.Children()?;
        let under = comp.CreateSpriteVisual()?;
        under.SetSize(Vector2 { X: at.w, Y: at.h })?;
        under.SetBrush(&comp.CreateColorBrushWithColor(ground)?)?;
        inside.InsertAtTop(&under)?;
        let brush = comp.CreateRadialGradientBrush()?;
        for (at, much) in [(0.0, 1.0), (0.35, 0.62), (0.7, 0.16), (1.0, 0.0)] {
            brush.ColorStops()?.Append(&comp.CreateColorGradientStopWithOffsetAndColor(at, Color { A: (f32::from(light.A) * much) as u8, ..light })?)?;
        }
        let (one, side) = (comp.CreateSpriteVisual()?, at.w * WIDE);
        one.SetSize(Vector2 { X: side, Y: side })?;
        one.SetBrush(&brush)?;
        one.SetOffset(Vector3 { X: place.0 * at.w - side / 2.0, Y: place.1 * at.h - side / 2.0, Z: 0.0 })?;
        inside.InsertAtTop(&one)?;
        Ok(Lit { visual })
    }

    pub fn visual(&self) -> &ContainerVisual {
        &self.visual
    }

    /// `what` over the light.
    pub fn hold(&self, what: impl Param<Visual>) -> Result<()> {
        self.visual.Children()?.InsertAtTop(what)
    }
}

impl Drop for Lit {
    fn drop(&mut self) {
        if let Ok(on) = self.visual.Parent() {
            _ = on.Children().and_then(|all| all.Remove(&self.visual));
        }
    }
}
