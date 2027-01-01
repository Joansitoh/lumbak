//! The Start menu: a field where one types, what that finds, and a foot with the user and the ways of
//! leaving. With nothing typed, the pinned apps and under them all the apps, by name. One glass that
//! grows out of its tile on the bar and goes back into it.
//!
//! What it shows is the user's to choose (`Settings::start_pins` and those after it): it is as big as what is left.
//!
//! Or, if the user wants it so (`StartMenu::Pill`), no glass of its own: it is part of the pill's panel
//! (home.rs). The field and a row of pins stand over what the panel says and the foot under it, on the pill's
//! glass; what is found, or all the apps, takes the panel's place, and the glass the height that needs.
//!
//! Once the user has arranged it with the pencil in its foot, what is between the field and the foot is blocks: grid.rs.
//!
//! What it finds and in which order is `lumbak_core::search`; what there is to find,
//! `lumbak_platform::programs`, read off the loop the first time the menu opens, and again only if
//! something was installed since. Closed, what is left of the menu is that index and the pins' icons.
//!
//! Each thing in the list is a [`Surface`] of its own, painted when it comes and never again. A key typed
//! paints the field's line and the things it brings; those that stay slide to their new place and those
//! that go fade. The strip they are on ([`Roll`]) is rolled by the compositor, and only what is near what
//! shows is on it. The light under the chosen one and the caret are [`Plate`]s.
use super::*;
use super::row::dock::{COMES, GOES};
use lumbak_compose::{Piece, Roll, Stand, Swing, View};
use lumbak_core::blocks::{self, Laid};
use lumbak_core::buttons;
use lumbak_core::calls::Picture;
use lumbak_core::field::Field;
use lumbak_core::folders;
use lumbak_core::icon_look::Tint as Tinted;
use lumbak_core::offers;
use lumbak_core::search::{Entry, Index, PAGE, Started};
use lumbak_core::settings::{Settings, StartIcon, StartMenu, StartPlace, StartSide};
use lumbak_core::usual;
use lumbak_platform::{power, programs, start_pins};
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Instant;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_SHIFT};

/// What there is to show, and where it goes.
mod known;
mod room;
use room::*;
/// The tile on the bar.
mod tile;
pub(super) use tile::{called, mark};
/// Which menu is open, and all that is asked of it; lumbak's own, and those of the looks, over all that is here: under this
/// module, so that nothing of them has to be shown to the rest.
mod which;
mod own;
mod open;
mod foot;
mod list;
use list::*;
mod ten;
pub(super) use ten::Ten;
mod eight;
pub(super) use eight::Eight;
mod seven;
pub(super) use seven::Seven;
mod pad;
pub(super) use pad::Pad;
/// What those have in common: a column that rolls and its light, the keys, and the user's picture.
mod pane;
pub(super) use pane::Light;
use pane::*;
mod keys;
use keys::*;
mod face;
use face::*;
/// They are played by themselves.
mod trial;
pub use trial::steps;
/// A line one types on.
mod line;
use line::typed;
pub(super) use line::{SELECT_ALL, letter, written};
/// What a right click on a thing of it does.
mod item;
pub(super) use item::told;
pub use item::{asks, file, keep, pretend, tell};
/// What is typed finds.
mod found;
/// The one chosen of what is found, told beside the list.
mod side;
/// Its pins are put in order by hand.
mod pins;
/// And in folders.
mod folder;
pub(super) use folder::Held;
/// In blocks, as the user arranged it.
mod grid;
use grid::Grid;
pub(super) use grid::ago;
pub use grid::{Touch, WIDEST, widens};

