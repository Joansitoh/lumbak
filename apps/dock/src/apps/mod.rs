//! The dock's app icons: pinned apps (state.json) + running ones (lumbak-core's window list,
//! re-read on `Event::Windows`, never polled), one list per dock (`perMonitor`), the user's order,
//! icons extracted on a worker thread, the Start button's look, and what a click does.
//! The rows themselves (animation, drag, the Slint model) live in tiles.rs.
pub mod tiles;
use crate::bar::dock::Monitor;
use lumbak_core::shell::apps::{self, Win};
use lumbak_core::shell::{flyouts, taskband, tray::Rgba};
use lumbak_core::bus::{Event, emit};
use lumbak_core::settings::{self, AppLook, DockState, Pin, Settings, load_state, save_state};
use std::collections::BTreeMap;
use slint::{Color, Image, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, mpsc};
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

/// A closed app's tile shrinks away this long before it leaves the list.
const LEAVE: Duration = Duration::from_millis(260);
/// Extra px between the Start button and the first app when the separator shows
/// (the 1 px line + 2 × 6 px margin + 2 × 4 px flex gap, minus the usual single gap).
pub const SEP_EXTRA: f32 = 17.0;

/// One window of an app.
#[derive(Clone)]
pub struct Wn {
    pub hwnd: isize,
    pub minimized: bool,
    pub title: String,
    /// Top-left of its monitor (physical px).
    mon: (i32, i32),
}

pub struct AppTile {
    /// Stable per app for the session: the row keeps its animation when the list reorders.
    pub id: u32,
    /// `shell:AppsFolder\<AUMID>` or the exe path: groups windows and launches the app.
    pub app: Rc<str>,
    /// Pin name, else its first window's title, else the exe name.
    pub name: Rc<str>,
    pub img: Image,
    /// Bumped when `img` changed.
    pub rev: u32,
    /// Its windows on this dock's monitor, in a stable order (by HWND): one dot each, and the
    /// lit dot moves to whichever is in front without the others reshuffling.
    pub wins: Vec<Wn>,
    /// Its front-most window (what a click on a background app brings up).
    pub recent: isize,
    /// Closed and unpinned: shrinking away.
    pub leaving: bool,
    pub band: Band,
}

/// Taskbar button state (core `taskband`): a window's, or a tile's from its windows'.
#[derive(Clone, Default, PartialEq)]
pub struct Band {
    /// TBPFLAG (0: no progress).
    pub state: u32,
    pub progress: f32,
    /// An overlay is set; `overlay` is empty when its icon couldn't be read (the tile draws a dot).
    pub badge: bool,
    pub overlay: Image,
    pub flash: bool,
}

impl Band {
    /// A tile from its windows: flashing if any is, the first one's progress and the first badge.
    fn of<'a>(wins: impl Iterator<Item = &'a Band> + Clone) -> Band {
        let mut t = Band { flash: wins.clone().any(|b| b.flash), ..Band::default() };
        if let Some(b) = wins.clone().find(|b| b.state != 0) {
            (t.state, t.progress) = (b.state, b.progress);
        }
        if let Some(b) = wins.clone().find(|b| b.badge) {
            (t.badge, t.overlay) = (true, b.overlay.clone());
        }
        t
    }
}

/// The Start button's look, from the settings.
pub struct Start {
    /// A start-icons.ts key, "lumbak" or "custom" (with `image`).
    pub icon: String,
    pub image: Image,
    pub color: Color,
    pub accent: Color,
    /// A line between Start and the apps.
    pub separator: bool,
    /// Bumped when anything here changed.
    pub rev: u32,
    data: String,
}

struct Meta {
    id: u32,
    img: Image,
    rev: u32,
    /// Icon requested from the worker.
    asked: bool,
}

/// What one dock shows.
struct View {
    key: String,
    /// Its monitor's top-left, to match `Win::monitor`.
    origin: (i32, i32),
    tiles: Vec<AppTile>,
    leaving: Vec<(Rc<str>, Instant)>,
}

