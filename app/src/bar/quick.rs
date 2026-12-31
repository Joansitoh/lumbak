//! The status pill's panel: in the sections the user has chosen and in that order, the wide tiles, each with how it is
//! under its name; the sliders of the sound, and of the screens; the small tiles, in pages
//! when there are too many; and the foot, with the battery, the settings, and leaving. Which tiles there are, what each
//! does and where everything goes is `lumbak_core::quick`'s. What a tile has more to say or to choose is a subview, which takes
//! the place of all of it (`quick/subview.rs`).
//!
//! Like the pill's, it is a stack of pieces standing on the glass's foot. Each is painted once, when it comes: all that
//! is painted on it is in its [`Key`], so what says something else is another piece. What changes with use (how full a
//! slider is and its number, which row of a subview is the one, whether a tile is on, what is under the pointer) is moved or
//! faded by the compositor. Only the sound's sign and what a wide tile says are painted again, alone, when they are
//! others.
//!
//! The pencil in its foot puts it in the edit mode: the user's tiles, each with a cross that takes it away, and under them
//! those there are to add. Any of them is dragged to where it is wanted, and is wide or small by that. The sliders wait outside. What
//! it does to the settings is the loop's (`crate::quick::edit`): here a tile that is dragged only shows where it would go.
//!
//! A tile is one piece whatever its shape ([`Form`]): its box grows or shrinks, its sign and its name go from one place to the
//! other, and only the rest is another ([`Dress`]).
mod foot;
mod hand;
mod lay;
mod settle;
mod slider;
mod tiles;
pub(super) mod style;
pub(super) mod brief;
mod loose;
pub(super) mod subview;
use hand::{Held, Taken};
use settle::Told;
pub(super) use slider::{Sliders, filled};
use slider::{Gauge, Line, Shown, Slider, part, slider_of};
use tiles::{Dress, output, says};
pub(super) use tiles::mode;
pub use tiles::told;
pub use subview::notes::beam;

pub(super) use subview::daily::{Daily, Days};
pub use subview::{daily::What as Planned, keys, mail::{self, Act}, themes, vault};
use super::main_pill::home::{along, chip, sign};
use super::*;
use crate::feeds::mixer::{ICON, Playing};
use crate::feeds::desk::Does as OnDesk;
use crate::feeds::plan::Does as OnPlan;
use super::start::{Pick, Touch};
use lumbak_compose::{Cloud, Level, Piece, Reveal, Ring, Stand, Swing, leave_in};
use lumbak_core::blocks::Kind;
use lumbak_core::calc::Calc;
use lumbak_core::order;
use lumbak_core::panel::{self, Asked, What};
use lumbak_core::quick::{self as rules, Change, Does, Mode, Place, Section, State, Tile};
use lumbak_core::shortcut;
use lumbak_core::theme::{self, Slide};
use lumbak_platform::status::{self, Battery, Network, NetworkKind};
use std::time::{Duration, Instant};
use style::{Rail, Style};

const WIDE: f32 = 360.0;
const EDGE: f32 = 18.0;
/// A slider's row, a screen's name over its slider, a row of a subview, and the foot.
const ROW: f32 = 40.0;
const NAMED: f32 = 18.0;
const LISTED: f32 = 34.0;
const FOOT: f32 = 32.0;
/// An app's row in the mixer (its name over its slider), its bar, and where its slider's row starts in it.
const MIXED: f32 = 56.0;
const THIN: f32 = 20.0;
const UNDER: f32 = 16.0;
/// A wide tile.
const CARD: f32 = 56.0;
/// From the sides of a loose panel to the ends of its foot.
const LOOSE: f32 = 10.0;
/// Between two tiles, and between two sections.
const GAP: f32 = 8.0;
const APART: f32 = 14.0;
/// The dots of the pages: how high their row is, and how wide what answers for each.
const PAGES: f32 = 24.0;
const DOT: f32 = 6.0;
/// What answers for the arrow of a wide tile with a subview, at its end.
const OPENS: f32 = 36.0;
/// What its arrow leaves free at its end: what it says goes under what answers for the arrow, not under the arrow.
#[cfg(test)]
const ENDS: f32 = 31.0;
/// What stands out a little from the glass.
const RAISED: Color = Color { A: 17, ..WHITE };
/// The cross on a tile in the edit mode, how far out of the tile's corner it is, and how far around it a click still counts.
const CROSS: f32 = 20.0;
const OUT: f32 = 5.0;
const ROUND: f32 = 3.0;
/// A sign that is not to stand out.
const PALE: Color = Color { A: 168, ..WHITE };
/// How much is seen of the box and of the sign of a tile there is to add; and the ground of a section with none.
const FAINT: f32 = 0.6;
const DIMMED: f32 = 0.66;
const HOLLOW: Color = Color { A: 10, ..WHITE };
/// How far over or under the tiles of a section one in the hand is still theirs.
const REACH: f32 = 20.0;
/// The mark of what opens something of Windows'.
const AWAY: &str = "\u{E8A7}";
/// And of what opens a subview, and of what can be added.
const INTO: &str = "\u{E76C}";
const PLUS: &str = "\u{E710}";
/// And, in the edit mode, of what has keys of its own.
const KEYED: &str = "\u{E765}";

