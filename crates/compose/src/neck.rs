//! The water between a bar and what comes off it, or goes back to it (`lumbak_core::drop`): two pieces of one colour, whose
//! outlines the compositor takes from one to the next by itself; and the stain it leaves in the bar's own glass, where it
//! melts into it. All of it is told once, when it begins.
use crate::{Glass, Painter, Screen};
use lumbak_core::drop::{Drop as Water, Point, SIDES};
use windows::Foundation::TimeSpan;
use windows::Graphics::{IGeometrySource2D, IGeometrySource2D_Impl};
use windows::UI::Color;
use windows::UI::Composition::{CompositionMappingMode, CompositionPath, ShapeVisual, SpriteVisual};
use windows::Win32::Foundation::E_NOTIMPL;
use windows::Win32::Graphics::Direct2D::Common::{D2D1_BEZIER_SEGMENT, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN};
use windows::Win32::Graphics::Direct2D::{D2D1_FACTORY_TYPE_MULTI_THREADED, D2D1CreateFactory, ID2D1Factory, ID2D1Geometry};
use windows::Win32::System::WinRT::Graphics::Direct2D::{IGeometrySource2DInterop, IGeometrySource2DInterop_Impl};
use windows::core::{HSTRING, Ref, Result, h, implement};
use windows_numerics::{Vector2, Vector3};

/// How many outlines it is told, all of its time: what is between two of them, the compositor knows.
const FRAMES: usize = 40;

/// A shape of Direct2D's, as the compositor asks for it.
#[implement(IGeometrySource2D, IGeometrySource2DInterop)]
struct Outline(ID2D1Geometry);

impl IGeometrySource2D_Impl for Outline_Impl {}

impl IGeometrySource2DInterop_Impl for Outline_Impl {
    fn GetGeometry(&self) -> Result<ID2D1Geometry> {
        Ok(self.0.clone())
    }

    fn TryGetGeometryUsingFactory(&self, _: Ref<ID2D1Factory>) -> Result<ID2D1Geometry> {
        Err(E_NOTIMPL.into())
    }
}

