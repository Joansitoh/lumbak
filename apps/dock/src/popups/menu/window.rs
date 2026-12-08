//! The menu window: layout, keyboard / pointer handling and its submenus.
use super::items::*;
use crate::platform::{self, Button, Layered, Msg};
use crate::ui::{MenuChoice, MenuColors, MenuRow, MenuUi};
use crate::widgets::text_w;
use lumbak_core::settings::{self as cfg, Settings};
use slint::{Color, ComponentHandle, Model, ModelRc, Timer, TimerMode, VecModel};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::rc::Rc;
use std::time::Duration;
use windows::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows::Win32::UI::Input::KeyboardAndMouse::{VIRTUAL_KEY, VK_BACK, VK_DOWN, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SPACE, VK_UP};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

/// Transparent margin around the boxes, for their shadow.
const PAD: f32 = 14.0;
const SUB_W: f32 = 220.0;
/// Between the menu and its submenu.
const SUB_GAP: f32 = 4.0;
const MIN_W: f32 = 220.0;
const MAX_W: f32 = 320.0;
/// Border + padding around the rows.
const EDGE: f32 = 6.0;

/// Windows 8.1's flat menus (ui.rs `flat`; set as a menu opens, read by the layout below): 22 px
/// rows, 7 px separators, 3 px of border and padding around the rows (as measured in 8.1's Win+X
/// menu, `docs/win81-research/flyouts` section 6; its headers and choices keep their height).
static FLAT: AtomicBool = AtomicBool::new(false);
const EDGE_FLAT: f32 = 3.0;

fn flat() -> bool {
    FLAT.load(Ordering::Relaxed)
}

/// Border + padding around the rows.
fn edge() -> f32 {
    if flat() { EDGE_FLAT } else { EDGE }
}

fn height(it: &Item) -> f32 {
    let flat = flat();
    match it {
        Item::Sep => if flat { 7.0 } else { 9.0 },
        Item::Header { .. } => 44.0,
        Item::Choices(_) => 34.0,
        Item::Row(_) => if flat { 22.0 } else { 32.0 },
    }
}

fn box_h(items: &[Item]) -> f32 {
    2.0 * edge() + items.iter().map(height).sum::<f32>()
}

/// Width a box needs (max-content between the CSS min and max widths).
fn box_w(items: &[Item]) -> f32 {
    let need = items.iter().map(|it| match it {
        Item::Sep => 0.0,
        Item::Header { title, sub, .. } => 52.0 + text_w(title, 13.0, 600).max(text_w(sub, 11.5, 400)),
        Item::Choices(c) => 10.0 + c.iter().map(|c| text_w(&c.0, 12.0, 600) + 22.0).fold(0.0, f32::max) * c.len() as f32,
        Item::Row(r) => 46.0 + text_w(&r.label, 13.0, 400) + if r.check.is_some() { 36.0 } else { 0.0 } + if r.sub.is_empty() { 0.0 } else { 24.0 },
    });
    (need.fold(0.0, f32::max) + 2.0 * edge()).ceil().clamp(MIN_W, MAX_W)
}

/// Where the window goes (menu.rs `menu_place`): its corner at the pointer `at`, opening upwards
/// when `up`, inside the monitor. `size` / `side` physical px, `side`: extra room for submenus, on
/// the right, or on the left near the right edge so the menu itself stays at the pointer (true).
fn place(at: POINT, size: SIZE, side: i32, up: bool, mon: RECT) -> (POINT, bool) {
    let x = at.x.clamp(mon.left, (mon.right - size.cx).max(mon.left));
    let y = if up { at.y - size.cy } else { at.y }.clamp(mon.top, (mon.bottom - size.cy).max(mon.top));
    let flip = side > 0 && x + size.cx + side > mon.right;
    (POINT { x: if flip { x - side } else { x }, y }, flip)
}

