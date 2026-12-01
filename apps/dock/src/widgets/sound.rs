//! The sound widget (src/lib/widgets/sound/): speaker (click: mute / open the mixer / nothing, wheel:
//! volume, optional % / slider / device name), optional mic button, and a popover with the master
//! slider, the output devices, the mic and the per-app mixer, every part of it switchable.
//! Volume / mutes arrive as `Event::Sound` (lumbak_core::media::volume pushes them on Windows' notifications,
//! never polled). Devices and apps have no events: they are read (on the worker) when the pointer
//! enters the card and again on every pushed change while the popover can be up.
//! Every COM call (reads, writes, output switch) runs on one worker thread per widget; its answers
//! come back through an `Inbox`, with the apps' icons (their exe's, `shell::apps::source_icon`)
//! resampled into one atlas there. The card's pointer input is hit-tested here (`input`). The
//! popover's geometry, hover and hit areas live only in sound.slint (`SoundPop`), whose TouchAreas
//! send `action(id, v)`s (`pop_action`: ids documented there); `pop_input` only tracks whether the
//! pointer is on the popover and takes its wheel.
use super::schema::Schema;
use super::{Inbox, PopView, WIn, Widget, data, text_w};
use crate::lang::is_es;
use crate::platform::{Button, resample};
use crate::ui::WData;
use lumbak_core::bus::Event;
use lumbak_core::media::volume::{self, App, Sound};
use lumbak_core::settings::{Settings, WidgetInstance};
use lumbak_core::shell::apps;
use serde_json::Value;
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::collections::HashMap;
use std::sync::LazyLock;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

/// This type's options (Settings reads the same file).
static OPTS: LazyLock<Schema> = LazyLock::new(|| Schema::parse(include_str!("../../../settings/src/lib/widgets/sound/options.json")));

pub fn new(_inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    let (tx, rx) = channel();
    let inbox = Inbox::new();
    let i = inbox.clone();
    std::thread::spawn(move || worker(rx, i));
    _ = tx.send(Cmd::Fetch(false)); // the first reading; it also starts the core's event thread
    Some(Box::new(SoundW {
        o: parse(&Value::Null),
        es: false,
        system: "System sounds",
        sz: 12.0,
        fs: 12.0,
        numw: 0.0,
        tx,
        inbox,
        s: None,
        busy: Instant::now(),
        hovered: false,
        over: false,
        hov: 0,
        cdrag: false,
        b1: 0.0,
        b2: 0.0,
        sx: 0.0,
        sw: 0.0,
        devname: String::new(),
        devw: 0.0,
        view: None,
        icons: Image::default(),
        icon_px: 0,
        has_icon: Vec::new(),
    }))
}

enum Cmd {
    /// Read the state (true: with devices and apps).
    Fetch(bool),
    Set { mic: bool, app: Option<String>, volume: Option<f32>, muted: Option<bool> },
    Output(String),
}

/// A burst (slider drag, wheel) leaves several Sets for the same target: merge them, the later
/// value wins. Fetches merge too (details if any asked for them).
fn coalesce(cmds: Vec<Cmd>) -> Vec<Cmd> {
    let mut out: Vec<Cmd> = Vec::with_capacity(cmds.len());
    for c in cmds {
        match c {
            Cmd::Set { mic, app, volume, muted } => {
                let old = out.iter_mut().find_map(|o| match o {
                    Cmd::Set { mic: m, app: a, volume, muted } if *m == mic && *a == app => Some((volume, muted)),
                    _ => None,
                });
                match old {
                    Some((v, m)) => {
                        *v = volume.or(*v);
                        *m = muted.or(*m);
                    }
                    None => out.push(Cmd::Set { mic, app, volume, muted }),
                }
            }
            Cmd::Fetch(d) => match out.iter_mut().find_map(|o| if let Cmd::Fetch(x) = o { Some(x) } else { None }) {
                Some(x) => *x |= d,
                None => out.push(Cmd::Fetch(d)),
            },
            o => out.push(o),
        }
    }
    out
}

