//! P5 system widget (src/lib/widgets/system/): CPU, GPU, temperatures, memory, disk, network and
//! battery as rings, bars, text or sparklines; hover shows a grid of tiles with every number.
//! The card (opts) and the hover popover (opts.hover) are configured separately: each has its own
//! metric list and order, units, precision, thresholds and colors.
//! Samples come from core's shared sampler (`system_watch`, one every 2 s while anyone watches)
//! as `Event::System { to: "native/<id>" }`: no timer, no thread, no polling here. The sampler
//! always reads every group (gpu, temp, net, disk) while anyone watches, so the union of what the
//! card and the hover need is covered by the one subscription. The widget subscribes while `seen`
//! and unsubscribes when the docks hide (and in `Drop`); the sampler stops when nobody is left.
//! Everything (positions, texts, spark paths) is computed once per sample in `build`; the view
//! only draws, so nothing runs between samples.
use super::{PopView, WIn, Widget, data, text_w};
use crate::platform::Button;
use crate::ui::WData;
use lumbak_core::bus::Event;
use lumbak_core::settings::{Settings, WidgetInstance};
use lumbak_core::sources::system::{Sample, SystemStats, system_unwatch, system_watch};
use serde_json::Value;
use std::collections::VecDeque;
use std::fmt::Write;
use std::os::windows::process::CommandExt;
use windows::Win32::Globalization::GetUserDefaultLocaleName;

pub fn new(inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    let mut w = System::default();
    w.to = format!("native/{}", inst.id);
    Some(Box::new(w))
}

/// Everything the widget can show, in the default order (index.ts METRICS).
const METRICS: [&str; 10] = ["cpu", "cpuTemp", "ram", "gpu", "gpuTemp", "gpuMem", "disk", "diskSpace", "net", "battery"];
/// Hover bottom lines (index.ts FOOTER).
const FOOTER: [&str; 5] = ["gpuName", "uptime", "ram", "disk", "net"];
/// The v1 hover list (`cards`), before card and hover were separated.
const CARDS: [&str; 9] = ["cpu", "gpu", "ram", "gpuMem", "disk", "net", "battery", "gpuName", "uptime"];
const FORMATS: [&str; 4] = ["rings", "bars", "text", "graph"];
const SLOTS: usize = 60;
const NET_MIN: f64 = 256.0 * 1024.0;
const NI: usize = METRICS.len();
const NET: usize = 8;
/// History slots after the metrics: network upload and download + upload.
const H_UP: usize = NI;
const H_TOTAL: usize = NI + 1;

#[derive(Clone, Copy, PartialEq, Default, Debug)]
enum Format {
    #[default]
    Rings,
    Bars,
    Text,
    Graph,
}
impl Format {
    fn of(i: usize) -> Format {
        [Format::Rings, Format::Bars, Format::Text, Format::Graph][i.min(3)]
    }
    fn stacks(self) -> bool {
        matches!(self, Format::Bars | Format::Text)
    }
}

/// Colour codes the view maps to colours (mod.slint passes the accent): 0 accent, 1 amber, 2 red,
/// 3 green, 4 none, 8 + (rgb >> 1) a custom colour.
const ACCENT: f32 = 0.0;
const AMBER: f32 = 1.0;
const RED: f32 = 2.0;
const GREEN: f32 = 3.0;
const NONE: f32 = 4.0;
fn enc(rgb: u32) -> f32 {
    8.0 + (rgb >> 1) as f32
}
fn code(rgb: u32, def: u32, dc: f32) -> f32 {
    if rgb == def { dc } else { enc(rgb) }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Use,
    Temp,
    Bat,
    Net,
}
fn kind_of(k: usize) -> Kind {
    match METRICS[k] {
        "cpuTemp" | "gpuTemp" => Kind::Temp,
        "battery" => Kind::Bat,
        "net" => Kind::Net,
        _ => Kind::Use,
    }
}

/// Warning thresholds and colors (index.ts `Look`).
#[derive(Clone, Debug)]
struct Look {
    accent_only: bool,
    warn_use: f64,
    crit_use: f64,
    warn_temp: f64,
    crit_temp: f64,
    warn_bat: f64,
    crit_bat: f64,
    ok: Option<f32>,
    warn: f32,
    crit: f32,
}
impl Default for Look {
    fn default() -> Look {
        Look { accent_only: false, warn_use: 60.0, crit_use: 85.0, warn_temp: 70.0, crit_temp: 85.0, warn_bat: 30.0, crit_bat: 15.0, ok: None, warn: AMBER, crit: RED }
    }
}
impl Look {
    fn parse(o: &Value) -> Look {
        let d = Look::default();
        Look {
            accent_only: ge(o, "colors", &["auto", "accent"], 0) == 1,
            warn_use: gn(o, "warnUse", d.warn_use, 0.0, 100.0),
            crit_use: gn(o, "critUse", d.crit_use, 0.0, 100.0),
            warn_temp: gn(o, "warnTemp", d.warn_temp, 0.0, 200.0),
            crit_temp: gn(o, "critTemp", d.crit_temp, 0.0, 200.0),
            warn_bat: gn(o, "warnBat", d.warn_bat, 0.0, 100.0),
            crit_bat: gn(o, "critBat", d.crit_bat, 0.0, 100.0),
            ok: o.get("okColor").and_then(hex).map(enc),
            warn: o.get("warnColor").and_then(hex).map_or(AMBER, |c| code(c, 0xf5b301, AMBER)),
            crit: o.get("critColor").and_then(hex).map_or(RED, |c| code(c, 0xff5a5f, RED)),
        }
    }
    fn color(&self, kind: Kind, v: f64) -> f32 {
        let ok = if self.accent_only || matches!(kind, Kind::Use | Kind::Net) { self.ok.unwrap_or(ACCENT) } else { self.ok.unwrap_or(GREEN) };
        if self.accent_only || kind == Kind::Net {
            return ok;
        }
        match kind {
            Kind::Use if v >= self.crit_use => self.crit,
            Kind::Use if v >= self.warn_use => self.warn,
            Kind::Temp if v >= self.crit_temp => self.crit,
            Kind::Temp if v >= self.warn_temp => self.warn,
            Kind::Bat if v <= self.crit_bat => self.crit,
            Kind::Bat if v <= self.warn_bat => self.warn,
            _ => ok,
        }
    }
}

