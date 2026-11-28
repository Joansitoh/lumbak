//! P5 weather (src/lib/widgets/weather/): the card (icon, temperature, feels like, condition, high /
//! low, city: each optional) and the popover (`opts.hover`: current block, hourly forecast, city,
//! last update; its own units) are configured separately. Open-Meteo through
//! `lumbak_core::sources::weather::weather` on a worker thread (result back through an `Inbox`). Refresh:
//! every 10 min via `next_wake`; a failure retries after 1 min (that also covers coming back
//! online: there is no network-change event to hook); a resume from sleep (`on_wake` out of hour)
//! refreshes if the data is over a minute old. No timers, no polling.
use super::{Inbox, PopView, Widget, data, text_w};
use crate::ui::WData;
use lumbak_core::settings::{Settings, WidgetInstance};
use lumbak_core::sources::weather::Weather;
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
        upd: None,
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

/// Card options (top level of `opts`).
#[derive(PartialEq, Debug)]
struct Opts {
    place: Option<Place>,
    fahrenheit: bool,
    decimals: u8,
    icon: bool,
    mono: bool,
    temp: bool,
    feels: bool,
    text: bool,
    hilo: bool,
    city: bool,
    hover: Hover,
}

/// Popover options (`opts.hover`).
#[derive(PartialEq, Debug)]
struct Hover {
    fahrenheit: bool,
    decimals: u8,
    city: bool,
    updated: bool,
    current: bool,
    icon: bool,
    mono: bool,
    cond: bool,
    feels: bool,
    hilo: bool,
    hourly: bool,
    hours: usize,
    hour_icons: bool,
}

impl Default for Hover {
    fn default() -> Self {
        Hover { fahrenheit: false, decimals: 0, city: true, updated: false, current: true, icon: true, mono: false, cond: true, feels: true, hilo: true, hourly: true, hours: 6, hour_icons: true }
    }
}

impl Default for Opts {
    fn default() -> Self {
        Opts { place: None, fahrenheit: false, decimals: 0, icon: true, mono: false, temp: true, feels: false, text: false, hilo: false, city: false, hover: Hover::default() }
    }
}

fn flag(o: &Value, k: &str, d: bool) -> bool {
    o.get(k).and_then(Value::as_bool).unwrap_or(d)
}

fn decimals(o: &Value) -> u8 {
    (o.get("decimals").and_then(Value::as_f64) == Some(1.0)) as u8
}

fn mono(o: &Value) -> bool {
    o.get("iconStyle").and_then(Value::as_str) == Some("mono")
}