/// The apps' icons: one `px`-square cell per app of `Sound::apps`, in its order, stacked
/// vertically (SoundPop clips each out of `d.img`), and which apps have one.
struct Icons {
    px: u32,
    has: Vec<bool>,
    atlas: Option<SharedPixelBuffer<Rgba8Pixel>>,
}

/// A worker's reading (`details`: with devices and apps, and then the apps' icons too).
struct Got {
    details: bool,
    s: Sound,
    icons: Option<Icons>,
}

/// Size of an app's icon in the popover, logical px.
const ICON: f32 = 16.0;

fn worker(rx: Receiver<Cmd>, inbox: Inbox<Got>) {
    // Drawn 1:1 (platform/resample.rs) at the system DPI, like the media widget's atlas.
    let k = (unsafe { windows::Win32::UI::HiDpi::GetDpiForSystem() } as f32 / 96.0).max(1.0);
    let px = (ICON * k).round() as u32;
    // Each exe's icon, resampled to `px` once (None: it has none).
    let mut cache: HashMap<String, Option<Vec<u8>>> = HashMap::new();
    let mut fetch = |details: bool| {
        if let Some(s) = volume::sound_state(details) {
            let icons = details.then(|| icons(&s.apps, px, &mut cache));
            inbox.put(Got { details, s, icons });
        }
    };
    // Ends when the widget (the Sender) is dropped.
    while let Ok(first) = rx.recv() {
        let mut batch = vec![first];
        batch.extend(rx.try_iter());
        for c in coalesce(batch) {
            match c {
                Cmd::Fetch(d) => fetch(d),
                Cmd::Set { mic, app, volume, muted } => volume::sound_set(if mic { volume::Target::Mic } else { volume::Target::Output }, app, volume, muted),
                Cmd::Output(id) => {
                    _ = volume::sound_output(id);
                    fetch(true);
                }
            }
        }
    }
}

/// The atlas of the icons of `list`'s apps. Exes not seen before are read on a thread of their
/// own: the shell wants an STA, this worker's COM is volume.rs's MTA.
fn icons(list: &[App], px: u32, cache: &mut HashMap<String, Option<Vec<u8>>>) -> Icons {
    let new: Vec<String> = list.iter().filter(|a| !a.path.is_empty() && !cache.contains_key(&a.path)).map(|a| a.path.clone()).collect();
    if !new.is_empty() {
        let got = std::thread::spawn(move || new.into_iter().map(|p| (apps::source_icon(&p), p)).collect::<Vec<_>>()).join().unwrap_or_default();
        for (icon, path) in got {
            let cell = icon.map(|i| {
                let (w, h, rgba) = &*i;
                resample::resize(rgba, *w, *h, px, px).as_bytes().to_vec()
            });
            cache.insert(path, cell);
        }
    }
    let has: Vec<bool> = list.iter().map(|a| matches!(cache.get(&a.path), Some(Some(_)))).collect();
    let atlas = has.contains(&true).then(|| {
        let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(px, px * list.len() as u32);
        let cell = (px * px * 4) as usize;
        let bytes = buf.make_mut_bytes();
        for (i, a) in list.iter().enumerate() {
            if let Some(Some(c)) = cache.get(&a.path) {
                bytes[i * cell..][..cell].copy_from_slice(c);
            }
        }
        buf
    });
    Icons { px, has, atlas }
}

