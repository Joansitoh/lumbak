//! One dock per monitor: its layered window and `DockUi`, the geometry (same numbers as
//! +page.svelte / lib.rs), the appbar strip it reserves, the pointer and the magnifier animation.
//! It only reports what the user did ([`Action`]); app.rs decides what that means.
use crate::apps::Apps;
use crate::magnify::Magnifier;
use crate::platform::{Button, Layered, Msg};
use crate::tiles::Tiles;
use crate::ui::{DockUi, Tile};
use lumbak_core::settings::{Position, Settings};
use lumbak_core::{apps, taskbar};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model, VecModel};
use std::rc::Rc;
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
    /// Right click on app tile i (P6: context menu).
    Menu(usize),
    /// The pointer moved onto another tile, or off them (P6: previews).
    Hover(Option<usize>),
}

pub struct Dock {
    pub mon: Monitor,
    pub ui: DockUi,
    layer: Layered,
    tiles: Rc<VecModel<Tile>>,
    /// P2: tile animation, drag, model diffing (tiles.rs).
    ts: Tiles,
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
    full_width: bool,
    row_w: f32,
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
            centers: Vec::new(),
            mag: Magnifier::new(),
            pointer: None,
            hovered: None,
            hidden: false,
            moving: true,
            shell,
            lift,
            reserved: None,
            icon: 0.0,
            tile: 0.0,
            max_scale: 1.0,
            top: false,
            win_w: 0.0,
            bar_x: 0.0,
            bar_w: 0.0,
            bar_y: 0.0,
            bar_h: 0.0,
            full_width: false,
            row_w: 0.0,
        };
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
        self.top = s.position == Position::Top;
        self.full_width = s.full_width || s.spread; // P3: spread's side bubbles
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

        if self.shell {
            let want = (self.top, ((self.bar_h + 2.0 * EDGE_GAP) * k).round() as i32);
            if self.reserved != Some(want) {
                taskbar::reserve(self.hwnd(), r, want.0, want.1);
                self.reserved = Some(want);
            }
        }
        let ui = &self.ui;
        let (tint, rim) = crate::glass::colors(&s.glass);
        ui.set_tint(tint);
        ui.set_rim(rim);
        ui.set_radius(s.radius);
        ui.set_top(self.top);
        ui.set_bar_y(self.bar_y);
        ui.set_bar_h(self.bar_h);
        self.relayout();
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

    /// Left edge of tile `i`'s slot within the row (rest position).
    fn slot(&self, i: usize) -> f32 {
        PAD + i as f32 * (self.tile + GAP) + if i > 0 { self.ts.sep } else { 0.0 }
    }

    /// Rest geometry from the tile count, then the current (magnified) tile positions.
    fn relayout(&mut self) {
        let n = self.tiles.row_count();
        self.row_w = 2.0 * PAD + n as f32 * self.tile + n.saturating_sub(1) as f32 * GAP + self.ts.sep;
        self.bar_w = if self.full_width { self.win_w - 2.0 * EDGE_GAP } else { self.row_w };
        self.bar_x = (self.win_w - self.bar_w) / 2.0;
        self.centers = (0..n).map(|i| self.slot(i) + self.tile / 2.0 - self.row_w / 2.0).collect();
        self.ui.set_bar_x(self.bar_x);
        self.ui.set_bar_w(self.bar_w);
        // Separator line: 1 px, 6 px margin and a gap before the first app.
        self.ui.set_sep_on(self.ts.sep > 0.0);
        self.ui.set_sep_x((self.win_w - self.row_w) / 2.0 + self.slot(1) - GAP - 7.0);
        self.moving = true;
    }

    /// One animation frame. `sweep`: synthetic pointer (-1..1 across the row) for measuring.
    /// True while it still animates.
    pub fn step(&mut self, dt: f32, sweep: Option<f32>) -> bool {
        if !self.moving && sweep.is_none() {
            return false;
        }
        // A dragged row lets the others rest.
        let x = if self.ts.drag.is_some() { None } else { sweep.map(|f| f * self.row_w / 2.0).or(self.pointer.map(|(x, _)| x - self.win_w / 2.0)) };
        let moving = self.mag.step(&self.centers, x, self.tile, self.max_scale, dt) | self.ts.step(dt);
        let row_x = (self.win_w - self.row_w) / 2.0;
        let (mut gl, mut gr, mut gv) = (0f32, 0f32, 0f32);
        for i in 0..self.centers.len() {
            let s = self.mag.scales[i];
            let size = self.icon * s;
            let c = row_x + self.slot(i) + self.tile / 2.0 + self.mag.offsets[i];
            let x = c - size / 2.0;
            let (px, psize, dy, a) = self.ts.place(i, c, size); // fade, glide, drag
            if let Some(mut row) = self.tiles.row_data(i) {
                if row.x != px || row.size != psize || row.dy != dy || row.a != a {
                    (row.x, row.size, row.dy, row.a) = (px, psize, dy, a);
                    self.tiles.set_row_data(i, row);
                }
            }
            if s > 1.0 {
                gl = gl.max(self.bar_x + PAD + 5.0 - x);
                gr = gr.max(x + size + PAD + 5.0 - (self.bar_x + self.bar_w));
                gv = gv.max(self.icon * (s - 1.0));
            }
        }
        self.ui.set_grow_l(gl.max(0.0));
        self.ui.set_grow_r(gr.max(0.0));
        self.ui.set_grow_v(gv);
        self.ui.set_hover(self.pointer.is_some() || sweep.is_some());
        self.ui.set_hov(match self.hovered {
            Some(h) if self.pointer.is_some() && self.ts.drag.is_none() => h as i32,
            _ => -1,
        });
        self.moving = moving;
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

    /// App tile under logical x (its slot, gaps split between neighbours).
    fn tile_at(&self, x: f32) -> Option<usize> {
        (0..self.tiles.row_count()).find(|&i| {
            let t = self.tiles.row_data(i).unwrap();
            x >= t.x - GAP / 2.0 - 5.0 && x < t.x + t.size + GAP / 2.0 + 5.0
        })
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
                    let row_x = (self.win_w - self.row_w) / 2.0;
                    let to = ((px - row_x - PAD - self.ts.sep - self.tile / 2.0) / (self.tile + GAP)).round().clamp(1.0, (n - 1) as f32) as usize;
                    return (to != from).then_some(Action::Reorder(from - 1, to - 1));
                }
                let t = self.tile_at(px);
                if t != self.hovered {
                    self.hovered = t;
                    return Some(Action::Hover(t.and_then(|t| t.checked_sub(1))));
                }
            }
            Msg::Leave => {
                win.dispatch_event(WindowEvent::PointerExited);
                self.pointer = None;
                self.moving = true;
                if self.hovered.take().is_some() {
                    return Some(Action::Hover(None));
                }
            }
            Msg::Down(b, x, y) => {
                win.dispatch_event(WindowEvent::PointerPressed { position: at(x, y), button: button(b) });
                if b == Button::Left
                    && let Some(t) = self.tile_at(at(x, y).x)
                {
                    self.ts.press(t, at(x, y).x);
                }
            }
            Msg::Up(b, x, y) => {
                win.dispatch_event(WindowEvent::PointerReleased { position: at(x, y), button: button(b) });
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
                    Button::Right => return t?.checked_sub(1).map(Action::Menu),
                    Button::Middle => {}
                }
            }
            Msg::Wheel(d, x, y) => win.dispatch_event(WindowEvent::PointerScrolled { position: at(x, y), delta_x: 0.0, delta_y: d as f32 }),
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
