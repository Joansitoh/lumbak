//! One dock per monitor: its layered window and `DockUi`, the geometry (same numbers as
//! +page.svelte / lib.rs), the appbar strip it reserves, the pointer and the magnifier animation.
//! It only reports what the user did ([`Action`]); app.rs decides what that means.
use crate::apps::Apps;
use crate::bar::magnify::Magnifier;
use crate::platform::{Button, Layered, Msg};
use crate::platform::resample::Sizes;
use crate::apps::tiles::Tiles;
use crate::ui::{Bubble, DockUi, Tile, WPos};
use crate::widgets::{Anchor, WIn, WLay};
use lumbak_core::settings::{Glass, Place, Position, Settings};
use lumbak_core::shell::{apps, taskbar};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{Color, ComponentHandle, LogicalPosition, Model, VecModel};
use std::rc::Rc;
use std::time::{Duration, Instant};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplayMonitors, EnumDisplaySettingsW, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
    MONITORINFOEXW,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;
use windows::core::{BOOL, PCWSTR};

/// Gap between the bar and the screen edge (logical px). Also an approach zone.
pub const EDGE_GAP: f32 = 10.0;
/// Room above the magnified icons for the hovered app's label.
const LABEL_ROOM: f32 = 34.0;
/// Bar padding and space between tiles.
const PAD: f32 = 14.0;
const GAP: f32 = 4.0;
/// Space between bubbles.
const BUBBLE_GAP: f32 = 8.0;
/// Bubbles glide to a new order or width this long.
const SLIDE: Duration = Duration::from_millis(240);
/// P5: a widget's padding on each side (`.widget`), the extra room a tray widget keeps before the
/// bubble's edge (`.tray-widget`, once, after the last one), and gap + separator (1 px, 6 px margins) + gap before a widget
/// that follows the tiles or another widget of its card. Tray slots and tray widgets: `GAP` apart.
const WPAD: f32 = 4.0;
const TRAY_WPAD: f32 = 6.0;
const WSEP: f32 = GAP + 13.0 + GAP;

/// A bubble: the main bar plus whatever the user split off (src/routes/+page.svelte `bubbles`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Seg {
    Start,
    Main,
    Tray,
    /// P5: widget card n of the dock's `cards`.
    Card(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Pill,
    Full,
    Spread,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Placed {
    pub seg: Seg,
    pub x: f32,
    pub w: f32,
}

/// The bubbles gliding from where they were to `target`. A bubble that splits off comes out of
/// the main bar's end (a new widget card grows from its middle); one that goes away (`gone`, its
/// start and end) sinks back into the main bar. `tray_x`: where the tray icons were, so they glide
/// between the row and their own bubble too.
struct Slide {
    from: Vec<Placed>,
    gone: Vec<(Placed, Placed)>,
    /// Set when the tray moves between the row and its own bubble.
    tray_x: Option<f32>,
    t0: Instant,
}

/// Where a bubble that appears or disappears starts or ends, next to main bar `m`.
fn tucked(p: &Placed, m: &Placed) -> Placed {
    let x = match p.seg {
        Seg::Card(_) => return Placed { seg: p.seg, x: p.x + p.w / 2.0, w: 0.0 },
        _ if p.x + p.w / 2.0 > m.x + m.w / 2.0 => m.x + m.w - p.w,
        _ => m.x,
    };
    Placed { seg: p.seg, x, w: p.w }
}

/// The `present` bubble keys ("main", "start", "tray", "w:<id>" / "g:<group>") in the user's
/// `bubbleOrder`, as indices into `present`; new ones: Start on the left, each new widget card
/// right after the bar (+page.svelte `bubbles`), the rest at the end.
pub fn bubble_order(saved: &[String], present: &[&str]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for k in saved {
        if let Some(i) = present.iter().position(|p| p == k)
            && !out.contains(&i)
        {
            out.push(i);
        }
    }
    for (i, k) in present.iter().enumerate() {
        if out.contains(&i) {
            continue;
        }
        if *k == "start" {
            out.insert(0, i);
        } else if k.starts_with("w:") || k.starts_with("g:") {
            out.insert(out.iter().position(|&j| present[j] == "main").map_or(out.len(), |m| m + 1), i);
        } else {
            out.push(i);
        }
    }
    out
}

/// x and width of each bubble (`items`: segment and its pill width, `Main` among them).
/// Pill: all together, centred. Full: edge to edge, the main bar takes what the others leave.
/// Spread: side bubbles at the screen edges, the main bar at the exact centre unless a neighbour
/// is in the way (then right next to it).
pub fn place(win_w: f32, shape: Shape, items: &[(Seg, f32)]) -> Vec<Placed> {
    let mut w: Vec<f32> = items.iter().map(|i| i.1).collect();
    let mi = items.iter().position(|i| i.0 == Seg::Main).unwrap_or(0);
    let gaps = BUBBLE_GAP * items.len().saturating_sub(1) as f32;
    let mut x = vec![0.0; items.len()];
    match shape {
        Shape::Pill | Shape::Full => {
            if shape == Shape::Full {
                w[mi] = (win_w - 2.0 * EDGE_GAP - gaps - (w.iter().sum::<f32>() - w[mi])).max(w[mi]);
            }
            let mut at = if shape == Shape::Full { EDGE_GAP } else { (win_w - w.iter().sum::<f32>() - gaps) / 2.0 };
            for (x, w) in x.iter_mut().zip(&w) {
                *x = at;
                at += w + BUBBLE_GAP;
            }
        }
        Shape::Spread => {
            let mut at = EDGE_GAP;
            for i in 0..mi {
                x[i] = at;
                at += w[i] + BUBBLE_GAP;
            }
            let lo = at;
            let mut at = win_w - EDGE_GAP;
            for i in (mi + 1..w.len()).rev() {
                at -= w[i];
                x[i] = at;
                at -= BUBBLE_GAP;
            }
            let hi = at - w[mi];
            x[mi] = ((win_w - w[mi]) / 2.0).max(lo).min(hi.max(lo));
        }
    }
    items.iter().zip(x).zip(w).map(|((i, x), w)| Placed { seg: i.0, x, w }).collect()
}
/// Space between the last app tile and the tray row (P4).
const TRAY_GAP: f32 = 10.0;
/// Height of the tray row's slots (P4).
pub const TRAY_H: f32 = 32.0;

#[derive(Clone, Debug)]
pub struct Monitor {
    /// Physical px, virtual-screen coords.
    pub rect: RECT,
    /// "main" for the primary, "dock:<x>:<y>" for the others (the Tauri window labels): stable
    /// name for per-monitor state and for `system_watch`-style subscriptions.
    pub key: String,
    pub scale: f32,
    pub hz: u32,
}

pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn each(h: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
        unsafe { (*(out.0 as *mut Vec<HMONITOR>)).push(h) };
        true.into()
    }
    let mut hs: Vec<HMONITOR> = Vec::new();
    unsafe { _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut hs as *mut _ as isize)) };
    hs.into_iter()
        .filter_map(|h| unsafe {
            let mut mi = MONITORINFOEXW { monitorInfo: MONITORINFO { cbSize: size_of::<MONITORINFOEXW>() as u32, ..Default::default() }, ..Default::default() };
            GetMonitorInfoW(h, &mut mi as *mut _ as *mut MONITORINFO).ok().ok()?;
            let (mut dx, mut dy) = (96, 96);
            _ = GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
            let mut dm = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
            _ = EnumDisplaySettingsW(PCWSTR(mi.szDevice.as_ptr()), ENUM_CURRENT_SETTINGS, &mut dm);
            let r = mi.monitorInfo.rcMonitor;
            let primary = mi.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0;
            let key = if primary { "main".into() } else { format!("dock:{}:{}", r.left, r.top) };
            Some(Monitor { rect: r, key, scale: dx as f32 / 96.0, hz: dm.dmDisplayFrequency.max(60) })
        })
        .collect()
}

