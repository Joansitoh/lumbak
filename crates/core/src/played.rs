//! Where a track is: what its player said of it once, counted on from then.
use std::time::{Duration, Instant};

/// Longer than this is no length: some players say an absurd one for what has none (a live stream).
const LONGEST: Duration = Duration::from_secs(100 * 60 * 60);

/// A track with a beginning and an end.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Played {
    /// Where it was at `read`.
    pub at: Duration,
    pub read: Instant,
    pub length: Duration,
    /// How fast it goes on by itself: 1.0, more or less, or 0 while it is paused.
    pub rate: f64,
    /// Its player can be asked to go elsewhere in it.
    pub seeks: bool,
}

impl Played {
    /// None if its length makes no sense: then there is nothing to show of it.
    pub fn new(at: Duration, read: Instant, length: Duration, rate: f64, seeks: bool) -> Option<Self> {
        (Duration::from_secs(1)..=LONGEST).contains(&length).then_some(Played { at: at.min(length), read, length, rate: rate.clamp(0.0, 100.0), seeks })
    }

    /// Where it is, if nobody touches it meanwhile.
    pub fn at(&self, now: Instant) -> Duration {
        (self.at + now.saturating_duration_since(self.read).mul_f64(self.rate)).min(self.length)
    }

    /// And as a part of it all, 0 to 1.
    pub fn part(&self, now: Instant) -> f32 {
        self.at(now).div_duration_f32(self.length)
    }

    /// How long until it ends. None: it isn't going there (paused, or there already).
    pub fn left(&self, now: Instant) -> Option<Duration> {
        self.until(self.length, now)
    }

    /// How long until its [`figures`] are others. None: they won't be.
    pub fn next(&self, now: Instant) -> Option<Duration> {
        self.until(Duration::from_secs(self.at(now).as_secs() + 1).min(self.length), now)
    }

    /// How long until it is at `to`. None: it is past that, or not going there.
    pub fn until(&self, to: Duration, now: Instant) -> Option<Duration> {
        let left = to.checked_sub(self.at(now)).filter(|left| !left.is_zero() && self.rate > 0.0)?;
        Duration::try_from_secs_f64(left.as_secs_f64() / self.rate).ok()
    }

    /// Where that part of it is.
    pub fn place(&self, part: f32) -> Duration {
        self.length.mul_f32(part.clamp(0.0, 1.0)).min(self.length)
    }

    /// The same, taken there.
    pub fn sought(&self, part: f32, now: Instant) -> Self {
        Played { at: self.place(part), read: now, ..*self }
    }
}

/// "3:07", "1:02:03": the seconds that have passed whole.
pub fn figures(at: Duration) -> String {
    crate::timer::label(Duration::from_secs(at.as_secs()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn secs(s: u64) -> Duration {
        Duration::from_secs(s)
    }

    fn track(at: u64, rate: f64) -> (Played, Instant) {
        let now = Instant::now();
        (Played::new(secs(at), now, secs(200), rate, true).unwrap(), now)
    }

    #[test]
    fn it_goes_on_at_its_rate_and_no_further_than_its_end() {
        let (one, now) = track(50, 1.0);
        assert_eq!((one.at(now + secs(10)), one.part(now + secs(50)), one.at(now + secs(900))), (secs(60), 0.5, secs(200)));
        let (fast, now) = track(50, 1.5);
        assert_eq!((fast.at(now + secs(10)), fast.left(now)), (secs(65), Some(secs(100))));
    }

    #[test]
    fn paused_or_over_it_stays() {
        let (paused, now) = track(50, 0.0);
        assert_eq!((paused.at(now + secs(10)), paused.left(now), paused.next(now)), (secs(50), None, None));
        let (over, now) = track(200, 1.0);
        assert_eq!((over.left(now), over.next(now)), (None, None));
    }

    /// The timer rings when the figures change and not a second after it was set.
    #[test]
    fn its_figures_change_at_whole_seconds_of_the_track() {
        let (one, now) = track(50, 1.0);
        assert_eq!(one.next(now + Duration::from_millis(300)), Some(Duration::from_millis(700)));
        let (twice, now) = track(50, 2.0);
        assert_eq!(twice.next(now), Some(Duration::from_millis(500)));
    }

    #[test]
    fn taken_elsewhere_it_goes_on_from_there() {
        let (one, now) = track(50, 1.0);
        let later = now + secs(30);
        let there = one.sought(0.25, later);
        assert_eq!((there.at(later), there.at(later + secs(5)), there.length), (secs(50), secs(55), secs(200)));
        assert_eq!((one.place(-1.0), one.place(7.0)), (secs(0), secs(200)));
    }

    #[test]
    fn a_length_that_makes_no_sense_is_none() {
        let of = |length| Played::new(secs(0), Instant::now(), length, 1.0, false);
        assert!(of(secs(0)).is_none() && of(secs(3600 * 24 * 365)).is_none() && of(secs(1)).is_some());
    }

    #[test]
    fn figures_count_what_has_passed_whole() {
        assert_eq!([figures(Duration::from_millis(59_999)), figures(secs(187)), figures(secs(3723))], ["0:59", "3:07", "1:02:03"]);
    }
}
