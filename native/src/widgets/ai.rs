//! P5 ai widget (src/lib/widgets/ai/): plan usage per provider as rings / bars / compact /
//! minimal, hover for every meter. Data is `lumbak_core::ai::ai_usage` (network / log reads), run
//! on a worker thread; the result comes back through an `Inbox`. Refresh: once a minute while a
//! dock is visible (`next_wake`), plus a 30 s tick for the reset countdowns when they are shown.
//! Credentials stay inside core (`secrets`): nothing here reads or prints a key.
use super::{Inbox, PopView, Widget, data, text_w};
use crate::ui::WData;
use lumbak_core::ai::{Meter, Provider, ai_usage};
use lumbak_core::settings::{Settings, WidgetInstance};
use serde_json::Value;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Globalization::GetUserDefaultLocaleName;

pub fn new(_inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    Some(Box::new(Ai::default()))
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Format {
    #[default]
    Rings,
    Bars,
    Compact,
    Minimal,
}

#[derive(Default)]
struct Ai {
    sources: Vec<String>,
    format: Format,
    remaining: bool,
    names: bool,
    reset: bool,
    /// Popover ("On hover" tab): bars, reset lines, only the first two meters per provider.
    pop_bars: bool,
    pop_reset: bool,
    pop_main: bool,
    icon: f32,
    es: bool,
    data: Option<Vec<Provider>>,
    inbox: Inbox<(u32, Vec<Provider>)>,
    /// Bumped when the sources change: older answers are dropped.
    epoch: u32,
    busy: bool,
    seen: bool,
    next_fetch: Option<Instant>,
    /// The countdowns move on every 30 s (only while some are on screen).
    tick: Option<Instant>,
    view: Option<WData>,
}

impl<T: Send + 'static> Default for Inbox<T> {
    fn default() -> Self {
        Inbox::new()
    }
}

impl Widget for Ai {
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        // `migrate`: the saved options over the defaults, key by key.
        let o = &inst.opts;
        let st = |k: &str| o.get(k).and_then(Value::as_str);
        let bl = |k: &str| o.get(k).and_then(Value::as_bool);
        let sources: Vec<String> = match o.get("sources").and_then(Value::as_array) {
            Some(a) => a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect(),
            None => vec!["claude_cli".into(), "codex_local".into()],
        };
        self.format = match st("format") {
            Some("bars") => Format::Bars,
            Some("compact") => Format::Compact,
            Some("minimal") => Format::Minimal,
            _ => Format::Rings,
        };
        self.remaining = st("emphasis") == Some("remaining");
        self.names = bl("showNames").unwrap_or(true);
        self.reset = bl("showReset").unwrap_or(true);
        self.pop_bars = bl("popBars").unwrap_or(true);
        self.pop_reset = bl("popReset").unwrap_or(true);
        self.pop_main = st("popMeters") == Some("main");
        self.icon = s.icon_size;
        self.es = is_es(&s.lang);
        if sources != self.sources {
            self.sources = sources;
            self.data = None;
            self.epoch += 1;
            self.busy = false;
            self.next_fetch = None;
            if self.seen {
                self.fetch();
            }
        }
        self.build();
    }

    fn view(&self) -> WData {
        self.view.clone().unwrap_or_else(|| data(0.0, &[], &[]))
    }

    fn seen(&mut self, on: bool) {
        self.seen = on;
        if on && !self.busy && self.next_fetch.is_none_or(|t| t <= Instant::now()) {
            self.fetch();
        }
    }

    fn next_wake(&self) -> Option<Instant> {
        // Nothing runs while every dock is hidden (the Svelte poll stops with `document.hidden`).
        let timed = if self.seen { [self.next_fetch, self.tick] } else { [None, None] };
        [self.inbox.due(), timed[0], timed[1]].into_iter().flatten().min()
    }

    fn on_wake(&mut self) -> bool {
        let now = Instant::now();
        let mut changed = false;
        if let Some((g, v)) = self.inbox.take()
            && g == self.epoch
        {
            self.data = Some(v);
            self.busy = false;
            self.next_fetch = Some(now + Duration::from_secs(60));
            changed = true;
        }
        if self.seen && !self.busy && self.next_fetch.is_some_and(|t| t <= now) {
            self.fetch();
        }
        if self.tick.is_some_and(|t| t <= now) {
            changed = true;
        }
        if changed {
            self.build();
        }
        changed
    }

    fn pop(&self) -> Option<PopView> {
        Some(self.pop_view())
    }
}

