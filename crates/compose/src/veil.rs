//! A colour that comes from nothing: over the foot of a picture, which melts into what is under it; over the ends of a
//! list, which fade. How much there is of it is painted once, and
//! the compositor pours the colour through that and takes it to another.
//!
//! Not a gradient of the compositor's: on a screen with HDR it is brighter than a plate of the very same colour, and its ends
//! are seen as bands. (No capture shows it.)
use crate::{Painter, Shape, Surface, paint};
use windows::Foundation::TimeSpan;
use windows::UI::Color;
use windows::UI::Composition::{CompositionColorBrush, CompositionStretch, SpriteVisual};
use windows::core::{Interface, Result, h};
use windows_numerics::{Vector2, Vector3};

pub struct Veil {
    visual: SpriteVisual,
    colour: CompositionColorBrush,
    _much: Surface,
}

impl Veil {
    /// `at` its place within what will hold it, and from its top to its foot how much there is of `tint`: (where, how much),
    /// both 0 to 1.
    pub fn new(painter: &Painter, at: Shape, tint: Color, much: &[(f32, f32)]) -> Result<Self> {
        Self::laid(painter, at, tint, much, (1, 256))
    }

    /// The same from its left to its right.
    pub fn across(painter: &Painter, at: Shape, tint: Color, much: &[(f32, f32)]) -> Result<Self> {
        Self::laid(painter, at, tint, much, (256, 1))
    }

    fn laid(painter: &Painter, at: Shape, tint: Color, much: &[(f32, f32)], (w, h): (u32, u32)) -> Result<Self> {
        let (comp, visual) = (&painter.comp, painter.comp.CreateSpriteVisual()?);
        // (As many steps as there are of a colour: it is stretched to whatever size it has.)
        let through = Surface::new(painter, w, h)?;
        let white = |much: f32| Color { A: (255.0 * much).round() as u8, R: 255, G: 255, B: 255 };
        let much: Vec<_> = much.iter().map(|(place, much)| (*place, white(*much))).collect();
        let all = Shape { x: 0.0, y: 0.0, w: w as f32, h: h as f32, r: 0.0 };
        through.paint(|dc| if w > h { paint::washed(dc, all, &much) } else { paint::shaded(dc, all, &much) })?;
        let mask = comp.CreateSurfaceBrushWithSurface(&through.surface)?;
        mask.SetStretch(CompositionStretch::Fill)?;
        let (colour, poured) = (comp.CreateColorBrushWithColor(tint)?, comp.CreateMaskBrush()?);
        poured.SetMask(&mask)?;
        poured.SetSource(&colour)?;
        visual.SetBrush(&poured)?;
        let veil = Veil { visual, colour, _much: through };
        veil.place(at)?;
        Ok(veil)
    }

    pub fn visual(&self) -> &SpriteVisual {
        &self.visual
    }

    /// Be there, of that size.
    pub fn place(&self, at: Shape) -> Result<()> {
        self.visual.SetSize(Vector2 { X: at.w, Y: at.h })?;
        self.visual.SetOffset(Vector3 { X: at.x, Y: at.y, Z: 0.0 })
    }

    /// Be as big as what holds it, whatever size that takes.
    pub fn fills(&self) -> Result<()> {
        self.visual.SetSize(Vector2::default())?;
        self.visual.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })
    }

    /// It goes to another colour, as soon as a [`Plate`](crate::Plate) told at the same time does.
    pub fn tint(&self, to: Color) -> Result<()> {
        crate::glass::recolour(&self.visual.Compositor()?, &self.colour.cast()?, to)
    }

    /// Fade to `opacity`, 0 to 1, in `ms`.
    pub fn fade(&self, opacity: f32, ms: i64) -> Result<()> {
        let fade = self.visual.Compositor()?.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, opacity)?;
        fade.SetDuration(TimeSpan { Duration: ms.max(1) * 10_000 })?;
        self.visual.StartAnimation(h!("Opacity"), &fade)
    }
}

impl Drop for Veil {
    fn drop(&mut self) {
        if let Ok(p) = self.visual.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.visual));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Screen, shot};

    /// Over white: nothing of it on top, all of it at the foot, and then the same in another colour.
    #[test]
    fn it_comes_from_nothing_and_takes_another_colour() -> Result<()> {
        let engine = Engine::new()?;
        let (painter, screen) = (Painter::new(&engine)?, Screen::unseen(&engine, 40, 100, 1.0)?);
        let all = Shape { x: 0.0, y: 0.0, w: 40.0, h: 100.0, r: 0.0 };
        let [white, red, blue] = [(255, 255, 255), (200, 0, 0), (0, 0, 200)].map(|(r, g, b)| Color { A: 255, R: r, G: g, B: b });
        let wall = Veil::new(&painter, all, white, &[(0.0, 1.0), (1.0, 1.0)])?;
        let veil = Veil::new(&painter, all, red, &[(0.0, 0.0), (0.8, 1.0), (1.0, 1.0)])?;
        screen.over(wall.visual())?;
        screen.over(veil.visual())?;
        let seen = shot(&screen, 150)?;
        assert!(seen.at(20, 1)[1] > 245 && (100..160).contains(&seen.at(20, 40)[1]) && seen.at(20, 90) == [0, 0, 200, 255], "{:?}", [1, 40, 90].map(|y| seen.at(20, y)));
        veil.tint(blue)?;
        let seen = shot(&screen, 400)?;
        assert!(seen.at(20, 1)[1] > 245 && seen.at(20, 90) == [200, 0, 0, 255], "{:?}", [1, 90].map(|y| seen.at(20, y)));
        Ok(())
    }
}
