//! P5 system widget (src/lib/widgets/system/): CPU, GPU, temperatures, memory, disk, network and
//! battery as rings, bars, text or sparklines; hover shows a grid of tiles with every number.
//! Samples come from core's shared sampler (`system_watch`, one every 2 s while anyone watches)
//! as `Event::System { to: "native/<id>" }`: no timer, no thread, no polling here. The widget
//! subscribes while `seen` and unsubscribes when the docks hide (and in `Drop`); the sampler
//! stops when nobody is left. Everything (positions, texts, spark paths) is computed once per
//! sample in `build`; the view only draws, so nothing runs between samples.
use super::{PopView, Widget, data, text_w};
use crate::ui::WData;
use lumbak_core::bus::Event;
use lumbak_core::settings::{Settings, WidgetInstance};
use lumbak_core::system::{Sample, SystemStats, system_unwatch, system_watch};
use serde_json::Value;
use std::collections::VecDeque;
use std::fmt::Write;
use windows::Win32::Globalization::GetUserDefaultLocaleName;

pub fn new(inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    let mut w = System::default();
    w.to = format!("native/{}", inst.id);
    Some(Box::new(w))
}

/// Everything the dock can show, in display order (index.ts METRICS).
const METRICS: [&str; 10] = ["cpu", "cpuTemp", "ram", "gpu", "gpuTemp", "gpuMem", "disk", "diskSpace", "net", "battery"];
/// Hover cards, in display order (index.ts CARDS).
const CARDS: [&str; 9] = ["cpu", "gpu", "ram", "gpuMem", "disk", "net", "battery", "gpuName", "uptime"];
const SLOTS: usize = 60;
const NET_MIN: f64 = 256.0 * 1024.0;

#[derive(Clone, Copy, PartialEq, Default)]
enum Format {
    #[default]
    Rings,
    Bars,
    Text,
    Graph,
}

/// Colour codes the view maps to colours (mod.slint passes the accent): 0 accent, 1 amber, 2 red,
/// 3 green, 4 none.
const ACCENT: f32 = 0.0;
const AMBER: f32 = 1.0;
const RED: f32 = 2.0;
const GREEN: f32 = 3.0;
const NONE: f32 = 4.0;

#[derive(Default)]
struct System {
    to: String,
    watching: bool,
    // Options.
    show: Vec<usize>, // indexes into METRICS
    format: Format,
    cards: Vec<&'static str>,
    graph_cards: bool,
    icon: f32,
    es: bool,
    // State.
    last: Option<SystemStats>,
    seq: Option<u64>,
    net_peak: f64,
    hist: [VecDeque<f32>; METRICS.len()],
    view: Option<WData>,
}

/// One metric of a sample: 0–100 for the ring / bar, `num` for text and history, colour.
struct Metric {
    value: f64,
    num: f64,
    color: f32,
}

fn pct_color(p: f64) -> f32 {
    if p >= 85.0 { RED } else if p >= 60.0 { AMBER } else { ACCENT }
}
fn temp_color(c: f64) -> f32 {
    if c >= 85.0 { RED } else if c >= 70.0 { AMBER } else { GREEN }
}
fn bat_color(p: f64) -> f32 {
    if p <= 15.0 { RED } else if p <= 30.0 { AMBER } else { GREEN }
}
fn ratio(a: Option<u64>, b: Option<u64>) -> Option<f64> {
    match (a, b) {
        (Some(a), Some(b)) if b > 0 => Some(a as f64 / b as f64 * 100.0),
        _ => None,
    }
}

/// bytes/s → "820 K", "3.2 M".
fn rate(mut b: f64) -> String {
    let mut i = 0;
    while b >= 1000.0 && i < 3 {
        b /= 1024.0;
        i += 1;
    }
    let u = ["B", "K", "M", "G"][i];
    if b < 10.0 && i > 0 { format!("{b:.1} {u}") } else { format!("{} {u}", b.round()) }
}

fn uptime(sec: u64) -> String {
    let (d, h, m) = (sec / 86400, sec % 86400 / 3600, sec % 3600 / 60);
    if d > 0 { format!("{d} d {h} h") } else if h > 0 { format!("{h} h {m} min") } else { format!("{m} min") }
}

fn gb(b: u64) -> String {
    format!("{:.1}", b as f64 / 1024f64.powi(3))
}

