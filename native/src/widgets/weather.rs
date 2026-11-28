//! P5 weather (src/lib/widgets/weather/): current temperature with an icon (and high / low) in the
//! bar; the popover shows the details and the next 6 hours. Open-Meteo through
//! `lumbak_core::weather::weather` on a worker thread (result back through an `Inbox`). Refresh:
//! every 10 min via `next_wake`; a failure retries after 1 min (that also covers coming back
//! online: there is no network-change event to hook); a resume from sleep (`on_wake` out of hour)
//! refreshes if the data is over a minute old. No timers, no polling.
use super::{Inbox, PopView, Widget, data, text_w};
use crate::ui::WData;
use lumbak_core::settings::{Settings, WidgetInstance};
use lumbak_core::weather::Weather;
use serde_json::Value;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Globalization::*;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::core::PCWSTR;

const REFRESH: Duration = Duration::from_secs(600);
const RETRY: Duration = Duration::from_secs(60);
/// ureq has no overall timeout: a request that hangs is abandoned after this (its late result is dropped).
const TIMEOUT: Duration = Duration::from_secs(45);

pub fn new(_inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    Some(Box::new(WeatherW {
        opts: Opts::default(),
        es: false,
        h12: false,
        icon: 24.0,
        wx: None,
        failed: None,
        due: None,
        fetching: false,
        last: Instant::now(),
        seq: 0,
        inbox: Inbox::new(),
        view: None,
        pop: None,
    }))
}

#[derive(Clone, PartialEq, Debug)]
struct Place {
    name: String,
    admin: String,
    lat: f64,
    lon: f64,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Format {
    #[default]
    Icon,
    Hl,
    Temp,
}

#[derive(Default, PartialEq, Debug)]
struct Opts {
    place: Option<Place>,
    fahrenheit: bool,
    format: Format,
}

/// `migrate`: the saved options over the defaults (`place: null, units: "c", format: "icon"`).
fn parse(o: &Value) -> Opts {
    let place = o.get("place").and_then(|p| {
        Some(Place {
            name: p.get("name").and_then(Value::as_str).unwrap_or("").to_owned(),
            admin: p.get("admin").and_then(Value::as_str).unwrap_or("").to_owned(),
            lat: p.get("lat")?.as_f64()?,
            lon: p.get("lon")?.as_f64()?,
        })
    });
    Opts {
        place,
        fahrenheit: o.get("units").and_then(Value::as_str) == Some("f"),
        format: match o.get("format").and_then(Value::as_str) {
            Some("hl") => Format::Hl,
            Some("temp") => Format::Temp,
            _ => Format::Icon,
        },
    }
}

struct WeatherW {
    opts: Opts,
    es: bool,
    h12: bool,
    icon: f32,
    wx: Option<Weather>,
    failed: Option<String>,
    /// The next refresh (idle), or the deadline of the request in flight.
    due: Option<Instant>,
    fetching: bool,
    /// When the last result (or failure) came in.
    last: Instant,
    /// Bumped when the place changes or a request times out: older results are ignored.
    seq: u64,
    inbox: Inbox<(u64, Result<Weather, String>)>,
    view: Option<WData>,
    pop: Option<(WData, f32, f32)>,
}

impl Widget for WeatherW {
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        let o = parse(&inst.opts);
        let moved = o.place.as_ref().map(|p| (p.lat, p.lon)) != self.opts.place.as_ref().map(|p| (p.lat, p.lon));
        self.opts = o;
        (self.es, self.h12) = locale(&s.lang);
        self.icon = s.icon_size;
        if moved {
            self.seq += 1;
            self.wx = None;
            self.failed = None;
            self.fetching = false;
            self.due = None;
            if self.opts.place.is_some() {
                self.start();
            }
        }
        self.build();
    }

    fn view(&self) -> WData {
        self.view.clone().unwrap_or_else(|| data(0.0, &[], &[]))
    }

    fn next_wake(&self) -> Option<Instant> {
        [self.inbox.due(), self.due].into_iter().flatten().min()
    }

    fn on_wake(&mut self) -> bool {
        let now = Instant::now();
        if let Some((g, r)) = self.inbox.take() {
            if g != self.seq {
                return false; // for a place we left, or a request we gave up on
            }
            self.fetching = false;
            self.last = now;
            match r {
                Ok(w) => {
                    (self.wx, self.failed) = (Some(w), None);
                    self.due = Some(now + REFRESH);
                }
                Err(e) => {
                    // The old reading stays on the bar (like the Svelte view); the popover says why.
                    self.failed = Some(e);
                    self.due = Some(now + RETRY);
                }
            }
            self.build();
            return true;
        }
        let Some(due) = self.due else { return false };
        if self.fetching {
            if now < due {
                return false;
            }
            self.seq += 1; // give up on the hung request
            self.fetching = false;
            self.last = now;
            self.failed = Some("request timed out".into());
            self.due = Some(now + RETRY);
            self.build();
            return true;
        }
        // Due, or woken out of hour (resume from sleep): refresh unless the data is fresh.
        if now >= due || self.last.elapsed() >= RETRY {
            self.start();
        }
        false
    }

