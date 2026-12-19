//! The AI usage widget (options/ai.json): plan usage per provider as rings / bars / compact /
//! minimal, hover for every meter. Data is `lumbak_core::sources::ai::ai_usage` (network / log reads), run
//! on a worker thread; the result comes back through an `Inbox`. Refresh: once a minute while a
//! dock is visible (`next_wake`), plus a 30 s tick for the reset countdowns when they are shown.
//! Credentials stay inside core (`secrets`): nothing here reads or prints a key.
//!
//! Options: the card ones are top-level in `opts`, the popover ones live in `opts.hover` (nothing
//! is shared between the two). `parse` also reads the pre-split keys (`popBars`, `popReset`,
//! `popMeters`, and the card's `emphasis` for the popover), like popups/quick/ai.rs `migrate`.
use super::schema::{Opts as Got, Schema};
use super::util::{now_ms, utc_offset_min};
use super::{Inbox, PopView, WIn, Widget, data, text_w};
use crate::platform::Button;
use crate::lang::{is_es, tr};
use crate::ui::WData;
use lumbak_core::sources::ai::{Meter, Provider, ai_usage, forget};
use lumbak_core::settings::{Settings, WidgetInstance};
use serde_json::Value;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

/// This type's options (Settings reads the same file).
static OPTS: LazyLock<Schema> = LazyLock::new(|| Schema::parse(include_str!("options/ai.json")));

/// This type's options.json (the quick editor checks its edits against it).
pub(crate) fn schema() -> &'static Schema {
    &OPTS
}

pub fn new(_inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    Some(Box::new(Ai::default()))
}

/// Settings' preview: invented usage for each configured provider at a fixed moment, answered
/// 2 min ago; it never asks a provider nor reads a key.
pub fn demo(_inst: &WidgetInstance) -> Box<dyn Widget> {
    Box::new(Ai { demo: Some(now_ms()), ..Ai::default() })
}

/// A provider's sample meters, shaped as core's (`ai_usage`) for that source.
fn sample(source: &str, now: f64) -> Provider {
    const H: f64 = 3_600_000.0;
    let pc = |id: &str, label: &str, p: f64, hours: f64| Meter { id: id.into(), label: label.into(), percent: Some(p), value: None, unit: None, resets: Some(now + hours * H) };
    let sum = |id: &str, label: &str, v: f64, unit: &'static str| Meter { id: id.into(), label: label.into(), percent: None, value: Some(v), unit: Some(unit), resets: None };
    let meters = match source {
        "claude_cli" => vec![pc("five_hour", "5h", 42.0, 2.25), pc("seven_day", "Weekly", 63.0, 77.0), pc("seven_day_sonnet", "Weekly Sonnet", 18.0, 77.0)],
        "claude_local" => vec![sum("tokens_5h", "5h", 1_240_000.0, "tokens"), sum("tokens_7d", "7 days", 8_400_000.0, "tokens")],
        "codex_local" => vec![pc("primary", "5h", 27.0, 3.2), pc("secondary", "Weekly", 38.0, 98.0)],
        "cursor" => vec![pc("cursor_plan", "Plan", 35.0, 290.0), pc("cursor_auto", "Auto", 12.0, 290.0)],
        "anthropic_admin" => vec![sum("cost_month", "This month", 42.5, "usd")],
        "openai_admin" => vec![sum("cost_month", "This month", 18.2, "usd")],
        _ => vec![pc("five_hour", "5h", 42.0, 1.7), pc("seven_day", "Weekly", 30.0, 120.0)],
    };
    Provider { source: source.into(), name: name_of(source), meters, error: None }
}

#[derive(Clone, Copy, PartialEq, Default, Debug)]
enum Format {
    #[default]
    Rings,
    Bars,
    Compact,
    Minimal,
}

/// Which meters of a provider: all of them, the first two, only the first, only the second.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Sel {
    All,
    Main,
    First,
    Second,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tint {
    Threshold,
    Accent,
    Provider,
}

/// What one place (the card, or the popover) decides on its own.
#[derive(Clone, PartialEq, Debug)]
struct Look {
    hide: Vec<String>,
    remaining: bool,
    /// Providers shown the other way round (what is left instead of used, or the reverse).
    flip: Vec<String>,
    logo: bool,
    names: bool,
    pct: bool,
    reset: bool,
    /// Reset as a clock time instead of a countdown.
    abs: bool,
    sel: Sel,
    tint: Tint,
    warn: f64,
    crit: f64,
}

impl Look {
    /// This provider shows what is left (else what is used).
    fn rem(&self, source: &str) -> bool {
        self.remaining != self.flip.iter().any(|f| f == source)
    }

    fn shown(&self, pct: f64, source: &str) -> f64 {
        if self.rem(source) { 100.0 - pct } else { pct }
    }

    /// Colour code for ai.slint: -1 the accent, else 0xRRGGBB.
    fn code(&self, used: f64, source: &str) -> f32 {
        match self.tint {
            Tint::Accent => -1.0,
            Tint::Provider => brand(source),
            Tint::Threshold if used >= self.crit => RED,
            Tint::Threshold if used >= self.warn => AMBER,
            Tint::Threshold => -1.0,
        }
    }