/// What the user did on a dock, for app.rs.
pub enum Action {
    /// Click on app tile i (Start is not an app tile).
    Click(usize),
    /// Click on the Start button.
    Start,
    /// Dragging app tile `.0` onto slot `.1`, live: reorder, then `set_tiles`.
    Reorder(usize, usize),
    /// The drag ended: save the order.
    Drop,
    /// Right click (P6: context menu).
    Menu(MenuAt),
    /// The pointer moved onto another tile, or off them (P6: previews).
    Hover(Option<usize>),
    /// P4: the pointer on the tray row (or dragging from it); see tray.rs.
    Tray(TrayIn),
    /// P5: the pointer over widget card `.0` (registry slot; None: over none of them any more).
    Widget(Option<usize>, WIn),
}

/// P6: what a right click landed on (widgets report their own through `Widget`).
#[derive(Clone, Copy, Debug)]
pub enum MenuAt {
    App(usize),
    Start,
    /// The bar's background.
    Bar,
}

/// What happened on the tray row. `x`: logical px from its left edge; `screen`: physical px.
#[derive(Clone, Copy, Debug)]
pub struct TrayIn {
    pub what: TrayWhat,
    pub x: f32,
    pub screen: POINT,
}

#[derive(Clone, Copy, Debug)]
pub enum TrayWhat {
    Move,
    /// The pointer left the row (or the dock).
    Out,
    Down(Button),
    Up(Button),
}

/// Where a dock's tray row is on screen (physical px), for placing the panel and for drops.
#[derive(Clone, Copy)]
pub struct TrayCtx {
    pub mon: RECT,
    pub scale: f32,
    pub top: bool,
    /// The bar at rest.
    pub bar: RECT,
    /// Screen x of the row's left edge.
    pub left: i32,
}

pub struct Dock {
    pub mon: Monitor,
    pub ui: DockUi,
    layer: Layered,
    tiles: Rc<VecModel<Tile>>,
    /// P2: tile animation, drag, model diffing (tiles.rs).
    ts: Tiles,
    /// The icons at the sizes the magnifier draws them (1:1, see resample.rs).
    sizes: Sizes,
    /// Rest centre of each tile relative to the row's centre (what the magnifier works in).
    centers: Vec<f32>,
    mag: Magnifier,
    /// Logical px in the window; None = not over the dock.
    pointer: Option<(f32, f32)>,
    hovered: Option<usize>,
    /// Hidden for a fullscreen app.
    pub hidden: bool,
    /// Something changed since the last step (pointer moved, tiles changed) or still easing.
    moving: bool,
    shell: bool,
    lift: f32,
    /// What the appbar was last reserved with: (top, thickness px).
    reserved: Option<(bool, i32)>,
    /// Shell mode: the strip it reserves, window y from..to (logical px). It all counts as the
    /// dock, empty or not: clicks there must not fall through to the desktop.
    strip: (f32, f32),
    // Geometry, logical px.
    icon: f32,
    tile: f32,
    max_scale: f32,
    top: bool,
    win_w: f32,
    bar_x: f32,
    bar_w: f32,
    bar_y: f32,
    bar_h: f32,
    shape: Shape,
    saved_order: Vec<String>,
    split: (bool, bool),
    /// Content widths of the start / tray bubbles (logical px).
    seg_w: [f32; 2],
    bubbles: Rc<VecModel<Bubble>>,
    placed: Vec<Placed>,
    /// Where the bubbles are headed; `placed` glides there (`Slide`) when they move, resize,
    /// split off or merge back.
    target: Vec<Placed>,
    slide: Option<Slide>,
    /// Index of the main bubble in `placed`, and how far it may grow left / right (half the gap to the neighbour).
    main: usize,
    room: (f32, f32),
    /// Left and right end of all the bubbles at rest (the approach ramp is measured from them).
    group: (f32, f32),
    row_w: f32,
    /// Centre of the tile row (window x).
    row_cx: f32,
    /// The pointer has been fully inside: the ramp stays at 1 until it leaves.
    reached: bool,
    // Glass: the window in virtual-screen px, what was last baked, newest bake.
    win_rect: RECT,
    glass: Glass,
    baked: Option<(RECT, Glass)>,
    glass_seq: Arc<AtomicU64>,
    // P4: the tray row at the right end of the main row.
    tray_w: f32,
    tray_x: f32,
    /// How far the magnifier pushed the in-row tray right of `tray_x`.
    tray_dx: f32,
    /// How far the magnifier pushed what follows the tiles in the main row (row-dx in Slint).
    row_dx: f32,
    /// The tray has its own bubble (splitTray with something in it).
    tray_split: bool,
    /// A context menu opened over the hovered tile: no name label until the pointer moves on.
    no_label: bool,
    tray_in: bool,
    /// A drag that started on the tray row: it gets the pointer wherever it goes.
    tray_grab: bool,
    // P5: the widgets (registry order), the keys of this dock's widget cards (`Seg::Card(n)`), each
    // widget's box (x, w incl. padding; w = 0: not shown), the models the view reads, the hovered one.
    wl: Vec<WLay>,
    cards: Vec<String>,
    /// Each widget's box: x, width, and whether it follows the tiles (moves by `row_dx`).
    wbox: Vec<(f32, f32, bool)>,
    wpos: Rc<VecModel<WPos>>,
    wseps: Rc<VecModel<WPos>>,
    whov: Option<usize>,
}

