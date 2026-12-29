//! Small flags. Windows' own emoji font has none (it draws a country's two letters), so each is a few shapes painted here:
//! bands, a disc, a cross. At the size of a line of text nobody reads a coat of arms, so one is its colours.
//!
//! They are data: another flag is another line of [`FLAGS`], and costs what its shapes do.
use crate::paint::colour;
use crate::{Context, Shape, fill};
use std::f32::consts::{PI, TAU};
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::Graphics::Direct2D::Common::{D2D_RECT_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED};
use windows::Win32::Graphics::Direct2D::{D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_LAYER_OPTIONS1_NONE, D2D1_LAYER_PARAMETERS1, D2D1_ROUNDED_RECT};
use windows::UI::Color;
use windows::core::{Interface, Result};
use windows_numerics::{Matrix3x2, Vector2};

/// What the shapes count in: a flag is this wide and this high. (Both odd, for what goes in the middle, and thirds of
/// its height are whole.)
pub const FLAG: (f32, f32) = (21.0, 15.0);

/// `0xRRGGBB`.
type Ink = u32;

enum Part {
    /// All of it, or a box: x, y, w, h.
    All(Ink),
    Box(f32, f32, f32, f32, Ink),
    /// Its middle, and how far it goes from there.
    Disc(f32, f32, f32, Ink),
    /// The half of a disc on that side of a line at so many degrees.
    Half(f32, f32, f32, f32, Ink),
    /// Of five points, one of them at so many degrees from straight up.
    Star(f32, f32, f32, f32, Ink),
    /// From one point to another, that thick.
    Line((f32, f32), (f32, f32), f32, Ink),
    Shape(&'static [(f32, f32)], Ink),
}
use Part::*;

const WHITE: Ink = 0xFFFFFF;

/// By the language they stand for, as the settings' file writes it.
const FLAGS: [(&str, &[Part]); 20] = [
    // The Union Jack, for the country the language is from, and because it can still be told at this size: thirteen
    // stripes and fifty stars are a grey blot in fifteen px.
    ("en", &[
        All(0x012169),
        Line((0.0, 0.0), (21.0, 15.0), 3.4, WHITE),
        Line((21.0, 0.0), (0.0, 15.0), 3.4, WHITE),
        Line((0.0, 0.0), (21.0, 15.0), 1.1, 0xC8102E),
        Line((21.0, 0.0), (0.0, 15.0), 1.1, 0xC8102E),
        Box(8.0, 0.0, 5.0, 15.0, WHITE),
        Box(0.0, 5.0, 21.0, 5.0, WHITE),
        Box(9.0, 0.0, 3.0, 15.0, 0xC8102E),
        Box(0.0, 6.0, 21.0, 3.0, 0xC8102E),
    ]),
    ("es", &[All(0xC60B1E), Box(0.0, 4.0, 21.0, 7.0, 0xFFC400), Box(5.0, 6.0, 3.0, 3.0, 0xAD1519), Box(4.0, 6.0, 0.7, 3.0, 0xC9A36A), Box(8.3, 6.0, 0.7, 3.0, 0xC9A36A)]),
    // The four bars.
    ("ca", &[All(0xFCDD09), Box(0.0, 15.0 / 9.0, 21.0, 15.0 / 9.0, 0xDA121A), Box(0.0, 45.0 / 9.0, 21.0, 15.0 / 9.0, 0xDA121A), Box(0.0, 75.0 / 9.0, 21.0, 15.0 / 9.0, 0xDA121A), Box(0.0, 105.0 / 9.0, 21.0, 15.0 / 9.0, 0xDA121A)]),
    ("fr", &[All(WHITE), Box(0.0, 0.0, 7.0, 15.0, 0x0055A4), Box(14.0, 0.0, 7.0, 15.0, 0xEF4135)]),
    ("pt", &[All(0xDA291C), Box(0.0, 0.0, 8.0, 15.0, 0x046A38), Disc(8.0, 7.5, 3.2, 0xFFE900), Disc(8.0, 7.5, 2.1, 0xDA291C), Disc(8.0, 7.5, 1.2, WHITE)]),
    ("pt-br", &[
        All(0x009739),
        Shape(&[(10.5, 1.3), (19.3, 7.5), (10.5, 13.7), (1.7, 7.5)], 0xFEDD00),
        Disc(10.5, 7.5, 3.3, 0x012169),
        Line((7.4, 6.7), (13.6, 8.3), 0.8, WHITE),
    ]),
    ("de", &[All(0xDD0000), Box(0.0, 0.0, 21.0, 5.0, 0x000000), Box(0.0, 10.0, 21.0, 5.0, 0xFFCC00)]),
    ("it", &[All(WHITE), Box(0.0, 0.0, 7.0, 15.0, 0x008C45), Box(14.0, 0.0, 7.0, 15.0, 0xCD212A)]),
    ("nl", &[All(WHITE), Box(0.0, 0.0, 21.0, 5.0, 0xAE1C28), Box(0.0, 10.0, 21.0, 5.0, 0x21468B)]),
    ("pl", &[All(WHITE), Box(0.0, 7.5, 21.0, 7.5, 0xDC143C)]),
    ("cs", &[All(WHITE), Box(0.0, 7.5, 21.0, 7.5, 0xD7141A), Shape(&[(0.0, 0.0), (10.5, 7.5), (0.0, 15.0)], 0x11457E)]),
    ("ru", &[All(WHITE), Box(0.0, 5.0, 21.0, 5.0, 0x0039A6), Box(0.0, 10.0, 21.0, 5.0, 0xD52B1E)]),
    ("uk", &[All(0x0057B7), Box(0.0, 7.5, 21.0, 7.5, 0xFFD700)]),
    ("tr", &[All(0xE30A17), Disc(7.5, 7.5, 3.9, WHITE), Disc(8.6, 7.5, 3.1, 0xE30A17), Star(13.2, 7.5, 2.1, -90.0, WHITE)]),
    ("ja", &[All(WHITE), Disc(10.5, 7.5, 4.4, 0xBC002D)]),
    // The disc in its two halves, and the strokes of the corners.
    ("ko", &[
        All(WHITE),
        Disc(10.5, 7.5, 3.7, 0xCD2E3A),
        Half(10.5, 7.5, 3.7, 34.0, 0x0047A0),
        Disc(8.97, 6.47, 1.85, 0xCD2E3A),
        Disc(12.03, 8.53, 1.85, 0x0047A0),
        Line((3.0, 4.7), (4.9, 1.9), 2.0, 0x2B2B2B),
        Line((16.1, 1.9), (18.0, 4.7), 2.0, 0x2B2B2B),
        Line((3.0, 10.3), (4.9, 13.1), 2.0, 0x2B2B2B),
        Line((16.1, 13.1), (18.0, 10.3), 2.0, 0x2B2B2B),
    ]),
    ("zh-tw", &[All(0xFE0000), Box(0.0, 0.0, 10.5, 7.5, 0x000095), Star(5.25, 3.75, 2.9, 0.0, WHITE), Star(5.25, 3.75, 2.9, 36.0, WHITE), Disc(5.25, 3.75, 1.7, 0x000095), Disc(5.25, 3.75, 1.4, WHITE)]),
    ("zh-cn", &[All(0xEE1C25), Star(4.6, 5.0, 3.2, 0.0, 0xFFFF00), Disc(9.3, 2.0, 0.8, 0xFFFF00), Disc(11.1, 4.0, 0.8, 0xFFFF00), Disc(11.1, 6.6, 0.8, 0xFFFF00), Disc(9.3, 8.6, 0.8, 0xFFFF00)]),
    // The Emirates', for the four colours many of its countries share. (Saudi Arabia's is a sacred text: not to be made a
    // blot.)
    ("ar", &[All(WHITE), Box(0.0, 0.0, 21.0, 5.0, 0x00843D), Box(0.0, 10.0, 21.0, 5.0, 0x000000), Box(0.0, 0.0, 6.0, 15.0, 0xFF0000)]),
    ("hi", &[All(WHITE), Box(0.0, 0.0, 21.0, 5.0, 0xFF9933), Box(0.0, 10.0, 21.0, 5.0, 0x138808), Disc(10.5, 7.5, 2.2, 0x000080), Disc(10.5, 7.5, 1.4, WHITE), Disc(10.5, 7.5, 0.6, 0x000080)]),
];

/// The flag of that language in `at`, with its corners and a hairline along its edge, which holds a white one on a light
/// ground and a black one on a dark one. False, and nothing painted, if there is none.
pub fn flag(dc: &Context, language: &str, at: Shape) -> Result<bool> {
    let Some((_, parts)) = FLAGS.iter().find(|f| f.0 == language) else { return Ok(false) };
    let rect = D2D_RECT_F { left: at.x, top: at.y, right: at.x + at.w, bottom: at.y + at.h };
    unsafe {
        let mut was = Matrix3x2::default();
        dc.GetTransform(&mut was);
        let outline = dc.GetFactory()?.CreateRoundedRectangleGeometry(&D2D1_ROUNDED_RECT { rect, radiusX: at.r, radiusY: at.r })?;
        // (All of it is painted within that outline, so no part has to know of the corners.)
        let mut within = D2D1_LAYER_PARAMETERS1 {
            contentBounds: rect,
            geometricMask: std::mem::ManuallyDrop::new(Some(outline.cast()?)),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2::identity(),
            opacity: 1.0,
            opacityBrush: std::mem::ManuallyDrop::new(None),
            layerOptions: D2D1_LAYER_OPTIONS1_NONE,
        };
        dc.PushLayer(&within, None);
        dc.SetTransform(&(Matrix3x2 { M11: at.w / FLAG.0, M12: 0.0, M21: 0.0, M22: at.h / FLAG.1, M31: at.x, M32: at.y } * was));
        let drawn = parts.iter().try_for_each(|part| paint(dc, part));
        dc.SetTransform(&was);
        dc.PopLayer();
        std::mem::ManuallyDrop::drop(&mut within.geometricMask);
        drawn?;
        let line = (at.h / FLAG.1).round().max(1.0);
        let inner = D2D_RECT_F { left: rect.left + line / 2.0, top: rect.top + line / 2.0, right: rect.right - line / 2.0, bottom: rect.bottom - line / 2.0 };
        let edge = dc.CreateSolidColorBrush(&colour(Color { A: 70, R: 128, G: 132, B: 145 }), None)?;
        let r = (at.r - line / 2.0).max(0.0);
        dc.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: inner, radiusX: r, radiusY: r }, &edge, line, None);
    }
    Ok(true)
}

