//! The quick toggles widget (src/lib/widgets/toggles/): a row of switches on the bar (mute the
//! microphone, keep awake, dark mode...) and, on hover, the chosen switches as tiles (`panel`).
//! Each bar switch can show always or only while it's on (`onlyActive`): a muted microphone in
//! red, a coffee cup while the PC is kept awake, and nothing otherwise. Its view is
//! ui/widgets/toggles.slint.
//! The switches themselves are lumbak_core::sources::toggles; every read and write runs on one
//! worker thread per widget (answers come back through an `Inbox`), except keep awake, which
//! holds on the UI thread (the request belongs to the thread that makes it). The mutes also
//! arrive as `Event::Sound`; the rest is read again on hover, after each change and every
//! `REFRESH` while a dock shows the widget.
use super::schema::Schema;
use super::{Inbox, PopView, WIn, Widget, data};
use crate::lang::is_es;
use crate::platform::Button;
use crate::ui::WData;
use lumbak_core::bus::Event;
use lumbak_core::settings::{Settings, WidgetInstance};
use lumbak_core::sources::toggles::{self, States, Toggle};
use std::sync::LazyLock;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

/// This type's options (Settings reads the same file).
static OPTS: LazyLock<Schema> = LazyLock::new(|| Schema::parse(include_str!("../../../settings/src/lib/widgets/toggles/options.json")));

/// Changes made elsewhere (Settings, Windows' own panel) show up within this.
const REFRESH: Duration = Duration::from_secs(20);
/// Bar button: the icon plus this on each side; buttons this far apart. Their height is the
/// tray's (32 px, more for a larger icon: toggles.slint).
const BTN_PAD: f32 = 6.0;
const BTN_GAP: f32 = 2.0;
/// Popover tiles (fewer columns when there are fewer tiles).
const COLS: usize = 3;
const TILE_W: f32 = 104.0;
const TILE_H: f32 = 64.0;
const TILE_GAP: f32 = 8.0;

pub fn new(_inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    let (tx, rx) = channel();
    let inbox = Inbox::new();
    let i = inbox.clone();
    std::thread::spawn(move || worker(rx, i));
    _ = tx.send(Cmd::Fetch(0));
    Some(Box::new(Toggles {
        items: Vec::new(),
        only: Vec::new(),
        panel: Toggle::ALL.to_vec(),
        screen: true,
        es: false,
        sz: 12.0,
        st: States::default(),
        read: false,
        awake: false,
        tx,
        inbox,
        seq: 0,
        set_seq: 0,
        shown: Vec::new(),
        hot: None,
        seen: true,
        next: Instant::now() + REFRESH,
        view: data(0.0, &[], &[]),
    }))
}

enum Cmd {
    /// Read every state; the number is the latest `Set` the widget had sent.
    Fetch(u64),
    Set(u64, Toggle, bool),
}

/// Ends when the widget (the Sender) is dropped. Each answer carries the newest `Set` it has
/// seen, so the widget can drop a reading taken before its last change.
fn worker(rx: Receiver<Cmd>, inbox: Inbox<(u64, States)>) {
    unsafe { _ = CoInitializeEx(None, COINIT_MULTITHREADED) }; // WinRT radios, audio endpoints
    while let Ok(first) = rx.recv() {
        let mut seq = 0;
        for c in std::iter::once(first).chain(rx.try_iter()) {
            match c {
                Cmd::Fetch(s) => seq = seq.max(s),
                Cmd::Set(s, t, on) => {
                    seq = seq.max(s);
                    if let Err(e) = toggles::toggle_set(t, on) {
                        eprintln!("toggles: {} → {on}: {e}", t.id());
                    }
                }
            }
        }
        inbox.put((seq, toggles::toggles_state()));
    }
}

struct Toggles {
    /// On the bar, in order (`items`), and those of them shown only while on (`onlyActive`).
    items: Vec<Toggle>,
    only: Vec<Toggle>,
    /// The popover's tiles (`panel`), in the standard order.
    panel: Vec<Toggle>,
    /// Keep awake holds the screen on too (`screen`).
    screen: bool,
    es: bool,
    /// Icon size on the bar.
    sz: f32,
    st: States,
    /// A reading has come back (until then, unknown switches stay off the bar).
    read: bool,
    awake: bool,
    tx: Sender<Cmd>,
    inbox: Inbox<(u64, States)>,
    /// Numbers the `Set`s; readings older than `set_seq` are stale.
    seq: u64,
    set_seq: u64,
    /// The bar's buttons now, left to right.
    shown: Vec<Toggle>,
    hot: Option<usize>,
    seen: bool,
    next: Instant,
    view: WData,
}

