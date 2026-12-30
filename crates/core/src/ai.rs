//! What is left of the plans the user's AI programs are signed in with: what their files and their providers' answers
//! say, and what is told of it. Asking is `lumbak_platform::ai`'s. (The cases, and where each provider is asked, are v1's.)
//!
//! **What is read here opens the user's accounts.** So nothing that holds a key, a name or an address has a `Debug` out of
//! the tests: it can't be written to a log by mistake.
use crate::month::Date;
use crate::settings::AiShows;

mod logos;
pub(crate) mod readers;
mod sources;
pub use readers::{antigravity_page, antigravity_usage, claude_desktop, claude_status, claude_usage, claude_version};
use sources::{bounded, plain};
pub use sources::{ACCOUNTS, Ai, Place, SOURCES, Sign, Source};

/// In English and in Spanish: what a limit is called is the same for all who have one like it.
pub type Name = (&'static str, &'static str);

/// What comes of asking.
pub type Got = Result<Vec<Limit>, Fail>;

/// Why there are no new numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fail {
    /// Its program isn't signed in on this PC, or isn't there; or there is no key for it.
    SignedOut,
    /// Its program has to renew the sign-in. (It is never done for it: what it renews with changes each time, and doing it
    /// behind its back would sign it out.)
    Expired,
    /// The provider doesn't take the sign-in, or the key.
    Rejected,
    /// The provider asks to be asked less.
    Busy,
    Offline,
    /// Another answer than 200.
    Answer(u32),
    /// Its file, or its answer, can't be understood.
    Unexpected,
    /// It answered, and the account has no limits: it is no plan.
    Empty,
    /// Its program is there, and is too old to be asked.
    Old,
}

/// What is counted that has no limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Usd,
    Cny,
    Tokens,
    /// Or points: whatever the provider calls its own.
    Credits,
}

/// One limit of a plan; or, with a unit, an amount with none: money left, or spent.
#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct Limit {
    /// How long its window is, in minutes, if that is said.
    pub long: Option<u32>,
    /// What it is called, where its window isn't its name.
    pub name: Option<Name>,
    /// Of that model alone.
    pub model: Option<String>,
    /// Of 100; or as much as this of its unit.
    pub used: f64,
    pub unit: Option<Unit>,
    /// When it starts anew, in seconds since 1970.
    pub resets: Option<i64>,
}

const HOUR: i64 = 3600;
const DAY: i64 = 24 * HOUR;
/// The windows plans have, in minutes. (A month is a twelfth of a year.)
pub const SESSION: u32 = 5 * 60;
pub const WEEK: u32 = 7 * 24 * 60;
pub const MONTH: u32 = 730 * 60;

impl Limit {
    pub fn new(long: u32, used: f64, resets: Option<i64>) -> Limit {
        Limit { long: Some(long), name: None, model: None, used: used.clamp(0.0, 100.0), unit: None, resets }
    }

    /// As it is `now`: once its window has ended there is another, with nothing used and no word of its end yet.
    pub fn at(&self, now: i64) -> Limit {
        if self.unit.is_none() && self.resets.is_some_and(|at| at <= now) { Limit { used: 0.0, resets: None, ..self.clone() } } else { self.clone() }
    }

    /// The figure told of it, if it is of 100.
    pub fn told(&self, shows: AiShows) -> Option<u32> {
        let used = self.used.round() as u32;
        self.unit.is_none().then_some(if shows == AiShows::Left { 100 - used.min(100) } else { used })
    }

    /// How much of its window has gone, of 100, or is left, as the figure is told: at an even pace the figure would be this
    /// one. Nothing for one whose window isn't said, or hasn't begun.
    pub fn pace(&self, shows: AiShows, now: i64) -> Option<u32> {
        let long = i64::from(self.long.filter(|long| *long > 0 && self.unit.is_none())?) * 60;
        // (Rounded as the figure is, so that the two are the same at the same time.)
        let gone = 100.0 - (self.resets? - now).clamp(0, long) as f64 * 100.0 / long as f64;
        Limit { used: gone, ..self.clone() }.told(shows)
    }

