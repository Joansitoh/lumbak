//! What the load's pill remembers: how busy the PC was these last minutes, a step every two seconds.
use crate::settings::Load;
use std::time::Duration;

/// From one step to the next: how often the PC is read.
pub const STEP: Duration = Duration::from_secs(2);
/// Five minutes of them.
pub const STEPS: usize = 150;
/// So many steps missed at most are a read that came late: its numbers are of all that time.
const LATE: usize = 3;

/// How many values there are.
pub const VALUES: usize = Load::ALL.len();

/// Each of 100, or in bytes per second (`Load::is_rate`), in the order of `Load::ALL`. None: not read, or this PC has no
/// such thing; and the disk, always: its numbers are its drives' (`Drives`).
pub type Now = [Option<u32>; VALUES];

/// A drive and its bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drive {
    pub letter: char,
    pub free: u64,
    pub total: u64,
}

impl Drive {
    /// What is used, of 100.
    pub fn used(&self) -> u32 {
        (self.total.saturating_sub(self.free) as f64 / self.total.max(1) as f64 * 100.0).round() as u32
    }
}

/// So many drives are told.
// ponytail: from the ninth on they are left out; more would not fit on the pill, nor their rows in the panel.
pub const DRIVES: usize = 8;
pub type Drives = [Option<Drive>; DRIVES];

/// The first of `found`, as many as are told. (Those past them are not even asked for.)
pub fn drives(found: impl Iterator<Item = Drive>) -> Drives {
    let mut kept = Drives::default();
    kept.iter_mut().zip(found).for_each(|(place, drive)| *place = Some(drive));
    kept
}

/// How hot something is, in whole degrees Celsius.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heat {
    pub now: i32,
    /// From here on it is too much, as the thing itself says: it slows down, or doesn't stand it for long.
    pub limit: Option<i32>,
}

/// Outside these nobody's sensor is right: 0 is what one that isn't there says.
const SANE: std::ops::Range<i32> = 1..150;
/// Nor is a limit under this one: some cards write 10 °C there.
const LEAST: i32 = 45;
/// One that was too hot is so until it is as many degrees under its limit: on the edge its colour would come and go.
const CALM: i32 = 3;

impl Heat {
    /// What a sensor says, with the limits it tells, the lowest first; those it doesn't know are 0 or nonsense. None: it isn't
    /// to be believed.
    pub fn told(now: i32, limits: [i32; 2]) -> Option<Heat> {
        SANE.contains(&now).then(|| Heat { now, limit: limits.into_iter().find(|limit| (LEAST..SANE.end).contains(limit)) })
    }

    /// Whether it is too hot, if a moment ago it was so or not.
    pub fn high(&self, was: bool) -> bool {
        self.limit.is_some_and(|limit| self.now >= if was { limit - CALM } else { limit })
    }

    /// As it is written: "62 °C", or "144 °F".
    pub fn said(&self, fahrenheit: bool) -> String {
        if fahrenheit { format!("{} °F", (self.now as f32 * 1.8 + 32.0).round()) } else { format!("{} °C", self.now) }
    }
}

/// One thing the pill tells: a value or, of the disk, a drive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Thing {
    pub load: Load,
    pub drive: Option<char>,
}

/// Each step's numbers, the newest last. It never grows: 8400 bytes.
pub struct History {
    steps: [Now; STEPS],
    /// When the last ones were told.
    at: Duration,
    /// The drives the last time they were read: only the last, there is no line of them.
    pub drives: Drives,
    /// How hot those that say it are: read only while somebody looks at the panel, so there is no line of them either.
    pub heats: Vec<(Thing, Heat)>,
}

impl Default for History {
    fn default() -> Self {
        History { steps: [[None; VALUES]; STEPS], at: Duration::ZERO, drives: Drives::default(), heats: Vec::new() }
    }
}

impl History {
    /// These are the numbers at `at` (since any moment, always the same). Too soon for another step they
    /// take the place of the last ones; after a time nobody read, that time stays empty.
    pub fn tell(&mut self, at: Duration, now: Now) {
        let gone = (at.saturating_sub(self.at).as_secs_f32() / STEP.as_secs_f32()).round() as usize;
        self.at = at;
        self.steps.rotate_left(gone.min(STEPS));
        let missed = &mut self.steps[STEPS - gone.clamp(1, STEPS)..];
        missed.fill(if gone > LATE { [None; VALUES] } else { now });
        self.steps[STEPS - 1] = now;
    }

