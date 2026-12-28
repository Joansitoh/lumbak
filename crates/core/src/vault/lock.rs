//! Who may open a vault, and when it locks by itself. It keeps nothing of the vault: whoever holds it lets go of it as soon as it is told that it isn't
//! open any more.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// This is the user's own lumbak, and no trial of it: what opens a vault asks for one, and a trial copy has none to give.
#[derive(Clone, Copy)]
pub struct Real(());

impl Real {
    /// With what the program was started with.
    pub fn of<S: AsRef<str>>(args: impl IntoIterator<Item = S>) -> Option<Real> {
        let trial = |arg: S| ["--trial", "--fake"].iter().any(|not| arg.as_ref().starts_with(not));
        (!args.into_iter().any(trial)).then_some(Real(()))
    }

    /// Where that vault's copy is, in the program's own folder of data.
    pub fn folder(self, data: &Path, vault: u32) -> PathBuf {
        data.join("vault").join(vault.to_string())
    }
}

/// How long a vault stays open with nobody using it. (There is no "never".)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum After {
    Minutes5,
    Minutes15,
    #[default]
    Hour,
    Hours4,
    /// Only when Windows locks, and with the rest of what always locks it ([`Sign`]).
    Windows,
}

impl After {
    pub const ALL: [After; 5] = [After::Minutes5, After::Minutes15, After::Hour, After::Hours4, After::Windows];

    /// As the settings have it.
    pub fn name(self) -> &'static str {
        match self {
            After::Minutes5 => "5m",
            After::Minutes15 => "15m",
            After::Hour => "1h",
            After::Hours4 => "4h",
            After::Windows => "windows",
        }
    }

    pub fn long(self) -> Option<Duration> {
        let minutes = match self {
            After::Minutes5 => 5,
            After::Minutes15 => 15,
            After::Hour => 60,
            After::Hours4 => 4 * 60,
            After::Windows => return None,
        };
        Some(Duration::from_secs(minutes * 60))
    }
}

/// What happens to the PC or to lumbak. All but the last lock it, whatever was chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    WindowsLocked,
    Sleep,
    /// The user signs out, or the PC is turned off.
    SessionEnds,
    /// lumbak does.
    ProgramEnds,
    WindowsUnlocked,
}

/// Whether one vault may be open. Each call that says whether it is, says it of right after: **false, and what is held of it is let go of at once.**
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lock {
    after: After,
    /// Windows is locked: nothing opens meanwhile.
    away: bool,
    /// When it was last used, while it is open.
    used: Option<Instant>,
}

impl Lock {
    pub fn new(after: After) -> Lock {
        Lock { after, ..Lock::default() }
    }

    /// The password was right, or Windows Hello said yes. False: Windows was locked while it was being asked, so it doesn't open.
    #[must_use]
    pub fn opened(&mut self, now: Instant) -> bool {
        self.used = (!self.away).then_some(now);
        self.is_open()
    }

    /// The user does something with it: it stays open for as long again. (What happens by itself, as a sync, is no use of it.)
    #[must_use]
    pub fn used(&mut self, now: Instant) -> bool {
        // (Looked at first: with the timer late, as after a sleep, a use must not bring back what should have locked.)
        if self.look(now) {
            self.used = Some(now);
        }
        self.is_open()
    }

    /// The timer rang.
    #[must_use]
    pub fn look(&mut self, now: Instant) -> bool {
        if self.due().is_some_and(|due| now >= due) {
            self.lock();
        }
        self.is_open()
    }

    #[must_use]
    pub fn hear(&mut self, sign: Sign) -> bool {
        match sign {
            Sign::WindowsLocked => self.away = true,
            Sign::WindowsUnlocked => self.away = false,
            Sign::Sleep | Sign::SessionEnds | Sign::ProgramEnds => {}
        }
        if sign != Sign::WindowsUnlocked {
            self.lock();
        }
        self.is_open()
    }

    /// The user chose another time. It counts from its last use, so it may lock now.
    #[must_use]
    pub fn choose(&mut self, after: After, now: Instant) -> bool {
        // (The one there was first: a longer one must not bring back what should have locked.)
        _ = self.look(now);
        self.after = after;
        self.look(now)
    }

    /// The user locks it.
    pub fn lock(&mut self) {
        self.used = None;
    }

    pub fn is_open(&self) -> bool {
        self.used.is_some()
    }

