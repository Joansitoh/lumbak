//! The settings window as macOS' own is, in its look: three circles at the top left, a side of coloured signs, and
//! lower rows.

use super::*;

/// How high a row is.
pub(super) const ROW: f32 = 52.0;
/// How much of the accent is under the name of the page chosen: white reads on what is left of a light one.
pub(super) const CHOSEN: u8 = 190;
/// A circle, from one to the next, and where the first is.
const CIRCLE: (f32, f32, f32, f32) = (12.0, 20.0, 18.0, 18.0);

/// Where circle `n` is: close, minimise, and the one that makes a window fill the screen.
pub(super) fn circle(n: usize, scale: f32) -> Shape {
    let (px, (side, next, x, y)) = (|v: f32| (v * scale).round(), CIRCLE);
    Shape { x: px(x) + px(next) * n as f32, y: px(y), w: px(side), h: px(side), r: px(side) / 2.0 }
}

pub(super) fn seek(scale: f32) -> Shape {
    let px = |v: f32| (v * scale).round();
    Shape { x: px(12.0), y: px(46.0), w: px(SIDE - 24.0), h: px(28.0), r: px(8.0) }
}

/// Where the name of entry `n` is. The groups have no name: only some air between them.
pub(super) fn item(n: usize, scale: f32) -> Shape {
    let px = |v: f32| (v * scale).round();
    let groups = entries().iter().take(n + 1).filter(|e| e.group.is_some()).count() as f32 - 1.0;
    Shape { x: px(10.0), y: px(86.0) + n as f32 * px(32.0) + groups * px(14.0), w: px(SIDE - 20.0), h: px(32.0), r: px(8.0) }
}

/// The sign's square, before the name that is in `at`.
pub(super) fn badge_at(at: Shape, scale: f32) -> Shape {
    let side = (20.0 * scale).round();
    Shape { x: at.x + (8.0 * scale).round(), y: at.y + ((at.h - side) / 2.0).round(), w: side, h: side, r: (5.5 * scale).round() }
}

/// The page's sign, white on a square of its colour.
pub(super) fn badge(dc: &Context, pen: &Text, entry: &Entry, at: Shape) -> Result<()> {
    let (r, g, b) = match entry.tab {
        Tab::Style => (94, 92, 230),
        Tab::Look => (50, 173, 230),
        Tab::Icons => (240, 70, 120),
        Tab::Content => (60, 120, 240),
        Tab::Notices => (235, 70, 60),
        Tab::Clock => (240, 140, 20),
        Tab::Widgets => (45, 175, 95),
        Tab::Start => (10, 122, 240),
        Tab::Switcher => (160, 85, 220),
        Tab::Accounts => (30, 160, 165),
        Tab::Lumbi => (44, 46, 58),
        Tab::Performance => (45, 175, 95),
        Tab::System | Tab::Found => (128, 130, 138),
    };
    fill(dc, at, Color { A: 255, R: r, G: g, B: b })?;
    if entry.tab == Tab::Lumbi {
        let in_by = (at.w * 0.12).round();
        return lumbak_compose::logo(dc, lumbak_compose::HEAD, (at.x + in_by, at.y + in_by), at.w - 2.0 * in_by, WHITE);
    }
    let (w, h) = pen.measure(entry.sign)?;
    pen.draw(dc, entry.sign, at.x + ((at.w - w) / 2.0).round(), at.y + ((at.h - h) / 2.0).round(), f32::MAX)
}

/// The three circles, and over them their signs, which aren't seen yet. (The third does nothing: this window has its size.)
pub(super) fn circles(painter: &Painter, scale: f32) -> Result<(Surface, Surface)> {
    let (first, last) = (circle(0, scale), circle(2, scale));
    let (w, h) = ((last.x + last.w - first.x) as u32, first.h as u32);
    let (tops, signs) = (Surface::new(painter, w, h)?, Surface::new(painter, w, h)?);
    let at = |n| Shape { x: circle(n, scale).x - first.x, y: 0.0, ..first };
    let colours = [(255, 95, 87), (254, 188, 46), (105, 107, 116)];
    tops.paint(|dc| colours.iter().enumerate().try_for_each(|(n, (r, g, b))| fill(dc, at(n), Color { A: 255, R: *r, G: *g, B: *b })))?;
    let pen = Text::glyphs(painter, (7.0 * scale).round(), Color { A: 170, R: 0, G: 0, B: 0 })?;
    signs.paint(|dc| {
        ["\u{E8BB}", "\u{E921}"].iter().enumerate().try_for_each(|(n, sign)| {
            let ((w, h), at) = (pen.measure(sign)?, at(n));
            pen.draw(dc, sign, at.x + (at.w - w) / 2.0, (at.h - h) / 2.0, f32::MAX)
        })
    })?;
    tops.place(first.x, first.y)?;
    signs.visual().SetOpacity(0.0)?;
    tops.visual().Children()?.InsertAtTop(signs.visual())?;
    Ok((tops, signs))
}
