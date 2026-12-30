//! A subview of the status pill's panel, what of it can be decided without Windows: how much of its content shows, how far that
//! rolls, and what of it a click can land on.

/// In a panel no higher than `most`, with `around` px besides a content so `long`: how much of that shows, and how high the
/// panel is.
pub fn within(around: f32, long: f32, most: f32) -> (f32, f32) {
    let shown = long.min(most - around).max(0.0);
    (shown, around + shown)
}

/// How far down it is, `by` px from where it was `at`: never past its end, nor over its beginning.
pub fn rolled(at: f32, by: f32, long: f32, shown: f32) -> f32 {
    (at + by).clamp(0.0, (long - shown).max(0.0))
}

/// Of something `high` px at `y` in a content that is rolled so far down, what is in the `shown` px of it that show: where that
/// starts from their top, and how high it is. `whole`: only if all of it is.
pub fn seen((y, high): (f32, f32), rolled: f32, shown: f32, whole: bool) -> Option<(f32, f32)> {
    let (from, to) = ((y - rolled).max(0.0), (y - rolled + high).min(shown));
    (to > from && (!whole || to - from == high)).then_some((from, to - from))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_one_shows_what_there_is_room_for() {
        assert_eq!(within(80.0, 200.0, 600.0), (200.0, 280.0));
        assert_eq!(within(80.0, 900.0, 600.0), (520.0, 600.0));
        assert_eq!(within(80.0, 0.0, 600.0), (0.0, 80.0));
        // (With no room at all it is what is around it, not less.)
        assert_eq!(within(80.0, 200.0, 40.0), (0.0, 80.0));
    }

    #[test]
    fn it_rolls_between_its_two_ends() {
        assert_eq!([rolled(0.0, 60.0, 900.0, 520.0), rolled(350.0, 60.0, 900.0, 520.0), rolled(30.0, -60.0, 900.0, 520.0)], [60.0, 380.0, 0.0]);
        // One that fits doesn't, and one that has become shorter goes back.
        assert_eq!([rolled(0.0, 60.0, 200.0, 200.0), rolled(380.0, 0.0, 600.0, 520.0)], [0.0, 80.0]);
    }

    #[test]
    fn only_what_shows_can_be_clicked() {
        assert_eq!(seen((0.0, 34.0), 0.0, 100.0, false), Some((0.0, 34.0)));
        assert_eq!(seen((0.0, 34.0), 20.0, 100.0, false), Some((0.0, 14.0)));
        assert_eq!(seen((90.0, 34.0), 0.0, 100.0, false), Some((90.0, 10.0)));
        assert_eq!([seen((0.0, 34.0), 40.0, 100.0, false), seen((100.0, 34.0), 0.0, 100.0, false)], [None, None]);
        // A slider only whole: its bar says how far along it the pointer is.
        assert_eq!([seen((90.0, 34.0), 0.0, 100.0, true), seen((90.0, 34.0), 30.0, 100.0, true)], [None, Some((60.0, 34.0))]);
    }
}
