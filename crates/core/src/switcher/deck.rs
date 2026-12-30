//! The switcher's carousel: windows stacked in depth, the chosen one in front and the rest behind it at both sides. How
//! big each is, how far from the middle, and what distance does to it. What moves them is `lumbak_compose::Deck`, by
//! the same curves, which it writes from the numbers here.
//!
//! Distance is counted in places: 0 is the front, 1 the next one, and between two of them a window is on its way.
//!
//! **Which is over which changes halfway**, when the one that comes and the one that goes are as far as each other. So that
//! nobody sees it, they don't touch then: a window leaves the front fast and shrinks on its way, and one that comes
//! does the same backwards ([`out`]).
use crate::settings::AltTabSize;

/// So many at each side of the front are seen, and made. (Each is a live picture of a window, redrawn at every frame while it
/// moves; of a third one hardly an edge was seen.)
pub const NEAR: usize = 2;
/// A jump longer than this is made as if it were this long: what was there and what comes don't meet, and nothing between
/// them has to be made.
pub const SPAN: f32 = 2.0 * NEAR as f32 + 1.0;
/// The order changes this long after they were told to go, ms: they are halfway then (a timer is up to 16 ms late).
pub const HALF: u32 = 75;

/// How much smaller each place makes it: as things do as they go away.
pub const DEPTH: f32 = 0.25;
/// How dark each place makes it, and the darkest.
pub const DARK: (f32, f32) = (0.22, 0.6);
/// How far it is seen: whole to the first, gone at the second.
pub const SEEN: (f32, f32) = (2.0, 2.9);
/// Of the way to the first place, how much is even and how fast the rest is ended.
pub const WAY: (f32, f32) = (0.3, 3.2);

/// How high the front one is, small, medium and large, logical px; and how wide it is at the most, over that.
const HIGH: [f32; 3] = [260.0, 360.0, 480.0];
const WIDEST: f32 = 1.9;
/// The least a window's place measures, for its icon and its X, logical px.
const LEAST: f32 = 96.0;
/// How much of it is behind the one before, at the first place and past it.
const BEHIND: (f32, f32) = (0.36, 0.62);

/// How big a window is so far away, of what it is in front.
pub fn small(away: f32) -> f32 {
    1.0 / (1.0 + DEPTH * away.abs())
}

/// How far from the middle it is so far away, of what it is at the first place.
pub fn out(away: f32) -> f32 {
    let away = away.abs();
    WAY.0 * away + (1.0 - WAY.0) * (1.0 - (1.0 - away.min(1.0)).powf(WAY.1))
}

/// How high the front one may be, px: as `size` says, if all of the carousel is in `room` then whichever is in front. `windows` are
/// their sizes. (It is asked once: nothing changes its size while it is open.)
pub fn high(windows: &[(f32, f32)], room: (f32, f32), size: AltTabSize, scale: f32) -> f32 {
    // For one px of height: how wide each is, and the most that is seen at one side of the middle.
    let wide: Vec<f32> = windows.iter().map(|(w, h)| (w / h.max(1.0)).clamp(0.1, WIDEST)).collect();
    let most = (0..wide.len())
        .flat_map(|at| (at.saturating_sub(NEAR)..=at + NEAR).filter(|&n| n < wide.len()).map(move |n| (at, n)))
        .map(|(at, n)| rest(&wide, at, n).abs() + wide[n] * small(n.abs_diff(at) as f32) / 2.0)
        .fold(0.1, f32::max);
    (HIGH[size as usize] * scale).min(room.1).min(room.0 / (2.0 * most))
}

/// How big each window is in front, px (even, so that its middle is a whole one): in its own proportions, in a box `high` for all of
/// them, never bigger than it is.
pub fn sizes(windows: &[(f32, f32)], high: f32, scale: f32) -> Vec<(f32, f32)> {
    let even = |v: f32| 2.0 * (v.max((LEAST * scale).min(high)) / 2.0).floor().max(1.0);
    windows
        .iter()
        .map(|&(w, h)| {
            let k = (high / h.max(1.0)).min(high * WIDEST / w.max(1.0)).min(1.0);
            (even(w * k), even(h * k))
        })
        .collect()
}

/// Where window `n` rests with `at` in front: its middle, from the front's. `wide` is how wide each is in front.
pub fn rest(wide: &[f32], at: usize, n: usize) -> f32 {
    let half = wide[at] / 2.0;
    let (mut edge, mut middle) = (half, 0.0);
    for away in 1..=n.abs_diff(at) {
        let w = wide[if n > at { at + away } else { at - away }] * small(away as f32);
        // Never past the middle: those of one side are not to meet those of the other.
        let inner = (edge - w * if away == 1 { BEHIND.0 } else { BEHIND.1 }).max(0.0);
        middle = inner + w / 2.0;
        edge = edge.max(inner + w);
    }
    if n < at { -middle } else { middle }
}

/// How far out the first place is for window `n`, with `at` in front: what [`out`] is times of. For the one in front, what it will
/// be when it leaves for the next.
pub fn reach(wide: &[f32], at: usize, n: usize) -> f32 {
    if n != at {
        return rest(wide, at, n).abs() / out(n.abs_diff(at) as f32);
    }
    let next = if at + 1 < wide.len() { at + 1 } else { at.saturating_sub(1) };
    if next == at { 0.0 } else { rest(wide, next, n).abs() }
}