/// How numbers are written.
#[derive(Clone, Copy, Debug)]
struct Fmt {
    units: bool,
    fahrenheit: bool,
    bits: bool,
    prec: usize,
}
impl Default for Fmt {
    fn default() -> Fmt {
        Fmt { units: true, fahrenheit: false, bits: false, prec: 0 }
    }
}
impl Fmt {
    fn parse(o: &Value) -> Fmt {
        Fmt {
            units: gb_(o, "units", true),
            fahrenheit: ge(o, "tempUnit", &["c", "f"], 0) == 1,
            bits: ge(o, "netUnit", &["bytes", "bits"], 0) == 1,
            prec: o.get("precision").and_then(Value::as_u64).map_or(0, |p| p.min(1) as usize),
        }
    }
    fn num(&self, v: f64) -> String {
        format!("{:.*}", self.prec, v)
    }
    fn pct(&self, v: f64) -> String {
        format!("{}{}", self.num(v), if self.units { "%" } else { "" })
    }
    fn conv(&self, c: f64) -> f64 {
        if self.fahrenheit { c * 9.0 / 5.0 + 32.0 } else { c }
    }
    fn temp(&self, c: f64) -> String {
        format!("{}{}", self.num(self.conv(c)), if !self.units { "" } else if self.fahrenheit { "°F" } else { "°" })
    }
    fn rate(&self, b: f64) -> String {
        let (n, u) = rate_parts(b, self.bits);
        if self.units { format!("{n} {u}") } else { n }
    }
}

/// Card options (top level of `opts`).
#[derive(Clone, Debug)]
struct Card {
    show: Vec<usize>, // indexes into METRICS, in display order
    format: Format,
    styles: [Option<Format>; NI],
    labels: bool,
    fmt: Fmt,
    net_dir: usize, // 0 down, 1 up, 2 total
    spacing: f32,
    history: usize,
    look: Look,
}
impl Default for Card {
    fn default() -> Card {
        Card::parse(&Value::Null)
    }
}

/// Hover options (`opts.hover`).
#[derive(Clone, Debug)]
struct Hover {
    metrics: Vec<usize>,
    footer: Vec<usize>, // indexes into FOOTER
    style: usize,       // 0 bar, 1 graph, 2 number
    columns: usize,     // 0 = auto
    labels: bool,
    fmt: Fmt,
    history: usize,
    det_temp: bool,
    det_used: bool,
    det_disk: usize, // 0 pct, 1 free, 2 off
    det_net_up: bool,
    det_charging: bool,
    look: Look,
}
impl Default for Hover {
    fn default() -> Hover {
        Hover::parse(&Value::Null, &Value::Null, true)
    }
}

fn gb_(o: &Value, k: &str, d: bool) -> bool {
    o.get(k).and_then(Value::as_bool).unwrap_or(d)
}
fn gn(o: &Value, k: &str, d: f64, lo: f64, hi: f64) -> f64 {
    o.get(k).and_then(Value::as_f64).filter(|v| v.is_finite()).map_or(d, |v| v.clamp(lo, hi))
}
/// Index of the string option among `all`, or `d`.
fn ge(o: &Value, k: &str, all: &[&str], d: usize) -> usize {
    o.get(k).and_then(Value::as_str).and_then(|s| all.iter().position(|a| *a == s)).unwrap_or(d)
}
/// A list of names → indexes into `all`, without duplicates and unknown names, in the saved order.
fn glist(o: &Value, k: &str, all: &[&str]) -> Option<Vec<usize>> {
    let a = o.get(k)?.as_array()?;
    let mut out: Vec<usize> = Vec::new();
    for i in a.iter().filter_map(Value::as_str).filter_map(|s| all.iter().position(|x| *x == s)) {
        if !out.contains(&i) {
            out.push(i);
        }
    }
    Some(out)
}
fn hex(v: &Value) -> Option<u32> {
    let s = v.as_str()?.strip_prefix('#')?;
    if s.len() != 6 { None } else { u32::from_str_radix(s, 16).ok() }
}
fn history(o: &Value) -> usize {
    gn(o, "history", SLOTS as f64, 10.0, SLOTS as f64).round() as usize
}