/// The entry at `y` (box coords): rows and choices only.
fn hit(items: &[Item], y: f32) -> Option<usize> {
    let mut top = edge();
    for (i, it) in items.iter().enumerate() {
        let h = height(it);
        if y >= top && y < top + h {
            return matches!(it, Item::Row(_) | Item::Choices(_)).then_some(i);
        }
        top += h;
    }
    None
}

/// `n` choices in a box `w` wide: (x, width) of each inside the group (which starts `edge() + 3` in).
fn choice_cells(n: usize, w: f32) -> impl Iterator<Item = (f32, f32)> {
    let cell = (w - 2.0 * edge() - 6.0 - 4.0 - 2.0 * (n as f32 - 1.0)) / n as f32;
    (0..n).map(move |j| (2.0 + j as f32 * (cell + 2.0), cell))
}

/// Next / previous pickable row (arrow keys), wrapping.
fn step(items: &[Item], from: Option<usize>, by: isize) -> Option<usize> {
    let rows: Vec<usize> = items.iter().enumerate().filter(|(_, i)| matches!(i, Item::Row(_))).map(|(n, _)| n).collect();
    if rows.is_empty() {
        return None;
    }
    let n = rows.len() as isize;
    let next = match from.and_then(|f| rows.iter().position(|&r| r == f)) {
        Some(a) => (a as isize + by).rem_euclid(n),
        None if by > 0 => 0,
        None => n - 1,
    };
    Some(rows[next as usize])
}

fn rows(items: &[Item], w: f32, scale: f32) -> ModelRc<MenuRow> {
    let mut y = edge();
    let v: Vec<MenuRow> = items
        .iter()
        .map(|it| {
            let h = height(it);
            let mut r = MenuRow { y, h, check: -1, ..Default::default() };
            y += h;
            match it {
                Item::Sep => r.kind = 1,
                Item::Header { title, sub, img, icon, logo } => {
                    r.kind = 2;
                    (r.label, r.sub, r.icon, r.logo) = (title.into(), sub.into(), (*icon).into(), *logo);
                    r.img = crate::platform::resample::square(img, (26.0 * scale).round() as u32);
                }
                Item::Choices(c) => {
                    r.kind = 3;
                    let v: Vec<MenuChoice> = c.iter().zip(choice_cells(c.len(), w)).map(|(c, (x, w))| MenuChoice { label: c.0.as_str().into(), x, w, on: c.1 }).collect();
                    if let Some(on) = v.iter().find(|o| o.on) {
                        (r.sel_x, r.sel_w) = (on.x, on.w);
                    }
                    r.opts = ModelRc::new(VecModel::from(v));
                }
                Item::Row(it) => {
                    (r.label, r.icon, r.danger, r.more) = (it.label.as_str().into(), it.icon.into(), it.danger, !it.sub.is_empty());
                    r.check = it.check.map_or(-1, |c| c as i32);
                }
            }
            r
        })
        .collect();
    ModelRc::new(VecModel::from(v))
}

pub fn colors(light: bool, accent: Color) -> MenuColors {
    let a = |a: u8, v: u8| Color::from_argb_u8(a, v, v, v);
    // CSS color-mix(accent p%, base): premultiplied mix.
    let mix = |p: f32, base_a: f32, base: f32| {
        let al = p + base_a * (1.0 - p);
        let c = |v: u8| ((v as f32 * p + base * base_a * (1.0 - p)) / al).round() as u8;
        Color::from_argb_u8((al * 255.0).round() as u8, c(accent.red()), c(accent.green()), c(accent.blue()))
    };
    // Settings' "menus and panels" opacity (ui.rs `panel_alpha`).
    let bg_a = (crate::ui::panel_alpha() * 255.0).round() as u8;
    if light {
        MenuColors { bg: Color::from_argb_u8(bg_a, 250, 250, 252), border: a(26, 0), fg: Color::from_rgb_u8(0x1b, 0x1c, 0x20), dim: a(128, 0), hover: mix(0.18, 0.03, 0.0), line: a(20, 0), accent }
    } else {
        MenuColors { bg: Color::from_argb_u8(bg_a, 30, 31, 38), border: a(26, 255), fg: Color::from_rgb_u8(0xf2, 0xf3, 0xf5), dim: a(128, 255), hover: mix(0.22, 0.04, 255.0), line: a(20, 255), accent }
    }
}

