//! What Windows 7's things are made of over their one colour (docs/WINDOWS7.md): a gradient from top to foot, a dark line
//! around it and a light one inside that. And the two lights of that look: the shadow a sheet of glass throws, and the
//! glow that follows the pointer along a button.
//!
//! All of it is brushes and shapes of the compositor's, tied to the shape of what they are on. Only the shadow's one
//! corner is painted, once, and it is stretched to any size.
use crate::{Painter, Shape, Surface, fill};
use std::cell::Cell;
use windows::Foundation::TimeSpan;
use windows::UI::Color;
use windows::UI::Composition::{CompositionBrush, CompositionColorBrush, CompositionColorGradientStop, CompositionMappingMode, CompositionNineGridBrush, CompositionObject, CompositionPropertySet, CompositionRoundedRectangleGeometry, CompositionSpriteShape, CompositionStretch, Compositor, ContainerVisual, ShapeVisual, SpriteVisual};
use windows::core::{HSTRING, Interface, Result, h};
use windows_numerics::{Vector2, Vector3};

/// Colours from one end of a gradient (0) to the other (1).
pub type Ramp = &'static [(f32, Color)];

/// How a thing is finished, besides its tint. A clear line isn't there.
#[derive(Clone, Copy, Debug)]
pub struct Coat {
    pub ramp: Ramp,
    /// Where the gradient ends, from the top left corner (0, 0) to the other one (1, 1); past it, its last colour goes on.
    pub to: (f32, f32),
    /// Around it, 1 px inside its edge; and 1 px inside that one.
    pub line: Color,
    pub inner: Color,
    /// What lies on it, if it is only a frame of glass.
    pub page: Option<&'static Page>,
}

/// A square sheet inside a frame of glass, with a dark line around it and a light one around that.
#[derive(Clone, Copy, Debug)]
pub struct Page {
    /// So many px at 100 % from the frame's edges; and how high the band at its foot is.
    pub inside: f32,
    pub foot: f32,
    /// From its top to its foot; the band's colour, and the line over it.
    pub ramp: Ramp,
    pub band: [Color; 2],
    pub line: Color,
    pub outer: Color,
}

/// The end of a gradient that goes from the top to the foot, and of one from the left to the right.
pub const DOWN: (f32, f32) = (0.0, 1.0);
pub const ACROSS: (f32, f32) = (1.0, 0.0);

/// A sheet of glass of that kind: over what is behind it, blurred so many px (at 100 %), its tint and its coat; and the
/// shadow it throws.
#[derive(Clone, Copy)]
pub struct Sheet<'a> {
    pub tint: Color,
    pub blur: f32,
    pub coat: &'static Coat,
    pub shade: Option<&'a Shade>,
}

/// That gradient as a brush.
pub(crate) fn pour(comp: &Compositor, ramp: &[(f32, Color)], to: (f32, f32)) -> Result<CompositionBrush> {
    let brush = comp.CreateLinearGradientBrush()?;
    brush.SetStartPoint(Vector2 { X: 0.0, Y: 0.0 })?;
    brush.SetEndPoint(Vector2 { X: to.0, Y: to.1 })?;
    let stops = brush.ColorStops()?;
    ramp.iter().try_for_each(|(at, colour)| stops.Append(&comp.CreateColorGradientStopWithOffsetAndColor(*at, *colour)?))?;
    brush.cast()
}

/// A line `thick` px wide, `inside` px in from the edge of what has the numbers `p`, with corners that run along with its own.
/// (With a line of whole px that is sharp: its middle is half of it further in.)
pub(crate) fn line(comp: &Compositor, p: &CompositionPropertySet, inside: f32, thick: f32, brush: &CompositionColorBrush) -> Result<CompositionSpriteShape> {
    let outline: CompositionRoundedRectangleGeometry = comp.CreateRoundedRectangleGeometry()?;
    let half = inside + thick / 2.0;
    outline.SetOffset(Vector2 { X: half, Y: half })?;
    tie(comp, p, &outline.cast()?, h!("Size"), &format!("Vector2(Max(p.w - {0}, 0), Max(p.h - {0}, 0))", 2.0 * half))?;
    tie(comp, p, &outline.cast()?, h!("CornerRadius"), &format!("Vector2(Max(p.r - {half}, 0), Max(p.r - {half}, 0))"))?;
    let shape = comp.CreateSpriteShapeWithGeometry(&outline)?;
    shape.SetStrokeBrush(brush)?;
    shape.SetStrokeThickness(thick)?;
    Ok(shape)
}

