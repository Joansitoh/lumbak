//! Boxes, rings, gradients, pictures and logos, drawn on what is being painted.

use super::*;

pub(crate) fn colour(c: Color) -> D2D1_COLOR_F {
    let f = |v: u8| v as f32 / 255.0;
    D2D1_COLOR_F { r: f(c.R), g: f(c.G), b: f(c.B), a: f(c.A) }
}

/// A box with round corners, filled: a highlight, an indicator.
pub fn fill(dc: &Context, at: Shape, tint: Color) -> Result<()> {
    let r = at.r.min(at.w / 2.0).min(at.h / 2.0);
    let rect = D2D_RECT_F { left: at.x, top: at.y, right: at.x + at.w, bottom: at.y + at.h };
    unsafe {
        let brush = dc.CreateSolidColorBrush(&colour(tint), None)?;
        dc.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, &brush);
    }
    Ok(())
}

/// The outline of that box in dashes, `thick` px, all of it within the box: a place where something can be put.
pub fn dashed(dc: &Context, at: Shape, tint: Color, thick: f32) -> Result<()> {
    let half = thick / 2.0;
    let r = (at.r.min(at.w / 2.0).min(at.h / 2.0) - half).max(0.0);
    let rect = D2D_RECT_F { left: at.x + half, top: at.y + half, right: at.x + at.w - half, bottom: at.y + at.h - half };
    unsafe {
        let style = D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND, dashStyle: D2D1_DASH_STYLE_CUSTOM, ..Default::default() };
        // (In times the line is thick.)
        let style = dc.GetFactory()?.CreateStrokeStyle(&style, Some(&[3.0, 4.0]))?;
        let brush = dc.CreateSolidColorBrush(&colour(tint), None)?;
        dc.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, &brush, thick, &style);
    }
    Ok(())
}

/// The outline of that box, `thick` px, all of it within the box.
pub fn ring(dc: &Context, at: Shape, tint: Color, thick: f32) -> Result<()> {
    let half = thick / 2.0;
    let r = (at.r.min(at.w / 2.0).min(at.h / 2.0) - half).max(0.0);
    let rect = D2D_RECT_F { left: at.x + half, top: at.y + half, right: at.x + at.w - half, bottom: at.y + at.h - half };
    unsafe {
        let brush = dc.CreateSolidColorBrush(&colour(tint), None)?;
        dc.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, &brush, thick, None);
    }
    Ok(())
}

/// The colours of a gradient, for a brush of Direct2D's.
pub(super) fn stops(dc: &Context, colours: &[(f32, Color)]) -> Result<ID2D1GradientStopCollection> {
    let stops: Vec<D2D1_GRADIENT_STOP> = colours.iter().map(|(at, c)| D2D1_GRADIENT_STOP { position: *at, color: colour(*c) }).collect();
    unsafe { dc.cast::<ID2D1RenderTarget>()?.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) }
}

/// A box with round corners filled with a gradient from its top to its foot.
pub fn shaded(dc: &Context, at: Shape, colours: &[(f32, Color)]) -> Result<()> {
    graded(dc, at, Vector2 { X: at.x, Y: at.y + at.h }, colours)
}

/// The same from its left to its right.
pub fn washed(dc: &Context, at: Shape, colours: &[(f32, Color)]) -> Result<()> {
    graded(dc, at, Vector2 { X: at.x + at.w, Y: at.y }, colours)
}

/// From its top left corner to there.
pub(super) fn graded(dc: &Context, at: Shape, to: Vector2, colours: &[(f32, Color)]) -> Result<()> {
    let r = at.r.min(at.w / 2.0).min(at.h / 2.0);
    let rect = D2D_RECT_F { left: at.x, top: at.y, right: at.x + at.w, bottom: at.y + at.h };
    unsafe {
        let way = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: at.x, Y: at.y }, endPoint: to };
        let brush = dc.CreateLinearGradientBrush(&way, None, &stops(dc, colours)?)?;
        dc.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: r, radiusY: r }, &brush);
    }
    Ok(())
}

/// The colour of that number: 0xRRGGBB.
pub const fn rgb(of: u32) -> Color {
    Color { A: 255, R: (of >> 16) as u8, G: (of >> 8) as u8, B: of as u8 }
}

