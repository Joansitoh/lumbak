//! The bar's apps in up to three sections (`Settings::apps_split`): some at its left, some in its middle, some at its right.
//! A pin remembers its own ([`State::pins_left`] and `pins_right`); one that is in neither, and an open app that isn't
//! pinned, are in the middle. The apps are still one list, those at the left first, so whatever counts them (Win and a
//! number) counts them as they are seen.
use crate::folders;
use crate::state::{self, State, find};
use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Section {
    Left,
    #[default]
    Centre,
    Right,
}

impl Section {
    pub const ALL: [Section; 3] = [Section::Left, Section::Centre, Section::Right];
}

/// Where that button of the bar is. (A folder, where the first of its apps is: they are all in the same one.)
pub fn of(s: &State, button: &str) -> Section {
    let in_it = |list: &[String]| folders::inside(button).next().is_some_and(|app| find(list, app).is_some());
    if in_it(&s.pins_left) {
        Section::Left
    } else if in_it(&s.pins_right) {
        Section::Right
    } else {
        Section::Centre
    }
}

/// That button, an app or a folder, goes to that section, of a bar with those apps. It is the one next to where it comes
/// from there: the pins go in the order of the bar first. False if nothing changes: it was there, or is not pinned.
pub fn send(s: &mut State, button: &str, to: Section, bar: &[String]) -> bool {
    if of(s, button) == to || !folders::inside(button).all(|app| state::is_pinned(s, app)) {
        return false;
    }
    state::order_pins(s, bar);
    folders::inside(button).for_each(|app| put(s, app, to));
    true
}

/// `app` is in that one, and in no other.
pub(crate) fn put(s: &mut State, app: &str, to: Section) {
    if of(s, app) == to {
        return;
    }
    leave(s, app);
    match to {
        Section::Left => s.pins_left.push(app.to_string()),
        Section::Centre => {}
        Section::Right => s.pins_right.push(app.to_string()),
    }
}

/// It is no pin any more: nothing is remembered of it.
pub(crate) fn leave(s: &mut State, app: &str) {
    for list in [&mut s.pins_left, &mut s.pins_right] {
        list.retain(|x| !x.eq_ignore_ascii_case(app));
    }
}

/// What a file says that can't be is as if it didn't: only a pin is at a side, and only at one.
pub(crate) fn tidy(s: &mut State) {
    let State { pins, pins_left, pins_right, .. } = s;
    pins_left.retain(|app| find(pins, app).is_some());
    pins_right.retain(|app| find(pins, app).is_some() && find(pins_left, app).is_none());
}

/// Where the list of the apps is parted: how many are at the left, and the place of the first at the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seats {
    left: usize,
    right: usize,
}

impl Default for Seats {
    /// All in the middle, however many.
    fn default() -> Self {
        Seats { left: 0, right: usize::MAX }
    }
}

impl Seats {
    /// Of apps that are in those sections, one after another from the left.
    pub fn of(apps: impl IntoIterator<Item = Section>) -> Seats {
        apps.into_iter().enumerate().fold(Seats::default(), |seats, (n, section)| match section {
            Section::Left => Seats { left: n + 1, ..seats },
            Section::Centre => seats,
            Section::Right => Seats { right: seats.right.min(n), ..seats },
        })
    }

    /// The section of the app in place `n`, and its place there.
    pub fn seat(self, n: usize) -> (Section, usize) {
        if n < self.left {
            (Section::Left, n)
        } else if n < self.right {
            (Section::Centre, n - self.left)
        } else {
            (Section::Right, n - self.right)
        }
    }

    /// The places of a section's, of so many apps.
    pub fn run(self, section: Section, apps: usize) -> Range<usize> {
        let right = self.right.min(apps);
        match section {
            Section::Left => 0..self.left.min(apps),
            Section::Centre => self.left.min(right)..right,
            Section::Right => right..apps,
        }
    }
}

