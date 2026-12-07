//! Window previews and peek.
//!
//! Hovering an app tile with windows for `previewDelay` ms opens one `Layered` popup over it
//! ([`PreviewUi`]: the box, headers and close buttons) with a live DWM thumbnail per window,
//! registered on the popup's own HWND: DWM composes thumbnails on top of whatever the destination
//! window shows, a per-pixel-alpha layered one included, so no second window or child is needed.
//! Moving to another tile swaps the content at once; leaving both the tile and the popup closes it
//! after a short grace. Hovering a card peeks (`settings.peek`): a click-through window under the
//! popup dims that monitor and shows the window full size where it is.
//!
//! Event driven: the dock's hover actions, the popup's mouse messages and one-shot timers. Closed,
//! nothing of it exists (windows, thumbnails, running timers).
use crate::apps::Apps;
use crate::bar::dock::Dock;
use crate::platform::{self, Button, Layered, Msg};
use crate::ui::{PeekUi, PreviewCard, PreviewUi};
use lumbak_core::shell::apps as core;
use lumbak_core::settings::{Position, Settings};
use slint::{Color, ComponentHandle, ModelRc, Timer, TimerMode, VecModel};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use windows::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
use windows::Win32::UI::WindowsAndMessaging::{GetWindowPlacement, GetWindowRect, IsIconic, WINDOWPLACEMENT};

// Logical px, the numbers of the preview page's CSS.
/// Window margin around the box, for its shadow.
const PAD: f32 = 16.0;
/// Widest thumbnail.
const CARD_W: f32 = 220.0;
/// A card's side padding, the space between cards, the box's border + padding.
const SIDE: f32 = 6.0;
const GAP: f32 = 2.0;
const EDGE: f32 = 5.0;
/// Card top padding + header + its margin, and the bottom padding.
const HEAD: f32 = 30.0;
const FOOT: f32 = 6.0;
/// Space between the icon and the box.
const LIFT: f32 = 6.0;
/// Grace to cross from the icon to the previews, and after leaving the previews.
const GRACE_DOCK: u64 = 350;
const GRACE_POP: u64 = 300;
/// Hover on a card before the first peek.
const PEEK_MS: u64 = 400;

struct Layout {
    /// Thumbnail width (the card is 12 px wider).
    cw: f32,
    thumbs: Vec<f32>,
    /// Window size.
    w: f32,
    h: f32,
}

/// Card sizes for windows of these aspects (w / h) on a monitor `mon_w` logical px wide.
fn layout(aspects: &[f32], mon_w: f32) -> Layout {
    let n = aspects.len().max(1) as f32;
    // Narrower cards when many windows wouldn't fit across the monitor.
    let cw = CARD_W.min((mon_w - 2.0 * PAD - 16.0) / n - 14.0).max(40.0).floor();
    // Boxes shaped like their window, so the thumbnail fills them (tall ones capped).
    let thumbs: Vec<f32> = aspects.iter().map(|a| (cw / a).max(50.0).min(cw * 1.1).round()).collect();
    let tallest = thumbs.iter().copied().fold(0.0, f32::max);
    Layout { cw, w: 2.0 * (PAD + EDGE) + n * (cw + 2.0 * SIDE) + (n - 1.0) * GAP, h: 2.0 * (PAD + EDGE) + HEAD + tallest + FOOT, thumbs }
}

impl Layout {
    fn card_x(&self, i: usize) -> f32 {
        PAD + EDGE + i as f32 * (self.cw + 2.0 * SIDE + GAP)
    }
    fn card_h(&self) -> f32 {
        self.h - 2.0 * (PAD + EDGE)
    }
    /// (card, on its close button) under logical (x, y).
    fn hit(&self, x: f32, y: f32) -> Option<(usize, bool)> {
        let top = PAD + EDGE;
        if y < top || y >= top + self.card_h() {
            return None;
        }
        let w = self.cw + 2.0 * SIDE;
        let i = (0..self.thumbs.len()).find(|&i| x >= self.card_x(i) && x < self.card_x(i) + w)?;
        let (rx, ry) = (x - self.card_x(i), y - top);
        Some((i, rx >= w - 28.0 && rx < w - 6.0 && (4.0..26.0).contains(&ry)))
    }
}