impl Dock {
    /// `shell`: reserve the appbar strip (off with --dev-overlay). `lift`: logical px away from
    /// the edge (to sit above the installed dock while developing).
    pub fn new(mon: Monitor, s: &Settings, apps: &Apps, shell: bool, lift: f32) -> Self {
        let (ui, win) = crate::platform::create(|| DockUi::new().unwrap());
        ui.show().unwrap();
        let tiles = Rc::new(VecModel::default());
        ui.set_tiles(tiles.clone().into());
        let mut d = Dock {
            mon,
            ui,
            layer: Layered::new(win),
            tiles,
            ts: Tiles::new(),
            sizes: Sizes::default(),
            centers: Vec::new(),
            mag: Magnifier::new(),
            pointer: None,
            hovered: None,
            hidden: false,
            moving: true,
            shell,
            lift,
            reserved: None,
            strip: (0.0, 0.0),
            icon: 0.0,
            tile: 0.0,
            max_scale: 1.0,
            top: false,
            win_w: 0.0,
            bar_x: 0.0,
            bar_w: 0.0,
            bar_y: 0.0,
            bar_h: 0.0,
            shape: Shape::Pill,
            saved_order: Vec::new(),
            split: (false, false),
            seg_w: [0.0; 2],
            bubbles: Rc::new(VecModel::default()),
            placed: Vec::new(),
            target: Vec::new(),
            slide: None,
            main: 0,
            room: (0.0, 0.0),
            group: (0.0, 0.0),
            row_w: 0.0,
            row_cx: 0.0,
            reached: false,
            win_rect: RECT::default(),
            glass: s.glass.clone(),
            baked: None,
            glass_seq: Arc::new(AtomicU64::new(0)),
            tray_w: 0.0,
            tray_x: 0.0,
            tray_dx: 0.0,
            row_dx: 0.0,
            tray_split: false,
            no_label: false,
            tray_in: false,
            tray_grab: false,
            wl: Vec::new(),
            cards: Vec::new(),
            wbox: Vec::new(),
            wpos: Rc::new(VecModel::default()),
            wseps: Rc::new(VecModel::default()),
            whov: None,
        };
        d.ui.set_bubbles(d.bubbles.clone().into());
        d.ui.set_wpos(d.wpos.clone().into());
        d.ui.set_wseps(d.wseps.clone().into());
        d.configure(s);
        d.set_tiles(apps);
        d.layer.show(true);
        d
    }

    pub fn hwnd(&self) -> HWND {
        self.layer.hwnd
    }

    /// Apply the settings: size, edge, magnification, look; place the window and reserve the strip.
    pub fn configure(&mut self, s: &Settings) {
        let k = self.mon.scale;
        let r = self.mon.rect;
        self.icon = s.icon_size;
        self.tile = s.icon_size + 10.0;
        self.bar_h = self.tile + 14.0;
        self.max_scale = if s.magnify { s.magnify_scale.max(1.0) } else { 1.0 };
        self.ui.set_magnify(s.magnify);
        self.top = s.position == Position::Top;
        self.shape = if s.spread { Shape::Spread } else if s.full_width { Shape::Full } else { Shape::Pill };
        self.saved_order = s.bubble_order.clone();
        self.split = (s.split_start, s.split_tray);
        self.glass = s.glass.clone();
        let pad_y = (self.icon * (self.max_scale - 1.0)).ceil() + 6.0 + LABEL_ROOM;
        let win_h_l = self.bar_h + pad_y + EDGE_GAP;
        self.win_w = (r.right - r.left) as f32 / k;
        self.bar_y = if self.top { EDGE_GAP } else { win_h_l - EDGE_GAP - self.bar_h };

        // The window spans the monitor's width (the bar grows and shrinks inside it, animated,
        // without resizing the window) and reaches the screen edge.
        let size = SIZE { cx: r.right - r.left, cy: (win_h_l * k).round() as i32 };
        let lift = (self.lift * k).round() as i32;
        let pos = POINT { x: r.left, y: if self.top { r.top + lift } else { r.bottom - size.cy - lift } };
        self.layer.place(pos, size, k);
        self.win_rect = RECT { left: pos.x, top: pos.y, right: pos.x + size.cx, bottom: pos.y + size.cy };

        if self.shell {
            let th = self.bar_h + 2.0 * EDGE_GAP;
            self.strip = if self.top { (0.0, th) } else { (win_h_l - th, win_h_l) };
            self.ui.set_strip_y(self.strip.0);
            self.ui.set_strip_h(th);
            let want = (self.top, (th * k).round() as i32);
            if self.reserved != Some(want) {
                taskbar::reserve(self.hwnd(), r, want.0, want.1);
                self.reserved = Some(want);
            }
        }
        let ui = &self.ui;
        let (tint, rim) = crate::bar::glass::colors(&s.glass);
        if ui.get_glass_image().size().width == 0 {
            ui.set_tint(tint); // until the first bake lands
        }
        ui.set_rim(rim);
        ui.set_glow(s.glass.glow);
        ui.set_fg(if crate::bar::glass::is_light(&s.glass) { Color::from_rgb_u8(0x15, 0x17, 0x1c) } else { Color::from_rgb_u8(255, 255, 255) });
        ui.set_radius(s.radius);
        ui.set_top(self.top);
        ui.set_bar_y(self.bar_y);
        ui.set_bar_h(self.bar_h);
        ui.set_icon_size(self.icon);
        self.relayout();
        self.refresh_glass(false);
    }

    /// Bake the glass image for this window unless it is already baked for this glass and size
    /// (`force`: the wallpaper changed). Runs on a worker; the result arrives by itself.
    pub fn refresh_glass(&mut self, force: bool) {
        let key = (self.win_rect, self.glass.clone());
        if !force && self.baked.as_ref() == Some(&key) {
            return;
        }
        let mine = self.glass_seq.fetch_add(1, Ordering::Relaxed) + 1;
        crate::bar::glass::bake(self.win_rect, self.mon.rect, self.glass.clone(), self.glass_seq.clone(), mine, self.ui.as_weak());
        self.baked = Some(key);
    }