/// After the button goes down on a slider, how long the fill takes to get there on its spring. Only
/// then can it be put under the pointer without a jump.
pub const REACHES: Duration = Duration::from_millis(250);

/// What the panel shows.
pub struct Quick<'a> {
    /// The sound's glyph and its volume of 100; none without an output.
    pub sound: Option<(char, u8)>,
    /// Where the sound can go: Windows' id, its name, and whether it goes there.
    pub outputs: &'a [(&'a str, &'a str, bool)],
    /// The apps that have a sound, for the mixer. None: it isn't known yet.
    pub apps: Option<&'a [Playing]>,
    /// The screens whose brightness can be set: Windows' id, its name, and it, of 100.
    pub screens: &'a [(&'a str, &'a str, u8)],
    /// What the PC has of what the tiles are about, and how it is.
    pub state: State,
    pub network: &'a Network,
    /// The names of the Bluetooth devices connected.
    pub devices: &'a [String],
    pub battery: Option<Battery>,
    /// The PC has been asked: before that there is no telling what it has.
    pub known: bool,
    /// Whether the foot offers the ways of leaving (asked for with its power button).
    pub leaving: bool,
}

/// How a tile is told, by where it is: among the wide ones, among the small, or among those there are to add.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Form {
    Wide,
    Small,
    More,
}

