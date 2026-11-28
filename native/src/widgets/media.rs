//! P5 media widget (src/lib/widgets/media/): now playing (Windows media session) with cover /
//! compact / controls formats, an optional audio visualizer and a hover card with seek + transport.
//!
//! Data: `Event::Media` (pushed by the backend watcher) + one `media_now` on a worker for the
//! first state. The position is advanced locally (a 1 s wake, only while it is visible: `progress`
//! or hover). Levels: `media_levels_watch` only while something plays AND a dock is seen AND the
//! visualizer is shown (card, or the hover card while it is hovered); `Event::MediaLevels` redraws
//! at the push rate, and a short decay (own wakes) settles it to zero once paused. Nothing runs
//! while idle.
//!
//! Drawing: Slint's software renderer scales images nearest-neighbour, so everything that is not
//! text or a plain rectangle (cover, ring, note, buttons, visualizer) is rasterised here at exact
//! physical px into one atlas image (`d.img`, regions stacked vertically) and the view only places
//! and tints sprites of it 1:1. Cover decoding (WIC) and resampling run on a worker.
use super::{Inbox, PopView, WIn, Widget, data, text_w};
use crate::platform::Button;
use crate::resample;
use crate::ui::WData;
use lumbak_core::bus::Event;
use lumbak_core::media::MediaNow;
use lumbak_core::settings::{Settings, WidgetInstance};
use serde_json::Value;
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::cell::RefCell;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::UI::Shell::SHCreateMemStream;

pub fn new(inst: &WidgetInstance) -> Option<Box<dyn Widget>> {
    Some(Box::new(Media {
        label: format!("native/{}", inst.id),
        o: parse(&Value::Null),
        icon: 24.0,
        k: 1.0,
        es: false,
        seen: true,
        m: None,
        base: 0.0,
        at: Instant::now(),
        cover_src: None,
        cover: None,
        gen_: 0,
        job: None,
        covers: Inbox::new(),
        first: Inbox::new(),
        got_event: false,
        lay: CardLay::default(),
        lv: Vec::new(),
        target: Vec::new(),
        last_data: Instant::now(),
        last_draw: Instant::now(),
        watching: None,
        card_over: false,
        pop_over: false,
        hover: None,
        pop_hover: None,
        tick_due: None,
        decay_due: None,
        epoch: 1,
        cache: [RefCell::new(None), RefCell::new(None)],
    }))
}

/* ---------------- options (index.ts defaults + migrate) ---------------- */