impl Ai {
    /// Ask core on a worker (it blocks on the network). The answer lands in the inbox.
    fn fetch(&mut self) {
        self.busy = true;
        self.next_fetch = None;
        let (g, src, inbox) = (self.epoch, self.sources.clone(), self.inbox.clone());
        std::thread::spawn(move || inbox.put((g, ai_usage(src))));
    }

    /// The configured providers, empty, until the first answer.
    fn list(&self) -> Vec<Provider> {
        match &self.data {
            Some(v) => v.clone(),
            None => self.sources.iter().map(|s| Provider { source: s.clone(), name: name_of(s), meters: vec![], error: None }).collect(),
        }
    }

    fn shown(&self, pct: f64) -> f64 {
        if self.remaining { 100.0 - pct } else { pct }
    }

    fn build(&mut self) {
        let list = self.list();
        let now = now_ms();
        let i = self.icon;
        let fs = (i * 0.33).clamp(10.0, 13.0);
        let gap = i * 0.35;
        let ring = (i * 0.82).round();
        let f2 = fs * 0.9;
        let mut s: Vec<String> = vec![];
        // Globals [format, count, font px, ring px], then 10 per provider:
        // [x, w, a shown, a used, b shown, b used, text w, value w, bad, logo] (-1: none).
        // The logo stands in front of the name, or for it when names are off.
        let lg = fs.round();
        let mut n = vec![self.format as u8 as f32, list.len() as f32, fs, ring];
        let mut x = 0.0f32;
        let mut any_reset = false;
        for p in &list {
            let pc: Vec<&Meter> = p.meters.iter().filter(|m| m.percent.is_some()).collect();
            let (a, b) = (pc.first().copied(), pc.get(1).copied());
            let sh = |m: Option<&Meter>| m.map_or(-1.0, |m| self.shown(m.percent.unwrap()) as f32);
            let used = |m: Option<&Meter>| m.map_or(-1.0, |m| m.percent.unwrap() as f32);
            let r = p.meters.iter().find_map(|m| m.resets);
            any_reset |= self.reset && r.is_some();
            let until = (self.reset).then(|| r.map(|r| until_text(r, now))).flatten();
            let val = match (a, p.meters.first()) {
                (Some(a), _) => pct_text(self.shown(a.percent.unwrap())),
                (None, Some(m)) => amount(m, self.es),
                _ => "—".into(),
            };
            let bad = p.error.is_some() && p.meters.is_empty();
            let (mut au, mut ash) = (used(a), sh(a));
            let (name, v1, v2, dim): (String, String, String, String);
            let (w, tw, vw);
            let logo = logo_of(&p.source);
            // Logo, then the name: the head line's width at font size `f`.
            let head = |f: f32| {
                let l = if logo > 0.0 { lg } else { 0.0 };
                if self.names { l + if l > 0.0 { 4.0 } else { 0.0 } + text_w(p.name, f, 600) } else { l }
            };
            match self.format {
                Format::Rings => {
                    if a.is_none() && p.meters.is_empty() {
                        (au, ash) = (0.0, 0.0);
                    }
                    let ring_on = au >= 0.0;
                    dim = until.as_ref().map(|u| format!("· {u}")).unwrap_or_default();
                    name = if self.names { p.name.into() } else { String::new() };
                    v1 = val.clone();
                    v2 = String::new();
                    vw = text_w(&val, fs, 400) + fs * 0.3;
                    let row = text_w(&val, fs, 400) + if dim.is_empty() { 0.0 } else { fs * 0.3 + text_w(&dim, fs, 400) };
                    tw = head(fs).max(row);
                    w = if ring_on { ring + 7.0 } else { 0.0 } + tw;
                }
                Format::Bars => {
                    name = if self.names { p.name.into() } else { String::new() };
                    dim = until.clone().unwrap_or_default();
                    v1 = val.clone();
                    v2 = b.map(|b| pct_text(self.shown(b.percent.unwrap()))).unwrap_or_default();
                    vw = 0.0;
                    let bw = i * 1.3;
                    let mut cw = head(f2).max(text_w(&dim, f2, 400));
                    if a.is_some() {
                        let pw = text_w(&val, f2, 400).max(text_w(&v2, f2, 400));
                        cw = cw.max(bw + 6.0 + pw);
                    } else {
                        cw = cw.max(text_w(&val, f2, 400));
                    }
                    tw = cw;
                    w = cw;
                }
                Format::Compact => {
                    name = String::new();
                    v1 = val.clone();
                    v2 = String::new();
                    let line = match (self.names, &until) {
                        (true, Some(u)) => format!("{} · {u}", p.name),
                        (true, None) => p.name.into(),
                        (false, Some(u)) => u.clone(),
                        _ => String::new(),
                    };
                    dim = line;
                    vw = 0.0;
                    let rs = (i * 0.5).round();
                    let l = if logo > 0.0 { lg } else { 0.0 };
                    let gap = if l > 0.0 && !dim.is_empty() { 4.0 } else { 0.0 };
                    tw = text_w(&val, fs * 1.35, 600).max(l + gap + text_w(&dim, fs, 400));
                    w = if a.is_some() { rs + 7.0 } else { 0.0 } + tw;
                }
                Format::Minimal => {
                    name = if self.names { p.name.into() } else { String::new() };
                    v1 = val.clone();
                    v2 = String::new();
                    dim = until.as_ref().map(|u| format!("· {u}")).unwrap_or_default();
                    vw = 0.0;
                    let parts = [lg, text_w(&name, fs, 600), text_w(&val, fs, 400), text_w(&dim, fs, 400)];
                    let cnt = [logo > 0.0, !name.is_empty(), true, !dim.is_empty()];
                    let (sum, k) = parts.iter().zip(cnt).filter(|(_, c)| *c).fold((0.0, 0), |(s, k), (w, _)| (s + w, k + 1));
                    tw = sum + 5.0 * (k - 1) as f32;
                    w = 8.0 + 7.0 + tw;
                }
            }
            n.extend([x, w, ash, au, sh(b), used(b), tw, vw, bad as u8 as f32, logo]);
            // Per provider: [name, value, dim, second pct].
            s.extend([name, v1, dim, v2]);
            x += w + gap;
        }
        let total = if list.is_empty() { text_w("AI", fs, 400) } else { x - gap };
        self.tick = any_reset.then(|| Instant::now() + Duration::from_secs(30));
        let refs: Vec<&str> = s.iter().map(String::as_str).collect();
        self.view = Some(data(total, &refs, &n));
    }