impl Card {
    /// `fresh`: saved before card and hover were separated (no `hover` object yet).
    fn parse(o: &Value) -> Card {
        let fresh = !o.get("hover").is_some_and(Value::is_object);
        let first = ["cpu", "ram", "battery"];
        let mut show = glist(o, "show", &METRICS).unwrap_or_else(|| {
            // The first version had one switch per metric.
            let legacy = o.get("show").is_none() && first.iter().any(|k| o.get(*k).is_some());
            let l: Vec<&str> = if legacy { first.iter().copied().filter(|k| o.get(*k).and_then(Value::as_bool).unwrap_or(true)).collect() } else { vec!["cpu", "ram", "gpu", "battery"] };
            l.iter().filter_map(|k| METRICS.iter().position(|m| m == k)).collect()
        });
        // It used to be shown in METRICS order whatever the list said.
        if fresh {
            show.sort_unstable();
        }
        let mut styles = [None; NI];
        if let Some(st) = o.get("styles").filter(|v| v.is_object()) {
            for (i, m) in METRICS.iter().enumerate() {
                let f = ge(st, m, &FORMATS, 4);
                styles[i] = (f < 4).then(|| Format::of(f));
            }
        }
        Card {
            show,
            format: Format::of(ge(o, "format", &FORMATS, 0)),
            styles,
            labels: gb_(o, "labels", true),
            fmt: Fmt { prec: 0, ..Fmt::parse(o) },
            net_dir: ge(o, "netDir", &["down", "up", "total"], 0),
            spacing: [0.5, 1.0, 1.6][ge(o, "spacing", &["compact", "normal", "wide"], 1)],
            history: history(o),
            look: Look::parse(o),
        }
    }
    fn fmt_of(&self, k: usize) -> Format {
        self.styles[k].unwrap_or(self.format)
    }
}

impl Hover {
    fn parse(o: &Value, h: &Value, fresh: bool) -> Hover {
        let (mut metrics, mut footer) = (vec![0, 3, 2, 5, 6, 8, 9], vec![0, 1]);
        if fresh {
            // The v1 `cards` list: tiles and the two footer lines in one.
            if let Some(c) = glist(o, "cards", &CARDS) {
                metrics = c.iter().filter(|&&i| i < 7).filter_map(|&i| METRICS.iter().position(|m| *m == CARDS[i])).collect();
                footer = c.iter().filter(|&&i| i >= 7).map(|&i| i - 7).collect();
            }
        } else {
            metrics = glist(h, "metrics", &METRICS).unwrap_or(metrics);
            footer = glist(h, "footer", &FOOTER).unwrap_or(footer);
        }
        let style = if fresh { if o.get("cardStyle").and_then(Value::as_str) == Some("bar") { 0 } else { 1 } } else { [1, 0, 2][ge(h, "style", &["graph", "bar", "number"], 0)] };
        Hover {
            metrics,
            footer,
            style,
            columns: h.get("columns").and_then(Value::as_u64).map_or(0, |c| c.min(3) as usize),
            labels: gb_(h, "labels", true),
            fmt: Fmt::parse(h),
            history: history(h),
            det_temp: gb_(h, "detTemp", true),
            det_used: gb_(h, "detUsed", true),
            det_disk: ge(h, "detDisk", &["pct", "free", "off"], 0),
            det_net_up: gb_(h, "detNetUp", true),
            det_charging: gb_(h, "detCharging", true),
            look: Look::parse(h),
        }
    }
}

#[derive(Default)]
struct System {
    to: String,
    watching: bool,
    // Options.
    card: Card,
    hover: Hover,
    icon: f32,
    es: bool,
    // State.
    last: Option<SystemStats>,
    seq: Option<u64>,
    net_peak: f64,
    /// Per metric (the value 0–100; network: bytes/s down), then network up and down + up.
    hist: [VecDeque<f32>; NI + 2],
    view: Option<WData>,
}

/// One metric of a sample: `value` 0–100 for the ring / bar / graph, `raw` in %, °C or bytes/s (down).
struct Raw {
    value: f64,
    raw: f64,
}

fn ratio(a: Option<u64>, b: Option<u64>) -> Option<f64> {
    match (a, b) {
        (Some(a), Some(b)) if b > 0 => Some(a as f64 / b as f64 * 100.0),
        _ => None,
    }
}

/// bytes/s → ("820", "K"), ("3.2", "M"); bits: ("8.2", "Mb").
fn rate_parts(mut b: f64, bits: bool) -> (String, &'static str) {
    let u = if bits { ["b", "Kb", "Mb", "Gb"] } else { ["B", "K", "M", "G"] };
    let base = if bits { 1000.0 } else { 1024.0 };
    if bits {
        b *= 8.0;
    }
    let mut i = 0;
    while b >= 1000.0 && i < 3 {
        b /= base;
        i += 1;
    }
    (if b < 10.0 && i > 0 { format!("{b:.1}") } else { format!("{}", b.round()) }, u[i])
}

fn uptime(sec: u64) -> String {
    let (d, h, m) = (sec / 86400, sec % 86400 / 3600, sec % 3600 / 60);
    if d > 0 { format!("{d} d {h} h") } else if h > 0 { format!("{h} h {m} min") } else { format!("{m} min") }
}

fn gb(b: u64) -> String {
    format!("{:.1}", b as f64 / 1024f64.powi(3))
}

/// An item of the card, ready to lay out.
struct Item {
    k: usize,
    fmt: Format,
    label: String,
    text: String,
    ring: String,
    value: f64,
    color: f32,
    hist: usize,
}

/// A tile of the hover.
struct Tile {
    k: usize,
    label: String,
    note: Option<(String, f32)>,
    value: String,
    unit: String,
    bar: f64,
    color: f32,
}

