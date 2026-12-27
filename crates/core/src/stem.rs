//! A panel that has come out of a pill and stays joined to it: the outline of both as one, at any moment of the way. The pill stays
//! as it is and goes on up into the panel's foot, round where the two meet; the panel may be wider than it, or not, on each side.
//! Pure numbers, laid out for a bar at the bottom; the compositor goes from one outline to the next (`compose::Stem`), so all have
//! as many points.

/// (along the bar, down the screen).
pub type Point = (f32, f32);

/// A first point and then curves, three points each: a line and a corner for each of the eight, but that the first has no line.
pub type Outline = [Point; 1 + 3 + 7 * 6];

/// How much of the way from where a corner starts to its tip a curve's own points leave: a quarter of a circle.
const CURVE: f32 = 0.448;

/// One of the two: where it is, and how round.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Body {
    pub from: f32,
    pub to: f32,
    pub top: f32,
    pub foot: f32,
    pub round: f32,
}

/// Whether the panel is over enough of the pill to be joined to it.
pub fn joins(pill: &Body, panel: &Body) -> bool {
    pill.to.min(panel.to) - pill.from.max(panel.from) >= (pill.to - pill.from) / 2.0
}

/// Where the panel begins: nothing yet, all along the top of its pill.
pub fn begins(pill: &Body) -> Body {
    Body { foot: pill.top, ..*pill }
}

/// A corner of the outline before it is rounded: where, how round, and where the line comes from and goes to.
struct Corner {
    at: Point,
    round: f32,
    before: Point,
    after: Point,
}

const UP: Point = (0.0, -1.0);
const DOWN: Point = (0.0, 1.0);
const IN: Point = (-1.0, 0.0);
const OUT: Point = (1.0, 0.0);

/// The corners of one side, from the pill's foot to the panel's top: "along" is how far out from between the two. `a` is the pill's
/// side and `b` the panel's; `join` is how round it is where they meet.
fn side(pill: &Body, panel: &Body, (a, b): (f32, f32), join: f32, inside: f32) -> [Corner; 4] {
    let (foot, under) = (pill.foot, panel.foot.min(pill.foot));
    let top = panel.top.min(under);
    let more = b - a;
    // (As the panel is no wider than its pill, all of the side is one line, for its top corner to be as round as it can.)
    let line = (1.0 - more.abs() / panel.round.max(1.0)).max(0.0);
    let less = |round: f32| (round - inside).max(0.0);
    let last = |round: f32| Corner { at: (b - inside, top + inside), round: less(round), before: DOWN, after: IN };
    if more >= 0.0 {
        // Up from the pill into the panel's foot, out along that and around.
        let low = pill.round.min((foot - under).max(0.0));
        let fits = (more / (join + panel.round).max(1.0)).min(1.0);
        let joint = (join * fits).min(foot - under - low);
        let round = (panel.round * fits).min((under - top) / 2.0);
        let high = panel.round.min(under - top - round + line * (foot - low - under));
        [
            Corner { at: (a - inside, foot - inside), round: less(low), before: IN, after: UP },
            Corner { at: (a - inside, under - inside), round: joint + inside * fits, before: DOWN, after: OUT },
            Corner { at: (b - inside, under - inside), round: less(round), before: IN, after: UP },
            last(high),
        ]
    } else {
        // Around the pill's own top, in along that and up the panel's side.
        let (shut, tall) = (pill.top.min(foot), (foot - pill.top).max(0.0));
        let fits = (-more / (join + pill.round).max(1.0)).min(1.0);
        let round = (pill.round * fits).min(tall / 2.0);
        let low = pill.round.min(tall - round);
        let top = top.min(shut);
        let joint = (join * fits).min((shut - top) / 2.0);
        let high = panel.round.min(shut - top - joint + line * (tall - low - round));
        [
            Corner { at: (a - inside, foot - inside), round: less(low), before: IN, after: UP },
            Corner { at: (a - inside, shut + inside), round: less(round), before: DOWN, after: IN },
            Corner { at: (b - inside, shut + inside), round: joint + inside * fits, before: OUT, after: UP },
            Corner { at: (b - inside, top + inside), ..last(high) },
        ]
    }
}

