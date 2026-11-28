//! P5 media widget (src/lib/widgets/media/): now playing (Windows media session) with cover /
//! compact / controls formats, an optional audio visualizer and a hover card with seek + transport.
//!
//! Data: `Event::Media` (pushed by the backend watcher) + one `media_now` on a worker for the
//! first state. The position is advanced locally (a 1 s wake, only while it is visible: `progress`
//! or hover). Options: the card's are top-level, everything of the hover card is in `opts.hover`
//! (its own visualizer, `hover.viz`, included): nothing is shared. Levels: one
//! `media_levels_watch` per visualizer (id 0 the card's, id 1 the hover card's, each with its own
//! fps and bands), only while something plays AND a dock is seen AND that visualizer is shown (the
//! hover's while the card or the hover card is hovered); `Event::MediaLevels` redraws at the push
//! rate, and a short decay (own wakes) settles it to zero once paused. Nothing runs while idle.
//!
//! Drawing: Slint's software renderer scales images nearest-neighbour, so everything that is not
//! text or a plain rectangle (cover, ring, note, buttons, visualizer) is rasterised here at exact
//! physical px into one atlas image (`d.img`, regions stacked vertically) and the view only places
//! and tints sprites of it 1:1. Cover decoding (WIC) and resampling run on a worker.
use super::{Inbox, PopView, WIn, Widget, data, text_w};
use crate::platform::Button;
use crate::platform::resample;
use crate::ui::WData;
use lumbak_core::bus::Event;
use lumbak_core::media::now_playing::MediaNow;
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
        vz: [Lv::new(), Lv::new()],
        card_over: false,
        pop_over: false,
        hover: None,
        pop_hover: None,
        tick_due: None,
        epoch: 1,
        cache: [RefCell::new(None), RefCell::new(None)],
    }))
}

/* ---------------- options (index.ts defaults + migrate) ---------------- */