/// The ellipse that fits in `at`, its colours from `light` (where in it, 0 to 1 across and down) to its edge.
pub fn ball(dc: &Context, at: Shape, light: (f32, f32), colours: &[(f32, Color)]) -> Result<()> {
    let (centre, radii) = (Vector2 { X: at.x + at.w / 2.0, Y: at.y + at.h / 2.0 }, (at.w / 2.0, at.h / 2.0));
    unsafe {
        let from = Vector2 { X: at.w * (light.0 - 0.5), Y: at.h * (light.1 - 0.5) };
        let way = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: centre, gradientOriginOffset: from, radiusX: radii.0, radiusY: radii.1 };
        let brush = dc.CreateRadialGradientBrush(&way, None, &stops(dc, colours)?)?;
        dc.FillEllipse(&D2D1_ELLIPSE { point: centre, radiusX: radii.0, radiusY: radii.1 }, &brush);
    }
    Ok(())
}

/// The same with nothing from one place across it to another: what goes there is told apart from it.
pub fn fill_but(dc: &Context, at: Shape, (from, to): (f32, f32), tint: Color) -> Result<()> {
    for (left, right) in [(at.x, from), (to, at.x + at.w)].into_iter().filter(|(left, right)| right > left) {
        unsafe { dc.PushAxisAlignedClip(&D2D_RECT_F { left, top: at.y, right, bottom: at.y + at.h }, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE) };
        let filled = fill(dc, at, tint);
        unsafe { dc.PopAxisAlignedClip() };
        filled?;
    }
    Ok(())
}

/// A picture of `w` x `h` px, premultiplied BGRA in rows from the top, scaled to `size` at `at`.
pub fn picture(dc: &Context, bgra: &[u8], (w, h): (u32, u32), at: (f32, f32), size: (f32, f32)) -> Result<()> {
    // Direct2D reads as many bytes as the size says.
    if w == 0 || h == 0 || bgra.len() as u64 != w as u64 * h as u64 * 4 {
        return Err(E_INVALIDARG.into());
    }
    let format = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };
    let to = D2D_RECT_F { left: at.0, top: at.1, right: at.0 + size.0, bottom: at.1 + size.1 };
    unsafe {
        let p = D2D1_BITMAP_PROPERTIES1 { pixelFormat: format, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
        let bitmap = dc.CreateBitmap(D2D_SIZE_U { width: w, height: h }, Some(bgra.as_ptr().cast()), w * 4, &p)?;
        dc.DrawBitmap(&bitmap, Some(&to), 1.0, D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC, None, None);
    }
    Ok(())
}

/// The same picture filling `at`: cut to its shape from the middle, whatever its own, with round corners.
pub fn cover(dc: &Context, bgra: &[u8], (w, h): (u32, u32), at: Shape) -> Result<()> {
    if w == 0 || h == 0 || bgra.len() as u64 != w as u64 * h as u64 * 4 {
        return Err(E_INVALIDARG.into());
    }
    let format = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };
    let scale = (at.w / w as f32).max(at.h / h as f32);
    let (x, y) = (at.x + (at.w - w as f32 * scale) / 2.0, at.y + (at.h - h as f32 * scale) / 2.0);
    let rect = D2D_RECT_F { left: at.x, top: at.y, right: at.x + at.w, bottom: at.y + at.h };
    unsafe {
        let p = D2D1_BITMAP_PROPERTIES1 { pixelFormat: format, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
        let bitmap = dc.CreateBitmap(D2D_SIZE_U { width: w, height: h }, Some(bgra.as_ptr().cast()), w * 4, &p)?;
        let how = D2D1_BITMAP_BRUSH_PROPERTIES1 { extendModeX: D2D1_EXTEND_MODE_CLAMP, extendModeY: D2D1_EXTEND_MODE_CLAMP, interpolationMode: D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC };
        let place = D2D1_BRUSH_PROPERTIES { opacity: 1.0, transform: Matrix3x2 { M11: scale, M12: 0.0, M21: 0.0, M22: scale, M31: x, M32: y } };
        let brush = dc.CreateBitmapBrush(&bitmap, Some(&how), Some(&place))?;
        dc.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: at.r, radiusY: at.r }, &brush);
    }
    Ok(())
}

