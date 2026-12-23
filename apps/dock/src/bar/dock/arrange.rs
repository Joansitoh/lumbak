//! Arranging the bar on the bar itself: a dock's side of it (the mode, the changes it saves and the
//! hooks that end it are bar/arrange.rs'; app.rs starts and ends it on every dock).
//!
//! Each bubble has one grip in its padding. Drag a member by its content, or use the grip
//! to move the entire group. Inline dock and tray widgets have their own grips.
//! Drag a bubble to reorder the bubbles; a widget to reorder it within its card / the bar / the
//! tray, onto another card or part of the bar (they share it), or into a gap between bubbles (a
//! bubble of its own). A widget alone in its card moves with its card, and can join others the same
//! way. Windows' tray icons taken out onto the bar (volume, network, battery) are widgets here;
//! dropped onto the tray they go back in it (bar/arrange.rs `Dest::Tray`). The icons in the tray
//! have no grip: "Mover a la barra" in their menu takes one out. On a spread-out bar the main bar goes to whichever of its three places (left edge, centre,
//! right edge: `align`) is nearest to where it's held; the other bubbles stay put. Meanwhile the
//! pointer only arranges: no popovers, clicks, magnifier or previews.
//!
//! The drop is decided on a snapshot of the layout taken when the drag starts, so nothing under
//! the pointer moves while it decides. Reorders (bubbles, a widget among its neighbours, the main
//! bar's place) show live: the bar is laid out as if dropped (`wl` / `saved_order` / `main_at`
//! stand in for the saved ones, kept in `Arr::real`), the neighbours glide aside, and what's held
//! follows the pointer as a ghost while its place shows dimmed. A widget headed elsewhere lights
//! its target instead and a line shows where it lands. A drop saves one `Change`
//! (`settings::update`, like the widget menu's group edits); the preview it showed is exactly what
//! the saved settings lay out, so nothing jumps when they come back as `Event::Settings`.
//!
//! Preview (the pill beside Done, held; or Ctrl, held) shows the bar as it will be: no grips nor
//! room for them, no outlines; a drag in progress ends, none starts.
//!
//! Down a vertical bar it works the same in the bar's axes (along it, across it: the dock's own
//! layout), arrange.slint turning each piece; the pills stand upright beside the bar, one over the
//! other.
use super::*;
use crate::bar::arrange::{Change, Dest, Pos};
use crate::platform::{Msg, set_cursor};
use crate::ui::{AItem, ArrState};
use crate::widgets::card_key;
use lumbak_core::settings as cfg;
use slint::SharedString;
use windows::Win32::UI::WindowsAndMessaging::{IDC_HAND, IDC_SIZEALL};

/// Px the pointer travels before a press becomes a drag (tiles.rs: the same).
const DRAG_AFTER: f32 = 6.0;
/// The pills (Done, Preview): height (arrange.slint), how far off the bar, between them.
const DONE_H: f32 = 28.0;
const DONE_GAP: f32 = 8.0;
const PILL_GAP: f32 = 4.0;

/// A pill's box in the bar's axes: (along, across, length along, depth across).
type Pill = (f32, f32, f32, f32);

/// Logical (x along, y across) is on pill `p`, or within `pad` of it.
fn on_pill(p: Pill, px: f32, py: f32, pad: f32) -> bool {
    px >= p.0 - pad && px < p.0 + p.2 + pad && py >= p.1 - pad && py < p.1 + p.3 + pad
}

fn toolbar_left(center: f32, width: f32, screen: f32) -> f32 {
    (center - width / 2.0).round().clamp(8.0, (screen - width - 8.0).max(8.0))
}

#[test]
fn toolbar_stays_inside_the_monitor() {
    assert_eq!(toolbar_left(24.0, 256.0, 800.0), 8.0);
    assert_eq!(toolbar_left(400.0, 256.0, 800.0), 272.0);
    assert_eq!(toolbar_left(780.0, 256.0, 800.0), 536.0);
}

#[test]
fn start_accepts_drops_before_the_button_and_keeps_app_drops_separate() {
    let widget = |place, rank| WLay { place, rank, card: format!("w:{rank}"), w: 40.0, edge: false };
    let snap = Snap {
        bubbles: vec![("main".into(), 100.0, 400.0)],
        zones: vec![(Target::BeforeStart, 100.0, 60.0, 0.0), (Target::Row, 100.0, 400.0, 16.0)],
        wl: vec![widget(Place::Dock, 0)],
        wbox: vec![(400.0, 40.0)],
        full: false, spread: false, side: 0,
    };
    let mut d = Drag { grab: Grab::Widget(0), carry: Some(0), x0: 420.0, bx: 400.0, bw: 40.0, x: 420.0, to: None, snap };
    assert_eq!(Dock::land_at(&d, 120.0, 600.0), Some(Land::Into(Target::BeforeStart, 0)));
    assert_eq!(Dock::land_at(&d, 220.0, 600.0), None);
    assert_eq!(Dock::land_at(&d, 90.0, 600.0), Some(Land::Gap(0)));
    d.snap.full = true;
    d.snap.bubbles.clear();
    d.snap.wl.push(widget(Place::BeforeStart, 1));
    d.snap.wbox.push((110.0, 40.0));
    assert_eq!(Dock::land_at(&d, 115.0, 600.0), Some(Land::Into(Target::BeforeStart, 0)));
    assert_eq!(Dock::land_at(&d, 148.0, 600.0), Some(Land::Into(Target::BeforeStart, 1)));
    d.snap.wl[0].place = Place::BeforeStart;
    assert_eq!(Dock::land_at(&d, 220.0, 600.0), Some(Land::Into(Target::Row, 0)));
}
/// Dragged this far off the bar, the drop changes nothing (a way to let go).
const AWAY: f32 = 70.0;