    /// P5: the widgets changed place, card or width (`widgets::Registry::take_layout`).
    pub fn set_widgets(&mut self, wl: &[WLay]) {
        if self.wl != wl {
            self.wl = wl.to_vec();
            self.whov = None;
            self.ui.set_whot(-1);
            self.relayout();
        }
    }

    /// Explorer restarted: its appbar list is gone, register again.
    pub fn reserve_again(&mut self) {
        if let Some((top, px)) = self.reserved {
            taskbar::unreserve(self.hwnd());
            taskbar::reserve(self.hwnd(), self.mon.rect, top, px);
        }
    }

    /// The apps changed: new tiles (icons, dots), new bar width.
    pub fn set_tiles(&mut self, apps: &Apps) {
        self.ts.apply(&self.tiles, apps, &self.mon.key, &self.ui, self.icon, self.tile + GAP);
        self.relayout();
    }

    /// Start is split off into its own bubble (splitStart): row 0 then lives there, not in the row.
    fn start_split(&self) -> bool {
        self.split.0 && self.tiles.row_count() > 0
    }

    /// Where app slots start, relative to the plain `PAD + i * pitch`: the separator after an
    /// in-row Start, or one slot less when Start lives in its own bubble.
    fn lead(&self) -> f32 {
        if self.start_split() { -(self.tile + GAP) } else { self.ts.sep }
    }

    /// Left edge of row tile `i`'s slot within the row (rest position; i = 0 is an in-row Start).
    /// Opening and closing apps take part of a slot (tiles.rs `weight`).
    fn slot(&self, i: usize) -> f32 {
        PAD + self.ts.before(i) * (self.tile + GAP) + if i > 0 { self.lead() } else { 0.0 }
    }