impl Drop for Toggles {
    fn drop(&mut self) {
        if self.awake {
            toggles::keep_awake(false, false);
        }
    }
}

/// What the switch looks like now: 0 off, 1 on, 2 on and worth noticing (a mute), 3 unavailable.
fn look(t: Toggle, on: Option<bool>) -> u8 {
    match on {
        None => 3,
        Some(false) => 0,
        Some(true) if matches!(t, Toggle::Mic | Toggle::Mute) => 2,
        Some(true) => 1,
    }
}

/// The icon (24 × 24 stroke path, drawn by toggles.slint) for the switch's state; a slash
/// (` M4.5 4.5l15 15`) marks a muted microphone, Wi-Fi off and hidden desktop icons.
fn icon(t: Toggle, on: bool) -> &'static str {
    match (t, on) {
        (Toggle::Mic, false) => "M12 3.5a2.5 2.5 0 0 1 2.5 2.5v5a2.5 2.5 0 0 1-5 0V6A2.5 2.5 0 0 1 12 3.5z M6.5 11a5.5 5.5 0 0 0 11 0 M12 16.5V20 M9 20h6",
        (Toggle::Mic, true) => "M12 3.5a2.5 2.5 0 0 1 2.5 2.5v5a2.5 2.5 0 0 1-5 0V6A2.5 2.5 0 0 1 12 3.5z M6.5 11a5.5 5.5 0 0 0 11 0 M12 16.5V20 M9 20h6 M4.5 4.5l15 15",
        (Toggle::Mute, false) => "M4 9.5h3.5L12 5.5v13l-4.5-4H4z M15.5 9a4.5 4.5 0 0 1 0 6 M18 6.5a8 8 0 0 1 0 11",
        (Toggle::Mute, true) => "M4 9.5h3.5L12 5.5v13l-4.5-4H4z M16 9.5l5 5 M21 9.5l-5 5",
        (Toggle::Awake, _) => "M5 9.5h11v4.5a5 5 0 0 1-5 5h-1a5 5 0 0 1-5-5z M16 11h1.5a2.5 2.5 0 0 1 0 5H16 M9 3.5c0 1.5 1.5 1.5 1.5 3.5 M12.5 3.5c0 1.5 1.5 1.5 1.5 3.5",
        (Toggle::Dark, _) => "M19.5 14.5A8 8 0 0 1 9.5 4.5a8 8 0 1 0 10 10z",
        (Toggle::Wifi, true) => "M2.5 9a14 14 0 0 1 19 0 M5.5 12.5a9.5 9.5 0 0 1 13 0 M8.7 16a5 5 0 0 1 6.6 0 M12 19.2h.01",
        (Toggle::Wifi, false) => "M2.5 9a14 14 0 0 1 19 0 M5.5 12.5a9.5 9.5 0 0 1 13 0 M8.7 16a5 5 0 0 1 6.6 0 M12 19.2h.01 M4.5 4.5l15 15",
        (Toggle::Bluetooth, _) => "M7 7.5l10 9-5 4.5V3l5 4.5-10 9",
        (Toggle::Desktop, false) => "M3.5 4.5h17v11.5h-17z M9 20h6 M12 16v4 M7 8h2 M7 11h2 M11 8h2",
        (Toggle::Desktop, true) => "M3.5 4.5h17v11.5h-17z M9 20h6 M12 16v4 M4.5 4.5l15 15",
    }
}

fn name(t: Toggle, es: bool) -> &'static str {
    match (t, es) {
        (Toggle::Mic, true) => "Micrófono",
        (Toggle::Mic, false) => "Microphone",
        (Toggle::Mute, true) => "Sonido",
        (Toggle::Mute, false) => "Sound",
        (Toggle::Awake, true) => "No suspender",
        (Toggle::Awake, false) => "Keep awake",
        (Toggle::Dark, true) => "Modo oscuro",
        (Toggle::Dark, false) => "Dark mode",
        (Toggle::Wifi, _) => "Wi-Fi",
        (Toggle::Bluetooth, _) => "Bluetooth",
        (Toggle::Desktop, true) => "Iconos escritorio",
        (Toggle::Desktop, false) => "Desktop icons",
    }
}

