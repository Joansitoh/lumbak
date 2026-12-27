//! A countdown and a focus session: how long is left, what a person typed, how it reads.
use std::time::{Duration, Instant};

/// The longest timer, in seconds.
const DAY: u64 = 24 * 60 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Timer,
    /// A timer that also keeps notifications off the pill while it runs.
    Focus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Running,
    Paused,
    /// It ran out, or was ended.
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timer {
    kind: Kind,
    total: Duration,
    /// What was left when it last started or stopped counting.
    left: Duration,
    /// Counting since then; `None` while paused.
    since: Option<Instant>,
}

impl Timer {
    pub fn start(kind: Kind, total: Duration, now: Instant) -> Self {
        Timer { kind, total, left: total, since: Some(now) }
    }

    pub fn pause(&mut self, now: Instant) {
        self.left = self.left(now);
        self.since = None;
    }

    /// Go on from where it was paused. Already running: nothing happens.
    pub fn resume(&mut self, now: Instant) {
        self.since.get_or_insert(now);
    }

    /// Over before its time.
    pub fn end(&mut self) {
        self.left = Duration::ZERO;
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    pub fn total(&self) -> Duration {
        self.total
    }

    pub fn left(&self, now: Instant) -> Duration {
        self.left.saturating_sub(self.since.map_or(Duration::ZERO, |since| now.saturating_duration_since(since)))
    }

    /// What is left of the whole: 1 at the start, 0 when over.
    pub fn fraction(&self, now: Instant) -> f32 {
        part(self.left(now), self.total)
    }

    pub fn state(&self, now: Instant) -> Status {
        match self.since {
            _ if self.left(now).is_zero() => Status::Over,
            Some(_) => Status::Running,
            None => Status::Paused,
        }
    }
}

/// `left` of `total`, 0 to 1.
pub(crate) fn part(left: Duration, total: Duration) -> f32 {
    if total.is_zero() { 0.0 } else { (left.as_secs_f32() / total.as_secs_f32()).min(1.0) }
}

/// Whole seconds, rounded up: a timer of 5:00 starts at 5:00, and 0:00 is only shown when it is over.
pub(crate) fn seconds(left: Duration) -> u64 {
    left.as_secs() + u64::from(left.subsec_nanos() > 0)
}

/// "4:59", "1:04:59".
pub fn label(left: Duration) -> String {
    let s = seconds(left);
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

/// What a person types, in English or Spanish: "5", "5 min", "1h 30", "90s", "1:30" (minutes and
/// seconds), "1:30:00". A bare number is minutes, or seconds after minutes ("1m 30"). `None` when
/// it makes no sense, is nothing at all, or is more than 24 hours.
pub fn parse(text: &str) -> Option<Duration> {
    let text = text.trim().to_lowercase();
    let seconds = if text.contains(':') { colons(&text)? } else { words(&text)? };
    (1..=DAY).contains(&seconds).then(|| Duration::from_secs(seconds))
}

/// Digits and nothing else, and no more than any part of a timer can be.
fn number(digits: &str) -> Option<u64> {
    let plain = digits.bytes().all(|b| b.is_ascii_digit());
    digits.parse().ok().filter(|&n| plain && n <= DAY)
}

/// "1:30", "1:30:00". Only the first part may have one digit, or be 60 or more.
fn colons(text: &str) -> Option<u64> {
    let (first, rest) = text.split_once(':')?;
    let mut total = number(first)?;
    let rest: Vec<&str> = rest.split(':').collect();
    if rest.len() > 2 {
        return None;
    }
    for part in rest {
        total = total * 60 + number(part).filter(|&n| part.len() == 2 && n < 60)?;
    }
    Some(total)
}

/// Numbers with their units, from the largest unit to the smallest and each once.
fn words(text: &str) -> Option<u64> {
    let (mut rest, mut total, mut last) = (text, 0, u64::MAX);
    while !rest.is_empty() {
        let (digits, after) = split(rest, |c| c.is_ascii_digit());
        let (unit, after) = split(after.trim_start(), char::is_alphabetic);
        rest = after.trim_start();
        let unit = match unit {
            "" if rest.is_empty() => if last == 60 { 1 } else { 60 },
            "h" | "hr" | "hrs" | "hour" | "hours" | "hora" | "horas" => 3600,
            "m" | "min" | "mins" | "minute" | "minutes" | "minuto" | "minutos" => 60,
            "s" | "sec" | "secs" | "second" | "seconds" | "seg" | "segs" | "segundo" | "segundos" => 1,
            _ => return None,
        };
        if unit >= last {
            return None;
        }
        total += number(digits)? * unit;
        last = unit;
    }
    Some(total)
}

/// The start of `text` whose characters are all `of` a kind, and the rest.
fn split(text: &str, of: impl Fn(char) -> bool) -> (&str, &str) {
    text.split_at(text.find(|c| !of(c)).unwrap_or(text.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(s: u64) -> Duration {
        Duration::from_secs(s)
    }

    #[test]
    fn counts_down_to_nothing() {
        let t0 = Instant::now();
        let t = Timer::start(Kind::Timer, secs(100), t0);
        assert_eq!((t.kind(), t.total()), (Kind::Timer, secs(100)));
        assert_eq!((t.left(t0), t.fraction(t0), t.state(t0)), (secs(100), 1.0, Status::Running));
        assert_eq!((t.left(t0 + secs(75)), t.fraction(t0 + secs(75))), (secs(25), 0.25));
        for late in [100, 101, 9999] {
            let now = t0 + secs(late);
            assert_eq!((t.left(now), t.fraction(now), t.state(now)), (secs(0), 0.0, Status::Over));
        }
    }

    #[test]
    fn a_pause_costs_no_time() {
        let t0 = Instant::now();
        let mut t = Timer::start(Kind::Focus, secs(100), t0);
        t.pause(t0 + secs(30));
        assert_eq!((t.left(t0 + secs(500)), t.state(t0 + secs(500))), (secs(70), Status::Paused));
        t.pause(t0 + secs(500));
        assert_eq!(t.left(t0 + secs(500)), secs(70), "pausing twice is pausing once");
        t.resume(t0 + secs(500));
        t.resume(t0 + secs(510));
        assert_eq!((t.left(t0 + secs(520)), t.state(t0 + secs(520))), (secs(50), Status::Running));
        assert_eq!(t.state(t0 + secs(570)), Status::Over);
    }

    #[test]
    fn over_stays_over() {
        let t0 = Instant::now();
        let mut ended = Timer::start(Kind::Timer, secs(100), t0);
        ended.end();
        let mut ran_out = Timer::start(Kind::Timer, secs(100), t0);
        ran_out.pause(t0 + secs(200));
        for t in [&mut ended, &mut ran_out] {
            assert_eq!(t.state(t0 + secs(200)), Status::Over);
            t.resume(t0 + secs(200));
            assert_eq!(t.state(t0 + secs(200)), Status::Over);
        }
        let nothing = Timer::start(Kind::Timer, secs(0), t0);
        assert_eq!((nothing.state(t0), nothing.fraction(t0)), (Status::Over, 0.0));
    }

    #[test]
    fn reads_what_a_person_types() {
        let (m, h) = (60, 3600);
        for (text, want) in [
            ("5", 5 * m),
            (" 5 ", 5 * m),
            ("5 min", 5 * m),
            ("5min", 5 * m),
            ("5m", 5 * m),
            ("5 MIN", 5 * m),
            ("1 minuto", m),
            ("25 minutos", 25 * m),
            ("1 minute", m),
            ("25 minutes", 25 * m),
            ("90", 90 * m),
            ("1h", h),
            ("1 hora", h),
            ("2 horas", 2 * h),
            ("2 hours", 2 * h),
            ("1h 30", h + 30 * m),
            ("1h30", h + 30 * m),
            ("1h30m", h + 30 * m),
            ("1 hora 30 minutos", h + 30 * m),
            ("1h 5m 10s", h + 5 * m + 10),
            ("1h 10s", h + 10),
            ("1m 30", 90),
            ("90s", 90),
            ("90 seg", 90),
            ("90 segundos", 90),
            ("90 seconds", 90),
            ("1:30", 90),
            ("0:45", 45),
            ("90:00", 90 * m),
            ("1:30:00", h + 30 * m),
            ("24h", 24 * h),
            ("24:00:00", 24 * h),
            ("1440", 24 * h),
        ] {
            assert_eq!(parse(text), Some(secs(want)), "{text:?}");
        }
    }

    #[test]
    fn refuses_nonsense() {
        for text in [
            "", " ", "abc", "min", "h", "-5", "+5", "5 5", "5 potatoes", "5m 5m", "30m 1h", "90s 5", "1.5h", "5!", "٥", "5 ñ",
            ":", "1:", ":30", "1:5", "1:60", "1:60:00", "1:30:60", "1:2:3:4", "01:00:00:00", "1:+5", "1: 30", "1:30 min",
            "0", "0s", "0:00", "25h", "24h 1s", "1441", "24:00:01", "99999999999999999999", "18446744073709551615h",
            "18446744073709551615:00:00",
        ] {
            assert_eq!(parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn reads_like_a_clock() {
        for (left, want) in [(0, "0:00"), (5, "0:05"), (60, "1:00"), (299, "4:59"), (3600, "1:00:00"), (3899, "1:04:59"), (DAY, "24:00:00")] {
            assert_eq!(label(secs(left)), want);
        }
        assert_eq!(label(Duration::from_millis(1)), "0:01", "0:00 is for when it is over");
        assert_eq!(label(Duration::from_millis(59_001)), "1:00");
    }
}
