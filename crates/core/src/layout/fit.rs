//! What the row of pills does when it is wider than its monitor: what each part gives up so that it fits, and how
//! far along it is seen when it doesn't.

/// How much wider the row is than its room, and the most each thing can give up of it, in whole px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row<const N: usize> {
    pub over: f32,
    /// How many gaps there are between the pills, and what each can lose; and the same of the ends inside them.
    pub gaps: (usize, f32),
    pub ends: (usize, f32),
    /// What each widget saves by telling its values the short way.
    pub widgets: [f32; N],
    /// What the words of the song that plays can lose.
    pub words: f32,
    /// How many apps, and how much nearer each can be to the next.
    pub apps: (usize, f32),
}

/// What each gives up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit<const N: usize> {
    pub gap: f32,
    pub end: f32,
    pub narrow: [bool; N],
    pub words: f32,
    pub app: f32,
}

impl<const N: usize> Default for Fit<N> {
    fn default() -> Self {
        Fit { gap: 0.0, end: 0.0, narrow: [false; N], words: 0.0, app: 0.0 }
    }
}

/// What is missed the least goes first, and only as much of it as is needed: the air; then the widgets' short form,
/// one after another (all of one, or nothing); then the song's words; then the room of the apps. What the row is
/// still too wide by, with all given, is scrolled.
pub fn compress<const N: usize>(row: &Row<N>) -> Fit<N> {
    let all = |(n, each): (usize, f32)| n as f32 * each;
    let mut left = row.over;
    let mut take = |most: f32| {
        let some = left.clamp(0.0, most.max(0.0));
        left -= some;
        some
    };
    let mut air = take(all(row.gaps) + all(row.ends));
    let mut narrow = [false; N];
    for (narrow, saves) in narrow.iter_mut().zip(row.widgets) {
        *narrow = saves > 0.0 && take(saves) > 0.0;
    }
    let words = take(row.words);
    let apps = take(all(row.apps));
    // A widget gives all it has at once, which may be more than was needed: what was taken before it goes back.
    let saved = || row.widgets.iter().zip(&narrow).filter(|(_, narrow)| **narrow).map(|(saves, _)| saves).sum::<f32>();
    let mut spare = air + saved() + words + apps - row.over.max(0.0);
    for (narrow, saves) in narrow.iter_mut().zip(row.widgets).rev() {
        if *narrow && saves <= spare {
            *narrow = false;
            spare -= saves;
        }
    }
    air -= spare.clamp(0.0, air);
    // (Up to whole px: each a little less wide than it could be, never the row wider than its room.)
    let part = |given: f32, of: f32, each: f32| if of > 0.0 { (given / of * each).ceil() } else { 0.0 };
    let of = all(row.gaps) + all(row.ends);
    Fit { gap: part(air, of, row.gaps.1), end: part(air, of, row.ends.1), narrow, words: words.ceil(), app: part(apps, all(row.apps), row.apps.1) }
}

/// How far along the row to be so that what goes `from` one place `to` another is seen, `edge` px away from the sides
/// of a screen `wide` px wide: where it is, if it is seen from there, or as little further as it takes. The places are
/// those with the row at its start, and `most` is how far it goes. What is wider than the screen is seen from its start.
pub fn into_sight(at: f32, most: f32, (from, to): (f32, f32), wide: f32, edge: f32) -> f32 {
    at.max(to + edge - wide).min(from - edge).clamp(0.0, most.max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 5 gaps of 4 and 8 ends of 10 are 100 of air; the widgets save 40 and 90; 130 of words; 10 apps give 8 each.
    const ROW: Row<2> = Row { over: 0.0, gaps: (5, 4.0), ends: (8, 10.0), widgets: [40.0, 90.0], words: 130.0, apps: (10, 8.0) };

    fn gives(row: &Row<2>, fit: &Fit<2>) -> f32 {
        let widgets: f32 = row.widgets.iter().zip(fit.narrow).map(|(w, n)| if n { *w } else { 0.0 }).sum();
        row.gaps.0 as f32 * fit.gap + row.ends.0 as f32 * fit.end + widgets + fit.words + row.apps.0 as f32 * fit.app
    }

    #[test]
    fn a_row_that_fits_gives_nothing() {
        for over in [-300.0, 0.0] {
            assert_eq!(compress(&Row { over, ..ROW }), Fit::default());
        }
    }

    #[test]
    fn it_gives_what_is_needed_and_no_more_than_there_is() {
        for over in 1..=500 {
            let row = Row { over: over as f32, ..ROW };
            let fit = compress(&row);
            let given = gives(&row, &fit);
            // (All there is: 440. And whole px of 13 pieces of air, or of ten apps, are some more than asked.)
            assert!(given >= row.over.min(440.0) && given <= 440.0, "{over}: {given}, {fit:?}");
            assert!(given - row.over < 13.0 || over == 440, "{over}: {given}, {fit:?}");
        }
    }

    #[test]
    fn each_waits_for_the_one_before() {
        let fit = |over| compress(&Row { over, ..ROW });
        assert_eq!(fit(50.0), Fit { gap: 2.0, end: 5.0, ..Default::default() });
        assert_eq!(fit(100.0), Fit { gap: 4.0, end: 10.0, ..Default::default() });
        // A widget that saves more than was missing gives the air back.
        assert_eq!(fit(120.0), Fit { gap: 4.0, end: 8.0, narrow: [true, false], ..Default::default() });
        // The second one alone is enough: the first stays as it was.
        assert_eq!(fit(180.0).narrow, [false, true]);
        assert_eq!(fit(230.0), Fit { gap: 4.0, end: 10.0, narrow: [true; 2], ..Default::default() });
        assert_eq!(fit(240.0), Fit { gap: 4.0, end: 10.0, narrow: [true; 2], words: 10.0, app: 0.0 });
        assert_eq!(fit(361.0), Fit { gap: 4.0, end: 10.0, narrow: [true; 2], words: 130.0, app: 1.0 });
        assert_eq!(fit(9999.0), Fit { gap: 4.0, end: 10.0, narrow: [true; 2], words: 130.0, app: 8.0 });
    }

    #[test]
    fn what_has_nothing_to_give_is_passed_over() {
        let row = Row { over: 30.0, gaps: (0, 0.0), ends: (0, 0.0), widgets: [0.0; 2], words: 0.0, apps: (10, 8.0) };
        assert_eq!(compress(&row), Fit { app: 3.0, ..Default::default() });
    }

    #[test]
    fn it_goes_as_little_as_it_takes_to_see_something() {
        // A screen of 1000, a row that goes 600 further.
        let see = |at, from, to| into_sight(at, 600.0, (from, to), 1000.0, 40.0);
        assert_eq!(see(100.0, 500.0, 540.0), 100.0); // seen
        assert_eq!(see(100.0, 1200.0, 1240.0), 280.0); // to the right: its end 40 px from the side
        assert_eq!(see(500.0, 300.0, 340.0), 260.0); // to the left
        assert_eq!(see(300.0, 8.0, 48.0), 0.0); // at the start nothing fades
        assert_eq!(see(300.0, 1540.0, 1592.0), 600.0); // nor at the end
        assert_eq!(see(0.0, 200.0, 1500.0), 160.0); // wider than the screen
        assert_eq!(into_sight(50.0, 0.0, (0.0, 10.0), 1000.0, 40.0), 0.0); // nowhere to go
    }
}