/// What the bar did while arranging, for app.rs.
pub enum Arranged {
    /// Done: the pill, or a press on nothing that moves.
    Done,
    /// A drop: save it.
    Save(Change),
}

#[derive(Clone, PartialEq, Debug)]
enum Grab {
    /// A bubble by its `bubbleOrder` key ("main", "start", "tray", "w:<id>", "g:<group>").
    Bubble(String),
    /// A widget (registry slot) sharing its card, or in the bar, or by the tray.
    Widget(usize),
}

impl Grab {
    fn is_main(&self) -> bool {
        matches!(self, Grab::Bubble(k) if k == "main")
    }
}

/// Where a widget can go.
#[derive(Clone, PartialEq, Debug)]
enum Target {
    /// A widget card (its key).
    Card(String),
    /// Just before the Start button, including in its own bubble.
    BeforeStart,
    /// Inside the bar after the apps (attached / full width: includes bubble widgets).
    Row,
    /// Next to the tray.
    Tray,
}

/// Where a drop lands.
#[derive(Clone, PartialEq, Debug)]
enum Land {
    /// Between bubbles, before the j-th (of the others, for a dragged bubble).
    Gap(usize),
    /// Into a target, before its j-th widget (the dragged one left out).
    Into(Target, usize),
    /// A spread-out bar's main bar: at the left edge, the centre or the right edge (-1, 0, 1).
    Side(i32),
}

/// The layout when the drag started.
struct Snap {
    /// The bubbles in the order drawn: key, x, width.
    bubbles: Vec<(String, f32, f32)>,
    /// Where widgets go: target, x, width, and the band at each end that is the gap beside it.
    /// The tray first: in the bar's row it lies inside the main bubble.
    zones: Vec<(Target, f32, f32, f32)>,
    wl: Vec<WLay>,
    /// Each widget's box (x, width; 0: not shown).
    wbox: Vec<(f32, f32)>,
    /// Attached / full width: one bar, no bubbles to make or reorder.
    full: bool,
    /// Spread out, and where its main bar is (`Dock::main_at`).
    spread: bool,
    side: i32,
}

struct Drag {
    grab: Grab,
    /// The widget it carries: a widget, or a card holding just one (it can join others).
    carry: Option<usize>,
    x0: f32,
    /// The grabbed thing's box at the start.
    bx: f32,
    bw: f32,
    /// The pointer now.
    x: f32,
    to: Option<Land>,
    snap: Snap,
}

/// The layout as saved while a live preview stands in for it.
#[derive(Clone)]
struct Real {
    wl: Vec<WLay>,
    order: Vec<String>,
    side: i32,
}

pub(super) struct Arr {
    /// Widget ids, registry order (`wl`'s).
    ids: Vec<String>,
    anim: bool,
    /// A press not yet a drag: what, where.
    press: Option<(Grab, f32, f32)>,
    drag: Option<Drag>,
    hot: Option<Grab>,
    done_hot: bool,
    done_down: bool,
    /// The Preview pill under the pointer / held down; Ctrl held (bar/arrange.rs).
    prev_hot: bool,
    prev_down: bool,
    ctrl: bool,
    real: Option<Real>,
    label: SharedString,
    done_w: f32,
    done_fg: Color,
    prev_label: SharedString,
    prev_w: f32,
    bubs: Rc<VecModel<AItem>>,
    wids: Rc<VecModel<AItem>>,
}

impl Arr {
    /// Previewing: the bar as it will be.
    fn peek(&self) -> bool {
        self.prev_down || self.ctrl
    }
}

/// Which target widget `l` is in.
fn home(l: &WLay, full: bool) -> Target {
    match l.place {
        Place::BeforeStart => Target::BeforeStart,
        Place::Tray => Target::Tray,
        Place::Bubble if !full => Target::Card(l.card.clone()),
        _ => Target::Row,
    }
}

/// The widgets in target `t` in their order, `skip` left out.
fn peers(s: &Snap, t: &Target, skip: Option<usize>) -> Vec<usize> {
    let mut v: Vec<usize> = (0..s.wl.len()).filter(|&i| Some(i) != skip && s.wbox[i].1 > 0.0 && home(&s.wl[i], s.full) == *t).collect();
    v.sort_by_key(|&i| s.wl[i].rank);
    v
}