/// Windows 8.1's menus (ui.rs `flat`): #f0f0f0 with a 1 px #979797 border, black text, the row
/// under the pointer #d1e2f2 (with a #78aee5 border, menu.slint), rules #d7d7d7 (measured on its
/// Win+X menu: `docs/win81-research/flyouts` section 6). The panel opacity applies.
pub fn flat_colors(accent: Color) -> MenuColors {
    let bg_a = (crate::ui::panel_alpha() * 255.0).round() as u8;
    MenuColors {
        bg: Color::from_argb_u8(bg_a, 0xf0, 0xf0, 0xf0),
        border: Color::from_rgb_u8(0x97, 0x97, 0x97),
        fg: Color::from_rgb_u8(0, 0, 0),
        dim: Color::from_rgb_u8(0x6d, 0x6d, 0x6d), // SystemColorGrayText
        hover: Color::from_rgb_u8(0xd1, 0xe2, 0xf2),
        line: Color::from_rgb_u8(0xd7, 0xd7, 0xd7),
        accent,
    }
}

/// Windows 8.1's clock flyout (notify.slint `win8`): white, framed in the accent (its border
/// colour), black text, the pointer's day #d1e2f2.
pub fn flyout_colors(accent: Color) -> MenuColors {
    MenuColors { bg: Color::from_rgb_u8(255, 255, 255), border: accent, ..flat_colors(accent) }
}

/// Windows 8.1's toast (banners.slint `win8`): the accent as its body, its 2 px frame the body
/// with 18 % of white over it (measured in the toasts' captures), the text white (black on a light
/// accent, as `ui::dark_on` decides it elsewhere: 8.1's own accents are all dark).
pub fn toast_colors(accent: Color) -> MenuColors {
    let mix = |v: u8| (v as f32 * 0.82 + 255.0 * 0.18).round() as u8;
    let dark = crate::ui::dark_on(accent.red(), accent.green(), accent.blue());
    let base = if dark { 0 } else { 255 };
    let fg = if dark { Color::from_argb_u8(0xe4, 0, 0, 0) } else { Color::from_rgb_u8(255, 255, 255) };
    MenuColors {
        bg: accent,
        border: Color::from_rgb_u8(mix(accent.red()), mix(accent.green()), mix(accent.blue())),
        fg,
        dim: Color::from_argb_u8(if dark { 0xa0 } else { 0xd9 }, base, base, base),
        hover: Color::from_argb_u8(0x26, base, base, base),
        line: Color::from_argb_u8(0x26, base, base, base),
        accent: fg,
    }
}

/* ---------------- the window ---------------- */

/// Where a menu opens from.
#[derive(Clone)]
pub struct At {
    /// `dock::Monitor::key` of the dock it belongs to.
    pub dock: String,
    pub mon: RECT,
    pub scale: f32,
    pub hz: u32,
    /// A bottom dock: open above the pointer.
    pub up: bool,
}

struct Open {
    ui: MenuUi,
    layer: Layered,
    items: Vec<Item>,
    at: At,
    /// Root box: x, y, w, h (window, logical px).
    root: [f32; 4],
    /// Submenu on screen: the row that opened it, its box.
    sub: Option<(usize, [f32; 4])>,
    /// Submenus open to the left.
    flip: bool,
    focus: Option<usize>,
    choice: Option<usize>,
    sub_focus: Option<usize>,
    /// The row whose submenu opens (or closes) when `sub_t` fires.
    pending: Option<usize>,
    fresh: bool,
}

#[derive(Default)]
pub struct Menu {
    open: Option<Open>,
    due: Rc<Cell<bool>>,
    sub_t: Timer,
}