/// Options (src/lib/widgets/sound/options.json): card ones at the top level, popover ones in `hover`.
/// A missing key or a wrong type keeps its default.
#[derive(Clone, Debug, PartialEq)]
struct Opts {
    show_value: bool,
    show_mic: bool,
    show_slider: bool,
    slider_w: f32,
    show_device: bool,
    /// 0 waves, 1 plain (no waves), 2 filled.
    icon: u8,
    click: Click,
    wheel: bool,
    step: f32,
    hover: Hover,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Click {
    Mute,
    Settings,
    None,
}

#[derive(Clone, Debug, PartialEq)]
struct Hover {
    /// The header: the output in use.
    head: bool,
    /// The master block: the speaker mutes on click, the slider, the number; the block is there
    /// if any is on.
    mute: bool,
    slider: bool,
    value: bool,
    /// The list of outputs to pick from (with more than one).
    devices: bool,
    mic: bool,
    apps: bool,
    app_mute: bool,
    app_value: bool,
    /// 0 = all.
    apps_max: usize,
    wheel: bool,
    step: f32,
}

impl Hover {
    fn master(&self) -> bool {
        self.mute || self.slider || self.value
    }
}

fn parse(opts: &Value) -> Opts {
    let o = OPTS.read(opts);
    let h = o.obj("hover");
    Opts {
        show_value: o.flag("showValue"),
        show_mic: o.flag("showMic"),
        show_slider: o.flag("showSlider"),
        slider_w: o.num("sliderWidth"),
        show_device: o.flag("showDevice"),
        icon: o.pick("icon") as u8,
        click: match o.str("click") {
            "settings" => Click::Settings,
            "none" => Click::None,
            _ => Click::Mute,
        },
        wheel: o.flag("wheel"),
        step: o.num("wheelStep") / 100.0,
        hover: Hover {
            head: h.flag("head"),
            mute: h.flag("mute"),
            slider: h.flag("slider"),
            value: h.flag("value"),
            devices: h.flag("devices"),
            mic: h.flag("mic"),
            apps: h.flag("apps"),
            app_mute: h.flag("appMute"),
            app_value: h.flag("appValue"),
            apps_max: h.num("appsMax") as usize,
            wheel: h.flag("wheel"),
            step: h.num("wheelStep") / 100.0,
        },
    }
}

// Popover layout (px, content box), the same blocks as the display widget's popover: a 20 px
// header (dot, output device), then blocks 14 px apart: a slider is an 18 px label row (icon,
// label, value) and a 16 px track; the outputs are a 16 px caption over a rounded container with
// a 26 px row per device; the mic is a 22 px switch row; the apps come under a rule and a 16 px
// caption, one slider block each (the app's icon in the label row), 10 px apart. The y's and the
// height go to sound.slint, which draws and hit-tests everything inside them. Settings' preview
// (src/lib/widgets/sound/View.svelte) copies these numbers.
const POP_W: f32 = 260.0;
const HEAD: f32 = 20.0;
const GAP: f32 = 14.0;
const LBL: f32 = 18.0;
const TRACK_H: f32 = 16.0;
const SW_ROW: f32 = 22.0;
const CAPTION: f32 = 16.0;
/// An app's block (label row, track) and the 10 px under it.
const APP_PITCH: f32 = LBL + 4.0 + TRACK_H + 10.0;
/// A device's row in the output list, and the container's padding.
const DEV_ROW: f32 = 26.0;
const DEV_PAD: f32 = 3.0;
const DEV_MAX: f32 = 110.0;

struct Geo {
    master_y: f32,
    /// The outputs' caption (the container is 22 px under it).
    list_y: f32,
    mic_y: f32,
    /// The rule above the apps (when something is above it) and the first app block.
    rule_y: f32,
    apps0: f32,
    rule: bool,
    h: f32,
}

fn geo(o: &Hover, has_head: bool, has_list: bool, has_mic: bool, ndev: usize, napps: usize) -> Geo {
    let mut y = if has_head { HEAD + GAP } else { 0.0 };
    let master_y = y;
    if o.master() {
        y += LBL + if o.slider { 4.0 + TRACK_H } else { 0.0 } + GAP;
    }
    let list_y = y;
    if has_list {
        y += 22.0 + ndev as f32 * DEV_ROW + 2.0 * DEV_PAD + GAP;
    }
    let mic_y = y;
    if has_mic {
        y += SW_ROW + GAP;
    }
    // Every block above added its gap: the content ends one gap earlier.
    let mut h = if y > 0.0 { y - GAP } else { 0.0 };
    let rule = napps > 0 && h > 0.0;
    let rule_y = h + 12.0;
    let mut apps0 = 0.0;
    if napps > 0 {
        let cap_y = if rule { rule_y + 14.0 } else { 0.0 };
        apps0 = cap_y + CAPTION + 6.0;
        h = apps0 + APP_PITCH * napps as f32 - 10.0;
    }
    Geo { master_y, list_y, mic_y, rule_y, apps0, rule, h }
}

/// Slider value for a pointer at `x` on a track spanning x0..x1 (the knob's centre travels 7 px in;
/// SoundPop's `slider-v` is the same for the popover's sliders; the card's slider has a 12 px knob).
fn slider_value(x: f32, x0: f32, x1: f32) -> f32 {
    ((x - x0 - 6.0) / (x1 - x0 - 12.0).max(1.0)).clamp(0.0, 1.0)
}

struct SoundW {
    o: Opts,
    es: bool,
    system: &'static str,
    /// Speaker glyph, font and number-column sizes (from `icon_size`).
    sz: f32,
    fs: f32,
    numw: f32,
    tx: Sender<Cmd>,
    inbox: Inbox<(bool, Sound)>,
    s: Option<Sound>,
    /// Just changed something here: older pushes must not move the sliders back.
    busy: Instant,
    hovered: bool,
    /// The pointer is on the popover.
    over: bool,
    /// Card: hovered part (1 speaker, 2 mic, 3 slider). (The popover's hover is Slint's.)
    hov: u32,
    /// Dragging the card's slider.
    cdrag: bool,
    b1: f32,
    b2: f32,
    /// The card slider's x and width (0 = none).
    sx: f32,
    sw: f32,
    /// The device name the card shows (when asked) and its width.
    devname: String,
    devw: f32,
    view: Option<WData>,
    /// The popover's app icons (`Icons::atlas` as an image), their cell size, which apps have one.
    icons: Image,
    icon_px: u32,
    has_icon: Vec<bool>,
}

impl Widget for SoundW {
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        self.o = parse(&inst.opts);
        self.es = is_es(&s.lang);
        self.system = if self.es { "Sonidos del sistema" } else { "System sounds" };
        self.sz = super::scale(s) * 0.5;
        self.fs = super::text_px(super::scale(s));
        self.numw = text_w("0000", self.fs, 400); // min-width: 4ch
        self.devname.clear();
        if self.o.show_device {
            _ = self.tx.send(Cmd::Fetch(true)); // the device name needs the details
        }
        self.build();
    }

