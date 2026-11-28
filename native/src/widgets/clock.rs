//! P5 clock (src/lib/widgets/clock/): time and/or date, an optional second zone, click opens
//! Windows' calendar flyout (Win+N), hover shows this month. Formatting is Windows' own
//! (GetTimeFormatEx / GetDateFormatEx with the locale `util.ts locale()` would pick), the second
//! zone goes through the system ICU (icuin.dll). Wakes on the next minute (second with
//! `seconds`) via `next_wake`; a resume or a clock change wakes it at once (`on_wake`).
use super::{PopView, WIn, Widget, data, text_w};
use crate::platform::Button;
use crate::ui::WData;
use lumbak_core::settings::{Settings, WidgetInstance};
use serde_json::Value;
use std::ffi::c_void;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::Globalization::*;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::core::{PCSTR, PCWSTR};

pub fn new(_inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    Some(Box::new(Clock::default()))
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Show {
    Time,
    #[default]
    Both,
    Date,
}

#[derive(Default, Clone, Copy, PartialEq)]
enum DateStyle {
    #[default]
    Short,
    Long,
    Numeric,
}

#[derive(Default)]
pub struct Clock {
    show: Show,
    /// None: the locale's own; Some(true): 12 h.
    h12: Option<bool>,
    seconds: bool,
    style: DateStyle,
    zone: Option<(Zone, String)>,
    /// Null-terminated locale name.
    loc: Vec<u16>,
    icon: f32,
    // What is shown, and when it next changes.
    time: String,
    date: String,
    time2: String,
    due: Option<Instant>,
    view: Option<WData>,
}

impl Widget for Clock {
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        // `migrate`: the saved options over the defaults, key by key.
        let o = &inst.opts;
        let st = |k: &str| o.get(k).and_then(Value::as_str);
        self.show = match st("show") {
            Some("time") => Show::Time,
            Some("date") => Show::Date,
            _ => Show::Both,
        };
        self.h12 = match st("hours") {
            Some("12") => Some(true),
            Some("24") => Some(false),
            _ => None,
        };
        self.seconds = o.get("seconds").and_then(Value::as_bool).unwrap_or(false);
        self.style = match st("dateStyle") {
            Some("long") => DateStyle::Long,
            Some("numeric") => DateStyle::Numeric,
            _ => DateStyle::Short,
        };
        let tz2 = st("tz2").unwrap_or("");
        self.zone = Zone::open(tz2).map(|z| {
            let label = st("tz2Label").filter(|l| !l.is_empty()).map_or_else(|| tz2.rsplit('/').next().unwrap_or(tz2).replace('_', " "), str::to_owned);
            (z, label)
        });
        self.loc = locale(&s.lang);
        self.icon = s.icon_size;
        self.tick();
    }

    fn view(&self) -> WData {
        self.view.clone().unwrap_or_else(|| data(0.0, &[], &[]))
    }

    fn next_wake(&self) -> Option<Instant> {
        self.due
    }

    fn on_wake(&mut self) -> bool {
        self.tick(); // the time moved on: always a new view
        true
    }

    fn input(&mut self, ev: WIn) -> bool {
        if let WIn::Up(Button::Left, ..) = ev {
            lumbak_core::apps::calendar();
        }
        false
    }

    fn pop(&self) -> Option<PopView> {
        let t = now();
        let loc = PCWSTR(self.loc.as_ptr());
        let title = capitalize(&date_fmt(loc, &t, DATE_YEARMONTH, None));
        // LOCALE_IFIRSTDAYOFWEEK: 0 = Monday … 6 = Sunday.
        let first = locale_info(loc, LOCALE_IFIRSTDAYOFWEEK).parse::<u32>().unwrap_or(0) % 7;
        let heads: Vec<String> = (0..7)
            .map(|i| {
                let name = locale_info(loc, LOCALE_SSHORTESTDAYNAME1 + (first + i) % 7);
                name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default()
            })
            .collect();
        // Weekday of the 1st, Monday = 0 (wDayOfWeek: Sunday = 0).
        let dow1 = (t.wDayOfWeek as u32 + 6 + 35 - (t.wDay as u32 - 1)) % 7;
        let lead = (dow1 + 7 - first) % 7;
        let days = days_in(t.wYear, t.wMonth);
        let rows = (lead + days).div_ceil(7);
        let mut s: Vec<&str> = vec![&title];
        s.extend(heads.iter().map(String::as_str));
        let d = data(0.0, &s, &[lead as f32, days as f32, t.wDay as f32]);
        Some(PopView { d, w: 224.0, h: 22.0 + (rows + 1) as f32 * 21.0 - 1.0 })
    }
}