impl Menu {
    /// Show `items` at the pointer, replacing any open menu.
    pub fn show(&mut self, items: Vec<Item>, at: At, s: &Settings) {
        self.close();
        if items.is_empty() {
            return;
        }
        let mut p = POINT::default();
        unsafe { _ = GetCursorPos(&mut p) };
        let (ui, win) = platform::create(|| MenuUi::new().unwrap());
        crate::ui::panel(&ui);
        ui.show().unwrap();
        let accent = crate::widgets::util::accent(&s);
        // Windows 8.1's flat look: light flat menus, whatever the bar's glass.
        let flat = crate::ui::flat(s);
        FLAT.store(flat, Ordering::Relaxed);
        ui.set_colors(if flat { flat_colors(accent) } else { colors(crate::bar::glass::is_light(&s.glass), accent) });
        let k = at.scale;
        let (w, h) = (box_w(&items), box_h(&items));
        // The window also holds the room the submenus open into (transparent until one does).
        let subs: Vec<f32> = items
            .iter()
            .filter_map(|i| match i {
                Item::Row(r) if !r.sub.is_empty() => Some(box_h(&r.sub)),
                _ => None,
            })
            .collect();
        let side = if subs.is_empty() { 0.0 } else { SUB_W + SUB_GAP };
        let tall = subs.into_iter().fold(h, f32::max);
        let px = |v: f32| (v * k).round() as i32;
        let (pos, flip) = place(p, SIZE { cx: px(w + 2.0 * PAD), cy: px(tall + 2.0 * PAD) }, px(side), at.up, at.mon);
        // An upward menu hangs from the pointer: bottom of the (maybe taller) window.
        let root = [PAD + if flip { side } else { 0.0 }, PAD + if at.up { tall - h } else { 0.0 }, w, h];
        ui.set_rows(rows(&items, w, k));
        ui.set_root_x(root[0]);
        ui.set_root_y(root[1]);
        ui.set_root_w(w);
        ui.set_root_h(h);
        let mut layer = Layered::new(win);
        layer.place(pos, SIZE { cx: px(w + side + 2.0 * PAD), cy: px(tall + 2.0 * PAD) }, k);
        layer.show(true);
        layer.take_focus();
        self.open = Some(Open { ui, layer, items, at, root, sub: None, flip, focus: None, choice: None, sub_focus: None, pending: None, fresh: true });
    }