fn paint(dc: &Context, part: &Part) -> Result<()> {
    let square = |x, y, w, h, ink| fill(dc, crate::Shape { x, y, w, h, r: 0.0 }, tint(ink));
    match *part {
        All(ink) => square(0.0, 0.0, FLAG.0, FLAG.1, ink),
        Box(x, y, w, h, ink) => square(x, y, w, h, ink),
        Disc(x, y, r, ink) => fill(dc, crate::Shape { x: x - r, y: y - r, w: 2.0 * r, h: 2.0 * r, r }, tint(ink)),
        Half(x, y, r, degrees, ink) => {
            let points: Vec<_> = (0..=24).map(|n| (degrees.to_radians() + PI * n as f32 / 24.0).sin_cos()).map(|(sin, cos)| (x + r * cos, y + r * sin)).collect();
            shape(dc, &points, ink)
        }
        Star(x, y, r, degrees, ink) => {
            let points: Vec<_> = (0..10).map(|n| {
                let ((sin, cos), r) = ((degrees.to_radians() + TAU * n as f32 / 10.0).sin_cos(), if n % 2 == 0 { r } else { r * 0.42 });
                (x + r * sin, y - r * cos)
            }).collect();
            shape(dc, &points, ink)
        }
        Line((x, y), (to_x, to_y), thick, ink) => unsafe {
            dc.DrawLine(Vector2 { X: x, Y: y }, Vector2 { X: to_x, Y: to_y }, &dc.CreateSolidColorBrush(&colour(tint(ink)), None)?, thick, None);
            Ok(())
        },
        Shape(points, ink) => shape(dc, points, ink),
    }
}

