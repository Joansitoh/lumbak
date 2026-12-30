//! A subview of the status pill's panel: what a tile has more to say or to choose takes the place of all the rest, under a head with
//! the way back, the tile's sign and its name, and at its end what it needs there. The panel goes to the height of both, as
//! far as there is room, and past that what is under the head rolls. How much shows and how far it rolls is
//! `lumbak_core::subview`'s.
//!
//! One is a [`Tile`]'s, and is there while `Pieces::view` says so. It has a [`Head`], and a [`Body`] with one of the kinds of
//! [`Content`]: who tells that lays it from its own top, and leaves in the body how `long` it is and the `spots` a click can
//! land on. All else (the way in and back, the height, the rolling, what of the spots shows) is the same for all of them.
pub mod agenda;
mod calc;
pub(super) mod form;
pub mod keys;
pub mod mail;
pub(super) mod notes;
pub mod themes;
pub mod vault;

use super::*;
use crate::bar::sheet::{edge_knob, knob};
use crate::bar::widget::{Lines, button_of};
use lumbak_compose::{Roll, View};
use lumbak_core::quick::{NETWORK, NETWORKS};
use lumbak_core::settings::Widget;
use lumbak_core::subview::{rolled, seen, within};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// How far to a side one goes, and from where the other comes.
pub(super) const SLIDES: f32 = 28.0;
/// What was there is gone in so many ms, and only then what takes its place comes: the two are never read one over the other.
/// Until then whatever is told of the new one takes its place at once, for nobody has seen it.
pub(super) const GOES: u32 = 90;
/// What is under a head is in cards: how round, what they have over and under their rows, and at the sides of a widget's lines.
const ROUND: f32 = 18.0;
const LIP: f32 = 4.0;
const WITHIN: (f32, f32) = (14.0, 14.0);
/// Once so many ms have gone by, what went back to the tile is there, and the tile's own takes its place.
const THERE: u32 = 260;
/// The head's height, and from it to the rest.
const HEAD: f32 = 32.0;
const AIR: f32 = 12.0;
/// In it: where the tile's sign starts, and from it to its name; and the switch.
const SIGN: f32 = 32.0;
const NEAR: f32 = 10.0;
const SWITCH: (f32, f32) = (44.0, 24.0);
/// What is said over some rows.
const OVER: f32 = 24.0;
/// How far a notch of the wheel goes.
const NOTCH: f32 = 68.0;
/// How softly what rolls ends where there is more of it.
const SOFT: f32 = 28.0;
/// How much is seen of a row that isn't the one, among those to choose from.
const QUIET: f32 = 0.66;
/// How far down its first card the accent's light goes, and how strong it is at the top.
const SHINE: f32 = 190.0;
const SHINES: u8 = 78;
/// Windows' own mixer: which app goes to which output.
const MIXER: &str = "ms-settings:apps-volume";

/// What is over the apps.
fn each() -> &'static str {
    crate::say("Volume of each app", "Volumen de cada app")
}

