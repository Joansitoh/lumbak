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
pub(super) mod style;
pub(super) mod brief;
mod loose;
pub(super) mod subview;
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
/// Between two tiles, and between two sections.
/// From the sides of a loose panel to the ends of its foot.
const LOOSE: f32 = 10.0;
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

/// All there is of a tile.
struct Dress {
    /// Its box, the circle of its icon (in a theme with any) and its colour over them, how much is seen of each, and where they go, from
    /// where the tile is held.
    ground: Plate,
    circle: Option<Plate>,
    lit: Plate,
    seen: [f32; 3],
    own: Shape,
    around: Shape,
    glow: Shape,
    /// Its sign, its name, and the rest, each with what it says; and where those first two go, here and in the head of its subview.
    words: [(Piece, String); 3],
    signs: [Shape; 2],
}

impl Dress {
    /// All of it goes to its place, or is there.
    fn settle(&self, swing: Option<Swing>) -> Result<()> {
        let places = [self.signs[0], self.signs[1], self.own];
        for ((word, _), at) in self.words.iter().zip(places) {
            if let Some(swing) = swing { word.go(at.x, -at.y, swing)? } else { word.hold(at.x, -at.y)? }
        }
        for (plate, at) in [(Some(&self.ground), self.own), (self.circle.as_ref(), self.around), (Some(&self.lit), self.glow)] {
            let Some(plate) = plate else { continue };
            if let Some(swing) = swing { plate.go_as(at, swing)? } else { plate.put(at)? }
        }
        Ok(())
    }
}

struct Slider {
    spot: Spot,
    /// What it is of. The sound's changes with it (and mutes).
    sign: Surface,
    what: char,
    bar: Shape,
    gauge: Gauge,
    count: Digits,
    /// Where the slider is all its box, the same number and the same icon in the ink of what fills it: they are on that, and are seen
    /// as far as it is.
    over: Option<(Digits, Surface)>,
    /// Where the number ends (or its middle), and its top.
    at: (f32, f32),
    middle: bool,
}

/// What shows how full a slider is.
enum Gauge {
    Fill(Plate),
    /// What shows of the whole follows a level.
    Level(Level, #[expect(dead_code, reason = "kept: it goes with it")] Box<(Reveal, Surface)>),
}

/// `bar` filled up to `part` of it, 0 to 1; from its foot, if it is higher than wide. Empty, it is still a dot: its round end.
pub(super) fn filled(bar: Shape, part: f32) -> Shape {
    if bar.h > bar.w {
        let h = bar.w + (bar.h - bar.w) * part;
        return Shape { y: bar.y + bar.h - h, h, ..bar };
    }
    Shape { w: bar.h + (bar.w - bar.h) * part, ..bar }
}

/// How far along `bar` that point is, 0 to 1; up from its foot, if it is higher than wide. `ends`: what fills it ends round, about the point.
fn part(bar: Shape, ends: bool, x: f32, y: f32) -> f32 {
    if !ends {
        return if bar.h > bar.w { 1.0 - (y - bar.y) / bar.h } else { (x - bar.x) / bar.w }.clamp(0.0, 1.0);
    }
    if bar.h <= bar.w {
        return along(bar, x);
    }
    1.0 - ((y - bar.y - bar.w / 2.0) / (bar.h - bar.w)).clamp(0.0, 1.0)
}

impl Slider {
    /// It shows `part`, 0 to 1: at once, or on its way there.
    fn show(&self, part: f32, at_once: bool) -> Result<()> {
        let (to, said) = (filled(self.bar, part), style::said(matches!(self.gauge, Gauge::Fill(_)), part));
        match &self.gauge {
            Gauge::Fill(fill) if at_once => fill.put(to)?,
            Gauge::Fill(fill) => fill.go(to)?,
            Gauge::Level(level, _) if at_once => level.put(part)?,
            Gauge::Level(level, _) => level.go(part)?,
        }
        let wide = self.count.wide(&said);
        let left = if self.middle { self.at.0 - (wide / 2.0).round() } else { self.at.0 - wide };
        for count in [Some(&self.count), self.over.as_ref().map(|over| &over.0)].into_iter().flatten() {
            count.show(&said)?;
            count.place(left, self.at.1)?;
        }
        Ok(())
    }
}

/// How a slider is to look: where its parts are, and with what they are painted.
struct Shown<'a> {
    form: Slide,
    rail: Rail,
    tint: Tint,
    rest: Color,
    count: &'a Text,
    /// The ink on what fills it, where that is all its box.
    over: Option<Color>,
    glyph: Text,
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

/// A slider with the button down on it.
#[derive(Clone, Copy)]
struct Held {
    spot: Spot,
    /// Where its bar is in the screen's window.
    bar: Shape,
    /// Whether what fills it ends round.
    ends: bool,
    since: Instant,
}

/// A tile with the button down on it, in the edit mode.
struct Taken {
    tile: Tile,
    /// Where in the screen's window the button went down, and where the pointer is now. (Not in the panel, which grows meanwhile.)
    from: (f32, f32),
    at: (f32, f32),
    /// How far from the tile's corner that was, in px and of its size, 0 to 1.
    off: (f32, f32),
    grip: (f32, f32),
    moves: bool,
    /// The user's tiles that show, wide and small, as they were.
    was: [Vec<Tile>; 2],
    /// In which of the two it was, and its place there; and the same if it were let go now. None: among those there are to add.
    home: Option<(usize, usize)>,
    to: Option<(usize, usize)>,
    /// The most tiles each of the two has had since: they are as long as that until it is let go.
    most: [usize; 2],
}

impl Taken {
    /// The user's tiles as they would be if it were let go now.
    fn lists(&self) -> [Vec<Tile>; 2] {
        let mut now = self.was.clone();
        if let Some((of, n)) = self.to {
            now.iter_mut().for_each(|all| all.retain(|tile| *tile != self.tile));
            let n = n.min(now[of].len());
            now[of].insert(n, self.tile);
        }
        now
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
        let (stand, nowhere) = (Stand::new(painter, (WIDE * scale).round())?, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 });
        let light = Plate::new(painter, nowhere, Color { A: 22, ..WHITE })?;
        light.visual().SetOpacity(0.0)?;
        // (The chosen one comes when it is told how things are.)
        let style = Rc::new(Style::new(painter, style::Wants::new(&Default::default(), flat, scale), (1.0, 1.0))?);
        stand.visual().Children()?.InsertAtTop(light.visual())?;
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
        if let Some(at) = spot.and_then(|s| self.lit(s)) {
            // (It was out: it appears there.)
            if self.hot.is_some() { self.light.go(at)? } else { self.light.put(at)? }
        }
        if spot.is_some() != self.hot.is_some() {
            self.light.fade(if spot.is_some() { 1.0 } else { 0.0 })?;
        }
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

/// Where an app's slider goes, and how wide it is. `shows`: it is seen, and goes where it goes on its way.
#[derive(Clone, Copy)]
struct Line {
    x: f32,
    y: f32,
    wide: f32,
    shows: bool,
}

/// The mixer's sliders in a block of the Start menu, and what a click on them can land on, from the block's top.
pub(super) struct Sliders {
    pub stand: Stand,
    parts: Vec<Part>,
    pub spots: Vec<(Shape, Spot)>,
}

impl Sliders {
    pub fn new(painter: &Painter, wide: f32) -> Result<Self> {
        Ok(Sliders { stand: Stand::new(painter, wide)?, parts: Vec::new(), spots: Vec::new() })
    }

    /// The slider held goes to `part` of its way.
    pub fn show(&self, spot: Spot, part: f32, at_once: bool) -> Result<()> {
        slider_of(&self.parts, spot).map_or(Ok(()), |slider| slider.show(part, at_once))
    }
}

fn slider_of(parts: &[Part], spot: Spot) -> Option<&Slider> {
    parts.iter().find_map(|p| match &p.inside {
        Inside::Slider(slider) if slider.spot == spot => Some(&**slider),
        _ => None,
    })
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

/// The panel as it is laid out again, for `Bar::quick_settle`: the pieces that go, those there are, and what gave its place to others; what can
/// be clicked; how high it is, without the month and with it; and how far to a side the small tiles and those there are to add have turned.
struct Told {
    old: Vec<Part>,
    parts: Vec<Part>,
    signs: Vec<Surface>,
    spots: Vec<(Shape, Spot)>,
    own: f32,
    high: f32,
    turned: f32,
    racked: f32,
    /// The foot has something else than the battery.
    busy: bool,
}

/// A tile's glyph and its name, for the panel and for the settings window.
pub fn told(tile: Tile) -> (&'static str, &'static str) {
    let say = crate::say::<&'static str>;
    match tile {
        Tile::Network => ("\u{E701}", say("Network", "Red")),
        Tile::Bluetooth => ("\u{E702}", "Bluetooth"),
        Tile::Sound => ("\u{E767}", say("Sound", "Sonido")),
        Tile::Power => ("\u{E945}", say("Power", "Energía")),
        Tile::Quiet => ("\u{E708}", say("Quiet", "No molestar")),
        Tile::Dark => ("\u{E793}", say("Dark", "Oscuro")),
        Tile::Awake => ("\u{EC32}", say("Keep awake", "Sin reposo")),
        Tile::Night => ("\u{F08C}", say("Night light", "Luz nocturna")),
        Tile::Saver => ("\u{EC0A}", say("Saver", "Ahorro")),
        Tile::Airplane => ("\u{E709}", say("Airplane", "Avión")),
        Tile::Hotspot => ("\u{E88A}", say("Hotspot", "Zona Wi-Fi")),
        Tile::Snip => ("\u{E7A8}", say("Screenshot", "Captura")),
        Tile::Picker => ("\u{EF3C}", say("Pick colour", "Color")),
        Tile::Cast => ("\u{E703}", say("Cast", "Transmitir")),
        Tile::Project => ("\u{E7F4}", say("Project", "Proyectar")),
        Tile::Access => ("\u{E776}", say("Accessibility", "Accesibilidad")),
        Tile::Captions => ("\u{E7F0}", say("Captions", "Subtítulos")),
        Tile::Sharing => ("\u{E72D}", say("Sharing", "Compartir")),
        Tile::Settings => ("\u{E713}", say("Settings", "Configuración")),
        // (As the widget they are of.)
        Tile::Load | Tile::Ai | Tile::Devices => tile.widget().map_or(("", ""), |widget| {
            let (glyph, name, _) = sheet::widgets::told(widget);
            (glyph, name)
        }),
        Tile::Mail => ("\u{E715}", say("Mail", "Correo")),
        Tile::Vault => ("\u{E8D7}", say("Passwords", "Contraseñas")),
        Tile::Theme => ("\u{E790}", say("Theme", "Tema")),
        Tile::Keys => (KEYED, say("Shortcut", "Atajo")),
        Tile::Calc => ("\u{E8EF}", say("Calculator", "Calculadora")),
        Tile::Notes => ("\u{E70B}", say("Notes", "Notas")),
        Tile::Agenda => ("\u{E787}", say("Calendar", "Calendario")),
    }
}

pub(super) fn mode(mode: Mode) -> &'static str {
    let say = crate::say::<&'static str>;
    match mode {
        Mode::Efficiency => say("Efficiency", "Eficiencia"),
        Mode::Balanced => say("Balanced", "Equilibrado"),
        Mode::Performance => say("Performance", "Rendimiento"),
    }
}

/// Where the sound goes, by its name. Windows says after it, in brackets, whose it is: its subview has it whole.
fn output<'a>(q: &Quick<'a>) -> &'a str {
    q.outputs.iter().find(|o| o.2).map_or("", |o| o.1.split(" (").next().unwrap_or(o.1))
}

/// What a tile says: its glyph, its name, and how things are, which a small one has no room for.
fn says(tile: Tile, q: &Quick) -> (String, String, String) {
    let (glyph, name) = told(tile);
    let say = |english: &str, spanish: &str| crate::say(english, spanish).to_string();
    let (off, on) = (say("Off", "Desactivado"), say("On", "Activado"));
    let wifi = matches!(q.network.kind, NetworkKind::Wifi { .. });
    match tile {
        // (With a radio the tile is of the Wi-Fi, whatever else is plugged in.)
        Tile::Network => match q.state.wifi {
            Some(true) if wifi => (status::network_glyph(q.network).into(), "Wi-Fi".into(), q.network.name.clone()),
            Some(true) => (glyph.into(), "Wi-Fi".into(), on),
            Some(false) => (glyph.into(), "Wi-Fi".into(), off),
            None if q.network.name.is_empty() => (status::network_glyph(q.network).into(), name.into(), say("Offline", "Sin conexión")),
            None => (status::network_glyph(q.network).into(), name.into(), q.network.name.clone()),
        },
        Tile::Bluetooth => (glyph.into(), name.into(), match (q.state.bluetooth, q.devices) {
            (Some(false), _) => off,
            (_, []) => on,
            (_, [one]) => one.clone(),
            (_, many) => format!("{} {}", many.len(), crate::say("devices", "dispositivos")),
        }),
        Tile::Sound => (glyph.into(), name.into(), output(q).into()),
        Tile::Power => (glyph.into(), name.into(), q.state.mode.map_or_else(|| say("Settings", "Configuración"), |is| mode(is).into())),
        _ => (glyph.into(), name.into(), q.state.on(tile).map_or_else(String::new, |is| if is { on } else { off })),
    }
}

/// What the foot of the edit mode says; and a section with no tile, in it.
fn hint() -> &'static str {
    crate::say("Drag to move, click for a shortcut", "Arrastra para mover, clic para un atajo")
}

fn hollow(section: Section) -> &'static str {
    if section == Section::Wide { crate::say("Drag a button here to make it wide", "Arrastra aquí un botón para hacerlo ancho") } else { crate::say("Drag a button here to make it small", "Arrastra aquí un botón para hacerlo pequeño") }
}

