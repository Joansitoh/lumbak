//! A drop that comes off a bar, or goes back to it: the outline of the water between the bar's face and the foot of what
//! leaves, at any moment. Pure numbers; the compositor goes from one outline to the next by itself (`compose::Neck`), and so
//! all of them have the same points.
//!
//! It is all told as if the bar lay under it: a point is how far *along* the bar it is from the drop's axis, and how far *off*
//! its face, more towards the screen. Whoever draws it turns it to the bar's edge.
use crate::spring::Spring;

/// (along, off).
pub type Point = (f32, f32);

/// One of the two sides of the water, closed: where it begins, and five curves of three points each: into what it hangs from
/// it, its left side, its tip, its right side and back.
pub type Piece = [Point; 16];

/// Where its sides are in a piece: what light runs along.
pub const SIDES: [std::ops::RangeInclusive<usize>; 2] = [3..=6, 9..=12];

/// How far the foot of what has left stays from the bar's face, px at 100 %.
pub const APART: f32 = 44.0;

/// How what leaves goes, and what comes back: the damping and the period (1/ω, in seconds) of its spring. The first goes a
/// little too far.
const LEAVES: (f32, f32) = (0.6, 0.085);
const RETURNS: (f32, f32) = (1.0, 0.055);
/// What comes back stays where it is this long, in seconds, while the two reach for each other.
const REACHES: f32 = 0.1;
/// How much of what hangs goes into what it hangs from, to be over its line and no further: it would be seen over what it
/// melts into. px at 100 %, as the next two.
const TUCK: f32 = 1.5;
/// How much wider than its waist it is where it meets the bar, and where it meets what leaves.
const FOOT: f32 = 24.0;
const NECK: f32 = 38.0;
/// The bar's side of it, of all there is between the two.
const LOWER: f32 = 0.45;

/// Both ends of it, one of them leaving or coming back.
#[derive(Clone, Copy, Debug)]
pub struct Drop {
    /// From the bar's face to the foot of the other: under 0 that is over the bar.
    gap: Spring,
    out: bool,
    /// Half of how wide its waist is at its widest, and of the most it may take of the bar's face.
    waist: f32,
    base: f32,
    scale: f32,
    /// How many times slower than it should be: 1, but for whoever wants to look at it.
    slow: f32,
}

impl Drop {
    /// Off the bar, or back to it (not `out`), from `from` px off its face to `to`. The pill it comes from is `long` px along
    /// the bar, with corners of `round`.
    pub fn new(out: bool, (from, to): (f32, f32), (long, round): (f32, f32), scale: f32, slow: f32) -> Self {
        let (damping, period) = if out { LEAVES } else { RETURNS };
        let base = (long / 2.0 - round * 0.8).max(4.0 * scale);
        let gap = Spring { from, to, velocity: 0.0, damping, period: period * slow };
        Drop { gap, out, waist: (long * 0.32).min(54.0 * scale).min(base), base, scale, slow }
    }

    /// The spring of what leaves or comes back: its damping and its period.
    pub fn swing(&self) -> (f32, f32) {
        (self.gap.damping, self.gap.period)
    }

    /// Half of how wide it gets at each end: the bar's, and the other's.
    pub fn wide(&self) -> [f32; 2] {
        [(self.waist + FOOT * self.scale).min(self.base), self.waist + NECK * self.scale]
    }

    /// How long what comes back waits before it moves, in seconds.
    pub fn waits(&self) -> f32 {
        if self.out { 0.0 } else { REACHES * self.slow }
    }

    /// How far off the face its foot is after so many seconds.
    pub fn gap(&self, t: f32) -> f32 {
        self.gap.at((t - self.waits()).max(0.0)).0
    }

    /// When the two touch, if they begin apart, and when that is as wide as it gets.
    fn touches(&self) -> Option<(f32, f32)> {
        let at = if self.out { 0.045 } else { REACHES };
        (self.gap.from > 0.0).then_some((at * self.slow, (at + 0.085) * self.slow))
    }

    /// When it breaks, if they end apart.
    pub fn breaks(&self) -> Option<f32> {
        (self.gap.to > 0.0).then_some(if self.out { 0.3 } else { 0.33 } * self.slow)
    }