/// What is at the end of a head.
enum Aside {
    Nothing,
    /// The tile's own switch, which is on or not.
    Switch(bool),
    /// A button with that sign, and what it answers.
    Button(&'static str, Spot),
}

struct Head {
    sign: String,
    name: String,
    aside: Aside,
}

fn head(tile: Tile, q: &Quick) -> Head {
    let (sign, name, _) = says(tile, q);
    let aside = match (tile.widget(), q.state.on(tile)) {
        (Some(widget), _) => Aside::Button(button_of(widget).1, Spot::Head(widget)),
        (_, Some(on)) => Aside::Switch(on),
        _ => Aside::Nothing,
    };
    Head { sign, name, aside }
}

/// What is under a head.
enum Content {
    /// Rows, and the sliders of the apps: pieces as the panel's.
    Rows(Stand, Vec<Part>),
    /// The lines of a widget's panel; and what is said while they say nothing, with the button there may be under it.
    Lines(Lines, Plate, Option<(&'static str, Vec<Piece>)>),
    Calc(Box<calc::Board>),
    Notes(Box<notes::Board>),
    Agenda(Box<agenda::Board>),
    Themes(Box<themes::Board>),
    Keys(Box<keys::Board>),
}

pub(super) struct Body {
    /// Which one it is, of all there have been.
    n: u32,
    of: Tile,
    wide: f32,
    /// Of the light in its cards.
    accent: Color,
    content: Content,
    roll: Roll,
    /// How long it is, and how much of it shows: more than what can be clicked, where it goes on under the panel's foot.
    long: f32,
    shown: f32,
    more: f32,
    /// From its own top.
    spots: Vec<(Shape, Spot)>,
    /// What is needed to tell it has been asked for.
    asked: bool,
    view: View,
}

impl Body {
    /// `wide` px, and never higher than `high`.
    fn new(painter: &Painter, of: Tile, (wide, high): (f32, f32), (edge, raised): (f32, Color), scale: f32, own: Option<Content>) -> Result<Self> {
        let view = View::new(painter, wide, high)?;
        let roll = view.roll()?;
        let stand = |stand: &Stand| roll.hold(stand.visual()).and(stand.visual().SetOpacity(1.0));
        let content = if of.widget().is_some() {
            let (x, y) = ((WITHIN.0 * scale).round(), (WITHIN.1 * scale).round());
            let lines = Lines::new(painter, wide - 2.0 * (edge + x))?;
            let card = Plate::new(painter, Shape { x: edge, y: 0.0, w: wide - 2.0 * edge, h: 0.0, r: 0.0 }, raised)?;
            roll.hold(card.visual())?;
            // (These count from their own corner, which is inside of the card.)
            lines.stand.place(edge + x, y)?;
            stand(&lines.stand)?;
            Content::Lines(lines, card, None)
        } else if of == Tile::Calc {
            let board = calc::Board::new(painter, wide, scale)?;
            stand(&board.stand)?;
            Content::Calc(Box::new(board))
        } else if of == Tile::Theme {
            let board = themes::Board::new(painter, wide)?;
            stand(&board.stand)?;
            Content::Themes(Box::new(board))
        } else if of == Tile::Keys {
            let board = keys::Board::new(painter, wide)?;
            stand(&board.stand)?;
            Content::Keys(Box::new(board))
        } else if let Some(own) = own {
            match &own {
                Content::Notes(board) => stand(&board.stand)?,
                Content::Agenda(board) => stand(&board.stand)?,
                _ => {}
            }
            own
        } else {
            let rows = Stand::new(painter, wide)?;
            stand(&rows)?;
            Content::Rows(rows, Vec::new())
        };
        static MADE: AtomicU32 = AtomicU32::new(0);
        Ok(Body { n: MADE.fetch_add(1, Relaxed), of, wide, accent: raised, content, roll, long: 0.0, shown: 0.0, more: 0.0, spots: Vec::new(), asked: false, view })
    }

    /// The pointer is on that, or on none.
    pub fn near(&self, spot: Option<Spot>) -> Result<()> {
        if let Content::Agenda(board) = &self.content { board.near(spot) } else { Ok(()) }
    }

    pub fn parts(&self) -> &[Part] {
        match &self.content {
            Content::Rows(_, parts) => parts,
            Content::Themes(board) => &board.parts,
            _ => &[],
        }
    }
}

/// Something of a subview with rows.
enum Item<'a> {
    /// What is said over those under it.
    Over(&'static str),
    Row(Entry),
    App(&'a Playing),
}

struct Entry {
    id: String,
    name: String,
    chosen: bool,
    spot: Spot,
}

impl Entry {
    /// It goes to Windows' own.
    fn leaves(&self) -> bool {
        matches!(self.spot, Spot::Go(_))
    }
}

impl Item<'_> {
    fn leaves(&self) -> bool {
        matches!(self, Item::Row(row) if row.leaves())
    }
}

/// Those that go together, with what is said over them: under each such word, and by themselves those that go to Windows' own.
fn cards(items: Vec<Item>) -> Vec<(Option<&'static str>, Vec<Item>)> {
    let mut all: Vec<(Option<&'static str>, Vec<Item>)> = Vec::new();
    for item in items {
        match (item, all.last_mut()) {
            (Item::Over(what), _) => all.push((Some(what), Vec::new())),
            (item, Some((_, last))) if last.first().is_none_or(|one| one.leaves() == item.leaves()) => last.push(item),
            (item, _) => all.push((None, vec![item])),
        }
    }
    all
}

/// What a subview with rows has: what there is to choose, or to see, and at its end Windows' own settings.
fn items<'a>(tile: Tile, q: &Quick<'a>) -> Vec<Item<'a>> {
    let say = crate::say::<&'static str>;
    let row = |id: &str, name: &str, chosen, spot| Item::Row(Entry { id: id.into(), name: name.into(), chosen, spot });
    let goes = |name: &str, to| row("", name, false, Spot::Go(to));
    let mut all = Vec::new();
    match tile {
        Tile::Network => {
            // (The one it is on is only to be seen.)
            if !q.network.name.is_empty() && q.network.kind != NetworkKind::None {
                all.push(row("", &q.network.name, true, Spot::Ground));
            }
            all.extend([goes(say("Available networks", "Redes disponibles"), NETWORKS), goes(say("Network settings", "Configuración de red"), NETWORK)]);
        }
        Tile::Bluetooth => {
            all.extend(q.devices.iter().enumerate().map(|(n, name)| row(&n.to_string(), name, false, Spot::Ground)));
            all.extend(tile.page().map(|page| goes(say("Bluetooth settings", "Configuración de Bluetooth"), page)));
        }
        Tile::Sound => {
            all.push(Item::Over(say("Output", "Salida")));
            all.extend(q.outputs.iter().enumerate().map(|(n, &(id, name, chosen))| row(id, name, chosen, Spot::Output(n))));
            // (Nothing of the apps until they are known.)
            if let Some(apps) = q.apps {
                all.push(Item::Over(each()));
                all.extend(apps.iter().map(Item::App));
                if apps.is_empty() {
                    all.push(row("", say("No app is playing sound", "Ninguna aplicación está sonando"), false, Spot::Ground));
                }
            }
            all.extend(tile.page().map(|page| goes(say("Sound settings", "Configuración de sonido"), page)));
            all.push(goes(say("Windows' volume mixer", "Mezclador de volumen de Windows"), MIXER));
        }
        _ => {
            all.extend(Mode::ALL.map(|is| row("", mode(is), q.state.mode == Some(is), Spot::Mode(is))));
            all.extend(tile.page().map(|page| goes(say("Power settings", "Configuración de energía"), page)));
        }
    }
    all
}

/// The piece of that tile, among those.
pub(super) fn tile(parts: &[Part], of: Option<Tile>) -> Option<&Part> {
    parts.iter().find(|p| matches!(p.inside, Inside::Tile(_)) && p.key.tile() == of)
}

/// Whether that is the sign or the name of that tile, in its subview.
pub(super) fn rides(key: &Key, of: Option<Tile>) -> bool {
    matches!(key, Key::Sign(tile, _) | Key::Title(tile, ..) if Some(*tile) == of)
}

/// The sign and the name of a subview's tile go from it to the head, or back from there: those of the head are what is seen of
/// them meanwhile.
// ponytail: on a light accent, dark on a tile that is on, they are white from the start.
pub(super) fn travel(stand: &Stand, old: &[Part], parts: &[Part], of: Option<Tile>, swing: Swing) -> Result<()> {
    let into = tile(old, of);
    let (Some(from), head) = (into.or_else(|| tile(parts, of)), if into.is_some() { parts } else { old }) else { return Ok(()) };
    let Inside::Tile(dress) = &from.inside else { return Ok(()) };
    let (words, signs) = (&dress.words[..2], dress.signs);
    let all = stand.visual().Children()?;
    for p in head.iter().filter(|p| rides(&p.key, of)) {
        let place = match p.key {
            Key::Sign(..) => signs[0],
            Key::Title(..) => signs[1],
            _ => continue,
        };
        let (x, up, size) = (from.at.x + place.x, from.up - place.y, place.h / p.at.h);
        // (It is over all that comes and goes.)
        all.Remove(p.piece.surface.visual())?;
        all.InsertAtTop(p.piece.surface.visual())?;
        if into.is_some() {
            p.piece.put(x, up)?;
            p.piece.size(size, 1.0, swing)?;
            p.piece.go(p.at.x, p.up, swing)?;
        } else {
            p.piece.size(1.0, size, swing)?;
            p.piece.go(x, up, swing)?;
            p.piece.surface.fade_after(THERE, 0.0)?;
        }
    }
    for (own, _) in words {
        own.surface.visual().SetOpacity(0.0)?;
        if into.is_none() {
            own.surface.fade_after(THERE, 1.0)?;
        }
    }
    Ok(())
}

impl Bar {
    /// The subview of that tile opens, the next time the panel is told how things are.
    pub fn quick_view(&mut self, tile: Tile) {
        // (The passwords may be free on the screen: there they are, and in no other place.)
        if vault::elsewhere(tile) {
            return;
        }
        // (The calendar opens on today.)
        if tile == Tile::Agenda && self.quick.view != Some(tile) {
            crate::plan::with(|plan| plan.does(crate::plan::Does::Today));
        }
        (self.quick.view, self.quick.editing) = (Some(tile), false);
        self.quick.mail.opens();
        if tile == Tile::Ai {
            self.first_page();
        }
        if tile == Tile::Vault {
            self.quick.vault.opens();
        }
    }

    /// And the panel is back at its first view, or at the edit mode it was opened from; or the mail, or the passwords, at the page before.
    pub fn quick_back(&mut self) {
        let inside = match self.quick.view {
            Some(Tile::Mail) => self.quick.mail.back(),
            Some(Tile::Vault) => self.quick.vault.back(),
            _ => false,
        };
        if !inside {
            self.quick.editing = self.quick.view == Some(Tile::Theme) || self.quick.view == Some(Tile::Keys) && self.quick.desk.edits;
            self.quick.view = None;
        }
    }

    /// Whether a subview is open.
    pub fn viewing(&self) -> bool {
        self.open == Some(Panel::Quick) && self.quick.view.is_some()
    }

    /// The widget whose panel that is, if it is one's.
    pub(in crate::bar) fn widget_viewed(&self) -> Option<Widget> {
        self.quick.view.filter(|_| self.viewing()).and_then(Tile::widget)
    }

