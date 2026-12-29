//! A small desk with lights behind what is on it, which wander slowly each by its own way: all of it the compositor's, with nothing
//! painted for them.
use crate::{Painter, Shape, moves};
use windows::Foundation::TimeSpan;
use windows::UI::Color;
use windows::UI::Composition::{ContainerVisual, Visual};
use windows::core::{Param, Result, h};
use windows_numerics::{Vector2, Vector3};

pub struct Drift {
    visual: ContainerVisual,
}

/// Where each light goes, its middle in parts of the desk's size, before it is where it began; and how long that takes, in ms.
const WAYS: [([(f32, f32); 4], i64); 3] = [
    ([(0.12, 0.10), (0.62, -0.05), (0.80, 0.62), (0.30, 0.75)], 11_000),
    ([(0.92, 0.30), (0.55, 0.95), (0.05, 0.80), (0.40, 0.15)], 14_000),
    ([(0.45, 1.05), (0.15, 0.40), (0.60, 0.20), (1.00, 0.85)], 9_000),
];
/// How big one is in parts of the desk's width.
const WIDE: f32 = 0.95;
/// After so long they are still again, where they began: a window that is left open costs nothing.
const TIRES: i64 = 240_000;

impl Drift {
    /// At `at` of what will hold it, of the colour `ground`.
    pub fn new(painter: &Painter, at: Shape, ground: Color, lights: [Color; 3]) -> Result<Self> {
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
        let side = at.w * WIDE;
        for (light, (way, ms)) in lights.into_iter().zip(WAYS) {
            let brush = comp.CreateRadialGradientBrush()?;
            for (at, much) in [(0.0, 1.0), (0.35, 0.62), (0.7, 0.16), (1.0, 0.0)] {
                brush.ColorStops()?.Append(&comp.CreateColorGradientStopWithOffsetAndColor(at, Color { A: (f32::from(light.A) * much) as u8, ..light })?)?;
            }
            let one = comp.CreateSpriteVisual()?;
            one.SetSize(Vector2 { X: side, Y: side })?;
            one.SetBrush(&brush)?;
            let place = |(x, y): (f32, f32)| Vector3 { X: x * at.w - side / 2.0, Y: y * at.h - side / 2.0, Z: 0.0 };
            one.SetOffset(place(way[0]))?;
            inside.InsertAtTop(&one)?;
            if !moves() {
                continue;
            }
            let goes = comp.CreateVector3KeyFrameAnimation()?;
            let soft = comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.45, Y: 0.05 }, Vector2 { X: 0.55, Y: 0.95 })?;
            for (n, to) in way.iter().cycle().take(way.len() + 1).enumerate() {
                goes.InsertKeyFrameWithEasingFunction(n as f32 / way.len() as f32, place(*to), &soft)?;
            }
            goes.SetDuration(TimeSpan { Duration: ms * 10_000 })?;
            goes.SetIterationCount((TIRES / ms) as i32)?;
            one.StartAnimation(h!("Offset"), &goes)?;
        }
        Ok(Drift { visual })
    }

    pub fn visual(&self) -> &ContainerVisual {
        &self.visual
    }

    /// `what` over the lights.
    pub fn hold(&self, what: impl Param<Visual>) -> Result<()> {
        self.visual.Children()?.InsertAtTop(what)
    }
}

impl Drop for Drift {
    fn drop(&mut self) {
        if let Ok(on) = self.visual.Parent() {
            _ = on.Children().and_then(|all| all.Remove(&self.visual));
        }
    }
}
