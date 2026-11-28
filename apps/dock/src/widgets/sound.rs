//! P5 sound (src/lib/widgets/sound/): speaker (click: mute / open the mixer / nothing, wheel:
//! volume, optional % / slider / device name), optional mic button, and a popover with the master
//! slider, the output devices, the mic and the per-app mixer, every part of it switchable.
//! Volume / mutes arrive as `Event::Sound` (lumbak_core::media::volume pushes them on Windows' notifications,
//! never polled). Devices and apps have no events: they are read (on the worker) when the pointer
//! enters the card and again on every pushed change while the popover can be up.
//! Every COM call (reads, writes, output switch) runs on one worker thread per widget; its answers
//! come back through an `Inbox`. Pointer actions are handled here (`input` / `pop_input`).
use super::{Inbox, PopView, WIn, Widget, data, text_w};
use crate::platform::Button;
use crate::ui::WData;
use lumbak_core::bus::Event;
use lumbak_core::settings::{Settings, WidgetInstance};
use lumbak_core::media::volume::{self, Sound};
use serde_json::Value;
use std::os::windows::process::CommandExt;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};
use windows::Win32::Globalization::GetUserDefaultLocaleName;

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
        picking: false,
        hov_pop: 0,
        drag: None,
        cdrag: false,
        b1: 0.0,
        b2: 0.0,
        sx: 0.0,
        sw: 0.0,
        devname: String::new(),
        devw: 0.0,
        view: None,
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