pub struct Apps {
    views: Vec<View>,
    /// Every open window, all monitors.
    wins: Vec<(Rc<str>, Wn)>,
    pub active: isize,
    state: DockState,
    per_monitor: bool,
    pub start: Start,
    meta: HashMap<Rc<str>, Meta>,
    next_id: u32,
    /// Icon size to extract, physical px (the largest a magnified icon gets).
    icon_px: i32,
    /// HWND → app key: the AUMID lookup costs ~ms per window, the list is re-read on every title change.
    keys: HashMap<isize, String>,
    /// Re-reads the list once the first leaving tile is due.
    timer: Timer,
    /// HWND → its taskbar button state (only windows that have one).
    bands: HashMap<isize, Band>,
    /// Per app: the user's name and icon (settings `appLooks`), and the accent "accent" means there.
    looks: BTreeMap<String, AppLook>,
    accent: String,
}

/// `app`'s look, if the user gave it one (keys compared as app keys are).
fn look_of<'a>(looks: &'a BTreeMap<String, AppLook>, app: &str) -> Option<&'a AppLook> {
    looks.iter().find(|(k, _)| same(k, app)).map(|(_, l)| l)
}

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn basename(app: &str) -> &str {
    let f = app.rsplit(['\\', '/']).next().unwrap_or(app);
    f.strip_suffix(".exe").or_else(|| f.strip_suffix(".EXE")).unwrap_or(f)
}

impl Apps {
    pub fn new(icon_px: i32) -> Self {
        let mut a = Apps {
            views: Vec::new(),
            wins: Vec::new(),
            active: 0,
            state: load_state(),
            per_monitor: false,
            start: Start { icon: "grid".into(), image: Image::default(), color: Color::from_argb_u8(0xeb, 255, 255, 255), accent: Color::from_rgb_u8(0x4f, 0x9d, 0xff), separator: true, rev: 0, data: String::new() },
            meta: HashMap::new(),
            next_id: 0,
            icon_px,
            keys: HashMap::new(),
            timer: Timer::default(),
            bands: HashMap::new(),
            looks: BTreeMap::new(),
            accent: String::new(),
        };
        a.set_settings(&settings::get());
        a
    }

    /// The docks that exist (one per monitor, from `dock::monitors()`).
    pub fn set_docks(&mut self, mons: &[Monitor]) {
        self.views = mons.iter().map(|m| View { key: m.key.clone(), origin: (m.rect.left, m.rect.top), tiles: Vec::new(), leaving: Vec::new() }).collect();
        self.refresh();
    }

    /// New icon size (settings / DPI changed): extract again when it grows (old ones stay until then).
    pub fn set_icon_px(&mut self, px: i32) {
        if px > self.icon_px {
            self.icon_px = px;
            for m in self.meta.values_mut() {
                m.asked = false;
            }
            self.rebuild();
        }
    }

    /// `perMonitor` and the Start button's look.
    pub fn set_settings(&mut self, s: &Settings) {
        let accent = hex(&s.accent).unwrap_or(self.start.accent);
        let color = match s.start_color.as_str() {
            "auto" => Color::from_argb_u8(0xeb, 255, 255, 255), // ponytail: glass::is_light could pick a dark text colour here
            "accent" => accent,
            c => hex(c).unwrap_or(accent),
        };
        let new_image = s.start_image != self.start.data;
        if new_image {
            self.start.data = s.start_image.clone();
            self.start.image = data_url_image(&s.start_image).unwrap_or_default();
        }
        // "custom" without a usable image shows the logo, like startImage().
        let icon = if s.start_icon == "custom" && self.start.image.size().width == 0 { "lumbak" } else { &s.start_icon };
        let sep = s.start_separator && !(s.split_start && s.floating && !s.full_width); // only centred docks split Start off
        if new_image || icon != self.start.icon || color != self.start.color || accent != self.start.accent || sep != self.start.separator {
            self.start.icon = icon.into();
            (self.start.color, self.start.accent, self.start.separator) = (color, accent, sep);
            self.start.rev += 1;
        }
        if s.per_monitor != self.per_monitor {
            self.per_monitor = s.per_monitor;
            self.rebuild();
        }
        if s.app_looks != self.looks || s.accent != self.accent {
            // Icons drawn again where their look (or the accent it may use) changed; names on rebuild.
            for (k, m) in self.meta.iter_mut() {
                let (new, old) = (look_of(&s.app_looks, k), look_of(&self.looks, k));
                if new != old || (s.accent != self.accent && new.is_some()) {
                    m.asked = false;
                }
            }
            (self.looks, self.accent) = (s.app_looks.clone(), s.accent.clone());
            self.rebuild();
        }
    }

