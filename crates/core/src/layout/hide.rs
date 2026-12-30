//! Whether a bar is out of the way: the one place that decides it, whatever the reason (the user wants
//! it to hide by itself, or a full-screen app has its monitor). Who says how things are, and what
//! moves the bar, are elsewhere.
use std::time::{Duration, Instant};

/// Off the bar this long, it goes (Windows' taskbar waits about as much).
const LINGER: Duration = Duration::from_millis(500);
/// At its edge this long, it comes: the pointer going past to another monitor isn't asking for it.
const DWELL: Duration = Duration::from_millis(80);
/// A monitor taken or let go for this long is so for real. An app opening or closing goes through
/// windows that cover the monitor for an instant, and the bar would blink with each.
const SETTLE: Duration = Duration::from_millis(250);

/// Who has the monitor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Monitor {
    #[default]
    Free,
    /// A full-screen app.
    Taken,
    /// A full-screen app, and the user is asking Windows for something else there: Start, search, the
    /// window switcher. The bar shows over the app until it has the keyboard back.
    Called,
}

/// What there is to say for and against a bar being out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reasons {
    /// The user wants it to hide by itself.
    pub auto: bool,
    pub monitor: Monitor,
    /// The pointer is on it or on what came out of it; when it is out, at its edge of the screen.
    pub pointer: bool,
    /// Something that came out of it is open.
    pub open: bool,
    /// The card of a notification is there. Over a full-screen app it is there by itself, with the bar out.
    pub notice: bool,
}

/// Whether a bar is out, and since when it has had a reason to turn.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hide {
    out: bool,
    since: Option<Instant>,
    /// Over a full-screen app, the pointer on a notification's card brought it.
    visited: bool,
}

impl Hide {
    /// For a bar that has just been made: it doesn't come in only to go.
    pub fn new(why: Reasons) -> Self {
        Hide { out: !why.open && (why.auto || why.monitor == Monitor::Taken), since: None, visited: false }
    }

    pub fn out(&self) -> bool {
        self.out
    }

    /// It is in over a full-screen app, and only for as long as the pointer is on it or on the card that called it.
    pub fn visited(&self) -> bool {
        self.visited
    }

    /// How long it has to go on being so for the bar to turn (go if it is in, come if it is out).
    /// None: it stays.
    fn wait(&self, why: Reasons) -> Option<Duration> {
        match (self.out, why.monitor) {
            (false, _) if why.pointer || why.open => None,
            // (From a card to the bar that came with it there is a gap to cross.)
            (false, Monitor::Taken) => Some(if why.notice || self.visited { LINGER } else { SETTLE }),
            (false, _) if why.notice => None,
            (false, _) => why.auto.then_some(LINGER),
            (true, _) if why.open => Some(Duration::ZERO),
            // As Windows' own: nothing at the edge brings it over a full-screen app. Only the card of a notification.
            (true, Monitor::Taken) => (why.notice && why.pointer).then_some(DWELL),
            (true, _) if why.auto && why.notice => Some(Duration::ZERO),
            (true, _) if why.auto => why.pointer.then_some(DWELL),
            // Asked for: nothing to make sure of.
            (true, Monitor::Called) => Some(Duration::ZERO),
            (true, Monitor::Free) => Some(SETTLE),
        }
    }

    /// Things are like this at `now`. True: the bar turns.
    pub fn look(&mut self, why: Reasons, now: Instant) -> bool {
        self.visited &= why.monitor == Monitor::Taken;
        let Some(wait) = self.wait(why) else {
            self.since = None;
            return false;
        };
        let turns = now.saturating_duration_since(*self.since.get_or_insert(now)) >= wait;
        if turns {
            (self.out, self.since) = (!self.out, None);
            self.visited = !self.out && !why.open && why.notice && why.monitor == Monitor::Taken;
        }
        turns
    }