    fn view(&self) -> WData {
        self.view.clone().unwrap_or_else(|| data(0.0, &[], &[]))
    }

    fn on_event(&mut self, ev: &Event) -> bool {
        let Event::Sound(n) = ev else { return false };
        if Instant::now() < self.busy {
            // ponytail: a push inside our own 400 ms window is dropped, so an outside change that
            // lands exactly then is missed until the next one.
            return false;
        }
        let changed = match &mut self.s {
            Some(s) => {
                let c = (s.volume, s.muted, s.mic_muted) != (n.volume, n.muted, n.mic_muted);
                (s.volume, s.muted, s.mic_muted) = (n.volume, n.muted, n.mic_muted);
                c
            }
            None => {
                self.s = Some(n.clone());
                true
            }
        };
        if self.hovered || self.over || self.o.show_device {
            // ponytail: devices / apps have no events in core: re-read on each pushed change while
            // the popover can be up (a change of only the per-app volumes elsewhere shows up on the next hover).
            _ = self.tx.send(Cmd::Fetch(true));
        }
        if changed {
            self.build();
        }
        changed
    }

    fn next_wake(&self) -> Option<Instant> {
        self.inbox.due()
    }

    fn on_wake(&mut self) -> bool {
        let Some(Got { details, s: n, icons }) = self.inbox.take() else { return false };
        if let Some(i) = icons {
            // In the order of the apps that come with them.
            self.icons = i.atlas.map(Image::from_rgba8).unwrap_or_default();
            (self.icon_px, self.has_icon) = (i.px, i.has);
        }
        let busy = Instant::now() < self.busy;
        match &mut self.s {
            Some(s) if !details => {
                if !busy {
                    (s.volume, s.muted, s.mic_muted) = (n.volume, n.muted, n.mic_muted);
                }
            }
            Some(s) => {
                let keep = busy.then_some((s.volume, s.muted));
                *s = n;
                if let Some((v, m)) = keep {
                    (s.volume, s.muted) = (v, m);
                }
            }
            None => self.s = Some(n),
        }
        self.build();
        true
    }

