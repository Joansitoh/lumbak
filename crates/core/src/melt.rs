//! Two pills beside each other that become one, and part again, as two drops of water do: the outline of both at any moment.
//! Pure numbers; the compositor goes from one outline to the next by itself (`compose::Water`), so all have the same points.
//!
//! It is all told along the bar, and off the middle of its height. Where the two face each other they run into each other as
//! far as they are soft: near enough, a neck comes out of both; far enough, it is as thin as nothing and it breaks. The same is
//! asked by the lens for each px of the liquid look (`compose/src/lens.hlsl`, which has [`SOFT`] and [`Moment::field`] too).
//!
//! What moves is five numbers on springs, so that a change of mind goes on from wherever they are.
use crate::spring::Motion;
use std::f32::consts::FRAC_PI_2;
use std::time::{Duration, Instant};

/// (along, off the middle).
pub type Point = (f32, f32);

/// How far off each other two that are wholly soft begin to run together, of their height.
pub const SOFT: f32 = 0.75;
/// Square ends are round this much sooner than they are soft: two flat faces would run together all at once.
pub const ROUNDS: f32 = 6.0;
/// Into how many pieces the way from a pill's edge to its tip goes, and each of its far corners.
const SIDE: usize = 18;
const CORNER: usize = 10;
/// One of the two, from where they meet (or its tip), around its far end and back to there. Closed, it is all of it; left
/// open, the line around it with nothing across the neck.
pub type Half = [Point; 2 * (SIDE + CORNER + 2)];

/// The damping and the period (1/ω, in seconds) of what moves: the pills' far ends, how far apart they are, and how soft.
type Feel = (f32, f32);
const JOINS: [Feel; 3] = [(0.9, 0.055), (0.9, 0.08), (1.0, 0.045)];
/// (Apart, they go a little too far; and they are soft until then, for the neck to have a time of its own.)
const PARTS: [Feel; 3] = [(0.85, 0.055), (0.55, 0.06), (0.7, 0.125)];

/// Where two pills stay, along the bar: two of them, or one.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rest {
    ends: [f32; 2],
    mid: f32,
    /// Between the two; under 0 each goes that far into the other.
    gap: f32,
    soft: f32,
}

impl Rest {
    /// Two, each from there to there.
    pub fn two(left: (f32, f32), right: (f32, f32)) -> Self {
        Rest { ends: [left.0, right.1], mid: (left.1 + right.0) / 2.0, gap: right.0 - left.1, soft: 0.0 }
    }

    /// One, `high` px high, whose two parts meet at `mid`: as far into each other as it takes for nothing of either end to show.
    pub fn one((from, to): (f32, f32), mid: f32, high: f32) -> Self {
        Rest { ends: [from, to], mid, gap: -0.4 * high, soft: 1.0 }
    }

    /// The same, `by` px further along.
    pub fn further(self, by: f32) -> Self {
        Rest { ends: self.ends.map(|end| end + by), mid: self.mid + by, ..self }
    }
}

/// Two pills on their way to be one, or two.
#[derive(Clone, Copy, Debug)]
pub struct Melt {
    ends: [Motion; 2],
    mid: Motion,
    gap: Motion,
    soft: Motion,
    to: Rest,
    high: f32,
    round: f32,
    /// How many times slower than it should be: 1, but for whoever wants to look at it.
    slow: f32,
}

impl Melt {
    /// Still, as `at`, `high` px high and with corners of `round`.
    pub fn new(at: Rest, (high, round): (f32, f32), slow: f32) -> Self {
        let rest = Motion::rest;
        Melt { ends: at.ends.map(rest), mid: rest(at.mid), gap: rest(at.gap), soft: rest(at.soft), to: at, high, round: round.min(high / 2.0), slow }
    }

    /// It goes there, from however it is now.
    pub fn go(&mut self, now: Instant, to: Rest) {
        let [ends, gap, soft] = self.feels(to.soft > 0.0);
        let go = |motion: &mut Motion, to: f32, (damping, period): Feel| _ = motion.go(now, to, damping, period);
        self.ends.iter_mut().zip(to.ends).for_each(|(end, to)| go(end, to, ends));
        go(&mut self.mid, to.mid, ends);
        go(&mut self.gap, to.gap, gap);
        go(&mut self.soft, to.soft, soft);
        self.to = to;
    }