    /// The same as `block_widgets`, and the one in the subview: whose readers have something to read for.
    pub fn widgets_seen(&self) -> [bool; 4] {
        let mut all = self.block_widgets();
        for (seen, of) in all.iter_mut().zip([Widget::Load, Widget::Ai, Widget::Devices]) {
            // (A wide tile says something of it. And the two that cost little are known by when a small one is pressed: their subview
            // comes whole.)
            let small = if of == Widget::Ai { &[][..] } else { &self.chosen.quick_small };
            *seen |= self.widget_viewed() == Some(of) || self.open == Some(Panel::Quick) && !self.quick.editing && self.chosen.quick_wide.iter().chain(small).any(|tile| tile.widget() == Some(of));
        }
        all
    }

    /// The widget in the subview, if it has just opened and nobody has been asked for what it says.
    pub fn subview_due(&mut self) -> Option<Widget> {
        let of = self.widget_viewed()?;
        let body = self.quick.body.as_mut().filter(|body| body.of.widget() == Some(of))?;
        (!std::mem::replace(&mut body.asked, true)).then_some(of)
    }

    /// The lines of a widget's panel are being told under a head that has their title.
    pub(in crate::bar) fn headed(&self) -> bool {
        self.quick.telling
    }

    /// The subview, in place of all the rest.
    pub(super) fn subview(&mut self, painter: &Painter, q: &Quick, tile: Tile) -> Result<()> {
        self.restyle(painter)?;
        // (Where the theme is chosen, all is written as the rest of lumbak: over any ground.)
        if tile == Tile::Theme { self.subview_as(painter, q, tile) } else { self.themed(|bar| bar.subview_as(painter, q, tile)) }
    }

    fn subview_as(&mut self, painter: &Painter, q: &Quick, tile: Tile) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        if tile == Tile::Vault {
            self.vault_columns(painter)?;
        }
        let arrow = if tile == Tile::Vault { self.vault_arrow() } else { 0.0 };
        let (edge, all, high, top) = (px(EDGE), px(self.quick_wide()), px(HEAD), self.under_head());
        // (Each column of the passwords is as wide as when there is one.)
        let wide = if tile == Tile::Vault { px(WIDE) } else { all };
        // (What is chosen in the themes' own changes the accent under the pointer: that one tells it itself. The notes have no light in a card.)
        let accent = self.accent(false);
        let anew = self.quick.body.as_ref().is_none_or(|body| (body.of, body.wide) != (tile, wide) || body.accent != accent && !matches!(tile, Tile::Theme | Tile::Notes));
        let mut body = match self.quick.body.take() {
            Some(body) if !anew => body,
            gone => {
                gone.into_iter().for_each(|body| self.bin(body));
                let own = match tile {
                    Tile::Notes => Some(Content::Notes(self.notes_board(painter)?)),
                    Tile::Agenda => Some(Content::Agenda(self.agenda_board(painter)?)),
                    _ => None,
                };
                let body = Body { accent, ..Body::new(painter, tile, (wide, self.tallest()), (edge, self.raised()), scale, own)? };
                if let Content::Lines(_, card, _) = &body.content {
                    self.light_in(card)?;
                }
                body
            }
        };
        let seen = !anew && self.open == Some(Panel::Quick);
        self.tell_calc(painter, &mut body)?;
        self.tell_notes(painter, &mut body)?;
        self.tell_agenda(painter, &mut body)?;
        self.tell_themes(painter, &mut body)?;
        self.tell_keys(&mut body)?;
        match tile {
            Tile::Mail => self.tell_mail(painter, &mut body, seen)?,
            Tile::Vault => self.tell_vaults(painter, &mut body, seen)?,
            _ => self.tell_rows(painter, &mut body, items(tile, q), seen)?,
        }

        let mut laying = Laying { stand: &self.quick.stand, old: std::mem::take(&mut self.quick.parts), parts: Vec::new(), signs: Vec::new(), spots: Vec::new() };
        let (glyph, title, soft) = (&self.glyph, &self.title, if self.flat() { 0.0 } else { 1.0 });
        if tile == Tile::Vault {
            self.vault_hosts(&mut laying, &body)?;
        } else {
            let part = laying.piece(Key::Body(tile), Shape { x: 0.0, y: top, w: 1.0, h: 1.0, r: 0.0 }, |_| Ok(()))?;
            if anew {
                part.piece.surface.visual().Children()?.InsertAtTop(body.view.visual())?;
            }
        }
        // A button of the head, as those of the panel's foot.
        let button = |laying: &mut Laying, key: Key, x: f32, what: &str, spot: Spot| -> Result<()> {
            let at = Shape { x, y: edge, w: px(34.0), h: high, r: px(16.0) * soft };
            laying.spots.push((at, spot));
            laying.piece(key, at, |dc| sign(dc, glyph, scale, 0.0, 0.0, what).map(drop)).map(drop)
        };
        if self.floats() && !self.quick.vault.before() {
            // (Off its bar there is nothing behind the first page: it is what puts it away.)
            button(&mut laying, Key::Vault(vault::Bit::Press(vault::Act::Shut, false)), edge - px(8.0), "\u{E711}", Spot::Vault(vault::Act::Shut))?;
        } else {
            button(&mut laying, Key::Back, edge - px(8.0), "\u{E72B}", Spot::Back)?;
        }
        let mut head = head(tile, q);
        let end = all - edge;
        let ends = match head.aside {
            Aside::Nothing if tile == Tile::Mail => {
                head.name = self.quick.mail.title().into();
                let mut end = end;
                for (key, what, act) in self.quick.mail.buttons() {
                    button(&mut laying, key, end + px(6.0) - px(34.0), what, Spot::Mail(act))?;
                    end -= px(38.0);
                }
                self.mail_lists(painter, &mut laying)?;
                end
            }
            Aside::Nothing if tile == Tile::Vault => {
                head.name = self.quick.vault.title();
                self.vault_over(painter, &mut laying)?;
                self.vault_foot(painter, &mut laying, body.long)?;
                let (mut end, pin) = (end, vault::Act::Free(!self.floats()));
                if self.quick.vault.pins() {
                    end = arrow + px(vault::KEYS);
                    button(&mut laying, Key::Vault(vault::Bit::Press(pin, false)), end, if self.floats() { "\u{E77A}" } else { "\u{E718}" }, Spot::Vault(pin))?;
                }
                if self.vault_grows() {
                    let big = self.quick.vault.cols != vault::Cols::One;
                    button(&mut laying, Key::Vault(vault::Bit::Press(vault::Act::Wide, big)), arrow, if big { "\u{E73F}" } else { "\u{E740}" }, Spot::Vault(vault::Act::Wide))?;
                    end = arrow;
                }
                end
            }
            Aside::Nothing if tile == Tile::Keys => self.keys_head(&mut laying, q, end)?,
            Aside::Nothing => end,
            Aside::Button(what, spot) => {
                button(&mut laying, Key::Aside(tile), end + px(6.0) - px(34.0), what, spot)?;
                end - px(34.0)
            }
            Aside::Switch(on) => {
                self.form_switch(painter, &mut laying, (Key::Switch(tile), Spot::Tile(tile)), (end - px(SWITCH.0), edge, high), on)?;
                end - px(SWITCH.0)
            }
        };
        let ((sw, sh), (nw, nh)) = (glyph.measure(&head.sign)?, title.measure(&head.name)?);
        let middle = |h: f32| edge + ((high - h) / 2.0).round();
        let at = Shape { x: edge + px(SIGN), y: middle(sh), w: sw.ceil() + 1.0, h: sh, r: 0.0 };
        let name = at.x + at.w + px(NEAR);
        laying.piece(Key::Sign(tile, head.sign.clone()), at, |dc| glyph.draw(dc, &head.sign, 0.0, 0.0, f32::MAX))?;
        let room = (nw.ceil() + 1.0).min(ends - px(NEAR) - name);
        laying.piece(Key::Title(tile, head.name.clone(), room as u32), Shape { x: name, y: middle(nh), w: room, h: nh, r: 0.0 }, |dc| title.draw(dc, &head.name, 0.0, 0.0, room))?;

