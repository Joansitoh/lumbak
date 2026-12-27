//! The liquid look of one glass, by the compositor alone: what is behind it (behind.rs), blurred, seen through rings one inside
//! the other that each shrink it a bit differently, and light on its edge.
//!
//! What is behind is drawn once for each surface that shows it, and once more for each brush with a place of its own: so there is
//! one surface as big as the glass, one brush of it that all the rings share, and the map of each ring is told inside its effect.
//! Everything is tied by expressions to the numbers of the glass, as the rest of it is: nothing of ours runs while it moves.
use crate::effect;
use crate::glass::Shape;
use windows::UI::Color;
use windows::UI::Composition::*;
use windows::core::{HSTRING, Interface, Result, h};
use windows_numerics::{Vector2, Vector3};

/// From the rim to where the glass is flat. Fewer are seen as steps in a thin line that goes under a pill.
const RINGS: usize = 14;
/// The blur's deviation on a pill and on a panel, px at 100 %.
const BLUR: (f32, f32) = (3.2, 9.6);
/// How far out of the glass what is behind still colours it, px at 100 %.
pub(crate) const NEAR: f32 = 20.0;
/// The surfaces grow by so many px at once: a new size is a new surface.
const STEP: f32 = 64.0;

/// What all the glasses of a monitor are bent with.
pub(crate) struct Tools {
    pub soft: CompositionEffectFactory,
    pub bent: CompositionEffectFactory,
    pub lit: CompositionEffectFactory,
}

impl Tools {
    pub fn new(comp: &Compositor) -> Result<Self> {
        Ok(Tools { soft: effect::frost(comp)?, bent: effect::bent(comp)?, lit: effect::lit(comp)? })
    }
}

/// What the numbers in an expression are of: "p" the glass, "s" the row it slides in, "w" the two pills that run together in it.
pub(crate) struct Of<'a> {
    pub p: &'a CompositionPropertySet,
    pub slide: Option<&'a CompositionPropertySet>,
    pub water: Option<&'a CompositionPropertySet>,
    /// Its row goes up and down.
    pub stands: bool,
    pub scale: f32,
}

pub(crate) struct Bend {
    /// The rings, under the tint; and the light, over it.
    pub glass: ContainerVisual,
    pub light: SpriteVisual,
    /// Where the light is: as much of it as there is white.
    shine: ShapeVisual,
    lit: CompositionVisualSurface,
    behind: CompositionVisualSurface,
    soft: SpriteVisual,
    blurred: CompositionVisualSurface,
    near: f32,
    /// What the expressions count with: let go, it would stand still.
    _numbers: CompositionPropertySet,
    size: std::cell::Cell<(f32, f32)>,
}

/// `v` as big as the surfaces are made for it.
fn step(v: f32) -> f32 {
    (v / STEP).ceil().max(1.0) * STEP
}

/// Of ring `n`: where its middle is, from the rim (0) to where the glass is flat (1), and how much of all the way in it looks. The
/// edge is a quarter of a circle: flat where it meets the middle, steep at the rim.
fn ring(n: usize) -> (f32, f32) {
    let at = n as f32 / RINGS as f32;
    let t = 1.0 - (at + 0.5 / RINGS as f32);
    (at, if n == RINGS { 0.0 } else { 1.0 - (1.0 - t * t).sqrt() })
}

fn surface(comp: &Compositor, of: &Visual) -> Result<(CompositionVisualSurface, CompositionSurfaceBrush)> {
    let surface = comp.CreateVisualSurface()?;
    surface.SetSourceVisual(of)?;
    let brush = comp.CreateSurfaceBrushWithSurface(&surface)?;
    brush.SetStretch(CompositionStretch::None)?;
    brush.SetHorizontalAlignmentRatio(0.0)?;
    brush.SetVerticalAlignmentRatio(0.0)?;
    Ok((surface, brush))
}

