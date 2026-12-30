//! The calendar's arithmetic, in the Gregorian calendar. Months are 1 to 12, as Windows counts them;
//! their names and the weekdays' are the app's.

/// Ordered by time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    /// 1 to 12.
    pub month: u8,
    /// 1 to 31.
    pub day: u8,
}

/// The day a week starts on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum First {
    #[default]
    Monday,
    Sunday,
}

/// A day as the calendar shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub date: Date,
    /// Of a neighbouring month, there to fill the week.
    pub outside: bool,
    pub today: bool,
}

pub type Week = [Cell; 7];

/// 0 is Monday, 6 is Sunday, whatever day the weeks start on.
pub fn weekday(date: Date) -> u8 {
    // Day 0, 1 January 1970, was a Thursday.
    (days(date) + 3).rem_euclid(7) as u8
}

/// The weeks that hold the month, four to six of them, whole.
pub fn grid(year: i32, month: u8, first: First, today: Date) -> Vec<Week> {
    let start = Date { year, month, day: 1 };
    let (year, month) = next(year, month);
    let end = days(Date { year, month, day: 1 });
    (week_start(start, first)..end).step_by(7).map(|from| cells(from, start.month, today)).collect()
}

/// Six weeks from the one the month starts in: as many as any needs, so that all are as high.
pub fn six(year: i32, month: u8, first: First, today: Date) -> [Week; 6] {
    let from = week_start(Date { year, month, day: 1 }, first);
    std::array::from_fn(|i| cells(from + 7 * i as i64, month, today))
}

/// The week that holds `day`. The days of another month than its own are `outside`.
pub fn week(day: Date, first: First, today: Date) -> Week {
    cells(week_start(day, first), day.month, today)
}

/// The month before.
pub fn previous(year: i32, month: u8) -> (i32, u8) {
    if month <= 1 { (year - 1, 12) } else { (year, month - 1) }
}

/// The month after.
pub fn next(year: i32, month: u8) -> (i32, u8) {
    if month >= 12 { (year + 1, 1) } else { (year, month + 1) }
}

/// The day number on which the week of `day` starts.
fn week_start(day: Date, first: First) -> i64 {
    let since = match first {
        First::Monday => weekday(day),
        First::Sunday => (weekday(day) + 1) % 7,
    };
    days(day) - i64::from(since)
}

fn cells(from: i64, month: u8, today: Date) -> Week {
    std::array::from_fn(|i| {
        let date = date(from + i as i64);
        Cell { date, outside: date.month != month, today: date == today }
    })
}

// Both ways between a date and its number, counting from 1 January 1970. Years are taken from March,
// so that the leap day is the last of its year, and in groups of 400, which all have the same days.

/// In 400 years.
const ERA: i64 = 146_097;
/// From 1 March of year 0 to 1 January 1970.
const EPOCH: i64 = 719_468;

pub fn days(date: Date) -> i64 {
    let (month, day) = (i64::from(date.month), i64::from(date.day));
    let year = i64::from(date.year) - i64::from(month <= 2);
    let (era, of_era) = (year.div_euclid(400), year.rem_euclid(400));
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * ERA + of_era * 365 + of_era / 4 - of_era / 100 + of_year - EPOCH
}