    /// How long all of it takes, in seconds.
    pub fn lasts(&self) -> f32 {
        let lasts = match (self.out, self.breaks()) {
            (true, _) => 0.62,
            (false, Some(_)) => 0.58,
            (false, None) => 0.5,
        };
        lasts * self.slow
    }

    /// The water after `t` seconds: the bar's side of it, and the other's.
    pub fn at(&self, t: f32) -> [Piece; 2] {
        let (gap, px) = (self.gap(t).max(0.0), |v: f32| v * self.scale);
        let whole = [LOWER * gap, (1.0 - LOWER) * gap];
        let (mut waist, mut high) = (self.waist, whole);
        let mut round = 0.35;
        if let Some((touches, wide)) = self.touches() {
            if t < touches {
                // Each reaches out for the other.
                let near = ease(t / touches);
                (waist, high, round) = (px(5.0) * near, whole.map(|h| h * near), 1.0);
            } else {
                let joined = ease((t - touches) / (wide - touches));
                (waist, round) = (px(5.0) + (self.waist - px(5.0)) * joined, 1.0 - 0.65 * joined);
            }
        }
        if let Some(breaks) = self.breaks() {
            waist *= 1.0 - (t / breaks).min(1.0).powf(2.2);
            if t >= breaks {
                // And each springs back into its own, with less and less of a swell.
                let since = (t - breaks) / self.slow;
                let left = 1.0 - ease((since - 0.1) / 0.16);
                let swell = |period: f32| (-since / 0.07).exp() * (since * std::f32::consts::TAU / period).cos().abs() * left;
                let gap = self.gap(breaks);
                high = [LOWER * gap * swell(0.24), (1.0 - LOWER) * gap * swell(0.21)];
                (waist, round) = (px(12.0) * (1.0 - (-since / 0.035).exp()), 1.0);
            }
        }
        let [low, up] = high;
        // (As a side of it goes back it is less wide there too: what is left of it at the end is no line.)
        let flare = |most: f32, much: f32, of: f32, all: f32| px(most).min(gap * much) * if all > 0.0 { (of / all).min(1.0) } else { 0.0 };
        let (foot, neck) = (flare(FOOT, 0.9, low, whole[0]), flare(NECK, 1.3, up, whole[1]));
        let part = |of: f32, all: f32| if t < self.breaks().unwrap_or(f32::MAX) { 1.0 } else { (3.0 * of / all.max(0.01)).min(1.0) };
        let (thin, thick) = (waist * part(low, whole[0]), waist * part(up, whole[1]));
        let base = (thin + foot).min(self.base);
        // (The two halves of a whole one go a little into each other: nothing is seen between them. But never past the other
        // one's face; and one that goes back leaves no lump.)
        let (tuck, tip) = (px(TUCK), (1.33 * waist.min(base) * round).min(1.3 * low.min(up)));
        let bottom = piece(base, thin.min(base), low, tip, tuck);
        let top = piece(thick + neck, thick, up, tip, tuck).map(|(along, off)| (along, self.gap(t).max(0.0) - off));
        [bottom, top]
    }

    /// `many` outlines from the first moment to the last, each with its part of the way, 0 to 1.
    pub fn frames(&self, many: usize) -> impl Iterator<Item = (f32, [Piece; 2])> {
        (0..=many).map(move |n| {
            let part = n as f32 / many as f32;
            (part, self.at(part * self.lasts()))
        })
    }
}