impl System {
    fn metric(&self, k: usize, s: &SystemStats) -> Option<Metric> {
        let p = |v: Option<f64>| v.map(|v| Metric { value: v, num: v, color: pct_color(v) });
        let temp = |v: Option<f64>| v.map(|v| Metric { value: v, num: v, color: temp_color(v) });
        match METRICS[k] {
            "cpu" => p(Some(s.cpu)),
            "ram" => p(ratio(Some(s.ram_used), Some(s.ram_total))),
            "gpu" => p(s.gpu),
            "gpuMem" => p(ratio(s.gpu_mem_used, s.gpu_mem_total)),
            "gpuTemp" => temp(s.gpu_temp),
            "cpuTemp" => temp(s.cpu_temp),
            "disk" => p(s.disk),
            "diskSpace" => p(ratio(s.disk_used, s.disk_total)),
            "battery" => s.battery.map(|v| Metric { value: v, num: v, color: bat_color(v) }),
            "net" => s.net_down.map(|d| Metric { value: (d + s.net_up.unwrap_or(0.0)) / self.net_peak * 100.0, num: d, color: ACCENT }),
            _ => None,
        }
    }

    fn text(&self, k: usize, num: f64) -> String {
        match METRICS[k] {
            "cpuTemp" | "gpuTemp" => format!("{}°", num.round()),
            "net" => format!("↓{}", rate(num)),
            _ => format!("{}%", num.round()),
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

    /// Fold one sample into the history (replayed samples take the same path as live ones).
    fn take(&mut self, x: Sample) {
        if self.seq.is_some_and(|q| x.seq <= q) {
            return;
        }
        self.seq = Some(x.seq);
        let s = x.stats;
        self.net_peak = (self.net_peak * 0.97).max(s.net_down.unwrap_or(0.0) + s.net_up.unwrap_or(0.0)).max(NET_MIN);
        for k in 0..METRICS.len() {
            if let Some(m) = self.metric(k, &s) {
                let h = &mut self.hist[k];
                if h.len() == SLOTS {
                    h.pop_front();
                }
                h.push_back(if METRICS[k] == "net" { m.num } else { m.value } as f32);
            }
        }
        self.last = Some(s);
    }

    fn peak(&self, key: &str) -> f64 {
        if key == "net" { self.hist[8].iter().fold(NET_MIN, |a, &v| a.max(v as f64)) } else { 100.0 }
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

    fn build(&mut self) {
        let i = self.icon;
        let fs = (i * 0.32).clamp(10.0, 12.0);
        let idle = self.last.is_none();
        // (metric index, label, value text, metric); before the first sample: empty cells.
        let mut items: Vec<(usize, &str, String, Metric)> = Vec::new();
        for &k in &self.show {
            match &self.last {
                Some(s) => {
                    if let Some(m) = self.metric(k, s) {
                        items.push((k, self.short(METRICS[k]), self.text(k, m.num), m));
                    }
                }
                None => items.push((k, self.short(METRICS[k]), self.text(k, 0.0), Metric { value: 0.0, num: 0.0, color: NONE })),
            }
        }
        if items.is_empty() {
            self.view = Some(data(0.0, &[], &[]));
            return;
        }
        let n = items.len();
        let ring = (i * 0.78).round();
        let mut hn = vec![0.0f32; 10];
        let mut ss: Vec<String> = Vec::with_capacity(n * 4);
        let mut ns: Vec<f32> = Vec::with_capacity(n * 6);
        let mut x = 4.0f32;
        let gap = i * 0.3;
        let rows = n.min(3);
        match self.format {
            Format::Rings => {
                let lf = fs * 0.75;
                for (idx, (k, label, _, m)) in items.iter().enumerate() {
                    let net = METRICS[*k] == "net";
                    let inner = if net { rate(m.num) } else { format!("{}", m.num.round()) };
                    let inner_px = if net { (i * 0.19).clamp(7.0, 10.0) } else { (i * 0.26).clamp(9.0, 12.0) };
                    let w = ring.max(text_w(label, lf, 400)).max(if net { text_w(&inner, inner_px, 600) } else { 0.0 });
                    if idx > 0 {
                        x += gap;
                    }
                    ss.extend([label.to_string(), inner, String::new(), String::new()]);
                    ns.extend([m.value as f32, m.color, x, w, inner_px, 0.0]);
                    x += w;
                }
                hn[5] = ring + 1.0 + lf * 1.15;
            }
            Format::Bars | Format::Text => {
                let bars = self.format == Format::Bars;
                let rowh = fs * 1.15;
                let (lblw, barw) = (fs * 2.9, (i * 1.2).round());
                let sp = fs * 0.28;
                let mut col_w = 0.0f32;
                for (idx, (_, label, txt, m)) in items.iter().enumerate() {
                    let (row, col_start) = (idx % rows, idx % rows == 0);
                    if col_start && idx > 0 {
                        x += col_w + 12.0;
                        col_w = 0.0;
                    }
                    let (w, extra) = if bars {
                        let vw = (fs * 3.4).max(text_w(txt, fs, 400));
                        (lblw + 6.0 + barw + 6.0 + vw, vw)
                    } else {
                        let lw = text_w(label, fs, 400);
                        (lw + sp + text_w(txt, fs, 400), lw)
                    };
                    col_w = col_w.max(w);
                    ss.extend([label.to_string(), txt.clone(), String::new(), String::new()]);
                    ns.extend([m.value as f32, m.color, x, w, row as f32 * (rowh + 2.0), extra]);
                }
                x += col_w;
                hn[5] = rows as f32 * rowh + (rows - 1) as f32 * 2.0;
                hn[6] = lblw;
                hn[7] = barw;
                hn[8] = rowh;
            }
            Format::Graph => {
                let (cf, sw, sh) = (fs * 0.85, (i * 1.5).round(), (i * 0.5).round());
                for (idx, (k, label, txt, m)) in items.iter().enumerate() {
                    let w = sw.max(text_w(label, cf, 400) + 6.0 + text_w(txt, cf, 400));
                    if idx > 0 {
                        x += gap;
                    }
                    let h = &self.hist[*k];
                    let (line, fill, dot) = spark(h, self.peak(METRICS[*k]), sw, sh);
                    ss.extend([label.to_string(), txt.clone(), line, fill]);
                    ns.extend([m.value as f32, m.color, x, w, sw, dot]);
                    x += w;
                }
                hn[5] = cf * 1.15 + 1.0 + sh;
                hn[8] = sh;
                hn[9] = cf;
            }
        }
        hn[0] = self.format as u8 as f32;
        hn[1] = n as f32;
        hn[2] = ring;
        hn[3] = fs;
        hn[4] = idle as u8 as f32;
        hn.extend(ns);
        let refs: Vec<&str> = ss.iter().map(String::as_str).collect();
        self.view = Some(data(x + 4.0, &refs, &hn));
    }

    fn tiles(&self, s: &SystemStats) -> Vec<Tile> {
        let mut out = Vec::new();
        let want = |k: &str| self.cards.contains(&k);
        let note_t = |c: Option<f64>| c.map(|c| (format!("{}°", c.round()), temp_color(c)));
        let used = |u: Option<u64>, t: Option<u64>| match (u, t) {
            (Some(u), Some(t)) if t > 0 => Some((format!("{}/{} GB", gb(u), gb(t)), NONE)),
            _ => None,
        };
        let mut pct = |key: &'static str, v: Option<f64>, color: Option<f32>, note: Option<(String, f32)>| {
            if let (Some(v), true) = (v, want(key)) {
                out.push(Tile { key, value: format!("{}", v.round()), unit: "%".into(), bar: v, color: color.unwrap_or(pct_color(v)), note });
            }
        };
        pct("cpu", Some(s.cpu), None, note_t(s.cpu_temp));
        pct("gpu", s.gpu, None, note_t(s.gpu_temp));
        pct("ram", ratio(Some(s.ram_used), Some(s.ram_total)), None, used(Some(s.ram_used), Some(s.ram_total)));
        pct("gpuMem", ratio(s.gpu_mem_used, s.gpu_mem_total), None, used(s.gpu_mem_used, s.gpu_mem_total));
        let c = ratio(s.disk_used, s.disk_total);
        pct("disk", s.disk, None, c.map(|c| (format!("C: {}%", c.round()), NONE)));
        if let (Some(d), true) = (s.net_down, want("net")) {
            let r = rate(d);
            let (num, u) = r.split_once(' ').unwrap_or((&r, ""));
            let total = d + s.net_up.unwrap_or(0.0);
            out.push(Tile { key: "net", value: format!("↓{num}"), unit: format!("{u}/s"), bar: total / self.net_peak * 100.0, color: ACCENT, note: Some((format!("↑{}", rate(s.net_up.unwrap_or(0.0))), NONE)) });
        }
        if let (Some(b), true) = (s.battery, want("battery")) {
            out.push(Tile { key: "battery", value: format!("{}", b.round()), unit: "%".into(), bar: b, color: bat_color(b), note: s.charging.then(|| ("⚡".to_string(), NONE)) });
        }
        out
    }
}

struct Tile {
    key: &'static str,
    value: String,
    unit: String,
    bar: f64,
    color: f32,
    note: Option<(String, f32)>,
}

/// Spark.svelte's area chart in px: (line path, fill path, y of the newest point). Newest sample at
/// the right edge, a short history fills less of the width; 1 px of headroom top and bottom.
fn spark(h: &VecDeque<f32>, max: f64, w: f32, ht: f32) -> (String, String, f32) {
    if h.len() < 2 {
        return (String::new(), String::new(), if h.is_empty() { -1.0 } else { ht / 2.0 });
    }
    let step = 100.0 / (SLOTS - 1) as f32;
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

/// Tabular numbers don't exist in Slint: widths come from the real strings (small jitter at most).
impl System {
    fn parse(&mut self, inst: &WidgetInstance, s: &Settings) {
        // `migrate`: the saved options over the defaults, key by key.
        let o = &inst.opts;
        let list = |k: &str| o.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>());
        self.show = match list("show") {
            Some(l) => METRICS.iter().enumerate().filter(|(_, m)| l.contains(m)).map(|(i, _)| i).collect(),
            // The first version had one switch per metric.
            None if o.get("show").is_none() && ["cpu", "ram", "battery"].iter().any(|k| o.get(*k).is_some()) => {
                ["cpu", "ram", "battery"].iter().filter(|k| o.get(**k).and_then(Value::as_bool).unwrap_or(true)).filter_map(|k| METRICS.iter().position(|m| m == k)).collect()
            }
            None => ["cpu", "ram", "gpu", "battery"].iter().filter_map(|k| METRICS.iter().position(|m| m == k)).collect(),
        };
        self.format = match o.get("format").and_then(Value::as_str) {
            Some("bars") => Format::Bars,
            Some("text") => Format::Text,
            Some("graph") => Format::Graph,
            _ => Format::Rings,
        };
        self.cards = match list("cards") {
            Some(l) => CARDS.into_iter().filter(|c| l.contains(c)).collect(),
            None => CARDS.to_vec(),
        };
        self.graph_cards = o.get("cardStyle").and_then(Value::as_str) != Some("bar");
        self.icon = s.icon_size;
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

    fn seen(&mut self, on: bool) {
        if on {
            self.watch();
            self.build();
        } else {
            self.unwatch();
        }
    }

    fn pop(&self) -> Option<PopView> {
        if self.cards.is_empty() {
            return None;
        }
        let es = self.es;
        let Some(s) = &self.last else {
            let d = data(0.0, &["", if es { "Cargando…" } else { "Loading…" }], &[0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
            return Some(PopView { d, w: 292.0, h: 13.0 });
        };
        let tiles = self.tiles(s);
        let graph = self.graph_cards;
        let wide = if graph { 320.0 } else if tiles.len() > 2 { 318.0 } else { 230.0 };
        // The CSS width includes the popover's padding and border (13 px per side).
        let w = wide - 26.0;
        let cols = tiles.len().min(if graph { 2 } else { 3 }).max(1);
        let tw = ((w - 6.0 * (cols - 1) as f32) / cols as f32).floor();
        let th = if graph { 79.0 } else { 52.0 };
        let rows = tiles.len().div_ceil(cols);
        let mut ss: Vec<String> = Vec::with_capacity(2 + tiles.len() * 6);
        let gpu = if s.gpu_name.is_some() && self.cards.contains(&"gpuName") { s.gpu_name.clone().unwrap_or_default() } else { String::new() };
        let up = if self.cards.contains(&"uptime") { format!("{} {}", if es { "Encendido" } else { "Up" }, uptime(s.uptime)) } else { String::new() };
        let foot = !gpu.is_empty() || !up.is_empty();
        ss.extend([gpu, up]);
        let mut ns: Vec<f32> = vec![graph as u8 as f32, cols as f32, tw, th, tiles.len() as f32, tw - 3.0, 0.0, 0.0];
        for t in &tiles {
            let (line, fill, dot) = if graph {
                let k = METRICS.iter().position(|m| *m == t.key).unwrap_or(0);
                // Tiles use the metric of the same name (cpu, gpu, ram, gpuMem, disk, net, battery).
                spark(&self.hist[k], self.peak(t.key), tw - 3.0, 34.0)
            } else {
                (String::new(), String::new(), -1.0)
            };
            let (note, nc) = t.note.clone().unwrap_or_default();
            ss.extend([self.short(t.key).to_string(), note, t.value.clone(), t.unit.clone(), line, fill]);
            ns.extend([t.bar as f32, t.color, if t.note.is_some() { nc } else { NONE }, dot]);
        }
        let mut h = if rows > 0 { rows as f32 * th + (rows - 1) as f32 * 6.0 } else { 0.0 };
        if foot {
            h += if rows > 0 { 8.0 } else { 0.0 } + 13.0;
        }
        Some(PopView { d: data(0.0, &ss.iter().map(String::as_str).collect::<Vec<_>>(), &ns), w, h })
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
        assert_eq!(rate(820.0), "820 B");
        assert_eq!(rate(3.2 * 1024.0 * 1024.0), "3.2 M");
        assert_eq!(rate(900.0 * 1024.0), "900 K");
        assert_eq!(rate(1000.0), "1.0 K"); // 1000 B → 0.98 K
        assert_eq!(uptime(90_000), "1 d 1 h");
        assert_eq!(uptime(3700), "1 h 1 min");
        assert_eq!(uptime(600), "10 min");
        assert_eq!((pct_color(59.0), pct_color(60.0), pct_color(90.0)), (ACCENT, AMBER, RED));
    }

    #[test]
    fn spark_shape() {
        let (l, f, dot) = spark(&VecDeque::new(), 100.0, 36.0, 12.0);
        assert!(l.is_empty() && f.is_empty() && dot < 0.0);
        let h: VecDeque<f32> = (0..SLOTS).map(|i| if i == SLOTS - 1 { 100.0 } else { 0.0 }).collect();
        let (l, f, dot) = spark(&h, 100.0, 100.0, 30.0);
        assert!(l.starts_with("M0.0 29.0") && l.matches('C').count() == SLOTS - 1);
        assert!(f.ends_with("L100.0 30.0L0.0 30.0Z"));
        assert!((dot - 1.0).abs() < 1e-3); // full scale: 1 px from the top
    }

    #[test]
    fn opts_and_samples() {
        let inst = |o: Value| WidgetInstance { id: "a".into(), kind: "system".into(), place: lumbak_core::settings::Place::Dock, group: None, opts: o };
        let mut w = System::default();
        let set = Settings::default();
        w.parse(&inst(serde_json::json!({ "show": ["net", "cpu", "nope"], "format": "bars", "cards": ["gpu"], "cardStyle": "bar" })), &set);
        assert_eq!(w.show, vec![0, 8]); // METRICS order, unknown dropped
        assert!(w.format == Format::Bars && w.cards == ["gpu"] && !w.graph_cards);
        w.parse(&inst(serde_json::json!({ "cpu": false })), &set); // first version's switches
        assert_eq!(w.show, vec![2, 9]);
        w.parse(&inst(serde_json::json!({ "show": 3, "format": 7 })), &set); // wrong types: defaults
        assert_eq!(w.show, vec![0, 2, 3, 9]);
        assert!(w.format == Format::Rings && w.cards.len() == CARDS.len());
        // Samples are deduplicated by seq (history replay vs live) and the history is bounded.
        w.net_peak = NET_MIN;
        for q in [0, 1, 1, 0, 2] {
            w.take(Sample { seq: q, stats: SystemStats { cpu: 10.0 + q as f64, ..Default::default() } });
        }
        assert_eq!(w.hist[0].iter().copied().collect::<Vec<_>>(), vec![10.0, 11.0, 12.0]);
    }
}
