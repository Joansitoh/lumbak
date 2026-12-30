use super::*;

#[test]
fn a_window_goes_to_a_monitor_or_a_half_of_it() {
    let area = |left, top, right, bottom| Area { left, top, right, bottom };
    let main = Monitor { all: area(0, 0, 2000, 1000), work: area(0, 0, 2000, 960), dpi: 96 };
    let left = Monitor { all: area(-3000, 0, 0, 2000), work: area(-3000, 0, 0, 1940), dpi: 192 };
    let seen = area(1200, 160, 2000, 760);
    assert_eq!(placed(&main, &left, seen, Spot::Left, true), area(-3000, 0, -1500, 1940));
    assert_eq!(placed(&main, &left, seen, Spot::Bottom, true), area(-3000, 970, 0, 1940));
    // As big to the eye, against the same side.
    assert_eq!(placed(&main, &left, seen, Spot::Move, true), area(-1600, 329, 0, 1529));
    let back = placed(&left, &main, area(-3000, 0, 0, 1940), Spot::Move, true);
    assert!(back.left >= 0 && back.right <= 2000 && back.bottom <= 970, "{back:?}");
    assert_eq!(placed(&main, &main, seen, Spot::Left, false), area(100, 180, 900, 780), "in the middle of its half");
    assert_eq!((beside(main.all, left.all), beside(main.all, area(2000, 0, 3000, 900)), beside(main.all, area(300, -900, 1900, 0))), ("left of the main one", "right of the main one", "above the main one"));
}

#[test]
fn a_mark_for_each_window_up_to_three() {
    let count = |n: isize| marks(&(1..=n).collect::<Vec<_>>(), 0, true).count;
    assert_eq!([0, 1, 2, 3, 7].map(count), [0, 1, 2, 3, 3]);
}

#[test]
fn the_window_in_front_has_its_own_mark() {
    assert_eq!(marks(&[10, 20, 30], 20, true).front, Some(1));
    assert_eq!(marks(&[10, 20, 30], 99, true).front, None);
}

#[test]
fn the_last_mark_stands_for_the_rest() {
    assert_eq!(marks(&[1, 2, 3, 4, 5], 5, true).front, Some(2));
}

#[test]
fn one_mark_for_all_when_not_each() {
    assert_eq!(marks(&[10, 20, 30], 30, false), Marks { count: 1, front: Some(0), asks: false, window: 0 });
    assert_eq!(marks(&[], 0, false), Marks::default());
}

#[test]
fn a_window_asks_until_it_is_seen_or_gone() {
    let mut asked = vec![10, 20, 30];
    still_asking(&mut asked, &[10, 20, 40], 40);
    assert_eq!(asked, [10, 20]); // 30 has closed
    still_asking(&mut asked, &[10, 20, 40], 20);
    assert_eq!(asked, [10]);
    still_asking(&mut asked, &[10, 20, 40], 0);
    assert_eq!(asked, [10]); // nobody in front: nothing was seen
}