impl System {
    fn raw(&self, k: usize, s: &SystemStats) -> Option<Raw> {
        let p = |v: Option<f64>| v.map(|v| Raw { value: v, raw: v });
        match METRICS[k] {
            "cpu" => p(Some(s.cpu)),
            "ram" => p(ratio(Some(s.ram_used), Some(s.ram_total))),
            "gpu" => p(s.gpu),
            "gpuMem" => p(ratio(s.gpu_mem_used, s.gpu_mem_total)),
            "gpuTemp" => p(s.gpu_temp),
            "cpuTemp" => p(s.cpu_temp),
            "disk" => p(s.disk),
            "diskSpace" => p(ratio(s.disk_used, s.disk_total)),
            "battery" => p(s.battery),
            "net" => s.net_down.map(|d| Raw { value: (d + s.net_up.unwrap_or(0.0)) / self.net_peak * 100.0, raw: d }),
            _ => None,
        }
    }

    fn short(&self, key: &str) -> &'static str {
        match key {
            "cpu" => "CPU",
            "cpuTemp" => "CPU°",
            "ram" => "RAM",
            "gpu" => "GPU",
            "gpuTemp" => "GPU°",
            "gpuMem" => "VRAM",
            "disk" if self.es => "DISCO",
            "disk" => "DISK",
            "diskSpace" => "C:",
            "net" if self.es => "RED",
            "net" => "NET",
            _ => "BAT",
        }
    }

    fn arrow(&self) -> &'static str {
        ["↓", "↑", "↕"][self.card.net_dir]
    }

    /// Fold one sample into the history (replayed samples take the same path as live ones).
    fn take(&mut self, x: Sample) {
        if self.seq.is_some_and(|q| x.seq <= q) {
            return;
        }
        self.seq = Some(x.seq);
        let s = x.stats;
        self.net_peak = (self.net_peak * 0.97).max(s.net_down.unwrap_or(0.0) + s.net_up.unwrap_or(0.0)).max(NET_MIN);
        let put = |h: &mut VecDeque<f32>, v: f64| {
            if h.len() == SLOTS {
                h.pop_front();
            }
            h.push_back(v as f32);
        };
        for k in 0..NI {
            if let Some(m) = self.raw(k, &s) {
                let mut h = std::mem::take(&mut self.hist[k]);
                put(&mut h, if k == NET { m.raw } else { m.value });
                self.hist[k] = h;
            }
        }
        if let Some(d) = s.net_down {
            let u = s.net_up.unwrap_or(0.0);
            put(&mut self.hist[H_UP], u);
            put(&mut self.hist[H_TOTAL], d + u);
        }
        self.last = Some(s);
    }

    fn peak(&self, h: usize) -> f64 {
        if matches!(h, NET | H_UP | H_TOTAL) { self.hist[h].iter().fold(NET_MIN, |a, &v| a.max(v as f64)) } else { 100.0 }
    }

    /// The last `n` samples of a history.
    fn tail(&self, h: usize, n: usize) -> Vec<f32> {
        let d = &self.hist[h];
        d.iter().skip(d.len().saturating_sub(n)).copied().collect()
    }

    fn watch(&mut self) {
        if !self.watching {
            self.watching = true;
            self.seq = None;
            self.net_peak = NET_MIN;
            self.hist.iter_mut().for_each(VecDeque::clear);
            for x in system_watch(&self.to, 0) {
                self.take(x);
            }
        }
    }

    fn unwatch(&mut self) {
        if std::mem::take(&mut self.watching) {
            system_unwatch(&self.to, 0);
        }
    }

    /// The text of a card item for a number (`ring`: the shorter one inside a ring).
    fn card_text(&self, k: usize, num: f64) -> (String, String) {
        let f = &self.card.fmt;
        match kind_of(k) {
            Kind::Net => (format!("{}{}", self.arrow(), f.rate(num)), f.rate(num)),
            Kind::Temp => (f.temp(num), format!("{}", f.conv(num).round())),
            _ => (f.pct(num), format!("{}", num.round())),
        }
    }

    fn items(&self) -> Vec<Item> {
        let c = &self.card;
        let mut out = Vec::new();
        for &k in &c.show {
            let label = if c.labels { self.short(METRICS[k]).to_string() } else { String::new() };
            let (num, value, color, hist) = match &self.last {
                // Before the first sample: empty cells.
                None => (0.0, 0.0, NONE, k),
                Some(s) => {
                    let Some(m) = self.raw(k, s) else { continue };
                    if k == NET {
                        let (d, u) = (s.net_down.unwrap_or(0.0), s.net_up.unwrap_or(0.0));
                        let (n, h) = [(d, NET), (u, H_UP), (d + u, H_TOTAL)][c.net_dir];
                        (n, m.value, c.look.color(Kind::Net, 0.0), h)
                    } else {
                        (m.raw, m.value, c.look.color(kind_of(k), m.raw), k)
                    }
                }
            };
            let (text, ring) = self.card_text(k, num);
            out.push(Item { k, fmt: c.fmt_of(k), label, text, ring, value, color, hist });
        }
        out
    }

    fn build(&mut self) {
        let items = self.items();
        if items.is_empty() {
            self.view = Some(data(0.0, &[], &[]));
            return;
        }
        let c = self.card.clone();
        let i = self.icon;
        let fs = (i * 0.32).clamp(10.0, 12.0);
        let sp = c.spacing;
        let ring = (i * 0.78).round();
        let (lf, cf) = (fs * 0.75, fs * 0.85);
        let (lblw, barw) = (fs * 2.9, (i * 1.2).round());
        let (sw, sh) = ((i * 1.5).round(), (i * 0.5).round());
        let rowh = fs * 1.15;
        let (gap, colgap, rowgap) = (i * 0.3 * sp, 12.0 * sp, 2.0 * sp);
        let mut ss: Vec<String> = Vec::with_capacity(items.len() * 4);
        let mut ns: Vec<f32> = Vec::with_capacity(items.len() * 9);
        let mut x = 4.0f32;
        let mut first = true;
        let mut idx = 0;
        while idx < items.len() {
            if items[idx].fmt.stacks() {
                // A run of bars / text items: columns of up to 3 rows.
                let mut j = idx;
                while j < items.len() && items[j].fmt.stacks() {
                    j += 1;
                }
                let rows = (j - idx).min(3);
                let bh = rows as f32 * rowh + (rows - 1) as f32 * rowgap;
                for a in (idx..j).step_by(rows) {
                    if !first {
                        x += if a > idx { colgap } else { gap };
                    }
                    first = false;
                    let mut col_w = 0.0f32;
                    for (r, it) in items[a..(a + rows).min(j)].iter().enumerate() {
                        let has = !it.label.is_empty();
                        let (w, la, lb) = if it.fmt == Format::Bars {
                            let vw = (fs * 3.4).max(text_w(&it.text, fs, 400));
                            let lw = if has { lblw } else { 0.0 };
                            (lw + if has { 6.0 } else { 0.0 } + barw + 6.0 + vw, lw, vw)
                        } else {
                            let lw = if has { text_w(&it.label, fs, 400) } else { 0.0 };
                            (lw + if has { fs * 0.28 } else { 0.0 } + text_w(&it.text, fs, 400), lw, 0.0)
                        };
                        col_w = col_w.max(w);
                        ss.extend([it.label.clone(), it.text.clone(), String::new(), String::new()]);
                        ns.extend([it.value as f32, it.color, x, w, la, lb, it.fmt as u8 as f32, r as f32 * (rowh + rowgap), bh]);
                    }
                    x += col_w;
                }
                idx = j;
            } else {
                let it = &items[idx];
                if !first {
                    x += gap;
                }
                first = false;
                let has = !it.label.is_empty();
                if it.fmt == Format::Rings {
                    let net = kind_of(it.k) == Kind::Net;
                    let inner_px = if net { (i * 0.19).clamp(7.0, 10.0) } else { (i * 0.26).clamp(9.0, 12.0) };
                    let w = ring.max(text_w(&it.label, lf, 400)).max(if net { text_w(&it.ring, inner_px, 600) } else { 0.0 });
                    ss.extend([it.label.clone(), it.ring.clone(), String::new(), String::new()]);
                    ns.extend([it.value as f32, it.color, x, w, inner_px, 0.0, 0.0, 0.0, ring + if has { 1.0 + lf * 1.15 } else { 0.0 }]);
                    x += w;
                } else {
                    let w = sw.max(if has { text_w(&it.label, cf, 400) + 6.0 } else { 0.0 } + text_w(&it.text, cf, 400));
                    let (line, fill, dot) = spark(&self.tail(it.hist, c.history), self.peak(it.hist), sw, sh, c.history);
                    ss.extend([it.label.clone(), it.text.clone(), line, fill]);
                    ns.extend([it.value as f32, it.color, x, w, sw, dot, 3.0, 0.0, cf * 1.15 + 1.0 + sh]);
                    x += w;
                }
                idx += 1;
            }
        }
        let mut hn = vec![0.0f32; 10];
        hn[1] = items.len() as f32;
        hn[2] = ring;
        hn[3] = fs;
        hn[4] = self.last.is_none() as u8 as f32;
        hn[7] = barw;
        hn[8] = sh;
        hn[9] = cf;
        hn.extend(ns);
        let refs: Vec<&str> = ss.iter().map(String::as_str).collect();
        self.view = Some(data(x + 4.0, &refs, &hn));
    }

    fn tiles(&self, s: &SystemStats) -> Vec<Tile> {
        let h = &self.hover;
        let f = &h.fmt;
        let mut out = Vec::new();
        for &k in &h.metrics {
            let Some(m) = self.raw(k, s) else { continue };
            let kind = kind_of(k);
            let mut t = Tile {
                k,
                label: if h.labels { self.short(METRICS[k]).to_string() } else { String::new() },
                note: None,
                value: f.num(m.raw),
                unit: if f.units { "%".into() } else { String::new() },
                bar: m.value,
                color: h.look.color(kind, m.raw),
            };
            let temp_note = |c: Option<f64>| c.filter(|_| h.det_temp).map(|c| (f.temp(c), h.look.color(Kind::Temp, c)));
            let used = |u: Option<u64>, tot: Option<u64>| match (u, tot) {
                (Some(u), Some(tot)) if tot > 0 && h.det_used => Some((format!("{}/{} GB", gb(u), gb(tot)), NONE)),
                _ => None,
            };
            match METRICS[k] {
                "cpuTemp" | "gpuTemp" => {
                    t.value = f.num(f.conv(m.raw));
                    t.unit = if f.units { if f.fahrenheit { "°F" } else { "°C" }.into() } else { String::new() };
                }
                "cpu" => t.note = temp_note(s.cpu_temp),
                "gpu" => t.note = temp_note(s.gpu_temp),
                "ram" => t.note = used(Some(s.ram_used), Some(s.ram_total)),
                "gpuMem" => t.note = used(s.gpu_mem_used, s.gpu_mem_total),
                "diskSpace" => t.note = used(s.disk_used, s.disk_total),
                "disk" => {
                    t.note = match (h.det_disk, ratio(s.disk_used, s.disk_total), s.disk_used, s.disk_total) {
                        (0, Some(c), _, _) => Some((format!("C: {}%", c.round()), NONE)),
                        (1, _, Some(u), Some(tot)) if tot > 0 => Some((format!("{} GB {}", gb(tot.saturating_sub(u)), if self.es { "libres" } else { "free" }), NONE)),
                        _ => None,
                    }
                }
                "net" => {
                    let (n, u) = rate_parts(m.raw, f.bits);
                    t.value = format!("↓{n}");
                    t.unit = if f.units { format!("{u}/s") } else { String::new() };
                    if h.det_net_up {
                        t.note = Some((format!("↑{}", f.rate(s.net_up.unwrap_or(0.0))), NONE));
                    }
                }
                "battery" if s.charging && h.det_charging => t.note = Some(("⚡".into(), NONE)),
                _ => {}
            }
            out.push(t);
        }
        out
    }

    /// Bottom lines: two texts per line, the first left and the second right.
    fn lines(&self, s: &SystemStats) -> Vec<(String, String)> {
        let f = &self.hover.fmt;
        let es = self.es;
        let txt: Vec<String> = self
            .hover
            .footer
            .iter()
            .filter_map(|&k| match FOOTER[k] {
                "gpuName" => s.gpu_name.clone(),
                "uptime" => Some(format!("{} {}", if es { "Encendido" } else { "Up" }, uptime(s.uptime))),
                "ram" => Some(format!("RAM {}/{} GB", gb(s.ram_used), gb(s.ram_total))),
                "disk" => match (s.disk_used, s.disk_total) {
                    (Some(u), Some(t)) if t > 0 => Some(format!("C: {} GB {}", gb(t.saturating_sub(u)), if es { "libres" } else { "free" })),
                    _ => None,
                },
                _ => s.net_down.map(|d| format!("↓{}  ↑{}", f.rate(d), f.rate(s.net_up.unwrap_or(0.0)))),
            })
            .collect();
        txt.chunks(2).map(|c| (c[0].clone(), c.get(1).cloned().unwrap_or_default())).collect()
    }
}

