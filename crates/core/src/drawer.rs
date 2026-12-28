//! The tray's icons: which show on the bar and which are kept away in its drawer, the order of both, and
//! where one that is dragged lands. The two lists are the user's ([`State::tray_shown`] and
//! [`State::tray_hidden`]): they name icons that aren't there now too, which come back to their place.
use crate::state::State;

/// How many icons to a row of the drawer.
pub const COLUMNS: usize = 4;

/// A place for an icon: in the drawer or on the bar, and how many of the others go before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub away: bool,
    pub at: usize,
}

fn find(list: &[String], id: &str) -> Option<usize> {
    list.iter().position(|x| x.eq_ignore_ascii_case(id))
}

pub fn knows(s: &State, id: &str) -> bool {
    find(&s.tray_shown, id).or_else(|| find(&s.tray_hidden, id)).is_some()
}

/// An icon never seen before goes last on the bar if Windows shows it on its own taskbar (`promoted`: the
/// user asked for that there), and last in the drawer if not: what Windows does with a new one, and v1 did.
pub fn meet(s: &mut State, id: &str, promoted: bool) {
    if !knows(s, id) {
        put(s, id, !promoted, None);
    }
}

/// Which of `ids` show on the bar and which are in the drawer, each in its order. Those that share an id
/// (two windows of one program) stay together, as they came; one never met is in the drawer, last.
pub fn sort(s: &State, ids: &[&str]) -> [Vec<usize>; 2] {
    let place = |id: &str| match (find(&s.tray_hidden, id), find(&s.tray_shown, id)) {
        (None, Some(n)) => (false, n),
        (n, _) => (true, n.unwrap_or(usize::MAX)),
    };
    [false, true].map(|away| {
        let mut group: Vec<usize> = (0..ids.len()).filter(|i| place(ids[*i]).0 == away).collect();
        crate::order::few(&mut group, |i| place(ids[*i]).1);
        group
    })
}

/// The user put `id` in the drawer (`away`) or on the bar, before that other one or last.
pub fn put(s: &mut State, id: &str, away: bool, before: Option<&str>) {
    for list in [&mut s.tray_shown, &mut s.tray_hidden] {
        list.retain(|x| !x.eq_ignore_ascii_case(id));
    }
    let list = if away { &mut s.tray_hidden } else { &mut s.tray_shown };
    let at = before.and_then(|b| find(list, b)).unwrap_or(list.len());
    list.insert(at, id.to_string());
}

/// Where icon `i` of a group goes while one of them is in the user's hand (`taken`) and the others make room
/// for it (`hole`, counted among the others). None: it is the one in the hand.
pub fn slot(i: usize, taken: Option<usize>, hole: Option<usize>) -> Option<usize> {
    if taken == Some(i) {
        return None;
    }
    let among = i - taken.is_some_and(|t| t < i) as usize;
    Some(among + hole.is_some_and(|h| h <= among) as usize)
}

/// How many cells a group of `n` takes then.
pub fn room(n: usize, taken: Option<usize>, hole: Option<usize>) -> usize {
    n - taken.is_some() as usize + hole.is_some() as usize
}

/// Before how many of the `others` an icon held at `x`, `y` lands, counted from the corner of cells of `cell`
/// px, `columns` to a row: the cell it is over, or the nearest.
pub fn landing(x: f32, y: f32, cell: f32, columns: usize, others: usize) -> usize {
    let along = |v: f32| (v / cell).max(0.0) as usize;
    (along(y) * columns + along(x).min(columns.saturating_sub(1))).min(others)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(shown: &[&str], hidden: &[&str]) -> State {
        let list = |l: &[&str]| l.iter().map(|x| x.to_string()).collect();
        State { tray_shown: list(shown), tray_hidden: list(hidden), ..State::default() }
    }

    #[test]
    fn a_new_icon_shows_only_if_windows_shows_it() {
        let mut s = state(&["a"], &["b"]);
        meet(&mut s, "c", true);
        meet(&mut s, "d", false);
        assert_eq!(s, state(&["a", "c"], &["b", "d"]));
    }

    #[test]
    fn a_known_icon_stays_where_the_user_put_it() {
        let mut s = state(&["a"], &["b"]);
        meet(&mut s, "A", false);
        meet(&mut s, "b", true);
        assert_eq!(s, state(&["a"], &["b"]));
    }

    #[test]
    fn each_group_goes_in_the_users_order() {
        let s = state(&["a", "gone", "b"], &["d", "c"]);
        assert_eq!(sort(&s, &["c", "b", "new", "a", "d"]), [vec![3, 1], vec![4, 0, 2]]);
    }

    #[test]
    fn icons_that_share_an_id_stay_together_as_they_came() {
        assert_eq!(sort(&state(&["a", "b"], &[]), &["b", "a", "b"]), [vec![1, 0, 2], vec![]]);
    }

    #[test]
    fn one_in_both_lists_is_kept_away() {
        assert_eq!(sort(&state(&["a"], &["A"]), &["a"]), [vec![], vec![0]]);
    }

    #[test]
    fn put_away_before_another() {
        let mut s = state(&["a", "b"], &["c", "d"]);
        put(&mut s, "a", true, Some("D"));
        assert_eq!(s, state(&["b"], &["c", "a", "d"]));
    }

    #[test]
    fn put_on_the_bar_past_the_last() {
        let mut s = state(&["a", "b"], &["c"]);
        put(&mut s, "c", false, None);
        assert_eq!(s, state(&["a", "b", "c"], &[]));
    }

    #[test]
    fn moved_within_the_bar_past_one_that_is_not_there_now() {
        let mut s = state(&["a", "gone", "b"], &[]);
        put(&mut s, "b", false, Some("a"));
        assert_eq!(s, state(&["b", "a", "gone"], &[]));
    }

    #[test]
    fn the_others_make_room() {
        let row = |taken, hole| (0..4).map(|i| slot(i, taken, hole)).collect::<Vec<_>>();
        assert_eq!(row(None, None), [Some(0), Some(1), Some(2), Some(3)]);
        assert_eq!(row(None, Some(1)), [Some(0), Some(2), Some(3), Some(4)]);
        // In the hand over where it was: nobody moves. Over the first, and over none of them.
        assert_eq!(row(Some(2), Some(2)), [Some(0), Some(1), None, Some(3)]);
        assert_eq!(row(Some(2), Some(0)), [Some(1), Some(2), None, Some(3)]);
        assert_eq!(row(Some(2), None), [Some(0), Some(1), None, Some(2)]);
        assert_eq!([room(4, None, Some(1)), room(4, Some(2), Some(0)), room(4, Some(2), None)], [5, 4, 3]);
    }

    #[test]
    fn it_lands_in_the_cell_it_is_over_or_the_nearest() {
        // A row of three others, so four cells; and past its ends.
        let row = |x| landing(x, 0.0, 10.0, 4, 3);
        assert_eq!([row(-50.0), row(9.0), row(11.0), row(35.0), row(900.0)], [0, 0, 1, 3, 3]);
        // A grid of six others: the second row has two and the free cell.
        let grid = |x, y| landing(x, y, 10.0, 4, 6);
        assert_eq!([grid(5.0, 5.0), grid(99.0, 5.0), grid(5.0, 15.0), grid(25.0, 15.0), grid(35.0, 15.0), grid(5.0, 99.0)], [0, 3, 4, 6, 6, 6]);
    }
}