#[derive(Clone, Copy, PartialEq, Debug)]
enum Format {
    Cover,
    Compact,
    Controls,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Place {
    Beside,
    Below,
    Replace,
    Behind,
    None,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Style {
    Bars,
    Classic,
    Wave,
    Line,
    Dots,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Col {
    Accent,
    Cover,
    Text,
    Rainbow,
    Custom,
}

#[derive(Clone, PartialEq, Debug)]
struct Viz {
    on: bool,
    place: Place,
    popover: bool,
    style: Style,
    color: Col,
    custom: [u8; 3],
    bands: usize,
    gain: f32,
    smooth: f32,
    fps: u32,
    width: f32,
    height: f32,
    opacity: f32,
}

#[derive(Clone, PartialEq, Debug)]
struct Opts {
    format: Format,
    max_width: f32,
    progress: bool,
    show_app: bool,
    idle_hide: bool,
    viz: Viz,
}

/// The saved options over the defaults, key by key (`migrate`): a wrong type keeps the default.
fn parse(o: &Value) -> Opts {
    let st = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
    let fl = |v: &Value, k: &str, d: f32, lo: f32, hi: f32| v.get(k).and_then(Value::as_f64).map_or(d, |x| (x as f32).clamp(lo, hi));
    let bl = |v: &Value, k: &str, d: bool| v.get(k).and_then(Value::as_bool).unwrap_or(d);
    let z = Value::Null;
    let vz = o.get("viz").unwrap_or(&z);
    let mut v = Viz {
        on: bl(vz, "on", true),
        place: match st(vz, "place").as_deref() {
            Some("below") => Place::Below,
            Some("replace") => Place::Replace,
            Some("behind") => Place::Behind,
            Some("none") => Place::None,
            _ => Place::Beside,
        },
        popover: bl(vz, "popover", true),
        style: style_of(st(vz, "style").as_deref()),
        color: match st(vz, "color").as_deref() {
            Some("cover") => Col::Cover,
            Some("text") => Col::Text,
            Some("rainbow") => Col::Rainbow,
            Some("custom") => Col::Custom,
            _ => Col::Accent,
        },
        custom: st(vz, "custom").and_then(|s| crate::apps::hex(&s)).map_or([0xff, 0x5f, 0xa2], |c| [c.red(), c.green(), c.blue()]),
        bands: fl(vz, "bands", 24.0, 1.0, 128.0) as usize,
        gain: fl(vz, "gain", 1.0, 0.5, 2.0),
        smooth: fl(vz, "smooth", 0.5, 0.0, 1.0),
        fps: fl(vz, "fps", 30.0, 1.0, 60.0) as u32, // the backend pushes 60 at most
        width: fl(vz, "width", 90.0, 1.0, 2000.0),
        height: fl(vz, "height", 70.0, 1.0, 400.0),
        opacity: fl(vz, "opacity", 100.0, 0.0, 100.0),
    };
    let mut format = match st(o, "format").as_deref() {
        Some("cover") => Format::Cover,
        Some("controls") => Format::Controls,
        _ => Format::Compact,
    };
    // The first visualizer was a "waves" format with only a style switch.
    if st(o, "format").as_deref() == Some("waves") {
        format = Format::Compact;
        v.place = Place::Replace;
        v.style = style_of(st(o, "waveStyle").as_deref());
    }
    Opts { format, max_width: fl(o, "maxWidth", 180.0, 40.0, 1000.0), progress: bl(o, "progress", true), show_app: bl(o, "showApp", false), idle_hide: st(o, "idle").as_deref() == Some("hide"), viz: v }
}

fn style_of(s: Option<&str>) -> Style {
    match s {
        Some("bars") => Style::Bars,
        Some("classic") => Style::Classic,
        Some("line") => Style::Line,
        Some("dots") => Style::Dots,
        _ => Style::Wave,
    }
}

/// `vizPlace`: where the waves really go; "below"/"replace" have no text to sit by in Cover.
fn vplace(o: &Opts) -> Option<Place> {
    match o.viz.place {
        _ if !o.viz.on => None,
        Place::None => None,
        Place::Below | Place::Replace if o.format == Format::Cover => Some(Place::Beside),
        p => Some(p),
    }
}

/* ---------------- state ---------------- */

const PAD: f32 = 4.0;
const GAP: f32 = 8.0;
const POP_W: f32 = 276.0;
const POP_ART: f32 = 72.0;
/// Card header of `d.n` (see media.slint), then sprites of `SP_N` numbers from `SP0`.
const SP0: usize = 28;
const SP_N: usize = 13;

struct Cover {
    card: SharedPixelBuffer<Rgba8Pixel>,
    pop: SharedPixelBuffer<Rgba8Pixel>,
    tiny: SharedPixelBuffer<Rgba8Pixel>,
    tint: [u8; 3],
}

struct CoverRes {
    gen_: u64,
    px: (u32, u32),
    c: Option<Cover>,
}

#[derive(Clone, Copy, Default, Debug)]
struct R {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

/// The card's static layout (logical px), rebuilt when the track, the options or the size change.
#[derive(Default)]
struct CardLay {
    w: f32,
    idle: bool,
    title: String,
    sub: String,
    /// Art box, its corner radius (circle: size / 2) and its ring stroke (0: none).
    art: Option<(R, f32, f32)>,
    text: Option<(f32, f32, f32)>, // x, y of the first line, width
    bar: Option<R>,
    viz: Option<R>,
    behind: Option<R>,
    btns: Option<(R, f32)>, // sprite box, button icon size
    fs: f32,
}

struct Media {
    label: String,
    o: Opts,
    icon: f32,
    /// Physical px per logical px the dock draws at (system DPI: ponytail, a dock on a monitor
    /// with another DPI shows the atlas resampled).
    k: f32,
    es: bool,
    seen: bool,
    m: Option<MediaNow>,
    /// Position (s) at `at`.
    base: f64,
    at: Instant,
    cover_src: Option<Arc<str>>,
    cover: Option<Cover>,
    gen_: u64,
    /// Last cover job asked: (generation, sizes).
    job: Option<(u64, (u32, u32))>,
    covers: Inbox<CoverRes>,
    first: Inbox<Option<MediaNow>>,
    got_event: bool,
    lay: CardLay,
    lv: Vec<f32>,
    target: Vec<f32>,
    last_data: Instant,
    last_draw: Instant,
    watching: Option<(u32, usize)>,
    card_over: bool,
    pop_over: bool,
    hover: Option<usize>,
    pop_hover: Option<usize>,
    tick_due: Option<Instant>,
    decay_due: Option<Instant>,
    /// Bumped by anything that changes the static part of the atlases.
    epoch: u64,
    /// Static atlas per surface (card, pop): (epoch, region sizes, pixels).
    cache: [RefCell<Option<(u64, Vec<(u32, u32)>, SharedPixelBuffer<Rgba8Pixel>)>>; 2],
}

impl Widget for Media {
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        self.o = parse(&inst.opts);
        self.icon = s.icon_size;
        self.k = (unsafe { windows::Win32::UI::HiDpi::GetDpiForSystem() } as f32 / 96.0).max(1.0);
        self.es = is_es(&s.lang);
        if self.lv.len() != self.o.viz.bands {
            self.lv = vec![0.0; self.o.viz.bands];
            self.target.clear();
        }
        if self.m.is_none() && !self.got_event && self.job.is_none() && self.first.due().is_none() {
            let f = self.first.clone();
            // ponytail: one thread per start, media_now blocks on WinRT.
            std::thread::spawn(move || f.put(lumbak_core::media::media_now()));
        }
        self.refresh_all();
    }

    fn view(&self) -> WData {
        self.card_view()
    }

    fn on_event(&mut self, ev: &Event) -> bool {
        match ev {
            Event::Media(m) => {
                self.got_event = true;
                self.set_media(m.clone());
                true
            }
            Event::MediaLevels { to, levels } if *to == self.label && self.watching.is_some() => {
                if let Some(l) = levels.get(&self.o.viz.bands) {
                    self.target = l.clone();
                    self.last_data = Instant::now();
                    self.step();
                    return self.shows_viz();
                }
                false
            }
            _ => false,
        }
    }

    fn next_wake(&self) -> Option<Instant> {
        [self.tick_due, self.decay_due, self.covers.due(), self.first.due()].into_iter().flatten().min()
    }

    fn on_wake(&mut self) -> bool {
        let mut changed = false;
        if let Some(r) = self.first.take()
            && !self.got_event
        {
            self.set_media(r);
            changed = true;
        }
        if let Some(r) = self.covers.take()
            && r.gen_ == self.gen_
        {
            self.job = Some((r.gen_, r.px));
            self.cover = r.c;
            self.dirty();
            changed = true;
        }
        let now = Instant::now();
        if self.decay_due.is_some_and(|t| t <= now) {
            self.step();
            changed |= self.shows_viz();
        }
        if self.tick_due.is_some_and(|t| t <= now) {
            self.tick_due = None;
            self.reschedule();
            changed = true;
        }
        changed
    }

    fn input(&mut self, ev: WIn) -> bool {
        let (over, hover) = match ev {
            WIn::Leave => (false, None),
            WIn::Move(x, y) | WIn::Down(_, x, y) | WIn::Up(_, x, y) | WIn::Wheel(_, x, y) => (true, self.btn_at(x, y)),
        };
        if let WIn::Up(Button::Left, ..) = ev
            && let Some(b) = hover
        {
            self.press(b);
        }
        let changed = over != self.card_over || hover != self.hover;
        let was = self.card_over;
        (self.card_over, self.hover) = (over, hover);
        if over != was {
            self.sync();
        }
        changed
    }

    fn pop(&self) -> Option<PopView> {
        Some(self.pop_view())
    }

    fn pop_input(&mut self, ev: WIn) -> bool {
        let (over, hover) = match ev {
            WIn::Leave => (false, None),
            WIn::Move(x, y) | WIn::Down(_, x, y) | WIn::Up(_, x, y) | WIn::Wheel(_, x, y) => (true, self.pop_btn_at(x, y)),
        };
        if let WIn::Up(Button::Left, x, y) = ev {
            if let Some(b) = hover {
                self.press(b);
            } else if let Some(r) = self.pop_bar()
                && x >= r.x
                && x <= r.x + r.w
                && y >= r.y
                && y <= r.y + r.h
                && let Some(d) = self.m.as_ref().and_then(|m| m.duration)
            {
                let to = ((x - r.x) / r.w).clamp(0.0, 1.0) as f64 * d;
                self.seek(to);
            }
        }
        let changed = over != self.pop_over || hover != self.pop_hover;
        let was = self.pop_over;
        (self.pop_over, self.pop_hover) = (over, hover);
        if over != was {
            self.sync();
        }
        changed
    }

    fn seen(&mut self, on: bool) {
        self.seen = on;
        self.sync();
    }
}

impl Drop for Media {
    fn drop(&mut self) {
        if self.watching.take().is_some() {
            lumbak_core::audio::media_levels_unwatch(&self.label, 0);
        }
    }
}

impl Media {
    fn dirty(&mut self) {
        self.epoch += 1;
    }

    /// Everything that depends on options / size / track.
    fn refresh_all(&mut self) {
        self.relayout();
        self.ensure_cover();
        self.dirty();
        self.sync();
    }

    fn set_media(&mut self, m: Option<MediaNow>) {
        let mut m = m;
        let cover: Option<Arc<str>> = m.as_mut().and_then(|m| m.cover.take()).map(Into::into);
        if cover != self.cover_src {
            self.cover_src = cover;
            self.cover = None;
            self.job = None;
            self.gen_ += 1;
        }
        self.base = m.as_ref().and_then(|m| m.position).unwrap_or(0.0);
        self.at = Instant::now();
        self.m = m;
        self.refresh_all();
    }

    fn playing(&self) -> bool {
        self.m.as_ref().is_some_and(|m| m.playing)
    }

    fn pos(&self) -> Option<f64> {
        let m = self.m.as_ref()?;
        m.position?;
        Some(if m.playing { (self.base + self.at.elapsed().as_secs_f64()).min(m.duration.unwrap_or(f64::MAX)) } else { self.base })
    }

    fn pct(&self) -> f32 {
        match (self.pos(), self.m.as_ref().and_then(|m| m.duration)) {
            (Some(p), Some(d)) if d > 0.0 => (p / d).clamp(0.0, 1.0) as f32,
            _ => 0.0,
        }
    }

    /// Start or stop what runs only while needed: the 1 s position tick, the levels capture.
    fn sync(&mut self) {
        self.reschedule();
        let v = &self.o.viz;
        let want = self.playing() && self.seen && v.on && (self.lay.viz.is_some() || self.lay.behind.is_some() || (v.popover && (self.card_over || self.pop_over)));
        let want = want.then_some((v.fps, v.bands));
        if want != self.watching {
            if self.watching.take().is_some() {
                lumbak_core::audio::media_levels_unwatch(&self.label, 0);
            }
            if let Some((fps, bands)) = want {
                lumbak_core::audio::media_levels_watch(&self.label, 0, fps, bands);
                self.watching = want;
            } else {
                self.target.clear();
                self.decay();
            }
        }
    }

    fn reschedule(&mut self) {
        let need = self.playing() && self.m.as_ref().is_some_and(|m| m.duration.is_some()) && (self.o.progress || self.card_over || self.pop_over);
        self.tick_due = match (need, self.tick_due) {
            (true, None) => Some(Instant::now() + Duration::from_secs(1)),
            (false, _) => None,
            (_, t) => t,
        };
    }

    fn shows_viz(&self) -> bool {
        self.lay.viz.is_some() || self.lay.behind.is_some() || (self.o.viz.popover && (self.card_over || self.pop_over))
    }

    /// One smoothing step toward the target (Waves.svelte `frame`): fast attack, slow release.
    fn step(&mut self) {
        let now = Instant::now();
        let v = &self.o.viz;
        let live = self.watching.is_some() && self.playing() && now.duration_since(self.last_data) < Duration::from_millis(500);
        let dt = now.duration_since(self.last_draw).as_secs_f32() * 1000.0;
        self.last_draw = now;
        let k = dt.min(100.0) / (1000.0 / 60.0);
        let (up, down) = (1.0 - 0.45f32.powf(k), 1.0 - (0.96 - (1.0 - v.smooth) * 0.3).powf(k));
        if self.lv.len() != v.bands {
            self.lv = vec![0.0; v.bands];
        }
        for (i, o) in self.lv.iter_mut().enumerate() {
            let t = if live { (self.target.get(i).copied().unwrap_or(0.0) * v.gain).min(1.0) } else { 0.0 };
            *o += (t - *o) * if t > *o { up } else { down };
        }
        // Settling (no data coming): wake again until it is flat; then sleep.
        self.decay_due = (!live && self.lv.iter().any(|&l| l > 0.005)).then(|| now + Duration::from_millis(1000 / v.fps.max(1) as u64));
    }

    fn decay(&mut self) {
        if self.lv.iter().any(|&l| l > 0.005) && self.decay_due.is_none() {
            self.decay_due = Some(Instant::now() + Duration::from_millis(1000 / self.o.viz.fps.max(1) as u64));
        }
    }

    /// 0 previous, 1 play/pause, 2 next.
    fn press(&mut self, b: usize) {
        match b {
            0 => control("previous", None),
            2 => control("next", None),
            _ => {
                // Optimistic, keeping the position where it got to.
                if let Some(p) = self.pos() {
                    self.base = p;
                }
                self.at = Instant::now();
                if let Some(m) = &mut self.m {
                    m.playing = !m.playing;
                }
                control("play_pause", None);
                self.refresh_all();
            }
        }
    }

    fn seek(&mut self, to: f64) {
        self.base = to;
        self.at = Instant::now();
        control("seek", Some(to));
        self.dirty();
    }

    /* ----- cover ----- */

    /// Sizes the cover is drawn at in the card and the hover card, physical px.
    fn cover_px(&self) -> (u32, u32) {
        let art = self.lay.art.map_or(1.0, |(r, ..)| r.w);
        let ring = self.lay.art.map_or(0.0, |a| a.2);
        let inner = if ring > 0.0 { art - 2.0 * ring - 3.0 } else { art };
        (px(inner, self.k), px(POP_ART, self.k))
    }

    fn ensure_cover(&mut self) {
        let Some(src) = self.cover_src.clone() else { return };
        let want = (self.gen_, self.cover_px());
        if self.job == Some(want) {
            return;
        }
        self.job = Some(want);
        let (inbox, gen_, px) = (self.covers.clone(), want.0, want.1);
        std::thread::spawn(move || {
            let c = decode_cover(&src, px.0, px.1);
            inbox.put(CoverRes { gen_, px, c });
        });
    }

    /* ----- layout (View.svelte) ----- */

    fn relayout(&mut self) {
        let (i, o) = (self.icon, &self.o);
        let h = i + 24.0;
        let cy = h / 2.0;
        let mut l = CardLay { idle: self.m.is_none(), ..Default::default() };
        if self.m.is_none() && o.idle_hide {
            self.lay = l;
            return;
        }
        let c = (i * 0.82).round();
        let fs = (i * 0.34).clamp(10.0, 13.0);
        let lh = fs * 1.25;
        let v = &o.viz;
        let place = self.m.as_ref().and_then(|_| vplace(o));
        let (viz_h, below_h) = ((i * v.height / 100.0).round().max(8.0), (i * 0.34 * v.height / 100.0).round().max(6.0));
        let mut x = PAD;
        l.fs = fs;
        if o.format == Format::Cover || self.m.is_none() {
            let ring = (o.progress && self.m.is_some()).then(|| (c * 0.09).round().max(3.0)).unwrap_or(0.0);
            l.art = Some((R { x, y: cy - c / 2.0, w: c, h: c }, if self.m.is_some() { c / 2.0 } else { 8.0 }, ring));
            x += c + GAP;
            if place == Some(Place::Beside) {
                l.viz = Some(R { x, y: cy - viz_h / 2.0, w: v.width, h: viz_h });
                x += v.width + GAP;
            }
        } else {
            let m = self.m.as_ref().unwrap();
            l.art = Some((R { x, y: cy - c / 2.0, w: c, h: c }, 7.0, 0.0));
            x += c + GAP;
            l.title = m.title.clone();
            l.sub = [m.artist.as_str(), if o.show_app { m.app.as_str() } else { "" }].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ");
            let fixed = matches!(place, Some(Place::Replace | Place::Below));
            let iw = if fixed { o.max_width } else { text_w(&l.title, fs, 600).max(text_w(&l.sub, fs, 400)).clamp(40.0, o.max_width) };
            let rep_h = (viz_h * if o.progress { 0.8 } else { 1.0 }).round();
            let first = if place == Some(Place::Replace) { rep_h } else if l.sub.is_empty() { lh } else { 2.0 * lh };
            let below = place == Some(Place::Below);
            let second = if below { Some(below_h) } else if o.progress { Some(3.0) } else { None };
            let total = first + second.map_or(0.0, |s| 3.0 + s);
            let y0 = cy - total / 2.0;
            if place == Some(Place::Replace) {
                l.viz = Some(R { x, y: y0, w: iw, h: rep_h });
            } else {
                l.text = Some((x, y0, iw));
            }
            if let Some(sh) = second {
                let r = R { x, y: y0 + first + 3.0, w: iw, h: sh };
                if below { l.viz = Some(r) } else { l.bar = Some(r) }
            }
            x += iw + GAP;
            if place == Some(Place::Beside) {
                l.viz = Some(R { x, y: cy - viz_h / 2.0, w: v.width, h: viz_h });
                x += v.width + GAP;
            }
            if o.format == Format::Controls {
                let s = (i * 0.42).round();
                let bw = 2.0 * (s + 8.0) + (s * 1.15 + 8.0) + 4.0;
                let bh = s * 1.15 + 8.0;
                l.btns = Some((R { x, y: cy - bh / 2.0, w: bw, h: bh }, s));
                x += bw + GAP;
            }
        }
        l.w = x - GAP + PAD;
        if place == Some(Place::Behind) {
            let bh = (h * v.height / 100.0).round();
            l.behind = Some(R { x: 0.0, y: cy - bh / 2.0, w: l.w, h: bh });
        }
        self.lay = l;
    }

    /// Centres of the three transport buttons (x, relative to the sprite box start) and their hit sizes.
    fn btn_slots(s: f32) -> [(f32, f32); 3] {
        let (a, b) = (s + 8.0, s * 1.15 + 8.0);
        [(0.0, a), (a + 2.0, b), (a + 2.0 + b + 2.0, a)]
    }

    fn btn_at(&self, x: f32, y: f32) -> Option<usize> {
        let (r, s) = self.lay.btns?;
        Self::hit(r, s, x, y)
    }

    fn hit(r: R, s: f32, x: f32, y: f32) -> Option<usize> {
        let cy = r.y + r.h / 2.0;
        Self::btn_slots(s).iter().position(|&(off, w)| x >= r.x + off && x < r.x + off + w && (y - cy).abs() <= w / 2.0)
    }

    /* ----- hover card geometry ----- */

    /// (height, viz box, progress row top, buttons box) of the hover card.
    fn pop_geom(&self) -> (f32, Option<R>, Option<f32>, R) {
        let has_dur = self.m.as_ref().is_some_and(|m| m.duration.is_some());
        let mut y = POP_ART;
        let viz = (self.o.viz.on && self.o.viz.popover).then(|| {
            let r = R { x: 0.0, y: y + 8.0, w: POP_W, h: 28.0 };
            y = r.y + r.h;
            r
        });
        let prog = has_dur.then(|| {
            let t = y + 10.0;
            y = t + 16.0;
            t
        });
        let s = 20.0;
        let (bw, bh) = (2.0 * (s + 8.0) + (s * 1.15 + 8.0) + 4.0, s * 1.15 + 8.0);
        let btn = R { x: ((POP_W - bw) / 2.0).round(), y: y + 4.0, w: bw, h: bh };
        (btn.y + bh, viz, prog, btn)
    }

    fn pop_bar(&self) -> Option<R> {
        let t = self.pop_geom().2?;
        let lw = self.time_w();
        Some(R { x: lw + 8.0, y: t, w: POP_W - 2.0 * (lw + 8.0), h: 16.0 })
    }

    fn time_w(&self) -> f32 {
        let d = self.m.as_ref().and_then(|m| m.duration).unwrap_or(0.0);
        let s: String = clock(d).chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect();
        text_w(&s, 11.0, 400)
    }

    fn pop_btn_at(&self, x: f32, y: f32) -> Option<usize> {
        self.m.as_ref()?;
        let r = self.pop_geom().3;
        Self::hit(r, 20.0, x, y)
    }

    /* ----- atlas ----- */

    /// Tint of the visualizer: (tint, baked rainbow).
    fn viz_tint(&self, pop: bool) -> Tint {
        match self.o.viz.color {
            Col::Accent => Tint::Accent,
            Col::Text if pop => Tint::White,
            Col::Text => Tint::Fg,
            Col::Cover => self.cover.as_ref().map_or(Tint::Accent, |c| Tint::Rgb(c.tint)),
            Col::Custom => Tint::Rgb(self.o.viz.custom),
            Col::Rainbow => Tint::None,
        }
    }

    /// Paint `specs` into an atlas (static regions cached per `epoch`), return it and the sprite numbers.
    fn atlas(&self, surf: usize, specs: &[Spec], pct: f32) -> (Image, Vec<f32>) {
        let k = self.k;
        let sizes: Vec<(u32, u32)> = specs.iter().map(|s| (px(s.r.w, k), px(s.r.h, k))).collect();
        let (aw, ah) = (sizes.iter().map(|s| s.0).max().unwrap_or(1), sizes.iter().map(|s| s.1).sum::<u32>());
        let mut c = self.cache[surf].borrow_mut();
        if !c.as_ref().is_some_and(|c| c.0 == self.epoch && c.1 == sizes) {
            let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(aw, ah);
            let b = buf.make_mut_bytes();
            b.fill(0);
            let mut y = 0;
            for (s, &(w, h)) in specs.iter().zip(&sizes) {
                let mut cv = Cv { b: &mut *b, stride: aw as usize, ox: 0, oy: y as usize, w: w as usize, h: h as usize };
                if !s.kind.dynamic() {
                    self.paint(&mut cv, s, k, 0.0);
                }
                y += h;
            }
            *c = Some((self.epoch, sizes.clone(), buf));
        }
        let mut buf = c.as_ref().unwrap().2.clone();
        let b = buf.make_mut_bytes();
        let (mut y, mut n) = (0u32, vec![0.0; specs.len() * SP_N]);
        for (i, (s, &(w, h))) in specs.iter().zip(&sizes).enumerate() {
            if s.kind.dynamic() {
                let mut cv = Cv { b: &mut *b, stride: aw as usize, ox: 0, oy: y as usize, w: w as usize, h: h as usize };
                self.paint(&mut cv, s, k, pct);
            }
            // Snapped to the physical grid so the sprite lands 1:1.
            let (dx, dy) = ((s.r.x * k).round() / k, (s.r.y * k).round() / k);
            let (rgb, code) = s.tint.code();
            n[i * SP_N..][..SP_N].copy_from_slice(&[0.0, y as f32, w as f32, h as f32, dx, dy, w as f32 / k, h as f32 / k, code, rgb[0] as f32, rgb[1] as f32, rgb[2] as f32, s.op]);
            y += h;
        }
        (Image::from_rgba8(buf), n)
    }

    fn paint(&self, cv: &mut Cv, s: &Spec, k: f32, pct: f32) {
        let (w, h) = (cv.w as f32, cv.h as f32);
        match s.kind {
            Kind::Cover(shape_r) => {
                let Some(c) = &self.cover else { return };
                let src = if s.r.w == POP_ART { &c.pop } else { &c.card };
                if (src.width(), src.height()) != (cv.w as u32, cv.h as u32) {
                    return;
                }
                let r = shape_r * k;
                for (j, p) in src.as_bytes().chunks_exact(4).enumerate() {
                    let (x, y) = ((j % cv.w) as i32, (j / cv.w) as i32);
                    let cov = (0.5 - sd_rrect(x as f32 + 0.5, y as f32 + 0.5, w / 2.0, h / 2.0, w / 2.0, h / 2.0, r, r)).clamp(0.0, 1.0);
                    cv.over(x, y, [p[0], p[1], p[2]], p[3] as f32 / 255.0 * cov);
                }
            }
            Kind::Backdrop => {
                let Some(c) = &self.cover else { return };
                let big = resample::resize(c.tiny.as_bytes(), c.tiny.width(), c.tiny.height(), cv.w as u32, cv.h as u32);
                for (j, p) in big.as_bytes().chunks_exact(4).enumerate() {
                    let (x, y) = ((j % cv.w) as i32, (j / cv.w) as i32);
                    let cov = (0.5 - sd_rrect(x as f32 + 0.5, y as f32 + 0.5, w / 2.0, h / 2.0, w / 2.0, h / 2.0, 8.0 * k, 8.0 * k)).clamp(0.0, 1.0);
                    cv.over(x, y, [p[0], p[1], p[2]], p[3] as f32 / 255.0 * cov);
                }
            }
            Kind::Note => {
                let sc = w / 24.0;
                let sw = 1.8 * sc / 2.0;
                let seg = |a: (f32, f32), b: (f32, f32)| move |x: f32, y: f32| sd_seg(x, y, a.0 * sc, a.1 * sc, b.0 * sc, b.1 * sc) - sw;
                let (s1, s2, s3) = (seg((9.0, 18.0), (9.0, 5.5)), seg((9.0, 5.5), (20.0, 3.5)), seg((20.0, 3.5), (20.0, 16.0)));
                let ring = |cx: f32, cy: f32| move |x: f32, y: f32| ((x - cx * sc).hypot(y - cy * sc) - 2.5 * sc).abs() - sw;
                let (r1, r2) = (ring(6.5, 18.0), ring(17.5, 16.0));
                cv.fill(&|_| WHITE, 1.0, &|x, y| s1(x, y).min(s2(x, y)).min(s3(x, y)).min(r1(x, y)).min(r2(x, y)));
            }
            Kind::Track | Kind::Arc => {
                let rw = self.lay.art.map_or(3.0, |a| a.2) * k;
                let r = (w - rw) / 2.0;
                let (cx, cy) = (w / 2.0, h / 2.0);
                if matches!(s.kind, Kind::Track) {
                    cv.fill(&|_| WHITE, 1.0, &|x, y| ((x - cx).hypot(y - cy) - r).abs() - rw / 2.0);
                } else {
                    let v = pct.max(0.02);
                    let end = v * std::f32::consts::TAU;
                    let tip = |a: f32| (cx + r * a.sin(), cy - r * a.cos());
                    let (t0, t1) = (tip(0.0), tip(end));
                    cv.fill(&|_| WHITE, 1.0, &|x, y| {
                        let ring = ((x - cx).hypot(y - cy) - r).abs() - rw / 2.0;
                        let ang = (x - cx).atan2(cy - y).rem_euclid(std::f32::consts::TAU);
                        let arc = if ang <= end { ring } else { f32::MAX };
                        // Round caps (a butt end below 0.5 %, as Ring.svelte).
                        arc.min((x - t0.0).hypot(y - t0.1) - rw / 2.0).min((x - t1.0).hypot(y - t1.1) - rw / 2.0)
                    });
                }
            }
            Kind::Viz => draw_viz(cv, &self.o.viz, &self.lv, k, self.o.viz.color == Col::Rainbow),
            Kind::Btns(s_icon, playing) => {
                let slots = Self::btn_slots(s_icon);
                let sizes = [s_icon, s_icon * 1.15, s_icon];
                for (b, (&(off, sw), &sz)) in slots.iter().zip(&sizes).enumerate() {
                    let cx = (off + sw / 2.0) * k;
                    let (cy, szp) = (h / 2.0, sz * k);
                    icon(cv, b, cx - szp / 2.0, cy - szp / 2.0, szp / 24.0, playing);
                }
            }
        }
    }

    /* ----- views ----- */

    fn card_view(&self) -> WData {
        let l = &self.lay;
        if l.w <= 0.0 {
            return data(0.0, &[], &[]);
        }
        let v = &self.o.viz;
        let mut specs: Vec<Spec> = Vec::new();
        let mut n = vec![0.0f32; SP0];
        n[1] = l.idle as u8 as f32;
        if let Some((x, y, w)) = l.text {
            n[2..9].copy_from_slice(&[1.0, x, y, w, l.fs, l.fs * 1.25, !l.sub.is_empty() as u8 as f32]);
        }
        if let Some(b) = l.bar {
            n[9..14].copy_from_slice(&[1.0, b.x, b.y, b.w, self.pct()]);
        }
        let mut pct = self.pct();
        if let Some(b) = l.behind {
            specs.push(Spec { kind: Kind::Viz, r: b, tint: self.viz_tint(false), op: v.opacity / 100.0 });
        }
        if let Some((a, rad, ring)) = l.art {
            n[14..19].copy_from_slice(&[1.0, a.x, a.y, a.w, rad]);
            let inner = if ring > 0.0 { a.w - 2.0 * ring - 3.0 } else { a.w };
            let ir = R { x: a.x + (a.w - inner) / 2.0, y: a.y + (a.h - inner) / 2.0, w: inner, h: inner };
            if ring > 0.0 {
                // The ring's bg is not drawn: only the track and the arc.
                n[14] = 0.0;
                specs.push(Spec { kind: Kind::Track, r: a, tint: Tint::Fg, op: 0.22 });
                specs.push(Spec { kind: Kind::Arc, r: a, tint: Tint::Accent, op: 1.0 });
            }
            if self.cover.is_some() {
                specs.push(Spec { kind: Kind::Cover(if rad >= a.w / 2.0 { inner / 2.0 } else { rad }), r: ir, tint: Tint::None, op: 1.0 });
            } else {
                let s = (a.w * 0.5).round();
                specs.push(Spec { kind: Kind::Note, r: R { x: a.x + (a.w - s) / 2.0, y: a.y + (a.h - s) / 2.0, w: s, h: s }, tint: Tint::Fg, op: 1.0 });
            }
        }
        if let Some(r) = l.viz {
            specs.push(Spec { kind: Kind::Viz, r, tint: self.viz_tint(false), op: v.opacity / 100.0 });
        }
        if let Some((r, s)) = l.btns {
            specs.push(Spec { kind: Kind::Btns(s, self.playing()), r, tint: Tint::Fg, op: 1.0 });
            let cy = r.y + r.h / 2.0;
            let sl = Self::btn_slots(s);
            n[19..27].copy_from_slice(&[self.hover.map_or(-1.0, |h| h as f32), cy, r.x + sl[0].0 + sl[0].1 / 2.0, r.x + sl[1].0 + sl[1].1 / 2.0, r.x + sl[2].0 + sl[2].1 / 2.0, s + 8.0, s * 1.15 + 8.0, 1.0]);
        }
        if self.hover.is_none() {
            n[19] = -1.0;
        }
        n[0] = specs.len() as f32;
        if l.art.is_none() {
            pct = 0.0;
        }
        let (img, sp) = self.atlas(0, &specs, pct);
        n.extend(sp);
        let mut d = data(l.w, &[&l.title, &l.sub], &n);
        d.img = img;
        d
    }

    fn pop_view(&self) -> PopView {
        let nothing = if self.es { "No suena nada" } else { "Nothing playing" };
        let Some(m) = self.m.as_ref() else {
            let d = data(0.0, &["", "", "", "", "", nothing], &[0.0; 4]);
            return PopView { d, w: POP_W, h: 15.0 };
        };
        let (h, viz, prog, btn) = self.pop_geom();
        let mut specs: Vec<Spec> = Vec::new();
        let mut n = vec![0.0f32; 24];
        n[1] = 1.0;
        if self.cover.is_some() {
            specs.push(Spec { kind: Kind::Backdrop, r: R { x: 0.0, y: 0.0, w: POP_W, h }, tint: Tint::None, op: 0.35 });
            specs.push(Spec { kind: Kind::Cover(10.0), r: R { x: 0.0, y: 0.0, w: POP_ART, h: POP_ART }, tint: Tint::None, op: 1.0 });
        } else {
            let s = (POP_ART * 0.5).round();
            specs.push(Spec { kind: Kind::Note, r: R { x: (POP_ART - s) / 2.0, y: (POP_ART - s) / 2.0, w: s, h: s }, tint: Tint::White, op: 1.0 });
        }
        if let Some(r) = viz {
            specs.push(Spec { kind: Kind::Viz, r, tint: self.viz_tint(true), op: 0.85 });
        }
        specs.push(Spec { kind: Kind::Btns(20.0, m.playing), r: btn, tint: Tint::White, op: 1.0 });
        n[3] = POP_ART + 12.0;
        n[4] = POP_W - POP_ART - 12.0;
        n[2] = if text_w(&m.title, 14.0, 600) > n[4] { 38.0 } else { 19.0 };
        let (pos, dur) = (self.pos().unwrap_or(0.0), m.duration.unwrap_or(0.0));
        if let (Some(t), Some(b)) = (prog, self.pop_bar()) {
            n[5..11].copy_from_slice(&[1.0, t, self.time_w(), b.x, b.w, self.pct()]);
        }
        let cy = btn.y + btn.h / 2.0;
        let sl = Self::btn_slots(20.0);
        n[11..19].copy_from_slice(&[self.pop_hover.map_or(-1.0, |h| h as f32), cy, btn.x + sl[0].0 + sl[0].1 / 2.0, btn.x + sl[1].0 + sl[1].1 / 2.0, btn.x + sl[2].0 + sl[2].1 / 2.0, 28.0, 31.0, 1.0]);
        n[0] = specs.len() as f32;
        n[19] = self.cover.is_some() as u8 as f32;
        let (img, sp) = self.atlas(1, &specs, 0.0);
        n.truncate(20);
        n.extend(sp);
        let meta = [m.album.as_str(), m.app.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ");
        let mut d = data(0.0, &[&m.title, &m.artist, &meta, &clock(pos), &clock(dur), nothing], &n);
        d.img = img;
        PopView { d, w: POP_W, h }
    }
}

fn control(action: &'static str, pos: Option<f64>) {
    // ponytail: a thread per click (WinRT blocks); the backend's event brings the real state back.
    std::thread::spawn(move || _ = lumbak_core::media::media_control(action.into(), pos));
}

fn px(v: f32, k: f32) -> u32 {
    (v * k).round().max(1.0) as u32
}

/// m:ss, or h:mm:ss for long tracks.
fn clock(s: f64) -> String {
    let s = s.max(0.0) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

fn is_es(lang: &str) -> bool {
    match lang {
        "es" => true,
        "en" => false,
        _ => {
            let mut buf = [0u16; 85];
            let n = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut buf) }.max(1) as usize - 1;
            String::from_utf16_lossy(&buf[..n]).to_lowercase().starts_with("es")
        }
    }
}

/* ---------------- sprites ---------------- */

#[derive(Clone, Copy, PartialEq)]
enum Tint {
    None,
    Fg,
    Accent,
    White,
    Rgb([u8; 3]),
}

impl Tint {
    fn code(self) -> ([u8; 3], f32) {
        match self {
            Tint::None => ([0; 3], 0.0),
            Tint::Fg => ([0; 3], 1.0),
            Tint::Accent => ([0; 3], 2.0),
            Tint::White => ([0; 3], 3.0),
            Tint::Rgb(c) => (c, 4.0),
        }
    }
}

#[derive(Clone, Copy)]
enum Kind {
    /// Corner radius in logical px.
    Cover(f32),
    Backdrop,
    Note,
    Track,
    Arc,
    Viz,
    /// Icon size, playing.
    Btns(f32, bool),
}

impl Kind {
    /// Redrawn on every call (the rest is cached while nothing changes).
    fn dynamic(self) -> bool {
        matches!(self, Kind::Arc | Kind::Viz)
    }
}

struct Spec {
    kind: Kind,
    r: R,
    tint: Tint,
    op: f32,
}

/* ---------------- rasteriser ---------------- */

const WHITE: [u8; 3] = [255, 255, 255];

/// A region of the atlas (straight RGBA); drawing is clipped to it.
struct Cv<'a> {
    b: &'a mut [u8],
    stride: usize,
    ox: usize,
    oy: usize,
    w: usize,
    h: usize,
}

impl Cv<'_> {
    /// Source-over of colour `c` at alpha `a` onto the straight-alpha pixel.
    fn over(&mut self, x: i32, y: i32, c: [u8; 3], a: f32) {
        if a <= 0.0 || x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return;
        }
        let i = ((self.oy + y as usize) * self.stride + self.ox + x as usize) * 4;
        let d = &mut self.b[i..i + 4];
        let da = d[3] as f32 / 255.0;
        let oa = a + da * (1.0 - a);
        for j in 0..3 {
            d[j] = ((c[j] as f32 * a + d[j] as f32 * da * (1.0 - a)) / oa).round() as u8;
        }
        d[3] = (oa * 255.0).round() as u8;
    }