        let Laying { old, parts, signs, spots, .. } = laying;
        self.quick.body = Some(body);
        self.quick.heads = spots;
        self.subview_settle(Told { old, parts, signs, spots: Vec::new(), own: 0.0, high: 0.0, turned: 0.0, racked: 0.0, busy: false })
    }

    /// How high the panel can be; and what in it is around what a subview has under its head: its foot, and all of it.
    fn view_around(&self) -> (f32, f32, f32) {
        let px = |v: f32| self.px(v);
        let foot = px(EDGE) + self.view_strip();
        let most = match self.quick.view {
            // (Seen bigger, it is as high as it was.)
            Some(Tile::Vault) if self.quick.vault.cols != vault::Cols::One => self.quick.vault.high.min(px(mail::HIGH)),
            Some(Tile::Mail | Tile::Vault) => px(mail::HIGH),
            _ => f32::MAX,
        };
        // (Free on the screen, no higher than there is for it off the bar.)
        let most = self.moored().map_or(most, |sea| most.min(sea.h.floor()));
        (self.quick.low.map_or(most, px).min(most).min(self.tallest()), foot, self.under_head() + foot)
    }

    /// What stays at the panel's foot whatever rolls over it: the passwords' keys.
    fn view_strip(&self) -> f32 {
        if self.quick.view == Some(Tile::Vault) { self.px(self.quick.vault.strip()) } else { 0.0 }
    }

    /// And how much there is for that.
    fn view_room(&self) -> f32 {
        let (room, _, around) = self.view_around();
        room - around
    }

    /// And for the lines of a widget's panel, inside its card.
    pub(in crate::bar) fn lines_room(&self) -> f32 {
        self.view_room() - 2.0 * self.px(WITHIN.1)
    }

    /// Where those lines end on the screen: from where, down to where, and how wide they are.
    pub(in crate::bar) fn lines_end(&self) -> Option<(f32, f32, f32)> {
        let body = self.quick.body.as_ref()?;
        let Content::Lines(lines, ..) = &body.content else { return None };
        let (at, x) = (self.panel_at(Panel::Quick), self.px(EDGE) + self.px(WITHIN.0));
        Some((at.x + x, at.y + self.under_head() + self.px(WITHIN.1) + lines.high - body.roll.to(), self.px(WIDE) - 2.0 * x))
    }

    /// The last of them, as `foot_of`.
    pub(in crate::bar) fn lines_foot(&mut self) -> Option<&mut crate::bar::widget::Has> {
        let Content::Lines(lines, ..) = &mut self.quick.body.as_mut()?.content else { return None };
        lines.rows.last_mut().map(|row| &mut row.has)
    }

    #[cfg(test)]
    pub(in crate::bar) fn quick_rolls_at_all(&self) -> bool {
        self.quick.body.as_ref().is_some_and(|body| body.long > body.shown)
    }

    /// The panel goes to the height its subview needs now, as far as there is room.
    fn subview_settle(&mut self, told: Told) -> Result<()> {
        let (room, foot, around) = self.view_around();
        let (shows, all, first) = (self.open == Some(Panel::Quick), self.tallest(), self.quick.viewed != self.quick.view);
        let (new, strip, soft) = (self.quick.unseen(), self.view_strip(), self.px(SOFT));
        let Some(body) = &mut self.quick.body else { return Ok(()) };
        let (shown, high) = within(around, body.long, room);
        // (It goes on under the panel's foot, but not under what stays there.)
        let more = if strip > 0.0 { 0.0 } else { foot };
        if (body.shown, body.more) != (shown, more) {
            (body.shown, body.more) = (shown, more);
            body.view.cut(all - shown - more, if shows && !first && !new { 160 } else { 0 })?;
        }
        let to = rolled(body.roll.to(), 0.0, body.long, shown);
        if first { body.roll.put(to)? } else { body.roll.go(to)? }
        body.view.fades(&body.roll, body.long, shown, soft)?;
        self.vault_settle(high)?;
        let spots = self.subview_spots();
        self.quick_settle(Told { spots, own: high, high, ..told })?;
        // (A key that is there no more isn't told of.)
        if matches!(self.peek, Some(Peek { on: on @ Hit::Quick(..), .. }) if self.sign_at(on).is_none()) {
            self.peek_away()?;
        }
        self.vault_menu_ends()
    }

    /// Where that is in the screen's window, in the open panel.
    pub(in crate::bar) fn quick_spot(&self, spot: Spot) -> Option<Shape> {
        self.sign_at(Hit::Quick(spot, 0.0))
    }

    /// Where what rolls starts: under the head, and what of the mail or of the passwords stays with it.
    fn under_head(&self) -> f32 {
        let lists = match self.quick.view {
            Some(Tile::Mail) => self.quick.mail.over(),
            Some(Tile::Vault) => self.quick.vault.over(),
            _ => 0.0,
        };
        self.px(EDGE) + self.px(HEAD) + self.px(AIR) + self.px(lists)
    }

    /// What can be clicked of the subview: its head, and what shows under it.
    fn subview_spots(&self) -> Vec<(Shape, Spot)> {
        let mut spots = self.quick.heads.clone();
        let mut of = |(x, top): (f32, f32), body: &Body| {
            spots.extend(body.spots.iter().filter_map(|(at, spot)| {
                let (y, h) = seen((at.y, at.h), body.roll.to(), body.shown + body.more, matches!(spot, Spot::App(_) | Spot::Black))?;
                Some((Shape { x: x + at.x, y: top + y, h, ..*at }, *spot))
            }));
        };
        match &self.quick.body {
            Some(body) if body.of == Tile::Vault => self.vault_bodies(Some(body)).for_each(|(at, body)| of(at, body)),
            Some(body) => of((0.0, self.under_head()), body),
            None => {}
        }
        spots
    }

    /// The first card of a subview has a light of the accent's, from its top and only within it. (What is flat has no lights.)
    fn light_in(&self, card: &Plate) -> Result<()> {
        if self.flat() { Ok(()) } else { card.shine(Color { A: SHINES, ..self.accent(false) }, self.px(SHINE)) }
    }

    /// How round its cards are: no more than those of the panel's theme.
    fn rounded(&self) -> f32 {
        self.quick.style.theme.small.round.min(ROUND)
    }

