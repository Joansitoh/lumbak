//! Where what plays is: the old bar with its icons, the heap they fall in, and the new row.
use super::*;

pub(super) type Point = (f32, f32);

/// The old bar in a window of `size`, all in its px.
pub(super) struct Strip {
    pub(super) at: Shape,
    pub(super) icon: f32,
    /// The button of Start, and the pins.
    pub(super) icons: Vec<Point>,
    /// Its line, and the marks under the open apps.
    pub(super) boxes: Vec<(Shape, Color)>,
    pub(super) signs: [Point; 3],
    pub(super) clock: Point,
    /// What a logical px of it is.
    pub(super) k: f32,
}

pub(super) fn strip(old: &Old, size: (f32, f32), scale: f32) -> Strip {
    // (Laid out as if at the bottom, and turned to its edge.)
    let (long, deep) = old.edge.pair(size);
    let (slot, pad) = (old.icon + 14.0, 14.0);
    let (apps, end) = (slot * (old.pins + 1) as f32 + 13.0, 3.0 * 32.0 + 52.0);
    let all = 2.0 * pad + apps + end;
    let k = scale * ((long / scale - 2.0 * AIR) / all).min(1.0);
    let px = |v: f32| (v * k).round();
    let high = px(old.icon + 24.0);
    let (x, w, off) = if old.floating { (((long - px(all)) / 2.0).round(), px(all), px(10.0)) } else { (0.0, long, 0.0) };
    let y = deep - high - off;
    let turn = |x: f32, y: f32, w: f32, h: f32, r: f32| {
        let [x, y, w, h] = old.edge.turn([x, y, w, h], deep);
        Shape { x, y, w, h, r }
    };
    let point = |x: f32, y: f32| {
        let at = turn(x, y, 0.0, 0.0, 0.0);
        (at.x.round(), at.y.round())
    };
    // (Docked, its apps are in the middle, or as near it as what is at its end lets them.)
    let tail = x + w - px(pad + end);
    let (mid, first) = (y + high / 2.0, if old.floating { x + px(pad) } else { ((long - px(apps)) / 2.0).round().min(tail - px(apps)) });
    let slot_at = |n: usize| first + px(slot * (n as f32 + 0.5) + if n > 0 { 13.0 } else { 0.0 });
    let icons = (0..=old.pins).map(|n| point(slot_at(n), mid)).collect();
    let mut boxes = vec![(turn(first + px(slot + 6.0), mid - px(9.0), px(1.0).max(1.0), px(18.0), 0.0), Color { A: 56, ..WHITE })];
    // (The first is the one in front.)
    for (n, wide, tint) in [(1, 14.0, accent::colour(old.accent)), (2, 5.0, Color { A: 128, ..WHITE }), (4, 5.0, Color { A: 128, ..WHITE })].into_iter().filter(|mark| mark.0 <= old.pins) {
        boxes.push((turn(slot_at(n) - px(wide / 2.0), y + high - px(7.0), px(wide), px(4.0), px(2.0)), tint));
    }
    let signs = [0.5, 1.5, 2.5].map(|n| point(tail + px(32.0 * n), mid));
    Strip { at: turn(x, y, w, high, if old.floating { px(old.corners).min(high / 2.0) } else { 0.0 }), icon: px(old.icon), icons, boxes, signs, clock: point(tail + px(96.0 + 26.0), mid), k }
}

/// The new bar, its middle `mid` px down the window.
pub(super) struct Row {
    /// The main one, the apps, the status and the clock.
    pub(super) pills: [Shape; 4],
    pub(super) icon: f32,
    pub(super) icons: Vec<Point>,
    pub(super) k: f32,
}

/// Which of them is the apps'.
pub(super) const APPS: usize = 1;

pub(super) fn row(pins: usize, wide: f32, mid: f32, scale: f32) -> Row {
    let apps = 2.0 * PAD + SLOT * (pins + 1) as f32;
    let all = WIDE.iter().sum::<f32>() + apps + 3.0 * GAP;
    let k = scale * ((wide / scale - 2.0 * AIR) / all).min(BIG);
    let px = |v: f32| (v * k).round();
    let mut x = ((wide - px(all)) / 2.0).round();
    let high = px(HEIGHT);
    let pills = [WIDE[0], apps, WIDE[1], WIDE[2]].map(|w| {
        let at = Shape { x, y: (mid - high / 2.0).round(), w: px(w), h: high, r: high / 2.0 };
        x += at.w + px(GAP);
        at
    });
    let icons = (0..=pins).map(|n| ((pills[APPS].x + px(PAD + SLOT * (n as f32 + 0.5))).round(), mid)).collect();
    Row { pills, icon: px(ICON), icons, k }
}

/// `n` things in two rows around `mid`, `apart` px from one to the next.
pub(super) fn heap(n: usize, mid: Point, apart: f32) -> Vec<Point> {
    let first = n.div_ceil(2);
    let place = |i: usize| {
        let (row, i, of) = if i < first { (0.0, i, first) } else { (1.0, i - first, n - first) };
        (mid.0 + (i as f32 - (of as f32 - 1.0) / 2.0) * apart, mid.1 + (row - 0.5) * apart)
    };
    (0..n).map(place).collect()
}

/// A glass around `mid`.
pub(super) fn around(mid: Point, (w, h): (f32, f32)) -> Shape {
    Shape { x: (mid.0 - w / 2.0).round(), y: (mid.1 - h / 2.0).round(), w, h, r: h / 2.0 }
}

pub(super) fn middle(at: Shape) -> Point {
    (at.x + at.w / 2.0, at.y + at.h / 2.0)
}