const COLUMNS: usize = 6;
/// A pinned app: its cell, and its icon.
const CELL: (f32, f32) = (96.0, 88.0);
/// How many go in a line of the pill's panel, which is narrower. Its row of pins is one line.
const FEW: usize = 5;
const TILE: f32 = 32.0;
const ROW: f32 = 44.0;
/// How many rows show, where there is room for them. As many results are looked for.
const ROWS: f32 = 8.0;
/// The words over a group.
const LABEL: f32 = 32.0;
const FIELD: f32 = 44.0;
const FOOT: f32 = 56.0;
/// A button of the foot.
const DOOR: f32 = 36.0;
const EDGE: f32 = 14.0;
/// Between the field and the list.
const AIR: f32 = 8.0;
/// From a row's side to its icon, and to its name; the field's glass and its text are on the same lines.
const PAD: f32 = 12.0;
const NAME: f32 = 48.0;
/// How softly the lists end where there is more of them.
pub(super) const SOFT: f32 = 28.0;
/// How long the user's name may be in the foot, by how wide the menu is: it never reaches the ways of leaving.
const SIGNED: (f32, f32) = (84.0, 180.0);
const LEAVING: f32 = 356.0;
/// So many pins across, and the rows go in one column more: a longer one would be hard to follow to its end.
const ABREAST: usize = 7;
const ROUND: f32 = 14.0;
/// Darker than a pill's glass: it is there to be read.
const PANE: Color = Color { A: 176, R: 18, G: 20, B: 28 };
const RAISED: Color = Color { A: 17, ..WHITE };
const LIGHT: Color = Color { A: 30, ..WHITE };
/// How much of the accent is under what is selected.
pub(super) const SELECTED: u8 = 96;

/// Something in the menu that a click does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pick {
    /// What the list has in that place.
    Thing(usize),
    /// The user's name.
    Account,
    /// All the apps show in the pill's panel, or go.
    All,
    /// The ways of leaving show, or go.
    Leaving,
    /// Something of its blocks, or its pencil.
    Grid(Touch),
    Power(power::Action),
    /// Something to do with what is chosen, beside what is found.
    Do(offers::Do),
    /// Something of Windows 10's menu.
    Ten(ten::Spot),
    /// Of Windows 8.1's.
    Eight(eight::Spot),
    /// Of Windows 7's.
    Seven(seven::Spot),
    /// Of macOS'.
    Pad(pad::Spot),
    /// Of the open folder's card: an app, by its place; its name; and anywhere out of it.
    In(usize),
    Name,
    Out,
}

/// What the menu asks for: it can do none of this itself.
#[derive(Clone, PartialEq, Debug)]
pub enum Ask {
    Close,
    /// Start that ([`Start::start`]).
    Start(String),
    /// The same as administrator: Windows asks the user. And show where it is, in its folder.
    Elevate(String),
    Place(String),
    /// And what Windows says of that app.
    Details(String),
    /// The user's page in Windows' settings.
    Account,
    /// Open that: a folder of the user's, or Windows' settings.
    Open(&'static str),
    /// Open that file, or that folder: a path of the user's, which is nothing to write down.
    File(String),
    /// Do that with a file or a folder of the user's.
    With(offers::Do, String),
    /// Pin that, or unpin it ([`keep`]): nothing is asked of the PC, and the menu stays.
    Keep(offers::Do, String),
    Power(power::Action),
    /// Empty the recycle bin: Windows asks the user first.
    Empty,
}

// ---- What is known with the menu closed

/// What the menu goes by, on whatever bar it opens.
pub struct Start {
    index: Index,
    /// What `programs::stamp` said when it was read; none before the first time.
    stamp: Option<u64>,
    /// And `start_pins::stamp`, of Windows' own pins.
    windows: Option<u64>,
    reading: bool,
    started: Started,
    data: PathBuf,
    user: String,
    /// Each pinned app and its name; and after so many of them, the most used.
    pins: Vec<(String, String)>,
    pinned: usize,
    /// The bar's pins ([`Start::on_bar`]).
    on_bar: Vec<String>,
    folding: folder::Folding,
    /// How big the tiles are that aren't of the usual size (`State::tile_sizes`).
    sizes: Vec<(String, lumbak_core::tiles::Size)>,
    /// Windows 10's tiles are not pins: with none, the usual apps are lent to them.
    pub(super) lent: bool,
    /// The user's folders and last files, for the blocks that have them.
    near: grid::Known,
    /// The pinned ones show.
    shows: bool,
    icons: Icons,
    /// How big, in px, those are that go when the menu shuts, a pin's too: they are shown beside what is found.
    big: u32,
    hunt: found::Hunt,
    /// The option of lumbak's own that was chosen, and the monitor the settings are to open on.
    led: Option<(super::sheet::seek::Found, RECT)>,
    /// What the workers call when the index is read, and when an icon is.
    tell: [fn(); 2],
    timing: bool,
}

// ---- Where things go

/// What is in a place of the list.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Key {
    /// The words over the pinned apps, over the most used, and over all of them.
    Pinned,
    Used,
    All,
    /// Nothing is found; or it can't be told yet.
    Nothing,
    Reading,
    /// By its place among the pins and the most used (`Start::pins`).
    Pin(usize),
    /// By its place in the index.
    Thing(usize),
    /// Only in Windows 10's: one of the most used, before all the apps; by its place in the index too.
    Often(usize),
    /// Only in Windows 10's: the letter over the apps from that one on.
    Letter(usize),
    /// Only in macOS': the name of a group, and whether there is more of it to show, or less.
    Shelf(pad::Shelf, Option<bool>),
    /// Only in Windows 7's: a folder of all the programs, by the place in the index of the first in it.
    Folder(usize),
    /// Only in blocks: the name of one, over what it lists; a folder or a file of the user's, by its place there; and that there is
    /// no file.
    Block(blocks::Kind),
    Near(blocks::Kind, usize),
    NoFiles,
    /// An app of the open folder, by its place in it.
    In(usize),
    /// None that shows: an app that has gone into the folder at that place, to be so many in it.
    Kept(usize, usize),
}

