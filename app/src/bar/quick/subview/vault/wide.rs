//! The passwords seen bigger, in the same panel: what can be looked at by itself at the left (the favourites, each kind, the folders, the
//! organisations and what they share), the list in the middle, and at the right the page there is. Where there is no room for the three, the list
//! and the page take turns, as in the small view.
//!
//! The list and the page are each as wide as the small view, and laid by the same code: a [`Body`] goes from one place to another with what it
//! has, and nothing is painted again. The panel stays as high as it was, for what makes it small again to be under the pointer still.
use super::page::{PRESS, key, said};
use super::*;
use crate::bar::quick::subview::notes::WIDE_OPEN;
use lumbak_core::vault::find::Shelf;
use lumbak_core::vault::{Place, Sort};

/// The columns there are now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::bar) enum Cols {
    #[default]
    One,
    /// The shelves, and the list or the page.
    Two,
    Three,
}

/// Between two columns; how wide the first is, for the three to be as wide as the notes are; and where the other two start. (Each has the panel's
/// edge at its sides, over that of the next.)
const APART: f32 = 12.0;
const SHELVES: f32 = WIDE_OPEN - 2.0 * WIDE + 3.0 * EDGE - 2.0 * APART;
const LIST: f32 = SHELVES + APART - EDGE;
const PAGE: f32 = LIST + WIDE - 2.0 * EDGE + APART;
/// A shelf, and where its name starts; and what is said over some of them.
const SHELF: f32 = 34.0;
const NAME: f32 = 34.0;
const SECTION: f32 = 30.0;
/// The most a bar at a side takes, with the air by it.
const SIDE: f32 = 72.0;
/// From one key of the head to the next.
pub(in crate::bar::quick::subview) const KEYS: f32 = 38.0;
/// Which of the panel's `sides` each is.
pub(super) const FIRST: usize = 0;
pub(super) const LAST: usize = 1;

impl Cols {
    /// px at 100 %.
    pub(in crate::bar::quick) fn wide(self) -> f32 {
        match self {
            Cols::One => WIDE,
            Cols::Two => LIST + WIDE,
            Cols::Three => WIDE_OPEN,
        }
    }
}

impl Desk {
    /// What the column that is being laid has: the list is always there when it has one of its own.
    pub(super) fn lays(&self) -> Page {
        if self.cols == Cols::Three && !self.side { Page::List } else { self.page }
    }

    /// The other column is laid, or not any more: each has where it was.
    pub(super) fn turns_to(&mut self, side: bool) {
        self.side = side;
        self.swaps();
    }

    fn swaps(&mut self) {
        let other = &mut self.other;
        std::mem::swap(&mut self.laid, &mut other.laid);
        std::mem::swap(&mut self.at, &mut other.at);
        std::mem::swap(&mut self.trail, &mut other.trail);
        std::mem::swap(&mut self.homing, &mut other.homing);
    }

    /// What is typed goes to the search, whatever page there is beside the list, if that one has nothing to write in.
    pub(super) fn reads(&self) -> bool {
        self.cols == Cols::Three && self.page != Page::List && self.slots().is_empty()
    }

    /// Only those are seen in the list, from its top.
    pub(super) fn looks_at(&mut self, only: Only) {
        // (The bin is looked at by itself: what was searched for is not in it.)
        if self.cols == Cols::One && self.only != only {
            self.query.clear();
        }
        if self.page != Page::List && self.cols != Cols::Three {
            self.turn(Page::List);
        }
        (self.only, self.chosen, self.tops) = (only, 0, true);
        self.search();
    }

    fn place_of(&self, shelf: &Shelf) -> Option<&Place> {
        let (vault, at) = shelf.at?;
        self.held(vault)?.places().get(at)
    }
}

/// The sign and the name of what isn't a place of the user's.
fn fixed(only: Only) -> (&'static str, &'static str) {
    let say = crate::say::<&'static str>;
    match only {
        Only::Favourites => ("\u{E734}", say("Favourites", "Favoritas")),
        Only::Of(Of::Login) => ("\u{E774}", say("Logins", "Cuentas")),
        Only::Of(Of::Card) => ("\u{E8C7}", say("Cards", "Tarjetas")),
        Only::Of(Of::Identity) => ("\u{E77B}", say("Identities", "Identidades")),
        Only::Of(Of::Note) => ("\u{E70B}", say("Notes", "Notas")),
        Only::Of(Of::Key) => ("\u{E8D7}", say("Keys", "Claves")),
        Only::Trash => (super::order::BIN, say("Bin", "Papelera")),
        _ => ("\u{E8FD}", say("All", "Todas")),
    }
}

