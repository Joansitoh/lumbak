//! The Start menu in blocks, as the user arranged them: under its field, on a grid, the pins, the apps, the day, what is playing,
//! how loud each app is, how busy the PC is… Where each goes is `lumbak_core::blocks`'; what is in each is painted by whoever
//! paints it in its own panel (home.rs, quick.rs, widget.rs) or in the menu as it comes (start.rs). The menu as it comes has no
//! grid: there is one from the first time its pencil is used. It is in the menu's own glass or in the main pill's alike.
//!
//! A block is a holder that slides ([`Tile::frame`]) with its ground, which grows on springs, and what it says in a [`View`] that
//! rolls if that is longer. What it says is made again only when the block has another size, and only that one's. Its timers and
//! what it is told from go with the menu: closed, nothing of this is left.
//!
//! The pencil in the menu's foot lets the blocks be arranged there: each goes where it is dragged, on steps of the grid, while the
//! rest make room; its corner makes it larger, its cross takes it out, and those there are to add are over the foot,
//! as the tiles of the quick settings are in theirs; or, when they are asked for, the ready-made arrangements, a picture of each in a
//! row that turns (carousel.rs). A side of the menu makes it wider, by whole columns: the blocks are as big as they were,
//! and flow. What is done is kept at once, and can be undone until it is done with.
#[path = "start_rings.rs"]
mod rings;
#[path = "start_near.rs"]
mod near;
#[path = "start_pictures.rs"]
mod pictures;
pub use near::Known;
pub(in crate::bar) use near::ago;

use super::*;
use crate::bar::carousel::{Carousel, On, Sizes, Told};
use crate::bar::cover::Art;
use crate::bar::sources::Glow;
use crate::bar::{home, quick, widget};
use crate::mixer::Playing;
use lumbak_core::blocks::{self, Block, Kind, Laid, Menu, Style};
use lumbak_core::settings::Widget;
use std::sync::atomic::AtomicU8;
use windows::Win32::UI::WindowsAndMessaging::{IDC_ARROW, IDC_SIZENWSE, IDC_SIZEWE, LoadCursorW, SetCursor};

/// A column and a row of the grid, with the air after them, and that air.
const CELLS: (f32, f32) = (60.0, 50.0);
const APART: f32 = 8.0;
/// How big the corners of a block are that its cross and its grip answer in, but for the air; and how round it is.
const ZONE: f32 = 26.0;
const CORNER: f32 = 18.0;
/// The cross and the grip of a block, and how far from its corners they are.
const CROSS: f32 = 20.0;
const IN: f32 = 6.0;
/// The grip where blocks are round, px at 100 %: a band 3 thick with round ends, `IN` from the block's edge all along its corner
/// (whose middle is at 2, 2: `CROSS` less `CORNER`).
const ROUNDS: &str = "M14 2A12 12 0 0 1 2 14A1.5 1.5 0 0 1 2 11A9 9 0 0 0 11 2A1.5 1.5 0 0 1 14 2Z";
/// The card with the arrangements; and the air over the shelf and under it.
const SHELF: Sizes = Sizes { high: 184.0, picture: pictures::PICTURE, step: 162.0, top: 12.0, name: 114.0, said: 138.0, dots: 162.0 };
const OVER: f32 = 4.0;
const REST: f32 = 10.0;
/// The two words over the shelf, the air under them and at the sides of each; one block there is to add: how wide its name can be, its
/// box, which is square, and all of it with the name under that; and the least from one to the next.
const TABS: f32 = 34.0;
const UNDER: f32 = 12.0;
const ASIDES: f32 = 14.0;
const CELL_WIDE: f32 = 84.0;
const BOX: f32 = 64.0;
const NAMED: f32 = 86.0;
const NEXT: f32 = 4.0;
/// From one dot of its pages to the next, and a dot.
const DOTS: (f32, f32) = (24.0, 6.0);
/// What a side of the menu is taken by, in the middle of its margin; and with the pointer on it.
const GRIP: (f32, f32) = (4.0, 40.0);
const TAKEN: (f32, f32) = (6.0, 56.0);
/// How far into the margin a side in the hand may be with the blocks as they were.
const GIVES: f32 = 10.0;
/// How long the grid takes to be cut to another height, ms.
const CUT: i64 = 260;

/// From a block's side and from its top to what it says, for all of it to begin in one line: things to start have a light around
/// them, what is playing its own air, and a timer hardly has room.
fn air(kind: Kind) -> (f32, f32) {
    match kind {
        Kind::Pins | Kind::Apps | Kind::Used | Kind::Places | Kind::Files => (4.0, 6.0),
        Kind::Playing => (2.0, 12.0),
        Kind::Timer => (14.0, 3.0),
        Kind::Week => (10.0, 12.0),
        Kind::Load => (14.0, 9.0),
        Kind::Devices | Kind::Space => (14.0, 8.0),
        _ => (14.0, 12.0),
    }
}

/// The columns there is room for on the monitor that has the most.
pub static WIDEST: AtomicU8 = AtomicU8::new(blocks::COLUMNS as u8);

/// What the pointer is like over Start: its own over a side that can be dragged, and over a tile's corner.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Pointer {
    Usual,
    Side,
    Corner,
}

static POINTER: AtomicU8 = AtomicU8::new(Pointer::Usual as u8);

/// Whether the pointer says so, for Windows asks at each step what it is like.
pub fn widens() -> bool {
    POINTER.load(Relaxed) != Pointer::Usual as u8
}

fn aside(on: bool) {
    points(if on { Pointer::Side } else { Pointer::Usual });
}

pub(super) fn points(to: Pointer) {
    if POINTER.swap(to as u8, Relaxed) != to as u8 {
        let like = match to {
            Pointer::Usual => IDC_ARROW,
            Pointer::Side => IDC_SIZEWE,
            Pointer::Corner => IDC_SIZENWSE,
        };
        // (Now too: it may not go another step.)
        unsafe { SetCursor(LoadCursorW(None, like).ok()) };
    }
}

/// What the pointer can be on in the blocks.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Touch {
    /// Something to start, by its place in that block's list.
    Thing(Kind, usize),
    /// The blocks are to be arranged, or have been (`Back`: by the arrow over them); or are to be as they were before.
    Edit,
    Done,
    Back,
    Undo,
    /// One of them, to drag; its corner; its cross; one there is to add; and a ready-made arrangement (none: as it comes).
    Hold(Kind),
    Corner(Kind),
    Out(Kind),
    /// A side of the menu, the right one or the left, to make it wider.
    Side(bool),
    Add(Kind),
    Style(Option<Style>),
    /// The one the user made, back in place of a ready-made one.
    Mine,
    /// The shelf has those arrangements, or the blocks there are to add; and that page of these.
    Templates(bool),
    Page(usize),
    /// The next one of the shelf comes to its middle, or the one before; or that one of it. An arrangement is tried by that alone.
    Turn(bool),
    Look(usize),
}

/// What a block says.
enum Has {
    /// Things to start.
    List(Page, Room),
    /// What the main pill's panel has.
    Home(Roll, home::Pieces, home::Spots),
    /// The lines of a widget's panel.
    Lines(Roll, widget::Lines),
    Mix(Roll, quick::Sliders),
    Rings(Roll, rings::Gauges),
}

struct Inside {
    has: Has,
    /// Where it is in its block, how much of it shows, and how long it is.
    off: (f32, f32),
    size: (f32, f32),
    long: f32,
    /// It has been told what to say.
    told: bool,
    view: View,
}

impl Inside {
    fn roll(&self) -> &Roll {
        match &self.has {
            Has::List(page, _) => &page.roll,
            Has::Home(roll, ..) | Has::Lines(roll, _) | Has::Mix(roll, _) | Has::Rings(roll, _) => roll,
        }
    }

    /// It is so long now: it doesn't stay rolled past its end.
    fn takes(&mut self, long: f32) -> Result<()> {
        self.long = long;
        let most = (long - self.size.1).max(0.0);
        if self.roll().to() > most { self.roll().go(most)? }
        self.fades()
    }

    fn fades(&self) -> Result<()> {
        // (No more than a line of it.)
        self.view.fades(self.roll(), self.long, self.size.1, (self.size.1 / 6.0).min(22.0).round())
    }
}

struct Tile {
    kind: Kind,
    /// Where it is told to be, from the grid's top left corner.
    at: Shape,
    inside: Option<Inside>,
    /// Its cross and its grip, while the blocks are arranged.
    marks: Option<[Surface; 2]>,
    ground: Plate,
    /// The light of the cover of what is playing, on that one's ground.
    glow: Option<Glow>,
    /// Holds all of it, and shows nothing itself.
    frame: Surface,
}

/// A block with the button down on it, or on its corner.
struct Hand {
    kind: Kind,
    corner: bool,
    /// Where the button went down, and from there to the block's corner: to the first one, or to the one it is larger by.
    from: (f32, f32),
    off: (f32, f32),
    /// It has gone far enough not to be a click.
    moves: bool,
    was: Laid,
}

/// A side of the menu with the button down on it.
struct Side {
    right: bool,
    /// From the pointer to it.
    off: f32,
    /// How wide what is in the menu is with that, once it has moved.
    wide: Option<f32>,
}

/// What shows that a side can be taken.
struct Grip {
    /// At that side of the glass, and holds the plate.
    piece: Piece,
    plate: Plate,
    shows: bool,
    hot: bool,
}

impl Grip {
    /// As big as it is now, with its middle there.
    fn around(&self, (x, y): (f32, f32), scale: f32) -> Shape {
        let (w, h) = if self.hot { TAKEN } else { GRIP };
        let (w, h) = ((w * scale).round(), (h * scale).round());
        Shape { x: x - w / 2.0, y: y - h / 2.0, w, h, r: w / 2.0 }
    }

    fn show(&self) -> Result<()> {
        self.plate.show(if !self.shows { 0.0 } else if self.hot { 0.9 } else { 0.4 }, 160)
    }
}

/// While the blocks are arranged.
struct Edit {
    /// As the menu was at each step, up to now; as it is; and as it comes.
    steps: Vec<Menu>,
    menu: Menu,
    first: Menu,
    /// The one the keys are for, with a ring around it.
    focus: Option<Kind>,
    ring: Plate,
    /// Where the one in the hand would go.
    ghost: Plate,
    hand: Option<Hand>,
    side: Option<Side>,
    /// Of the left side and of the right.
    grips: [Grip; 2],
    /// Over the blocks, in the place of the field: the way back, and what this is.
    head: Piece,
    /// Over the shelf, the two things it can have, and the light on the one it has.
    tabs: Option<(Piece, Plate)>,
    /// The blocks there are to add, of the page there is: each its box with its sign, and its name; or that there are none.
    cells: Vec<(Kind, Piece)>,
    none: Option<Piece>,
    /// The pages: which there is, how many, their dots with the light on that one; and from which side what is new comes.
    page: usize,
    dots: Option<(usize, Piece, Plate)>,
    way: f32,
    /// The button to undo, while there is something to.
    undo: Option<Piece>,
    /// Or the arrangements: which there are, and the one in the middle; and what they were painted with besides.
    shows: Carousel,
    all: Vec<Touch>,
    at: usize,
    painted: Option<Menu>,
    /// So much of a notch of the wheel has been turned over it.
    turned: f32,
    /// The last step was to try an arrangement: another one takes its place, so that it is undone in one.
    tried: bool,
    /// How they are arranged, in the foot, and in which lines that is.
    hint: Option<(Vec<String>, Piece)>,
    /// How much of the menu the shelf takes.
    shelf: f32,
    /// It has the ready-made arrangements, not what there is to add.
    templates: bool,
}

impl Drop for Edit {
    fn drop(&mut self) {
        aside(false);
    }
}

pub(in crate::bar) struct Grid {
    pub laid: Laid,
    /// The columns this screen had room for when the menu opened: what the bar says since then changes nothing in it.
    most: i32,
    tiles: Vec<Tile>,
    edit: Option<Edit>,
    /// What the keys, or the pointer, have chosen to start.
    chosen: Option<(Kind, usize)>,
    /// What the mixer's block was last told.
    heard: Option<Vec<(isize, u32, bool)>>,
    /// Under the pointer, over what a click would land on.
    light: Plate,
    lit: Option<Shape>,
    /// A column and a row, and the air between two blocks, px.
    cells: (f32, f32),
    apart: f32,
    round: f32,
    scale: f32,
    pub roll: Roll,
}

/// Where a block with those cells is.
fn placed(b: &Block, cells: (f32, f32), apart: f32, r: f32) -> Shape {
    Shape { x: b.x as f32 * cells.0, y: b.y as f32 * cells.1, w: b.w as f32 * cells.0 - apart, h: b.h as f32 * cells.1 - apart, r }
}

fn within(s: Shape, x: f32, y: f32) -> bool {
    x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h
}

/// What a block is called.
pub(super) fn named(kind: Kind) -> &'static str {
    let say = crate::say::<&'static str>;
    match kind {
        Kind::Pins => say("Pinned", "Ancladas"),
        Kind::Apps => say("All apps", "Todas las aplicaciones"),
        Kind::Used => say("Most used", "Más usadas"),
        Kind::Places => say("Folders", "Carpetas"),
        Kind::Files => say("Recent files", "Archivos recientes"),
        Kind::Date => say("Date and time", "Fecha y hora"),
        Kind::Calendar => say("Calendar", "Calendario"),
        Kind::Playing => say("Music", "Música"),
        Kind::Week => say("Week", "Semana"),
        Kind::Todo => say("To do", "Tareas"),
        Kind::Space => say("Memory and disk", "Memoria y disco"),
        Kind::Timer => say("Timer", "Temporizador"),
        Kind::Notes => say("Notifications", "Notificaciones"),
        Kind::Mixer => say("Volume mixer", "Mezclador de volumen"),
        Kind::Load => say("System load", "Carga del sistema"),
        Kind::Ai => say("AI usage", "Uso de IA"),
        Kind::Devices => say("Peripherals", "Periféricos"),
    }
}

/// Its sign, and what it is called with little room.
fn told(kind: Kind) -> (&'static str, &'static str) {
    let say = crate::say::<&'static str>;
    match kind {
        Kind::Pins => ("\u{E718}", named(kind)),
        Kind::Apps => ("\u{E71D}", say("Apps", "Aplicaciones")),
        Kind::Used => ("\u{E734}", named(kind)),
        Kind::Places => ("\u{E8B7}", named(kind)),
        Kind::Files => ("\u{E8A5}", say("Files", "Archivos")),
        Kind::Date => ("\u{E823}", say("Clock", "Reloj")),
        Kind::Calendar => ("\u{E787}", named(kind)),
        Kind::Playing => ("\u{E8D6}", named(kind)),
        Kind::Week => ("\u{E8BF}", named(kind)),
        Kind::Todo => ("\u{E9D5}", named(kind)),
        Kind::Space => ("\u{EDA2}", say("Memory, disk", "Memoria, disco")),
        Kind::Timer => ("\u{E916}", named(kind)),
        Kind::Notes => ("\u{EA8F}", named(kind)),
        Kind::Mixer => ("\u{E9E9}", say("Volume", "Volumen")),
        Kind::Load => ("\u{E9D9}", say("System", "Sistema")),
        Kind::Ai => ("\u{E99A}", named(kind)),
        Kind::Devices => ("\u{E962}", named(kind)),
    }
}

/// What a ready-made arrangement is called.
pub fn styled(style: Option<Style>) -> &'static str {
    let say = crate::say::<&'static str>;
    match style {
        None => say("As it comes", "Como viene"),
        Some(Style::Balanced) => say("Balanced", "Equilibrado"),
        Some(Style::Essential) => say("Essential", "Esencial"),
        Some(Style::Classic) => say("Classic", "Clásico"),
        Some(Style::Day) => say("My day", "Mi día"),
        Some(Style::Work) => say("Work", "Trabajo"),
        Some(Style::Focus) => say("Focus", "Concentración"),
        Some(Style::Leisure) => say("Leisure", "Ocio"),
        Some(Style::Control) => say("My PC", "Mi PC"),
        Some(Style::Development) => say("Development", "Desarrollo"),
        Some(Style::Minimal) => say("Minimal", "Mínimo"),
        Some(Style::Compact) => say("Compact", "Compacto"),
        Some(Style::Column) => say("Column", "Columna"),
        Some(Style::Launcher) => say("Launcher", "Lanzador"),
        Some(Style::Files) => say("Files", "Archivos"),
        Some(Style::Planner) => say("Planner", "Agenda"),
        Some(Style::Study) => say("Study", "Estudio"),
        Some(Style::Music) => say("Music", "Música"),
        Some(Style::Games) => say("Games", "Juegos"),
        Some(Style::Dashboard) => say("Dashboard", "Todo a la vista"),
        Some(Style::Panorama) => say("Panorama", "Panorámico"),
    }
}

/// Those blocks in small: `wide` px across, or less if the menu is narrower than as it comes, and as high as they need, up to `high`. How
/// high they are.
fn map(laid: &Laid, (wide, high): (f32, f32), scale: f32) -> (Vec<Shape>, f32) {
    let air = scale.round();
    let rows = blocks::rows(laid).max(1) as f32;
    // (In a wider one all is smaller: it is seen that it is low and long.)
    let of = laid.columns as f32 / blocks::COLUMNS as f32;
    let (column, row) = ((wide * of.min(1.0) + air) / laid.columns as f32, (3.0 * scale / of.max(1.0)).min((high + air) / rows));
    // (Each side on a whole px, for the air between them to be the same everywhere.)
    let edge = |n: i32, one: f32| (n as f32 * one).round();
    let one = |b: &Block| Shape { x: edge(b.x, column), y: edge(b.y, row), w: (edge(b.x + b.w, column) - edge(b.x, column) - air).max(1.0), h: edge(b.y + b.h, row) - edge(b.y, row) - air, r: 1.5 * scale };
    (laid.iter().map(one).collect(), edge(rows as i32, row) - air)
}

/// The widget whose panel's lines that block has.
fn widget_of(kind: Kind) -> Option<Widget> {
    match kind {
        Kind::Load => Some(Widget::Load),
        Kind::Ai => Some(Widget::Ai),
        _ => None,
    }
}

/// The one an arrow goes to from there, of all that can be chosen in all the blocks: the next in its own, or else the nearest
/// that way in another.
fn next(all: &[(Kind, usize, Place)], from: Option<(Kind, usize)>, way: Way) -> Option<(Kind, usize)> {
    let named = |i: usize| (all[i].0, all[i].1);
    let Some(at) = from.and_then(|from| all.iter().position(|p| (p.0, p.1) == from)) else {
        return (way == Way::Down && !all.is_empty()).then(|| named(0));
    };
    let own: Vec<(usize, Place)> = all.iter().enumerate().filter(|(_, p)| p.0 == all[at].0).map(|(i, p)| (i, p.2)).collect();
    let places: Vec<Place> = own.iter().map(|p| p.1).collect();
    if let Some(to) = toward(&places, own.iter().position(|p| p.0 == at), way) {
        return Some(named(own[to].0));
    }
    let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
    let from = middle(all[at].2.at);
    let far = |s: Shape| {
        let (dx, dy) = (middle(s).0 - from.0, middle(s).1 - from.1);
        let (on, aside) = match way {
            Way::Left => (-dx, dy),
            Way::Right => (dx, dy),
            Way::Up => (-dy, dx),
            Way::Down => (dy, dx),
        };
        (on > 0.0).then_some((on + 2.0 * aside.abs()) as i32)
    };
    let others = all.iter().enumerate().filter(|(_, p)| p.0 != all[at].0);
    others.filter_map(|(i, p)| Some((far(p.2.at)?, i))).min().map(|(_, i)| named(i))
}

impl Grid {
    fn place(&self, b: &Block) -> Shape {
        placed(b, self.cells, self.apart, self.round)
    }

    /// How high it is: while it is arranged, with a row more, for one to be let go under the rest.
    pub fn high(&self) -> f32 {
        (blocks::rows(&self.laid) + i32::from(self.edit.is_some())) as f32 * self.cells.1 - self.apart
    }

    pub fn shelf(&self) -> f32 {
        self.edit.as_ref().map_or(0.0, |edit| edit.shelf)
    }

    pub(super) fn undo(&self) -> Option<&Piece> {
        self.edit.as_ref()?.undo.as_ref()
    }

    pub fn editing(&self) -> bool {
        self.edit.is_some()
    }

    /// How wide what is in the menu is, with a side of it in the hand.
    fn held(&self) -> Option<f32> {
        self.edit.as_ref()?.side.as_ref()?.wide
    }

    fn has(&self, kind: Kind) -> bool {
        self.tiles.iter().any(|t| t.kind == kind)
    }

