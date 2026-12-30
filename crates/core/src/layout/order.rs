//! Things in a row put in another order by hand: where one that is dragged lands among the others,
//! and what the order is then. The bar's parts and its apps go by the same rules, and the quick settings' tiles.

use crate::settings::StartSide;

/// How far the pointer goes along the row before a press is a drag, px at 100 %. (v1's.)
pub const TRAVEL: f32 = 6.0;

/// The place among `row` (the left and the width of each thing, in their order, as they were when it
/// was taken) of the one at `held`, with its left now at `x`. Another gives way when the side that
/// comes at it is past its middle: a wide one needs no longer way than a narrow one, and as what
/// is asked about stays still, nothing trembles at a border.
pub fn lands(row: &[(f32, f32)], held: usize, x: f32) -> usize {
    let Some(right) = row.get(held).map(|(_, wide)| x + wide) else { return held };
    let before = |&(i, (left, wide)): &(usize, &(f32, f32))| {
        let middle = left + wide / 2.0;
        if i < held { middle < x } else { i > held && middle < right }
    };
    row.iter().enumerate().filter(before).count()
}

/// The one at `from` goes to the place `to` (past the end is the end), and those between move up by one.
pub fn shift<T>(list: &mut [T], from: usize, to: usize) {
    let to = to.min(list.len().saturating_sub(1));
    if from >= list.len() {
        return;
    }
    if from < to { list[from..=to].rotate_left(1) } else { list[to..=from].rotate_right(1) }
}

/// By that, the least first, and two alike as they came. For the few things of a list that is always short: `sort_by_key` costs
/// 3.5 KB of program for each kind of thing that is sorted.
// ponytail: each one goes up past those before it, n² steps; what can be hundreds is `sort_by_key`'s.
pub fn few<T, K: Ord>(list: &mut [T], key: impl Fn(&T) -> K) {
    for n in 1..list.len() {
        let mut at = n;
        while at > 0 && key(&list[at]) < key(&list[at - 1]) {
            list.swap(at, at - 1);
            at -= 1;
        }
    }
}

/// Which end of the apps the Start button lands at, let go with its middle at `middle` of a pill that long: that of the half it is on.
/// In the very middle, as where there are no apps, it stays at the one it is at.
pub fn start_side(middle: f32, long: f32, now: StartSide) -> StartSide {
    // (Within what rounding to whole px may take it off.)
    match middle - long / 2.0 {
        past if past > 1.0 => StartSide::End,
        past if past < -1.0 => StartSide::Start,
        _ => now,
    }
}

/// How many of the things of a row are at its left end, and how many at its right one. The rest are in the middle.
pub type Cuts = (usize, usize);

/// Where each of `widths` starts, in their order, on a row `wide` px long, `air` from its ends and `gap` from one to the next
/// (one of no width takes none): some at each end, and the rest in one run in the middle of it, or as near to it as those at
/// the ends leave it. With no room for all they go one after another from the start, and past the end.
pub fn places<const N: usize>(widths: [f32; N], (left, right): Cuts, wide: f32, gap: f32, air: f32) -> [f32; N] {
    let right = N - right.min(N);
    let left = left.min(right);
    // How long a run of them is, with the gap that parts it from what comes next.
    let run = |some: &[f32]| some.iter().filter(|w| **w > 0.0).map(|w| w + gap).sum::<f32>();
    let (own, last) = (run(&widths[left..right]), wide - air - run(&widths[right..]) + gap);
    let middle = ((wide - own + gap) / 2.0).round().min(last - own).max(air + run(&widths[..left]));
    let mut x = air;
    std::array::from_fn(|n| {
        if n == right {
            x = last.max(if left < right { x.max(middle) } else { x });
        } else if n == left {
            x = middle;
        }
        let here = x;
        if widths[n] > 0.0 {
            x += widths[n] + gap;
        }
        here
    })
}

/// Those that start `at`, with the one at `held` `by` px longer on one side of it: the others on that side make room, no more than
/// it takes, and nothing on the other one moves. (They may go past the end of the row: that is for who asks to look at.)
pub fn stretch<const N: usize>(mut at: [f32; N], widths: [f32; N], held: usize, by: f32, before: bool, gap: f32) -> [f32; N] {
    if before {
        at[held] -= by;
        let mut next = at[held];
        for n in (0..held).rev().filter(|n| widths[*n] > 0.0) {
            at[n] = at[n].min(next - gap - widths[n]);
            next = at[n];
        }
    } else {
        let mut end = at[held] + widths[held] + by;
        for n in (held + 1..N).filter(|n| widths[*n] > 0.0) {
            at[n] = at[n].max(end + gap);
            end = at[n] + widths[n];
        }
    }
    at
}