    pub fn to(&self) -> Rest {
        self.to
    }

    fn feels(&self, joins: bool) -> [Feel; 3] {
        if joins { JOINS } else { PARTS }.map(|(damping, period)| (damping, period * self.slow))
    }

    /// The spring of its far ends, for what the pills hold to go with them: the damping and the period.
    pub fn swing(&self, joins: bool) -> (f32, f32) {
        self.feels(joins)[0]
    }

    /// Something of it is on its way.
    pub fn moving(&self, now: Instant) -> bool {
        self.ends.iter().chain([&self.mid, &self.gap, &self.soft]).any(|motion| motion.moving(now))
    }

    pub fn at(&self, now: Instant) -> Moment {
        self.moment(self.ends.map(|end| end.value(now)), self.mid.value(now), self.gap.value(now), self.soft.value(now))
    }

    /// As it stays in the end.
    pub fn last(&self) -> Moment {
        self.moment(self.to.ends, self.to.mid, self.to.gap, self.to.soft)
    }

    fn moment(&self, ends: [f32; 2], mid: f32, gap: f32, soft: f32) -> Moment {
        let (soft, half) = (soft.clamp(0.0, 1.0), self.high / 2.0);
        Moment { ends, mid, gap, soft: soft * SOFT * self.high, facing: self.round + (half - self.round) * (ROUNDS * soft).min(1.0), high: self.high, round: self.round }
    }

    /// How long it takes from `now` until nobody sees it move.
    pub fn lasts(&self, now: Instant) -> Duration {
        const LAST: usize = 40;
        let (last, step) = (self.last().outline(), Duration::from_secs_f32(0.025 * self.slow));
        let there = |n: usize| self.at(now + step * n as u32).outline().as_flattened().iter().zip(last.as_flattened()).all(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1) < 0.2);
        // (From the end: it goes past its place and back.)
        step * (0..LAST).rev().take_while(|n| there(*n)).last().unwrap_or(LAST) as u32
    }

    /// `many` moments and one, from `now` until it is still, each with its part of the way (0 to 1). The last is its rest itself.
    pub fn frames(&self, now: Instant, lasts: Duration, many: usize) -> impl Iterator<Item = (f32, Moment)> {
        (0..=many).map(move |n| {
            let part = n as f32 / many as f32;
            (part, if n == many { self.last() } else { self.at(now + lasts.mul_f32(part)) })
        })
    }
}

/// The two at one moment, px.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// Where the first starts and the second ends.
    pub ends: [f32; 2],
    /// Where they meet; how far apart they are; and how far off each other they begin to run together.
    pub mid: f32,
    pub gap: f32,
    pub soft: f32,
    /// Their corners there. (Square pills round theirs off as they reach for each other.)
    facing: f32,
    high: f32,
    round: f32,
}

impl Moment {
    /// The same, `by` px in from its edge.
    pub fn inside(self, by: f32) -> Self {
        let [from, to] = self.ends;
        let less = |round: f32| (round - by).max(0.0);
        Moment { ends: [from + by, to - by], gap: self.gap + 2.0 * by, facing: less(self.facing), high: self.high - 2.0 * by, round: less(self.round), ..self }
    }

    /// How far out of the two a point is, `far` px along from where they meet: under 0, inside. As if neither had another end.
    fn field(&self, far: f32, off: f32) -> f32 {
        let of = |past: f32| {
            let (a, b) = (past + self.facing, off - self.high / 2.0 + self.facing);
            a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - self.facing
        };
        let (one, two) = (of(self.gap / 2.0 - far), of(self.gap / 2.0 + far));
        let near = (self.soft - (one - two).abs()).max(0.0);
        one.min(two) - if near > 0.0 { near * near / (4.0 * self.soft) } else { 0.0 }
    }

    /// Half of how high the water is where they meet: none, and they are two.
    pub fn waist(&self) -> f32 {
        self.half_at(0.0)
    }

    fn half_at(&self, far: f32) -> f32 {
        let half = self.high / 2.0;
        if self.field(far, half) <= 0.0 { half } else { last(half, |off| self.field(far, off) <= 0.0) }
    }