    /// Where what that block says is in it, and how big that is.
    fn inner(&self, tile: &Tile) -> ((f32, f32), (f32, f32)) {
        let (x, y) = air(tile.kind);
        let off = ((x * self.scale).round(), (y * self.scale).round());
        (off, (tile.at.w - 2.0 * off.0, tile.at.h - 2.0 * off.1))
    }

    fn zone(&self) -> f32 {
        (ZONE * self.scale).round()
    }

    /// Those with things to start.
    pub(super) fn pages(&mut self) -> impl Iterator<Item = (Kind, &mut Page, &Room, &mut f32)> {
        self.tiles.iter_mut().filter_map(|t| match &mut t.inside {
            Some(Inside { has: Has::List(page, room), long, .. }) => Some((t.kind, page, &*room, long)),
            _ => None,
        })
    }

    /// That list, where it is from the grid's top left corner, and how much of it shows.
    pub(super) fn page(&self, kind: Kind) -> Option<(&Page, Shape)> {
        self.tiles.iter().find(|t| t.kind == kind).and_then(|t| match &t.inside {
            Some(Inside { has: Has::List(page, _), off, size, .. }) => Some((page, Shape { x: t.at.x + off.0, y: t.at.y + off.1, w: size.0, h: size.1, r: 0.0 })),
            _ => None,
        })
    }

    /// Nothing in them is chosen, nor lit.
    pub(super) fn unlit(&mut self) -> Result<()> {
        self.pick(None)?;
        self.shine(None)
    }

    /// The thing at that place of that block's list, and where it is from the grid's top left corner.
    pub(super) fn thing(&self, (kind, i): (Kind, usize)) -> Option<Place> {
        let (page, at) = self.page(kind)?;
        let place = page.places.get(i)?;
        Some(Place { at: Shape { x: at.x + place.at.x, y: at.y + place.at.y - page.roll.to(), ..place.at }, ..*place })
    }

    /// The one chosen.
    pub(super) fn picked(&self) -> Option<Place> {
        self.thing(self.chosen?)
    }

    pub(super) fn pick(&mut self, to: Option<(Kind, usize)>) -> Result<()> {
        self.chosen = to;
        self.pages().try_for_each(|(kind, page, ..)| {
            let to = to.filter(|t| t.0 == kind).map(|t| t.1);
            if page.chosen == to { Ok(()) } else { page.choose(to) }
        })
    }

    /// What is at that point of the grid's view.
    fn under(&self, x: f32, y: f32) -> Option<Hit> {
        let y = y + self.roll.to();
        let tile = self.tiles.iter().rev().find(|t| within(t.at, x, y))?;
        let (x, y) = (x - tile.at.x, y - tile.at.y);
        if self.edit.is_some() {
            let zone = self.zone();
            let right = x >= tile.at.w - zone;
            return Some(Hit::Found(Some(Pick::Grid(match tile.kind {
                kind if right && y < zone => Touch::Out(kind),
                kind if right && y >= tile.at.h - zone => Touch::Corner(kind),
                kind => Touch::Hold(kind),
            }))));
        }
        let inside = tile.inside.as_ref()?;
        let (x, y) = (x - inside.off.0, y - inside.off.1);
        if y < 0.0 || y >= inside.size.1 {
            return None;
        }
        let y = y + inside.roll().to();
        match &inside.has {
            Has::List(page, _) => page.places.iter().position(|p| p.can_be_chosen() && within(p.at, x, y)).map(|i| Hit::Found(Some(Pick::Grid(Touch::Thing(tile.kind, i))))),
            Has::Home(.., spots) => home::spot_at(spots, x, y).map(|(spot, _)| Hit::Home(spot)),
            Has::Mix(_, sliders) => home::spot_at(&sliders.spots, x, y).map(|(spot, part)| Hit::Quick(spot, part)),
            Has::Lines(..) | Has::Rings(..) => None,
        }
    }

    /// Where that spot of a block is, from the grid's top left corner; and, if it was asked for as the light's place, no more of it
    /// than shows.
    fn spot(&self, spot: Spot, cut: bool) -> Option<Shape> {
        self.tiles.iter().find_map(|tile| {
            let inside = tile.inside.as_ref()?;
            let spots = match &inside.has {
                Has::Home(.., spots) => spots,
                Has::Mix(_, sliders) => &sliders.spots,
                _ => return None,
            };
            let at = spots.iter().rev().find(|s| s.1 == spot)?.0;
            let (least, most) = if cut { (0.0, inside.size.1) } else { (f32::MIN, f32::MAX) };
            let top = at.y - inside.roll().to();
            let (y, foot) = (top.max(least), (top + at.h).min(most));
            Some(Shape { x: tile.at.x + inside.off.0 + at.x, y: tile.at.y + inside.off.1 + y, h: foot - y, ..at })
        })
    }

    /// The light goes there, or out.
    fn shine(&mut self, to: Option<Shape>) -> Result<()> {
        if to == self.lit {
            return Ok(());
        }
        if let Some(at) = to {
            if self.lit.is_some() { self.light.go(at)? } else { self.light.put(at)? }
        }
        if to.is_some() != self.lit.is_some() {
            self.light.fade(if to.is_some() { 1.0 } else { 0.0 })?;
        }
        self.lit = to;
        Ok(())
    }

    /// The pointer is on that, of the blocks.
    fn point(&mut self, hit: Option<Hit>) -> Result<()> {
        if let Some(Hit::Found(Some(Pick::Grid(Touch::Thing(kind, i))))) = hit {
            self.pick(Some((kind, i)))?;
        }
        let at = match hit {
            // (A line that is held shows by itself that it follows the pointer.)
            Some(Hit::Home(Spot::Seek | Spot::Answer(_)) | Hit::Quick(Spot::App(_), _)) => None,
            Some(Hit::Home(spot) | Hit::Quick(spot, _)) => self.spot(spot, true),
            Some(Hit::Found(Some(Pick::Grid(touch @ (Touch::Out(kind) | Touch::Corner(kind)))))) => self.tiles.iter().find(|t| t.kind == kind).map(|t| {
                let side = self.zone();
                Shape { x: t.at.x + t.at.w - side, y: if matches!(touch, Touch::Out(_)) { t.at.y } else { t.at.y + t.at.h - side }, w: side, h: side, r: self.round }
            }),
            _ => None,
        };
        self.shine(at)
    }

    /// Every block goes to its place. `dropped`: that one was elsewhere, in the hand. One in the hand stays there.
    fn settle(&mut self, dropped: Option<Kind>) -> Result<()> {
        let held = self.edit.as_ref().and_then(|e| e.hand.as_ref()).filter(|h| h.moves && !h.corner).map(|h| h.kind);
        for i in 0..self.tiles.len() {
            let Some(at) = self.laid.iter().find(|b| b.kind == self.tiles[i].kind).map(|b| self.place(b)) else { continue };
            let tile = &mut self.tiles[i];
            if held == Some(tile.kind) || at == tile.at && dropped != Some(tile.kind) {
                continue;
            }
            let was = std::mem::replace(&mut tile.at, at);
            tile.frame.slide(at.x, at.y)?;
            if (was.w, was.h) != (at.w, at.h) {
                tile.ground.go(Shape { x: 0.0, y: 0.0, ..at })?;
                if let Some([cross, grip]) = &tile.marks {
                    let side = cross.size().0 as f32;
                    cross.slide(at.w - side - (self.apart * IN / APART).round(), (self.apart * IN / APART).round())?;
                    grip.slide(at.w - grip.size().0 as f32, at.h - grip.size().1 as f32)?;
                }
            }
        }
        self.shine(None)?;
        let focus = self.edit.as_ref().and_then(|e| e.focus);
        self.focus(focus)
    }

    /// The ring goes around that one, or out.
    fn focus(&mut self, to: Option<Kind>) -> Result<()> {
        let at = self.laid.iter().find(|b| Some(b.kind) == to).map(|b| self.place(b));
        let Some(edit) = &mut self.edit else { return Ok(()) };
        let was = std::mem::replace(&mut edit.focus, at.and(to));
        if let Some(at) = at.filter(|at| *at != edit.ring.to() || was.is_none()) {
            if was.is_some() { edit.ring.go(at)? } else { edit.ring.put(at)? }
        }
        if was.is_some() != edit.focus.is_some() { edit.ring.fade(if at.is_some() { 1.0 } else { 0.0 }) } else { Ok(()) }
    }
}

impl Open {
    /// Its blocks, while they are what it shows.
    pub(in crate::bar) fn grid(&self) -> Option<&Grid> {
        self.grid.as_ref().filter(|_| self.page.list == List::Blocks)
    }

    /// From the glass's top left corner to the grid's.
    fn corner(&self, glass: Shape) -> (f32, f32) {
        (glass.x + self.edge, glass.y + self.top)
    }

    pub(super) fn arranging(&self) -> bool {
        self.grid.as_ref().is_some_and(Grid::editing)
    }

    /// Whether a side of it is in the hand.
    pub(super) fn held(&self) -> bool {
        self.grid.as_ref().is_some_and(|grid| grid.held().is_some())
    }

    /// The field is there to be written in; or what the edition has in its place is.
    fn search(&self, on: bool) -> Result<()> {
        let seen = if on { 1.0 } else { 0.0 };
        self.ground.fade(seen)?;
        self.sign.fade(seen)?;
        self.line.surface.fade(seen)
    }

    /// The grips are at the sides of the glass, which is so big now; and what is over the blocks at its top.
    pub(super) fn grips(&mut self, (w, h): (f32, f32), swing: Swing) -> Result<()> {
        let (held, x, y) = (self.held(), self.edge / 2.0, self.top + (self.room.high / 2.0).round() - h);
        let Some(Grid { edit: Some(edit), scale, .. }) = &self.grid else { return Ok(()) };
        edit.head.go(self.edge, h - self.edge, swing)?;
        self.doors.iter_mut().filter(|d| d.1 == Pick::Grid(Touch::Back)).for_each(|d| d.0.y = self.edge - h);
        for (grip, (side, x)) in edit.grips.iter().zip([(0.0, x), (w, -x)]) {
            if held { grip.piece.hold(side, 0.0)? } else { grip.piece.go(side, 0.0, swing)? }
            grip.plate.go_as(grip.around((x, y), *scale), swing)?;
            grip.show()?;
        }
        Ok(())
    }

    /// The pointer is on that side, or on none.
    fn side(&mut self, on: Option<bool>) -> Result<()> {
        let Some(Grid { edit: Some(edit), scale, .. }) = &mut self.grid else { return Ok(()) };
        aside(on.is_some());
        for (grip, right) in edit.grips.iter_mut().zip([false, true]) {
            if std::mem::replace(&mut grip.hot, on == Some(right)) != grip.hot {
                let at = grip.plate.to();
                grip.plate.go(grip.around((at.x + at.w / 2.0, at.y + at.h / 2.0), *scale))?;
                grip.show()?;
            }
        }
        Ok(())
    }

    /// What is at that point, with the glass at `at`: in the blocks, or in the menu around them.
    pub fn over(&self, at: Shape, x: f32, y: f32) -> Option<Hit> {
        let Some(grid) = self.grid() else { return self.pick(at, x, y).map(|pick| Hit::Found(Some(pick))) };
        let within = |s: &Shape| within(*s, x - at.x, y - at.y - at.h);
        // (The name under a block to add is part of it, though the light is only on its box.)
        let named = |s: &Shape, pick: &Pick| if matches!(pick, Pick::Grid(Touch::Add(_))) { Shape { h: s.h + (NAMED - BOX) * grid.scale, ..*s } } else { *s };
        if let Some((_, pick)) = self.doors.iter().find(|(s, pick)| within(&named(s, pick))) {
            return Some(Hit::Found(Some(*pick)));
        }
        let (left, top) = self.corner(at);
        if y < top || y >= top + self.room.high {
            return None;
        }
        if let Some(edit) = &grid.edit {
            let on = [x >= at.x && x < left, x >= at.x + at.w - self.edge && x < at.x + at.w];
            if let Some(n) = (0..2).find(|&n| on[n] && edit.grips[n].shows) {
                return Some(Hit::Found(Some(Pick::Grid(Touch::Side(n == 1)))));
            }
        }
        grid.under(x - left, y - top)
    }

    /// The box to write in of that notification, or of what there is to do, in a block.
    pub(in crate::bar) fn answer(&mut self, id: u32) -> Option<&mut reply::Answer> {
        self.grid.as_mut()?.tiles.iter_mut().find_map(|t| match &mut t.inside {
            Some(Inside { has: Has::Home(_, pieces, _), .. }) => pieces.answer(id),
            _ => None,
        })
    }

    /// The pieces what is playing is told on, in its block.
    pub(in crate::bar) fn songs(&mut self) -> Option<&mut home::Pieces> {
        self.grid.as_mut()?.tiles.iter_mut().find_map(|t| match &mut t.inside {
            Some(Inside { has: Has::Home(_, pieces, _), .. }) if t.kind == Kind::Playing => Some(pieces),
            _ => None,
        })
    }

    pub(in crate::bar) fn song_timer(&self) -> usize {
        self.grid.as_ref().map_or(0, |g| g.tiles.iter().filter(|t| t.kind == Kind::Playing).map(|t| if let Some(Inside { has: Has::Home(_, p, _), .. }) = &t.inside { p.timer } else { 0 }).sum())
    }
}

impl Bar {
    /// The blocks the user arranged, if the menu shows them: not Windows' looks, nor the pill's panel opened to see the day.
    pub(super) fn blocks(&self) -> Option<Laid> {
        let plain = self.plain && self.start_in_pill();
        (!self.chosen.start_blocks.is_empty() && !plain && !self.ten_look()).then(|| self.fits(&self.chosen.start_blocks))
    }

    /// That menu with the columns there is room for, if it is not for all it has.
    fn fits(&self, menu: &Menu) -> Laid {
        let most = self.start.as_ref().and_then(|open| open.grid.as_ref()).map_or_else(|| self.cells().1, |grid| grid.most);
        menu.at(menu.columns.min(most))
    }

    /// Whether the pill's panel shows them in the place of what it says, open or about to be.
    pub(in crate::bar) fn in_blocks(&self) -> bool {
        self.start_in_pill() && self.start.as_ref().map_or_else(|| self.blocks().is_some(), |open| open.grid.is_some())
    }

    /// Whether that block is on the screen.
    pub(in crate::bar) fn has_block(&self, kind: Kind) -> bool {
        self.start.as_ref().and_then(|open| open.grid.as_ref()).is_some_and(|grid| grid.has(kind))
    }

    /// Whether the blocks are being arranged.
    pub(super) fn arranging_blocks(&self) -> bool {
        self.start.as_ref().is_some_and(Open::arranging)
    }

    /// What the menu gathers its apps by, with those blocks or as it comes: the settings, and how many of the most used go.
    pub(super) fn gathered(&self, blocks: Option<&[Block]>) -> (Settings, usize) {
        let mut chosen = self.chosen.clone();
        let Some(blocks) = blocks else { return (chosen, if self.start_in_pill() { FEW } else { COLUMNS }) };
        let used = blocks.iter().find(|b| b.kind == Kind::Used);
        (chosen.start_pins, chosen.start_used) = (blocks.iter().any(|b| b.kind == Kind::Pins), used.is_some());
        let most = used.map_or(0, |b| {
            let at = placed(b, CELLS, APART, 0.0);
            let fits = |room: f32, one: f32| (room / one).floor().max(1.0) as usize;
            let (x, y) = air(Kind::Used);
            fits(at.w - 2.0 * x, CELL.0) * fits(at.h - 2.0 * y - LABEL, CELL.1)
        });
        (chosen, most)
    }

    /// How big the grid's cells are, for the columns it comes with to go across this screen; and how many it has room for.
    pub(super) fn cells(&self) -> ((f32, f32), i32) {
        let pill = self.start_in_pill();
        let edge = if pill { self.home_wide().1 } else { self.px(EDGE) };
        let bar = if self.stands() { self.floor().min(self.px(80.0)).max(0.0) } else { 0.0 };
        let room = self.screen.size().0 - 2.0 * (edge + self.px(AIR)) - bar + self.px(APART);
        let wide = self.px(CELLS.0).min((room / blocks::COLUMNS as f32).floor()).max(1.0);
        // (The pill is in a row with the rest, which stay on the screen; unless it goes to the middle, over them.)
        let beside = if pill && self.is_row() && !self.centred() { self.beside_pill() } else { 0.0 };
        ((wide, self.px(CELLS.1)), (((room - beside) / wide) as i32).clamp(blocks::COLUMNS, blocks::MOST))
    }

    /// How much of the row the rest takes, all of it closed, with the air between one and another.
    fn beside_pill(&self) -> f32 {
        let widgets = Widget::ALL.iter().filter(|(widget, _)| self.has(widget.part())).map(|(widget, _)| self.widget_wide(*widget) + 2.0 * self.ends());
        let apps = self.px(self.first()) + self.step() * self.shown.len() as f32 + self.px(self.last());
        let clock = if self.joined() { None } else { Some(self.clock_long()) };
        widgets.chain([apps, self.status_long()]).chain(clock).map(|w| w + self.gap()).sum()
    }

    /// How wide so many columns are.
    fn wide(&self, columns: i32) -> f32 {
        self.cells().0.0 * columns as f32 - self.px(APART)
    }

    /// Where the glass of a menu that goes there is: there, or in the pill's place in its row.
    fn on_screen(&mut self, at: Shape) -> Shape {
        if !self.start_in_pill() {
            return at;
        }
        let was = std::mem::replace(&mut self.home.size, (at.w, at.h));
        let at = self.panel_at(Panel::Home);
        self.home.size = was;
        at
    }

    /// Which sides of the menu go out as it has more columns: the left, and the right.
    fn sides(&mut self, columns: i32, most: i32, high: f32) -> [bool; 2] {
        let mut at = |columns| {
            let at = self.grid_frame(columns, high, 0.0, List::Blocks, None).at;
            self.on_screen(at)
        };
        let (one, other) = (at(columns), at(if columns < most { columns + 1 } else { columns - 1 }));
        [one.x - other.x, one.x + one.w - other.x - other.w].map(|by| by.abs() > 1.0)
    }

    /// How wide what is in the menu is with that side of it there, or as near as it can be.
    fn wide_to(&mut self, right: bool, x: f32, (most, high): (i32, f32)) -> f32 {
        let (mut least, mut wide) = (self.wide(blocks::LEAST), self.wide(most));
        // (It is not said how a menu goes about its place at the ends of the screen, or in a row: it is looked for.)
        while wide - least > 1.0 {
            let half = ((least + wide) / 2.0).floor();
            let at = self.grid_frame(most, high, 0.0, List::Blocks, Some(half)).at;
            let at = self.on_screen(at);
            if if right { at.x + at.w >= x } else { at.x <= x } { wide = half } else { least = half }
        }
        wide
    }

    /// Where the menu goes with a grid of so many columns and so high, a shelf that takes so much, and that list in it. As
    /// [`start_frame`](Self::start_frame), which is for the menu as it comes. `held`: what is in it is that wide, with a side in the
    /// hand.
    fn grid_frame(&self, columns: i32, high: f32, shelf: f32, list: List, held: Option<f32>) -> Frame {
        let own = !self.start_in_pill();
        let (Frame { edge, top, room, .. }, wide, air) = (self.start_frame(), self.wide(columns), self.px(AIR));
        let foot = if own || self.centred() { self.floor() } else { let pill = self.screen.lay(self.panel_at(Panel::Home)); pill.y + pill.h - self.sunk() };
        let under = air + shelf + self.px(FOOT);
        let most = (if self.stands() { self.screen.size().1 - air } else { foot } - air - top - under).max(2.0 * room.row);
        let shows = match list {
            List::Blocks => high.max(2.0 * room.row).min(most),
            _ => room.high.min(most),
        };
        // (As many pins across as the menu as it comes has, in the columns it comes with.)
        let across = columns as usize * COLUMNS / blocks::COLUMNS as usize;
        let room = Room { wide, columns: across, cell: ((wide / across as f32).floor(), room.cell.1), high: shows.floor(), ..room };
        let tile = self.run(self.start_tile());
        let middle = if self.chosen.start_place == StartPlace::Middle { self.screen.long() / 2.0 } else { tile.0 + tile.1 / 2.0 };
        let size = (held.unwrap_or(wide) + 2.0 * edge, top + room.high + under);
        Frame { edge, top, room, at: Shape { r: self.round(28.0), ..self.on_foot(foot, middle, size, air) } }
    }

    /// The frame of a menu that opens with those blocks.
    pub(super) fn frame_of(&self, laid: &Laid) -> Frame {
        self.grid_frame(laid.columns, blocks::rows(laid) as f32 * self.px(CELLS.1) - self.px(APART), 0.0, List::Blocks, None)
    }