impl Clock {
    /// Read the time, format, measure; schedule the next change.
    fn tick(&mut self) {
        let t = now();
        let loc = PCWSTR(self.loc.as_ptr());
        let pic = time_picture(loc, self.h12, self.seconds);
        self.time = time_fmt(loc, &t, &pic);
        self.date = match self.style {
            DateStyle::Numeric => date_fmt(loc, &t, DATE_SHORTDATE, None),
            style => {
                let month_first = locale_info(loc, LOCALE_SSHORTDATE).trim_start_matches(|c: char| !c.is_alphabetic()).starts_with('M');
                let es = self.loc.starts_with(&[b'e' as u16, b's' as u16]);
                let pic = match (style, month_first) {
                    (DateStyle::Short, true) => "ddd, MMM d",
                    (DateStyle::Short, false) => "ddd, d MMM",
                    (_, true) => "dddd, MMMM d",
                    (_, false) if es => "dddd, d 'de' MMMM",
                    _ => "dddd, d MMMM",
                };
                // Intl's short names carry no abbreviation dot ("nov", not Windows' "nov.").
                let d = date_fmt(loc, &t, ENUM_DATE_FORMATS_FLAGS(0), Some(pic)).replace('.', "");
                // Windows abbreviates Spanish weekdays to two letters ("sá."), Intl to three ("sáb").
                if es && style == DateStyle::Short {
                    let day: String = date_fmt(loc, &t, ENUM_DATE_FORMATS_FLAGS(0), Some("dddd")).chars().take(3).collect();
                    let rest = d.split_once(',').map_or("", |r| r.1);
                    format!("{day},{rest}")
                } else {
                    d
                }
            }
        };
        self.time2 = match &self.zone {
            Some((z, _)) => z.at(&t).map(|t2| time_fmt(loc, &t2, &pic)).unwrap_or_default(),
            None => String::new(),
        };
        // Next minute (second) boundary, a hair after it.
        let into = if self.seconds { t.wMilliseconds as u64 } else { t.wSecond as u64 * 1000 + t.wMilliseconds as u64 };
        let period = if self.seconds { 1000 } else { 60_000 };
        self.due = Some(Instant::now() + Duration::from_millis(period - into.min(period - 1) + 5));
        self.build();
    }

    fn build(&mut self) {
        let i = self.icon;
        let (tf, df) = ((i * 0.4).clamp(11.0, 15.0), (i * 0.34).clamp(10.0, 13.0));
        // `.date` is capitalised (CSS); with show = date the date takes the time's style instead.
        let date = if self.show == Show::Both { capitalize(&self.date) } else { self.date.clone() };
        let main_w = match self.show {
            Show::Time => text_w(&self.time, tf, 500),
            Show::Both => text_w(&self.time, tf, 500).max(text_w(&date, df, 400)),
            Show::Date => text_w(&date, tf, 500),
        };
        let (label, sec_w) = match &self.zone {
            Some((_, label)) if !self.time2.is_empty() => {
                let label = capitalize(label);
                let w = text_w(&label, df, 400).max(text_w(&self.time2, tf, 500));
                (label, w)
            }
            _ => (String::new(), 0.0),
        };
        // Pill padding 10 + main column [+ gap 12 + divider 1 + padding 12 + second column] + 10.
        let w = 20.0 + main_w + if sec_w > 0.0 { 25.0 + sec_w } else { 0.0 };
        let show = match self.show {
            Show::Time => 0.0,
            Show::Both => 1.0,
            Show::Date => 2.0,
        };
        self.view = Some(data(w, &[&self.time, &date, &label, &self.time2], &[show, main_w, sec_w, tf, df]));
    }
}