/// The tile's second line.
fn status(t: Toggle, on: Option<bool>, es: bool) -> &'static str {
    match (t, on, es) {
        (_, None, true) => "No disponible",
        (_, None, false) => "Unavailable",
        (Toggle::Mic | Toggle::Mute, Some(true), true) => "Silenciado",
        (Toggle::Mic | Toggle::Mute, Some(true), false) => "Muted",
        (Toggle::Mic | Toggle::Mute, Some(false), true) => "Activo",
        (Toggle::Mic | Toggle::Mute, Some(false), false) => "On",
        (Toggle::Desktop, Some(true), true) => "Ocultos",
        (Toggle::Desktop, Some(true), false) => "Hidden",
        (Toggle::Desktop, Some(false), true) => "Visibles",
        (Toggle::Desktop, Some(false), false) => "Shown",
        (_, Some(true), true) => "Activado",
        (_, Some(true), false) => "On",
        (_, Some(false), true) => "Desactivado",
        (_, Some(false), false) => "Off",
    }
}

/// The bar's icon size: the option (12 to 28 px), else the tray's (`trayIconSize`, else its
/// style's: 18 px, Windows 7's 16), so the buttons match the tray's icons beside them.
fn icon_size(own: f32, s: &Settings) -> f32 {
    let z = if own >= 12.0 {
        own
    } else if s.tray_icon_size > 0.0 {
        s.tray_icon_size
    } else if s.tray_style == "win7" {
        16.0
    } else {
        18.0
    };
    z.clamp(12.0, 28.0)
}