impl Bar {
    /// The most columns there is room for.
    pub(super) fn vault_fits(&self) -> Cols {
        // (A bar at a side takes some of it.)
        let room = match self.moored() {
            Some(sea) => sea.w / self.screen.scale,
            None => self.screen.size().0 / self.screen.scale - 2.0 * EDGE - if self.stands() { SIDE } else { 0.0 },
        };
        [Cols::Three, Cols::Two].into_iter().find(|cols| room >= cols.wide()).unwrap_or_default()
    }

    /// It can be seen bigger: a vault is open, and there is where.
    pub(in crate::bar::quick::subview) fn vault_grows(&self) -> bool {
        self.quick.vault.told.iter().any(|one| one.held.is_some()) && self.vault_fits() != Cols::One
    }

    /// Before it is laid: as many columns as there are to be, each with the body it had. The page there is stays in the one it is in: it is the
    /// list that comes beside it, or goes.
    pub(in crate::bar::quick::subview) fn vault_columns(&mut self, painter: &Painter) -> Result<()> {
        let to = if self.quick.vault.wide && self.vault_grows() { self.vault_fits() } else { Cols::One };
        let was = std::mem::replace(&mut self.quick.vault.cols, to);
        if (was == Cols::Three) != (to == Cols::Three) && self.quick.vault.page != Page::List {
            let list = if to == Cols::Three { self.quick.vault.at } else { self.quick.body.as_ref().map_or(0.0, |body| body.roll.to()) };
            self.quick.vault.swaps();
            self.quick.vault.at = list;
            if to == Cols::Three {
                // (The list's is a new one, that nothing was laid in.)
                (self.quick.vault.laid, self.quick.vault.trail) = (None, None);
            }
            std::mem::swap(&mut self.quick.body, &mut self.quick.sides[LAST]);
        }
        let accent = self.accent(false);
        let there = [to != Cols::One, to == Cols::Three];
        for (n, wide) in [SHELVES, WIDE].into_iter().enumerate() {
            if let Some(body) = self.quick.sides[n].take_if(|body| !there[n] || body.accent != accent) {
                self.bin(body);
            }
            if there[n] && self.quick.sides[n].is_none() {
                let body = Body::new(painter, Tile::Vault, (self.px(wide), self.tallest()), (self.px(EDGE), self.raised()), self.screen.scale, None)?;
                self.quick.sides[n] = Some(Body { accent, ..body });
                if n == LAST {
                    self.quick.vault.other = Strip::default();
                }
            }
        }
        // (The small one doesn't say that it has only some, but for the bin.)
        if to == Cols::One && !matches!(self.quick.vault.only, Only::All | Only::Trash) {
            self.quick.vault.only = Only::All;
            self.quick.vault.search();
        }
        self.vault_grown()
    }

    /// Each column says what it has now.
    pub(in crate::bar::quick::subview) fn tell_vaults(&mut self, painter: &Painter, body: &mut Body, shows: bool) -> Result<()> {
        self.tell_vault(painter, body, shows)?;
        if let Some(mut side) = self.quick.sides[LAST].take() {
            let new = side.parts().is_empty();
            self.quick.vault.turns_to(true);
            let told = self.tell_vault(painter, &mut side, shows && !new);
            self.quick.vault.turns_to(false);
            self.quick.sides[LAST] = Some(side);
            told?;
        }
        if let Some(mut side) = self.quick.sides[FIRST].take() {
            let told = self.tell_shelves(painter, &mut side);
            self.quick.sides[FIRST] = Some(side);
            told?;
        }
        self.quick.vault.shakes = None;
        Ok(())
    }