/// What the panel is made of, with all that is painted on each.
#[derive(PartialEq)]
enum Key {
    /// A new version of lumbak waits, or is being put in place: what is said of it, and on its button.
    Offer(String, Option<&'static str>),
    Tile(Tile, Form),
    /// Of a subview: what is behind the row that is the one (it moves to another when that one is chosen); and a row,
    /// by its id and its name.
    Mark(Tile),
    /// What is under some rows of a subview: whose, what is said over them, and whether they go to Windows' own.
    Card(Tile, &'static str, bool),
    Row(Tile, String, String),
    /// The way to the themes, with the name of the one there is.
    Theme(String),
    /// One of the sliders: the screen's id (or nothing: the sound's), its name if that is on it, and its size.
    Slide(String, String, (u32, u32)),
    /// An app in the volume mixer: its key, its name, and whether it has an icon.
    App(String, String, bool),
    Name(String, String),
    /// The glass under something, where the panel is loose; and what is playing.
    Pane(usize),
    Playing,
    /// The dots, so many.
    Pages(usize),
    /// In the edit mode: the cross of a tile, what is in the place of the tiles of a section with none, what is said over those there
    /// are to add, and their dots; what can be done; and the way out.
    Cross(Tile),
    Empty(Section),
    Add,
    Shelves(usize),
    Hint,
    Done,
    Battery(char, u8),
    /// That there are tiles to add: the signs of some of them, and whether there is room for words.
    More(String, bool),
    Pencil,
    Gear,
    Lock,
    Power,
    Cancel,
    Way(usize),
    /// The head of a subview: the way back, the sign and the name of its tile, and at its end a switch or a button; and what holds the
    /// rest of it.
    Back,
    Sign(Tile, String),
    /// (How wide goes with it: it is painted cut where it doesn't fit, and there may be more room later.)
    Title(Tile, String, u32),
    Switch(Tile),
    Aside(Tile),
    Body(Tile),
    /// What takes a tile's keys out.
    Unkey,
    /// What is in the mail's.
    Mail(mail::Bit),
    /// And in the passwords'.
    Vault(vault::Bit),
}

impl Key {
    /// The tile it is, or is the cross of.
    fn tile(&self) -> Option<Tile> {
        if let Key::Tile(tile, _) | Key::Cross(tile) = self { Some(*tile) } else { None }
    }
}

/// What a piece holds that changes without a paint.
enum Inside {
    Nothing,
    Slider(Box<Slider>),
    /// What a row says, and whether it is the one.
    Row(Surface, bool),
    Tile(Box<Dress>),
    /// A button's colour, and its words over it.
    Button { _lit: Plate, _words: Surface },
    /// Over the dot of the page that shows, or the list of the mail that does.
    Dots(Plate),
    /// The card under some rows of a subview, as high as they are.
    Card(Plate),
    /// A line to write in.
    Line(subview::form::Line),
    /// What an entry of a vault says: all but its user, and that, which gives its place to what was copied, or not.
    Entry(Surface, Surface, bool),
    /// What empties as time goes by, or turns while something is waited for.
    Ring { _left: Option<Level>, _ring: Ring },
    /// A code: whether it is the one after, and so smaller.
    Next(bool),
    /// A switch's colour and its knob, and whether it is on.
    Switch(Plate, Plate, bool),
    /// The button at the end of a subview's head, while what it asks for is being done.
    Spins,
    /// The dot on the way to the settings, while a new version waits there.
    Dot(Plate),
    Pane(Glass),
    Disc(loose::Disc),
}

struct Part {
    key: Key,
    piece: Piece,
    inside: Inside,
    /// Where it is in the panel.
    at: Shape,
    /// Where it was last told to stand, up from the foot.
    up: f32,
    new: bool,
}

impl Part {
    /// The plate on it glides to `at`; if it has none yet, it has one there, of that colour. Whether it is new.
    fn glides(&mut self, painter: &Painter, at: Shape, tint: Color) -> Result<bool> {
        if let Inside::Dots(plate) = &self.inside {
            return plate.go(at).map(|()| false);
        }
        let plate = Plate::new(painter, at, tint)?;
        self.piece.surface.visual().hold(plate.visual())?;
        self.inside = Inside::Dots(plate);
        Ok(true)
    }
}

/// The panel: its pieces as last shown, standing on the status pill's foot.
pub(super) struct Pieces {
    pub stand: Stand,
    /// What a click can land on, as laid.
    pub spots: Vec<(Shape, Spot)>,
    parts: Vec<Part>,
    size: (f32, f32),
    held: Option<Held>,
    /// Over what is under the pointer.
    light: Plate,
    hot: Option<Spot>,
    /// The tile whose subview is open, and the one it was the last time the panel was laid. It lasts as long as the panel is open, as
    /// the page of the small ones does.
    pub(super) view: Option<Tile>,
    viewed: Option<Tile>,
    /// When what shows took the place of another.
    came: Option<Instant>,
    body: Option<subview::Body>,
    /// The other columns of the passwords, while they are seen bigger.
    sides: [Option<subview::Body>; 2],
    mail: mail::Desk,
    pub(super) vault: vault::Desk,
    /// Whose keys are being chosen, and how that goes.
    desk: keys::Desk,
    /// What can be clicked in its head.
    heads: Vec<(Shape, Spot)>,
    /// A widget is telling its lines in it.
    telling: bool,
    /// What is in the calculator, which stays there while lumbak runs.
    calc: Calc,
    pub(super) briefs: brief::Briefs,
    /// The edit mode is on; the page of the tiles there are to add, and the one that showed the last time the panel was laid.
    editing: bool,
    shelf: usize,
    racked: usize,
    /// How far the wheel has gone towards another page. (A touchpad tells it bit by bit.)
    rolled: f32,
    taken: Option<Taken>,
    /// In it, the tiles that show, wide and small, and every place.
    mine: [Vec<Tile>; 2],
    cells: Vec<(What, Place)>,
    page: usize,
    /// The page that showed the last time it was told.
    shown: usize,
    /// In a trial: as if there were only so much room, in px at 100 %.
    low: Option<f32>,
    /// What plays; and whether the panel's own glass is out of sight.
    song: Option<loose::Song>,
    shed: std::cell::Cell<bool>,
    /// The blur under all that has a glass of its own there, for them not to have one each.
    cloud: Option<Cloud>,
    /// What it is painted with, by its theme; and while a subview is told, its accent, for `Bar::lit` and `Bar::accent`.
    pub style: Rc<Style>,
    pub inked: Option<(Tint, Color)>,
}

impl Pieces {
    /// The address of that mailbox of the user's.
    pub(super) fn mailbox(&self, n: usize) -> Option<String> {
        self.mail.address(n)
    }

    pub fn new(painter: &Painter, scale: f32, flat: bool) -> Result<Self> {
        let (stand, nowhere) = (Stand::new(painter, (WIDE * scale).round())?, Shape::default());
        let light = Plate::new(painter, nowhere, Color { A: 22, ..WHITE })?;
        light.visual().SetOpacity(0.0)?;
        // (The chosen one comes when it is told how things are.)
        let style = Rc::new(Style::new(painter, style::Wants::new(&Default::default(), flat, scale), (1.0, 1.0))?);
        stand.visual().hold(light.visual())?;
        Ok(Pieces { stand, spots: Vec::new(), parts: Vec::new(), size: (1.0, 1.0), held: None, light, hot: None, view: None, viewed: None, came: None, body: None, sides: [None, None], mail: mail::Desk::default(), vault: vault::Desk::default(), desk: Default::default(), heads: Vec::new(), telling: false, calc: Calc::default(), briefs: Default::default(), editing: false, shelf: 0, racked: 0, rolled: 0.0, taken: None, mine: Default::default(), cells: Vec::new(), page: 0, shown: 0, low: None, song: None, shed: Default::default(), cloud: None, style, inked: None })
    }

    /// A subview has just been opened, and what is in it is still to be seen: whatever is told of it now is there from the start.
    fn unseen(&self) -> bool {
        self.view.is_some() && self.came.is_some_and(|at| at.elapsed().as_millis() < subview::GOES.into())
    }

    /// Where the bar of that slider of the panel's is in it, and whether what fills it ends round.
    fn bar_of(&self, spot: Spot) -> Option<(Shape, bool)> {
        self.parts.iter().find_map(|p| match &p.inside {
            Inside::Slider(slider) if slider.spot == spot => Some((Shape { x: p.at.x + slider.bar.x, y: p.at.y + slider.bar.y, ..slider.bar }, matches!(slider.gauge, Gauge::Fill(_)))),
            _ => None,
        })
    }

    /// The panel is going: nothing in it is held or under the pointer any more, and it will open as it is.
    pub fn let_all_go(&mut self) -> Result<()> {
        if self.view == Some(Tile::Notes) {
            crate::feeds::desk::leave();
        }
        (self.held, self.view, self.page, self.shown) = (None, None, 0, 0);
        (self.editing, self.shelf, self.racked, self.taken) = (false, 0, 0, None);
        self.mail.shut();
        self.vault.shut();
        self.point(None)
    }

    /// Where the light goes for `spot`: the spots count from the panel's top, and it from its foot.
    fn lit(&self, spot: Spot) -> Option<Shape> {
        self.spots.iter().find(|(_, s)| *s == spot).map(|(at, _)| Shape { y: at.y - self.size.1, ..*at })
    }

    /// The pointer is on `spot`, or on none: the light goes there. (A slider shows by itself that it
    /// follows the pointer.)
    pub fn point(&mut self, spot: Option<Spot>) -> Result<()> {
        if let Some(body) = &self.body {
            body.near(spot)?;
        }
        let spot = spot.filter(|s| self.held.is_none() && !matches!(s, Spot::Volume | Spot::Bright(_) | Spot::App(_) | Spot::Black | Spot::Desk(OnDesk::Text | OnDesk::Search | OnDesk::Name) | Spot::Plan(OnPlan::Write) | Spot::Vault(vault::Act::Slot(_))));
        if spot == self.hot {
            return Ok(());
        }
        pointer::follow(&self.light, self.hot.is_some(), spot.is_some(), spot.and_then(|s| self.lit(s)))?;
        self.hot = spot;
        Ok(())
    }

    /// It goes out if what it was on is no longer there; and where only that is longer or shorter now (the name of another month), it goes along.
    pub(super) fn relight(&mut self) -> Result<()> {
        let Some(spot) = self.hot else { return Ok(()) };
        let was = self.light.to();
        match self.lit(spot) {
            Some(at) if at == was => Ok(()),
            Some(at) if (at.x, at.y, at.h) == (was.x, was.y, was.h) => self.light.go(at),
            _ => self.point(None),
        }
    }

    /// The light is over all there is, whatever has come since.
    pub(super) fn light_over(&self) -> Result<()> {
        let all = self.stand.visual().Children()?;
        all.Remove(self.light.visual())?;
        all.InsertAtTop(self.light.visual())
    }

    /// That tile is over the rest, and the light over all.
    fn raise(&self, tile: Tile) -> Result<()> {
        if let Some(part) = subview::tile(&self.parts, Some(tile)) {
            let all = self.stand.visual().Children()?;
            all.Remove(part.piece.surface.visual())?;
            all.InsertAtTop(part.piece.surface.visual())?;
        }
        self.light_over()
    }

    /// How the sign of a cross is written.
    pub fn cross(&self) -> Text {
        self.style.mark.tinted(Color { A: 255, R: 24, G: 24, B: 24 })
    }

    fn slider(&self, spot: Spot) -> Option<&Slider> {
        slider_of(&self.parts, spot).or_else(|| self.body.as_ref().and_then(|body| slider_of(body.parts(), spot)))
    }
}

/// The panel being laid out again: the pieces there were, and those there are now.
struct Laying<'a> {
    stand: &'a Stand,
    old: Vec<Part>,
    parts: Vec<Part>,
    /// Signs and words that gave their place to others.
    signs: Vec<Surface>,
    spots: Vec<(Shape, Spot)>,
}

impl Laying<'_> {
    /// The piece `key` at that place: the one there was, or a new one, painted now and never again.
    fn piece(&mut self, key: Key, at: Shape, draw: impl FnOnce(&Context) -> Result<()>) -> Result<&mut Part> {
        let mut draw = Some(draw);
        self.places(key, at, &mut |dc| draw.take().map_or(Ok(()), |draw| draw(dc)))
    }