    fn pop_view(&self) -> PopView {
        const W: f32 = 220.0;
        let t = |en: &'static str, es: &'static str| if self.es { es } else { en };
        let list = self.list();
        let now = now_ms();
        let mut it = Items::default();
        let mut y = 0.0f32;
        // Per provider (a divider between them): logo + name, then each meter as label / % line,
        // bar and reset.
        for (k, p) in list.iter().enumerate() {
            if k > 0 {
                it.put(0, y + 12.0, 1.0, "", "", 0.0, 0.0);
                y += 25.0;
            }
            it.put(1, y, 18.0, p.name, "", logo_of(&p.source), 0.0);
            y += 26.0;
            if let Some(e) = &p.error {
                let lines = (text_w(e, 11.0, 400) / ((W - 21.0) * 0.92)).ceil().max(1.0); // ponytail: wrap estimate, one line off at worst
                it.put(2, y, lines * 14.0, e, "", 0.0, 0.0);
                y += lines * 14.0;
            } else if p.meters.is_empty() {
                it.put(3, y, 14.0, if self.data.is_some() { t("No data yet", "Aún no hay datos") } else { t("Loading…", "Cargando…") }, "", 0.0, 0.0);
                y += 14.0;
            }
            for (j, m) in p.meters.iter().take(if self.pop_main { 2 } else { usize::MAX }).enumerate() {
                if j > 0 {
                    y += 9.0;
                }
                let label = label_of(m, self.es);
                match m.percent {
                    Some(pc) => {
                        let sh = self.shown(pc);
                        it.put(4, y, 16.0, &label, &pct_text(sh), 0.0, 0.0);
                        y += 16.0;
                        if self.pop_bars {
                            it.put(5, y + 5.0, 5.0, "", "", sh as f32, pc as f32);
                            y += 10.0;
                        }
                    }
                    None => {
                        it.put(4, y, 16.0, &label, &amount(m, self.es), 0.0, 0.0);
                        y += 16.0;
                    }
                }
                if let Some(r) = m.resets.filter(|_| self.pop_reset) {
                    let u = until_text(r, now);
                    it.put(6, y + 4.0, 14.0, &if self.es { format!("Se renueva en {u}") } else { format!("Resets in {u}") }, "", 0.0, 0.0);
                    y += 18.0;
                }
            }
        }
        if list.is_empty() {
            it.put(3, 0.0, 15.0, t("No providers: add one in settings", "Sin proveedores: añade uno en ajustes"), "", 0.0, 0.0);
            y = 15.0;
        }
        let refs: Vec<&str> = it.s.iter().map(String::as_str).collect();
        let mut n = vec![(it.n.len() / 5) as f32];
        n.extend(&it.n);
        // ponytail: taller than 400 px is cut, not scrolled (Pop.svelte scrolls); needs ~10 meters.
        PopView { d: data(0.0, &refs, &n), w: W, h: y.clamp(1.0, 400.0) }
    }
}