/// Spark.svelte's area chart in px: (line path, fill path, y of the newest point). Newest sample at
/// the right edge, a short history fills less of the width (`slots` samples fill all of it); 1 px of
/// headroom top and bottom.
fn spark(h: &[f32], max: f64, w: f32, ht: f32, slots: usize) -> (String, String, f32) {
    if h.len() < 2 {
        return (String::new(), String::new(), if h.is_empty() { -1.0 } else { ht / 2.0 });
    }
    let step = 100.0 / (slots.max(2) - 1) as f32;
    let first = 100.0 - (h.len() - 1) as f32 * step;
    let pt = |i: usize, v: f32| (first + i as f32 * step, 29.0 - (v as f64 / max.max(1e-9)).clamp(0.0, 1.0) as f32 * 28.0);
    let (kx, ky) = (w / 100.0, ht / 30.0);
    let mut line = String::with_capacity(h.len() * 40);
    let mut prev = (0.0, 0.0);
    for (i, &v) in h.iter().enumerate() {
        let (x, y) = pt(i, v);
        if i == 0 {
            _ = write!(line, "M{:.1} {:.1}", x * kx, y * ky);
        } else {
            let mx = (prev.0 + x) / 2.0 * kx;
            _ = write!(line, "C{mx:.1} {:.1} {mx:.1} {:.1} {:.1} {:.1}", prev.1 * ky, y * ky, x * kx, y * ky);
        }
        prev = (x, y);
    }
    let fill = format!("{line}L{:.1} {ht:.1}L{:.1} {ht:.1}Z", w, first * kx);
    (line, fill, prev.1 * ky)
}