    /// The glass takes the size of what the menu shows now, with `list` in it. (In the pill, whoever lays the bar moves it.)
    pub(super) fn reframe(&mut self, open: &mut Open, list: List) -> Result<()> {
        let Some(grid) = &mut open.grid else { return Ok(()) };
        let (columns, most, held) = (grid.laid.columns, grid.most, grid.held());
        let frame = self.grid_frame(columns, grid.high(), grid.shelf(), list, held);
        if let Some(edit) = grid.edit.as_mut().filter(|_| held.is_none()) {
            let shows = self.sides(columns, most, frame.room.high);
            edit.grips.iter_mut().zip(shows).for_each(|(grip, shows)| grip.shows = shows);
        }
        let grid = &*grid;
        if frame.room.high != open.room.high {
            open.view.cut((open.full - frame.room.high).max(0.0), CUT)?;
        }
        let most = (grid.high() - frame.room.high).max(0.0);
        if list == List::Blocks && grid.roll.to() > most {
            grid.roll.go(most)?;
        }
        open.room = frame.room;
        if list == List::Blocks {
            open.view.fades(&grid.roll, grid.high(), frame.room.high, self.px(super::start::SOFT))?;
        }
        let line = (frame.room.wide - self.px(NAME) - self.px(PAD)) as u32;
        if held.is_none() && open.line.surface.size().0 != line {
            open.line.surface.resize(line, self.px(FIELD) as u32)?;
            self.write(open)?;
        }
        if frame.at != std::mem::replace(&mut open.at, frame.at) || open.arranging() {
            let size = (frame.at.w, frame.at.h);
            let Some(glass) = &open.glass else {
                self.home.size = size;
                return Ok(());
            };
            if held.is_some() { glass.follow(frame.at)? } else { glass.go(frame.at)? }
            let swing = glass.swing();
            self.ride(open, size, swing)?;
        }
        Ok(())
    }

    /// The menu is back in its place, of the size it was told, and the bar goes with it.
    fn lay_menu(&mut self, open: Open) -> Result<()> {
        let pill = open.glass.is_none();
        self.start = Some(open);
        self.lay()?;
        if pill { self.start_rides() } else { Ok(()) }
    }