    /// (Once in the program, as `Surface::paint`.)
    #[inline(never)]
    fn places(&mut self, key: Key, at: Shape, draw: &mut dyn FnMut(&Context) -> Result<()>) -> Result<&mut Part> {
        let part = match self.old.iter().position(|p| p.key == key) {
            Some(i) => Part { at, new: false, ..self.old.swap_remove(i) },
            None => {
                let piece = self.stand.piece(at.w as u32, at.h as u32)?;
                piece.surface.paint(draw)?;
                Part { key, piece, inside: Inside::Nothing, at, up: 0.0, new: true }
            }
        };
        let n = self.parts.len();
        self.parts.push(part);
        Ok(&mut self.parts[n])
    }
}

impl Bar {
    pub(super) fn quick_size(&self) -> (f32, f32) {
        self.quick.size
    }

    /// Whether the volume mixer shows, or could with a click, for it to come whole; or the big player: only then are the apps' sounds followed.
    pub fn mixing(&self) -> bool {
        self.open == Some(Panel::Quick) || self.has_block(Kind::Mixer) || self.playing()
    }

    /// And that page of the small ones shows. (One that isn't there is the last there is.)
    pub fn quick_page(&mut self, page: usize) {
        self.quick.page = page;
    }

    /// The edit mode is on, or off, the next time the panel is told how things are. (A tile in the hand goes back.)
    pub fn quick_edit(&mut self, on: bool) {
        (self.quick.view, self.quick.shelf, self.quick.taken) = (None, 0, None);
        self.quick.editing = on;
    }