/// Where the one at `held` goes in such a row, with its middle now at `x`: its place in the order, and the cuts with it there. Of
/// all the places that it could have, at an end that is empty too, it is the one whose middle is the nearest. As that asks nothing
/// of where the others are now, nothing trembles at a border.
pub fn finds<const N: usize>(widths: [f32; N], held: usize, cuts: Cuts, x: f32, wide: f32, gap: f32, air: f32) -> (usize, Cuts) {
    let (in_left, in_right) = (held < cuts.0, held >= N - cuts.1);
    let (left, right) = (cuts.0 - usize::from(in_left), cuts.1 - usize::from(in_right));
    let far = |(to, cuts): (usize, Cuts)| {
        let mut row = widths;
        shift(&mut row, held, to);
        (places(row, cuts, wide, gap, air)[to] + row[to] / 2.0 - x).abs()
    };
    let at_left = (0..=left).map(|to| (to, (left + 1, right)));
    let at_right = (N - 1 - right..N).map(|to| (to, (left, right + 1)));
    let between = (left..=N - 1 - right).map(|to| (to, (left, right)));
    at_left.chain(between).chain(at_right).fold((held, cuts), |best, one| if far(one) < far(best) { one } else { best })
}

/// `order` once those that show go as in `shown`. One that doesn't show keeps its place.
pub fn among<T: Copy + PartialEq>(order: &mut [T], shown: &[T]) {
    for (place, next) in order.iter_mut().filter(|one| shown.contains(one)).zip(shown) {
        *place = *next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_list_is_sorted_as_windows_of_the_same_are() {
        for list in [vec![], vec![(1, 'a')], vec![(3, 'a'), (1, 'b'), (3, 'c'), (2, 'd'), (1, 'e'), (0, 'f')]] {
            let (mut own, mut whole) = (list.clone(), list);
            few(&mut own, |one| one.0);
            whole.sort_by_key(|one| one.0);
            assert_eq!(own, whole);
        }
    }
    use crate::settings::Part::{self, *};

    fn among(mut order: [Part; 5], shown: &[Part]) -> [Part; 5] {
        super::among(&mut order, shown);
        order
    }

    /// A wide one, a narrow one and one in between, 8 px apart.
    const ROW: [(f32, f32); 3] = [(0.0, 400.0), (408.0, 90.0), (506.0, 200.0)];

    #[test]
    fn it_stays_until_its_side_is_past_the_middle_of_the_next() {
        assert_eq!([0.0, 53.0, 54.0].map(|x| lands(&ROW, 0, x)), [0, 0, 1]);
    }

    #[test]
    fn it_goes_past_as_many_as_it_is_taken_over() {
        assert_eq!([lands(&ROW, 0, 207.0), lands(&ROW, 2, 199.0), lands(&ROW, 2, 300.0)], [2, 0, 1]);
    }

    #[test]
    fn far_out_of_the_row_is_its_end() {
        assert_eq!([lands(&ROW, 1, -900.0), lands(&ROW, 1, 9000.0)], [0, 2]);
    }

    #[test]
    fn in_a_row_of_equals_the_nearest_place_wins_both_ways() {
        let row = [(0.0, 38.0), (38.0, 38.0), (76.0, 38.0)];
        assert_eq!([lands(&row, 0, 20.0), lands(&row, 1, 20.0), lands(&row, 0, 18.0), lands(&row, 1, 18.0)], [1, 1, 0, 0]);
    }

    #[test]
    fn those_between_move_up_by_one() {
        let moved = |from, to| {
            let mut list = ['a', 'b', 'c', 'd'];
            shift(&mut list, from, to);
            list.iter().collect::<String>()
        };
        assert_eq!([moved(0, 2), moved(3, 1), moved(1, 1), moved(0, 99), moved(9, 0)], ["bcad", "adbc", "abcd", "bcda", "abcd"]);
    }

    /// On a row of 1000, 8 between two and 10 at its ends.
    fn on<const N: usize>(widths: [f32; N], cuts: Cuts) -> [f32; N] {
        places(widths, cuts, 1000.0, 8.0, 10.0)
    }

    #[test]
    fn some_are_at_the_ends_and_the_rest_in_the_middle() {
        assert_eq!(on([100.0, 50.0, 300.0, 80.0, 60.0], (2, 2)), [10.0, 118.0, 350.0, 842.0, 930.0]);
        assert_eq!(on([100.0, 50.0, 300.0], (0, 0)), [267.0, 375.0, 433.0]);
        assert_eq!(on([300.0, 100.0, 50.0], (0, 2)), [350.0, 832.0, 940.0]);
        assert_eq!(on([100.0, 60.0], (1, 1)), [10.0, 930.0]);
        assert_eq!([on([100.0, 60.0], (2, 0)), on([100.0, 60.0], (0, 2))], [[10.0, 118.0], [822.0, 930.0]]);
    }

    #[test]
    fn one_that_grows_on_a_side_moves_only_those_in_its_way() {
        let widths = [100.0, 0.0, 50.0, 300.0, 60.0];
        let at = on(widths, (1, 1));
        assert_eq!(at, [10.0, 321.0, 321.0, 379.0, 930.0]);
        // There is room between the end's and it: nobody moves. Past that, they do; and its own right side never.
        assert_eq!(stretch(at, widths, 2, 40.0, true, 8.0), [10.0, 321.0, 281.0, 379.0, 930.0]);
        assert_eq!(stretch(at, widths, 2, 213.0, true, 8.0), [0.0, 321.0, 108.0, 379.0, 930.0]);
        assert_eq!(stretch(at, widths, 2, 40.0, false, 8.0), [10.0, 321.0, 321.0, 419.0, 930.0]);
    }

    /// It is pushed off the middle by whichever side needs the room, and no further.
    #[test]
    fn the_middle_gives_way_before_anything_overlaps() {
        assert_eq!(on([400.0, 300.0, 60.0], (1, 1)), [10.0, 418.0, 930.0]);
        assert_eq!(on([60.0, 300.0, 400.0], (1, 1)), [10.0, 282.0, 590.0]);
        // All the room there is: 980 less two gaps.
        assert_eq!(on([400.0, 300.0, 264.0], (1, 1)), [10.0, 418.0, 726.0]);
    }

    #[test]
    fn with_no_room_they_follow_one_another_from_the_start() {
        assert_eq!([on([400.0, 500.0, 264.0], (1, 1)), on([400.0, 500.0, 264.0], (0, 0))], [[10.0, 418.0, 926.0]; 2]);
    }

    #[test]
    fn what_does_not_show_takes_no_place() {
        let [load, ai, _, clock] = on([0.0, 100.0, 300.0, 60.0], (2, 1));
        assert_eq!((load, ai, clock), (10.0, 10.0, 930.0));
        assert_eq!(on([100.0, 300.0, 0.0, 60.0], (1, 2))[3], 930.0);
    }

    #[test]
    fn one_in_the_hand_goes_to_the_nearest_place_an_empty_end_too() {
        let finds = |held, cuts, x| super::finds([100.0, 50.0, 300.0], held, cuts, x, 1000.0, 8.0, 10.0);
        // All in the middle, from 267 on: the first goes to the left end, or stays, or passes the one after it, or goes to the right one.
        assert_eq!([90.0, 317.0, 380.0, 930.0].map(|x| finds(0, (0, 0), x)), [(0, (1, 0)), (0, (0, 0)), (1, (0, 0)), (2, (0, 1))]);
        // At the left end alone, it comes back.
        assert_eq!([60.0, 300.0].map(|x| finds(0, (1, 0), x)), [(0, (1, 0)), (0, (0, 0))]);
        // From one end to the other, past everybody.
        assert_eq!(finds(0, (1, 1), 940.0), (2, (0, 2)));
    }

    /// Whatever the row, one that has not moved stays where it is.
    #[test]
    fn one_that_is_held_still_goes_nowhere() {
        let widths = [120.0, 0.0, 40.0, 300.0, 90.0];
        for cuts in (0..=5).flat_map(|left| (0..=5 - left).map(move |right| (left, right))) {
            for held in [0, 2, 3, 4] {
                let middle = on(widths, cuts)[held] + widths[held] / 2.0;
                assert_eq!(super::finds(widths, held, cuts, middle, 1000.0, 8.0, 10.0), (held, cuts), "{cuts:?}");
            }
        }
    }

    #[test]
    fn the_start_button_lands_at_the_end_whose_half_it_is_on() {
        use StartSide::{End, Start};
        assert_eq!([20.0, 98.0, 102.0, 180.0].map(|middle| start_side(middle, 200.0, Start)), [Start, Start, End, End]);
        assert_eq!([Start, End].map(|now| start_side(100.4, 200.0, now)), [Start, End]);
    }

    #[test]
    fn a_hidden_part_keeps_its_place() {
        assert_eq!(among([Load, Pill, Apps, Status, Clock], &[Clock, Pill, Apps, Status]), [Load, Clock, Pill, Apps, Status]);
    }

    #[test]
    fn with_all_in_sight_the_order_is_the_one_seen() {
        let seen = [Clock, Pill, Load, Status, Apps];
        assert_eq!(among([Load, Pill, Apps, Status, Clock], &seen), seen);
    }
}