    /// Like `code`; a meter with a period (`st`: its pace state, 1 runs out before the reset, 2
    /// near / at the limit) turns amber by its pace, not by `warn`: 66 % of the week used on its
    /// 5th day is on track.
    fn code_p(&self, used: f64, source: &str, st: Option<u8>) -> f32 {
        match (self.tint, st) {
            (Tint::Threshold, Some(st)) if used >= self.crit || st == 2 => RED,
            (Tint::Threshold, Some(1)) => AMBER,
            (Tint::Threshold, Some(_)) => -1.0,
            _ => self.code(used, source),
        }
    }

    fn reset_text(&self, at: f64, now: f64, es: bool) -> String {
        if self.abs { clock_text(at, now, utc_offset_min() as f64 * 60000.0, es) } else { until_text(at, now) }
    }
}

const RED: f32 = 0xff5a5f as f32;
const AMBER: f32 = 0xf5b301 as f32;

struct Opts {
    sources: Vec<String>,
    format: Format,
    card: Look,
    pop: Look,
    /// Popover only: bars, the "updated" time in the header, error lines, tight spacing, width in px.
    bars: bool,
    updated: bool,
    errors: bool,
    compact: bool,
    width: f32,
    /// Popover only: the pace warning, the expected-usage mark.
    pace: bool,
    mark: bool,
}

/// A card / popover `Look` from normalized options (`crit` is at least `warn`).
fn look(o: &Got) -> Look {
    let warn = o.num64("warnAt");
    Look {
        hide: o.strings("hide").into_iter().map(str::to_owned).collect(),
        remaining: o.str("emphasis") == "remaining",
        flip: o.strings("flip").into_iter().map(str::to_owned).collect(),
        logo: o.flag("showLogo"),
        names: o.flag("showNames"),
        pct: o.flag("showPct"),
        reset: o.flag("showReset"),
        abs: o.str("resetStyle") == "absolute",
        sel: [Sel::All, Sel::Main, Sel::First, Sel::Second][o.pick("meters")],
        tint: [Tint::Threshold, Tint::Accent, Tint::Provider][o.pick("color")],
        warn,
        crit: o.num64("critAt").max(warn),
    }
}

/// The saved options over options.json's defaults.
fn parse(opts: &Value) -> Opts {
    let o = OPTS.read(opts);
    // The card shows up to 3 meters ("all", the default); the old "main" (first two) means "all" now.
    let mut card = look(&o);
    if card.sel == Sel::Main {
        card.sel = Sel::All;
    }
    // Before the split the popover followed the card's emphasis and had popBars / popReset /
    // popMeters: they stand in for what `hover` doesn't say (missing, or of the wrong type).
    let mut hv = opts.get("hover").and_then(Value::as_object).cloned().unwrap_or_default();
    if !hv.get("emphasis").is_some_and(Value::is_string) {
        hv.insert("emphasis".into(), Value::from(o.str("emphasis")));
    }
    if !hv.get("bars").is_some_and(Value::is_boolean) {
        hv.insert("bars".into(), opts.get("popBars").filter(|v| v.is_boolean()).cloned().unwrap_or(Value::Bool(true)));
    }
    if !hv.get("showReset").is_some_and(Value::is_boolean) {
        hv.insert("showReset".into(), opts.get("popReset").filter(|v| v.is_boolean()).cloned().unwrap_or(Value::Bool(true)));
    }
    if !matches!(hv.get("meters").and_then(Value::as_str), Some("all" | "main" | "first" | "second")) {
        let main = opts.get("popMeters").and_then(Value::as_str) == Some("main");
        hv.insert("meters".into(), Value::from(if main { "main" } else { "all" }));
    }
    let ph = OPTS.read(&serde_json::json!({ "hover": Value::Object(hv) }));
    let h = ph.obj("hover");
    Opts {
        sources: o.strings("sources").into_iter().map(str::to_owned).collect(),
        format: [Format::Rings, Format::Bars, Format::Compact, Format::Minimal][o.pick("format")],
        card,
        pop: look(&h),
        bars: h.flag("bars"),
        updated: h.flag("updated"),
        errors: h.flag("errors"),
        compact: h.flag("compact"),
        width: h.num("width"),
        pace: h.flag("pace"),
        mark: h.flag("mark"),
    }
}

#[derive(Default)]
struct Ai {
    /// What is fetched: the configured sources shown in the card or the popover.
    sources: Vec<String>,
    /// Every configured source (the card shows the ones not hidden there).
    all: Vec<String>,
    o: Option<Opts>,
    icon: f32,
    es: bool,
    data: Option<Vec<Provider>>,
    /// When each source last answered with numbers (unix ms), for the popover's "updated" time.
    at: Vec<(String, f64)>,
    inbox: Inbox<(u32, Vec<Provider>)>,
    /// Bumped when the sources change: older answers are dropped.
    epoch: u32,
    busy: bool,
    seen: bool,
    next_fetch: Option<Instant>,
    /// The countdowns move on every 30 s (only while some are on screen).
    tick: Option<Instant>,
    view: Option<WData>,
    /// The pointer is on the popover's refresh button.
    hov_btn: bool,
    /// Settings' preview: its fixed "now" (unix ms); the data are `sample`s, nothing is fetched.
    demo: Option<f64>,
}

impl<T: Send + 'static> Default for Inbox<T> {
    fn default() -> Self {
        Inbox::new()
    }
}

