//! What lumbak itself uses: one reading of it, a point a minute of the last three hours, and how all of it is said.
use std::time::Duration;

/// Three hours, a point a minute.
pub const POINTS: usize = 180;

/// What our process has used up to one moment. Memory in bytes, its private ones.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Read {
    /// When: since any moment, always the same, leaving out the time the PC slept.
    pub at: Duration,
    /// Processor time, of all its threads.
    pub used: Duration,
    pub memory: u64,
    pub peak: u64,
}

impl Read {
    pub fn megabytes(&self) -> f32 {
        megabytes(self.memory)
    }

    /// How much of all the `processors` it used since `before`, of 100: as Task Manager counts it.
    pub fn share(&self, before: &Read, processors: u32) -> f32 {
        let (used, time) = (self.used.saturating_sub(before.used), self.at.saturating_sub(before.at));
        if time.is_zero() { 0.0 } else { used.as_secs_f32() / time.as_secs_f32() / processors.max(1) as f32 * 100.0 }
    }
}

/// Bytes as Windows counts them, in MB.
pub fn megabytes(bytes: u64) -> f32 {
    bytes as f32 / 1048576.0
}

/// A minute: the memory at its end, in MB, and the share of the processor in it, of 100.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub memory: f32,
    pub share: f32,
}

/// The last three hours, the newest last. It never grows: 2 KB.
pub struct History {
    points: [Option<Point>; POINTS],
    /// The minute of the last point.
    minute: u64,
}

impl Default for History {
    fn default() -> Self {
        History { points: [None; POINTS], minute: 0 }
    }
}

impl History {
    /// The minute of the last point (0: there is none).
    pub fn minute(&self) -> u64 {
        self.minute
    }

    /// The point of `minute` (since any one, always the same). Those nobody measured before it are holes; a clock put
    /// back goes on from where it was.
    pub fn tell(&mut self, minute: u64, point: Point) {
        let gone = minute.checked_sub(self.minute).map_or(1, |n| n.clamp(1, POINTS as u64) as usize);
        self.minute = minute;
        self.points.rotate_left(gone);
        self.points[POINTS - gone..].fill(None);
        self.points[POINTS - 1] = Some(point);
    }

    /// Oldest first, holes included.
    pub fn points(&self) -> &[Option<Point>; POINTS] {
        &self.points
    }

    /// The most of one of them, if there is any point.
    pub fn highest(&self, of: fn(&Point) -> f32) -> Option<f32> {
        self.points.iter().flatten().map(of).reduce(f32::max)
    }
}

/// What the memory's line is drawn against, MB: the round number over its highest.
pub fn memory_scale(highest: f32) -> f32 {
    let mut top = 32.0;
    while top <= highest {
        top *= 2.0;
    }
    top
}

/// And the processor's, of 100: its highest, but never so little that next to nothing looks like a lot.
pub fn share_scale(highest: f32) -> f32 {
    highest.max(1.0)
}

/// "14.5 MB".
pub fn memory(megabytes: f32) -> String {
    format!("{megabytes:.1} MB")
}

/// "0.1 %".
pub fn percent(share: f32) -> String {
    format!("{share:.1} %")
}

/// How long it has been running, in two units: "42 s", "12 min", "3 h 12 min", "2 d 3 h".
pub fn running(time: Duration) -> String {
    let secs = time.as_secs();
    let (days, hours, minutes) = (secs / 86_400, secs / 3600 % 24, secs / 60 % 60);
    match (days, hours, minutes) {
        (0, 0, 0) => format!("{secs} s"),
        (0, 0, _) => format!("{minutes} min"),
        (0, ..) => format!("{hours} h {minutes} min"),
        _ => format!("{days} d {hours} h"),
    }
}

/// Processor time, which is short: "2.3 s", "1 min 4 s", and from an hour on as [`running`].
pub fn spent(time: Duration) -> String {
    match time.as_secs() {
        secs @ 0..60 => format!("{secs}.{} s", time.subsec_millis() / 100),
        secs @ 60..3600 => format!("{} min {} s", secs / 60, secs % 60),
        _ => running(time),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(minutes: &[(u64, f32)]) -> History {
        let mut h = History::default();
        minutes.iter().for_each(|(minute, share)| h.tell(*minute, Point { memory: 14.0, share: *share }));
        h
    }

    fn end(h: &History, n: usize) -> Vec<Option<f32>> {
        h.points()[POINTS - n..].iter().map(|p| p.map(|p| p.share)).collect()
    }

    #[test]
    fn a_point_each_minute_and_a_hole_for_those_nobody_measured() {
        assert_eq!(end(&told(&[(1000, 1.0), (1001, 2.0), (1004, 3.0)]), 6), [None, Some(1.0), Some(2.0), None, None, Some(3.0)]);
    }

    #[test]
    fn a_clock_put_back_goes_on_from_where_it_was() {
        assert_eq!(end(&told(&[(1000, 1.0), (940, 2.0), (941, 3.0)]), 4), [None, Some(1.0), Some(2.0), Some(3.0)]);
    }

    #[test]
    fn what_is_older_than_three_hours_is_forgotten() {
        let h = told(&[(1000, 9.0), (1001, 1.0), (1001 + POINTS as u64 - 1, 2.0)]);
        assert_eq!((h.points()[0].map(|p| p.share), h.highest(|p| p.share)), (Some(1.0), Some(2.0)));
        assert_eq!(told(&[(1000, 9.0), (9000, 2.0)]).points().iter().flatten().count(), 1);
    }

    #[test]
    fn no_points_have_no_highest() {
        assert_eq!(History::default().highest(|p| p.memory), None);
    }

    #[test]
    fn the_share_is_of_all_the_processors_and_of_the_time_between() {
        let at = |secs, ms| Read { at: Duration::from_secs(secs), used: Duration::from_millis(ms), ..Read::default() };
        assert_eq!(at(12, 500).share(&at(10, 180), 16), 1.0);
        // (Nothing between them, and one that goes back.)
        assert_eq!((at(10, 500).share(&at(10, 180), 16), at(12, 100).share(&at(10, 180), 16)), (0.0, 0.0));
    }

    #[test]
    fn the_scales_keep_next_to_nothing_low() {
        assert_eq!([0.0, 14.5, 31.9, 32.0, 70.0, 300.0].map(memory_scale), [32.0, 32.0, 32.0, 64.0, 128.0, 512.0]);
        assert_eq!([0.0, 0.3, 1.0, 2.4].map(share_scale), [1.0, 1.0, 1.0, 2.4]);
    }

    #[test]
    fn the_numbers_have_one_decimal() {
        assert_eq!([megabytes(15_204_352), 19.16, 102.0].map(memory), ["14.5 MB", "19.2 MB", "102.0 MB"]);
        assert_eq!([0.0, 0.049, 0.051, 0.12, 12.0].map(percent), ["0.0 %", "0.0 %", "0.1 %", "0.1 %", "12.0 %"]);
    }

    #[test]
    fn times_are_told_in_two_units_at_most() {
        let secs = Duration::from_secs;
        assert_eq!([0, 59, 60, 3599, 3600, 11_520, 86_399, 183_600].map(|s| running(secs(s))), ["0 s", "59 s", "1 min", "59 min", "1 h 0 min", "3 h 12 min", "23 h 59 min", "2 d 3 h"]);
        assert_eq!([0, 2_390, 59_999, 64_000, 3_840_000].map(|ms| spent(Duration::from_millis(ms))), ["0.0 s", "2.3 s", "59.9 s", "1 min 4 s", "1 h 4 min"]);
    }
}
