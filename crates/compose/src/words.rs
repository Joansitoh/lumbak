//! Words that light up one after the other over a dim line, as they are sung. Each is a window on the line's own picture,
//! which the compositor fades in at its time: nothing is painted, and nothing of ours runs meanwhile.
use crate::{Painter, Shape, Surface};
use std::time::Duration;
use windows::Foundation::TimeSpan;
use windows::UI::Composition::{AnimationDelayBehavior, CompositionStretch, CompositionSurfaceBrush, SpriteVisual};
use windows::core::{Interface, Result, h};
use windows_numerics::{Vector2, Vector3};

/// How long a word takes to light.
const LIGHTS: i64 = 180;

pub struct Words {
    visual: SpriteVisual,
}

impl Words {
    /// Over `line`, wherever that is within what will hold both: each word's place on it, and how long until it lights
    /// (none: it is lit).
    pub fn new(painter: &Painter, line: &Surface, words: &[(Shape, Duration)]) -> Result<Self> {
        let (comp, visual) = (&painter.comp, painter.comp.CreateSpriteVisual()?);
        for (at, wait) in words {
            let (word, brush) = (comp.CreateSpriteVisual()?, comp.CreateSurfaceBrushWithSurface(&line.surface)?);
            brush.SetStretch(CompositionStretch::None)?;
            brush.SetHorizontalAlignmentRatio(0.0)?;
            brush.SetVerticalAlignmentRatio(0.0)?;
            brush.cast::<CompositionSurfaceBrush>()?.SetOffset(Vector2 { X: -at.x, Y: -at.y })?;
            word.SetBrush(&brush)?;
            word.SetSize(Vector2 { X: at.w, Y: at.h })?;
            word.SetOffset(Vector3 { X: at.x, Y: at.y, Z: 0.0 })?;
            visual.Children()?.InsertAtTop(&word)?;
            if !wait.is_zero() {
                let light = comp.CreateScalarKeyFrameAnimation()?;
                light.InsertKeyFrame(0.0, 0.0)?;
                light.InsertKeyFrame(1.0, 1.0)?;
                light.SetDuration(TimeSpan { Duration: LIGHTS * 10_000 })?;
                light.SetDelayTime(TimeSpan { Duration: (wait.as_millis() as i64).saturating_mul(10_000) })?;
                light.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
                word.StartAnimation(h!("Opacity"), &light)?;
            }
        }
        Ok(Words { visual })
    }

    pub fn visual(&self) -> &SpriteVisual {
        &self.visual
    }

    /// Its top left corner: the line's.
    pub fn place(&self, x: f32, y: f32) -> Result<()> {
        self.visual.SetOffset(Vector3 { X: x, Y: y, Z: 0.0 })
    }

    /// Another is sung: keep it until it has gone.
    pub fn leave(&self) -> Result<()> {
        crate::leave(&self.visual)
    }
}

impl Drop for Words {
    fn drop(&mut self) {
        if let Ok(p) = self.visual.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.visual));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Screen, Text, shot};
    use windows::UI::Color;

    /// A word is seen where it is written, the next only at its time, and one that goes over to another line is there twice.
    #[test]
    fn each_lights_in_its_place_at_its_time() -> Result<()> {
        let engine = Engine::new()?;
        let (painter, screen) = (Painter::new(&engine)?, Screen::unseen(&engine, 200, 60, 1.0)?);
        let text = Text::new(&painter, 20.0, 700, Color { A: 255, R: 255, G: 255, B: 255 })?;
        let places = text.places("one two \u{1F600} three", 200.0, 2, &[0, 4, 8, 13])?;
        assert!(places.len() == 4 && places.windows(2).all(|p| p[0].1.x + p[0].1.w <= p[1].1.x + 1.0), "{places:?}");
        assert!(text.places("one two", text.measure("one t")?.0, 2, &[0, 4])?[1].1.y > 0.0);
        let line = Surface::new(&painter, 200, 30)?;
        line.paint(|dc| text.write(dc, "one two", (0.0, 0.0), 200.0, 1))?;
        let at = |n: usize| places[n].1;
        let words = Words::new(&painter, &line, &[(at(0), Duration::ZERO), (at(1), Duration::from_millis(900))])?;
        words.place(0.0, 10.0)?;
        screen.over(words.visual())?;
        let lit = |ms| {
            let seen = shot(&screen, ms)?;
            Ok::<_, windows::core::Error>([at(0), at(1)].map(|w| (w.x as i32..(w.x + w.w) as i32).any(|x| (12..34).any(|y| seen.at(x, y)[0] > 200))))
        };
        assert_eq!((lit(150)?, lit(1300)?), ([true, false], [true, true]));
        Ok(())
    }
}