    /// This dock's tiles, in order (apps only; Start is the dock's own).
    pub fn view(&self, key: &str) -> &[AppTile] {
        self.views.iter().find(|v| v.key == key).map_or(&[], |v| &v.tiles)
    }

    /// Re-read the window list (on `Event::Windows`). True if what the docks show changed.
    pub fn refresh(&mut self) -> bool {
        let keys = &mut self.keys;
        let snap = apps::list_windows_with(|h| {
            let k = h.0 as isize;
            if let Some(s) = keys.get(&k) {
                return Some(s.clone());
            }
            let s = apps::app_key(h)?;
            keys.insert(k, s.clone());
            Some(s)
        });
        keys.retain(|k, _| snap.windows.iter().any(|w| w.hwnd == *k));
        self.active = snap.active;
        self.wins = snap.windows.into_iter().map(|w: Win| (intern(&mut self.meta, &mut self.next_id, &w.app), Wn { hwnd: w.hwnd, minimized: w.minimized, title: w.title, mon: w.monitor })).collect();
        self.rebuild()
    }

    /// `Event::Taskband`: read the windows' button states again. True if a tile changed.
    pub fn set_bands(&mut self) -> bool {
        let image = |i: Rgba| Image::from_rgba8(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&i.px, i.w, i.h));
        self.bands = taskband::buttons()
            .into_iter()
            .map(|(h, b)| (h, Band { state: b.state, progress: b.progress, badge: b.badge, overlay: b.overlay.map(image).unwrap_or_default(), flash: b.flash }))
            .collect();
        self.rebuild()
    }

    /// The lists from the windows, pins and layouts. Doesn't save:
    /// order is only persisted when the user changes it.
    fn rebuild(&mut self) -> bool {
        let now = Instant::now();
        let (per, px) = (self.per_monitor, self.icon_px);
        let mut changed = false;
        let mut wake: Option<Duration> = None;
        let wins = &self.wins;
        let bands = &self.bands;
        let (looks, accent) = (&self.looks, &self.accent);
        let st = &mut self.state;
        let pins = &st.pins;
        for v in &mut self.views {
            let layout = if per && v.key != "main" { st.layouts.entry(v.key.clone()).or_default() } else { &mut st.layout };
            let origin = v.origin;
            let mine = |m: (i32, i32)| !per || m == origin;
            let keep = |a: &str| pins.iter().any(|p| same(&p.app, a)) || wins.iter().any(|(k, w)| mine(w.mon) && same(k, a));
            v.leaving.retain(|(a, t)| {
                if keep(a) {
                    return false; // reopened mid-exit
                }
                if now.duration_since(*t) < LEAVE {
                    return true;
                }
                layout.retain(|x| !same(x, a)); // done shrinking
                false
            });
            for a in layout.iter() {
                if !keep(a) && !v.leaving.iter().any(|(l, _)| same(l, a)) {
                    v.leaving.push((a.as_str().into(), now));
                }
            }
            wake = v.leaving.iter().map(|(_, t)| LEAVE.saturating_sub(now.duration_since(*t)) + Duration::from_millis(5)).chain(wake).min();
            let mut next: Vec<String> = layout.iter().filter(|a| keep(a) || v.leaving.iter().any(|(l, _)| same(l, a))).cloned().collect();
            for a in pins.iter().map(|p| &*p.app).chain(wins.iter().filter(|(_, w)| mine(w.mon)).map(|(k, _)| &**k)) {
                if !next.iter().any(|n| same(n, a)) {
                    next.push(a.into());
                }
            }
            if *layout != next {
                *layout = next;
            }

            let mut tiles = Vec::with_capacity(layout.len());
            for a in layout.iter() {
                let app = intern(&mut self.meta, &mut self.next_id, a);
                let m = self.meta.get_mut(&app).unwrap();
                if !m.asked {
                    m.asked = true;
                    request(a, px, look_of(looks, a), accent);
                }
                // EnumWindows order: front-most first.
                let mut ws: Vec<Wn> = wins.iter().filter(|(k, w)| mine(w.mon) && same(k, a)).map(|(_, w)| w.clone()).collect();
                let own = look_of(looks, a).map(|l| l.name.as_str()).filter(|n| !n.is_empty());
                let name: Rc<str> = match (own, pins.iter().find(|p| same(&p.app, a))) {
                    (Some(n), _) => n.into(),
                    (None, Some(p)) => p.name.as_str().into(),
                    (None, None) => ws.first().map(|w| w.title.as_str()).filter(|t| !t.is_empty()).unwrap_or_else(|| basename(a)).into(),
                };
                let recent = ws.first().map_or(0, |w| w.hwnd);
                ws.sort_by_key(|w| w.hwnd);
                let leaving = v.leaving.iter().any(|(l, _)| same(l, a));
                let band = Band::of(ws.iter().filter_map(|w| bands.get(&w.hwnd)));
                tiles.push(AppTile { id: m.id, app, name, img: m.img.clone(), rev: m.rev, wins: ws, recent, leaving, band });
            }
            let same_view = tiles.len() == v.tiles.len()
                && tiles.iter().zip(&v.tiles).all(|(n, o)| {
                    n.id == o.id && n.rev == o.rev && n.leaving == o.leaving && n.name == o.name && n.band == o.band && n.wins.iter().map(|w| w.hwnd).eq(o.wins.iter().map(|w| w.hwnd))
                });
            changed |= !same_view;
            v.tiles = tiles;
        }
        match wake {
            Some(d) => self.timer.start(TimerMode::SingleShot, d, || emit(Event::Windows)),
            None => self.timer.stop(),
        }
        changed
    }

    /// `Event::Foreground`: true if a dock's active mark moves.
    pub fn set_active(&mut self, h: isize) -> bool {
        let old = std::mem::replace(&mut self.active, h);
        old != h && self.views.iter().any(|v| v.tiles.iter().any(|t| t.wins.iter().any(|w| w.hwnd == old || w.hwnd == h)))
    }

    /// Icons the worker finished: put them on their tiles. True if the docks need to refresh.
    pub fn take_icons(&mut self) -> bool {
        if !READY.swap(false, Ordering::AcqRel) {
            return false;
        }
        for (app, buf) in std::mem::take(&mut *DONE.lock().unwrap()) {
            if let Some(m) = self.meta.get_mut(app.as_str()) {
                m.img = buf.map(Image::from_rgba8).unwrap_or_default();
                m.rev += 1;
            }
        }
        self.rebuild();
        true
    }

    /// Left click on app tile `i` of dock `key`: start it, bring it up, cycle its windows, or
    /// minimize it when it is already in front. True if the active mark moved.
    pub fn click(&mut self, key: &str, i: usize) -> bool {
        let Some(t) = self.views.iter().find(|v| v.key == key).and_then(|v| v.tiles.get(i)) else { return false };
        if t.leaving {
            return false;
        }
        if t.wins.is_empty() {
            apps::launch_tile(t.app.to_string());
            return false;
        }
        // With a Windows flyout open none was in front: the click brings the app up, as on Windows'
        // taskbar, never minimizes it.
        let front = t.wins.iter().find(|w| w.hwnd == self.active && !w.minimized).filter(|_| flyouts::pressed().is_none());
        let target = match front {
            // Not in front: its most recent window (the others are a hover away in the previews).
            None => t.recent,
            Some(f) if t.wins.len() == 1 => {
                apps::minimize(f.hwnd);
                self.active = 0; // a quick second click must not minimize twice
                return true;
            }
            // Several windows: the next one, in a stable order (the z-order shuffles as we cycle).
            Some(f) => t.wins.iter().map(|w| w.hwnd).filter(|&h| h > f.hwnd).min().unwrap_or_else(|| t.wins.iter().map(|w| w.hwnd).min().unwrap()),
        };
        apps::activate(target);
        self.active = target;
        true
    }

    /// The user dragged tile `from` to slot `to` of dock `key` (live, each time the slot changes).
    pub fn reorder(&mut self, key: &str, from: usize, to: usize) {
        let Some(v) = self.views.iter_mut().find(|v| v.key == key) else { return };
        if from >= v.tiles.len() || to >= v.tiles.len() {
            return;
        }
        let t = v.tiles.remove(from);
        v.tiles.insert(to, t);
        let order: Vec<String> = v.tiles.iter().map(|t| t.app.to_string()).collect();
        if self.per_monitor && v.key != "main" {
            self.state.layouts.insert(v.key.clone(), order);
        } else {
            self.state.layout = order;
        }
    }

    /// The drag ended: persist the order.
    pub fn save(&self) {
        // Re-read first: the tray keeps its own fields in the same file.
        let mut s = load_state();
        (s.pins, s.layout, s.layouts) = (self.state.pins.clone(), self.state.layout.clone(), self.state.layouts.clone());
        // ponytail: sync write on the UI thread, a few hundred bytes once per drop / pin
        _ = save_state(&s);
    }

    /// Pin / unpin tile `i` (the context menu).
    pub fn toggle_pin(&mut self, key: &str, i: usize) {
        let Some(t) = self.views.iter().find(|v| v.key == key).and_then(|v| v.tiles.get(i)) else { return };
        let (app, name) = (t.app.to_string(), t.name.to_string());
        self.toggle_pin_app(app, name);
    }

    /// Pin / unpin an app that may have no tile (Start's menu).
    pub fn toggle_pin_app(&mut self, app: String, name: String) {
        match self.state.pins.iter().position(|p| same(&p.app, &app)) {
            Some(p) => _ = self.state.pins.remove(p),
            None => self.state.pins.push(Pin { app, name }),
        }
        self.rebuild();
        self.save();
    }

    /// `app`'s icon from the tiles' cache, asked from the worker the first time (start.rs: only
    /// for the rows on screen). Arrives through `take_icons` like a tile's.
    // ponytail: cached for the session like the tiles' (~13 KB per app scrolled past).
    pub fn icon(&mut self, app: &str) -> Image {
        let k = intern(&mut self.meta, &mut self.next_id, app);
        let m = self.meta.get_mut(&k).unwrap();
        if !m.asked {
            m.asked = true;
            request(app, self.icon_px, look_of(&self.looks, app), &self.accent);
        }
        m.img.clone()
    }

    /// Pin what was dropped on the dock `key` (programs, shortcuts, folders, documents), the first at
    /// app slot `at` and the rest after it. What's pinned already stays where it is. True if any was added.
    pub fn pin_files(&mut self, key: &str, files: &[String], at: usize) -> bool {
        let mut added = 0;
        for f in files {
            let Some((app, name)) = apps::pin_target(f) else { continue };
            if self.is_pinned(&app) {
                continue;
            }
            let layout = if self.per_monitor && key != "main" { self.state.layouts.entry(key.to_string()).or_default() } else { &mut self.state.layout };
            layout.retain(|a| !same(a, &app)); // an app that is running already: it moves to the drop
            layout.insert((at + added).min(layout.len()), app.clone());
            self.state.pins.push(Pin { app, name });
            added += 1;
        }
        if added == 0 {
            return false;
        }
        self.rebuild();
        self.save();
        true
    }

    pub fn is_pinned(&self, app: &str) -> bool {
        self.state.pins.iter().any(|p| same(&p.app, app))
    }
}