    /// A grid with those blocks, on that view, and nothing said in them yet.
    pub(super) fn grid(&self, painter: &Painter, view: &View, laid: Laid) -> Result<Grid> {
        let light = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, Color { A: 22, ..WHITE })?.hidden()?;
        let roll = view.roll()?;
        roll.hold(light.visual())?;
        let (cells, most) = self.cells();
        let mut grid = Grid { most: most.max(laid.columns), laid, tiles: Vec::new(), edit: None, chosen: None, heard: None, light, lit: None, cells, apart: self.px(APART), round: self.round(CORNER), scale: self.screen.scale, roll };
        for block in grid.laid.blocks.clone() {
            self.add_tile(painter, &mut grid, block, false)?;
        }
        Ok(grid)
    }

    fn add_tile(&self, painter: &Painter, grid: &mut Grid, block: Block, seen: bool) -> Result<()> {
        let at = grid.place(&block);
        let (frame, ground) = (Surface::new(painter, 1, 1)?, Plate::new(painter, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?);
        frame.visual().Children()?.InsertAtTop(ground.visual())?;
        frame.place(at.x, at.y)?;
        grid.roll.hold(frame.visual())?;
        if seen {
            frame.enter_after(60, 0.0, self.px(10.0))?;
        }
        let mut tile = Tile { kind: block.kind, at, inside: None, marks: None, ground, glow: None, frame };
        if grid.edit.is_some() {
            self.mark_tile(painter, grid, &mut tile)?;
        }
        grid.tiles.push(tile);
        grid.on_top()
    }

    /// The cross and the grip of a block come.
    fn mark_tile(&self, painter: &Painter, grid: &Grid, tile: &mut Tile) -> Result<()> {
        let (px, soft) = (|v: f32| self.px(v), self.soft());
        let cross = Surface::new(painter, px(CROSS) as u32, px(CROSS) as u32)?;
        cross.paint(|dc| {
            // (As that of a tile of the quick settings.)
            fill(dc, Shape { x: 0.0, y: 0.0, w: px(CROSS), h: px(CROSS), r: px(CROSS / 2.0) * soft }, Color { A: 235, ..WHITE })?;
            let sign = self.quick.cross();
            let (w, h) = sign.measure("\u{E711}")?;
            sign.draw(dc, "\u{E711}", ((px(CROSS) - w) / 2.0).round(), ((px(CROSS) - h) / 2.0).round(), f32::MAX)
        })?;
        let (grip, side) = (Surface::new(painter, px(CROSS) as u32, px(CROSS) as u32)?, px(CROSS));
        grip.paint(|dc| {
            let tint = Color { A: 200, ..WHITE };
            if !self.flat() {
                return lumbak_compose::logo(dc, ROUNDS, (0.0, 0.0), px(24.0), tint);
            }
            let (thick, long, off) = (px(3.0), px(11.0), px(IN));
            fill(dc, Shape { x: side - off - long, y: side - off - thick, w: long, h: thick, r: 0.0 }, tint)?;
            fill(dc, Shape { x: side - off - thick, y: side - off - long, w: thick, h: long - thick, r: 0.0 }, tint)
        })?;
        cross.place(tile.at.w - px(CROSS) - (grid.apart * IN / APART).round(), (grid.apart * IN / APART).round())?;
        grip.place(tile.at.w - side, tile.at.h - side)?;
        for mark in [&cross, &grip] {
            tile.frame.visual().Children()?.InsertAtTop(mark.visual())?;
            mark.enter_after(80, 0.0, 0.0)?;
        }
        tile.marks = Some([cross, grip]);
        Ok(())
    }

    /// Every block has what it says, as big as it is now: made for those that have none or are of another size, which only comes
    /// when they are told. Asked at the end of each turn of the loop, and as the menu opens.
    pub(super) fn furnish(&mut self, painter: &Painter, start: &mut Start, open: &mut Open) -> Result<()> {
        let Some(mut grid) = open.grid.take() else { return Ok(()) };
        let furnished = self.furnish_grid(painter, start, &mut grid);
        open.grid = Some(grid);
        furnished
    }

    fn furnish_grid(&mut self, painter: &Painter, start: &mut Start, grid: &mut Grid) -> Result<()> {
        let lacks = |grid: &Grid, tile: &Tile| tile.inside.as_ref().is_none_or(|i| i.size != grid.inner(tile).1);
        if !grid.tiles.iter().any(|t| lacks(grid, t)) {
            return Ok(());
        }
        if grid.tiles.iter().any(|t| lacks(grid, t) && matches!(t.kind, Kind::Used | Kind::Pins)) {
            // (How many of the most used there are goes with the block's size, and whether the pins are among them.)
            let (chosen, most) = self.gathered(Some(&grid.laid));
            let anew = start.gather(&start.buttons(), &chosen, most);
            grid.pages().for_each(|(_, page, ..)| start.follow(&mut page.things));
            if anew {
                self.fill_grid(painter, start, grid, false)?;
            }
        }
        for i in 0..grid.tiles.len() {
            if !lacks(grid, &grid.tiles[i]) {
                continue;
            }
            let (kind, (off, size)) = (grid.tiles[i].kind, grid.inner(&grid.tiles[i]));
            let view = View::new(painter, size.0.max(1.0), size.1.max(1.0))?;
            view.place(off.0, off.1)?;
            let (mut long, mut told) = (0.0, false);
            let has = match kind {
                Kind::Pins | Kind::Apps | Kind::Used | Kind::Places | Kind::Files => {
                    if matches!(kind, Kind::Places | Kind::Files) && grid.tiles[i].inside.is_none() {
                        start.near.recall(kind, start.tell[0]); // (it has just come, as the menu opened or later)
                    }
                    let columns = (size.0 / self.px(CELL.0)).floor().max(1.0);
                    let room = Room { wide: size.0, columns: columns as usize, cell: ((size.0 / columns).floor(), self.px(CELL.1)), row: self.px(ROW), label: self.px(LABEL), round: self.round(ROUND), high: size.1 };
                    let mut page = page(painter, &view, List::Blocks, &room)?;
                    (page.places, page.long) = listed(kind, &room, start);
                    (long, told) = (page.long, true);
                    self.stock_in(painter, start, &mut page, room.high, 0.0, false)?;
                    Has::List(page, room)
                }
                Kind::Mixer => {
                    grid.heard = None;
                    let (roll, sliders) = (view.roll()?, quick::Sliders::new(painter, size.0)?);
                    roll.hold(sliders.stand.visual())?;
                    arrive(sliders.stand.visual())?;
                    Has::Mix(roll, sliders)
                }
                Kind::Space | Kind::Devices => {
                    let (roll, rings) = (view.roll()?, rings::Gauges::new(painter, size.0)?);
                    roll.hold(rings.stand.visual())?;
                    arrive(rings.stand.visual())?;
                    Has::Rings(roll, rings)
                }
                Kind::Load | Kind::Ai => {
                    let (roll, lines) = (view.roll()?, widget::Lines::new(painter, size.0)?);
                    roll.hold(lines.stand.visual())?;
                    arrive(lines.stand.visual())?;
                    Has::Lines(roll, lines)
                }
                Kind::Date | Kind::Calendar | Kind::Playing | Kind::Timer | Kind::Notes | Kind::Week | Kind::Todo => {
                    let (roll, pieces) = (view.roll()?, home::Pieces::new(painter, self.screen.scale)?);
                    roll.hold(pieces.stand.visual())?;
                    arrive(pieces.stand.visual())?;
                    Has::Home(roll, pieces, Vec::new())
                }
            };
            let tile = &mut grid.tiles[i];
            tile.frame.visual().Children()?.InsertAbove(view.visual(), tile.ground.visual())?;
            let new = Inside { has, off, size, long, told, view };
            new.fades()?;
            if let Some(old) = tile.inside.replace(new) {
                leave(old.view.visual())?;
                self.bin(old);
                let new = tile.inside.as_ref().map(|i| i.view.visual());
                new.map_or(Ok(()), arrive)?;
            }
        }
        // (The one chosen may be in another place.)
        let chosen = grid.chosen.filter(|c| grid.thing(*c).is_some_and(|p| p.can_be_chosen()));
        grid.pick(chosen)
    }

    /// The pins, or the apps there are, are others: each list goes by them. `anew`: nothing in them is what it was.
    pub(super) fn fill_grid(&mut self, painter: &Painter, start: &mut Start, grid: &mut Grid, anew: bool) -> Result<()> {
        grid.pick(None)?;
        let mut gone = Vec::new();
        for (kind, page, room, long) in grid.pages() {
            (page.places, page.long) = listed(kind, room, start);
            *long = page.long;
            let old = if anew { std::mem::take(&mut page.things).into_iter().map(|t| t.face.leave().map(|_| t)).collect::<Result<Vec<_>>>()? } else { self.start_settle(&page.places, &mut page.things)? };
            gone.extend(old);
            let was = page.roll.to();
            page.roll.go(was.min((page.long - room.high).max(0.0)))?;
            self.stock_in(painter, start, page, room.high, was, true)?;
        }
        gone.into_iter().for_each(|thing| self.bin(thing));
        grid.tiles.iter().filter_map(|tile| tile.inside.as_ref()).try_for_each(Inside::fades)
    }

    /// The menu is made again on the glass it is in, one through the other: with those blocks, or as it comes.
    pub(super) fn regrid(&mut self, painter: &Painter, start: &mut Start, blocks: Option<Laid>) -> Result<()> {
        let Some(mut old) = self.start.take() else { return Ok(()) };
        // (An open folder's card is on what leaves.)
        start.shut();
        self.card_leaves();
        let pill = old.glass.is_none();
        let (glass, near) = (old.glass.take(), old.near.take());
        old.stand.visual().SetIsHitTestVisible(false)?;
        leave(old.stand.visual())?;
        if pill {
            // What the panel says gives them its place, or comes back; told again (`untold`), for it was not while they were there.
            if blocks.is_some() { leave(self.home.stand.visual())? } else { arrive(self.home.stand.visual())? }
            self.home.still()?;
            std::mem::take(&mut self.home.parts).into_iter().for_each(|part| self.bin(part));
            self.spots.clear();
            self.untold = blocks.is_none();
        }
        let (chosen, most) = self.gathered(blocks.as_deref());
        start.gather(&start.buttons(), &chosen, most);
        if pill && blocks.is_none() {
            self.make_room(start);
        }
        self.bin(old);
        let open = self.make(painter, start, glass, blocks)?;
        if let Some(glass) = &open.glass {
            glass.go(open.at)?;
        }
        if pill && open.grid.is_some() {
            self.home.size = (open.at.w, open.at.h);
        }
        self.lay_menu(open)?;
        self.point_start(near)
    }

    /// The pencil: the blocks can be arranged, or are as they are to be.
    pub fn blocks_edit(&mut self, painter: &Painter, start: &mut Start, on: bool) -> Result<()> {
        if on == self.arranging_blocks() || self.start.is_none() {
            return Ok(());
        }
        if !on {
            let Some(mut open) = self.start.take() else { return Ok(()) };
            let Some(edit) = open.grid.as_mut().and_then(|grid| grid.edit.take()) else { return self.lay_menu(open) };
            for tile in open.grid.iter_mut().flat_map(|grid| &mut grid.tiles) {
                for mark in tile.marks.take().into_iter().flatten() {
                    mark.leave()?;
                    self.bin(mark);
                }
            }
            edit.ring.fade(0.0)?;
            edit.ghost.fade(0.0)?;
            edit.grips.iter().try_for_each(|grip| grip.plate.show(0.0, 160))?;
            let shelf = edit.tabs.iter().map(|one| &one.0).chain(edit.dots.iter().map(|one| &one.1)).chain(&edit.none).chain(edit.cells.iter().map(|one| &one.1));
            for piece in edit.shows.card().into_iter().chain(shelf) {
                piece.surface.exit(0.0, self.px(8.0))?;
            }
            edit.head.surface.exit(-self.px(12.0), 0.0)?;
            edit.undo.iter().try_for_each(|piece| piece.surface.exit(self.px(12.0), 0.0))?;
            open.search(true)?;
            edit.hint.iter().try_for_each(|(_, piece)| piece.surface.leave())?;
            aside(false);
            open.doors.retain(|d| !on_shelf(d.1));
            let as_it_comes = edit.menu == edit.first;
            self.bin(edit);
            if as_it_comes {
                self.start = Some(open);
                return self.regrid(painter, start, None);
            }
            self.doors(&mut open)?;
            let list = open.page.list;
            self.reframe(&mut open, list)?;
            self.sign_foot(&mut open, start)?;
            return self.lay_menu(open);
        }
        self.plain = false;
        let first = self.first_blocks(start);
        let menu = if self.blocks().is_some() { self.chosen.start_blocks.clone() } else { first.clone() };
        if self.start.as_ref().is_some_and(|open| open.grid.is_none()) {
            self.regrid(painter, start, Some(self.fits(&menu)))?;
        }
        let Some(mut open) = self.start.take() else { return Ok(()) };
        // (From what was found, or from all the apps, to the blocks.)
        if open.field.clear() | std::mem::take(&mut open.all) {
            self.write(&open)?;
            self.fill(painter, start, &mut open, false)?;
        }
        if let Some(mut grid) = open.grid.take() {
            let nowhere = Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: grid.round };
            let (ring, ghost) = (Plate::new(painter, nowhere, Color { A: 0, ..WHITE })?.hidden()?, Plate::new(painter, nowhere, Color { A: 28, ..WHITE })?.hidden()?);
            ring.edge(self.px(2.0), self.accent(false))?;
            grid.roll.hold(ring.visual())?;
            grid.roll.visual().Children()?.InsertAtBottom(ghost.visual())?;
            grid.pick(None)?;
            for i in 0..grid.tiles.len() {
                let mut tile = grid.tiles.swap_remove(i);
                self.mark_tile(painter, &grid, &mut tile)?;
                grid.tiles.push(tile);
                let last = grid.tiles.len() - 1;
                grid.tiles.swap(i, last);
            }
            let grip = || -> Result<Grip> {
                let plate = Plate::new(painter, nowhere, WHITE)?.hidden()?;
                let piece = open.stand.piece(1, 1)?;
                piece.surface.visual().Children()?.InsertAtTop(plate.visual())?;
                Ok(Grip { piece, plate, shows: false, hot: false })
            };
            let grips = [grip()?, grip()?];
            for (grip, (side, x)) in grips.iter().zip([(0.0, open.edge / 2.0), (open.at.w, -open.edge / 2.0)]) {
                grip.piece.put(side, 0.0)?;
                grip.plate.put(grip.around((x, open.top + (open.room.high / 2.0).round() - open.at.h), grid.scale))?;
            }
            open.search(false)?;
            let head = open.stand.piece(self.px(260.0) as u32, self.px(FIELD) as u32)?;
            head.surface.paint(|dc| {
                let (mut x, high) = (0.0, self.px(FIELD));
                for (pen, what, wide) in [(&self.glyph, "\u{E72B}", self.px(FIELD)), (&self.glyph, "\u{E70F}", self.px(34.0)), (&self.title, crate::say("Edit the menu", "Editar el menú"), f32::MAX)] {
                    let (w, h) = pen.measure(what)?;
                    pen.draw(dc, what, x + if wide < f32::MAX { ((wide - w) / 2.0).round() } else { self.px(4.0) }, ((high - h) / 2.0).round(), f32::MAX)?;
                    x += wide;
                }
                Ok(())
            })?;
            head.put(open.edge, open.at.h - open.edge)?;
            head.surface.enter_after(60, -self.px(12.0), 0.0)?;
            // (What was done the last time can be undone still.)
            let steps = Some(std::mem::take(&mut self.steps)).filter(|steps| steps.last() == Some(&menu)).unwrap_or_else(|| vec![menu.clone()]);
            grid.edit = Some(Edit { steps, menu, first, focus: None, ring, ghost, hand: None, side: None, grips, head, tabs: None, cells: Vec::new(), none: None, page: 0, dots: None, way: 0.0, undo: None, shows: Carousel::default(), all: Vec::new(), at: 0, painted: None, turned: 0.0, tried: false, hint: None, shelf: 0.0, templates: false });
            open.grid = Some(grid);
        }
        self.sign_foot(&mut open, start)?;
        self.doors(&mut open)?;
        self.shelve(Some(painter), &mut open)?;
        self.reframe(&mut open, List::Blocks)?;
        self.lay_menu(open)
    }

    /// The menu as it comes, in blocks.
    fn first_blocks(&self, start: &Start) -> Menu {
        let lines = if self.chosen.start_pins { start.pinned.div_ceil(COLUMNS) } else { 0 };
        Menu::of(blocks::first(self.start_in_pill(), lines, self.chosen.start_used), blocks::COLUMNS)
    }

    /// The shelf has the blocks there are to add, a row of them in pages, those that stay each in its place; or the ready-made
    /// arrangements, with the one there is in the middle. Over it, the two words for that. (`painter`: for what wasn't there.)
    fn shelve(&mut self, painter: Option<&Painter>, open: &mut Open) -> Result<()> {
        let (edge, scale) = (open.edge, self.screen.scale);
        let Some(grid) = &mut open.grid else { return Ok(()) };
        let (wide, held) = (self.wide(grid.laid.columns), grid.held().is_some());
        let Some(mut edit) = grid.edit.take() else { return Ok(()) };
        let mut gone: Vec<Box<dyn std::any::Any>> = Vec::new();
        let swing = open.glass.as_ref().unwrap_or(self.glass_of(Panel::Home)).swing();
        let place = |piece: &Piece, x: f32, up: f32| if held { piece.hold(x, up) } else { piece.go(x, up, swing) };
        open.doors.retain(|d| !on_shelf(d.1));
        // (They come before the foot's, for Tab as for the eye.)
        let mut doors = vec![(Shape { x: edge, y: edge - open.at.h, w: self.px(FIELD), h: self.px(FIELD), r: open.room.round }, Pick::Grid(Touch::Back))];

        let say = crate::say::<&'static str>;
        let (way, top) = (self.px(28.0) * std::mem::take(&mut edit.way), self.px(TABS + UNDER));
        edit.shelf = self.px(OVER + REST) + top + self.px(if edit.templates { SHELF.high } else { NAMED });
        let over = self.px(FOOT) + edit.shelf - self.px(OVER);
        let top = over - top;

        // The two words: as wide as the longest needs, on one ground, with the light under the one there is.
        let two = [(false, "\u{E710}", say("Add", "Añadir")), (true, "\u{ECA5}", say("Templates", "Plantillas"))];
        let (sign, air, high) = (self.px(24.0), self.px(ASIDES), self.px(TABS));
        let word = two.iter().try_fold(0.0f32, |w, one| self.dim.measure(one.2).map(|size| w.max(size.0)))?.ceil() + sign + 2.0 * air;
        let tab = |on: bool| Shape { x: if on { word } else { 0.0 }, y: 0.0, w: word, h: high, r: self.round(TABS / 2.0) };
        let lit = |on: bool| { let (at, by) = (tab(on), self.px(3.0)); Shape { x: at.x + by, y: by, w: at.w - 2.0 * by, h: at.h - 2.0 * by, r: (at.r - by).max(0.0) } };
        match (&edit.tabs, painter) {
            (Some((tabs, light)), _) => {
                place(tabs, edge, over)?;
                light.go(lit(edit.templates))?;
            }
            (None, Some(painter)) => {
                let tabs = open.stand.piece(2 * word as u32, high as u32)?;
                let pen = self.dim.tinted(WHITE);
                tabs.surface.paint(|dc| {
                    fill(dc, Shape { w: 2.0 * word, ..tab(false) }, RAISED)?;
                    two.iter().try_for_each(|(on, glyph, name)| {
                        let (at, (gw, gh), (_, nh)) = (tab(*on), self.glyph.measure(glyph)?, pen.measure(name)?);
                        self.glyph.draw(dc, glyph, at.x + air + ((self.px(16.0) - gw) / 2.0).round(), ((high - gh) / 2.0).round(), f32::MAX)?;
                        pen.draw(dc, name, at.x + air + sign, ((high - nh) / 2.0).round(), f32::MAX).map(|_| ())
                    })
                })?;
                let light = Plate::new(painter, lit(edit.templates), Color { A: 38, ..WHITE })?;
                tabs.surface.visual().Children()?.InsertAtBottom(light.visual())?;
                tabs.put(edge, over)?;
                tabs.surface.enter_after(140, 0.0, self.px(8.0))?;
                edit.tabs = Some((tabs, light));
            }
            _ => {}
        }
        doors.extend(two.map(|(on, ..)| (Shape { x: edge + tab(on).x, y: -over, ..tab(on) }, Pick::Grid(Touch::Templates(on)))));

        // The blocks: as many as there is room for in a row, each by the one before.
        let adds: Vec<Kind> = if edit.templates { Vec::new() } else { Kind::ALL.iter().map(|k| k.0).filter(|kind| !grid.has(*kind)).collect() };
        let (side, least) = (self.px(BOX), self.px(CELL_WIDE));
        let across = (((wide - side) / (least + self.px(NEXT))).floor() + 1.0).max(1.0);
        let (from, pages) = (least + self.px(NEXT), adds.len().div_ceil(across as usize));
        edit.page = edit.page.min(pages.saturating_sub(1));
        let (apart, dot) = (self.px(DOTS.0), self.px(DOTS.1));
        let of = |n: usize, w: f32| Shape { x: apart * n as f32 + ((apart - w) / 2.0).round(), y: ((apart - dot) / 2.0).round(), w, h: dot, r: dot / 2.0 };
        let right = |many: usize| (edge + wide - apart * many as f32, over - ((high - apart) / 2.0).round());
        if let Some(old) = edit.dots.take_if(|dots| pages < 2 || dots.0 != pages) {
            old.1.surface.leave()?;
            gone.push(Box::new(old));
        }
        match (&edit.dots, painter) {
            (Some((_, dots, light)), _) => {
                place(dots, right(pages).0, right(pages).1)?;
                light.go(of(edit.page, 2.0 * dot))?;
            }
            (None, Some(painter)) if pages > 1 => {
                let dots = open.stand.piece((apart * pages as f32) as u32, apart as u32)?;
                dots.surface.paint(|dc| (0..pages).try_for_each(|n| fill(dc, of(n, dot), Color { A: 70, ..WHITE })))?;
                let light = Plate::new(painter, of(edit.page, 2.0 * dot), Color { A: 230, ..WHITE })?;
                dots.surface.visual().Children()?.InsertAtTop(light.visual())?;
                dots.put(right(pages).0, right(pages).1)?;
                dots.surface.enter(0.0, 0.0)?;
                edit.dots = Some((pages, dots, light));
            }
            _ => {}
        }
        if pages > 1 {
            doors.extend((0..pages).map(|n| (Shape { x: right(pages).0 + apart * n as f32, y: -right(pages).1, w: apart, h: apart, r: apart / 2.0 }, Pick::Grid(Touch::Page(n)))));
        }
        let nothing = adds.is_empty() && !edit.templates;
        if let Some(old) = edit.none.take_if(|_| !nothing) {
            old.surface.exit(-way, 0.0)?;
            gone.push(Box::new(old));
        }
        if nothing {
            let what = say("Everything is in the menu", "Ya está todo en el menú");
            let (w, h) = self.dim.measure(what)?;
            let (x, up) = (edge + ((wide - w) / 2.0).round(), top - ((self.px(NAMED) - h) / 2.0).round());
            match &edit.none {
                Some(none) => place(none, x, up)?,
                None => {
                    let none = open.stand.piece(w.ceil() as u32 + 1, h.ceil() as u32)?;
                    none.surface.paint(|dc| self.dim.draw(dc, what, 0.0, 0.0, f32::MAX).map(|_| ()))?;
                    none.put(x, up)?;
                    none.surface.enter_after(120, way, 0.0)?;
                    edit.none = Some(none);
                }
            }
        }
        let (mut old, mut pen) = (std::mem::take(&mut edit.cells), None);
        let aside = ((least - side) / 2.0).round();
        for (n, kind) in adds.into_iter().skip(edit.page * across as usize).take(across as usize).enumerate() {
            let at = Shape { x: edge + (n as f32 * from).round(), y: -top, w: side, h: side, r: self.round(14.0) };
            doors.push((at, Pick::Grid(Touch::Add(kind))));
            if let Some(i) = old.iter().position(|one| one.0 == kind) {
                let one = old.swap_remove(i);
                place(&one.1, at.x - aside, top)?;
                edit.cells.push(one);
                continue;
            }
            let Some(painter) = painter else { continue };
            let sign = match &pen {
                Some(sign) => sign,
                None => pen.insert(Text::glyphs(painter, self.px(24.0), Color { A: 230, ..WHITE })?),
            };
            let (piece, (glyph, name)) = (open.stand.piece(least as u32, self.px(NAMED) as u32)?, told(kind));
            piece.surface.paint(|dc| {
                let ((gw, gh), (nw, _)) = (sign.measure(glyph)?, self.dim.measure(name)?);
                fill(dc, Shape { x: aside, y: 0.0, ..at }, RAISED)?;
                sign.draw(dc, glyph, ((least - gw) / 2.0).round(), ((side - gh) / 2.0).round(), f32::MAX)?;
                let plus = self.quick.cross().tinted(Color { A: 150, ..WHITE });
                plus.draw(dc, "\u{E710}", aside + side - self.px(17.0), self.px(7.0), f32::MAX)?;
                self.dim.draw(dc, name, ((least - nw) / 2.0).round().max(0.0), side + self.px(5.0), least).map(|_| ())
            })?;
            piece.put(at.x - aside, top)?;
            piece.surface.enter_after(if way == 0.0 { 140 } else { 60 }, way, if way == 0.0 { self.px(8.0) } else { 0.0 })?;
            edit.cells.push((kind, piece));
        }
        for one in old {
            if way == 0.0 { one.1.surface.leave()? } else { one.1.surface.exit(-way, 0.0)? }
            gone.push(Box::new(one));
        }

        // The arrangements.
        if edit.templates {
            let own = &self.chosen.start_own;
            // (Which one there is, as the settings would say it.)
            let there = match edit.menu.ready() {
                _ if edit.menu == edit.first => Touch::Style(None),
                None => Touch::Mine,
                style => Touch::Style(style),
            };
            let mine = (!own.is_empty()).then_some(Touch::Mine);
            edit.all = mine.into_iter().chain([None].into_iter().chain(Style::ALL.map(Some)).map(Touch::Style)).collect();
            edit.at = edit.all.iter().position(|one| *one == there).unwrap_or(0);
            let (first, painted) = (edit.shows.card().is_none(), Some(own.clone()));
            let key = |touch: Touch| if let Touch::Style(style) = touch { style.map_or(0, |style| 1 + style as usize) } else { usize::MAX };
            let keys: Vec<usize> = edit.all.iter().map(|one| key(*one)).collect();
            let drawn = |dc: &Context, of: usize, at: Shape| match edit.all.iter().find(|one| key(**one) == of) {
                Some(Touch::Mine) => pictures::plan(dc, &own.at(own.columns), at, scale),
                Some(Touch::Style(Some(style))) => pictures::plan(dc, &style.laid(), at, scale),
                _ => pictures::plan(dc, &edit.first.at(blocks::COLUMNS), at, scale),
            };
            let words = match edit.all[edit.at] {
                Touch::Style(style) => [styled(style), pictures::styled_about(style, false)],
                _ => [crate::say("Mine", "El mío"), pictures::styled_about(None, true)],
            };
            let told = Told { sizes: &SHELF, wide, swing: (!held).then_some(swing), all: &keys, now: edit.at, words, anew: !first && edit.painted != painted, paint: &drawn };
            let spots = self.tell_carousel(painter, &open.stand, &mut edit.shows, &told, &mut gone)?;
            edit.painted = painted;
            if let Some(card) = edit.shows.card() {
                if first {
                    card.put(edge, top)?;
                    card.surface.enter_after(60, way, 0.0)?;
                } else {
                    place(card, edge, top)?;
                }
            }
            doors.extend(spots.into_iter().filter_map(|(at, on)| {
                let touch = match on {
                    On::Turn(right) => Touch::Turn(right),
                    On::Picture(n) if n == edit.at => return None,
                    On::Picture(n) | On::Dot(n) => Touch::Look(n),
                };
                Some((Shape { x: edge + at.x, y: at.y - top, ..at }, Pick::Grid(touch)))
            }));
        } else if let Some(card) = edit.shows.card() {
            card.surface.exit(-way, 0.0)?;
            gone.push(Box::new(std::mem::take(&mut edit.shows)));
            edit.all.clear();
        }
        // To undo, beside the foot's button, while there is something to.
        let (foot, at) = open.foot.as_ref().map_or((0.0, edge + wide), |foot| (foot.surface.size().0 as f32, foot.goes_across()));
        let (what, high) = (say("Undo", "Deshacer"), self.px(DOOR));
        let long = (self.dim.measure(what)?.0 + sign + 2.0 * air).ceil();
        let (x, up) = (at - self.px(4.0) - long, ((self.px(FOOT) + high) / 2.0).round());
        if let Some(old) = edit.undo.take_if(|_| edit.steps.len() < 2) {
            old.surface.exit(self.px(12.0), 0.0)?;
            gone.push(Box::new(old));
        }
        if edit.steps.len() > 1 {
            let at = Shape { x: 0.0, y: 0.0, w: long, h: high, r: self.round(DOOR / 2.0) };
            match &edit.undo {
                Some(undo) => place(undo, x, up)?,
                None => {
                    let (undo, pen) = (open.stand.piece(long as u32, high as u32)?, self.dim.tinted(WHITE));
                    undo.surface.paint(|dc| {
                        let ((gw, gh), (_, nh)) = (self.glyph.measure("\u{E7A7}")?, pen.measure(what)?);
                        fill(dc, at, RAISED)?;
                        self.glyph.draw(dc, "\u{E7A7}", air + ((self.px(16.0) - gw) / 2.0).round(), ((high - gh) / 2.0).round(), f32::MAX)?;
                        pen.draw(dc, what, air + sign, ((high - nh) / 2.0).round(), f32::MAX).map(|_| ())
                    })?;
                    undo.put(x, up)?;
                    undo.surface.enter(self.px(12.0), 0.0)?;
                    edit.undo = Some(undo);
                }
            }
            doors.push((Shape { x, y: -up, ..at }, Pick::Grid(Touch::Undo)));
        }
        // (The light goes over what has just come.)
        let all = open.stand.visual().Children()?;
        all.Remove(open.glow.visual())?;
        all.InsertAtTop(open.glow.visual())?;
        open.doors.splice(0..0, doors);
        // How they are arranged is said beside the foot's words, in one line or in two; or not at all, if it would be cut.
        let parts = [say("Drag a block to move it", "Arrastra un bloque para moverlo"), say("or its corner to resize it", "o su esquina para cambiar su tamaño")];
        let room = wide - foot - long - 2.0 * self.px(PAD);
        let fits = |text: &str| self.dim.measure(text).map(|(w, _)| w <= room);
        let lines = match parts.join(", ") {
            all if fits(&all)? => vec![all],
            _ if fits(parts[0])? && fits(parts[1])? => parts.map(String::from).into(),
            _ => Vec::new(),
        };
        if edit.hint.as_ref().map_or(!lines.is_empty(), |hint| hint.0 != lines) {
            if let Some((_, old)) = edit.hint.take() {
                old.surface.leave()?;
                gone.push(Box::new(old));
            }
            if !lines.is_empty() {
                let sizes = lines.iter().map(|line| self.dim.measure(line)).collect::<Result<Vec<_>>>()?;
                let (w, h) = sizes.iter().fold((0.0, 0.0), |all: (f32, f32), one| (all.0.max(one.0.ceil()), all.1 + one.1.ceil()));
                let piece = open.stand.piece(w as u32, h as u32)?;
                piece.surface.paint(|dc| lines.iter().zip(&sizes).try_fold(0.0, |y, (line, size)| self.dim.draw(dc, line, 0.0, y, f32::MAX).map(|_| y + size.1.ceil())).map(|_| ()))?;
                piece.put(edge, ((self.px(FOOT) + h) / 2.0).round())?;
                piece.surface.enter(0.0, 0.0)?;
                edit.hint = Some((lines, piece));
            }
        }
        grid.edit = Some(edit);
        if !gone.is_empty() {
            self.bin(gone);
        }
        // (The light may be on one that is elsewhere now.)
        open.glow(None, false)
    }

    /// The menu is that one: what is new in it comes, what isn't there any more goes, and the rest goes to its place. It is kept.
    fn arrange_blocks(&mut self, painter: &Painter, start: &mut Start, new: Option<Menu>) -> Result<()> {
        let Some(new) = new else { return Ok(()) };
        let Some(mut open) = self.start.take_if(|open| open.arranging()) else { return Ok(()) };
        if let Some(grid) = &mut open.grid {
            grid.laid = new.at(new.columns.min(grid.most));
            if let Some(edit) = &mut grid.edit {
                edit.menu = new;
            }
            for i in (0..grid.tiles.len()).rev() {
                if grid.laid.iter().all(|b| b.kind != grid.tiles[i].kind) {
                    let tile = grid.tiles.remove(i);
                    tile.frame.exit(0.0, self.px(8.0))?;
                    self.bin(tile);
                }
            }
            grid.settle(None)?;
            for block in grid.laid.blocks.clone() {
                if !grid.has(block.kind) {
                    self.add_tile(painter, grid, block, true)?;
                }
            }
        }
        self.keep_blocks(&mut open);
        self.shelve(Some(painter), &mut open)?;
        self.reframe(&mut open, List::Blocks)?;
        self.furnish(painter, start, &mut open)?;
        let near = open.near.take();
        self.lay_menu(open)?;
        self.point_start(near)
    }

    /// What there is now is the user's, for whoever writes it down ([`Bar::arranged`]).
    fn keep_blocks(&mut self, open: &mut Open) {
        let Some(grid) = &mut open.grid else { return };
        let Some(edit) = &mut grid.edit else { return };
        if grid.laid != edit.menu.at(grid.laid.columns) {
            edit.menu.arrange(grid.laid.clone());
        }
        edit.tried = false;
        if edit.steps.last() != Some(&edit.menu) {
            edit.steps.push(edit.menu.clone());
        }
        self.steps = edit.steps.clone();
        let new = if edit.menu == edit.first { Menu::default() } else { edit.menu.clone() };
        if new != self.chosen.start_blocks {
            self.chosen.arrange(new);
            self.kept = true;
        }
    }

    /// The arrangement the user has just made, if there is one that nobody has written down.
    pub fn arranged(&mut self) -> Option<Menu> {
        std::mem::take(&mut self.kept).then(|| self.chosen.start_blocks.clone())
    }

    fn edit(&mut self) -> Option<&mut Edit> {
        self.start.as_mut()?.grid.as_mut()?.edit.as_mut()
    }

    /// The menu is that arrangement, to see how it looks: the last one that was tried so is as if it had not been.
    fn try_blocks(&mut self, painter: &Painter, start: &mut Start, new: Option<Menu>) -> Result<()> {
        let Some(edit) = self.edit() else { return Ok(()) };
        if edit.tried && edit.steps.len() > 1 {
            edit.steps.pop();
        }
        let had = edit.steps.len();
        self.arrange_blocks(painter, start, new)?;
        if let Some(edit) = self.edit() {
            edit.tried = edit.steps.len() > had;
        }
        Ok(())
    }

    /// A click on something of the blocks.
    pub(super) fn grid_pick(&mut self, painter: &Painter, start: &mut Start, touch: Touch) -> Result<Option<Ask>> {
        // (The menu with its blocks so, in the columns it has now.)
        let so = |bar: &Self, make: &dyn Fn(&Laid) -> Option<Laid>| {
            let grid = bar.start.as_ref()?.grid.as_ref()?;
            let (mut menu, laid) = (grid.edit.as_ref()?.menu.clone(), make(&grid.laid)?);
            menu.arrange(laid);
            Some(menu)
        };
        match touch {
            Touch::Thing(kind, i) => {
                let Some(open) = &mut self.start else { return Ok(None) };
                open.grid.as_mut().map_or(Ok(()), |grid| grid.pick(Some((kind, i))))?;
                return Ok(chosen(open, start));
            }
            Touch::Edit | Touch::Done | Touch::Back => self.blocks_edit(painter, start, touch == Touch::Edit)?,
            Touch::Hold(_) | Touch::Corner(_) | Touch::Side(_) => {} // (held, not clicked)
            Touch::Undo => {
                let was = self.start.as_mut().and_then(|open| open.grid.as_mut()?.edit.as_mut()).and_then(|edit| {
                    edit.steps.truncate((edit.steps.len() - 1).max(1));
                    edit.steps.last().cloned()
                });
                self.arrange_blocks(painter, start, was)?;
            }
            Touch::Out(kind) => self.arrange_blocks(painter, start, so(self, &|laid| blocks::without(laid, kind)))?,
            Touch::Turn(_) | Touch::Look(_) => {
                let Some(edit) = self.edit().filter(|edit| !edit.all.is_empty()) else { return Ok(None) };
                let many = edit.all.len();
                let to = match touch {
                    Touch::Look(n) => n.min(many - 1),
                    _ => (edit.at + if touch == Touch::Turn(true) { 1 } else { many - 1 }) % many,
                };
                let to = edit.all[to];
                return self.grid_pick(painter, start, to);
            }
            Touch::Add(kind) => self.arrange_blocks(painter, start, so(self, &|laid| blocks::with(laid, kind)))?,
            Touch::Templates(on) => {
                let Some(mut open) = self.start.take() else { return Ok(None) };
                if let Some(edit) = open.grid.as_mut().and_then(|grid| grid.edit.as_mut()).filter(|edit| edit.templates != on) {
                    (edit.templates, edit.way) = (on, if on { 1.0 } else { -1.0 });
                }
                self.shelve(Some(painter), &mut open)?;
                self.reframe(&mut open, List::Blocks)?;
                self.lay_menu(open)?;
            }
            Touch::Page(n) => {
                let Some(mut open) = self.start.take() else { return Ok(None) };
                if let Some(edit) = open.grid.as_mut().and_then(|grid| grid.edit.as_mut()).filter(|edit| edit.page != n) {
                    edit.way = if n > edit.page { 1.0 } else { -1.0 };
                    edit.page = n;
                }
                self.shelve(Some(painter), &mut open)?;
                self.start = Some(open);
            }
            Touch::Mine => self.try_blocks(painter, start, Some(self.chosen.start_own.clone()).filter(|own| !own.is_empty()))?,
            // (How wide the menu is, is part of each.)
            Touch::Style(style) => {
                let edit = self.start.as_ref().and_then(|open| open.grid.as_ref()?.edit.as_ref());
                let new = edit.map(|edit| style.map_or_else(|| edit.first.clone(), Style::menu));
                self.try_blocks(painter, start, new)?;
            }
        }
        Ok(None)
    }

    /// The menu has so many columns more, or less, as far as it can.
    pub(super) fn widen_by(&mut self, painter: &Painter, start: &mut Start, by: i32) -> Result<()> {
        let Some(Grid { edit: Some(edit), laid, most, .. }) = self.start.as_ref().and_then(|open| open.grid.as_ref()) else { return Ok(()) };
        let (mut new, columns) = (edit.menu.clone(), (laid.columns + by).clamp(blocks::LEAST, *most));
        if columns == laid.columns {
            return Ok(());
        }
        new.columns = columns;
        self.arrange_blocks(painter, start, Some(new))
    }

    /// The keys while the blocks are arranged: the arrows go from one to another, with Ctrl they move it and with Shift they size
    /// it; to the sides with both, it is the menu that is wider or narrower. Del takes it out, Ctrl+Z undoes, and Esc is done. Whether
    /// that key was for them.
    pub(super) fn grid_key(&mut self, painter: &Painter, start: &mut Start, key: usize) -> Result<bool> {
        // (Not in a test: they would be the keys of whoever is at the PC.)
        let down = |key: i32| !cfg!(test) && unsafe { GetKeyState(key) } < 0;
        let Some(open) = self.start.as_mut().filter(|open| open.arranging()) else { return Ok(false) };
        let way = match key {
            0x1B => return self.blocks_edit(painter, start, false).map(|_| true),
            0x5A if down(0x11) => return self.grid_pick(painter, start, Touch::Undo).map(|_| true),
            0x25 | 0x27 if down(0x11) && down(0x10) => return self.widen_by(painter, start, key as i32 - 0x26).map(|_| true),
            // (On a word of the shelf or of the foot the arrows to the sides, and Enter, are its own.)
            _ if open.keyed && key != 0x26 && key != 0x28 && key != 0x2E => return Ok(false),
            0x25 => blocks::Way::Left,
            0x26 => blocks::Way::Up,
            0x27 => blocks::Way::Right,
            0x28 => blocks::Way::Down,
            0x2E => blocks::Way::Up, // (Del: no way at all)
            _ => return Ok(false),
        };
        open.glow(None, false)?;
        let Some(grid) = &mut open.grid else { return Ok(false) };
        let Some(focus) = grid.edit.as_ref().and_then(|e| e.focus) else {
            let first = grid.laid.first().map(|b| b.kind);
            return grid.focus(first).map(|_| true);
        };
        let new = match key {
            0x2E => blocks::without(&grid.laid, focus),
            _ if down(0x11 /* Ctrl */) => blocks::stepped(&grid.laid, focus, way),
            _ if down(0x10 /* Shift */) => blocks::grown(&grid.laid, focus, way),
            _ => {
                let to = blocks::toward(&grid.laid, focus, way).unwrap_or(focus);
                grid.focus(Some(to))?;
                None
            }
        };
        if key == 0x2E && new.is_some() {
            grid.focus(blocks::toward(&grid.laid, focus, blocks::Way::Up).or_else(|| blocks::toward(&grid.laid, focus, blocks::Way::Down)))?;
        }
        let new = new.zip(grid.edit.as_ref().map(|edit| edit.menu.clone())).map(|(laid, mut menu)| {
            menu.arrange(laid);
            menu
        });
        self.arrange_blocks(painter, start, new)?;
        if let Some(open) = &mut self.start {
            let (high, focus) = (open.room.high, open.grid.as_ref().and_then(|g| g.edit.as_ref()?.focus));
            if let Some(grid) = &open.grid {
                reveal(grid, focus.and_then(|kind| grid.laid.iter().find(|b| b.kind == kind)).map(|b| grid.place(b)), high)?;
            }
        }
        Ok(true)
    }

    /// An arrow, with nothing typed: what is chosen to start is the next that way, in its block or in another.
    pub(super) fn grid_step(&mut self, painter: &Painter, start: &mut Start, open: &mut Open, way: Way) -> Result<()> {
        let high = open.room.high;
        let Some(grid) = &mut open.grid else { return Ok(()) };
        let all: Vec<(Kind, usize, Place)> = grid.laid.iter().filter_map(|b| Some((b.kind, grid.page(b.kind)?.0.places.len())))
            .flat_map(|(kind, n)| (0..n).map(move |i| (kind, i))).filter_map(|(kind, i)| Some((kind, i, grid.thing((kind, i))?))).filter(|p| p.2.can_be_chosen()).collect();
        let Some(to) = next(&all, grid.chosen, way) else { return Ok(()) };
        grid.pick(Some(to))?;
        for (_, page, room, _) in grid.pages().filter(|p| p.0 == to.0) {
            let (from, at) = (page.roll.to(), page.places[to.1].at);
            let first = page.places.iter().find(|p| p.can_be_chosen()).is_some_and(|p| p.at.y == at.y);
            page.roll.go(shows(at, from, room, first))?;
            self.stock_in(painter, start, page, room.high, from, true)?;
        }
        reveal(grid, grid.tiles.iter().find(|t| t.kind == to.0).map(|t| t.at), high)
    }

    /// The wheel, over the blocks: the one under it rolls if it is longer than it shows; or else all of them, if they are.
    pub(super) fn grid_wheel(&mut self, painter: &Painter, start: &mut Start, at: (f32, f32), notches: f32) -> Result<()> {
        let Some(glass) = self.start_at() else { return Ok(()) };
        // (Over the shelf, what it has turns: a whole notch at a time.)
        let shelf = self.start.as_ref().map_or(f32::MAX, |open| glass.y + open.top + open.room.high);
        if let Some(edit) = self.edit().filter(|_| at.1 >= shelf) {
            edit.turned += notches;
            if edit.turned.abs() < 1.0 {
                return Ok(());
            }
            let on = std::mem::take(&mut edit.turned) < 0.0;
            let to = if edit.templates { Touch::Turn(on) } else { Touch::Page(if on { (edit.page + 1).min(edit.dots.as_ref().map_or(0, |dots| dots.0 - 1)) } else { edit.page.saturating_sub(1) }) };
            return self.grid_pick(painter, start, to).map(|_| ());
        }
        let Some(mut open) = self.start.take() else { return Ok(()) };
        let by = (notches * 3.0 * open.room.row).round();
        let ((left, top), high) = (open.corner(glass), open.room.high);
        if let Some(grid) = &mut open.grid {
            let (x, y) = (at.0 - left, at.1 - top + grid.roll.to());
            let editing = grid.edit.is_some();
            let over = grid.tiles.iter_mut().find(|t| within(t.at, x, y) && !editing).and_then(|t| t.inside.as_mut()).filter(|i| i.long > i.size.1);
            if let Some(inside) = over {
                let was = inside.roll().to();
                inside.roll().go((was - by).min(inside.long - inside.size.1).max(0.0))?;
                if let Has::List(page, room) = &mut inside.has {
                    self.stock_in(painter, start, page, room.high, was, true)?;
                }
            } else {
                let to = (grid.roll.to() - by).min(grid.high() - high).max(0.0);
                grid.roll.go(to)?;
            }
            grid.shine(None)?;
        }
        let near = open.near.take();
        self.start = Some(open);
        self.point_start(near)
    }

    /// The pointer is there: what is under it, of the menu with its blocks, is lit.
    pub(super) fn point_grid(&mut self, glass: Shape, at: Option<(f32, f32)>) -> Result<()> {
        let Some(open) = &mut self.start else { return Ok(()) };
        let hit = at.and_then(|(x, y)| open.over(glass, x, y));
        let door = open.doors.iter().map(|d| d.1).find(|pick| hit == Some(Hit::Found(Some(*pick))));
        open.glow(door, false)?;
        open.side(if let Some(Hit::Found(Some(Pick::Grid(Touch::Side(right))))) = hit { Some(right) } else { None })?;
        open.grid.as_mut().map_or(Ok(()), |grid| grid.point(hit))
    }

    // ---- In the hand

    /// The button went down on a block, on its corner, or on a side of the menu: it is in the hand. Whether it is.
    pub(in crate::bar) fn take_block(&mut self, touch: Touch, (x, y): (f32, f32)) -> Result<bool> {
        let Some(glass) = self.start_at() else { return Ok(false) };
        let Some(open) = &mut self.start else { return Ok(false) };
        let (left, top) = open.corner(glass);
        let Some(grid) = &mut open.grid else { return Ok(false) };
        if let (Touch::Side(right), Some(edit)) = (touch, grid.edit.as_mut()) {
            edit.side = Some(Side { right, off: if right { glass.x + glass.w - x } else { glass.x - x }, wide: None });
            return Ok(true);
        }
        let (Touch::Hold(kind) | Touch::Corner(kind)) = touch else { return Ok(false) };
        let (Some(i), Some(edit)) = (grid.tiles.iter().position(|t| t.kind == kind), grid.edit.as_mut()) else { return Ok(false) };
        let (corner, tile) = (matches!(touch, Touch::Corner(_)), &grid.tiles[i]);
        let (x, y) = (x - left, y - top + grid.roll.to());
        let off = if corner { (tile.at.x + tile.at.w - x, tile.at.y + tile.at.h - y) } else { (x - tile.at.x, y - tile.at.y) };
        edit.hand = Some(Hand { kind, corner, from: (x, y), off, moves: false, was: grid.laid.clone() });
        Ok(true)
    }

    /// A side of the menu goes along with the pointer: the menu is as wide as that at once, and has the columns that fit.
    fn drag_side(&mut self, x: f32) -> Result<bool> {
        let Some(mut open) = self.start.take_if(|open| open.grid.as_ref().is_some_and(|g| g.edit.as_ref().is_some_and(|e| e.side.is_some()))) else { return Ok(false) };
        let high = open.room.high;
        if let Some(grid) = &mut open.grid
            && let Some(edit) = &mut grid.edit
            && let Some(side) = &mut edit.side
        {
            let wide = self.wide_to(side.right, x + side.off, (grid.most, high));
            side.wide = Some(wide);
            let columns = (((wide + grid.apart + self.px(GIVES)) / grid.cells.0) as i32).clamp(blocks::LEAST, grid.most);
            if columns != grid.laid.columns {
                edit.menu.columns = columns;
                grid.laid = edit.menu.at(columns);
                grid.settle(None)?;
                self.shelve(None, &mut open)?;
            }
        }
        self.reframe(&mut open, List::Blocks)?;
        self.lay_menu(open)?;
        Ok(true)
    }

    /// The pointer is there, with a block in the hand: it goes along, or is as large as that; and the rest make room for where it
    /// would go. Whether there is one.
    // ponytail: at the end of a grid that doesn't fit, it doesn't roll by itself: the wheel does. A timer if that is missed.
    pub(in crate::bar) fn drag_block(&mut self, (x, y): (f32, f32)) -> Result<bool> {
        if self.drag_side(x)? {
            return Ok(true);
        }
        let (Some(glass), far) = (self.start_at(), self.px(lumbak_core::order::TRAVEL)) else { return Ok(false) };
        let Some(open) = &mut self.start else { return Ok(false) };
        let ((left, top), room) = (open.corner(glass), (open.room.wide, open.room.high));
        let Some(grid) = &mut open.grid else { return Ok(false) };
        let (cells, apart, down) = (grid.cells, grid.apart, grid.roll.to());
        let Some(hand) = grid.edit.as_mut().and_then(|e| e.hand.as_mut()) else { return Ok(false) };
        let (x, y) = (x - left, y - top + down);
        let (kind, begins) = (hand.kind, !hand.moves);
        if begins && (x - hand.from.0).hypot(y - hand.from.1) < far {
            return Ok(true);
        }
        hand.moves = true;
        let Some(tile) = grid.tiles.iter().find(|t| t.kind == kind) else { return Ok(false) };
        let cell = |v: f32, one: f32| (v / one).round() as i32;
        let new = if hand.corner {
            blocks::sized(&hand.was, kind, (cell(x + hand.off.0 - tile.at.x + apart, cells.0), cell(y + hand.off.1 - tile.at.y + apart, cells.1)))
        } else {
            // (It stays where it can be seen.)
            let to = ((x - hand.off.0).clamp(0.0, (room.0 - tile.at.w).max(0.0)), (y - hand.off.1).clamp(down, (down + room.1 - apart * 5.0).max(down)));
            tile.frame.put(to.0, to.1)?;
            blocks::moved(&hand.was, kind, (cell(to.0, cells.0), cell(to.1, cells.1)))
        };
        let corner = hand.corner;
        if begins {
            // It goes over the rest.
            let all = grid.roll.visual().Children()?;
            all.Remove(tile.frame.visual())?;
            all.InsertAtTop(tile.frame.visual())?;
            grid.on_top()?;
            grid.focus(None)?;
        }
        let changes = new.as_ref().is_some_and(|new| *new != grid.laid);
        if let Some(new) = new {
            grid.laid = new;
        }
        if changes || begins {
            let at = grid.laid.iter().find(|b| b.kind == kind).map(|b| grid.place(b));
            if let (Some(at), Some(edit), false) = (at, &grid.edit, corner) {
                if begins {
                    edit.ghost.put(at)?;
                    edit.ghost.fade(1.0)?;
                } else {
                    edit.ghost.go(at)?;
                }
            }
            grid.settle(None)?;
        }
        Ok(true)
    }

    /// The button came up: the block in the hand goes to its place, or the menu closes in on its columns, and it is kept. Whether
    /// there was one.
    pub(in crate::bar) fn drop_block(&mut self) -> Result<bool> {
        let Some(mut open) = self.start.take_if(|open| open.grid.as_ref().and_then(|g| g.edit.as_ref()).is_some_and(|e| e.hand.is_some() || e.side.is_some())) else { return Ok(false) };
        if let Some(edit) = open.grid.as_mut().and_then(|grid| grid.edit.as_mut()) {
            edit.side = None;
        }
        if let Some(grid) = &mut open.grid
            && let Some(hand) = grid.edit.as_mut().and_then(|e| e.hand.take())
        {
            if let Some(edit) = &grid.edit {
                edit.ghost.fade(0.0)?;
            }
            grid.settle(hand.moves.then_some(hand.kind))?;
            grid.focus(Some(hand.kind))?;
        }
        self.keep_blocks(&mut open);
        self.reframe(&mut open, List::Blocks)?;
        self.lay_menu(open)?;
        Ok(true)
    }

    // ---- What they are told

    /// The Start menu is open in blocks, and that point is on it.
    pub fn on_blocks(&self, x: f32, y: f32) -> bool {
        self.start_at().is_some_and(|at| within(at, x, y)) && self.start.as_ref().is_some_and(|open| open.grid().is_some())
    }

    /// Where a line held in a block is, on the screen: how far along what is playing is, or how loud an app is.
    pub fn block_spot(&self, spot: Spot) -> Option<Shape> {
        let (glass, open) = (self.start_at()?, self.start.as_ref()?);
        let (grid, (left, top)) = (open.grid()?, open.corner(glass));
        let at = grid.spot(spot, false)?;
        Some(Shape { x: left + at.x, y: top + at.y - grid.roll.to(), ..at })
    }

    pub(in crate::bar) fn slide_block(&self, spot: Spot, part: f32, at_once: bool) -> Result<()> {
        let tiles = self.start.iter().filter_map(|open| open.grid.as_ref()).flat_map(|grid| &grid.tiles);
        tiles.filter_map(|t| t.inside.as_ref()).try_for_each(|inside| if let Has::Mix(_, sliders) = &inside.has { sliders.show(spot, part, at_once) } else { Ok(()) })
    }

    /// The blocks with what the main pill's panel has say this.
    pub fn blocks_say(&mut self, painter: &Painter, home: &Home, icons: &mut Icons) -> Result<()> {
        let Some(mut open) = self.start.take() else { return Ok(()) };
        let mut said = Ok(());
        for tile in open.grid.iter_mut().flat_map(|grid| &mut grid.tiles) {
            let Some(inside) = &mut tile.inside else { continue };
            let Has::Home(_, pieces, spots) = &mut inside.has else { continue };
            if tile.kind == Kind::Playing {
                let glow = match &mut tile.glow {
                    Some(glow) => glow,
                    none => none.insert(Glow::on(painter, &tile.ground)?),
                };
                let (app, side) = (home.track.map_or("", |track| &track.app), self.px(home::APP) as u32);
                let icon = if home.cover.is_none() && home.track.is_some() { icons.get(app, side) } else { None };
                glow.takes(Art::of(app, home.cover.filter(|_| home.track.is_some()), icon.is_some()), icon)?;
            }
            match self.home_block(tile.kind, inside.size, pieces, painter, home, icons) {
                Ok((long, new)) => {
                    (*spots, inside.told) = (new, true);
                    said = said.and(inside.takes(long));
                }
                Err(e) => said = said.and(Err(e)),
            }
        }
        self.start = Some(open);
        let writes = self.has_block(Kind::Todo);
        self.keep_draft(painter, |id| if id == home::TODO { writes } else { home.notes.iter().any(|n| n.0 == id) })?;
        said
    }

    /// What tells a widget's panel tells its block too, if it is there.
    pub(in crate::bar) fn in_start(&mut self, kind: Kind, tell: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        let Some(widget) = widget_of(kind).filter(|_| self.has_block(kind)) else { return Ok(()) };
        let Some(mut open) = self.start.take() else { return Ok(()) };
        let inside = open.grid.as_mut().and_then(|grid| grid.tiles.iter_mut().find(|t| t.kind == kind)).and_then(|t| t.inside.as_mut());
        let told = inside.map_or(Ok(()), |inside| {
            let Has::Lines(_, lines) = &mut inside.has else { return Ok(()) };
            self.in_block(widget, lines, inside.size.0, tell)?;
            let long = lines.high;
            inside.takes(long)
        });
        self.start = Some(open);
        told
    }

    /// The end of a turn of the loop: the blocks that have none get what they say. What they want to be told: what the main
    /// pill's panel has, and the widgets that were never told.
    pub fn blocks_look(&mut self, painter: &Painter, start: &mut Start) -> Result<Due> {
        let Some(mut open) = self.start.take_if(|open| open.grid.is_some()) else { return Ok(Due::default()) };
        let furnished = self.furnish(painter, start, &mut open);
        let mut due = Due::default();
        for tile in open.grid.iter_mut().flat_map(|grid| &mut grid.tiles) {
            let Some(inside) = &mut tile.inside else { continue };
            match (&inside.has, inside.told) {
                (Has::Home(..), false) => due.home = true,
                (Has::Lines(..) | Has::Rings(..), false) => (due.lines, inside.told) = (true, true),
                _ => {}
            }
        }
        self.start = Some(open);
        furnished.map(|_| due)
    }

    /// The panel that waits to be told, if it is still open: the pill's, which has its place back, or one whose day is another.
    pub fn untold(&mut self) -> Option<Panel> {
        std::mem::take(&mut self.untold).then_some(self.open).flatten().filter(|panel| matches!(panel, Panel::Home | Panel::Month))
    }

    /// For the made-up run: where to click on each thing of the blocks and of their pencil, in the bar's window.
    pub fn touches(&self) -> Vec<(Touch, (f32, f32))> {
        let (Some(glass), Some(open)) = (self.start_at(), &self.start) else { return Vec::new() };
        let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
        let mut all: Vec<(Touch, (f32, f32))> = open.doors.iter().filter_map(|(at, pick)| if let Pick::Grid(touch) = pick { Some((*touch, middle(Shape { x: glass.x + at.x, y: glass.y + glass.h + at.y, ..*at }))) } else { None }).collect();
        // (What the shelf has, where a click brings it to its middle.)
        let offered: Vec<_> = open.grid.iter().filter_map(|grid| grid.edit.as_ref()).flat_map(|edit| edit.all.iter().enumerate()).filter_map(|(n, one)| all.iter().find(|t| t.0 == Touch::Look(n)).map(|t| (*one, t.1))).collect();
        all.extend(offered);
        if let Some(grid) = open.grid() {
            let y = glass.y + open.top + open.room.high / 2.0;
            for (n, x) in [glass.x + open.edge / 2.0, glass.x + glass.w - open.edge / 2.0].into_iter().enumerate() {
                if grid.edit.as_ref().is_some_and(|edit| edit.grips[n].shows) {
                    all.push((Touch::Side(n == 1), (x, y)));
                }
            }
            let ((left, top), side) = (open.corner(glass), (grid.zone() / 2.0).round());
            for tile in &grid.tiles {
                let at = Shape { x: left + tile.at.x, y: top + tile.at.y - grid.roll.to(), ..tile.at };
                all.extend([(Touch::Hold(tile.kind), middle(at)), (Touch::Out(tile.kind), (at.x + at.w - side, at.y + side)), (Touch::Corner(tile.kind), (at.x + at.w - side, at.y + at.h - side))]);
            }
        }
        all
    }

    pub fn has_mixer(&self) -> bool {
        self.has_block(Kind::Mixer)
    }

    /// Which of the widgets' blocks are on the screen.
    pub fn block_widgets(&self) -> [bool; 4] {
        [Kind::Load, Kind::Ai, Kind::Devices, Kind::Space].map(|kind| self.has_block(kind))
    }

    /// The mixer's block, if there is one, shows those apps; if they are not what it was last told.
    pub fn blocks_mix(&mut self, painter: &Painter, apps: Option<&[Playing]>) -> Result<()> {
        let Some(mut open) = self.start.take_if(|open| open.grid.as_ref().is_some_and(|grid| grid.has(Kind::Mixer))) else { return Ok(()) };
        let heard = apps.map(|apps| apps.iter().map(|p| (p.id, p.sound.level.to_bits(), p.sound.muted)).collect::<Vec<_>>());
        let mut said = Ok(());
        if let Some(grid) = &mut open.grid
            && let Some(inside) = grid.tiles.iter_mut().find(|t| t.kind == Kind::Mixer).and_then(|t| t.inside.as_mut())
            && (!inside.told || grid.heard != heard)
        {
            (inside.told, grid.heard) = (true, heard);
            if let Has::Mix(_, sliders) = &mut inside.has {
                said = self.mix_block(painter, sliders, inside.size.0, apps).and_then(|long| inside.takes(long));
            }
        }
        self.start = Some(open);
        said
    }
}