    /// Fills where the signed distance `sd` (px, negative inside) is < 0.5, anti-aliased.
    fn fill(&mut self, col: &dyn Fn(i32) -> [u8; 3], a: f32, sd: &dyn Fn(f32, f32) -> f32) {
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                let cov = (0.5 - sd(x as f32 + 0.5, y as f32 + 0.5)).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.over(x, y, col(x), a * cov);
                }
            }
        }
    }

    /// Column `x` filled from `y0` to `y1` (px, fractional ends anti-aliased).
    fn vspan(&mut self, x: i32, y0: f32, y1: f32, c: [u8; 3], a: f32) {
        for y in y0.floor().max(0.0) as i32..(y1.ceil() as i32).min(self.h as i32) {
            let cov = ((y + 1) as f32).min(y1) - (y as f32).max(y0);
            self.over(x, y, c, a * cov.clamp(0.0, 1.0));
        }
    }
}

/// Rounded rectangle (centre, half sizes, top / bottom corner radius) distance.
#[allow(clippy::too_many_arguments)]
fn sd_rrect(px: f32, py: f32, cx: f32, cy: f32, hw: f32, hh: f32, rt: f32, rb: f32) -> f32 {
    let r = if py < cy { rt } else { rb }.min(hw).min(hh);
    let (qx, qy) = ((px - cx).abs() - (hw - r), (py - cy).abs() - (hh - r));
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

fn sd_seg(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (pax, pay, bax, bay) = (px - ax, py - ay, bx - ax, by - ay);
    let t = ((pax * bax + pay * bay) / (bax * bax + bay * bay).max(1e-9)).clamp(0.0, 1.0);
    (pax - bax * t).hypot(pay - bay * t)
}

/// Distance to a triangle (negative inside).
fn sd_tri(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    let d = sd_seg(p.0, p.1, a.0, a.1, b.0, b.1).min(sd_seg(p.0, p.1, b.0, b.1, c.0, c.1)).min(sd_seg(p.0, p.1, c.0, c.1, a.0, a.1));
    let s = |u: (f32, f32), v: (f32, f32)| (v.0 - u.0) * (p.1 - u.1) - (v.1 - u.1) * (p.0 - u.0);
    let (s1, s2, s3) = (s(a, b), s(b, c), s(c, a));
    if (s1 >= 0.0 && s2 >= 0.0 && s3 >= 0.0) || (s1 <= 0.0 && s2 <= 0.0 && s3 <= 0.0) { -d } else { d }
}

/// Transport icon `b` (0 previous, 1 play / pause, 2 next) of View.svelte's 24-unit svgs, drawn
/// at (x0, y0) with `sc` px per unit.
fn icon(cv: &mut Cv, b: usize, x0: f32, y0: f32, sc: f32, playing: bool) {
    let t = |x: f32, y: f32| (x0 + x * sc, y0 + y * sc);
    let (s16, s32) = (1.6 * sc / 2.0, 3.2 * sc / 2.0);
    // Fill + stroke 1.6 with round joins = the triangle grown by half the stroke.
    let tri = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| {
        let (a, b, c) = (t(a.0, a.1), t(b.0, b.1), t(c.0, c.1));
        move |x: f32, y: f32| sd_tri((x, y), a, b, c) - s16
    };
    let line = |a: (f32, f32), b: (f32, f32), hw: f32| {
        let (a, b) = (t(a.0, a.1), t(b.0, b.1));
        move |x: f32, y: f32| sd_seg(x, y, a.0, a.1, b.0, b.1) - hw
    };
    match b {
        0 => {
            let (tr, l) = (tri((18.0, 6.5), (18.0, 17.5), (9.5, 12.0)), line((7.0, 6.0), (7.0, 18.0), s16));
            cv.fill(&|_| WHITE, 1.0, &|x, y| tr(x, y).min(l(x, y)));
        }
        2 => {
            let (tr, l) = (tri((6.0, 6.5), (6.0, 17.5), (14.5, 12.0)), line((17.0, 6.0), (17.0, 18.0), s16));
            cv.fill(&|_| WHITE, 1.0, &|x, y| tr(x, y).min(l(x, y)));
        }
        _ if playing => {
            let (a, c) = (line((8.0, 5.5), (8.0, 18.5), s32), line((16.0, 5.5), (16.0, 18.5), s32));
            cv.fill(&|_| WHITE, 1.0, &|x, y| a(x, y).min(c(x, y)));
        }
        _ => {
            let tr = tri((8.0, 5.5), (8.0, 18.5), (19.0, 12.0));
            cv.fill(&|_| WHITE, 1.0, &|x, y| tr(x, y));
        }
    }
}

fn hsl(h: f32, s: f32, l: f32) -> [u8; 3] {
    let a = s * l.min(1.0 - l);
    let f = |n: f32| {
        let k = (n + h / 30.0).rem_euclid(12.0);
        l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    [(f(0.0) * 255.0).round() as u8, (f(8.0) * 255.0).round() as u8, (f(4.0) * 255.0).round() as u8]
}

/// Waves.svelte `draw`, in physical px (`k` px per logical px). Alpha-only white unless `rainbow`.
fn draw_viz(cv: &mut Cv, v: &Viz, lv: &[f32], k: f32, rainbow: bool) {
    let n = lv.len();
    if n == 0 {
        return;
    }
    let (w, h) = (cv.w as f32, cv.h as f32);
    let mid = h / 2.0;
    let col = move |x: i32| if rainbow { hsl((x as f32 + 0.5) / w * 300.0, 0.9, 0.62) } else { WHITE };
    let slot = w / n as f32;
    let bw = (1.5 * k).max(slot * 0.58);
    let x0 = |i: usize| i as f32 * slot + (slot - bw) / 2.0;
    match v.style {
        Style::Bars | Style::Classic => {
            for (i, &l) in lv.iter().enumerate() {
                let bh = bw.max(l * h);
                let (cx, cy, rb) = (x0(i) + bw / 2.0, if v.style == Style::Bars { mid } else { h - bh / 2.0 }, if v.style == Style::Bars { bw / 2.0 } else { k });
                // Only the columns the bar covers.
                let (a, b) = ((cx - bw / 2.0 - 1.0).floor() as i32, (cx + bw / 2.0 + 1.0).ceil() as i32);
                for x in a.max(0)..b.min(cv.w as i32) {
                    for y in (cy - bh / 2.0 - 1.0).floor().max(0.0) as i32..((cy + bh / 2.0 + 1.0).ceil() as i32).min(cv.h as i32) {
                        let cov = (0.5 - sd_rrect(x as f32 + 0.5, y as f32 + 0.5, cx, cy, bw / 2.0, bh / 2.0, bw / 2.0, rb)).clamp(0.0, 1.0);
                        cv.over(x, y, col(x), cov);
                    }
                }
            }
        }
        Style::Dots => {
            let d = (2.0 * k).max(bw.min(h / 6.0));
            let rows = ((h / (d * 1.5)).floor() as usize).max(1);
            for (i, &l) in lv.iter().enumerate() {
                let lit = (l * rows as f32).round() as usize;
                let cx = i as f32 * slot + slot / 2.0;
                for r in 0..rows {
                    let cy = h - d / 2.0 - r as f32 * d * 1.5;
                    let a = if r < lit { 1.0 } else { 0.14 };
                    for x in (cx - d / 2.0 - 1.0).floor().max(0.0) as i32..((cx + d / 2.0 + 1.0).ceil() as i32).min(cv.w as i32) {
                        for y in (cy - d / 2.0 - 1.0).floor().max(0.0) as i32..((cy + d / 2.0 + 1.0).ceil() as i32).min(cv.h as i32) {
                            let cov = (0.5 - ((x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) - d / 2.0)).clamp(0.0, 1.0);
                            cv.over(x, y, col(x), a * cov);
                        }
                    }
                }
            }
        }
        Style::Wave | Style::Line => {
            // Tapered at both ends so the shape closes nicely.
            let mut pts = vec![0.0f32; n + 2];
            for (i, &l) in lv.iter().enumerate() {
                pts[i + 1] = l * (((i + 1) as f32 / (n + 1) as f32) * std::f32::consts::PI).sin().powf(0.4);
            }
            let at = |u: f32| {
                let u = u.clamp(0.0, (pts.len() - 1) as f32 - 1e-4);
                let i = u.floor() as usize;
                let t = u - i as f32;
                let t = t * t * (3.0 - 2.0 * t);
                pts[i] * (1.0 - t) + pts[i + 1] * t
            };
            let un = (pts.len() - 1) as f32 / w;
            for x in 0..cv.w as i32 {
                let u = (x as f32 + 0.5) * un;
                let v0 = at(u);
                if v.style == Style::Line {
                    let y = |u: f32| h - 1.5 * k - at(u) * (h - 3.0 * k);
                    let yc = y(u);
                    let slope = (y(u + un) - y(u - un)) / 2.0;
                    let ht = (1.5 * k).max(h / 18.0) / 2.0 * slope.hypot(1.0);
                    cv.vspan(x, yc, h, col(x), 0.18);
                    cv.vspan(x, yc - ht, yc + ht, col(x), 1.0);
                } else {
                    for (a, kk) in [(0.35, 1.0), (0.9, 0.62)] {
                        let half = (0.75 * k).max(v0 * kk * h / 2.0);
                        cv.vspan(x, mid - half, mid + half, col(x), a);
                    }
                }
            }
        }
    }
}

/* ---------------- cover decoding (worker) ---------------- */

/// The data URL's image decoded by WIC, cropped square (object-fit: cover) and resampled.
fn decode_cover(url: &str, card_px: u32, pop_px: u32) -> Option<Cover> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let bytes = STANDARD.decode(url.split_once(";base64,")?.1).ok()?;
    let (rgba, w, h) = unsafe {
        _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let stream = SHCreateMemStream(Some(&bytes))?;
        let dec = f.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
        let conv = f.CreateFormatConverter().ok()?;
        conv.Initialize(&dec.GetFrame(0).ok()?, &GUID_WICPixelFormat32bppRGBA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom).ok()?;
        let (mut w, mut h) = (0u32, 0u32);
        conv.GetSize(&mut w, &mut h).ok()?;
        let mut buf = vec![0u8; (w * h * 4) as usize];
        conv.CopyPixels(std::ptr::null(), w * 4, &mut buf).ok()?;
        (buf, w, h)
    };
    if w == 0 || h == 0 {
        return None;
    }
    let side = w.min(h);
    let (cx, cy) = ((w - side) / 2, (h - side) / 2);
    let sq: Vec<u8> = (0..side).flat_map(|y| rgba[(((cy + y) * w + cx) * 4) as usize..][..(side * 4) as usize].iter().copied()).collect();
    let to = |n: u32| resample::resize(&sq, side, side, n, n);
    let mut tiny = to(16);
    // The blurred backdrop is `saturate(1.6)`.
    for p in tiny.make_mut_bytes().chunks_exact_mut(4) {
        let l = 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32;
        for c in &mut p[..3] {
            *c = (l + (*c as f32 - l) * 1.6).clamp(0.0, 255.0) as u8;
        }
    }
    let tint = vivid(to(24).as_bytes());
    Some(Cover { card: to(card_px), pop: to(pop_px), tiny, tint })
}

/// View.svelte `vivid`: the artwork's most vivid colour (saturation-weighted mean), then
/// `hsl(h max(s, 55) clamp(58, l, 72))` so it reads on glass.
fn vivid(px: &[u8]) -> [u8; 3] {
    let (mut r, mut g, mut b, mut wt) = (0.0f32, 0.0, 0.0, 0.0);
    for p in px.chunks_exact(4) {
        let (mx, mn) = (p[0].max(p[1]).max(p[2]) as f32, p[0].min(p[1]).min(p[2]) as f32);
        let k = (mx - mn).powi(2) + 1.0;
        (r, g, b, wt) = (r + p[0] as f32 * k, g + p[1] as f32 * k, b + p[2] as f32 * k, wt + k);
    }
    let (r, g, b) = (r / wt / 255.0, g / wt / 255.0, b / wt / 255.0);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let l = (mx + mn) / 2.0;
    let d = mx - mn;
    let s = if d == 0.0 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) };
    let h = if d == 0.0 {
        0.0
    } else if mx == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if mx == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    hsl(h, s.max(0.55), l.clamp(0.58, 0.72))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opts_clock_geometry() {
        // Defaults, and a wrong type keeps the default.
        let d = parse(&Value::Null);
        assert_eq!((d.format, d.max_width, d.progress, d.idle_hide, d.viz.place, d.viz.style, d.viz.bands, d.viz.fps), (Format::Compact, 180.0, true, false, Place::Beside, Style::Wave, 24, 30));
        let o = parse(&serde_json::json!({"format": "cover", "maxWidth": "x", "viz": {"place": "replace", "fps": 500, "color": "custom", "custom": "#102030", "bands": 8}}));
        assert_eq!((o.format, o.max_width, o.viz.fps, o.viz.bands, o.viz.custom), (Format::Cover, 180.0, 60, 8, [0x10, 0x20, 0x30]));
        // "replace" has no text to replace in Cover; the legacy "waves" format becomes compact + replace.
        assert_eq!(vplace(&o), Some(Place::Beside));
        let w = parse(&serde_json::json!({"format": "waves", "waveStyle": "bars"}));
        assert_eq!((w.format, vplace(&w), w.viz.style), (Format::Compact, Some(Place::Replace), Style::Bars));
        assert_eq!(vplace(&parse(&serde_json::json!({"viz": {"on": false}}))), None);
        assert_eq!((clock(65.4), clock(3725.0)), ("1:05".into(), "1:02:05".into()));
        // The vivid colour of a flat red: red hue, lightness lifted into 58-72 %.
        let red: Vec<u8> = (0..4).flat_map(|_| [200u8, 20, 20, 255]).collect();
        let c = vivid(&red);
        assert!(c[0] > c[1] && c[0] > c[2]);
        // A bar of full level fills its column; zero draws a dot-sized capsule.
        let (mut b, v) = (vec![0u8; 8 * 8 * 4], parse(&Value::Null).viz);
        let mut cv = Cv { b: &mut b, stride: 8, ox: 0, oy: 0, w: 8, h: 8 };
        draw_viz(&mut cv, &Viz { style: Style::Classic, ..v }, &[1.0, 0.0], 1.0, false);
        assert_eq!(b[(4 * 8 + 1) * 4 + 3], 255);
        assert_eq!(b[(2 * 8 + 5) * 4 + 3], 0);
    }
}