/// Window position over (under, on a top dock) the anchor: centred on it, inside the monitor.
/// `at`: centre of the icon and the edge of it the previews stand on; all physical px.
fn position(at: POINT, size: SIZE, pad: i32, top: bool, mon: RECT) -> POINT {
    let x = (at.x - size.cx / 2).clamp(mon.left, (mon.right - size.cx).max(mon.left));
    let y = if top { at.y - pad } else { at.y - size.cy + pad };
    POINT { x, y: y.clamp(mon.top, (mon.bottom - size.cy).max(mon.top)) }
}

/// A registered DWM thumbnail, unregistered on drop.
struct Thumb(isize);

impl Thumb {
    /// `src`'s live picture into `dest`'s rect `r` (physical px in `dest`); `fit` keeps its aspect.
    fn new(dest: HWND, src: isize, mut r: RECT, fit: bool) -> Option<Thumb> {
        unsafe {
            let t = Thumb(DwmRegisterThumbnail(dest, HWND(src as _)).ok()?);
            if fit {
                let s = DwmQueryThumbnailSourceSize(t.0).unwrap_or_default();
                let (sw, sh) = (s.cx.max(1) as f32, s.cy.max(1) as f32);
                let (bw, bh) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
                let k = (bw / sw).min(bh / sh);
                let (l, tp) = (r.left as f32 + (bw - sw * k) / 2.0, r.top as f32 + (bh - sh * k) / 2.0);
                r = RECT { left: l.round() as i32, top: tp.round() as i32, right: (l + sw * k).round() as i32, bottom: (tp + sh * k).round() as i32 };
            }
            else {
                // Full size, as the window is: the picture's own size (its rect can differ from it,
                // e.g. a minimized window's), centred on that rect, so it is never stretched.
                let s = DwmQueryThumbnailSourceSize(t.0).unwrap_or_default();
                if s.cx > 0 && s.cy > 0 {
                    let (cx, cy) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
                    r = RECT { left: cx - s.cx / 2, top: cy - s.cy / 2, right: cx - s.cx / 2 + s.cx, bottom: cy - s.cy / 2 + s.cy };
                }
            }
            let props = DWM_THUMBNAIL_PROPERTIES {
                dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_OPACITY | DWM_TNP_SOURCECLIENTAREAONLY,
                rcDestination: r,
                opacity: 255,
                fVisible: true.into(),
                fSourceClientAreaOnly: false.into(),
                ..Default::default()
            };
            DwmUpdateThumbnailProperties(t.0, &props).ok()?;
            Some(t)
        }
    }
}

impl Drop for Thumb {
    fn drop(&mut self) {
        unsafe { _ = DwmUnregisterThumbnail(self.0) };
    }
}

/// A window's rect on screen (its restored one while minimized).
fn window_rect(h: isize) -> RECT {
    let h = HWND(h as _);
    let mut r = RECT::default();
    unsafe {
        if IsIconic(h).as_bool() {
            let mut wp = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            _ = GetWindowPlacement(h, &mut wp);
            r = wp.rcNormalPosition;
            // Restoring to maximized (WPF_RESTORETOMAXIMIZED): it comes back filling its monitor's work
            // area, not at that restored size.
            if wp.flags.0 & 2 != 0 {
                let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
                if windows::Win32::Graphics::Gdi::GetMonitorInfoW(windows::Win32::Graphics::Gdi::MonitorFromRect(&r, windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONEAREST), &mut mi).as_bool() {
                    r = mi.rcWork;
                }
            }
        } else {
            _ = GetWindowRect(h, &mut r);
        }
    }
    r
}

/// The tile the pointer asked about: its dock and app.
#[derive(Clone, PartialEq)]
struct Target {
    dock: HWND,
    key: String,
    app: Rc<str>,
}