    fn pop(&self) -> Option<PopView> {
        self.pop.as_ref().map(|(d, w, h)| PopView { d: d.clone(), w: *w, h: *h })
    }
}

impl WeatherW {
    fn start(&mut self) {
        let Some(p) = &self.opts.place else { return };
        let (lat, lon, g, ib) = (p.lat, p.lon, self.seq, self.inbox.clone());
        self.fetching = true;
        self.due = Some(Instant::now() + TIMEOUT);
        std::thread::spawn(move || ib.put((g, lumbak_core::weather::weather(lat, lon))));
    }

    fn build(&mut self) {
        let f = self.opts.fahrenheit;
        let i = self.icon;
        let (tf, hf, sz) = ((i * 0.45).clamp(12.0, 18.0), (i * 0.3).clamp(9.0, 12.0), (i * 0.72).round());
        let wx = self.wx.as_ref();
        let (kind, day) = wx.map_or((2, true), |w| (kind(w.code), w.is_day)); // code 3 while idle
        let temp = wx.map_or("—".to_owned(), |w| deg(w.temp, f));
        let (high, low) = wx.map_or_else(Default::default, |w| (deg(w.high, f), deg(w.low, f)));
        // Padding 6 + [icon + gap 6] + temperature + [gap 6 + high / low] + padding 6.
        let tw = text_w(&temp, tf, 500);
        let hlw = if self.opts.format == Format::Hl && wx.is_some() { text_w(&high, hf, 400).max(text_w(&low, hf, 400)) } else { 0.0 };
        let fmt = self.opts.format;
        let w = 12.0 + if fmt != Format::Temp { sz + 6.0 } else { 0.0 } + tw + if hlw > 0.0 { 6.0 + hlw } else { 0.0 };
        let fmt_n = match fmt {
            Format::Icon => 0.0,
            Format::Hl => 1.0,
            Format::Temp => 2.0,
        };
        let n = [fmt_n, sz, kind as f32, day as u8 as f32, tf, hf, tw, hlw, wx.is_none() as u8 as f32];
        self.view = Some(data(w, &[&temp, &high, &low], &n));
        self.pop = Some(self.build_pop());
    }

    fn build_pop(&self) -> (WData, f32, f32) {
        let (es, f) = (self.es, self.opts.fahrenheit);
        // 280 px of box minus border and padding.
        let width = 254.0;
        let Some(p) = &self.opts.place else {
            let msg = if es { "Elige una ciudad en los ajustes del widget" } else { "Choose a city in the widget's settings" };
            return (data(0.0, &["", msg], &[0.0]), width, 16.0);
        };
        let place = if p.admin.is_empty() { p.name.clone() } else { format!("{}, {}", p.name, p.admin) };
        let Some(w) = &self.wx else {
            return match &self.failed {
                Some(e) => {
                    // ~47 chars of 11 px text per line, 14.85 px a line.
                    let lines = e.chars().count().div_ceil(47).max(1) as f32;
                    (data(0.0, &[&place, e], &[2.0]), width, 22.0 + lines * 14.85)
                }
                None => (data(0.0, &[&place, if es { "Cargando…" } else { "Loading…" }], &[1.0]), width, 38.0),
            };
        };
        let feels = tr(es, "feels").replace("{t}", &deg(w.feels, f));
        let hilo = tr(es, "hiLo").replace("{h}", &deg(w.high, f)).replace("{l}", &deg(w.low, f));
        let big = deg(w.temp, f);
        let k = kind(w.code);
        let off = utc_offset();
        let hours: Vec<(String, String, f32, f32)> = w
            .hourly
            .iter()
            .take(6)
            .map(|&(ms, c, code)| (hour_label(ms, off, self.h12), deg(c, f), kind(code) as f32, is_day_at(ms, off) as u8 as f32))
            .collect();
        let mut s: Vec<&str> = vec![&place, "", kind_name(es, k), &big, &feels, &hilo];
        let mut n = vec![3.0, k as f32, w.is_day as u8 as f32, hours.len() as f32];
        for (label, t, hk, hd) in &hours {
            s.extend([label.as_str(), t.as_str()]);
            n.extend([*hk, *hd]);
        }
        (data(0.0, &s, &n), width, 142.0)
    }
}

/// `Math.round(v)°`, with °C → °F when asked.
fn deg(c: f64, fahrenheit: bool) -> String {
    let v = if fahrenheit { c * 9.0 / 5.0 + 32.0 } else { c };
    format!("{}°", (v + 0.5).floor() as i64) // as i64: no "-0"
}

