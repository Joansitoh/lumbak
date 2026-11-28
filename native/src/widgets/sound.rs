//! P5 sound (src/lib/widgets/sound/): speaker (click: mute, wheel: volume, optional %), optional
//! mic button, and a popover with the master slider, the output devices and the per-app mixer.
//! Volume / mutes arrive as `Event::Sound` (core/sound.rs pushes them on Windows' notifications,
//! never polled). Devices and apps have no events: they are read (on the worker) when the pointer
//! enters the card and again on every pushed change while the popover can be up.
//! Every COM call (reads, writes, output switch) runs on one worker thread per widget; its answers
//! come back through an `Inbox`. Pointer actions are handled here (`input` / `pop_input`).
use super::{Inbox, PopView, WIn, Widget, data, text_w};
use crate::platform::Button;
use crate::ui::WData;
use lumbak_core::bus::Event;
use lumbak_core::settings::{Settings, WidgetInstance};
use lumbak_core::sound::{self, Sound};
use serde_json::Value;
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
        show_value: true,
        show_mic: false,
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
        b1: 0.0,
        b2: 0.0,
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
        if let Some(s) = sound::sound_state(details) {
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
                Cmd::Set { mic, app, volume, muted } => sound::sound_set(if mic { "mic" } else { "output" }.into(), app, volume, muted),
                Cmd::Output(id) => {
                    _ = sound::sound_output(id);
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
    Dev(usize),
    AppMute(usize),
    AppSlider(usize),
}

// Popover geometry (px, content box). View.svelte's .panel: gap 8, 32 px master row, 30 px device
// rows, apps under a 1 px rule + 8 px padding, 30 px rows 6 px apart.
const POP_W: f32 = 240.0;
const ROW: f32 = 30.0;
const MASTER_X: f32 = 42.0; // 32 button + 10 gap
const APP_X: f32 = 38.0; // 28 icon + 10 gap
const APP_PITCH: f32 = 36.0;
const STEP: f32 = 0.02;

struct Geo {
    cur_y: f32,
    devs_y: f32,
    apps_y: f32,
    h: f32,
}

/// The device list unfolds as an overlay over the mixer, and the popover is tall enough for it
/// from the start: opening it never resizes the popover, so the row that toggles it stays under
/// the pointer (a bottom dock's popover grows upwards).
fn geo(has_cur: bool, ndev: usize, napps: usize) -> Geo {
    let mut y = 32.0;
    let cur_y = y + 8.0;
    if has_cur {
        y = cur_y + ROW;
    }
    let devs_y = y + 4.0;
    let apps_y = y + 8.0;
    let h = if napps > 0 { apps_y + 9.0 + APP_PITCH * napps as f32 - 6.0 } else { y };
    let list = if has_cur { devs_y + ROW * ndev as f32 + 4.0 } else { 0.0 };
    Geo { cur_y, devs_y, apps_y, h: h.max(list) }
}

/// Slider value for a pointer at `x` on a track spanning x0..x1 (the thumb's centre travels 6 px in).
fn slider_value(x: f32, x0: f32, x1: f32) -> f32 {
    ((x - x0 - 6.0) / (x1 - x0 - 12.0).max(1.0)).clamp(0.0, 1.0)
}

struct SoundW {
    show_value: bool,
    show_mic: bool,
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
    /// Card: hovered button (1 speaker, 2 mic). Popover: hovered `Hit` id for the view.
    hov: u32,
    hov_pop: u32,
    picking: bool,
    drag: Option<Drag>,
    b1: f32,
    b2: f32,
    view: Option<WData>,
}

impl Widget for SoundW {
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        let o = &inst.opts;
        let b = |k: &str, d: bool| o.get(k).and_then(Value::as_bool).unwrap_or(d);
        self.show_value = b("showValue", true);
        self.show_mic = b("showMic", false);
        self.system = if is_es(&s.lang) { "Sonidos del sistema" } else { "System sounds" };
        self.sz = s.icon_size * 0.5;
        self.fs = (s.icon_size * 0.36).clamp(11.0, 14.0);
        self.numw = text_w("0000", self.fs, 400); // min-width: 4ch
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
        if self.hovered || self.over {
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
                let h = self.card_hit(x);
                self.set_hov(h)
            }
            WIn::Leave => {
                self.hovered = false;
                self.set_hov(0)
            }
            WIn::Up(Button::Left, x, _) => match self.card_hit(x) {
                1 => self.mute(),
                2 => self.mic(),
                _ => false,
            },
            WIn::Wheel(d, ..) if d != 0 => match self.s.as_ref() {
                Some(s) => {
                    let v = s.volume + STEP * d.signum() as f32;
                    self.volume(v)
                }
                None => false,
            },
            _ => false,
        }
    }

    fn pop(&self) -> Option<PopView> {
        let s = self.s.as_ref()?;
        let cur = s.devices.iter().position(|d| d.active);
        let has_cur = s.devices.len() > 1 && cur.is_some();
        let g = geo(has_cur, s.devices.len(), s.apps.len());
        let names: Vec<String> = s.apps.iter().map(|a| if a.name.is_empty() { self.system.to_owned() } else { capitalize(&a.name) }).collect();
        let mut st: Vec<&str> = vec![cur.map_or("", |i| &s.devices[i].name)];
        st.extend(s.devices.iter().map(|d| d.name.as_str()));
        st.extend(names.iter().map(String::as_str));
        let b = |v: bool| v as u8 as f32;
        let mut n = vec![
            s.volume,
            b(s.muted),
            s.devices.len() as f32,
            b(self.picking),
            s.apps.len() as f32,
            self.hov_pop as f32,
            b(has_cur),
            g.cur_y,
            g.devs_y,
            g.apps_y,
            self.pop_numw(),
            cur.unwrap_or(0) as f32,
        ];
        for a in &s.apps {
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
                    Hit::Dev(i) => {
                        self.picking = false;
                        self.pick(i)
                    }
                    Hit::AppMute(i) => self.app_mute(i),
                    _ => false,
                }
            }
            _ => false,
        }
    }
}