/// The two as one, `inside` px in from its edge: up the right side and down the left one, to be closed.
pub fn outline(pill: &Body, panel: &Body, join: f32, inside: f32) -> Outline {
    let middle = (pill.from.max(panel.from) + pill.to.min(panel.to)) / 2.0;
    let right = side(pill, panel, (pill.to - middle, panel.to - middle), join, inside).map(|corner| (1.0, corner));
    let mut left = side(pill, panel, (middle - pill.from, middle - panel.from), join, inside).map(|corner| (-1.0, corner));
    left.reverse();
    let mut all = [(0.0, 0.0); 1 + 3 + 7 * 6];
    let mut n = 0;
    for (way, Corner { at, round, before, after }) in right.into_iter().chain(left) {
        let on = |to: Point, by: f32| (middle + way * (at.0 + to.0 * by), at.1 + to.1 * by);
        let (one, other) = if way > 0.0 { (before, after) } else { (after, before) };
        let start = on(one, round);
        if n == 0 {
            all[0] = start;
            n = 1;
        } else {
            let last = all[n - 1];
            let part = |much: f32| (last.0 + (start.0 - last.0) * much, last.1 + (start.1 - last.1) * much);
            all[n..n + 3].copy_from_slice(&[part(1.0 / 3.0), part(2.0 / 3.0), start]);
            n += 3;
        }
        all[n..n + 3].copy_from_slice(&[on(one, round * CURVE), on(other, round * CURVE), on(other, round)]);
        n += 3;
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const PILL: Body = Body { from: 800.0, to: 1000.0, top: 1000.0, foot: 1040.0, round: 20.0 };

    /// Panels over all of it, past only one of its ends, narrower than it, and as wide.
    fn panels() -> [Body; 6] {
        [(560.0, 1240.0), (860.0, 1500.0), (300.0, 960.0), (850.0, 950.0), (800.0, 1000.0), (800.0, 1400.0)].map(|(from, to)| Body { from, to, top: 300.0, foot: 990.0, round: 28.0 })
    }

    fn part(panel: &Body, along: f32, off: f32) -> Body {
        let (was, goes) = (begins(&PILL), |a: f32, b: f32, part: f32| a + (b - a) * part);
        Body { from: goes(was.from, panel.from, along), to: goes(was.to, panel.to, along), top: goes(was.top, panel.top, off), foot: goes(was.foot, panel.foot, off), round: goes(was.round, panel.round, off) }
    }

    /// Whether a point is in the outline, its curves as lines through their points.
    fn has(all: &Outline, (x, y): Point) -> bool {
        (0..all.len()).filter(|n| {
            let ((ax, ay), (bx, by)) = (all[*n], all[(n + 1) % all.len()]);
            (ay > y) != (by > y) && x < ax + (y - ay) * (bx - ax) / (by - ay)
        }).count() % 2 == 1
    }

    fn ends(all: &Outline) -> [f32; 4] {
        all.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |[x, y, to, foot], p| [x.min(p.0), y.min(p.1), to.max(p.0), foot.max(p.1)])
    }

    /// Before it goes it is the pill, round corners and all.
    #[test]
    fn it_begins_as_its_pill() {
        for panel in panels() {
            let all = outline(&PILL, &part(&panel, 0.0, 0.0), 12.0, 0.0);
            assert_eq!(ends(&all), [800.0, 1000.0, 1000.0, 1040.0]);
            for (x, y) in [(801.0, 1001.0), (999.0, 1001.0), (801.0, 1039.0), (999.0, 1039.0)] {
                assert!(!has(&all, (x, y)), "{x} {y}");
            }
            assert!(has(&all, (801.0, 1020.0)) && has(&all, (900.0, 1001.0)));
        }
    }

    /// Out, it has all of both and what is between them, and nothing beside the pill; half a px in, half a px less.
    #[test]
    fn it_is_one_with_the_pill() {
        for panel in panels() {
            assert!(joins(&PILL, &panel));
            for inside in [0.0, 0.5] {
                let all = outline(&PILL, &panel, 12.0, inside);
                let whole = [panel.from.min(PILL.from), panel.top, panel.to.max(PILL.to), PILL.foot];
                for (seen, (is, way)) in ends(&all).into_iter().zip(whole.into_iter().zip([1.0, 1.0, -1.0, -1.0])) {
                    assert!((seen - is - way * inside).abs() < 0.01, "{panel:?} {seen} {is}");
                }
            }
            let all = outline(&PILL, &panel, 12.0, 0.0);
            let middle = (panel.from.max(PILL.from) + panel.to.min(PILL.to)) / 2.0;
            assert!([310.0, 600.0, 985.0, 995.0, 1030.0].into_iter().all(|y| has(&all, (middle, y))), "{panel:?}");
            assert!(!has(&all, (PILL.from - 20.0, 1015.0)) && !has(&all, (PILL.to + 20.0, 1015.0)), "{panel:?}");
            assert!(!has(&all, (panel.from + 1.0, 301.0)) && !has(&all, (panel.to - 1.0, 301.0)), "{panel:?}");
        }
    }

    /// From one moment to the next no point of it jumps, the two sides never cross, and it never goes out of what the two take.
    #[test]
    fn nothing_of_it_jumps_on_the_way() {
        for panel in panels() {
            let mut last: Option<Outline> = None;
            for n in 0..=600 {
                // (Up goes ahead of along, and a little past its place.)
                let t = n as f32 / 600.0;
                let (along, off) = (t * t * (3.0 - 2.0 * t), 1.03 * (t * std::f32::consts::FRAC_PI_2 * 1.1).sin());
                let now = part(&panel, along, off);
                let all = outline(&PILL, &now, 12.0, 0.0);
                assert!(all.iter().all(|p| p.0.is_finite() && p.1.is_finite()), "{now:?}");
                let [x, y, to, foot] = ends(&all);
                assert!(x >= now.from.min(PILL.from) - 0.01 && to <= now.to.max(PILL.to) + 0.01 && y >= now.top - 0.01 && foot <= PILL.foot + 0.01, "{now:?}");
                if let Some(last) = last {
                    let far = last.iter().zip(&all).map(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1)).fold(0.0, f32::max);
                    assert!(far < 8.0, "{far} at {t}: {now:?}");
                }
                last = Some(all);
            }
        }
    }

    #[test]
    fn far_from_its_pill_it_is_not_joined() {
        assert!(!joins(&PILL, &Body { from: 960.0, to: 1500.0, ..panels()[0] }) && !joins(&PILL, &Body { from: 100.0, to: 700.0, ..panels()[0] }));
    }
}