/// A place of the list, in px from the strip's top left corner.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Place {
    key: Key,
    at: Shape,
}

/// The sizes of the list, in px of its screen.
#[derive(Clone, Copy)]
struct Room {
    /// All the way across, and how many pins go in that.
    wide: f32,
    columns: usize,
    cell: (f32, f32),
    row: f32,
    label: f32,
    round: f32,
    /// How much of the strip shows.
    high: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Left,
    Right,
    Up,
    Down,
}

// ---- What is on the glass

/// Something of the list, painted.
struct Thing {
    key: Key,
    at: Shape,
    /// Its icon (on its face), or none yet: it comes in when it has been read.
    icon: Option<Surface>,
    face: Surface,
    /// What its icon is on, and takes its colour, in Windows 8.1's; and in all, what an app of a folder has apart from its icon.
    ground: Option<eight::Ground>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum List {
    /// A line of pins, with the pill's panel under it.
    Row,
    /// The pins and all the apps.
    All,
    /// The user's blocks, which have their own.
    Blocks,
    Found,
}

/// What the list says now.
struct Page {
    list: List,
    places: Vec<Place>,
    /// How long the strip is.
    long: f32,
    chosen: Option<usize>,
    things: Vec<Thing>,
    light: Plate,
    roll: Roll,
}

/// Where the menu and its parts are, with the options there are.
struct Frame {
    /// From its sides to what it says, and from its top to the list.
    edge: f32,
    top: f32,
    room: Room,
    at: Shape,
}

/// The menu while it is open.
pub(super) struct Open {
    /// (In the pill's panel, that is where the pill is: `Bar::start_at`.)
    pub at: Shape,
    room: Room,
    /// From the glass's sides to what it says, and from its top to the list.
    edge: f32,
    top: f32,
    field: Field,
    /// Enter came before there was anything to choose from: it is done when there is.
    hurry: bool,
    /// All the apps were asked for, in the pill's panel. (The other one always has them.)
    all: bool,
    /// Whether the foot offers the ways of leaving.
    leaving: bool,
    /// Where the pointer was last, to know a move from a list that changed under it.
    near: Option<(f32, f32)>,
    /// The button of the foot that is lit, and whether the keys lit it: only then is Enter for it.
    hot: Option<Pick>,
    keyed: bool,
    /// The foot's buttons, from the left, counted down from the glass's foot.
    doors: Vec<(Shape, Pick)>,
    writing: Text,
    /// How high the view is, of which only as much as the list takes shows (`Bar::reframe`).
    full: f32,
    // In the order they go.
    page: Page,
    /// The one chosen of what is found, told beside it; and what is waited for to tell of it.
    side: Option<side::Side>,
    rest: Option<side::Rest>,
    /// The user's blocks, if they have arranged them.
    grid: Option<Grid>,
    glow: Plate,
    caret: Plate,
    line: Piece,
    /// The foot: its buttons, who the user is, and the line over it. Each only if there is something to say.
    foot: Option<Piece>,
    who: Option<Piece>,
    rule: Option<Plate>,
    view: View,
    /// What the field is on.
    ground: Plate,
    /// Its sign.
    sign: Surface,
    /// Holds those and the view: they stay at the top.
    plate: Piece,
    stand: Stand,
    /// None: it is in the pill's.
    glass: Option<Glass>,
}

#[cfg(test)]
mod tests;