    /// Its rows say this, if it is one with rows: what is new comes in, if it was seen already.
    fn tell_rows(&mut self, painter: &Painter, body: &mut Body, items: Vec<Item>, shows: bool) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let Content::Rows(stand, parts) = &mut body.content else { return Ok(()) };
        let (edge, inner, soft) = (px(EDGE), px(WIDE) - 2.0 * px(EDGE), if self.flat() { 0.0 } else { 1.0 });
        let (face, dim, glyph) = (&self.face, &self.dim, &self.glyph);
        let mut laying = Laying { stand, old: std::mem::take(parts), parts: Vec::new(), signs: Vec::new(), spots: Vec::new() };
        let mut y = 0.0;
        // (Among others to choose from, the one chosen stands out; and what goes to Windows' own never does.)
        let choice = items.iter().any(|item| matches!(item, Item::Row(row) if row.chosen));
        for (n, (over, items)) in cards(items).into_iter().enumerate() {
            y += if n == 0 { 0.0 } else if over.is_some() { px(APART) } else { px(GAP) };
            if let Some(what) = over {
                laying.piece(Key::Name(String::new(), what.into()), Shape { x: edge, y, w: inner, h: px(OVER), r: 0.0 }, |dc| dim.draw(dc, what, 0.0, 0.0, inner))?;
                y += px(OVER);
            }
            if items.is_empty() {
                continue;
            }
            let high = items.iter().map(|item| px(if matches!(item, Item::App(_)) { MIXED } else { LISTED })).sum::<f32>() + 2.0 * px(LIP);
            // (Under its rows, as high as they are: one more or one less and it grows or shrinks.)
            let card = Shape { x: 0.0, y: 0.0, w: inner, h: high, r: px(self.rounded()) * soft };
            let part = laying.piece(Key::Card(body.of, over.unwrap_or_default(), items[0].leaves()), Shape { x: edge, y, w: 1.0, h: 1.0, r: 0.0 }, |_| Ok(()))?;
            match &part.inside {
                Inside::Card(plate) if plate.to() == card => {}
                Inside::Card(plate) => plate.go(card)?,
                _ => {
                    let plate = Plate::new(painter, card, self.raised())?;
                    if n == 0 {
                        self.light_in(&plate)?;
                    }
                    let all = part.piece.surface.visual();
                    all.Children()?.InsertAtTop(plate.visual())?;
                    part.inside = Inside::Card(plate);
                }
            }
            y += px(LIP);
            for item in items {
                let leaves = item.leaves();
                match item {
                    Item::Over(_) => {}
                    Item::App(playing) => {
                        self.app_slider(painter, &mut laying, playing, Line { x: edge + px(14.0), y: y + px(4.0), wide: inner - px(28.0), shows })?;
                        y += px(MIXED);
                    }
                    Item::Row(row) => {
                        let at = Shape { x: edge + px(LIP), y, w: inner - 2.0 * px(LIP), h: px(LISTED), r: px((self.rounded() - LIP).max(0.0)) * soft };
                        y += px(LISTED);
                        // (What is only to be seen answers nothing.)
                        if row.spot != Spot::Ground {
                            laying.spots.push((at, row.spot));
                        }
                        if row.chosen {
                            laying.piece(Key::Mark(body.of), at, |dc| {
                                let (gw, gh) = glyph.measure("\u{E73E}")?;
                                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
                                glyph.draw(dc, "\u{E73E}", at.w - px(12.0) - gw, ((at.h - gh) / 2.0).round(), f32::MAX)
                            })?;
                        }
                        let lit = row.chosen || !(choice || leaves);
                        let seen = if lit { 1.0 } else { QUIET };
                        // (Nothing is painted on the piece itself: it comes and goes, and the name on it has its own light.)
                        let part = laying.piece(Key::Row(body.of, row.id.clone(), row.name.clone()), Shape { w: 1.0, h: 1.0, ..at }, |_| Ok(()))?;
                        match &mut part.inside {
                            Inside::Row(words, was) => {
                                if *was != lit {
                                    *was = lit;
                                    words.fade(seen)?;
                                }
                            }
                            inside => {
                                let words = Surface::new(painter, at.w as u32, at.h as u32)?;
                                words.paint(|dc| {
                                    if leaves {
                                        let (w, h) = self.quick.style.mark.measure(AWAY)?;
                                        self.quick.style.mark.draw(dc, AWAY, at.w - px(15.0) - w, ((at.h - h) / 2.0).round(), f32::MAX)?;
                                    }
                                    face.draw(dc, &row.name, px(12.0), ((at.h - face.measure(&row.name)?.1) / 2.0).round(), at.w - px(12.0 + 40.0))
                                })?;
                                words.visual().SetOpacity(seen)?;
                                part.piece.surface.visual().Children()?.InsertAtTop(words.visual())?;
                                *inside = Inside::Row(words, lit);
                            }
                        }
                    }
                }
            }
            y += px(LIP);
        }
        let Laying { old, parts: now, signs, spots, .. } = laying;
        for p in &now {
            // (They hang from its top, however long it is.)
            if p.new || self.quick.unseen() { p.piece.put(p.at.x, -p.at.y)? } else { p.piece.go(p.at.x, -p.at.y, Swing::alone())? }
            if p.new && shows && !self.quick.unseen() {
                p.piece.surface.enter_after(60, 0.0, px(8.0))?;
            }
        }
        (*parts, body.spots, body.long) = (now, spots, y);
        for p in old {
            p.piece.surface.leave()?;
            self.bin(p);
        }
        signs.into_iter().for_each(|sign| self.bin(sign));
        Ok(())
    }

    /// What tells a widget's panel tells the subview too, if it is that widget's: the very same lines.
    pub(in crate::bar) fn in_subview(&mut self, widget: Widget, tell: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        if self.widget_viewed() != Some(widget) {
            return Ok(());
        }
        let Some(mut body) = self.quick.body.take_if(|body| body.of.widget() == Some(widget)) else { return Ok(()) };
        let told = self.themed(|bar| bar.tell_lines(widget, &mut body, tell));
        self.quick.body = Some(body);
        told?;
        self.subview_again()
    }

    /// What is under the head has been told by itself: the panel goes to the height it needs now.
    fn subview_again(&mut self) -> Result<()> {
        let mut parts = std::mem::take(&mut self.quick.parts);
        parts.iter_mut().for_each(|p| p.new = false);
        self.subview_settle(Told { old: Vec::new(), parts, signs: Vec::new(), spots: Vec::new(), own: 0.0, high: 0.0, turned: 0.0, racked: 0.0, busy: false })
    }