    /// Rest geometry from the tile count and the bubbles; the next `step` lays the tiles out.
    fn relayout(&mut self) {
        let n = self.tiles.row_count();
        let k = self.mon.scale;
        let snap = |v: f32| (v * k).round() / k; // whole physical px: the glass image stays 1:1
        let start_split = self.start_split();
        let in_row = n - start_split as usize;
        // Content of the main row: Start (unless split), separator, apps.
        let tiles_w = if in_row == 0 { 0.0 } else { (self.slot(n) - GAP - PAD).max(0.0) };
        // P5: widget boxes; an empty widget (width 0) takes no room and gets no separator.
        let wl = std::mem::take(&mut self.wl);
        let bw = |l: &WLay| if l.w > 0.0 { l.w + 2.0 * WPAD } else { 0.0 };
        let shown = |p: Place| wl.iter().enumerate().filter(move |(_, l)| l.place == p && l.w > 0.0);
        let dock_w: f32 = shown(Place::Dock).map(|(_, l)| WSEP + bw(l)).sum();
        // The tray row: its slots, then the tray widgets (the clock).
        // TRAY_WPAD only once, after the last widget (the room before the bubble's edge).
        // Before tray widget j: GAP after the icons; between two widgets their boxes overlap by
        // their WPADs, so their hover backgrounds sit GAP apart like the icons do.
        let tray_gap = |j: usize| if j > 0 { GAP - 2.0 * WPAD } else if self.tray_w == 0.0 { 0.0 } else { GAP };
        let tray_area = self.tray_w
            + shown(Place::Tray).enumerate().map(|(j, (_, l))| tray_gap(j) + bw(l)).sum::<f32>()
            + if shown(Place::Tray).next().is_some() { TRAY_WPAD } else { 0.0 };
        // Widget cards in order of first appearance, with their content widths.
        let mut cards: Vec<(&str, f32)> = Vec::new();
        for (_, l) in shown(Place::Bubble) {
            match cards.iter_mut().find(|c| c.0 == l.card) {
                Some(c) => c.1 += WSEP + bw(l),
                None => cards.push((&l.card, bw(l))),
            }
        }
        // P4: the tray row follows the tiles (and dock widgets) inside the main row, or gets its own bubble with splitTray.
        let tray_split = self.split.1 && tray_area > 0.0;
        let tray_in_row = if tray_area > 0.0 && !tray_split { TRAY_GAP + tray_area } else { 0.0 };
        self.row_w = 2.0 * PAD + tiles_w + dock_w + tray_in_row;
        self.seg_w[0] = if start_split { self.tile } else { 0.0 };
        self.seg_w[1] = if tray_split { tray_area } else { 0.0 };
        let w = self.seg_w;
        let mut keys: Vec<(&str, Seg, f32)> = vec![("main", Seg::Main, self.row_w)];
        if w[0] > 0.0 {
            keys.push(("start", Seg::Start, w[0] + 2.0 * PAD));
        }
        if tray_split {
            keys.push(("tray", Seg::Tray, w[1] + 2.0 * PAD));
        }
        for (n, c) in cards.iter().enumerate() {
            keys.push((c.0, Seg::Card(n), c.1 + 2.0 * PAD));
        }
        let names: Vec<&str> = keys.iter().map(|k| k.0).collect();
        let items: Vec<(Seg, f32)> = bubble_order(&self.saved_order, &names).into_iter().map(|i| (keys[i].1, keys[i].2)).collect();
        let mut to = place(self.win_w, self.shape, &items);
        for p in &mut to {
            (p.x, p.w) = (snap(p.x), snap(p.w));
        }
        let same = self.target.len() == to.len() && to.iter().all(|p| self.target.iter().any(|q| q.seg == p.seg));
        let main_of = |v: &[Placed]| v.iter().find(|p| p.seg == Seg::Main).copied();
        // While apps open or close the bar moves a little every frame: a running slide keeps
        // going to the live target, otherwise the bubbles follow it directly.
        if self.placed.is_empty() {
            self.slide = None; // first layout: nothing to glide from
        } else if !same || (self.target != to && !self.ts.fading()) {
            let old = self.placed.clone();
            let (om, nm) = (main_of(&old).unwrap_or(to[0]), main_of(&to).unwrap_or(to[0]));
            let mut from = old.clone();
            from.extend(to.iter().filter(|p| !old.iter().any(|q| q.seg == p.seg)).map(|p| tucked(p, &om)));
            let gone = old.iter().filter(|q| !to.iter().any(|p| p.seg == q.seg)).map(|q| (*q, tucked(q, &nm))).collect();
            self.slide = Some(Slide { from, gone, tray_x: (self.tray_split != tray_split).then_some(self.tray_x), t0: Instant::now() });
        }
        self.target = to.clone();
        let mut tray_t = None;
        self.placed = match &self.slide {
            Some(sl) if sl.t0.elapsed() < SLIDE => {
                let t = 1.0 - (1.0 - sl.t0.elapsed().as_secs_f32() / SLIDE.as_secs_f32()).powi(3); // ease-out
                tray_t = sl.tray_x.map(|x0| (x0, t));
                let lerp = |f: &Placed, p: &Placed| Placed { seg: p.seg, x: snap(f.x + (p.x - f.x) * t), w: snap(f.w + (p.w - f.w) * t) };
                let mut v: Vec<Placed> = to.iter().map(|p| lerp(sl.from.iter().find(|q| q.seg == p.seg).unwrap_or(p), p)).collect();
                v.extend(sl.gone.iter().map(|(a, b)| lerp(a, b)));
                v.sort_by(|a, b| (a.x + a.w / 2.0).total_cmp(&(b.x + b.w / 2.0)));
                v
            }
            _ => {
                self.slide = None;
                to
            }
        };
        self.main = self.placed.iter().position(|p| p.seg == Seg::Main).unwrap_or(0);
        let m = self.placed[self.main];
        (self.bar_x, self.bar_w) = (m.x, m.w);
        self.row_cx = m.x + m.w / 2.0;
        let (first, last) = (self.placed[0], self.placed[self.placed.len() - 1]);
        self.group = (first.x, last.x + last.w);
        // A bubble may grow into half the gap to its neighbour (or up to 4 px from the window edge).
        self.room = (
            self.main.checked_sub(1).map_or(m.x - 4.0, |i| (m.x - self.placed[i].x - self.placed[i].w) / 2.0 - 2.0).max(0.0),
            self.placed.get(self.main + 1).map_or(self.win_w - m.x - m.w - 4.0, |p| (p.x - m.x - m.w) / 2.0 - 2.0).max(0.0),
        );
        let bubbles = self.placed.iter().map(|p| Bubble { x: p.x, w: p.w, gl: 0.0, gr: 0.0, gv: 0.0 });
        if self.bubbles.row_count() == self.placed.len() {
            bubbles.enumerate().for_each(|(i, b)| self.bubbles.set_row_data(i, b)); // no reset mid-slide
        } else {
            self.bubbles.set_vec(bubbles.collect::<Vec<_>>());
        }
        let content = |s: Seg| self.placed.iter().find(|p| p.seg == s).map_or(0.0, |p| p.x + PAD);
        let ui = &self.ui;
        ui.set_start_x(content(Seg::Start));
        // P5: each widget's box: dock widgets after the tiles, tray widgets after the tray slots,
        // bubble widgets in their card, separated as in +page.svelte.
        let row_x = self.row_cx - self.row_w / 2.0;
        self.tray_split = tray_split;
        let mut wbox = vec![(0.0, 0.0, false); wl.len()];
        let mut seps: Vec<WPos> = Vec::new();
        let mut at = row_x + PAD + tiles_w;
        for (i, l) in shown(Place::Dock) {
            at += WSEP;
            seps.push(WPos { x: at - GAP - 7.0, w: 0.0, mv: true });
            wbox[i] = (at, bw(l), true);
            at += bw(l);
        }
        self.tray_x = if tray_split { content(Seg::Tray) } else { at + TRAY_GAP };
        if let Some((x0, t)) = tray_t {
            self.tray_x = snap(x0 + (self.tray_x - x0) * t); // between the row and its own bubble
        }
        let mut at = self.tray_x + self.tray_w;
        for (j, (i, l)) in shown(Place::Tray).enumerate() {
            at += tray_gap(j);
            wbox[i] = (at, bw(l), !tray_split);
            at += bw(l);
        }
        for (n, c) in cards.iter().enumerate() {
            let mut at = content(Seg::Card(n));
            for (j, (i, l)) in shown(Place::Bubble).filter(|(_, l)| l.card == c.0).enumerate() {
                if j > 0 {
                    at += WSEP;
                    seps.push(WPos { x: at - GAP - 7.0, w: 0.0, mv: false });
                }
                wbox[i] = (at, bw(l), false);
                at += bw(l);
            }
        }
        let wpos: Vec<WPos> = wbox.iter().zip(&wl).map(|(&(x, w, mv), l)| WPos { x: x + WPAD, w: if w > 0.0 { l.w } else { 0.0 }, mv }).collect();
        if !self.wpos.iter().eq(wpos.iter().cloned()) {
            self.wpos.set_vec(wpos);
        }
        if !self.wseps.iter().eq(seps.iter().cloned()) {
            self.wseps.set_vec(seps);
        }
        self.wbox = wbox;
        self.cards = cards.iter().map(|c| c.0.to_owned()).collect();
        self.wl = wl;
        let ui = &self.ui;
        ui.set_tray_x(self.tray_x);
        ui.set_tray_mv(!tray_split);
        ui.set_tray_y(self.bar_y + (self.bar_h - TRAY_H) / 2.0);
        ui.set_bar_x(self.bar_x);
        ui.set_bar_w(self.bar_w);
        ui.set_hit_x(self.group.0);
        ui.set_hit_w(self.group.1 - self.group.0);
        // Rest centres relative to the row centre (what the magnifier works in); a split Start sits in its bubble.
        let start_cx = content(Seg::Start) + self.tile / 2.0;
        self.centers = (0..n).map(|i| if i == 0 && start_split { start_cx } else { row_x + self.slot(i) + self.tile * self.ts.weight(i) / 2.0 } - self.row_cx).collect();
        // Separator line: 1 px, 6 px margin and a gap before the first app.
        self.ui.set_sep_on(self.ts.sep > 0.0 && !start_split);
        self.ui.set_sep_x(row_x + self.slot(1) - GAP - 7.0);
        self.moving = true;
    }

    /// P4: the tray row's width changed (0: no tray).
    pub fn set_tray_width(&mut self, w: f32) {
        if w != self.tray_w {
            self.tray_w = w;
            self.relayout();
        }
    }