/// What the blocks have not been told yet.
#[derive(Default)]
pub struct Due {
    pub home: bool,
    pub lines: bool,
}

/// Those of the shelf and the way back over the blocks, among the menu's buttons.
pub(super) fn on_shelf(pick: Pick) -> bool {
    matches!(pick, Pick::Grid(Touch::Add(_) | Touch::Turn(_) | Touch::Look(_) | Touch::Back | Touch::Templates(_) | Touch::Page(_) | Touch::Undo))
}

/// The grid rolls as little as it must for all of `at` to show.
fn reveal(grid: &Grid, at: Option<Shape>, high: f32) -> Result<()> {
    let Some(at) = at else { return Ok(()) };
    grid.roll.go(grid.roll.to().clamp((at.y + at.h - high).max(0.0), at.y.max(at.y + at.h - high)))
}

/// What a block has to start: under its name, those of the menu as it comes.
fn listed(kind: Kind, room: &Room, start: &Start) -> (Vec<Place>, f32) {
    let ([pins, used], none) = (start.ahead(), || 0..0);
    let (words, (places, long)) = match kind {
        Kind::Pins => (Key::Pinned, room.home([pins, none()], 0)),
        Kind::Used => (Key::Used, room.home([none(), used], 0)),
        Kind::Places | Kind::Files => return near::listed(kind, room, &start.near),
        _ => (if start.stamp.is_some() { Key::All } else { Key::Reading }, room.home([none(), none()], start.index.apps().len())),
    };
    // (With nothing in it, it still says what it is.)
    if places.is_empty() { (vec![room.line(words, 0.0, room.label)], room.label) } else { (places, long) }
}