/// The bar laid out from settings `s` (a drop applied to them): each widget's place, card and rank
/// as the registry will report them once `s` is saved; widths as they are.
fn preview(real: &[WLay], ids: &[String], s: &Settings) -> Vec<WLay> {
    real.iter()
        .enumerate()
        .map(|(i, l)| match ids.get(i).and_then(|id| s.widgets.iter().position(|w| w.id == *id)) {
            Some(r) => WLay { place: s.widgets[r].place, card: card_key(&s.widgets[r]), w: l.w, rank: r, edge: l.edge },
            None => l.clone(),
        })
        .collect()
}

/// Where the line for a new bubble goes: in gap j between the bubbles (`px` within a wide one,
/// such as the space beside a spread-out bar's middle).
fn gap_x(b: &[(String, f32, f32)], j: usize, px: f32) -> f32 {
    match (j.checked_sub(1).and_then(|i| b.get(i)), b.get(j)) {
        (Some(l), Some(r)) => {
            let (a, z) = (l.1 + l.2, r.1);
            if z - a > 4.0 * BUBBLE_GAP { px.clamp(a + BUBBLE_GAP / 2.0, z - BUBBLE_GAP / 2.0) } else { (a + z) / 2.0 }
        }
        (Some(l), None) => l.1 + l.2 + BUBBLE_GAP / 2.0,
        (None, Some(r)) => r.1 - BUBBLE_GAP / 2.0,
        (None, None) => px,
    }
}

impl Dock {
    /// Start arranging (`Some`: the widgets' ids, registry order; again: new ids) or end it.
    /// `es`: the pills' language.
    pub fn set_arranging(&mut self, ids: Option<Vec<String>>, es: bool) {
        let Some(ids) = ids else {
            let Some(mut a) = self.arr.take() else { return };
            a.drag = None;
            if let Some(r) = a.real.take() {
                self.put_back(r);
            }
            self.grip_room = 0.0;
            self.relayout();
            set_cursor(None);
            // Fades out as it is.
            self.ui.set_arr(ArrState { on: false, held: -1, ghost_on: false, caret_on: false, target_on: false, done_hot: false, prev_hot: false, ..self.ui.get_arr() });
            self.moving = true;
            return;
        };
        if let Some(a) = &mut self.arr {
            a.ids = ids;
            return;
        }
        // Whatever the pointer was doing ends here.
        self.layer.forward(Msg::Leave, self.mon.scale);
        self.ts.release(None);
        (self.pointer, self.hovered, self.whov, self.tray_in, self.no_label, self.sd_hot) = (None, None, None, false, false, false);
        self.ui.set_whot(-1);
        self.ui.set_sd_hot(false);
        let pill_w = |s: &SharedString| (crate::widgets::text_w(s, 13.0, 600) + 46.0).ceil();
        let label: SharedString = if es { "Listo" } else { crate::lang::en("Done") }.into();
        let mut prev_label: SharedString = if es { "Mantén para previsualizar" } else { crate::lang::en("Hold to preview") }.into();
        // Beside a vertical bar the pills have the room its window keeps beside it (`LABEL_ROOM_V`).
        if self.vert && pill_w(&prev_label) > self.win_h - self.bar_h - self.gap - DONE_GAP - 4.0 {
            prev_label = if es { "Vista previa" } else { crate::lang::en("Preview") }.into();
        }
        let (done_w, prev_w) = (pill_w(&label), pill_w(&prev_label));
        let c = self.ui.get_accent();
        let light = crate::ui::dark_on(c.red(), c.green(), c.blue());
        let done_fg = if light { Color::from_rgb_u8(0x15, 0x17, 0x1c) } else { Color::from_rgb_u8(255, 255, 255) };
        let (bubs, wids) = (Rc::new(VecModel::default()), Rc::new(VecModel::default()));
        self.ui.set_arr_bubbles(bubs.clone().into());
        self.ui.set_arr_widgets(wids.clone().into());
        self.arr = Some(Arr {
            ids,
            anim: crate::bar::arrange::animations(),
            press: None,
            drag: None,
            hot: None,
            done_hot: false,
            done_down: false,
            prev_hot: false,
            prev_down: false,
            ctrl: false,
            real: None,
            label,
            done_w,
            done_fg,
            prev_label,
            prev_w,
            bubs,
            wids,
        });
        self.set_room(true); // the widgets make room for their grips
        self.moving = true;
        self.arr_sync();
    }

    /// Ctrl held or not (bar/arrange.rs' hook, every dock): held, it previews like the pill.
    pub fn arrange_ctrl(&mut self, on: bool) {
        let Some(mut a) = self.arr.take() else { return };
        let changed = a.ctrl != on;
        if changed {
            a.ctrl = on;
            self.arr_peek(&mut a);
        }
        self.arr = Some(a);
        if changed {
            self.arr_sync();
        }
    }

    /// The saved layout back in place of a preview.
    fn put_back(&mut self, r: Real) {
        (self.wl, self.saved_order, self.main_at) = (r.wl, r.order, r.side);
    }

    /// Room for the widgets' grips in the layout (dock.rs `GRIP_ROOM`), or none (previewing, done).
    fn set_room(&mut self, on: bool) {
        let r = if on { GRIP_ROOM } else { 0.0 };
        if r != self.grip_room {
            self.grip_room = r;
            self.relayout();
        }
    }