/// From 0 to 1, starting and stopping softly.
fn ease(part: f32) -> f32 {
    let part = part.clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// What hangs from a face at 0: half of its width there and at its tip, how far out it goes, how much its tip bulges past
/// that, and how far into the face it goes. One that doesn't come out isn't there at all.
fn piece(base: f32, waist: f32, high: f32, tip: f32, tuck: f32) -> Piece {
    let tuck = tuck.min(high);
    let line = |(a, b): (f32, f32), (c, d): (f32, f32)| [(a + (c - a) / 3.0, b + (d - b) / 3.0), (c - (c - a) / 3.0, d - (d - b) / 3.0), (c, d)];
    let left = [(-base + (base - waist) * 0.62, 0.0), (-waist, high * 0.38), (-waist, high)];
    let [a, b, _] = left;
    let mirror = |(along, off): Point| (-along, off);
    let (inwards, back) = (line((-base, -tuck), (-base, 0.0)), line((base, 0.0), (base, -tuck)));
    let tip = [(-waist, high + tip), (waist, high + tip), (waist, high)];
    let right = [mirror(b), mirror(a), (base, 0.0)];
    let mut all = [(-base, -tuck); 16];
    for (at, points) in [inwards, left, tip, right, back].into_iter().enumerate() {
        all[1 + 3 * at..4 + 3 * at].copy_from_slice(&points);
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Off a pill and back to it, and off one bar and back to it.
    fn all() -> [Drop; 4] {
        [(true, (-36.0, APART)), (false, (APART, -36.0)), (true, (10.0, APART)), (false, (APART, 10.0))].map(|(out, way)| Drop::new(out, way, (200.0, 18.0), 1.0, 1.0))
    }

    /// How far from its face a piece comes out, its tip and all.
    fn reach(piece: &Piece) -> f32 {
        (piece[7].1 - piece[3].1).abs()
    }

    /// It is one piece from when they touch to when it breaks, and two before and after.
    #[test]
    fn it_is_one_until_it_breaks() {
        for drop in all() {
            let (from, to) = (drop.touches().map_or(0.0, |t| t.0), drop.breaks().unwrap_or(f32::MAX));
            for n in 0..=200 {
                let t = drop.lasts() * n as f32 / 200.0;
                let ([low, up], gap) = (drop.at(t), drop.gap(t));
                if gap <= 0.0 {
                    continue;
                }
                let joined = low[6].1 >= up[6].1 - 0.01;
                // (A curve goes three quarters of the way to where its points are.)
                assert!(low[6].1 + 0.75 * (low[7].1 - low[6].1) <= gap + 0.1 && up[6].1 - 0.75 * (up[6].1 - up[7].1) >= -0.1, "past the other's face at {t} of {drop:?}");
                assert_eq!(joined, t >= from && t < to, "{t} of {drop:?}");
            }
        }
    }

    /// Nothing jumps: not when it touches, nor when it breaks (each half goes back from where it was).
    #[test]
    fn no_point_jumps() {
        for drop in all() {
            let mut last = drop.at(0.0);
            for n in 1..=1240 {
                let now = drop.at(drop.lasts() * n as f32 / 1240.0);
                for (was, is) in last.as_flattened().iter().zip(now.as_flattened()) {
                    assert!((was.0 - is.0).hypot(was.1 - is.1) < 4.0, "{was:?} {is:?} at {n} of {drop:?}");
                }
                last = now;
            }
        }
    }

    /// At the end there is nothing between them, if they are apart; and nothing before they reach for each other.
    #[test]
    fn it_leaves_nothing_behind() {
        for drop in all() {
            assert!(drop.at(0.0).iter().all(|piece| reach(piece) < 0.01), "{drop:?}");
            assert!(drop.at(drop.lasts()).iter().all(|piece| reach(piece) < 0.3), "{drop:?}");
        }
    }

    /// It never takes more of the bar than its pill has, however small that is.
    #[test]
    fn it_stays_on_its_pill() {
        for long in [30.0, 60.0, 130.0, 300.0] {
            let drop = Drop::new(true, (-36.0, APART), (long, 18.0), 1.0, 1.0);
            assert!(drop.frames(60).all(|(_, [low, _])| low.iter().all(|p| p.0.abs() <= long / 2.0)), "{long}");
        }
    }

    /// What leaves goes a little past where it stays; what comes back never does.
    #[test]
    fn it_goes_a_little_too_far_only_on_its_way_out() {
        let most = |drop: Drop| (0..=300).map(|n| drop.gap(drop.lasts() * n as f32 / 300.0)).fold(f32::MIN, f32::max);
        let [out, back, ..] = all();
        assert!((APART + 3.0..APART + 14.0).contains(&most(out)), "{}", most(out));
        assert!(most(back) <= APART + 0.01 && (back.gap(back.lasts()) + 36.0).abs() < 0.5);
    }
}
