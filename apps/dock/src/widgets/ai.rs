//! P5 ai widget (src/lib/widgets/ai/): plan usage per provider as rings / bars / compact /
//! minimal, hover for every meter. Data is `lumbak_core::sources::ai::ai_usage` (network / log reads), run
//! on a worker thread; the result comes back through an `Inbox`. Refresh: once a minute while a
//! dock is visible (`next_wake`), plus a 30 s tick for the reset countdowns when they are shown.
//! Credentials stay inside core (`secrets`): nothing here reads or prints a key.
//!
//! Options: the card ones are top-level in `opts`, the popover ones live in `opts.hover` (nothing
//! is shared between the two). `parse` also reads the pre-split keys (`popBars`, `popReset`,
//! `popMeters`, and the card's `emphasis` for the popover), like `migrate` in index.ts.
use super::{Inbox, PopView, Widget, data, text_w};
use crate::ui::WData;
use lumbak_core::sources::ai::{Meter, Provider, ai_usage};
use lumbak_core::settings::{Settings, WidgetInstance};
use serde_json::Value;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Globalization::GetUserDefaultLocaleName;
use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};

pub fn new(_inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    Some(Box::new(Ai::default()))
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
    fn new(sel: Sel) -> Self {
        Look { hide: vec![], remaining: false, logo: true, names: true, pct: true, reset: true, abs: false, sel, tint: Tint::Threshold, warn: 60.0, crit: 85.0 }
    }

    fn shown(&self, pct: f64) -> f64 {
        if self.remaining { 100.0 - pct } else { pct }
    }

    /// Colour code for ai.slint: -1 the accent, else 0xRRGGBB.
    fn code(&self, used: f64, source: &str) -> f32 {
        match self.tint {
            Tint::Accent => -1.0,
            Tint::Provider => brand(source),
            Tint::Threshold if used >= self.crit => 0xff5a5f as f32,
            Tint::Threshold if used >= self.warn => 0xf5b301 as f32,
            Tint::Threshold => -1.0,
        }
    }

    fn reset_text(&self, at: f64, now: f64, es: bool) -> String {
        if self.abs { clock_text(at, now, local_offset_ms(), es) } else { until_text(at, now) }
    }

    /// Read the keys of `o` over what is already here (a wrong type keeps it).
    fn read(&mut self, o: &Value) {
        let st = |k: &str| o.get(k).and_then(Value::as_str);
        let bl = |k: &str| o.get(k).and_then(Value::as_bool);
        let nm = |k: &str| o.get(k).and_then(Value::as_f64);
        if let Some(a) = o.get("hide").and_then(Value::as_array) {
            self.hide = a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect();
        }
        if let Some(e) = st("emphasis") {
            self.remaining = e == "remaining";
        }
        self.logo = bl("showLogo").unwrap_or(self.logo);
        self.names = bl("showNames").unwrap_or(self.names);
        self.pct = bl("showPct").unwrap_or(self.pct);
        self.reset = bl("showReset").unwrap_or(self.reset);
        if let Some(r) = st("resetStyle") {
            self.abs = r == "absolute";
        }
        self.sel = match st("meters") {
            Some("all") => Sel::All,
            Some("main") => Sel::Main,
            Some("first") => Sel::First,
            Some("second") => Sel::Second,
            _ => self.sel,
        };
        self.tint = match st("color") {
            Some("threshold") => Tint::Threshold,
            Some("accent") => Tint::Accent,
            Some("provider") => Tint::Provider,
            _ => self.tint,
        };
        self.warn = nm("warnAt").unwrap_or(self.warn).clamp(0.0, 100.0);
        self.crit = nm("critAt").unwrap_or(self.crit).clamp(0.0, 100.0).max(self.warn);
    }
}

struct Opts {
    sources: Vec<String>,
    format: Format,
    card: Look,
    pop: Look,
    /// Popover only: bars, the "updated" line, error lines, tight spacing, width in px.
    bars: bool,
    updated: bool,
    errors: bool,
    compact: bool,
    width: f32,
}