    /// When to look again if nothing happens meanwhile (none: there is no need).
    pub fn due(&self, why: Reasons) -> Option<Instant> {
        Some(self.since? + self.wait(why)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTHING: Reasons = Reasons { auto: false, monitor: Monitor::Free, pointer: false, open: false, notice: false };
    const AUTO: Reasons = Reasons { auto: true, ..NOTHING };
    const TAKEN: Reasons = Reasons { monitor: Monitor::Taken, ..NOTHING };

    /// `why` from now on, asked only when it said to. How long until it turned (none: it never does).
    fn turns(hide: &mut Hide, why: Reasons) -> Option<Duration> {
        let start = Instant::now();
        let mut now = start;
        while !hide.look(why, now) {
            now = hide.due(why)?;
        }
        Some(now - start)
    }

    #[test]
    fn with_no_reason_it_stays_and_asks_for_no_timer() {
        let mut hide = Hide::new(NOTHING);
        assert_eq!((turns(&mut hide, NOTHING), hide.out()), (None, false));
    }

    #[test]
    fn it_goes_a_moment_after_the_pointer_left() {
        assert_eq!(turns(&mut Hide::default(), AUTO), Some(LINGER));
    }

    #[test]
    fn the_pointer_or_something_open_keep_it() {
        for why in [AUTO, TAKEN] {
            assert_eq!(turns(&mut Hide::default(), Reasons { pointer: true, ..why }), None);
            assert_eq!(turns(&mut Hide::default(), Reasons { open: true, ..why }), None);
        }
    }

    #[test]
    fn coming_back_in_time_starts_the_wait_again() {
        let (mut hide, start) = (Hide::default(), Instant::now());
        assert!(!hide.look(AUTO, start));
        assert!(!hide.look(Reasons { pointer: true, ..AUTO }, start + LINGER / 2));
        assert!(!hide.look(AUTO, start + LINGER));
        assert_eq!(hide.due(AUTO), Some(start + 2 * LINGER));
    }

    #[test]
    fn hidden_it_rests_with_no_timer() {
        let mut hide = Hide::new(AUTO);
        assert_eq!((turns(&mut hide, AUTO), hide.out()), (None, true));
    }

    #[test]
    fn its_edge_brings_it_but_not_in_passing() {
        assert_eq!(turns(&mut Hide::new(AUTO), Reasons { pointer: true, ..AUTO }), Some(DWELL));
    }

    #[test]
    fn a_full_screen_app_puts_it_out_once_it_is_so_for_real() {
        assert_eq!(turns(&mut Hide::default(), TAKEN), Some(SETTLE));
        let (mut hide, start) = (Hide::default(), Instant::now());
        assert!(!hide.look(TAKEN, start));
        assert!(!hide.look(NOTHING, start + SETTLE)); // it covered the monitor for an instant
        assert!(!hide.out() && hide.due(NOTHING).is_none());
    }

    #[test]
    fn it_comes_back_by_itself_when_the_app_has_gone() {
        assert_eq!(turns(&mut Hide::new(TAKEN), NOTHING), Some(SETTLE));
    }

    #[test]
    fn its_edge_does_not_bring_it_over_a_full_screen_app() {
        for auto in [false, true] {
            assert_eq!(turns(&mut Hide::new(TAKEN), Reasons { auto, pointer: true, ..TAKEN }), None);
        }
    }

    #[test]
    fn asking_for_start_in_a_game_shows_it_at_once() {
        assert_eq!(turns(&mut Hide::new(TAKEN), Reasons { monitor: Monitor::Called, ..NOTHING }), Some(Duration::ZERO));
    }

    #[test]
    fn hidden_by_itself_it_stays_so_when_a_full_screen_app_comes_and_goes() {
        let mut hide = Hide::new(AUTO);
        for monitor in [Monitor::Taken, Monitor::Called, Monitor::Free] {
            assert_eq!(turns(&mut hide, Reasons { monitor, ..AUTO }), None);
        }
    }

    #[test]
    fn what_opens_on_it_brings_it() {
        for why in [AUTO, TAKEN] {
            assert_eq!(turns(&mut Hide::new(why), Reasons { open: true, ..why }), Some(Duration::ZERO));
        }
    }

    #[test]
    fn a_notification_over_a_full_screen_app_comes_without_the_bar() {
        assert_eq!(turns(&mut Hide::new(TAKEN), Reasons { notice: true, ..TAKEN }), None);
    }

    #[test]
    fn the_pointer_on_that_brings_the_bar_and_keeps_it() {
        for auto in [false, true] {
            let (mut hide, on) = (Hide::new(TAKEN), Reasons { auto, notice: true, pointer: true, ..TAKEN });
            assert_eq!(turns(&mut hide, on), Some(DWELL));
            assert!(hide.visited() && turns(&mut hide, on).is_none());
        }
    }

    #[test]
    fn it_goes_when_the_pointer_has_left_whether_the_card_is_still_there_or_not() {
        for notice in [true, false] {
            let mut hide = Hide::new(TAKEN);
            turns(&mut hide, Reasons { notice: true, pointer: true, ..TAKEN });
            assert_eq!(turns(&mut hide, Reasons { notice, ..TAKEN }), Some(LINGER));
            assert!(!hide.visited());
        }
    }

    #[test]
    fn a_full_screen_app_puts_it_out_from_under_a_notification() {
        assert_eq!(turns(&mut Hide::default(), Reasons { notice: true, ..TAKEN }), Some(LINGER));
    }

    #[test]
    fn with_no_full_screen_app_a_notification_has_the_bar_with_it() {
        let why = Reasons { notice: true, ..AUTO };
        assert_eq!(turns(&mut Hide::default(), why), None);
        assert_eq!(turns(&mut Hide::new(AUTO), why), Some(Duration::ZERO));
    }

    #[test]
    fn a_new_bar_with_something_open_starts_in() {
        assert!(!Hide::new(Reasons { open: true, ..AUTO }).out());
    }
}