// Field order: the thumbnail is unregistered while its window still exists.
struct Peek {
    hwnd: isize,
    _thumb: Option<Thumb>,
    ui: PeekUi,
    layer: Layered,
    fresh: bool,
}

struct Popup {
    of: Target,
    /// (hwnd, title), one card each.
    wins: Vec<(isize, String)>,
    lay: Layout,
    // Before the layer, like `Peek`.
    thumbs: Vec<Thumb>,
    ui: PreviewUi,
    layer: Layered,
    anchor: POINT,
    mon: RECT,
    top: bool,
    hz: u32,
    hot: Option<(usize, bool)>,
    /// What the left button went down on.
    down: Option<(usize, bool)>,
    fresh: bool,
}

#[derive(Default)]
struct Flags {
    open: Cell<bool>,
    close: Cell<bool>,
    peek: Cell<bool>,
}

#[derive(Default)]
pub struct Preview {
    peek: Option<Peek>,
    pop: Option<Popup>,
    /// The tile whose previews open when `open_t` fires.
    pending: Option<Target>,
    /// The window `peek_t` will show.
    peek_next: isize,
    /// The pointer is on the popup.
    inside: bool,
    flags: Rc<Flags>,
    open_t: Timer,
    close_t: Timer,
    peek_t: Timer,
}

/// (Re)start one-shot `t`: it raises its flag, which `frame` acts on.
fn after(t: &Timer, ms: u64, flags: &Rc<Flags>, which: fn(&Flags) -> &Cell<bool>) {
    let f = flags.clone();
    which(&f).set(false);
    t.start(TimerMode::SingleShot, Duration::from_millis(ms), move || which(&f).set(true));
}

fn cancel(t: &Timer, flag: &Cell<bool>) {
    t.stop();
    flag.set(false);
}

impl Preview {
    /// The pointer is over app tile `i` of dock `d` now (None: over no tile / left the dock).
    pub fn hover(&mut self, apps: &Apps, s: &Settings, d: &Dock, i: Option<usize>) {
        cancel(&self.open_t, &self.flags.open);
        self.pending = None;
        let tile = i.and_then(|i| apps.view(&d.mon.key).get(i)).filter(|t| s.previews && !t.wins.is_empty() && !t.leaving);
        let Some(t) = tile else {
            if self.pop.is_some() {
                after(&self.close_t, GRACE_DOCK, &self.flags, |f| &f.close);
            }
            return;
        };
        cancel(&self.close_t, &self.flags.close);
        let target = Target { dock: d.hwnd(), key: d.mon.key.clone(), app: t.app.clone() };
        if self.pop.as_ref().is_some_and(|p| p.of == target) {
            return;
        }
        self.pending = Some(target);
        if self.pop.is_some() {
            self.flags.open.set(true); // once up, moving to another icon switches at once
        } else {
            after(&self.open_t, s.preview_delay.max(0.0) as u64, &self.flags, |f| &f.open);
        }
    }

    pub fn hide(&mut self) {
        cancel(&self.open_t, &self.flags.open);
        cancel(&self.close_t, &self.flags.close);
        self.stop_peek();
        self.pending = None;
        self.inside = false;
        self.pop = None;
    }

    fn stop_peek(&mut self) {
        cancel(&self.peek_t, &self.flags.peek);
        self.peek = None;
    }

    pub fn owns(&self, h: HWND) -> bool {
        self.pop.as_ref().is_some_and(|p| p.layer.hwnd == h)
    }