    fn tell_lines(&mut self, widget: Widget, body: &mut Body, tell: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        let (whole, (x, air)) = (self.px(WIDE) - 2.0 * self.px(EDGE), (self.px(WITHIN.0), self.px(WITHIN.1)));
        let inner = whole - 2.0 * x;
        let Content::Lines(lines, card, note) = &mut body.content else { return Ok(()) };
        self.quick.telling = true;
        let told = self.in_block(widget, lines, inner, tell);
        self.quick.telling = false;
        told?;
        body.long = lines.high;
        // No more than what is over them: it is being read, or there is nothing to tell.
        let lacks = sheet::widgets::lacks(widget, &self.chosen, sheet::widgets::out).filter(|_| lines.high <= self.px(crate::bar::widget::HEAD));
        let says = lacks.or((lines.high <= self.px(crate::bar::widget::HEAD)).then(|| crate::say("Reading…", "Leyendo…")));
        if note.as_ref().map(|(says, _)| *says) != says {
            if let Some((_, old)) = note.take() {
                old.iter().try_for_each(|piece| piece.surface.leave())?;
                self.bin(old);
            }
            if let Some(says) = says {
                let high = self.px(LISTED);
                let piece = lines.stand.piece(inner as u32, high as u32)?;
                piece.surface.paint(|dc| self.face.draw(dc, says, 0.0, 0.0, inner))?;
                // (Not for what is read at once.)
                piece.surface.enter_after(400, 0.0, 0.0)?;
                let mut said = vec![piece];
                // With no AI to tell of, the way to connect one.
                if widget == Widget::Ai && lacks.is_some() {
                    let (at, text) = (Shape { x: 0.0, y: 0.0, w: inner, h: self.px(form::PRESSED), r: self.form_round(12.0) }, sheet::widgets::connect());
                    let piece = lines.stand.piece(at.w as u32, at.h as u32)?;
                    piece.surface.paint(|dc| {
                        let (w, h) = self.face.measure(text)?;
                        fill(dc, at, RAISED)?;
                        self.face.draw(dc, text, ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), at.w)
                    })?;
                    piece.surface.enter_after(400, 0.0, 0.0)?;
                    said.push(piece);
                }
                *note = Some((says, said));
            }
        }
        body.spots.clear();
        if let Some((_, said)) = note {
            let mut y = lines.high;
            for (n, piece) in said.iter().enumerate() {
                piece.put(0.0, -y)?;
                if n == 0 {
                    y += self.px(LISTED);
                } else {
                    body.spots.push((Shape { x: self.px(EDGE) + x, y: air + y, w: inner, h: self.px(form::PRESSED), r: self.form_round(12.0) }, Spot::Connect));
                    y += self.px(form::PRESSED);
                }
            }
            body.long = y;
        }
        body.long += 2.0 * air;
        let (was, at) = (card.to(), Shape { x: self.px(EDGE), y: 0.0, w: whole, h: body.long, r: if self.flat() { 0.0 } else { self.px(self.rounded()) } });
        if was.h == 0.0 || self.quick.unseen() { card.put(at)? } else if was != at { card.go(at)? }
        Ok(())
    }

    /// The wheel turned there: a subview longer than its place rolls. False if there is none there.
    pub fn quick_rolls(&mut self, painter: &Painter, (x, y): (f32, f32), notches: f32) -> Result<bool> {
        let at = self.panel_at(Panel::Quick);
        if !self.viewing() || x < at.x || x >= at.x + at.w || y < at.y || y >= at.y + at.h {
            return Ok(false);
        }
        let by = -notches * self.px(NOTCH);
        let body = if self.vaulting() { self.vault_column(x - at.x) } else { self.quick.body.as_ref() };
        let Some(body) = body.filter(|body| body.long > body.shown) else { return Ok(false) };
        body.roll.go(rolled(body.roll.to(), by, body.long, body.shown))?;
        if self.quick.body.as_ref().is_some_and(|main| main.n == body.n) {
            self.vault_rolls(painter)?;
        }
        self.quick.spots = self.subview_spots();
        // (Another thing is under the pointer, which hasn't moved.)
        self.quick.point(None)?;
        self.point(Some((x, y)))?;
        Ok(true)
    }

    /// The button at the end of that widget's subview, which is its panel's: what it asks for is being done, or not any more.
    pub(in crate::bar) fn spin_head(&mut self, of: Widget, on: bool) -> Result<()> {
        let part = self.quick.parts.iter_mut().find(|p| matches!(p.key, Key::Aside(tile) if tile.widget() == Some(of)));
        match part {
            Some(Part { piece, inside, .. }) if matches!(inside, Inside::Spins) != on => {
                *inside = if on { Inside::Spins } else { Inside::Nothing };
                piece.surface.spin(on)
            }
            _ => Ok(()),
        }
    }

    /// And there was nothing to do: one turn says that it was heard.
    pub(in crate::bar) fn nod_head(&self) -> Result<()> {
        let part = self.quick.parts.iter().find(|p| matches!(p.key, Key::Aside(_)) && !matches!(p.inside, Inside::Spins));
        part.map_or(Ok(()), |part| part.piece.surface.round())
    }
}

#[cfg(test)]
pub(in crate::bar) mod tests {
    use super::super::tests::told;
    use super::*;
    use crate::bar::seen::{Seen, looked_at};
    use lumbak_core::devices::{Device, Kind as DeviceKind};
    use lumbak_core::settings::{Look, Settings};
    use lumbak_core::sounds;
    use lumbak_platform::sessions::App;

    const OURS: [Look; 2] = [Look::Islands, Look::Base];

    pub(super) fn has(bar: &Bar, spot: Spot) -> bool {
        bar.quick.spots.iter().any(|(_, s)| *s == spot)
    }

    /// Where the middle of that is on the screen's window.
    pub(super) fn at(bar: &Bar, spot: Spot) -> Option<(f32, f32)> {
        let panel = bar.panel_at(Panel::Quick);
        bar.quick.spots.iter().find(|(_, s)| *s == spot).map(|(at, _)| (panel.x + at.x + at.w / 2.0, panel.y + at.y + at.h / 2.0))
    }

    #[test]
    fn one_takes_the_place_of_the_rest_and_back_it_is_as_it_was() -> Result<()> {
        told(&Settings::default(), |bar, tell| {
            let before = (bar.quick.size.1, bar.quick.spots.len());
            for tile in Tile::WIDE {
                bar.quick_view(tile);
                tell(bar)?;
                bar.quick_is_sound("in a subview");
                assert!(bar.viewing() && bar.quick.parts.iter().all(|p| p.new && p.key.tile().is_none()), "{tile:?}");
                // Its switch is what the tile does; and the sound's and the power's have nothing to switch.
                assert_eq!(has(bar, Spot::Tile(tile)), matches!(tile, Tile::Network | Tile::Bluetooth), "{tile:?}");
                // Told again nothing is new.
                tell(bar)?;
                assert!(bar.quick.parts.iter().all(|p| !p.new), "{tile:?}");
                bar.quick_back();
                tell(bar)?;
                assert!((bar.quick.size.1, bar.quick.spots.len()) == before && bar.quick.body.is_none(), "{tile:?}");
            }
            Ok(())
        })
    }

    #[test]
    fn the_sounds_has_where_it_goes_and_each_app() -> Result<()> {
        told(&Settings::default(), |bar, tell| {
            // (Known from when the panel opens, for it to come whole.)
            assert!(bar.mixing());
            bar.quick_view(Tile::Sound);
            tell(bar)?;
            assert!(bar.mixing());
            for spot in [4, 1, 2].into_iter().flat_map(|id| [Spot::App(id), Spot::Hush(id)]).chain([Spot::Output(0), Spot::Output(1), Spot::Go(MIXER)]) {
                assert!(has(bar, spot), "{spot:?}");
            }
            // It ends with the panel, which opens at the first view.
            bar.open(None)?;
            assert!(!bar.mixing() && !bar.viewing());
            tell(bar)?;
            assert!(has(bar, Spot::Volume) && !has(bar, Spot::Back));
            Ok(())
        })
    }