/// The window under a point, `x` and `y` from the middle of the front one: the nearest of those there.
pub fn hit(sizes: &[(f32, f32)], at: usize, (x, y): (f32, f32)) -> Option<usize> {
    let wide: Vec<f32> = sizes.iter().map(|s| s.0).collect();
    (0..=NEAR).flat_map(|away| [at.checked_sub(away), at.checked_add(away)]).flatten().filter(|&n| n < sizes.len()).find(|&n| {
        let k = small(n.abs_diff(at) as f32) / 2.0;
        (x - rest(&wide, at, n)).abs() <= sizes[n].0 * k && y.abs() <= sizes[n].1 * k
    })
}

/// How far to move what is there at once, for a jump of `by` places to go on from closer.
pub fn skip(by: f32) -> f32 {
    by - by.clamp(-SPAN, SPAN)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHAPES: [(f32, f32); 6] = [(1920.0, 1040.0), (900.0, 600.0), (420.0, 980.0), (3400.0, 700.0), (300.0, 200.0), (700.0, 700.0)];

    /// Every run of four of those shapes, one of each kind after another.
    fn runs() -> impl Iterator<Item = Vec<(f32, f32)>> {
        (0..6usize.pow(4)).map(|n| (0..4).map(|k| SHAPES[n / 6usize.pow(k) % 6]).collect())
    }

    fn sizes_in(windows: &[(f32, f32)], room: (f32, f32), size: AltTabSize, scale: f32) -> Vec<(f32, f32)> {
        sizes(windows, high(windows, room, size, scale), scale)
    }

    #[test]
    fn all_of_it_fits_whichever_is_in_front() {
        for windows in runs() {
            for (room, scale) in [((1766.0, 700.0), 1.0), ((1100.0, 1200.0), 1.5), ((3500.0, 1500.0), 2.0)] {
                let sizes = sizes_in(&windows, room, AltTabSize::Large, scale);
                let wide: Vec<f32> = sizes.iter().map(|s| s.0).collect();
                for (at, n) in (0..4usize).flat_map(|at| (0..4).map(move |n| (at, n))).filter(|&(at, n)| at.abs_diff(n) <= NEAR) {
                    let edge = rest(&wide, at, n).abs() + wide[n] * small(n.abs_diff(at) as f32) / 2.0;
                    // (Tiny ones may take their least.)
                    assert!(edge <= room.0 / 2.0 + LEAST * scale, "{windows:?} in {room:?}: {edge}");
                }
                assert!(sizes.iter().all(|s| s.1 <= room.1 && s.0 % 2.0 == 0.0 && s.1 % 2.0 == 0.0));
            }
        }
    }

    #[test]
    fn each_keeps_its_proportions_in_the_same_height() {
        let sizes = sizes_in(&SHAPES, (6000.0, 2000.0), AltTabSize::Medium, 1.0);
        assert_eq!((sizes[1], sizes[2], sizes[4]), ((540.0, 360.0), (154.0, 360.0), (300.0, 200.0)), "one, a tall one, and a small one as it is");
        assert_eq!(sizes[3].0, 684.0, "a very wide one is lower");
    }

    #[test]
    fn each_place_is_further_out_and_shows_something() {
        for windows in runs() {
            let wide: Vec<f32> = sizes_in(&windows, (1766.0, 700.0), AltTabSize::Medium, 1.0).iter().map(|s| s.0).collect();
            let edge = |n: usize| rest(&wide, 0, n) + wide[n] * small(n as f32) / 2.0;
            assert!(rest(&wide, 0, 1) - wide[1] * small(1.0) / 2.0 >= -0.01, "{wide:?}: past the middle");
            assert!(edge(1) > wide[0] / 2.0 + 20.0, "{wide:?}: the next is hidden");
        }
    }

    /// Halfway, and as early and as late as the timer may be, the one that comes and the one that goes don't touch.
    #[test]
    fn they_pass_each_other_without_touching() {
        for windows in runs() {
            let wide: Vec<f32> = sizes_in(&windows, (1766.0, 700.0), AltTabSize::Medium, 1.0).iter().map(|s| s.0).collect();
            let (goes, comes) = (reach(&wide, 2, 1), reach(&wide, 1, 2));
            for left in [0.44, 0.5, 0.55] {
                let apart = out(1.0 - left) * goes + out(left) * comes;
                let touch = (wide[1] * small(1.0 - left) + wide[2] * small(left)) / 2.0;
                assert!(apart >= touch - 1.0, "{wide:?} with {left} to go: {apart} of {touch}");
            }
        }
    }

    #[test]
    fn the_one_that_leaves_the_front_needs_no_other_reach() {
        let wide = [500.0, 300.0, 640.0];
        assert_eq!(reach(&wide, 0, 0), reach(&wide, 1, 0));
        assert_eq!(reach(&wide, 2, 2), reach(&wide, 1, 2), "from the last it goes back");
        assert_eq!(reach(&wide[..1], 0, 0), 0.0);
    }

    #[test]
    fn a_click_is_for_the_nearest_there() {
        let sizes = [(600.0, 400.0); 5];
        assert_eq!(hit(&sizes, 2, (0.0, 0.0)), Some(2));
        assert_eq!(hit(&sizes, 2, (299.0, 199.0)), Some(2), "the front one is over the next");
        assert_eq!((hit(&sizes, 2, (320.0, 0.0)), hit(&sizes, 2, (-320.0, 0.0))), (Some(3), Some(1)));
        assert_eq!(hit(&sizes, 2, (320.0, 180.0)), None, "the next is lower");
        assert_eq!((hit(&sizes, 0, (-320.0, 0.0)), hit(&[], 0, (0.0, 0.0))), (None, None));
    }

    #[test]
    fn a_long_jump_is_made_short() {
        assert_eq!([skip(1.0), skip(-5.0), skip(-23.0), skip(12.0)], [0.0, 0.0, -18.0, 7.0]);
    }
}