    fn input(&mut self, ev: WIn) -> bool {
        match ev {
            WIn::Move(x, _) => {
                if !self.hovered {
                    self.hovered = true;
                    _ = self.tx.send(Cmd::Fetch(true));
                }
                let moved = self.cdrag && self.card_drag(x);
                let h = self.card_hit(x);
                self.set_hov(h) || moved
            }
            WIn::Leave => {
                self.hovered = false;
                self.cdrag = false;
                self.set_hov(0)
            }
            WIn::Down(Button::Left, x, _) if self.card_hit(x) == 3 => {
                self.cdrag = true;
                self.card_drag(x)
            }
            WIn::Up(Button::Left, x, _) => {
                if std::mem::take(&mut self.cdrag) {
                    return false;
                }
                match self.card_hit(x) {
                    1 => match self.o.click {
                        Click::Mute => self.mute(),
                        Click::Settings => {
                            // The Windows volume mixer.
                            lumbak_core::shell::apps::launch("ms-settings:apps-volume".into());
                            false
                        }
                        Click::None => false,
                    },
                    2 => self.mic(),
                    _ => false,
                }
            }
            WIn::Wheel(d, ..) if d != 0 && self.o.wheel => self.step(self.o.step, d),
            _ => false,
        }
    }

    fn pop(&self) -> Option<PopView> {
        let s = self.s.as_ref()?;
        let o = &self.o.hover;
        let cur = s.devices.iter().position(|d| d.active);
        // The header names the output in use; with several, the list picks one.
        let has_list = o.devices && s.devices.len() > 1 && cur.is_some();
        let has_head = o.head && cur.is_some();
        let has_mic = o.mic && s.mic_muted.is_some();
        let napps = self.napps();
        let g = geo(o, has_head, has_list, has_mic, s.devices.len(), napps);
        if g.h <= 0.0 {
            return None;
        }
        let names: Vec<&str> = s.apps.iter().take(napps).map(|a| if a.name.is_empty() { self.system } else { a.label.as_str() }).collect();
        let mic_muted = s.mic_muted == Some(true);
        let mut st: Vec<&str> = vec![cur.map_or("", |i| &s.devices[i].name)];
        st.extend(s.devices.iter().map(|d| d.name.as_str()));
        st.extend(names);
        st.push(if self.es { "Micrófono" } else { "Microphone" });
        st.push(if self.es { "Aplicaciones" } else { "Apps" });
        st.push(if self.es { "Volumen" } else { "Volume" });
        st.push(if self.es { "Salida" } else { "Output" });
        let b = |v: bool| v as u8 as f32;
        let mut n = vec![
            s.volume,
            b(s.muted),
            s.devices.len() as f32,
            0.0, // unused (was: the device list is open)
            napps as f32,
            b(has_head),
            b(has_list),
            g.list_y,
            g.master_y,
            g.rule_y,
            self.pop_numw(),
            cur.unwrap_or(0) as f32,
            b(o.master()),
            b(o.mute),
            b(o.slider),
            b(o.value),
            b(has_mic),
            g.mic_y,
            b(mic_muted),
            b(o.app_mute),
            b(o.app_value),
            g.apps0,
            b(g.rule),
            self.icon_px as f32,
        ];
        for (i, a) in s.apps.iter().take(napps).enumerate() {
            n.extend([a.volume, b(a.muted), b(self.has_icon.get(i).copied().unwrap_or(false))]);
        }
        let mut d = data(0.0, &st, &n);
        d.img = self.icons.clone();
        Some(PopView { d, w: POP_W, h: g.h })
    }