impl SoundW {
    /// Re-measure and rebuild the card's view.
    fn build(&mut self) {
        let (text, waves, mic) = match &self.s {
            Some(s) => {
                let pct = (s.volume * 100.0).round() as i32;
                let waves = if s.muted || pct == 0 { 0 } else if pct < 50 { 1 } else { 2 };
                (format!("{pct}%"), waves, if self.show_mic { s.mic_muted.map_or(0, |m| 1 + m as u8) } else { 0 })
            }
            None => ("—".to_owned(), 0, 0),
        };
        // `.sound button`: padding 8, gap 6 between glyph and number (min-width 4ch).
        self.b1 = 16.0 + self.sz + if self.show_value { 6.0 + self.numw } else { 0.0 };
        self.b2 = if mic > 0 { 16.0 + self.sz } else { 0.0 };
        let w = self.b1 + if mic > 0 { 2.0 + self.b2 } else { 0.0 };
        let muted = self.s.as_ref().is_some_and(|s| s.muted);
        let n = [waves as f32, muted as u8 as f32, self.b1, mic as f32, self.b2, self.sz, self.fs, self.hov as f32];
        self.view = Some(data(w, &[&text], &n));
    }

    fn card_hit(&self, x: f32) -> u32 {
        if x < self.b1 {
            1
        } else if self.b2 > 0.0 && x >= self.b1 + 2.0 && x < self.b1 + 2.0 + self.b2 {
            2
        } else {
            0
        }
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

    fn drag_to(&mut self, d: Drag, x: f32) -> bool {
        match d {
            Drag::Master => {
                let v = slider_value(x, MASTER_X, POP_W - 10.0 - self.pop_numw());
                self.volume(v)
            }
            Drag::App(i) => {
                let v = slider_value(x, APP_X, POP_W);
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
        let has_cur = s.devices.len() > 1 && s.devices.iter().any(|d| d.active);
        let g = geo(has_cur, s.devices.len(), s.apps.len());
        if y < 32.0 {
            return if x < 32.0 {
                Hit::Mute
            } else if (MASTER_X..=POP_W - 10.0 - self.pop_numw()).contains(&x) && y > 4.0 {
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
        if !s.apps.is_empty() && y >= g.apps_y + 9.0 {
            let k = (y - g.apps_y - 9.0) / APP_PITCH;
            let (i, r) = (k as usize, (k - k.floor()) * APP_PITCH);
            if i < s.apps.len() && r < ROW {
                return if x < 28.0 && r < 29.0 {
                    Hit::AppMute(i)
                } else if r >= 14.0 && x >= APP_X {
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
        // Panel height: master only, then + device row, + open list, + 2 apps.
        assert_eq!(geo(false, 0, 0).h, 32.0);
        // Room for the device list either way (it overlays the mixer).
        assert_eq!(geo(true, 3, 0).h, 70.0 + 4.0 + 90.0 + 4.0);
        assert_eq!(geo(true, 1, 4).h, 70.0 + 8.0 + 9.0 + 144.0 - 6.0);
        assert_eq!(capitalize("chrome"), "Chrome");
    }
}
