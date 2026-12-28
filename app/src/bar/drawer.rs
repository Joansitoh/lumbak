//! The tray's icons: on the status pill, before the system's signs, those the user has there; behind an
//! arrow at their left the ones kept away, in a drawer: a glass that grows out of the arrow with them in
//! rows, and goes back into it. An icon is dragged from one to the other, or to another place in its own.
//!
//! Each icon is a surface painted once, when it comes or its picture changes. The one in the user's hand is
//! moved by the compositor to where the pointer is, and the others slide to make room: a drag paints nothing.
//! What a press and its moves mean is all in [`Bar::tray_down`], [`Bar::tray_move`] and [`Bar::tray_up`]; where
//! an icon lands is decided by `lumbak_core::drawer`. Closed, the drawer is nothing: no surface and no timer.
//!
//! The pencil at its head (in Windows 7's, the link at its foot) has it hold all the icons, in two groups, and a click on one
//! takes it to the other ([`Bar::sort_icons`]). What was there stays where it is: the group that comes does so on the side
//! away from the bar, and the pencil is a check in its own place.
use super::*;
use lumbak_compose::{Piece, Pin, Stand, Swing};
use lumbak_core::drawer::{self, COLUMNS, Place};

/// What an icon takes of the drawer, and around them.
const BOX: f32 = 36.0;
const EDGE: f32 = 8.0;
/// The same of a flat bar's.
const FLAT_BOX: f32 = 32.0;
const FLAT_EDGE: f32 = 4.0;
/// Windows 7's has three to a row on a white sheet, that far from its edge.
const COLUMNS_7: usize = 3;
const AROUND_7: f32 = 6.0;
/// The line with the title or a group's name over its icons, as high as the quick settings' buttons; and Windows 7's.
const HEAD: f32 = 32.0;
const HEAD_7: f32 = 22.0;
/// The pencil's button, as theirs.
const BUTTON: (f32, f32) = (34.0, 32.0);
/// Its corners run along with those of the light under an icon.
const ROUND: f32 = 12.0;
/// The plate under an icon in the hand: a white one has to be seen over a white window.
const HAND: f32 = 34.0;
/// How far the pointer goes with the button down before it is a drag and no click.
const FAR: f32 = 6.0;
/// How far out of the drawer or over the pill an icon still counts as over it.
const NEAR: f32 = 5.0;
/// Between the drawer and the sides of the screen.
const AIR: f32 = 8.0;
/// As dark as the menu: there to be read.
const PANE: Color = Color { A: 176, R: 18, G: 20, B: 28 };
const LIGHT: Color = Color { A: 30, ..WHITE };
const HELD: Color = Color { A: 214, R: 34, G: 38, B: 48 };
/// Where the drawer goes, from each edge (`Edge`): up, down, to the right and to the left.
pub(super) const ARROW: [skin::Drawing; 4] = [skin::Drawing::Glyph("\u{E70E}"), skin::Drawing::Glyph("\u{E70D}"), skin::Drawing::Glyph("\u{E76C}"), skin::Drawing::Glyph("\u{E76B}")];

/// An icon of the tray as the loop knows it. `key` tells it from any other.
#[derive(Clone)]
pub struct Sign {
    pub key: String,
    pub icon: Arc<Icon>,
}

/// An icon as painted, and where it is going within what holds it.
struct Cell {
    sign: Sign,
    body: Body,
    at: (f32, f32),
}

/// What it is painted on: loose on the pill, or standing in the drawer, where a place is up (less than 0) from the foot.
enum Body {
    Loose(Surface),
    Stood(Piece),
}

impl Body {
    fn surface(&self) -> &Surface {
        match self {
            Body::Loose(surface) => surface,
            Body::Stood(piece) => &piece.surface,
        }
    }

    fn place(&self, (x, y): (f32, f32)) -> Result<()> {
        match self {
            Body::Loose(surface) => surface.place(x, y),
            Body::Stood(piece) => piece.put(x, -y),
        }
    }

    /// (One that stands goes as its glass does.)
    fn slide(&self, (x, y): (f32, f32), swing: Swing) -> Result<()> {
        match self {
            Body::Loose(surface) => surface.slide(x, y),
            Body::Stood(piece) => piece.go(x, -y, swing),
        }
    }
}

/// What is written in the drawer.
#[derive(Clone, Copy, PartialEq)]
enum Word {
    Title,
    /// The name of the group kept away, or of the other; and that there is nothing in it.
    Name(bool),
    Nothing(bool),
    /// What it is for, while an icon is dragged to one with none.
    Drop,
    Pencil,
    Check,
    /// Windows 7's link, and what it is in the mode.
    Customize,
    Done,
}

impl Word {
    fn says(self) -> &'static str {
        match self {
            Word::Title => crate::say("Hidden icons", "Iconos ocultos"),
            Word::Name(true) => crate::say("Hidden", "Ocultos"),
            Word::Name(false) => crate::say("On the bar", "En la barra"),
            Word::Nothing(_) => crate::say("No icons", "Ningún icono"),
            Word::Drop => crate::say("Drop it here to hide it", "Suéltalo aquí para ocultarlo"),
            Word::Pencil => "\u{E70F}",
            Word::Check => "\u{E73E}",
            Word::Customize => crate::say("Customize…", "Personalizar…"),
            Word::Done => crate::say("Done", "Listo"),
        }
    }
}

/// Where all of the drawer goes, px from its top left corner.
#[derive(Default)]
struct Plan {
    size: (f32, f32),
    edge: f32,
    side: f32,
    columns: usize,
    /// The top of the icons on the bar, which are there only in the mode, and of those kept away.
    tops: [Option<f32>; 2],
    /// Where the lower group begins.
    parts: f32,
    /// What starts the mode and ends it.
    button: Shape,
    words: Vec<(Word, Shape)>,
}

impl Plan {
    /// Cell `n` of a group, if that is there.
    fn cell(&self, away: bool, n: usize) -> Option<Shape> {
        let (column, row) = ((n % self.columns) as f32, (n / self.columns) as f32);
        Some(Shape { x: self.edge + self.side * column, y: self.tops[away as usize]? + self.side * row, w: self.side, h: self.side, r: 0.0 })
    }

    /// Whose that height is: the group kept away or the other.
    fn away_at(&self, y: f32) -> bool {
        match self.tops {
            [Some(shown), Some(hidden)] => (y >= self.parts) == (hidden > shown),
            _ => true,
        }
    }
}

/// What the button went down on, until it comes up.
struct Held {
    key: String,
    start: (f32, f32),
    /// From the icon's middle to the pointer: it is held by where it was taken.
    grab: (f32, f32),
    /// The pointer is on the drawer, not on the bar.
    inside: bool,
    hold: Hold,
}

enum Hold {
    /// It may still be a click.
    Down,
    /// In the hand: where it was, where it would land now, and what goes with the pointer.
    Drag { from: Place, to: Place, hand: Surface },
    /// The drag ended before the button came up (Esc, its program gone): that is no click either.
    Spent,
}

/// What a move with the button down came to.
#[derive(PartialEq)]
pub enum Moved {
    /// No icon is dragged.
    Not,
    /// One has just been taken.
    Taken,
    Goes,
}