    /// Where the pointer is and the wheel; clicks and drags come as `pop_action`s (a slider drag
    /// ends in Slint: on release or when the pointer leaves the popover).
    fn pop_input(&mut self, ev: WIn) -> bool {
        match ev {
            WIn::Move(..) | WIn::Down(..) => {
                self.over = true;
                false
            }
            WIn::Leave => {
                self.over = false;
                false
            }
            WIn::Wheel(d, ..) if d != 0 && self.o.hover.wheel => self.step(self.o.hover.step, d),
            _ => false,
        }
    }

    /// SoundPop's TouchAreas (ids and values: sound.slint's header).
    fn pop_action(&mut self, id: &str, v: f32) -> bool {
        let (id, arg) = id.split_once(':').unwrap_or((id, ""));
        let i = v as usize; // an index for "dev" / "app-mute"
        match id {
            "mute" => self.mute(),
            "mic" => self.mic(),
            "dev" => self.pick(i),
            "app-mute" => self.app_mute(i),
            "master" => self.volume(v),
            // Slint may write the index as "2" or "2.0".
            "app-vol" => arg.parse::<f32>().is_ok_and(|n| self.app_volume(n as usize, v)),
            _ => false,
        }
    }
}

impl SoundW {
    /// Apps shown in the popover.
    fn napps(&self) -> usize {
        let o = &self.o.hover;
        let n = self.s.as_ref().map_or(0, |s| s.apps.len());
        if !o.apps {
            0
        } else if o.apps_max > 0 {
            n.min(o.apps_max)
        } else {
            n
        }
    }

    /// Re-measure and rebuild the card's view.
    fn build(&mut self) {
        let (text, waves, mic) = match &self.s {
            Some(s) => {
                let pct = (s.volume * 100.0).round() as i32;
                let waves = if self.o.icon == 1 || s.muted || pct == 0 { 0 } else if pct < 50 { 1 } else { 2 };
                (format!("{pct}%"), waves, if self.o.show_mic { s.mic_muted.map_or(0, |m| 1 + m as u8) } else { 0 })
            }
            None => ("—".to_owned(), 0, 0),
        };
        let name = match &self.s {
            Some(s) if self.o.show_device => s.devices.iter().find(|d| d.active).map(|d| d.name.clone()).unwrap_or_default(),
            _ => String::new(),
        };
        if name != self.devname {
            self.devw = if name.is_empty() { 0.0 } else { text_w(&name, self.fs, 400).min(DEV_MAX) };
            self.devname = name;
        }
        // `.sound button`: padding 8, gap 6 between the parts (number min-width 4ch).
        let mut x = 8.0 + self.sz;
        let (mut sx, mut vx, mut dx) = (-1.0, -1.0, -1.0);
        self.sw = 0.0;
        if self.o.show_slider {
            x += 6.0;
            (sx, self.sw) = (x, self.o.slider_w);
            x += self.sw;
        }
        self.sx = sx;
        if self.o.show_value {
            x += 6.0;
            vx = x;
            x += self.numw;
        }
        if self.devw > 0.0 {
            x += 6.0;
            dx = x;
            x += self.devw;
        }
        self.b1 = x + 8.0;
        self.b2 = if mic > 0 { 16.0 + self.sz } else { 0.0 };
        let w = self.b1 + if mic > 0 { 2.0 + self.b2 } else { 0.0 };
        let (muted, vol) = self.s.as_ref().map_or((false, 0.0), |s| (s.muted, s.volume));
        let n = [
            waves as f32,
            muted as u8 as f32,
            self.b1,
            mic as f32,
            self.b2,
            self.sz,
            self.fs,
            self.hov as f32,
            self.o.icon as f32,
            sx,
            self.sw,
            vx,
            dx,
            self.devw,
            vol,
        ];
        self.view = Some(data(w, &[&text, &self.devname], &n));
    }

    fn card_hit(&self, x: f32) -> u32 {
        if self.sw > 0.0 && (self.sx..self.sx + self.sw).contains(&x) {
            3
        } else if x < self.b1 {
            if self.o.click == Click::None { 0 } else { 1 }
        } else if self.b2 > 0.0 && x >= self.b1 + 2.0 && x < self.b1 + 2.0 + self.b2 {
            2
        } else {
            0
        }
    }