    /// Previewing or not, from the pill and Ctrl: on, a drag ends (what it showed goes back) and
    /// the grips' room goes; off, it comes back.
    fn arr_peek(&mut self, a: &mut Arr) {
        let on = a.peek();
        if on && (a.drag.is_some() || a.press.is_some() || a.hot.is_some()) {
            if a.drag.take().is_some() {
                self.arr_show(a, None);
            }
            (a.press, a.hot) = (None, None);
            set_cursor(if a.done_hot || a.prev_hot { Some(IDC_HAND) } else { None });
        }
        self.set_room(!on);
    }

    /// The settings changed under a drag (Settings saved something): it ends, nothing dropped.
    /// `configure` lays out what came.
    pub(super) fn arr_cancel(&mut self) {
        let Some(a) = &mut self.arr else { return };
        (a.drag, a.press) = (None, None);
        if let Some(r) = a.real.take() {
            self.put_back(r);
        }
    }

    /// The registry's layout changed (a widget's width) while a preview stands in for it: keep the
    /// new one as the saved one, preview on top of it. True: handled.
    pub(super) fn arr_widgets(&mut self, wl: &[WLay]) -> bool {
        let Some(mut a) = self.arr.take() else { return false };
        let stood_in = a.real.is_some();
        if let Some(r) = &mut a.real {
            r.wl = wl.to_vec();
        }
        if stood_in {
            let c = a.drag.as_ref().and_then(|d| self.arr_change(&a, d));
            self.arr_show(&mut a, c.as_ref());
        }
        self.arr = Some(a);
        stood_in
    }

    /// Pointer input while arranging (instead of `on_msg`'s).
    pub(super) fn arrange_msg(&mut self, m: Msg) -> Option<Action> {
        let mut a = self.arr.take()?;
        let out = self.arr_input(&mut a, m);
        self.arr = Some(a);
        self.arr_sync();
        out
    }

    fn arr_input(&mut self, a: &mut Arr, m: Msg) -> Option<Action> {
        let k = self.mon.scale;
        // Window px to the bar's axes (along it, across it), as `on_msg`.
        let vert = self.vert;
        let at = |x: i32, y: i32| if vert { (y as f32 / k, x as f32 / k) } else { (x as f32 / k, y as f32 / k) };
        match m {
            Msg::Move(x, y) => {
                let (px, py) = at(x, y);
                if a.drag.is_none()
                    && let Some((g, x0, y0)) = a.press.clone()
                    && (px - x0).abs().max((py - y0).abs()) >= DRAG_AFTER
                {
                    a.drag = self.arr_begin(&g, x0);
                    a.hot = None;
                    set_cursor(Some(IDC_SIZEALL));
                }
                if let Some(mut d) = a.drag.take() {
                    d.x = px;
                    let to = self.arr_land(&d, px, py);
                    if to != d.to {
                        d.to = to;
                        let c = self.arr_change(a, &d);
                        self.arr_show(a, c.as_ref());
                    }
                    a.drag = Some(d);
                    self.moving = true;
                    return None;
                }
                if a.press.is_some() {
                    return None; // pressed, not yet a drag: keep what's lit
                }
                let done = self.arr_on_done(a, px, py);
                let prev = !done && self.arr_on_prev(a, px, py);
                // Previewing: nothing to pick up.
                let hot = if done || prev || a.peek() { None } else { self.arr_grab_at(px, py) };
                if done != a.done_hot || prev != a.prev_hot || hot.is_some() != a.hot.is_some() {
                    set_cursor(if done || prev { Some(IDC_HAND) } else if hot.is_some() { Some(IDC_SIZEALL) } else { None });
                }
                (a.done_hot, a.prev_hot, a.hot) = (done, prev, hot);
            }
            // With the button down the window keeps the pointer (platform: SetCapture).
            Msg::Leave if a.drag.is_none() => {
                if a.hot.is_some() || a.done_hot || a.prev_hot {
                    set_cursor(None);
                }
                (a.hot, a.done_hot, a.prev_hot, a.done_down, a.press) = (None, false, false, false, None);
                if std::mem::take(&mut a.prev_down) {
                    self.arr_peek(a);
                }
            }
            Msg::Down(b, x, y) => {
                let (px, py) = at(x, y);
                // A drag whose button-up went elsewhere: let it go.
                if a.drag.take().is_some() {
                    self.arr_show(a, None);
                }
                a.press = None;
                if b != Button::Left {
                    return None;
                }
                if self.arr_on_done(a, px, py) {
                    a.done_down = true;
                    return None;
                }
                // Preview: while it's held.
                if self.arr_on_prev(a, px, py) {
                    a.prev_down = true;
                    self.arr_peek(a);
                    return None;
                }
                // The toolbar's padding and gutter are not a click outside to finish.
                let [d, p] = self.pills(a);
                let (al, ac) = (d.0.min(p.0), d.1.min(p.1));
                let all = (al, ac, (d.0 + d.2).max(p.0 + p.2) - al, (d.1 + d.3).max(p.1 + p.3) - ac);
                if on_pill(all, px, py, 4.0) {
                    return None;
                }
                if a.peek() {
                    return None; // previewing with Ctrl: nothing to pick up
                }
                match self.arr_grab_at(px, py) {
                    Some(g) => a.press = Some((g, px, py)),
                    None => return Some(Action::Arrange(Arranged::Done)),
                }
            }
            Msg::Up(Button::Left, x, y) => {
                let (px, py) = at(x, y);
                a.press = None;
                if std::mem::take(&mut a.prev_down) {
                    self.arr_peek(a);
                    return None;
                }
                if let Some(mut d) = a.drag.take() {
                    self.moving = true;
                    // The release can arrive beyond the last move, including outside the bar.
                    let to = self.arr_land(&d, px, py);
                    if to != d.to {
                        d.to = to;
                        let change = self.arr_change(a, &d);
                        self.arr_show(a, change.as_ref());
                    }
                    let c = self.arr_change(a, &d);
                    a.hot = self.arr_grab_at(px, py);
                    set_cursor(a.hot.as_ref().map(|_| IDC_SIZEALL));
                    return match c {
                        // What the preview shows (if any) is what the saved settings lay out.
                        Some(c) => {
                            a.real = None;
                            Some(Action::Arrange(Arranged::Save(c)))
                        }
                        None => {
                            self.arr_show(a, None);
                            None
                        }
                    };
                }
                if std::mem::take(&mut a.done_down) && self.arr_on_done(a, px, py) {
                    return Some(Action::Arrange(Arranged::Done));
                }
            }
            // The bar's menu (its item reads "Done arranging" meanwhile), wherever it's clicked.
            Msg::Up(Button::Right, ..) if a.drag.is_none() => return Some(Action::Menu(MenuAt::Bar)),
            _ => {}
        }
        None
    }