    pub fn outline(&self) -> [Half; 2] {
        // The two are the same seen from where they meet, but for how long they are.
        let near = (self.gap / 2.0 + self.facing).max(0.0);
        let two = self.field(0.0, 0.0) > 0.0;
        // (The nearest that is still in it.)
        let tip = if two { near - last(near, |by| self.field(near - by, 0.0) <= 0.0) } else { 0.0 };
        let side: [Point; SIDE + 1] = std::array::from_fn(|n| {
            let far = near + (tip - near) * (FRAC_PI_2 * n as f32 / SIDE as f32).sin();
            (far, if two && n == SIDE { 0.0 } else { self.half_at(far) })
        });
        [(self.mid - self.ends[0], -1.0), (self.ends[1] - self.mid, 1.0)].map(|(long, way)| {
            let (half, inner) = (self.high / 2.0, long - self.round);
            let corner = |n: usize| {
                let (sin, cos) = (FRAC_PI_2 * n as f32 / CORNER as f32).sin_cos();
                (inner + self.round * sin, half - self.round * (1.0 - cos))
            };
            // (A short one's far corner is never passed.)
            let side = side.map(|(far, off)| (far.min(inner.max(tip)), off));
            let mut all = [(0.0, 0.0); 2 * (SIDE + CORNER + 2)];
            let back = side.iter().rev().copied().chain((0..=CORNER).map(corner));
            for (n, (far, off)) in back.enumerate() {
                all[n] = (self.mid + way * far, -off);
                all[all.len() - 1 - n] = (self.mid + way * far, off);
            }
            all
        })
    }
}