    fn card_drag(&mut self, x: f32) -> bool {
        self.volume(slider_value(x, self.sx, self.sx + self.sw))
    }

    fn set_hov(&mut self, h: u32) -> bool {
        let c = h != self.hov;
        if c {
            self.hov = h;
            self.build();
        }
        c
    }

    fn pop_numw(&self) -> f32 {
        // 3 digits at 12.5 px / 700, the percentage's widest content;
        text_w("100", 12.5, 700)
    }

    fn settle(&mut self) {
        self.busy = Instant::now() + Duration::from_millis(400);
    }

    /// A wheel notch (`d`: positive = up) moves the volume by `step`.
    fn step(&mut self, step: f32, d: i32) -> bool {
        match self.s.as_ref() {
            Some(s) => {
                let v = s.volume + step * d.signum() as f32;
                self.volume(v)
            }
            None => false,
        }
    }

    fn mute(&mut self) -> bool {
        let Some(s) = &mut self.s else { return false };
        s.muted = !s.muted;
        _ = self.tx.send(Cmd::Set { mic: false, app: None, volume: None, muted: Some(s.muted) });
        self.settle();
        self.build();
        true
    }

    fn mic(&mut self) -> bool {
        let Some(m) = self.s.as_mut().and_then(|s| s.mic_muted.as_mut()) else { return false };
        *m = !*m;
        _ = self.tx.send(Cmd::Set { mic: true, app: None, volume: None, muted: Some(*m) });
        self.settle();
        self.build();
        true
    }

    /// Moving the volume of a muted output unmutes it, like the volume keys do.
    fn volume(&mut self, v: f32) -> bool {
        let Some(s) = &mut self.s else { return false };
        s.volume = v.clamp(0.0, 1.0);
        s.muted = false;
        _ = self.tx.send(Cmd::Set { mic: false, app: None, volume: Some(s.volume), muted: Some(false) });
        self.settle();
        self.build();
        true
    }

    fn app_mute(&mut self, i: usize) -> bool {
        let Some(a) = self.s.as_mut().and_then(|s| s.apps.get_mut(i)) else { return false };
        a.muted = !a.muted;
        _ = self.tx.send(Cmd::Set { mic: false, app: Some(a.name.clone()), volume: None, muted: Some(a.muted) });
        self.settle();
        true
    }

    fn pick(&mut self, i: usize) -> bool {
        let Some(s) = &mut self.s else { return false };
        let Some(id) = s.devices.get(i).map(|d| d.id.clone()) else { return false };
        for (j, d) in s.devices.iter_mut().enumerate() {
            d.active = j == i;
        }
        _ = self.tx.send(Cmd::Output(id));
        true
    }