/// One shared `Rc<str>` per app key, with its stable id.
fn intern(meta: &mut HashMap<Rc<str>, Meta>, next_id: &mut u32, app: &str) -> Rc<str> {
    if let Some((k, _)) = meta.get_key_value(app) {
        return k.clone();
    }
    let k: Rc<str> = app.into();
    *next_id += 1;
    meta.insert(k.clone(), Meta { id: *next_id, img: Image::default(), rev: 0, asked: false });
    k
}

/// `#rrggbb` / `#rrggbbaa`.
pub fn hex(s: &str) -> Option<Color> {
    let s = s.strip_prefix('#')?;
    let v = u32::from_str_radix(s, 16).ok()?;
    match s.len() {
        6 => Some(Color::from_rgb_u8((v >> 16) as u8, (v >> 8) as u8, v as u8)),
        8 => Some(Color::from_argb_u8(v as u8, (v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8)),
        _ => None,
    }
}

/// The user's Start image: a `data:image/png;base64,…` URL (what imageToIcon makes).
fn data_url_image(url: &str) -> Option<Image> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let bytes = STANDARD.decode(url.split_once(";base64,")?.1).ok()?;
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND);
    let mut r = dec.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()?];
    let f = r.next_frame(&mut buf).ok()?;
    let px = &buf[..f.buffer_size()];
    let rgba: Vec<u8> = match f.color_type {
        png::ColorType::Rgba => px.to_vec(),
        png::ColorType::Rgb => px.chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
        _ => return None,
    };
    Some(Image::from_rgba8(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&rgba, f.width, f.height)))
}

