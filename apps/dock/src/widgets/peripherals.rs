//! Peripheral battery (src/lib/widgets/peripherals/): the battery of the connected Bluetooth
//! devices that report it to Windows (mouse, keyboard, headphones, gamepad...), as Windows'
//! Settings > Bluetooth & devices shows it. The card: each device's kind and its percentage (in
//! red at `LOW` or less), or only while one is low (`onlyLow`); with none reporting, a dim glyph
//! the user can still point at to learn why. The panel: one row per device (its kind, name,
//! battery bar and percentage) and a link to Windows' Bluetooth settings in the footer. Its view
//! is ui/widgets/peripherals.slint.
//! The devices are read by lumbak_core::sources::bluetooth `devices` (the Bluetooth widget's
//! reading) on one worker thread per widget, answering through an `Inbox`: when the widget becomes
//! seen, when the pointer comes onto the card or the panel, and every `POLL` while seen. Windows
//! sends no event when this battery value changes (it's a PnP device property, which no WinRT
//! watcher filter can select), so it's polled, slowly: a device's battery moves a percent in minutes.
//! Wireless receivers with a vendor protocol (2.4 GHz dongles) report nothing to Windows: they
//! aren't listed, as in Windows' own settings.
use super::schema::Schema;
use super::{Inbox, PopView, WIn, Widget, data, text_w};
use crate::lang::is_es;
use crate::ui::WData;
use lumbak_core::settings::{Settings, WidgetInstance};
use lumbak_core::sources::bluetooth::{self, BtKind};
use std::sync::LazyLock;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

/// This type's options (Settings reads the same file).
static OPTS: LazyLock<Schema> = LazyLock::new(|| Schema::parse(include_str!("../../../settings/src/lib/widgets/peripherals/options.json")));

/// Read again this often while the widget is seen (see the module's comment).
const POLL: Duration = Duration::from_secs(120);
/// The pointer coming onto the card or the panel reads again, unless a reading is this fresh.
const FRESH: Duration = Duration::from_secs(5);
/// A battery at this % or less is low: red, and what `onlyLow` waits for.
const LOW: u8 = 20;

/// Windows' Bluetooth settings.
const SETTINGS: &str = "ms-settings:bluetooth";

/// Panel layout, logical px (the Bluetooth panel's width; Pop.svelte's preview the same).
const POP_W: f32 = 252.0;
const ROW_H: f32 = 32.0;
const GAP: f32 = 10.0;

pub fn new(_inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    let (tx, rx) = channel();
    let inbox = Inbox::new();
    let i = inbox.clone();
    std::thread::spawn(move || worker(rx, i));
    Some(Box::new(PeriW {
        o: Opts::default(),
        es: false,
        light: false,
        sz: 16.0,
        fs: 12.0,
        got: false,
        devices: Vec::new(),
        tx,
        inbox,
        seen: false,
        next: None,
        asked: None,
        view: data(0.0, &[], &[]),
    }))
}

/// One device that reports its battery.
#[derive(Clone, PartialEq, Debug)]
struct Dev {
    name: String,
    kind: BtKind,
    battery: u8,
}

/// Ends when the widget (the Sender) is dropped. A burst of requests is one reading.
fn worker(rx: Receiver<()>, inbox: Inbox<Vec<Dev>>) {
    unsafe { _ = CoInitializeEx(None, COINIT_MULTITHREADED) }; // WinRT: devices
    while rx.recv().is_ok() {
        while rx.try_recv().is_ok() {}
        let devs = bluetooth::devices(false, true)
            .into_iter()
            .filter_map(|d| Some(Dev { battery: d.battery?, name: d.name, kind: d.kind }))
            .collect();
        inbox.put(devs);
    }
}

/// Options (src/lib/widgets/peripherals/options.json): the card's at the top level, the panel's in
/// `hover`. A missing key or a wrong type keeps its default.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Opts {
    show_value: bool,
    only_low: bool,
    devices: bool,
    link: bool,
}

fn parse(opts: &serde_json::Value) -> Opts {
    let o = OPTS.read(opts);
    let h = o.obj("hover");
    Opts { show_value: o.flag("showValue"), only_low: o.flag("onlyLow"), devices: h.flag("devices"), link: h.flag("link") }
}