    /// The bubble order key of segment `s`.
    fn seg_key(&self, s: Seg) -> Option<String> {
        match s {
            Seg::Main => Some("main".into()),
            Seg::Start => Some("start".into()),
            Seg::Tray => Some("tray".into()),
            Seg::Card(n) => self.cards.get(n).cloned(),
        }
    }

    /// Widget `i` is alone in its bubble card: that card's key (its card's grip moves it).
    fn lone(&self, i: usize) -> Option<String> {
        let l = self.wl.get(i)?;
        let alone = self.shape != Shape::Full && l.place == Place::Bubble && self.wl.iter().filter(|x| x.w > 0.0 && x.place == Place::Bubble && x.card == l.card).count() == 1;
        alone.then(|| l.card.clone())
    }

    /// What a press at logical (x, y) would pick up (a widget's grip is inside its box).
    fn arr_grab_at(&self, px: f32, py: f32) -> Option<Grab> {
        if py < self.bar_y || py >= self.bar_y + self.bar_h {
            return None;
        }
        if let Some(i) = self.widget_at(px, py) {
            return Some(match self.lone(i) {
                Some(key) => Grab::Bubble(key),
                None => Grab::Widget(i),
            });
        }
        if self.shape == Shape::Full {
            return None;
        }
        self.target.iter().find(|p| px >= p.x && px < p.x + p.w).and_then(|p| self.seg_key(p.seg)).map(Grab::Bubble)
    }

    /// The pills, Done then Preview (Windows puts the main button first), each as (along, across,
    /// length, depth) in the bar's axes: off a horizontal bar side by side, the pair centred on the
    /// bubbles; beside a vertical one upright, one over the other, as wide as the wider of them.
    fn pills(&self, a: &Arr) -> [Pill; 2] {
        let mid = (self.group.0 + self.group.1) / 2.0;
        if self.vert {
            let w = a.done_w.max(a.prev_w);
            let y = toolbar_left(mid, 2.0 * DONE_H + PILL_GAP, self.win_w);
            let x = if self.top { self.bar_y + self.bar_h + DONE_GAP } else { self.bar_y - DONE_GAP - w };
            return [(y, x, DONE_H, w), (y + DONE_H + PILL_GAP, x, DONE_H, w)];
        }
        let x = toolbar_left(mid, a.done_w + PILL_GAP + a.prev_w, self.win_w);
        let y = if self.top { self.bar_y + self.bar_h + DONE_GAP } else { self.bar_y - DONE_GAP - DONE_H };
        [(x, y, a.done_w, DONE_H), (x + a.done_w + PILL_GAP, y, a.prev_w, DONE_H)]
    }

    fn arr_on_done(&self, a: &Arr, px: f32, py: f32) -> bool {
        on_pill(self.pills(a)[0], px, py, 0.0)
    }

    fn arr_on_prev(&self, a: &Arr, px: f32, py: f32) -> bool {
        on_pill(self.pills(a)[1], px, py, 0.0)
    }

