//! Arranging the bar on the bar itself: a dock's side of it (the mode, the changes it saves and the
//! hooks that end it are bar/arrange.rs'; app.rs starts and ends it on every dock).
//!
//! Every bubble and widget that can move gets a grip (ui/bar/arrange.slint). Drag a bubble to
//! reorder the bubbles; a widget to reorder it within its card / the bar / the tray, onto another
//! card or part of the bar (they share it), or into a gap between bubbles (a bubble of its own). A
//! widget alone in its card moves with its card, and can join others the same way. Meanwhile the
//! pointer only arranges: no popovers, clicks, magnifier or previews.
//!
//! The drop is decided on a snapshot of the layout taken when the drag starts, so nothing under
//! the pointer moves while it decides. Reorders (bubbles, or a widget among its neighbours) show
//! live: the bar is laid out as if dropped (`wl` / `saved_order` stand in for the saved ones, kept
//! in `Arr::real`), the neighbours glide aside. A widget headed elsewhere lights its target instead
//! and a line shows where it lands. A drop saves one `Change` (`settings::update`, like the widget
//! menu's group edits); the preview it showed is exactly what the saved settings lay out, so
//! nothing jumps when they come back as `Event::Settings`.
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
/// The Done pill: height (arrange.slint) and how far off the bar.
const DONE_H: f32 = 28.0;
const DONE_GAP: f32 = 8.0;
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

/// Where a widget can go.
#[derive(Clone, PartialEq, Debug)]
enum Target {
    /// A widget card (its key).
    Card(String),
    /// Inside the bar after the apps (attached / full width: every widget on the bar).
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
    /// The layout as saved (widgets, bubble order) while a live preview stands in for it.
    real: Option<(Vec<WLay>, Vec<String>)>,
    label: SharedString,
    done_w: f32,
    done_fg: Color,
    bubs: Rc<VecModel<AItem>>,
    wids: Rc<VecModel<AItem>>,
}