struct PeriW {
    o: Opts,
    es: bool,
    /// The bar's glass is light (dark text): the low percentage takes Windows' light-theme red.
    light: bool,
    /// The card's glyph and text sizes.
    sz: f32,
    fs: f32,
    /// A reading came (else the panel shows a placeholder row).
    got: bool,
    devices: Vec<Dev>,
    tx: Sender<()>,
    inbox: Inbox<Vec<Dev>>,
    seen: bool,
    /// The next poll (None: not seen).
    next: Option<Instant>,
    /// When the last reading was asked for.
    asked: Option<Instant>,
    view: WData,
}

/// peripherals.slint's `kind` (bluetooth.slint's DevGlyph: the same numbers).
fn kind_n(k: BtKind) -> f32 {
    match k {
        BtKind::Other => 0.0,
        BtKind::Audio => 1.0,
        BtKind::Keyboard => 2.0,
        BtKind::Mouse => 3.0,
        BtKind::Gamepad => 4.0,
        BtKind::Phone => 5.0,
        BtKind::Computer => 6.0,
    }
}

fn pct(b: u8) -> String {
    format!("{b}%")
}

/// The card's items: (kind, glyph x, text x or -1, low 0/1, dim 0/1) and their texts, and the
/// width it needs (0: nothing to show). `sz`: the glyph's size; `tw`: a text's width.
fn card(devs: &[Dev], o: Opts, sz: f32, tw: &dyn Fn(&str) -> f32) -> (Vec<[f32; 5]>, Vec<String>, f32) {
    let low = devs.iter().any(|d| d.battery <= LOW);
    if o.only_low && !low {
        return (Vec::new(), Vec::new(), 0.0);
    }
    if devs.is_empty() {
        // Nothing reports a battery (or not read yet): a dim Bluetooth glyph, to point at.
        return (vec![[0.0, 8.0, -1.0, 0.0, 1.0]], Vec::new(), 8.0 + sz + 8.0);
    }
    let (mut items, mut texts) = (Vec::new(), Vec::new());
    let mut x = 8.0;
    for d in devs {
        let gx = x;
        x += sz;
        let mut tx = -1.0;
        if o.show_value {
            let t = pct(d.battery);
            x += 4.0;
            tx = x;
            // At least two digits' room: 9% → 10% doesn't move the next device.
            x += tw(&t).max(tw("00%"));
            texts.push(t);
        } else {
            texts.push(String::new());
        }
        items.push([kind_n(d.kind), gx, tx, f32::from(u8::from(d.battery <= LOW)), 0.0]);
        x += 10.0;
    }
    (items, texts, x - 10.0 + 8.0)
}

impl PeriW {
    fn fetch(&mut self) {
        _ = self.tx.send(());
        self.asked = Some(Instant::now());
    }

    /// The pointer came onto the card or the panel: read again unless the last reading is fresh.
    fn pointed(&mut self) {
        if self.asked.is_none_or(|t| t.elapsed() >= FRESH) {
            self.fetch();
        }
    }

    fn build(&mut self) {
        let (items, texts, w) = card(&self.devices, self.o, self.sz, &|t| text_w(t, self.fs, 400));
        let mut n = vec![self.sz, self.fs, f32::from(u8::from(self.light)), items.len() as f32];
        for it in &items {
            n.extend_from_slice(it);
        }
        let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
        self.view = data(w, &refs, &n);
    }

    /// The panel's rows: (name, percentage, kind or -1 for a note, battery 0..1, low 0/1).
    fn rows(&self) -> Vec<(String, String, f32, f32, f32)> {
        if !self.o.devices {
            return Vec::new();
        }
        if !self.got {
            return vec![("…".into(), String::new(), -1.0, 0.0, 0.0)];
        }
        if self.devices.is_empty() {
            let note = if self.es { "Ningún dispositivo conectado informa de su batería" } else { "No connected device reports its battery" };
            return vec![(note.into(), String::new(), -1.0, 0.0, 0.0)];
        }
        self.devices
            .iter()
            .map(|d| (d.name.clone(), pct(d.battery), kind_n(d.kind), f32::from(d.battery) / 100.0, f32::from(u8::from(d.battery <= LOW))))
            .collect()
    }
}