    /// One thing's numbers, oldest first.
    pub fn of(&self, what: Load) -> impl ExactSizeIterator<Item = Option<u32>> {
        self.steps.iter().map(move |step| step[what as usize])
    }

    /// The most it has been, of what is remembered.
    pub fn highest(&self, what: Load) -> Option<u32> {
        self.of(what).flatten().max()
    }

    pub fn heat(&self, what: Thing) -> Option<Heat> {
        self.heats.iter().find(|(thing, _)| *thing == what).map(|(_, heat)| *heat)
    }

    /// The last numbers told.
    pub fn last(&self) -> Now {
        self.steps[STEPS - 1]
    }

    /// What there is to tell of `values` now, in that order: the disk is each of its drives.
    pub fn told(&self, values: &[Load]) -> Vec<(Thing, u32)> {
        let (now, mut told) = (self.last(), Vec::new());
        for &load in values {
            if load == Load::Disk {
                told.extend(self.drives.iter().flatten().map(|d| (Thing { load, drive: Some(d.letter) }, d.used())));
            } else {
                told.extend(now[load as usize].map(|v| (Thing { load, drive: None }, v)));
            }
        }
        told
    }
}

/// The widest a rate can be, one for each way of writing it: whoever shows one keeps the room of the widest of these.
pub const RATES: [&str; 5] = ["000 KB/s", "000 MB/s", "0.0 MB/s", "000 GB/s", "0.0 GB/s"];

/// Bytes per second as they are told, in three figures at most: "0 KB/s", "999 KB/s", "1.2 MB/s", "120 MB/s".
pub fn rate(bytes: u32) -> String {
    short(bytes as f64 / 1e3, 1e3, ["KB/s", "MB/s", "GB/s"])
}

/// The space on a disk, counted as Windows does (1024 to the next): "850 MB", "312 GB", "1.8 TB".
pub fn space(bytes: u64) -> String {
    short(bytes as f64 / 1048576.0, 1024.0, ["MB", "GB", "TB"])
}