impl Bend {
    /// Of `source`, px for px the monitor, through the glass with those numbers.
    pub fn new(comp: &Compositor, tools: &Tools, source: &Visual, of: &Of) -> Result<Self> {
        let q = comp.CreatePropertySet()?;
        let tie = |what: &CompositionObject, property: &str, to: &str| -> Result<()> {
            let e = comp.CreateExpressionAnimationWithExpression(&HSTRING::from(to))?;
            for (name, set) in [("p", Some(of.p)), ("q", Some(&q)), ("s", of.slide), ("w", of.water)] {
                set.map_or(Ok(()), |set| e.SetReferenceParameter(&HSTRING::from(name), set))?;
            }
            what.StartAnimation(&HSTRING::from(property), &e)
        };
        let number = |name: &str, to: &str| -> Result<()> {
            q.InsertScalar(&HSTRING::from(name), 0.0)?;
            tie(&q.cast()?, name, to)
        };
        // Told along the row and across it.
        let two = |along: &str, across: &str| if of.stands { format!("Vector2({across}, {along})") } else { format!("Vector2({along}, {across})") };
        let (long, high) = if of.stands { ("p.h", "p.w") } else { ("p.w", "p.h") };

        // How big it is, 0 a pill and 1 a panel: a big one is thicker, so it bends and blurs more. How wide its edge is and how far
        // in the rim looks. And how long each end is: rounder than the glass, so that a square corner doesn't fold the picture.
        let (s, least) = (of.scale, "Min(p.w, p.h)");
        let part = format!("Clamp(({least} - {}) / {}, 0, 1)", 48.0 * s, 192.0 * s);
        number("big", &format!("{part} * {part} * (3 - 2 * {part})"))?;
        number("band", &format!("Min(0.4 * {least}, {} + {} * q.big)", 16.0 * s, 10.0 * s))?;
        number("bend", &format!("Min(0.55 * {least}, {} + {} * q.big)", 22.0 * s, 22.0 * s))?;
        number("round", &format!("Min(p.r, {least} / 2)"))?;
        number("end", &format!("Floor(Min(Max(q.round * 1.5, 0.36 * {least}), {least} / 2))"))?;

        // What is behind and as far around as the blur reaches, blurred; and of that, only the glass.
        let near = (NEAR * s).ceil();
        let (behind, sharp) = surface(comp, source)?;
        let (x, y) = match of.slide {
            Some(_) if of.stands => ("p.x", "p.y - s.s"),
            Some(_) => ("p.x - s.s", "p.y"),
            None => ("p.x", "p.y"),
        };
        tie(&behind.cast()?, "SourceOffset", &format!("Vector2({x} - {near}, {y} - {near})"))?;
        let soft = comp.CreateSpriteVisual()?;
        let frost = tools.soft.CreateBrush()?;
        frost.SetSourceParameter(h!("what"), &sharp)?;
        tie(&frost.cast()?, "Blur.BlurAmount", &format!("{} + {} * q.big", BLUR.0 * s, (BLUR.1 - BLUR.0) * s))?;
        soft.SetBrush(&frost)?;
        let (blurred, shown) = surface(comp, &soft.cast()?)?;
        blurred.SetSourceOffset(Vector2 { X: near, Y: near })?;

        // Two pills that run together are two of these, each as far as where they meet; any other glass is one, all of it.
        let whole = Vector2 { X: 1.0, Y: 1.0 };
        let glass = comp.CreateContainerVisual()?;
        glass.SetRelativeSizeAdjustment(whole)?;
        let pills: &[[&str; 4]] = if of.water.is_some() { &[["w.a", "w.b", "0", "w.mid"], ["w.c", "w.d", "w.mid", long]] } else { &[["0", long, "0", long]] };
        let (first, last) = if of.stands { ("TopInset", "BottomInset") } else { ("LeftInset", "RightInset") };
        let cut = |on: &ContainerVisual, from: &str, to: &str| -> Result<()> {
            let clip = comp.CreateInsetClip()?;
            tie(&clip.cast()?, first, from)?;
            tie(&clip.cast()?, last, &format!("{long} - ({to})"))?;
            on.SetClip(&clip)
        };
        for [from, to, starts, ends] in pills {
            // Its two ends are bent all around and what is between them only across: a line that goes under it stays straight.
            let (one, other) = (format!("({from} + q.end)"), format!("({to} - q.end)"));
            let sides = [(Some(&one), *starts, one.as_str()), (None, &one, &other), (Some(&other), &other, *ends)];
            let mut columns = Vec::new();
            for (around, starts, ends) in sides {
                let column = comp.CreateContainerVisual()?;
                column.SetRelativeSizeAdjustment(whole)?;
                cut(&column, starts, ends)?;
                glass.Children()?.InsertAtTop(&column)?;
                columns.push((around, column));
            }
            for n in 0..=RINGS {
                let ((at, looks), name) = (ring(n), format!("{n}"));
                // How much bigger a px gets going out from the middle, across; and from the middle of an end, along.
                let bigger = |half: &str| format!("1 / Max(1 - {looks} * q.bend / Max({half} - {at} * q.band, 1), 0.05)");
                if *from == pills[0][0] {
                    number(&format!("u{name}"), &bigger("q.end"))?;
                    number(&format!("v{name}"), &bigger(&format!("{high} / 2")))?;
                }
                let outline = comp.CreateRoundedRectangleGeometry()?;
                let inside = format!("{at} * q.band");
                tie(&outline.cast()?, "Offset", &two(&format!("{from} + {inside}"), &inside))?;
                tie(&outline.cast()?, "Size", &two(&format!("Max({to} - {from} - 2 * {inside}, 0)"), &format!("Max({high} - 2 * {inside}, 0)")))?;
                tie(&outline.cast()?, "CornerRadius", &format!("Vector2(1, 1) * Max(q.round - {inside}, 0)"))?;
                let clip = comp.CreateGeometricClipWithGeometry(&outline)?;
                for (around, column) in &columns {
                    let brush = tools.bent.CreateBrush()?;
                    brush.SetSourceParameter(h!("what"), &shown)?;
                    let (u, by) = around.map_or(("1".into(), "0".into()), |mid| (format!("q.u{name}"), format!("{mid} * (1 - q.u{name})")));
                    let (v, off) = (format!("q.v{name}"), format!("{high} / 2 * (1 - q.v{name})"));
                    tie(&brush.cast()?, "Map.TransformMatrix", &if of.stands { format!("Matrix3x2({v}, 0, 0, {u}, {off}, {by})") } else { format!("Matrix3x2({u}, 0, 0, {v}, {by}, {off})") })?;
                    let sprite = comp.CreateSpriteVisual()?;
                    sprite.SetRelativeSizeAdjustment(whole)?;
                    sprite.SetBrush(&brush)?;
                    sprite.SetClip(&clip)?;
                    column.Children()?.InsertAtTop(&sprite)?;
                }
            }
        }
        // White is held a little lower on a panel.
        let dim = comp.CreateSpriteVisual()?;
        dim.SetRelativeSizeAdjustment(whole)?;
        dim.SetBrush(&comp.CreateColorBrushWithColor(Color { A: 255, R: 18, G: 18, B: 18 })?)?;
        tie(&dim.cast()?, "Opacity", "0.114 * q.big")?;
        glass.Children()?.InsertAtTop(&dim)?;

        // The light is what is there, brighter.
        let shine = shine(comp, &tie, of, pills)?;
        let (lit, much) = surface(comp, &shine.cast()?)?;
        let (light, brush) = (comp.CreateSpriteVisual()?, tools.lit.CreateBrush()?);
        brush.SetSourceParameter(h!("what"), &shown)?;
        brush.SetSourceParameter(h!("much"), &much)?;
        light.SetRelativeSizeAdjustment(whole)?;
        light.SetBrush(&brush)?;
        tie(&light.cast()?, "Opacity", "1 - 0.2 * q.big")?;
        Ok(Bend { glass, light, shine, lit, behind, soft, blurred, near, _numbers: q, size: Default::default() })
    }