    /// When to [`Lock::look`] next. One timer is enough, set again to this after any of the others; with None, there is none.
    pub fn due(&self) -> Option<Instant> {
        Some(self.used? + self.after.long()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);
    const LOCKS: [Sign; 4] = [Sign::WindowsLocked, Sign::Sleep, Sign::SessionEnds, Sign::ProgramEnds];

    /// Open since the time it gives.
    fn open(after: After) -> (Lock, Instant) {
        let (mut lock, now) = (Lock::new(after), Instant::now());
        assert!(lock.opened(now));
        (lock, now)
    }

    /// Rule 9, with its time.
    #[test]
    fn it_locks_after_its_time_without_use() {
        for (after, minutes) in After::ALL.into_iter().zip([5, 15, 60, 240]) {
            let (mut lock, start) = open(after);
            let end = start + MINUTE * minutes;
            assert_eq!(lock.due(), Some(end));
            assert!(lock.look(end - Duration::from_millis(1)), "{after:?}: not before");
            assert!(!lock.look(end), "{after:?}");
        }
    }

    /// Rule 9, with the rest.
    #[test]
    fn whatever_was_chosen_it_locks_with_windows_with_a_sleep_and_at_the_end() {
        for after in After::ALL {
            for sign in LOCKS {
                assert!(!open(after).0.hear(sign), "{after:?}, {sign:?}");
            }
        }
    }

    #[test]
    fn an_hour_is_what_it_has_by_default() {
        assert_eq!(After::default().long(), Some(MINUTE * 60));
    }

    #[test]
    fn a_use_gives_it_its_time_again() {
        let (mut lock, start) = open(After::Minutes5);
        assert!(lock.used(start + MINUTE * 4));
        assert_eq!(lock.due(), Some(start + MINUTE * 9));
        assert!(lock.look(start + MINUTE * 5) && !lock.look(start + MINUTE * 9));
    }

    #[test]
    fn a_use_after_its_time_does_not_bring_it_back() {
        let (mut lock, start) = open(After::Minutes5);
        assert!(!lock.used(start + MINUTE * 5) && !lock.used(start + MINUTE * 6));
    }

    #[test]
    fn a_use_does_not_open_one_that_is_locked() {
        assert!(!Lock::default().used(Instant::now()));
    }

    /// Hello's prompt was up, or a slow password was being looked at, and the user locked the PC.
    #[test]
    fn it_does_not_open_with_windows_locked() {
        let (mut lock, now) = (Lock::default(), Instant::now());
        assert!(!lock.hear(Sign::WindowsLocked) && !lock.opened(now) && !lock.used(now));
        assert!(!lock.hear(Sign::WindowsUnlocked), "coming back opens nothing");
        assert!(lock.opened(now));
    }

    #[test]
    fn another_time_counts_from_the_last_use() {
        let (mut lock, start) = open(After::Hour);
        assert!(lock.choose(After::Hours4, start + MINUTE * 30));
        assert_eq!(lock.due(), Some(start + MINUTE * 240));
        assert!(!lock.choose(After::Minutes15, start + MINUTE * 30));
    }

    #[test]
    fn a_longer_time_does_not_bring_it_back() {
        let (mut lock, start) = open(After::Minutes5);
        assert!(!lock.choose(After::Hours4, start + MINUTE * 10));
    }

    #[test]
    fn at_rest_there_is_no_timer() {
        assert_eq!(Lock::default().due(), None);
        assert_eq!(open(After::Windows).0.due(), None);
    }

    /// Rule 8, in what is this part's: not even when it was used is left.
    #[test]
    fn once_locked_it_is_as_a_new_one() {
        for after in After::ALL {
            let (mut lock, start) = open(after);
            assert!(lock.used(start + MINUTE));
            lock.lock();
            assert_eq!(lock, Lock::new(after));
        }
    }

    /// Rule 17.
    #[test]
    fn a_trial_has_no_vault() {
        for args in [&["--trial"][..], &["--data", "x", "--trial"], &["--fake-vault"], &["--take", "--fake-mail"], &["--fake"]] {
            assert!(Real::of(args).is_none(), "{args:?}");
        }
        assert!(Real::of(["--take"]).is_some() && Real::of([""; 0]).is_some());
    }

    #[test]
    fn each_vault_has_a_folder_of_its_own() {
        let folder = |vault| Real(()).folder(Path::new("data"), vault);
        assert_eq!(folder(3), Path::new("data").join("vault").join("3"));
        assert_ne!(folder(3), folder(4));
    }
}