    #[test]
    fn in_the_edit_mode_there_is_none_and_what_the_pc_lacks_has_none() -> Result<()> {
        told(&Settings::default(), |bar, tell| {
            bar.quick_view(Tile::Sound);
            bar.quick_edit(true);
            tell(bar)?;
            assert!(!bar.viewing() && bar.editing());
            bar.quick_edit(false);
            // (No battery in it: its page is Windows'.)
            bar.quick_view(Tile::Saver);
            tell(bar)?;
            assert!(!bar.viewing());
            Ok(())
        })
    }

    /// What a made-up laptop has, with so many apps with a sound.
    pub fn tell(t: &mut Seen, apps: usize) -> Result<()> {
        let names = ["A player", "A game", "A browser with a very long made-up name indeed", "Calls", "Radio", "Videos", "Alarm", "Recorder"];
        let apps: Vec<Playing> = (0..apps).map(|n| Playing { id: n as isize, app: Arc::new(App { app: Seen::app(n % 5), name: names[n % 8].into(), icon: None }), sound: sounds::Sound { level: 0.2 + 0.1 * n as f32, muted: n == 1 } }).collect();
        let network = Network { kind: NetworkKind::Wifi { bars: 4 }, internet: true, name: "Home".into() };
        let state = State { wifi: Some(true), bluetooth: Some(true), quiet: Some(false), dark: Some(true), awake: false, mode: Some(Mode::Balanced), sound: true, battery: true };
        let outputs = [("a", "Speakers (Made up)", true), ("b", "Headphones (Made up)", false), ("c", "A television with a very long made-up name indeed", false)];
        let devices = ["Made-up mouse".to_string(), "Made-up headphones".into()];
        t.bar.quick(&t.painter, &Quick { sound: Some(('\u{E767}', 30)), outputs: &outputs, apps: Some(&apps), screens: &[("0", "Screen", 70)], state, network: &network, devices: &devices, battery: Some(Battery { percent: 80, charging: false, plugged: false }), known: true, leaving: false })
    }

    /// With the three widgets' tiles, and none of them on the bar.
    pub fn chosen(look: Look, position: Edge) -> Settings {
        Settings { look, position, quick_small: vec![Tile::Quiet, Tile::Load, Tile::Ai, Tile::Devices], widgets: Vec::new(), ..Settings::default() }
    }

    pub fn open(chosen: Settings, scale: f32, size: (i32, i32)) -> Result<Seen> {
        let mut t = Seen::on(chosen, scale, size)?;
        t.bar.say(&Face::Idle(pill::Greeting::Morning), &mut t.icons, None)?;
        tell(&mut t, 3)?;
        t.bar.open(Some(Panel::Quick))?;
        tell(&mut t, 3)?;
        Ok(t)
    }

    /// Each widget with something to say, as its reader's loop tells it.
    fn told_widgets(t: &mut Seen) -> Result<()> {
        let loads = crate::load::Loads::made_up(|_| {});
        t.bar.busy(&t.painter, &loads.history, &[])?;
        let device = |name: &str, kind, battery, charging| Device { name: name.into(), kind, battery: Some(battery), charging, approx: false };
        t.bar.devices(&t.painter, &[device("Made-up mouse", DeviceKind::Mouse, 12, false), device("Made-up keyboard", DeviceKind::Keyboard, 64, false), device("Made-up headphones", DeviceKind::Audio, 90, true)])
    }

    /// In a panel lower than all it has, it rolls to its end and no further, and only what shows can be clicked.
    #[test]
    fn a_long_one_rolls() -> Result<()> {
        for look in OURS {
            for position in [Edge::Bottom, Edge::Top, Edge::Left] {
                let mut t = open(chosen(look, position), 1.0, (1000, 520))?;
                t.bar.quick_view(Tile::Sound);
                tell(&mut t, 8)?;
                t.bar.quick_is_sound("a long one");
                assert!(has(&t.bar, Spot::Output(0)) && !has(&t.bar, Spot::App(7)) && !has(&t.bar, Spot::Go(MIXER)));
                looked_at(&t, &format!("sub-long-{look:?}-{position:?}"))?;
                let panel = t.bar.panel_at(Panel::Quick);
                let middle = (panel.x + panel.w / 2.0, panel.y + panel.h / 2.0);
                for _ in 0..12 {
                    assert!(t.bar.quick_rolls(&t.painter, middle, -1.0)?);
                }
                t.bar.quick_is_sound("rolled");
                assert!(!has(&t.bar, Spot::Output(0)) && has(&t.bar, Spot::App(7)) && has(&t.bar, Spot::Go(MIXER)) && has(&t.bar, Spot::Back));
                looked_at(&t, &format!("sub-rolled-{look:?}-{position:?}"))?;
                // Outside it nothing rolls; and with fewer there is nothing to roll, and it is back at its top.
                assert!(!t.bar.quick_rolls(&t.painter, (2.0, 2.0), 1.0)?);
                tell(&mut t, 0)?;
                assert!(!t.bar.quick_rolls(&t.painter, middle, -1.0)? && has(&t.bar, Spot::Output(0)));
            }
        }
        Ok(())
    }

    /// On every edge and size the panel stays on the screen, with its side against the bar where it was.
    #[test]
    fn it_is_on_the_screen_whatever_its_height() -> Result<()> {
        for look in OURS {
            for (position, scale) in [(Edge::Bottom, 1.0), (Edge::Top, 1.25), (Edge::Left, 1.5), (Edge::Right, 1.0), (Edge::Bottom, 1.5)] {
                let mut t = open(chosen(look, position), scale, (1300, 900))?;
                let side = |at: Shape| match position {
                    Edge::Bottom => at.y + at.h,
                    Edge::Top => at.y,
                    Edge::Left => at.x,
                    Edge::Right => at.x + at.w,
                };
                let was = t.bar.panel_at(Panel::Quick);
                for tile in Tile::WIDE.into_iter().chain([Tile::Load, Tile::Devices]) {
                    t.bar.quick_view(tile);
                    tell(&mut t, 3)?;
                    told_widgets(&mut t)?;
                    let now = t.bar.panel_at(Panel::Quick);
                    assert!(now.w == was.w && side(now) == side(was) && now.y >= 0.0 && now.y + now.h <= 900.0, "{look:?} {position:?} {tile:?}: {now:?}");
                    t.bar.quick_is_sound("on an edge");
                    // (Each picture takes a second: every one at the bottom, and the longest on the rest.)
                    if (position, scale) == (Edge::Bottom, 1.0) || tile == Tile::Sound {
                        looked_at(&t, &format!("sub-{look:?}-{position:?}-{}-{tile:?}", scale * 100.0))?;
                    }
                }
                t.bar.quick_back();
                tell(&mut t, 3)?;
                assert_eq!(t.bar.panel_at(Panel::Quick).h, was.h);
                looked_at(&t, &format!("sub-{look:?}-{position:?}-{}-back", scale * 100.0))?;
            }
        }
        Ok(())
    }