/// `what`'s `property` follows `to`, written with the numbers of `p`.
pub(crate) fn tie(comp: &Compositor, p: &CompositionPropertySet, what: &CompositionObject, property: &HSTRING, to: &str) -> Result<()> {
    let e = comp.CreateExpressionAnimationWithExpression(&HSTRING::from(to))?;
    e.SetReferenceParameter(h!("p"), p)?;
    what.StartAnimation(property, &e)
}

/// A box `inside` px in from the sides and the foot of what has the numbers `p`, filled: from the top, or only its last
/// `high` px.
fn slab(comp: &Compositor, p: &CompositionPropertySet, inside: f32, high: Option<f32>, brush: &CompositionBrush) -> Result<CompositionSpriteShape> {
    let outline = comp.CreateRectangleGeometry()?;
    match high {
        None => {
            outline.SetOffset(Vector2 { X: inside, Y: inside })?;
            tie(comp, p, &outline.cast()?, h!("Size"), &format!("Vector2(Max(p.w - {0}, 0), Max(p.h - {0}, 0))", 2.0 * inside))?;
        }
        Some(high) => {
            tie(comp, p, &outline.cast()?, h!("Offset"), &format!("Vector2({inside}, p.h - {})", inside + high))?;
            tie(comp, p, &outline.cast()?, h!("Size"), &format!("Vector2(Max(p.w - {}, 0), {high})", 2.0 * inside))?;
        }
    }
    let shape = comp.CreateSpriteShapeWithGeometry(&outline)?;
    shape.SetFillBrush(brush)?;
    Ok(shape)
}

impl Coat {
    /// Its two lines, on something with those numbers.
    pub(crate) fn lines(&self, comp: &Compositor, p: &CompositionPropertySet, on: &ShapeVisual) -> Result<()> {
        let all = on.Shapes()?;
        for (inside, colour) in [(0.0, self.line), (1.0, self.inner)].into_iter().filter(|(_, colour)| colour.A > 0) {
            all.Append(&line(comp, p, inside, 1.0, &comp.CreateColorBrushWithColor(colour)?)?)?;
        }
        Ok(())
    }

    /// And the sheet that lies on it, if there is one: what the thing holds goes over that.
    pub(crate) fn sheet(&self, comp: &Compositor, p: &CompositionPropertySet, on: &ShapeVisual, scale: f32) -> Result<()> {
        let Some(page) = self.page else { return Ok(()) };
        let all = on.Shapes()?;
        let plain = |colour: Color| comp.CreateColorBrushWithColor(colour)?.cast::<CompositionBrush>();
        let (inside, foot) = ((page.inside * scale).round(), (page.foot * scale).round());
        all.Append(&line(comp, p, inside - 2.0, 1.0, &comp.CreateColorBrushWithColor(page.outer)?)?)?;
        all.Append(&line(comp, p, inside - 1.0, 1.0, &comp.CreateColorBrushWithColor(page.line)?)?)?;
        all.Append(&slab(comp, p, inside, None, &pour(comp, page.ramp, DOWN)?)?)?;
        if foot > 0.0 {
            let [band, over] = page.band;
            all.Append(&slab(comp, p, inside, Some(foot), &plain(over)?)?)?;
            all.Append(&slab(comp, p, inside, Some(foot - 1.0), &plain(band)?)?)?;
        }
        Ok(())
    }
}

/// The shadow around a sheet of glass, for as many of them as there are: one picture of its corners, hollow in the
/// middle, so that nothing of it is seen through the glass.
pub struct Shade {
    brush: CompositionNineGridBrush,
    /// How far out of the glass it goes, and how much lower than it is, px.
    pub(crate) reach: f32,
    pub(crate) down: f32,
    _corners: Surface,
}

