//! What a panel has of its own between its glass and what it holds: a colour from its top to its foot, and something drawn on it,
//! faint. It is as big as the glass all the way, and comes and goes with the panel.
use crate::{Painter, Surface};
use std::cell::Cell;
use windows::Foundation::TimeSpan;
use windows::UI::Color;
use windows::UI::Composition::SpriteVisual;
use windows::core::{Result, h};
use windows_numerics::Vector2;

pub struct Ground {
    visual: SpriteVisual,
    seen: Cell<bool>,
    /// What is drawn on it, from its top.
    _drawn: Option<Surface>,
}

impl Ground {
    /// Out of sight until it is told to [`show`](Ground::show). It goes in a glass (`Glass::floor`).
    pub fn new(painter: &Painter, [top, foot]: [Color; 2], drawn: Option<Surface>) -> Result<Self> {
        let comp = &painter.comp;
        let visual = comp.CreateSpriteVisual()?;
        if top == foot {
            visual.SetBrush(&comp.CreateColorBrushWithColor(top)?)?;
        } else {
            let brush = comp.CreateLinearGradientBrush()?;
            brush.SetStartPoint(Vector2 { X: 0.0, Y: 0.0 })?;
            brush.SetEndPoint(Vector2 { X: 0.0, Y: 1.0 })?;
            for (at, colour) in [(0.0, top), (1.0, foot)] {
                brush.ColorStops()?.Append(&comp.CreateColorGradientStopWithOffsetAndColor(at, colour)?)?;
            }
            visual.SetBrush(&brush)?;
        }
        if let Some(drawn) = &drawn {
            visual.Children()?.InsertAtTop(drawn.visual())?;
        }
        visual.SetOpacity(0.0)?;
        Ok(Ground { visual, seen: Cell::new(false), _drawn: drawn })
    }

    pub fn visual(&self) -> &SpriteVisual {
        &self.visual
    }

    /// It comes, or goes, in so many ms; in none, at once.
    pub fn show(&self, on: bool, ms: u32) -> Result<()> {
        if self.seen.replace(on) == on {
            return Ok(());
        }
        if ms == 0 {
            return self.visual.SetOpacity(if on { 1.0 } else { 0.0 });
        }
        let fade = self.visual.Compositor()?.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, if on { 1.0 } else { 0.0 })?;
        fade.SetDuration(TimeSpan { Duration: i64::from(ms) * 10_000 })?;
        self.visual.StartAnimation(h!("Opacity"), &fade)
    }
}

impl Drop for Ground {
    fn drop(&mut self) {
        if let Ok(p) = self.visual.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.visual));
        }
    }
}