    /// The layout as it is now, for a drag.
    fn arr_snap(&self) -> Snap {
        let full = self.shape == Shape::Full;
        let bubbles: Vec<(String, f32, f32)> = if full { Vec::new() } else { self.target.iter().filter_map(|p| Some((self.seg_key(p.seg)?, p.x, p.w))).collect() };
        let edge = |w: f32| (w / 4.0).min(16.0);
        let mut zones = Vec::new();
        // Start itself accepts the first drop, even with no widgets on its left. Give this
        // zone priority over the enclosing row, keeping gaps outside the bubble available.
        if self.tiles.row_count() > 0 {
            let start = self.ui.get_start_x();
            let left = if full {
                self.bar_x
            } else if self.start_split() {
                start - (self.seg_w[0] - self.tile) - self.pad
            } else {
                start - self.before_w - self.pad
            };
            zones.push((Target::BeforeStart, left, start + self.tile - left, 0.0));
        }
        let tray_end = self.wl.iter().zip(&self.wbox).filter(|(l, b)| l.place == Place::Tray && b.1 > 0.0).map(|(_, b)| b.0 + b.1).fold(self.tray_x + self.tray_w, f32::max);
        if self.tray_split {
            if let Some(b) = bubbles.iter().find(|b| b.0 == "tray") {
                zones.push((Target::Tray, b.1, b.2, edge(b.2)));
            }
        } else if tray_end > self.tray_x {
            let x0 = self.tray_x - TRAY_GAP / 2.0;
            zones.push((Target::Tray, x0, tray_end + TRAY_WPAD - x0, 0.0));
        }
        for (key, x, w) in &bubbles {
            let t = match key.as_str() {
                "main" => Target::Row,
                "start" | "tray" => continue,
                _ => Target::Card(key.clone()),
            };
            zones.push((t, *x, *w, edge(*w)));
        }
        if full {
            zones.push((Target::Row, self.bar_x, self.bar_w, 0.0));
        }
        if self.apart {
            zones.retain(|z| matches!(z.0, Target::Card(_))); // in Islands nothing goes inside the bar
        }
        Snap { bubbles, zones, wl: self.wl.clone(), wbox: self.wbox.iter().map(|b| (b.0, b.1)).collect(), full, spread: self.shape == Shape::Spread, side: self.main_at }
    }

    /// A press on `g` at `x0` became a drag.
    fn arr_begin(&self, g: &Grab, x0: f32) -> Option<Drag> {
        let snap = self.arr_snap();
        let (carry, bx, bw) = match g {
            Grab::Widget(i) => {
                let b = *snap.wbox.get(*i)?;
                (Some(*i), b.0, b.1)
            }
            Grab::Bubble(key) => {
                let &(_, x, w) = snap.bubbles.iter().find(|b| b.0 == *key)?;
                let mut inside = (0..snap.wl.len()).filter(|&i| snap.wbox[i].1 > 0.0 && snap.wl[i].place == Place::Bubble && snap.wl[i].card == *key);
                let carry = match (inside.next(), inside.next()) {
                    (Some(i), None) => Some(i),
                    _ => None,
                };
                (carry, x, w)
            }
        };
        Some(Drag { grab: g.clone(), carry, x0, bx, bw, x: x0, to: None, snap })
    }

    /// Where the drag would land with the pointer at (x, y) (None: nowhere / where it was).
    fn arr_land(&self, d: &Drag, px: f32, py: f32) -> Option<Land> {
        if py < self.bar_y - AWAY || py > self.bar_y + self.bar_h + AWAY {
            return None;
        }
        Self::land_at(d, px, self.win_w)
    }

    fn land_at(d: &Drag, px: f32, win_w: f32) -> Option<Land> {
        let s = &d.snap;
        // A spread-out bar's main bar: the place (`place` with each `side`) nearest to where its
        // middle is held. The order stays, so the other bubbles keep their edges.
        if s.spread && d.grab.is_main() {
            let items: Vec<(Seg, f32)> = s.bubbles.iter().enumerate().map(|(n, b)| (if b.0 == "main" { Seg::Main } else { Seg::Card(n) }, b.2)).collect();
            let held = d.bx + d.bw / 2.0 + px - d.x0;
            let off = |side: i32| place(win_w, Shape::Spread, side, &items).into_iter().find(|p| p.seg == Seg::Main).map_or(f32::MAX, |m| (m.x + m.w / 2.0 - held).abs());
            let side = [0, -1, 1].into_iter().map(|v| (v, off(v))).min_by(|p, q| p.1.total_cmp(&q.1)).map_or(s.side, |v| v.0);
            return (side != s.side).then_some(Land::Side(side));
        }
        let own = d.carry.map(|i| home(&s.wl[i], s.full));
        let index = |t: &Target| peers(s, t, d.carry).iter().filter(|&&i| s.wbox[i].0 + s.wbox[i].1 / 2.0 < px).count();
        // The first zone under the pointer (the in-row tray before the bar around it).
        let hit = s.zones.iter().find(|z| px >= z.1 && px < z.1 + z.2);
        if let (Grab::Widget(i), Some(z)) = (&d.grab, hit)
            && Some(&z.0) == own.as_ref()
        {
            // Among its neighbours; where it is: nothing.
            let j = index(&z.0);
            let was = peers(s, &z.0, Some(*i)).iter().filter(|&&p| s.wl[p].rank < s.wl[*i].rank).count();
            return (j != was).then(|| Land::Into(z.0.clone(), j));
        }
        // Onto another card, the bar or the tray (away from their ends, which are the gaps beside them).
        if d.carry.is_some()
            && let Some(z) = hit
            && Some(&z.0) != own.as_ref()
            && px >= z.1 + z.3
            && px < z.1 + z.2 - z.3
        {
            return Some(Land::Into(z.0.clone(), index(&z.0)));
        }
        if s.bubbles.is_empty() {
            return None; // one bar: no bubble to make
        }
        let skip = match &d.grab {
            Grab::Bubble(k) => Some(k.as_str()),
            Grab::Widget(_) => None,
        };
        let j = s.bubbles.iter().filter(|b| Some(b.0.as_str()) != skip && b.1 + b.2 / 2.0 < px).count();
        // A bubble back in its own place: nothing.
        let was = skip.and_then(|k| s.bubbles.iter().position(|b| b.0 == k));
        (was != Some(j)).then_some(Land::Gap(j))
    }

