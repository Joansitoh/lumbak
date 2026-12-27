//! A line around something, of its shape, that says that it hears: there or not, swelling while somebody talks, and once going
//! out from it as a ring in water does. Shapes of the compositor's: nothing is painted.
use crate::{Painter, Plate, Shape, Tint};
use windows::Foundation::TimeSpan;
use windows::UI::Color;
use windows::UI::Composition::{AnimationIterationBehavior, ContainerVisual};
use windows::core::{Result, h};
use windows_numerics::{Vector2, Vector3};

pub struct Halo {
    /// At its middle, which all of it grows from.
    middle: ContainerVisual,
    around: ContainerVisual,
    line: Plate,
    /// The one that goes out.
    out: ContainerVisual,
    wave: Plate,
}

impl Halo {
    /// Around that point of what will hold it, so wide, so high and so round outside, and a line of `px`.
    pub fn new(painter: &Painter, (x, y): (f32, f32), (w, h, r): (f32, f32, f32), px: f32, tint: Tint) -> Result<Self> {
        let ring = |on: &ContainerVisual| -> Result<Plate> {
            let plate = Plate::new(painter, Shape { x: -w / 2.0, y: -h / 2.0, w, h, r }, Color::default())?.hidden()?;
            plate.edge_of(painter, px, tint)?;
            on.Children()?.InsertAtTop(plate.visual())?;
            Ok(plate)
        };
        let (middle, around, out) = (painter.comp.CreateContainerVisual()?, painter.comp.CreateContainerVisual()?, painter.comp.CreateContainerVisual()?);
        middle.SetOffset(Vector3 { X: x, Y: y, Z: 0.0 })?;
        middle.Children()?.InsertAtTop(&out)?;
        middle.Children()?.InsertAtTop(&around)?;
        Ok(Halo { line: ring(&around)?, wave: ring(&out)?, middle, around, out })
    }

    pub fn visual(&self) -> &ContainerVisual {
        &self.middle
    }

    /// Be seen that much (0 to 1), in a short fade.
    pub fn show(&self, opacity: f32) -> Result<()> {
        self.line.fade(opacity)
    }

    /// Grow to `by` times its size and back every `ms`, until it is told another; none, and it is still. (From the size it has:
    /// it never jumps.)
    pub fn swell(&self, how: Option<(f32, u32)>) -> Result<()> {
        let way = self.middle.Compositor()?.CreateVector3KeyFrameAnimation()?;
        let size = |v: f32| Vector3 { X: v, Y: v, Z: 1.0 };
        if let Some((by, ms)) = how {
            let soft = self.middle.Compositor()?.CreateCubicBezierEasingFunction(Vector2 { X: 0.4, Y: 0.0 }, Vector2 { X: 0.6, Y: 1.0 })?;
            way.InsertKeyFrameWithEasingFunction(0.45, size(by), &soft)?;
            way.InsertExpressionKeyFrameWithEasingFunction(1.0, h!("this.StartingValue"), &soft)?;
            way.SetDuration(TimeSpan { Duration: i64::from(ms) * 10_000 })?;
            way.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
        } else {
            way.InsertKeyFrame(1.0, size(1.0))?;
            way.SetDuration(TimeSpan { Duration: 2_200_000 })?;
        }
        self.around.StartAnimation(h!("Scale"), &way)
    }

    /// Once, a ring goes out from `from` times its size to `to` times and is no more.
    pub fn ripple(&self, (from, to): (f32, f32), ms: u32) -> Result<()> {
        let comp = self.middle.Compositor()?;
        let (size, seen) = (comp.CreateVector3KeyFrameAnimation()?, comp.CreateScalarKeyFrameAnimation()?);
        let out = comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.16, Y: 0.8 }, Vector2 { X: 0.3, Y: 1.0 })?;
        for (at, v) in [(0.0, from), (1.0, to)] {
            size.InsertKeyFrameWithEasingFunction(at, Vector3 { X: v, Y: v, Z: 1.0 }, &out)?;
        }
        for (at, v) in [(0.0, 0.9), (0.3, 0.7), (1.0, 0.0)] {
            seen.InsertKeyFrame(at, v)?;
        }
        let time = TimeSpan { Duration: i64::from(ms) * 10_000 };
        size.SetDuration(time)?;
        seen.SetDuration(time)?;
        self.out.StartAnimation(h!("Scale"), &size)?;
        self.wave.visual().StartAnimation(h!("Opacity"), &seen)
    }
}