/// What `draw` paints on a clear ground of that size, on no window: its px, BGRA.
#[cfg(test)]
pub(crate) fn offscreen(w: u32, h: u32, draw: impl FnOnce(&Context) -> Result<()>) -> Result<impl Fn(usize, usize) -> [u8; 4]> {
    let (_d3d, d2d) = device()?;
    unsafe {
        let dc: Context = d2d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
        let format = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };
        let make = |options| dc.CreateBitmap(D2D_SIZE_U { width: w, height: h }, None, 0, &D2D1_BITMAP_PROPERTIES1 { pixelFormat: format, dpiX: 96.0, dpiY: 96.0, bitmapOptions: options, ..Default::default() });
        let (to, read) = (make(D2D1_BITMAP_OPTIONS_TARGET)?, make(D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW)?);
        dc.SetTarget(&to);
        dc.BeginDraw();
        dc.Clear(None);
        draw(&dc)?;
        dc.EndDraw(None, None)?;
        read.CopyFromBitmap(None, &to, None)?;
        let map = read.Map(D2D1_MAP_OPTIONS_READ)?;
        let bytes = std::slice::from_raw_parts(map.bits, (map.pitch * h) as usize).to_vec();
        Ok(move |x: usize, y: usize| {
            let i = y * map.pitch as usize + x * 4;
            [bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]
        })
    }
}

/// Those px in a file, to be looked at.
#[cfg(test)]
pub(crate) fn keep(file: &std::path::Path, w: u32, h: u32, px: impl Fn(usize, usize) -> [u8; 4]) {
    let mut bmp = b"BM".to_vec();
    // (Its height goes negative: the rows are from the top.)
    for word in [54 + w * h * 4, 0, 54, 40, w, (h as i32).wrapping_neg() as u32, 1 | 32 << 16, 0, w * h * 4, 0, 0, 0, 0] {
        bmp.extend(word.to_le_bytes());
    }
    bmp.extend((0..h as usize).flat_map(|y| (0..w as usize).map(move |x| (x, y))).flat_map(|(x, y)| px(x, y)));
    std::fs::write(file, bmp).unwrap();
}

/// Several of those fills, one over another (`lumbak_core::mail::marks`), in a square of `side`.
pub fn mark(dc: &Context, layers: &[Layer], (x, y): (f32, f32), side: f32) -> Result<()> {
    layers.iter().try_for_each(|(rgb, inside, path)| {
        let (air, [_, r, g, b]) = (inside * side / 24.0, rgb.to_be_bytes());
        logo(dc, path, (x + air, y + air), side - 2.0 * air, Color { A: 255, R: r, G: g, B: b })
    })
}

/// The same as a picture: its px, BGRA, premultiplied. For any thread with COM, for it uses no device: Direct2D paints it by itself in the
/// memory of a bitmap, and nothing is kept.
pub fn marked(layers: &[Layer], side: u32) -> Result<Vec<u8>> {
    let mut bgra = vec![0; (side * side * 4) as usize];
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let on = wic.CreateBitmap(side, side, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnLoad)?;
        let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let how = D2D1_RENDER_TARGET_PROPERTIES { r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
        let dc: Context = factory.CreateWicBitmapRenderTarget(&on, &how)?.cast()?;
        dc.BeginDraw();
        dc.Clear(None);
        let drawn = mark(&dc, layers, (0.0, 0.0), side as f32);
        dc.EndDraw(None, None)?;
        drawn?;
        on.CopyPixels(std::ptr::null(), side * 4, &mut bgra)?;
    }
    Ok(bgra)
}