/// `value` of the first of `units`, `next` times bigger each, in the one that leaves it under 1000: with a decimal under
/// 10, but in the first unit.
fn short(mut value: f64, next: f64, units: [&str; 3]) -> String {
    let mut unit = 0;
    // (Where it would be written as 1000, and as 10.0.)
    while value >= 999.5 && unit + 1 < units.len() {
        value /= next;
        unit += 1;
    }
    let decimals = usize::from(unit > 0 && value < 9.95);
    format!("{value:.decimals$} {}", units[unit])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(at: &[(u64, u32)]) -> History {
        let mut h = History::default();
        at.iter().for_each(|(ms, v)| {
            let mut now = Now::default();
            now[Load::Cpu as usize] = Some(*v);
            h.tell(Duration::from_millis(*ms), now);
        });
        h
    }

    fn end(h: &History, n: usize) -> Vec<Option<u32>> {
        h.of(Load::Cpu).skip(STEPS - n).collect()
    }

    #[test]
    fn a_step_for_each_read_though_they_drift() {
        let reads: Vec<(u64, u32)> = (1..=100).map(|n| (n * 2015, n as u32)).collect();
        assert_eq!(end(&told(&reads), 101), [None].into_iter().chain((1..=100).map(Some)).collect::<Vec<_>>());
    }

    #[test]
    fn one_too_soon_takes_the_place_of_the_last() {
        assert_eq!(end(&told(&[(2000, 1), (4000, 2), (4500, 3)]), 3), [None, Some(1), Some(3)]);
    }

    #[test]
    fn one_a_little_late_is_of_all_that_time() {
        assert_eq!(end(&told(&[(2000, 1), (6000, 2)]), 3), [Some(1), Some(2), Some(2)]);
    }

    #[test]
    fn a_time_nobody_read_stays_empty() {
        assert_eq!(end(&told(&[(2000, 9), (12_000, 2)]), 6), [Some(9), None, None, None, None, Some(2)]);
    }

    #[test]
    fn what_is_old_is_forgotten() {
        let h = told(&[(2000, 90), (3_600_000, 2)]);
        assert_eq!((h.highest(Load::Cpu), h.highest(Load::Gpu)), (Some(2), None));
    }

    fn drive(letter: char) -> Drive {
        Drive { letter, free: 1, total: 4 }
    }

    #[test]
    fn the_first_drives_are_kept_and_no_more_are_asked() {
        let mut asked = 0;
        let kept = drives(('C'..='Z').inspect(|_| asked += 1).map(drive));
        assert_eq!(kept.map(|d| d.unwrap().letter), ['C', 'D', 'E', 'F', 'G', 'H', 'I', 'J']);
        assert_eq!(asked, DRIVES);
    }

    #[test]
    fn a_drive_with_no_size_is_empty() {
        assert_eq!([(1, 4), (4, 4), (0, 4), (0, 0), (9, 4)].map(|(free, total)| Drive { letter: 'C', free, total }.used()), [75, 0, 100, 0, 0]);
    }

    #[test]
    fn the_disk_is_told_as_its_drives_in_its_place() {
        let mut h = told(&[(2000, 7)]);
        h.drives = drives("CE".chars().map(drive));
        let said = h.told(&[Load::Gpu, Load::Disk, Load::Cpu]);
        assert_eq!(said.iter().map(|(t, v)| (t.load, t.drive, *v)).collect::<Vec<_>>(), [(Load::Disk, Some('C'), 75), (Load::Disk, Some('E'), 75), (Load::Cpu, None, 7)]);
    }

    #[test]
    fn a_rate_is_kept_whole() {
        assert_eq!(told(&[(2000, 7), (4000, 1_250_000_000), (6000, 9)]).highest(Load::Cpu), Some(1_250_000_000));
    }

    #[test]
    fn a_rate_has_three_figures_at_most() {
        let said = [
            (0, "0 KB/s"), (499, "0 KB/s"), (1_200, "1 KB/s"), (12_000, "12 KB/s"), (999_000, "999 KB/s"), (999_499, "999 KB/s"),
            (999_500, "1.0 MB/s"), (1_000_000, "1.0 MB/s"), (1_240_000, "1.2 MB/s"), (9_949_000, "9.9 MB/s"), (9_950_000, "10 MB/s"),
            (99_900_000, "100 MB/s"), (120_000_000, "120 MB/s"), (999_499_000, "999 MB/s"), (999_500_000, "1.0 GB/s"), (1_200_000_000, "1.2 GB/s"),
            (u32::MAX, "4.3 GB/s"),
        ];
        said.into_iter().for_each(|(bytes, text)| assert_eq!(rate(bytes), text, "{bytes}"));
    }

    #[test]
    fn space_is_counted_as_windows_does() {
        let gb = |n: u64| n << 30;
        assert_eq!([850 << 20, gb(5) + (gb(1) >> 2), gb(312), gb(931), gb(1863)].map(space), ["850 MB", "5.2 GB", "312 GB", "931 GB", "1.8 TB"]);
    }

    #[test]
    fn what_no_sensor_would_say_is_not_told() {
        // (Not there, a disk's "not reported", and none in Kelvin.)
        assert_eq!([0, -32768, -273, 150].map(|now| Heat::told(now, [70, 80])), [None; 4]);
        assert_eq!([1, 149].map(|now| Heat::told(now, [70, 80]).unwrap().now), [1, 149]);
    }

    #[test]
    fn a_limit_is_the_first_the_thing_tells_that_can_be_one() {
        let limit = |limits| Heat::told(50, limits).unwrap().limit;
        assert_eq!([[85, 95], [0, 95], [-273, 0], [0, 10], [70, -32768]].map(limit), [Some(85), Some(95), None, None, Some(70)]);
    }

    #[test]
    fn it_is_too_hot_from_its_limit_on_and_not_again_and_again_at_the_edge() {
        let mut high = false;
        let seen = [69, 70, 69, 70, 68, 67, 66, 69, 70].map(|now| {
            high = Heat { now, limit: Some(70) }.high(high);
            high
        });
        assert_eq!(seen, [false, true, true, true, true, true, false, false, true]);
        assert!(!Heat { now: 149, limit: None }.high(false), "it says no limit");
    }

    #[test]
    fn a_temperature_is_written_whole_in_either_unit() {
        let said = [1, 41, 62, 100].map(|now| Heat { now, limit: None }).map(|heat| (heat.said(false), heat.said(true)));
        assert_eq!(said, [("1 °C", "34 °F"), ("41 °C", "106 °F"), ("62 °C", "144 °F"), ("100 °C", "212 °F")].map(|(c, f)| (c.to_string(), f.to_string())));
    }

    /// `of` finds a thing by its place in the enum, and those who tell go by `Load::ALL`.
    #[test]
    fn the_order_is_that_of_all() {
        assert!(Load::ALL.iter().enumerate().all(|(i, (what, _))| *what as usize == i));
    }
}