impl Grid {
    /// The ring and the light are over all the blocks.
    fn on_top(&self) -> Result<()> {
        let all = self.roll.visual().Children()?;
        for plate in self.edit.iter().map(|e| &e.ring).chain([&self.light]) {
            all.Remove(plate.visual())?;
            all.InsertAtTop(plate.visual())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::seen::Seen;
    use super::*;
    use crate::{Mind, ai, devices, load, mixer};
    use lumbak_core::edge::Edge;
    use lumbak_core::pill;
    use lumbak_core::search::Item;
    use lumbak_core::settings::Look;

    /// A menu on a monitor that isn't there, with made-up apps, and all that tells its blocks.
    struct Tried {
        seen: Seen,
        start: Start,
        mind: Mind,
        loads: load::Loads,
        ais: ai::Ais,
        devices: devices::Devices,
        chosen: Settings,
    }

    impl Tried {
        fn new(chosen: Settings, scale: f32, size: (i32, i32)) -> Result<Tried> {
            let mut chosen = chosen;
            let seen = Seen::on(chosen.clone(), scale, size)?;
            let mut start = Start::of_nobody();
            let names = ["Calculator", "Camera", "Clock", "Editor", "Files", "Mail", "Maps", "Notes", "Paint", "Photos", "Player", "Terminal", "Weather"];
            start.index = Index::new(names.iter().enumerate().map(|(n, name)| Item { name: name.to_string(), key: Seen::app(n), ..Item::default() }).collect());
            (start.stamp, start.user) = (Some(1), "Somebody".into());
            let mut mind = Mind::new();
            mind.state.media = Some(pill::Track { title: "A song".into(), artist: "Nobody".into(), app: "made up".into(), playing: true });
            mind.played = lumbak_core::played::Played::new(std::time::Duration::from_secs(50), Instant::now(), std::time::Duration::from_secs(200), 1.0, true);
            let (loads, ais) = (load::Loads::made_up(|_| {}), ai::Ais::watch(&mut chosen, false, false, |_| {}));
            let devices = devices::Devices::watch(&mut chosen, false, false, |_| {});
            mixer::pretend(3);
            Ok(Tried { seen, start, mind, loads, ais, devices, chosen })
        }

        fn open(&mut self) -> Result<()> {
            self.turn()?; // (the bar's widgets are told first: they move its tile)
            let (pins, Tried { seen, start, mind, .. }) = ((0..8).map(Seen::app).collect::<Vec<_>>(), &mut *self);
            let mut icons = Icons::new();
            if seen.bar.start_in_pill() {
                seen.bar.start_room(start, &pins);
                mind.home(|home| seen.bar.head(&seen.painter, home, &mut icons))?;
                seen.bar.open(Some(Panel::Home))?;
            }
            seen.bar.start(&seen.engine, &seen.painter, start, &pins)?;
            self.turn()
        }

        /// The end of a turn of the loop, and what the blocks asked for then.
        fn turn(&mut self) -> Result<()> {
            let mut icons = Icons::new();
            for _ in 0..2 {
                let bars = std::slice::from_mut(&mut self.seen.bar);
                crate::blocks::look(bars, crate::blocks::Room { painter: &self.seen.painter, start: &mut self.start, icons: &mut icons, mind: &mut self.mind, loads: &mut self.loads, ais: &mut self.ais, devices: &mut self.devices, chosen: &mut self.chosen, keep: None })?;
                self.loads.came(0, &mut self.chosen, bars, &self.seen.painter)?;
                self.ais.show(&self.chosen, bars, &self.seen.painter)?;
                self.devices.came(0, &mut self.chosen, bars, &self.seen.painter)?;
            }
            self.sound();
            Ok(())
        }

        /// Where that is, as the pointer finds it.
        fn at(&self, touch: Touch) -> (f32, f32) {
            self.seen.bar.touches().into_iter().find(|t| t.0 == touch).unwrap_or_else(|| panic!("{touch:?} is not there")).1
        }

        fn click(&mut self, touch: Touch) -> Result<()> {
            // (One there is to add may be in another page.)
            let there = |tried: &Self, touch| tried.seen.bar.touches().iter().any(|t| t.0 == touch);
            for page in (0..9).map(Touch::Page) {
                if matches!(touch, Touch::Add(_)) && !there(self, touch) && there(self, page) {
                    self.click(page)?;
                }
            }
            let (x, y) = self.at(touch);
            // (An arrangement is tried by bringing it to the middle.)
            if let Some(Hit::Found(Some(Pick::Grid(look @ Touch::Look(_))))) = self.seen.bar.beneath(x, y).filter(|_| !matches!(touch, Touch::Look(_))) {
                return self.click(look);
            }
            assert!(self.seen.bar.beneath(x, y) == Some(Hit::Found(Some(Pick::Grid(touch)))), "{touch:?} at {x} {y}");
            self.seen.bar.point(Some((x, y)))?;
            self.seen.bar.start_pick(&self.seen.painter, &mut self.start, Pick::Grid(touch))?;
            self.turn()
        }

        fn drag(&mut self, touch: Touch, by: (f32, f32)) -> Result<()> {
            let (x, y) = self.at(touch);
            assert!(self.seen.bar.grab(x, y)?.is_some());
            for n in 1..=10 {
                assert!(self.seen.bar.drag(x + by.0 * n as f32 / 10.0, y + by.1 * n as f32 / 10.0)?.is_some());
                self.turn()?;
            }
            assert!(self.seen.bar.drop_slider()?);
            self.turn()
        }

        fn key(&mut self, key: usize) -> Result<Option<Ask>> {
            let ask = self.seen.bar.start_key(&self.seen.painter, &mut self.start, key)?;
            self.turn().map(|_| ask)
        }

        fn typed(&mut self, text: &str) -> Result<()> {
            text.encode_utf16().try_for_each(|unit| self.seen.bar.start_typed(&self.seen.painter, &mut self.start, unit))?;
            self.turn()
        }

        fn grid(&self) -> Option<&Grid> {
            self.seen.bar.start.as_ref().and_then(|open| open.grid.as_ref())
        }

        /// The menu is on the screen whole; each block is where its cells say, as wide as the grid at most, with what it says as
        /// big as it is; and the foot's words are in the menu, none on another.
        fn sound(&self) {
            let bar = &self.seen.bar;
            let (Some(open), Some(at)) = (&bar.start, bar.start_at()) else { return };
            let (w, h) = bar.screen.size();
            assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= w && at.y + at.h <= h, "{at:?} on {w} x {h}");
            for (n, (one, pick)) in open.doors.iter().enumerate() {
                assert!(one.x >= 0.0 && one.x + one.w <= at.w && one.y >= -at.h && one.y + one.h <= 0.0, "{pick:?} {one:?} in {at:?}");
                // (The arrows of the shelf are over its pictures.)
                for (other, what) in open.doors[n + 1..].iter().filter(|_| !matches!(pick, Pick::Grid(Touch::Turn(_)))) {
                    assert!(one.x + one.w <= other.x || other.x + other.w <= one.x || one.y + one.h <= other.y || other.y + other.h <= one.y, "{pick:?} {what:?}");
                }
            }
            let Some(grid) = &open.grid else { return };
            assert_eq!(grid.tiles.len(), grid.laid.len());
            assert!((at.w, at.h) == (open.at.w, open.at.h), "{at:?} {:?}", open.at);
            assert!(open.top + open.room.high + grid.shelf() <= at.h, "{:?}", open.at);
            for tile in &grid.tiles {
                let block = grid.laid.iter().find(|b| b.kind == tile.kind).unwrap();
                let held = grid.edit.as_ref().and_then(|e| e.hand.as_ref()).is_some_and(|h| h.kind == tile.kind && !h.corner);
                assert!((held || tile.at == grid.place(block)) && tile.at.x + tile.at.w <= open.room.wide + 0.5, "{:?}", tile.at);
                let inside = tile.inside.as_ref().unwrap();
                assert!(inside.told && inside.size == grid.inner(tile).1, "{:?}", tile.kind);
                assert_eq!(tile.marks.is_some(), grid.editing(), "{:?}", tile.kind);
            }
        }
    }

    /// Each button of the foot is lit under the pointer, in a menu with blocks and in one without; and says over it what it is for, but for the
    /// name of the user.
    #[test]
    fn the_buttons_of_the_foot_are_lit() -> Result<()> {
        for (n, laid) in [Laid { blocks: Vec::new(), ..Style::Work.laid() }, Style::Work.laid()].into_iter().enumerate() {
            let mut tried = Tried::new(of(StartMenu::Pill, laid), 1.0, (1920, 1080))?;
            tried.open()?;
            let glass = tried.seen.bar.start_at().unwrap();
            let doors: Vec<_> = tried.seen.bar.start.as_ref().unwrap().doors.iter().map(|d| (d.0, d.1)).collect();
            assert!(doors.len() > 2);
            for (i, (at, pick)) in doors.into_iter().enumerate() {
                tried.seen.bar.point(Some((glass.x + at.x + at.w / 2.0, glass.y + glass.h + at.y + at.h / 2.0)))?;
                assert!(tried.seen.bar.start.as_ref().unwrap().hot == Some(pick), "{n} {i}");
                let (on, seen) = (Hit::Found(Some(pick)), &mut tried.seen);
                assert_eq!(seen.bar.tells(on), pick != Pick::Account, "{n} {i}");
                if let Some(says) = seen.bar.sign_says(on) {
                    seen.bar.peek(&seen.engine, &seen.painter, Some((on, says)), &[])?;
                    let tip = seen.bar.peek.as_ref().unwrap().at;
                    assert!(tip.y + tip.h <= glass.y + glass.h + at.y && tip.x < glass.x + at.x + at.w && tip.x + tip.w > glass.x + at.x, "{n} {i}");
                }
                if i == 1 {
                    crate::bar::seen::looked_at(&tried.seen, &format!("foot-lit-{n}"))?;
                }
            }
        }
        Ok(())
    }

    /// That kind of menu, with those blocks.
    fn of(kind: StartMenu, laid: Laid) -> Settings {
        let columns = laid.columns;
        Settings { start_menu: kind, start_blocks: if laid.is_empty() { Menu::default() } else { Menu::of(laid, columns) }, ..Settings::default() }
    }

    /// Those, in the columns it comes with.
    fn laid(blocks: Vec<Block>) -> Laid {
        Laid { columns: blocks::COLUMNS, blocks }
    }

    fn none() -> Laid {
        laid(Vec::new())
    }

    const BOTH: [StartMenu; 2] = [StartMenu::Tile, StartMenu::Pill];
    const BIG: (i32, i32) = (1600, 1000);

    #[test]
    fn as_it_comes_it_has_no_blocks_and_the_pencil_brings_them() -> Result<()> {
        for kind in BOTH {
            let mut tried = Tried::new(of(kind, none()), 1.0, BIG)?;
            tried.open()?;
            assert!(tried.grid().is_none());
            let (was, parts) = (tried.seen.bar.start_at(), tried.seen.bar.home.parts.len());
            tried.click(Touch::Edit)?;
            assert!(tried.grid().is_some_and(Grid::editing));
            // Left as it was, it is as it comes again, in the same place, and nothing is written down.
            tried.click(Touch::Done)?;
            assert!(tried.grid().is_none() && tried.chosen.start_blocks.is_empty());
            assert_eq!(tried.seen.bar.start_at(), was, "{kind:?}");
            assert_eq!(tried.seen.bar.home.parts.len(), parts);
        }
        Ok(())
    }

    #[test]
    fn every_block_says_something_at_every_edge_scale_and_size() -> Result<()> {
        let mut all = none();
        for (kind, _) in Kind::ALL {
            all = blocks::with(&all, kind).unwrap();
        }
        for (kind, position, scale, size) in [
            (StartMenu::Tile, Edge::Bottom, 1.0, BIG),
            (StartMenu::Pill, Edge::Bottom, 1.0, BIG),
            (StartMenu::Tile, Edge::Top, 1.5, (1920, 1080)),
            (StartMenu::Pill, Edge::Top, 1.25, (1366, 768)),
            (StartMenu::Tile, Edge::Left, 1.0, (1280, 720)),
            (StartMenu::Pill, Edge::Right, 1.5, (1280, 800)),
            (StartMenu::Pill, Edge::Bottom, 1.0, (800, 600)),
        ] {
            for look in [Look::Islands, Look::Base] {
                let mut tried = Tried::new(Settings { position, look, ..of(kind, all.clone()) }, scale, size)?;
                tried.open()?;
                for tile in &tried.grid().unwrap().tiles {
                    assert!(tile.inside.as_ref().unwrap().long > 0.0, "{:?}", tile.kind);
                }
                tried.click(Touch::Edit)?;
                tried.click(Touch::Out(Kind::Pins))?;
                tried.click(Touch::Done)?;
            }
        }
        Ok(())
    }

    #[test]
    fn one_is_dragged_sized_added_taken_out_and_undone() -> Result<()> {
        for kind in BOTH {
            let first = Style::Balanced.laid();
            let mut tried = Tried::new(of(kind, first.clone()), 1.0, BIG)?;
            tried.open()?;
            tried.click(Touch::Edit)?;
            let place = |tried: &Tried, kind| tried.grid().unwrap().laid.iter().find(|b| b.kind == kind).copied();
            tried.drag(Touch::Hold(Kind::Playing), (0.0, -260.0))?;
            assert_eq!(place(&tried, Kind::Playing).unwrap().y, 0);
            assert_eq!(tried.chosen.start_blocks.at(blocks::COLUMNS), tried.grid().unwrap().laid, "it is kept at once");
            tried.drag(Touch::Corner(Kind::Playing), (-120.0, 50.0))?;
            assert_eq!(place(&tried, Kind::Playing).map(|b| (b.w, b.h)), Some((6, 4)));
            tried.click(Touch::Add(Kind::Mixer))?;
            assert!(place(&tried, Kind::Mixer).is_some() && tried.seen.bar.mixing());
            tried.click(Touch::Out(Kind::Mixer))?;
            assert!(place(&tried, Kind::Mixer).is_none() && !tried.seen.bar.mixing());
            tried.click(Touch::Undo)?;
            assert!(place(&tried, Kind::Mixer).is_some(), "a step at a time");
            tried.click(Touch::Undo)?;
            // What was done is still to undo when the edition is over and begins again; and with nothing left to, there is no button.
            tried.click(Touch::Done)?;
            tried.click(Touch::Edit)?;
            for _ in 0..2 {
                tried.click(Touch::Undo)?;
            }
            assert!(tried.grid().unwrap().laid == first && tried.seen.bar.touches().iter().all(|t| t.0 != Touch::Undo));
            // A press that goes nowhere moves nothing, and the ring is around that one.
            tried.drag(Touch::Hold(Kind::Date), (1.0, 1.0))?;
            assert!(tried.grid().unwrap().laid == first && tried.grid().unwrap().edit.as_ref().unwrap().focus == Some(Kind::Date));
            // Esc leaves the edition, and the next one the menu.
            assert!(tried.key(0x1B)?.is_none() && tried.grid().is_some_and(|g| !g.editing()));
            assert_eq!(tried.key(0x1B)?, Some(Ask::Close));
        }
        Ok(())
    }

    #[test]
    fn the_rest_is_neither_painted_nor_made_again() -> Result<()> {
        let mut tried = Tried::new(of(StartMenu::Tile, Style::Balanced.laid()), 1.0, BIG)?;
        tried.open()?;
        tried.click(Touch::Edit)?;
        let views = |tried: &Tried| tried.grid().unwrap().tiles.iter().map(|t| (t.kind, t.inside.as_ref().unwrap().view.visual().clone())).collect::<Vec<_>>();
        let was = views(&tried);
        tried.drag(Touch::Hold(Kind::Playing), (0.0, -260.0))?;
        for (kind, view) in views(&tried) {
            assert!(was.iter().any(|w| w.0 == kind && w.1 == view), "{kind:?} was made again");
        }
        tried.click(Touch::Add(Kind::Timer))?;
        assert!(was.iter().all(|w| views(&tried).contains(w)));
        Ok(())
    }

    #[test]
    fn what_is_typed_finds_the_same_and_the_blocks_come_back() -> Result<()> {
        for kind in BOTH {
            let mut found = Vec::new();
            for blocks in [none(), Style::Leisure.laid()] {
                let mut tried = Tried::new(of(kind, blocks.clone()), 1.0, BIG)?;
                tried.open()?;
                if !blocks.is_empty() {
                    tried.click(Touch::Edit)?;
                }
                let at = tried.seen.bar.start_at();
                tried.typed("ca")?;
                let open = tried.seen.bar.start.as_ref().unwrap();
                assert!(open.page.list == List::Found && open.grid.as_ref().is_none_or(|g| !g.editing()));
                found.push((open.page.places.iter().map(|p| p.key).collect::<Vec<_>>(), chosen(open, &tried.start)));
                tried.typed("\u{8}\u{8}")?;
                if !blocks.is_empty() {
                    assert!(tried.seen.bar.start.as_ref().unwrap().grid().is_some());
                }
                assert!(blocks.is_empty() == (tried.seen.bar.start_at() == at), "{at:?}"); // (it was being arranged, which is higher)
            }
            assert_eq!(found[0], found[1]);
        }
        Ok(())
    }

    #[test]
    fn the_arrows_go_from_block_to_block_and_enter_starts_what_is_chosen() -> Result<()> {
        let blocks = [(Kind::Apps, 0, 0, 5, 9), (Kind::Pins, 5, 0, 7, 5), (Kind::Playing, 5, 5, 7, 4)].map(|(kind, x, y, w, h)| Block { kind, x, y, w, h });
        let mut tried = Tried::new(of(StartMenu::Pill, laid(blocks.into())), 1.0, BIG)?;
        tried.open()?;
        tried.key(0x28)?;
        assert_eq!(tried.grid().unwrap().chosen, Some((Kind::Apps, 1)));
        tried.key(0x27)?;
        assert_eq!(tried.grid().unwrap().chosen.unwrap().0, Kind::Pins);
        assert!(matches!(tried.key(0x0D)?, Some(Ask::Start(_))));
        // While they are arranged, from one to another; Del takes it out, and the ring goes to the next.
        tried.click(Touch::Edit)?;
        let focus = |tried: &Tried| tried.grid().unwrap().edit.as_ref().unwrap().focus;
        tried.key(0x28)?;
        assert_eq!(focus(&tried), Some(Kind::Apps));
        tried.key(0x27)?;
        assert_eq!(focus(&tried), Some(Kind::Pins));
        tried.key(0x28)?;
        assert_eq!(focus(&tried), Some(Kind::Playing));
        tried.key(0x2E)?;
        assert!(focus(&tried).is_some_and(|kind| kind != Kind::Playing) && !tried.seen.bar.has_block(Kind::Playing));
        Ok(())
    }

    /// The arrows go along them as in any other list, and a click opens the one there, by its path alone.
    #[test]
    fn the_folders_and_the_last_files_are_chosen_and_opened() -> Result<()> {
        for kind in BOTH {
            let mut tried = Tried::new(of(kind, blocks::with(&blocks::with(&none(), Kind::Places).unwrap(), Kind::Files).unwrap()), 1.0, BIG)?;
            tried.open()?;
            tried.key(0x28)?;
            assert_eq!(tried.grid().unwrap().chosen, Some((Kind::Places, 1)));
            assert_eq!(tried.key(0x0D)?, Some(Ask::File(tried.start.near.of(Kind::Places)[0].path.clone())));
            let (x, y) = tried.at(Touch::Hold(Kind::Files));
            let Some(Hit::Found(Some(pick @ Pick::Grid(Touch::Thing(Kind::Files, i))))) = tried.seen.bar.beneath(x, y) else { panic!("no file there") };
            let path = tried.start.near.of(Kind::Files)[i - 1].path.clone();
            assert_eq!(tried.seen.bar.start_pick(&tried.seen.painter, &mut tried.start, pick)?, Some(Ask::File(path)));
        }
        Ok(())
    }

    /// Read again, those that stay go to their place without being painted; and what was chosen in another block still is.
    #[test]
    fn files_that_come_later_find_their_place() -> Result<()> {
        let mut tried = Tried::new(of(StartMenu::Tile, blocks::with(&blocks::with(&none(), Kind::Pins).unwrap(), Kind::Files).unwrap()), 1.0, BIG)?;
        tried.open()?;
        let tell = |tried: &mut Tried, names: &[&str]| tried.seen.bar.near_told(&tried.seen.painter, &mut tried.start, Kind::Files, names);
        let faces = |tried: &mut Tried| tried.seen.bar.start.as_mut().unwrap().grid.as_mut().unwrap().pages().filter(|p| p.0 == Kind::Files).flat_map(|p| &p.1.things).map(|t| (t.key, t.face.visual().clone())).collect::<Vec<_>>();
        let face = |tried: &mut Tried, i| faces(tried).into_iter().find(|f| f.0 == Key::Near(Kind::Files, i)).map(|f| f.1);
        tell(&mut tried, &["One.txt", "Two.txt"])?;
        tried.key(0x28)?;
        let (chosen, one) = (tried.grid().unwrap().chosen, face(&mut tried, 0));
        assert!(chosen.is_some_and(|c| c.0 == Kind::Pins) && one.is_some());
        tell(&mut tried, &["New.txt", "One.txt"])?;
        assert!(faces(&mut tried).len() == 3 && face(&mut tried, 1) == one && tried.grid().unwrap().chosen == chosen);
        tell(&mut tried, &[])?;
        assert_eq!(faces(&mut tried).iter().map(|f| f.0).collect::<Vec<_>>(), [Key::Block(Kind::Files), Key::NoFiles]);
        tried.sound();
        Ok(())
    }

    /// What is typed in a block's box is not searched for: it is one more thing to do, which is ticked and goes; and the same boxes
    /// answer a notification.
    #[test]
    fn what_there_is_to_do_is_written_ticked_and_taken_out() -> Result<()> {
        for kind in BOTH {
            let mut tried = Tried::new(of(kind, blocks::with(&Style::Work.laid(), Kind::Notes).unwrap()), 1.0, BIG)?;
            let reply = lumbak_core::toast::Reply { input: "box".into(), hint: "Type".into(), go: lumbak_core::toast::Go::App("made up".into()) };
            let extra = std::sync::Arc::new(lumbak_core::toast::Extra { reply: Some(reply), ..Default::default() });
            tried.mind.held = Some(vec![lumbak_platform::notes::Note { id: 7, app: String::new(), app_name: "Trial".into(), title: "One".into(), text: String::new(), when: std::time::SystemTime::now(), extra }]);
            tried.open()?;
            let write = |tried: &mut Tried, text: &str| -> Result<bool> {
                let Tried { seen: Seen { bar, painter, .. }, mind, .. } = tried;
                assert!(bar.block_spot(Spot::Answer(home::TODO)).is_some());
                bar.answer(painter, home::TODO)?;
                bar.answer_typed(painter, text.encode_utf16())?;
                let sent = crate::send_answer(bar, painter, mind, home::TODO, true)?;
                mind.home(|home| bar.blocks_say(painter, home, &mut Icons::new())).map(|_| sent)
            };
            assert!(write(&mut tried, "  ")? != true && write(&mut tried, "water the plants")? && write(&mut tried, "call")?);
            assert!(tried.seen.bar.answering() && tried.seen.bar.start.as_ref().unwrap().field.text().is_empty());
            let ids: Vec<u32> = tried.mind.todo.things.iter().map(|t| t.id).collect();
            assert_eq!(ids.len(), 2);
            let say = |tried: &mut Tried| tried.mind.home(|home| tried.seen.bar.blocks_say(&tried.seen.painter, home, &mut Icons::new()));
            tried.mind.do_this(|todo| todo.turn(ids[0]));
            tried.mind.do_this(|todo| todo.drop(ids[1]));
            say(&mut tried)?;
            assert!(tried.seen.bar.block_spot(Spot::Did(ids[0])).is_some() && tried.seen.bar.block_spot(Spot::Undo(ids[1])).is_none());
            tried.seen.bar.answer(&tried.seen.painter, 7)?;
            assert!(tried.seen.bar.answering() && tried.seen.bar.block_spot(Spot::Send(7)).is_some());
            // Its block away, nothing is typed anywhere but in the field.
            tried.mind.held = None;
            say(&mut tried)?;
            assert!(!tried.seen.bar.answering());
        }
        Ok(())
    }

    /// Closed, or the pill's panel opened to see the day, nothing of the blocks is there, and nobody reads for them.
    #[test]
    fn closed_it_costs_nothing_and_the_day_is_as_it_was() -> Result<()> {
        let mut tried = Tried::new(of(StartMenu::Pill, Style::Leisure.laid()), 1.0, BIG)?;
        tried.open()?;
        assert!(tried.seen.bar.mixing() && tried.seen.bar.block_widgets() == [true, false, false, false] && tried.seen.bar.home.timer == 0);
        assert!(tried.seen.bar.start.as_ref().unwrap().song_timer() != 0 && tried.seen.bar.song_line().is_some());
        tried.seen.bar.open(None)?;
        tried.turn()?;
        assert!(!tried.seen.bar.mixing() && tried.seen.bar.block_widgets() == [false; 4] && tried.grid().is_none());
        tried.seen.bar.plain = true;
        tried.open()?;
        assert!(tried.grid().is_none() && !tried.seen.bar.home.parts.is_empty());
        tried.seen.bar.open(None)?;
        tried.open()?;
        assert!(tried.grid().is_some());
        Ok(())
    }

    /// They take the place of what there is to add, each is tried with a click, and the user's own comes back.
    #[test]
    fn the_templates_are_in_the_pencil_and_give_back_the_users_own() -> Result<()> {
        for kind in BOTH {
            let mut tried = Tried::new(of(kind, none()), 1.0, BIG)?;
            tried.open()?;
            tried.click(Touch::Edit)?;
            let there = |tried: &Tried, touch| tried.seen.bar.touches().iter().any(|t| t.0 == touch);
            assert!(there(&tried, Touch::Add(Kind::Used)) && !there(&tried, Touch::Style(Some(Style::Work))));
            tried.click(Touch::Templates(true))?;
            assert!(!there(&tried, Touch::Add(Kind::Used)) && !there(&tried, Touch::Mine));
            tried.click(Touch::Style(Some(Style::Essential)))?;
            tried.click(Touch::Templates(false))?;
            tried.click(Touch::Add(Kind::Timer))?;
            let own = tried.chosen.start_blocks.clone();
            tried.click(Touch::Templates(true))?;
            tried.click(Touch::Style(Some(Style::Work)))?;
            assert_eq!(tried.chosen.start_blocks.ready(), Some(Style::Work));
            crate::bar::seen::looked_at(&tried.seen, &format!("blocks-templates-{kind:?}"))?;
            tried.click(Touch::Mine)?;
            assert_eq!((&tried.chosen.start_blocks, &tried.chosen.start_own), (&own, &own));
        }
        Ok(())
    }

    /// The arrangements turn by their arrows, by the wheel over them and by their dots; going through them is undone in one step; and
    /// the way back is over the blocks.
    #[test]
    fn the_arrangements_turn_and_are_undone_in_one() -> Result<()> {
        for kind in BOTH {
            let mut tried = Tried::new(of(kind, Style::Balanced.laid()), 1.0, BIG)?;
            tried.open()?;
            tried.click(Touch::Edit)?;
            tried.click(Touch::Add(Kind::Notes))?;
            let own = tried.grid().unwrap().laid.clone();
            tried.click(Touch::Templates(true))?;
            let middle = |tried: &Tried| tried.grid().and_then(|grid| grid.edit.as_ref()).map(|edit| edit.all[edit.at]).unwrap();
            assert_eq!(middle(&tried), Touch::Mine);
            tried.click(Touch::Turn(false))?;
            assert_eq!(middle(&tried), Touch::Style(Some(Style::Panorama)), "it has no end");
            let over = tried.at(Touch::Turn(true));
            for (notches, is) in [(-0.5, Touch::Style(Some(Style::Panorama))), (-0.5, Touch::Mine), (-1.0, Touch::Style(None)), (-1.0, Touch::Style(Some(Style::Balanced)))] {
                tried.seen.bar.start_wheel(&tried.seen.painter, &mut tried.start, over, notches)?;
                tried.turn()?;
                assert_eq!(middle(&tried), is);
            }
            assert_eq!(tried.grid().unwrap().laid, Style::Balanced.laid());
            tried.click(Touch::Undo)?;
            assert!(tried.grid().unwrap().laid == own && middle(&tried) == Touch::Mine);
            tried.click(Touch::Back)?;
            assert!(!tried.grid().unwrap().editing());
        }
        Ok(())
    }

    /// Dragged, a pin goes with the pointer and the others make room: nothing starts, and that is the order; not dragged, it starts.
    #[test]
    fn a_pin_is_dragged_to_another_place() -> Result<()> {
        for (kind, blocks) in BOTH.into_iter().flat_map(|kind| [none(), Style::Balanced.laid()].map(|blocks| (kind, blocks))) {
            let mut tried = Tried::new(of(kind, blocks.clone()), 1.0, BIG)?;
            tried.open()?;
            let first = if blocks.is_empty() { if kind == StartMenu::Pill { 0 } else { 1 } } else { 1 };
            let pick = |n: usize| if blocks.is_empty() { Pick::Thing(first + n) } else { Pick::Grid(Touch::Thing(Kind::Pins, first + n)) };
            let place = |tried: &mut Tried, n| tried.seen.bar.start_place(Some(pick(n))).map(|(_, at)| (at.x + at.w / 2.0, at.y + at.h / 2.0)).unwrap();
            let apps = |tried: &Tried| tried.start.buttons();
            let (was, from, mut to) = (apps(&tried), place(&mut tried, 0), place(&mut tried, 2));
            to.0 += (to.0 - place(&mut tried, 1).0) * 0.4; // (past its middle, where it would wait to be a folder)
            assert!(tried.seen.bar.take_pin(&tried.start, from.0, from.1));
            assert!(tried.seen.bar.drag_pin(&tried.seen.painter, &mut tried.start, (from.0 + 2.0, from.1))?);
            assert!(tried.seen.bar.drop_pin(&tried.seen.painter, &mut tried.start)?.is_none(), "that is a click");
            assert!(tried.seen.bar.take_pin(&tried.start, from.0, from.1));
            for n in 1..=10 {
                let at = |a: f32, b: f32| a + (b - a) * n as f32 / 10.0;
                assert!(tried.seen.bar.drag_pin(&tried.seen.painter, &mut tried.start, (at(from.0, to.0), at(from.1, to.1)))?);
                tried.turn()?;
                if n == 7 {
                    crate::bar::seen::looked_at(&tried.seen, &format!("pins-{kind:?}-{}", blocks.len()))?;
                }
            }
            let is = [&was[1..3], &was[..1], &was[3..]].concat();
            assert_eq!(tried.seen.bar.drop_pin(&tried.seen.painter, &mut tried.start)?.map(|own| own.pins), Some(is.clone()), "{kind:?}");
            assert!(apps(&tried) == is && !tried.seen.bar.drag_pin(&tried.seen.painter, &mut tried.start, from)?);
        }
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`): the edition as it comes, as its shelf turns, and as one of it is added.
    #[test]
    fn how_the_shelf_moves() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        let mut tried = Tried::new(of(StartMenu::Tile, Style::Balanced.laid()), 1.0, BIG)?;
        tried.open()?;
        crate::bar::seen::looked_at(&tried.seen, "shelf-0")?;
        for (name, touch) in [("a-edit", Touch::Edit), ("b-add", Touch::Add(Kind::Used)), ("c-templates", Touch::Templates(true)), ("d-turn", Touch::Turn(true)), ("e-back", Touch::Back)] {
            tried.click(touch)?;
            let times = [40, 90, 160, 260];
            let seen = lumbak_compose::shots(&tried.seen.painter, &[&tried.seen.bar.screen], &times)?;
            seen.iter().zip(times).try_for_each(|(shot, ms)| shot.keep(&format!("shelf-{name}-{ms:03}")))?;
            crate::bar::seen::looked_at(&tried.seen, &format!("shelf-{name}-end"))?;
        }
        Ok(())
    }

    /// It is nearly as big as it is going to be from the first moment, its corners as the options have them. (And for somebody to look at.)
    #[test]
    fn it_comes_nearly_at_its_size() -> Result<()> {
        for corners in [20, 6] {
            let mut tried = Tried::new(Settings { corners, ..of(StartMenu::Tile, Style::Balanced.laid()) }, 1.0, BIG)?;
            tried.open()?;
            let bar = &mut tried.seen.bar;
            let at = bar.start.as_ref().unwrap().at;
            assert_eq!(at.r, (28.0 * f32::from(corners) / 20.0_f32).round());
            assert!(bar.dock_from(at).w > at.w * 0.8 && bar.dock_from(at).y + bar.dock_from(at).h == at.y + at.h);
            if std::env::var_os("LUMBAK_SHOTS").is_none() {
                continue;
            }
            let times = [16, 50, 90, 140, 220, 400];
            let film = |tried: &Tried, what: &str| -> Result<()> {
                let seen = lumbak_compose::shots(&tried.seen.painter, &[&tried.seen.bar.screen], &times)?;
                Ok(seen.iter().zip(times).try_for_each(|(shot, ms)| shot.keep(&format!("born-{corners:02}-{what}-{ms:03}")))?)
            };
            film(&tried, "a-comes")?;
            tried.seen.bar.open(None)?;
            film(&tried, "b-goes")?;
        }
        Ok(())
    }

    fn columns(tried: &Tried) -> i32 {
        tried.grid().unwrap().laid.columns
    }

    /// The menu is in the middle of the bar's edge, over the bar, and its glass is where it says.
    fn in_the_middle(tried: &Tried) {
        let bar = &tried.seen.bar;
        let (at, foot) = (bar.start_at().unwrap(), bar.floor());
        let ((from, long), laid) = (bar.run(at), bar.screen.lay(at));
        // (One as long as its side of the screen is where its air lets it.)
        assert!((from + long / 2.0 - bar.screen.long() / 2.0).abs() <= bar.px(2.0) && laid.y + laid.h == foot, "{at:?} on {:?}, foot {foot}", bar.screen.size());
        assert!(!bar.start_in_pill() || bar.glass_of(Panel::Home).to() == at, "{at:?}");
    }

    /// In the main pill too, at any edge, scale and width, as it comes or in blocks: it opens in the middle, nothing on the bar moves
    /// for it, the pill neither, with its face on it; a click on it finds it, and the menu goes back there.
    #[test]
    fn out_of_the_pill_it_opens_in_the_middle() -> Result<()> {
        let looks = [Look::Islands, Look::Base];
        for (look, position, scale) in looks.into_iter().flat_map(|look| Edge::ALL.into_iter().flat_map(move |edge| [1.0, 1.25, 1.5].map(|scale| (look, edge, scale)))) {
            let size = ((1920.0 * scale) as i32, (1080.0 * scale) as i32);
            for columns in [0, 8, 12, blocks::MOST] {
                let what = format!("{look:?} {position:?} {scale} {columns}");
                let mut chosen = Settings { look, position, start_place: StartPlace::Middle, ..of(StartMenu::Pill, if columns == 0 { none() } else { Style::Work.laid() }) };
                chosen.start_blocks.columns = columns.max(blocks::LEAST);
                let mut tried = Tried::new(chosen, scale, size)?;
                tried.turn()?;
                let row = tried.seen.bar.shapes();
                let pill = row[Part::Pill as usize];
                tried.open()?;
                in_the_middle(&tried);
                let bar = &tried.seen.bar;
                assert!(bar.shapes() == row && bar.pill.to() == pill && !bar.unfaced(), "{what}");
                let (x, y) = (pill.x + pill.w / 2.0, pill.y + pill.h / 2.0);
                assert!(bar.beneath(x, y) == Some(Hit::Pill) && bar.on_row((x, y)), "{what}");
                let at = bar.start_at().unwrap();
                assert!(!bar.on_row((at.x + at.w / 2.0, at.y + at.h / 2.0)), "{what}");
                tried.seen.bar.open(None)?;
                assert!(tried.seen.bar.shapes() == row && tried.seen.bar.pill.to() == pill, "{what}");
            }
        }
        Ok(())
    }

    /// What else opens out of the pill is by it: the day, asked for as such, and the big player, also from the menu in the middle.
    #[test]
    fn the_day_and_the_player_stay_by_the_pill() -> Result<()> {
        for position in Edge::ALL {
            let place = |start_place, plain| -> Result<(Shape, Shape)> {
                let mut tried = Tried::new(Settings { position, start_place, ..of(StartMenu::Pill, none()) }, 1.0, BIG)?;
                tried.seen.bar.plain = plain;
                tried.open()?;
                let (day, Tried { seen, mind, .. }) = (tried.seen.bar.start_at().unwrap(), &mut tried);
                let now = player::Now { cover: None, previous: true, next: true, shuffle: None, repeat: None, sound: None, lyrics: None };
                mind.home(|home| seen.bar.play_big(&seen.painter, home, now, &mut Icons::new()))?;
                assert!(seen.bar.playing());
                assert_eq!(seen.bar.glass_of(Panel::Home).to(), seen.bar.panel_at(Panel::Home), "{position:?} {start_place:?} {plain}");
                Ok((day, seen.bar.panel_at(Panel::Home)))
            };
            let (by_it, middle) = (place(StartPlace::Tile, false)?, place(StartPlace::Middle, false)?);
            assert_eq!(place(StartPlace::Middle, true)?, by_it, "{position:?}");
            assert!(middle.1 == by_it.1 && middle.0 != by_it.0, "{position:?}");
        }
        Ok(())
    }

    /// With the menu open and its place changed, it goes from one to the other.
    #[test]
    fn it_goes_to_the_middle_as_that_is_chosen() -> Result<()> {
        for look in [Look::Islands, Look::Base] {
            let mut tried = Tried::new(Settings { look, ..of(StartMenu::Pill, none()) }, 1.0, BIG)?;
            tried.open()?;
            let was = tried.seen.bar.start_at();
            for start_place in [StartPlace::Middle, StartPlace::Tile] {
                tried.seen.bar.set(&Settings { start_place, ..tried.seen.bar.chosen().clone() })?;
                tried.seen.bar.start_follow(&tried.seen.painter, &mut tried.start)?;
                if start_place == StartPlace::Middle { in_the_middle(&tried) } else { assert_eq!(tried.seen.bar.start_at(), was, "{look:?}") }
            }
        }
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`): the menu of the pill in the middle, at each edge, as it comes and in blocks; and its
    /// way there and back, out of a pill that is under it and out of one that is at the end of the bar.
    #[test]
    fn what_the_middle_looks_like() -> Result<()> {
        if std::env::var_os("LUMBAK_SHOTS").is_none() {
            return Ok(());
        }
        for end in [false, true] {
            let mut chosen = Settings { start_place: StartPlace::Middle, ..of(StartMenu::Pill, none()) };
            if end {
                lumbak_core::order::few(&mut chosen.order, |part| *part == Part::Pill);
            }
            let mut tried = Tried::new(chosen, 1.0, BIG)?;
            tried.seen.bar.say(&Face::Idle(pill::Greeting::Morning), &mut Icons::new(), None)?;
            tried.turn()?;
            crate::bar::seen::looked_at(&tried.seen, &format!("way-{end}-shut"))?;
            let frames = |tried: &Tried, way: &str| -> Result<()> {
                let times = [30, 60, 90, 130, 180, 260];
                let seen = lumbak_compose::shots(&tried.seen.painter, &[&tried.seen.bar.screen], &times)?;
                seen.iter().zip(times).try_for_each(|(shot, ms)| shot.keep(&format!("way-{end}-{way}-{ms:03}")).map_err(Into::into))
            };
            tried.open()?;
            frames(&tried, "a-there")?;
            crate::bar::seen::looked_at(&tried.seen, &format!("way-{end}-a-there-end"))?;
            tried.seen.bar.open(None)?;
            frames(&tried, "b-back")?;
            crate::bar::seen::looked_at(&tried.seen, &format!("way-{end}-c-back"))?;
        }
        for (look, (position, scale)) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.into_iter().zip([1.0, 1.25, 1.5, 1.0]).map(move |at| (look, at))) {
            for (name, columns) in [("comes", 0), ("blocks", 12), ("wide", 20)] {
                let mut chosen = Settings { look, position, start_place: StartPlace::Middle, ..of(StartMenu::Pill, if columns == 0 { none() } else { Style::Work.laid() }) };
                chosen.start_blocks.columns = columns.max(blocks::LEAST);
                let mut tried = Tried::new(chosen, scale, ((1920.0 * scale) as i32, (1080.0 * scale) as i32))?;
                tried.open()?;
                crate::bar::seen::looked_at(&tried.seen, &format!("middle-{look:?}-{position:?}-{name}"))?;
            }
        }
        Ok(())
    }