/// An icon was let go somewhere else than where it was: in the drawer or on the bar, before that other one
/// or last.
pub struct Stowed {
    pub key: String,
    pub away: bool,
    pub before: Option<String>,
}

pub(super) struct Tray {
    /// Those on the bar, and those kept away.
    signs: [Vec<Sign>; 2],
    cells: Vec<Cell>,
    arrow: Surface,
    /// Whether the arrow is there.
    out: bool,
    /// The arrow and the icons, and the system's signs: each at its end of the pill while that changes width.
    left: Pin,
    right: Pin,
    drawer: Option<Drawer>,
    held: Option<Held>,
    /// One let go, on its way to its place there: in the drawer (true), if it has one in it, or on the bar.
    landing: Option<(String, Surface, bool)>,
}

/// The drawer while it is open.
struct Drawer {
    at: Shape,
    /// Where its middle was asked for: it stays there while icons come and go.
    middle: f32,
    /// A drag opened it, not a click.
    by_drag: bool,
    /// The light is on.
    lit: bool,
    light: Plate,
    cells: Vec<Cell>,
    words: Vec<(Word, Piece)>,
    plan: Plan,
    /// The mode in which a click takes an icon to the other group. While it lasts the rows of those kept away are never less
    /// (`held`), and at a side of the screen its foot stays there: nothing goes from under the pointer.
    sorts: bool,
    held: usize,
    foot: Option<f32>,
    /// The line under Windows 7's link while the pointer is there.
    line: Option<Plate>,
    /// What it all stands on.
    stand: Stand,
    glass: Glass,
}

/// How many rows so many icons take: with none, the one that says so.
fn drawer_rows(icons: usize, columns: usize) -> usize {
    icons.max(1).div_ceil(columns)
}

impl Tray {
    /// The arrow is one of `signs`, which `glyph` writes, `cell` is what it and each icon take along the bar, and across it
    /// there are `abreast`.
    pub(super) fn new(painter: &Painter, (glyph, signs): (&Text, [skin::Drawing; 4]), (cell, high): (f32, f32), abreast: usize, scale: f32, edge: Edge) -> Result<Self> {
        let px = |v: f32| (v * scale).round();
        let (w, h) = edge.pair((px(cell), px(high) / abreast as f32));
        let arrow = Surface::new(painter, w as u32, h as u32)?;
        signs[edge as usize].on(&arrow, glyph, scale)?;
        arrow.visual().SetOpacity(0.0)?;
        let all = edge.pair((px(cell), px(high)));
        let (left, right) = (Pin::new(painter, all)?, Pin::new(painter, all)?);
        left.visual().Children()?.InsertAtTop(arrow.visual())?;
        Ok(Tray { signs: Default::default(), cells: Vec::new(), arrow, out: false, left, right, drawer: None, held: None, landing: None })
    }

    /// Stand in the status pill, with the system's signs.
    pub(super) fn on(&self, status: &Glass, system: &Surface, high: f32) -> Result<()> {
        self.right.visual().Children()?.InsertAtTop(system.visual())?;
        self.left.on(status, high)?;
        self.right.on(status, high)
    }

    /// What the pill shows of the tray, for when it is a panel instead.
    pub(super) fn ends(&self) -> [&windows::UI::Composition::SpriteVisual; 2] {
        [self.left.visual(), self.right.visual()]
    }

    pub(super) fn look(&self, screen: &Screen, look: Look) -> Result<()> {
        self.drawer.as_ref().map_or(Ok(()), |d| d.glass.look(screen, look))
    }

    /// A flat bar's drawer, if it is open, is of that colour now.
    pub fn recolour(&self, to: Color) -> Result<()> {
        self.drawer.as_ref().map_or(Ok(()), |d| d.glass.tint(to))
    }

    /// Where the drawer is, for the pointer.
    pub(super) fn at(&self) -> Option<Shape> {
        self.drawer.as_ref().map(|d| d.at)
    }

    /// Go along with the pill, which has just been told where to go: `from` its middle, so `wide`.
    pub(super) fn follow(&self, status: &Glass, from: f32, wide: f32, system: f32) -> Result<()> {
        self.left.go(from, status.swing())?;
        self.right.go(from + wide - system, status.swing())
    }

    pub(super) fn dragging(&self) -> bool {
        matches!(self.held, Some(Held { hold: Hold::Drag { .. }, .. }))
    }

    /// Of a group, the one in the hand, and where the others make room for it.
    fn gap(&self, away: bool) -> (Option<usize>, Option<usize>) {
        match &self.held {
            Some(Held { hold: Hold::Drag { from, to, .. }, .. }) => ((from.away == away).then_some(from.at), (to.away == away).then_some(to.at)),
            _ => (None, None),
        }
    }

    fn room(&self, away: bool) -> usize {
        let (taken, hole) = self.gap(away);
        drawer::room(self.signs[away as usize].len(), taken, hole)
    }

    /// How many of a group stay when the one in the hand is out of it.
    fn others(&self, away: bool) -> usize {
        self.signs[away as usize].len() - self.gap(away).0.is_some() as usize
    }

    /// How many cells of the pill go to the arrow and the icons.
    pub(super) fn wide(&self) -> usize {
        self.out as usize + self.room(false)
    }

    fn find(&self, key: &str) -> Option<Place> {
        [false, true].into_iter().find_map(|away| Some(Place { away, at: self.signs[away as usize].iter().position(|s| s.key == key)? }))
    }

    /// The hand is empty, and what was in it on its way back.
    fn let_go(&mut self) -> bool {
        let Some(held) = &mut self.held else { return false };
        match std::mem::replace(&mut held.hold, Hold::Spent) {
            Hold::Drag { hand, .. } => {
                self.landing = Some((held.key.clone(), hand, held.inside));
                true
            }
            _ => false,
        }
    }
}

/// How long what is let go is on its way to its place, in ms.
const LANDS: u32 = 120;

/// `cells` become those of `signs` that have a slot: the ones there slide to theirs, one that comes is made (`new`) and fades
/// in, one that goes fades out (they are given back), and only one whose picture is another is painted.
fn sync(landing: Option<&str>, cells: &mut Vec<Cell>, signs: &[Sign], (size, small): ((f32, f32), f32), swing: Swing, slot: impl Fn(usize) -> Option<(f32, f32)>, new: impl Fn(u32, u32) -> Result<Body>) -> Result<Vec<Body>> {
    let mut before = std::mem::take(cells);
    let paint = |surface: &Surface, p: &Icon| {
        let (w, h) = ((p.w as f32).min(small), (p.h as f32).min(small));
        surface.paint(|dc| picture(dc, &p.bgra, (p.w, p.h), (((size.0 - w) / 2.0).round(), ((size.1 - h) / 2.0).round()), (w, h)))
    };
    for (i, sign) in signs.iter().enumerate() {
        let Some(at) = slot(i) else { continue };
        let there = before.iter().position(|c| c.sign.key == sign.key).map(|n| before.swap_remove(n));
        let body = match there {
            Some(cell) => {
                if cell.at != at {
                    cell.body.slide(at, swing)?;
                }
                if !Arc::ptr_eq(&cell.sign.icon, &sign.icon) {
                    paint(cell.body.surface(), &sign.icon)?;
                }
                cell.body
            }
            None => {
                let body = new(size.0 as u32, size.1 as u32)?;
                paint(body.surface(), &sign.icon)?;
                body.place(at)?;
                // One let go comes once what was in the hand is over its place, so it is never seen twice.
                if landing == Some(&*sign.key) { body.surface().enter_after(LANDS, 0.0, 0.0)? } else { body.surface().enter(0.0, 0.0)? }
                body
            }
        };
        cells.push(Cell { sign: sign.clone(), body, at });
    }
    before.into_iter().map(|cell| cell.body.surface().leave().map(|()| cell.body)).collect()
}