#[test]
fn a_click_goes_round_every_window() {
    let windows = [30, 10, 20]; // (however they come)
    let mut front = 10;
    let seen: Vec<isize> = (0..4)
        .map(|_| match click(&windows, front, Some(front)) {
            Click::Bring(w) => std::mem::replace(&mut front, w),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(seen, [10, 20, 30, 10]);
}

#[test]
fn a_click_on_an_app_behind_brings_its_last_used() {
    assert_eq!(click(&[10, 20], 20, None), Click::Bring(20));
}

#[test]
fn one_window_in_front_goes_out_of_the_way() {
    assert_eq!(click(&[10], 10, Some(10)), Click::Away(10));
}

#[test]
fn a_closed_app_starts() {
    assert_eq!(click(&[], 0, None), Click::Start);
}

/// Two monitors, by their numbers, and the windows on them: the last used first.
const LEFT: isize = 1;
const RIGHT: isize = 2;
const PLACES: [(isize, isize); 3] = [(30, RIGHT), (20, LEFT), (10, LEFT)];

#[test]
fn with_no_monitors_told_every_bar_has_every_window() {
    let all = Some((vec![10, 20, 30], 20));
    assert_eq!([LEFT, RIGHT].map(|m| there(&[10, 20, 30], 20, false, &[], m)), [all.clone(), all]);
}

#[test]
fn an_app_is_only_on_the_bar_of_its_windows_monitor() {
    assert_eq!([LEFT, RIGHT].map(|m| there(&[30], 30, false, &PLACES, m)), [None, Some((vec![30], 30))]);
}

#[test]
fn an_app_with_windows_on_both_has_on_each_bar_its_own() {
    assert_eq!([LEFT, RIGHT].map(|m| there(&[10, 20, 30], 30, false, &PLACES, m)), [Some((vec![10, 20], 20)), Some((vec![30], 30))]);
}

#[test]
fn a_pinned_app_with_no_window_there_stays_and_starts() {
    let (here, recent) = there(&[30], 30, true, &PLACES, LEFT).unwrap();
    assert_eq!(click(&here, recent, None), Click::Start);
}

#[test]
fn a_click_goes_round_only_the_windows_there() {
    let (here, recent) = there(&[10, 20, 30], 30, false, &PLACES, LEFT).unwrap();
    assert_eq!(click(&here, recent, Some(20)), Click::Bring(10));
}

/// (Windows says of a minimised one the monitor it goes back to: it is one more there, though none is in front.)
#[test]
fn a_minimised_window_is_on_the_bar_it_goes_back_to() {
    let (here, recent) = there(&[10], 10, false, &PLACES, LEFT).unwrap();
    assert_eq!((marks(&here, 0, true), click(&here, recent, None)), (Marks { count: 1, front: None, asks: false, window: 0 }, Click::Bring(10)));
}

#[test]
fn an_app_leaves_a_bar_with_its_last_window_there() {
    let moved = [(30, LEFT), (20, LEFT), (10, LEFT)];
    assert_eq!([LEFT, RIGHT].map(|m| there(&[30], 30, false, &moved, m)), [Some((vec![30], 30)), None]);
}

/// The main monitor with a bar at its foot, and one to its left at 150 %, higher up.
const MONITORS: [Monitor; 2] = [
    Monitor { all: Area { left: 0, top: 0, right: 1920, bottom: 1080 }, work: Area { left: 0, top: 0, right: 1920, bottom: 1030 }, dpi: 96 },
    Monitor { all: Area { left: -2560, top: -200, right: 0, bottom: 1240 }, work: Area { left: -2560, top: -200, right: 0, bottom: 1240 }, dpi: 144 },
];
const WINDOW: Area = Area { left: 100, top: 100, right: 900, bottom: 700 };

#[test]
fn the_point_taken_ends_under_the_pointer() {
    let at = dropped(&MONITORS, WINDOW, (0.25, 0.5), (1000, 600), true);
    assert_eq!(at, Some(Area { left: 800, top: 300, right: 1600, bottom: 900 }));
}

#[test]
fn on_a_monitor_of_another_scale_it_looks_the_same_size() {
    let at = dropped(&MONITORS, WINDOW, (0.0, 0.0), (-2000, 100), true);
    assert_eq!(at, Some(Area { left: -2000, top: 100, right: -800, bottom: 1000 }));
}

#[test]
fn one_too_big_for_the_monitor_is_made_to_fit() {
    let big = Area { left: -2560, top: -200, right: 440, bottom: 1300 };
    let fits = dropped(&MONITORS[..1], big, (0.5, 0.0), (960, 0), true);
    assert_eq!(fits, Some(MONITORS[0].work));
}

#[test]
fn one_that_cannot_be_resized_keeps_its_size() {
    let tall = Area { left: 0, top: 0, right: 400, bottom: 1200 };
    let at = dropped(&MONITORS, tall, (0.0, 0.0), (10, 20), false);
    assert_eq!(at, Some(Area { left: 10, top: 20, right: 410, bottom: 1220 }));
}

#[test]
fn its_title_stays_within_reach() {
    let at = dropped(&MONITORS, WINDOW, (0.5, 1.0), (960, 50), true).unwrap();
    assert_eq!((at.top, at.bottom), (0, 600));
}

#[test]
fn between_monitors_it_goes_to_the_nearest() {
    let at = dropped(&MONITORS, WINDOW, (0.0, 0.0), (500, 1100), true).unwrap();
    assert_eq!((at.left, at.right - at.left), (500, 800));
}