    pub fn close(&mut self) {
        self.sub_t.stop();
        self.due.set(false);
        self.open = None;
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn owns(&self, h: HWND) -> bool {
        self.open.as_ref().is_some_and(|o| o.layer.hwnd == h)
    }

    /// Input on the menu's window. A pick closes it and returns (the command, its dock's key).
    pub fn msg(&mut self, m: Msg) -> Option<(Cmd, String)> {
        let o = self.open.as_mut()?;
        let k = o.at.scale;
        let inside = |b: [f32; 4], x: f32, y: f32| x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3];
        let mut pick = None;
        let mut close = false;
        match m {
            Msg::Move(x, y) => {
                let (x, y) = (x as f32 / k, y as f32 / k);
                if let Some((at, b)) = o.sub.filter(|s| inside(s.1, x, y)) {
                    self.sub_t.stop();
                    o.pending = None;
                    o.focus = Some(at);
                    o.choice = None;
                    o.sub_focus = hit(sub_of(&o.items, at), y - b[1]);
                } else {
                    o.sub_focus = None;
                    let i = inside(o.root, x, y).then(|| hit(&o.items, y - o.root[1])).flatten();
                    o.choice = i.and_then(|i| match &o.items[i] {
                        Item::Choices(c) => {
                            let lx = x - o.root[0] - edge() - 3.0;
                            choice_cells(c.len(), o.root[2]).position(|(cx, cw)| lx >= cx && lx < cx + cw)
                        }
                        _ => None,
                    });
                    if i != o.focus {
                        o.focus = i;
                        // After a moment: the way to a submenu may cross the rows below.
                        if let Some(i) = i {
                            o.pending = Some(i);
                            let due = self.due.clone();
                            let ms = if o.sub.is_some() { 220 } else { 80 };
                            self.sub_t.start(TimerMode::SingleShot, Duration::from_millis(ms), move || due.set(true));
                        }
                    }
                }
            }
            Msg::Leave => {
                o.sub_focus = None;
                o.focus = None;
                o.choice = None;
            }
            // The transparent room around the boxes is outside.
            Msg::Down(_, x, y) => {
                let (x, y) = (x as f32 / k, y as f32 / k);
                close = !inside(o.root, x, y) && !o.sub.is_some_and(|s| inside(s.1, x, y));
            }
            Msg::Up(Button::Left, x, y) => {
                let (x, y) = (x as f32 / k, y as f32 / k);
                if let Some((at, b)) = o.sub.filter(|s| inside(s.1, x, y)) {
                    let sub = sub_of(&o.items, at);
                    pick = hit(sub, y - b[1]).and_then(|i| match &sub[i] {
                        Item::Row(r) => r.cmd.clone(),
                        _ => None,
                    });
                } else if inside(o.root, x, y)
                    && let Some(i) = hit(&o.items, y - o.root[1])
                {
                    match &o.items[i] {
                        Item::Row(r) if !r.sub.is_empty() => {
                            self.sub_t.stop();
                            o.open_sub(i);
                        }
                        Item::Row(r) => pick = r.cmd.clone(),
                        Item::Choices(c) => pick = o.choice.and_then(|j| c.get(j)).map(|c| c.2.clone()),
                        _ => {}
                    }
                }
            }
            Msg::Key(key) => {
                let is = |v: VIRTUAL_KEY| key == v.0 as u32;
                let in_sub = o.sub.filter(|_| o.sub_focus.is_some()).map(|s| s.0);
                let items = in_sub.map_or(&o.items[..], |at| sub_of(&o.items, at));
                let cur = if in_sub.is_some() { o.sub_focus } else { o.focus };
                let row = cur.and_then(|i| match items.get(i) {
                    Some(Item::Row(r)) => Some((i, r)),
                    _ => None,
                });
                if is(VK_DOWN) || is(VK_UP) {
                    let next = step(items, cur, if is(VK_DOWN) { 1 } else { -1 });
                    if in_sub.is_some() {
                        o.sub_focus = next;
                    } else {
                        o.focus = next;
                        o.close_sub();
                    }
                } else if is(VK_RETURN) || is(VK_SPACE) || (is(VK_RIGHT) && row.is_some_and(|r| !r.1.sub.is_empty())) {
                    if let Some((i, r)) = row {
                        if r.sub.is_empty() {
                            pick = r.cmd.clone();
                        } else {
                            let first = step(&r.sub, None, 1);
                            self.sub_t.stop();
                            o.open_sub(i);
                            o.sub_focus = first;
                        }
                    }
                } else if is(VK_LEFT) || is(VK_BACK) {
                    o.close_sub();
                } else if is(VK_ESCAPE) {
                    close = true;
                }
            }
            Msg::Deactivate => close = true,
            _ => {}
        }
        // Quick settings and switch rows show the change and keep the menu up.
        let stays = match &pick {
            Some(Cmd::Set(e)) => {
                o.mark(e);
                !e.closes()
            }
            Some(Cmd::Switch(w, on)) => o.flip(*w, *on),
            _ => false,
        };
        o.sync();
        let dock = o.at.dock.clone();
        if close || (pick.is_some() && !stays) {
            // Closed before the command runs: what it opens (Start, a window) isn't covered or
            // disturbed by our window going away.
            self.close();
        }
        pick.map(|c| (c, dock))
    }

    /// After Slint's timers ran: the submenu due, then draw.
    pub fn frame(&mut self) {
        let Some(o) = &mut self.open else { return };
        if self.due.take()
            && let Some(i) = o.pending.take()
        {
            o.open_sub(i);
            o.sync();
        }
        o.layer.render();
        if std::mem::take(&mut o.fresh) {
            o.ui.set_shown(true);
        }
    }