/// Where each of `widths` starts in a row of islands `wide` px long, `air` from its ends and `gap` from one to the next (one of
/// no width takes none): the first at the left end and the last at the right one, which are the apps' two sections, and
/// the rest in one run between them with the one in place `middle`, their third, in the middle of the monitor; or as near to it as
/// the run can be without going over the two. With no room for all they go one after another from the start.
pub fn places<const N: usize>(widths: [f32; N], middle: usize, wide: f32, gap: f32, air: f32) -> [f32; N] {
    // How long a run of them is, with the gap that parts it from what comes next.
    let run = |some: &[f32]| some.iter().filter(|w| **w > 0.0).map(|w| w + gap).sum::<f32>();
    let last = N - 1;
    let least = air + run(&widths[..1]);
    let most = wide - air - widths[last] - run(&widths[1..last]) + if widths[last] > 0.0 { 0.0 } else { gap };
    // (An empty one is still a point in the middle, and what goes to its sides stays there.)
    let start = ((wide - widths[middle]) / 2.0).round() - run(&widths[1..middle]);
    let mut x = air;
    std::array::from_fn(|n| {
        if n == 1 {
            x = start.min(most).max(least);
        } else if n == last {
            x = x.max(wide - air - widths[last]);
        }
        let here = x;
        if widths[n] > 0.0 {
            x += widths[n] + gap;
        }
        here
    })
}

/// The section that something held at `x` is for, with the three where they are (from where, and how long; an empty one is a point):
/// the nearest, or the one it is in if that is as near.
pub fn nearest(runs: [(f32, f32); 3], now: Section, x: f32) -> Section {
    let far = |section: Section| {
        let (from, long) = runs[section as usize];
        (from - x).max(x - from - long).max(0.0)
    };
    Section::ALL.into_iter().fold(now, |best, section| if far(section) < far(best) { section } else { best })
}

#[cfg(test)]
mod tests {
    use super::*;
    use Section::*;

    fn keys(list: &[&str]) -> Vec<String> {
        list.iter().map(|x| x.to_string()).collect()
    }

    fn state() -> State {
        State { pins: keys(&["a", "b", "c", "d"]), pins_left: keys(&["B"]), pins_right: keys(&["d"]), ..State::default() }
    }

    #[test]
    fn a_pin_is_where_it_was_put_and_the_rest_in_the_middle() {
        assert_eq!(["a", "b", "D", "open"].map(|app| of(&state(), app)), [Centre, Left, Right, Centre]);
    }

    #[test]
    fn a_folder_is_where_its_apps_are() {
        assert_eq!([of(&state(), "folder:1\nb\na"), of(&state(), "folder:1\na\nb")], [Left, Centre]);
    }

    #[test]
    fn one_sent_elsewhere_is_only_there() {
        let mut s = state();
        assert!(send(&mut s, "b", Right, &keys(&["b", "a", "c", "d"])));
        assert_eq!((of(&s, "b"), s.pins_left.len(), s.pins_right.len()), (Right, 0, 2));
        assert!(send(&mut s, "B", Centre, &[]) && !send(&mut s, "b", Centre, &[]));
        assert_eq!((s.pins_left.len(), s.pins_right), (0, keys(&["d"])));
    }

    #[test]
    fn one_that_is_not_pinned_stays_in_the_middle() {
        let mut s = state();
        assert!(!send(&mut s, "open", Left, &[]));
        assert_eq!(s, state());
    }

    /// `b` is at the left and `a` goes there from the middle: after it, whatever the pins' order was.
    #[test]
    fn it_lands_beside_where_it_came_from() {
        let mut s = state();
        send(&mut s, "a", Left, &keys(&["b", "a", "c", "d"]));
        let mut bar = s.pins.clone();
        bar.sort_by_key(|app| of(&s, app));
        assert_eq!(bar, ["b", "a", "c", "d"]);
    }

    /// Whoever goes into one goes where it is, and is still there once out of it.
    #[test]
    fn an_app_in_a_folder_is_in_its_section() {
        let mut s = state();
        folders::put(&mut s, "a", "b", &keys(&["b", "a", "c", "d"]));
        assert_eq!((of(&s, "a"), of(&s, &s.folders[0].key())), (Left, Left));
        folders::take_out(&mut s, "b");
        assert_eq!(["a", "b"].map(|app| of(&s, app)), [Left, Left]);
        folders::put(&mut s, "d", "c", &keys(&["b", "a", "c", "d"]));
        assert_eq!(of(&s, "d"), Centre);
    }

    #[test]
    fn unpinned_it_is_forgotten() {
        let mut s = state();
        state::unpin(&mut s, "b");
        assert!(s.pins_left.is_empty());
    }

