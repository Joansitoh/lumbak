//! The tray's icons: which show on the bar, which are in its drawer and which are hidden, seen nowhere; the order of each, and
//! where one that is dragged lands. The three lists are the user's ([`State::tray_shown`], [`State::tray_hidden`] and
//! [`State::tray_gone`]): they name icons that aren't there now too, which come back to their place.
use crate::state::State;

/// How many icons to a row of the drawer.
pub const COLUMNS: usize = 4;

/// Where an icon is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Bar,
    /// Behind the arrow.
    Drawer,
    /// Neither there nor on the bar: only seen where that is chosen.
    Hidden,
}

impl Group {
    pub const ALL: [Group; 3] = [Group::Bar, Group::Drawer, Group::Hidden];
}

/// A place for an icon: in which group, and how many of the others go before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub group: Group,
    pub at: usize,
}

/// How the ids of the system's own signs begin (the network, the sound…), which on a bar of ours are among the icons.
pub const SIGN: &str = "lumbak:sign:";
/// And that of what the user writes with, which comes and goes: before the others of those.
pub const LANGUAGE: &str = "lumbak:sign:language";

/// Before which one of the bar's a new one goes: those of the system stay at the end, unless the user has put another there.
fn end(s: &State) -> Option<String> {
    let signs = s.tray_shown.iter().rev().take_while(|id| id.starts_with(SIGN)).count();
    s.tray_shown.get(s.tray_shown.len() - signs).cloned()
}

/// `id` goes last on the bar, but for the system's signs.
pub fn add(s: &mut State, id: &str) {
    let before = end(s).filter(|_| !id.starts_with(SIGN) || id == LANGUAGE);
    put(s, id, Group::Bar, before.as_deref());
}

fn find(list: &[String], id: &str) -> Option<usize> {
    list.iter().position(|x| x.eq_ignore_ascii_case(id))
}

/// (`tray_hidden` is from when there were two: those in the drawer.)
fn list(s: &State, group: Group) -> &[String] {
    match group {
        Group::Bar => &s.tray_shown,
        Group::Drawer => &s.tray_hidden,
        Group::Hidden => &s.tray_gone,
    }
}

/// Where that one is among them. (In two lists, it is in the one that shows it less.)
fn place(s: &State, id: &str) -> Option<Place> {
    Group::ALL.into_iter().rev().find_map(|group| Some(Place { group, at: find(list(s, group), id)? }))
}

pub fn knows(s: &State, id: &str) -> bool {
    place(s, id).is_some()
}

/// The user took it off, and it is seen nowhere.
pub fn hides(s: &State, id: &str) -> bool {
    place(s, id).is_some_and(|place| place.group == Group::Hidden)
}

/// An icon never seen before goes last on the bar if Windows shows it on its own taskbar (`promoted`: the
/// user asked for that there), and last in the drawer if not: what Windows does with a new one, and v1 did.
pub fn meet(s: &mut State, id: &str, promoted: bool) {
    if !knows(s, id) {
        if promoted || id.starts_with(SIGN) { add(s, id) } else { put(s, id, Group::Drawer, None) }
    }
}

/// Which of `ids` are in each group, in its order. Those that share an id
/// (two windows of one program) stay together, as they came; one never met is in the drawer, last.
pub fn sort(s: &State, ids: &[&str]) -> [Vec<usize>; 3] {
    let place = |id: &str| place(s, id).unwrap_or(Place { group: Group::Drawer, at: usize::MAX });
    Group::ALL.map(|group| {
        let mut all: Vec<usize> = (0..ids.len()).filter(|i| place(ids[*i]).group == group).collect();
        crate::order::few(&mut all, |i| place(ids[*i]).at);
        all
    })
}

/// The user put `id` in that group, before that other one or last.
pub fn put(s: &mut State, id: &str, group: Group, before: Option<&str>) {
    let all = [&mut s.tray_shown, &mut s.tray_hidden, &mut s.tray_gone].map(|list| {
        list.retain(|x| !x.eq_ignore_ascii_case(id));
        list
    });
    let list = all.into_iter().nth(group as usize).expect("a list for each group");
    let at = before.and_then(|b| find(list, b)).unwrap_or(list.len());
    list.insert(at, id.to_string());
}

/// The user took `id` off: it is in no group.
pub fn drop(s: &mut State, id: &str) {
    [&mut s.tray_shown, &mut s.tray_hidden, &mut s.tray_gone].into_iter().for_each(|list| list.retain(|x| !x.eq_ignore_ascii_case(id)));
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
    fn a_new_one_goes_before_the_systems_signs_while_those_are_at_the_end() {
        let mut s = state(&["a"], &[]);
        for id in ["lumbak:sign:network", "lumbak:sign:sound", "b", LANGUAGE] {
            meet(&mut s, id, id == "b");
        }
        assert_eq!(s.tray_shown, ["a", "b", LANGUAGE, "lumbak:sign:network", "lumbak:sign:sound"]);
        put(&mut s, "a", Group::Bar, None);
        add(&mut s, "c");
        assert!(s.tray_shown.ends_with(&["a".into(), "c".into()]));
    }

    #[test]
    fn one_taken_off_is_in_no_group() {
        let mut s = state(&["a", "lumbak:mail"], &["b"]);
        drop(&mut s, "Lumbak:Mail");
        assert_eq!(s, state(&["a"], &["b"]));
        assert!(!knows(&s, "lumbak:mail"));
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
        assert_eq!(sort(&s, &["c", "b", "new", "a", "d"]), [vec![3, 1], vec![4, 0, 2], vec![]]);
    }

    #[test]
    fn icons_that_share_an_id_stay_together_as_they_came() {
        assert_eq!(sort(&state(&["a", "b"], &[]), &["b", "a", "b"]), [vec![1, 0, 2], vec![], vec![]]);
    }

    #[test]
    fn one_in_two_lists_is_in_the_one_that_shows_it_less() {
        assert_eq!(sort(&state(&["a"], &["A"]), &["a"]), [vec![], vec![0], vec![]]);
        let s = State { tray_gone: vec!["a".into()], ..state(&["b"], &["A"]) };
        assert_eq!(sort(&s, &["a", "b"]), [vec![1], vec![], vec![0]]);
    }

    /// It stays so when its program starts again, whatever Windows does with it; and it comes back to the drawer.
    #[test]
    fn a_hidden_one_is_nowhere_until_it_is_brought_back() {
        let mut s = state(&["a"], &["b", "c"]);
        put(&mut s, "B", Group::Hidden, None);
        assert_eq!(s, State { tray_gone: vec!["B".into()], ..state(&["a"], &["c"]) });
        meet(&mut s, "b", true);
        assert_eq!(sort(&s, &["a", "b", "c"]), [vec![0], vec![2], vec![1]]);
        put(&mut s, "b", Group::Drawer, None);
        assert_eq!(s, state(&["a"], &["c", "b"]));
    }

    #[test]
    fn put_away_before_another() {
        let mut s = state(&["a", "b"], &["c", "d"]);
        put(&mut s, "a", Group::Drawer, Some("D"));
        assert_eq!(s, state(&["b"], &["c", "a", "d"]));
    }

    #[test]
    fn put_on_the_bar_past_the_last() {
        let mut s = state(&["a", "b"], &["c"]);
        put(&mut s, "c", Group::Bar, None);
        assert_eq!(s, state(&["a", "b", "c"], &[]));
    }

    #[test]
    fn moved_within_the_bar_past_one_that_is_not_there_now() {
        let mut s = state(&["a", "gone", "b"], &[]);
        put(&mut s, "b", Group::Bar, Some("a"));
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
