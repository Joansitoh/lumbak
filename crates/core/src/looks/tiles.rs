//! Where the tiles of a Start that is all of the screen go, and where all the apps do under their letters: down first and
//! then across, as Windows 8.1 has them (docs/WINDOWS81.md). In columns and rows; whoever draws them knows of px.

/// How many rows of something that takes `step` px, the last one without its gap, there are in `high`: one at least,
/// `most` at the most.
pub fn rows(high: f32, step: f32, gap: f32, most: usize) -> usize {
    (((high + gap) / step).max(1.0) as usize).min(most)
}

/// How many columns and rows a tile takes.
pub type Size = (u8, u8);
/// The most of either.
pub const MOST: u8 = 2;

/// The column and the row of the first cell of each, in order: each goes in the first place where it fits, down and then across, so a
/// small one fills what a big one left. And how many columns that is.
pub fn packed(sizes: &[Size], rows: usize) -> (Vec<(usize, usize)>, usize) {
    // (A column each, a flag for each of its rows. None has as many as 32.)
    let (mut taken, mut first) = (Vec::<u32>::new(), 0);
    let mut put = |&(w, h): &Size| {
        let (w, h) = (usize::from(w.max(1)), usize::from(h.max(1)).min(rows));
        let mask = (1u32 << h) - 1;
        let free = |taken: &[u32], x: usize, y: usize| (x..x + w).all(|x| taken.get(x).is_none_or(|column| column & (mask << y) == 0));
        while taken.get(first).is_some_and(|column| *column == (1u32 << rows) - 1) {
            first += 1;
        }
        let (x, y) = (first..).find_map(|x| (0..=rows - h).find(|y| free(&taken, x, *y)).map(|y| (x, y))).unwrap_or_default();
        taken.resize(taken.len().max(x + w), 0);
        taken[x..x + w].iter_mut().for_each(|column| *column |= mask << y);
        (x, y)
    };
    let places = sizes.iter().map(&mut put).collect();
    (places, taken.len())
}

/// As `state.toml` has them, a line for each that isn't the usual size: "2x1 the app". A line that makes no sense is left out.
pub fn lines(sizes: &[(String, Size)]) -> Vec<String> {
    sizes.iter().map(|(app, (w, h))| format!("{w}x{h} {app}")).collect()
}

pub fn from_lines(lines: &[String]) -> Vec<(String, Size)> {
    let read = |line: &String| {
        let (size, app) = line.split_once(' ')?;
        let (w, h) = size.split_once('x')?;
        let of = |v: &str| v.parse().ok().filter(|v| (1..=MOST).contains(v));
        Some((app.to_string(), (of(w)?, of(h)?))).filter(|one| !one.0.is_empty())
    };
    lines.iter().filter_map(read).collect()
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
        let (all, columns) = packed(&[(1, 1); 8], 3);
        assert_eq!(([0, 2, 3, 7].map(|n| all[n]), columns), ([(0, 0), (0, 2), (1, 0), (2, 1)], 3));
    }

    #[test]
    fn a_big_one_takes_its_cells_and_the_small_ones_fill_what_it_leaves() {
        let (all, columns) = packed(&[(1, 1), (1, 1), (2, 2), (1, 1), (2, 1)], 3);
        assert_eq!((all, columns), (vec![(0, 0), (0, 1), (1, 0), (0, 2), (1, 2)], 3));
        // Higher than there are rows, it is as high as they are; and none is over another.
        assert_eq!(packed(&[(2, 2), (1, 1)], 1), (vec![(0, 0), (2, 0)], 3));
        let sizes: Vec<Size> = (0..40).map(|n| (1 + n % 2, 1 + (n / 3) % 2)).collect();
        for rows in 1..7 {
            let (all, columns) = packed(&sizes, rows);
            let mut cells: Vec<_> = all.iter().zip(&sizes).flat_map(|(at, size)| (0..usize::from(size.0)).flat_map(move |x| (0..usize::from(size.1).min(rows)).map(move |y| (at.0 + x, at.1 + y)))).collect();
            let many = cells.len();
            cells.sort_unstable();
            cells.dedup();
            assert!(cells.len() == many && cells.iter().all(|(x, y)| *x < columns && *y < rows));
        }
    }

    #[test]
    fn sizes_are_written_and_read_back() {
        let sizes = vec![(r"C:\Program Files\a b.exe".to_string(), (2, 1)), ("folder:3".into(), (2, 2))];
        assert_eq!(from_lines(&lines(&sizes)), sizes);
        assert!(from_lines(&["", "2x2", "3x1 a", "0x1 a", "x a", "2x2 "].map(String::from)).is_empty());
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
