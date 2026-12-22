//! A folder of the bar opened as a panel (`folderOpen: "panel"`): a grid of its apps over its tile,
//! on the panels' look (folder.slint). A click on the folder opens or closes it; a pick starts the
//! app or brings its front-most window up, and closes it; Esc or a click elsewhere closes it. A
//! right click on an app asks for its menu (app.rs), which the panel waits for under it. The pointer
//! on an app with windows shows their previews beside the panel, as over its tile on the bar
//! (preview.rs `hover_panel`); a hover panel waits for those too.
//!
//! Same life as the charms bar (charms.rs): one `Layered` window made on open, dropped after its
//! fade out; it takes the focus (so Esc and `Msg::Deactivate` reach it). Nothing runs while closed.
//! Opened by resting the pointer on the folder (`folderHover`) it is a hover panel instead: it
//! leaves the focus where it was and closes once the pointer has left it and its tile a moment.
use crate::platform::{self, Layered, Msg};
use crate::popups::{menu, preview::Spot};
use crate::ui::{FolderApp, FolderUi};
use lumbak_core::settings::Position;
use slint::{Color, ComponentHandle, Image, ModelRc, VecModel};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;

/// folder.slint's measures (logical px).
const MARGIN: f32 = 8.0;
const PAD: f32 = 12.0;
const HEAD: f32 = 34.0;
const CELL_W: f32 = 82.0;
const CELL_H: f32 = 80.0;
/// The centre of a cell's icon, from the cell's top.
const ICON_Y: f32 = 29.0;
/// Columns at most.
const COLS: usize = 5;
/// How long a closed panel's window stays for its fade out.
const OUT: Duration = Duration::from_millis(200);
/// How long the pointer may be off a hover panel and its tile before it closes.
const LEAVE: Duration = Duration::from_millis(400);

/// One app of the folder: (app key, name, icon, its windows, front-most first: (hwnd, title)).
pub type Entry = (String, String, Image, Vec<(isize, String)>);

/// What input on the panel asks of app.rs.
pub enum Ask {
    /// An app picked: its key, its front-most window.
    Open(String, Option<isize>),
    /// A right click on an app: its menu.
    Menu(Entry),
    /// The pointer moved onto an app (its key, its windows, where it is), or off them.
    Hover(Option<(String, Vec<isize>, Spot)>),
}

/// Columns and rows for `n` apps: as square as it gets, `COLS` wide at most.
fn grid(n: usize) -> (usize, usize) {
    let n = n.max(1);
    let cols = ((n as f32).sqrt().ceil() as usize).clamp(1, COLS).max(n.min(3));
    (cols, n.div_ceil(cols))
}

/// The app of `n` under logical (x, y) of the window.
fn cell_at(n: usize, x: f32, y: f32) -> Option<usize> {
    let cols = grid(n).0;
    let (c, r) = (((x - MARGIN - PAD) / CELL_W).floor(), ((y - MARGIN - HEAD) / CELL_H).floor());
    if c < 0.0 || r < 0.0 || c as usize >= cols {
        return None;
    }
    Some(r as usize * cols + c as usize).filter(|&i| i < n)
}

/// The centre of app `i`'s icon, of `n`: logical px in the window.
fn icon_centre(n: usize, i: usize) -> (f32, f32) {
    let cols = grid(n).0;
    (MARGIN + PAD + ((i % cols) as f32 + 0.5) * CELL_W, MARGIN + HEAD + (i / cols) as f32 * CELL_H + ICON_Y)
}

/// The window (physical px): x, y, width, height, from the folder tile's `anchor` (its icon's
/// centre, beyond its far end: apps/dock.rs `tile_anchor`), kept on its monitor.
fn geometry(n: usize, anchor: POINT, at: &menu::At) -> (i32, i32, i32, i32) {
    let (cols, rows) = grid(n);
    let k = at.scale;
    let w = ((2.0 * (MARGIN + PAD) + cols as f32 * CELL_W) * k).round() as i32;
    let h = ((2.0 * MARGIN + HEAD + rows as f32 * CELL_H + PAD) * k).round() as i32;
    let (x, y) = match at.edge {
        Position::Left => (anchor.x, anchor.y - h / 2),
        Position::Right => (anchor.x - w, anchor.y - h / 2),
        Position::Top => (anchor.x - w / 2, anchor.y),
        Position::Bottom => (anchor.x - w / 2, anchor.y - h),
    };
    let m = at.mon;
    (x.clamp(m.left, (m.right - w).max(m.left)), y.clamp(m.top, (m.bottom - h).max(m.top)), w, h)
}