    /// What dropping `d` now saves (None: nothing changes).
    fn arr_change(&self, a: &Arr, d: &Drag) -> Option<Change> {
        let s = &d.snap;
        let id = |i: usize| a.ids.get(i).cloned();
        let keys = |skip: &str| -> Vec<String> { s.bubbles.iter().map(|b| b.0.clone()).filter(|b| b != skip).collect() };
        match (d.to.as_ref()?, &d.grab) {
            (Land::Side(v), _) => Some(Change::Align(
                match *v {
                    -1 => "left",
                    1 => "right",
                    _ => "center",
                }
                .into(),
            )),
            (Land::Gap(j), Grab::Bubble(key)) => {
                let mut o = keys(key.as_str());
                o.insert((*j).min(o.len()), key.clone());
                Some(Change::Order(o))
            }
            (Land::Gap(j), Grab::Widget(i)) => {
                let id = id(*i)?;
                let key = format!("w:{id}");
                let mut o = keys(key.as_str());
                o.insert((*j).min(o.len()), key);
                Some(Change::Widget { id, to: Dest::Own(o), at: Pos::End })
            }
            (Land::Into(t, j), _) => {
                let i = d.carry?;
                let p = peers(s, t, Some(i));
                let at = match (p.get(*j), p.last()) {
                    (Some(&n), _) => Pos::Before(id(n)?),
                    (None, Some(&n)) => Pos::After(id(n)?),
                    (None, None) => Pos::End,
                };
                let to = if home(&s.wl[i], s.full) == *t {
                    Dest::Here
                } else {
                    match t {
                        Target::Card(k) => Dest::Card(k.clone()),
                        Target::BeforeStart => Dest::BeforeStart,
                        Target::Row => Dest::Dock,
                        Target::Tray => Dest::Tray,
                    }
                };
                Some(Change::Widget { id: id(i)?, to, at })
            }
        }
    }

    /// Lay the bar out as if `c` were dropped when it's a reorder (live), else as saved.
    fn arr_show(&mut self, a: &mut Arr, c: Option<&Change>) {
        match c.filter(|c| matches!(c, Change::Order(_) | Change::Align(_) | Change::Widget { to: Dest::Here, .. })) {
            Some(c) => {
                let real = a.real.get_or_insert_with(|| Real { wl: self.wl.clone(), order: self.saved_order.clone(), side: self.main_at }).clone();
                let mut s = (*cfg::get()).clone();
                c.apply(&mut s);
                let s = laid_out(&s).into_owned();
                self.wl = preview(&real.wl, &a.ids, &s);
                self.main_at = main_side(&s.align);
                self.saved_order = s.bubble_order;
            }
            None => {
                let Some(r) = a.real.take() else { return };
                self.put_back(r);
            }
        }
        self.relayout();
    }