/// Toggle ids from an options list, known ones only, each once.
fn parse_ids(ids: &[&str]) -> Vec<Toggle> {
    let mut out = Vec::new();
    for t in ids.iter().filter_map(|&s| Toggle::from_id(s)) {
        if !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

impl Toggles {
    fn on(&self, t: Toggle) -> Option<bool> {
        if t == Toggle::Awake { Some(self.awake) } else { self.st.get(t) }
    }

    fn btn_w(&self) -> f32 {
        self.sz + 2.0 * BTN_PAD
    }

    /// The bar's buttons and the card's view.
    fn build(&mut self) {
        self.shown = self
            .items
            .iter()
            .copied()
            .filter(|&t| match self.on(t) {
                None => false, // not on this PC, or not read yet
                Some(on) => on || !self.only.contains(&t),
            })
            .collect();
        if self.hot.is_some_and(|h| h >= self.shown.len()) {
            self.hot = None;
        }
        let n = self.shown.len();
        let bw = self.btn_w();
        let w = if n == 0 { 0.0 } else { n as f32 * bw + (n - 1) as f32 * BTN_GAP };
        let icons: Vec<&str> = self.shown.iter().map(|&t| icon(t, self.on(t) == Some(true))).collect();
        let mut nums = vec![self.sz, bw, BTN_GAP, self.hot.map_or(-1.0, |h| h as f32)];
        nums.extend(self.shown.iter().map(|&t| look(t, self.on(t)) as f32));
        self.view = data(w, &icons, &nums);
    }

    fn button_at(&self, x: f32) -> Option<usize> {
        let step = self.btn_w() + BTN_GAP;
        let i = (x / step).floor();
        (i >= 0.0 && (i as usize) < self.shown.len() && x - i * step < self.btn_w()).then_some(i as usize)
    }

    /// Flip `t` (shown at once; the worker confirms it).
    fn flip(&mut self, t: Toggle) -> bool {
        if t == Toggle::Awake {
            self.awake = !self.awake;
            toggles::keep_awake(self.awake, self.screen);
        } else {
            let Some(on) = self.st.get(t) else { return false };
            self.st.set(t, !on);
            self.seq += 1;
            self.set_seq = self.seq;
            _ = self.tx.send(Cmd::Set(self.seq, t, !on));
        }
        self.build();
        true
    }

    fn fetch(&mut self) {
        _ = self.tx.send(Cmd::Fetch(self.seq));
        self.next = Instant::now() + REFRESH;
    }
}

impl Widget for Toggles {
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        let o = OPTS.read(&inst.opts);
        self.items = parse_ids(&o.strings("items"));
        self.only = parse_ids(&o.strings("onlyActive"));
        let panel = parse_ids(&o.strings("panel"));
        self.panel = Toggle::ALL.into_iter().filter(|t| panel.contains(t)).collect();
        let screen = o.flag("screen");
        if screen != self.screen && self.awake {
            toggles::keep_awake(true, screen);
        }
        self.screen = screen;
        self.es = is_es(&s.lang);
        self.sz = icon_size(o.num("iconSize"), s);
        self.build();
    }

    fn view(&self) -> WData {
        self.view.clone()
    }

    fn on_event(&mut self, ev: &Event) -> bool {
        let Event::Sound(n) = ev else { return false };
        let old = (self.st.mic, self.st.mute);
        (self.st.mic, self.st.mute) = (n.mic_muted, Some(n.muted));
        if old == (self.st.mic, self.st.mute) {
            return false;
        }
        self.build();
        true
    }

    fn next_wake(&self) -> Option<Instant> {
        let refresh = self.seen.then_some(self.next);
        [self.inbox.due(), refresh].into_iter().flatten().min()
    }

    fn on_wake(&mut self) -> bool {
        let mut changed = false;
        if let Some((seq, st)) = self.inbox.take()
            && seq >= self.set_seq
        {
            changed = st != self.st || !self.read;
            self.st = st;
            self.read = true;
        }
        if self.seen && Instant::now() >= self.next {
            self.fetch();
        }
        if changed {
            self.build();
        }
        changed
    }

    fn input(&mut self, ev: WIn) -> bool {
        match ev {
            WIn::Move(x, _) => {
                let h = self.button_at(x);
                if self.hot.is_none() && h.is_some() {
                    self.fetch(); // fresh states for the popover about to open
                }
                if h == self.hot {
                    return false;
                }
                self.hot = h;
                self.build();
                true
            }
            WIn::Leave => {
                if self.hot.take().is_none() {
                    return false;
                }
                self.build();
                true
            }
            WIn::Up(Button::Left, x, _) => match self.button_at(x).and_then(|i| self.shown.get(i).copied()) {
                Some(t) => self.flip(t),
                None => false,
            },
            _ => false,
        }
    }

    fn pop(&self) -> Option<PopView> {
        let n = self.panel.len();
        if n == 0 {
            return None;
        }
        let cols = n.min(COLS);
        let mut texts: Vec<&str> = Vec::with_capacity(n * 3);
        let mut nums = vec![cols as f32, TILE_W, TILE_H, TILE_GAP, n as f32];
        for &t in &self.panel {
            let on = self.on(t);
            texts.extend([name(t, self.es), status(t, on, self.es), icon(t, on == Some(true))]);
            nums.push(look(t, on) as f32);
        }
        let rows = n.div_ceil(cols);
        let w = cols as f32 * TILE_W + (cols - 1) as f32 * TILE_GAP;
        let h = rows as f32 * TILE_H + (rows - 1) as f32 * TILE_GAP;
        Some(PopView { d: data(0.0, &texts, &nums), w, h })
    }

    fn pop_action(&mut self, id: &str, v: f32) -> bool {
        match (id, self.panel.get(v as usize)) {
            ("t", Some(&t)) => self.flip(t),
            _ => false,
        }
    }

    fn seen(&mut self, on: bool) {
        self.seen = on;
        if on {
            self.fetch();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_looks() {
        assert_eq!(parse_ids(&["dark", "nope", "mic", "dark"]), [Toggle::Dark, Toggle::Mic]);
        assert_eq!((look(Toggle::Mic, Some(true)), look(Toggle::Dark, Some(true)), look(Toggle::Wifi, None)), (2, 1, 3));
        assert!(icon(Toggle::Mic, true).ends_with("l15 15") && !icon(Toggle::Mic, false).contains("l15 15"));
    }

    #[test]
    fn icon_sizes() {
        let mut s = Settings { tray_style: "modern".into(), tray_icon_size: 0.0, ..Settings::default() };
        assert_eq!(icon_size(0.0, &s), 18.0); // auto: the tray's
        s.tray_icon_size = 24.0;
        assert_eq!(icon_size(0.0, &s), 24.0);
        assert_eq!(icon_size(14.0, &s), 14.0); // its own
        assert_eq!(icon_size(40.0, &s), 28.0);
        s.tray_icon_size = 0.0;
        s.tray_style = "win7".into();
        assert_eq!(icon_size(0.0, &s), 16.0);
    }
}