impl Widget for Ai {
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        let o = parse(&inst.opts);
        self.icon = super::scale(s);
        self.es = is_es(&s.lang);
        // Hidden in both places: no need to ask for it.
        let sources: Vec<String> = o.sources.iter().filter(|s| !(o.card.hide.contains(s) && o.pop.hide.contains(s))).cloned().collect();
        self.all = o.sources.clone();
        self.o = Some(o);
        if sources != self.sources {
            self.sources = sources;
            self.data = None;
            self.epoch += 1;
            self.busy = false;
            self.next_fetch = None;
            if let Some(now) = self.demo {
                self.data = Some(self.sources.iter().map(|s| sample(s, now)).collect());
                self.at = self.sources.iter().map(|s| (s.clone(), now - 120_000.0)).collect();
            } else if self.seen {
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
        // Nothing runs while every dock is hidden.
        let timed = if self.seen { [self.next_fetch, self.tick] } else { [None, None] };
        [self.inbox.due(), timed[0], timed[1]].into_iter().flatten().min()
    }

    fn on_wake(&mut self) -> bool {
        let now = Instant::now();
        let mut changed = false;
        if let Some((g, v)) = self.inbox.take()
            && g == self.epoch
        {
            // A failed ask (a 429, no network) keeps what that source showed before; the
            // popover's "updated" time says how old it is.
            let old = self.data.take().unwrap_or_default();
            let t = now_ms();
            let v = v
                .into_iter()
                .map(|p| match old.iter().find(|o| o.source == p.source && !o.meters.is_empty()) {
                    Some(o) if p.meters.is_empty() && p.error.is_some() => o.clone(),
                    _ => {
                        self.at.retain(|(s, _)| *s != p.source);
                        self.at.push((p.source.clone(), t));
                        p
                    }
                })
                .collect();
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

    fn pop(&self, _room: &super::Room) -> Option<PopView> {
        self.o.as_ref().map(|o| self.pop_view(o))
    }

    fn pop_input(&mut self, ev: WIn) -> bool {
        let Some(o) = self.o.as_ref() else { return false };
        let on = |x: f32, y: f32| x >= o.width - 24.0 && y <= 22.0 && !self.sources.is_empty();
        match ev {
            WIn::Move(x, y) => {
                let h = on(x, y);
                std::mem::replace(&mut self.hov_btn, h) != h
            }
            WIn::Leave => std::mem::replace(&mut self.hov_btn, false),
            // The refresh button asks every source again, past core's cache.
            WIn::Up(Button::Left, x, y) if on(x, y) && !self.busy => {
                self.sources.iter().for_each(|s| forget(s));
                self.fetch();
                true
            }
            _ => false,
        }
    }
}

impl Ai {
    /// Now (unix ms), or the preview's fixed moment.
    fn now(&self) -> f64 {
        self.demo.unwrap_or_else(now_ms)
    }

    /// Ask core on a worker (it blocks on the network). The answer lands in the inbox.
    fn fetch(&mut self) {
        self.busy = true;
        self.next_fetch = None;
        let (g, src, inbox) = (self.epoch, self.sources.clone(), self.inbox.clone());
        std::thread::spawn(move || inbox.put((g, ai_usage(src))));
    }

    /// The configured providers not hidden by `hide`, empty, until the first answer.
    fn list(&self, hide: &[String]) -> Vec<Provider> {
        match &self.data {
            Some(v) => v.iter().filter(|p| !hide.contains(&p.source)).cloned().collect(),
            None => self.sources.iter().filter(|s| !hide.contains(s)).map(|s| Provider { source: s.clone(), name: name_of(s), meters: vec![], error: None }).collect(),
        }
    }

    fn build(&mut self) {
        let Some(o) = self.o.as_ref() else { return };
        let c = &o.card;
        let list = self.list(&c.hide);
        let now = self.now();
        let i = self.icon;
        let fs = (i * 0.33).clamp(10.0, 13.0);
        let gap = i * 0.35;
        let ring = (i * 0.82).round();
        let f2 = fs * 0.9;
        let es = self.es;
        let mut s: Vec<String> = vec![];
        // Globals [format, count, font px, ring px], then 15 per provider:
        // [x, w, a shown, a used, b shown, b used, c shown, c used, text w, value w, bad, logo,
        //  a tint, b tint, c tint] (-1: none; tints: -1 accent, else 0xRRGGBB). a, b, c are the
        // provider's first three meters (c: e.g. the Fable weekly). The logo stands in front of
        // the name, or for it when names are off. text w / value w: see each format below.
        let lg = fs.round();
        let f3 = fs * 0.85;
        let mut n = vec![o.format as u8 as f32, list.len() as f32, fs, ring];
        let mut x = 0.0f32;
        let mut any_reset = false;
        for p in &list {
            let pc: Vec<&Meter> = p.meters.iter().filter(|m| m.percent.is_some()).collect();
            let (a, b, m3) = match c.sel {
                Sel::First => (pc.first().copied(), None, None),
                Sel::Second => (pc.get(1).or(pc.first()).copied(), None, None),
                Sel::Main => (pc.first().copied(), pc.get(1).copied(), None),
                Sel::All => (pc.first().copied(), pc.get(1).copied(), pc.get(2).copied()),
            };
            let sh = |m: Option<&Meter>| m.map_or(-1.0, |m| c.shown(m.percent.unwrap(), &p.source) as f32);
            let used = |m: Option<&Meter>| m.map_or(-1.0, |m| m.percent.unwrap() as f32);
            let tint = |m: Option<&Meter>| m.map_or(-1.0, |m| c.code(m.percent.unwrap(), &p.source));
            // The percentage text of a meter ("" when percentages are off or there is no meter).
            let pt = |m: Option<&Meter>| m.filter(|_| c.pct).map(|m| pct_text(c.shown(m.percent.unwrap(), &p.source))).unwrap_or_default();
            let any = p.meters.iter().find_map(|m| m.resets);
            let r = if matches!(c.sel, Sel::Main | Sel::All) { any } else { a.and_then(|m| m.resets).or(any) };
            any_reset |= c.reset && r.is_some();
            let until = c.reset.then(|| r.map(|r| c.reset_text(r, now, es))).flatten();
            let val = match (a, p.meters.first()) {
                (Some(_), _) if !c.pct => String::new(),
                (Some(a), _) => pct_text(c.shown(a.percent.unwrap(), &p.source)),
                (None, Some(m)) => amount(m, es),
                _ => "—".into(),
            };
            let bad = p.error.is_some() && p.meters.is_empty();
            let (mut au, mut ash) = (used(a), sh(a));
            let (name, v1, dim): (String, String, String);
            let (v2, v3) = (pt(b), pt(m3));
            let (w, tw, vw);
            let logo = if c.logo { logo_of(&p.source) } else { 0.0 };
            // Logo, then the name: the head line's width at font size `f`.
            let head = |f: f32| {
                let l = if logo > 0.0 { lg } else { 0.0 };
                if c.names { l + if l > 0.0 { 4.0 } else { 0.0 } + text_w(p.name, f, 600) } else { l }
            };
            match o.format {
                Format::Rings => {
                    if a.is_none() && p.meters.is_empty() {
                        (au, ash) = (0.0, 0.0);
                    }
                    let ring_on = au >= 0.0;
                    dim = until.as_ref().map(|u| format!("· {u}")).unwrap_or_default();
                    name = if c.names { p.name.into() } else { String::new() };
                    v1 = val.clone();
                    vw = if val.is_empty() { 0.0 } else { text_w(&val, fs, 400) + fs * 0.3 };
                    let row = text_w(&val, fs, 400) + if dim.is_empty() { 0.0 } else { fs * 0.3 + text_w(&dim, fs, 400) };
                    tw = head(fs).max(row);
                    w = if ring_on { ring + 7.0 } else { 0.0 } + tw;
                }
                // One row: [logo + (name over reset)] [up to 3 bars, each with its % on the right].
                // text w: the left block (0: none); value w: the % column.
                Format::Bars => {
                    name = if c.names { p.name.into() } else { String::new() };
                    dim = until.clone().unwrap_or_default();
                    v1 = val.clone();
                    let l = if logo > 0.0 { lg } else { 0.0 };
                    let col = text_w(&name, f2, 600).max(text_w(&dim, f3, 400));
                    let left = l + if l > 0.0 && col > 0.0 { 4.0 } else { 0.0 } + col;
                    let pw = [&v1, &v2, &v3].iter().map(|v| text_w(v, f3, 400)).fold(0.0, f32::max);
                    let right = if a.is_some() { bar_w(i) + if pw > 0.0 { 5.0 + pw } else { 0.0 } } else { pw };
                    tw = left;
                    vw = pw;
                    w = left + if left > 0.0 && right > 0.0 { 8.0 } else { 0.0 } + right;
                }
                // One row: [logo] [name] [big % over a thin bar] [the other meters as mini bars, then the reset].
                // text w: the big column; value w: the mini column (0: none).
                Format::Compact => {
                    name = if c.names { p.name.into() } else { String::new() };
                    dim = until.clone().unwrap_or_default();
                    v1 = val.clone();
                    let mb = (i * 0.45).round();
                    let big = if val.is_empty() && a.is_some() { mb * 1.3 } else { text_w(&val, fs * 1.4, 600) };
                    let mpw = text_w(&v2, f3, 400).max(text_w(&v3, f3, 400));
                    let mini = (if b.is_some() { mb + if mpw > 0.0 { 4.0 + mpw } else { 0.0 } } else { 0.0 }).max(text_w(&dim, f3, 400));
                    let parts = [if logo > 0.0 { lg } else { 0.0 }, text_w(&name, fs, 600), big, mini];
                    let (sum, k) = parts.iter().filter(|w| **w > 0.0).fold((0.0, 0), |(s, k), w| (s + w, k + 1));
                    tw = big;
                    vw = mini;
                    w = sum + 7.0 * (k.max(1) - 1) as f32;
                }
                Format::Minimal => {
                    name = if c.names { p.name.into() } else { String::new() };
                    v1 = val.clone();
                    dim = until.as_ref().map(|u| format!("· {u}")).unwrap_or_default();
                    vw = 0.0;
                    let parts = [lg, text_w(&name, fs, 600), text_w(&val, fs, 400), text_w(&dim, fs, 400)];
                    let cnt = [logo > 0.0, !name.is_empty(), !val.is_empty(), !dim.is_empty()];
                    let (sum, k) = parts.iter().zip(cnt).filter(|(_, c)| *c).fold((0.0, 0), |(s, k), (w, _)| (s + w, k + 1));
                    tw = sum + 5.0 * (k.max(1) - 1) as f32;
                    w = 8.0 + 7.0 + tw;
                }
            }
            n.extend([x, w, ash, au, sh(b), used(b), sh(m3), used(m3), tw, vw, bad as u8 as f32, logo, tint(a), tint(b), tint(m3)]);
            // Per provider: [name, value, dim, b pct, c pct].
            s.extend([name, v1, dim, v2, v3]);
            x += w + gap;
        }
        // Sources but all hidden in the card: nothing to show (w 0). No sources at all: "AI".
        let total = if list.is_empty() { if o.sources.is_empty() { text_w("AI", fs, 400) } else { 0.0 } } else { x - gap };
        // Countdowns on screen: the card's, the popover's and its "updated" line.
        let pop_reset = o.pop.reset && self.data.as_ref().is_some_and(|v| v.iter().any(|p| !o.pop.hide.contains(&p.source) && p.meters.iter().any(|m| m.resets.is_some())));
        let want = any_reset || pop_reset || (o.updated && self.data.is_some());
        self.tick = want.then(|| Instant::now() + Duration::from_secs(30));
        let refs: Vec<&str> = s.iter().map(String::as_str).collect();
        self.view = Some(data(total, &refs, &n));
    }

    fn pop_view(&self, o: &Opts) -> PopView {
        let w = o.width;
        let l = &o.pop;
        let t = tr(self.es);
        let list = self.list(&l.hide);
        let now = self.now();
        let mut it = Items::default();
        let mut y = 0.0f32;
        let (div, between) = if o.compact { (8.0, 8.0) } else { (12.0, 12.0) };
        // Per provider (a divider between them): header (logo + name; the first one also has the
        // "updated" time and the refresh button), then each meter as a label / "33% used" line,
        // its bar with the expected-usage mark, and the reset line (with the pace warning when
        // it runs out before the reset).
        for (k, p) in list.iter().enumerate() {
            if k > 0 {
                it.put(0, y + div, 1.0, "", "", 0.0, 0.0);
                y += div * 2.0 + 1.0;
            }
            let logo = if l.logo { logo_of(&p.source) } else { 0.0 };
            if l.names || logo > 0.0 || k == 0 {
                it.put(1, y, 20.0, if l.names { p.name } else { "" }, "", logo, 0.0);
                if k == 0 {
                    let ago = if o.updated { self.ago(&p.source, now) } else { String::new() };
                    // 0 idle, 1 pointer on it, 2 fetching.
                    let st = if self.busy { 2.0 } else if self.hov_btn { 1.0 } else { 0.0 };
                    it.put(10, y, 20.0, &ago, "", st, 0.0);
                }
                y += if o.compact { 26.0 } else { 30.0 };
            }
            if let Some(e) = p.error.as_ref().filter(|_| o.errors) {
                let lines = (text_w(e, 11.0, 400) / ((w - 21.0) * 0.92)).ceil().max(1.0); // ponytail: wrap estimate, one line off at worst
                it.put(2, y, lines * 14.0, e, "", 0.0, 0.0);
                y += lines * 14.0;
            } else if p.meters.is_empty() && p.error.is_none() {
                it.put(3, y, 14.0, if self.data.is_some() { t("No data yet", "Aún no hay datos") } else { t("Loading…", "Cargando…") }, "", 0.0, 0.0);
                y += 14.0;
            }
            let ms: Vec<&Meter> = match l.sel {
                Sel::All => p.meters.iter().collect(),
                Sel::Main => p.meters.iter().take(2).collect(),
                Sel::First => p.meters.first().into_iter().collect(),
                Sel::Second => p.meters.get(1).or(p.meters.first()).into_iter().collect(),
            };
            for (j, m) in ms.into_iter().enumerate() {
                if j > 0 {
                    y += between;
                }
                let label = label_of(m, self.es);
                let reset = m.resets.filter(|_| l.reset).map(|r| {
                    let u = l.reset_text(r, now, self.es);
                    match (l.abs, self.es) {
                        (false, true) => format!("Se renueva en {u}"),
                        (false, false) => format!("Resets in {u}"),
                        (true, true) => format!("Se renueva: {u}"),
                        (true, false) => format!("Resets: {u}"),
                    }
                });
                // Spend / credits have no period, so no pace and no mark.
                let pa = m.percent.and_then(|u| pace(m, u, now, l.crit, self.es));
                match m.percent {
                    Some(u) => {
                        let code = l.code_p(u, &p.source, pa.as_ref().map(|p| p.state));
                        let shown = l.shown(u, &p.source);
                        // "33%" then a muted "used" / "left": each provider can show either.
                        let rem = l.rem(&p.source);
                        let word = if l.pct { t(if rem { "left" } else { "used" }, if rem { "restante" } else { "usado" }) } else { "" };
                        let inset = if word.is_empty() { 0.0 } else { text_w(word, 11.0, 400) + 4.0 };
                        // The number takes the meter's colour only when it warns (amber / red).
                        let vcode = if l.tint == Tint::Threshold && code >= 0.0 { code } else { -2.0 };
                        it.put(4, y, 20.0, &label, &if l.pct { pct_text(shown) } else { String::new() }, inset, vcode);
                        if !word.is_empty() {
                            it.put(11, y, 20.0, word, "", 0.0, 0.0);
                        }
                        y += 20.0;
                        if o.bars {
                            y += 4.0;
                            it.put(5, y, 6.0, "", "", shown as f32, code);
                            if let Some(pa) = pa.as_ref().filter(|_| o.mark) {
                                it.put(7, y - 2.0, 10.0, "", "", l.shown(pa.expected, &p.source) as f32, 0.0);
                            }
                            y += 6.0;
                        }
                    }
                    None => {
                        it.put(4, y, 20.0, &label, &amount(m, self.es), 0.0, -2.0);
                        y += 20.0;
                    }
                }
                let warn = pa.as_ref().filter(|p| o.pace && p.state > 0).and_then(|p| p.text.as_deref().map(|s| (s, if p.state == 2 { RED } else { AMBER })));
                if reset.is_some() || warn.is_some() {
                    y += 4.0;
                    if let Some(r) = reset.as_deref() {
                        it.put(6, y, 14.0, r, "", 0.0, 0.0);
                    }
                    if let Some((s, c)) = warn {
                        // Beside the reset line when both fit, else on a line of its own.
                        let both = reset.as_deref().map_or(0.0, |r| text_w(r, 11.0, 400) + 12.0) + text_w(s, 11.0, 600);
                        if both > w {
                            y += 16.0;
                        }
                        it.put(8, y, 14.0, s, "", 0.0, c);
                    }
                    y += 14.0;
                }
            }
        }
        if list.is_empty() {
            let msg = if o.sources.is_empty() { t("No providers: add one in the Widget tab", "Sin proveedores: añade uno en la pestaña Widget") } else { t("All providers are hidden", "Todos los proveedores están ocultos") };
            it.put(3, 0.0, 15.0, msg, "", 0.0, 0.0);
            y = 15.0;
        }
        let refs: Vec<&str> = it.s.iter().map(String::as_str).collect();
        let mut n = vec![(it.n.len() / 5) as f32];
        n.extend(&it.n);
        // ponytail: taller than 560 px is cut, not scrolled; needs ~12 meters.
        PopView { d: data(0.0, &refs, &n), w, h: y.clamp(1.0, 560.0) }
    }

    /// "hace 3 min" / "3 min ago" for the source's last answer with data ("" if it never had any).
    fn ago(&self, source: &str, now: f64) -> String {
        let Some((_, at)) = self.at.iter().find(|(s, _)| s == source) else { return String::new() };
        let d = (now - at).max(0.0);
        if d < 60_000.0 {
            return tr(self.es)("just now", "ahora").into();
        }
        let u = until_text(now + d, now);
        if self.es { format!("hace {u}") } else { format!("{u} ago") }
    }
}

/// Where a meter stands against the time elapsed in its period.
#[derive(Debug, PartialEq)]
struct Pace {
    /// Usage (0-100) an even spend would have reached by now: where the mark goes.
    expected: f64,
    /// 0 fine, 1 runs out before the reset, 2 at / near the limit.
    state: u8,
    /// The warning (state 1 / 2); None when it lasts until the reset (the mark already says so).
    text: Option<String>,
}

/// Length of a meter's period in ms: the 5 h / weekly windows; None for spend / unknown ones.
fn period_ms(m: &Meter) -> Option<f64> {
    const H: f64 = 3_600_000.0;
    match m.id.as_str() {
        "five_hour" | "tokens_5h" => Some(5.0 * H),
        id if id.starts_with("seven_day") || id.contains("fable") || id == "tokens_7d" => Some(168.0 * H),
        // Codex: the label says the window ("5h", "Weekly", "90min").
        "primary" | "secondary" => match m.label.as_str() {
            "Weekly" => Some(168.0 * H),
            l => l.strip_suffix('h').and_then(|v| v.parse::<f64>().ok()).map(|v| v * H).or_else(|| l.strip_suffix("min").and_then(|v| v.parse::<f64>().ok()).map(|v| v * 60_000.0)),
        },
        _ => None,
    }
}

/// `used` (0-100) at `now` against the period that ends at `m.resets`.
fn pace(m: &Meter, used: f64, now: f64, crit: f64, es: bool) -> Option<Pace> {
    let per = period_ms(m).filter(|p| *p > 0.0)?;
    let left = (m.resets? - now).clamp(0.0, per);
    let el = per - left;
    let expected = el / per * 100.0;
    let t = tr(es);
    if used >= 99.5 {
        return Some(Pace { expected, state: 2, text: Some(t("Limit reached", "Límite alcanzado").into()) });
    }
    let fine = Pace { expected, state: 0, text: None };
    // Under 3 % of the period the rate is noise.
    if el < per * 0.03 || used <= 0.0 {
        return Some(fine);
    }
    let full = el * (100.0 - used) / used;
    Some(if full < left {
        let state = if used >= crit || full < 30.0 * 60_000.0 { 2 } else { 1 };
        Pace { expected, state, text: Some(format!("{} ~{}", t("Runs out in", "Se agota en"), approx(full))) }
    } else {
        fine
    })
}

/// Rough duration: "1 d", "2 h", "40 min".
fn approx(ms: f64) -> String {
    let m = (ms / 60000.0).round().max(1.0) as i64;
    match m {
        1440.. => format!("{} d", (m + 720) / 1440),
        60.. => format!("{} h", (m + 30) / 60),
        _ => format!("{m} min"),
    }
}

/// Width of one bar of the "bars" card (ai.slint draws the same).
fn bar_w(icon: f32) -> f32 {
    (icon * 1.1).round()
}

/// Packed 0xRRGGBB of the provider's mark, -1 (accent) for the ones without a colour.
fn brand(source: &str) -> f32 {
    match source {
        "claude_cli" | "claude_local" | "anthropic_admin" => 0xd97757 as f32,
        "codex_local" | "openai_admin" => 0x10a37f as f32,
        "cursor" => 0xa78bfa as f32,
        "antigravity" => 0x3186ff as f32,
        _ => -1.0,
    }
}

/// "14:30" for today, "Mon 14:30" for another day (`off`: local - UTC in ms).
fn clock_text(at: f64, now: f64, off: f64, es: bool) -> String {
    const DAY: f64 = 86_400_000.0;
    let (a, n) = (at + off, now + off);
    let (da, dn) = ((a / DAY).floor() as i64, (n / DAY).floor() as i64);
    let m = (a.rem_euclid(DAY) / 60000.0) as i64;
    let hm = format!("{:02}:{:02}", m / 60, m % 60);
    if da == dn {
        return hm;
    }
    let days = if es { ["dom", "lun", "mar", "mié", "jue", "vie", "sáb"] } else { ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"] };
    // 1970-01-01 was a Thursday.
    format!("{} {hm}", days[(da + 4).rem_euclid(7) as usize])
}

/// Popover items, 5 numbers each: [kind, y, h, a, b], and 2 texts.
///   kinds: 0 divider, 1 logo (a) + name, 2 error, 3 muted line,
///          4 label + value (a: room kept right of the value, px; b: colour code, -2 the text's),
///          5 bar (a shown %, b colour), 6 reset line, 7 mark (a shown %), 8 pace warning (b colour),
///          10 header right: text = "updated", a = refresh button (0 idle, 1 hover, 2 busy),
///          11 "used" / "left" right of the value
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
    // A model's own weekly limit ("Weekly Fable" from the source).
    if m.id.starts_with("seven_day_")
        && let Some(name) = m.label.strip_prefix("Weekly ")
    {
        return if es { format!("Semana ({name})") } else { format!("Week ({name})") };
    }
    let (en, sp) = match m.id.as_str() {
        "five_hour" => ("5 hours", "5 horas"),
        "seven_day" => ("Week", "Semana"),
        "seven_day_opus" => ("Week (Opus)", "Semana (Opus)"),
        "seven_day_sonnet" => ("Week (Sonnet)", "Semana (Sonnet)"),
        id if id.contains("fable") => ("Week (Fable)", "Semana (Fable)"),
        // Codex: named by its window ("5h", "Weekly", "90min").
        "primary" | "secondary" => match m.label.as_str() {
            "Weekly" => ("Week", "Semana"),
            "5h" => ("5 hours", "5 horas"),
            "Limit" if m.id == "primary" => ("Short window", "Ventana corta"),
            "Limit" => ("Long window", "Ventana larga"),
            l => return l.replace("min", " min").replace('h', " h"),
        },
        "tokens_5h" => ("Tokens, 5 hours", "Tokens, 5 horas"),
        "tokens_7d" => ("Tokens, week", "Tokens, semana"),
        "cost_month" => ("This month", "Este mes"),
        "cursor_plan" => ("Plan", "Plan"),
        "cursor_auto" => ("Auto", "Auto"),
        "cursor_api" => ("API", "API"),
        _ => return m.label.clone(),
    };
    (if es { sp } else { crate::lang::en(en) }).into()
}

fn pct_text(v: f64) -> String {
    format!("{}%", v.round() as i64)
}

/// The time left: "2 d 3 h", "2 h 05 min", "7 min".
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
    format!("{}{}", dec(v / d, es), if es { sp } else { crate::lang::en(en) })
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
    fn opts_old_keys_and_defaults() {
        let d = parse(&serde_json::json!({}));
        assert_eq!((d.sources.len(), d.format, d.card.sel, d.pop.sel, d.bars, d.card.reset, d.pop.reset, d.width), (2, Format::Rings, Sel::All, Sel::All, true, true, true, 300.0));
        assert_eq!(parse(&serde_json::json!({"meters": "main"})).card.sel, Sel::All);
        // Old keys: the popover keeps following what they said, the card is untouched.
        let o = parse(&serde_json::json!({"emphasis": "remaining", "popBars": false, "popReset": false, "popMeters": "main", "showNames": false}));
        assert_eq!((o.pop.remaining, o.bars, o.pop.reset, o.pop.sel, o.card.names, o.pop.names), (true, false, false, Sel::Main, false, true));
        // New shape: the hover object wins and is independent; wrong types keep the default.
        let o = parse(&serde_json::json!({"emphasis": "remaining", "hide": ["cursor"], "meters": "second", "hover": {"emphasis": "used", "meters": "first", "bars": false, "hide": ["codex_local"], "warnAt": "x", "critAt": 120, "width": 9999}}));
        assert_eq!((o.card.remaining, o.pop.remaining, o.card.sel, o.pop.sel, o.bars), (true, false, Sel::Second, Sel::First, false));
        assert_eq!((o.card.hide, o.pop.hide, o.pop.warn, o.pop.crit, o.width), (vec!["cursor".to_string()], vec!["codex_local".to_string()], 60.0, 100.0, 420.0));
        assert_eq!(d.card.code(70.0, "x"), 0xf5b301 as f32);
        // Per provider: flip shows that one the other way round.
        let o = parse(&serde_json::json!({"emphasis": "remaining", "flip": ["codex_local"], "hover": {"flip": ["claude_cli"]}}));
        assert_eq!((o.card.shown(30.0, "claude_cli"), o.card.shown(30.0, "codex_local"), o.pop.shown(30.0, "claude_cli"), o.pop.shown(30.0, "codex_local")), (70.0, 30.0, 30.0, 70.0));
        // Unknown hover meters / wrong-typed hover keys fall back to the old keys.
        let o = parse(&serde_json::json!({"emphasis": "remaining", "popBars": false, "popMeters": "main", "hover": {"meters": "x", "bars": 1, "emphasis": 5}}));
        assert_eq!((o.pop.sel, o.bars, o.pop.remaining), (Sel::Main, false, true));
        // The old "first" is not carried over; hover not an object: the old keys alone.
        assert_eq!(parse(&serde_json::json!({"popMeters": "first", "hover": 3})).pop.sel, Sel::All);
        // Warn above crit: crit follows; formats and sources.
        let o = parse(&serde_json::json!({"warnAt": 90, "format": "minimal", "sources": ["a", 1, "b"], "hover": {"warnAt": 70, "critAt": 10}}));
        assert_eq!((o.card.crit, o.pop.crit, o.format, o.sources), (90.0, 70.0, Format::Minimal, vec!["a".to_string(), "b".to_string()]));
        assert_eq!(parse(&serde_json::json!({"format": "x"})).format, Format::Rings);
        assert!(parse(&serde_json::json!({"resetStyle": "absolute"})).card.abs);
        assert_eq!(clock_text(90_000_000.0, 0.0, 0.0, false), "Fri 01:00");
        assert_eq!(clock_text(3_600_000.0, 0.0, 3_600_000.0, false), "02:00");
    }

    #[test]
    fn schema_defaults() {
        let o = OPTS.read(&serde_json::json!({}));
        assert_eq!((o.str("format"), o.pick("format"), o.pick("meters"), o.pick("color")), ("rings", 0, 0, 0));
        assert_eq!(o.strings("sources"), ["claude_cli", "codex_local"]);
        assert!(o.list("hide").is_empty() && o.flag("showLogo") && o.flag("showNames") && o.flag("showPct") && o.flag("showReset"));
        assert_eq!((o.str("emphasis"), o.str("resetStyle"), o.num("warnAt"), o.num("critAt")), ("used", "relative", 60.0, 85.0));
        let h = o.obj("hover");
        assert!(h.flag("bars") && h.flag("updated") && h.flag("errors") && !h.flag("compact") && h.flag("pace") && h.flag("mark"));
        assert!(o.list("flip").is_empty() && h.list("flip").is_empty());
        assert_eq!((h.num("width"), h.pick("meters"), h.str("color")), (300.0, 0, "threshold"));
    }

    #[test]
    fn pace_marks_and_wording() {
        let m = |id: &str| Meter { id: id.into(), label: String::new(), percent: Some(0.0), value: None, unit: None, resets: Some(3.0 * 3_600_000.0) };
        let (h, five) = (3_600_000.0, m("five_hour"));
        // 2 h of 5 elapsed: expected 40 %. 31 % used: full in 4.45 h > 3 h left: fine.
        let p = pace(&five, 31.0, 0.0, 85.0, true).unwrap();
        assert_eq!((p.expected.round(), p.state, p.text.as_deref()), (40.0, 0, None));
        // 70 % in 2 h: full in 51 min < 3 h left: high pace; 90 % is near the limit.
        let p = pace(&five, 70.0, 0.0, 85.0, false).unwrap();
        assert_eq!((p.state, p.text.as_deref()), (1, Some("Runs out in ~51 min")));
        // Colour by pace, not by warnAt (60): 70 % on track stays the accent.
        let l = parse(&serde_json::json!({})).pop;
        assert_eq!((l.code_p(70.0, "x", Some(0)), l.code_p(70.0, "x", Some(1)), l.code_p(90.0, "x", Some(0)), l.code_p(70.0, "x", None)), (-1.0, AMBER, RED, AMBER));
        // Codex windows by their length.
        let cx = |id: &str, label: &str| label_of(&Meter { label: label.into(), ..m(id) }, true);
        assert_eq!((cx("primary", "5h"), cx("secondary", "Weekly"), cx("primary", "90min"), cx("secondary", "Limit")), ("5 horas".into(), "Semana".into(), "90 min".into(), "Ventana larga".into()));
        assert_eq!(pace(&five, 90.0, 0.0, 85.0, false).unwrap().state, 2);
        assert_eq!(pace(&five, 100.0, 0.0, 85.0, true).unwrap().text.as_deref(), Some("Límite alcanzado"));
        // No period (spend) or no reset: nothing.
        assert!(pace(&m("cost_month"), 10.0, 0.0, 85.0, true).is_none());
        assert_eq!((period_ms(&m("seven_day_sonnet")), approx(26.0 * h), approx(2.0 * h)), (Some(168.0 * h), "1 d".into(), "2 h".into()));
    }

    #[test]
    fn formats() {
        assert_eq!((until_text(90.0 * 60000.0, 0.0), until_text(0.0, 5000.0), until_text(3000.0 * 60000.0, 0.0)), ("1 h 30 min".into(), "0 min".into(), "2 d 2 h".into()));
        assert_eq!((compact(1234.0, false), compact(2_000_000.0, false), compact(1500.0, true), compact(12.0, true)), ("1.2K".into(), "2M".into(), "1,5 mil".into(), "12".into()));
        assert_eq!((usd(1234.5, false), usd(1234.5, true), usd(12345.678, true), usd(0.0, false)), ("$1,234.50".into(), "1234,50 US$".into(), "12.345,68 US$".into(), "$0.00".into()));
        assert_eq!(pct_text(41.6), "42%");
    }
}