    #[test]
    fn a_file_with_nonsense_has_each_pin_once() {
        let mut s = State { pins_left: keys(&["a", "gone"]), pins_right: keys(&["A", "d"]), ..state() };
        tidy(&mut s);
        assert_eq!((s.pins_left, s.pins_right), (keys(&["a"]), keys(&["d"])));
    }

    #[test]
    fn the_seats_say_where_each_is() {
        let seats = Seats::of([Left, Left, Centre, Right]);
        assert_eq!([0, 1, 2, 3, 4].map(|n| seats.seat(n)), [(Left, 0), (Left, 1), (Centre, 0), (Right, 0), (Right, 1)]);
        assert_eq!(Section::ALL.map(|s| seats.run(s, 4)), [0..2, 2..3, 3..4]);
    }

    #[test]
    fn with_none_at_the_sides_all_are_in_the_middle() {
        assert_eq!(Seats::of([Centre; 3]), Seats::default());
        assert_eq!((Seats::default().seat(7), Seats::default().run(Centre, 3)), ((Centre, 7), 0..3));
    }

    #[test]
    fn an_empty_middle_has_no_places() {
        let seats = Seats::of([Left, Right]);
        assert_eq!((seats.run(Centre, 2), seats.seat(1)), (1..1, (Right, 0)));
        assert!(Seats::of([Left, Left]).run(Centre, 2).is_empty());
    }

    /// On a bar of 1000, 8 between two and 10 at its ends.
    fn on<const N: usize>(widths: [f32; N], middle: usize) -> [f32; N] {
        places(widths, middle, 1000.0, 8.0, 10.0)
    }

    #[test]
    fn the_two_are_at_the_ends_and_the_third_in_the_middle_with_the_rest_around_it() {
        assert_eq!(on([100.0, 80.0, 200.0, 60.0, 120.0], 2), [10.0, 312.0, 400.0, 608.0, 870.0]);
    }

    #[test]
    fn the_row_gives_way_to_what_is_at_the_ends() {
        assert_eq!(on([300.0, 200.0, 200.0, 60.0, 0.0], 2), [10.0, 318.0, 526.0, 734.0, 990.0]);
        assert_eq!(on([0.0, 60.0, 200.0, 200.0, 300.0], 2), [10.0, 206.0, 274.0, 482.0, 690.0]);
    }

    #[test]
    fn an_empty_one_is_a_point_that_takes_no_room() {
        assert_eq!(on([0.0, 100.0, 0.0, 60.0, 0.0], 2), [10.0, 392.0, 500.0, 500.0, 990.0]);
    }

    #[test]
    fn with_no_room_they_follow_one_another() {
        assert_eq!(on([300.0, 200.0, 400.0, 100.0, 50.0], 2), [10.0, 318.0, 526.0, 934.0, 1042.0]);
    }

    /// Whatever there is, nothing is over anything, nor out of a bar with room for all.
    #[test]
    fn nothing_is_ever_over_another() {
        for (left, right, load, apps) in (0..5).flat_map(|l| (0..5).flat_map(move |r| (0..4).flat_map(move |w| (0..5).map(move |a| (l, r, w, a))))) {
            let widths = [left as f32 * 90.0, load as f32 * 110.0, apps as f32 * 70.0, 130.0, right as f32 * 90.0];
            let at = on(widths, 2);
            let shown: Vec<(f32, f32)> = at.into_iter().zip(widths).filter(|(_, w)| *w > 0.0).collect();
            assert!(shown.windows(2).all(|two| two[0].0 + two[0].1 + 8.0 <= two[1].0), "{widths:?}: {at:?}");
            let total = shown.iter().map(|s| s.1 + 8.0).sum::<f32>() - 8.0 + 20.0;
            let end = shown.last().map_or(0.0, |s| s.0 + s.1);
            assert!(total > 1000.0 || end <= 990.0, "{widths:?}: {at:?}");
        }
    }

    #[test]
    fn what_is_held_is_for_the_nearest() {
        let runs = [(10.0, 100.0), (400.0, 200.0), (990.0, 0.0)];
        assert_eq!([50.0, 250.0, 260.0, 500.0, 790.0, 800.0].map(|x| nearest(runs, Centre, x)), [Left, Left, Centre, Centre, Centre, Right]);
        assert_eq!([nearest(runs, Left, 255.0), nearest(runs, Centre, 255.0)], [Left, Centre]);
    }
}