    /// Where each column is in the panel, and under what: the list has the search over it.
    fn vault_places_of(&self) -> [(f32, f32); 3] {
        let (over, head) = (self.under_head(), self.px(EDGE) + self.px(HEAD) + self.px(AIR));
        let main = if self.quick.vault.cols == Cols::One { 0.0 } else { self.px(LIST) };
        [(main, over), (0.0, head), (self.px(PAGE), head)]
    }

    /// The columns there are, from the one with the list or with all, each with where it is.
    pub(in crate::bar::quick::subview) fn vault_bodies<'a>(&'a self, main: Option<&'a Body>) -> impl Iterator<Item = ((f32, f32), &'a Body)> {
        let all = [main, self.quick.sides[FIRST].as_ref(), self.quick.sides[LAST].as_ref()];
        self.vault_places_of().into_iter().zip(all).filter_map(|(at, body)| Some((at, body?)))
    }

    /// Which one is there, `x` px from the panel's side.
    pub(in crate::bar::quick::subview) fn vault_column(&self, x: f32) -> Option<&Body> {
        self.vault_bodies(self.quick.body.as_ref()).filter(|((from, _), _)| x >= from + self.px(EDGE / 2.0)).max_by(|a, b| a.0.0.total_cmp(&b.0.0)).map(|one| one.1)
    }

    pub(super) fn vault_list_at(&self) -> f32 {
        self.vault_places_of()[0].0
    }

    /// Where the page there is starts: beside the list, or in its place.
    pub(super) fn vault_page_at(&self) -> f32 {
        self.vault_places_of()[if self.quick.vault.cols == Cols::Three { 2 } else { 0 }].0
    }

    /// The other columns show as much as the panel, `high` px, has room for.
    pub(in crate::bar::quick::subview) fn vault_settle(&mut self, high: f32) -> Result<()> {
        let (all, foot, head, soft) = (self.tallest(), self.view_around().1, self.vault_places_of()[1].1, self.px(SOFT));
        let shown = high - foot - head;
        for body in self.quick.sides.iter_mut().flatten() {
            let new = std::mem::replace(&mut body.shown, shown);
            if new != shown {
                body.view.cut(all - shown, 0)?;
            }
            let to = rolled(body.roll.to(), 0.0, body.long, shown);
            if new == 0.0 { body.roll.put(to)? } else { body.roll.go(to)? }
            body.view.fades(&body.roll, body.long, shown, soft)?;
        }
        Ok(())
    }

    pub(in crate::bar::quick::subview) fn vault_hosts(&self, laying: &mut Laying, main: &Body) -> Result<()> {
        for ((x, y), body) in self.vault_bodies(Some(main)) {
            let part = laying.piece(key(Bit::Column(body.n)), Shape { x, y, w: 1.0, h: 1.0, r: 0.0 }, |_| Ok(()))?;
            if part.new {
                part.piece.surface.visual().Children()?.InsertAtTop(body.view.visual())?;
            }
        }
        Ok(())
    }

    /// Where the key that makes it bigger is, from the panel's side: where it was in the small one, wherever the panel has grown to.
    pub(in crate::bar::quick::subview) fn vault_arrow(&mut self) -> f32 {
        // (The pin is at its right.)
        let (key, cols) = (self.px(PRESS - 6.0) + self.px(EDGE) + self.px(KEYS), self.quick.vault.cols);
        if cols == Cols::One {
            return self.px(WIDE) - key;
        }
        let (small, big) = (self.vault_small(), self.vault_at(cols.wide()));
        (small.x + small.w - big.x).min(big.w) - key
    }

    /// Where the panel would be, so wide. (Also as it is laid out before it opens, with the bar still as it was.)
    fn vault_at(&mut self, wide: f32) -> Shape {
        let size = (self.px(wide), self.quick.size.1);
        let was = (self.quick.size, self.open);
        (self.quick.size, self.open) = (size, Some(Panel::Quick));
        let at = self.panel_at(Panel::Quick);
        (self.quick.size, self.open) = was;
        at
    }

    /// Where the panel is when it isn't seen bigger.
    pub(super) fn vault_small(&mut self) -> Shape {
        self.vault_at(WIDE)
    }

    /// And what is in its place while nothing is chosen.
    pub(super) fn vault_hint(&self, laying: &mut Laying, room: f32) -> Result<f32> {
        let ((x, w), text) = (self.form_inside(), crate::say("Choose an entry to see it here.", "Elige una entrada para verla aquí."));
        self.form_says(laying, said(text), (x, (room * 0.4).round(), w), text, &self.dim)
    }

    fn tell_shelves(&mut self, painter: &Painter, body: &mut Body) -> Result<()> {
        let Content::Rows(stand, parts) = &mut body.content else { return Ok(()) };
        let mut laying = Laying { stand, old: std::mem::take(parts), parts: Vec::new(), signs: Vec::new(), spots: Vec::new() };
        let (px, desk, say) = (|v: f32| self.px(v), &self.quick.vault, crate::say::<&'static str>);
        let (x, w, high) = (px(EDGE), px(SHELVES) - px(EDGE), px(SHELF));
        let (mut y, mut over) = (0.0, "");
        for shelf in &desk.shelves {
            let place = desk.place_of(shelf);
            let (section, sign, name) = match place {
                None if shelf.at.is_some() => continue,
                None => { let (sign, name) = fixed(shelf.only); ("", sign, name) }
                Some(place) => match place.sort {
                    Sort::Folder => (say("Folders", "Carpetas"), "\u{E8B7}", &place.name[..]),
                    Sort::Organisation => (say("Organisations", "Organizaciones"), "\u{E716}", &place.name[..]),
                    Sort::Collection => (say("Organisations", "Organizaciones"), "\u{E8F1}", &place.name[..]),
                },
            };
            let new = section != over;
            if new {
                over = section;
                y += px(8.0);
            }
            if new && !section.is_empty() {
                laying.piece(said(section), Shape { x: x + px(8.0), y: y + px(6.0), w: w - px(8.0), h: px(SECTION - 6.0), r: 0.0 }, |dc| self.dim.draw(dc, section, 0.0, 0.0, w - px(8.0)))?;
                y += px(SECTION);
            }
            let at = Shape { x, y, w, h: high, r: self.form_round(12.0) };
            laying.spots.push((at, Spot::Vault(Act::Shelf(shelf.only))));
            if shelf.only == desk.only {
                let part = laying.piece(key(Bit::Chosen), Shape { x, y: 0.0, w: 1.0, h: 1.0, r: 0.0 }, |_| Ok(()))?;
                let behind = Shape { x: 0.0, ..at };
                if let Inside::Dots(plate) = &part.inside {
                    plate.go(behind)?;
                } else {
                    let plate = Plate::new(painter, behind, Color { A: 40, ..WHITE })?;
                    let own = part.piece.surface.visual();
                    own.Children()?.InsertAtTop(plate.visual())?;
                    // (Under what is written, whenever it came.)
                    let all = stand.visual().Children()?;
                    all.Remove(own)?;
                    all.InsertAtBottom(own)?;
                    part.inside = Inside::Dots(plate);
                }
            }
            // (What an organisation shares is a step in, under it.)
            let step = if place.is_some_and(|place| place.sort == Sort::Collection && place.of.is_some()) { px(14.0) } else { 0.0 };
            laying.piece(key(Bit::Shelf(shelf.only, shelf.many)), at, |dc| {
                let many = shelf.many.to_string();
                let ((mw, mh), (_, nh), (_, gh)) = (self.dim.measure(&many)?, self.face.measure("0")?, self.glyph.measure(sign)?);
                let glyph = self.glyph.tinted(self.dim.colour());
                glyph.draw(dc, sign, px(8.0) + step, ((high - gh) / 2.0).round(), f32::MAX)?;
                self.dim.draw(dc, &many, w - px(10.0) - mw, ((high - mh) / 2.0).round(), f32::MAX)?;
                self.face.draw(dc, name, px(NAME) + step, ((high - nh) / 2.0).round(), w - px(NAME) - step - px(18.0) - mw)
            })?;
            y += high + px(2.0);
        }
        let Laying { old, parts: there, spots, signs, .. } = laying;
        for p in &there {
            // (Nothing here goes from its place but when a vault is brought again.)
            p.piece.put(p.at.x, -p.at.y)?;
        }
        (*parts, body.spots, body.long) = (there, spots, y);
        for p in old {
            p.piece.surface.leave()?;
            self.bin(p);
        }
        signs.into_iter().for_each(|sign| self.bin(sign));
        Ok(())
    }
}