/// `util.ts locale()`: the system's locale when it matches the UI language, else the UI language.
fn locale(lang: &str) -> Vec<u16> {
    let mut buf = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(&mut buf) }.max(1) as usize - 1;
    let sys = String::from_utf16_lossy(&buf[..n]);
    let ui = match lang {
        "en" | "es" => lang,
        _ if sys.to_lowercase().starts_with("es") => "es",
        _ => "en",
    };
    let name = if sys.to_lowercase().starts_with(ui) { sys } else if ui == "es" { "es-ES".into() } else { "en-US".into() };
    name.encode_utf16().chain([0]).collect()
}

fn now() -> SYSTEMTIME {
    unsafe { GetLocalTime() }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// The locale's own data, not the user's overrides in Control Panel: Intl (CLDR) ignores them too
/// (a 24 h user setting would otherwise blank the AM/PM of a forced 12 h clock).
fn locale_info(loc: PCWSTR, what: u32) -> String {
    let mut buf = [0u16; 80];
    let n = unsafe { GetLocaleInfoEx(loc, what | LOCALE_NOUSEROVERRIDE, Some(&mut buf)) }.max(1) as usize - 1;
    String::from_utf16_lossy(&buf[..n])
}

/// Intl `{hour: "numeric", minute: "2-digit", second?, hour12}`: the locale's hour token (H, HH,
/// h, hh) unless 12 / 24 h is forced, AM/PM with 12 h.
fn time_picture(loc: PCWSTR, h12: Option<bool>, seconds: bool) -> String {
    let own = locale_info(loc, LOCALE_STIMEFORMAT);
    let own_h = if own.contains("HH") { "HH" } else if own.contains("hh") { "hh" } else if own.contains('h') { "h" } else { "H" };
    let h = match h12 {
        None => own_h,
        Some(true) => "h",
        Some(false) if own_h == "HH" => "HH",
        Some(false) => "H",
    };
    let tt = if h.starts_with('h') { " tt" } else { "" };
    format!("{h}:mm{}{tt}", if seconds { ":ss" } else { "" })
}

/// With a picture Windows can't skip the user's overrides, so the AM/PM (`tt`) goes in as the
/// locale's own designator, quoted.
fn time_fmt(loc: PCWSTR, t: &SYSTEMTIME, pic: &str) -> String {
    let pic = match pic.contains("tt") {
        true => {
            let am = t.wHour < 12;
            let own = locale_info(loc, if am { LOCALE_S1159 } else { LOCALE_S2359 }).replace('\'', "");
            // Windows' Spanish locales have none; CLDR (Intl) says "a. m." / "p. m.".
            let es = unsafe { loc.as_wide() }.starts_with(&[b'e' as u16, b's' as u16]);
            let tt = match (own.is_empty(), es, am) {
                (false, ..) => own,
                (true, true, true) => "a. m.".into(),
                (true, true, false) => "p. m.".into(),
                (true, false, true) => "AM".into(),
                (true, false, false) => "PM".into(),
            };
            pic.replace("tt", &format!("'{tt}'"))
        }
        false => pic.to_owned(),
    };
    let pic = wide(&pic);
    let mut buf = [0u16; 64];
    let n = unsafe { GetTimeFormatEx(loc, TIME_FORMAT_FLAGS(0), Some(t), PCWSTR(pic.as_ptr()), Some(&mut buf)) }.max(1) as usize - 1;
    String::from_utf16_lossy(&buf[..n])
}

fn date_fmt(loc: PCWSTR, t: &SYSTEMTIME, flags: ENUM_DATE_FORMATS_FLAGS, pic: Option<&str>) -> String {
    let pic = pic.map(wide);
    let mut buf = [0u16; 96];
    let p = pic.as_ref().map_or(PCWSTR::null(), |p| PCWSTR(p.as_ptr()));
    // Without a picture (short date, year-month): the locale's own format, as Intl.
    let flags = if pic.is_none() { ENUM_DATE_FORMATS_FLAGS(flags.0 | LOCALE_NOUSEROVERRIDE) } else { flags };
    let n = unsafe { GetDateFormatEx(loc, flags, Some(t), p, Some(&mut buf), PCWSTR::null()) }.max(1) as usize - 1;
    String::from_utf16_lossy(&buf[..n])
}

/// CSS `text-transform: capitalize`: the first letter of every word upper case.
fn capitalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut start = true;
    for c in s.chars() {
        if start {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
        start = c.is_whitespace();
    }
    out
}

fn days_in(y: u16, m: u16) -> u32 {
    match m {
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// An IANA zone, through the system ICU (icuin.dll).
struct Zone(*mut *mut c_void);

impl Zone {
    /// None for "" or an unknown zone (the widget then shows no second clock, like Intl's throw).
    fn open(id: &str) -> Option<Zone> {
        if id.is_empty() {
            return None;
        }
        let w: Vec<u16> = id.encode_utf16().collect();
        let mut st = U_ZERO_ERROR;
        let mut out = [0u16; 64];
        let mut sys = 0i8;
        unsafe { ucal_getCanonicalTimeZoneID(w.as_ptr(), w.len() as i32, out.as_mut_ptr(), out.len() as i32, &mut sys, &mut st) };
        if st.0 > 0 || sys == 0 {
            return None;
        }
        let cal = unsafe { ucal_open(w.as_ptr(), w.len() as i32, PCSTR::null(), UCAL_GREGORIAN, &mut st) };
        (st.0 <= 0 && !cal.is_null()).then_some(Zone(cal))
    }

    /// The wall time there now (date fields from `local`; only the time is formatted).
    fn at(&self, local: &SYSTEMTIME) -> Option<SYSTEMTIME> {
        let ms = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_millis() as f64;
        let mut st = U_ZERO_ERROR;
        unsafe { ucal_setMillis(self.0, ms, &mut st) };
        let get = |f, st: &mut UErrorCode| unsafe { ucal_get(self.0 as *const *const c_void, f, st) };
        let (h, m, s) = (get(UCAL_HOUR_OF_DAY, &mut st), get(UCAL_MINUTE, &mut st), get(UCAL_SECOND, &mut st));
        (st.0 <= 0).then_some(SYSTEMTIME { wHour: h as u16, wMinute: m as u16, wSecond: s as u16, wMilliseconds: 0, ..*local })
    }
}

impl Drop for Zone {
    fn drop(&mut self) {
        unsafe { ucal_close(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers() {
        assert_eq!(capitalize("sáb, 28 nov"), "Sáb, 28 Nov");
        assert_eq!(capitalize("New york"), "New York");
        assert_eq!((days_in(2024, 2), days_in(2026, 2), days_in(2100, 2), days_in(2026, 11)), (29, 28, 28, 30));
        let en = wide("en-US");
        let es = wide("es-ES");
        let (en, es) = (PCWSTR(en.as_ptr()), PCWSTR(es.as_ptr()));
        assert_eq!(time_picture(en, None, false), "h:mm tt");
        assert_eq!(time_picture(es, None, true), "H:mm:ss");
        assert_eq!(time_picture(es, Some(true), false), "h:mm tt");
        let t = SYSTEMTIME { wYear: 2026, wMonth: 11, wDay: 28, wDayOfWeek: 6, wHour: 21, wMinute: 5, ..Default::default() };
        assert_eq!(time_fmt(es, &t, "H:mm"), "21:05");
        assert_eq!(time_fmt(es, &t, "h:mm tt"), "9:05 p. m.");
        assert_eq!(time_fmt(en, &t, "h:mm:ss tt"), "9:05:00 PM");
        assert_eq!(date_fmt(en, &t, ENUM_DATE_FORMATS_FLAGS(0), Some("ddd, MMM d")), "Sat, Nov 28");
        assert_eq!(date_fmt(es, &t, ENUM_DATE_FORMATS_FLAGS(0), Some("dddd")), "sábado");
        assert!(Zone::open("Nope/Nowhere").is_none() && Zone::open("").is_none());
        let z = Zone::open("America/New_York").expect("ICU zone");
        assert!(z.at(&t).is_some());
    }
}