    /// The overlay's models and state from where things are now (each input and each frame).
    pub(super) fn arr_sync(&mut self) {
        let Some(a) = &self.arr else { return };
        let full = self.shape == Shape::Full;
        let drag = a.drag.as_ref();
        let state = |held: bool, hot: bool| if held { 2 } else if hot && drag.is_none() { 1 } else { 0 };
        // Bubbles as drawn (dock.slint's glass: the bubbles model).
        let bubs: Vec<AItem> = if full {
            Vec::new()
        } else {
            self.placed
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let key = self.seg_key(p.seg).map(Grab::Bubble);
                    let held = key.is_some() && drag.is_some_and(|d| Some(&d.grab) == key.as_ref());
                    let hot = key.is_some() && a.hot == key;
                    let (x, w) = self.bubbles.row_data(i).map_or((p.x, p.w), |b| (b.x - b.gl, b.w + b.gl + b.gr));
                    AItem { x, w, kind: 0, look: state(held, hot), ..Default::default() }
                })
                .collect()
        };
        let wids: Vec<AItem> = (0..self.wl.len())
            .map(|i| {
                let (x, w) = if i < self.wbox.len() { self.wx(i) } else { (0.0, 0.0) };
                let card = !full && self.wl[i].place == Place::Bubble;
                let kind = if w <= 0.0 || self.lone(i).is_some() { 2 } else if card { 3 } else { 1 };
                let held = drag.is_some_and(|d| d.grab == Grab::Widget(i));
                let in_ghost = kind == 3 && drag.is_some_and(|d| matches!(&d.grab, Grab::Bubble(key) if *key == self.wl[i].card));
                AItem { x, w, kind, in_ghost, look: state(held, a.hot == Some(Grab::Widget(i))) }
            })
            .collect();
        for (model, rows) in [(&a.bubs, bubs), (&a.wids, wids)] {
            if model.row_count() == rows.len() {
                for (i, r) in rows.into_iter().enumerate() {
                    if model.row_data(i).as_ref() != Some(&r) {
                        model.set_row_data(i, r);
                    }
                }
            } else {
                model.set_vec(rows);
            }
        }
        // The pills in window px (arrange.slint draws them upright, unturned).
        let win = |p: Pill| if self.vert { (p.1, p.0, p.3) } else { (p.0, p.1, p.2) };
        let [(done_x, done_y, done_w), (prev_x, prev_y, prev_w)] = self.pills(a).map(win);
        // A solid surface matching the glass (its text colour tells dark from light): the Preview
        // pill's fill, the veil over a dragged bubble's place.
        let surface = if self.ui.get_fg().red() > 128 { Color::from_rgb_u8(0x2b, 0x2d, 0x33) } else { Color::from_rgb_u8(0xf7, 0xf8, 0xfa) };
        let mut st = ArrState {
            on: true,
            anim: a.anim,
            peek: a.peek(),
            held: -1,
            ghost_slot: -1,
            done_x,
            done_y,
            done_w,
            done_hot: a.done_hot,
            done_pressed: a.done_down && a.done_hot,
            done_label: a.label.clone(),
            done_fg: a.done_fg,
            prev_x,
            prev_y,
            prev_w,
            prev_hot: a.prev_hot,
            prev_label: a.prev_label.clone(),
            surface,
            ..Default::default()
        };
        if let Some(d) = drag {
            let s = &d.snap;
            st.held = d.carry.map_or(-1, |i| i as i32);
            (st.ghost_on, st.ghost_x, st.ghost_w) = (true, d.bx + d.x - d.x0, d.bw);
            st.ghost_kind = matches!(d.grab, Grab::Widget(_)) as i32;
            // The main bar's ghost carries its app icons (their x relative to where it is now).
            (st.ghost_main, st.ghost_ox) = (d.grab.is_main(), self.bar_x);
            if let Some(b) = a.bubs.iter().find(|b| b.look == 2) {
                st.ghost_ox = b.x;
            }
            if let Some(i) = d.carry {
                st.ghost_slot = i as i32;
                // A member normally shares its card's grip. Give its lifted copy room for one.
                if st.ghost_kind == 1 && !s.full && s.wl[i].place == Place::Bubble {
                    st.ghost_x -= self.grip_room;
                    st.ghost_w += self.grip_room;
                }
                st.ghost_cx = if st.ghost_kind == 1 { self.grip_room + WPAD } else { self.pad + WPAD };
                st.ghost_cw = s.wl[i].w;
            }
            match &d.to {
                // A new bubble: a line in the gap.
                Some(Land::Gap(j)) if matches!(d.grab, Grab::Widget(_)) => {
                    (st.caret_on, st.caret_x) = (true, gap_x(&s.bubbles, *j, d.x));
                }
                // Another card / the bar / the tray: lit, and a line where among its widgets.
                Some(Land::Into(t, j)) if d.carry.is_some_and(|i| home(&s.wl[i], s.full) != *t) => {
                    if let Some(z) = s.zones.iter().find(|z| z.0 == *t) {
                        (st.target_on, st.target_x, st.target_w) = (true, z.1, z.2);
                        let p = peers(s, t, d.carry);
                        let end = |i: usize| s.wbox[i].0 + s.wbox[i].1;
                        let left = j.checked_sub(1).and_then(|n| p.get(n)).map(|&i| end(i));
                        let right = p.get(*j).map(|&i| s.wbox[i].0);
                        let x = match (left, right) {
                            (Some(l), Some(r)) => (l + r) / 2.0,
                            (Some(l), None) => l + 3.0,
                            (None, Some(r)) => r - 3.0,
                            // No widgets there yet: after the apps / after the tray's icons.
                            (None, None) => match t {
                                Target::BeforeStart => (z.1 + z.2 - self.tile - 3.0).max(z.1 + 2.0),
                                Target::Row => (0..self.tiles.row_count()).last().and_then(|n| self.tiles.row_data(n)).map_or(z.1 + self.pad, |r| r.x + r.size + 12.0),
                                _ => z.1 + z.2 - TRAY_WPAD - 3.0,
                            },
                        };
                        (st.caret_on, st.caret_x) = (true, x);
                    }
                }
                _ => {}
            }
        }
        if self.ui.get_arr() != st {
            self.ui.set_arr(st);
        }
    }
}