struct Open {
    ui: FolderUi,
    layer: Layered,
    id: String,
    apps: Vec<Entry>,
    picked: Rc<RefCell<Option<usize>>>,
    /// The app right-clicked.
    asked: Rc<Cell<Option<usize>>>,
    /// An app's menu is up over it (it has the focus, and may reach out of the panel): stay open.
    ctx: Rc<Cell<bool>>,
    /// The previews of one of its apps are up: a hover panel stays open.
    hold: Rc<Cell<bool>>,
    /// The app under the pointer.
    over: Option<usize>,
    /// `dock::Monitor::key` of its dock.
    dock: String,
    scale: f32,
    hz: u32,
    fresh: bool,
    /// Opened by hovering: watches the pointer (`left` once it has gone).
    _watch: Option<slint::Timer>,
    left: Rc<Cell<bool>>,
}

impl Open {
    /// Where app `i` is, for its previews.
    fn spot(&self, i: usize) -> Spot {
        let (POINT { x, y }, SIZE { cx, cy }) = (self.layer.pos, self.layer.size);
        let px = |v: f32| (v * self.scale).round() as i32;
        let (ix, iy) = icon_centre(self.apps.len(), i);
        let m = px(MARGIN);
        Spot { at: POINT { x: x + px(ix), y: y + px(iy) }, panel: RECT { left: x + m, top: y + m, right: x + cx - m, bottom: y + cy - m } }
    }
}

/// An app's icon in the panel (folder.slint draws it 1:1, centred on this box).
pub const ICON: f32 = 40.0;

#[derive(Default)]
pub struct FolderPanel {
    open: Option<Open>,
    dying: Option<(Open, Instant)>,
    /// The folder last closed and when: the press on its tile closes it (`close_popups`) before
    /// the click arrives, which must not open it again (as start.rs `closed`).
    closed: Option<(String, Instant)>,
}