/// The last of 0 to `most` that is `good`, if all before it are.
fn last(most: f32, good: impl Fn(f32) -> bool) -> f32 {
    let (mut from, mut to) = (0.0, most);
    for _ in 0..16 {
        let half = (from + to) / 2.0;
        if good(half) { from = half } else { to = half }
    }
    from
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Long pills and a short one, of each height, with round corners, less round ones and square ones, near and far.
    fn all() -> impl Iterator<Item = (Melt, Rest, Rest)> {
        [(36.0, 18.0), (36.0, 7.0), (36.0, 0.0), (44.0, 22.0), (72.0, 36.0)].into_iter().flat_map(|(high, round)| {
            [(4.0, 240.0), (8.0, 90.0), (16.0, 80.0)].into_iter().flat_map(move |(gap, long)| {
                let two = Rest::two((500.0, 700.0), (700.0 + gap, 700.0 + gap + long));
                let one = Rest::one((508.0, 692.0 + long), 690.0, high);
                [(two, one), (one, two)].map(|(from, to)| (Melt::new(from, (high, round), 1.0), from, to))
            })
        })
    }

    fn after(from: Instant, ms: u64) -> Instant {
        from + Duration::from_millis(ms)
    }

    /// How far out of a pill a point is, or in it.
    fn out_of(((from, to), high, round): ((f32, f32), f32, f32), (along, off): Point) -> f32 {
        let (a, b) = ((along - (from + to) / 2.0).abs() - (to - from) / 2.0 + round, off.abs() - high / 2.0 + round);
        a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - round
    }

    /// Each half goes away from where they meet over one side of its middle and comes back under it, as high at any place on one
    /// as on the other, on its own side of where they meet and never higher than the bar: closed, and it crosses nothing.
    fn sound(moment: &Moment, high: f32) {
        for (half, way) in moment.outline().iter().zip([-1.0, 1.0]) {
            let (over, under) = half.split_at(half.len() / 2);
            assert!(over.is_sorted_by(|a, b| (b.0 - a.0) * way >= -0.01), "{moment:?}");
            assert!(over.iter().zip(under.iter().rev()).all(|(a, b)| a.0 == b.0 && a.1 == -b.1 && a.1 <= 0.0), "{moment:?}");
            assert!(half.iter().all(|p| p.1.abs() <= high / 2.0 + 0.001 && (p.0 - moment.mid) * way >= 0.0), "{moment:?}");
            assert_eq!(over[0].0 == moment.mid && over[0].1 < 0.0, moment.waist() > 0.0, "{moment:?}");
        }
    }

    #[test]
    fn it_is_closed_and_crosses_nothing_at_any_moment() {
        let now = Instant::now();
        for (mut melt, _, to) in all() {
            melt.go(now, to);
            (0..=90).map(|n| melt.at(after(now, n * 8))).for_each(|moment| {
                sound(&moment, melt.high);
                sound(&moment.inside(0.5), melt.high - 1.0);
            });
        }
    }

    /// It begins and ends as the pills are, to a tenth of a px.
    #[test]
    fn it_begins_and_ends_as_the_pills_are() {
        let now = Instant::now();
        for (mut melt, from, to) in all() {
            let first = melt.at(now);
            melt.go(now, to);
            let lasts = melt.lasts(now);
            let last = melt.frames(now, lasts, 40).last().unwrap().1;
            for (moment, rest) in [(first, from), (last, to)] {
                let [left, right] = moment.outline();
                let (high, round) = (melt.high, melt.round);
                let whole = (rest.ends[0], rest.ends[1]);
                let pills = if rest.soft > 0.0 { [whole; 2] } else { [(whole.0, rest.mid - rest.gap / 2.0), (rest.mid + rest.gap / 2.0, whole.1)] };
                for (half, pill) in [left, right].iter().zip(pills) {
                    assert!(half.iter().all(|p| out_of((pill, high, round), *p).abs() < 0.1 || p.1 == 0.0 && (p.0 - pill.0).abs().min((p.0 - pill.1).abs()) < 0.1), "{rest:?} {half:?}");
                }
            }
            // And what goes before that end is already there.
            let near = melt.at(now + lasts).outline();
            assert!(near.as_flattened().iter().zip(last.outline().as_flattened()).all(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1) < 0.2));
            assert!((0.3..0.65).contains(&lasts.as_secs_f32()), "{lasts:?} {to:?}");
        }
    }

    /// They touch once, or break once.
    #[test]
    fn it_joins_once_and_breaks_once() {
        let now = Instant::now();
        for (mut melt, _, to) in all() {
            melt.go(now, to);
            let whole: Vec<bool> = (0..500).map(|n| melt.at(after(now, n * 2)).waist() > 0.0).collect();
            assert_eq!(whole.windows(2).filter(|two| two[0] != two[1]).count(), 1, "{to:?}");
            assert_eq!(*whole.last().unwrap(), to.soft > 0.0);
        }
    }

    /// Nothing of it jumps, nor when it is told to go back in the middle of it, as often as that is.
    #[test]
    fn a_change_of_mind_goes_on_from_where_it_is() {
        let start = Instant::now();
        let far = |a: &Moment, b: &Moment| (a.gap - b.gap).abs().max((a.mid - b.mid).abs()).max((a.ends[0] - b.ends[0]).abs()).max((a.ends[1] - b.ends[1]).abs()).max((a.waist() - b.waist()).abs());
        for (mut melt, from, to) in all() {
            let (mut now, mut last) = (start, melt.at(start));
            for (n, wait) in [70, 40, 130, 20, 90, 700].into_iter().enumerate() {
                melt.go(now, if n % 2 == 0 { to } else { from });
                for _ in 0..wait * 4 {
                    let next = melt.at(now);
                    // (The waist goes the fastest as it is born and as it breaks.)
                    assert!(far(&last, &next) < 0.11 * melt.high, "{last:?} {next:?}");
                    (last, now) = (next, now + Duration::from_micros(250));
                }
            }
            assert!(far(&last, &melt.last()) < 0.1, "nothing is left behind");
        }
    }

    /// Apart, they go a little further than they stay.
    #[test]
    fn it_goes_a_little_too_far_as_it_parts() {
        let now = Instant::now();
        let mut melt = Melt::new(Rest::one((0.0, 300.0), 200.0, 36.0), (36.0, 18.0), 1.0);
        melt.go(now, Rest::two((0.0, 200.0), (208.0, 310.0)));
        let most = (0..300).map(|n| melt.at(after(now, n * 2)).gap).fold(0.0, f32::max);
        assert!((9.5..14.0).contains(&most), "{most}");
    }
}