/// `migrate` in index.ts: the saved options over the defaults, key by key.
fn parse(o: &Value) -> Opts {
    // The card shows up to 3 meters ("all", the default); the old "main" (first two) means "all" now.
    let mut card = Look::new(Sel::All);
    card.read(o);
    if card.sel == Sel::Main {
        card.sel = Sel::All;
    }
    // Before the split the popover followed the card's emphasis and had popBars / popReset / popMeters.
    let mut pop = Look::new(Sel::All);
    pop.remaining = card.remaining;
    pop.reset = o.get("popReset").and_then(Value::as_bool).unwrap_or(true);
    pop.sel = if o.get("popMeters").and_then(Value::as_str) == Some("main") { Sel::Main } else { Sel::All };
    let mut bars = o.get("popBars").and_then(Value::as_bool).unwrap_or(true);
    let (mut updated, mut errors, mut compact, mut width) = (false, true, false, 220.0);
    if let Some(h) = o.get("hover").filter(|h| h.is_object()) {
        pop.read(h);
        bars = h.get("bars").and_then(Value::as_bool).unwrap_or(bars);
        updated = h.get("updated").and_then(Value::as_bool).unwrap_or(updated);
        errors = h.get("errors").and_then(Value::as_bool).unwrap_or(errors);
        compact = h.get("compact").and_then(Value::as_bool).unwrap_or(compact);
        width = h.get("width").and_then(Value::as_f64).unwrap_or(width).clamp(160.0, 400.0);
    }
    let sources = match o.get("sources").and_then(Value::as_array) {
        Some(a) => a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect(),
        None => vec!["claude_cli".into(), "codex_local".into()],
    };
    let format = match o.get("format").and_then(Value::as_str) {
        Some("bars") => Format::Bars,
        Some("compact") => Format::Compact,
        Some("minimal") => Format::Minimal,
        _ => Format::Rings,
    };
    Opts { sources, format, card, pop, bars, updated, errors, compact, width: width as f32 }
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
    /// When the data arrived (unix ms), for the popover's "updated" line.
    fetched: f64,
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
            self.fetched = now_ms();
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
        self.o.as_ref().map(|o| self.pop_view(o))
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
        let now = now_ms();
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
            let sh = |m: Option<&Meter>| m.map_or(-1.0, |m| c.shown(m.percent.unwrap()) as f32);
            let used = |m: Option<&Meter>| m.map_or(-1.0, |m| m.percent.unwrap() as f32);
            let tint = |m: Option<&Meter>| m.map_or(-1.0, |m| c.code(m.percent.unwrap(), &p.source));
            // The percentage text of a meter ("" when percentages are off or there is no meter).
            let pt = |m: Option<&Meter>| m.filter(|_| c.pct).map(|m| pct_text(c.shown(m.percent.unwrap()))).unwrap_or_default();
            let any = p.meters.iter().find_map(|m| m.resets);
            let r = if matches!(c.sel, Sel::Main | Sel::All) { any } else { a.and_then(|m| m.resets).or(any) };
            any_reset |= c.reset && r.is_some();
            let until = c.reset.then(|| r.map(|r| c.reset_text(r, now, es))).flatten();
            let val = match (a, p.meters.first()) {
                (Some(_), _) if !c.pct => String::new(),
                (Some(a), _) => pct_text(c.shown(a.percent.unwrap())),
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
        let t = |en: &'static str, es: &'static str| if self.es { es } else { en };
        let list = self.list(&l.hide);
        let now = now_ms();
        let mut it = Items::default();
        let mut y = 0.0f32;
        let (div, between) = if o.compact { (8.0, 5.0) } else { (12.0, 9.0) };
        // Per provider (a divider between them): logo + name, then each meter as label / % line,
        // bar and reset.
        for (k, p) in list.iter().enumerate() {
            if k > 0 {
                it.put(0, y + div, 1.0, "", "", 0.0, 0.0);
                y += div * 2.0 + 1.0;
            }
            let logo = if l.logo { logo_of(&p.source) } else { 0.0 };
            if l.names || logo > 0.0 {
                it.put(1, y, 18.0, if l.names { p.name } else { "" }, "", logo, 0.0);
                y += if o.compact { 22.0 } else { 26.0 };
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
                match m.percent {
                    Some(pc) => {
                        let sh = l.shown(pc);
                        it.put(4, y, 16.0, &label, &if l.pct { pct_text(sh) } else { String::new() }, 0.0, 0.0);
                        y += 16.0;
                        if o.bars {
                            it.put(5, y + 5.0, 5.0, "", "", sh as f32, l.code(pc, &p.source));
                            y += 10.0;
                        }
                    }
                    None => {
                        it.put(4, y, 16.0, &label, &amount(m, self.es), 0.0, 0.0);
                        y += 16.0;
                    }
                }
                if let Some(r) = m.resets.filter(|_| l.reset) {
                    let u = l.reset_text(r, now, self.es);
                    let line = match (l.abs, self.es) {
                        (false, true) => format!("Se renueva en {u}"),
                        (false, false) => format!("Resets in {u}"),
                        (true, true) => format!("Se renueva: {u}"),
                        (true, false) => format!("Resets: {u}"),
                    };
                    it.put(6, y + 4.0, 14.0, &line, "", 0.0, 0.0);
                    y += 18.0;
                }
            }
        }
        if o.updated && self.data.is_some() && !list.is_empty() {
            let m = ((now - self.fetched) / 60000.0).round();
            let line = if m < 1.0 {
                t("Updated just now", "Actualizado ahora").to_owned()
            } else if self.es {
                format!("Actualizado hace {}", until_text(now + (now - self.fetched), now))
            } else {
                format!("Updated {} ago", until_text(now + (now - self.fetched), now))
            };
            y += 10.0;
            it.put(3, y, 14.0, &line, "", 0.0, 0.0);
            y += 14.0;
        }
        if list.is_empty() {
            let msg = if o.sources.is_empty() { t("No providers: add one in settings", "Sin proveedores: añade uno en ajustes") } else { t("All providers are hidden", "Todos los proveedores están ocultos") };
            it.put(3, 0.0, 15.0, msg, "", 0.0, 0.0);
            y = 15.0;
        }
        let refs: Vec<&str> = it.s.iter().map(String::as_str).collect();
        let mut n = vec![(it.n.len() / 5) as f32];
        n.extend(&it.n);
        // ponytail: taller than 400 px is cut, not scrolled (Pop.svelte scrolls); needs ~10 meters.
        PopView { d: data(0.0, &refs, &n), w, h: y.clamp(1.0, 400.0) }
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

/// Offset of local time from UTC in ms (now's, so a DST change before the reset is ignored).
fn local_offset_ms() -> f64 {
    let (l, u) = unsafe { (GetLocalTime(), GetSystemTime()) };
    let mut m = (l.wHour as i32 - u.wHour as i32) * 60 + (l.wMinute as i32 - u.wMinute as i32);
    if m > 14 * 60 {
        m -= 1440;
    } else if m < -12 * 60 {
        m += 1440;
    }
    m as f64 * 60000.0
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
        id if id.contains("fable") => ("Week (Fable)", "Semana (Fable)"),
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
    fn opts_old_keys_and_defaults() {
        let d = parse(&serde_json::json!({}));
        assert_eq!((d.sources.len(), d.format, d.card.sel, d.pop.sel, d.bars, d.card.reset, d.pop.reset, d.width), (2, Format::Rings, Sel::All, Sel::All, true, true, true, 220.0));
        assert_eq!(parse(&serde_json::json!({"meters": "main"})).card.sel, Sel::All);
        // Old keys: the popover keeps following what they said, the card is untouched.
        let o = parse(&serde_json::json!({"emphasis": "remaining", "popBars": false, "popReset": false, "popMeters": "main", "showNames": false}));
        assert_eq!((o.pop.remaining, o.bars, o.pop.reset, o.pop.sel, o.card.names, o.pop.names), (true, false, false, Sel::Main, false, true));
        // New shape: the hover object wins and is independent; wrong types keep the default.
        let o = parse(&serde_json::json!({"emphasis": "remaining", "hide": ["cursor"], "meters": "second", "hover": {"emphasis": "used", "meters": "first", "bars": false, "hide": ["codex_local"], "warnAt": "x", "critAt": 120, "width": 9999}}));
        assert_eq!((o.card.remaining, o.pop.remaining, o.card.sel, o.pop.sel, o.bars), (true, false, Sel::Second, Sel::First, false));
        assert_eq!((o.card.hide, o.pop.hide, o.pop.warn, o.pop.crit, o.width), (vec!["cursor".to_string()], vec!["codex_local".to_string()], 60.0, 100.0, 400.0));
        assert_eq!(Look::new(Sel::Main).code(70.0, "x"), 0xf5b301 as f32);
        assert_eq!(clock_text(90_000_000.0, 0.0, 0.0, false), "Fri 01:00");
        assert_eq!(clock_text(3_600_000.0, 0.0, 3_600_000.0, false), "02:00");
    }

    #[test]
    fn formats() {
        assert_eq!((until_text(90.0 * 60000.0, 0.0), until_text(0.0, 5000.0), until_text(3000.0 * 60000.0, 0.0)), ("1 h 30 min".into(), "0 min".into(), "2 d 2 h".into()));
        assert_eq!((compact(1234.0, false), compact(2_000_000.0, false), compact(1500.0, true), compact(12.0, true)), ("1.2K".into(), "2M".into(), "1,5 mil".into(), "12".into()));
        assert_eq!((usd(1234.5, false), usd(1234.5, true), usd(12345.678, true), usd(0.0, false)), ("$1,234.50".into(), "1234,50 US$".into(), "12.345,68 US$".into(), "$0.00".into()));
        assert_eq!(pct_text(41.6), "42%");
    }
}