pub fn date(days: i64) -> Date {
    let days = days + EPOCH;
    let (era, of_era) = (days.div_euclid(ERA), days.rem_euclid(ERA));
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let from_march = (5 * of_year + 2) / 153;
    let day = of_year - (153 * from_march + 2) / 5 + 1;
    let month = (from_march + 2) % 12 + 1;
    Date { year: (era * 400 + year + i64::from(month <= 2)) as i32, month: month as u8, day: day as u8 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(year: i32, month: u8, day: u8) -> Date {
        Date { year, month, day }
    }

    const NEVER: Date = Date { year: 1, month: 1, day: 1 };

    /// The days as they read, those of the neighbours in brackets.
    fn show(weeks: &[Week]) -> Vec<String> {
        let one = |c: &Cell| if c.outside { format!("({})", c.date.day) } else { c.date.day.to_string() };
        weeks.iter().map(|w| w.iter().map(one).collect::<Vec<_>>().join(" ")).collect()
    }

    #[test]
    fn known_days_of_the_week() {
        const MON: u8 = 0;
        const TUE: u8 = 1;
        const WED: u8 = 2;
        const THU: u8 = 3;
        const FRI: u8 = 4;
        const SAT: u8 = 5;
        const SUN: u8 = 6;
        for (date, want) in [
            (d(1582, 10, 15), FRI),
            (d(1900, 1, 1), MON),
            (d(1900, 2, 28), WED),
            (d(1900, 3, 1), THU),
            (d(1969, 7, 20), SUN),
            (d(1969, 12, 31), WED),
            (d(1970, 1, 1), THU),
            (d(2000, 1, 1), SAT),
            (d(2000, 2, 29), TUE),
            (d(2000, 3, 1), WED),
            (d(2024, 2, 29), THU),
            (d(2024, 3, 1), FRI),
            (d(2026, 12, 25), FRI),
            (d(2100, 2, 28), SUN),
            (d(2100, 3, 1), MON),
        ] {
            assert_eq!(weekday(date), want, "{date:?}");
        }
    }

    /// Eight centuries, day by day, against the rule of the leap years written out.
    #[test]
    fn every_day_follows_the_one_before() {
        let mut number = days(d(1600, 1, 1));
        let mut weekday_now = weekday(d(1600, 1, 1));
        for year in 1600..2400 {
            let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
            for (month, length) in (1..).zip([31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]) {
                for day in 1..=length {
                    let today = d(year, month, day);
                    assert_eq!((days(today), date(number), weekday(today)), (number, today, weekday_now));
                    number += 1;
                    weekday_now = (weekday_now + 1) % 7;
                }
            }
        }
    }

    #[test]
    fn six_weeks_are_filled_past_the_month() {
        // February 2027 is four weeks to the day.
        let weeks = six(2027, 2, First::Monday, NEVER);
        assert_eq!((show(&weeks[..1]), show(&weeks[4..])), (vec!["1 2 3 4 5 6 7".to_string()], ["(1) (2) (3) (4) (5) (6) (7)", "(8) (9) (10) (11) (12) (13) (14)"].map(String::from).to_vec()));
        assert_eq!(six(2026, 12, First::Sunday, NEVER)[..5], grid(2026, 12, First::Sunday, NEVER)[..]);
    }

    #[test]
    fn a_month_from_monday_and_from_sunday() {
        let weeks = grid(2026, 12, First::Monday, NEVER);
        assert_eq!(show(&weeks), ["(30) 1 2 3 4 5 6", "7 8 9 10 11 12 13", "14 15 16 17 18 19 20", "21 22 23 24 25 26 27", "28 29 30 31 (1) (2) (3)"]);
        assert_eq!((weeks[0][0].date, weeks[4][6].date), (d(2026, 11, 30), d(2027, 1, 3)), "into the year after");
        let weeks = grid(2026, 12, First::Sunday, NEVER);
        assert_eq!(show(&weeks), ["(29) (30) 1 2 3 4 5", "6 7 8 9 10 11 12", "13 14 15 16 17 18 19", "20 21 22 23 24 25 26", "27 28 29 30 31 (1) (2)"]);
        assert_eq!(grid(2027, 1, First::Monday, NEVER)[0][0].date, d(2026, 12, 28), "and the year before");
    }

    #[test]
    fn four_weeks_or_six_when_the_month_needs_them() {
        let four = grid(2021, 2, First::Monday, NEVER);
        assert!(four.len() == 4 && four.iter().flatten().all(|c| !c.outside));
        assert_eq!(grid(2021, 2, First::Sunday, NEVER).len(), 5);
        let six = grid(2026, 8, First::Monday, NEVER);
        assert_eq!((six.len(), show(&six)[5].as_str()), (6, "31 (1) (2) (3) (4) (5) (6)"));
    }

    #[test]
    fn every_grid_holds_its_whole_month() {
        for first in [First::Monday, First::Sunday] {
            let (mut year, mut month) = (1999, 1);
            while year < 2029 {
                let weeks = grid(year, month, first, NEVER);
                let inside: Vec<u8> = weeks.iter().flatten().filter(|c| !c.outside).map(|c| c.date.day).collect();
                let after = next(year, month);
                let length = (days(d(after.0, after.1, 1)) - days(d(year, month, 1))) as u8;
                assert_eq!(inside, (1..=length).collect::<Vec<_>>());
                let starts = if first == First::Monday { 0 } else { 6 };
                assert!(weeks.iter().all(|w| weekday(w[0].date) == starts && w.iter().any(|c| !c.outside)));
                (year, month) = after;
            }
        }
    }

    #[test]
    fn today_is_one_cell_or_none() {
        let marked = |year, month, today| -> Vec<Cell> { grid(year, month, First::Monday, today).into_iter().flatten().filter(|c| c.today).collect() };
        let today = d(2026, 12, 25);
        assert_eq!(marked(2026, 12, today), [Cell { date: today, outside: false, today: true }]);
        assert_eq!(marked(2025, 12, today), []);
        let today = d(2027, 1, 1);
        assert_eq!(marked(2026, 12, today), [Cell { date: today, outside: true, today: true }], "also among the neighbours");
    }

    #[test]
    fn the_week_of_a_day() {
        let show_one = |day, first| show(&[week(day, first, day)]).remove(0);
        assert_eq!(show_one(d(2026, 12, 25), First::Monday), "21 22 23 24 25 26 27");
        assert_eq!(show_one(d(2026, 12, 27), First::Monday), "21 22 23 24 25 26 27");
        assert_eq!(show_one(d(2026, 12, 27), First::Sunday), "27 28 29 30 31 (1) (2)");
        assert_eq!(show_one(d(2024, 2, 29), First::Monday), "26 27 28 29 (1) (2) (3)");
        assert!(week(d(2026, 12, 25), First::Monday, d(2026, 12, 25))[4].today);
    }

    #[test]
    fn months_go_round_the_year() {
        assert_eq!((next(2026, 11), next(2026, 12)), ((2026, 12), (2027, 1)));
        assert_eq!((previous(2027, 2), previous(2027, 1)), ((2027, 1), (2026, 12)));
    }
}