/// `migrate`: the saved options over the defaults; the old `format` ("icon" | "hl" | "temp") sets
/// `icon` / `hiLo`, and the old shared `units` seeds `hover.units`.
fn parse(o: &Value) -> Opts {
    let place = o.get("place").and_then(|p| {
        Some(Place {
            name: p.get("name").and_then(Value::as_str).unwrap_or("").to_owned(),
            admin: p.get("admin").and_then(Value::as_str).unwrap_or("").to_owned(),
            lat: p.get("lat")?.as_f64()?,
            lon: p.get("lon")?.as_f64()?,
        })
    });
    let fahrenheit = o.get("units").and_then(Value::as_str) == Some("f");
    let format = o.get("format").and_then(Value::as_str);
    let none = Value::Null;
    let h = o.get("hover").filter(|h| h.is_object()).unwrap_or(&none);
    let hd = Hover::default();
    Opts {
        place,
        fahrenheit,
        decimals: decimals(o),
        icon: flag(o, "icon", format != Some("temp")),
        mono: mono(o),
        temp: flag(o, "temp", true),
        feels: flag(o, "feels", false),
        text: flag(o, "text", false),
        hilo: flag(o, "hiLo", format == Some("hl")),
        city: flag(o, "city", false),
        hover: Hover {
            fahrenheit: match h.get("units").and_then(Value::as_str) {
                Some("f") => true,
                Some("c") => false,
                _ => fahrenheit,
            },
            decimals: decimals(h),
            city: flag(h, "city", hd.city),
            updated: flag(h, "updated", hd.updated),
            current: flag(h, "current", hd.current),
            icon: flag(h, "icon", hd.icon),
            mono: mono(h),
            cond: flag(h, "cond", hd.cond),
            feels: flag(h, "feels", hd.feels),
            hilo: flag(h, "hiLo", hd.hilo),
            hourly: flag(h, "hourly", hd.hourly),
            hours: h.get("hours").and_then(Value::as_f64).map_or(hd.hours, |v| (v.round() as usize).clamp(1, 12)),
            hour_icons: flag(h, "hourIcons", hd.hour_icons),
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
    /// Local (hour, minute) of the last good reading.
    upd: Option<(u16, u16)>,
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
        self.icon = super::scale(s);
        if moved {
            self.seq += 1;
            self.wx = None;
            self.upd = None;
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
                    let t = unsafe { GetLocalTime() };
                    self.upd = Some((t.wHour, t.wMinute));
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
        std::thread::spawn(move || ib.put((g, lumbak_core::sources::weather::weather(lat, lon))));
    }

    fn build(&mut self) {
        let o = &self.opts;
        let (f, dec, es) = (o.fahrenheit, o.decimals, self.es);
        let i = self.icon;
        let (tf, mut hf, sz) = ((i * 0.45).clamp(12.0, 18.0), (i * 0.3).clamp(9.0, 12.0), (i * 0.72).round());
        let wx = self.wx.as_ref();
        let (kind, day) = wx.map_or((2, true), |w| (kind(w.code), w.is_day)); // code 3 while idle
        let temp = wx.map_or("—".to_owned(), |w| deg(w.temp, f, dec));
        // The column of small lines next to the temperature (dim: the low of high / low).
        let mut lines: Vec<(String, bool)> = vec![];
        if let (true, Some(p)) = (o.city, &o.place) {
            lines.push((p.name.clone(), false));
        }
        if let Some(w) = wx {
            if o.text {
                lines.push((kind_name(es, kind).to_owned(), false));
            }
            if o.feels {
                lines.push((tr(es, "feels").replace("{t}", &deg(w.feels, f, dec)), false));
            }
            if o.hilo {
                lines.extend([(deg(w.high, f, dec), false), (deg(w.low, f, dec), true)]);
            }
        }
        lines.truncate(5);
        if lines.len() > 2 {
            hf = hf.min(i * 1.3 / (1.2 * lines.len() as f32)).max(7.0);
        }
        let tw = if o.temp { text_w(&temp, tf, 500) } else { 0.0 };
        let lw = lines.iter().map(|(l, _)| text_w(l, hf, 400)).fold(0.0, f32::max);
        // Padding 6 + [icon] + [temperature] + [lines], 6 px between the parts, + padding 6.
        let parts = [if o.icon { sz } else { 0.0 }, tw, lw];
        let shown = parts.iter().filter(|&&p| p > 0.0).count();
        let w = if shown == 0 { 0.0 } else { 12.0 + parts.iter().sum::<f32>() + 6.0 * (shown - 1) as f32 };
        let mut s: Vec<&str> = vec![&temp];
        s.extend(lines.iter().map(|(l, _)| l.as_str()));
        let mut n = vec![o.icon as u8 as f32, sz, kind as f32, day as u8 as f32, tf, hf, tw, lw, wx.is_none() as u8 as f32, o.mono as u8 as f32, lines.len() as f32];
        n.extend(lines.iter().map(|(_, d)| *d as u8 as f32));
        self.view = Some(data(w, &s, &n));
        self.pop = Some(self.build_pop());
    }

    fn build_pop(&self) -> (WData, f32, f32) {
        let (es, h) = (self.es, &self.opts.hover);
        let (f, dec) = (h.fahrenheit, h.decimals);
        // 280 px of box minus border and padding.
        let width = 254.0;
        let Some(p) = &self.opts.place else {
            let msg = if es { "Elige una ciudad en los ajustes del widget" } else { "Choose a city in the widget's settings" };
            return (data(0.0, &["", msg], &[0.0]), width, 16.0);
        };
        let place = if !h.city { String::new() } else if p.admin.is_empty() { p.name.clone() } else { format!("{}, {}", p.name, p.admin) };
        let y0 = if h.city { 22.0 } else { 0.0 };
        let Some(w) = &self.wx else {
            let mut n = vec![0.0; 8];
            n[7] = y0;
            return match &self.failed {
                Some(e) => {
                    // ~47 chars of 11 px text per line, 14.85 px a line.
                    let lines = e.chars().count().div_ceil(47).max(1) as f32;
                    n[0] = 2.0;
                    (data(0.0, &[&place, e], &n), width, y0 + lines * 14.85)
                }
                None => {
                    n[0] = 1.0;
                    (data(0.0, &[&place, if es { "Cargando…" } else { "Loading…" }], &n), width, y0 + 16.0)
                }
            };
        };
        let k = kind(w.code);
        // Info lines next to the big temperature, packed (the condition first when on).
        let mut info: Vec<String> = vec![];
        if h.cond {
            info.push(kind_name(es, k).to_owned());
        }
        if h.feels {
            info.push(tr(es, "feels").replace("{t}", &deg(w.feels, f, dec)));
        }
        if h.hilo {
            info.push(tr(es, "hiLo").replace("{h}", &deg(w.high, f, dec)).replace("{l}", &deg(w.low, f, dec)));
        }
        let k_info = info.len();
        info.resize(3, String::new());
        let big = deg(w.temp, f, dec);
        let off = utc_offset();
        let hours: Vec<(String, String, f32, f32)> = if h.hourly {
            w.hourly.iter().take(h.hours).map(|&(ms, c, code)| (hour_label(ms, off, self.h12), deg(c, f, 0), kind(code) as f32, is_day_at(ms, off) as u8 as f32)).collect()
        } else {
            vec![]
        };
        let hc = hours.len();
        let (cols, rh) = (hc.clamp(1, 6), if h.hour_icons { 54.0 } else { 34.0 });
        let ch = if h.current { 47.0 } else { 0.0 };
        let hair = h.current && hc > 0;
        let yh = y0 + ch + if hair { 19.0 } else { 0.0 };
        let mut bottom = if hc > 0 { yh + hc.div_ceil(6) as f32 * rh } else if h.current { y0 + ch } else if h.city { 16.0 } else { 0.0 };
        let upd = match (h.updated, self.upd) {
            (true, Some((hh, mm))) => {
                let t = if self.h12 { format!("{}:{mm:02} {}", if hh % 12 == 0 { 12 } else { hh % 12 }, if hh < 12 { "AM" } else { "PM" }) } else { format!("{hh}:{mm:02}") };
                Some(tr(es, "updated").replace("{t}", &t))
            }
            _ => None,
        };
        let yu = if upd.is_some() {
            let y = if bottom > 0.0 { bottom + 6.0 } else { 0.0 };
            bottom = y + 15.0;
            y
        } else {
            0.0
        };
        let mut s: Vec<&str> = vec![&place, "", &info[0], &big, &info[1], &info[2], upd.as_deref().unwrap_or("")];
        let mut n = vec![3.0, k as f32, w.is_day as u8 as f32, hc as f32, h.mono as u8 as f32, h.current as u8 as f32, h.icon as u8 as f32, y0, yh, cols as f32, hair as u8 as f32, h.hour_icons as u8 as f32, k_info as f32, h.cond as u8 as f32, yu];
        for (label, t, hk, hd) in &hours {
            s.extend([label.as_str(), t.as_str()]);
            n.extend([*hk, *hd]);
        }
        (data(0.0, &s, &n), width, bottom.max(16.0))
    }
}

/// `Math.round(v)°` (or one decimal), with °C → °F when asked.
fn deg(c: f64, fahrenheit: bool, decimals: u8) -> String {
    let v = if fahrenheit { c * 9.0 / 5.0 + 32.0 } else { c };
    if decimals == 0 {
        return format!("{}°", (v + 0.5).floor() as i64); // as i64: no "-0"
    }
    let r = (v * 10.0 + 0.5).floor() as i64;
    format!("{}{}.{}°", if r < 0 { "-" } else { "" }, r.abs() / 10, r.abs() % 10)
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
        ("updated", false) => "Updated {t}",
        ("updated", true) => "Actualizado {t}",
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
        // Old format "hl" -> icon + high/low; the old shared units seed the hover's.
        assert!(o.fahrenheit && o.icon && o.hilo && o.hover.fahrenheit);
        assert!(!parse(&json!({"format": "temp"})).icon);
        assert_eq!(parse(&json!({"place": {"name": "x"}, "units": 3, "format": "nope", "icon": "x", "hover": 5})), Opts::default());
        // Nested hover over its defaults, independent of the card.
        let o = parse(&json!({"units": "f", "hover": {"units": "c", "hours": 99, "hourly": false, "iconStyle": "mono", "city": 1}}));
        assert!(o.fahrenheit && !o.hover.fahrenheit && o.hover.hours == 12 && !o.hover.hourly && o.hover.mono && o.hover.city);
        assert_eq!(parse(&json!({"hover": {"hours": 0}})).hover.hours, 1);
        // Icons.ts kinds.
        let k: Vec<u8> = [0, 1, 2, 3, 45, 53, 61, 66, 73, 80, 85, 95, 99].map(kind).into();
        assert_eq!(k, [0, 1, 1, 2, 3, 4, 5, 5, 6, 5, 6, 7, 7]);
        // Math.round, no "-0".
        assert_eq!((deg(-0.4, false, 0), deg(-0.5, false, 0), deg(-0.6, false, 0), deg(20.5, false, 0), deg(0.0, true, 0)), ("0°".into(), "0°".into(), "-1°".into(), "21°".into(), "32°".into()));
        assert_eq!((deg(20.46, false, 1), deg(-0.04, false, 1), deg(-3.25, false, 1)), ("20.5°".into(), "0.0°".into(), "-3.2°".into()));
        // 2026-11-28 14:00 UTC, UTC+1 and UTC-5.
        let ms = 1_795_874_400_000.0;
        assert_eq!((hour_label(ms, 3600, false), hour_label(ms, 3600, true), hour_label(ms, -5 * 3600, true)), ("15".into(), "3 PM".into(), "9 AM".into()));
        assert!(is_day_at(ms, 0) && !is_day_at(ms, 8 * 3600));
    }
}