/// icons.ts `kind`: WMO code → 0 clear, 1 partly, 2 cloudy, 3 fog, 4 drizzle, 5 rain, 6 snow, 7 storm.
fn kind(code: i32) -> u8 {
    match code {
        0 => 0,
        1 | 2 => 1,
        3 => 2,
        45 | 48 => 3,
        51..=57 => 4,
        71..=77 | 85 | 86 => 6,
        95.. => 7,
        _ => 5,
    }
}

fn kind_name(es: bool, k: u8) -> &'static str {
    const EN: [&str; 8] = ["Clear", "Partly cloudy", "Cloudy", "Fog", "Drizzle", "Rain", "Snow", "Thunderstorm"];
    const ES: [&str; 8] = ["Despejado", "Parcialmente nublado", "Nublado", "Niebla", "Llovizna", "Lluvia", "Nieve", "Tormenta"];
    (if es { ES } else { EN })[k as usize & 7]
}

fn tr(es: bool, key: &str) -> &'static str {
    match (key, es) {
        ("feels", false) => "Feels like {t}",
        ("feels", true) => "Sensación de {t}",
        (_, false) => "H {h} · L {l}",
        (_, true) => "Máx {h} · Mín {l}",
    }
}

/// Seconds east of UTC right now (the hourly slots use today's offset: ponytail, a DST change
/// inside the next 6 hours would shift the labels by an hour).
fn utc_offset() -> i64 {
    let t = unsafe { GetLocalTime() };
    let local = t.wHour as i64 * 3600 + t.wMinute as i64 * 60 + t.wSecond as i64;
    let utc = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() % 86400) as i64;
    let mut d = local - utc;
    if d > 14 * 3600 {
        d -= 86400;
    } else if d < -12 * 3600 {
        d += 86400;
    }
    d
}

fn local_hour(ms: f64, off: i64) -> i64 {
    ((ms / 1000.0) as i64 + off).div_euclid(3600).rem_euclid(24)
}

/// `Intl {hour: "numeric"}`: "15" or "3 PM".
fn hour_label(ms: f64, off: i64, h12: bool) -> String {
    let h = local_hour(ms, off);
    if !h12 {
        return h.to_string();
    }
    format!("{} {}", if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "AM" } else { "PM" })
}

/// ponytail: the Svelte view guesses day / night from the hour too (7:00–19:59).
fn is_day_at(ms: f64, off: i64) -> bool {
    (7..20).contains(&local_hour(ms, off))
}

/// `util.ts locale()`: (UI language is Spanish, that locale uses a 12 h clock).
fn locale(lang: &str) -> (bool, bool) {
    let mut buf = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(&mut buf) }.max(1) as usize - 1;
    let sys = String::from_utf16_lossy(&buf[..n]);
    let es = match lang {
        "es" => true,
        "en" => false,
        _ => sys.to_lowercase().starts_with("es"),
    };
    let ui = if es { "es" } else { "en" };
    let name = if sys.to_lowercase().starts_with(ui) { sys } else if es { "es-ES".into() } else { "en-US".into() };
    let w: Vec<u16> = name.encode_utf16().chain([0]).collect();
    let mut fmt = [0u16; 80];
    let n = unsafe { GetLocaleInfoEx(PCWSTR(w.as_ptr()), LOCALE_STIMEFORMAT | LOCALE_NOUSEROVERRIDE, Some(&mut fmt)) }.max(1) as usize - 1;
    (es, String::from_utf16_lossy(&fmt[..n]).contains('h'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn logic() {
        // Opts over the defaults; a bad type keeps the default.
        assert_eq!(parse(&json!({})), Opts::default());
        let o = parse(&json!({"place": {"name": "Madrid", "admin": null, "country": "ES", "lat": 40.4, "lon": -3.7}, "units": "f", "format": "hl"}));
        assert_eq!(o.place, Some(Place { name: "Madrid".into(), admin: "".into(), lat: 40.4, lon: -3.7 }));
        assert!(o.fahrenheit && o.format == Format::Hl);
        assert_eq!(parse(&json!({"place": {"name": "x"}, "units": 3, "format": "nope"})), Opts::default());
        // Icons.ts kinds.
        let k: Vec<u8> = [0, 1, 2, 3, 45, 53, 61, 66, 73, 80, 85, 95, 99].map(kind).into();
        assert_eq!(k, [0, 1, 1, 2, 3, 4, 5, 5, 6, 5, 6, 7, 7]);
        // Math.round, no "-0".
        assert_eq!((deg(-0.4, false), deg(-0.5, false), deg(-0.6, false), deg(20.5, false), deg(0.0, true)), ("0°".into(), "0°".into(), "-1°".into(), "21°".into(), "32°".into()));
        // 2026-11-28 14:00 UTC, UTC+1 and UTC-5.
        let ms = 1_795_874_400_000.0;
        assert_eq!((hour_label(ms, 3600, false), hour_label(ms, 3600, true), hour_label(ms, -5 * 3600, true)), ("15".into(), "3 PM".into(), "9 AM".into()));
        assert!(is_day_at(ms, 0) && !is_day_at(ms, 8 * 3600));
    }
}
