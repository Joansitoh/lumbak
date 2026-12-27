//! A mote: a picture painted once that is taken anywhere at any size, around its own middle, on springs. An icon that
//! leaves one bar for another, a light that opens. (What stays as big as it is painted is a [`Surface`] alone.)
use crate::{Context, Painter, Surface, Swing};
use std::cell::Cell;
use windows::Foundation::{IReference, PropertyValue, TimeSpan};
use windows::UI::Composition::SpriteVisual;
use windows::core::{Interface, Result, h};
use windows_numerics::{Vector2, Vector3};

pub struct Mote {
    surface: Surface,
    to: Cell<Berth>,
}

/// Where a mote is: its middle, and how wide and how high it is seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Berth {
    pub mid: (f32, f32),
    pub size: (f32, f32),
}

impl Berth {
    pub fn square(mid: (f32, f32), side: f32) -> Self {
        Berth { mid, size: (side, side) }
    }
}

impl Mote {
    /// Of `w` x `h` px as it is painted (the most it will be seen at, for it to be sharp), at `at`.
    pub fn new(painter: &Painter, (w, h): (f32, f32), at: Berth, draw: impl FnOnce(&Context) -> Result<()>) -> Result<Self> {
        let surface = Surface::new(painter, w as u32, h as u32)?;
        surface.paint(draw)?;
        let (w, h) = surface.size();
        surface.visual().SetCenterPoint(Vector3 { X: w as f32 / 2.0, Y: h as f32 / 2.0, Z: 0.0 })?;
        let mote = Mote { surface, to: Cell::new(at) };
        let [x, y, wide, high] = mote.numbers(at);
        mote.visual().SetOffset(Vector3 { X: x, Y: y, Z: 0.0 })?;
        mote.visual().SetScale(Vector3 { X: wide, Y: high, Z: 1.0 })?;
        Ok(mote)
    }

    pub fn visual(&self) -> &SpriteVisual {
        self.surface.visual()
    }

    /// Where it is going.
    pub fn to(&self) -> Berth {
        self.to.get()
    }

    /// Its corner and its scale there. (The corner in whole px: at rest, as big as it was painted, it is sharp.)
    fn numbers(&self, at: Berth) -> [f32; 4] {
        let (w, h) = self.surface.size();
        [(at.mid.0 - w as f32 / 2.0).round(), (at.mid.1 - h as f32 / 2.0).round(), at.size.0 / w as f32, at.size.1 / h as f32]
    }

    /// Go there as `swing` says, from wherever it is.
    pub fn go(&self, to: Berth, swing: Swing) -> Result<()> {
        let was = self.numbers(self.to.replace(to));
        let comp = self.visual().Compositor()?;
        for ((name, end), before) in [h!("Offset.X"), h!("Offset.Y"), h!("Scale.X"), h!("Scale.Y")].into_iter().zip(self.numbers(to)).zip(was) {
            if end == before {
                continue;
            }
            let (damping, period) = swing.feel();
            let spring = comp.CreateSpringScalarAnimation()?;
            spring.SetFinalValue(&PropertyValue::CreateSingle(end)?.cast::<IReference<f32>>()?)?;
            spring.SetDampingRatio(damping)?;
            spring.SetPeriod(TimeSpan { Duration: (period * 1e7) as i64 })?;
            self.visual().StartAnimation(name, &spring)?;
        }
        Ok(())
    }

    /// Bend the path of a spring without changing either end. The next arc takes over mid-flight.
    pub fn arc(&self, by: f32, ms: u32) -> Result<()> {
        let comp = self.visual().Compositor()?;
        let path = comp.CreateScalarKeyFrameAnimation()?;
        let up = comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.26, Y: 0.74 }, Vector2 { X: 0.52, Y: 1.0 })?;
        let down = comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.46, Y: 0.0 }, Vector2 { X: 0.58, Y: 1.0 })?;
        path.InsertKeyFrameWithEasingFunction(0.38, by, &up)?;
        path.InsertKeyFrameWithEasingFunction(1.0, 0.0, &down)?;
        path.SetDuration(TimeSpan { Duration: i64::from(ms) * 10_000 })?;
        self.visual().StartAnimation(h!("TransformMatrix._42"), &path)
    }

    /// Be seen in full all of a sudden, and go out slowly: a flash, `ms` in all.
    pub fn flash(&self, ms: u32) -> Result<()> {
        let comp = self.visual().Compositor()?;
        let fade = comp.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(0.0, 0.0)?;
        fade.InsertKeyFrame(0.08, 1.0)?;
        fade.InsertKeyFrameWithEasingFunction(1.0, 0.0, &comp.CreateCubicBezierEasingFunction(Vector2 { X: 0.33, Y: 1.0 }, Vector2 { X: 0.68, Y: 1.0 })?)?;
        fade.SetDuration(TimeSpan { Duration: i64::from(ms) * 10_000 })?;
        self.visual().StartAnimation(h!("Opacity"), &fade)
    }

    /// Have `opacity` (0 to 1) in `ms`.
    pub fn show(&self, opacity: f32, ms: u32) -> Result<()> {
        let fade = self.visual().Compositor()?.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, opacity)?;
        fade.SetDuration(TimeSpan { Duration: i64::from(ms.max(1)) * 10_000 })?;
        self.visual().StartAnimation(h!("Opacity"), &fade)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, fill, Shape, shot::seen};
    use windows::UI::Color;

    /// It is where it was put, and then where it went, four times as big around its new middle.
    #[test]
    fn a_mote_goes_there_and_grows_around_its_middle() -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let all = engine.comp.CreateContainerVisual()?;
        all.SetSize(Vector2 { X: 200.0, Y: 100.0 })?;
        let red = Color { A: 255, R: 255, G: 0, B: 0 };
        let mote = Mote::new(&painter, (20.0, 20.0), Berth::square((30.0, 50.0), 20.0), |dc| fill(dc, Shape { x: 0.0, y: 0.0, w: 20.0, h: 20.0, r: 0.0 }, red))?;
        all.Children()?.InsertAtTop(mote.visual())?;
        let is_red = |x, y, ms| Ok::<_, windows::core::Error>(seen(&all, 200, 100, ms)?.at(x, y)[2] > 200);
        assert!(is_red(30, 50, 30)? && !is_red(120, 50, 30)?);
        mote.go(Berth::square((120.0, 50.0), 80.0), Swing::grows())?;
        let there = seen(&all, 200, 100, 700)?;
        assert_eq!([(120, 50), (85, 15), (155, 85), (30, 50), (75, 50)].map(|(x, y)| there.at(x, y)[2] > 200), [true, true, true, false, false]);
        mote.show(0.0, 60)?;
        assert!(!is_red(120, 50, 300)?);
        Ok(())
    }
}
