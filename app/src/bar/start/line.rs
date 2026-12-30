//! A line one types on, here and wherever lumbak has one: how it is painted, and what of it is under the pointer.
use super::*;

/// What is typed goes in that field. None: nothing came of it; or else whether the text is another. (All of it selected is the
/// same text.)
pub(super) fn typed(field: &mut Field, unit: u16) -> Option<bool> {
    let (before, first) = (field.text().len(), field.selected());
    field.typed(unit).then(|| first || field.text().len() != before)
}

/// What `Field::typed` takes for Ctrl+A.
pub(in crate::bar) const SELECT_ALL: u16 = 0x01;

/// Between the end of a text too long for its line and the end of that, for the caret.
const TIP: f32 = 3.0;

/// The byte of what is typed in `field` that is nearest to `x`, from the start of the line it is painted on.
pub(in crate::bar) fn letter(pen: &Text, field: &Field, x: f32) -> Result<usize> {
    let (text, x) = (field.text(), x - field.rolled.get());
    let ends: Vec<usize> = text.char_indices().map(|c| c.0).chain([text.len()]).collect();
    let wide = |n: usize| if n == 0 { Ok(0.0) } else { pen.measure(&text[..ends[n]]).map(|m| m.0) };
    let (mut low, mut high) = (0, ends.len() - 1);
    while low + 1 < high {
        let mid = (low + high) / 2;
        if wide(mid)? <= x { low = mid } else { high = mid }
    }
    Ok(ends[if x - wide(low)? > wide(high)? - x { high } else { low }])
}

/// What is typed in `field`, painted on its line (with nothing typed, the `hint`), with what is selected of it, and the caret
/// taken to its place.
pub(in crate::bar) fn written(line: &Surface, caret: &Plate, pen: &Text, field: &Field, hint: &str, scale: f32) -> Result<()> {
    let px = |v: f32| (v * scale).round();
    let (wide, high) = (line.size().0 as f32, line.size().1 as f32);
    let text = field.text();
    let (tw, th) = pen.measure(if text.is_empty() { " " } else { text })?;
    let tw = if text.is_empty() { 0.0 } else { tw };
    let y = ((high - th) / 2.0).round();
    let upto = |n: usize| if n == 0 { Ok(0.0) } else if n == text.len() { Ok(tw) } else { pen.measure(&text[..n]).map(|m| m.0) };
    let (at, some) = (upto(field.caret())?, field.selection());
    let (from, to) = (upto(some.start)?, upto(some.end)?);
    // Too long, it is rolled only as far as its caret needs to be seen.
    let x = field.rolled.get().max(-at).min(wide - at - px(TIP)).clamp((wide - tw - px(TIP)).min(0.0), 0.0);
    field.rolled.set(x);
    line.paint(|dc| {
        if text.is_empty() {
            return pen.tinted(Color { A: 140, ..pen.colour() }).draw(dc, hint, 0.0, y, wide);
        }
        if !some.is_empty() {
            let left = (x + from).max(0.0);
            fill(dc, Shape { x: left, y: y - px(1.0), w: (x + to).min(wide) - left, h: th + px(2.0), r: px(4.0) }, Color { A: SELECTED, ..accent::now() })?;
        }
        pen.draw(dc, text, x, y, f32::MAX)
    })?;
    caret.go(Shape { x: x + at + px(if at > 0.0 { 1.0 } else if tw > 0.0 { 0.0 } else { -3.0 }), ..caret.to() })
}