impl Shade {
    /// `reach` px out, as dark at the glass's edge as `dark` (0 to 1), under glass with corners of `round` px.
    pub fn new(painter: &Painter, reach: f32, dark: f32, round: f32) -> Result<Self> {
        let (reach, down) = (reach.round().max(1.0), (reach / 6.0).round());
        let corner = reach + down + round.ceil() + 1.0;
        let side = 2.0 * corner + 1.0;
        let corners = Surface::new(painter, side as u32, side as u32)?;
        // One box in another, each as faint as it takes for all of them to be `dark` at the edge.
        let steps = reach as usize;
        corners.paint(|dc| {
            (0..steps).try_for_each(|n| {
                let part = (n as f32 + 1.0) / steps as f32;
                let (inside, much) = (n as f32, 2.0 * dark * part / steps as f32);
                fill(dc, Shape { x: inside, y: inside, w: side - 2.0 * inside, h: side - 2.0 * inside, r: corner - inside }, Color { A: (much * 255.0).round() as u8, R: 0, G: 0, B: 0 })
            })
        })?;
        let ink = painter.comp.CreateSurfaceBrushWithSurface(&corners.surface)?;
        ink.SetStretch(CompositionStretch::Fill)?;
        let brush = painter.comp.CreateNineGridBrush()?;
        brush.SetInsets(corner)?;
        brush.SetIsCenterHollow(true)?;
        brush.SetSource(&ink)?;
        Ok(Shade { brush, reach, down, _corners: corners })
    }

    /// Its picture, to be cut anew by whoever shows it at another scale; and how much of that is a corner.
    pub(crate) fn ink(&self) -> Result<(CompositionBrush, f32)> {
        Ok((self.brush.Source()?, self.brush.LeftInset()?))
    }

    /// One for a sheet with those numbers, as much seen as `body` is, and as "lift" says of all it can be.
    pub(crate) fn under(&self, comp: &Compositor, p: &CompositionPropertySet, body: &ContainerVisual) -> Result<SpriteVisual> {
        let visual = comp.CreateSpriteVisual()?;
        visual.SetBrush(&self.brush)?;
        tie(comp, p, &visual.cast()?, h!("Offset"), &format!("Vector3(p.x - {0}, p.y - {0} + {1}, 0)", self.reach, self.down))?;
        tie(comp, p, &visual.cast()?, h!("Size"), &format!("Vector2(p.w + {0}, p.h + {0})", 2.0 * self.reach))?;
        let e = comp.CreateExpressionAnimationWithExpression(h!("b.Opacity * p.lift"))?;
        p.InsertScalar(h!("lift"), 1.0)?;
        e.SetReferenceParameter(h!("b"), body)?;
        e.SetReferenceParameter(h!("p"), p)?;
        visual.StartAnimation(h!("Opacity"), &e)?;
        Ok(visual)
    }
}

/// A box with round corners, whole or only its line, painted once and stretched to any size: for what is scaled at every frame. (A
/// [`crate::Plate`] looks the same, but the compositor works its shape out again at every size it is seen at.)
pub struct Stamp {
    comp: Compositor,
    brush: CompositionNineGridBrush,
    _corners: Surface,
}

impl Stamp {
    /// Of that colour with corners of `round` px; with `line`, only so many px along its edge.
    pub fn new(painter: &Painter, round: f32, colour: Color, line: Option<f32>) -> Result<Self> {
        let corner = round.max(line.unwrap_or(0.0)).ceil() + 1.0;
        let side = 2.0 * corner + 1.0;
        let whole = Shape { x: 0.0, y: 0.0, w: side, h: side, r: round };
        let corners = Surface::new(painter, side as u32, side as u32)?;
        corners.paint(|dc| match line {
            Some(px) => crate::paint::ring(dc, whole, colour, px),
            None => fill(dc, whole, colour),
        })?;
        let ink = painter.comp.CreateSurfaceBrushWithSurface(&corners.surface)?;
        ink.SetStretch(CompositionStretch::Fill)?;
        let brush = painter.comp.CreateNineGridBrush()?;
        brush.SetInsets(corner)?;
        brush.SetIsCenterHollow(line.is_some())?;
        brush.SetSource(&ink)?;
        Ok(Stamp { comp: painter.comp.clone(), brush, _corners: corners })
    }