    /// Input on the popup's window.
    pub fn msg(&mut self, m: Msg, s: &Settings) {
        let Some(p) = &mut self.pop else { return };
        let k = p.layer.scale;
        match m {
            Msg::Move(x, y) => {
                self.inside = true;
                cancel(&self.close_t, &self.flags.close);
                // Here from the dock: a tile it was about to switch to doesn't count any more.
                cancel(&self.open_t, &self.flags.open);
                self.pending = None;
                let hot = p.lay.hit(x as f32 / k, y as f32 / k);
                if hot != p.hot {
                    let moved = hot.map(|h| h.0) != p.hot.map(|h| h.0);
                    p.set_hot(hot);
                    if moved && s.peek {
                        // Off the cards (the box's edge) keeps peeking; only leaving it ends it.
                        cancel(&self.peek_t, &self.flags.peek);
                        if let Some((i, _)) = hot {
                            self.peek_next = p.wins[i].0;
                            if self.peek.is_some() {
                                self.flags.peek.set(true);
                            } else {
                                after(&self.peek_t, PEEK_MS, &self.flags, |f| &f.peek);
                            }
                        }
                    }
                }
            }
            Msg::Leave => {
                self.inside = false;
                p.down = None;
                p.set_hot(None);
                self.stop_peek();
                after(&self.close_t, GRACE_POP, &self.flags, |f| &f.close);
            }
            Msg::Down(Button::Left, x, y) => p.down = p.lay.hit(x as f32 / k, y as f32 / k),
            Msg::Up(Button::Left, x, y) => {
                let up = p.lay.hit(x as f32 / k, y as f32 / k);
                let Some((i, on_x)) = up.filter(|_| p.down.take() == up) else { return };
                let h = p.wins[i].0;
                self.stop_peek();
                if on_x {
                    core::close_window(h);
                    let p = self.pop.as_mut().unwrap();
                    p.wins.remove(i);
                    if p.wins.is_empty() {
                        self.hide();
                    } else {
                        p.set_hot(None);
                        p.place(k);
                    }
                } else {
                    self.hide();
                    core::activate(h);
                }
            }
            _ => {}
        }
    }

    /// The apps changed (windows closed, retitled, opened): the open popup follows.
    pub fn sync(&mut self, apps: &Apps) {
        let Some(p) = &mut self.pop else { return };
        let wins = apps.view(&p.of.key).iter().find(|t| t.app == p.of.app).map(|t| t.wins.iter().map(|w| (w.hwnd, w.title.clone())).collect::<Vec<_>>()).unwrap_or_default();
        if wins == p.wins {
            return;
        }
        if wins.is_empty() {
            return self.hide();
        }
        if self.peek.as_ref().is_some_and(|k| !wins.iter().any(|w| w.0 == k.hwnd)) {
            self.peek = None;
        }
        let same = wins.iter().map(|w| w.0).eq(p.wins.iter().map(|w| w.0));
        p.wins = wins;
        if same {
            p.cards(); // only titles: the thumbnails stay
        } else {
            let k = p.layer.scale;
            p.set_hot(None);
            p.place(k);
        }
    }

    /// After Slint's timers ran: open / close / peek what they flagged, then draw.
    pub fn frame(&mut self, apps: &Apps, s: &Settings, docks: &[Dock]) {
        if self.flags.open.take()
            && let Some(t) = self.pending.take()
        {
            self.open(t, apps, s, docks);
        }
        if self.flags.close.take() && !self.inside {
            self.hide();
        }
        if self.flags.peek.take() {
            self.peek_at(self.peek_next);
        }
        if let Some(k) = &mut self.peek {
            k.layer.render();
            if std::mem::take(&mut k.fresh) {
                k.ui.set_shown(true);
            }
        }
        if let Some(p) = &mut self.pop {
            p.layer.render();
            if std::mem::take(&mut p.fresh) {
                p.ui.set_shown(true);
            }
        }
    }

    /// The refresh rate to animate at while something fades (None: still).
    pub fn animating(&self) -> Option<u32> {
        let p = self.pop.as_ref()?;
        let fading = p.fresh || p.layer.win.has_active_animations() || self.peek.as_ref().is_some_and(|k| k.fresh || k.layer.win.has_active_animations());
        fading.then_some(p.hz)
    }