/// Lines of curves through `points`, each closed or not.
pub(crate) fn path(factory: &ID2D1Factory, lines: &[&[Vector2]], closed: bool) -> Result<CompositionPath> {
    unsafe {
        let path = factory.CreatePathGeometry()?;
        let pen = path.Open()?;
        for points in lines {
            pen.BeginFigure(points[0], if closed { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
            for [a, b, c] in points[1..].as_chunks::<3>().0 {
                pen.AddBezier(&D2D1_BEZIER_SEGMENT { point1: *a, point2: *b, point3: *c });
            }
            pen.EndFigure(if closed { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
        }
        pen.Close()?;
        CompositionPath::Create(&IGeometrySource2D::from(Outline(path.into())))
    }
}

pub struct Neck {
    /// The bar's side of it, and the other's.
    sides: [ShapeVisual; 2],
}

impl Neck {
    /// All of that drop, from now on, over all there is on `screen`: `at` says where a point of it is there. Of that colour,
    /// and with `rim` along its sides as the glasses at both of its ends have around them. `leaves` is what goes off, or comes
    /// back, already told to: its side of the water is on it wherever it is. Drop it when it is over.
    pub fn new(painter: &Painter, screen: &Screen, drop: &Water, at: impl Fn(Point) -> (f32, f32), leaves: &Glass, colour: Color, rim: Color) -> Result<Self> {
        let comp = &painter.comp;
        let put = |p: Point| Vector2 { X: at(p).0, Y: at(p).1 };
        let (last, to) = (drop.gap(f32::MAX), leaves.to());
        let factory: ID2D1Factory = unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_MULTI_THREADED, None)? };
        let (even, long) = (comp.CreateLinearEasingFunction()?, TimeSpan { Duration: (drop.lasts() * 1e7) as i64 });
        let side = |n: usize| -> Result<ShapeVisual> {
            // (Its own is told from its foot, as if that were where it will be.)
            let frames = drop.frames(FRAMES).map(|(part, pieces)| {
                let by = if n == 0 { 0.0 } else { last - drop.gap(part * drop.lasts()).max(0.0) };
                (part, pieces[n].map(|(along, off)| put((along, off + by))))
            });
            let frames: Vec<(f32, [Vector2; 16])> = frames.collect();
            // (No bigger than it gets: what a visual of shapes covers is drawn again at every frame.)
            let points = || frames.iter().flat_map(|(_, piece)| piece);
            let (x, y) = (points().fold(f32::MAX, |v, p| v.min(p.X)).floor() - 2.0, points().fold(f32::MAX, |v, p| v.min(p.Y)).floor() - 2.0);
            let (right, foot) = (points().fold(f32::MIN, |v, p| v.max(p.X)) + 2.0, points().fold(f32::MIN, |v, p| v.max(p.Y)) + 2.0);
            let [all, light] = [comp.CreateShapeVisual()?, comp.CreateShapeVisual()?];
            [&all, &light].into_iter().try_for_each(|shapes| shapes.SetSize(Vector2 { X: (right - x).ceil(), Y: (foot - y).ceil() }))?;
            if n == 0 {
                all.SetOffset(Vector3 { X: x, Y: y, Z: 0.0 })?;
            } else {
                let e = comp.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("Vector3(p.x + ({}), p.y + ({}), 0)", x - to.x, y - to.y)))?;
                e.SetReferenceParameter(h!("p"), leaves.props())?;
                all.StartAnimation(h!("Offset"), &e)?;
            }
            all.Children()?.InsertAtTop(&light)?;
            // The water, and then the light along its sides.
            for closed in [true, false] {
                let geometry = comp.CreatePathGeometry()?;
                let goes = comp.CreatePathKeyFrameAnimation()?;
                for (part, piece) in &frames {
                    let piece = piece.map(|p| Vector2 { X: p.X - x, Y: p.Y - y });
                    let outline = if closed { path(&factory, &[&piece], true)? } else { path(&factory, &SIDES.map(|side| &piece[side]), false)? };
                    if *part == 0.0 {
                        geometry.SetPath(&outline)?;
                    }
                    goes.InsertKeyFrameWithEasingFunction(*part, &outline, &even)?;
                }
                goes.SetDuration(long)?;
                geometry.StartAnimation(h!("Path"), &goes)?;
                let shape = comp.CreateSpriteShapeWithGeometry(&geometry)?;
                if closed {
                    shape.SetFillBrush(&comp.CreateColorBrushWithColor(colour)?)?;
                } else {
                    shape.SetStrokeBrush(&comp.CreateColorBrushWithColor(rim)?)?;
                    shape.SetStrokeThickness(1.0)?;
                }
                if closed { &all } else { &light }.Shapes()?.Append(&shape)?;
            }
            // (Of what is flat there is still a line.)
            let shines = comp.CreateScalarKeyFrameAnimation()?;
            [(0.0, 0.0), (0.06, 1.0), (0.8, 1.0), (1.0, 0.0)].into_iter().try_for_each(|(part, much)| shines.InsertKeyFrame(part, much))?;
            shines.SetDuration(long)?;
            light.StartAnimation(h!("Opacity"), &shines)?;
            screen.over(&all)?;
            Ok(all)
        };
        Ok(Neck { sides: [side(0)?, side(1)?] })
    }
}

impl std::ops::Drop for Neck {
    fn drop(&mut self) {
        for side in &self.sides {
            if let Ok(p) = side.Parent() {
                _ = p.Children().and_then(|c| c.Remove(side));
            }
        }
    }
}

/// Water in a glass: a round of one colour, thick in its middle, that clears away; or that comes, as what falls in it is
/// taken in.
pub struct Stain {
    visual: SpriteVisual,
}