    /// One at `at` in what will hold it.
    pub fn at(&self, at: Shape) -> Result<SpriteVisual> {
        let visual = self.comp.CreateSpriteVisual()?;
        visual.SetBrush(&self.brush)?;
        visual.SetOffset(Vector3 { X: at.x, Y: at.y, Z: 0.0 })?;
        visual.SetSize(Vector2 { X: at.w, Y: at.h })?;
        Ok(visual)
    }
}

/// How bright the glow is from its middle out: how far (0 to 1), how much of white there is in its colour, and how much
/// of it is seen.
const GLOW: [(f32, f32, u8); 4] = [(0.0, 0.85, 235), (0.28, 0.45, 190), (0.62, 0.1, 96), (1.0, 0.0, 0)];

/// The light under the pointer on a button: a glow of one colour that stands on the button's foot, goes along with the
/// pointer and is cut to the button. Nothing is painted for it: the compositor moves it, on a spring.
pub struct Glow {
    comp: Compositor,
    /// The button; what is out of it isn't seen.
    place: ContainerVisual,
    outline: CompositionRoundedRectangleGeometry,
    light: SpriteVisual,
    stops: Vec<CompositionColorGradientStop>,
    wide: Cell<f32>,
    seen: Cell<f32>,
}

impl Glow {
    /// For buttons of `w` x `h` px with corners of `round`; the light is `wide` px across. Out of sight until it is shown.
    pub fn new(painter: &Painter, (w, h): (f32, f32), round: f32, wide: f32) -> Result<Self> {
        let comp = painter.comp.clone();
        let place = comp.CreateContainerVisual()?;
        place.SetSize(Vector2 { X: w, Y: h })?;
        let outline = comp.CreateRoundedRectangleGeometry()?;
        outline.SetSize(Vector2 { X: w, Y: h })?;
        outline.SetCornerRadius(Vector2 { X: round, Y: round })?;
        place.SetClip(&comp.CreateGeometricClipWithGeometry(&outline)?)?;
        place.SetOpacity(0.0)?;
        let brush = comp.CreateRadialGradientBrush()?;
        brush.SetMappingMode(CompositionMappingMode::Relative)?;
        brush.SetEllipseCenter(Vector2 { X: 0.5, Y: 1.0 })?;
        brush.SetEllipseRadius(Vector2 { X: 0.5, Y: 1.0 })?;
        let stops = GLOW.iter().map(|(at, ..)| comp.CreateColorGradientStopWithOffsetAndColor(*at, Color::default())).collect::<Result<Vec<_>>>()?;
        stops.iter().try_for_each(|stop| brush.ColorStops()?.Append(stop))?;
        let light = comp.CreateSpriteVisual()?;
        light.SetSize(Vector2 { X: wide, Y: h })?;
        light.SetBrush(&brush)?;
        place.Children()?.InsertAtTop(&light)?;
        Ok(Glow { comp, place, outline, light, stops, wide: Cell::new(wide), seen: Cell::new(0.0) })
    }

    /// For buttons of that size from now on, with a light `wide` px across: for one that is out of sight, as [`Glow::put`].
    pub fn fit(&self, (w, h): (f32, f32), wide: f32) -> Result<()> {
        self.wide.set(wide);
        self.place.SetSize(Vector2 { X: w, Y: h })?;
        self.outline.SetSize(Vector2 { X: w, Y: h })?;
        self.light.SetSize(Vector2 { X: wide, Y: h })
    }

    pub fn visual(&self) -> &ContainerVisual {
        &self.place
    }

