//! The tray's icons: on the status pill, before the system's signs, those the user has there; behind an
//! arrow at their left the ones kept away, in a drawer: a glass that grows out of the arrow with them in
//! rows, and goes back into it. An icon is dragged from one to the other, or to another place in its own.
//!
//! Each icon is a surface painted once, when it comes or its picture changes. The one in the user's hand is
//! moved by the compositor to where the pointer is, and the others slide to make room: a drag paints nothing.
//! What a press and its moves mean is all in [`Bar::tray_down`], [`Bar::tray_move`] and [`Bar::tray_up`]; where
//! an icon lands is decided by `lumbak_core::drawer`. Closed, the drawer is nothing: no surface and no timer.
//!
//! An icon can be hidden too: then it is neither there nor on the bar. The pencil at the drawer's head (in Windows 7's, the link
//! at its foot) has the hidden ones come, in a group of their own, and a click on one takes it to the other
//! ([`Bar::sort_icons`]). What was there stays where it is: the group that comes does so on the side away from the bar, and the
//! pencil is a check in its own place.
mod tray;
mod places;
mod hand;

pub(in crate::bar) use tray::Tray;
use tray::Drawer;
use hand::{Held, Hold};
pub use hand::Moved;
use crate::bar::*;
use lumbak_compose::{Piece, Pin, Stand, Swing};
use lumbak_core::drawer::{self, COLUMNS, Group, Place};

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
pub(in crate::bar) const ARROW: [skin::Drawing; 4] = [skin::Drawing::Glyph("\u{E70E}"), skin::Drawing::Glyph("\u{E70D}"), skin::Drawing::Glyph("\u{E76C}"), skin::Drawing::Glyph("\u{E76B}")];

/// A menu bar's: those kept away unfold in it, at the arrow's left.
pub(in crate::bar) const UNFOLD: [skin::Drawing; 4] = [skin::Drawing::Glyph("\u{E76B}"); 4];

/// An icon of the tray as the loop knows it. `key` tells it from any other.
#[derive(Clone)]
pub struct Sign {
    pub key: String,
    pub icon: Drawn,
}

/// What it shows: its program's picture, or one of the system's signs, which on a bar of ours are among the icons.
#[derive(Clone)]
pub enum Drawn {
    Icon(Arc<Icon>),
    Glyph(char),
}

impl Drawn {
    /// Not another picture, for it not to be painted again.
    pub fn same(&self, other: &Drawn) -> bool {
        match (self, other) {
            (Drawn::Icon(a), Drawn::Icon(b)) => Arc::ptr_eq(a, b),
            (Drawn::Glyph(a), Drawn::Glyph(b)) => a == b,
            _ => false,
        }
    }
}

impl Sign {
    /// It is one of the system's.
    fn is_system(&self) -> bool {
        matches!(self.icon, Drawn::Glyph(_))
    }
}

/// With what they are painted.
pub struct Pens<'a> {
    painter: &'a Painter,
    glyph: Text,
    scale: f32,
    flat: bool,
}

impl<'a> Pens<'a> {
    /// For a window of ours, with that pen for the signs.
    pub(in crate::bar) fn of(painter: &'a Painter, glyph: Text, scale: f32) -> Self {
        Pens { painter, glyph, scale, flat: false }
    }

    pub(in crate::bar) fn draw(&self, dc: &Context, face: &Drawn, at: Shape) -> Result<()> {
        match face {
            Drawn::Icon(icon) => fitted(dc, icon, (SMALL * self.scale).round(), at),
            Drawn::Glyph(sign) => match crate::feeds::writing::letters(*sign) {
                Some(says) => self.letters(&says)?.centred(dc, &says, at),
                None => self.glyph.centred(dc, sign.encode_utf8(&mut [0; 4]), at),
            },
        }
    }