    /// The refresh rate to animate at while it fades in (None: still).
    pub fn animating(&self) -> Option<u32> {
        self.open.as_ref().filter(|o| o.fresh || o.layer.win.has_active_animations()).map(|o| o.at.hz)
    }
}

fn sub_of(items: &[Item], at: usize) -> &[Item] {
    match &items[at] {
        Item::Row(r) => &r.sub,
        _ => &[],
    }
}

impl Open {
    /// Row `i`'s submenu beside it (rows without one close whatever is open).
    fn open_sub(&mut self, i: usize) {
        if self.sub.is_some_and(|s| s.0 == i) {
            return;
        }
        let sub = sub_of(&self.items, i);
        if sub.is_empty() {
            return self.close_sub();
        }
        let h = box_h(sub);
        let row_y = edge() + self.items[..i].iter().map(height).sum::<f32>();
        let tall = self.layer.size.cy as f32 / self.at.scale - 2.0 * PAD;
        let y = PAD + (self.root[1] - PAD + row_y - edge()).min(tall - h).max(0.0);
        let x = if self.flip { PAD } else { PAD + self.root[2] + SUB_GAP };
        self.ui.set_sub_rows(rows(sub, SUB_W, self.at.scale));
        self.ui.set_sub_x(x);
        self.ui.set_sub_y(y);
        self.ui.set_sub_w(SUB_W);
        self.ui.set_sub_h(h);
        self.sub = Some((i, [x, y, SUB_W, h]));
        self.sub_focus = None;
    }

    /// `e` was picked: show the settings it leads to in place (every switch, choice and style
    /// tick, since one change can flip another), so they slide while the menu stays up.
    fn mark(&mut self, e: &Edit) {
        let mut s = (*cfg::get()).clone();
        e.apply(&mut s);
        let set = |c: &Option<Cmd>| match c {
            Some(Cmd::Set(x)) => Some(x.on(&s)),
            _ => None,
        };
        let k = self.at.scale;
        for i in 0..self.items.len() {
            let changed = match &mut self.items[i] {
                Item::Choices(c) => c.iter_mut().fold(false, |ch, c| match set(&Some(c.2.clone())) {
                    Some(v) if v != c.1 => {
                        c.1 = v;
                        true
                    }
                    _ => ch,
                }),
                Item::Row(r) => {
                    let mut sub = false;
                    for x in &mut r.sub {
                        if let Item::Row(x) = x
                            && let Some(v) = set(&x.cmd)
                        {
                            let ic = if v { icon::CHECK } else { "" };
                            sub |= x.icon != ic;
                            x.icon = ic;
                        }
                    }
                    if sub && self.sub.is_some_and(|s| s.0 == i) {
                        self.ui.set_sub_rows(rows(&r.sub, SUB_W, k));
                    }
                    match (set(&r.cmd), r.check) {
                        (Some(v), Some(c)) if v != c => {
                            r.check = Some(v);
                            true
                        }
                        _ => false,
                    }
                }
                _ => false,
            };
            if changed && let Some(row) = rows(&self.items[i..=i], self.root[2], k).row_data(0) {
                let old = self.ui.get_rows().row_data(i).unwrap_or_default();
                // Same row instance, new data: Slint animates the knob / the pill.
                self.ui.get_rows().set_row_data(i, MenuRow { y: old.y, ..row });
            }
        }
    }