    /// Be on the button whose corner is at `x`, `y`, in that colour, with the pointer `on` px from its left: at once, for
    /// one that is out of sight.
    pub fn put(&self, (x, y): (f32, f32), on: f32, tint: Color) -> Result<()> {
        self.place.SetOffset(Vector3 { X: x, Y: y, Z: 0.0 })?;
        for (stop, (_, white, alpha)) in self.stops.iter().zip(GLOW) {
            let mixed = |v: u8| (v as f32 + (255.0 - v as f32) * white).round() as u8;
            stop.SetColor(Color { A: alpha, R: mixed(tint.R), G: mixed(tint.G), B: mixed(tint.B) })?;
        }
        // (An animation of one value, and not the value alone: see `rest`.)
        let still = self.comp.CreateScalarKeyFrameAnimation()?;
        still.InsertKeyFrame(1.0, on - self.wide.get() / 2.0)?;
        still.SetDuration(TimeSpan { Duration: 10_000 })?;
        self.light.StartAnimation(h!("Offset.X"), &still)
    }

    /// The pointer is `on` px from the button's left: the light goes there.
    pub fn follow(&self, on: f32) -> Result<()> {
        let spring = crate::sprung(&self.comp, None, on - self.wide.get() / 2.0, (1.0, 0.025))?;
        self.light.StartAnimation(h!("Offset.X"), &spring)
    }

    /// Be over all else that is held where it is: what came there after it is under it.
    pub fn raise(&self) -> Result<()> {
        let all = self.place.Parent()?.Children()?;
        all.Remove(&self.place)?;
        all.InsertAtTop(&self.place)
    }

    /// Have `opacity` in `ms`; asked for the same again it does nothing.
    pub fn show(&self, opacity: f32, ms: i64) -> Result<()> {
        if self.seen.replace(opacity) == opacity {
            return Ok(());
        }
        let fade = self.comp.CreateScalarKeyFrameAnimation()?;
        fade.InsertKeyFrame(1.0, opacity)?;
        fade.SetDuration(TimeSpan { Duration: ms * 10_000 })?;
        self.place.StartAnimation(h!("Opacity"), &fade)
    }
}

impl Drop for Glow {
    fn drop(&mut self) {
        crate::let_go(&self.place);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Glass, Plate, Rise, Screen, shot};

    const fn ink(a: u8, r: u8, g: u8, b: u8) -> Color {
        Color { A: a, R: r, G: g, B: b }
    }

    const COAT: Coat = Coat { ramp: &[(0.0, ink(255, 255, 0, 0)), (1.0, ink(255, 0, 0, 255))], to: DOWN, line: ink(255, 0, 0, 0), inner: ink(255, 255, 255, 255), page: None };

    /// A white monitor that isn't there, 200 x 100 px.
    fn white(engine: &Engine) -> Result<Screen> {
        let screen = Screen::unseen(engine, 200, 100, 1.0)?;
        let wall = engine.comp.CreateSpriteVisual()?;
        wall.SetSize(Vector2 { X: 200.0, Y: 100.0 })?;
        wall.SetBrush(&engine.comp.CreateColorBrushWithColor(ink(255, 255, 255, 255))?)?;
        screen.under(&wall)?;
        Ok(screen)
    }

    /// Red on top, blue at the foot, a black line and a white one in it; and around the sheet it is a little darker.
    #[test]
    fn a_coated_sheet_has_its_gradient_its_lines_and_its_shadow() -> Result<()> {
        let engine = Engine::new()?;
        let (painter, screen) = (Painter::new(&engine)?, white(&engine)?);
        let shade = Shade::new(&painter, 12.0, 0.5, 6.0)?;
        let sheet = Sheet { tint: ink(0, 0, 0, 0), blur: 4.0, coat: &COAT, shade: Some(&shade) };
        let at = |x: f32| Shape { x, y: 30.0, w: 60.0, h: 40.0, r: 6.0 };
        let glass = Glass::coated(&engine, &screen, at(20.0), sheet)?;
        glass.go(Shape { h: 50.0, ..at(20.0) })?;
        let rise = Rise::coated(&painter, &screen, at(120.0), sheet)?;
        rise.come(0.0)?;
        let seen = shot(&screen, 700)?;
        for (x, h) in [(50, 50), (150, 40)] {
            assert_eq!([seen.at(x, 30), seen.at(x, 31), seen.at(x, 30 + h - 1)], [[0, 0, 0, 255], [255, 255, 255, 255], [0, 0, 0, 255]], "{x}: the lines");
            assert!(seen.at(x, 33)[2] > 220 && seen.at(x, 30 + h - 4)[0] > 220, "{x}: the gradient");
            let under = seen.at(x, 30 + h + 1)[0];
            assert!((120..230).contains(&under) && seen.at(x, 30 + h + 9)[0] > under, "{x}: the shadow is {under}");
        }
        assert_eq!(seen.at(4, 4), [255; 4]);
        Ok(())
    }