    /// What the user writes with is in letters, or in one bigger sign.
    fn letters(&self, says: &str) -> Result<Text> {
        let size = (if says.chars().count() == 1 { 13.0 } else { 10.5 } * self.scale).round();
        if self.flat { Text::named(self.painter, "Segoe UI", size, 400, WHITE) } else { Text::new(self.painter, size, 600, WHITE) }
    }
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
    /// The name of a group, while what is hidden is chosen; and, with nothing in it, a dashed box that says what is done there.
    Name(Group),
    Here(Group),
    /// The same out of the mode, while an icon is dragged; and that there is nothing in it.
    Drop,
    Nothing,
    Pencil,
    Check,
    /// Windows 7's link, and what it is in the mode.
    Customize,
    Done,
}

impl Word {
    fn says(self) -> &'static str {
        match self {
            Word::Title => crate::say("More icons", "Más iconos"),
            Word::Name(Group::Hidden) => crate::say("Hidden", "Ocultos"),
            Word::Name(_) => crate::say("Visible", "Visibles"),
            Word::Here(Group::Hidden) => crate::say("Drag here to hide", "Arrastra para ocultar"),
            Word::Here(_) => crate::say("Drag here to show", "Arrastra para mostrar"),
            Word::Nothing => crate::say("No icons", "Ningún icono"),
            Word::Drop => crate::say("Drop it here to keep it", "Suéltalo aquí para guardarlo"),
            Word::Pencil => "\u{E70F}",
            Word::Check => "\u{E73E}",
            Word::Customize => crate::say("Customize…", "Personalizar…"),
            Word::Done => crate::say("Done", "Listo"),
        }
    }

    /// Whether it stands in the middle of a dashed box, as big as the room of its group.
    fn boxed(self) -> bool {
        matches!(self, Word::Here(_) | Word::Drop)
    }
}

/// Where all of the drawer goes, px from its top left corner.
#[derive(Default)]
struct Plan {
    size: (f32, f32),
    edge: f32,
    side: f32,
    columns: usize,
    /// The top of each group's icons, by its number: never the bar's, and the hidden ones only in the mode.
    tops: [Option<f32>; 3],
    /// Where the lower group begins.
    parts: f32,
    /// What starts the mode and ends it.
    button: Shape,
    words: Vec<(Word, Shape)>,
}

impl Plan {
    /// Cell `n` of a group, if that is there.
    fn cell(&self, group: Group, n: usize) -> Option<Shape> {
        let (column, row) = ((n % self.columns) as f32, (n / self.columns) as f32);
        Some(Shape { x: self.edge + self.side * column, y: self.tops[group as usize]? + self.side * row, w: self.side, h: self.side, r: 0.0 })
    }

    /// Whose that height is.
    fn group_at(&self, y: f32) -> Group {
        match self.tops {
            [_, Some(seen), Some(hidden)] if (y >= self.parts) == (hidden > seen) => Group::Hidden,
            _ => Group::Drawer,
        }
    }
}

/// An icon was let go somewhere else than where it was: in that group, before that other one or last.
pub struct Stowed {
    pub key: String,
    pub group: Group,
    pub before: Option<String>,
}

/// How many rows so many icons take: with none, the one that says so.
fn drawer_rows(icons: usize, columns: usize) -> usize {
    icons.max(1).div_ceil(columns)
}

/// How long what is let go is on its way to its place, in ms.
const LANDS: u32 = 120;