fn worker(rx: Receiver<Cmd>, inbox: Inbox<(bool, Sound)>) {
    let fetch = |details| {
        if let Some(s) = volume::sound_state(details) {
            inbox.put((details, s));
        }
    };
    // Ends when the widget (the Sender) is dropped.
    while let Ok(first) = rx.recv() {
        let mut batch = vec![first];
        batch.extend(rx.try_iter());
        for c in coalesce(batch) {
            match c {
                Cmd::Fetch(d) => fetch(d),
                Cmd::Set { mic, app, volume, muted } => volume::sound_set(if mic { "mic" } else { "output" }.into(), app, volume, muted),
                Cmd::Output(id) => {
                    _ = volume::sound_output(id);
                    fetch(true);
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Drag {
    Master,
    App(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hit {
    None,
    Mute,
    Master,
    Cur,
    Mic,
    Dev(usize),
    AppMute(usize),
    AppSlider(usize),
}

/// Options (src/lib/widgets/sound/index.ts): card ones at the top level, popover ones in `hover`.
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
    /// The round mute button, the slider and the number of the master row; the row exists if any is on.
    mute: bool,
    slider: bool,
    value: bool,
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

fn parse(o: &Value) -> Opts {
    fn b(o: &Value, k: &str, d: bool) -> bool {
        o.get(k).and_then(Value::as_bool).unwrap_or(d)
    }
    fn n(o: &Value, k: &str, d: f32, lo: f32, hi: f32) -> f32 {
        o.get(k).and_then(Value::as_f64).map_or(d, |v| (v as f32).clamp(lo, hi))
    }
    fn st<'a>(o: &'a Value, k: &str) -> Option<&'a str> {
        o.get(k).and_then(Value::as_str)
    }
    let h = o.get("hover").filter(|h| h.is_object()).unwrap_or(&Value::Null);
    Opts {
        show_value: b(o, "showValue", true),
        show_mic: b(o, "showMic", false),
        show_slider: b(o, "showSlider", false),
        slider_w: n(o, "sliderWidth", 80.0, 40.0, 200.0).round(),
        show_device: b(o, "showDevice", false),
        icon: match st(o, "icon") {
            Some("plain") => 1,
            Some("filled") => 2,
            _ => 0,
        },
        click: match st(o, "click") {
            Some("settings") => Click::Settings,
            Some("none") => Click::None,
            _ => Click::Mute,
        },
        wheel: b(o, "wheel", true),
        step: n(o, "wheelStep", 2.0, 1.0, 20.0).round() / 100.0,
        hover: Hover {
            mute: b(h, "mute", true),
            slider: b(h, "slider", true),
            value: b(h, "value", true),
            devices: b(h, "devices", true),
            mic: b(h, "mic", false),
            apps: b(h, "apps", true),
            app_mute: b(h, "appMute", true),
            app_value: b(h, "appValue", true),
            apps_max: n(h, "appsMax", 0.0, 0.0, 12.0) as usize,
            wheel: b(h, "wheel", true),
            step: n(h, "wheelStep", 2.0, 1.0, 20.0).round() / 100.0,
        },
    }
}

// Popover geometry (px, content box). View.svelte's .panel: gap 8, 32 px master row, 30 px device
// and mic rows, apps under a 1 px rule + 8 px padding, 30 px rows 6 px apart.
const POP_W: f32 = 240.0;
const ROW: f32 = 30.0;
const APP_PITCH: f32 = 36.0;
const DEV_MAX: f32 = 110.0;

struct Geo {
    cur_y: f32,
    devs_y: f32,
    mic_y: f32,
    /// The rule above the apps (when something is above it) and the first app row.
    apps_y: f32,
    apps0: f32,
    rule: bool,
    h: f32,
}

/// The device list unfolds as an overlay over what is under the device row, and the popover is
/// tall enough for it from the start: opening it never resizes the popover, so the row that
/// toggles it stays under the pointer (a bottom dock's popover grows upwards).
fn geo(o: &Hover, has_cur: bool, has_mic: bool, ndev: usize, napps: usize) -> Geo {
    let mut y = if o.master() { 32.0 } else { 0.0 };
    let gap = |y: f32| if y > 0.0 { 8.0 } else { 0.0 };
    let mut cur_y = 0.0;
    if has_cur {
        cur_y = y + gap(y);
        y = cur_y + ROW;
    }
    let devs_y = y + 4.0;
    let mut mic_y = 0.0;
    if has_mic {
        mic_y = y + gap(y);
        y = mic_y + ROW;
    }
    let apps_y = y + gap(y);
    let rule = y > 0.0;
    let apps0 = apps_y + if rule { 9.0 } else { 0.0 };
    let h = if napps > 0 { apps0 + APP_PITCH * napps as f32 - 6.0 } else { y };
    let list = if has_cur { devs_y + ROW * ndev as f32 + 4.0 } else { 0.0 };
    Geo { cur_y, devs_y, mic_y, apps_y, apps0, rule, h: h.max(list) }
}

/// Slider value for a pointer at `x` on a track spanning x0..x1 (the thumb's centre travels 6 px in).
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
    over: bool,
    /// Card: hovered part (1 speaker, 2 mic, 3 slider). Popover: hovered `Hit` id for the view.
    hov: u32,
    hov_pop: u32,
    picking: bool,
    drag: Option<Drag>,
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
}

impl Widget for SoundW {
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        self.o = parse(&inst.opts);
        self.es = is_es(&s.lang);
        self.system = if self.es { "Sonidos del sistema" } else { "System sounds" };
        self.sz = super::scale(s) * 0.5;
        self.fs = (super::scale(s) * 0.36).clamp(11.0, 14.0);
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
        let Some((details, n)) = self.inbox.take() else { return false };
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
                    if !self.over {
                        self.picking = false;
                    }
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
                            // The Windows volume mixer; no console window.
                            _ = std::process::Command::new("cmd").args(["/C", "start", "", "ms-settings:apps-volume"]).creation_flags(0x0800_0000).spawn();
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
        let has_cur = o.devices && s.devices.len() > 1 && cur.is_some();
        let has_mic = o.mic && s.mic_muted.is_some();
        let napps = self.napps();
        let g = geo(o, has_cur, has_mic, s.devices.len(), napps);
        if g.h <= 0.0 {
            return None;
        }
        let names: Vec<String> = s.apps.iter().take(napps).map(|a| if a.name.is_empty() { self.system.to_owned() } else { capitalize(&a.name) }).collect();
        let mic_muted = s.mic_muted == Some(true);
        let mic_label = match (self.es, mic_muted) {
            (false, false) => "Microphone",
            (false, true) => "Microphone muted",
            (true, false) => "Micrófono",
            (true, true) => "Micrófono silenciado",
        };
        let mut st: Vec<&str> = vec![cur.map_or("", |i| &s.devices[i].name)];
        st.extend(s.devices.iter().map(|d| d.name.as_str()));
        st.extend(names.iter().map(String::as_str));
        st.push(mic_label);
        let b = |v: bool| v as u8 as f32;
        let mut n = vec![
            s.volume,
            b(s.muted),
            s.devices.len() as f32,
            b(self.picking),
            napps as f32,
            self.hov_pop as f32,
            b(has_cur),
            g.cur_y,
            g.devs_y,
            g.apps_y,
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
        ];
        for a in s.apps.iter().take(napps) {
            n.extend([a.volume, b(a.muted)]);
        }
        Some(PopView { d: data(0.0, &st, &n), w: POP_W, h: g.h })
    }

    fn pop_input(&mut self, ev: WIn) -> bool {
        match ev {
            WIn::Move(x, y) => {
                self.over = true;
                let hit = self.pop_hit(x, y);
                let moved = match self.drag {
                    Some(d) => self.drag_to(d, x),
                    None => false,
                };
                self.set_pop_hov(hit) || moved
            }
            WIn::Leave => {
                self.over = false;
                self.drag = None;
                self.set_pop_hov(Hit::None)
            }
            WIn::Down(Button::Left, x, y) => {
                self.over = true;
                let d = match self.pop_hit(x, y) {
                    Hit::Master => Drag::Master,
                    Hit::AppSlider(i) => Drag::App(i),
                    _ => return false,
                };
                self.drag = Some(d);
                self.drag_to(d, x)
            }
            WIn::Up(Button::Left, x, y) => {
                if self.drag.take().is_some() {
                    return false;
                }
                match self.pop_hit(x, y) {
                    Hit::Mute => self.mute(),
                    Hit::Cur => {
                        self.picking = !self.picking;
                        true
                    }
                    Hit::Mic => self.mic(),
                    Hit::Dev(i) => {
                        self.picking = false;
                        self.pick(i)
                    }
                    Hit::AppMute(i) => self.app_mute(i),
                    _ => false,
                }
            }
            WIn::Wheel(d, ..) if d != 0 && self.o.hover.wheel => self.step(self.o.hover.step, d),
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

    fn set_pop_hov(&mut self, h: Hit) -> bool {
        let id = match h {
            Hit::Mute => 1,
            Hit::Cur => 2,
            Hit::Mic => 3,
            Hit::Dev(i) => 10 + i as u32,
            Hit::AppMute(i) => 100 + i as u32,
            _ => 0,
        };
        std::mem::replace(&mut self.hov_pop, id) != id
    }

    fn pop_numw(&self) -> f32 {
        // min-width 3ch at 15 px / 600; 3 digits is its widest content.
        text_w("100", 15.0, 600)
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

    /// Master slider's x range and the apps' left edge, from the options.
    fn master_x(&self) -> (f32, f32) {
        let o = &self.o.hover;
        (if o.mute { 42.0 } else { 0.0 }, POP_W - if o.value { 10.0 + self.pop_numw() } else { 0.0 })
    }

    fn app_x(&self) -> f32 {
        if self.o.hover.app_mute { 38.0 } else { 0.0 }
    }

    fn drag_to(&mut self, d: Drag, x: f32) -> bool {
        match d {
            Drag::Master => {
                let (x0, x1) = self.master_x();
                self.volume(slider_value(x, x0, x1))
            }
            Drag::App(i) => {
                let v = slider_value(x, self.app_x(), POP_W);
                let Some(a) = self.s.as_mut().and_then(|s| s.apps.get_mut(i)) else { return false };
                (a.volume, a.muted) = (v, false);
                _ = self.tx.send(Cmd::Set { mic: false, app: Some(a.name.clone()), volume: Some(v), muted: Some(false) });
                self.settle();
                true
            }
        }
    }

    fn pop_hit(&self, x: f32, y: f32) -> Hit {
        let Some(s) = &self.s else { return Hit::None };
        let o = &self.o.hover;
        let has_cur = o.devices && s.devices.len() > 1 && s.devices.iter().any(|d| d.active);
        let has_mic = o.mic && s.mic_muted.is_some();
        let napps = self.napps();
        let g = geo(o, has_cur, has_mic, s.devices.len(), napps);
        if o.master() && y < 32.0 {
            let (x0, x1) = self.master_x();
            return if o.mute && x < 32.0 {
                Hit::Mute
            } else if o.slider && (x0..=x1).contains(&x) && y > 4.0 {
                Hit::Master
            } else {
                Hit::None
            };
        }
        if has_cur && (g.cur_y..g.cur_y + ROW).contains(&y) {
            return Hit::Cur;
        }
        if has_cur && self.picking && y >= g.devs_y && y < g.devs_y + ROW * s.devices.len() as f32 {
            return Hit::Dev(((y - g.devs_y) / ROW) as usize);
        }
        if has_mic && (g.mic_y..g.mic_y + ROW).contains(&y) {
            return Hit::Mic;
        }
        if napps > 0 && y >= g.apps0 {
            let k = (y - g.apps0) / APP_PITCH;
            let (i, r) = (k as usize, (k - k.floor()) * APP_PITCH);
            if i < napps && r < ROW {
                return if o.app_mute && x < 28.0 && r < 29.0 {
                    Hit::AppMute(i)
                } else if r >= 14.0 && x >= self.app_x() {
                    Hit::AppSlider(i)
                } else {
                    Hit::None
                };
            }
        }
        Hit::None
    }
}

/// UI language is Spanish (`lang`, or the system's when "auto").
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

/// CSS `text-transform: capitalize`.
fn capitalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut start = true;
    for c in s.chars() {
        if start {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
        start = c.is_whitespace();
    }
    out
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
        assert!(d.hover.mute && d.hover.slider && d.hover.value && d.hover.devices && d.hover.apps && !d.hover.mic);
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
        // Panel height: master only, then + device row, + open list, + 4 apps.
        let h = parse(&Value::Null).hover;
        assert_eq!(geo(&h, false, false, 0, 0).h, 32.0);
        // Room for the device list either way (it overlays the mixer).
        assert_eq!(geo(&h, true, false, 3, 0).h, 70.0 + 4.0 + 90.0 + 4.0);
        assert_eq!(geo(&h, true, false, 1, 4).h, 70.0 + 8.0 + 9.0 + 144.0 - 6.0);
        // A mic row sits under the device row; without a master row the apps start at the top.
        assert_eq!(geo(&h, true, true, 1, 0).h, 70.0 + 8.0 + 30.0);
        let bare = Hover { mute: false, slider: false, value: false, ..h };
        assert_eq!(geo(&bare, false, false, 0, 0).h, 0.0);
        assert_eq!(geo(&bare, false, false, 0, 2).h, 36.0 + 30.0);
        assert_eq!(capitalize("chrome"), "Chrome");
    }
}