    /// The sheet in a frame goes with it, as big as it gets, and the band stays at its foot.
    #[test]
    fn a_page_lies_in_its_frame() -> Result<()> {
        const PAGE: Page = Page { inside: 8.0, foot: 10.0, ramp: &[(0.0, ink(255, 0, 255, 0)), (1.0, ink(255, 0, 255, 0))], band: [ink(255, 0, 0, 255), ink(255, 255, 0, 0)], line: ink(255, 0, 0, 0), outer: ink(255, 255, 255, 255) };
        const FRAME: Coat = Coat { page: Some(&PAGE), ..COAT };
        let engine = Engine::new()?;
        let screen = white(&engine)?;
        let glass = Glass::coated(&engine, &screen, Shape { x: 20.0, y: 20.0, w: 60.0, h: 40.0, r: 6.0 }, Sheet { tint: ink(0, 0, 0, 0), blur: 4.0, coat: &FRAME, shade: None })?;
        glass.go(Shape { x: 20.0, y: 20.0, w: 100.0, h: 60.0, r: 6.0 })?;
        let seen = shot(&screen, 700)?;
        assert_eq!([26, 27, 28, 61].map(|y| seen.at(60, y)), [[255; 4], [0, 0, 0, 255], [0, 255, 0, 255], [0, 255, 0, 255]]);
        assert_eq!([62, 63, 71, 72].map(|y| seen.at(60, y)), [[0, 0, 255, 255], [255, 0, 0, 255], [255, 0, 0, 255], [0, 0, 0, 255]]);
        assert_eq!([seen.at(111, 40), seen.at(112, 40)], [[0, 255, 0, 255], [0, 0, 0, 255]]);
        Ok(())
    }

    /// The glow is on its button and nowhere else, and goes where the pointer does.
    #[test]
    fn a_glow_stays_in_its_button_and_follows() -> Result<()> {
        let engine = Engine::new()?;
        let (painter, screen) = (Painter::new(&engine)?, white(&engine)?);
        let glow = Glow::new(&painter, (60.0, 40.0), 3.0, 80.0)?;
        screen.over(glow.visual())?;
        glow.put((20.0, 30.0), 10.0, ink(255, 200, 0, 0))?;
        glow.show(1.0, 1)?;
        let green = |seen: &crate::Shot, x: i32| seen.at(x, 60)[1];
        let before = shot(&screen, 150)?;
        assert!(green(&before, 34) + 40 < green(&before, 76), "it is at the left: {} {}", green(&before, 34), green(&before, 76));
        assert_eq!([green(&before, 18), green(&before, 81)], [255; 2]);
        glow.follow(50.0)?;
        let after = shot(&screen, 500)?;
        assert!(green(&after, 76) + 40 < green(&after, 24), "and now at the right");
        Ok(())
    }

    #[test]
    fn a_plate_of_a_coat_makes_others_like_it() -> Result<()> {
        let engine = Engine::new()?;
        let (painter, screen) = (Painter::new(&engine)?, white(&engine)?);
        let at = Shape { x: 10.0, y: 10.0, w: 50.0, h: 40.0, r: 3.0 };
        let one = Plate::new(&painter, at, Color::default())?.coated(&COAT)?;
        let two = one.another(Shape { x: 100.0, ..at })?;
        screen.over(one.visual())?;
        screen.over(two.visual())?;
        let seen = shot(&screen, 150)?;
        assert_eq!(seen.at(30, 30), seen.at(120, 30));
        assert_eq!(seen.at(30, 10), [0, 0, 0, 255]);
        Ok(())
    }
}
