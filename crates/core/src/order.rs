//! Things in a row put in another order by hand: where one that is dragged lands among the others,
//! and what the order is then. The bar's parts and its apps go by the same rules, and the quick settings' tiles.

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

/// `order` once those that show go as in `shown`. One that doesn't show keeps its place.
pub fn among<T: Copy + PartialEq>(order: &mut [T], shown: &[T]) {
    for (place, next) in order.iter_mut().filter(|one| shown.contains(one)).zip(shown) {
        *place = *next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
