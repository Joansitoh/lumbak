//! The battery widget (src/lib/widgets/battery/): the battery on the bar (its level, a bolt while
//! it charges, the percentage or the time left beside it) and, on hover, a panel with what the
//! user picked: charge and state, time left / to full, power, energy saver, uptime, Windows' power
//! mode (clickable) and the programs using the most CPU now. The tray's battery icon shows this
//! same panel (widgets/mod.rs `HOSTED`, options from `traySystem.power.pop`). Its view is
//! ui/widgets/battery.slint.
//! Readings come from lumbak_core::sources::battery on one worker thread per widget (answers
//! through an `Inbox`): every `REFRESH` while a dock shows the card, every `LIVE` while the
//! pointer is on it or its panel (with the programs), at once on `Event::Power`. Nothing runs
//! while it's neither seen nor hovered.
use super::schema::Schema;
use super::util::capitalize;
use super::{Inbox, PopView, WIn, Widget, data, scale, text_px, text_w};
use crate::lang::is_es;
use crate::platform::Button;
use crate::ui::WData;
use lumbak_core::bus::Event;
use lumbak_core::settings::{Settings, WidgetInstance};
use lumbak_core::sources::battery::{self, App, Battery, PowerMode};
use std::sync::LazyLock;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

/// This type's options (Settings reads the same file).
static OPTS: LazyLock<Schema> = LazyLock::new(|| Schema::parse(include_str!("../../../settings/src/lib/widgets/battery/options.json")));

/// Read again this often while a dock shows the card (Windows moves the percentage by one at a time).
const REFRESH: Duration = Duration::from_secs(30);
/// ...and this often while the pointer is on it or its panel.
const LIVE: Duration = Duration::from_secs(2);
/// The programs need two samples: the second comes this soon after the first.
const PRIME: Duration = Duration::from_millis(1000);

/// Panel layout, logical px.
const POP_W: f32 = 252.0;
const HEAD_H: f32 = 46.0;
const BAR_H: f32 = 6.0;
const ROW_H: f32 = 22.0;
const MODE_H: f32 = 52.0;
const TITLE_H: f32 = 20.0;
const APP_H: f32 = 22.0;
const LINK_H: f32 = 24.0;
const GAP: f32 = 10.0;

pub fn new(_inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    let (tx, rx) = channel();
    let inbox = Inbox::new();
    let i = inbox.clone();
    std::thread::spawn(move || worker(rx, i));
    _ = tx.send(Cmd::Fetch(false));
    Some(Box::new(BatteryW {
        o: Opts::default(),
        es: false,
        sz: 24.0,
        fs: 12.0,
        b: Battery::default(),
        apps: None,
        tx,
        inbox,
        seen: true,
        hovered: false,
        in_pop: false,
        next: Instant::now() + REFRESH,
        view: data(0.0, &[], &[]),
    }))
}

enum Cmd {
    /// Read the battery; with the programs (`true`) or closing their counters (`false`).
    Fetch(bool),
    Mode(PowerMode),
}

/// What the worker read. `apps`: None when not asked for, or on the first sample.
struct Reading {
    b: Battery,
    apps: Option<Vec<App>>,
}