    pub fn editing(&self) -> bool {
        self.open == Some(Panel::Quick) && self.quick.editing
    }

    /// And that page of the tiles there are to add shows.
    pub fn quick_shelf(&mut self, page: usize) {
        self.quick.shelf = page;
    }

    /// For a trial: the panel is laid as on a screen with only so much room.
    pub fn quick_low(&mut self, room: Option<f32>) {
        self.quick.low = room;
    }

    /// The panel is painted with the theme the settings say, as it is now: of another, nothing of what there was is kept, and all of it
    /// comes again.
    pub(super) fn restyle(&mut self, painter: &Painter) -> Result<()> {
        let wants = style::Wants::new(&self.chosen, self.flat(), self.screen.scale);
        if self.quick.style.of == wants {
            return Ok(());
        }
        let new = Rc::new(Style::new(painter, wants, (self.px(WIDE), self.tallest()))?);
        let (old, open) = (std::mem::replace(&mut self.quick.style, new), self.open == Some(Panel::Quick));
        // (The ground of one takes the place of the other's; at each step of the slider of how dark it is, at once.)
        let held = self.holds(Spot::Black);
        if open {
            self.ground_comes(if held { 0 } else { 160 })?;
        }
        if let (Some(floor), false) = (&old.floor, held) {
            floor.show(false, 260)?;
            self.bin(old);
        }
        // Where the themes are chosen nothing but the ground is written or painted with it.
        if self.quick.view == Some(Tile::Theme) && self.quick.viewed == self.quick.view {
            return Ok(());
        }
        for p in std::mem::take(&mut self.quick.parts) {
            p.piece.surface.leave()?;
            self.bin(p);
        }
        self.body_away();
        Ok(())
    }