impl Bar {
    /// The tray's icons are these, on the bar and kept away, and `system` the glyphs after them. Paints only
    /// what changed. One just let go arrives here, wherever the lists say it is.
    pub fn sign(&mut self, painter: &Painter, tray: [Vec<Sign>; 2], system: &str) -> Result<()> {
        let (tray, system) = if self.has_tray() { (tray, system) } else { Default::default() };
        let same = |a: &[Sign], b: &[Sign]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.key == b.key && Arc::ptr_eq(&a.icon, &b.icon));
        let still = system == self.system;
        if still && self.tray.landing.is_none() && same(&tray[0], &self.tray.signs[0]) && same(&tray[1], &self.tray.signs[1]) {
            return Ok(());
        }
        if !still {
            self.system = system.to_string();
            let (sign, h, abreast) = (self.px(SIGN), self.px(self.high()), self.abreast());
            let (w, high) = self.pair(((sign * system.chars().count().div_ceil(abreast) as f32).max(1.0), h));
            self.signs.resize(w as u32, high as u32)?;
            let glyph = self.flat.as_ref().map_or(&self.glyph, |f| &f.glyph);
            let across = h / abreast as f32;
            self.signs.paint(|dc| {
                let mut one = [0; 4];
                for (i, c) in system.chars().enumerate() {
                    let c = &*c.encode_utf8(&mut one);
                    let (w, gh) = glyph.measure(c)?;
                    let ((x, y), (cw, ch)) = (self.pair((sign * (i / abreast) as f32, across * (i % abreast) as f32)), self.pair((sign, across)));
                    glyph.draw(dc, c, x + ((cw - w) / 2.0).round(), y + ((ch - gh) / 2.0).round(), f32::MAX)?;
                }
                Ok(())
            })?;
        }
        self.tray.signs = tray;
        // The one in the hand may be at another place now, or have gone with its program.
        let now = self.tray.held.as_ref().and_then(|h| self.tray.find(&h.key));
        if let Some(Held { hold: Hold::Drag { from, to, .. }, .. }) = &mut self.tray.held {
            match now {
                Some(place) => {
                    *from = place;
                    let others = self.tray.signs[to.away as usize].len() - (place.away == to.away) as usize;
                    to.at = to.at.min(others);
                }
                None => _ = self.tray.let_go(),
            }
        }
        self.seat(painter)?;
        if let Some((key, hand, inside)) = self.tray.landing.take() {
            if let Some((x, y)) = self.tray.find(&key).and_then(|p| self.drawer_middle(p).filter(|_| inside).or_else(|| self.tray_middle(p))) {
                let half = hand.size().0 as f32 / 2.0;
                hand.slide(x - half, y - half)?;
                hand.fade_after(2 * LANDS, 0.0)?; // with the icon under it, whole again
            } else {
                hand.fade(0.0)?;
            }
            self.bin(hand);
        }
        Ok(())
    }

    /// Every icon to its place: on the pill, whose width follows, and in the drawer, whose size does.
    fn seat(&mut self, painter: &Painter) -> Result<()> {
        let (cell, h, small) = (self.px(self.cell()), self.px(self.high()), self.px(SMALL));
        // (With none kept away too: the drawer is where that is chosen.)
        let out = self.tray.signs.iter().any(|group| !group.is_empty()) || self.tray.dragging();
        if out != std::mem::replace(&mut self.tray.out, out) {
            self.tray.arrow.fade(if out { 1.0 } else { 0.0 })?;
        }
        let landing = self.tray.landing.as_ref().map(|(key, ..)| &**key);
        let (taken, hole) = self.tray.gap(false);
        // (After the arrow. At a side they may be two abreast.)
        let (screen, abreast) = (self.screen.edge, self.abreast());
        let across = h / abreast as f32;
        let slot = |i| drawer::slot(i, taken, hole).map(|n| {
            let n = n + out as usize;
            screen.pair((cell * (n / abreast) as f32, across * (n % abreast) as f32))
        });
        let left = self.tray.left.visual().Children()?;
        let loose = |w, h| {
            let surface = Surface::new(painter, w, h)?;
            left.InsertAtTop(surface.visual())?;
            Ok(Body::Loose(surface))
        };
        let mut gone = sync(landing, &mut self.tray.cells, &self.tray.signs[0], (screen.pair((cell, across)), small), Swing::alone(), slot, loose)?;
        if let Some(mut drawer) = self.tray.drawer.take() {
            let left = self.seat_drawer(painter, &mut drawer);
            self.tray.drawer = Some(drawer);
            gone.extend(left?);
        }
        gone.into_iter().for_each(|body| self.bin(body));
        let lit = match &self.tray.held {
            // (Where the one in the hand would land, but on a word.)
            Some(Held { hold: Hold::Drag { to, .. }, inside: true, .. }) => self.tray.drawer.as_ref().filter(|d| d.sorts || self.tray.others(true) > 0).and_then(|d| d.plan.cell(to.away, to.at)),
            Some(Held { hold: Hold::Drag { .. }, .. }) => None,
            // (Something else may have come under the pointer.)
            _ => self.lights(self.pointer.and_then(|(x, y)| self.hit_drawer(x, y))),
        };
        self.shine_drawer(lit)?;
        self.lay()
    }

    /// With what that is written.
    fn drawer_pen(&self, painter: &Painter, word: Word) -> Result<Text> {
        Ok(match word {
            Word::Title => self.face.clone(),
            Word::Pencil | Word::Check => self.glyph.clone(),
            Word::Customize | Word::Done => Text::plain(painter, self.px(12.0), 400, flyout::LINK)?,
            _ if self.aero() => self.dim.tinted(flyout::GREY),
            _ => self.dim.clone(),
        })
    }

    /// Where all of the drawer goes, with at least `held` rows of those kept away.
    fn plan_drawer(&self, painter: &Painter, sorts: bool, held: usize) -> Result<Plan> {
        let (aero, edge, side, columns, band) = (self.aero(), self.edge_of(), self.side_of(), self.columns(), self.band());
        let (inset, line) = (((side - self.px(SMALL)) / 2.0).round(), self.px(if aero { HEAD_7 } else { HEAD }));
        let (bw, bh) = (self.px(BUTTON.0), self.px(BUTTON.1));
        let size = |word: Word| self.drawer_pen(painter, word)?.measure(word.says()).map(|(w, h)| (w.ceil(), h.ceil()));
        // What says there is nothing in a group.
        let empty = |away: bool| match (sorts, self.tray.dragging()) {
            (true, _) => (self.tray.room(away) == 0).then_some(Word::Nothing(away)),
            (false, true) => (self.tray.others(true) == 0).then_some(Word::Drop),
            (false, false) => self.tray.signs[1].is_empty().then_some(Word::Nothing(true)),
        };
        let (title, links) = (size(Word::Title)?.0, if aero { [size(Word::Customize)?, size(Word::Done)?] } else { Default::default() });
        // (As wide in the mode as out of it: its button is at the right.)
        let mut w = (side * columns as f32).max(if aero { links[0].0.max(links[1].0) } else { inset + title + bw });
        let order = match (sorts, self.screen.edge) {
            (false, _) => &[true][..],
            (true, Edge::Top) => &[true, false],
            (true, _) => &[false, true],
        };
        for word in order.iter().filter_map(|away| empty(*away)) {
            w = w.max(2.0 * inset + size(word)?.0);
        }
        let w = w + 2.0 * edge;
        let mut plan = Plan { edge, side, columns, ..Plan::default() };
        let mut y = edge;
        // (In the middle of what is so high.)
        let word = |plan: &mut Plan, word: Word, x: f32, y: f32, high: f32| -> Result<()> {
            let (w, h) = size(word)?;
            plan.words.push((word, Shape { x, y: y + ((high - h) / 2.0).round(), w, h, r: 0.0 }));
            Ok(())
        };
        for away in order.iter().copied() {
            plan.parts = y;
            if sorts || !aero {
                word(&mut plan, if sorts { Word::Name(away) } else { Word::Title }, edge + inset, y, line)?;
                if away && !aero {
                    plan.button = Shape { x: w - edge - bw, y, w: bw, h: bh, r: self.round(BUTTON.1 / 2.0) };
                    let (sign, at) = (if sorts { Word::Check } else { Word::Pencil }, plan.button);
                    word(&mut plan, sign, at.x + ((bw - size(sign)?.0) / 2.0).round(), y, bh)?;
                }
                y += line;
            }
            plan.tops[away as usize] = Some(y);
            if let Some(says) = empty(away) {
                word(&mut plan, says, edge + inset, y, side)?;
            }
            y += side * drawer_rows(self.tray.room(away), columns).max(if away { held } else { 1 }) as f32;
        }
        plan.size = (w, y + edge + band);
        if aero {
            // (It answers as wide as the wider of the two, so that a click where one was is on the other.)
            let (lw, lh) = (links[0].0.max(links[1].0), links[0].1);
            let (says, own) = if sorts { (Word::Done, links[1].0) } else { (Word::Customize, links[0].0) };
            let top = plan.size.1 - self.px(flyout::INSIDE) - band;
            word(&mut plan, says, ((w - own) / 2.0).round(), top, band)?;
            plan.button = Shape { x: ((w - lw) / 2.0).round(), y: top + ((band - lh) / 2.0).round(), w: lw, h: lh, r: 0.0 };
        }
        Ok(plan)
    }

    /// The drawer as big as what it holds, and all of that to its place, in one swing. What leaves is given back.
    fn seat_drawer(&self, painter: &Painter, d: &mut Drawer) -> Result<Vec<Body>> {
        let new = d.at.w == 0.0;
        d.held = if d.sorts { d.held.max(drawer_rows(self.tray.room(true), self.columns())) } else { 0 };
        d.plan = self.plan_drawer(painter, d.sorts, d.held)?;
        let (wide, high) = d.plan.size;
        let r = if self.flat() { self.curve(Kind::Drawer) } else { self.edge_of() + self.px(ROUND) };
        d.at = Shape { r, ..self.on_foot(self.floor(), d.middle, d.plan.size, self.px(AIR)) };
        if let Some(foot) = d.foot {
            d.at.y = (foot - high).max(self.px(AIR));
        }
        // (A flat one comes up a little over the arrow, not out of it. Before it is told to go anywhere: a spring
        // stopped in the turn it began leaves the glass where that began.)
        if new && self.flat() {
            d.glass.put(self.low(d.at, flat::UP_LITTLE))?;
        }
        d.glass.go(d.at)?;
        let swing = d.glass.swing();
        let along = (!new).then_some(swing);
        d.stand.widen(wide, along)?;
        d.stand.tall(high, along)?;

        let shown = if d.sorts { self.tray.signs[0].len() } else { 0 };
        let signs: Vec<Sign> = self.tray.signs[0][..shown].iter().chain(&self.tray.signs[1]).cloned().collect();
        let slot = |i: usize| {
            let (away, i) = if i < shown { (false, i) } else { (true, i - shown) };
            let (taken, hole) = self.tray.gap(away);
            d.plan.cell(away, drawer::slot(i, taken, hole)?).map(|at| (at.x, at.y - high))
        };
        let landing = self.tray.landing.as_ref().map(|(key, ..)| &**key);
        let mut gone = sync(landing, &mut d.cells, &signs, ((d.plan.side, d.plan.side), self.px(SMALL)), swing, slot, |w, h| d.stand.piece(w, h).map(Body::Stood))?;

        let (mut before, under) = (std::mem::take(&mut d.words), d.stand.visual().Children()?);
        for (word, at) in &d.plan.words {
            let up = high - at.y;
            let piece = match before.iter().position(|(of, _)| of == word).map(|n| before.swap_remove(n).1) {
                Some(piece) => {
                    piece.go(at.x, up, swing)?;
                    piece
                }
                None => {
                    let (piece, pen) = (d.stand.piece(at.w as u32, at.h as u32)?, self.drawer_pen(painter, *word)?);
                    piece.surface.paint(|dc| pen.draw(dc, word.says(), 0.0, 0.0, f32::MAX))?;
                    piece.put(at.x, up)?;
                    // (Under the icons, which go across it. And once what was there has gone.)
                    under.Remove(piece.surface.visual())?;
                    under.InsertAbove(piece.surface.visual(), d.light.visual())?;
                    piece.surface.enter_after(if new { 0 } else { 60 }, 0.0, 0.0)?;
                    piece
                }
            };
            d.words.push((*word, piece));
        }
        for (_, piece) in before {
            piece.surface.leave()?;
            gone.push(Body::Stood(piece));
        }
        Ok(gone)
    }

    /// Where the drawer's light goes for that, within it.
    fn lights(&self, hit: Option<Hit>) -> Option<Shape> {
        let d = self.tray.drawer.as_ref()?;
        match hit? {
            // (Windows 7's link has a line of its own.)
            Hit::Choose(_) => (!self.aero()).then_some(d.plan.button),
            Hit::Tray(n) | Hit::Choice(n) => {
                let place = self.place_of(n);
                d.plan.cell(place.away, place.at)
            }
            _ => None,
        }
    }

    /// The light goes there, or out.
    fn shine_drawer(&mut self, lit: Option<Shape>) -> Result<()> {
        let round = if self.aero() { self.px(3.0) } else { self.round(ROUND) };
        let Some(d) = self.tray.drawer.as_mut() else { return Ok(()) };
        if let Some(at) = lit {
            // (Counted from the foot, as all there. It is as round as what it is under.)
            let at = Shape { y: at.y - d.plan.size.1, r: if at == d.plan.button { at.r } else { round }, ..at };
            // (It was out: it appears there.)
            if !d.lit { d.light.put(at)? } else if d.light.to() != at { d.light.go(at)? }
        }
        if lit.is_some() != std::mem::replace(&mut d.lit, lit.is_some()) {
            d.light.fade(if lit.is_some() { 1.0 } else { 0.0 })?;
        }
        Ok(())
    }

    /// The drawer holds all the icons, in two groups, and a click takes one to the other; or it is as it was.
    pub fn sort_icons(&mut self, painter: &Painter, on: bool) -> Result<()> {
        if self.sorting() == on {
            return Ok(());
        }
        if self.tray.let_go() {
            crate::tray_changed(); // (as in `drawer_away`)
        }
        let stands = self.stands();
        let Some(d) = &mut self.tray.drawer else { return Ok(()) };
        (d.sorts, d.by_drag) = (on, false);
        d.foot = (on && stands).then_some(d.at.y + d.at.h);
        if let Some(line) = &d.line {
            line.show(0.0, 100)?;
        }
        self.seat(painter)
    }

    pub fn sorting(&self) -> bool {
        self.tray.drawer.as_ref().is_some_and(|d| d.sorts)
    }

    /// Icon `n` in the other group, last there: what a click makes of it in that mode.
    pub fn to_the_other(&self, n: usize) -> Option<Stowed> {
        let place = self.place_of(n);
        let sign = self.tray.signs[place.away as usize].get(place.at)?;
        Some(Stowed { key: sign.key.clone(), away: !place.away, before: None })
    }

    /// The pointer is on that.
    pub(super) fn point_drawer(&mut self, hit: Option<Hit>) -> Result<()> {
        if self.tray.dragging() {
            return Ok(());
        }
        if let Some(Drawer { line: Some(line), plan, .. }) = &self.tray.drawer {
            let on = matches!(hit, Some(Hit::Choose(_)));
            if let Some((_, at)) = plan.words.last().filter(|_| on) {
                line.put(flyout::underline(Shape { y: at.y - plan.size.1, ..*at }))?;
            }
            line.show(if on { 1.0 } else { 0.0 }, 100)?;
        }
        self.shine_drawer(self.lights(hit))
    }

    /// The drawer grows out of its arrow, in place of any panel. By a drag, it is there for that one icon.
    pub fn drawer(&mut self, engine: &Engine, painter: &Painter) -> Result<()> {
        self.open(Some(Panel::Drawer))?;
        let from = self.arrow_box();
        let light = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: self.round(ROUND) }, LIGHT)?;
        let light = if self.aero() { light.coated(&flyout::HOT)? } else { light };
        light.visual().SetOpacity(0.0)?;
        let nowhere = Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 };
        let line = self.aero().then(|| Plate::new(painter, nowhere, flyout::LINK)?.hidden()).transpose()?;
        let glass = self.pane(engine, from, PANE, Kind::Drawer)?;
        glass.appear()?;
        let stand = Stand::new(painter, 1.0)?;
        stand.on(&glass)?;
        stand.visual().SetOpacity(1.0)?;
        let under = stand.visual().Children()?;
        under.InsertAtTop(light.visual())?;
        if let Some(line) = &line {
            under.InsertAtTop(line.visual())?;
        }
        self.tray.arrow.turn(180.0)?;
        let (start, long) = self.run(from);
        self.tray.drawer = Some(Drawer { at: Shape { w: 0.0, ..from }, middle: start + long / 2.0, by_drag: self.tray.dragging(), lit: false, light, cells: Vec::new(), words: Vec::new(), plan: Plan::default(), sorts: false, held: 0, foot: None, line, stand, glass });
        self.seat(painter)?;
        // Under the hand: what is dragged was there before it.
        if let Some(Held { hold: Hold::Drag { hand, .. }, .. }) = &self.tray.held {
            hand.visual().Parent()?.Children()?.Remove(hand.visual())?;
            self.screen.over(hand.visual())?;
        }
        Ok(())
    }

    /// The drawer, if it is open, goes back into its arrow, and what was dragged to where it was.
    pub(super) fn drawer_away(&mut self) -> Result<()> {
        let Some(drawer) = self.tray.drawer.take() else { return Ok(()) };
        if self.tray.let_go() {
            crate::tray_changed(); // it lands in a turn of its own, when the lists are read again
        }
        self.tray.arrow.turn(0.0)?;
        lumbak_compose::leave(drawer.stand.visual())?;
        drawer.glass.go(if self.flat() { self.low(drawer.at, flat::UP_LITTLE) } else { self.arrow_box() })?;
        drawer.glass.fade(0.0)?;
        self.bin(drawer);
        Ok(())
    }

    /// After a drop: whether the drawer has nothing more to do here. It is empty, or it only came for an icon
    /// that stayed on the bar. One that was put in it is seen there.
    pub fn drawer_done(&mut self, key: &str) -> bool {
        let (empty, on_bar) = (self.tray.signs[1].is_empty(), self.tray.find(key).is_none_or(|p| !p.away));
        self.tray.drawer.as_mut().is_some_and(|d| !d.sorts && (empty || (std::mem::take(&mut d.by_drag) && on_bar)))
    }

    /// Whether that icon is one of the drawer's, which is open.
    pub fn in_drawer(&self, n: usize) -> bool {
        self.tray.drawer.is_some() && n >= self.tray.signs[0].len()
    }

    /// Whether what the pointer rests on may say what it is: not with a panel out, which would be under the
    /// words, but for what is in the drawer and the big player's buttons.
    pub fn tells(&self, on: Hit) -> bool {
        match self.open {
            _ if matches!(on, Hit::Quick(..) | Hit::Found(_) | Hit::Choose(_)) => self.sign_says(on).is_some(),
            None => true,
            Some(Panel::Home | Panel::Month | Panel::Widget(Widget::Notes)) if matches!(on, Hit::Home(Spot::Tile(lumbak_core::quick::Tile::Quiet | lumbak_core::quick::Tile::Mail) | Spot::Clear | Spot::Settings)) => true,
            Some(_) if matches!(on, Hit::Home(spot @ Spot::Group(_)) if self.said_of(spot).is_some()) => true,
            // (Not what the panel grew out of, which is all of it where there is nothing else.)
            Some(Panel::Widget(widget)) => on != Hit::Widget(widget) && on == widget::button_of(widget).0,
            Some(Panel::Home) => matches!(on, Hit::Home(spot) if spot == Spot::Own || self.said_of(spot).is_some()),
            Some(Panel::Drawer) => matches!(on, Hit::Choice(_)) || matches!(on, Hit::Tray(n) if self.in_drawer(n)),
            _ => false,
        }
    }

    /// What an icon takes of the drawer, and around them all.
    fn side_of(&self) -> f32 {
        self.px(if self.flat() { FLAT_BOX } else { BOX })
    }

    /// Whether it is Windows 7's bar, with its glass.
    pub fn aero(&self) -> bool {
        self.skin().is_some_and(|s| s.aero())
    }

    /// The icons of a row; and how high what is under them is.
    fn columns(&self) -> usize {
        if self.aero() { COLUMNS_7 } else { COLUMNS }
    }

    fn band(&self) -> f32 {
        if self.aero() { self.px(flyout::BAND) } else { 0.0 }
    }

    fn edge_of(&self) -> f32 {
        if self.aero() {
            return self.px(flyout::INSIDE + AROUND_7);
        }
        self.px(if self.flat() { FLAT_EDGE } else { EDGE })
    }

    /// The arrow, as a round drop on the pill: the drawer comes out of it.
    fn arrow_box(&self) -> Shape {
        let ((x, y), cell) = (self.on_tray(0), self.px(self.cell()));
        Shape { x: (x - cell / 2.0).round(), y: (y - cell / 2.0).round(), w: cell, h: cell, r: cell / 2.0 }
    }

    /// The middle of the tray's cell in that place on the bar, its arrow among them.
    fn on_tray(&self, n: usize) -> (f32, f32) {
        let status = self.shapes()[3];
        self.cell_middle(n, self.run(status).0 + self.before_tray(), self.row_in(status))
    }

    /// The place of the cell so far from the first of them, along the bar and across it.
    fn tray_slot(&self, along: f32, across: f32) -> usize {
        let abreast = self.abreast();
        let column = (across / (self.px(self.high()) / abreast as f32)).max(0.0) as usize;
        (along / self.px(self.cell())).floor().max(0.0) as usize * abreast + column.min(abreast - 1)
    }

    /// The middle of an icon's place in the screen's window. In the drawer, only while that is open.
    fn tray_middle(&self, place: Place) -> Option<(f32, f32)> {
        let n = drawer::slot(place.at, self.tray.gap(place.away).0, self.tray.gap(place.away).1)?;
        if place.away { self.drawer_middle(place) } else { Some(self.on_tray(self.tray.out as usize + n)) }
    }

    /// The same in the drawer, if its group is there.
    fn drawer_middle(&self, place: Place) -> Option<(f32, f32)> {
        let (taken, hole) = self.tray.gap(place.away);
        let (d, n) = (self.tray.drawer.as_ref()?, drawer::slot(place.at, taken, hole)?);
        d.plan.cell(place.away, n).map(|at| (d.at.x + at.x + at.w / 2.0, d.at.y + at.y + at.h / 2.0))
    }

    /// The pencil or an icon in the drawer, within the screen's window.
    pub(super) fn drawer_box(&self, on: Hit) -> Option<Shape> {
        let d = self.tray.drawer.as_ref()?;
        let cell = |n| {
            let place = self.place_of(n);
            d.plan.cell(place.away, place.at)
        };
        let at = match on {
            Hit::Choose(_) => d.plan.button,
            Hit::Choice(n) => cell(n)?,
            Hit::Tray(n) if self.in_drawer(n) => cell(n)?,
            _ => return None,
        };
        Some(Shape { x: d.at.x + at.x, y: d.at.y + at.y, ..at })
    }

    /// Icon `n` of all of them: those on the bar and then those kept away.
    fn place_of(&self, n: usize) -> Place {
        let first = self.tray.signs[0].len();
        Place { away: n >= first, at: if n >= first { n - first } else { n } }
    }

    /// The box of tray icon `n` within the screen's window. (One whose drawer has closed: the arrow's.)
    pub(super) fn tray_cell(&self, n: usize) -> Shape {
        let place = self.place_of(n);
        let side = self.side_of();
        let (w, h) = if place.away { (side, side) } else { self.pair((self.px(self.cell()), self.px(self.high()) / self.abreast() as f32)) };
        self.tray_middle(place).map_or_else(|| self.arrow_box(), |(x, y)| Shape { x: x - w / 2.0, y: y - h / 2.0, w, h, r: 0.0 })
    }

    /// Where tray icon `n` is on the screen, for the program it belongs to.
    pub fn tray_box(&self, n: usize) -> RECT {
        let (cell, screen) = (self.tray_cell(n), self.screen.rect);
        let (left, top) = (screen.left + cell.x as i32, screen.top + cell.y as i32);
        RECT { left, top, right: left + cell.w as i32, bottom: top + cell.h as i32 }
    }

    /// What of the drawer is at that point: an icon, or nothing in particular.
    pub(super) fn hit_drawer(&self, x: f32, y: f32) -> Option<Hit> {
        let within = |at: Shape, x: f32, y: f32| x >= at.x && x < at.x + at.w && y >= at.y && y < at.y + at.h;
        let d = self.tray.drawer.as_ref().filter(|d| within(d.at, x, y))?;
        let (x, y) = (x - d.at.x, y - d.at.y);
        if within(d.plan.button, x, y) {
            return Some(Hit::Choose(!d.sorts));
        }
        let first = self.tray.signs[0].len();
        let on = |away: bool| (0..self.tray.signs[away as usize].len()).find(|n| d.plan.cell(away, *n).is_some_and(|at| within(at, x, y))).map(|n| if away { first + n } else { n });
        let icon = on(false).or_else(|| on(true));
        Some(icon.map_or(Hit::Drawer, |n| if d.sorts { Hit::Choice(n) } else { Hit::Tray(n) }))
    }

    /// What of the tray is that far into the status pill, along the bar and across it. None: it is past the icons.
    pub(super) fn hit_tray(&self, (along, across): (f32, f32)) -> Option<Hit> {
        match self.tray_slot(along - self.before_tray(), across).checked_sub(self.tray.out as usize) {
            None => Some(Hit::Arrow),
            Some(n) => (n < self.tray.signs[0].len()).then_some(Hit::Tray(n)),
        }
    }

    // ---- A press and its moves. Whoever adds another thing to drag to the bar puts it beside these three.

    /// The button went down there. True if it was on one of the tray's icons, which may be the start of a
    /// drag: then the pointer has to be ours until the button comes up.
    pub fn tray_down(&mut self, x: f32, y: f32) -> bool {
        self.tray.held = None;
        let (n, inside) = match self.hit(x, y) {
            Some(Hit::Tray(n)) => (n, self.in_drawer(n)),
            Some(Hit::Choice(n)) => (n, true),
            _ => return false,
        };
        let place = self.place_of(n);
        let middle = if inside { self.drawer_middle(place) } else { self.tray_middle(place) };
        let (Some(sign), Some((mx, my))) = (self.tray.signs[place.away as usize].get(place.at), middle) else { return false };
        self.tray.held = Some(Held { key: sign.key.clone(), start: (x, y), grab: (x - mx, y - my), inside, hold: Hold::Down });
        true
    }

    /// The pointer moved. An icon pressed is taken once it has gone some way, and from there on goes along at
    /// once (a spring would lag behind the hand); the others make room where it would land.
    // ponytail: it stays on its monitor: each monitor's windows are its own.
    pub fn tray_move(&mut self, painter: &Painter, x: f32, y: f32) -> Result<Moved> {
        let (far, half) = (self.px(FAR), self.px(HAND) / 2.0);
        let Some(held) = &self.tray.held else { return Ok(Moved::Not) };
        let (hx, hy) = (x - held.grab.0 - half, y - held.grab.1 - half);
        match &held.hold {
            Hold::Spent => Ok(Moved::Goes),
            Hold::Down if (x - held.start.0).hypot(y - held.start.1) < far => Ok(Moved::Not),
            Hold::Down => {
                let Some(from) = self.tray.find(&held.key) else { return Ok(Moved::Not) };
                let icon = &self.tray.signs[from.away as usize][from.at].icon;
                let (side, small) = (2.0 * half, self.px(SMALL));
                let hand = Surface::new(painter, side as u32, side as u32)?;
                let (w, h) = ((icon.w as f32).min(small), (icon.h as f32).min(small));
                hand.paint(|dc| {
                    fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: self.round(ROUND) }, HELD)?;
                    picture(dc, &icon.bgra, (icon.w, icon.h), (((side - w) / 2.0).round(), ((side - h) / 2.0).round()), (w, h))
                })?;
                hand.place(hx, hy)?;
                self.screen.over(hand.visual())?;
                hand.enter(0.0, 0.0)?;
                if let Some(held) = &mut self.tray.held {
                    held.hold = Hold::Drag { from, to: from, hand };
                }
                self.press(None)?;
                self.seat(painter)?;
                Ok(Moved::Taken)
            }
            Hold::Drag { from, to, hand } => {
                hand.place(hx, hy)?;
                let was = (*to, held.inside);
                let now = self.tray_over(x, y).unwrap_or((*from, from.away));
                self.pointer = Some((x, y));
                if now != was {
                    if let Some(Held { hold: Hold::Drag { to, .. }, inside, .. }) = &mut self.tray.held {
                        (*to, *inside) = now;
                    }
                    self.seat(painter)?;
                }
                Ok(Moved::Goes)
            }
        }
    }

    /// The button came up. None: it was no drag, so it is a click. Else what was let go and where, or nothing
    /// if it goes back to where it was (as anywhere that is neither the drawer nor the pill). The next
    /// [`Bar::sign`] takes it there.
    pub fn tray_up(&mut self) -> Option<(String, Option<Stowed>)> {
        let held = self.tray.held.take()?;
        let (from, to, hand) = match held.hold {
            Hold::Down => return None,
            Hold::Spent => return Some((held.key, None)),
            Hold::Drag { from, to, hand } => (from, to, hand),
        };
        let before = self.tray.signs[to.away as usize].iter().filter(|s| s.key != held.key).nth(to.at).map(|s| s.key.clone());
        self.tray.landing = Some((held.key.clone(), hand, held.inside));
        let dropped = (to != from).then(|| Stowed { key: held.key.clone(), away: to.away, before });
        Some((held.key, dropped))
    }

    /// The button was found up, or the pointer went: what is in the hand goes back.
    pub fn tray_lost(&mut self) {
        if self.tray.let_go() {
            crate::tray_changed();
        }
        self.tray.held = None;
    }

    /// Where the icon in the hand would land with the pointer there, on the pill or in the drawer; and whether it is over that.
    fn tray_over(&self, x: f32, y: f32) -> Option<(Place, bool)> {
        let (near, status) = (self.px(NEAR), self.shapes()[3]);
        let ((from, long), (along, deep)) = (self.run(status), self.screen.point((x, y)));
        if deep >= self.screen.lay(status).y - near && along >= from && along < from + long {
            // (The first cell is the arrow's.)
            let n = self.tray_slot(along - from - self.before_tray(), self.pair((x - status.x, y - status.y)).1);
            return Some((Place { away: false, at: n.max(1).min(self.tray.others(false) + 1) - 1 }, false));
        }
        let d = self.tray.drawer.as_ref().filter(|Drawer { at, .. }| x >= at.x - near && x < at.x + at.w + near && y >= at.y - near && y < at.y + at.h + near)?;
        let (x, y) = (x - d.at.x, y - d.at.y);
        let away = d.plan.away_at(y);
        let at = drawer::landing(x - d.plan.edge, y - d.plan.tops[away as usize]?, d.plan.side, d.plan.columns, self.tray.others(away));
        Some((Place { away, at }, true))
    }

    /// Where the arrow, each icon that can be seen, the system's signs and the drawer are: for trials.
    pub(super) fn tray_places(&self) -> Vec<(String, (f32, f32))> {
        let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
        let mut all = vec![("arrow".to_string(), middle(self.arrow_box()))];
        all.extend(self.tray.at().map(|d| ("drawer".to_string(), middle(d))));
        all.extend(self.drawer_box(Hit::Choose(true)).map(|at| ("pencil".to_string(), middle(at))));
        for (away, signs) in [false, true].into_iter().zip(&self.tray.signs) {
            all.extend(signs.iter().enumerate().filter_map(|(at, s)| Some((s.key.clone(), self.tray_middle(Place { away, at })?))));
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::super::seen::Seen;
    use super::*;
    use lumbak_core::settings::{Look, Settings};

    const LOOKS: [Look; 6] = [Look::Islands, Look::Base, Look::Windows11, Look::Windows10, Look::Windows81, Look::Windows7];
    const EDGES: [Edge; 4] = [Edge::Bottom, Edge::Top, Edge::Left, Edge::Right];

    fn icons(range: std::ops::Range<usize>, scale: f32) -> Vec<Sign> {
        let side = (16.0 * scale).round() as u32;
        let of = |n: usize| [[235, 235, 235], [90, 200, 120], [60, 130, 240], [250, 150, 90], [110, 80, 230]][n % 5];
        range.map(|n| Sign { key: format!("icon {n}"), icon: Arc::new(Icon { w: side, h: side, bgra: (0..side * side).flat_map(|_| { let [b, g, r] = of(n); [b, g, r, 255] }).collect() }) }).collect()
    }

    /// A bar with so many icons on it and so many kept away, and its drawer open.
    fn open(look: Look, edge: Edge, scale: f32, shown: usize, hidden: usize) -> Result<Seen> {
        let mut t = Seen::with(Settings { look, position: edge, ..Settings::default() }, scale)?;
        t.bar.sign(&t.painter, [icons(0..shown, scale), icons(shown..shown + hidden, scale)], "\u{E839}\u{E767}")?;
        t.bar.drawer(&t.engine, &t.painter)?;
        Ok(t)
    }

    /// What the loop does with it, without its files.
    fn give(t: &mut Seen, there: &Stowed) -> Result<()> {
        let mut all = t.bar.tray.signs.clone();
        let one = all.iter_mut().find_map(|group| group.iter().position(|s| s.key == there.key).map(|n| group.remove(n))).unwrap();
        let group = &mut all[there.away as usize];
        let at = there.before.as_ref().and_then(|b| group.iter().position(|s| s.key == *b)).unwrap_or(group.len());
        group.insert(at, one);
        let system = t.bar.system.clone();
        t.bar.sign(&t.painter, all, &system)
    }

    fn middle(at: Shape) -> (f32, f32) {
        (at.x + at.w / 2.0, at.y + at.h / 2.0)
    }

    #[test]
    fn the_check_is_where_the_pencil_was_and_the_hidden_icons_stay() -> Result<()> {
        for (look, edge, scale) in LOOKS.into_iter().flat_map(|l| EDGES.map(|e| (l, e))).flat_map(|(l, e)| [1.0, 1.5].map(|s| (l, e, s))) {
            let mut t = open(look, edge, scale, 5, 6)?;
            let what = format!("{look:?} {edge:?} {scale}");
            let (pencil, icon) = (t.bar.drawer_box(Hit::Choose(true)).unwrap(), t.bar.drawer_box(Hit::Tray(6)).unwrap());
            let at = middle(pencil);
            assert!(t.bar.hit(at.0, at.1) == Some(Hit::Choose(true)), "{what}");
            t.bar.sort_icons(&t.painter, true)?;
            let all = t.bar.tray.at().unwrap();
            assert!(all.x >= 0.0 && all.y >= 0.0 && all.y + all.h <= t.bar.screen.size().1, "{what}: {all:?}");
            // (Windows 7's link is at the foot, which goes down as a sheet at the top grows.)
            if (look, edge) != (Look::Windows7, Edge::Top) {
                assert!(t.bar.hit(at.0, at.1) == Some(Hit::Choose(false)), "{what}");
                assert_eq!(middle(t.bar.drawer_box(Hit::Choice(6)).unwrap()), middle(icon), "{what}");
            }
            for n in 0..11 {
                let at = middle(t.bar.drawer_box(Hit::Choice(n)).unwrap());
                assert!(t.bar.hit(at.0, at.1) == Some(Hit::Choice(n)), "{what}: {n}");
            }
            t.bar.sort_icons(&t.painter, false)?;
            assert_eq!(middle(t.bar.drawer_box(Hit::Choose(true)).unwrap()), at, "{what}");
        }
        Ok(())
    }

    #[test]
    fn a_click_takes_an_icon_to_the_other_group_and_back() -> Result<()> {
        let mut t = open(Look::Islands, Edge::Bottom, 1.0, 2, 5)?;
        t.bar.sort_icons(&t.painter, true)?;
        let (check, first) = (t.bar.drawer_box(Hit::Choose(false)).unwrap(), t.bar.drawer_box(Hit::Choice(2)).unwrap());
        let visual = |t: &Seen, key: &str| t.bar.tray.drawer.as_ref().unwrap().cells.iter().find(|c| c.sign.key == key).unwrap().body.surface().visual().clone();
        let was = visual(&t, "icon 2");
        let there = t.bar.to_the_other(2).unwrap();
        assert!((&*there.key, there.away) == ("icon 2", false));
        give(&mut t, &there)?;
        assert!(t.bar.tray.find("icon 2") == Some(Place { away: false, at: 2 }) && t.bar.tray.wide() == 4);
        assert!(visual(&t, "icon 2") == was, "it travels: it is the same one");
        // One row less of them now, and none went from under the pointer: the next one is where that was.
        assert_eq!((middle(t.bar.drawer_box(Hit::Choose(false)).unwrap()), t.bar.drawer_box(Hit::Choice(3)).unwrap()), (middle(check), first));
        let back = t.bar.to_the_other(2).unwrap();
        give(&mut t, &back)?;
        assert!(t.bar.tray.find("icon 2") == Some(Place { away: true, at: 4 }));
        Ok(())
    }

    #[test]
    fn with_none_hidden_the_arrow_is_the_way_to_the_mode() -> Result<()> {
        let mut t = open(Look::Islands, Edge::Bottom, 1.0, 2, 0)?;
        assert!(t.bar.tray.out && t.bar.tray.wide() == 3);
        let words = |t: &Seen| t.bar.tray.drawer.as_ref().unwrap().words.iter().map(|w| w.0).collect::<Vec<_>>();
        assert!(words(&t).contains(&Word::Nothing(true)));
        t.bar.sort_icons(&t.painter, true)?;
        for _ in 0..2 {
            let there = t.bar.to_the_other(0).unwrap();
            give(&mut t, &there)?;
        }
        let now = words(&t);
        assert!(now.contains(&Word::Name(false)) && now.contains(&Word::Nothing(false)) && !now.contains(&Word::Nothing(true)));
        t.bar.sign(&t.painter, Default::default(), "")?;
        assert!(!t.bar.tray.out, "no icon at all");
        Ok(())
    }

    #[test]
    fn an_icon_is_dragged_from_group_to_group() -> Result<()> {
        for edge in EDGES {
            let mut t = open(Look::Islands, edge, 1.0, 3, 3)?;
            t.bar.sort_icons(&t.painter, true)?;
            let drag = |t: &mut Seen, from: usize, to: usize| -> Result<Option<Stowed>> {
                let at = middle(t.bar.drawer_box(Hit::Choice(from)).unwrap());
                assert!(t.bar.tray_down(at.0, at.1));
                assert!(t.bar.tray_move(&t.painter, at.0 + 10.0, at.1)? == Moved::Taken);
                let to = middle(t.bar.drawer_box(Hit::Choice(to)).unwrap());
                t.bar.tray_move(&t.painter, to.0, to.1)?;
                Ok(t.bar.tray_up().unwrap().1)
            };
            let there = drag(&mut t, 4, 1)?.unwrap();
            assert!((&*there.key, there.away, there.before.as_deref()) == ("icon 4", false, Some("icon 1")), "{edge:?}");
            give(&mut t, &there)?;
            let there = drag(&mut t, 0, 4)?.unwrap();
            assert!((&*there.key, there.away, there.before.as_deref()) == ("icon 0", true, Some("icon 3")), "{edge:?}");
            give(&mut t, &there)?;
            assert!(!t.bar.drawer_done("icon 0") && t.bar.sorting());
        }
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`): as it opens, in the mode, an icon on its way, and with none hidden.
    #[test]
    fn it_is_seen() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        for (look, edge, scale) in LOOKS.into_iter().flat_map(|l| [(l, Edge::Bottom, 1.0), (l, Edge::Bottom, 1.5), (l, Edge::Top, 1.0), (l, Edge::Left, 1.0)]) {
            let mut t = open(look, edge, scale, 3, 6)?;
            let name = |what: &str| format!("drawer-{look:?}-{edge:?}-{}-{what}", scale * 100.0);
            let shot = |t: &Seen, what: &str, ms| lumbak_compose::shot(&t.bar.screen, ms)?.keep(&name(what)).map_err(windows::core::Error::from);
            t.bar.point(Some(middle(t.bar.drawer_box(Hit::Choose(true)).unwrap())))?;
            shot(&t, "1-rest", 500)?;
            t.bar.sort_icons(&t.painter, true)?;
            if edge == Edge::Bottom {
                shot(&t, "2-comes", 60)?;
            }
            t.bar.point(Some(middle(t.bar.drawer_box(Hit::Choice(4)).unwrap())))?;
            shot(&t, "3-mode", 500)?;
            if edge != Edge::Bottom {
                continue;
            }
            let there = t.bar.to_the_other(4).unwrap();
            give(&mut t, &there)?;
            shot(&t, "4-goes", 60)?;
            shot(&t, "5-gone", 500)?;
            while !t.bar.tray.signs[1].is_empty() {
                let there = t.bar.to_the_other(t.bar.tray.signs[0].len()).unwrap();
                give(&mut t, &there)?;
            }
            shot(&t, "6-none", 500)?;
            t.bar.sort_icons(&t.painter, false)?;
            shot(&t, "7-rest-none", 500)?;
        }
        Ok(())
    }
}