    /// Have room for a glass of that size.
    pub fn fit(&self, (w, h): (f32, f32)) -> Result<()> {
        let to = (step(w), step(h));
        if self.size.replace(to) != to {
            let all = Vector2 { X: to.0 + 2.0 * self.near, Y: to.1 + 2.0 * self.near };
            self.behind.SetSourceSize(all)?;
            self.soft.SetSize(all)?;
            let own = Vector2 { X: to.0, Y: to.1 };
            self.blurred.SetSourceSize(own)?;
            self.lit.SetSourceSize(own)?;
            self.shine.SetSize(own)?;
        }
        Ok(())
    }
}

/// White, that much of it.
fn white(much: f32) -> Color {
    Color { A: (much * 255.0).round() as u8, R: 255, G: 255, B: 255 }
}

/// The light comes from the top left, and out at the bottom right: a thin line, brightest there and faint at the other two corners.
fn shine(comp: &Compositor, tie: &impl Fn(&CompositionObject, &str, &str) -> Result<()>, of: &Of, pills: &[[&str; 4]]) -> Result<ShapeVisual> {
    let (from, to) = (pills[0][0], pills[pills.len() - 1][1]);
    let (x, y, w, h) = if of.stands { ("0", from, "p.w".into(), format!("({to} - {from})")) } else { (from, "0", format!("({to} - {from})"), "p.h".into()) };
    let light = comp.CreateShapeVisual()?;
    let outline = comp.CreateRoundedRectangleGeometry()?;
    tie(&outline.cast()?, "Offset", &format!("Vector2({x}, {y})"))?;
    tie(&outline.cast()?, "Size", &format!("Vector2({w}, {h})"))?;
    tie(&outline.cast()?, "CornerRadius", "Vector2(q.round, q.round)")?;
    // Across the glass from one corner to its middle, and mirrored: how bright the line is where a corner is, half way
    // around it and where it ends. (How much of it looks at the light says how far along that is.)
    for (corner, way, much) in [("", 1, [0.55, 0.38, 0.0]), ("+ 1", -1, [0.28, 0.44, 0.66])] {
        let brush = comp.CreateLinearGradientBrush()?;
        brush.SetMappingMode(CompositionMappingMode::Absolute)?;
        brush.SetExtendMode(CompositionGradientExtendMode::Mirror)?;
        let start = if corner.is_empty() { x.to_string() } else { format!("{x} + {w}") };
        tie(&brush.cast()?, "StartPoint", &format!("Vector2({start}, {y})"))?;
        tie(&brush.cast()?, "EndPoint", &format!("Vector2({start} + {way} * ({w} + {h}) / 4, {y} + ({w} + {h}) / 4)"))?;
        for (at, much) in [0.414, 0.49, 0.707].into_iter().zip(much) {
            let stop = comp.CreateColorGradientStopWithOffsetAndColor(0.0, white(much))?;
            tie(&stop.cast()?, "Offset", &format!("{} * q.round / ({w} + {h})", 8f32.sqrt() * at))?;
            brush.ColorStops()?.Append(&stop)?;
        }
        let shape = comp.CreateSpriteShapeWithGeometry(&outline)?;
        shape.SetStrokeBrush(&brush)?;
        // (Half of it is out of the glass, which cuts it.)
        shape.SetStrokeThickness(2.9 * of.scale)?;
        light.Shapes()?.Append(&shape)?;
    }
    // And a faint glow on the curve, less and less to where it is flat.
    for (wide, much) in [(0.8, 0.012), (0.55, 0.016), (0.35, 0.02), (0.18, 0.024)] {
        let shape = comp.CreateSpriteShapeWithGeometry(&outline)?;
        shape.SetStrokeBrush(&comp.CreateColorBrushWithColor(white(much))?)?;
        tie(&shape.cast()?, "StrokeThickness", &format!("{} * q.band", 2.0 * wide))?;
        light.Shapes()?.Append(&shape)?;
    }
    Ok(light)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Engine, Screen, Shot, shot};

    /// The nearer the rim, the further in it looks; and where the glass is flat, straight.
    #[test]
    fn each_ring_looks_further_in_than_the_one_inside_it() {
        let all: Vec<_> = (0..=RINGS).map(ring).collect();
        assert!(all.is_sorted_by(|a, b| a.0 < b.0 && a.1 > b.1), "{all:?}");
        assert!(all[0].0 == 0.0 && all[0].1 > 0.7 && all[RINGS] == (1.0, 0.0));
    }

    /// A glass at 50, 50 over those boxes, on a monitor that isn't there.
    fn over(engine: &Engine, (w, h, r): (f32, f32, f32), stands: bool, boxes: &[([f32; 4], Color)]) -> Result<Shot> {
        let (comp, screen) = (&engine.comp, Screen::unseen(engine, 400, 400, 1.0)?);
        let source = comp.CreateContainerVisual()?;
        source.SetSize(Vector2 { X: 400.0, Y: 400.0 })?;
        for ([x, y, w, h], tint) in boxes {
            let part = comp.CreateSpriteVisual()?;
            part.SetSize(Vector2 { X: *w, Y: *h })?;
            part.SetOffset(Vector3 { X: *x, Y: *y, Z: 0.0 })?;
            part.SetBrush(&comp.CreateColorBrushWithColor(*tint)?)?;
            source.Children()?.InsertAtTop(&part)?;
        }
        let p = comp.CreatePropertySet()?;
        for (name, v) in (Shape { x: 50.0, y: 50.0, w, h, r }).numbers() {
            p.InsertScalar(&HSTRING::from(name), v)?;
        }
        let bend = Bend::new(comp, &Tools::new(comp)?, &source.cast()?, &Of { p: &p, slide: None, water: None, stands, scale: 1.0 })?;
        bend.fit((w, h))?;
        let body = comp.CreateContainerVisual()?;
        body.SetSize(Vector2 { X: w, Y: h })?;
        body.SetOffset(Vector3 { X: 50.0, Y: 50.0, Z: 0.0 })?;
        body.Children()?.InsertAtTop(&bend.glass)?;
        screen.over(&body)?;
        shot(&screen, 200)
    }

    /// Black all around and white 12 px in from the edge: at the rim, where black is behind, there is white; at each side and at
    /// each corner, of a pill that lies, of one that stands and of a panel.
    #[test]
    fn every_edge_looks_in() -> Result<()> {
        let engine = Engine::new()?;
        let ink = |v: u8| Color { A: 255, R: v, G: v, B: v };
        for (w, h, r, stands) in [(200.0, 60.0, 30.0, false), (60.0, 200.0, 30.0, true), (240.0, 260.0, 26.0, false)] {
            let seen = over(&engine, (w, h, r), stands, &[([0.0, 0.0, 400.0, 400.0], ink(0)), ([62.0, 62.0, w - 24.0, h - 24.0], ink(255))])?;
            let corner = 1.0 + r * (1.0 - 0.5f32.sqrt());
            for (x, y) in [(w / 2.0, 1.0), (w / 2.0, h - 2.0), (1.0, h / 2.0), (w - 2.0, h / 2.0), (corner, corner), (w - 1.0 - corner, h - 1.0 - corner)] {
                assert!(seen.at((50.0 + x) as i32, (50.0 + y) as i32)[1] > 100, "{w} x {h} at {x}, {y}: {:?}", seen.at((50.0 + x) as i32, (50.0 + y) as i32));
            }
        }
        Ok(())
    }

    /// A line behind the middle of a pill goes straight under it, up to its rim; and past the edge of the monitor nothing darkens it.
    #[test]
    fn what_goes_under_a_pill_stays_straight() -> Result<()> {
        let engine = Engine::new()?;
        let (white, red) = (Color { A: 255, R: 255, G: 255, B: 255 }, Color { A: 255, R: 255, G: 0, B: 0 });
        // (There is nothing over the glass: it is right under the top of what there is.)
        let seen = over(&engine, (300.0, 40.0, 20.0), false, &[([0.0, 50.0, 400.0, 350.0], white), ([100.0, 50.0, 20.0, 350.0], red)])?;
        for y in [52, 70, 87] {
            let green = |x: i32| seen.at(x, y)[1];
            let dark: Vec<i32> = (80..140).filter(|x| green(*x) < 90).collect();
            let middle = dark.iter().sum::<i32>() / dark.len().max(1) as i32;
            assert!((107..113).contains(&middle), "{middle} at {y}");
        }
        assert!((52..88).all(|y| seen.at(250, y)[1].abs_diff(seen.at(250, 70)[1]) < 4));
        Ok(())
    }
}