    /// Switch `w` was picked to turn it `on`: its row's check moves and its next pick turns it back.
    /// False: no switch row has it (a plain row, as in a status icon's menu: the menu closes).
    fn flip(&mut self, w: Switch, on: bool) -> bool {
        let k = self.at.scale;
        let Some(i) = self.items.iter().position(|it| matches!(it, Item::Row(r) if r.check.is_some() && r.cmd == Some(Cmd::Switch(w, on)))) else { return false };
        if let Item::Row(r) = &mut self.items[i] {
            (r.check, r.cmd) = (Some(on), Some(Cmd::Switch(w, !on)));
        }
        if let Some(row) = rows(&self.items[i..=i], self.root[2], k).row_data(0) {
            let old = self.ui.get_rows().row_data(i).unwrap_or_default();
            // Same row instance, new data: Slint animates the knob.
            self.ui.get_rows().set_row_data(i, MenuRow { y: old.y, ..row });
        }
        true
    }

    fn close_sub(&mut self) {
        self.sub_focus = None;
        if self.sub.take().is_some() {
            self.ui.set_sub_rows(ModelRc::default());
        }
    }

    fn sync(&self) {
        let n = |v: Option<usize>| v.map_or(-1, |v| v as i32);
        // The row whose submenu is up stays lit.
        self.ui.set_lit(n(self.focus.or(self.sub.map(|s| s.0))));
        self.ui.set_choice(n(self.choice));
        self.ui.set_sub_lit(n(self.sub_focus.filter(|_| self.ui.get_sub_rows().row_count() > 0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_core::settings::{Place, WidgetInstance};
    use slint::Image;

    fn labels(m: &[Item]) -> Vec<&str> {
        m.iter()
            .map(|i| match i {
                Item::Sep => "-",
                Item::Header { title, .. } => title,
                Item::Choices(_) => "(choices)",
                Item::Row(r) => &r.label,
            })
            .collect()
    }

    #[test]
    fn items_per_menu() {
        let m = app_items(false, "a.exe", "A", Image::default(), false, &[], &Settings::default());
        assert_eq!(labels(&m), ["A", "-", "Open", "Pin to the dock", "Pin to Start"]);
        let wins = [(1, "one".to_string()), (2, String::new())];
        let m = app_items(false, "a.exe", "A", Image::default(), true, &wins, &Settings::default());
        assert_eq!(labels(&m), ["A", "-", "one", "A", "-", "New window", "Unpin from the dock", "Pin to Start", "Minimize all", "-", "Close all windows"]);
        assert!(matches!(&m[10],Item::Row(r) if r.danger && r.cmd == Some(Cmd::Close(vec![1, 2]))));

        let w = |id: &str, kind: &str, place, group: Option<&str>| WidgetInstance { id: id.into(), kind: kind.into(), place, group: group.map(Into::into), opts: Default::default() };
        let s = Settings { widgets: vec![w("a", "clock", Place::Bubble, Some("g")), w("b", "weather", Place::Bubble, Some("g")), w("c", "media", Place::Tray, None)], ..Default::default() };
        assert_eq!(
            labels(&widget_items(false, &s, "a")),
            ["Clock", "-", "Configure widget…", "(choices)", "-", "Move right in the group", "Take out of the group", "Join with Now playing", "-", "Add widget…", "-", "Remove widget"]
        );
        // Alone in the tray: it can join the card of the other two.
        assert!(labels(&widget_items(false, &s, "c")).contains(&"Join with Clock + Weather"));
        assert!(widget_items(false, &s, "nope").is_empty());
        // Group edits (index.ts joinCard / leaveCard), applied in place.
        let ids = |s: &Settings| s.widgets.iter().map(|w| format!("{}{}", w.id, w.group.as_deref().unwrap_or(""))).collect::<Vec<_>>().join(" ");
        let mut e = s.clone();
        Edit::Move("a".into(), true).apply(&mut e);
        assert_eq!(ids(&e), "bg ag c");
        Edit::Join("c".into(), "a".into()).apply(&mut e);
        assert_eq!((ids(&e).as_str(), e.widgets[2].place), ("bg ag cg", Place::Bubble));
        e.bubble_order = vec!["g:g".into(), "main".into()];
        Edit::Leave("b".into()).apply(&mut e);
        assert_eq!((ids(&e).as_str(), e.bubble_order.join(" ")), ("b ag cg", "g:g w:b main".into()));
        Edit::Remove("a".into()).apply(&mut e);
        assert_eq!(ids(&e), "b cg");
        // Shapes: Attached ignores full width; Spread is Centred with the bubbles out.
        let mut e = Settings { spread: true, ..Default::default() };
        assert!(Edit::Shape(true, false, true).on(&e) && !Edit::Shape(true, false, false).on(&e) && !Edit::Shape(false, true, false).on(&e));
        Edit::Shape(false, true, false).apply(&mut e);
        assert!(!e.spread && Edit::Shape(false, true, false).on(&Settings { floating: false, full_width: false, ..e.clone() }));
        // Split Start: no separator switch.
        let split = Settings { split_start: true, ..Default::default() };
        assert_eq!(start_items(false, &split).len() + 1, start_items(false, &Settings::default()).len());
        // Our Start menu: "Open Start" opens it, plus a way to Windows' one.
        let classic = start_items(false, &Settings { start_menu: "classic".into(), ..Default::default() });
        assert!(matches!(&classic[..2], [Item::Row(a), Item::Row(b)] if a.cmd == Some(Cmd::Classic) && b.cmd == Some(Cmd::Start)));
        // The bar's switches: those it could read, each set to turn its state around.
        let m = dock_items(false, &Settings::default(), Quick { dark: Some(true), icons: None, awake: false });
        let l = labels(&m);
        assert!(l.contains(&"Dark mode") && l.contains(&"Keep awake") && !l.contains(&"Show desktop icons"));
        assert!(m.iter().any(|i| matches!(i, Item::Row(r) if r.check == Some(true) && r.cmd == Some(Cmd::Switch(Switch::Dark, false)))));
    }

    #[test]
    fn placement_hits_and_keys() {
        let mon = RECT { left: 0, top: 0, right: 1000, bottom: 800 };
        let size = SIZE { cx: 250, cy: 300 };
        let at = |x, y, side, up| {
            let (p, f) = place(POINT { x, y }, size, side, up, mon);
            (p.x, p.y, f)
        };
        assert_eq!(at(100, 780, 0, true), (100, 480, false)); // above the pointer
        assert_eq!(at(100, 5, 0, false), (100, 5, false)); // below it
        assert_eq!(at(990, 100, 0, true), (750, 0, false)); // clamped into the monitor
        assert_eq!(at(700, 780, 224, true), (700 - 224, 480, true)); // no room for the submenu: left
        let m = app_items(false, "a", "A", Image::default(), false, &[], &Settings::default());
        assert_eq!(hit(&m, 10.0), None); // header
        assert_eq!(hit(&m, EDGE + 44.0 + 9.0 + 1.0), Some(2));
        assert_eq!(hit(&m, 1000.0), None);
        // Arrows move over the rows only, wrapping.
        assert_eq!((step(&m, None, 1), step(&m, Some(4), 1), step(&m, Some(2), -1), step(&m, None, -1)), (Some(2), Some(2), Some(4), Some(4)));
    }

    #[test]
    fn win8_toast_frame_is_the_body_with_18_percent_white() {
        // Measured on 8.1's toast (body #014e60, frame #306e7d): within a unit per channel.
        let c = toast_colors(Color::from_rgb_u8(0x01, 0x4e, 0x60));
        let near = |a: u8, b: u8| a.abs_diff(b) <= 1;
        assert!(near(c.border.red(), 0x30) && near(c.border.green(), 0x6e) && near(c.border.blue(), 0x7d));
        assert_eq!(c.bg, Color::from_rgb_u8(0x01, 0x4e, 0x60));
        assert_eq!(c.fg, Color::from_rgb_u8(255, 255, 255)); // white on a dark body
        // Its menus: #f0f0f0 with a #979797 border (opacity 1).
        assert_eq!(flat_colors(Color::from_rgb_u8(0, 0, 0)).border, Color::from_rgb_u8(0x97, 0x97, 0x97));
    }
}