impl Stain {
    /// In `glass`, over what it holds, with its middle at `at` and its radii `size`, both px from the glass's corner. How much
    /// is seen of it at each part (0 to 1) of so many seconds.
    pub fn new(painter: &Painter, glass: &Glass, at: (f32, f32), size: (f32, f32), colour: Color, seen: &[(f32, f32)], lasts: f32) -> Result<Self> {
        let (comp, visual) = (&painter.comp, painter.comp.CreateSpriteVisual()?);
        let brush = comp.CreateRadialGradientBrush()?;
        brush.SetMappingMode(CompositionMappingMode::Relative)?;
        for (place, much) in [(0.0, 1.0), (0.45, 0.94), (0.72, 0.5), (1.0, 0.0)] {
            let part = Color { A: (f32::from(colour.A) * much) as u8, ..colour };
            brush.ColorStops()?.Append(&comp.CreateColorGradientStopWithOffsetAndColor(place, part)?)?;
        }
        visual.SetBrush(&brush)?;
        visual.SetSize(Vector2 { X: 2.0 * size.0, Y: 2.0 * size.1 })?;
        visual.SetOffset(Vector3 { X: at.0 - size.0, Y: at.1 - size.1, Z: 0.0 })?;
        let goes = comp.CreateScalarKeyFrameAnimation()?;
        seen.iter().try_for_each(|(part, much)| goes.InsertKeyFrame(*part, *much))?;
        goes.SetDuration(TimeSpan { Duration: (lasts * 1e7) as i64 })?;
        visual.StartAnimation(h!("Opacity"), &goes)?;
        glass.hold(&visual)?;
        Ok(Stain { visual })
    }
}

impl std::ops::Drop for Stain {
    fn drop(&mut self) {
        if let Ok(p) = self.visual.Parent() {
            _ = p.Children().and_then(|c| c.Remove(&self.visual));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Shape, Swing, shot};

    const fn ink(r: u8, g: u8, b: u8) -> Color {
        Color { A: 255, R: r, G: g, B: b }
    }

    /// Off a face at 100 px of a screen: its water is there while it is one, gone when all is over, and where it was told to
    /// be; and the light is on its sides.
    #[test]
    fn its_water_comes_and_goes_by_itself() -> Result<()> {
        let engine = Engine::new()?;
        let (painter, screen) = (Painter::new(&engine)?, Screen::unseen(&engine, 300, 140, 1.0)?);
        // (Slow, for a picture of a moment of it. A longer one waits for all to be still.)
        let of = |slow: f32| -> Result<(Neck, Glass)> {
            let drop = Water::new(true, (-36.0, 44.0), (200.0, 18.0), 1.0, slow);
            // (A box of nothing, with its foot where the other's is.)
            let at = |gap: f32| Shape { x: 50.0, y: 90.0 - gap, w: 200.0, h: 10.0, r: 0.0 };
            let glass = Glass::bare(&engine, &screen, at(-36.0))?;
            glass.go_as(at(44.0), Swing::like(drop.swing()))?;
            Ok((Neck::new(&painter, &screen, &drop, |(along, off)| (150.0 + along, 100.0 - off), &glass, ink(200, 0, 0), ink(0, 255, 0))?, glass))
        };
        let neck = of(3.0)?;
        let seen = shot(&screen, 500)?;
        assert_eq!([seen.at(150, 80), seen.at(20, 80), seen.at(150, 130)], [[0, 0, 200, 255], [0; 4], [0; 4]]);
        assert!((60..150).any(|x| seen.at(x, 80)[1] > 60), "its side");
        std::mem::drop(neck);
        assert_eq!(shot(&screen, 100)?.at(150, 80), [0; 4]);
        let _neck = of(0.2)?;
        assert!(shot(&screen, 600)?.px.iter().all(|px| *px == [0; 4]), "nothing is left of it");
        Ok(())
    }
}