/// From point to point and back to the first, filled.
fn shape(dc: &Context, points: &[(f32, f32)], ink: Ink) -> Result<()> {
    let all: Vec<Vector2> = points.iter().map(|(x, y)| Vector2 { X: *x, Y: *y }).collect();
    let first = *all.first().ok_or(E_FAIL)?;
    unsafe {
        let outline = dc.GetFactory()?.CreatePathGeometry()?;
        let pen = outline.Open()?;
        pen.BeginFigure(first, D2D1_FIGURE_BEGIN_FILLED);
        pen.AddLines(&all);
        pen.EndFigure(D2D1_FIGURE_END_CLOSED);
        pen.Close()?;
        dc.FillGeometry(&outline, &dc.CreateSolidColorBrush(&colour(tint(ink)), None)?, None);
    }
    Ok(())
}

fn tint(ink: Ink) -> Color {
    let [_, r, g, b] = ink.to_be_bytes();
    Color { A: 255, R: r, G: g, B: b }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::offscreen;

    /// All of them side by side, as big as in the window at 100 % and four times that, on its dark and on a light ground.
    /// `LUMBAK2_PICTURES=<folder>` leaves the picture there, to be looked at.
    #[test]
    fn every_flag_is_painted_within_its_corners() -> Result<()> {
        let (w, h) = (18 * 100, 200);
        let place = |n: usize, light: usize, k: f32| Shape { x: n as f32 * 100.0 + if k == 1.0 { 75.0 } else { 8.0 } - if k == 1.0 { 0.0 } else { 4.0 }, y: light as f32 * 100.0 + 20.0, w: FLAG.0 * k, h: FLAG.1 * k, r: 3.0 * k };
        let px = offscreen(w, h, |dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, w: w as f32, h: 100.0, r: 0.0 }, tint(0x26_29_34))?;
            fill(dc, Shape { x: 0.0, y: 100.0, w: w as f32, h: 100.0, r: 0.0 }, tint(0xE8EAF0))?;
            for (n, (language, _)) in FLAGS.iter().enumerate() {
                for (light, k) in [(0, 1.0), (0, 3.0), (1, 1.0), (1, 3.0)] {
                    assert!(flag(dc, language, place(n, light, k))?);
                }
            }
            assert!(!flag(dc, "a language with none", place(0, 0, 1.0))?);
            Ok(())
        })?;
        for (n, (language, _)) in FLAGS.iter().enumerate() {
            let at = place(n, 0, 3.0);
            let (x, y) = (at.x as usize, at.y as usize);
            assert_eq!(px(x, y), [0x34, 0x29, 0x26, 255], "{language}: its corner is clear");
            let inside: std::collections::HashSet<_> = (4..59).flat_map(|dx| (4..41).map(move |dy| (dx, dy))).map(|(dx, dy)| px(x + dx, y + dy)).collect();
            assert!(inside.len() > 1 && inside.iter().all(|c| c[3] == 255), "{language}");
        }
        if let Some(dir) = std::env::var_os("LUMBAK2_PICTURES") {
            crate::paint::keep(&std::path::Path::new(&dir).join("flags.bmp"), w, h, px);
        }
        Ok(())
    }
}
