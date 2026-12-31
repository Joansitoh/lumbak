//! The ready-made arrangements of the Start menu in small, as where their blocks are.
use super::*;

/// How big a picture is, px at 100 %, and how round.
pub(super) const PICTURE: (f32, f32) = (150.0, 94.0);
const ROUND: f32 = 16.0;
/// What is behind the blocks, and its edge.
const GROUND: Color = Color { A: 255, R: 40, G: 43, B: 53 };
const RIM: Color = Color { A: 255, R: 72, G: 76, B: 88 };

/// That arrangement.
pub(super) fn plan(dc: &Context, laid: &Laid, at: Shape, scale: f32) -> Result<()> {
    let line = scale.round().max(1.0);
    fill(dc, Shape { r: ROUND * scale, ..at }, RIM)?;
    fill(dc, Shape { x: line, y: line, w: at.w - 2.0 * line, h: at.h - 2.0 * line, r: ROUND * scale - line }, GROUND)?;
    let (x, y) = (14.0 * scale, 12.0 * scale);
    let (all, high) = map(laid, (at.w - 2.0 * x, at.h - 2.0 * y), 2.6 * scale);
    let down = ((at.h - high) / 2.0).round();
    let wide = all.iter().map(|s| s.x + s.w).fold(0.0, f32::max);
    let x = ((at.w - wide) / 2.0).round();
    all.into_iter().try_for_each(|s| fill(dc, Shape { x: x + s.x, y: down + s.y, ..s }, Color { A: 104, ..WHITE }))
}