/// Which target widget `l` is in.
fn home(l: &WLay, full: bool) -> Target {
    match l.place {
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
            Some(r) => WLay { place: s.widgets[r].place, card: card_key(&s.widgets[r]), w: l.w, rank: r },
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
    /// `es`: the Done pill's language.
    pub fn set_arranging(&mut self, ids: Option<Vec<String>>, es: bool) {
        let Some(ids) = ids else {
            let Some(mut a) = self.arr.take() else { return };
            a.drag = None;
            if let Some((wl, order)) = a.real.take() {
                (self.wl, self.saved_order) = (wl, order);
                self.relayout();
            }
            set_cursor(None);
            // Fades out as it is.
            self.ui.set_arr(ArrState { on: false, held: -1, ghost_on: false, caret_on: false, target_on: false, done_hot: false, ..self.ui.get_arr() });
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
        let label: SharedString = if es { "Listo" } else { "Done" }.into();
        let done_w = (crate::widgets::text_w(&label, 13.0, 600) + 36.0).ceil();
        let c = self.ui.get_accent();
        let light = 0.299 * c.red() as f32 + 0.587 * c.green() as f32 + 0.114 * c.blue() as f32 > 170.0;
        let done_fg = if light { Color::from_rgb_u8(0x15, 0x17, 0x1c) } else { Color::from_rgb_u8(255, 255, 255) };
        let (bubs, wids) = (Rc::new(VecModel::default()), Rc::new(VecModel::default()));
        self.ui.set_arr_bubbles(bubs.clone().into());
        self.ui.set_arr_widgets(wids.clone().into());
        self.arr = Some(Arr { ids, anim: crate::bar::arrange::animations(), press: None, drag: None, hot: None, done_hot: false, done_down: false, real: None, label, done_w, done_fg, bubs, wids });
        self.moving = true;
        self.arr_sync();
    }

    /// The settings changed under a drag (Settings saved something): it ends, nothing dropped.
    /// `configure` lays out what came.
    pub(super) fn arr_cancel(&mut self) {
        let Some(a) = &mut self.arr else { return };
        (a.drag, a.press) = (None, None);
        if let Some((wl, order)) = a.real.take() {
            (self.wl, self.saved_order) = (wl, order);
        }
    }

    /// The registry's layout changed (a widget's width) while a preview stands in for it: keep the
    /// new one as the saved one, preview on top of it. True: handled.
    pub(super) fn arr_widgets(&mut self, wl: &[WLay]) -> bool {
        let Some(mut a) = self.arr.take() else { return false };
        let stood_in = a.real.is_some();
        if let Some(r) = &mut a.real {
            r.0 = wl.to_vec();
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
        let at = |x: i32, y: i32| (x as f32 / k, y as f32 / k);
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
                let hot = if done { None } else { self.arr_grab_at(px, py) };
                if done != a.done_hot || hot.is_some() != a.hot.is_some() {
                    set_cursor(if done { Some(IDC_HAND) } else if hot.is_some() { Some(IDC_SIZEALL) } else { None });
                }
                (a.done_hot, a.hot) = (done, hot);
            }
            // With the button down the window keeps the pointer (platform: SetCapture).
            Msg::Leave if a.drag.is_none() => {
                if a.hot.is_some() || a.done_hot {
                    set_cursor(None);
                }
                (a.hot, a.done_hot, a.done_down, a.press) = (None, false, false, None);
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
                match self.arr_grab_at(px, py) {
                    Some(g) => a.press = Some((g, px, py)),
                    None => return Some(Action::Arrange(Arranged::Done)),
                }
            }
            Msg::Up(Button::Left, x, y) => {
                let (px, py) = at(x, y);
                a.press = None;
                if let Some(d) = a.drag.take() {
                    self.moving = true;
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

    /// What a press at logical (x, y) would pick up.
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

    fn done_x(&self, a: &Arr) -> f32 {
        ((self.group.0 + self.group.1 - a.done_w) / 2.0).round()
    }

    fn done_y(&self) -> f32 {
        if self.top { self.bar_y + self.bar_h + DONE_GAP } else { self.bar_y - DONE_GAP - DONE_H }
    }

    fn arr_on_done(&self, a: &Arr, px: f32, py: f32) -> bool {
        let (x, y) = (self.done_x(a), self.done_y());
        px >= x && px < x + a.done_w && py >= y && py < y + DONE_H
    }

    /// The layout as it is now, for a drag.
    fn arr_snap(&self) -> Snap {
        let full = self.shape == Shape::Full;
        let bubbles: Vec<(String, f32, f32)> = if full { Vec::new() } else { self.target.iter().filter_map(|p| Some((self.seg_key(p.seg)?, p.x, p.w))).collect() };
        let edge = |w: f32| (w / 4.0).min(16.0);
        let mut zones = Vec::new();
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
        Snap { bubbles, zones, wl: self.wl.clone(), wbox: self.wbox.iter().map(|b| (b.0, b.1)).collect(), full }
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
        let s = &d.snap;
        if py < self.bar_y - AWAY || py > self.bar_y + self.bar_h + AWAY {
            return None;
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
        match c.filter(|c| matches!(c, Change::Order(_) | Change::Widget { to: Dest::Here, .. })) {
            Some(c) => {
                let (wl, _) = a.real.get_or_insert_with(|| (self.wl.clone(), self.saved_order.clone())).clone();
                let mut s = (*cfg::get()).clone();
                c.apply(&mut s);
                self.wl = preview(&wl, &a.ids, &s);
                self.saved_order = s.bubble_order;
            }
            None => {
                let Some((wl, order)) = a.real.take() else { return };
                (self.wl, self.saved_order) = (wl, order);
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
                    AItem { x, w, kind: 0, look: state(held, hot) }
                })
                .collect()
        };
        let wids: Vec<AItem> = (0..self.wl.len())
            .map(|i| {
                let (x, w) = if i < self.wbox.len() { self.wx(i) } else { (0.0, 0.0) };
                let kind = if w <= 0.0 || self.lone(i).is_some() { 2 } else { 1 };
                let held = drag.is_some_and(|d| d.grab == Grab::Widget(i));
                AItem { x, w, kind, look: state(held, a.hot == Some(Grab::Widget(i))) }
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
        let mut st = ArrState {
            on: true,
            anim: a.anim,
            held: -1,
            ghost_slot: -1,
            done_x: self.done_x(a),
            done_y: self.done_y(),
            done_w: a.done_w,
            done_hot: a.done_hot,
            done_label: a.label.clone(),
            done_fg: a.done_fg,
            ..Default::default()
        };
        if let Some(d) = drag {
            let s = &d.snap;
            st.held = d.carry.map_or(-1, |i| i as i32);
            (st.ghost_on, st.ghost_x, st.ghost_w) = (true, d.bx + d.x - d.x0, d.bw);
            st.ghost_kind = matches!(d.grab, Grab::Widget(_)) as i32;
            if let Some(i) = d.carry {
                st.ghost_slot = i as i32;
                st.ghost_cx = if st.ghost_kind == 1 { WPAD } else { PAD + WPAD };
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
                                Target::Row => (0..self.tiles.row_count()).last().and_then(|n| self.tiles.row_data(n)).map_or(z.1 + PAD, |r| r.x + r.size + 12.0),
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