    pub fn set_tray_grab(&mut self, on: bool) {
        self.tray_grab = on;
    }

    pub fn tray_ctx(&self) -> TrayCtx {
        let k = self.mon.scale;
        let p = self.layer.pos;
        let at = |x: f32, y: f32| ((p.x as f32 + x * k).round() as i32, (p.y as f32 + y * k).round() as i32);
        // The bubble the tray lives in: its own with splitTray (clicks there are not "outside").
        let (bx, bw) = self.placed.iter().find(|p| p.seg == Seg::Tray && self.tray_split).map_or((self.bar_x, self.bar_w), |p| (p.x, p.w));
        let (l, t) = at(bx, self.bar_y);
        let (r, b) = at(bx + bw, self.bar_y + self.bar_h);
        TrayCtx { mon: self.mon.rect, scale: k, top: self.top, bar: RECT { left: l, top: t, right: r, bottom: b }, left: at(self.tray_x + self.tray_dx, 0.0).0 }
    }

    /// One animation frame. `sweep`: synthetic pointer (-1..1 across the row) for measuring.
    /// True while it still animates.
    pub fn step(&mut self, dt: f32, sweep: Option<f32>) -> bool {
        if !self.moving && sweep.is_none() {
            return false;
        }
        if self.slide.is_some() || self.ts.fading() {
            self.relayout(); // the next frame of the bubbles' glide / of the slots opening or closing
        }
        // Approach ramp: from the zone around the bubbles inwards the magnification builds up with
        // closeness instead of jumping to full size at the first touch. A dragged tile lets the others rest.
        let (x, amp) = match (sweep, self.pointer) {
            _ if self.ts.drag.is_some() => (None, 1.0),
            (Some(f), _) => (Some(f * self.row_w / 2.0), 1.0),
            (None, Some(p)) => {
                let ramp = crate::bar::magnify::ramp(p, (self.group.0, self.bar_y, self.group.1, self.bar_y + self.bar_h), EDGE_GAP, self.tile);
                self.reached |= ramp >= 1.0;
                (Some(p.0 - self.row_cx), if self.reached { 1.0 } else { ramp })
            }
            _ => {
                self.reached = false;
                (None, 1.0)
            }
        };
        let moving = self.mag.step(&self.centers, x, self.tile, 1.0 + (self.max_scale - 1.0) * amp, dt) | self.ts.step(dt);
        let m = self.placed[self.main];
        let start_split = self.start_split();
        let k = self.mon.scale;
        let (mut gl, mut gr, mut last_dx) = (0f32, 0f32, 0f32);
        let (mut start_r, mut app_l) = (0f32, 0f32);
        for i in 0..self.centers.len() {
            let s = self.mag.scales[i];
            let size = self.icon * s;
            let c = self.row_cx + self.centers[i] + self.mag.offsets[i];
            let x = c - size / 2.0;
            let (px, psize, dy, a) = self.ts.place(i, c, size); // fade, glide, drag
            // Whole physical pixels, and the icon resampled to exactly that: drawn 1:1.
            let phys = (psize * k).round().max(1.0);
            let psize = phys / k;
            let src = &self.ts.src[i];
            let img = if src.size().width == 0 { src.clone() } else { self.sizes.get(self.ts.id(i), src, phys as u32) };
            if let Some(mut row) = self.tiles.row_data(i) {
                if row.x != px || row.size != psize || row.dy != dy || row.a != a || row.img != img {
                    (row.x, row.size, row.dy, row.a, row.img) = (px, psize, dy, a, img);
                    self.tiles.set_row_data(i, row);
                }
            }
            // The bubble widens to hold every tile of its row, magnified or just pushed aside by
            // one (the end tiles move out without growing). Its height never changes: magnified
            // icons rise out of it.
            if !(i == 0 && start_split) {
                gl = gl.max(m.x + PAD + 5.0 - x);
                gr = gr.max(x + size + PAD + 5.0 - (m.x + m.w));
            }
            last_dx = x + size - (self.row_cx + self.centers[i] + self.icon / 2.0);
            match i {
                0 => start_r = x + size,
                1 => app_l = x,
                _ => {}
            }
        }
        // The separator stays halfway between Start and the first app while they move.
        if self.ts.sep > 0.0 && !start_split && self.centers.len() > 1 {
            let sx = ((start_r + app_l) / 2.0).round();
            if sx != self.ui.get_sep_x() {
                self.ui.set_sep_x(sx);
            }
        }
        // What follows the tiles in the main row (dock widgets, the in-row tray) moves with the
        // last tile when the magnifier pushes it right, instead of being covered by it.
        let row_dx = if self.centers.len() > start_split as usize { last_dx.max(0.0) } else { 0.0 };
        if row_dx != self.row_dx {
            self.row_dx = row_dx;
            self.tray_dx = if self.tray_split { 0.0 } else { row_dx };
            self.ui.set_row_dx(row_dx);
        }
        gr = gr.max(self.row_cx + self.row_w / 2.0 + row_dx - (m.x + m.w));
        if let Some(mut b) = self.bubbles.row_data(self.main) {
            let g = (gl.clamp(0.0, self.room.0), gr.clamp(0.0, self.room.1), 0.0);
            if (b.gl, b.gr, b.gv) != g {
                (b.gl, b.gr, b.gv) = g;
                self.bubbles.set_row_data(self.main, b);
            }
        }
        self.ui.set_hover(self.pointer.is_some() || sweep.is_some());
        let hov = match self.hovered {
            Some(h) if self.pointer.is_some() && self.ts.drag.is_none() && !self.no_label => h as i32,
            _ => -1,
        };
        self.ui.set_hov(hov);
        if hov >= 0 && hov != self.ui.get_lab() {
            self.ui.set_lab(hov);
        }
        let moving = moving || self.slide.is_some();
        self.moving = moving;
        if !moving && self.pointer.is_none() {
            self.sizes.clear();
        }
        moving || sweep.is_some()
    }

    pub fn render(&mut self) {
        if !self.hidden {
            self.layer.render();
        }
    }

    pub fn animating(&self) -> bool {
        self.moving || self.layer.win.has_active_animations()
    }

    /// A fullscreen app took / left this monitor.
    pub fn set_hidden(&mut self, hidden: bool) {
        if hidden != self.hidden {
            self.hidden = hidden;
            self.layer.show(!hidden);
        }
    }