    /// Wherever the menu is: the side stays under the pointer, the blocks are as big as they were, and it ends on whole columns.
    #[test]
    fn a_side_in_the_hand_makes_it_wider_by_whole_columns() -> Result<()> {
        for (kind, position, look, place) in [
            (StartMenu::Tile, Edge::Bottom, Look::Islands, StartPlace::Middle),
            (StartMenu::Tile, Edge::Bottom, Look::Base, StartPlace::Tile),
            (StartMenu::Tile, Edge::Left, Look::Islands, StartPlace::Tile),
            (StartMenu::Tile, Edge::Right, Look::Islands, StartPlace::Tile),
            (StartMenu::Pill, Edge::Bottom, Look::Islands, StartPlace::Tile),
            (StartMenu::Pill, Edge::Top, Look::Base, StartPlace::Tile),
            (StartMenu::Pill, Edge::Left, Look::Islands, StartPlace::Tile),
            (StartMenu::Pill, Edge::Bottom, Look::Islands, StartPlace::Middle),
            (StartMenu::Pill, Edge::Top, Look::Islands, StartPlace::Middle),
            (StartMenu::Pill, Edge::Bottom, Look::Base, StartPlace::Middle),
            (StartMenu::Pill, Edge::Right, Look::Islands, StartPlace::Middle),
        ] {
            let mut tried = Tried::new(Settings { position, look, start_place: place, ..of(kind, Style::Work.laid()) }, 1.0, (2200, 1100))?;
            tried.open()?;
            tried.click(Touch::Edit)?;
            let sides: Vec<bool> = tried.seen.bar.touches().iter().filter_map(|t| if let Touch::Side(right) = t.0 { Some(right) } else { None }).collect();
            assert!(!sides.is_empty(), "{kind:?} {position:?}");
            if position.stands() {
                assert_eq!(sides, [position == Edge::Left], "{kind:?} {position:?}");
            } else if place == StartPlace::Middle {
                assert_eq!(sides.len(), 2, "{kind:?} {position:?}: both open");
            }
            for right in sides {
                let was = tried.grid().unwrap().laid.clone();
                let out = if right { 1.0 } else { -1.0 };
                let (x, y) = tried.at(Touch::Side(right));
                assert!(tried.seen.bar.beneath(x, y) == Some(Hit::Found(Some(Pick::Grid(Touch::Side(right))))));
                tried.seen.bar.point(Some((x, y)))?;
                assert!(tried.grid().unwrap().edit.as_ref().unwrap().grips[usize::from(right)].hot);
                assert!(tried.seen.bar.grab(x, y)?.is_some());
                let side = |tried: &Tried| tried.seen.bar.start_at().map(|at| if right { at.x + at.w } else { at.x }).unwrap();
                let from = side(&tried);
                for by in (0..=200).step_by(10).map(|by| by as f32) {
                    assert!(tried.seen.bar.drag(x + out * by, y)?.is_some());
                    tried.turn()?;
                    assert!((side(&tried) - from - out * by).abs() <= 2.0, "{kind:?} {position:?} {right}: {} for {by}", side(&tried) - from);
                    if place == StartPlace::Middle {
                        in_the_middle(&tried);
                    }
                }
                assert!(tried.seen.bar.drop_slider()?);
                tried.turn()?;
                let grid = tried.grid().unwrap();
                assert!(columns(&tried) >= was.columns + 3 && tried.chosen.start_blocks.columns == columns(&tried), "{kind:?} {position:?}: {}", columns(&tried));
                let open = tried.seen.bar.start.as_ref().unwrap();
                assert_eq!(open.at.w, grid.cells.0 * columns(&tried) as f32 - APART + 2.0 * open.edge);
                assert!(grid.laid.iter().all(|b| was.iter().any(|w| w.kind == b.kind && w.h == b.h && w.w <= b.w)));
                // Back in, all of it is where it was.
                while columns(&tried) > was.columns {
                    tried.drag(Touch::Side(right), (-out * 24.0, 0.0))?;
                }
                assert_eq!(tried.grid().unwrap().laid, was);
            }
        }
        Ok(())
    }