/// Popover items, 5 numbers each: [kind, y, h, a, b], and 2 texts.
///   kinds: 0 divider, 1 logo (a) + name, 2 error, 3 muted line,
///          4 label + value line, 5 bar (a shown %, b used %), 6 reset line
#[derive(Default)]
struct Items {
    n: Vec<f32>,
    s: Vec<String>,
}

impl Items {
    fn put(&mut self, kind: u8, y: f32, h: f32, a: &str, b: &str, na: f32, nb: f32) -> usize {
        self.n.extend([kind as f32, y, h, na, nb]);
        self.s.extend([a.to_owned(), b.to_owned()]);
        self.n.len() / 5 - 1
    }
}

fn name_of(source: &str) -> &'static str {
    match source {
        "claude_cli" | "claude_local" => "Claude",
        "codex_local" => "Codex",
        "anthropic_admin" => "Anthropic API",
        "openai_admin" => "OpenAI API",
        "cursor" => "Cursor",
        "antigravity" => "Antigravity",
        _ => "Unknown",
    }
}

/// Logo index for ai.slint `Logo`: 1 Claude, 2 OpenAI (Codex too), 3 Anthropic, 4 Cursor,
/// 5 Antigravity, 0 none.
fn logo_of(source: &str) -> f32 {
    match source {
        "claude_cli" | "claude_local" => 1.0,
        "codex_local" | "openai_admin" => 2.0,
        "anthropic_admin" => 3.0,
        "cursor" => 4.0,
        "antigravity" => 5.0,
        _ => 0.0,
    }
}

fn label_of(m: &Meter, es: bool) -> String {
    let (en, sp) = match m.id.as_str() {
        "five_hour" => ("5 hours", "5 horas"),
        "seven_day" => ("Week", "Semana"),
        "seven_day_opus" => ("Week (Opus)", "Semana (Opus)"),
        "seven_day_sonnet" => ("Week (Sonnet)", "Semana (Sonnet)"),
        "primary" => ("Short window", "Ventana corta"),
        "secondary" => ("Long window", "Ventana larga"),
        "tokens_5h" => ("Tokens, 5 hours", "Tokens, 5 horas"),
        "tokens_7d" => ("Tokens, week", "Tokens, semana"),
        "cost_month" => ("This month", "Este mes"),
        "cursor_plan" => ("Plan", "Plan"),
        "cursor_auto" => ("Auto", "Auto"),
        "cursor_api" => ("API", "API"),
        _ => return m.label.clone(),
    };
    (if es { sp } else { en }).into()
}