    /// In how many seconds there will be none left, at the pace of this window so far, if that is before it starts anew.
    ///
    /// v1's rule. Nothing is said when it would only just run out (in the last tenth of what is left), nor from the first
    /// moments of a window: a pace of a few minutes is noise.
    pub fn runs_out(&self, now: i64) -> Option<i64> {
        let long = i64::from(self.long.filter(|_| self.unit.is_none())?) * 60;
        let left = (self.resets? - now).clamp(0, long);
        let gone = long - left;
        let noise = self.used <= 0.0 || gone * 100 < long * 3 && self.used < 10.0;
        let ends = gone as f64 * (100.0 - self.used) / self.used;
        (!noise && self.used < 99.5 && ends < left as f64 * 0.9).then_some(ends as i64)
    }
}

/// The one that matters most: the most used of those with a limit, and of those equal the first; with none, the first.
pub fn tightest(limits: &[Limit]) -> Option<&Limit> {
    let most = limits.iter().filter(|l| l.unit.is_none()).reduce(|most, limit| if limit.used > most.used { limit } else { most });
    most.or(limits.first())
}

/// An amount as it is written: "$1,234.56", "1234,56 US$". In `brief`, as the pill has room for: "$1.2K".
pub fn amount(much: f64, unit: Unit, brief: bool, spanish: bool) -> String {
    let size = much.abs();
    let figures = match unit {
        Unit::Usd | Unit::Cny if size < 1000.0 || !brief => cents(size, brief && size >= 100.0, spanish),
        _ => compact(size, spanish),
    };
    let (before, after) = match unit {
        Unit::Usd if !spanish => ("$", ""),
        Unit::Usd => ("", if brief { " $" } else { " US$" }),
        Unit::Cny => ("¥", ""),
        Unit::Tokens if !brief => ("", " tokens"),
        _ => ("", ""),
    };
    // (Less than a cent owed is nothing owed.)
    let minus = if much < 0.0 && figures.bytes().any(|b| (b'1'..=b'9').contains(&b)) { "-" } else { "" };
    format!("{minus}{before}{figures}{after}")
}

/// Money, by thousands. (Spanish has them apart from five figures on.)
fn cents(much: f64, round: bool, spanish: bool) -> String {
    let text = if round { format!("{much:.0}") } else { format!("{much:.2}") };
    let (whole, parts) = text.split_once('.').unwrap_or((&text, ""));
    let (between, point) = if spanish { ('.', ',') } else { (',', '.') };
    let mut out = String::new();
    for (i, figure) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 && !(spanish && whole.len() < 5) {
            out.push(between);
        }
        out.push(figure);
    }
    if !parts.is_empty() {
        out.push(point);
        out += parts;
    }
    out
}

/// "1.2K", "1,2 mil".
fn compact(much: f64, spanish: bool) -> String {
    let (of, english, own) = match much {
        999_950_000.0.. => (1e9, "B", " mil M"),
        999_950.0.. => (1e6, "M", " M"),
        999.95.. => (1e3, "K", " mil"),
        _ => (1.0, "", ""),
    };
    let text = format!("{:.1}", much / of);
    let text = text.strip_suffix(".0").unwrap_or(&text);
    if spanish { text.replace('.', ",") + own } else { text.to_string() + english }
}

/// Which of what is told goes on each page, when it doesn't all have room at once: `tall` is how high each is, and what is
/// told of one is never cut. One that is higher than the room has a page of its own.
pub fn pages(tall: &[f32], room: f32) -> Vec<std::ops::Range<usize>> {
    let (mut pages, mut from, mut high) = (Vec::new(), 0, 0.0);
    for (n, tall) in tall.iter().enumerate() {
        if n > from && high + tall > room {
            pages.push(from..n);
            (from, high) = (n, 0.0);
        }
        high += tall;
    }
    pages.push(from..tall.len());
    pages
}

/// When something is, as it is said.
#[derive(Debug, PartialEq, Eq)]
pub enum When {
    /// In so many hours and minutes.
    In(i64, i64),
    /// Within the week: its day and time say it.
    Day,
    /// Later: its date.
    Date,
}