/// Ends when the widget (the Sender) is dropped.
fn worker(rx: Receiver<Cmd>, inbox: Inbox<Reading>) {
    while let Ok(first) = rx.recv() {
        let mut want_apps = None;
        for c in std::iter::once(first).chain(rx.try_iter()) {
            match c {
                Cmd::Fetch(a) => want_apps = Some(want_apps.unwrap_or(false) || a),
                Cmd::Mode(m) => {
                    battery::set_power_mode(m);
                    want_apps.get_or_insert(false);
                }
            }
        }
        let apps = match want_apps {
            Some(true) => battery::top_apps(8),
            _ => {
                battery::stop_apps();
                None
            }
        };
        inbox.put(Reading { b: battery::battery(), apps });
    }
    battery::stop_apps();
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Text {
    #[default]
    Pct,
    Time,
    None,
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Click {
    #[default]
    Flyout,
    Settings,
    Mode,
    None,
}

/// The panel's parts (options' `hover`).
#[derive(Clone, Copy, Default)]
struct Hover {
    status: bool,
    bar: bool,
    time: bool,
    power: bool,
    saver: bool,
    uptime: bool,
    mode: bool,
    apps: bool,
    apps_max: usize,
    link: bool,
}

#[derive(Clone, Copy, Default)]
struct Opts {
    text: Text,
    click: Click,
    warn: u8,
    crit: u8,
    mono: bool,
    hover: Hover,
}

fn parse(opts: &serde_json::Value) -> Opts {
    let o = OPTS.read(opts);
    let h = o.obj("hover");
    Opts {
        text: [Text::Pct, Text::Time, Text::None][o.pick("text").min(2)],
        click: [Click::Flyout, Click::Settings, Click::Mode, Click::None][o.pick("click").min(3)],
        warn: o.num("warn").clamp(0.0, 100.0) as u8,
        crit: o.num("crit").clamp(0.0, 100.0) as u8,
        mono: o.str("colors") == "mono",
        hover: Hover {
            status: h.flag("status"),
            bar: h.flag("bar"),
            time: h.flag("time"),
            power: h.flag("power"),
            saver: h.flag("saver"),
            uptime: h.flag("uptime"),
            mode: h.flag("mode"),
            apps: h.flag("apps"),
            apps_max: (h.num("appsMax") as usize).clamp(1, 8),
            link: h.flag("link"),
        },
    }
}

struct BatteryW {
    o: Opts,
    es: bool,
    /// The card's glyph width and text size.
    sz: f32,
    fs: f32,
    b: Battery,
    /// The programs using the most CPU (None: not read yet / not asked for).
    apps: Option<Vec<App>>,
    tx: Sender<Cmd>,
    inbox: Inbox<Reading>,
    /// A dock shows the card (a tray panel's widget never is).
    seen: bool,
    /// The pointer is on the card (or the tray icon), or on the panel.
    hovered: bool,
    in_pop: bool,
    /// When to read again.
    next: Instant,
    view: WData,
}

/// "3 h 20 min", "45 min".
fn dur(s: u32) -> String {
    let (h, m) = (s / 3600, s % 3600 / 60);
    if h > 0 { format!("{h} h {m} min") } else { format!("{m} min") }
}

/// "2 d 4 h", "3 h 12 min", "8 min".
fn uptime(s: u64) -> String {
    let (d, h, m) = (s / 86400, s % 86400 / 3600, s % 3600 / 60);
    if d > 0 { format!("{d} d {h} h") } else if h > 0 { format!("{h} h {m} min") } else { format!("{m} min") }
}

/// 12.4 W ("12,4 W" in Spanish).
fn watts(mw: i32, es: bool) -> String {
    let s = format!("{:.1} W", mw.unsigned_abs() as f32 / 1000.0);
    if es { s.replace('.', ",") } else { s }
}

/// 0 plain, 1 charging / full (green), 2 low (amber), 3 critical (red); `mono`: always plain.
fn look(b: &Battery, o: &Opts) -> u8 {
    if o.mono {
        0
    } else if b.charging || (b.plugged && b.pct >= 99) {
        1
    } else if b.pct <= o.crit {
        3
    } else if b.pct <= o.warn {
        2
    } else {
        0
    }
}

/// The line under the percentage.
fn status(b: &Battery, es: bool) -> String {
    match (b.charging, b.plugged, b.to_full, b.left) {
        (true, _, Some(s), _) => format!("{} · {}", if es { "Cargando" } else { "Charging" }, if es { format!("llena en {}", dur(s)) } else { format!("full in {}", dur(s)) }),
        (true, ..) => (if es { "Cargando" } else { "Charging" }).into(),
        (false, true, ..) if b.pct >= 99 => (if es { "Cargada" } else { "Fully charged" }).into(),
        (false, true, ..) => (if es { "Enchufada, sin cargar" } else { "Plugged in, not charging" }).into(),
        (false, false, _, Some(s)) => if es { format!("Quedan {}", dur(s)) } else { format!("{} left", dur(s)) },
        _ => (if es { "Con batería" } else { "On battery" }).into(),
    }
}

fn mode_names(es: bool) -> [&'static str; 3] {
    if es { ["Eficiencia", "Equilibrado", "Rendimiento"] } else { ["Efficiency", "Balanced", "Performance"] }
}

impl BatteryW {
    /// The pointer is on the card / icon or the panel: read live, with the programs.
    fn active(&self) -> bool {
        self.hovered || self.in_pop
    }

    fn want_apps(&self) -> bool {
        self.active() && self.o.hover.apps
    }

    fn fetch(&mut self) {
        _ = self.tx.send(Cmd::Fetch(self.want_apps()));
        self.next = Instant::now() + if self.active() { LIVE } else { REFRESH };
    }

    /// The card: glyph + its text (nothing on a PC without a battery).
    fn build(&mut self) {
        if !self.b.present {
            self.view = data(0.0, &[], &[]);
            return;
        }
        let text = match self.o.text {
            Text::Pct => format!("{}%", self.b.pct),
            Text::Time => match (self.b.charging, self.b.to_full, self.b.left) {
                (true, Some(s), _) | (false, _, Some(s)) => dur(s),
                _ => format!("{}%", self.b.pct),
            },
            Text::None => String::new(),
        };
        let (gw, gh) = (self.sz.round(), (self.sz * 0.5).round());
        let gap = 5.0;
        let tw = if text.is_empty() { 0.0 } else { gap + text_w(&text, self.fs, 500) };
        let level = self.b.pct as f32 / 100.0;
        self.view = data(2.0 + gw + tw + 2.0, &[&text], &[gw, gh, level, look(&self.b, &self.o) as f32, self.b.charging as u8 as f32, self.fs, gap]);
    }

    fn click(&mut self) -> bool {
        match self.o.click {
            Click::Flyout => lumbak_core::shell::apps::launch("ms-controlcenter:".into()),
            Click::Settings => lumbak_core::shell::apps::launch("ms-settings:batterysaver".into()),
            Click::Mode => return self.next_mode(),
            Click::None => {}
        }
        false
    }

    /// The next power mode, shown at once (the worker sets it and reads back).
    fn next_mode(&mut self) -> bool {
        let Some(m) = self.b.mode else { return false };
        let all = PowerMode::ALL;
        let i = all.iter().position(|&x| x == m).unwrap_or(0);
        self.set_mode(all[(i + 1) % all.len()])
    }

    fn set_mode(&mut self, m: PowerMode) -> bool {
        if self.b.mode.is_none() || self.b.mode == Some(m) {
            return false;
        }
        self.b.mode = Some(m);
        _ = self.tx.send(Cmd::Mode(m));
        true
    }

    /// The panel's rows (label, value), in order.
    fn rows(&self) -> Vec<(String, String)> {
        let (b, h, es) = (&self.b, &self.o.hover, self.es);
        let mut v = Vec::new();
        if h.time {
            match (b.charging, b.to_full, b.plugged, b.left) {
                (true, Some(s), ..) => v.push(((if es { "Hasta cargar" } else { "Until full" }).into(), dur(s))),
                (false, _, false, Some(s)) => v.push(((if es { "Tiempo restante" } else { "Time left" }).into(), dur(s))),
                (false, _, false, None) => v.push(((if es { "Tiempo restante" } else { "Time left" }).into(), (if es { "Calculando…" } else { "Estimating…" }).into())),
                _ => {}
            }
        }
        if h.power && b.rate != 0 {
            let label = if b.rate > 0 { if es { "Carga" } else { "Charging at" } } else if es { "Consumo" } else { "Drawing" };
            v.push((label.into(), watts(b.rate, es)));
        }
        if h.saver {
            let on = match (b.saver, es) {
                (true, true) => "Activado",
                (true, false) => "On",
                (false, true) => "Desactivado",
                (false, false) => "Off",
            };
            v.push(((if es { "Ahorro de batería" } else { "Energy saver" }).into(), on.into()));
        }
        if h.uptime {
            v.push(((if es { "Encendido" } else { "Up for" }).into(), uptime(b.uptime)));
        }
        v
    }
}

impl Widget for BatteryW {
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        self.o = parse(&inst.opts);
        self.es = is_es(&s.lang);
        self.sz = (scale(s) * 0.62).clamp(16.0, 34.0);
        self.fs = text_px(scale(s));
        self.build();
    }

    fn view(&self) -> WData {
        self.view.clone()
    }

    fn on_event(&mut self, ev: &Event) -> bool {
        if matches!(ev, Event::Power) && (self.seen || self.active()) {
            self.fetch();
        }
        false
    }

    fn next_wake(&self) -> Option<Instant> {
        let timed = (self.seen || self.active()).then_some(self.next);
        [self.inbox.due(), timed].into_iter().flatten().min()
    }

    fn on_wake(&mut self) -> bool {
        let mut changed = false;
        if let Some(r) = self.inbox.take() {
            let primed = self.want_apps() && r.apps.is_none();
            if r.apps.is_some() || !self.want_apps() {
                self.apps = r.apps;
            }
            changed = r.b != self.b || self.active();
            self.b = r.b;
            self.build();
            if primed {
                // The first sample of the programs: the second one soon, not in `LIVE`.
                self.next = self.next.min(Instant::now() + PRIME);
            }
        }
        if (self.seen || self.active()) && Instant::now() >= self.next {
            self.fetch();
        }
        changed
    }

    fn input(&mut self, ev: WIn) -> bool {
        match ev {
            WIn::Move(..) if !self.hovered => {
                self.hovered = true;
                self.fetch();
                false
            }
            WIn::Leave => {
                self.hovered = false;
                if !self.active() {
                    self.apps = None;
                    _ = self.tx.send(Cmd::Fetch(false)); // closes the programs' counters
                }
                false
            }
            WIn::Up(Button::Left, ..) => self.click(),
            _ => false,
        }
    }

    fn pop(&self) -> Option<PopView> {
        let (b, h, es) = (&self.b, &self.o.hover, self.es);
        if !b.present {
            return None;
        }
        let mut y = 0.0;
        let mut sec = |on: bool, hgt: f32| {
            if !on {
                return -1.0;
            }
            let at = y;
            y += hgt + GAP;
            at
        };
        let rows = self.rows();
        let apps: &[App] = self.apps.as_deref().unwrap_or(&[]);
        let apps = &apps[..apps.len().min(h.apps_max)];
        let status_y = sec(h.status, HEAD_H);
        let bar_y = sec(h.bar, BAR_H);
        let rows_y = sec(!rows.is_empty(), rows.len() as f32 * ROW_H);
        let mode_y = sec(h.mode && b.mode.is_some(), MODE_H);
        let apps_y = sec(h.apps, TITLE_H + apps.len().max(1) as f32 * APP_H);
        let link_y = sec(h.link, LINK_H);
        let height = (y - GAP).max(0.0);
        if height <= 0.0 {
            return None;
        }
        let mode = b.mode.and_then(|m| PowerMode::ALL.iter().position(|&x| x == m)).unwrap_or(1);
        let names = mode_names(es);
        let placeholder = match (&self.apps, es) {
            (None, true) => "Midiendo…",
            (None, false) => "Measuring…",
            (Some(_), true) => "Nada destacable ahora mismo",
            (Some(_), false) => "Nothing much right now",
        };
        let pct = format!("{} %", b.pct);
        let st = status(b, es);
        let mut s: Vec<String> = vec![
            pct,
            st,
            (if es { "Modo de energía" } else { "Power mode" }).into(),
            names[0].into(),
            names[1].into(),
            names[2].into(),
            (if es { "Lo que más gasta ahora (CPU)" } else { "Using the most now (CPU)" }).into(),
            placeholder.into(),
            (if es { "Configuración de batería" } else { "Battery settings" }).into(),
        ];
        for (l, v) in &rows {
            s.push(l.clone());
            s.push(v.clone());
        }
        let top = apps.first().map_or(1.0, |a| a.cpu.max(10.0));
        for a in apps {
            s.push(capitalize(&a.name));
            s.push(if a.cpu < 1.0 { "<1 %".into() } else { format!("{} %", a.cpu.round()) });
        }
        let mut n = vec![
            status_y,
            bar_y,
            b.pct as f32 / 100.0,
            look(b, &self.o) as f32,
            b.charging as u8 as f32,
            rows_y,
            rows.len() as f32,
            mode_y,
            mode as f32,
            apps_y,
            apps.len() as f32,
            link_y,
        ];
        n.extend(apps.iter().map(|a| (a.cpu / top).clamp(0.04, 1.0)));
        let refs: Vec<&str> = s.iter().map(String::as_str).collect();
        Some(PopView { d: data(POP_W, &refs, &n), w: POP_W, h: height })
    }

    fn pop_input(&mut self, ev: WIn) -> bool {
        match ev {
            WIn::Move(..) if !self.in_pop => {
                self.in_pop = true;
                if !self.hovered {
                    self.fetch();
                }
                false
            }
            WIn::Leave => {
                self.in_pop = false;
                if !self.active() {
                    self.apps = None;
                    _ = self.tx.send(Cmd::Fetch(false));
                }
                false
            }
            _ => false,
        }
    }

    fn pop_action(&mut self, id: &str, v: f32) -> bool {
        match id {
            "mode" => PowerMode::ALL.get(v.max(0.0) as usize).is_some_and(|&m| self.set_mode(m)),
            "settings" => {
                lumbak_core::shell::apps::launch("ms-settings:batterysaver".into());
                false
            }
            _ => false,
        }
    }

    fn seen(&mut self, on: bool) {
        let was = self.seen;
        self.seen = on;
        if on && !was {
            self.fetch(); // shown again: read now, not in REFRESH
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bat(pct: u8, plugged: bool, charging: bool) -> Battery {
        Battery { present: true, pct, plugged, charging, ..Default::default() }
    }

    #[test]
    fn looks() {
        let o = Opts { warn: 30, crit: 15, ..Default::default() };
        assert_eq!(look(&bat(80, false, false), &o), 0);
        assert_eq!(look(&bat(25, false, false), &o), 2);
        assert_eq!(look(&bat(10, false, false), &o), 3);
        assert_eq!(look(&bat(10, true, true), &o), 1);
        assert_eq!(look(&bat(100, true, false), &o), 1);
        assert_eq!(look(&bat(10, false, false), &Opts { mono: true, ..o }), 0);
    }

    #[test]
    fn texts() {
        assert_eq!(dur(12_000), "3 h 20 min");
        assert_eq!(uptime(2 * 86400 + 4 * 3600 + 59), "2 d 4 h");
        assert_eq!(watts(-12_400, true), "12,4 W");
        assert_eq!(status(&Battery { to_full: Some(3900), ..bat(60, true, true) }, false), "Charging · full in 1 h 5 min");
        assert_eq!(status(&bat(100, true, false), true), "Cargada");
        assert_eq!(status(&Battery { left: Some(600), ..bat(40, false, false) }, true), "Quedan 10 min");
    }

    #[test]
    fn schema_defaults() {
        let o = parse(&serde_json::Value::Null);
        assert!(o.text == Text::Pct && o.click == Click::Flyout && !o.mono);
        assert!(o.hover.status && o.hover.apps && o.hover.mode && !o.hover.saver);
        assert_eq!((o.warn, o.crit, o.hover.apps_max), (30, 15, 5));
    }
}