impl FolderPanel {
    /// Folder `id` is open as a panel.
    pub fn is_open_for(&self, id: &str) -> bool {
        self.open.as_ref().is_some_and(|o| o.id == id)
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// The dock it's over, by its monitor's key.
    pub fn dock(&self) -> Option<&str> {
        self.open.as_ref().map(|o| o.dock.as_str())
    }

    /// The app under the pointer: its key.
    pub fn hovered(&self) -> Option<&str> {
        let o = self.open.as_ref()?;
        o.apps.get(o.over?).map(|e| e.0.as_str())
    }

    /// The previews of one of its apps are up (or not): a hover panel waits for them.
    pub fn hold(&self, on: bool) {
        if let Some(o) = &self.open {
            o.hold.set(on);
        }
    }

    /// Open folder `id` (named `title`, coloured `tint`: alpha 0 none) with `apps`, over its tile;
    /// `hover`: the pointer resting on it opened it.
    pub fn show(&mut self, id: &str, title: &str, tint: Color, apps: Vec<Entry>, anchor: POINT, at: &menu::At, es: bool, hover: bool) {
        self.close();
        self.dying = None;
        let (ui, win) = platform::create(|| FolderUi::new().unwrap());
        crate::ui::panel(&ui);
        ui.show().unwrap();
        let n = apps.len();
        ui.set_heading(title.into());
        ui.set_sub(match n {
            0 => (if es { "Vacía" } else { crate::lang::en("Empty") }).into(),
            1 => "1 app".into(),
            _ => format!("{n} apps").into(),
        });
        ui.set_cols(grid(n).0 as i32);
        ui.set_up(at.edge != Position::Top);
        ui.set_tint(tint);
        ui.set_tinted(tint.alpha() > 0);
        let model: Vec<FolderApp> = apps.iter().map(|(_, name, img, wins)| FolderApp { name: name.as_str().into(), img: img.clone(), open: !wins.is_empty() }).collect();
        ui.set_items(ModelRc::new(VecModel::from(model)));
        let picked: Rc<RefCell<Option<usize>>> = Default::default();
        let q = picked.clone();
        ui.on_pick(move |i| *q.borrow_mut() = usize::try_from(i).ok());
        let (asked, ctx): (Rc<Cell<Option<usize>>>, Rc<Cell<bool>>) = Default::default();
        let q = asked.clone();
        ui.on_ask_menu(move |i| q.set(usize::try_from(i).ok()));
        let (x, y, cx, cy) = geometry(n, anchor, at);
        let mut layer = Layered::new(win);
        layer.place(POINT { x, y }, SIZE { cx, cy }, at.scale);
        layer.show(true);
        let (left, hold): (Rc<Cell<bool>>, Rc<Cell<bool>>) = Default::default();
        let watch = if hover {
            // Kept while the pointer is on the panel or between it and the bar's edge (its tile).
            let m = at.mon;
            let keep = match at.edge {
                Position::Bottom => RECT { left: x, top: y, right: x + cx, bottom: m.bottom },
                Position::Top => RECT { left: x, top: m.top, right: x + cx, bottom: y + cy },
                Position::Left => RECT { left: m.left, top: y, right: x + cx, bottom: y + cy },
                Position::Right => RECT { left: x, top: y, right: m.right, bottom: y + cy },
            };
            let (flag, menu, previews, since) = (left.clone(), ctx.clone(), hold.clone(), Cell::new(None::<Instant>));
            let t = slint::Timer::default();
            t.start(slint::TimerMode::Repeated, Duration::from_millis(100), move || {
                let mut p = POINT::default();
                _ = unsafe { GetCursorPos(&mut p) };
                let inside = p.x >= keep.left && p.x < keep.right && p.y >= keep.top && p.y < keep.bottom;
                if inside || menu.get() || previews.get() {
                    return since.set(None);
                }
                let t0 = since.get().unwrap_or_else(Instant::now);
                since.set(Some(t0));
                if t0.elapsed() >= LEAVE && !flag.replace(true) {
                    lumbak_core::bus::emit(lumbak_core::bus::Event::Windows); // app.rs closes it: `gone`
                }
            });
            Some(t)
        } else {
            layer.take_focus();
            None
        };
        self.open = Some(Open { ui, layer, id: id.to_string(), apps, picked, asked, ctx, hold, over: None, dock: at.dock.clone(), scale: at.scale, hz: at.hz, fresh: true, _watch: watch, left });
    }

    /// The apps changed since it opened: their windows (one closed from its preview), icons that
    /// arrived (`Apps::icon`).
    pub fn sync(&mut self, apps: &mut crate::apps::Apps) {
        let Some(o) = &mut self.open else { return };
        for (i, e) in o.apps.iter_mut().enumerate() {
            let wins = apps.wins_of(&o.dock, &e.0);
            let mut changed = wins.is_empty() != e.3.is_empty();
            e.3 = wins;
            if e.2.size().width == 0 {
                e.2 = apps.icon_at(&e.0, (ICON * o.scale).round() as u32);
                changed |= e.2.size().width > 0;
            }
            if changed {
                let m = o.ui.get_items();
                if let Some(mut row) = slint::Model::row_data(&m, i) {
                    row.img = e.2.clone();
                    row.open = !e.3.is_empty();
                    slint::Model::set_row_data(&m, i, row);
                }
            }
        }
    }

    /// A hover panel the pointer has left: close it.
    pub fn gone(&mut self) {
        if self.open.as_ref().is_some_and(|o| o.left.get()) {
            self.close();
        }
    }

    /// Folder `id` closed just now (the press of this click closed it): don't open it again.
    pub fn just_closed(&mut self, id: &str) -> bool {
        self.closed.take().is_some_and(|(c, t)| c == id && t.elapsed() < Duration::from_millis(500))
    }

    pub fn close(&mut self) {
        if let Some(o) = self.open.take() {
            self.closed = Some((o.id.clone(), Instant::now()));
            o.ui.set_shown(false);
            o.layer.click_through();
            self.dying = Some((o, Instant::now()));
        }
    }

    pub fn owns(&self, h: HWND) -> bool {
        self.open.as_ref().is_some_and(|o| o.layer.hwnd == h)
    }

    /// Input on its window: what it asks of app.rs. A pick closes it.
    pub fn msg(&mut self, m: Msg) -> Option<Ask> {
        let o = self.open.as_mut()?;
        let mut close = matches!(m, Msg::Deactivate) && !o.ctx.get();
        // The menu has the focus and a click here doesn't take it: take it, so the menu closes.
        if matches!(m, Msg::Down(..)) && o.ctx.get() {
            o.layer.take_focus();
        }
        match m {
            Msg::Key(k) if k == VK_ESCAPE.0 as u32 => close = true,
            _ => o.layer.forward(m, o.scale),
        }
        let over = match m {
            Msg::Move(x, y) => cell_at(o.apps.len(), x as f32 / o.scale, y as f32 / o.scale),
            Msg::Leave => None,
            _ => o.over,
        };
        let moved = std::mem::replace(&mut o.over, over) != over;
        if let Some(e) = o.asked.take().and_then(|i| o.apps.get(i)) {
            o.ctx.set(true);
            return Some(Ask::Menu(e.clone()));
        }
        let picked = o.picked.borrow_mut().take().and_then(|i| o.apps.get(i)).map(|(app, _, _, wins)| Ask::Open(app.clone(), wins.first().map(|w| w.0)));
        if close || picked.is_some() {
            self.close();
            return picked;
        }
        moved.then(|| Ask::Hover(over.map(|i| (o.apps[i].0.clone(), o.apps[i].3.iter().map(|w| w.0).collect(), o.spot(i)))))
    }

    /// The app menu it asked for is gone: closed after a pick (it may have changed the folder) or a
    /// click elsewhere; by Esc or a click on the panel, it stays (as start.rs `menu_done`).
    pub fn menu_done(&mut self, picked: bool) {
        use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
        use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
        let Some(o) = self.open.as_ref().filter(|o| o.ctx.replace(false)) else { return };
        let mut p = POINT::default();
        _ = unsafe { GetCursorPos(&mut p) };
        let (x, y) = (p.x - o.layer.pos.x, p.y - o.layer.pos.y);
        let on_panel = x >= 0 && x < o.layer.size.cx && y >= 0 && y < o.layer.size.cy;
        let esc = unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) } != 0;
        if picked || !(on_panel || esc) {
            return self.close();
        }
        // A hover panel never had the focus: its timer closes it.
        if o._watch.is_none() {
            o.layer.take_focus();
            if unsafe { GetForegroundWindow() } != o.layer.hwnd {
                self.close();
            }
        }
    }

    pub fn frame(&mut self) {
        if let Some((d, since)) = &mut self.dying {
            d.layer.render();
            if since.elapsed() >= OUT {
                self.dying = None;
            }
        }
        let Some(o) = &mut self.open else { return };
        o.layer.render();
        if o.fresh {
            o.fresh = false;
            o.ui.set_shown(true);
        }
    }

    pub fn animating(&self) -> Option<u32> {
        self.open.as_ref().filter(|o| o.fresh || o.layer.win.has_active_animations()).map(|o| o.hz).or(self.dying.as_ref().map(|d| d.0.hz))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::RECT;

    #[test]
    fn grids_stay_square_and_narrow() {
        assert_eq!(grid(1), (1, 1));
        assert_eq!(grid(2), (2, 1));
        assert_eq!(grid(3), (3, 1));
        assert_eq!(grid(4), (3, 2));
        assert_eq!(grid(9), (3, 3));
        assert_eq!(grid(10), (4, 3));
        assert_eq!(grid(40), (5, 8));
    }

    #[test]
    fn the_app_under_the_pointer() {
        // Each icon's centre is in its own cell: 5 apps, 3 + 2.
        for i in 0..5 {
            let (x, y) = icon_centre(5, i);
            assert_eq!(cell_at(5, x, y), Some(i));
        }
        let (x, y) = icon_centre(5, 4);
        assert_eq!(cell_at(5, x + CELL_W, y), None); // the empty sixth cell
        assert_eq!(cell_at(5, x, y + CELL_H), None);
        assert_eq!(cell_at(5, x, MARGIN + 5.0), None); // the heading
        assert_eq!(cell_at(5, MARGIN + 2.0, y), None); // the side padding
        assert_eq!(cell_at(0, x, y), None);
    }

    #[test]
    fn above_a_bottom_bar_and_on_the_monitor() {
        let at = menu::At { dock: "main".into(), mon: RECT { left: 0, top: 0, right: 1920, bottom: 1080 }, scale: 1.0, hz: 60, up: true, edge: Position::Bottom };
        let (x, y, w, h) = geometry(4, POINT { x: 960, y: 1000 }, &at);
        assert_eq!((x + w / 2, y + h), (960, 1000));
        let (x, ..) = geometry(4, POINT { x: 5, y: 1000 }, &at);
        assert_eq!(x, 0);
    }
}