    /// A widget that isn't on the bar has its own panel's lines there, and is read only while they show.
    #[test]
    fn a_widgets_panel_is_told_there_and_only_while_it_shows() -> Result<()> {
        let mut t = open(chosen(Look::Islands, Edge::Bottom), 1.0, (1000, 1000))?;
        // (The load and the peripherals are read from when the panel opens, for them to be known; who has a plan is asked only then.)
        let ahead = [true, false, true, false];
        assert!(t.bar.widgets_seen() == ahead && t.bar.subview_due().is_none());
        for (n, tile) in [Tile::Load, Tile::Ai, Tile::Devices].into_iter().enumerate() {
            let widget = tile.widget().unwrap();
            t.bar.quick_view(tile);
            tell(&mut t, 3)?;
            assert_eq!(t.bar.widgets_seen(), [0, 1, 2, 3].map(|i| i == n || ahead[i]));
            assert_eq!((t.bar.subview_due(), t.bar.subview_due()), (Some(widget), None));
            let low = t.bar.quick.size.1;
            told_widgets(&mut t)?;
            let usage = crate::ai::made_up_plans();
            t.bar.plans(&t.painter, &usage, &[], None, 0)?;
            assert!(t.bar.quick.size.1 > low, "{tile:?}");
            looked_at(&t, &format!("sub-widget-{tile:?}"))?;
            // Its button is that of the widget's panel, and it isn't on the bar for this.
            let (x, y) = at(&t.bar, Spot::Head(widget)).unwrap();
            assert!(t.bar.hit(x, y).map(|hit| t.bar.meant(hit)) == Some(button_of(widget).0) && t.bar.widget_size(widget).0 == 0.0);
            t.bar.quick_back();
            assert_eq!(t.bar.widgets_seen(), ahead);
            tell(&mut t, 3)?;
        }
        // Nor once the panel is shut.
        t.bar.quick_view(Tile::Load);
        tell(&mut t, 3)?;
        t.bar.open(None)?;
        assert_eq!(t.bar.widgets_seen(), [false; 4]);
        Ok(())
    }

    /// With nothing read yet it says so, and with nothing chosen why.
    #[test]
    fn with_nothing_to_tell_it_says_why() -> Result<()> {
        crate::lang::choose(lumbak_core::settings::Language::En);
        // With no AI, or none signed in, there is a button too, to the settings' page.
        let _alone = crate::ai::alone();
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            let mut t = open(Settings { ai_providers: Vec::new(), ..chosen(Look::Islands, Edge::Bottom) }, 1.0, (1000, 700))?;
            t.bar.quick_view(Tile::Ai);
            tell(&mut t, 3)?;
            t.bar.plans(&t.painter, &[], &[], None, 0)?;
            let (x, y) = at(&t.bar, Spot::Connect).unwrap();
            assert!(matches!(t.bar.hit(x, y), Some(Hit::Quick(Spot::Connect, _))) && crate::quick::closes(Spot::Connect));
            looked_at(&t, &format!("sub-no-ai-{language:?}"))?;
            // One that tells of itself takes its place.
            t.bar.plans(&t.painter, &crate::ai::made_up_plans(), &[], None, 0)?;
            assert!(!has(&t.bar, Spot::Connect));
        }
        crate::lang::choose(lumbak_core::settings::Language::En);
        for (name, chosen, says) in [("reading", chosen(Look::Islands, Edge::Bottom), "Reading…"), ("none", Settings { load_values: Vec::new(), ..chosen(Look::Islands, Edge::Bottom) }, "Nothing to show: turn on one of its values.")] {
            let mut t = open(chosen, 1.0, (1000, 700))?;
            t.bar.quick_view(Tile::Load);
            tell(&mut t, 3)?;
            t.bar.busy(&t.painter, &lumbak_core::load::History::default(), &[])?;
            let Some(Body { content: Content::Lines(_, _, Some((note, _))), .. }) = &t.bar.quick.body else { panic!("{name}") };
            assert_eq!(*note, says);
            looked_at(&t, &format!("sub-{name}"))?;
        }
        Ok(())
    }

    /// With the clock in the pill the month leaves with the first view, and comes back with it; and a subview ends as near its foot as
    /// at its sides.
    #[test]
    fn the_month_leaves_with_the_first_view() -> Result<()> {
        for look in OURS {
            for position in [Edge::Bottom, Edge::Top, Edge::Right] {
                let mut t = Seen::on(Settings { clock_in_status: true, calendar_on_clock: true, ..chosen(look, position) }, 1.0, (1000, 1000))?;
                t.bar.say(&Face::Idle(pill::Greeting::Morning), &mut t.icons, None)?;
                t.bar.days(&crate::bar::joined::tests::day(12))?;
                tell(&mut t, 3)?;
                t.bar.open(Some(Panel::Quick))?;
                tell(&mut t, 3)?;
                let (was, had) = (t.bar.panel_at(Panel::Quick), has(&t.bar, Spot::Fold));
                assert!(had);
                looked_at(&t, &format!("sub-joined-{look:?}-{position:?}-first"))?;
                t.bar.quick_view(Tile::Sound);
                tell(&mut t, 3)?;
                assert!(!has(&t.bar, Spot::Fold) && !has(&t.bar, Spot::Later));
                let panel = t.bar.panel_at(Panel::Quick);
                let end = t.bar.quick.spots.iter().map(|(at, _)| at.y + at.h).fold(0.0, f32::max);
                assert!(end <= panel.h - EDGE && end > panel.h - 2.0 * EDGE, "{look:?} {position:?}");
                looked_at(&t, &format!("sub-joined-{look:?}-{position:?}"))?;
                t.bar.quick_back();
                tell(&mut t, 3)?;
                assert!(has(&t.bar, Spot::Fold) && t.bar.panel_at(Panel::Quick) == was);
            }
        }
        Ok(())
    }

    /// Every name in a head, beside its switch or its button, and every row has the room it takes, in each language.
    #[test]
    fn no_word_is_cut() -> Result<()> {
        for language in crate::lang::measured().into_iter().map(|l| l.0) {
            crate::lang::choose(language);
            told(&Settings::default(), |bar, _| {
                let q = Quick { apps: Some(&[]), sound: Some((' ', 0)), outputs: &[], screens: &[], state: State { wifi: Some(true), bluetooth: Some(true), mode: Some(Mode::Balanced), sound: true, ..State::default() }, network: &Network::default(), devices: &[], battery: None, known: true, leaving: false };
                let inner = WIDE - 2.0 * EDGE;
                for tile in Tile::ALL.map(|(tile, _)| tile).into_iter().filter(|tile| q.state.views(*tile)) {
                    let head = head(tile, &q);
                    let ends = match head.aside {
                        Aside::Nothing => 0.0,
                        Aside::Switch(_) => SWITCH.0,
                        Aside::Button(..) => 34.0,
                    };
                    let (sign, name) = (bar.glyph.measure(&head.sign)?.0, bar.title.measure(&head.name)?.0);
                    assert!(crate::lang::fits(&head.name, SIGN + sign + 3.0 + 2.0 * NEAR + name + ends, inner), "{}", head.name);
                    for item in items(tile, &q) {
                        match item {
                            Item::Over(what) => assert!(crate::lang::fits(what, bar.dim.measure(what)?.0, inner), "{what}"),
                            Item::Row(row) => assert!(bar.face.measure(&row.name)?.0 <= inner - 12.0 - 40.0, "{}", row.name),
                            Item::App(_) => {}
                        }
                    }
                }
                Ok(())
            })?;
        }
        crate::lang::choose(lumbak_core::settings::Language::En);
        Ok(())
    }
}