    #[test]
    fn what_each_width_had_comes_back_and_undo_knows_of_widths() -> Result<()> {
        for kind in BOTH {
            let mut tried = Tried::new(of(kind, Style::Work.laid()), 1.0, (2200, 1100))?;
            tried.open()?;
            tried.click(Touch::Edit)?;
            let by = |tried: &mut Tried, by| {
                tried.seen.bar.widen_by(&tried.seen.painter, &mut tried.start, by)?;
                tried.turn()
            };
            by(&mut tried, 6)?;
            assert_eq!(columns(&tried), 18);
            tried.click(Touch::Add(Kind::Playing))?;
            tried.drag(Touch::Hold(Kind::Playing), (600.0, -500.0))?;
            let wide = tried.grid().unwrap().laid.clone();
            by(&mut tried, -99)?;
            assert_eq!((columns(&tried), tried.grid().unwrap().laid.len()), (blocks::LEAST, wide.len()));
            by(&mut tried, 11)?;
            assert_eq!(tried.grid().unwrap().laid, wide);
            for (left, blocks) in [(blocks::LEAST, 7), (18, 7), (18, 7), (18, 6), (12, 6)] {
                tried.click(Touch::Undo)?;
                assert_eq!((columns(&tried), tried.grid().unwrap().laid.len()), (left, blocks), "{kind:?}");
            }
            assert_eq!(tried.grid().unwrap().laid, Style::Work.laid());
            // A ready-made one is as wide as it was made for, and wider is still that one; and so is as it comes.
            tried.click(Touch::Templates(true))?;
            tried.click(Touch::Style(Some(Style::Panorama)))?;
            assert_eq!((columns(&tried), tried.chosen.start_blocks.ready()), (23, Some(Style::Panorama)));
            tried.click(Touch::Style(Some(Style::Compact)))?;
            assert_eq!(columns(&tried), 8);
            tried.click(Touch::Style(Some(Style::Leisure)))?;
            by(&mut tried, 4)?;
            assert_eq!((columns(&tried), tried.chosen.start_blocks.ready()), (16, Some(Style::Leisure)));
            tried.click(Touch::Style(None))?;
            assert!(columns(&tried) == 12 && tried.chosen.start_blocks.is_empty());
        }
        Ok(())
    }

    /// On a monitor with no room for it, it is as wide as fits; and what is kept is as it was.
    #[test]
    fn a_smaller_monitor_shows_what_fits_and_changes_nothing() -> Result<()> {
        for kind in BOTH {
            let mut chosen = of(kind, Style::Work.laid());
            chosen.start_blocks.columns = 30;
            let mut tried = Tried::new(chosen.clone(), 1.25, (1366, 768))?;
            tried.open()?;
            assert!((12..30).contains(&columns(&tried)));
            tried.click(Touch::Edit)?;
            // (Nor a press on its side that goes nowhere.)
            if let Some((touch, _)) = tried.seen.bar.touches().into_iter().find(|t| matches!(t.0, Touch::Side(_))) {
                tried.drag(touch, (0.0, 0.0))?;
            }
            tried.click(Touch::Done)?;
            assert_eq!(tried.chosen.start_blocks, chosen.start_blocks);
        }
        Ok(())
    }

    /// Nothing is painted for a side that is dragged but what has other columns to say it in.
    #[test]
    fn as_it_gets_wider_only_the_lists_that_grow_are_made_again() -> Result<()> {
        let mut tried = Tried::new(of(StartMenu::Tile, Style::Balanced.laid()), 1.0, (2200, 1100))?;
        tried.open()?;
        tried.click(Touch::Edit)?;
        let views = |tried: &Tried| tried.grid().unwrap().tiles.iter().map(|t| (t.kind, t.inside.as_ref().unwrap().view.visual().clone())).collect::<Vec<_>>();
        let cells = |tried: &Tried| tried.grid().unwrap().edit.as_ref().unwrap().cells.iter().map(|c| (c.0, c.1.surface.visual().clone())).collect::<Vec<_>>();
        let was = (views(&tried), cells(&tried));
        tried.drag(Touch::Side(true), (200.0, 0.0))?;
        assert!(columns(&tried) > 12 && views(&tried) == was.0);
        let now = cells(&tried);
        assert!(now.len() >= was.1.len() && was.1.iter().all(|cell| now.contains(cell)), "and a wider row has more of them");
        Ok(())
    }

    /// With nothing left to add the shelf says so, as high as it was, and the arrangements are there still; the hint is apart, by the
    /// foot's words.
    #[test]
    fn the_shelf_says_when_it_is_empty() -> Result<()> {
        for kind in BOTH {
            let mut tried = Tried::new(of(kind, Style::Work.laid()), 1.0, (1920, 1400))?;
            tried.open()?;
            tried.click(Touch::Edit)?;
            let edit = |tried: &Tried, of: &dyn Fn(&Edit) -> f32| of(tried.grid().unwrap().edit.as_ref().unwrap());
            let high = edit(&tried, &|e| e.shelf);
            assert!(high > 0.0 && edit(&tried, &|e| e.cells.len() as f32) > 0.0);
            assert_eq!(edit(&tried, &|e| e.hint.as_ref().map_or(0.0, |h| h.0.len() as f32)), 1.0);
            for (kind, _) in Kind::ALL {
                if !tried.seen.bar.has_block(kind) {
                    tried.click(Touch::Add(kind))?;
                }
            }
            assert_eq!((edit(&tried, &|e| e.shelf), edit(&tried, &|e| e.cells.len() as f32)), (high, 0.0));
            assert!(edit(&tried, &|e| e.none.iter().len() as f32) == 1.0 && tried.seen.bar.touches().iter().any(|t| t.0 == Touch::Templates(true)));
            tried.seen.bar.widen_by(&tried.seen.painter, &mut tried.start, -99)?;
            tried.turn()?;
            // The hint never reaches the foot's words.
            let open = tried.seen.bar.start.as_ref().unwrap();
            let hint = open.grid.as_ref().unwrap().edit.as_ref().unwrap().hint.as_ref();
            assert!(hint.is_none_or(|(_, piece)| piece.goes_across() + (piece.surface.size().0 as f32) < open.foot.as_ref().unwrap().goes_across()));
        }
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`): arranged at three widths, at three scales, in the two looks of lumbak's own.
    #[test]
    fn what_the_widths_look_like() -> Result<()> {
        for (scale, look, kind) in [(1.0, Look::Islands, StartMenu::Tile), (1.0, Look::Base, StartMenu::Tile), (1.0, Look::Islands, StartMenu::Pill), (1.25, Look::Islands, StartMenu::Tile), (1.25, Look::Base, StartMenu::Pill), (1.5, Look::Islands, StartMenu::Pill), (1.5, Look::Base, StartMenu::Tile)] {
            let size = ((1920.0 * scale) as i32, (1080.0 * scale) as i32);
            for columns in [8, 12, 18] {
                let mut chosen = Settings { look, start_place: StartPlace::Middle, ..of(kind, Style::Work.laid()) };
                chosen.start_blocks.columns = columns;
                let mut tried = Tried::new(chosen, scale, size)?;
                tried.open()?;
                tried.click(Touch::Edit)?;
                tried.seen.bar.point(Some(tried.at(Touch::Side(true))))?;
                // (In percent: a dot would begin the picture's kind.)
                let name = format!("wide-{kind:?}-{look:?}-{}-{columns}", scale * 100.0);
                crate::bar::seen::looked_at(&tried.seen, &name)?;
                if scale == 1.0 {
                    tried.click(Touch::Templates(true))?;
                    crate::bar::seen::looked_at(&tried.seen, &format!("{name}-templates"))?;
                    tried.typed("c")?;
                    crate::bar::seen::looked_at(&tried.seen, &format!("{name}-found"))?;
                }
            }
        }
        Ok(())
    }

    /// The block of what is playing goes from one source to another as the panel's card does, in a wide block and in a narrow one.
    #[test]
    fn what_plays_goes_across_its_block() -> Result<()> {
        use crate::bar::{Among, sources::tests};
        for (scale, wide) in [(1.0, 7), (1.5, 7), (1.0, 4)] {
            let mut tried = Tried::new(of(StartMenu::Tile, laid(vec![Block { kind: Kind::Playing, x: 0, y: 0, w: wide, h: 3 }, Block { kind: Kind::Pins, x: 0, y: 3, w: 12, h: 4 }])), scale, if scale > 1.0 { (2200, 1500) } else { BIG })?;
            let songs = tests::all();
            tried.mind.sources.among = Among { ids: vec![1, 2, 3, 4], at: 0, sides: [None, Some(songs[1].clone())] };
            tried.open()?;
            for (at, song) in songs.iter().enumerate() {
                let side = |n: Option<usize>| n.and_then(|n| songs.get(n)).cloned();
                tried.mind.sources.among = Among { ids: vec![1, 2, 3, 4], at, sides: [side(at.checked_sub(1)), side(Some(at + 1))] };
                (tried.mind.state.media, tried.mind.cover, tried.mind.played) = (Some(song.track.clone()), song.cover.clone(), song.played);
                tried.mind.home(|home| tried.seen.bar.blocks_say(&tried.seen.painter, home, &mut tried.seen.icons))?;
                assert!(tried.seen.bar.songs().parts.iter().any(|p| p.key == home::Key::Song(song.track.title.clone(), song.track.artist.clone())));
                std::thread::sleep(std::time::Duration::from_millis(500));
                crate::bar::seen::looked_at(&tried.seen, &format!("block-{}-{wide}-{at}", scale * 100.0))?;
                let dot = tried.seen.bar.block_spot(Spot::Source(at)).expect("its dot");
                assert!(tried.seen.bar.hit(dot.x + dot.w / 2.0, dot.y + dot.h / 2.0) == Some(Hit::Home(Spot::Source(at))));
                assert!(tried.seen.bar.has_card() && tried.seen.bar.on_card((dot.x + dot.w / 2.0, dot.y + dot.h / 2.0)));
            }
            tried.seen.bar.card_hold(0.45)?;
            crate::bar::seen::looked_at(&tried.seen, &format!("block-{}-{wide}-halfway", scale * 100.0))?;
        }
        Ok(())
    }

    /// For somebody to look at (`LUMBAK_SHOTS`), and that each opens.
    #[test]
    fn what_they_look_like() -> Result<()> {
        let all = std::env::var_os("LUMBAK_SHOTS").is_some();
        for (look, (kind, name)) in BOTH.into_iter().zip(["tile", "pill"]).enumerate() {
            // (With nobody to look, each in one of the two.)
            for style in Style::ALL.into_iter().enumerate().filter(|(n, _)| all || n % 2 == look).map(|(_, style)| style) {
                let mut tried = Tried::new(Settings { start_blocks: style.menu(), ..of(kind, style.laid()) }, 1.0, (2200, 1100))?;
                tried.open()?;
                crate::bar::seen::looked_at(&tried.seen, &format!("blocks-{name}-{style:?}"))?;
                if style == Style::Leisure {
                    tried.click(Touch::Edit)?;
                    crate::bar::seen::looked_at(&tried.seen, &format!("blocks-{name}-edit"))?;
                }
            }
        }
        // What the day has, with a timer that runs, things to do, a cover and peripherals.
        for kind in BOTH {
            let mut tried = Tried::new(of(kind, blocks::moved(&blocks::with(&blocks::without(&Style::Work.laid(), Kind::Pins).unwrap(), Kind::Playing).unwrap(), Kind::Playing, (0, 2)).unwrap()), 1.0, BIG)?;
            let cover = Icon { w: 8, h: 8, bgra: [30, 90, 220, 255].repeat(64) };
            tried.mind.cover = Some(Arc::new(cover));
            tried.mind.state.timer = Some(lumbak_core::timer::Timer::start(lumbak_core::timer::Kind::Focus, std::time::Duration::from_secs(1500), Instant::now() - std::time::Duration::from_secs(500)));
            ["Buy bread", "Mend the bike", "Answer Ana"].into_iter().for_each(|text| _ = tried.mind.todo.add(text));
            tried.mind.todo.things[0].done = true;
            tried.open()?;
            use lumbak_core::devices::Kind as Of;
            let found = [("Controller", Of::Gamepad, Some(54)), ("Headphones", Of::Audio, Some(12)), ("Mouse", Of::Mouse, Some(90)), ("Keyboard", Of::Keyboard, None)].map(|(name, kind, battery)| lumbak_core::devices::Device { name: name.into(), kind, battery, charging: battery == Some(90), approx: false });
            tried.seen.bar.devices(&tried.seen.painter, &found)?;
            crate::bar::seen::looked_at(&tried.seen, &format!("blocks-day-{kind:?}"))?;
        }
        let mut tried = Tried::new(of(StartMenu::Tile, laid(vec![Block { kind: Kind::Ai, x: 0, y: 0, w: 6, h: 6 }, Block { kind: Kind::Devices, x: 6, y: 0, w: 6, h: 6 }, Block { kind: Kind::Used, x: 0, y: 6, w: 12, h: 3 }])), 1.0, BIG)?;
        tried.open()?;
        crate::bar::seen::looked_at(&tried.seen, "blocks-rest")?;
        drop(tried);
        // The folders and the last files, in blocks as they come and in the least they can be; and with no files.
        for kind in BOTH {
            for (name, blocks) in [("near", vec![(Kind::Places, 0, 0, 7, 5), (Kind::Files, 7, 0, 5, 6)]), ("near-least", vec![(Kind::Files, 0, 0, 4, 4), (Kind::Places, 4, 0, 3, 8), (Kind::Pins, 7, 0, 5, 4)])] {
                let mut tried = Tried::new(of(kind, laid(blocks.into_iter().map(|(kind, x, y, w, h)| Block { kind, x, y, w, h }).collect())), 1.0, BIG)?;
                tried.open()?;
                // (Their icons are those of their kinds, which are read as they are for the user.)
                std::thread::sleep(std::time::Duration::from_millis(700));
                tried.seen.bar.start_icons(&tried.seen.painter, &mut tried.start)?;
                let (x, y) = tried.at(Touch::Hold(Kind::Files));
                tried.seen.bar.point(Some((x, y)))?;
                crate::bar::seen::looked_at(&tried.seen, &format!("blocks-{name}-{kind:?}"))?;
                if name == "near" {
                    tried.seen.bar.near_told(&tried.seen.painter, &mut tried.start, Kind::Files, &[])?;
                    crate::bar::seen::looked_at(&tried.seen, &format!("blocks-near-none-{kind:?}"))?;
                }
            }
        }
        Ok(())
    }
}