/// How to say that something is in so many seconds.
pub fn when(left: i64) -> When {
    match left {
        ..DAY => {
            // (Up: with half a minute left it isn't in 0.)
            let minutes = (left.max(0) + 59) / 60;
            When::In(minutes / 60, minutes % 60)
        }
        _ if left < 7 * DAY => When::Day,
        _ => When::Date,
    }
}

/// Whose the sign-in is, as its provider gives it, and its plan: either may not be said. Of one that goes by a key, how the
/// key ends.
#[derive(Clone, Default, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct Account {
    pub name: String,
    pub plan: String,
}

/// What is known of a provider.
#[derive(Clone, PartialEq)]
#[cfg_attr(test, derive(Debug))]
pub struct Usage {
    pub account: Account,
    pub limits: Vec<Limit>,
    /// Why the limits are not of now, or there are none.
    pub fail: Option<Fail>,
}

impl Usage {
    pub fn failed(account: Account, fail: Fail) -> Usage {
        Usage { account, limits: Vec::new(), fail: Some(fail) }
    }

    /// The provider said this after `before`: one that failed keeps the numbers there were, if they are of the same
    /// account. Nothing, once nobody is signed in.
    pub fn after(self, before: Option<Usage>) -> Option<Usage> {
        match self.fail {
            Some(Fail::SignedOut) => None,
            // (An account that has no limits has none: those of before are not its own any more.)
            None | Some(Fail::Empty) => Some(self),
            Some(_) => {
                // (Its file may not have been read whole: then nothing says that it is another's.)
                let unknown = self.account == Account::default();
                match before.filter(|b| unknown || b.account == self.account) {
                    Some(before) => Some(Usage { fail: self.fail, ..before }),
                    None => Some(self),
                }
            }
        }
    }
}

/// What the provider is asked with. (It has no `Debug`, in the tests either.)
pub struct Key {
    pub token: String,
    /// Which of the user's accounts, where the provider wants it said.
    pub of: Option<String>,
}

/// The end of a key, which tells it from another: as the pages where they are made show it. Of a short one it would be a
/// good part, and it is nothing.
pub fn tail(key: &str) -> String {
    let long = key.chars().count();
    if long < 16 { String::new() } else { format!("…{}", key.chars().skip(long - 4).collect::<String>()) }
}

/// As long as the name the user gives an account may be.
pub const CALLED: usize = 24;

/// The name the user gives an account, as it is kept: a line, and a short one. None: there is nothing in it.
pub fn called(text: &str) -> Option<String> {
    let name: String = text.trim().chars().filter(|c| !c.is_control()).take(CALLED).collect();
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_string())
}

/// What was pasted, as a key: with nothing around it. None: it can't be one, and isn't sent to anybody.
pub fn pasted(text: &str) -> Option<&str> {
    let key = text.trim();
    (!key.is_empty() && key.len() <= KEY && key.bytes().all(|b| b.is_ascii_graphic())).then_some(key)
}

/// As long as a key may be. (Windows' vault takes some more.)
pub const KEY: usize = 2000;

/// How a provider is asked: by whoever has the network. What is asked for is decided here, and can be tried without it.
pub struct Net<'a> {
    pub now: i64,
    pub ask: &'a dyn Fn(Call) -> Result<String, Fail>,
}

/// One question, at a provider's own address. With a body it is a POST.
pub struct Call<'a> {
    pub url: &'a str,
    pub headers: &'a [(&'a str, &'a str)],
    pub body: Option<&'a str>,
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