/// `cells` become those of `signs` that have a slot: the ones there slide to theirs, one that comes is made (`new`) and fades
/// in, one that goes fades out (they are given back), and only one whose picture is another is painted.
fn sync(landing: Option<&str>, cells: &mut Vec<Cell>, signs: &[Sign], (size, pens): ((f32, f32), &Pens), swing: Swing, slot: impl Fn(usize) -> Option<(f32, f32)>, new: impl Fn(u32, u32) -> Result<Body>) -> Result<Vec<Body>> {
    let mut before = std::mem::take(cells);
    let paint = |surface: &Surface, face: &Drawn| surface.paint(|dc| pens.draw(dc, face, Shape::of(size.0, size.1, 0.0)));
    for (i, sign) in signs.iter().enumerate() {
        let Some(at) = slot(i) else { continue };
        let there = before.iter().position(|c| c.sign.key == sign.key).map(|n| before.swap_remove(n));
        let body = match there {
            Some(cell) => {
                if cell.at != at {
                    cell.body.slide(at, swing)?;
                }
                if !cell.sign.icon.same(&sign.icon) {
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
    /// On a bar of ours the system's signs are among the tray's icons, each where the user puts it. (A menu bar has them at its end, and
    /// Windows' own looks as Windows does.)
    pub fn mixed(&self) -> bool {
        !self.flat() && !self.is_menu()
    }

    /// The system's signs as icons of the tray, on a bar that has them so.
    pub fn own_signs(&self, system: &str) -> Vec<Sign> {
        let all = system.chars().filter(|_| self.mixed());
        all.map(|c| Sign { key: format!("{}{}", drawer::SIGN, flyout::kind(c)), icon: Drawn::Glyph(c) }).collect()
    }

    fn tray_pens<'a>(&self, painter: &'a Painter) -> Pens<'a> {
        Pens { painter, glyph: self.flat.as_ref().map_or(&self.glyph, |f| &f.glyph).clone(), scale: self.screen.scale, flat: self.flat() }
    }

    /// The tray's icons are these, by group, and `system` the glyphs after them, if they aren't among those. Paints only
    /// what changed. One just let go arrives here, wherever the lists say it is.
    pub fn sign(&mut self, painter: &Painter, tray: [Vec<Sign>; 3], system: &str) -> Result<()> {
        if !self.holds_part(Part::Status) {
            return Ok(());
        }
        let (mut tray, system) = if self.has_tray() { (tray, system) } else { Default::default() };
        for sign in self.own_signs(system) {
            if !tray.iter().flatten().any(|one| one.key == sign.key) { tray[0].push(sign) }
        }
        let all;
        let system = if self.is_menu() && !system.is_empty() { all = format!("{}{}{}", system.trim_end_matches([mac::SEEK, mac::CONTROLS]), mac::SEEK, mac::CONTROLS); &all } else { system };
        let same = |a: &[Sign], b: &[Sign]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.key == b.key && a.icon.same(&b.icon));
        let still = system == self.system;
        if still && self.tray.landing.is_none() && tray.iter().zip(&self.tray.signs).all(|(a, b)| same(a, b)) {
            return Ok(());
        }
        if !still {
            self.system = system.to_string();
        }
        if !still && !self.mixed() {
            let (sign, h, abreast) = (self.px(self.sign_wide()), self.px(self.high()), self.abreast());
            let (w, high) = self.pair(((sign * system.chars().count().div_ceil(abreast) as f32).max(1.0), h));
            self.signs.resize(w as u32, high as u32)?;
            let (pens, across) = (self.tray_pens(painter), h / abreast as f32);
            self.signs.paint(|dc| {
                for (i, c) in system.chars().enumerate() {
                    if c == mac::CONTROLS {
                        self.control_sign(dc, (sign * i as f32, 0.0), (sign, h))?;
                        continue;
                    }
                    let ((x, y), (cw, ch)) = (self.pair((sign * (i / abreast) as f32, across * (i % abreast) as f32)), self.pair((sign, across)));
                    pens.draw(dc, &Drawn::Glyph(if c == mac::SEEK { '\u{E721}' } else { c }), Shape { x, y, w: cw, h: ch, r: 0.0 })?;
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
                    let others = self.tray.signs[to.group as usize].len() - (place.group == to.group) as usize;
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
        let (cell, h, pens) = (self.px(self.cell()), self.px(self.high()), self.tray_pens(painter));
        // (With none in the drawer too: it is where what is hidden is chosen.)
        let any = if self.is_menu() { !self.tray.of(Group::Drawer).is_empty() } else { self.tray.signs.iter().flatten().any(|one| !one.is_system()) };
        let out = any || self.tray.dragging() && !self.drags_sign();
        self.tray.spread &= out;
        if out != std::mem::replace(&mut self.tray.out, out) {
            self.tray.arrow.fade(if out { 1.0 } else { 0.0 })?;
        }
        let landing = self.tray.landing.as_ref().map(|(key, ..)| &**key);
        let (taken, hole) = self.tray.gap(Group::Bar);
        // (After the arrow. At a side they may be two abreast.)
        let (screen, abreast) = (self.screen.edge, self.abreast());
        let across = h / abreast as f32;
        let away = if self.tray.spread { self.tray.of(Group::Drawer).len() } else { 0 };
        let (before, theirs) = (self.tray.before(), self.tray.gap(Group::Drawer));
        let slot = |i: usize| match i.checked_sub(away) {
            None => drawer::slot(i, theirs.0, theirs.1).map(|n| (cell * (n as f32 - before as f32), 0.0)),
            Some(i) => drawer::slot(i, taken, hole).map(|n| {
                let n = n + out as usize;
                screen.pair((cell * (n / abreast) as f32, across * (n % abreast) as f32))
            }),
        };
        let seen: Vec<Sign> = self.tray.of(Group::Drawer)[..away].iter().chain(self.tray.of(Group::Bar)).cloned().collect();
        let left = self.tray.left.visual().Children()?;
        let loose = |w, h| {
            let surface = Surface::new(painter, w, h)?;
            left.InsertAtTop(surface.visual())?;
            Ok(Body::Loose(surface))
        };
        let mut gone = sync(landing, &mut self.tray.cells, &seen, (screen.pair((cell, across)), &pens), Swing::alone(), slot, loose)?;
        if let Some(mut drawer) = self.tray.drawer.take() {
            let left = self.seat_drawer(painter, &mut drawer);
            self.tray.drawer = Some(drawer);
            gone.extend(left?);
        }
        gone.into_iter().for_each(|body| self.bin(body));
        let lit = match &self.tray.held {
            // (Where the one in the hand would land, but on a word.)
            Some(Held { hold: Hold::Drag { to, .. }, inside: true, .. }) => self.tray.drawer.as_ref().filter(|d| d.sorts || self.tray.others(Group::Drawer) > 0).and_then(|d| d.plan.cell(to.group, to.at)),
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
            // (Smaller and fainter than the name of the group over it, which is written as the title it takes the place of.)
            _ if word.boxed() => {
                let (size, ink) = (self.px(11.0), if self.aero() { flyout::GREY } else { WHITE });
                let ink = Color { A: if self.aero() { 190 } else { 120 }, ..ink };
                if self.flat() { Text::plain(painter, size, 400, ink)? } else { Text::new(painter, size, 400, ink)? }
            }
            Word::Name(_) if !self.aero() => self.face.clone(),
            _ if self.aero() => self.dim.tinted(flyout::GREY),
            _ => self.dim.clone(),
        })
    }

    /// Where all of the drawer goes, with at least `held` rows of those that aren't hidden.
    fn plan_drawer(&self, painter: &Painter, sorts: bool, held: usize) -> Result<Plan> {
        let (aero, edge, side, columns, band) = (self.aero(), self.edge_of(), self.side_of(), self.columns(), self.band());
        let (inset, line) = (((side - self.px(SMALL)) / 2.0).round(), self.px(if aero { HEAD_7 } else { HEAD }));
        let (bw, bh) = (self.px(BUTTON.0), self.px(BUTTON.1));
        let size = |word: Word| self.drawer_pen(painter, word)?.measure(word.says()).map(|(w, h)| (w.ceil(), h.ceil()));
        // What says there is nothing in a group.
        let empty = |group: Group| match (sorts, self.tray.dragging()) {
            (false, true) => (self.tray.others(group) == 0).then_some(Word::Drop),
            (true, _) => (self.tray.room(group) == 0).then_some(Word::Here(group)),
            _ => (self.tray.room(group) == 0).then_some(Word::Nothing),
        };
        let (title, links) = (size(Word::Title)?.0, if aero { [size(Word::Customize)?, size(Word::Done)?] } else { Default::default() });
        // (As wide in the mode as out of it: its button is at the right.)
        let mut w = (side * columns as f32).max(if aero { links[0].0.max(links[1].0) } else { inset + title + bw });
        let order = match (sorts, self.screen.edge) {
            (false, _) => &[Group::Drawer][..],
            (true, Edge::Top) => &[Group::Drawer, Group::Hidden],
            (true, _) => &[Group::Hidden, Group::Drawer],
        };
        for word in order.iter().filter_map(|group| empty(*group)) {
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
        for group in order.iter().copied() {
            plan.parts = y;
            if sorts || !aero {
                word(&mut plan, if sorts { Word::Name(group) } else { Word::Title }, edge + inset, y, line)?;
                if group == Group::Drawer && !aero {
                    plan.button = Shape { x: w - edge - bw, y, w: bw, h: bh, r: self.round(BUTTON.1 / 2.0) };
                    let (sign, at) = (if sorts { Word::Check } else { Word::Pencil }, plan.button);
                    word(&mut plan, sign, at.x + ((bw - size(sign)?.0) / 2.0).round(), y, bh)?;
                }
                y += line;
            }
            plan.tops[group as usize] = Some(y);
            let room = side * drawer_rows(self.tray.room(group), columns).max(if group == Group::Drawer { held } else { 1 }) as f32;
            match empty(group) {
                Some(says) if says.boxed() => {
                    let air = self.px(2.0);
                    plan.words.push((says, Shape { x: edge + air, y: y + air, w: w - 2.0 * (edge + air), h: room - 2.0 * air, r: self.round(ROUND - 2.0) }));
                }
                Some(says) => word(&mut plan, says, edge + inset, y, side)?,
                None => {}
            }
            y += room;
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
        d.held = if d.sorts { d.held.max(drawer_rows(self.tray.room(Group::Drawer), self.columns())) } else { 0 };
        d.plan = self.plan_drawer(painter, d.sorts, d.held)?;
        let (wide, high) = d.plan.size;
        let r = if self.flat() { self.curve(Kind::Drawer) } else { self.corner(self.edge_of() + self.px(ROUND)) };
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

        let hidden = if d.sorts { self.tray.of(Group::Hidden) } else { &[] };
        let signs: Vec<Sign> = hidden.iter().chain(self.tray.of(Group::Drawer)).cloned().collect();
        let slot = |i: usize| {
            let (group, i) = i.checked_sub(hidden.len()).map_or((Group::Hidden, i), |i| (Group::Drawer, i));
            let (taken, hole) = self.tray.gap(group);
            d.plan.cell(group, drawer::slot(i, taken, hole)?).map(|at| (at.x, at.y - high))
        };
        let landing = self.tray.landing.as_ref().map(|(key, ..)| &**key);
        let mut gone = sync(landing, &mut d.cells, &signs, ((d.plan.side, d.plan.side), &self.tray_pens(painter)), swing, slot, |w, h| d.stand.piece(w, h).map(Body::Stood))?;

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
                    piece.surface.paint(|dc| {
                        if !word.boxed() {
                            return pen.draw(dc, word.says(), 0.0, 0.0, f32::MAX);
                        }
                        let ink = pen.colour();
                        lumbak_compose::dashed(dc, Shape::of(at.w.floor(), at.h.floor(), at.r), Color { A: ink.A / 3 * 2, ..ink }, self.px(1.0).max(1.0))?;
                        pen.centred(dc, word.says(), at.own())
                    })?;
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
                d.plan.cell(place.group, place.at)
            }
            _ => None,
        }
    }

    /// The light goes there, or out.
    fn shine_drawer(&mut self, lit: Option<Shape>) -> Result<()> {
        let round = if self.aero() { self.px(3.0) } else { self.round(ROUND) };
        let Some(d) = self.tray.drawer.as_mut() else { return Ok(()) };
        // (Counted from the foot, as all there. It is as round as what it is under.)
        let at = lit.map(|at| Shape { y: at.y - d.plan.size.1, r: if at == d.plan.button { at.r } else { round }, ..at });
        pointer::follow(&d.light, std::mem::replace(&mut d.lit, lit.is_some()), lit.is_some(), at)
    }

    /// The drawer has the hidden icons too, and a click hides one or brings it back; or it is as it was.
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

    /// Icon `n` hidden, wherever it was, or back in the drawer; last there: what a click makes of it in that mode.
    pub fn to_the_other(&self, n: usize) -> Option<Stowed> {
        let place = self.place_of(n);
        let group = if place.group == Group::Hidden { Group::Drawer } else { Group::Hidden };
        Some(Stowed { key: self.tray.of(place.group).get(place.at)?.key.clone(), group, before: None })
    }

    /// The pointer is on that.
    pub(in crate::bar) fn point_drawer(&mut self, hit: Option<Hit>) -> Result<()> {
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

    /// In a menu bar those kept away unfold there, or go.
    pub fn spread_tray(&mut self, painter: &Painter) -> Result<()> {
        self.tray.spread ^= true;
        self.tray.arrow.turn(if self.tray.spread { 180.0 } else { 0.0 })?;
        self.seat(painter)
    }

    pub fn tray_spread(&self) -> bool {
        self.tray.spread
    }

    /// The drawer grows out of its arrow, in place of any panel. By a drag, it is there for that one icon.
    pub fn drawer(&mut self, engine: &Engine, painter: &Painter) -> Result<()> {
        self.open(Some(Panel::Drawer))?;
        let from = self.arrow_box();
        let light = Plate::new(painter, Shape::of(0.0, 0.0, self.round(ROUND)), LIGHT)?;
        let light = if self.aero() { light.coated(&flyout::HOT)? } else { light };
        light.visual().SetOpacity(0.0)?;
        let nowhere = Shape::default();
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
    pub(in crate::bar) fn drawer_away(&mut self) -> Result<()> {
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
        let (empty, on_bar) = (self.tray.of(Group::Drawer).is_empty(), self.tray.find(key).is_none_or(|p| p.group == Group::Bar));
        self.tray.drawer.as_mut().is_some_and(|d| !d.sorts && (empty || (std::mem::take(&mut d.by_drag) && on_bar)))
    }

    /// Whether that icon is one of the drawer's, which is open.
    pub fn in_drawer(&self, n: usize) -> bool {
        self.tray.drawer.is_some() && self.place_of(n).group != Group::Bar
    }

    /// Whether what the pointer rests on may say what it is: not with a panel out, which would be under the
    /// words, but for what is in the drawer and the big player's buttons.
    pub fn tells(&self, on: Hit) -> bool {
        match self.open {
            // (A day, what there is on it.)
            _ if let Some(day) = Self::day_of(on) => crate::feeds::plan::says(day).is_some(),
            _ if matches!(on, Hit::Quick(..) | Hit::Found(_) | Hit::Choose(_) | Hit::Home(Spot::Plan(_) | Spot::Daily)) => self.sign_says(on).is_some() || self.mailbox_said(on).is_some(),
            None => true,
            Some(Panel::Home | Panel::Month | Panel::Widget(Widget::Notes)) if matches!(on, Hit::Home(Spot::Tile(lumbak_core::quick::Tile::Quiet | lumbak_core::quick::Tile::Mail) | Spot::Clear | Spot::Settings)) => true,
            Some(_) if matches!(on, Hit::Home(spot @ (Spot::Group(_) | Spot::Whole(_))) if self.said_of(spot).is_some()) => true,
            // (Not what the panel grew out of, which is all of it where there is nothing else.)
            Some(Panel::Widget(widget)) => on != Hit::Widget(widget) && on == widget::button_of(widget).0,
            Some(Panel::Home) => matches!(on, Hit::Home(spot) if spot == Spot::Own || self.said_of(spot).is_some()),
            Some(Panel::Drawer) => matches!(on, Hit::Choice(_)) || matches!(on, Hit::Tray(n) if self.in_drawer(n)),
            _ => false,
        }
    }

    /// The address of the mailbox whose button that is, which only has its provider's logo.
    pub fn mailbox_said(&self, on: Hit) -> Option<String> {
        let Hit::Quick(Spot::Mail(quick::Act::Only(n)), _) = on else { return None };
        self.sign_at(on)?;
        self.quick.mailbox(n)
    }

    /// Whether it is Windows 7's bar, with its glass.
    pub fn aero(&self) -> bool {
        self.skin().is_some_and(|s| s.aero())
    }

    // ---- A press and its moves. Whoever adds another thing to drag to the bar puts it beside these three.
}

#[cfg(test)]
mod tests;