    /// What a subview had goes, once it has gone from sight.
    fn body_away(&mut self) {
        let all = [self.quick.body.take(), self.quick.sides[0].take(), self.quick.sides[1].take()];
        all.into_iter().flatten().for_each(|body| self.bin(body));
    }

    pub(super) fn ground_comes(&self, ms: u32) -> Result<()> {
        let Some(floor) = &self.quick.style.floor else { return Ok(()) };
        self.glass_of(Panel::Quick).floor(floor.visual())?;
        floor.show(true, ms)
    }

    /// The panel's own ground is under what it holds, or goes: closed, the pill is as the rest of the bar.
    pub(super) fn ground_shows(&self, on: bool) -> Result<()> {
        if on {
            return self.ground_comes(160);
        }
        self.quick.style.floor.as_ref().map_or(Ok(()), |floor| floor.show(false, 220))
    }

    /// What a subview is told with has the colours and the letters of the panel's theme. (The rest of the bar keeps its own.)
    pub(super) fn themed<T>(&mut self, tell: impl FnOnce(&mut Self) -> T) -> T {
        if self.quick.style.of.is_plain() || self.quick.inked.is_some() {
            return tell(self);
        }
        let style = self.quick.style.clone();
        let swap = |bar: &mut Self, [face, dim, title, glyph]: [Text; 4]| [std::mem::replace(&mut bar.face, face), std::mem::replace(&mut bar.dim, dim), std::mem::replace(&mut bar.title, title), std::mem::replace(&mut bar.glyph, glyph)];
        let was = swap(self, [&style.name, &style.state, &style.title, &style.glyph].map(Text::clone));
        self.quick.inked = Some((style.accent, style.shade));
        let told = tell(self);
        self.quick.inked = None;
        swap(self, was);
        told
    }

    /// What stands out a little from the panel, where a subview is told.
    pub(super) fn raised(&self) -> Color {
        if self.quick.style.of.is_plain() { RAISED } else { self.quick.style.card }
    }
}

#[cfg(test)]
impl Bar {
    /// Everything that can be clicked is in the panel, and the panel on the screen.
    pub fn quick_is_sound(&self, when: &str) {
        let (w, h) = self.quick.size;
        assert!(h <= self.tallest(), "{when}: {h}");
        for (at, spot) in &self.quick.spots {
            assert!(at.x >= 0.0 && at.x + at.w <= w && at.y >= 0.0 && at.y + at.h <= h, "{when}: {spot:?} at {at:?}");
        }
        // (A subview has its way back; and the main view none. Off its bar, what puts it away is in that place.)
        let back = |spot: &Spot| *spot == Spot::Back || self.floats() && *spot == Spot::Vault(subview::vault::Act::Shut);
        assert_eq!(self.quick.spots.iter().filter(|(_, spot)| back(spot)).count(), usize::from(self.quick.view.is_some()), "{when}");
    }
}

#[cfg(test)]
pub(super) mod tests;