    /// App tile under logical x: the nearest one, so the gap between two tiles belongs to them
    /// (magnified tiles spread apart; a "no tile" there would flicker the label). Beyond the
    /// row's ends, or across the wide gap to a split-off bubble, there is none.
    fn tile_at(&self, x: f32) -> Option<usize> {
        // Not over the in-row tray (it sits within reach of the last tile).
        let tx = self.tray_x + self.tray_dx;
        if self.tray_w > 0.0 && x >= tx - TRAY_GAP / 2.0 && x < tx + self.tray_w {
            return None;
        }
        let reach = GAP / 2.0 + 5.0 + self.tile / 2.0;
        (0..self.tiles.row_count())
            .map(|i| {
                let t = self.tiles.row_data(i).unwrap();
                (i, (t.x - x).max(x - t.x - t.size).max(0.0))
            })
            .filter(|&(_, d)| d < reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// P6: a right click at logical (x, y): on a tile itself (not just near it, as `tile_at`
    /// counts for hovering), else on a bubble's background.
    fn menu_at(&self, x: f32, y: f32) -> Option<MenuAt> {
        let on = |i: usize| self.tiles.row_data(i).is_some_and(|t| x >= t.x - GAP && x < t.x + t.size + GAP);
        match self.tile_at(x).filter(|&i| on(i)) {
            Some(0) => Some(MenuAt::Start),
            Some(i) => Some(MenuAt::App(i - 1)),
            None => ((x >= self.group.0 && x < self.group.1 && y >= self.bar_y && y < self.bar_y + self.bar_h) || (y >= self.strip.0 && y < self.strip.1))
                .then_some(MenuAt::Bar),
        }
    }

    /// P6: for the previews of app tile `i`: the screen point (physical px) at the centre of the
    /// icon as drawn now, `lift` logical px beyond its far end.
    pub fn tile_anchor(&self, i: usize, lift: f32) -> Option<POINT> {
        let t = self.tiles.row_data(i + 1)?;
        let reach = 12.0 + t.size + lift; // apps.slint: icons stand 12 px inside the bar
        let y = if self.top { self.bar_y + reach } else { self.bar_y + self.bar_h - reach };
        let (k, p) = (self.mon.scale, self.layer.pos);
        Some(POINT { x: p.x + ((t.x + t.size / 2.0) * k).round() as i32, y: p.y + (y * k).round() as i32 })
    }

    /// P4: is logical (x, y) on the tray row (or is a drag from it in progress)?
    fn tray_hit(&self, x: f32, y: f32) -> bool {
        self.tray_w > 0.0 && (self.tray_grab || (x >= self.tray_x + self.tray_dx && x < self.tray_x + self.tray_dx + self.tray_w && y >= self.bar_y && y < self.bar_y + self.bar_h))
    }

    /// Widget `i`'s box where it is drawn now (x, width).
    fn wx(&self, i: usize) -> (f32, f32) {
        let (x, w, mv) = self.wbox[i];
        (if mv { x + self.row_dx } else { x }, w)
    }

    /// P5: the widget card under logical (x, y) (its box over the bar).
    fn widget_at(&self, x: f32, y: f32) -> Option<usize> {
        if y < self.bar_y || y >= self.bar_y + self.bar_h {
            return None;
        }
        (0..self.wbox.len()).find(|&i| {
            let (bx, bw) = self.wx(i);
            bw > 0.0 && x >= bx && x < bx + bw
        })
    }

    /// P5: `make(x, y)` with (x, y) relative to widget `i`'s content box.
    fn widget_action(&self, i: Option<usize>, x: f32, y: f32, make: impl FnOnce(f32, f32) -> WIn) -> Action {
        let bx = i.filter(|&i| i < self.wbox.len()).map_or(0.0, |i| self.wx(i).0 + WPAD);
        Action::Widget(i, make(x - bx, y - self.bar_y))
    }

    /// P5: where widget `i`'s card is on screen, for its popover.
    pub fn widget_anchor(&self, i: usize) -> Option<Anchor> {
        let (x, w) = Some(i).filter(|&i| i < self.wbox.len()).map(|i| self.wx(i)).filter(|b| b.1 > 0.0)?;
        let k = self.mon.scale;
        let p = self.layer.pos;
        let at = |x: f32, y: f32| ((p.x as f32 + x * k).round() as i32, (p.y as f32 + y * k).round() as i32);
        let (l, t) = at(x, self.bar_y);
        let (r, b) = at(x + w, self.bar_y + self.bar_h);
        Some(Anchor { card: RECT { left: l, top: t, right: r, bottom: b }, mon: self.mon.rect, scale: k, top: self.top, hz: self.mon.hz })
    }

    /// `lx`: logical x in the window; `px`, `py`: physical px in the window.
    fn tray_action(&self, what: TrayWhat, lx: f32, px: i32, py: i32) -> Action {
        let p = self.layer.pos;
        Action::Tray(TrayIn { what, x: lx - self.tray_x - self.tray_dx, screen: POINT { x: p.x + px, y: p.y + py } })
    }

    /// Input from this dock's window. Also forwarded to Slint (TouchAreas etc. work).
    pub fn on_msg(&mut self, m: Msg) -> Option<Action> {
        let k = self.mon.scale;
        let at = |x: i32, y: i32| LogicalPosition::new(x as f32 / k, y as f32 / k);
        let button = |b: Button| match b {
            Button::Left => PointerEventButton::Left,
            Button::Right => PointerEventButton::Right,
            Button::Middle => PointerEventButton::Middle,
        };
        let win = &self.layer.win;
        match m {
            Msg::Move(x, y) => {
                win.dispatch_event(WindowEvent::PointerMoved { position: at(x, y) });
                let (px, py) = (at(x, y).x, at(x, y).y);
                self.pointer = Some((px, py));
                self.moving = true;
                // Dragging an app tile: its slot is the nearest one; no hover changes meanwhile.
                if let Some(id) = self.ts.drag_to(px) {
                    let from = self.ts.row_of(id)?;
                    let n = self.tiles.row_count();
                    let row_x = self.row_cx - self.row_w / 2.0;
                    let to = ((px - row_x - PAD - self.lead() - self.tile / 2.0) / (self.tile + GAP)).round().clamp(1.0, (n - 1) as f32) as usize;
                    return (to != from).then_some(Action::Reorder(from - 1, to - 1));
                }
                let t = self.tile_at(px);
                if t != self.hovered {
                    self.hovered = t;
                    self.no_label = false;
                    return Some(Action::Hover(t.and_then(|t| t.checked_sub(1))));
                }
                // P5: on a widget card, or just off one.
                let w = self.widget_at(px, py);
                if w.is_some() || self.whov.is_some() {
                    if w != self.whov {
                        self.whov = w;
                        self.ui.set_whot(w.map_or(-1, |w| w as i32));
                    }
                    return Some(self.widget_action(w, px, py, WIn::Move));
                }
                let (lx, ly) = (at(x, y).x, at(x, y).y);
                if self.tray_hit(lx, ly) || self.tray_in {
                    self.tray_in = self.tray_hit(lx, ly);
                    return Some(self.tray_action(if self.tray_in { TrayWhat::Move } else { TrayWhat::Out }, lx, x, y));
                }
            }
            Msg::Leave => {
                win.dispatch_event(WindowEvent::PointerExited);
                self.pointer = None;
                self.moving = true;
                if self.whov.take().is_some() {
                    self.ui.set_whot(-1);
                    return Some(Action::Widget(None, WIn::Leave));
                }
                self.no_label = false;
                if self.hovered.take().is_some() {
                    return Some(Action::Hover(None));
                }
                if std::mem::take(&mut self.tray_in) {
                    return Some(self.tray_action(TrayWhat::Out, 0.0, 0, 0));
                }
            }
            Msg::Down(b, x, y) => {
                win.dispatch_event(WindowEvent::PointerPressed { position: at(x, y), button: button(b) });
                if self.tray_hit(at(x, y).x, at(x, y).y) {
                    return Some(self.tray_action(TrayWhat::Down(b), at(x, y).x, x, y));
                }
                let (lx, ly) = (at(x, y).x, at(x, y).y);
                if let Some(w) = self.widget_at(lx, ly) {
                    return Some(self.widget_action(Some(w), lx, ly, |x, y| WIn::Down(b, x, y)));
                }
                if b == Button::Left
                    && let Some(t) = self.tile_at(at(x, y).x)
                {
                    self.ts.press(t, at(x, y).x);
                }
            }
            Msg::Up(b, x, y) => {
                win.dispatch_event(WindowEvent::PointerReleased { position: at(x, y), button: button(b) });
                if self.tray_hit(at(x, y).x, at(x, y).y) {
                    return Some(self.tray_action(TrayWhat::Up(b), at(x, y).x, x, y));
                }
                let (lx, ly) = (at(x, y).x, at(x, y).y);
                if self.ts.drag.is_none()
                    && let Some(w) = self.widget_at(lx, ly)
                {
                    self.ts.release(None); // a press that began on a tile ends here: no click
                    return Some(self.widget_action(Some(w), lx, ly, |x, y| WIn::Up(b, x, y)));
                }
                let t = self.tile_at(at(x, y).x);
                match b {
                    Button::Left => {
                        return match self.ts.release(t)? {
                            true => {
                                self.moving = true;
                                Some(Action::Drop)
                            }
                            false => Some(if t? == 0 { Action::Start } else { Action::Click(t? - 1) }),
                        };
                    }
                    Button::Right => {
                        // The menu opens over the tile: its name label would sit under it.
                        self.no_label = true;
                        self.moving = true;
                        return self.menu_at(lx, ly).map(Action::Menu); // P6
                    }
                    Button::Middle => {}
                }
            }
            Msg::Wheel(d, x, y) => {
                win.dispatch_event(WindowEvent::PointerScrolled { position: at(x, y), delta_x: 0.0, delta_y: d as f32 });
                let (lx, ly) = (at(x, y).x, at(x, y).y);
                if let Some(w) = self.widget_at(lx, ly) {
                    return Some(self.widget_action(Some(w), lx, ly, |x, y| WIn::Wheel(d, x, y)));
                }
            }
            _ => {}
        }
        None
    }
}

impl Drop for Dock {
    fn drop(&mut self) {
        apps::unwatch_fullscreen(self.hwnd().0 as isize);
        if self.reserved.is_some() {
            taskbar::unreserve(self.hwnd());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubbles_place_and_order() {
        let at = |p: &[Placed], s| p.iter().find(|p| p.seg == s).map(|p| (p.x, p.w)).unwrap();
        let items = [(Seg::Start, 60.0), (Seg::Main, 300.0), (Seg::Tray, 100.0)];
        // Pill: together, centred.
        let p = place(1000.0, Shape::Pill, &items);
        assert_eq!(at(&p, Seg::Start).0, (1000.0 - 460.0 - 16.0) / 2.0);
        assert_eq!(at(&p, Seg::Tray).0 + 100.0, 1000.0 - at(&p, Seg::Start).0);
        // Full: edge to edge, the main bar takes the rest.
        let p = place(1000.0, Shape::Full, &items);
        assert_eq!((at(&p, Seg::Main).1, at(&p, Seg::Tray).0 + 100.0), (980.0 - 160.0 - 16.0, 990.0));
        // Spread: sides at the edges, main at the exact centre while it fits...
        let p = place(1000.0, Shape::Spread, &items);
        assert_eq!((at(&p, Seg::Start).0, at(&p, Seg::Main).0, at(&p, Seg::Tray).0), (10.0, 350.0, 890.0));
        // ...and next to the neighbour when it doesn't.
        let p = place(1000.0, Shape::Spread, &[(Seg::Start, 400.0), (Seg::Main, 300.0)]);
        assert_eq!(at(&p, Seg::Main).0, 10.0 + 400.0 + BUBBLE_GAP);
        // Order: saved first, new Start on the left, each new widget card right after the bar.
        let saved: Vec<String> = ["tray", "main", "w:clock", "gone", "g:a"].map(String::from).into();
        let order = |saved: &[String], present: &[&'static str]| bubble_order(saved, present).into_iter().map(|i| present[i]).collect::<Vec<_>>();
        assert_eq!(order(&saved, &["main", "start", "tray", "w:clock", "g:a"]), ["start", "tray", "main", "w:clock", "g:a"]);
        assert_eq!(order(&[], &["main", "tray", "w:x"]), ["main", "w:x", "tray"]);
        // Two new cards: +page.svelte splices each one right after main (so the later one comes first).
        assert_eq!(order(&saved, &["main", "tray", "w:clock", "w:new1", "g:new2"]), ["tray", "main", "g:new2", "w:new1", "w:clock"]);
    }
}