impl Widget for PeriW {
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        self.o = parse(&inst.opts);
        self.es = is_es(&s.lang);
        self.light = crate::bar::glass::is_light(&s.glass);
        let k = super::scale(s);
        self.sz = (k * 0.5).round();
        self.fs = super::text_px(k);
        self.build();
    }

    fn view(&self) -> WData {
        self.view.clone()
    }

    fn seen(&mut self, on: bool) {
        self.seen = on;
        if on {
            self.pointed();
            self.next = Some(Instant::now() + POLL);
        } else {
            self.next = None;
        }
    }

    fn next_wake(&self) -> Option<Instant> {
        [self.inbox.due(), self.next].into_iter().flatten().min()
    }

    fn on_wake(&mut self) -> bool {
        let now = Instant::now();
        if self.next.is_some_and(|t| t <= now) {
            self.fetch();
            self.next = Some(now + POLL);
        }
        let Some(devs) = self.inbox.take() else { return false };
        let changed = !self.got || devs != self.devices;
        self.got = true;
        self.devices = devs;
        if changed {
            self.build();
        }
        changed
    }

    fn input(&mut self, ev: WIn) -> bool {
        if let WIn::Move(..) = ev {
            self.pointed();
        }
        false
    }

    fn pop(&self, _room: &super::Room) -> Option<PopView> {
        let rows = self.rows();
        let mut y = 0.0;
        let mut sec = |on: bool, hgt: f32| {
            if !on {
                return -1.0;
            }
            let at = y;
            y += hgt + GAP;
            at
        };
        let rows_y = sec(!rows.is_empty(), rows.len() as f32 * ROW_H);
        let foot_y = sec(self.o.link, super::FOOT_H);
        let height = (y - GAP).max(0.0);
        if height <= 0.0 {
            return None;
        }
        let link = if self.es { "Configuración de Bluetooth y dispositivos" } else { "Bluetooth & devices settings" };
        let mut s: Vec<String> = vec![link.into()];
        let mut n = vec![rows_y, rows.len() as f32, foot_y];
        for (name, p, kind, v, low) in rows {
            s.push(name);
            s.push(p);
            n.extend_from_slice(&[kind, v, low]);
        }
        let refs: Vec<&str> = s.iter().map(String::as_str).collect();
        Some(PopView { d: data(POP_W, &refs, &n), w: POP_W, h: height })
    }

    fn pop_input(&mut self, ev: WIn) -> bool {
        if let WIn::Move(..) = ev {
            self.pointed();
        }
        false
    }

    fn pop_action(&mut self, id: &str, _v: f32) -> bool {
        if id == "settings" {
            lumbak_core::shell::apps::launch(SETTINGS.into());
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(name: &str, kind: BtKind, battery: u8) -> Dev {
        Dev { name: name.into(), kind, battery }
    }

    #[test]
    fn schema_defaults() {
        let o = parse(&serde_json::Value::Null);
        assert!(o.show_value && !o.only_low && o.devices && o.link);
    }

    #[test]
    fn card_layout() {
        let tw = |t: &str| t.len() as f32 * 6.0;
        let o = Opts { show_value: true, only_low: false, devices: true, link: true };
        let devs = [dev("ACME Mouse", BtKind::Mouse, 80), dev("ACME Buds", BtKind::Audio, 15)];
        let (items, texts, w) = card(&devs, o, 16.0, &tw);
        assert_eq!(texts, ["80%", "15%"]);
        // 8 + glyph 16 + 4 + text 18, 10 apart, then the same, + 8.
        assert_eq!(items[0], [3.0, 8.0, 28.0, 0.0, 0.0]);
        assert_eq!(items[1], [1.0, 56.0, 76.0, 1.0, 0.0]);
        assert_eq!(w, 102.0);
        // Only when low: none low takes no room; nothing reporting shows the dim glyph.
        let only = Opts { only_low: true, ..o };
        assert_eq!(card(&devs[..1], only, 16.0, &tw).2, 0.0);
        assert_eq!(card(&devs, only, 16.0, &tw).0.len(), 2);
        let (items, _, w) = card(&[], o, 16.0, &tw);
        assert_eq!((items[0][4], w), (1.0, 32.0));
        // No percentage: glyphs only.
        let (items, _, w) = card(&devs, Opts { show_value: false, ..o }, 16.0, &tw);
        assert_eq!((items[1][1], items[1][2], w), (34.0, -1.0, 58.0));
    }
}