impl Net<'_> {
    fn call(&self, url: &str, headers: &[(&str, &str)], body: Option<&str>) -> Result<String, Fail> {
        let has = |name: &str| headers.iter().any(|h| h.0 == name);
        let mut all = vec![("Accept", "application/json")];
        if body.is_some() && !has("Content-Type") {
            all.push(("Content-Type", "application/json"));
        }
        all.extend(headers);
        (self.ask)(Call { url, headers: &all, body })
    }

    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<String, Fail> {
        self.call(url, headers, None)
    }

    fn post(&self, url: &str, headers: &[(&str, &str)], body: &str) -> Result<String, Fail> {
        self.call(url, headers, Some(body))
    }

    fn bearer(&self, url: &str, token: &str) -> Result<String, Fail> {
        self.get(url, &[("Authorization", &bearer(token))])
    }

    fn read(&self, answer: &str, read: readers::Reader) -> Got {
        read(readers::At::of(answer)?, self.now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-11-27, half past two in the world's time.
    const NOW: i64 = 1_795_789_800;

    fn limit(long: u32, used: f64, left: i64) -> Limit {
        Limit::new(long, used, Some(NOW + left))
    }

    #[test]
    fn the_pill_has_the_most_used_and_of_two_the_first() {
        let all = [limit(SESSION, 20.0, 60), limit(WEEK, 70.0, 60), limit(WEEK + 1, 70.0, 60)];
        assert_eq!((tightest(&all).unwrap().long, tightest(&[])), (Some(WEEK), None));
    }

    fn money(much: f64) -> Limit {
        Limit { long: None, unit: Some(Unit::Usd), used: much, ..limit(WEEK, 0.0, 60) }
    }

    #[test]
    fn a_page_has_as_many_as_fit_whole() {
        assert_eq!(pages(&[3.0, 3.0, 4.0, 1.0, 20.0, 2.0], 10.0), [0..3, 3..4, 4..5, 5..6]);
        assert_eq!([pages(&[], 10.0), pages(&[12.0], 10.0)].map(|all| (all.len(), all[0].clone())), [(1, 0..0), (1, 0..1)]);
    }

    #[test]
    fn an_amount_goes_on_the_pill_only_with_no_limit_to_tell() {
        assert_eq!(tightest(&[money(500.0), limit(WEEK, 3.0, 60)]).unwrap().used, 3.0);
        assert_eq!(tightest(&[money(5.0), money(9.0)]).unwrap().used, 5.0);
    }

    #[test]
    fn used_and_left_add_up() {
        let told = |used| [AiShows::Used, AiShows::Left].map(|shows| limit(WEEK, used, 60).told(shows).unwrap());
        assert_eq!([told(0.0), told(37.5), told(99.6), told(100.0)], [[0, 100], [38, 62], [100, 0], [100, 0]]);
        // An amount is of nothing, never starts anew and never runs out.
        assert!(money(5.0).told(AiShows::Used).is_none() && money(5.0).at(NOW + 90) == money(5.0) && money(5.0).runs_out(NOW).is_none());
    }

    #[test]
    fn money_is_written_as_each_language_does() {
        let usd = |much, brief| [false, true].map(|spanish| amount(much, Unit::Usd, brief, spanish));
        assert_eq!([usd(7.35, false), usd(1234.56, false), usd(-12345.6, false)], [["$7.35", "7,35 US$"], ["$1,234.56", "1234,56 US$"], ["-$12,345.60", "-12.345,60 US$"]]);
        assert_eq!([usd(7.35, true), usd(432.5, true), usd(1234.56, true), usd(-0.001, true)], [["$7.35", "7,35 $"], ["$432", "432 $"], ["$1.2K", "1,2 mil $"], ["$0.00", "0,00 $"]]);
        assert_eq!([amount(12.5, Unit::Cny, false, true), amount(80_000.0, Unit::Cny, true, false)], ["¥12,50", "¥80K"]);
    }

    #[test]
    fn what_is_counted_is_told_in_short() {
        let of = |much, unit| [false, true].map(|spanish| amount(much, unit, false, spanish));
        assert_eq!([of(17.35, Unit::Credits), of(999.96, Unit::Credits), of(1_270_000.0, Unit::Tokens), of(3e9, Unit::Credits)], [["17.4", "17,4"], ["1K", "1 mil"], ["1.3M tokens", "1,3 M tokens"], ["3B", "3 mil M"]]);
    }

    #[test]
    fn a_key_is_known_by_its_end_unless_that_is_most_of_it() {
        assert_eq!([tail("sk-0123456789abcdef"), tail("short")], ["…cdef".to_string(), String::new()]);
    }

    #[test]
    fn what_is_pasted_is_a_key_or_nothing() {
        assert_eq!([pasted("  sk-made-up\r\n"), pasted("sk-1\nX: y"), pasted("two words"), pasted("ñ"), pasted(" ")], [Some("sk-made-up"), None, None, None, None]);
        assert!(pasted(&"a".repeat(KEY)).is_some() && pasted(&"a".repeat(KEY + 1)).is_none());
    }

    #[test]
    fn a_window_that_ended_is_another_with_nothing_used() {
        let l = limit(SESSION, 80.0, 60);
        assert!(l.at(NOW + 59) == l && (l.at(NOW + 60).used, l.at(NOW + 60).resets) == (0.0, None));
    }

    #[test]
    fn it_runs_out_when_the_pace_ends_it_before_its_window() {
        // Two of the five hours gone.
        let after = |used| limit(SESSION, used, 3 * HOUR).runs_out(NOW);
        assert_eq!(after(80.0), Some(HOUR / 2));
        // On its way, only just (2 h 51 min of the 3 h), and already out.
        assert_eq!([after(30.0), after(41.2), after(100.0), after(0.0)], [None; 4]);
    }

    #[test]
    fn an_even_pace_is_the_part_of_the_window_that_has_gone() {
        let at = |left| [AiShows::Used, AiShows::Left].map(|shows| limit(SESSION, 80.0, left).pace(shows, NOW));
        assert_eq!([at(3 * HOUR), at(0), at(9 * HOUR)], [[Some(40), Some(60)], [Some(100), Some(0)], [Some(0), Some(100)]]);
        // With no window, no end of it, or no limit, there is none.
        let none = [Limit { long: None, ..limit(WEEK, 5.0, 60) }, Limit { long: Some(0), ..limit(WEEK, 5.0, 60) }, limit(WEEK, 5.0, 0).at(NOW), money(5.0)];
        assert!(none.iter().all(|l| l.pace(AiShows::Used, NOW).is_none()));
    }

    #[test]
    fn a_window_that_has_just_begun_has_no_pace() {
        let after = |used, gone| limit(WEEK, used, 7 * DAY - gone).runs_out(NOW);
        assert_eq!(after(4.0, HOUR), None);
        assert!(after(12.0, HOUR).is_some() && after(8.0, 6 * HOUR).is_some());
        assert_eq!(Limit { resets: None, ..limit(WEEK, 90.0, 0) }.runs_out(NOW), None);
    }

    #[test]
    fn a_reset_is_said_by_how_far_it_is() {
        assert_eq!([0, 30, 60, 2 * HOUR + 14 * 60, DAY - 1].map(when), [When::In(0, 0), When::In(0, 1), When::In(0, 1), When::In(2, 14), When::In(24, 0)]);
        assert_eq!([DAY, 7 * DAY - 1, 7 * DAY].map(when), [When::Day, When::Day, When::Date]);
    }

    fn said(name: &str, used: f64, fail: Option<Fail>) -> Usage {
        let limits = if fail.is_none() { vec![limit(WEEK, used, 60)] } else { Vec::new() };
        Usage { account: Account { name: name.into(), plan: String::new() }, limits, fail }
    }

    #[test]
    fn one_that_fails_keeps_its_own_last_numbers() {
        let before = said("a", 7.0, None);
        let after = said("a", 0.0, Some(Fail::Offline)).after(Some(before.clone())).unwrap();
        assert_eq!((after.limits, after.fail), (before.limits.clone(), Some(Fail::Offline)));
        // Its file was being written: whose it is isn't known, and it stays as it was.
        assert_eq!(said("", 0.0, Some(Fail::Unexpected)).after(Some(before.clone())).unwrap().account.name, "a");
        // Not another account's; and none once it says that it has none.
        assert!(said("b", 0.0, Some(Fail::Offline)).after(Some(before.clone())).unwrap().limits.is_empty());
        assert!(said("a", 0.0, Some(Fail::Empty)).after(Some(before)).unwrap().limits.is_empty());
    }

    #[test]
    fn with_nobody_signed_in_there_is_nothing() {
        assert_eq!(said("", 0.0, Some(Fail::SignedOut)).after(Some(said("a", 7.0, None))), None);
    }
}