/* ---------------- icon worker ---------------- */

type Icon = Option<SharedPixelBuffer<Rgba8Pixel>>;
static DONE: Mutex<Vec<(String, Icon)>> = Mutex::new(Vec::new());
static READY: AtomicBool = AtomicBool::new(false);

/// Extract `app`'s icon off the UI thread; `Apps::take_icons` picks it up.
fn request(app: &str, px: i32, look: Option<&AppLook>, accent: &str) {
    type Job = (String, i32, Option<AppLook>, String);
    static TX: OnceLock<mpsc::Sender<Job>> = OnceLock::new();
    let tx = TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("icons".into())
            .spawn(move || {
                unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
                for (app, px, look, accent) in rx {
                    let img = icon(&app, px, look.as_ref(), &accent);
                    DONE.lock().unwrap().push((app, img));
                    READY.store(true, Ordering::Release);
                    _ = slint::invoke_from_event_loop(|| {}); // wakes the UI thread: app.rs `run` calls take_icons
                }
            })
            .unwrap();
        tx
    });
    _ = tx.send((app.to_string(), px, look.filter(|l| l.draws()).cloned(), accent.to_string()));
}

/// The app's own icon, or drawn as the user styled it.
fn icon(app: &str, px: i32, look: Option<&AppLook>, accent: &str) -> Icon {
    let (w, h, px) = match look {
        Some(l) => lumbak_core::shell::applook::icon(app, l, px, accent)?,
        None => apps::icon_rgba(app, px)?,
    };
    Some(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&px, w, h))
}

#[cfg(test)]
mod tests {
    use super::Band;

    #[test]
    fn tile_band() {
        let a = Band { flash: true, ..Band::default() };
        let b = Band { state: 2, progress: 0.5, badge: true, ..Band::default() };
        let c = Band { state: 4, progress: 0.9, ..Band::default() };
        let t = Band::of([&a, &b, &c].into_iter());
        assert!(t.flash && t.badge);
        assert_eq!((t.state, t.progress), (2, 0.5)); // the first window with progress
        assert!(Band::of(std::iter::empty()) == Band::default());
    }
}