#[derive(Clone, Copy, PartialEq, Debug)]
enum Format {
    Cover,
    Compact,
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

#[derive(Clone, Copy, PartialEq, Debug)]
enum Click {
    None,
    PlayPause,
    Next,
    Previous,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum HPlace {
    Middle,
    Bottom,
    Behind,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Layout {
    Row,
    Stack,
}

/// One visualizer's settings: the card's (`viz`) or the hover card's (`hover.viz`). `place` and
/// `width` are the card's only; `height` is % of the bar in the card and px in the hover card.
#[derive(Clone, PartialEq, Debug)]
struct Viz {
    on: bool,
    place: Place,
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

impl Viz {
    fn card() -> Viz {
        Viz { on: true, place: Place::Beside, style: Style::Wave, color: Col::Accent, custom: [0xff, 0x5f, 0xa2], bands: 24, gain: 1.0, smooth: 0.5, fps: 30, width: 90.0, height: 70.0, opacity: 100.0 }
    }

    fn hover() -> Viz {
        Viz { height: 28.0, opacity: 85.0, ..Viz::card() }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct Hover {
    layout: Layout,
    width: f32,
    cover: bool,
    cover_size: f32,
    cover_radius: f32,
    title: bool,
    title_lines: usize,
    artist: bool,
    album: bool,
    app: bool,
    progress: bool,
    time: bool,
    buttons: [bool; 3],
    btn_size: f32,
    backdrop: bool,
    backdrop_op: f32,
    viz_place: HPlace,
    viz: Viz,
}

#[derive(Clone, PartialEq, Debug)]
struct Opts {
    format: Format,
    max_width: f32,
    progress: bool,
    show_app: bool,
    idle_hide: bool,
    show_title: bool,
    show_artist: bool,
    show_cover: bool,
    /// % of the cover's size; `None` = automatic.
    cover_radius: Option<f32>,
    scroll: bool,
    /// Master switch of the card's transport buttons (any format); `buttons` is which of them.
    btn_on: bool,
    buttons: [bool; 3],
    click: Click,
    /// The popover is on (`opts.pop`, handled by the dock): no levels are captured for it otherwise.
    pop: bool,
    viz: Viz,
    hover: Hover,
}

fn st(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).map(str::to_owned)
}

fn fl(v: &Value, k: &str, d: f32, lo: f32, hi: f32) -> f32 {
    v.get(k).and_then(Value::as_f64).map_or(d, |x| (x as f32).clamp(lo, hi))
}

fn bl(v: &Value, k: &str, d: bool) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(d)
}

fn btns(v: Option<&Value>) -> [bool; 3] {
    let z = Value::Null;
    let v = v.unwrap_or(&z);
    [bl(v, "prev", true), bl(v, "play", true), bl(v, "next", true)]
}

/// A visualizer's keys over `d`, key by key: a wrong type keeps the default.
fn parse_viz(vz: &Value, d: &Viz) -> Viz {
    Viz {
        on: bl(vz, "on", d.on),
        place: match st(vz, "place").as_deref() {
            Some("beside") => Place::Beside,
            Some("below") => Place::Below,
            Some("replace") => Place::Replace,
            Some("behind") => Place::Behind,
            Some("none") => Place::None,
            _ => d.place,
        },
        style: style_of(st(vz, "style").as_deref(), d.style),
        color: match st(vz, "color").as_deref() {
            Some("accent") => Col::Accent,
            Some("cover") => Col::Cover,
            Some("text") => Col::Text,
            Some("rainbow") => Col::Rainbow,
            Some("custom") => Col::Custom,
            _ => d.color,
        },
        custom: st(vz, "custom").and_then(|s| crate::apps::hex(&s)).map_or(d.custom, |c| [c.red(), c.green(), c.blue()]),
        bands: fl(vz, "bands", d.bands as f32, 1.0, 128.0) as usize,
        gain: fl(vz, "gain", d.gain, 0.5, 2.5),
        smooth: fl(vz, "smooth", d.smooth, 0.0, 1.0),
        fps: fl(vz, "fps", d.fps as f32, 1.0, 60.0) as u32, // the backend pushes 60 at most
        width: fl(vz, "width", d.width, 1.0, 2000.0),
        height: fl(vz, "height", d.height, 1.0, 400.0),
        opacity: fl(vz, "opacity", d.opacity, 0.0, 100.0),
    }
}

/// The saved options over the defaults, key by key (`migrate`): a wrong type keeps the default.
/// Old shapes: the card's `viz.popover` and the hover card sharing the card's waves (the hover's
/// own `hover.viz` starts from them), and the first "waves" format.
fn parse(o: &Value) -> Opts {
    let z = Value::Null;
    let mut v = parse_viz(o.get("viz").unwrap_or(&z), &Viz::card());
    let mut format = match st(o, "format").as_deref() {
        Some("cover") => Format::Cover,
        _ => Format::Compact,
    };
    // The first visualizer was a "waves" format with only a style switch.
    if st(o, "format").as_deref() == Some("waves") {
        format = Format::Compact;
        v.place = Place::Replace;
        v.style = style_of(st(o, "waveStyle").as_deref(), Style::Wave);
    }
    let hz = o.get("hover").unwrap_or(&z);
    let hvz = hz.get("viz");
    let mut hd = Viz::hover();
    if hvz.is_none() {
        let popover = bl(o.get("viz").unwrap_or(&z), "popover", true);
        hd = Viz { on: v.on && popover, style: v.style, color: v.color, custom: v.custom, bands: v.bands, gain: v.gain, smooth: v.smooth, fps: v.fps, ..hd };
    }
    let hover = Hover {
        layout: if st(hz, "layout").as_deref() == Some("stack") { Layout::Stack } else { Layout::Row },
        width: fl(hz, "width", 276.0, 180.0, 600.0),
        cover: bl(hz, "cover", true),
        cover_size: fl(hz, "coverSize", 72.0, 24.0, 300.0),
        cover_radius: fl(hz, "coverRadius", 10.0, 0.0, 150.0),
        title: bl(hz, "title", true),
        title_lines: fl(hz, "titleLines", 2.0, 1.0, 3.0).round() as usize,
        artist: bl(hz, "artist", true),
        album: bl(hz, "album", true),
        app: bl(hz, "app", true),
        progress: bl(hz, "progress", true),
        time: bl(hz, "time", true),
        buttons: btns(hz.get("buttons")),
        btn_size: fl(hz, "btnSize", 20.0, 10.0, 48.0),
        backdrop: bl(hz, "backdrop", true),
        backdrop_op: fl(hz, "backdropOpacity", 35.0, 0.0, 100.0) / 100.0,
        viz_place: match hvz.and_then(|h| st(h, "place")).as_deref() {
            Some("bottom") => HPlace::Bottom,
            Some("behind") => HPlace::Behind,
            _ => HPlace::Middle,
        },
        viz: parse_viz(hvz.unwrap_or(&z), &hd),
    };
    Opts {
        format,
        max_width: fl(o, "maxWidth", 180.0, 40.0, 1000.0),
        progress: bl(o, "progress", true),
        show_app: bl(o, "showApp", false),
        idle_hide: st(o, "idle").as_deref() == Some("hide"),
        show_title: bl(o, "showTitle", true),
        show_artist: bl(o, "showArtist", true),
        show_cover: bl(o, "showCover", true),
        cover_radius: o.get("coverRadius").and_then(Value::as_f64).map(|x| (x as f32).clamp(0.0, 50.0)),
        scroll: st(o, "textOverflow").as_deref() == Some("scroll"),
        // Old saves had no `on`: the buttons were the Controls format's.
        // ("controls" is compact now: the buttons switch does it in every format.)
        btn_on: { let ctl = st(o, "format").as_deref() == Some("controls"); o.get("buttons").map_or(ctl, |b| bl(b, "on", ctl)) },
        buttons: btns(o.get("buttons")),
        click: match st(o, "click").as_deref() {
            Some("playpause") => Click::PlayPause,
            Some("next") => Click::Next,
            Some("previous") => Click::Previous,
            _ => Click::None,
        },
        pop: bl(o, "pop", true),
        viz: v,
        hover,
    }
}

fn style_of(s: Option<&str>, d: Style) -> Style {
    match s {
        Some("bars") => Style::Bars,
        Some("classic") => Style::Classic,
        Some("wave") => Style::Wave,
        Some("line") => Style::Line,
        Some("dots") => Style::Dots,
        _ => d,
    }
}

/// Only the cover is shown on the card (Cover style, or no text line is on): the cover layout.
fn cover_like(o: &Opts) -> bool {
    o.format == Format::Cover || !(o.show_title || o.show_artist || o.show_app)
}

/// `vizPlace`: where the waves really go; "below"/"replace" have no text to sit by in the cover layout.
fn vplace(o: &Opts) -> Option<Place> {
    match o.viz.place {
        _ if !o.viz.on => None,
        Place::None => None,
        Place::Below | Place::Replace if cover_like(o) => Some(Place::Beside),
        p => Some(p),
    }
}

/* ---------------- state ---------------- */

const PAD: f32 = 4.0;
const GAP: f32 = 8.0;
/// Inner padding of the hover card (inside the dock's popover frame).
const POP_IN: f32 = 8.0;
/// Header of `d.n` (see media.slint), then sprites of `SP_N` numbers from `SP0` (card) / `POP_SP0` (hover).
const SP0: usize = 32;
const POP_SP0: usize = 32;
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
    /// The first text line is the title (bold); otherwise it is the artist / app line.
    bold: bool,
    scroll: bool,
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

/// The hover card's layout (logical px).
struct PopG {
    h: f32,
    cover: Option<R>,
    /// Text box (x, y, w, h), height of the title lines, centred text.
    tx: f32,
    ty: f32,
    tw: f32,
    th: f32,
    title_h: f32,
    center: bool,
    viz: Option<R>,
    /// Progress row top.
    prog: Option<f32>,
    btn: Option<R>,
}

/// One visualizer's live levels (surface 0: the card, 1: the hover card).
struct Lv {
    lv: Vec<f32>,
    target: Vec<f32>,
    last_data: Instant,
    last_draw: Instant,
    /// (fps, bands) of the running `media_levels_watch` (id = the surface).
    watching: Option<(u32, usize)>,
    decay_due: Option<Instant>,
}

impl Lv {
    fn new() -> Lv {
        Lv { lv: Vec::new(), target: Vec::new(), last_data: Instant::now(), last_draw: Instant::now(), watching: None, decay_due: None }
    }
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
    vz: [Lv; 2],
    card_over: bool,
    pop_over: bool,
    hover: Option<usize>,
    pop_hover: Option<usize>,
    tick_due: Option<Instant>,
    /// Bumped by anything that changes the static part of the atlases.
    epoch: u64,
    /// Static atlas per surface (card, pop): (epoch, region sizes, pixels).
    cache: [RefCell<Option<(u64, Vec<(u32, u32)>, SharedPixelBuffer<Rgba8Pixel>)>>; 2],
}

impl Widget for Media {
    fn configure(&mut self, inst: &WidgetInstance, s: &Settings) {
        self.o = parse(&inst.opts);
        self.icon = super::scale(s);
        self.k = (unsafe { windows::Win32::UI::HiDpi::GetDpiForSystem() } as f32 / 96.0).max(1.0);
        self.es = is_es(&s.lang);
        for s in 0..2 {
            let n = self.cfg(s).bands;
            if self.vz[s].lv.len() != n {
                self.vz[s].lv = vec![0.0; n];
                self.vz[s].target.clear();
            }
        }
        if self.m.is_none() && !self.got_event && self.job.is_none() && self.first.due().is_none() {
            let f = self.first.clone();
            // ponytail: one thread per start, media_now blocks on WinRT.
            std::thread::spawn(move || f.put(lumbak_core::media::now_playing::media_now()));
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
            Event::MediaLevels { to, levels } if *to == self.label => {
                let mut shown = false;
                for s in 0..2 {
                    let bands = self.cfg(s).bands;
                    if self.vz[s].watching.is_none() {
                        continue;
                    }
                    if let Some(l) = levels.get(&bands) {
                        self.vz[s].target = l.clone();
                        self.vz[s].last_data = Instant::now();
                        self.step(s);
                        shown |= self.shows_viz(s);
                    }
                }
                shown
            }
            _ => false,
        }
    }

    fn next_wake(&self) -> Option<Instant> {
        [self.tick_due, self.vz[0].decay_due, self.vz[1].decay_due, self.covers.due(), self.first.due()].into_iter().flatten().min()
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
        for s in 0..2 {
            if self.vz[s].decay_due.is_some_and(|t| t <= now) {
                self.step(s);
                changed |= self.shows_viz(s);
            }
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
        let mut pressed = false;
        if let WIn::Up(Button::Left, ..) = ev {
            if let Some(b) = hover {
                self.press(b);
            } else if self.m.is_some() {
                // The click action of the card, outside the buttons.
                match self.o.click {
                    Click::None => {}
                    Click::PlayPause => self.press(1),
                    Click::Next => self.press(2),
                    Click::Previous => self.press(0),
                }
                pressed = self.o.click != Click::None;
            }
        }
        let changed = over != self.card_over || hover != self.hover || pressed;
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
        for s in 0..2 {
            if self.vz[s].watching.take().is_some() {
                lumbak_core::media::levels::media_levels_unwatch(&self.label, s as u32);
            }
        }
    }
}

impl Media {
    fn dirty(&mut self) {
        self.epoch += 1;
    }

    /// The visualizer of a surface: 0 the card's, 1 the hover card's.
    fn cfg(&self, s: usize) -> &Viz {
        if s == 0 { &self.o.viz } else { &self.o.hover.viz }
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

    /// Does a surface show its visualizer right now (apart from playing / seen)?
    fn shows_viz(&self, s: usize) -> bool {
        if s == 0 {
            self.o.viz.on && (self.lay.viz.is_some() || self.lay.behind.is_some())
        } else {
            self.o.pop && self.o.hover.viz.on && (self.card_over || self.pop_over)
        }
    }

    /// Start or stop what runs only while needed: the 1 s position tick, the levels capture of
    /// each surface (its own subscription, its own fps and bands).
    fn sync(&mut self) {
        self.reschedule();
        for s in 0..2 {
            let (fps, bands) = (self.cfg(s).fps, self.cfg(s).bands);
            let want = (self.playing() && self.seen && self.shows_viz(s)).then_some((fps, bands));
            if want != self.vz[s].watching {
                if self.vz[s].watching.take().is_some() {
                    lumbak_core::media::levels::media_levels_unwatch(&self.label, s as u32);
                }
                if let Some((fps, bands)) = want {
                    lumbak_core::media::levels::media_levels_watch(&self.label, s as u32, fps, bands);
                    self.vz[s].watching = want;
                } else {
                    self.vz[s].target.clear();
                    self.decay(s);
                }
            }
        }
    }

    fn reschedule(&mut self) {
        let open = self.card_over || self.pop_over;
        let need = self.playing() && self.m.as_ref().is_some_and(|m| m.duration.is_some()) && (self.o.progress || (open && self.o.hover.progress));
        self.tick_due = match (need, self.tick_due) {
            (true, None) => Some(Instant::now() + Duration::from_secs(1)),
            (false, _) => None,
            (_, t) => t,
        };
    }

    /// One smoothing step toward the target (Waves.svelte `frame`): fast attack, slow release.
    fn step(&mut self, s: usize) {
        let now = Instant::now();
        let (bands, gain, smooth, fps) = {
            let v = self.cfg(s);
            (v.bands, v.gain, v.smooth, v.fps)
        };
        let playing = self.playing();
        let z = &mut self.vz[s];
        let live = z.watching.is_some() && playing && now.duration_since(z.last_data) < Duration::from_millis(500);
        let dt = now.duration_since(z.last_draw).as_secs_f32() * 1000.0;
        z.last_draw = now;
        let k = dt.min(100.0) / (1000.0 / 60.0);
        let (up, down) = (1.0 - 0.45f32.powf(k), 1.0 - (0.96 - (1.0 - smooth) * 0.3).powf(k));
        if z.lv.len() != bands {
            z.lv = vec![0.0; bands];
        }
        for (i, o) in z.lv.iter_mut().enumerate() {
            let t = if live { (z.target.get(i).copied().unwrap_or(0.0) * gain).min(1.0) } else { 0.0 };
            *o += (t - *o) * if t > *o { up } else { down };
        }
        // Settling (no data coming): wake again until it is flat; then sleep.
        z.decay_due = (!live && z.lv.iter().any(|&l| l > 0.005)).then(|| now + Duration::from_millis(1000 / fps.max(1) as u64));
    }

    fn decay(&mut self, s: usize) {
        let fps = self.cfg(s).fps;
        let z = &mut self.vz[s];
        if z.lv.iter().any(|&l| l > 0.005) && z.decay_due.is_none() {
            z.decay_due = Some(Instant::now() + Duration::from_millis(1000 / fps.max(1) as u64));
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
        let h = &self.o.hover;
        (px(inner, self.k), px(h.cover_size.min(h.width - 2.0 * POP_IN), self.k))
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
        let h = i + 14.0; // the bubble: `i` is widgets::scale (tile), bar_h = tile + 14
        let cy = h / 2.0;
        let mut l = CardLay { idle: self.m.is_none(), scroll: o.scroll, bold: true, ..Default::default() };
        if self.m.is_none() && o.idle_hide {
            self.lay = l;
            return;
        }
        let c = (i * 0.82).round();
        let fs = (i * 0.34).clamp(10.0, 13.0);
        let lh = fs * 1.25;
        let v = &o.viz;
        let bare = cover_like(o);
        let place = self.m.as_ref().and_then(|_| vplace(o));
        let (viz_h, below_h) = ((i * v.height / 100.0).round().max(8.0), (i * 0.34 * v.height / 100.0).round().max(6.0));
        // The cover's corner radius: the option (% of its size), or `auto`.
        let radius = |auto: f32| o.cover_radius.map_or(auto, |p| p / 100.0 * c);
        let mut x = PAD;
        l.fs = fs;
        if bare || self.m.is_none() {
            let ring = (o.progress && self.m.is_some()).then(|| (c * 0.09).round().max(3.0)).unwrap_or(0.0);
            let rad = if ring > 0.0 { c / 2.0 } else if self.m.is_some() { radius(c / 2.0) } else { radius(8.0) };
            l.art = Some((R { x, y: cy - c / 2.0, w: c, h: c }, rad, ring));
            x += c + GAP;
            if place == Some(Place::Beside) {
                l.viz = Some(R { x, y: cy - viz_h / 2.0, w: v.width, h: viz_h });
                x += v.width + GAP;
            }
        } else {
            let m = self.m.as_ref().unwrap();
            if o.show_cover {
                l.art = Some((R { x, y: cy - c / 2.0, w: c, h: c }, radius(7.0), 0.0));
                x += c + GAP;
            }
            let sub = [if o.show_artist { m.artist.as_str() } else { "" }, if o.show_app { m.app.as_str() } else { "" }].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" · ");
            // Without the title the artist line is the only (regular) one.
            (l.bold, l.title, l.sub) = if o.show_title { (true, m.title.clone(), sub) } else { (false, sub, String::new()) };
            let fixed = matches!(place, Some(Place::Replace | Place::Below));
            let iw = if fixed { o.max_width } else { text_w(&l.title, fs, if l.bold { 600 } else { 400 }).max(text_w(&l.sub, fs, 400)).clamp(40.0, o.max_width) };
            let rep_h = (viz_h * if o.progress { 0.8 } else { 1.0 }).round();
            let first = if place == Some(Place::Replace) { rep_h } else if l.sub.is_empty() { lh } else { 2.0 * lh };
            let below = place == Some(Place::Below);
            let second = if below { Some(below_h) } else if o.progress { Some(3.0) } else { None };
            let total = first + second.map_or(0.0, |s| 3.0 + s);
            // Up by the first line's top half-leading: the ink starts that far below its box, while
            // the bar's bottom is its edge, so a box-centred stack reads low.
            // Replace + bar: quiet waves are a line in the middle of their box, loud ones fill it;
            // up by a quarter of the box sits between the two.
            let y0 = cy - total / 2.0 - if place == Some(Place::Replace) { if second.is_some() { rep_h / 4.0 } else { 0.0 } } else { (lh - fs) / 2.0 };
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
        }
        // After the text / cover / visualizer, in every format; `x` (hence `l.w`) includes them.
        if o.btn_on && self.m.is_some() && o.buttons.iter().any(|&b| b) {
            let s = (i * 0.42).round();
            let (bw, bh) = (btns_w(s, o.buttons), s * 1.15 + 8.0);
            l.btns = Some((R { x, y: cy - bh / 2.0, w: bw, h: bh }, s));
            x += bw + GAP;
        }
        l.w = (x - GAP + PAD).max(0.0);
        if place == Some(Place::Behind) {
            let bh = (h * v.height / 100.0).round();
            l.behind = Some(R { x: 0.0, y: cy - bh / 2.0, w: l.w, h: bh });
        }
        self.lay = l;
    }

    fn btn_at(&self, x: f32, y: f32) -> Option<usize> {
        let (r, s) = self.lay.btns?;
        Self::hit(r, s, self.o.buttons, x, y)
    }

    fn hit(r: R, s: f32, mask: [bool; 3], x: f32, y: f32) -> Option<usize> {
        let cy = r.y + r.h / 2.0;
        btn_slots(s, mask).iter().position(|&(off, w)| w > 0.0 && x >= r.x + off && x < r.x + off + w && (y - cy).abs() <= w / 2.0)
    }

    /* ----- hover card geometry ----- */

    /// (title, artist, album · app) of the hover card: empty when its line is off.
    fn pop_texts(m: &MediaNow, h: &Hover) -> (String, String, String) {
        let pick = |on: bool, s: &str| if on { s.to_owned() } else { String::new() };
        let meta = [pick(h.album, &m.album), pick(h.app, &m.app)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
        (pick(h.title, &m.title), pick(h.artist, &m.artist), meta)
    }

    fn pop_geom(&self) -> Option<PopG> {
        let (m, h) = (self.m.as_ref()?, &self.o.hover);
        // Everything sits `p` inside the card (the dock frame adds its own padding around it).
        let p = POP_IN;
        let w = h.width - 2.0 * p;
        let (title, artist, meta) = Self::pop_texts(m, h);
        let cs = h.cover_size.min(w);
        let tw = if h.layout == Layout::Row && h.cover { w - cs - 12.0 } else { w };
        let title_h = if title.is_empty() { 0.0 } else { (text_w(&title, 14.0, 600) / tw.max(1.0)).ceil().max(1.0).min(h.title_lines as f32) * 19.0 };
        let text_h = title_h + if artist.is_empty() { 0.0 } else { 16.0 } + if meta.is_empty() { 0.0 } else { 14.0 };
        let (hh, cover, tx, ty, th, center) = match h.layout {
            Layout::Row => {
                let hh = if h.cover { cs.max(text_h) } else { text_h };
                (hh, h.cover.then(|| R { x: p, y: p + (hh - cs) / 2.0, w: cs, h: cs }), p + if h.cover { cs + 12.0 } else { 0.0 }, p, hh, false)
            }
            Layout::Stack => {
                let ty = p + if h.cover { cs + if text_h > 0.0 { 12.0 } else { 0.0 } } else { 0.0 };
                (ty - p + text_h, h.cover.then(|| R { x: p + ((w - cs) / 2.0).round(), y: p, w: cs, h: cs }), p, ty, text_h, true)
            }
        };
        let mut y = p + hh;
        let (vh, mut viz) = (h.viz.height, None);
        if h.viz.on && h.viz_place == HPlace::Middle {
            let r = R { x: p, y: y + 10.0, w, h: vh };
            y = r.y + r.h;
            viz = Some(r);
        }
        let prog = (h.progress && m.duration.is_some()).then(|| {
            let t = y + 10.0;
            y = t + 16.0;
            t
        });
        let btn = h.buttons.iter().any(|&b| b).then(|| {
            let (bw, bh) = (btns_w(h.btn_size, h.buttons), h.btn_size * 1.15 + 8.0);
            let r = R { x: p + ((w - bw) / 2.0).round(), y: y + 6.0, w: bw, h: bh };
            y = r.y + bh;
            r
        });
        if h.viz.on && h.viz_place == HPlace::Bottom {
            let r = R { x: p, y: y + 10.0, w, h: vh };
            y = r.y + r.h;
            viz = Some(r);
        }
        if h.viz.on && h.viz_place == HPlace::Behind {
            viz = Some(R { x: p, y: p, w, h: y - p });
        }
        Some(PopG { h: y + p, cover, tx, ty, tw, th, title_h, center, viz, prog, btn })
    }

    /// The progress bar (the whole row, or between the two times).
    fn pop_bar(&self) -> Option<R> {
        let t = self.pop_geom()?.prog?;
        let w = self.o.hover.width - 2.0 * POP_IN;
        Some(if self.o.hover.time {
            let lw = self.time_w();
            R { x: POP_IN + lw + 10.0, y: t, w: w - 2.0 * (lw + 10.0), h: 16.0 }
        } else {
            R { x: POP_IN, y: t, w, h: 16.0 }
        })
    }

    fn time_w(&self) -> f32 {
        let d = self.m.as_ref().and_then(|m| m.duration).unwrap_or(0.0);
        let s: String = clock(d).chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect();
        text_w(&s, 11.0, 400)
    }

    fn pop_btn_at(&self, x: f32, y: f32) -> Option<usize> {
        let r = self.pop_geom()?.btn?;
        Self::hit(r, self.o.hover.btn_size, self.o.hover.buttons, x, y)
    }

    /* ----- atlas ----- */

    /// Tint of a visualizer (surface 0 card, 1 hover card): (tint, baked rainbow).
    fn viz_tint(&self, s: usize) -> Tint {
        let v = self.cfg(s);
        match v.color {
            Col::Accent => Tint::Accent,
            Col::Text if s == 1 => Tint::White,
            Col::Text => Tint::Fg,
            Col::Cover => self.cover.as_ref().map_or(Tint::Accent, |c| Tint::Rgb(c.tint)),
            Col::Custom => Tint::Rgb(v.custom),
            Col::Rainbow => Tint::None,
        }
    }

    /// Paint `specs` into an atlas (static regions cached per `epoch`), return it and the sprite numbers.
    fn atlas(&self, surf: usize, specs: &[Spec], pct: f32) -> (Image, Vec<f32>) {
        let k = self.k;
        let sizes: Vec<(u32, u32)> = specs.iter().map(|s| (px(s.r.w, k), px(s.r.h, k))).collect();
        let (aw, ah) = (sizes.iter().map(|s| s.0).max().unwrap_or(1), sizes.iter().map(|s| s.1).sum::<u32>().max(1));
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
            Kind::Cover(shape_r, pop) => {
                let Some(c) = &self.cover else { return };
                let src = if pop { &c.pop } else { &c.card };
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
                    let cov = (0.5 - sd_rrect(x as f32 + 0.5, y as f32 + 0.5, w / 2.0, h / 2.0, w / 2.0, h / 2.0, 13.0 * k, 13.0 * k)).clamp(0.0, 1.0); // the frame's 14 px radius, inside its border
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
            Kind::Viz(surf) => {
                let v = self.cfg(surf);
                draw_viz(cv, v, &self.vz[surf].lv, k, v.color == Col::Rainbow)
            }
            Kind::Btns(s_icon, playing, mask) => {
                let slots = btn_slots(s_icon, mask);
                let sizes = [s_icon, s_icon * 1.15, s_icon];
                for (b, (&(off, sw), &sz)) in slots.iter().zip(&sizes).enumerate() {
                    if !mask[b] {
                        continue;
                    }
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
        n[27] = l.bold as u8 as f32;
        n[28] = l.scroll as u8 as f32;
        if let Some(b) = l.bar {
            n[9..14].copy_from_slice(&[1.0, b.x, b.y, b.w, self.pct()]);
        }
        let mut pct = self.pct();
        if let Some(b) = l.behind {
            specs.push(Spec { kind: Kind::Viz(0), r: b, tint: self.viz_tint(0), op: v.opacity / 100.0 });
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
                specs.push(Spec { kind: Kind::Cover(if rad >= a.w / 2.0 { inner / 2.0 } else { rad }, false), r: ir, tint: Tint::None, op: 1.0 });
            } else {
                let s = (a.w * 0.5).round();
                specs.push(Spec { kind: Kind::Note, r: R { x: a.x + (a.w - s) / 2.0, y: a.y + (a.h - s) / 2.0, w: s, h: s }, tint: Tint::Fg, op: 1.0 });
            }
        }
        if let Some(r) = l.viz {
            specs.push(Spec { kind: Kind::Viz(0), r, tint: self.viz_tint(0), op: v.opacity / 100.0 });
        }
        if let Some((r, s)) = l.btns {
            let mask = self.o.buttons;
            specs.push(Spec { kind: Kind::Btns(s, self.playing(), mask), r, tint: Tint::Fg, op: 1.0 });
            let cy = r.y + r.h / 2.0;
            let sl = btn_slots(s, mask);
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
        let h = &self.o.hover;
        let nothing = if self.es { "No suena nada" } else { "Nothing playing" };
        let (Some(m), Some(g)) = (self.m.as_ref(), self.pop_geom()) else {
            let d = data(0.0, &["", "", "", "", "", nothing], &[0.0; 4]);
            return PopView { d, w: h.width, h: 15.0 };
        };
        let w = h.width;
        let mut specs: Vec<Spec> = Vec::new();
        let mut n = vec![0.0f32; POP_SP0];
        n[1] = 1.0;
        if h.backdrop && self.cover.is_some() {
            // The whole popover, inside the frame's 1 px border (WidgetPop pads us 13/11 px), as the
            // Settings preview does: not a box within the frame.
            let (px, py) = (super::POP_PAD_X - 1.0, super::POP_PAD_Y - 1.0);
            specs.push(Spec { kind: Kind::Backdrop, r: R { x: -px, y: -py, w: w + 2.0 * px, h: g.h + 2.0 * py }, tint: Tint::None, op: h.backdrop_op });
        }
        let viz = g.viz.map(|r| Spec { kind: Kind::Viz(1), r, tint: self.viz_tint(1), op: h.viz.opacity / 100.0 });
        let behind = h.viz_place == HPlace::Behind;
        if behind && let Some(s) = viz {
            specs.push(s);
        }
        if let Some(r) = g.cover {
            let rad = h.cover_radius.min(r.w / 2.0);
            if self.cover.is_some() {
                specs.push(Spec { kind: Kind::Cover(rad, true), r, tint: Tint::None, op: 1.0 });
            } else {
                let s = (r.w * 0.5).round();
                specs.push(Spec { kind: Kind::Note, r: R { x: r.x + (r.w - s) / 2.0, y: r.y + (r.h - s) / 2.0, w: s, h: s }, tint: Tint::White, op: 1.0 });
            }
            n[25..30].copy_from_slice(&[1.0, r.x, r.y, r.w, rad]);
        }
        if !behind && let Some(s) = viz {
            specs.push(s);
        }
        if let Some(b) = g.btn {
            specs.push(Spec { kind: Kind::Btns(h.btn_size, m.playing, h.buttons), r: b, tint: Tint::White, op: 1.0 });
            let cy = b.y + b.h / 2.0;
            let (s, sl) = (h.btn_size, btn_slots(h.btn_size, h.buttons));
            n[11..19].copy_from_slice(&[self.pop_hover.map_or(-1.0, |x| x as f32), cy, b.x + sl[0].0 + sl[0].1 / 2.0, b.x + sl[1].0 + sl[1].1 / 2.0, b.x + sl[2].0 + sl[2].1 / 2.0, s + 8.0, s * 1.15 + 8.0, 1.0]);
        }
        n[2] = g.title_h;
        n[3] = g.tx;
        n[4] = g.tw;
        n[20] = g.ty;
        n[21] = g.th;
        n[22] = g.center as u8 as f32;
        n[23] = (h.title_lines == 1) as u8 as f32;
        n[24] = h.time as u8 as f32;
        n[30] = POP_IN;
        let (pos, dur) = (self.pos().unwrap_or(0.0), m.duration.unwrap_or(0.0));
        if let (Some(t), Some(b)) = (g.prog, self.pop_bar()) {
            n[5..11].copy_from_slice(&[1.0, t, if h.time { self.time_w() } else { 0.0 }, b.x, b.w, self.pct()]);
        }
        n[0] = specs.len() as f32;
        n[19] = self.cover.is_some() as u8 as f32;
        let (img, sp) = self.atlas(1, &specs, 0.0);
        n.extend(sp);
        let (title, artist, meta) = Self::pop_texts(m, h);
        let mut d = data(0.0, &[&title, &artist, &meta, &clock(pos), &clock(dur), nothing], &n);
        d.img = img;
        PopView { d, w, h: g.h.max(8.0) }
    }
}

/// Centres of the transport buttons (x offset from the sprite box start, hit width); a button that
/// is off has width 0 and the others close up.
fn btn_slots(s: f32, mask: [bool; 3]) -> [(f32, f32); 3] {
    let widths = [s + 8.0, s * 1.15 + 8.0, s + 8.0];
    let (mut out, mut off) = ([(0.0, 0.0); 3], 0.0);
    for i in 0..3 {
        if mask[i] {
            out[i] = (off, widths[i]);
            off += widths[i] + 2.0;
        }
    }
    out
}

/// Width of the transport buttons box.
fn btns_w(s: f32, mask: [bool; 3]) -> f32 {
    btn_slots(s, mask).iter().map(|&(off, w)| off + w).fold(0.0, f32::max)
}

fn control(action: &'static str, pos: Option<f64>) {
    // ponytail: a thread per click (WinRT blocks); the backend's event brings the real state back.
    std::thread::spawn(move || _ = lumbak_core::media::now_playing::media_control(action.into(), pos));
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
    /// Corner radius in logical px, the hover card's cover (else the card's).
    Cover(f32, bool),
    Backdrop,
    Note,
    Track,
    Arc,
    /// Surface: 0 the card's visualizer, 1 the hover card's.
    Viz(usize),
    /// Icon size, playing, which buttons.
    Btns(f32, bool, [bool; 3]),
}

impl Kind {
    /// Redrawn on every call (the rest is cached while nothing changes).
    fn dynamic(self) -> bool {
        matches!(self, Kind::Arc | Kind::Viz(_))
    }
}

#[derive(Clone, Copy)]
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
        assert_eq!((d.show_title, d.show_artist, d.show_cover, d.cover_radius, d.scroll, d.buttons, d.click), (true, true, true, None, false, [true; 3], Click::None));
        // The hover defaults are today's hover card: its own waves at 85 %, 28 px, under the text.
        let h = &d.hover;
        assert_eq!((h.layout, h.width, h.cover_size, h.cover_radius, h.title_lines, h.backdrop_op, h.viz_place), (Layout::Row, 276.0, 72.0, 10.0, 2, 0.35, HPlace::Middle));
        assert_eq!((h.viz.on, h.viz.height, h.viz.opacity, h.btn_size, h.buttons), (true, 28.0, 85.0, 20.0, [true; 3]));
        let o = parse(&serde_json::json!({"format": "cover", "maxWidth": "x", "viz": {"place": "replace", "fps": 500, "color": "custom", "custom": "#102030", "bands": 8}}));
        assert_eq!((o.format, o.max_width, o.viz.fps, o.viz.bands, o.viz.custom), (Format::Cover, 180.0, 60, 8, [0x10, 0x20, 0x30]));
        // "replace" has no text to replace in Cover; the legacy "waves" format becomes compact + replace.
        assert_eq!(vplace(&o), Some(Place::Beside));
        let w = parse(&serde_json::json!({"format": "waves", "waveStyle": "bars"}));
        assert_eq!((w.format, vplace(&w), w.viz.style), (Format::Compact, Some(Place::Replace), Style::Bars));
        assert_eq!(vplace(&parse(&serde_json::json!({"viz": {"on": false}}))), None);
        // Old shape: the hover shared the card's waves (`viz.popover` gone) -> its own copy starts from them.
        let old = parse(&serde_json::json!({"viz": {"style": "dots", "bands": 12, "color": "rainbow", "popover": true}}));
        assert_eq!((old.hover.viz.on, old.hover.viz.style, old.hover.viz.bands, old.hover.viz.color), (true, Style::Dots, 12, Col::Rainbow));
        assert!(!parse(&serde_json::json!({"viz": {"popover": false}})).hover.viz.on);
        assert!(!parse(&serde_json::json!({"viz": {"on": false}})).hover.viz.on);
        // New shape: the two visualizers are independent, and the card's `on` no longer hides the hover's.
        let n = parse(&serde_json::json!({"viz": {"on": false, "style": "bars"}, "hover": {"layout": "stack", "title": false, "titleLines": 9, "buttons": {"play": false}, "viz": {"on": true, "place": "behind", "bands": 10, "fps": "x"}}}));
        assert_eq!((n.viz.on, n.viz.style, n.hover.viz.on, n.hover.viz.style, n.hover.viz.bands, n.hover.viz.fps, n.hover.viz_place), (false, Style::Bars, true, Style::Wave, 10, 30, HPlace::Behind));
        assert_eq!((n.hover.layout, n.hover.title, n.hover.title_lines, n.hover.buttons, n.buttons), (Layout::Stack, false, 3, [true, false, true], [true; 3]));
        // Card options: no text lines makes it the cover layout.
        let c = parse(&serde_json::json!({"showTitle": false, "showArtist": false, "coverRadius": 120, "textOverflow": "scroll", "click": "next", "buttons": {"prev": false}}));
        assert_eq!((cover_like(&c), c.cover_radius, c.scroll, c.click, c.buttons), (true, Some(50.0), true, Click::Next, [false, true, true]));
        assert!(!cover_like(&parse(&Value::Null)));
        // Card buttons master switch: off by default, old "controls" saves migrate to on, an explicit `on` wins.
        assert!(!c.btn_on && !parse(&Value::Null).btn_on);
        assert!(parse(&serde_json::json!({"format": "controls"})).btn_on);
        assert!(parse(&serde_json::json!({"format": "controls", "buttons": {"prev": false}})).btn_on);
        assert!(!parse(&serde_json::json!({"format": "controls", "buttons": {"on": false}})).btn_on);
        assert!(parse(&serde_json::json!({"format": "cover", "buttons": {"on": true}})).btn_on);
        assert_eq!((clock(65.4), clock(3725.0)), ("1:05".into(), "1:02:05".into()));
        // Buttons that are off close up the others.
        assert_eq!(btn_slots(20.0, [false, true, true]), [(0.0, 0.0), (0.0, 31.0), (33.0, 28.0)]);
        assert_eq!(btns_w(20.0, [true; 3]), 2.0 * 28.0 + 31.0 + 4.0);
        assert_eq!(btns_w(20.0, [false; 3]), 0.0);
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
