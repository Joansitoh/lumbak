//! Where the tiles of a Start that is all of the screen go, and where all the apps do under their letters: down first and
//! then across, as Windows 8.1 has them (docs/WINDOWS81.md). In columns and rows; whoever draws them knows of px.

/// How many rows of something that takes `step` px, the last one without its gap, there are in `high`: one at least,
/// `most` at the most.
pub fn rows(high: f32, step: f32, gap: f32, most: usize) -> usize {
    (((high + gap) / step).max(1.0) as usize).min(most)
}

/// The column and the row of number `n`.
pub fn place(n: usize, rows: usize) -> (usize, usize) {
    (n / rows, n % rows)
}

/// Something of the apps' columns: the letter over a group, by its place among them; or an app, by its place among all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Letter(usize),
    App(usize),
}

/// The letters and the apps under each (`groups`: how many), with the column and the row of each. A letter goes over its
/// first app: not alone at a column's foot. And a group of a column goes on in the next.
pub fn columns(groups: &[usize], rows: usize) -> Vec<(What, usize, usize)> {
    let rows = rows.max(2);
    let (mut all, mut at, mut app) = (Vec::with_capacity(groups.len() + groups.iter().sum::<usize>()), 0, 0);
    let mut put = |what, at: usize| all.push((what, at / rows, at % rows));
    for (n, many) in groups.iter().enumerate().filter(|(_, many)| **many > 0) {
        if at % rows == rows - 1 {
            at += 1;
        }
        put(What::Letter(n), at);
        for i in 0..*many {
            put(What::App(app + i), at + 1 + i);
        }
        at += 1 + many;
        app += many;
    }
    all
}

/// How far along a strip `long` px goes so that `from..to` of it shows in `wide`, moving from `at` as little as it can.
pub fn shows((from, to): (f32, f32), at: f32, wide: f32, long: f32) -> f32 {
    at.max(to - wide).min(from).clamp(0.0, (long - wide).max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_many_rows_as_there_is_room_for() {
        assert_eq!([100.0, 469.0, 470.0, 5000.0].map(|high| rows(high, 160.0, 10.0, 6)), [1, 2, 3, 6]);
    }

    #[test]
    fn tiles_go_down_and_then_across() {
        assert_eq!([0, 2, 3, 7].map(|n| place(n, 3)), [(0, 0), (0, 2), (1, 0), (2, 1)]);
    }

    #[test]
    fn each_letter_is_over_its_apps() {
        let all = columns(&[2, 1], 6);
        assert_eq!(all, [(What::Letter(0), 0, 0), (What::App(0), 0, 1), (What::App(1), 0, 2), (What::Letter(1), 0, 3), (What::App(2), 0, 4)]);
    }

    #[test]
    fn no_letter_is_alone_at_the_foot() {
        let all = columns(&[2, 1], 4);
        assert_eq!(all[3], (What::Letter(1), 1, 0));
    }

    #[test]
    fn a_long_group_goes_on_in_the_next_column() {
        let all = columns(&[5], 3);
        assert_eq!((all[2], all[3], all[5]), ((What::App(1), 0, 2), (What::App(2), 1, 0), (What::App(4), 1, 2)));
    }

    #[test]
    fn a_strip_goes_no_further_than_it_must() {
        assert_eq!(shows((100.0, 200.0), 50.0, 400.0, 1000.0), 50.0);
        assert_eq!(shows((500.0, 600.0), 0.0, 400.0, 1000.0), 200.0);
        assert_eq!(shows((100.0, 200.0), 300.0, 400.0, 1000.0), 100.0);
        assert_eq!(shows((100.0, 200.0), 300.0, 400.0, 350.0), 0.0);
    }
}