    /// An app's slider (`v` 0..1, from Slint) moved: unmutes it, like the master's.
    fn app_volume(&mut self, i: usize, v: f32) -> bool {
        let v = v.clamp(0.0, 1.0);
        let Some(a) = self.s.as_mut().and_then(|s| s.apps.get_mut(i)) else { return false };
        (a.volume, a.muted) = (v, false);
        _ = self.tx.send(Cmd::Set { mic: false, app: Some(a.name.clone()), volume: Some(v), muted: Some(false) });
        self.settle();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn opts() {
        // Defaults reproduce the old look.
        let d = parse(&Value::Null);
        assert!(d.show_value && !d.show_mic && !d.show_slider && !d.show_device && d.wheel);
        assert_eq!((d.click, d.icon, d.step), (Click::Mute, 0, 0.02));
        assert!(d.hover.head && d.hover.mute && d.hover.slider && d.hover.value && d.hover.devices && d.hover.apps && !d.hover.mic);
        assert_eq!(parse(&json!({ "hover": 3, "showValue": "x" })), d);
        // Old flat options keep working; wrong types fall back key by key.
        let o = parse(&json!({ "showValue": false, "showMic": true, "sliderWidth": 999, "icon": "filled", "click": "none", "wheelStep": "big",
            "hover": { "mic": true, "appsMax": 2, "wheelStep": 5, "slider": 1, "devices": false } }));
        assert!(!o.show_value && o.show_mic);
        assert_eq!((o.slider_w, o.icon, o.click, o.step), (200.0, 2, Click::None, 0.02));
        assert!(o.hover.mic && !o.hover.devices && o.hover.slider);
        assert_eq!((o.hover.apps_max, o.hover.step), (2, 0.05));
    }

    #[test]
    fn schema_defaults() {
        let o = OPTS.read(&json!({}));
        assert!(o.flag("showValue") && o.flag("wheel") && !o.flag("showMic") && !o.flag("showSlider") && !o.flag("showDevice"));
        assert_eq!((o.num("sliderWidth"), o.num("wheelStep")), (80.0, 2.0));
        assert_eq!((o.str("icon"), o.pick("icon"), o.str("click"), o.pick("click")), ("waves", 0, "mute", 0));
        let h = o.obj("hover");
        assert!(h.flag("head") && h.flag("mute") && h.flag("slider") && h.flag("value") && h.flag("devices") && h.flag("apps") && h.flag("appMute") && h.flag("appValue") && h.flag("wheel"));
        assert!(!h.flag("mic"));
        assert_eq!((h.num("appsMax"), h.num("wheelStep")), (0.0, 2.0));
    }

    #[test]
    fn logic() {
        // A drag's Sets merge into one, the latest value wins; other targets stay apart.
        let set = |mic, app: Option<&str>, volume, muted| Cmd::Set { mic, app: app.map(Into::into), volume, muted };
        let out = coalesce(vec![
            set(false, None, Some(0.2), Some(false)),
            Cmd::Fetch(false),
            set(false, None, Some(0.5), None),
            set(true, None, None, Some(true)),
            Cmd::Fetch(true),
            set(false, Some("x"), Some(0.1), None),
        ]);
        assert_eq!(out.len(), 4);
        assert!(matches!(&out[0], Cmd::Set { volume: Some(v), muted: Some(false), .. } if *v == 0.5));
        assert!(matches!(&out[1], Cmd::Fetch(true)));
        // Slider: thumb centre 6 px in from each end of the track.
        assert_eq!((slider_value(0.0, 40.0, 240.0), slider_value(46.0, 40.0, 240.0), slider_value(500.0, 40.0, 240.0)), (0.0, 0.0, 1.0));
        assert!((slider_value(140.0, 40.0, 240.0) - 0.5).abs() < 1e-6);
        // Panel height: the master block (label row + track) alone, then + header, + output list, + 4 apps.
        let h = parse(&Value::Null).hover;
        assert_eq!(geo(&h, false, false, false, 0, 0).h, 38.0);
        assert_eq!(geo(&h, true, false, false, 0, 0).h, 20.0 + 14.0 + 38.0);
        // Outputs: a caption, then a container with a 26 px row each and 3 px around.
        assert_eq!(geo(&h, false, true, false, 3, 0).h, 38.0 + 14.0 + 22.0 + 78.0 + 6.0);
        // Apps: a rule 12 px under the last block, a caption, then 48 px blocks.
        let g = geo(&h, true, false, false, 1, 4);
        assert_eq!((g.rule, g.rule_y, g.apps0, g.h), (true, 84.0, 120.0, 120.0 + 4.0 * 48.0 - 10.0));
        // A mic row sits under the master block; without any block above, the apps start at the top.
        assert_eq!(geo(&h, false, false, true, 1, 0).h, 38.0 + 14.0 + 22.0);
        let bare = Hover { mute: false, slider: false, value: false, ..h };
        assert_eq!(geo(&bare, false, false, false, 0, 0).h, 0.0);
        let g = geo(&bare, false, false, false, 0, 2);
        assert_eq!((g.rule, g.apps0, g.h), (false, 22.0, 22.0 + 2.0 * 48.0 - 10.0));
    }
}
