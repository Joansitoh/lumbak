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
//! row that turns (apps/carousel.rs). A side of the menu makes it wider, by whole columns: the blocks are as big as they were,
//! and flow. What is done is kept at once, and can be undone until it is done with.
mod rings;
mod near;
mod pictures;
mod names;
mod frame;
mod fill;
mod edit;
mod shelf;
mod input;
mod hand;
mod says;
pub use near::Known;
pub(super) use names::named;
use names::{styled, told, widget_of};
pub(super) use shelf::on_shelf;
pub(in crate::bar) use near::ago;

use super::*;
use crate::bar::apps::carousel::{Carousel, On, Sizes, Told};
use crate::bar::main_pill::cover::Art;
use crate::bar::main_pill::sources::Glow;
use crate::bar::{home, quick, widget};
use crate::feeds::mixer::Playing;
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

impl Grid {
    fn place(&self, b: &Block) -> Shape {
        placed(b, self.cells, self.apart, self.round)
    }

    /// The ring and the light are over all the blocks.
    fn on_top(&self) -> Result<()> {
        let all = self.roll.visual().Children()?;
        for plate in self.edit.iter().map(|e| &e.ring).chain([&self.light]) {
            all.Remove(plate.visual())?;
            all.InsertAtTop(plate.visual())?;
        }
        Ok(())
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
        let tile = self.tiles.iter().rev().find(|t| t.at.has(x, y))?;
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
            Has::List(page, _) => page.places.iter().position(|p| p.can_be_chosen() && p.at.has(x, y)).map(|i| Hit::Found(Some(Pick::Grid(Touch::Thing(tile.kind, i))))),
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
        let within = |s: &Shape| s.has(x - at.x, y - at.y - at.h);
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

#[cfg(test)]
mod tests;