fn called(playing: &Playing) -> &str {
    if playing.app.app.is_empty() { crate::say("System sounds", "Sonidos del sistema") } else { &playing.app.name }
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

    /// The button came up with a tile in the hand: what that does to the user's. One there is to add that was only pressed is added.
    pub fn tile_dropped(&mut self) -> Option<Change> {
        let taken = self.quick.taken.take()?;
        let tile = taken.tile;
        Some(match taken.to {
            Some((of, _)) => Change::Put(tile, of == 0, std::mem::take(&mut taken.lists()[of])),
            None if taken.moves => Change::Away(tile),
            None => Change::Add(tile, tile.goes_wide(&self.chosen.quick_sections)),
        })
    }

    /// The button is down on that tile, with the pointer there in the screen's window.
    fn take_tile(&mut self, tile: Tile, (x, y): (f32, f32)) {
        let (panel, was) = (self.panel_at(Panel::Quick), self.quick.mine.clone());
        let home = was.iter().enumerate().find_map(|(of, all)| Some((of, all.iter().position(|one| *one == tile)?)));
        self.quick.taken = subview::tile(&self.quick.parts, Some(tile)).map(|p| {
            let off = (x - panel.x - p.at.x, y - panel.y - p.at.y);
            Taken { tile, from: (x, y), at: (x, y), off, grip: (off.0 / p.at.w, off.1 / p.at.h), moves: false, most: [was[0].len(), was[1].len()], was, home, to: home }
        });
    }

    /// The pointer is there: the tile in the hand goes along, once it has gone far enough not to be a click, and the rest make
    /// room for it where it would go. Far from both sections it would go back to where it was.
    // ponytail: only among those of the page that shows. Turning it with one in the hand if that is missed.
    fn drag_tile(&mut self, (x, y): (f32, f32)) -> Result<()> {
        let (far, reach, panel) = (self.px(order::TRAVEL), self.px(REACH), self.panel_at(Panel::Quick));
        let Some(taken) = &mut self.quick.taken else { return Ok(()) };
        if !taken.moves {
            if (x - taken.from.0).hypot(y - taken.from.1) < far {
                return Ok(());
            }
            taken.moves = true;
            let tile = taken.tile;
            self.quick.raise(tile)?;
        } else if taken.at == (x, y) {
            // (What has grown under a still pointer isn't somewhere else it has been taken to.)
            return Ok(());
        }
        let Some(taken) = &mut self.quick.taken else { return Ok(()) };
        taken.at = (x, y);
        let places = self.quick.cells.iter().filter_map(|(what, at)| match what {
            What::Wide(n) => Some(((0, *n), *at)),
            What::Small(n) => Some(((1, *n), *at)),
            What::Empty(of) => Some(((usize::from(*of == Section::Small), 0), *at)),
            _ => None,
        });
        let within = (panel.x - reach..panel.x + panel.w + reach).contains(&x);
        taken.to = rules::nearest(places, (x - panel.x, y - panel.y), reach).filter(|_| within).or(taken.home);
        Ok(())
    }

    /// For a trial: the panel is laid as on a screen with only so much room.
    pub fn quick_low(&mut self, room: Option<f32>) {
        self.quick.low = room;
    }

    /// The wheel turned there: the small tiles of the status pill's panel go to another page, or those there are to add if it
    /// is over them, or beside them. False if there is none that way.
    pub fn quick_turns(&mut self, (x, y): (f32, f32), notches: f32) -> bool {
        let add = self.quick.cells.iter().find(|(what, _)| *what == What::Add).filter(|_| self.editing()).map(|(_, at)| self.panel_at(Panel::Quick).y + at.y);
        let more = match self.hit(x, y) {
            Some(Hit::Quick(Spot::Add(_) | Spot::Shelf(_), _)) => true,
            Some(Hit::System) if add.is_some_and(|add| y >= add) => true,
            Some(Hit::System | Hit::Quick(Spot::Tile(_) | Spot::Page(_) | Spot::Hold(_) | Spot::Away(_), _)) => false,
            _ => return false,
        };
        let now = if more { self.quick.shelf } else { self.quick.page };
        let Some(to) = (if notches < 0.0 { Some(now + 1) } else { now.checked_sub(1) }) else { return false };
        let spot = if more { Spot::Shelf(to) } else { Spot::Page(to) };
        if self.open != Some(Panel::Quick) || self.on_row((x, y)) || !self.quick.spots.iter().any(|(_, s)| *s == spot) {
            return false;
        }
        self.quick.rolled += notches;
        if self.quick.rolled.abs() >= 1.0 {
            self.quick.rolled = 0.0;
            if more { self.quick.shelf = to } else { self.quick.page = to }
        }
        true
    }

    /// A slider, which goes to so many of 100 unless it is held: then it is already where the pointer is. `shows`: it is seen, and goes there
    /// on its way. What is `under` it is painted first.
    fn slider(&self, painter: &Painter, laying: &mut Laying, key: Key, (at, shows): (Shape, bool), look: &Shown, (what, spot, percent): (char, Spot, u8), under: &dyn Fn(&Context) -> Result<()>) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (rail, bar) = (look.rail, look.rail.bar);
        // (A thin one answers for more than what is seen of it.)
        let more = |v: f32| ((px(28.0) - v) / 2.0).max(0.0).round();
        let (mx, my) = (more(bar.w), more(bar.h).min(bar.y).min(at.h - bar.y - bar.h).max(0.0));
        laying.spots.push((Shape { x: at.x + bar.x - mx, y: at.y + bar.y - my, w: bar.w + 2.0 * mx, h: bar.h + 2.0 * my, ..bar }, spot));
        let written = |pen: &Text| -> Result<Surface> {
            let mut of = [0; 4];
            let of = what.encode_utf8(&mut of);
            let (w, h) = pen.measure(of)?;
            let surface = Surface::new(painter, w.ceil() as u32 + 1, h.ceil() as u32)?;
            surface.paint(|dc| pen.draw(dc, of, 0.0, 0.0, f32::MAX))?;
            surface.place((rail.sign.0 - w / 2.0).round(), (rail.sign.1 - h / 2.0).round())?;
            Ok(surface)
        };
        let part = laying.piece(key, at, |dc| {
            under(dc)?;
            fill(dc, bar, look.rest)
        })?;
        if part.new {
            let digits = |pen: &Text| Digits::new(painter, pen, "0123456789%", 4);
            let (count, sign) = (digits(look.count)?, written(&look.glyph)?);
            let over = look.over.map(|ink| Ok::<_, windows::core::Error>((digits(&look.count.tinted(ink))?, written(&look.glyph.tinted(ink))?))).transpose()?;
            let inside = part.piece.surface.visual().Children()?;
            let gauge = match look.form {
                // (What is lit is cut straight where it is, inside the shape of the whole.)
                Slide::Block | Slide::Pillar => {
                    let (level, lit) = (Level::new(painter)?, Surface::new(painter, bar.w as u32, bar.h as u32)?);
                    let ink = self.quick.style.fill().1;
                    lit.paint(|dc| fill(dc, Shape { x: 0.0, y: 0.0, ..bar }, ink))?;
                    let seen = if look.form == Slide::Pillar { Reveal::up(painter, &level, &lit)? } else { Reveal::new(painter, &level, &lit)? };
                    if let Some((count, sign)) = &over {
                        lit.visual().Children()?.InsertAtTop(sign.visual())?;
                        lit.visual().Children()?.InsertAtTop(count.visual())?;
                    }
                    (inside.InsertAtTop(sign.visual())?, inside.InsertAtTop(count.visual())?);
                    inside.InsertAtTop(seen.visual())?;
                    Gauge::Level(level, Box::new((seen, lit)))
                }
                Slide::Bar | Slide::Module => {
                    let fill = Plate::new(painter, bar, look.tint)?;
                    inside.InsertAtTop(fill.visual())?;
                    Gauge::Fill(fill)
                }
            };
            if over.is_none() {
                inside.InsertAtTop(sign.visual())?;
                // (A module says no number.)
                if look.form != Slide::Module {
                    inside.InsertAtTop(count.visual())?;
                }
            }
            let top = rail.count.1.round() - (count.high() / 2.0).round();
            part.inside = Inside::Slider(Box::new(Slider { spot, sign, what, bar, gauge, count, over, at: (rail.count.0, top), middle: rail.middle }));
        }
        let Inside::Slider(slider) = &mut part.inside else { return Ok(()) };
        slider.spot = spot;
        let mut gone = Vec::new();
        if slider.what != what {
            slider.what = what;
            let mut change = |sign: &mut Surface, pen: &Text| -> Result<()> {
                let new = written(pen)?;
                // (Next to the one there was: under what is lit, or on it.)
                sign.visual().Parent()?.Children()?.InsertAbove(new.visual(), sign.visual())?;
                new.enter(0.0, 0.0)?;
                let old = std::mem::replace(sign, new);
                old.leave()?;
                gone.push(old);
                Ok(())
            };
            change(&mut slider.sign, &look.glyph)?;
            if let (Some((_, sign)), Some(ink)) = (&mut slider.over, look.over) {
                change(sign, &look.glyph.tinted(ink))?;
            }
        }
        if self.quick.held.is_none_or(|held| held.spot != spot) {
            slider.show(percent as f32 / 100.0, part.new || !shows)?;
        }
        laying.signs.extend(gone);
        Ok(())
    }

    /// One of the panel's own, as its theme has them.
    fn slide(&self, painter: &Painter, laying: &mut Laying, id: &str, (at, shows): (Shape, bool), told: (char, Spot, u8)) -> Result<()> {
        let style = &*self.quick.style;
        let (sliders, rail, (tint, _, on)) = (&style.theme.sliders, style::rail(style.theme.sliders.form, (style.scale, style.of.flat), (at.w, at.h)), style.fill());
        let inside = sliders.form != Slide::Bar;
        let look = Shown {
            form: sliders.form,
            rail,
            tint,
            rest: style.rest(),
            count: &style.count,
            over: inside.then_some(on),
            glyph: style.slide.clone(),
        };
        self.slider(painter, laying, Key::Slide(id.into(), String::new(), (at.w as u32, at.h as u32)), (at, shows), &look, told, &|_| Ok(()))?;
        if told.1 == Spot::Volume {
            laying.spots.push((Shape { x: at.x + rail.sign.0 - self.px(17.0), y: at.y + rail.sign.1 - self.px(16.0), w: self.px(34.0), h: self.px(32.0), r: self.px(16.0) }, Spot::Mute));
        }
        Ok(())
    }

    /// An app of the mixer: its name over how loud it is, and its sign, which mutes it.
    fn app_slider(&self, painter: &Painter, laying: &mut Laying, playing: &Playing, at: Line) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (dim, glyph, name) = (&self.dim, &self.glyph, called(playing));
        let (app, percent) = (&playing.app, (playing.sound.level * 100.0).round() as u8);
        let sign = status::sound_glyph(&status::Sound { volume: playing.sound.level, muted: playing.sound.muted });
        let bar = Shape { x: px(34.0), y: px(UNDER + (ROW - THIN) / 2.0), w: at.wide - px(34.0 + 44.0), h: px(THIN), r: self.round(THIN / 2.0) };
        let middle = px(UNDER) + px(ROW) / 2.0;
        let rail = Rail { bar, sign: (px(11.0), middle), count: (at.wide, middle), middle: false };
        let look = Shown { form: Slide::Bar, rail, tint: self.lit(false), rest: Color { A: 31, ..WHITE }, count: &self.face, over: None, glyph: glyph.clone() };
        let place = Shape { x: at.x, y: at.y, w: at.wide, h: px(UNDER + ROW), r: 0.0 };
        self.slider(painter, laying, Key::App(app.app.clone(), name.to_string(), app.icon.is_some()), (place, at.shows), &look, (sign, Spot::App(playing.id), percent), &|dc| {
            // Its icon over the middle of its sign, and its name where its bar starts.
            let (side, high) = (px(ICON), dim.measure(name)?.1);
            let (x, y) = (px(11.0) - (side / 2.0).round(), px(2.0));
            if app.app.is_empty() {
                let (w, h) = glyph.measure("\u{E770}")?;
                glyph.draw(dc, "\u{E770}", x + ((side - w) / 2.0).round(), y + ((side - h) / 2.0).round(), f32::MAX)?;
            } else {
                self.app_icon(dc, app.icon.as_ref(), &app.app, (x, y), side)?;
            }
            dim.draw(dc, name, px(34.0), y + ((side - high) / 2.0).round(), at.wide - px(34.0))
        })?;
        laying.spots.push((Shape { x: at.x - px(6.0), y: at.y + px(UNDER + 4.0), w: px(34.0), h: px(32.0), r: px(16.0) }, Spot::Hush(playing.id)));
        Ok(())
    }

    /// A block of the Start menu, so wide, has a slider for each of those apps, as the mixer has. How high that is.
    pub(super) fn mix_block(&mut self, painter: &Painter, held: &mut Sliders, wide: f32, apps: Option<&[Playing]>) -> Result<f32> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let shows = !held.parts.is_empty();
        let mut laying = Laying { stand: &held.stand, old: std::mem::take(&mut held.parts), parts: Vec::new(), signs: Vec::new(), spots: Vec::new() };
        let line = |laying: &mut Laying, text: &Text, what: &str, y: f32| {
            let high = text.measure(what)?.1.ceil();
            laying.piece(Key::Name(String::new(), what.into()), Shape { x: 0.0, y, w: wide, h: high, r: 0.0 }, |dc| text.draw(dc, what, 0.0, 0.0, wide)).map(|_| ())
        };
        line(&mut laying, &self.face, crate::say("Volume mixer", "Mezclador de volumen"), 0.0)?;
        let mut y = px(28.0);
        for playing in apps.unwrap_or_default() {
            self.app_slider(painter, &mut laying, playing, Line { x: 0.0, y, wide, shows })?;
            y += px(MIXED);
        }
        if apps.is_some_and(<[_]>::is_empty) {
            line(&mut laying, &self.dim, crate::say("No app is playing sound", "Ninguna aplicación está sonando"), y)?;
            y += px(MIXED);
        }
        let Laying { old, parts, signs, spots, .. } = laying;
        for p in &parts {
            if p.new { p.piece.put(p.at.x, -p.at.y)? } else { p.piece.go(p.at.x, -p.at.y, Swing::alone())? }
            if p.new && shows {
                p.piece.surface.enter(0.0, px(8.0))?;
            }
        }
        (held.parts, held.spots) = (parts, spots);
        // (One that is gone can't be held.)
        self.quick.held = self.quick.held.filter(|h| !matches!(h.spot, Spot::App(_)) || held.spots.iter().any(|s| s.1 == h.spot));
        for p in old {
            p.piece.surface.leave()?;
            self.bin(p);
        }
        signs.into_iter().for_each(|sign| self.bin(sign));
        Ok(y)
    }

    /// The panel shows this. Open, what is new comes in, what is gone fades out, and the rest slide as
    /// the glass takes the new height, on the glass's own springs.
    pub fn quick(&mut self, painter: &Painter, q: &Quick) -> Result<()> {
        // (One this PC no longer has what it is about of is left.)
        self.quick.view = self.quick.view.filter(|tile| !self.quick.editing && q.state.views(*tile));
        if self.quick.view != Some(Tile::Mail) {
            self.quick.mail.shut();
        }
        if self.quick.view != Some(Tile::Vault) {
            self.quick.vault.shut();
        }
        if let Some(tile) = self.quick.view {
            return self.subview(painter, q, tile);
        }
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        self.restyle(painter)?;
        let style = self.quick.style.clone();
        let theme = style.theme;
        let (edge, gap, wide) = (px(EDGE), px(GAP), px(WIDE));
        let inner = wide - 2.0 * edge;
        let (face, dim, glyph) = (&style.name, &style.state, &style.glyph);
        // (On a flat bar every corner is square.)
        let soft = self.soft();
        // Closed, nobody sees it: everything is in its place at once.
        let shows = self.open == Some(Panel::Quick);

        // What there is, and where it all goes.
        let chosen = &self.chosen.quick_sections;
        let edits = chosen.contains(&Section::Wide) || chosen.contains(&Section::Small);
        let editing = self.quick.editing && edits;
        let ordered = theme.ordered(chosen);
        // (In the edit mode the tiles are where they were, among the sliders; and there is the foot, for the way out.)
        let sections: Vec<Section> = if editing { ordered.into_iter().filter(|s| *s != Section::Foot).chain([Section::Foot]).collect() } else { ordered };
        let mut mine = [&self.chosen.quick_wide, &self.chosen.quick_small].map(|all| q.state.there(all));
        // One in the hand has its place among the rest. (If they are others by now, it is let go.)
        _ = self.quick.taken.take_if(|taken| !editing || taken.was != mine);
        let mut more = if editing { q.state.spare(chosen, &self.chosen.quick_wide, &self.chosen.quick_small) } else { Vec::new() };
        let mut many = [mine[0].len(), mine[1].len(), more.len()];
        if let Some(taken) = &mut self.quick.taken {
            mine = taken.lists();
            more.retain(|tile| !mine.iter().any(|all| all.contains(tile)));
            // (What it leaves is as long as it was until it is let go: shorter, all would go from under the pointer, and it would be
            // over another place, and then over this one again.)
            for (of, now) in mine.iter().enumerate() {
                taken.most[of] = taken.most[of].max(now.len());
                many[of] = if now.is_empty() { 0 } else { taken.most[of] };
            }
        }
        let hand = self.quick.taken.as_ref().filter(|taken| taken.moves).map(|taken| (taken.tile, taken.off, taken.grip));
        // In it a tile is as big as one of its kind (one alone in its row is as two), and held by the same point of it, whatever its
        // shape. `by`: how far that leaves its corner from where it was held. (Where it is goes by the panel: `quick_settle`.)
        let placed = |tile: Tile, at: Shape, across: usize| match hand {
            Some((of, off, grip)) if of == tile => {
                let w = ((inner + gap) / across as f32).round() - gap;
                (Shape { x: 0.0, y: 0.0, w, ..at }, ((off.0 - grip.0 * w).round(), (off.1 - grip.1 * at.h).round()))
            }
            _ => (at, (0.0, 0.0)),
        };
        let [cards, small] = &mine;
        // (Screens are told apart by name when there are several.)
        let named = q.screens.len() > 1;
        let sliders: Vec<bool> = q.sound.iter().map(|_| false).chain(q.screens.iter().map(|_| named)).collect();
        let room = self.quick.low.map_or(f32::MAX, px).min(self.tallest());
        // (Not while the tiles are edited: then it is about them.)
        let offer = crate::program::update::row().filter(|_| !editing);
        let asked = Asked {
            sections: &sections,
            offer: offer.is_some(),
            wide: many[0],
            sliders: &sliders,
            small: many[1],
            page: self.quick.page,
            edits: editing,
            more: many[2],
            shelf: self.quick.shelf,
            most: room,
        };
        let lay = |asked: &Asked| panel::lay(theme, wide, scale, asked);
        // (With the clock in the pill, the month is under it all.)
        // (How high they are at the least, and by themselves.)
        let own = |sections: &[Section]| [0.0, f32::MAX].map(|most| lay(&Asked { sections, most, ..asked }).high).into();
        // (In a screen too low for both the small tiles make room for it.)
        let short: Vec<Section> = sections.iter().copied().filter(|section| *section != Section::Small || editing).collect();
        let without = self.joint.fits([own(&sections), own(&short)], (self.month_rest(), room), shows, px);
        let (month, left) = self.month_under();
        let asked = if without && month > 0.0 && (self.screen.hangs() || !self.joint.folded()) { Asked { sections: &short, ..asked } } else { asked };
        let laid = lay(&Asked { most: room - left, ..asked });
        // The small ones of another page come from its side.
        let turned = if self.quick.parts.iter().any(|p| matches!(&p.key, Key::Tile(tile, Form::Small) if small.iter().skip(laid.page * laid.each).take(laid.each).any(|t| t == tile))) { 0.0 } else { laid.page as f32 - self.quick.shown as f32 };
        let turned = turned.clamp(-1.0, 1.0) * px(24.0);
        let racked = (laid.shelf as f32 - self.quick.racked as f32).clamp(-1.0, 1.0) * px(24.0);
        (self.quick.page, self.quick.shown) = (laid.page, laid.page);
        (self.quick.editing, self.quick.shelf, self.quick.racked) = (editing, laid.shelf, laid.shelf);

        let loose = self.is_loose();
        let mut laying = Laying { stand: &self.quick.stand, old: std::mem::take(&mut self.quick.parts), parts: Vec::new(), signs: Vec::new(), spots: Vec::new() };
        let shape = |at: Place, r: f32| Shape { x: at.x, y: at.y, w: at.w, h: at.h, r: px(r).min(at.w / 2.0).min(at.h / 2.0) * soft };

        // A button with a glyph, and a word in a raised pill (it answers where the next one goes).
        let button = |laying: &mut Laying, key: Key, x: f32, y: f32, what: &str, spot: Spot| -> Result<()> {
            let at = Shape { x, y, w: px(34.0), h: px(32.0), r: px(16.0) };
            laying.spots.push((at, spot));
            laying.piece(key, at, |dc| sign(dc, glyph, scale, 0.0, 0.0, what).map(drop)).map(drop)
        };
        let word = |laying: &mut Laying, key: Key, x: f32, y: f32, what: &str, spot: Spot| -> Result<f32> {
            let at = Shape { x, y, w: face.measure(what)?.0 + px(26.0), h: px(32.0), r: px(16.0) };
            laying.spots.push((at, spot));
            laying.piece(key, at, |dc| chip(dc, face, scale, soft, 0.0, 0.0, what).map(drop))?;
            Ok(x + at.w + px(8.0))
        };
        // The battery's sign, or none.
        let charge = |dc: &Context, battery: &Battery, x: f32, high: f32| -> Result<()> {
            let (what, mut buffer) = (status::battery_glyph(battery), [0; 4]);
            let sign = &*what.encode_utf8(&mut buffer);
            glyph.draw(dc, sign, x, ((high - glyph.measure(sign)?.1) / 2.0).round(), f32::MAX)
        };
        // The cross at a tile's corner: dark on light, on whatever the tile is.
        let cross = |laying: &mut Laying, one: Tile, tile: Shape| -> Result<()> {
            // (Never out of the panel, however near its edge the tile is.)
            let at = Shape { x: (tile.x - px(OUT)).max(px(ROUND)), y: tile.y - px(OUT), w: px(CROSS), h: px(CROSS), r: px(CROSS / 2.0) * soft };
            let round = px(ROUND);
            laying.spots.push((Shape { x: at.x - round, y: at.y - round, w: at.w + 2.0 * round, h: at.h + 2.0 * round, r: (at.w / 2.0 + round) * soft }, Spot::Away(one)));
            laying.piece(Key::Cross(one), at, |dc| {
                let mark = self.quick.cross();
                // (macOS' is a line.)
                let what = if theme.loose { "\u{E738}" } else { "\u{E711}" };
                let (w, h) = mark.measure(what)?;
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, Color { A: 235, ..WHITE })?;
                mark.draw(dc, what, ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX)
            })?;
            Ok(())
        };

        // The dot on the way to the settings, while a new version waits.
        let gear_dot = |laying: &mut Laying| -> Result<()> {
            let Some(gear) = laying.parts.iter_mut().find(|part| part.key == Key::Gear) else { return Ok(()) };
            if !matches!(gear.inside, Inside::Dot(_)) {
                let dot = Plate::new(painter, Shape { x: px(22.0), y: px(4.0), w: px(8.0), h: px(8.0), r: px(4.0) }, style.accent)?.hidden()?;
                gear.piece.surface.visual().Children()?.InsertAtTop(dot.visual())?;
                gear.inside = Inside::Dot(dot);
            }
            if let Inside::Dot(dot) = &gear.inside { dot.show(if offer.is_some() { 1.0 } else { 0.0 }, 260) } else { Ok(()) }
        };

        // (One in the hand is there even if its place is in a page that doesn't show.)
        let of = |what: What| match what {
            What::Wide(n) => cards.get(n).map(|tile| (*tile, Form::Wide)),
            What::Small(n) => small.get(n).map(|tile| (*tile, Form::Small)),
            What::More(n) => more.get(n).map(|tile| (*tile, Form::More)),
            _ => None,
        };
        let whats = (0..cards.len()).map(What::Wide).chain((0..small.len()).map(What::Small)).chain((0..more.len()).map(What::More));
        let is_held = |what: What| hand.is_some_and(|(tile, ..)| of(what).is_some_and(|(one, _)| one == tile));
        let away = if laid.places.iter().any(|(what, _)| is_held(*what)) { None } else { whats.into_iter().find(|what| is_held(*what)) };
        let away = away.map(|what| (what, Place { x: 0.0, y: 0.0, w: 0.0, h: px(if matches!(what, What::Wide(_)) { theme.wide.high } else { theme.small.high }) }));
        for (what, at) in laid.places.iter().copied().chain(away) {
            match what {
                What::Offer => {
                    let Some((said, button)) = &offer else { continue };
                    let at = shape(at, if loose { 22.0 } else { 14.0 });
                    if loose {
                        self.slab(painter, &mut laying, loose::FEET, at)?;
                    }
                    let (pad, high) = (px(14.0), px(30.0));
                    let ink = face.tinted(style.on);
                    let (_, th) = face.measure(said)?;
                    let key = match button {
                        Some(what) => {
                            let (w, h) = ink.measure(what)?;
                            let wide = w.ceil() + 2.0 * pad;
                            let edge = ((at.h - high) / 2.0).round();
                            Some((*what, (w, h), Shape { x: at.w - edge - wide, y: edge, w: wide, h: high, r: high / 2.0 * soft }))
                        }
                        None => None,
                    };
                    // (Anywhere else on it leads to where more is told of it.)
                    laying.spots.push((at, Spot::Updates));
                    if let Some((.., key)) = key {
                        laying.spots.push((Shape { x: at.x + key.x, y: at.y + key.y, ..key }, Spot::Update));
                    }
                    let end = key.map_or(at.w, |(.., key)| key.x) - px(8.0);
                    laying.piece(Key::Offer(said.clone(), *button), at, |dc| {
                        fill(dc, Shape { x: 0.0, y: 0.0, ..at }, Color { A: 64, ..style.shade })?;
                        face.draw(dc, said, pad, ((at.h - th) / 2.0).round(), end - pad)?;
                        let Some((what, (w, h), key)) = key else { return Ok(()) };
                        fill(dc, key, style.shade)?;
                        ink.draw(dc, what, key.x + ((key.w - w) / 2.0).round(), key.y + ((key.h - h) / 2.0).round(), f32::MAX)
                    })?;
                }
                What::Wide(_) | What::Small(_) | What::More(_) => {
                    // (Of none: the room it has left.)
                    let Some((one, form)) = of(what) else { continue };
                    let tiles = style.tiles(form);
                    let round = tiles.round;
                    let (at, by) = placed(one, shape(at, round), tiles.columns);
                    if loose {
                        self.slab_of(painter, &mut laying, one, at)?;
                    }
                    self.tile_as(painter, &mut laying, q, (one, form), at, by)?;
                    if is_held(what) {
                        continue;
                    }
                    let views = q.state.views(one);
                    let spot = match q.state.does(one) {
                        _ if form == Form::More => Spot::Add(one),
                        _ if editing => Spot::Hold(one),
                        // (It has no room for an arrow: what switches it is in its subview.)
                        Does::Switch(_) if views && !tiles.tells() => Spot::View(one),
                        _ => Spot::Tile(one),
                    };
                    if tiles.form == theme::Form::Under {
                        // (The light goes over its box, and its name answers too.)
                        let high = at.h - px(style::NAMED);
                        laying.spots.push((Shape { h: high, r: px(round).min(high / 2.0) * soft, ..at }, spot));
                        laying.spots.push((Shape { y: at.y + high, h: at.h - high, ..at }, spot));
                    } else if loose && views && tiles.tells() {
                        // (Its circle switches it, and the rest of it tells more.)
                        let (circle, pad) = (px(tiles.circle), px(tiles.pad));
                        laying.spots.push((at, Spot::View(one)));
                        laying.spots.push((Shape { x: at.x + pad, y: at.y + ((at.h - circle) / 2.0).round(), w: circle, h: circle, r: circle / 2.0 * soft }, spot));
                    } else {
                        laying.spots.push((at, spot));
                    }
                    if editing && form != Form::More {
                        cross(&mut laying, one, at)?;
                    } else if form != Form::More && views && tiles.tells() && !loose {
                        // (Over the tile, around its arrow.)
                        let (x, _) = style::arrow_at(&style, tiles, at);
                        let (side, high) = ((2.0 * (at.x + at.w - px(4.0) - x)).round(), if tiles.form == theme::Form::Above { px(OPENS) } else { at.h - px(8.0) });
                        laying.spots.push((Shape { x: at.x + at.w - px(4.0) - side, y: at.y + px(4.0), w: side, h: high, r: (at.r - px(4.0)).clamp(0.0, side / 2.0) }, Spot::View(one)));
                    }
                }
                What::Hint => {
                    let hint = hint();
                    laying.piece(Key::Hint, Shape { h: px(NAMED + 2.0), ..shape(at, 0.0) }, |dc| dim.draw(dc, hint, 0.0, 0.0, at.w))?;
                }
                What::Name(n) => {
                    let Some(&(id, name, _)) = n.checked_sub(q.sound.iter().len()).and_then(|n| q.screens.get(n)) else { continue };
                    // (It starts where the sun under it does.)
                    let sun = at.x - px(6.0) + ((px(34.0) - glyph.measure("\u{E706}")?.0) / 2.0).round();
                    let at = Shape { x: sun, y: at.y, w: at.x + at.w - sun, h: px(NAMED + 2.0), r: 0.0 };
                    laying.piece(Key::Name(id.into(), name.into()), at, |dc| dim.draw(dc, name, 0.0, 0.0, at.w))?;
                }
                What::Playing => self.disc(painter, &mut laying, shape(at, 0.0))?,
                What::Slider(n) if theme.sliders.form == Slide::Module => {
                    let at = (shape(at, 0.0), shows);
                    match (q.sound, n.checked_sub(q.sound.iter().len())) {
                        (Some((what, level)), None) => self.module(painter, &mut laying, n, ("", crate::say("Sound", "Sonido")), at, (what, Spot::Volume, level), q.state.views(Tile::Sound))?,
                        (_, Some(n)) => {
                            if let Some(&(id, name, percent)) = q.screens.get(n) {
                                let name = if named { name } else { crate::say("Display", "Pantalla") };
                                self.module(painter, &mut laying, n + 1, (id, name), at, ('\u{E706}', Spot::Bright(n), percent), false)?;
                            }
                        }
                        (None, None) => {}
                    }
                }
                What::Slider(n) => {
                    let at = (shape(at, 0.0), shows);
                    match (q.sound, n.checked_sub(q.sound.iter().len())) {
                        (Some((what, level)), None) => self.slide(painter, &mut laying, "", at, (what, Spot::Volume, level))?,
                        (_, Some(n)) => {
                            if let Some(&(id, _, percent)) = q.screens.get(n) {
                                self.slide(painter, &mut laying, id, at, ('\u{E706}', Spot::Bright(n), percent))?;
                            }
                        }
                        (None, None) => {}
                    }
                }
                What::Empty(section) => {
                    let at = shape(Place { h: at.h.min(px(CARD)), ..at }, theme.tiles(section == Section::Wide).round);
                    let what = hollow(section);
                    let (w, h) = dim.measure(what)?;
                    laying.piece(Key::Empty(section), at, |dc| {
                        fill(dc, Shape { x: 0.0, y: 0.0, ..at }, HOLLOW)?;
                        dim.draw(dc, what, ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX)
                    })?;
                }
                What::Add => {
                    let what = crate::say("Add", "Añadir");
                    laying.piece(Key::Add, Shape { h: px(NAMED + 2.0), ..shape(at, 0.0) }, |dc| dim.draw(dc, what, 0.0, 0.0, at.w))?;
                }
                What::Pages | What::Shelves => {
                    let small = what == What::Pages;
                    let (pages, page) = if small { (laid.pages, laid.page) } else { (laid.shelves, laid.shelf) };
                    let from = ((at.w - px(PAGES) * pages as f32) / 2.0).round();
                    let (dot, gap) = (px(DOT), px(PAGES));
                    let of = |n: usize, w: f32| Shape { x: from + gap * n as f32 + ((gap - w) / 2.0).round(), y: ((gap - dot) / 2.0).round(), w, h: dot, r: dot / 2.0 * soft };
                    laying.spots.extend((0..pages).map(|n| (Shape { x: at.x + from + gap * n as f32, y: at.y, w: gap, h: gap, r: gap / 2.0 * soft }, if small { Spot::Page(n) } else { Spot::Shelf(n) })));
                    let part = laying.piece(if small { Key::Pages(pages) } else { Key::Shelves(pages) }, shape(at, 0.0), |dc| (0..pages).try_for_each(|n| fill(dc, of(n, dot), Color { A: 70, ..WHITE })))?;
                    match &part.inside {
                        Inside::Dots(now) => now.go(of(page, 2.0 * dot))?,
                        _ => {
                            let now = Plate::new(painter, of(page, 2.0 * dot), Color { A: 230, ..WHITE })?;
                            part.piece.surface.visual().Children()?.InsertAtTop(now.visual())?;
                            part.inside = Inside::Dots(now);
                        }
                    }
                }
                // The battery, the pencil, lumbak's settings, locking, and (asked for) the ways of leaving. While the tiles are
                // edited, the way to the themes and the end of it.
                What::Foot => {
                    let (y, right) = (at.y, edge + inner - px(34.0));
                    if editing {
                        let done = crate::say("Done", "Listo");
                        let end = face.measure(done)?.0 + px(26.0);
                        // (In the accent, as in the Start menu: it is what there is to press.)
                        let at = Shape { x: edge + inner - end, y, w: end, h: px(FOOT), r: px(FOOT / 2.0) };
                        laying.spots.push((at, Spot::Edit(false)));
                        laying.piece(Key::Done, at, |dc| {
                            let (ink, (tw, th)) = (face.tinted(style.on), face.measure(done)?);
                            fill(dc, Shape { x: 0.0, y: 0.0, r: at.r * soft, ..at }, style.shade)?;
                            ink.draw(dc, done, ((end - tw) / 2.0).round(), ((at.h - th) / 2.0).round(), f32::MAX)
                        })?;
                        // (The looks of other systems are as those have them.)
                        if !self.flat() && !theme.loose {
                            let ((what, name), chosen) = (told(Tile::Theme), &theme.name[crate::lang::spanish() as usize]);
                            let ((gw, gh), (nw, nh), (cw, ch)) = (glyph.measure(what)?, face.measure(name)?, dim.measure(chosen)?);
                            let from = px(12.0) + gw + px(8.0) + nw + px(7.0);
                            let at = Shape { x: edge, y, w: (from + cw + px(14.0)).min(inner - end - gap), h: px(FOOT), r: px(FOOT / 2.0) };
                            laying.spots.push((at, Spot::View(Tile::Theme)));
                            laying.piece(Key::Theme(chosen.clone()), at, |dc| {
                                let middle = |h: f32| ((at.h - h) / 2.0).round();
                                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
                                glyph.draw(dc, what, px(12.0), middle(gh), f32::MAX)?;
                                face.draw(dc, name, px(20.0) + gw, middle(nh), nw + 1.0)?;
                                dim.draw(dc, chosen, from, middle(ch), at.w - from - px(12.0))
                            })?;
                        }
                        continue;
                    }
                    if loose && !q.leaving {
                        // (As macOS has it: the way to change it all in the middle. The settings and leaving are at its sides.)
                        let what = crate::say("Edit controls", "Editar controles");
                        let (w, h) = face.measure(what)?;
                        let long = w.ceil() + 2.0 * px(18.0);
                        let at = Shape { x: ((wide - long) / 2.0).round(), y, w: long, h: px(FOOT), r: px(FOOT / 2.0) * soft };
                        if edits {
                            self.slab(painter, &mut laying, loose::FEET + 1, at)?;
                            laying.spots.push((at, Spot::Edit(true)));
                            laying.piece(Key::Pencil, at, |dc| face.draw(dc, what, ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX))?;
                        }
                        let ends = [(Key::Gear, "\u{E713}", Spot::Settings, px(LOOSE)), (Key::Power, "\u{E7E8}", Spot::Leaving, wide - px(LOOSE) - px(34.0))];
                        for (n, (key, what, spot, x)) in ends.into_iter().enumerate() {
                            self.slab(painter, &mut laying, loose::FEET + 2 + n, Shape { x, y, w: px(34.0), h: px(FOOT), r: px(FOOT / 2.0) * soft })?;
                            button(&mut laying, key, x, y, what, spot)?;
                        }
                        gear_dot(&mut laying)?;
                        continue;
                    }
                    if q.leaving {
                        if loose {
                            self.slab(painter, &mut laying, loose::FEET + 1, Shape { x: px(LOOSE), y, w: wide - 2.0 * px(LOOSE), h: px(FOOT), r: px(FOOT / 2.0) * soft })?;
                        }
                        let ways = [crate::say("Sleep", "Suspender"), crate::say("Restart", "Reiniciar"), crate::say("Shut down", "Apagar")];
                        let mut x = edge;
                        for (i, way) in ways.into_iter().enumerate() {
                            x = word(&mut laying, Key::Way(i), x, y, way, Spot::Leave(i))?;
                        }
                        button(&mut laying, Key::Cancel, right, y, "\u{E711}", Spot::Leaving)?;
                        continue;
                    }
                    let mut from = edge;
                    if let Some(battery) = q.battery {
                        let (what, left) = (status::battery_glyph(&battery), format!("{}%", battery.percent));
                        let (gw, (w, h)) = (glyph.measure(what.encode_utf8(&mut [0; 4]))?.0, dim.measure(&left)?);
                        let at = Shape { x: edge - px(6.0), y, w: px(10.0) + gw + px(8.0) + w + px(10.0), h: px(FOOT), r: px(16.0) * soft };
                        laying.spots.extend(Tile::Saver.page().map(|page| (at, Spot::Go(page))));
                        laying.piece(Key::Battery(what, battery.percent), at, |dc| {
                            charge(dc, &battery, px(10.0), at.h)?;
                            dim.draw(dc, &left, px(18.0) + gw, ((at.h - h) / 2.0).round(), f32::MAX)
                        })?;
                        from = at.x + at.w + px(2.0);
                    }
                    let mut buttons = vec![(Key::Gear, "\u{E713}", Spot::Settings), (Key::Lock, "\u{E72E}", Spot::Lock), (Key::Power, "\u{E7E8}", Spot::Leaving)];
                    if edits {
                        buttons.insert(0, (Key::Pencil, "\u{E70F}", Spot::Edit(true)));
                    }
                    let last = buttons.len() - 1;
                    // (Always, while there is any: nobody guesses from a pencil that there is a calendar, or their mail.)
                    let fresh: Vec<&str> = if edits { {
                        // (lumbak's own before those Windows has too.)
                        let (ours, theirs): (Vec<_>, Vec<_>) = q.state.spare(chosen, &self.chosen.quick_wide, &self.chosen.quick_small).into_iter().partition(|tile| tile.is_ours());
                        ours.into_iter().chain(theirs).take(3).map(|tile| told(tile).0).collect()
                    } } else { Vec::new() };
                    if !fresh.is_empty() {
                        let (words, step, pad) = (crate::say("Add more", "Añadir más"), px(23.0), px(12.0));
                        let ((tw, th), signs) = (face.measure(words)?, step * fresh.len() as f32);
                        let room = right - last as f32 * px(38.0) - px(4.0) - from;
                        let says = 2.0 * pad + signs + px(2.0) + tw <= room;
                        let at = Shape { x: from, y, w: 2.0 * pad + signs + if says { px(2.0) + tw } else { px(-5.0) }, h: px(FOOT), r: px(FOOT / 2.0) * soft };
                        if at.w <= room {
                            laying.spots.push((at, Spot::Edit(true)));
                            laying.piece(Key::More(fresh.concat(), says), at, |dc| {
                                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, Color { A: 64, ..style.shade })?;
                                for (n, sign) in fresh.iter().enumerate() {
                                    glyph.draw(dc, sign, pad + step * n as f32, ((at.h - glyph.measure(sign)?.1) / 2.0).round(), f32::MAX)?;
                                }
                                if says { face.draw(dc, words, pad + signs + px(2.0), ((at.h - th) / 2.0).round(), f32::MAX)?; }
                                Ok(())
                            })?;
                        }
                    }
                    for (n, (key, what, spot)) in buttons.into_iter().enumerate() {
                        button(&mut laying, key, right - (last - n) as f32 * px(38.0), y, what, spot)?;
                    }
                    gear_dot(&mut laying)?;
                }
            }
        }
        let Laying { old, parts, signs, spots, .. } = laying;
        if editing {
            (self.quick.mine, self.quick.cells) = (mine, laid.places);
        }
        self.body_away();
        self.cloud(painter, &parts, laid.high + month)?;
        self.quick_settle(Told { old, parts, signs, spots, own: laid.high, high: laid.high + month, turned, racked, busy: q.leaving || editing })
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

    /// A tile in that shape: the one there was, which goes to it on its way, or a new one. `by`: how far from where it is held its corner is.
    fn tile_as(&self, painter: &Painter, laying: &mut Laying, q: &Quick, (one, form): (Tile, Form), at: Shape, by: (f32, f32)) -> Result<()> {
        let px = |v: f32| self.px(v);
        let style = &*self.quick.style;
        let tiles = style.tiles(form);
        let (added, tells) = (form != Form::More, tiles.tells());
        let on = added && q.state.on(one) == Some(true);
        let [glyph, names, dim, mark] = style.pens(form, one, on);

        // What it says. Nothing is read for this: it is what is known already.
        let (what, name, state) = says(one, q);
        let unread = if one == Tile::Mail { self.quick.mail.count() } else { None };
        let (state, badge) = if tells { (state, None) } else { (String::new(), unread.filter(|_| added)) };
        // While the tiles are edited it says its keys: a wide one instead of how it is, and a small one instead of its name, if they fit.
        let keys = shortcut::of(&self.chosen.quick_keys, one).filter(|_| added && self.quick.editing).map(keys::written);
        let name = match &keys {
            // (Its icon alone has no name to read.)
            _ if tiles.form == theme::Form::Icon => String::new(),
            Some(keys) if !tells && names.measure(keys)?.0 <= at.w => keys.clone(),
            _ => name,
        };
        let mut told = Vec::new();
        for said in match &keys {
            _ if !tells => Vec::new(),
            Some(keys) => vec![keys.clone()],
            None => self.brief(one, q, state),
        } {
            told.push((dim.measure(&said)?, said));
        }
        // Whether the passwords are open, or the mail isn't: a padlock, before the words that say so, or in the corner its arrow isn't in.
        let lock = match one {
            _ if !added || keys.is_some() => None,
            Tile::Vault => self.quick.vault.lock.and_then(subview::vault::Locked::sign),
            Tile::Mail => self.quick.mail.is_shut().then_some("\u{E72E}"),
            _ => None,
        };
        let (lw, lh) = lock.map_or(Ok((0.0, 0.0)), |of| mark.measure(of))?;
        let beside = if tells && lock.is_some() && !told.is_empty() { (lw + px(5.0)).round() } else { 0.0 };
        told.iter_mut().for_each(|(size, _)| size.0 += beside);
        let views = q.state.views(one);
        let opens = match q.state.does(one) {
            _ if !added => Some(PLUS),
            _ if keys.is_some() && !tells => Some(KEYED),
            // (There all of it but its circle opens it.)
            _ if self.is_loose() => None,
            Does::Open(_) => Some(AWAY),
            // (There is nothing to open while the tiles are edited.)
            _ if views && !(tells && self.quick.editing) => Some(INTO),
            _ => None,
        };
        // (An icon alone says nothing but what it is.)
        let opens = opens.filter(|_| tiles.form != theme::Form::Icon || !added || keys.is_some());

        // Where it all goes, from its own corner.
        let ((gw, gh), (nw, nh)) = (glyph.measure(&what)?, names.measure(&name)?);
        // (Of all it could say, the first that fits; or the shortest.)
        let laid = |told: (f32, f32)| tiles.face((at.w, at.h), [(gw, gh), (nw, nh), told], !self.is_loose() && (views || opens.is_some() && told.0 > 0.0), self.screen.scale);
        let fits = told.iter().position(|(size, _)| size.0 <= laid(*size).state.w).or(told.len().checked_sub(1));
        let (told, state) = fits.map(|n| told.swap_remove(n)).unwrap_or_default();
        let face = laid(told);
        // (On a flat bar every corner is square: `at` says it.)
        let soft = self.soft();
        let put = |p: Place, r: f32| Shape { x: by.0 + p.x, y: by.1 + p.y, w: p.w, h: p.h, r: r.min(p.w / 2.0).min(p.h / 2.0) * soft };
        let round = px(tiles.round);
        let own = put(face.own, round);
        let around = put(face.circle.unwrap_or(face.sign), f32::MAX);
        let lit = if face.circle == Some(face.lit) { around } else { put(face.lit, round) };
        // (With no name, where it would come from: its icon.)
        let named = if name.is_empty() { Place { h: nh, ..face.sign } } else { face.name };
        let signs = [put(face.sign, 0.0), put(named, 0.0)];
        let rest = |dc: &Context| -> Result<()> {
            dim.draw(dc, &state, face.state.x + beside, face.state.y, face.state.w - beside)?;
            let mid = style::arrow_at(style, tiles, Shape { x: 0.0, y: 0.0, ..at });
            if let Some(of) = lock {
                let (x, y) = if beside > 0.0 { (face.state.x, face.state.y + (told.1 - lh) / 2.0) } else { (at.w - mid.0 - lw / 2.0, mid.1 - lh / 2.0) };
                mark.tinted(dim.colour()).draw(dc, of, x.round(), y.round(), f32::MAX)?;
            }
            match (&badge, opens) {
                (Some(many), _) => self.mail_badge(dc, many, (at.w - px(5.0), px(5.0))),
                (_, Some(of)) => {
                    let mid = if of == INTO || !tells || tiles.form == theme::Form::Above { mid } else { (at.w - px(13.0), px(12.0)) };
                    let (w, h) = mark.measure(of)?;
                    mark.draw(dc, of, (mid.0 - w / 2.0).round(), (mid.1 - h / 2.0).round(), f32::MAX)
                }
                _ => Ok(()),
            }
        };
        let inks = [&glyph, &names, &dim].map(|pen| { let c = pen.colour(); u32::from_be_bytes([c.A, c.R, c.G, c.B]) });
        let room = if tells { face.name.w } else { 0.0 };
        let said = [format!("{what}{}", inks[0]), format!("{name}{}{tells}{room}", inks[1]), format!("{:?}{state}{lock:?}{badge:?}{opens:?}{}{}{}", tiles.form, inks[2], if tells { at.w } else { 0.0 }, at.h)];

        // (It is the one there was in another shape, if it was in one.)
        let key = |form| Key::Tile(one, form);
        let mut other = false;
        if let Some(was) = laying.old.iter_mut().find(|p| matches!(p.key, Key::Tile(of, _) if of == one)) {
            other = was.key != key(form);
            was.key = key(form);
        }
        let stand = laying.stand;
        // (Nothing is painted on the piece itself, so it needs no room.)
        let part = laying.piece(key(form), Shape { w: 1.0, h: 1.0, ..at }, |_| Ok(()))?;
        part.at = Shape { x: at.x - by.0, y: at.y - by.1, ..at };
        let holder = &part.piece;
        let written = |n: usize| -> Result<Piece> {
            let (w, h) = [(gw + 1.0, gh), (nw.min(face.name.w) + 1.0, nh), (at.w, at.h)][n];
            let word = stand.within(holder, w.ceil() as u32, h.ceil() as u32)?;
            word.surface.paint(|dc| match n {
                0 => glyph.draw(dc, &what, 0.0, 0.0, f32::MAX),
                1 => names.draw(dc, &name, 0.0, 0.0, face.name.w),
                _ => rest(dc),
            })?;
            Ok(word)
        };
        let (faint, pale) = if added { (1.0, 1.0) } else { (FAINT, DIMMED) };
        // How much is seen of its box, of the circle of its icon, and of its colour.
        let seen = [
            faint,
            if face.circle.is_some() { faint } else { 0.0 },
            if on { 1.0 } else { 0.0 },
        ];
        let Inside::Tile(dress) = &mut part.inside else {
            let circled = style.theme.wide.circle.max(style.theme.small.circle) > 0.0;
            let circle = if circled { Some(Plate::new(painter, around, RAISED)?) } else { None };
            let (ground, lit_up) = (Plate::new(painter, own, style.card)?, Plate::new(painter, lit, style.lit)?);
            let over = holder.surface.visual().Children()?;
            for (plate, seen) in [(Some(&lit_up), seen[2]), (circle.as_ref(), seen[1]), (Some(&ground), seen[0])] {
                let Some(plate) = plate else { continue };
                plate.visual().SetOpacity(seen)?;
                over.InsertAtBottom(plate.visual())?;
            }
            let [sign, name, more] = said;
            let words = [(written(0)?, sign), (written(1)?, name), (written(2)?, more)];
            words[0].0.surface.visual().SetOpacity(pale)?;
            let dress = Dress { ground, circle, lit: lit_up, seen, own, around, glow: lit, words, signs };
            dress.settle(None)?;
            part.inside = Inside::Tile(Box::new(dress));
            return Ok(());
        };
        for (n, plate) in [Some(&dress.ground), dress.circle.as_ref(), Some(&dress.lit)].into_iter().enumerate() {
            if let Some(plate) = plate.filter(|_| dress.seen[n] != seen[n]) {
                plate.fade(seen[n])?;
            }
        }
        if other {
            dress.words[0].0.surface.fade(pale)?;
        }
        let mut gone = Vec::new();
        for (n, ((word, was), now)) in dress.words.iter_mut().zip(said).enumerate().filter(|(_, ((_, was), now))| was != now) {
            let new = written(n)?;
            match n {
                // Its name is written in another size: it goes on from the old one's, as big as that was, and nobody sees which is which.
                1 if other => {
                    new.takes(word, dress.signs[1].h / signs[1].h, Swing::alone())?;
                    word.surface.visual().SetOpacity(0.0)?;
                }
                0 | 1 => {
                    new.takes(word, 1.0, Swing::alone())?;
                    new.surface.visual().SetOpacity(0.0)?;
                    new.surface.fade(if n == 0 { pale } else { 1.0 })?;
                }
                // (Numbers that go on changing: fading, all the line would blink each time.)
                _ if !other && one.widget().is_some() => {
                    new.put(by.0, -by.1)?;
                    word.surface.visual().SetOpacity(0.0)?;
                    gone.push(std::mem::replace(word, new).surface);
                    *was = now;
                    continue;
                }
                _ => {
                    new.put(by.0, -by.1)?;
                    new.surface.enter_after(if other { 90 } else { 30 }, 0.0, 0.0)?;
                }
            }
            let old = std::mem::replace(word, new);
            if !(n == 1 && other) {
                old.surface.leave()?;
            }
            gone.push(old.surface);
            *was = now;
        }
        (dress.own, dress.around, dress.glow, dress.seen, dress.signs) = (own, around, lit, seen, signs);
        laying.signs.extend(gone);
        Ok(())
    }

    /// All that was laid goes to its place, with the glass if it is another size.
    fn quick_settle(&mut self, told: Told) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let shows = self.open == Some(Panel::Quick);
        let Told { mut old, mut parts, signs, spots, own, high, turned, racked, busy } = told;
        let hand = self.quick.taken.as_ref().filter(|taken| taken.moves).map(|taken| (taken.tile, taken.at, taken.grip));
        let in_hand = |key: &Key| hand.is_some_and(|(tile, ..)| key.tile() == Some(tile));
        let was = self.quick.size.1;
        let (grows, wide) = (high > was, px(self.quick_wide()));
        let same = (wide, high) == self.quick.size;
        let moves = !same || parts.iter().any(|p| !p.new && !in_hand(&p.key) && p.up != high - p.at.y);
        self.quick.size = (wide, high);
        self.quick.spots = spots;
        // (Not at each step of a slider: it cuts the window's region again.)
        if shows && moves {
            self.lay()?;
        }
        // (One in the hand is held by the same point of it, never past the panel's sides: where that is now.)
        if let Some((_, (x, y), grip)) = hand {
            let panel = self.panel_at(Panel::Quick);
            for p in parts.iter_mut().filter(|p| in_hand(&p.key)) {
                let Inside::Tile(dress) = &p.inside else { continue };
                let along = |at: f32, from: f32, grip: f32, own: f32, most: f32| (at - from - grip * own).round().clamp(0.0, (most - own).max(0.0));
                p.at.x = along(x, panel.x, grip.0, p.at.w, wide) - dress.own.x;
                p.at.y = along(y, panel.y, grip.1, p.at.h, high) - dress.own.y;
            }
        }
        // (The glass's own when it moves too. When it doesn't, one of now: its last one is of another moment.)
        let (swing, way) = (if same { Swing::alone() } else { self.glass_of(Panel::Quick).swing() }, px(12.0));
        self.quick.stand.tall(high, shows.then_some(swing))?;
        self.quick.stand.widen(wide, shows.then_some(swing))?;
        let anew = self.lay_month(own, high, shows.then_some(swing))?;
        // Into a subview, or back: one leaves to a side as the other comes from the other.
        let from = std::mem::replace(&mut self.quick.viewed, self.quick.view);
        let aside = match self.quick.view {
            now if !shows || now == from => 0.0,
            Some(_) => px(subview::SLIDES),
            None => -px(subview::SLIDES),
        };
        // (What is in both, the sign and the name of its tile, goes from one to the other, if the tile is there.)
        let of = match self.quick.view.or(from) {
            Some(Tile::Keys) => self.quick.desk.of,
            of => of,
        };
        let goes = aside != 0.0 && subview::tile(if aside > 0.0 { &old } else { &parts }, of).is_some();
        let rides = |key: &Key| goes && subview::rides(key, of);
        if aside != 0.0 {
            self.quick.came = Some(Instant::now());
        }
        let unseen = self.quick.unseen();
        for p in &mut parts {
            p.up = high - p.at.y;
            if !shows || p.new || unseen && !matches!(p.key, Key::Sign(..) | Key::Title(..)) {
                p.piece.put(p.at.x, p.up)?;
                // (Where it hangs the foot they count from is on its way: a new one by the top is where it is to be all along, and doesn't go with it.)
                if shows && p.new && !unseen && !same && self.screen.hangs() && p.at.y < high / 2.0 {
                    p.piece.put(p.at.x, was - p.at.y)?;
                    p.piece.go(p.at.x, p.up, swing)?;
                }
            } else if in_hand(&p.key) {
                // (Only at the top is it the panel's foot that moves as it grows.)
                self.quick.stand.hold(&p.piece, p.at.x, p.up, self.screen.edge == Edge::Top)?;
            } else {
                p.piece.go(p.at.x, p.up, swing)?;
            }
            if let Inside::Tile(dress) = &p.inside {
                dress.settle((shows && !p.new).then_some(swing))?;
            }
            if shows && p.new {
                let surface = &p.piece.surface;
                match p.key {
                    _ if rides(&p.key) => {}
                    _ if aside != 0.0 => surface.enter_after(subview::GOES, aside, 0.0)?,
                    // These take the place of another.
                    Key::Power | Key::Cancel | Key::Sign(..) | Key::Title(..) => surface.enter(0.0, 0.0)?,
                    Key::Offer(_, None) => surface.enter(0.0, 0.0)?,
                    // The ways of leaving come one after another out of their button's side, and what they
                    // took the place of comes back from its own.
                    Key::Way(i) => surface.enter_after(70 + 30 * i as u32, way, 0.0)?,
                    Key::Battery(..) | Key::Theme(_) => surface.enter_after(70, -way, 0.0)?,
                    // (With its tile, wherever that comes from.)
                    Key::Cross(_) => surface.enter_after(140, 0.0, 0.0)?,
                    Key::Tile(_, Form::More) | Key::Add if racked != 0.0 => surface.enter_after(40, racked, 0.0)?,
                    Key::Lock | Key::Gear | Key::Pencil | Key::Done | Key::Unkey => surface.enter_after(70, way, 0.0)?,
                    // A page comes from its side.
                    Key::Tile(_, Form::Small) if turned != 0.0 => surface.enter_after(40, turned, 0.0)?,
                    // The rest need room: they wait until what is over them has mostly left it.
                    _ => surface.enter_after(140, 0.0, self.edgeward(if grows { px(10.0) } else { -px(10.0) }))?,
                }
            }
        }
        if aside != 0.0 {
            if self.screen.hangs() {
                // (They count from the foot, which is what moves here: they leave from where they are.)
                for p in &mut old {
                    p.up += high - was;
                    p.piece.go(p.at.x, p.up, swing)?;
                }
            }
            for p in old.iter().filter(|p| !rides(&p.key)) {
                p.piece.surface.exit(-aside, 0.0)?;
                leave_in(p.piece.surface.visual(), subview::GOES)?;
            }
            if goes {
                subview::travel(&self.quick.stand, &old, &parts, of, swing)?;
            }
        }
        if shows {
            self.unpanel(false)?;
        }
        // The light is over everything; and it goes out if what it was on is no longer there.
        if anew || aside != 0.0 || parts.iter().any(|p| p.new) {
            self.quick.light_over()?;
        }
        self.quick.relight()?;
        self.quick.held = self.quick.held.filter(|h| self.quick.spots.iter().any(|(_, spot)| *spot == h.spot));
        let anew = parts.iter().any(|p| p.new);
        self.quick.parts = parts;
        if let Some((tile, ..)) = hand.filter(|_| anew) {
            self.quick.raise(tile)?;
        }
        for sign in signs {
            self.bin(sign);
        }
        for p in old.into_iter().filter(|_| shows) {
            let surface = &p.piece.surface;
            match p.key {
                _ if aside != 0.0 => {}
                Key::Power | Key::Cancel | Key::Sign(..) | Key::Title(..) | Key::Offer(..) => surface.leave()?,
                Key::Way(_) | Key::Lock | Key::Gear | Key::Pencil | Key::Done | Key::Unkey => surface.exit(way, 0.0)?,
                Key::Cross(_) => surface.leave()?,
                Key::Tile(_, Form::More) if racked != 0.0 => surface.exit(-racked, 0.0)?,
                Key::Theme(_) => surface.exit(-way, 0.0)?,
                Key::Battery(..) if busy => surface.exit(-way, 0.0)?,
                Key::Battery(..) => surface.leave()?,
                Key::Tile(_, Form::Small) if turned != 0.0 => surface.exit(-turned, 0.0)?,
                _ => surface.exit(0.0, self.edgeward(px(8.0)))?,
            }
            self.bin(p);
        }
        Ok(())
    }

    /// The button went down there. If that is a slider, it is held until the button comes up, and
    /// goes to the pointer. Which one, and how far along it, 0 to 1.
    pub fn grab(&mut self, x: f32, y: f32) -> Result<Option<(Spot, f32)>> {
        let (spot, bar) = match self.hit(x, y) {
            // (In the edit mode, a tile.)
            Some(Hit::Quick(spot @ (Spot::Hold(tile) | Spot::Add(tile)), _)) => {
                self.take_tile(tile, (x, y));
                self.quick.point(None)?;
                return Ok(Some((spot, 0.0)));
            }
            // (And in the Start menu's edition, a block.)
            Some(Hit::Found(Some(Pick::Grid(touch @ (Touch::Hold(_) | Touch::Corner(_) | Touch::Side(_)))))) => return Ok(self.take_block(touch, (x, y))?.then_some((Spot::Ground, 0.0))),
            Some(Hit::Quick(spot @ (Spot::Volume | Spot::Bright(_) | Spot::App(_) | Spot::Black | Spot::Vault(subview::vault::Act::Set(subview::vault::Set::Long))), _)) => {
                // (Windows 10's flyouts have the same ones, in another place.)
                let panel = self.panel_at(Panel::Quick);
                let own = || self.quick.spots.iter().find(|(_, s)| *s == spot).map(|(at, _)| Shape { x: panel.x + at.x, ..*at });
                let taken = if self.open == Some(Panel::Quick) { self.quick.bar_of(spot) } else { None };
                if let Some((bar, ends)) = taken {
                    let bar = Shape { x: panel.x + bar.x, y: panel.y + bar.y, ..bar };
                    self.quick.held = Some(Held { spot, bar, ends, since: Instant::now() });
                    self.quick.point(None)?;
                    return self.drag(x, y);
                }
                (spot, self.slider_at().or_else(|| self.block_spot(spot)).or_else(own))
            }
            // (The card of what is playing, with others to go to.)
            Some(Hit::Home(Spot::Player)) => return Ok(self.card_grab(x).then_some((Spot::Player, 0.0))),
            // (And the line of what is playing, in the pill's panel, and of how loud its app is.)
            Some(Hit::Home(spot @ (Spot::Seek | Spot::App(_)))) => (spot, self.line_of(spot)),
            _ => return Ok(None),
        };
        let Some(bar) = bar else { return Ok(None) };
        self.quick.held = Some(Held { spot, bar, ends: true, since: Instant::now() });
        self.quick.point(None)?;
        self.drag(x, y)
    }

    /// The pointer is there: the slider held, if any, goes along, wherever the pointer is. Which one,
    /// and how far along it. Nothing is painted.
    pub fn drag(&mut self, x: f32, y: f32) -> Result<Option<(Spot, f32)>> {
        if let Some(tile) = self.quick.taken.as_ref().map(|taken| taken.tile) {
            self.drag_tile((x, y))?;
            return Ok(Some((Spot::Hold(tile), 0.0)));
        }
        if self.card_drag(x)? {
            return Ok(Some((Spot::Player, 0.0)));
        }
        if self.drag_block((x, y))? {
            return Ok(Some((Spot::Ground, 0.0)));
        }
        let Some(held) = self.quick.held else { return Ok(None) };
        let (part, there) = (part(held.bar, held.ends, x, y), held.since.elapsed() > REACHES);
        if held.spot == Spot::Seek {
            self.song_drag(part, there)?;
            return Ok(Some((held.spot, part)));
        }
        self.slide_flyout(part, there)?;
        self.slide_block(held.spot, part, there)?;
        self.slide_player(part, there)?;
        if let Some(slider) = self.quick.slider(held.spot) {
            slider.show(part, there)?;
        }
        if matches!(held.spot, Spot::Vault(_)) {
            self.quick.vault.slides(part);
        }
        Ok(Some((held.spot, part)))
    }

    /// Whether the button is down on that slider.
    pub fn holds(&self, spot: Spot) -> bool {
        self.quick.held.is_some_and(|h| h.spot == spot)
    }

    /// The button came up (or was found up). True if it held a slider, or a tile, which goes back: then this was no click.
    pub fn drop_slider(&mut self) -> Result<bool> {
        self.song_let_go()?;
        let card = self.card_let_go()?.is_some();
        let tile = self.quick.taken.take().is_some();
        let block = self.drop_block()?;
        Ok(self.quick.held.take().is_some() || card || tile || block)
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
pub(super) mod tests {
    use super::*;
    use lumbak_compose::{Engine, Screen, Sound};
    use super::subview::tests::{open, tell};
    use crate::bar::seen::{Seen, looked_at};
    use lumbak_core::settings::{Font, Look, Settings};
    use lumbak_platform::sessions::App;

    /// A laptop with all of it, and on it a bar on a monitor that isn't there.
    pub fn told<T>(chosen: &Settings, with: impl FnOnce(&mut Bar, &mut dyn FnMut(&mut Bar) -> Result<()>) -> Result<T>) -> Result<T> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        painter.write_with(chosen.font == Font::Inter);
        let mut bar = Bar::new(&engine, &painter, &Sound::new(&painter)?, Screen::unseen(&engine, 1920, 1080, 1.0)?, 10.0, chosen)?;
        bar.set(chosen)?;
        let network = Network { kind: NetworkKind::Wifi { bars: 4 }, internet: true, name: "Home".into() };
        let state = State { wifi: Some(true), bluetooth: Some(false), quiet: Some(false), dark: Some(true), awake: false, mode: Some(Mode::Balanced), sound: true, battery: true };
        let outputs = [("a", "Speakers", true), ("b", "Headphones", false)];
        let battery = Some(Battery { percent: 80, charging: false, plugged: true });
        let apps = made_up();
        let q = Quick { sound: Some(('\u{E767}', 30)), outputs: &outputs, apps: Some(&apps), screens: &[("0", "Screen", 70)], state, network: &network, devices: &[], battery, known: true, leaving: false };
        let mut tell = |bar: &mut Bar| bar.quick(&painter, &q);
        tell(&mut bar)?;
        bar.open(Some(Panel::Quick))?;
        with(&mut bar, &mut tell)
    }

    fn made_up() -> Vec<Playing> {
        let app = |id, app: &str, name: &str| Playing { id, app: Arc::new(App { app: app.into(), name: name.into(), icon: None }), sound: lumbak_core::sounds::Sound { level: 0.5, muted: false } };
        vec![app(4, "a", "A player"), app(1, "b", "A game"), app(2, "", "")]
    }

    #[test]
    fn told_the_same_again_nothing_is_painted() -> Result<()> {
        told(&Settings::default(), |bar, tell| {
            let before = bar.quick.size;
            tell(bar)?;
            assert!(bar.quick.parts.iter().all(|p| !p.new) && bar.quick.size == before);
            Ok(())
        })
    }

    /// While a new version waits there is a row that says so and a dot on the way to the settings, and nothing else is painted for it;
    /// once it is being put in place there is nothing more to press; and with none all is as it was.
    #[test]
    fn a_new_version_that_waits_has_a_row_and_a_dot() -> Result<()> {
        use crate::program::update::{Said, says};
        let own = |key: &Key| matches!(key, Key::Offer(..));
        told(&Settings::default(), |bar, tell| {
            let (high, had) = (bar.quick.size.1, bar.quick.spots.len());
            let dot = |bar: &Bar| bar.quick.parts.iter().find_map(|p| if let Inside::Dot(dot) = &p.inside { Some(dot.seen()) } else { None });
            let has = |bar: &Bar, spot: Spot| bar.quick.spots.iter().any(|(_, s)| *s == spot);
            assert_eq!(dot(bar), Some(0.0));
            says(Said::Ready);
            tell(bar)?;
            bar.quick_is_sound("with a new version");
            assert!(has(bar, Spot::Update) && has(bar, Spot::Updates) && dot(bar) == Some(1.0) && bar.quick.size.1 > high);
            assert!(bar.quick.parts.iter().all(|p| p.new == own(&p.key)));
            // The button is over the row, which leads elsewhere.
            let (x, y) = middle(bar, Spot::Update);
            assert!(matches!(bar.hit(x, y), Some(Hit::Quick(Spot::Update, _))) && !crate::acts::quick::closes(Spot::Update) && crate::acts::quick::closes(Spot::Updates));
            tell(bar)?;
            assert!(bar.quick.parts.iter().all(|p| !p.new));
            says(Said::Placing);
            tell(bar)?;
            assert!(!has(bar, Spot::Update) && bar.quick.size.1 > high);
            says(Said::Newest);
            tell(bar)?;
            assert_eq!((bar.quick.size.1, bar.quick.spots.len(), dot(bar)), (high, had, Some(0.0)));
            Ok(())
        })
    }

    /// The same, to look at (`LUMBAK_SHOTS`): in each theme, in both languages, and with a light accent. All its words have their room.
    #[test]
    fn the_row_of_a_new_version_can_be_seen() -> Result<()> {
        use crate::program::update::{Said, says};
        use lumbak_core::accent::Accent;
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            for theme in theme::all() {
                for light in [false, true] {
                    let accent = if light { Accent::Fixed([255, 230, 0]) } else { Accent::Own };
                    crate::accent::follow(accent, true);
                    let chosen = Settings { quick_theme: theme.id, accent, ..Settings::default() };
                    for said in [Said::Ready, Said::Nightly, Said::Placing] {
                        says(said);
                        let t = open(chosen.clone(), 1.0, (1400, 1100))?;
                        crate::accent::tell(&t.painter, &chosen, true)?;
                        t.bar.quick_is_sound("with a new version");
                        let (row, key) = (crate::program::update::row().unwrap(), t.bar.quick.spots.iter().find(|(_, spot)| *spot == Spot::Update));
                        let face = &t.bar.quick.style.name;
                        let room = WIDE - 2.0 * EDGE - 14.0 - 8.0 - key.map_or(0.0, |(at, _)| at.w + 7.0);
                        assert!(crate::lang::fits(&row.0, face.measure(&row.0)?.0, room), "{}: {} in {room}", theme.id, row.0);
                        // (Each theme once; and of ours, all.)
                        if theme.id == theme::own().id || matches!((said, light, language), (Said::Ready, false, lumbak_core::settings::Language::En)) {
                            looked_at(&t, &format!("offer-{language:?}-{}-{light}-{said:?}", theme.id))?;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn another_order_moves_the_tiles_and_paints_none() -> Result<()> {
        let mut chosen = Settings::default();
        told(&chosen.clone(), |bar, tell| {
            chosen.quick_small.reverse();
            chosen.quick_sections.reverse();
            bar.set(&chosen)?;
            tell(bar)?;
            assert!(bar.quick.parts.iter().all(|p| !p.new));
            Ok(())
        })
    }

    /// That there is more to add is said, by the signs of it, also to who has looked into the edit mode.
    #[test]
    fn what_there_is_to_add_is_always_said() -> Result<()> {
        let more = |bar: &Bar| bar.quick.parts.iter().find_map(|p| if let Key::More(signs, says) = &p.key { Some((signs.chars().count(), *says, p.at)) } else { None });
        told(&Settings::default(), |bar, tell| {
            let (n, says, at) = more(bar).expect("said");
            let pencil = bar.quick.parts.iter().find(|p| p.key == Key::Pencil).expect("there").at;
            assert_eq!((n, says), (3, false), "beside the battery there is no room for the words");
            assert!(at.x + at.w <= pencil.x, "{at:?} over {pencil:?}");
            bar.quick_is_sound("with more to add");
            bar.quick_edit(true);
            tell(bar)?;
            bar.quick_edit(false);
            tell(bar)?;
            assert!(more(bar).is_some());
            Ok(())
        })?;
        for look in [Look::Islands, Look::Base, Look::Windows10] {
            let mut t = open(Settings { look, ..Settings::default() }, 1.0, (1400, 1100))?;
            looked_at(&t, &format!("quick-more-battery-{look:?}"))?;
            let network = Network { kind: NetworkKind::Ethernet, internet: true, name: "Ethernet".into() };
            let state = State { wifi: None, bluetooth: Some(true), quiet: Some(false), dark: Some(true), awake: false, mode: Some(Mode::Balanced), sound: true, battery: false };
            t.bar.quick(&t.painter, &Quick { sound: Some(('\u{E767}', 30)), outputs: &[("a", "Speakers", true)], apps: Some(&[]), screens: &[], state, network: &network, devices: &[], battery: None, known: true, leaving: false })?;
            assert_eq!(more(&t.bar).map(|(n, says, _)| (n, says)), Some((3, true)), "{look:?}");
            looked_at(&t, &format!("quick-more-{look:?}"))?;
        }
        Ok(())
    }

    /// Where the middle of that spot is on the screen's window.
    fn middle(bar: &Bar, spot: Spot) -> (f32, f32) {
        let panel = bar.panel_at(Panel::Quick);
        bar.quick.spots.iter().find(|(_, s)| *s == spot).map(|(at, _)| (panel.x + at.x + at.w / 2.0, panel.y + at.y + at.h / 2.0)).unwrap()
    }

    #[test]
    fn the_edit_mode_has_a_cross_on_each_tile_and_the_rest_to_add() -> Result<()> {
        told(&Settings::default(), |bar, tell| {
            let (before, had) = (bar.quick.size.1, bar.quick.spots.len());
            bar.quick_edit(true);
            tell(bar)?;
            bar.quick_is_sound("editing");
            let has = |bar: &Bar, spot: Spot| bar.quick.spots.iter().any(|(_, s)| *s == spot);
            for (tile, name) in Tile::ALL {
                let mine = Tile::WIDE.contains(&tile) || Tile::FIRST.contains(&tile);
                assert!(has(bar, Spot::Hold(tile)) == mine && has(bar, Spot::Away(tile)) == mine && !has(bar, Spot::Tile(tile)), "{name}");
                // The rest are in the row of those to add, each in one of its pages.
                let mut pages = 0;
                for n in 0..6 {
                    bar.quick_shelf(n);
                    tell(bar)?;
                    pages += usize::from(bar.quick.shelf == n && has(bar, Spot::Add(tile)));
                }
                assert_eq!(pages, usize::from(!mine), "{name}");
            }
            // The wheel turns them, a touchpad's too: beside them, and bit by bit.
            bar.quick_shelf(0);
            tell(bar)?;
            let (x, y) = middle(bar, Spot::Shelf(0));
            assert!(bar.quick_turns((x - 60.0, y), -0.5) && bar.quick.shelf == 0);
            assert!(bar.quick_turns((x - 60.0, y), -0.5) && bar.quick.shelf == 1);
            tell(bar)?;
            // The user's own tiles are the ones there were: none is painted again.
            assert!(bar.quick.parts.iter().all(|p| !p.new || !matches!(p.key, Key::Tile(_, Form::Wide | Form::Small))));
            assert!([Spot::Edit(false), Spot::Volume, Spot::View(Tile::Theme)].iter().all(|spot| has(bar, *spot)));
            bar.quick_edit(false);
            tell(bar)?;
            assert_eq!((bar.quick.size.1, bar.quick.spots.len()), (before, had));
            // The panel's going ends it.
            bar.quick_edit(true);
            tell(bar)?;
            bar.open(None)?;
            tell(bar)?;
            assert!(!bar.editing() && bar.quick.size.1 == before);
            Ok(())
        })
    }

    #[test]
    fn a_tile_dragged_changes_places_and_nothing_is_painted() -> Result<()> {
        told(&Settings::default(), |bar, tell| {
            bar.quick_edit(true);
            tell(bar)?;
            let ((x, y), to) = (middle(bar, Spot::Hold(Tile::Quiet)), middle(bar, Spot::Hold(Tile::Night)));
            // A press that hardly moves is no drag.
            bar.grab(x, y)?;
            bar.drag(x + 3.0, y)?;
            assert_eq!(bar.tile_dropped(), Some(Change::Put(Tile::Quiet, false, Tile::FIRST.into())));
            bar.grab(x, y)?;
            bar.drag(to.0, to.1)?;
            tell(bar)?;
            assert!(bar.quick.parts.iter().all(|p| !p.new));
            // It is in the hand, and the others have made room.
            let now = subview::tile(&bar.quick.parts, Some(Tile::Quiet)).unwrap().at;
            assert_eq!(now.x + now.w / 2.0, to.0 - bar.panel_at(Panel::Quick).x);
            let dropped = bar.tile_dropped();
            assert!(matches!(&dropped, Some(Change::Put(Tile::Quiet, false, order)) if order[..4] == [Tile::Dark, Tile::Night, Tile::Quiet, Tile::Awake]), "{dropped:?}");
            assert_eq!(bar.tile_dropped(), None);
            Ok(())
        })
    }

    /// The tile, its shape and where all of it is in the panel.
    fn seen(bar: &Bar, tile: Tile) -> (Form, Shape) {
        let part = subview::tile(&bar.quick.parts, Some(tile)).unwrap();
        let (Key::Tile(_, form), Inside::Tile(dress)) = (&part.key, &part.inside) else { panic!("{tile:?}") };
        (*form, Shape { x: part.at.x + dress.own.x, y: part.at.y + dress.own.y, ..part.at })
    }

    /// Where that one of those there are to add is, with its page turned to.
    fn shelved(t: &mut Seen, tile: Tile) -> Result<(f32, f32)> {
        for n in 0..6 {
            if t.bar.quick.spots.iter().any(|(_, spot)| *spot == Spot::Add(tile)) {
                break;
            }
            t.bar.quick_shelf(n);
            tell(t, 3)?;
        }
        Ok(middle(&t.bar, Spot::Add(tile)))
    }

    /// From one spot of the panel to another, in steps, with the button down. The pointer is on the tile all the way, and it is one
    /// piece whatever shape it takes.
    fn drags(t: &mut Seen, tile: Tile, from: Spot, to: (f32, f32)) -> Result<()> {
        let at = if from == Spot::Add(tile) { shelved(t, tile)? } else { middle(&t.bar, from) };
        t.bar.grab(at.0, at.1)?;
        for n in 1..=8 {
            let part = n as f32 / 8.0;
            let (x, y) = (at.0 + (to.0 - at.0) * part, at.1 + (to.1 - at.1) * part);
            t.bar.drag(x, y)?;
            tell(t, 3)?;
            let (panel, (_, is)) = (t.bar.panel_at(Panel::Quick), seen(&t.bar, tile));
            let (x, y) = (x - panel.x, y - panel.y);
            assert!(x >= is.x && x <= is.x + is.w && y >= is.y && y <= is.y + is.h, "{tile:?} {is:?} not under {x} {y}");
            // (With no pages no tile is painted anew. Those there are to add always are in several.)
            assert!(t.bar.quick.parts.iter().all(|p| !p.new || !matches!(p.key, Key::Tile(of, form) if of == tile || form != Form::More && t.bar.quick.low.is_none())), "{tile:?}");
            // Told again with the pointer still, it stays where it is: nothing trembles.
            let now = t.bar.quick.taken.as_ref().map(|taken| taken.lists());
            t.bar.drag(x + panel.x, y + panel.y)?;
            tell(t, 3)?;
            t.bar.drag(x + panel.x, y + panel.y)?;
            let after = t.bar.quick.taken.as_ref().map(|taken| taken.lists());
            tell(t, 3)?;
            assert!(now.map(|all| all.map(|one| one.contains(&tile))) == after.map(|all| all.map(|one| one.contains(&tile))), "{tile:?} trembles");
            t.bar.quick_is_sound("with a tile in the hand");
        }
        Ok(())
    }

    /// The button comes up: that is done to the settings, and the panel told again.
    fn drops(t: &mut Seen, chosen: &mut Settings) -> Result<Change> {
        let change = t.bar.tile_dropped().unwrap();
        change.done(&mut chosen.quick_wide, &mut chosen.quick_small);
        t.bar.set(chosen)?;
        tell(t, 3)?;
        assert!(t.bar.quick.parts.iter().all(|p| !p.new || matches!(p.key, Key::Cross(_) | Key::Shelves(_) | Key::Tile(_, Form::More))));
        for (all, of) in [(&chosen.quick_wide, Form::Wide), (&chosen.quick_small, Form::Small)] {
            assert!(all.iter().all(|tile| seen(&t.bar, *tile).0 == of));
        }
        Ok(change)
    }

    #[test]
    fn a_tile_is_wide_or_small_by_where_it_is_put() -> Result<()> {
        for edge in Edge::ALL {
            for (scale, look) in [(1.0, Look::Islands), (1.5, Look::Base)] {
                let mut chosen = Settings { look, position: edge, ..Settings::default() };
                let mut t = open(chosen.clone(), scale, (1400, 1500))?;
                let name = |what: &str| format!("resize-{edge:?}-{}-{what}", scale * 100.0);
                t.bar.quick_edit(true);
                tell(&mut t, 3)?;
                looked_at(&t, &name("editing"))?;
                // From small to wide,
                let to = middle(&t.bar, Spot::Hold(Tile::Sound));
                drags(&mut t, Tile::Quiet, Spot::Hold(Tile::Quiet), to)?;
                assert_eq!(seen(&t.bar, Tile::Quiet).0, Form::Wide);
                looked_at(&t, &name("in-hand"))?;
                let change = drops(&mut t, &mut chosen)?;
                assert!(matches!(&change, Change::Put(Tile::Quiet, true, all) if all.len() == 5), "{change:?}");
                assert!(chosen.quick_small == Tile::FIRST[1..] && chosen.quick_wide.contains(&Tile::Quiet));
                looked_at(&t, &name("wide"))?;
                // and back.
                let to = middle(&t.bar, Spot::Hold(Tile::Awake));
                drags(&mut t, Tile::Quiet, Spot::Hold(Tile::Quiet), to)?;
                drops(&mut t, &mut chosen)?;
                assert!(chosen.quick_wide == Tile::WIDE && chosen.quick_small.contains(&Tile::Quiet) && chosen.quick_small.len() == Tile::FIRST.len());
                // From those there are to add to each.
                for (tile, over, wide) in [(Tile::Devices, Tile::Network, true), (Tile::Mail, Tile::Dark, false)] {
                    let to = middle(&t.bar, Spot::Hold(over));
                    drags(&mut t, tile, Spot::Add(tile), to)?;
                    let change = drops(&mut t, &mut chosen)?;
                    assert!(matches!(change, Change::Put(of, is, _) if (of, is) == (tile, wide)), "{change:?}");
                    looked_at(&t, &name(&format!("added-{tile:?}")))?;
                }
                assert!(chosen.quick_wide.contains(&Tile::Devices) && chosen.quick_small.contains(&Tile::Mail));
                // A sound that is small has its subview at a press, and so has the network, which would switch.
                for tile in [Tile::Sound, Tile::Network] {
                    let to = middle(&t.bar, Spot::Hold(Tile::Dark));
                    drags(&mut t, tile, Spot::Hold(tile), to)?;
                    drops(&mut t, &mut chosen)?;
                }
                t.bar.quick_edit(false);
                tell(&mut t, 3)?;
                assert!(t.bar.quick.spots.iter().any(|(_, spot)| *spot == Spot::View(Tile::Network)) && !t.bar.quick.spots.iter().any(|(_, spot)| *spot == Spot::Tile(Tile::Network)));
                looked_at(&t, &name("done"))?;
                // The sign and the name go to the head of the subview from either.
                for tile in [Tile::Sound, Tile::Devices] {
                    t.bar.quick_view(tile);
                    tell(&mut t, 3)?;
                    t.bar.quick_back();
                    tell(&mut t, 3)?;
                    t.bar.quick_is_sound("back from a subview");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn let_go_far_from_both_sections_a_tile_goes_back() -> Result<()> {
        let mut chosen = Settings::default();
        let mut t = open(chosen.clone(), 1.0, (1400, 1500))?;
        t.bar.quick_edit(true);
        tell(&mut t, 3)?;
        let was = chosen.clone();
        // (By way of the wide ones, and over what there is to add.)
        let (over, away) = (middle(&t.bar, Spot::Hold(Tile::Sound)), shelved(&mut t, Tile::Notes)?);
        for (tile, from) in [(Tile::Quiet, Spot::Hold(Tile::Quiet)), (Tile::Sound, Spot::Hold(Tile::Sound)), (Tile::Mail, Spot::Add(Tile::Mail))] {
            drags(&mut t, tile, from, over)?;
            t.bar.drag(away.0, away.1)?;
            tell(&mut t, 3)?;
            drops(&mut t, &mut chosen)?;
            assert!(chosen == was, "{tile:?}");
        }
        // Only pressed, one there is to add is added where it was at first.
        for (tile, wide) in [(Tile::Mail, false), (Tile::Mail, false)] {
            Change::Away(tile).done(&mut chosen.quick_wide, &mut chosen.quick_small);
            t.bar.set(&chosen)?;
            tell(&mut t, 3)?;
            let (x, y) = shelved(&mut t, tile)?;
            t.bar.grab(x, y)?;
            assert_eq!(drops(&mut t, &mut chosen)?, Change::Add(tile, wide));
        }
        Ok(())
    }

    #[test]
    fn an_empty_section_takes_a_tile() -> Result<()> {
        for wide in [true, false] {
            let mut chosen = Settings::default();
            let all: Vec<Tile> = if wide { std::mem::take(&mut chosen.quick_wide) } else { std::mem::take(&mut chosen.quick_small) };
            let mut t = open(chosen.clone(), 1.0, (1400, 1500))?;
            t.bar.quick_edit(true);
            tell(&mut t, 3)?;
            looked_at(&t, &format!("resize-empty-{wide}"))?;
            let of = What::Empty(if wide { Section::Wide } else { Section::Small });
            let to = |t: &Seen| {
                let (panel, at) = (t.bar.panel_at(Panel::Quick), t.bar.quick.cells.iter().find(|(what, _)| *what == of)?.1);
                Some((panel.x + at.x + at.w / 2.0, panel.y + at.y + at.h / 2.0))
            };
            let there = to(&t).unwrap();
            drags(&mut t, all[0], Spot::Add(all[0]), there)?;
            // (The small ones, on its way, have made a row for it: the empty one is that much further.)
            if let Some(there) = to(&t) {
                t.bar.drag(there.0, there.1)?;
                tell(&mut t, 3)?;
            }
            assert_eq!(drops(&mut t, &mut chosen)?, Change::Put(all[0], wide, vec![all[0]]));
        }
        Ok(())
    }

    /// On a low screen, where the small ones and those to add go in pages, the one in the hand is there all the same.
    #[test]
    fn with_pages_the_one_in_the_hand_is_never_lost() -> Result<()> {
        let mut chosen = Settings::default();
        let mut t = open(chosen.clone(), 1.0, (1400, 1500))?;
        t.bar.quick_low(Some(480.0));
        t.bar.quick_edit(true);
        tell(&mut t, 3)?;
        for (tile, from, to) in [(Tile::Dark, Spot::Hold(Tile::Dark), Tile::Network), (Tile::Sound, Spot::Hold(Tile::Sound), Tile::Quiet)] {
            let to = middle(&t.bar, Spot::Hold(to));
            drags(&mut t, tile, from, to)?;
            let change = t.bar.tile_dropped().unwrap();
            change.done(&mut chosen.quick_wide, &mut chosen.quick_small);
            t.bar.set(&chosen)?;
            tell(&mut t, 3)?;
        }
        assert!(chosen.quick_wide.contains(&Tile::Dark) && chosen.quick_small.contains(&Tile::Sound));
        Ok(())
    }

    #[test]
    fn out_of_the_panel_a_tile_stays_within_it() -> Result<()> {
        told(&Settings::default(), |bar, tell| {
            bar.quick_edit(true);
            tell(bar)?;
            let (x, y) = middle(bar, Spot::Hold(Tile::Network));
            for to in [(-900.0, -900.0), (9000.0, 9000.0)] {
                bar.grab(x, y)?;
                bar.drag(to.0, to.1)?;
                tell(bar)?;
                let at = subview::tile(&bar.quick.parts, Some(Tile::Network)).unwrap().at;
                assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= bar.quick.size.0 && at.y + at.h <= bar.quick.size.1, "{at:?}");
                assert!(bar.drop_slider()?);
                tell(bar)?;
            }
            Ok(())
        })
    }

    /// The wide tiles of the widgets say what those know, as soon as it is known, and nothing is told again for nothing.
    #[test]
    fn the_widgets_tiles_say_what_they_know() -> Result<()> {
        use lumbak_core::load::{History, VALUES};
        let mut t = open(Settings { quick_wide: vec![Tile::Load, Tile::Ai, Tile::Devices], ..Settings::default() }, 1.5, (1000, 1300))?;
        tell(&mut t, 1)?;
        assert!(!t.bar.brief_due() && t.bar.widgets_seen()[..3] == [true; 3]);
        let mut history = History::default();
        history.tell(Duration::ZERO, [Some(12); VALUES]);
        for again in [false, true] {
            t.bar.busy(&t.painter, &history, &[])?;
            t.bar.plans(&t.painter, &crate::feeds::ai::made_up_plans(), &[], None, 0)?;
            t.bar.devices(&t.painter, &crate::feeds::devices::made_up())?;
            assert_eq!(t.bar.brief_due(), !again);
        }
        tell(&mut t, 1)?;
        let q = [Tile::Load, Tile::Ai, Tile::Devices].map(|of| t.bar.quick.parts.iter().find_map(|p| match (&p.key, &p.inside) {
            (Key::Tile(one, Form::Wide), Inside::Tile(dress)) if *one == of => Some(dress.words[2].1.clone()),
            _ => None,
        }).unwrap_or_default());
        assert!(q[0].contains("CPU 12") && q.iter().all(|said| said.contains('%') || said.contains("CPU")), "{q:?}");
        looked_at(&t, "brief-widgets")
    }

    /// The buttons with only their sign say what they are for, over the button; and what has its name on it says nothing more.
    #[test]
    fn a_button_with_only_a_sign_says_what_it_is_for() -> Result<()> {
        let mut t = open(Settings::default(), 1.5, (1000, 1300))?;
        tell(&mut t, 3)?;
        for spot in [Spot::Edit(true), Spot::Settings, Spot::Lock, Spot::Leaving] {
            let on = Hit::Quick(spot, 0.0);
            let (says, button) = (t.bar.sign_says(on).unwrap(), t.bar.sign_at(on).unwrap());
            assert!(t.bar.tells(on) && t.bar.hit(button.x + 5.0, button.y + 5.0).map(Bar::tip_of) == Some(on));
            t.bar.peek(&t.engine, &t.painter, Some((on, says)), &[])?;
            let at = t.bar.peek.as_ref().unwrap().at;
            assert!(at.y + at.h <= button.y && at.x < button.x + button.w && at.x + at.w > button.x, "{spot:?}");
        }
        looked_at(&t, "tip-of-a-button")?;
        assert!([Hit::Quick(Spot::Tile(Tile::Network), 0.0), Hit::Quick(Spot::Volume, 0.0), Hit::Quick(Spot::Leave(1), 0.0)].iter().all(|on| !t.bar.tells(*on)));
        Ok(())
    }

    #[test]
    fn with_neither_kind_of_tile_there_is_no_pencil() -> Result<()> {
        told(&Settings { quick_sections: vec![Section::Sliders, Section::Foot], ..Settings::default() }, |bar, tell| {
            assert!(!bar.quick.spots.iter().any(|(_, spot)| *spot == Spot::Edit(true)));
            bar.quick_edit(true);
            tell(bar)?;
            assert!(!bar.editing());
            Ok(())
        })
    }

    #[test]
    fn a_press_finds_the_tile_and_the_way_into_its_subview() -> Result<()> {
        told(&Settings::default(), |bar, _| {
            let of = |x: f32, y: f32| super::super::main_pill::home::spot_at(&bar.quick.spots, x, y).map(|(spot, _)| spot);
            let at = |spot: Spot| bar.quick.spots.iter().find(|(_, s)| *s == spot).map(|(at, _)| *at).unwrap();
            let network = at(Spot::Tile(Tile::Network));
            assert_eq!([network.x + 10.0, network.x + network.w - 20.0].map(|x| of(x, network.y + 28.0)), [Some(Spot::Tile(Tile::Network)), Some(Spot::View(Tile::Network))]);
            // A small one answers on its box and on its name.
            let dark = at(Spot::Tile(Tile::Dark));
            assert_eq!([10.0, 64.0].map(|y| of(dark.x + 5.0, dark.y + y)), [Some(Spot::Tile(Tile::Dark)); 2]);
            Ok(())
        })
    }

    /// In every theme all of it is painted, can be clicked and edited, opens its subviews and slides; and so it is in the one of the file
    /// `LUMBAK_THEME` names, for who writes one: docs/THEMES.md.
    // (In parts, for them to run beside each other.)
    #[test]
    fn every_theme_has_all_there_is_1() -> Result<()> {
        themes(0)
    }

    #[test]
    fn every_theme_has_all_there_is_2() -> Result<()> {
        themes(1)
    }

    #[test]
    fn every_theme_has_all_there_is_3() -> Result<()> {
        themes(2)
    }

    #[test]
    fn every_theme_has_all_there_is_4() -> Result<()> {
        themes(3)
    }

    fn themes(part: usize) -> Result<()> {
        // (One being made is tried by the first alone.)
        if part > 0 && std::env::var_os("LUMBAK_THEME").is_some() {
            return Ok(());
        }
        let tried = std::env::var("LUMBAK_THEME").ok().map(|path| {
            let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            theme::try_out(&text).unwrap_or_else(|wrong| panic!("{path}: {wrong}"));
            theme::named("tried")
        });
        let all: Vec<&'static theme::Theme> = tried.map_or_else(|| theme::all().iter().skip(part).step_by(4).collect(), |one| vec![one]);
        for (theme, look) in all.into_iter().flat_map(|theme| [(theme, Look::Islands), (theme, Look::Base)]) {
            let mut chosen = Settings { look, quick_theme: theme.id, ..Settings::default() };
            // (Something of each kind, and rows that aren't whole.)
            chosen.quick_small.push(Tile::Settings);
            let name = |what: &str| format!("theme-{}-{look:?}-{what}", theme.id);
            let mut t = open(chosen, 1.5, (1000, 1300))?;
            tell(&mut t, 3)?;
            t.bar.quick_is_sound(theme.id);
            for spot in [Spot::Volume, Spot::Mute, Spot::Bright(0), Spot::Edit(true), Spot::Settings, Spot::Lock, Spot::Leaving] {
                assert!(t.bar.quick.spots.iter().any(|(_, s)| *s == spot), "{}: {spot:?}", theme.id);
            }
            looked_at(&t, &name("open"))?;
            // Every name is whole, in each language.
            let laid = |of: fn(&Key) -> bool| t.bar.quick.parts.iter().filter(|p| of(&p.key)).map(|p| p.at.w).fold(f32::MAX, f32::min);
            let cells = [(Form::Wide, laid(|key| matches!(key, Key::Tile(_, Form::Wide)))), (Form::Small, laid(|key| matches!(key, Key::Tile(_, Form::Small))))];
            let mut cut = Vec::new();
            for language in crate::lang::measured().into_iter().rev().map(|l| l.0) {
                crate::lang::choose(language);
                let style = Style::new(&t.painter, style::Wants::new(&t.bar.chosen, false, 1.5), (10.0, 10.0))?;
                for (tile, (form, w)) in Tile::ALL.iter().flat_map(|(tile, _)| cells.map(|cell| (*tile, cell))) {
                    let tiles = style.tiles(form);
                    let [glyph, names, state, _] = style.pens(form, tile, false);
                    let said = super::told(tile).1.to_string();
                    // (What only opens a page says nothing under its name: that goes over the arrow.)
                    let arrow = tiles.tells() && State { mode: Some(Mode::Balanced), ..State::default() }.views(tile);
                    let (glyph, wide) = (glyph.measure("\u{E701}")?, names.measure(&said)?);
                    let face = tiles.face((w, t.bar.px(tiles.high)), [glyph, wide, state.measure("On")?], arrow, 1.5);
                    // (And big enough to be read.)
                    if tiles.form != theme::Form::Icon && (!crate::lang::fits(&said, wide.0, face.name.w) || names.measure("x")?.1 < 9.0 * 1.5 * 1.2) {
                        cut.push(format!("{said} takes {:.0} px and has {:.0}", wide.0 / 1.5, face.name.w / 1.5));
                    }
                }
            }
            crate::lang::choose(lumbak_core::settings::Language::En);
            assert!(cut.is_empty(), "{}: names that don't fit: {}", theme.id, cut.join("; "));
            // Told again, nothing is painted.
            tell(&mut t, 3)?;
            assert!(t.bar.quick.parts.iter().all(|p| !p.new), "{}", theme.id);
            // Where the pointer takes a slider, there it is.
            for spot in [Spot::Volume, Spot::Bright(0)] {
                let (bar, _) = t.bar.quick.bar_of(spot).unwrap();
                let panel = t.bar.panel_at(Panel::Quick);
                let to = |x: f32, y: f32| (panel.x + bar.x + bar.w * x, panel.y + bar.y + bar.h * y);
                let (half, whole) = if bar.h > bar.w { (to(0.5, 0.5), to(0.5, 0.0)) } else { (to(0.5, 0.5), to(1.0, 0.5)) };
                let part = t.bar.grab(half.0, half.1)?.map(|(_, part)| part);
                assert!(part.is_some_and(|part| (part - 0.5).abs() < 0.02), "{}: {spot:?} {part:?}", theme.id);
                assert!(t.bar.drag(whole.0, whole.1)?.is_some_and(|(of, part)| of == spot && part > 0.8), "{}: {spot:?}", theme.id);
                assert!(t.bar.drop_slider()?);
            }
            t.bar.quick_edit(true);
            tell(&mut t, 3)?;
            t.bar.quick_is_sound(theme.id);
            looked_at(&t, &name("edited"))?;
            t.bar.quick_edit(false);
            for tile in [Tile::Sound, Tile::Calc] {
                t.bar.quick_view(tile);
                tell(&mut t, 3)?;
                t.bar.quick_is_sound(theme.id);
                looked_at(&t, &name(&format!("{tile:?}").to_lowercase()))?;
                t.bar.quick_back();
                tell(&mut t, 3)?;
            }
        }
        Ok(())
    }

    /// Every name of a tile has the room it takes in both shapes, and what a wide one says too, in each language and typeface.
    #[test]
    fn no_name_is_cut() -> Result<()> {
        use lumbak_core::settings::Language;
        let mut cut = Vec::new();
        for (language, font) in crate::lang::measured().into_iter().map(|l| l.0).flat_map(|language| [Font::Inter, Font::Windows].map(|font| (language, font))) {
            crate::lang::choose(language);
            told(&Settings { font, ..Settings::default() }, |bar, _| {
                let inner = WIDE - 2.0 * EDGE;
                let mut fits = |text: &Text, what: &str, room: f32| -> Result<()> {
                    let wide = text.measure(what)?.0;
                    if !crate::lang::fits(what, wide, room) {
                        cut.push(format!("{language:?} {font:?}: {what}, {wide} of {room}"));
                    }
                    Ok(())
                };
                let state = State { wifi: Some(true), bluetooth: Some(true), quiet: Some(false), dark: Some(true), awake: false, mode: Some(Mode::Balanced), sound: true, battery: true };
                let offline = Network { kind: NetworkKind::None, internet: false, name: String::new() };
                let q = Quick { sound: Some((' ', 0)), outputs: &[], apps: None, screens: &[], state, network: &offline, devices: &[], battery: None, known: true, leaving: false };
                let cell = (inner + GAP) / 4.0 - GAP;
                let half = (inner - GAP) / 2.0 - 44.0;
                for (tile, _) in Tile::ALL {
                    let room = half - if state.views(tile) { ENDS } else { 12.0 };
                    for name in [super::told(tile).1, &says(tile, &q).1] {
                        fits(&bar.quick.style.little, name, cell)?;
                        fits(&bar.face, name, room)?;
                    }
                }
                let room = half - ENDS;
                let days = [60, 26 * 3600, 100 * 24 * 3600].map(|on| crate::feeds::desk::now() + on).map(subview::notes::moment);
                for state in Mode::ALL.map(mode).into_iter().chain([crate::say("Off", "Desactivado"), crate::say("On", "Activado"), crate::say("Offline", "Sin conexión"), &crate::say("99+ unread".to_string(), "99+ sin leer".to_string())]).chain(days.iter().map(String::as_str)) {
                    fits(&bar.dim, state, room)?;
                }
                // (The edit mode's foot, and an empty section.)
                let done = bar.face.measure(crate::say("Done", "Listo"))?.0 + 26.0 + GAP;
                fits(&bar.dim, hint(), inner - done)?;
                fits(&bar.dim, hollow(Section::Wide), inner - 2.0 * GAP)?;
                fits(&bar.dim, hollow(Section::Small), inner - 2.0 * GAP)
            })?;
        }
        crate::lang::choose(Language::En);
        assert!(cut.is_empty(), "{cut:#?}");
        Ok(())
    }

    #[test]
    fn one_that_is_higher_than_wide_goes_up() {
        let bar = Shape { x: 20.0, y: 100.0, w: 12.0, h: 112.0, r: 0.0 };
        assert_eq!([0.0, 106.0, 156.0, 206.0, 900.0].map(|y| part(bar, true, 500.0, y)), [1.0, 1.0, 0.5, 0.0, 0.0]);
        assert_eq!([0.0, 100.0, 156.0, 212.0].map(|y| part(bar, false, 500.0, y)), [1.0, 1.0, 0.5, 0.0]);
    }

    /// The fill's round end is around the pointer all along the bar, and past its ends it stays full or empty.
    #[test]
    fn a_slider_fills_up_to_the_pointer() {
        let bar = Shape { x: 100.0, y: 7.0, w: 226.0, h: 26.0, r: 13.0 };
        for x in [113.0, 150.0, 213.0, 313.0] {
            let fill = filled(bar, along(bar, x));
            assert!((fill.x + fill.w - fill.h / 2.0 - x).abs() < 0.01, "at {x}: {fill:?}");
        }
        assert_eq!([along(bar, -500.0), along(bar, 100.0), along(bar, 326.0), along(bar, 2000.0)], [0.0, 0.0, 1.0, 1.0]);
    }
}