    fn open(&mut self, of: Target, apps: &Apps, s: &Settings, docks: &[Dock]) {
        // Windows' Start draws above our windows: the popup would open under it.
        if lumbak_core::shell::apps::start_open() {
            return;
        }
        let Some(d) = docks.iter().find(|d| d.hwnd() == of.dock && !d.hidden) else { return };
        let Some((i, t)) = apps.view(&of.key).iter().enumerate().find(|(_, t)| t.app == of.app) else { return };
        let Some(anchor) = d.tile_anchor(i, LIFT).filter(|_| !t.wins.is_empty()) else { return self.hide() };
        self.stop_peek();
        // A new popup each time: the old one goes once this one is drawn.
        let old = self.pop.take();
        let (ui, win) = platform::create(|| PreviewUi::new().unwrap());
        ui.show().unwrap();
        let k = d.mon.scale;
        ui.set_app_icon(crate::platform::resample::square(&t.img, (16.0 * k).round() as u32));
        ui.set_pad(PAD);
        ui.set_radius(s.radius.min(18.0));
        // Dark smoked glass, tinted like the dock (the desktop behind can't be blurred here).
        let tint = crate::apps::hex(&s.glass.tint).unwrap_or(Color::from_rgb_u8(255, 255, 255));
        let ta = s.glass.tint_alpha.clamp(0.0, 1.0);
        let light = crate::bar::glass::is_light(&s.glass);
        let u = |v: f32| (v * 255.0).round() as u8;
        let white = |a: u8| Color::from_argb_u8(a, 255, 255, 255);
        let black = |a: u8| Color::from_argb_u8(a, 0, 0, 0);
        ui.set_bg(if light {
            Color::from_argb_u8(u(ta.max(0.85)), tint.red(), tint.green(), tint.blue())
        } else {
            // The tint over rgb(24 25 30 / 0.86).
            let a = ta + 0.86 * (1.0 - ta);
            let c = |t: u8, b: f32| ((t as f32 * ta + b * 0.86 * (1.0 - ta)) / a).round() as u8;
            Color::from_argb_u8(u(a), c(tint.red(), 24.0), c(tint.green(), 25.0), c(tint.blue(), 30.0))
        });
        ui.set_border(if light { black(26) } else { white(41) });
        ui.set_fg(if light { Color::from_rgb_u8(0x11, 0x11, 0x11) } else { white(255) });
        ui.set_hover(if light { black(18) } else { white(31) });
        let wins = t.wins.iter().map(|w| (w.hwnd, w.title.clone())).collect();
        let fresh = old.is_none();
        ui.set_shown(!fresh); // switching: no fade
        let mut p = Popup { of, wins, lay: layout(&[], 0.0), thumbs: Vec::new(), ui, layer: Layered::new(win), anchor, mon: d.mon.rect, top: s.position == Position::Top, hz: d.mon.hz, hot: None, down: None, fresh };
        p.place(k);
        p.layer.render();
        p.layer.show(true);
        drop(old);
        self.pop = Some(p);
        self.inside = false;
    }

    /// Peek at window `hwnd`: dim its monitor under the popup and show it full size, where it is.
    // ponytail: like the Tauri one (Windows' own peek is undocumented): the window's thumbnail over
    // a dimmed monitor; a new overlay per window (one 4-byte-per-pixel buffer of the monitor).
    fn peek_at(&mut self, hwnd: isize) {
        let Some(p) = &self.pop else { return };
        if self.peek.as_ref().is_some_and(|k| k.hwnd == hwnd) || !p.wins.iter().any(|w| w.0 == hwnd) {
            return;
        }
        let r = window_rect(hwnd);
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        unsafe { _ = GetMonitorInfoW(MonitorFromWindow(HWND(hwnd as _), MONITOR_DEFAULTTONEAREST), &mut mi) };
        let m = mi.rcMonitor;
        let (ui, win) = platform::create(|| PeekUi::new().unwrap());
        ui.show().unwrap();
        // Only the first one fades in; moving between cards swaps at once.
        let fresh = self.peek.is_none();
        ui.set_shown(!fresh);
        let mut layer = Layered::new(win);
        layer.click_through();
        layer.place(POINT { x: m.left, y: m.top }, SIZE { cx: m.right - m.left, cy: m.bottom - m.top }, 1.0);
        layer.render();
        layer.show_under(p.layer.hwnd);
        let dest = RECT { left: r.left - m.left, top: r.top - m.top, right: r.right - m.left, bottom: r.bottom - m.top };
        let thumb = Thumb::new(layer.hwnd, hwnd, dest, false);
        // The old one goes after the new one is up: no flash between two windows.
        self.peek = Some(Peek { hwnd, _thumb: thumb, ui, layer, fresh });
    }
}