/// `settings.lang`: "es" / "en", or the system language for "auto".
fn is_es(lang: &str) -> bool {
    match lang {
        "es" => true,
        "en" => false,
        _ => {
            let mut buf = [0u16; 85];
            let n = unsafe { GetUserDefaultLocaleName(&mut buf) }.max(1) as usize - 1;
            String::from_utf16_lossy(&buf[..n]).to_lowercase().starts_with("es")
        }
    }
}

fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)
}

fn pct_text(v: f64) -> String {
    format!("{}%", v.round() as i64)
}

/// `util.ts untilText`: "2 d 3 h", "2 h 05 min", "7 min".
fn until_text(at: f64, now: f64) -> String {
    let m = ((at - now) / 60000.0).round().max(0.0) as i64;
    match m {
        1440.. => format!("{} d {} h", m / 1440, m % 1440 / 60),
        60.. => format!("{} h {:02} min", m / 60, m % 60),
        _ => format!("{m} min"),
    }
}

/// One decimal at most, trailing zero dropped, decimal comma in Spanish.
fn dec(v: f64, es: bool) -> String {
    let r = (v * 10.0).round() / 10.0;
    let s = if r.fract() == 0.0 { format!("{}", r as i64) } else { format!("{r:.1}") };
    if es { s.replace('.', ",") } else { s }
}

/// Intl `notation: "compact"` (en: 1.2K 3M; es: 1,2 mil, 3 M).
fn compact(v: f64, es: bool) -> String {
    let (d, en, sp) = match v.abs() {
        a if a >= 1e12 => (1e12, "T", " B"),
        a if a >= 1e9 => (1e9, "B", " mil M"),
        a if a >= 1e6 => (1e6, "M", " M"),
        a if a >= 1e3 => (1e3, "K", " mil"),
        _ => (1.0, "", ""),
    };
    format!("{}{}", dec(v / d, es), if es { sp } else { en })
}

/// USD like Intl: $1,234.56 / 1234,56 US$ (es groups from 5 digits).
fn usd(v: f64, es: bool) -> String {
    let cents = (v.abs() * 100.0).round() as u64;
    let (int, frac) = (cents / 100, cents % 100);
    let digits = int.to_string();
    let (sep, dsep) = if es { ('.', ',') } else { (',', '.') };
    let mut g = String::new();
    if !es || digits.len() > 4 {
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                g.push(sep);
            }
            g.push(c);
        }
    } else {
        g = digits;
    }
    let sign = if v < 0.0 { "-" } else { "" };
    if es { format!("{sign}{g}{dsep}{frac:02} US$") } else { format!("{sign}${g}{dsep}{frac:02}") }
}

fn amount(m: &Meter, es: bool) -> String {
    let v = m.value.unwrap_or(0.0);
    match m.unit {
        Some("usd") => usd(v, es),
        Some("tokens") => format!("{} tokens", compact(v, es)),
        _ => compact(v, es),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!((until_text(90.0 * 60000.0, 0.0), until_text(0.0, 5000.0), until_text(3000.0 * 60000.0, 0.0)), ("1 h 30 min".into(), "0 min".into(), "2 d 2 h".into()));
        assert_eq!((compact(1234.0, false), compact(2_000_000.0, false), compact(1500.0, true), compact(12.0, true)), ("1.2K".into(), "2M".into(), "1,5 mil".into(), "12".into()));
        assert_eq!((usd(1234.5, false), usd(1234.5, true), usd(12345.678, true), usd(0.0, false)), ("$1,234.50".into(), "1234,50 US$".into(), "12.345,68 US$".into(), "$0.00".into()));
        assert_eq!(pct_text(41.6), "42%");
    }
}
