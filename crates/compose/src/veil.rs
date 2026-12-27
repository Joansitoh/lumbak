//! A colour that comes from nothing: over the foot of a picture, which melts into what is under it; over the ends of a
//! list, which fade. The compositor draws the gradient, and takes it to another colour; nothing is painted.
use crate::{Painter, Shape};
use windows::Foundation::TimeSpan;
use windows::UI::Color;
use windows::UI::Composition::{CompositionColorGradientStop, CompositionMappingMode, SpriteVisual};
use windows::core::{Interface, Result, h};
use windows_numerics::{Vector2, Vector3};

pub struct Veil {
    visual: SpriteVisual,
    /// Each with how much there is of the colour there, 0 to 1.
    stops: Vec<(CompositionColorGradientStop, f32)>,
}

impl Veil {
    /// `at` its place within what will hold it, and from its top to its foot how much there is of `tint`: (where, how much),
    /// both 0 to 1.
    pub fn new(painter: &Painter, at: Shape, tint: Color, much: &[(f32, f32)]) -> Result<Self> {
        let (comp, visual) = (&painter.comp, painter.comp.CreateSpriteVisual()?);
        let brush = comp.CreateLinearGradientBrush()?;
        brush.SetMappingMode(CompositionMappingMode::Relative)?;
        brush.SetStartPoint(Vector2 { X: 0.0, Y: 0.0 })?;
        brush.SetEndPoint(Vector2 { X: 0.0, Y: 1.0 })?;
        let (all, mut stops) = (brush.ColorStops()?, Vec::new());
        for (place, much) in much {
            let stop = comp.CreateColorGradientStopWithOffsetAndColor(*place, part(tint, *much))?;
            all.Append(&stop)?;
            stops.push((stop, *much));
        }
        visual.SetBrush(&brush)?;
        let veil = Veil { visual, stops };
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

    /// It goes to another colour, as soon as a [`Plate`](crate::Plate) told at the same time does.
    pub fn tint(&self, to: Color) -> Result<()> {
        let comp = self.visual.Compositor()?;
        self.stops.iter().try_for_each(|(stop, much)| crate::glass::recolour(&comp, &stop.cast()?, part(to, *much)))
    }

    /// Fade to `opacity`, 0 to 1, in `ms`.
    pub fn fade(&self, opacity: f32, ms: i64) -> Result<()> {
        let fade = self.visual.Compositor()?.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, opacity)?;
        fade.SetDuration(TimeSpan { Duration: ms.max(1) * 10_000 })?;
        self.visual.StartAnimation(h!("Opacity"), &fade)
    }
}

fn part(of: Color, much: f32) -> Color {
    Color { A: (f32::from(of.A) * much).round() as u8, ..of }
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