impl Popup {
    fn set_hot(&mut self, hot: Option<(usize, bool)>) {
        self.hot = hot;
        self.ui.set_hot(hot.map_or(-1, |h| h.0 as i32));
        self.ui.set_on_x(hot.is_some_and(|h| h.1));
    }

    /// The cards' model (positions from the layout, titles from the windows).
    fn cards(&self) {
        let cards: Vec<PreviewCard> = self.wins.iter().enumerate().map(|(i, w)| PreviewCard { x: self.lay.card_x(i), title: w.1.as_str().into() }).collect();
        self.ui.set_cards(ModelRc::new(VecModel::from(cards)));
    }

    /// Window size and position from `wins` (at scale `k`), the cards, the thumbnails into them.
    fn place(&mut self, k: f32) {
        let aspects: Vec<f32> = self
            .wins
            .iter()
            .map(|w| {
                let r = window_rect(w.0);
                (r.right - r.left).max(1) as f32 / (r.bottom - r.top).max(1) as f32
            })
            .collect();
        self.lay = layout(&aspects, (self.mon.right - self.mon.left) as f32 / k);
        let px = |v: f32| (v * k).round() as i32;
        let size = SIZE { cx: px(self.lay.w), cy: px(self.lay.h) };
        self.cards();
        self.ui.set_card_w(self.lay.cw + 2.0 * SIDE);
        self.ui.set_card_h(self.lay.card_h());
        self.layer.place(position(self.anchor, size, px(PAD), self.top, self.mon), size, k);
        self.thumbs.clear();
        let hwnd = self.layer.hwnd;
        self.thumbs = (0..self.wins.len())
            .filter_map(|i| {
                let (x, y) = (self.lay.card_x(i) + SIDE, PAD + EDGE + HEAD);
                Thumb::new(hwnd, self.wins[i].0, RECT { left: px(x), top: px(y), right: px(x + self.lay.cw), bottom: px(y + self.lay.thumbs[i]) }, true)
            })
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_and_position() {
        let l = layout(&[2.0, 0.5], 1920.0);
        assert_eq!((l.cw, &l.thumbs[..]), (220.0, &[110.0, 242.0][..])); // the tall one capped at cw * 1.1
        assert_eq!((l.w, l.h), (42.0 + 2.0 * 232.0 + 2.0, 42.0 + 30.0 + 242.0 + 6.0));
        // Many windows: narrower cards that fit.
        let many = layout(&[1.6; 12], 1280.0);
        assert!(many.w <= 1280.0 && many.cw < 220.0, "{} {}", many.w, many.cw);
        // Card and close button hits.
        assert_eq!(l.hit(l.card_x(1) + 10.0, 60.0), Some((1, false)));
        assert_eq!(l.hit(l.card_x(0) + 232.0 - 17.0, PAD + EDGE + 15.0), Some((0, true)));
        assert_eq!(l.hit(l.card_x(1) - 1.0, 60.0), None); // the gap
        assert_eq!(l.hit(30.0, 5.0), None); // shadow margin
        let mon = RECT { left: 0, top: 0, right: 1000, bottom: 800 };
        let size = SIZE { cx: 300, cy: 200 };
        let at = |x, y, top| {
            let p = position(POINT { x, y }, size, 16, top, mon);
            (p.x, p.y)
        };
        assert_eq!(at(500, 700, false), (350, 516)); // the box (window - pad) stands on the anchor
        assert_eq!(at(500, 60, true), (350, 44));
        assert_eq!(at(990, 700, false).0, 700);
    }
}