/// A whole drawing of SVG as a picture of `side` by `side`, BGRA, premultiplied: it keeps its shape and is in the middle. As [`marked`], for any
/// thread with COM. The file is somebody else's: what Direct2D doesn't draw of it (words, filters, scripts, what is elsewhere) isn't there.
pub fn drawing(svg: &[u8], side: u32) -> Result<Vec<u8>> {
    let mut bgra = vec![0; (side * side * 4) as usize];
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let on = wic.CreateBitmap(side, side, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnLoad)?;
        let file = wic.CreateStream()?;
        file.InitializeFromMemory(svg)?;
        let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let how = D2D1_RENDER_TARGET_PROPERTIES { r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE, dpiX: 96.0, dpiY: 96.0, ..Default::default() };
        let dc: ID2D1DeviceContext5 = factory.CreateWicBitmapRenderTarget(&on, &how)?.cast()?;
        let whole = side as f32;
        let drawing = dc.CreateSvgDocument(&file, D2D_SIZE_F { width: whole, height: whole })?;
        let root = drawing.GetRoot()?;
        // (With a size of its own and no box of its drawing, that size is the box. Without the size it fills what it is given.)
        let boxed = root.IsAttributeSpecified(w!("viewBox"), None).as_bool();
        let own = |name| {
            let mut long = D2D1_SVG_LENGTH::default();
            root.GetAttributeValue2(name, D2D1_SVG_ATTRIBUTE_POD_TYPE_LENGTH, (&raw mut long).cast(), size_of_val(&long) as u32).ok().map(|_| long.value)
        };
        if let (false, Some(width), Some(height)) = (boxed, own(w!("width")), own(w!("height"))) {
            let own = D2D1_SVG_VIEWBOX { x: 0.0, y: 0.0, width, height };
            root.SetAttributeValue2(w!("viewBox"), D2D1_SVG_ATTRIBUTE_POD_TYPE_VIEWBOX, (&raw const own).cast(), size_of_val(&own) as u32)?;
        }
        for name in [w!("width"), w!("height")] {
            _ = root.RemoveAttribute(name);
        }
        dc.BeginDraw();
        dc.Clear(None);
        dc.DrawSvgDocument(&drawing);
        dc.EndDraw(None, None)?;
        on.CopyPixels(std::ptr::null(), side * 4, &mut bgra)?;
    }
    Ok(bgra)
}

/// A logo filled with `tint`, its drawing of 24 by 24 as wide as `wide` with its top left corner at `x`, `y`: `path` is an
/// outline of SVG (`lumbak_core::svg`), where what is inside twice is out. It is paint like any other: drawn once where it
/// goes, sharp at every size, and read again only if that is painted again.
pub fn logo(dc: &Context, path: &str, (x, y): (f32, f32), wide: f32, tint: Color) -> Result<()> {
    let steps = svg::path(path).ok_or(E_INVALIDARG)?;
    let k = wide / 24.0;
    let to = |p: svg::Point| Vector2 { X: x + p.0 * k, Y: y + p.1 * k };
    unsafe {
        let shape = dc.GetFactory()?.CreatePathGeometry()?;
        let pen = shape.Open()?;
        pen.SetFillMode(D2D1_FILL_MODE_ALTERNATE);
        let mut open = false;
        let mut start = Vector2::default();
        for step in steps {
            // (After an end with no move the pen goes on from where that outline began.)
            if !open && !matches!(step, Step::Move(_)) {
                pen.BeginFigure(start, D2D1_FIGURE_BEGIN_FILLED);
                open = true;
            }
            match step {
                Step::Move(p) => {
                    if open {
                        pen.EndFigure(D2D1_FIGURE_END_OPEN);
                    }
                    start = to(p);
                    open = false;
                }
                Step::Line(p) => pen.AddLine(to(p)),
                Step::Curve(a, b, p) => pen.AddBezier(&D2D1_BEZIER_SEGMENT { point1: to(a), point2: to(b), point3: to(p) }),
                Step::Arc { to: p, radii, turned, large, clockwise } => pen.AddArc(&D2D1_ARC_SEGMENT {
                    point: to(p),
                    size: D2D_SIZE_F { width: radii.0 * k, height: radii.1 * k },
                    rotationAngle: turned,
                    sweepDirection: if clockwise { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE },
                    arcSize: if large { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
                }),
                Step::Close => {
                    pen.EndFigure(D2D1_FIGURE_END_CLOSED);
                    open = false;
                }
            }
        }
        if open {
            pen.EndFigure(D2D1_FIGURE_END_OPEN);
        }
        pen.Close()?;
        dc.FillGeometry(&shape, &dc.CreateSolidColorBrush(&colour(tint), None)?, None);
    }
    Ok(())
}
