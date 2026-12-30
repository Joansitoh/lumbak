//! What lumbak itself uses, for the settings' Performance page: a point a minute, taken when the clock wakes the
//! loop for the new one, so that knowing it costs no timer. Kept in memory only, and by the loop's thread alone.
use lumbak_core::own::{History, Point, Read};
use lumbak_platform::own as reads;
use std::cell::RefCell;
use std::time::{Duration, SystemTime};

struct Own {
    history: History,
    /// When the program started, with nothing used yet; and as it was at the last point.
    first: Read,
    last: Read,
    processors: u32,
    fake: Option<Fake>,
}

thread_local! {
    static OWN: RefCell<Own> = {
        // (From the start of the process to here there are some ms. What was used in them is lumbak's too.)
        let first = Read { used: Duration::ZERO, ..reads::read() };
        RefCell::new(Own { history: History::default(), first, last: first, processors: reads::processors(), fake: None })
    };
}

/// Count from now. `fake`: with three hours of made-up points behind, and made-up numbers from here on.
pub fn begin(fake: bool) {
    OWN.with_borrow_mut(|own| if fake { own.pretend() });
}

/// The loop is awake for the clock: a point, if the minute is another. (With the seconds on, it isn't most times.)
pub fn minute() {
    let minute = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |t| t.as_secs() / 60);
    OWN.with_borrow_mut(|own| {
        // (The made-up ones come by themselves.)
        if own.fake.is_none() && minute != own.history.minute() {
            let now = reads::read();
            own.point(minute, now);
        }
    });
}

/// What it uses now, for whoever shows it.
pub fn look() -> Read {
    OWN.with_borrow_mut(|own| if own.fake.is_some() { own.made_up() } else { reads::read() })
}

/// The points so far.
pub fn history<T>(with: impl FnOnce(&History) -> T) -> T {
    OWN.with_borrow(|own| with(&own.history))
}

/// How much of all the processors was used from one read to the other, of 100.
pub fn share(now: &Read, before: &Read) -> f32 {
    now.share(before, OWN.with_borrow(|own| own.processors))
}

/// How long it has been running at `now`, and the share of the processors since it started.
pub fn since_start(now: &Read) -> (Duration, f32) {
    OWN.with_borrow(|own| (now.at.saturating_sub(own.first.at), now.share(&own.first, own.processors)))
}

impl Own {
    fn point(&mut self, minute: u64, now: Read) {
        self.history.tell(minute, Point { memory: now.megabytes(), share: now.share(&self.last, self.processors) });
        self.last = now;
    }
}

/// The trial's numbers: how many times they were asked, and the processor time so far.
struct Fake {
    asked: u32,
    used: Duration,
}

/// So long it has been running, in the trial.
const BEFORE: Duration = Duration::from_secs(192 * 60 + 40);

impl Own {
    fn pretend(&mut self) {
        for n in (0..180u32).filter(|n| !(70..86).contains(n)) {
            // (It opens something now and then: a step up, that is given back later.)
            let memory = 13.6 + 0.25 * (n / 23 % 4) as f32 + if (110..121).contains(&n) { 4.9 } else { 0.0 } + 0.08 * (n % 3) as f32;
            let bump = match n {
                24 => 0.7,
                52 | 111 => 0.45,
                140 => 1.3,
                _ => 0.0,
            };
            self.history.tell(1000 + n as u64, Point { memory, share: 0.02 + 0.03 * (n.wrapping_mul(2_654_435_761) >> 29) as f32 + bump });
        }
        self.first.at = self.first.at.saturating_sub(BEFORE);
        self.fake = Some(Fake { asked: 0, used: Duration::from_millis(124_300) });
        self.last = self.made_up();
    }

    /// The next of them, with a new minute's point each third time: a trial doesn't last minutes.
    fn made_up(&mut self) -> Read {
        let at = reads::read().at;
        let (minute, processors) = (self.history.minute() + 1, self.processors as f32);
        let Some(fake) = &mut self.fake else { return Read::default() };
        let n = fake.asked;
        fake.asked += 1;
        let share = [0.1, 0.0, 0.2, 0.1, 0.4][n as usize % 5] / 100.0;
        if n > 0 {
            fake.used += Duration::from_secs_f32(at.saturating_sub(self.last.at).as_secs_f32().min(2.0) * share * processors);
        }
        let memory = ((14.2 + 0.3 * (n % 4) as f32) * 1048576.0) as u64;
        let now = Read { at, used: fake.used, memory, peak: 20_132_659 };
        if n > 0 && n % 3 == 0 {
            self.point(minute, now);
        }
        now
    }
}