impl System {
    fn parse(&mut self, inst: &WidgetInstance, s: &Settings) {
        // `migrate`: the saved options over the defaults, key by key.
        let o = &inst.opts;
        self.card = Card::parse(o);
        let fresh = !o.get("hover").is_some_and(Value::is_object);
        self.hover = Hover::parse(o, o.get("hover").unwrap_or(&Value::Null), fresh);
        self.icon = super::scale(s);
        self.es = match s.lang.as_str() {
            "es" => true,
            "en" => false,
            _ => {
                let mut buf = [0u16; 85];
                let n = unsafe { GetUserDefaultLocaleName(&mut buf) }.max(1) as usize - 1;
                String::from_utf16_lossy(&buf[..n]).to_lowercase().starts_with("es")
            }
        };
    }
}

impl Widget for System {
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        self.parse(inst, s);
        self.build();
    }

    fn view(&self) -> WData {
        self.view.clone().unwrap_or_else(|| data(0.0, &[], &[]))
    }

    fn on_event(&mut self, ev: &Event) -> bool {
        match ev {
            Event::System { to, sample } if self.watching && *to == self.to => {
                let before = self.seq;
                self.take(sample.clone());
                if self.seq == before {
                    return false;
                }
                self.build();
                true
            }
            _ => false,
        }
    }

    fn input(&mut self, ev: WIn) -> bool {
        if let WIn::Up(Button::Left, ..) = ev {
            // Through `start` (ShellExecute): taskmgr asks for elevation, which a plain spawn can't do.
            _ = std::process::Command::new("cmd").args(["/C", "start", "", "taskmgr"]).creation_flags(0x0800_0000).spawn();
        }
        false
    }

    fn seen(&mut self, on: bool) {
        if on {
            self.watch();
            self.build();
        } else {
            self.unwatch();
        }
    }

    fn pop(&self) -> Option<PopView> {
        let h = &self.hover;
        if h.metrics.is_empty() && h.footer.is_empty() {
            return None;
        }
        let Some(s) = &self.last else {
            let d = data(0.0, &["", "", "", if self.es { "Cargando…" } else { "Loading…" }], &[0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
            return Some(PopView { d, w: 292.0, h: 13.0 });
        };
        let tiles = self.tiles(s);
        let lines = self.lines(s);
        let graph = h.style == 1;
        let cols = if h.columns > 0 { h.columns } else if graph { 2 } else { 3 }.min(tiles.len()).max(1);
        // Tile width per column count; the CSS width adds the popover's padding and border (13 px per side).
        let tw0 = if graph { [190.0, 144.0, 144.0][cols.min(3) - 1] } else { [150.0, 99.0, 280.0 / 3.0][cols.min(3) - 1] };
        let w = if tiles.is_empty() { if graph { 294.0 } else { 204.0 } } else { (tw0 * cols as f32 + 6.0 * (cols - 1) as f32).round() };
        let tw = ((w - 6.0 * (cols - 1) as f32) / cols as f32).floor();
        let th = [52.0, 79.0, 42.0][h.style];
        let rows = tiles.len().div_ceil(cols);
        let mut ss: Vec<String> = Vec::with_capacity(2 + tiles.len() * 6 + lines.len() * 2);
        let mut ns: Vec<f32> = vec![h.style as f32, cols as f32, tw, th, tiles.len() as f32, tw - 3.0, lines.len() as f32, 0.0];
        ss.extend([String::new(), String::new()]);
        for t in &tiles {
            let (line, fill, dot) = if graph { spark(&self.tail(t.k, h.history), self.peak(t.k), tw - 3.0, 34.0, h.history) } else { (String::new(), String::new(), -1.0) };
            let (note, nc) = t.note.clone().unwrap_or_default();
            ss.extend([t.label.clone(), note, t.value.clone(), t.unit.clone(), line, fill]);
            ns.extend([t.bar as f32, t.color, if t.note.is_some() { nc } else { NONE }, dot]);
        }
        for (l, r) in &lines {
            ss.extend([l.clone(), r.clone()]);
        }
        let mut height = if rows > 0 { rows as f32 * th + (rows - 1) as f32 * 6.0 } else { 0.0 };
        if !lines.is_empty() {
            height += if rows > 0 { 8.0 } else { 0.0 } + lines.len() as f32 * 13.0 + (lines.len() - 1) as f32 * 3.0;
        }
        Some(PopView { d: data(0.0, &ss.iter().map(String::as_str).collect::<Vec<_>>(), &ns), w, h: height })
    }
}

impl Drop for System {
    fn drop(&mut self) {
        self.unwatch();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        let f = Fmt::default();
        assert_eq!(f.rate(820.0), "820 B");
        assert_eq!(f.rate(3.2 * 1024.0 * 1024.0), "3.2 M");
        assert_eq!(f.rate(900.0 * 1024.0), "900 K");
        assert_eq!(f.rate(1000.0), "1.0 K"); // 1000 B → 0.98 K
        assert_eq!(Fmt { bits: true, ..f }.rate(1000.0), "8.0 Kb");
        assert_eq!((f.pct(12.4), f.temp(70.4)), ("12%".into(), "70°".into()));
        let g = Fmt { units: false, fahrenheit: true, prec: 1, ..f };
        assert_eq!((g.pct(12.34), g.temp(100.0)), ("12.3".into(), "212.0".into()));
        assert_eq!(uptime(90_000), "1 d 1 h");
        assert_eq!(uptime(3700), "1 h 1 min");
        assert_eq!(uptime(600), "10 min");
    }

    #[test]
    fn colors() {
        let l = Look::default();
        assert_eq!((l.color(Kind::Use, 59.0), l.color(Kind::Use, 60.0), l.color(Kind::Use, 90.0)), (ACCENT, AMBER, RED));
        assert_eq!((l.color(Kind::Temp, 50.0), l.color(Kind::Temp, 70.0), l.color(Kind::Temp, 85.0)), (GREEN, AMBER, RED));
        assert_eq!((l.color(Kind::Bat, 80.0), l.color(Kind::Bat, 30.0), l.color(Kind::Bat, 15.0)), (GREEN, AMBER, RED));
        let o = serde_json::json!({ "colors": "accent", "warnUse": 10, "okColor": "#102030", "critColor": "#ff5a5f", "warnColor": "bad" });
        let m = Look::parse(&o);
        assert!(m.accent_only && m.warn_use == 10.0 && m.warn == AMBER && m.crit == RED);
        assert_eq!(m.color(Kind::Temp, 99.0), enc(0x102030));
        assert_eq!(Look::parse(&serde_json::json!({ "critColor": "#123456" })).crit, enc(0x123456));
    }

    #[test]
    fn spark_shape() {
        let (l, f, dot) = spark(&[], 100.0, 36.0, 12.0, SLOTS);
        assert!(l.is_empty() && f.is_empty() && dot < 0.0);
        let h: Vec<f32> = (0..SLOTS).map(|i| if i == SLOTS - 1 { 100.0 } else { 0.0 }).collect();
        let (l, f, dot) = spark(&h, 100.0, 100.0, 30.0, SLOTS);
        assert!(l.starts_with("M0.0 29.0") && l.matches('C').count() == SLOTS - 1);
        assert!(f.ends_with("L100.0 30.0L0.0 30.0Z"));
        assert!((dot - 1.0).abs() < 1e-3); // full scale: 1 px from the top
        // A shorter window (10 samples) fills the whole width too.
        let (l, _, _) = spark(&h[SLOTS - 10..], 100.0, 100.0, 30.0, 10);
        assert!(l.starts_with("M0.0 29.0"));
    }

    fn parsed(o: Value) -> System {
        let inst = WidgetInstance { id: "a".into(), kind: "system".into(), place: lumbak_core::settings::Place::Dock, group: None, opts: o };
        let mut w = System::default();
        w.parse(&inst, &Settings::default());
        w
    }
    fn names(l: &[usize], all: &[&str]) -> Vec<String> {
        l.iter().map(|&i| all[i].to_string()).collect()
    }

    #[test]
    fn opts() {
        // Defaults: today's look.
        let w = parsed(serde_json::json!({}));
        assert_eq!(names(&w.card.show, &METRICS), ["cpu", "ram", "gpu", "battery"]);
        assert!(w.card.format == Format::Rings && w.card.labels && w.card.fmt.units && w.card.history == SLOTS);
        assert_eq!(names(&w.hover.metrics, &METRICS), ["cpu", "gpu", "ram", "gpuMem", "disk", "net", "battery"]);
        assert_eq!(names(&w.hover.footer, &FOOTER), ["gpuName", "uptime"]);
        assert!(w.hover.style == 1 && w.hover.det_temp && w.hover.det_disk == 0);

        // Saved with the old keys: cards / cardStyle become hover, `show` keeps the METRICS order.
        let w = parsed(serde_json::json!({ "show": ["net", "cpu", "nope"], "format": "bars", "cards": ["gpu", "uptime"], "cardStyle": "bar" }));
        assert_eq!(names(&w.card.show, &METRICS), ["cpu", "net"]);
        assert_eq!(w.card.format, Format::Bars);
        assert_eq!(names(&w.hover.metrics, &METRICS), ["gpu"]);
        assert_eq!(names(&w.hover.footer, &FOOTER), ["uptime"]);
        assert_eq!(w.hover.style, 0);
        let w = parsed(serde_json::json!({ "cards": [] }));
        assert!(w.hover.metrics.is_empty() && w.hover.footer.is_empty() && w.pop().is_none());

        // The first version's switches.
        let w = parsed(serde_json::json!({ "cpu": false }));
        assert_eq!(names(&w.card.show, &METRICS), ["ram", "battery"]);

        // New schema: the saved order is kept; each side is independent.
        let w = parsed(serde_json::json!({
            "show": ["net", "cpu"], "format": "text", "styles": { "cpu": "graph", "net": "nope" }, "labels": false,
            "units": false, "tempUnit": "f", "netDir": "total", "spacing": "compact", "history": 5,
            "hover": { "metrics": ["battery", "ram"], "footer": [], "style": "number", "columns": 2, "precision": 1,
                       "history": 20, "detDisk": "free", "detNetUp": false, "labels": "no" }
        }));
        assert_eq!(names(&w.card.show, &METRICS), ["net", "cpu"]);
        assert!(w.card.format == Format::Text && w.card.styles[0] == Some(Format::Graph) && w.card.styles[NET].is_none());
        assert!(!w.card.labels && !w.card.fmt.units && w.card.fmt.fahrenheit && w.card.net_dir == 2 && w.card.spacing == 0.5);
        assert_eq!(w.card.history, 10); // clamped
        assert_eq!(names(&w.hover.metrics, &METRICS), ["battery", "ram"]);
        assert!(w.hover.footer.is_empty() && w.hover.style == 2 && w.hover.columns == 2 && w.hover.fmt.prec == 1);
        assert!(w.hover.fmt.units && !w.hover.fmt.fahrenheit); // hover keeps its own units
        assert!(w.hover.labels && w.hover.history == 20 && w.hover.det_disk == 1 && !w.hover.det_net_up);

        // Wrong types: defaults.
        let w = parsed(serde_json::json!({ "show": 3, "format": 7, "labels": "x", "hover": { "metrics": 1, "style": 4 } }));
        assert_eq!(names(&w.card.show, &METRICS), ["cpu", "ram", "gpu", "battery"]);
        assert!(w.card.format == Format::Rings && w.card.labels);
        assert_eq!(w.hover.metrics.len(), 7);
        assert_eq!(w.hover.style, 1);
    }

    #[test]
    fn samples() {
        let mut w = System::default();
        // Samples are deduplicated by seq (history replay vs live) and the history is bounded.
        w.net_peak = NET_MIN;
        for q in [0, 1, 1, 0, 2] {
            w.take(Sample { seq: q, stats: SystemStats { cpu: 10.0 + q as f64, ..Default::default() } });
        }
        assert_eq!(w.hist[0].iter().copied().collect::<Vec<_>>(), vec![10.0, 11.0, 12.0]);
        assert_eq!(w.tail(0, 2), vec![11.0, 12.0]);
    }
}
