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
//! Once the user has arranged it with the pencil in its foot, what is between the field and the foot is blocks: start_blocks.rs.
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
use super::dock::{COMES, GOES};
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

/// Windows 10's, over all that is here: under this module, so that nothing of it has to be shown to the rest.
#[path = "start10.rs"]
mod start10;
pub(super) use start10::{Light, Ten, start7::Seven};
#[path = "start81.rs"]
mod start81;
pub(super) use start81::Eight;
#[path = "start_pad.rs"]
mod pad;
pub(super) use pad::Pad;
/// What a right click on a thing of it does.
#[path = "start_item.rs"]
mod item;
pub(super) use item::told;
pub use item::{asks, file, keep, pretend, tell};
/// What is typed finds.
#[path = "start_found.rs"]
mod found;
/// The one chosen of what is found, told beside the list.
#[path = "start_side.rs"]
mod side;
/// Its pins are put in order by hand.
#[path = "start_order.rs"]
mod pins;
/// And in folders.
#[path = "start_folder.rs"]
mod folder;
pub(super) use folder::Held;
/// In blocks, as the user arranged it.
#[path = "start_blocks.rs"]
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
    Ten(start10::Spot),
    /// Of Windows 8.1's.
    Eight(start81::Spot),
    /// Of Windows 7's.
    Seven(start10::start7::Spot),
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

/// What the workers have read and nobody has taken in yet.
static READ: Mutex<Read> = Mutex::new(Read { index: None, user: None, windows: None });
/// Windows is being asked what its own Start has pinned: if it takes its time, no other worker waits behind.
static ASKING: AtomicBool = AtomicBool::new(false);

struct Read {
    /// And what `programs::stamp` said then. None: the one there is still is right.
    index: Option<(u64, Index)>,
    user: Option<String>,
    /// What Windows' own Start has pinned, and what `start_pins::stamp` said then.
    windows: Option<(u64, Vec<(String, String)>)>,
}

/// Those that every Windows has: Windows 10's tiles when nothing is pinned, which would be an empty place.
// ponytail: one of these that was taken off the PC shows until the apps are read; then it is left out.
const USUAL: [&str; 7] = [
    r"shell:AppsFolder\Microsoft.Windows.Explorer",
    r"shell:AppsFolder\MSEdge",
    r"shell:AppsFolder\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel",
    r"shell:AppsFolder\Microsoft.WindowsStore_8wekyb3d8bbwe!App",
    r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
    r"shell:AppsFolder\Microsoft.WindowsNotepad_8wekyb3d8bbwe!App",
    r"shell:AppsFolder\Microsoft.Paint_8wekyb3d8bbwe!App",
];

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

impl Start {
    pub fn new(data: PathBuf, tell: [fn(); 2], timing: bool) -> Self {
        let started = Started::load(&data);
        Start { index: Index::default(), stamp: None, windows: None, reading: false, started, data, user: String::new(), pins: Vec::new(), pinned: 0, on_bar: Vec::new(), folding: Default::default(), sizes: Vec::new(), lent: false, near: Default::default(), shows: true, icons: Icons::new(), big: 0, hunt: Default::default(), led: None, tell, timing }
    }

    /// For tests: one that knows no app, and never looks for those of the PC.
    #[cfg(test)]
    pub(super) fn of_nobody() -> Self {
        Start { reading: true, ..Start::new(PathBuf::new(), [|| {}, || {}], false) }
    }

    /// The same with these, by key and name.
    #[cfg(test)]
    pub(super) fn of_these(apps: impl Iterator<Item = (String, String)>, icons: super::Icons) -> Self {
        let items = apps.map(|(key, name)| lumbak_core::search::Item { name, key, ..Default::default() }).collect();
        Start { index: Index::new(items), stamp: Some(0), icons, ..Start::of_nobody() }
    }

    /// Read what there is to find, if it may have changed, off this thread. `shelved`: and the folders the apps are in,
    /// which only Windows 7's menu has. `windows`: and what Windows' own Start has pinned.
    fn read(&mut self, shelved: bool, windows: bool) {
        if std::mem::replace(&mut self.reading, true) {
            return;
        }
        let (known, had, tell, timing) = (self.stamp, self.windows, self.tell[0], self.timing);
        std::thread::spawn(move || {
            let begun = Instant::now();
            // (With the folders it is another reading: a change of look asks for it.)
            let stamp = programs::stamp() ^ u64::from(shelved);
            if known != Some(stamp) {
                let mut items = programs::read(shelved);
                if !items.iter().any(|i| i.key.starts_with(PAGE)) {
                    items.extend(usual::pages(crate::lang::spanish()));
                }
                let read = begun.elapsed();
                let index = Index::new(items);
                if timing {
                    let (all, apps) = (index.entries().len(), index.apps().len());
                    eprintln!("start: {apps} apps and {} settings read in {:.1} ms, index of {:.1} KB in {:.1} ms", all - apps, ms(read), index.bytes() as f64 / 1024.0, ms(begun.elapsed() - read));
                }
                // None at all: the shell didn't answer. What was known stays, and it is asked again.
                if !index.apps().is_empty() {
                    READ.lock().unwrap().index = Some((stamp, index));
                }
            }
            tell();
            // (After the apps, and not again until Windows' file is another.)
            if windows && !ASKING.swap(true, Relaxed) {
                let (begun, stamp) = (Instant::now(), start_pins::stamp());
                if let Some(stamp) = stamp.filter(|s| had != Some(*s))
                    && let Some(pins) = start_pins::read()
                {
                    if timing {
                        eprintln!("start: {} apps pinned in Windows' own, read in {:.1} ms", pins.len(), ms(begun.elapsed()));
                    }
                    READ.lock().unwrap().windows = Some((stamp, pins));
                    tell();
                }
                ASKING.store(false, Relaxed);
            }
            if known.is_none() {
                let user = programs::user();
                READ.lock().unwrap().user = Some(user);
                tell();
            }
        });
    }

    /// What stands before all the apps: the pins, and the most used that are not among those that show, a line
    /// of them. Whether a place has another app than it had. (The pins are as the bar's buttons: each folder is one.)
    fn gather(&mut self, pins: &[String], chosen: &Settings, line: usize) -> bool {
        self.shows = chosen.start_pins;
        // (Windows 7's list and Vista's are plain ones: each app of a folder has its row.)
        let plain = if matches!(chosen.look, lumbak_core::settings::Look::Windows7 | lumbak_core::settings::Look::WindowsVista) { folders::unfold(pins) } else { Vec::new() };
        let pins = if plain.is_empty() { pins } else { &plain };
        let known = |key: &str| self.index.find(key);
        // Windows 10's has the pins alone, and with none the usual apps; its most used are in its list (`often`).
        self.lent = chosen.look.flat() && pins.is_empty();
        let named = |key: &str| self.named(key);
        let mut now: Vec<(String, String)> = pins.iter().map(|key| named(key)).collect();
        if self.lent {
            now = USUAL.into_iter().filter(|key| self.stamp.is_none() || known(key).is_some()).map(named).collect();
        } else if chosen.start_used && !chosen.look.flat() {
            // One that is no longer there is left out, once that can be told.
            let wanted = |key: &str| !(self.shows && pins.iter().flat_map(|p| folders::inside(p)).any(|p| p.eq_ignore_ascii_case(key))) && (self.stamp.is_none() || known(key).is_some());
            now.extend(self.started.often(line, wanted).into_iter().map(named));
        }
        self.pinned = pins.len();
        let was = std::mem::replace(&mut self.pins, now);
        self.unfold(was);
        let [pins, inside] = &self.folding.was;
        pins.iter().zip(&self.pins).chain(inside.iter().zip(&self.folding.inside)).any(|(a, b)| a.0 != b.0 || folders::is(&a.0) && a.1 != b.1)
    }

    /// That app, or that folder, and what it is called.
    fn named(&self, key: &str) -> (String, String) {
        let name = if folders::is(key) { self.folder_name(key) } else { self.index.find(key).map_or_else(|| wins::name(key, None), |i| self.index.entries()[i].name.to_string()) };
        (key.to_string(), name)
    }

    /// The apps started most from the menu, by their place in the index: Windows 10's list has them before all.
    pub(super) fn often(&self, most: usize) -> Vec<usize> {
        self.started.often(most, |key| self.index.find(key).is_some()).into_iter().filter_map(|key| self.index.find(key)).collect()
    }

    /// Of those, the ones that show: the pins, and the most used.
    fn ahead(&self) -> [Range<usize>; 2] {
        [0..if self.shows { self.pinned } else { 0 }, self.pinned..self.pins.len()]
    }

    /// For a trial with nothing started yet: some of the apps there are, as if they had been. Nothing is written.
    pub fn pretend_used(&mut self) {
        for (n, app) in self.index.apps().iter().step_by(9).take(8).enumerate() {
            (0..8 - n).for_each(|_| self.started.add("", &app.key));
        }
    }

    /// Take in what was read, and what was found of what is typed. If what there is to find is other: whether what is
    /// painted may be called as something else is now.
    pub fn came(&mut self) -> Option<bool> {
        let found = self.found();
        let (index, user) = {
            let mut read = READ.lock().unwrap();
            (read.index.take(), read.user.take())
        };
        self.reading &= found; // (it may have been only that)
        if let Some(user) = user {
            self.user = user;
        }
        self.hunt.only = found && index.is_none();
        let other = index.map(|(stamp, index)| {
            self.index = index;
            self.stamp.replace(stamp).is_some()
        });
        other.or(found.then_some(false))
    }

    /// What Windows' own Start has pinned, if it was read since the last time.
    pub fn windows_came(&mut self) -> Option<Vec<(String, String)>> {
        let (stamp, pins) = READ.lock().unwrap().windows.take()?;
        self.windows = Some(stamp);
        Some(pins)
    }

    /// Those are not wanted: when they are again, they are read again.
    pub fn windows_forgotten(&mut self) {
        self.windows = None;
    }

    /// The menu is closed: of the icons, those of the pins stay for the next time.
    pub fn rest(&mut self) {
        self.call_off();
        self.fold();
        self.icons.arrived();
        let (pins, big) = (&self.pins, self.big);
        self.icons.have.retain(|(app, px, _), _| *px != big && pins.iter().any(|p| folders::inside(&p.0).any(|p| p == app)));
    }

    /// The user's own icons changed (`own_icons`): of that app, or of any.
    pub fn icons_again(&mut self, app: Option<&str>) {
        self.icons.again(|key| app.is_none_or(|app| lumbak_core::own_icons::same(app, &key.0)), self.tell[1]);
    }

    /// Start what [`Ask::Start`] names, and remember what had been typed for it.
    pub fn start(&mut self, key: &str, typed: &str) {
        programs::start(key);
        self.started.add(typed, key);
        self.save();
    }

    /// Write down what is started, off this thread.
    fn save(&self) {
        let (started, data) = (self.started.clone(), self.data.clone());
        std::thread::spawn(move || {
            _ = std::fs::create_dir_all(&data);
            if let Err(e) = started.save(&data) {
                eprintln!("lumbak: what was started wasn't written down: {e}");
            }
        });
    }
}

fn ms(t: std::time::Duration) -> f64 {
    t.as_secs_f64() * 1e3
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

impl Place {
    fn can_be_chosen(&self) -> bool {
        matches!(self.key, Key::Pin(_) | Key::In(_) | Key::Thing(_) | Key::Often(_) | Key::Folder(_) | Key::Near(..))
    }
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

impl Room {
    fn line(&self, key: Key, y: f32, h: f32) -> Place {
        Place { key, at: Shape { x: 0.0, y, w: self.wide, h, r: self.round } }
    }

    /// How many rows go side by side.
    fn abreast(&self) -> usize {
        self.columns.div_ceil(ABREAST)
    }

    /// The row at that column and line of them, from `y` down.
    fn cell_of(&self, key: Key, (column, line): (usize, usize), y: f32) -> Place {
        let all = self.abreast() as f32;
        let from = |n: usize| (self.wide * n as f32 / all).round();
        Place { key, at: Shape { x: from(column), y: y + self.row * line as f32, w: from(column + 1) - from(column), h: self.row, r: self.round } }
    }

    /// Those from `y` down, one beside another before the next line. Where they end.
    fn rows(&self, places: &mut Vec<Place>, keys: impl ExactSizeIterator<Item = Key>, y: f32) -> f32 {
        let (n, all) = (keys.len(), self.abreast());
        places.extend(keys.enumerate().map(|(i, key)| self.cell_of(key, (i % all, i / all), y)));
        y + self.row * n.div_ceil(all) as f32
    }

    /// Those of `Start::pins`, in lines from `y` down. Where they end.
    fn grid(&self, places: &mut Vec<Place>, some: Range<usize>, y: f32) -> f32 {
        self.cells(places, some, Key::Pin, y)
    }

    fn cells(&self, places: &mut Vec<Place>, some: Range<usize>, key: fn(usize) -> Key, y: f32) -> f32 {
        let ((w, h), first) = (self.cell, some.start);
        let lines = some.len().div_ceil(self.columns);
        places.extend(some.map(|i| {
            let n = i - first;
            Place { key: key(i), at: Shape { x: w * (n % self.columns) as f32, y: y + h * (n / self.columns) as f32, w, h, r: self.round } }
        }));
        y + h * lines as f32
    }

    /// The first pins, in one line with no words over it, and the most used in another. And how high they are.
    fn row(&self, [pins, used]: [Range<usize>; 2]) -> (Vec<Place>, f32) {
        let mut places = Vec::new();
        let mut y = self.grid(&mut places, pins.start..pins.end.min(self.columns), 0.0);
        if !used.is_empty() {
            places.push(self.line(Key::Used, y, self.label));
            y = self.grid(&mut places, used, y + self.label);
        }
        (places, y)
    }

    /// With nothing typed: the pins, the most used, and under them the apps. And how long the strip is.
    fn home(&self, ahead: [Range<usize>; 2], apps: usize) -> (Vec<Place>, f32) {
        let (mut places, mut y) = (Vec::new(), 0.0);
        for (words, some) in [Key::Pinned, Key::Used].into_iter().zip(ahead) {
            if !some.is_empty() {
                places.push(self.line(words, y, self.label));
                y = self.grid(&mut places, some, y + self.label);
            }
        }
        if apps > 0 {
            places.push(self.line(Key::All, y, self.label));
            y += self.label;
            y = self.rows(&mut places, (0..apps).map(Key::Thing), y);
        }
        (places, y)
    }

    /// How many of what is found show.
    fn most(&self) -> usize {
        (self.high / self.row) as usize * self.abreast()
    }

    /// With something typed: what it found, the best first; down the first column, and then down the next.
    fn results(&self, found: &[usize], read: bool) -> (Vec<Place>, f32) {
        let empty = if read { Key::Nothing } else { Key::Reading };
        match found {
            [] => (vec![self.line(empty, 0.0, self.high)], self.high),
            _ => {
                let down = if self.abreast() > 1 { ((self.high / self.row) as usize).max(1) } else { found.len() };
                (found.iter().enumerate().map(|(n, i)| self.cell_of(Key::Thing(*i), (n / down, n % down), 0.0)).collect(), self.row * found.len().min(down) as f32)
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Left,
    Right,
    Up,
    Down,
}

/// Where an arrow goes from `from`: the next one that way, in the line it is on or in the nearest one
/// above or below, and there the closest. From nowhere, down is the first. None: it stays.
fn toward(places: &[Place], from: Option<usize>, way: Way) -> Option<usize> {
    let all = || places.iter().enumerate().filter(|p| p.1.can_be_chosen());
    let Some(from) = from else {
        return all().next().filter(|_| way == Way::Down).map(|p| p.0);
    };
    let at = places[from].at;
    let middle = |s: Shape| s.x + s.w / 2.0;
    // How far up or down, and then how far aside: whole px, so that they can be compared.
    let far = |s: Shape| ((s.y - at.y).abs() as i32, (middle(s) - middle(at)).abs() as i32);
    let there = |s: Shape| match way {
        Way::Left => s.y == at.y && s.x < at.x,
        Way::Right => s.y == at.y && s.x > at.x,
        Way::Up => s.y < at.y,
        Way::Down => s.y > at.y,
    };
    all().filter(|p| there(p.1.at)).min_by_key(|p| far(p.1.at)).map(|p| p.0)
}

/// How far down the strip has to be to show all of `at`, moving it as little as can be. The first ones
/// bring the words over them.
fn shows(at: Shape, down: f32, room: &Room, first: bool) -> f32 {
    if first {
        return 0.0;
    }
    down.clamp((at.y + at.h - room.high).max(0.0), at.y.max(0.0))
}

/// Where Tab goes among the `n` buttons of the foot, or Shift+Tab (`back`), from one or from the list (none):
/// through all of them and to the list again.
fn tab(at: Option<usize>, n: usize, back: bool) -> Option<usize> {
    match (at, back) {
        (None, false) => (n > 0).then_some(0),
        (None, true) => n.checked_sub(1),
        (Some(i), false) => Some(i + 1).filter(|i| *i < n),
        (Some(i), true) => i.checked_sub(1),
    }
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
    ground: Option<start81::Ground>,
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

impl Page {
    /// The light goes under that one, or out.
    fn choose(&mut self, to: Option<usize>) -> Result<()> {
        let lit = self.chosen.is_some();
        if let Some(i) = to {
            let at = self.places[i].at;
            match lit {
                true if at != self.light.to() => self.light.go(at)?,
                true => {}
                false => self.light.put(at)?, // it was out: it appears there
            }
        }
        if to.is_some() != lit {
            self.light.fade(if to.is_some() { 1.0 } else { 0.0 })?;
        }
        self.chosen = to;
        Ok(())
    }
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

impl Open {
    pub fn look(&self, screen: &Screen, look: Look) -> Result<()> {
        self.glass.as_ref().map_or(Ok(()), |glass| glass.look(screen, look))
    }

    /// Where that button of the foot is, down from the glass's foot; whether all the apps show; and whether the foot has the ways
    /// of leaving.
    pub fn door(&self, pick: Pick) -> Option<Shape> {
        self.doors.iter().find(|d| d.1 == pick).map(|d| d.0)
    }

    pub fn all_show(&self) -> bool {
        self.all
    }

    pub fn leaving(&self) -> bool {
        self.leaving
    }

    /// What it is part of.
    pub fn panel(&self) -> Panel {
        if self.glass.is_some() { Panel::Start } else { Panel::Home }
    }

    /// How high the pill is with a list in the place of what its panel says; none while that shows.
    pub fn instead(&self) -> Option<f32> {
        (self.page.list != List::Row || self.grid.is_some()).then_some(self.at.h)
    }

    /// What the list has to say.
    fn list(&self) -> List {
        match () {
            _ if !self.field.text().is_empty() => List::Found,
            _ if self.all => List::All,
            _ if self.grid.is_some() => List::Blocks,
            _ if self.glass.is_some() => List::All,
            _ => List::Row,
        }
    }

    /// And what goes in it: its places, and how long it is.
    fn places(&self, start: &mut Start) -> (Vec<Place>, f32) {
        match self.list() {
            List::Row => self.room.row(start.ahead()),
            List::Blocks => (Vec::new(), 0.0),
            List::All => self.room.home(start.ahead(), start.index.apps().len()),
            List::Found => {
                // (That there is nothing is said across all of it.)
                let room = self.room.beside().map_or(self.room, |both| both.0);
                let found = start.results(self.field.text(), room.most());
                if found.is_empty() { self.room } else { room }.results(&found, start.knows())
            }
        }
    }

    /// The light goes under that button of the foot, or out. `keyed`: the keys took it there.
    fn glow(&mut self, door: Option<Pick>, keyed: bool) -> Result<()> {
        self.keyed = keyed && door.is_some();
        if door == self.hot {
            return Ok(());
        }
        if let Some((at, _)) = self.doors.iter().find(|d| Some(d.1) == door) {
            if self.hot.is_some() { self.glow.go(*at)? } else { self.glow.put(*at)? }
        }
        if door.is_some() != self.hot.is_some() {
            self.glow.fade(if door.is_some() { 1.0 } else { 0.0 })?;
        }
        self.hot = door;
        Ok(())
    }

    /// What is at that point, with the glass at `at`.
    pub fn pick(&self, at: Shape, x: f32, y: f32) -> Option<Pick> {
        let (x, y) = (x - at.x, y - at.y);
        let within = |s: &Shape, x: f32, y: f32| x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h;
        if let Some((_, pick)) = self.doors.iter().find(|(s, _)| within(s, x, y - at.h)) {
            return Some(*pick);
        }
        let (left, down) = (self.edge, y - self.top);
        if down < 0.0 || down >= self.room.high {
            return None;
        }
        if let Some(row) = self.side_pick(x - left, down) {
            return Some(row);
        }
        let y = down + self.page.roll.to();
        self.page.places.iter().position(|p| p.can_be_chosen() && within(&p.at, x - left, y)).map(Pick::Thing)
    }

    /// Go back into `to`, fading; or only fade, for the pill to say what it says. Keep it until it has gone.
    pub fn leave(&self, to: Shape, flat: bool) -> Result<()> {
        let Some(glass) = &self.glass else { return leave(self.stand.visual()) };
        if !flat {
            glass.go_as(to, Swing::like(GOES))?;
            return glass.fade(0.0);
        }
        glass.sink(to)?;
        lumbak_compose::leave_in(self.stand.visual(), 160)
    }
}

/// The tile under lumbak's own mark, and its rim.
const MASCOT_TILE: Color = Color { A: 255, R: 58, G: 60, B: 70 };
const MASCOT_RIM: Color = Color { A: 255, R: 92, G: 95, B: 110 };

/// What each mark is, for who rests on it.
pub(super) fn called(icon: StartIcon) -> &'static str {
    match icon {
        StartIcon::Tiles => crate::say("Rounded panes", "Ventanas redondeadas"),
        StartIcon::Windows => crate::say("Windows", "Windows"),
        StartIcon::Dots => crate::say("Dots", "Puntos"),
        StartIcon::Lumbak => "lumbak",
        StartIcon::Circle => crate::say("Circle", "Círculo"),
        StartIcon::Own => crate::say("Choose a picture…", "Elegir una imagen…"),
    }
}

/// The tile's mark in a square of `side` px: the boxes it is made of, to be filled.
pub(super) fn mark(icon: StartIcon, x: f32, y: f32, side: f32, scale: f32) -> Vec<(Shape, Color)> {
    // So many boxes a line, as big as they fit with `gap` between them; in the middle of the square, but the first
    // mark, which stands where it always has.
    let grid = |n: usize, gap: f32, r: f32| {
        let one = ((side - gap * (n - 1) as f32) / n as f32).floor();
        let over = if icon == StartIcon::Tiles { 0.0 } else { ((side - one * n as f32 - gap * (n - 1) as f32) / 2.0).round() };
        (0..n * n).map(move |i| Shape { x: x + over + (i % n) as f32 * (one + gap), y: y + over + (i / n) as f32 * (one + gap), w: one, h: one, r })
    };
    let px = |v: f32| (v * scale).round().max(1.0);
    match icon {
        StartIcon::Tiles => grid(2, px(1.5), (1.5 * scale).round()).map(|at| (at, WHITE)).collect(),
        StartIcon::Windows => grid(2, px(1.0), 0.0).map(|at| (at, WHITE)).collect(),
        StartIcon::Dots => grid(3, px(2.5), side).map(|at| (at, WHITE)).collect(),
        // The L's foot is the last line of three; its first box is the foot of the L's stem.
        // lumbak's own (`assets/brand`): a bar with two eyes, and a line under where it looks, on a tile as big as an
        // app's icon, which has the square in its middle. The drawing is 24 across; the tile 32, and its rim shows it
        // on dark glass. (`scripts/icon.ps1` draws the same for the file.)
        StartIcon::Lumbak => {
            let big = (side * ICON / GLYPH).round();
            let (x, y, rim) = (x - ((big - side) / 2.0).round(), y - ((big - side) / 2.0).round(), px(1.0));
            let (k, left) = (big * 26.0 / 32.0 / 24.0, big * 3.0 / 32.0);
            let top = y + (big - 12.9 * k) / 2.0;
            let eye = |at: f32| (Shape { x: x + left + at * k, y: top + 2.9 * k, w: 2.0 * k, h: 4.2 * k, r: k }, MASCOT_TILE);
            vec![
                (Shape { x, y, w: big, h: big, r: big * 0.225 }, MASCOT_RIM),
                (Shape { x: x + rim, y: y + rim, w: big - 2.0 * rim, h: big - 2.0 * rim, r: big * 0.225 - rim }, MASCOT_TILE),
                (Shape { x: x + left, y: top, w: 24.0 * k, h: 10.0 * k, r: 2.7 * k }, WHITE),
                eye(12.5),
                eye(17.5),
                (Shape { x: x + left + 12.0 * k, y: top + 11.4 * k, w: 8.0 * k, h: 1.5 * k, r: 0.75 * k }, WHITE),
            ]
        }
        StartIcon::Circle => vec![(Shape { x, y, w: side, h: side, r: side / 2.0 }, WHITE)],
        // (A picture, not boxes: [`Bar::paint_flag`]. Until it is here, or if it is gone, the first mark is.)
        StartIcon::Own => mark(StartIcon::Tiles, x, y, side, scale),
    }
}

impl Bar {
    /// The tile it comes out of and goes back into.
    pub(super) fn start_tile(&self) -> Shape {
        let apps = self.shapes()[2];
        let from = self.run(apps).0;
        self.with_run(apps, if self.flat() { (from, self.span(Hit::Start).map_or(0.0, |s| s.w)) } else { (from + self.start_from(), self.px(self.slot())) })
    }

    /// Whether the Start menu is part of the pill's panel.
    pub fn start_in_pill(&self) -> bool {
        self.chosen.start_menu == StartMenu::Pill && !self.ten_look()
    }

    /// Whether the Start menu shows, on a glass of its own or on the pill's.
    pub fn starting(&self) -> bool {
        self.start.is_some() || self.ten.is_some() || self.eight.is_some() || self.seven.is_some() || self.pad.is_some()
    }

    /// Where the menu is, while it shows.
    pub(super) fn start_at(&self) -> Option<Shape> {
        self.start.as_ref().map(|open| if open.glass.is_some() { open.at } else { self.panel_at(Panel::Home) }).or_else(|| self.ten_at()).or_else(|| self.eight_at()).or_else(|| self.seven_at()).or_else(|| self.pad_at())
    }

    /// The end of the apps the tile is at: as chosen, or as it would be let go now. (Windows' looks have it where that Windows had it.)
    pub(super) fn start_end(&self) -> StartSide {
        if self.flat() { StartSide::Start } else { self.start_held().unwrap_or(self.chosen.start_side) }
    }

    /// From the side of the apps' pill to the first app, and from the last one to the other side: the tile goes there, at its end.
    pub(super) fn first(&self) -> f32 {
        self.skin().map_or_else(|| self.beyond(StartSide::Start), |skin| skin.sizes.first)
    }

    pub(super) fn last(&self) -> f32 {
        self.beyond(StartSide::End)
    }

    fn beyond(&self, side: StartSide) -> f32 {
        self.pad() + if self.start_end() == side && !self.start_in_pill() && !self.is_menu() { self.slot() } else { 0.0 }
    }

    /// From the side of the apps' pill to the tile.
    pub(super) fn start_from(&self) -> f32 {
        self.px(self.pad()) + if self.start_end() == StartSide::End { self.step() * self.shown.len() as f32 } else { 0.0 }
    }

    /// The tile goes to its place, if that is another: it moves to the other end, or with the last of the apps before it. What is lit
    /// on it goes along. (In the hand, it is where the pointer has it.)
    pub(super) fn seat_start(&mut self, slides: bool) -> Result<()> {
        let to = self.start_from();
        if self.flat() || self.start_in_pill() || self.seat == to {
            return Ok(());
        }
        self.seat = to;
        if !self.start_carried() {
            let (x, y) = self.pair((to, 0.0));
            self.flags.iter().try_for_each(|flag| if slides { flag.slide(x, y) } else { flag.put(x, y) })?;
        }
        let lit = [(&self.light, self.hot == Some(0)), (&self.held, self.holds.is_some())];
        lit.into_iter().filter(|(_, on)| *on).try_for_each(|(light, _)| self.glide(light, self.light_at(0), self.px(4.0)))
    }

    /// The options are others; the first app was at `had`, and there was a tile or not: it comes, goes or changes ends, and the apps
    /// make room.
    pub(super) fn start_set(&mut self, had: f32, tile: bool) -> Result<()> {
        WIDEST.fetch_max(self.cells().1 as u8, Relaxed);
        let shows = !self.start_in_pill();
        if self.flat() || (self.first(), shows) == (had, tile) {
            return Ok(());
        }
        self.shine(None)?;
        self.hold_start(false)?;
        if shows != tile {
            self.seat_start(false)?; // (it comes in its place, not from where it last was)
            self.flags[0].fade(if shows { 1.0 } else { 0.0 })?;
        }
        self.apps_shift(had)
    }

    /// The first app was at `had`: they all go to their places.
    pub(super) fn apps_shift(&mut self, had: f32) -> Result<()> {
        let by = self.px(self.first()) - self.px(had);
        for (i, tile) in self.tiles.iter().enumerate() {
            self.glide(tile, self.tile_at(i), 0.0)?;
        }
        for mark in self.marks.iter().flatten() {
            let (from, long) = self.run(mark.to());
            mark.go(self.with_run(mark.to(), (from + by, long)))?;
        }
        self.lay()
    }

    /// Whether that point is on the field of a menu that is part of the pill's panel, which is at `at`.
    pub(super) fn on_field(&self, at: Shape, x: f32, y: f32) -> bool {
        let edge = self.home_wide().1;
        self.start_in_pill() && x >= at.x + edge && x < at.x + at.w - edge && y >= at.y + edge && y < at.y + edge + self.px(FIELD)
    }

    /// The tile's mark, on the surface that shows.
    pub(super) fn paint_flag(&self) -> Result<()> {
        if self.is_menu() {
            return Ok(()); // (Start is on the Dock)
        }
        let (flag, side) = (&self.flags[0], self.px(GLYPH));
        let (w, h) = self.pair((self.px(self.slot()), self.px(self.high())));
        flag.resize(w as u32, h as u32)?;
        let ink = self.chosen.start_tint.colour(accent::rgb()).map_or(WHITE, |[r, g, b]| Color { A: 255, R: r, G: g, B: b });
        if let Some(own) = self.start_own.as_ref().filter(|_| self.chosen.start_icon == StartIcon::Own) {
            let at = (((w - own.w as f32) / 2.0).round(), ((h - own.h as f32) / 2.0).round());
            let size = (own.w as f32, own.h as f32);
            if self.chosen.start_tint == Tinted::Own {
                return flag.paint(|dc| picture(dc, &own.bgra, (own.w, own.h), at, size));
            }
            let bgra = buttons::inked(&Picture { w: own.w, h: own.h, bgra: own.bgra.clone() }, [ink.R, ink.G, ink.B, 255]);
            return flag.paint(|dc| picture(dc, &bgra, (own.w, own.h), at, size));
        }
        if self.is_dock() {
            return self.dock_flag(flag, self.chosen.start_icon, ink);
        }
        let (x, y) = (((w - side) / 2.0).round(), ((h - side) / 2.0).round());
        flag.paint(|dc| mark(self.chosen.start_icon, x, y, side, self.screen.scale).into_iter().try_for_each(|(at, tint)| fill(dc, at, if tint == WHITE { ink } else { tint })))
    }

    /// The user's own picture for the tile, asked for if it is their choice; once it is here, or it is known not to be, the tile
    /// has it.
    pub(super) fn start_picture(&mut self, icons: &mut Icons) -> Result<()> {
        if self.chosen.start_icon != StartIcon::Own || self.chosen.start_image.is_empty() || self.flat() {
            return Ok(());
        }
        let (of, px) = (format!("{}{}", own_icons::PICTURE, self.chosen.start_image), self.px(self.icon()) as u32);
        let got = icons.get(&of, px).map(|i| Icon { w: i.w, h: i.h, bgra: i.bgra.clone() });
        if (got.is_none() && icons.waits(&of, px, false)) || own_icons::same(got.as_ref(), self.start_own.as_ref()) {
            return Ok(());
        }
        self.start_own = got;
        self.start_sign(!self.start_in_pill())
    }

    /// The tile has another mark: one comes through the other. (`shown`: there is a tile; else nobody sees it.)
    pub(super) fn start_sign(&mut self, shown: bool) -> Result<()> {
        if self.flat() || self.is_menu() {
            return Ok(());
        }
        if !shown {
            return self.paint_flag();
        }
        // (One that is still coming is only painted: under a hand that picks a colour each would start anew, and none be seen.)
        if self.signed.replace(Instant::now()).is_some_and(|last| last.elapsed().as_millis() < 300) {
            return self.paint_flag();
        }
        self.flags.swap(0, 1);
        if let Some(mac) = &mut self.mac {
            mac.flags.swap(0, 1);
        }
        self.paint_flag()?;
        self.flags[0].cross(&self.flags[1], 220)
    }

    /// The room the menu takes of the pill's panel, with those pins. Before the panel is painted (`head`).
    pub fn start_room(&mut self, start: &mut Start, pins: &[String]) {
        start.shut(); // (it may be open again before it has rested)
        (self.home.over, self.home.under) = (0.0, 0.0);
        if let Some(blocks) = self.blocks().filter(|_| self.start_in_pill()) {
            let (chosen, most) = self.gathered(Some(&blocks));
            start.gather(pins, &chosen, if self.is_dock() { pad::USED } else { most });
            // (They take the place of all that the panel says.)
            let at = self.frame_of(&blocks).at;
            self.home.size = (at.w, at.h);
            std::mem::take(&mut self.home.parts).into_iter().for_each(|part| self.bin(part));
            self.spots.clear();
        } else if self.start_in_pill() {
            start.gather(pins, &self.chosen, FEW);
            self.make_room(start);
        }
    }

    fn make_room(&mut self, start: &Start) {
        let [pins, used] = start.ahead();
        let line = |some: Range<usize>, words: f32| if some.is_empty() { 0.0 } else { words + self.px(CELL.1) };
        self.home.over = self.home_wide().1 + self.px(FIELD) + self.px(AIR) + line(pins, 0.0) + line(used, self.px(LABEL));
        self.home.under = self.px(FOOT);
    }

    /// Whether the menu has a foot: in the pill always, for the button of all the apps.
    fn start_foots(&self) -> bool {
        self.start_in_pill() || self.chosen.start_user || self.chosen.start_power || self.blocks().is_some()
    }

    /// Where the menu goes: over its tile, or in the middle of the screen; or on the pill, which goes to the middle too.
    fn start_frame(&self) -> Frame {
        let own = !self.start_in_pill();
        // The bar may be out of the way: it comes back at once, so the menu goes by where it will be.
        let (tile, pill) = (self.run(self.start_tile()), self.screen.lay(self.panel_at(Panel::Home)));
        let foot = if own || self.centred() { self.floor() } else { pill.y + pill.h - self.sunk() };
        let (edge, wide, columns) = match self.home_wide() {
            _ if own => (self.px(EDGE), self.px(CELL.0) * COLUMNS as f32, COLUMNS),
            (w, edge) => (edge, w - 2.0 * edge, FEW),
        };
        let (air, top) = (self.px(AIR), edge + self.px(FIELD) + self.px(AIR));
        // (As many rows with a foot as without: it is the menu that gets lower, not the list longer.)
        let tall = if self.stands() { self.screen.size().1 - air } else { foot };
        let rows = ((tall - air - top - air - self.px(FOOT)) / self.px(ROW)).floor().clamp(2.0, ROWS);
        let cell = ((wide / columns as f32).floor(), self.px(CELL.1));
        let room = Room { wide, columns, cell, row: self.px(ROW), label: self.px(LABEL), round: self.round(ROUND), high: rows * self.px(ROW) };
        let under = if self.start_foots() { air + self.px(FOOT) } else { edge };
        let (w, h) = (room.wide + 2.0 * edge, top + room.high + under);
        let middle = if self.chosen.start_place == StartPlace::Middle { self.screen.long() / 2.0 } else { tile.0 + tile.1 / 2.0 };
        Frame { edge, top, room, at: Shape { r: self.round(28.0), ..self.on_foot(foot, middle, (w, h), air) } }
    }

    /// The options are others with the menu open: what it no longer shows leaves, what it shows now comes, and the
    /// rest closes in or makes room. (In the pill, the panel is told after this, and takes its height: `head`.)
    pub fn start_follow(&mut self, painter: &Painter, start: &mut Start) -> Result<()> {
        // (Its blocks are others, whoever changed them.)
        if let Some(open) = self.start.as_ref().filter(|_| !self.arranging_blocks())
            && open.grid.as_ref().map(|grid| &grid.laid) != self.blocks().as_ref()
        {
            self.regrid(painter, start, self.blocks())?;
        }
        self.start_shows(painter, start, &start.buttons())?;
        self.start_turned(painter, start)
    }

    /// The menu shows what there is to show now, with these pins.
    fn start_shows(&mut self, painter: &Painter, start: &mut Start, pins: &[String]) -> Result<()> {
        let kind = if self.start_in_pill() { Panel::Home } else { Panel::Start };
        // (Another kind of menu than the one there: that one is on its way out, or never read these.)
        let Some(mut open) = self.start.take_if(|open| open.panel() == kind) else { return Ok(()) };
        let (chosen, most) = self.gathered(open.grid.as_ref().map(|grid| &grid.laid[..]));
        let anew = start.gather(pins, &chosen, most);
        start.follow(&mut open.page.things);
        if let Some(mut grid) = open.grid.take() {
            grid.pages().for_each(|(_, page, ..)| start.follow(&mut page.things));
            self.fill_grid(painter, start, &mut grid, false)?;
            open.grid = Some(grid);
            let list = open.page.list;
            self.reframe(&mut open, list)?;
        } else if kind == Panel::Home {
            self.make_room(start);
        }
        let frame = self.start_frame();
        if let Some(glass) = open.glass.as_ref().filter(|_| frame.at != open.at && open.grid.is_none()) {
            glass.go(frame.at)?;
            // The field rides with the glass's top, and the list with it.
            let swing = glass.swing();
            self.ride(&mut open, (frame.at.w, frame.at.h), swing)?;
            open.at = frame.at;
        }
        self.rule(painter, &mut open)?;
        self.sign_foot(&mut open, start)?;
        if !open.arranging() && open.doors.iter().any(|d| matches!(d.1, Pick::Power(_) | Pick::Leaving)) != self.chosen.start_power {
            open.leaving = false;
            self.doors(&mut open)?;
        }
        if anew || open.places(start).0 != open.page.places {
            // (The light was on a place of the list that was. On something found, it stays.)
            let kept = found::gone_to(&open.page.places, open.page.chosen).filter(|_| open.page.list == List::Found);
            open.page.choose(None)?;
            self.fill(painter, start, &mut open, false)?;
            if let Some(i) = found::again(&open.page.places, kept) {
                open.page.choose(Some(i))?;
            }
            let was = open.page.roll.to();
            open.page.roll.go(was.min((open.page.long - open.room.high).max(0.0)))?;
            self.stock(painter, start, &mut open, was, true)?;
        }
        if open.side.is_some() {
            self.tell_side(painter, start, &mut open)?; // (what it offers may be other)
        }
        self.start = Some(open);
        self.lay()
    }

    /// The line over the foot is there if the foot is.
    fn rule(&mut self, painter: &Painter, open: &mut Open) -> Result<()> {
        if self.start_foots() == open.rule.is_some() {
            return Ok(());
        }
        if let Some(rule) = open.rule.take() {
            rule.fade(0.0)?;
            self.bin(rule);
            return Ok(());
        }
        let rule = Plate::new(painter, self.ruled(open, open.room.wide), Color { A: 26, ..WHITE })?.hidden()?;
        open.stand.visual().Children()?.InsertAtTop(rule.visual())?;
        rule.fade(1.0)?;
        open.rule = Some(rule);
        Ok(())
    }

    fn ruled(&self, open: &Open, wide: f32) -> Shape {
        Shape { x: open.edge + self.px(PAD), y: -self.px(FOOT), w: (wide - 2.0 * self.px(PAD)).max(0.0), h: 1.0, r: 0.0 }
    }

    /// All that stands on the menu's glass goes with it to that size, as it was told to go; or, with a side of it in the hand, is
    /// as wide at once.
    fn ride(&self, open: &mut Open, (w, h): (f32, f32), swing: Swing) -> Result<()> {
        let (edge, held, wide) = (open.edge, open.held(), w - 2.0 * open.edge);
        let up = h - edge;
        open.stand.tall(h, Some(swing))?;
        open.stand.widen(w, (!held).then_some(swing))?;
        open.plate.go(edge, up, swing)?;
        open.line.go(edge + self.px(NAME), up, swing)?;
        let across = |plate: &Plate, to: Shape| match plate.to() == to {
            true => Ok(()),
            _ if held => plate.put(to),
            _ => plate.go_as(to, swing),
        };
        across(&open.ground, Shape { w: wide, ..open.ground.to() })?;
        if let Some(rule) = &open.rule {
            across(rule, self.ruled(open, wide))?;
        }
        if let Some(foot) = &open.foot {
            let left = w - self.foot_in(open) - foot.surface.size().0 as f32;
            let by = left - foot.goes_across();
            if held { foot.hold(left, foot.goes_up())? } else { foot.go(left, foot.goes_up(), swing)? }
            if by != 0.0 {
                // (With what is to undo beside it.)
                if let Some(undo) = open.grid.as_ref().and_then(Grid::undo) {
                    let to = undo.goes_across() + by;
                    if held { undo.hold(to, undo.goes_up())? } else { undo.go(to, undo.goes_up(), swing)? }
                }
                open.doors.iter_mut().filter(|d| d.1 != Pick::Account && (!grid::on_shelf(d.1) || d.1 == Pick::Grid(Touch::Undo))).for_each(|d| d.0.x += by);
                open.glow(None, false)?;
            }
        }
        open.grips((w, h), swing)
    }

    /// What stands at the top of the pill's panel goes with it, on the swing the pill was just given.
    pub(super) fn start_rides(&mut self) -> Result<()> {
        let at = self.panel_at(Panel::Home);
        let Some(mut open) = self.start.take_if(|open| open.glass.is_none()) else { return Ok(()) };
        let glass = self.glass_of(Panel::Home);
        let followed = if open.held() { glass.follow(at) } else { Ok(()) };
        let rides = followed.and_then(|_| self.ride(&mut open, (at.w, at.h), glass.swing()));
        self.start = Some(open);
        rides?;
        self.card_rides(self.glass_of(Panel::Home).swing())?;
        self.stem_follows()
    }

    /// The menu is back in its place, saying `was` before: in the pill, what its panel says gives way to a list or
    /// comes back, and the glass takes the height of what shows.
    fn put_back(&mut self, mut open: Open, was: List) -> Result<()> {
        open.follow(side::TYPED);
        let (own, is, blocks) = (open.glass.is_some(), open.page.list, open.grid.is_some());
        self.start = Some(open);
        if blocks && was != is {
            self.lay()?;
            return if own { Ok(()) } else { self.start_rides() };
        }
        if own || was == is {
            return Ok(());
        }
        match (was, is) {
            (List::Row, _) => leave(self.home.stand.visual())?,
            (_, List::Row) => arrive(self.home.stand.visual())?,
            _ => {}
        }
        self.lay()?;
        self.start_rides()
    }

    /// The menu grows out of its tile, in place of any panel; or comes in the pill's, which is open.
    pub fn start(&mut self, engine: &Engine, painter: &Painter, start: &mut Start, pins: &[String]) -> Result<()> {
        let begun = Instant::now();
        self.starts = Held::default();
        let own = !self.start_in_pill();
        if own {
            start.shut(); // (it may be open again before it has rested)
            self.open(Some(Panel::Start))?;
            let (chosen, most) = self.gathered(self.blocks().as_deref());
            start.gather(pins, &chosen, most); // (in the pill, `start_room` has)
        }
        start.read(self.aero() || self.is_dock(), self.chosen.start_windows);
        if self.is_dock() {
            return self.pad_open(engine, painter, start, begun);
        }
        if self.windows81() {
            return self.eight_open(painter, start, begun);
        }
        if self.aero() {
            return self.seven_open(painter, start, begun);
        }
        if self.ten_look() {
            return self.ten_open(painter, start, begun);
        }

        let blocks = self.blocks();
        let at = blocks.as_ref().map_or_else(|| self.start_frame().at, |laid| self.frame_of(laid).at);
        let glass = if own {
            // (Nearly as big as it is going to be, as the window switcher: from the size of its button all the time went in growing.)
            let glass = self.pane(engine, self.dock_from(at), PANE, Kind::Board)?;
            glass.appear()?;
            Some(glass)
        } else {
            None
        };
        let open = self.make(painter, start, glass, blocks)?;
        if let Some(glass) = &open.glass {
            if self.flat() { glass.go(at)? } else { glass.go_as(at, Swing::like(COMES))? }
        }
        let blocks = open.grid.is_some();
        self.start = Some(open);
        if start.timing {
            eprintln!("start: open in {:.1} ms", ms(begun.elapsed()));
        }
        self.lay()?;
        if blocks && !own { self.start_rides() } else { Ok(()) }
    }

    /// All that is on the menu's glass, or on the pill's, as it opens: with those blocks, or as it comes.
    fn make(&mut self, painter: &Painter, start: &mut Start, glass: Option<Glass>, blocks: Option<Laid>) -> Result<Open> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let own = glass.is_some();
        let Frame { edge, top, room, at } = blocks.as_ref().map_or_else(|| self.start_frame(), |laid| self.frame_of(laid));
        // (In the pill it opens with the panel, not with a list.)
        let high = if own || blocks.is_some() { at.h } else { self.panel_at(Panel::Home).h };
        let up = high - edge;
        // (Of a menu with blocks, whatever shows is cut out of as much as there may be.)
        let (across, full) = if blocks.is_some() { (self.screen.size().0, self.screen.size().1.max(room.high)) } else { (room.wide, room.high) };

        let stand = Stand::new(painter, at.w)?;
        stand.tall(high, None)?;
        // The field's sign, and what is under it.
        let plate = stand.piece(px(NAME) as u32, px(FIELD) as u32)?;
        plate.put(edge, up)?;
        let ground = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: room.wide, h: px(FIELD), r: room.round }, RAISED)?;
        plate.surface.visual().Children()?.InsertAtBottom(ground.visual())?;
        let view = View::new(painter, across, full)?;
        view.cut(full - room.high, 0)?;
        view.place(0.0, top - edge)?;
        plate.surface.visual().Children()?.InsertAtTop(view.visual())?;
        let looks = Surface::new(painter, px(NAME) as u32, px(FIELD) as u32)?;
        plate.surface.visual().Children()?.InsertAtTop(looks.visual())?;
        looks.paint(|dc| {
            let sign = self.glyph.tinted(Color { A: 168, ..WHITE });
            let (gw, gh) = sign.measure("\u{E721}")?;
            sign.draw(dc, "\u{E721}", px(PAD) + ((px(ICON) - gw) / 2.0).round(), ((px(FIELD) - gh) / 2.0).round(), f32::MAX)
        })?;
        let line = stand.piece((room.wide - px(NAME) - px(PAD)) as u32, px(FIELD) as u32)?;
        line.put(edge + px(NAME), up)?;
        let caret = Plate::new(painter, Shape { x: -px(3.0), y: px(12.0), w: px(2.0), h: px(20.0), r: px(1.0) }, accent::LIVE)?;
        let glow = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: self.round(DOOR / 2.0) }, LIGHT)?;
        glow.visual().SetOpacity(0.0)?;
        line.surface.visual().Children()?.InsertAtTop(caret.visual())?;
        stand.visual().Children()?.InsertAtTop(glow.visual())?;

        stand.on(glass.as_ref().unwrap_or(self.glass_of(Panel::Home)))?;
        let page = page(painter, &view, if blocks.is_some() { List::Blocks } else if own { List::All } else { List::Row }, &room)?;
        let grid = blocks.map(|laid| self.grid(painter, &view, laid)).transpose()?;
        let mut open = Open {
            at, room, edge, top, field: Field::default(), hurry: false, all: false, leaving: false, near: None, hot: None, keyed: false, doors: Vec::new(),
            writing: Text::new(painter, px(15.0), 400, WHITE)?, full, page, side: None, rest: None, grid, glow, caret, line, foot: None, who: None, rule: None, view, ground, sign: looks, plate, stand, glass,
        };
        self.write(&open)?;
        self.rule(painter, &mut open)?;
        self.doors(&mut open)?;
        self.sign_foot(&mut open, start)?;
        (open.page.places, open.page.long) = open.places(start);
        self.stock(painter, start, &mut open, 0.0, false)?;
        self.furnish(painter, start, &mut open)?;
        // (On a glass of its own it fades in with that.)
        if own && !self.flat() { open.stand.visual().SetOpacity(1.0)? } else { arrive(open.stand.visual())? }
        Ok(open)
    }

    /// Paint the field's line, and take the caret to its end.
    fn write(&self, open: &Open) -> Result<()> {
        written(&open.line.surface, &open.caret, &open.writing, &open.field, crate::say("Search apps, files and settings", "Busca aplicaciones, archivos y ajustes"), self.screen.scale)?;
        open.caret.blink()
    }

    /// What is typed is for the menu's field, or for something else of the same panel: only one caret is seen.
    pub(super) fn start_caret(&self, on: bool) -> Result<()> {
        match &self.start {
            Some(open) if on => open.caret.blink(),
            Some(open) => open.caret.fade(0.0),
            None => Ok(()),
        }
    }

    /// From the glass's side to the foot's buttons. Words have a ground, which ends where the blocks do.
    fn foot_in(&self, open: &Open) -> f32 {
        if open.arranging() { open.edge } else { self.px(EDGE) }
    }

    /// The right of the foot: locking and the power button (in the pill, before them, all the apps); or, asked for
    /// with that, the ways of leaving. Nothing, if the user wants none of them.
    fn doors(&mut self, open: &mut Open) -> Result<()> {
        let (door, gap, word) = (self.px(DOOR), self.px(4.0), self.dim.tinted(WHITE));
        let mut all: Vec<(&str, bool, f32, Pick)> = Vec::new();
        if open.leaving {
            for (name, action) in [
                (crate::say("Sign out", "Cerrar sesión"), power::Action::SignOut),
                (crate::say("Sleep", "Suspender"), power::Action::Sleep),
                (crate::say("Restart", "Reiniciar"), power::Action::Restart),
                (crate::say("Shut down", "Apagar"), power::Action::ShutDown),
            ] {
                all.push((name, true, word.measure(name)?.0 + 2.0 * self.px(PAD), Pick::Power(action)));
            }
            all.push(("\u{E711}", false, door, Pick::Leaving));
            // (In a language of long words, with less at their sides.)
            let over = all.iter().map(|d| d.2 + gap).sum::<f32>() - gap - (open.at.w - 2.0 * self.foot_in(open));
            let words = all.len() as f32 - 1.0;
            all.iter_mut().filter(|d| d.1).for_each(|d| d.2 -= (over.max(0.0) / words).ceil());
        } else if open.grid.as_ref().is_some_and(Grid::editing) {
            let done = crate::say("Done", "Listo");
            all.push((done, true, word.measure(done)?.0 + 2.0 * self.px(20.0), Pick::Grid(Touch::Done)));
        } else {
            // (With blocks, unless all of them are one.)
            if open.grid.as_ref().map_or(open.glass.is_none(), |grid| open.all || grid.laid.iter().all(|b| b.kind != blocks::Kind::Apps)) {
                all.push((if open.all { "\u{E72B}" } else { "\u{E71D}" }, false, door, Pick::All));
            }
            all.push(("\u{E70F}", false, door, Pick::Grid(Touch::Edit)));
            if self.chosen.start_power {
                all.push(("\u{E72E}", false, door, Pick::Power(power::Action::Lock)));
                all.push(("\u{E7E8}", false, door, Pick::Leaving));
            }
        }
        open.doors.retain(|d| d.1 == Pick::Account || grid::on_shelf(d.1));
        if let Some(old) = open.foot.take() {
            old.surface.leave()?;
            self.bin(old);
        }
        // (The light on the button that was there has nothing under it now.)
        open.glow(None, false)?;
        if all.is_empty() {
            return Ok(());
        }
        let wide = all.iter().map(|d| d.2 + gap).sum::<f32>() - gap;
        let foot = open.stand.piece(wide as u32, door as u32)?;
        let accent = self.accent(false);
        let ink = word.tinted(accent::ink(accent, accent::WORDS));
        let (left, up) = (open.at.w - self.foot_in(open) - wide, ((self.px(FOOT) + door) / 2.0).round());
        foot.put(left, up)?;
        foot.surface.paint(|dc| {
            let mut x = 0.0;
            for (what, named, w, pick) in &all {
                let at = Shape { x, y: 0.0, w: *w, h: door, r: self.round(DOOR / 2.0) };
                // (The end of the edition is what there is to press.)
                let main = *pick == Pick::Grid(Touch::Done);
                if *named {
                    fill(dc, at, if main { accent } else { RAISED })?;
                }
                let text = if main { &ink } else if *named { &word } else { &self.glyph };
                let (tw, th) = text.measure(what)?;
                text.draw(dc, what, x + ((w - tw) / 2.0).round(), ((door - th) / 2.0).round(), f32::MAX)?;
                open.doors.push((Shape { x: left + x, y: -up, ..at }, *pick));
                x += w + gap;
            }
            Ok(())
        })?;
        foot.surface.enter_after(60, self.px(if open.leaving { 12.0 } else { -12.0 }), 0.0)?;
        open.foot = Some(foot);
        Ok(())
    }

    /// The left of the foot: who the user is, once it is known. A button too. Or not, if it isn't wanted.
    /// (While its blocks are arranged, how that is done is there; and the ways of leaving take all of the foot.)
    fn sign_foot(&mut self, open: &mut Open, start: &Start) -> Result<()> {
        if !self.chosen.start_user || open.arranging() || open.leaving {
            let Some(who) = open.who.take() else { return Ok(()) };
            who.surface.leave()?;
            self.bin(who);
            open.doors.retain(|d| d.1 != Pick::Account);
            return if open.hot == Some(Pick::Account) { open.glow(None, false) } else { Ok(()) };
        }
        if open.who.is_some() || start.user.is_empty() {
            return Ok(());
        }
        let ((gw, gh), (nw, nh)) = (self.glyph.measure("\u{E77B}")?, self.face.measure(&start.user)?);
        let (high, name) = (self.px(DOOR), nw.min((open.at.w - self.px(LEAVING)).clamp(self.px(SIGNED.0), self.px(SIGNED.1))));
        let who = open.stand.piece((self.px(NAME) + name) as u32, high as u32)?;
        let up = ((self.px(FOOT) + high) / 2.0).round();
        who.put(self.px(EDGE), up)?;
        let first = open.doors.iter().take_while(|d| grid::on_shelf(d.1)).count();
        open.doors.insert(first, (Shape { x: self.px(EDGE), y: -up, w: self.px(NAME) + name + self.px(PAD), h: high, r: self.round(DOOR / 2.0) }, Pick::Account));
        who.surface.paint(|dc| {
            self.glyph.draw(dc, "\u{E77B}", self.px(PAD) + ((self.px(ICON) - gw) / 2.0).round(), ((high - gh) / 2.0).round(), f32::MAX)?;
            self.face.draw(dc, &start.user, self.px(NAME), ((high - nh) / 2.0).round(), name)
        })?;
        who.surface.enter(0.0, 0.0)?;
        open.who = Some(who);
        Ok(())
    }

    /// The list says what goes with what is typed. `anew`: nothing in it is what it was, not even the
    /// things that are called the same.
    fn fill(&mut self, painter: &Painter, start: &mut Start, open: &mut Open, anew: bool) -> Result<()> {
        let begun = Instant::now();
        let (list, was) = (open.list(), open.page.list);
        if list != was {
            self.reframe(open, list)?; // (as many rows as there is room for)
        }
        // (The blocks give their place to a list, and are there again after it.)
        if let Some(mut grid) = open.grid.take() {
            if anew {
                self.fill_grid(painter, start, &mut grid, true)?;
            }
            match (was, list) {
                (List::Blocks, List::Blocks) => {}
                (List::Blocks, _) => leave(grid.roll.visual())?,
                (_, List::Blocks) => arrive(grid.roll.visual())?,
                _ => {}
            }
            open.grid = Some(grid);
        }
        let (places, long) = open.places(start);
        let searched = begun.elapsed();

        if anew || list != open.page.list {
            // Another list: it comes in as the one there leaves.
            let new = page(painter, &open.view, list, &open.room)?;
            let old = std::mem::replace(&mut open.page, new);
            leave(old.roll.visual())?;
            self.bin(old);
            arrive(open.page.roll.visual())?;
            (open.page.places, open.page.long) = (places, long);
        } else {
            // The same list with other things in it: those that stay go to their place.
            let page = &mut open.page;
            (page.places, page.long) = (places, long);
            self.start_settle(&page.places, &mut page.things)?.into_iter().for_each(|thing| self.bin(thing));
        }
        if list != List::Found {
            self.shut_side(open)?;
        } else if anew {
            open.side_stale();
        }
        let painted = self.stock(painter, start, open, open.page.roll.to(), !anew)?;
        let page = &mut open.page;
        if list == List::Found {
            page.choose(page.places.iter().position(Place::can_be_chosen))?;
        }
        if start.timing && list == List::Found {
            eprintln!("start: \"{}\" searched in {:.0} µs, {painted} painted, {:.1} ms in all", open.field.text(), searched.as_secs_f64() * 1e6, ms(begun.elapsed()));
        }
        Ok(())
    }

    /// Everything that shows of the list, or will while it rolls from `was`, is on it; and what is far
    /// from there isn't. How many were painted. `seen`: they come in, for they appear in a list that is
    /// being looked at.
    fn stock(&mut self, painter: &Painter, start: &mut Start, open: &mut Open, was: f32, seen: bool) -> Result<usize> {
        if open.grid.is_none() || open.page.list != List::Blocks {
            open.view.fades(&open.page.roll, open.page.long, open.room.high, self.px(SOFT))?;
        }
        self.stock_in(painter, start, &mut open.page, open.room.high, was, seen)
    }

    /// The same of a list of which so much shows.
    fn stock_in(&self, painter: &Painter, start: &mut Start, page: &mut Page, high: f32, was: f32, seen: bool) -> Result<usize> {
        let to = page.roll.to();
        let (least, most) = (to - 3.0 * high, to + 4.0 * high);
        page.things.retain(|t| t.at.y + t.at.h > least && t.at.y < most);
        let (from, until) = (was.min(to).max(least), (was.max(to) + high).min(most));
        let mut painted = 0;
        let rolling = was != to;
        for place in page.places.iter().filter(|p| p.at.y + p.at.h > from && p.at.y < until) {
            if page.things.iter().any(|t| t.key == place.key) {
                continue;
            }
            let mut thing = self.thing(painter, start, place, page.list == List::Found)?;
            self.dress(painter, start, &mut thing, false)?;
            page.roll.hold(thing.face.visual())?;
            if place.key == Key::Reading {
                thing.face.enter_after(400, 0.0, 0.0)?; // (most times it has been read by then)
            } else if seen && !rolling {
                thing.face.enter(0.0, self.px(8.0))?;
            }
            page.things.push(thing);
            painted += 1;
        }
        start.icons.fetch(start.tell[1]);
        Ok(painted)
    }

    /// What goes in that place, with its words painted; its icon is another matter ([`Bar::dress`]).
    fn thing(&self, painter: &Painter, start: &Start, place: &Place, searching: bool) -> Result<Thing> {
        let at = place.at;
        let made = |wide: f32| -> Result<Thing> {
            let face = Surface::new(painter, wide.min(at.w) as u32, at.h as u32)?;
            face.place(at.x, at.y)?;
            Ok(Thing::new(place.key, at, face))
        };
        let middle = |th: f32| ((at.h - th) / 2.0).round();
        let words = |what: &str| -> Result<Thing> {
            let (tw, th) = self.dim.measure(what)?;
            let thing = made(self.px(PAD) + tw)?;
            thing.face.paint(|dc| self.dim.draw(dc, what, self.px(PAD), middle(th), at.w))?;
            Ok(thing)
        };
        let alone = |what: &str| -> Result<Thing> {
            let (tw, th) = self.dim.measure(what)?;
            let thing = made(at.w)?;
            thing.face.paint(|dc| self.dim.draw(dc, what, ((at.w - tw) / 2.0).round(), middle(th), at.w))?;
            Ok(thing)
        };
        // (On an open folder's card they are bigger.)
        let side = if let Key::In(_) = place.key { self.card_side() } else { self.tile_side(at.h) };
        let tile = |name: &str| -> Result<Thing> {
            let (text, inset) = (self.dim.tinted(WHITE), self.px(6.0));
            let thing = made(at.w)?;
            let tw = text.measure(name)?.0.min(at.w - 2.0 * inset);
            thing.face.paint(|dc| text.draw(dc, name, ((at.w - tw) / 2.0).round(), self.px(12.0) + side + self.px(8.0), at.w - 2.0 * inset))?;
            Ok(thing)
        };
        // (`more` is dimmed after its name, if there is any.)
        let row = |name: &str, more: &str| -> Result<Thing> {
            let x = self.px(NAME);
            let ((nw, nh), (kw, kh)) = (self.face.measure(name)?, self.dim.measure(more)?);
            // (It gives way to the name, but not all the way.)
            let kw = kw.min((at.w - x - self.px(10.0 + PAD) - nw).max((at.w - x) * 0.3));
            let after = if more.is_empty() { 0.0 } else { self.px(10.0) + kw };
            let room = nw.min(at.w - x - after - self.px(PAD));
            let thing = made(x + room + after)?;
            thing.face.paint(|dc| {
                self.face.draw(dc, name, x, middle(nh), room)?;
                if more.is_empty() { Ok(()) } else { self.dim.draw(dc, more, x + room + self.px(10.0), middle(kh), kw) }
            })?;
            Ok(thing)
        };
        match place.key {
            Key::Pinned => words(crate::say("Pinned", "Ancladas")),
            Key::Used => words(crate::say("Most used", "Más usadas")),
            Key::All => words(crate::say("All apps", "Todas las aplicaciones")),
            Key::Nothing => alone(crate::say("Nothing with that name", "No hay nada con ese nombre")),
            Key::Reading => alone(start.waiting()),
            Key::Letter(_) | Key::Often(_) | Key::Folder(_) | Key::Kept(..) => words(""),
            Key::In(i) => {
                let says = tile(&start.folding.inside[i].1)?.face;
                says.place(0.0, 0.0)?;
                self.kept(painter, place, says)
            }
            Key::Block(kind) => words(grid::named(kind)),
            Key::NoFiles => words(crate::say("No recent files", "No hay archivos recientes")),
            Key::Shelf(shelf, more) => self.pad_shelf(painter, start, place, (shelf, more)),
            Key::Pin(i) => tile(&start.pins[i].1),
            Key::Near(kind, i) => {
                let near = &start.near.of(kind)[i];
                if at.h > self.px(ROW) { tile(&near.name) } else { row(&near.name, &near.says(at.w, self.screen.scale)) }
            }
            Key::Thing(i) if at.h > self.px(ROW) => tile(&start.entry(i).name),
            Key::Thing(i) => row(&start.entry(i).name, if searching { start.tag(i, crate::say("Settings", "Ajustes")) } else { "" }),
        }
    }

    /// Its icon goes on it, if it has been read: a setting's is its sign, and an app with none has its
    /// initial. `late`: it was already looked at, so it comes in.
    fn dress(&self, painter: &Painter, start: &mut Start, thing: &mut Thing, late: bool) -> Result<()> {
        if self.dress_folder(painter, start, thing, late)? {
            return Ok(());
        }
        let (side, x, y) = match thing.key {
            Key::In(_) if !self.ten_look() => (self.card_side(), ((thing.at.w - self.card_side()) / 2.0).round(), self.px(12.0)),
            Key::Pin(_) | Key::In(_) | Key::Near(..) | Key::Thing(_) if thing.at.h > self.px(ROW) => {
                let side = self.tile_side(thing.at.h);
                (side, ((thing.at.w - side) / 2.0).round(), self.px(12.0))
            }
            _ => (self.px(ICON), self.px(PAD), ((thing.at.h - self.px(ICON)) / 2.0).round()),
        };
        if thing.icon.is_some() {
            return Ok(());
        }
        let Some(icon) = self.icon_of(painter, start, thing.key, side)? else { return Ok(()) };
        icon.place(x, y)?;
        if late {
            icon.enter(0.0, 0.0)?;
        }
        thing.face.visual().Children()?.InsertAtTop(icon.visual())?;
        thing.icon = Some(icon);
        Ok(())
    }

    /// How big the icon is in a cell so high.
    fn tile_side(&self, high: f32) -> f32 {
        if self.is_dock() && high > self.px(ROW) { self.pad_icon(high) } else { self.px(TILE) }
    }

    /// The icon of what is in that place, so big, painted; none if it has none or hasn't been read.
    fn icon_of(&self, painter: &Painter, start: &mut Start, key: Key, side: f32) -> Result<Option<Surface>> {
        let (app, name, sign) = match key {
            Key::Pin(_) | Key::In(_) => {
                let Some((app, name)) = start.pin(key).cloned() else { return Ok(None) };
                (app, name, None)
            }
            Key::Thing(i) | Key::Often(i) => {
                let e = start.entry(i);
                (found::pictured(e), e.name.to_string(), e.page().then_some(e.sign.unwrap_or('\u{E713}')))
            }
            Key::Near(kind, i) => {
                let near = &start.near.of(kind)[i];
                (near.icon.clone(), near.name.clone(), None)
            }
            _ => return Ok(None),
        };
        // (With the look of the bar's, if the user wants them alike. What is no app has its own.)
        let worn = self.chosen.icons_in_start && !matches!(key, Key::Near(..));
        if sign.is_none() && start.icons.ask(&app, side as u32, worn).is_none() && start.icons.waits(&app, side as u32, worn) {
            return Ok(None);
        }
        let picture_of = if sign.is_some() { None } else { start.icons.ask(&app, side as u32, worn) };
        let icon = Surface::new(painter, side as u32, side as u32)?;
        // (Windows 7's are on white.)
        let ink = if self.aero() { Color { A: 255, R: 0x3A, G: 0x5A, B: 0x80 } } else { WHITE };
        icon.paint(|dc| {
            let written = |text: &Text, what: &str| -> Result<()> {
                let (w, h) = text.measure(what)?;
                text.draw(dc, what, ((side - w) / 2.0).round(), ((side - h) / 2.0).round(), f32::MAX)
            };
            match (picture_of, sign) {
                (Some(p), _) => {
                    // Never scaled up: an app with only small art is shown at its size, centred.
                    let (w, h) = ((p.w as f32).min(side), (p.h as f32).min(side));
                    picture(dc, &p.bgra, (p.w, p.h), (((side - w) / 2.0).round(), ((side - h) / 2.0).round()), (w, h))
                }
                (None, Some(sign)) => {
                    if self.is_dock() {
                        self.pad_plate(dc, side)?;
                    }
                    written(&if self.is_dock() { Text::glyphs(painter, (side * 0.52).round(), ink)? } else { self.glyph.tinted(ink) }, sign.encode_utf8(&mut [0; 4]))
                }
                (None, None) => {
                    fill(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: if self.ten_look() { 0.0 } else { (side * 0.29).round() } }, Color { A: 60, ..ink })?;
                    written(&if side > self.px(TILE) { &self.big } else { &self.letter }.tinted(ink), &name.chars().find(|c| c.is_alphanumeric()).unwrap_or('?').to_uppercase().to_string())
                }
            }
        })?;
        Ok(Some(icon))
    }

    /// An icon the menu asked for was read.
    pub fn start_icons(&mut self, painter: &Painter, start: &mut Start) -> Result<()> {
        start.icons.arrived();
        self.card_icons(painter, start)?;
        if self.ten.is_some() {
            return self.ten_icons(painter, start);
        }
        if self.eight.is_some() {
            return self.eight_icons(painter, start);
        }
        if self.pad.is_some() {
            return self.pad_icons(painter, start);
        }
        if self.seven.is_some() {
            return self.seven_icons(painter, start);
        }
        let Some(mut open) = self.start.take() else { return Ok(()) };
        let blocks = open.grid.iter_mut().flat_map(Grid::pages).flat_map(|p| &mut p.1.things);
        for thing in open.page.things.iter_mut().chain(blocks) {
            self.dress(painter, start, thing, true)?;
        }
        self.side_icons(painter, start, &mut open)?;
        self.start = Some(open);
        Ok(())
    }

    /// What there is to find, or the user's name, was read. An Enter that was waiting for it is answered.
    pub fn start_read(&mut self, painter: &Painter, start: &mut Start, other: Option<bool>) -> Result<Option<Ask>> {
        if self.ten.is_some() {
            return self.ten_read(painter, start, other);
        }
        if self.eight.is_some() {
            return self.eight_read(painter, start, other);
        }
        if self.pad.is_some() {
            return self.pad_read(painter, start, other);
        }
        if self.seven.is_some() {
            return self.seven_read(painter, start, other);
        }
        let Some(mut open) = self.start.take() else { return Ok(None) };
        let was = open.page.list;
        self.sign_foot(&mut open, start)?;
        self.near_read(painter, start, &mut open)?;
        // (What is found is news only for a list of it.)
        let other = other.filter(|_| !start.only_found() || was == List::Found);
        if let Some(known) = other {
            let kept = found::gone_to(&open.page.places, open.page.chosen).filter(|_| start.only_found());
            self.fill(painter, start, &mut open, known)?;
            if let Some(i) = found::again(&open.page.places, kept) {
                open.page.choose(Some(i))?;
            }
        }
        let ask = if other.is_some() && open.hurry { chosen(&open, start) } else { None };
        open.hurry &= ask.is_none() && start.looking();
        self.put_back(open, was)?;
        Ok(ask)
    }

    /// Something was typed: a letter, or what Windows makes of Backspace and the like.
    pub fn start_typed(&mut self, painter: &Painter, start: &mut Start, unit: u16) -> Result<()> {
        // (An open folder closes, and what is typed goes on as with none.)
        if self.start_card() {
            if unit < 0x20 || unit == 0x7F {
                return Ok(());
            }
            start.shut();
            self.start_pinned(painter, start, &start.buttons())?;
        }
        if self.ten.is_some() {
            return self.ten_typed(painter, start, unit);
        }
        if self.eight.is_some() {
            return self.eight_typed(painter, start, unit);
        }
        if self.pad.is_some() {
            return self.pad_typed(painter, start, unit);
        }
        if self.seven.is_some() {
            return self.seven_typed(painter, start, unit);
        }
        // (What is typed is to find something: the blocks are as they are to be.)
        if unit >= 0x20 && unit != 0x7F {
            self.blocks_edit(painter, start, false)?;
        }
        let Some(mut open) = self.start.take() else { return Ok(()) };
        open.side_out()?;
        let was = open.page.list;
        let before = open.field.text().len();
        let first = open.field.selected();
        if open.field.typed(unit) {
            if open.keyed {
                open.glow(None, false)?;
            }
            self.write(&open)?;
            // (All of it selected is the same text.)
            if first || open.field.text().len() != before {
                open.hurry = false;
                self.fill(painter, start, &mut open, false)?;
            }
        }
        self.put_back(open, was)
    }

    /// What is typed now.
    pub fn start_text(&self) -> &str {
        self.start.as_ref().map(|open| open.field.text()).or_else(|| self.ten_text()).or_else(|| self.eight_text()).or_else(|| self.seven_text()).or_else(|| self.pad_text()).unwrap_or_default()
    }

    /// A key that isn't text: Esc empties the field and then closes the menu (all the apps, in the pill, go in
    /// between), Enter does what is chosen, and the arrows and their like choose. Tab goes through the foot's buttons,
    /// where the arrows to the sides do too.
    pub fn start_key(&mut self, painter: &Painter, start: &mut Start, key: usize) -> Result<Option<Ask>> {
        if self.start_card() {
            return self.card_key(start, key);
        }
        if self.ten.is_some() {
            return self.ten_key(painter, start, key);
        }
        if self.eight.is_some() {
            return self.eight_key(painter, start, key);
        }
        if self.pad.is_some() {
            return self.pad_key(painter, start, key);
        }
        if self.seven.is_some() {
            return self.seven_key(painter, start, key);
        }
        if self.grid_key(painter, start, key)? {
            return Ok(None);
        }
        let Some(mut open) = self.start.take() else { return Ok(None) };
        let (mut ask, was) = (None, open.page.list);
        if let Some(ask) = self.side_key(painter, start, &mut open, key)? {
            self.start = Some(open);
            return Ok(ask);
        }
        if key == 0x09 /* Tab */ || open.keyed && matches!(key, 0x0D | 0x25 | 0x27) {
            if key == 0x0D {
                let Some(pick) = open.hot else { return self.put_back(open, was).map(|_| None) };
                self.start = Some(open);
                let ask = self.start_pick(painter, start, pick)?;
                // The foot may have others now: the light stays on the one that brought them.
                if let Some(open) = &mut self.start {
                    open.glow(Some(pick), true)?;
                }
                return Ok(ask);
            }
            let back = key == 0x25 || key == 0x09 && !cfg!(test) && unsafe { GetKeyState(VK_SHIFT.0.into()) } < 0;
            // (The shelf's dots are for the pointer: its arrows go to each of them.)
            let doors: Vec<Pick> = open.doors.iter().map(|d| d.1).filter(|pick| !matches!(pick, Pick::Grid(Touch::Look(_)))).collect();
            let at = doors.iter().position(|pick| open.keyed && Some(*pick) == open.hot);
            let to = tab(at, doors.len(), back);
            // (An arrow stays at the ends; Tab goes on to the list.)
            if to.is_some() || key == 0x09 {
                // One light at a time: it says what Enter is for.
                let best = open.page.places.iter().position(Place::can_be_chosen).filter(|_| to.is_none() && was == List::Found);
                open.page.choose(best)?;
                open.glow(to.map(|i| doors[i]), true)?;
                open.follow(side::TYPED);
            }
            self.start = Some(open);
            return Ok(None);
        }
        if open.keyed {
            open.glow(None, false)?;
        }
        if open.page.list == List::Blocks
            && let Some(way) = [(0x25, Way::Left), (0x26, Way::Up), (0x27, Way::Right), (0x28, Way::Down)].into_iter().find(|w| w.0 == key).map(|w| w.1)
        {
            self.grid_step(painter, start, &mut open, way)?;
            self.start = Some(open);
            return Ok(None);
        }
        let page = &open.page;
        let step = |from, way| toward(&page.places, from, way);
        // A page is as many rows as show, but one.
        let leap = |way| (1..(open.room.high / open.room.row) as usize).fold(page.chosen, |at, _| step(at, way).or(at));
        let to = match key {
            0x1B /* Esc */ => {
                if open.field.clear() {
                    self.write(&open)?;
                    self.fill(painter, start, &mut open, false)?;
                } else if std::mem::take(&mut open.all) {
                    self.doors(&mut open)?;
                    self.fill(painter, start, &mut open, false)?;
                } else {
                    ask = Some(Ask::Close);
                }
                None
            }
            0x0D /* Enter */ => {
                ask = chosen(&open, start);
                open.hurry = ask.is_none() && start.looking() && !open.field.text().is_empty();
                None
            }
            0x25 => step(page.chosen, Way::Left),
            0x26 => step(page.chosen, Way::Up),
            0x27 => step(page.chosen, Way::Right),
            0x28 => step(page.chosen, Way::Down),
            0x21 /* Page Up */ => leap(Way::Up),
            0x22 /* Page Down */ => leap(Way::Down),
            0x24 /* Home */ => page.places.iter().position(Place::can_be_chosen),
            0x23 /* End */ => page.places.iter().rposition(Place::can_be_chosen),
            _ => None,
        };
        if let Some(to) = to {
            let page = &mut open.page;
            page.choose(Some(to))?;
            let (from, at) = (page.roll.to(), page.places[to].at);
            let first = page.places.iter().find(|p| p.can_be_chosen()).is_some_and(|p| p.at.y == at.y);
            page.roll.go(shows(at, from, &open.room, first))?;
            self.stock(painter, start, &mut open, from, true)?;
        }
        self.put_back(open, was)?;
        Ok(ask)
    }

    /// The wheel turned over the menu, with the pointer at `at`: the list rolls, and the light is under whatever comes to be there.
    pub fn start_wheel(&mut self, painter: &Painter, start: &mut Start, at: (f32, f32), notches: f32) -> Result<()> {
        if self.start_card() {
            return self.card_wheel(at, notches);
        }
        if self.ten.is_some() {
            return self.ten_wheel(painter, start, at, notches);
        }
        if self.eight.is_some() {
            return self.eight_wheel(painter, start, at, notches);
        }
        if self.pad.is_some() {
            return self.pad_wheel(painter, start, at, notches);
        }
        if self.seven.is_some() {
            return self.seven_wheel(painter, start, at, notches);
        }
        if self.start.as_ref().is_some_and(|open| open.grid().is_some()) {
            return self.grid_wheel(painter, start, at, notches);
        }
        let Some(mut open) = self.start.take() else { return Ok(()) };
        let was = open.page.roll.to();
        open.page.roll.go((was - (notches * 3.0 * open.room.row).round()).min(open.page.long - open.room.high).max(0.0))?;
        self.stock(painter, start, &mut open, was, true)?;
        let at = open.near.take();
        self.start = Some(open);
        self.point_start(at)
    }

    /// The pointer moved, with the menu open or not: what it is on is chosen.
    /// Windows 8.1's is open, which has all of the screen.
    pub(super) fn start_covers(&self) -> bool {
        self.eight.is_some()
    }

    pub(super) fn point_start(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        if self.start_card() {
            return self.card_point(at);
        }
        if self.ten.is_some() {
            return self.ten_point(at);
        }
        if self.eight.is_some() {
            return self.eight_point(at);
        }
        if self.pad.is_some() {
            return self.pad_point(at);
        }
        if self.seven.is_some() {
            return self.seven_point(at);
        }
        let Some(glass) = self.start_at() else { return Ok(()) };
        let Some(open) = &mut self.start else { return Ok(()) };
        if open.near == at {
            return Ok(()); // Windows says so too when only what is under it changed
        }
        open.near = at;
        if open.grid().is_some() {
            return self.point_grid(glass, at);
        }
        let pick = at.and_then(|(x, y)| open.pick(glass, x, y));
        open.side_point(glass, at, matches!(pick, Some(Pick::Thing(_))))?;
        if let Some(Pick::Thing(i)) = pick {
            open.page.choose(Some(i))?;
        }
        open.follow(side::RESTED);
        open.glow(pick.filter(|p| !matches!(p, Pick::Thing(_) | Pick::Do(_))), false)
    }

    /// A click on something of the menu.
    pub fn start_pick(&mut self, painter: &Painter, start: &mut Start, pick: Pick) -> Result<Option<Ask>> {
        match pick {
            Pick::In(i) => return Ok(start.starts(Key::In(i))),
            Pick::Name => return self.name_start(painter, start).map(|()| None),
            Pick::Out => return Ok(self.card_shuts(start)),
            _ => {}
        }
        if let Pick::Ten(spot) = pick {
            return self.ten_pick(painter, start, spot);
        }
        if let Pick::Eight(spot) = pick {
            return self.eight_pick(painter, start, spot);
        }
        if let Pick::Pad(spot) = pick {
            return self.pad_pick(painter, start, spot);
        }
        if let Pick::Seven(spot) = pick {
            return self.seven_pick(painter, start, spot);
        }
        if let Pick::Grid(touch) = pick {
            return self.grid_pick(painter, start, touch);
        }
        let Some(mut open) = self.start.take() else { return Ok(None) };
        let was = open.page.list;
        let ask = match pick {
            Pick::Thing(i) => {
                open.page.choose(Some(i))?;
                chosen(&open, start)
            }
            Pick::Do(what) => self.side_does(painter, &mut open, what)?,
            Pick::Account => Some(Ask::Account),
            Pick::Power(action) => Some(Ask::Power(action)),
            Pick::Ten(_) | Pick::Eight(_) | Pick::Seven(_) | Pick::Pad(_) | Pick::Grid(_) | Pick::In(_) | Pick::Name | Pick::Out => None,
            Pick::Leaving | Pick::All => {
                if pick == Pick::Leaving {
                    open.leaving = !open.leaving;
                } else {
                    // (From what was found, to all of them.)
                    open.all = open.field.clear() || !open.all;
                    self.write(&open)?;
                    self.fill(painter, start, &mut open, false)?;
                }
                self.doors(&mut open)?;
                self.sign_foot(&mut open, start)?;
                // The button there now is under the pointer without a move of it.
                let at = open.near.take();
                self.put_back(open, was)?;
                self.point_start(at)?;
                return Ok(None);
            }
        };
        self.start = Some(open);
        Ok(ask)
    }
}

/// A step of the trial of the options (`--fake-start-options`): what is changed, and whether the menu is asked for
/// then, which opens it or puts it away.
pub struct Step {
    pub says: &'static str,
    pub change: fn(&mut Settings),
    pub turns: bool,
}

/// The steps for a menu of that kind. They end as they began.
pub fn steps(kind: StartMenu) -> Vec<Step> {
    let step = |says, change: fn(&mut Settings)| Step { says, change, turns: false };
    let turn = |says, change: fn(&mut Settings)| Step { says, change, turns: true };
    let mut all = vec![
        step("the most used come", |s| s.start_used = true),
        step("the pins go (the most used may be others: then the list changes whole)", |s| s.start_pins = false),
        step("the most used go", |s| s.start_used = false),
        step("the pins come back", |s| s.start_pins = true),
        step("the user's name goes", |s| s.start_user = false),
        step("lock and power go (from its own tile, the whole foot)", |s| s.start_power = false),
    ];
    if kind == StartMenu::Pill {
        all.extend([
            step("the greeting goes", |s| s.start_greeting = false),
            step("it goes to the middle", |s| s.start_place = StartPlace::Middle),
            turn("the menu goes into its pill", |_| {}),
            turn("it opens in the middle", |_| {}),
            step("it goes back to its pill", |s| s.start_place = StartPlace::Tile),
        ]);
    }
    all.extend([
        turn("the menu goes", |_| {}),
        turn("it opens with no more than it shows now", |s| s.start_pins = false),
        step("all of it comes back", |s| (s.start_pins, s.start_user, s.start_power, s.start_greeting) = (true, true, true, true)),
    ]);
    if kind == StartMenu::Tile {
        all.extend([
            step("it goes to the middle", |s| s.start_place = StartPlace::Middle),
            turn("the menu goes into its tile", |_| {}),
            turn("it opens in the middle", |_| {}),
            step("it goes back over its tile", |s| s.start_place = StartPlace::Tile),
            turn("the menu goes, for the tile to be seen", |_| {}),
            step("the tile's mark: Windows' panes", |s| s.start_icon = StartIcon::Windows),
            step("the tile's mark: dots", |s| s.start_icon = StartIcon::Dots),
            step("the tile's mark: lumbak's", |s| s.start_icon = StartIcon::Lumbak),
            step("the tile's mark: a circle", |s| s.start_icon = StartIcon::Circle),
            step("the tile's mark: the first again", |s| s.start_icon = StartIcon::Tiles),
        ]);
    }
    all.extend([step("the key is left to Windows", |s| s.start_key = false), step("and taken again", |s| s.start_key = true)]);
    all
}

/// What `Field::typed` takes for Ctrl+A.
pub(super) const SELECT_ALL: u16 = 0x01;

/// Between the end of a text too long for its line and the end of that, for the caret.
const TIP: f32 = 3.0;

/// The byte of what is typed in `field` that is nearest to `x`, from the start of the line it is painted on.
pub(super) fn letter(pen: &Text, field: &Field, x: f32) -> Result<usize> {
    let (text, x) = (field.text(), x - field.rolled.get());
    let ends: Vec<usize> = text.char_indices().map(|c| c.0).chain([text.len()]).collect();
    let wide = |n: usize| if n == 0 { Ok(0.0) } else { pen.measure(&text[..ends[n]]).map(|m| m.0) };
    let (mut low, mut high) = (0, ends.len() - 1);
    while low + 1 < high {
        let mid = (low + high) / 2;
        if wide(mid)? <= x { low = mid } else { high = mid }
    }
    Ok(ends[if x - wide(low)? > wide(high)? - x { high } else { low }])
}

/// What is typed in `field`, painted on its line (with nothing typed, the `hint`), with what is selected of it, and the caret
/// taken to its place.
pub(super) fn written(line: &Surface, caret: &Plate, pen: &Text, field: &Field, hint: &str, scale: f32) -> Result<()> {
    let px = |v: f32| (v * scale).round();
    let (wide, high) = (line.size().0 as f32, line.size().1 as f32);
    let text = field.text();
    let (tw, th) = pen.measure(if text.is_empty() { " " } else { text })?;
    let tw = if text.is_empty() { 0.0 } else { tw };
    let y = ((high - th) / 2.0).round();
    let upto = |n: usize| if n == 0 { Ok(0.0) } else if n == text.len() { Ok(tw) } else { pen.measure(&text[..n]).map(|m| m.0) };
    let (at, some) = (upto(field.caret())?, field.selection());
    let (from, to) = (upto(some.start)?, upto(some.end)?);
    // Too long, it is rolled only as far as its caret needs to be seen.
    let x = field.rolled.get().max(-at).min(wide - at - px(TIP)).clamp((wide - tw - px(TIP)).min(0.0), 0.0);
    field.rolled.set(x);
    line.paint(|dc| {
        if text.is_empty() {
            return pen.tinted(Color { A: 140, ..pen.colour() }).draw(dc, hint, 0.0, y, wide);
        }
        if !some.is_empty() {
            let left = (x + from).max(0.0);
            fill(dc, Shape { x: left, y: y - px(1.0), w: (x + to).min(wide) - left, h: th + px(2.0), r: px(4.0) }, Color { A: SELECTED, ..accent::now() })?;
        }
        pen.draw(dc, text, x, y, f32::MAX)
    })?;
    caret.go(Shape { x: x + at + px(if at > 0.0 { 1.0 } else if tw > 0.0 { 0.0 } else { -3.0 }), ..caret.to() })
}

/// A list with nothing in it yet.
fn page(painter: &Painter, view: &View, list: List, room: &Room) -> Result<Page> {
    let light = Plate::new(painter, room.line(Key::Nothing, 0.0, room.row).at, LIGHT)?;
    light.visual().SetOpacity(0.0)?;
    let roll = view.roll()?;
    roll.hold(light.visual())?;
    Ok(Page { list, places: Vec::new(), long: 0.0, chosen: None, things: Vec::new(), light, roll })
}

/// What starts the one chosen, if one is.
fn chosen(open: &Open, start: &Start) -> Option<Ask> {
    let key = match open.grid() {
        Some(grid) => grid.picked()?.key,
        None => open.page.places[open.page.chosen?].key,
    };
    match key {
        Key::Pin(_) => start.starts(key),
        Key::Thing(i) => Some(start.opens(i)),
        Key::Near(kind, i) => Some(Ask::File(start.near.of(kind).get(i)?.path.clone())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Room = Room { wide: 576.0, columns: 6, cell: (96.0, 88.0), row: 44.0, label: 32.0, round: 14.0, high: 352.0 };

    /// Eight pins, and none of the most used.
    const PINS: [Range<usize>; 2] = [0..8, 8..8];

    /// What an arrow goes to from there, with eight pins and three apps.
    fn from(key: Key, way: Way) -> Option<Key> {
        let (places, _) = ROOM.home(PINS, 3);
        let at = places.iter().position(|p| p.key == key);
        toward(&places, at, way).map(|i| places[i].key)
    }

    #[test]
    fn the_pins_come_first_and_all_the_apps_under_them() {
        let (places, long) = ROOM.home(PINS, 3);
        let keys: Vec<Key> = places.iter().map(|p| p.key).collect();
        assert!(keys[0] == Key::Pinned && keys[1] == Key::Pin(0) && keys[9] == Key::All && keys[10] == Key::Thing(0));
        assert_eq!(long, 32.0 + 2.0 * 88.0 + 32.0 + 3.0 * 44.0);
        assert!(places.windows(2).all(|p| p[1].at.y > p[0].at.y || p[1].at.x > p[0].at.x));
    }

    #[test]
    fn in_the_pill_the_pins_are_one_line() {
        let (places, long) = Room { wide: 412.0, columns: 5, cell: (82.0, 88.0), ..ROOM }.row(PINS);
        assert_eq!((places.len(), long), (5, 88.0));
        assert_eq!(places[4], Place { key: Key::Pin(4), at: Shape { x: 328.0, y: 0.0, w: 82.0, h: 88.0, r: 14.0 } });
    }

    #[test]
    fn what_is_left_out_leaves_no_hole() {
        // The most used under the pins, with words of their own; and alone, at the top.
        let (places, long) = ROOM.home([0..8, 8..11], 3);
        assert!(places[9].key == Key::Used && places[9].at.y == 208.0 && places[10].key == Key::Pin(8) && places[10].at.x == 0.0);
        assert_eq!(long, 208.0 + 32.0 + 88.0 + 32.0 + 3.0 * 44.0);
        let (places, _) = ROOM.home([0..0, 8..11], 3);
        assert!(places[0].key == Key::Used && places[0].at.y == 0.0 && places[1].key == Key::Pin(8));
        // And in the pill, where the room for them is made by the same count (`make_room`).
        assert_eq!(ROOM.row([0..8, 8..11]).1, 88.0 + 32.0 + 88.0);
        assert_eq!(ROOM.row([0..0, 8..11]).1, 32.0 + 88.0);
        assert_eq!(ROOM.row([0..0, 8..8]), (Vec::new(), 0.0));
    }

    #[test]
    fn every_mark_fits_its_square_and_no_two_are_alike() {
        for scale in [1.0, 1.25, 1.5, 2.0, 3.0] {
            let side = (GLYPH * scale).round();
            let marks = StartIcon::ALL.map(|(icon, _)| mark(icon, 0.0, 0.0, side, scale));
            // (The last is the user's own picture: until it is here, the first stands for it.)
            let marks = &marks[..marks.len() - 1];
            for (n, boxes) in marks.iter().enumerate() {
                // (lumbak's own is on a tile as big as an app's icon, around the square.)
                let out = if StartIcon::ALL[n].0 == StartIcon::Lumbak { (((ICON - GLYPH) * scale).round() / 2.0).ceil() } else { 0.0 };
                assert!(boxes.iter().all(|(s, _)| s.x >= -out && s.y >= -out && s.w >= 1.0 && s.x + s.w <= side + out && s.y + s.h <= side + out), "{n} at {scale}: {boxes:?}");
                assert!(marks[..n].iter().all(|other| other != boxes), "{n} at {scale}");
            }
        }
    }

    #[test]
    fn tab_goes_through_the_foot_and_back_to_the_list() {
        let round = |back| std::iter::successors(Some(tab(None, 3, back)), |at| at.map(|_| tab(*at, 3, back))).collect::<Vec<_>>();
        assert_eq!(round(false), [Some(0), Some(1), Some(2), None]);
        assert_eq!(round(true), [Some(2), Some(1), Some(0), None]);
        assert_eq!((tab(None, 0, false), tab(None, 0, true)), (None, None));
    }

    #[test]
    fn without_pins_or_apps_nothing_is_said_of_them() {
        assert_eq!(ROOM.home([0..0, 0..0], 1).0[0].key, Key::All);
        assert!(ROOM.home([0..2, 2..2], 0).0.iter().all(|p| p.key != Key::All));
        assert!(ROOM.home([0..0, 0..0], 0).0.is_empty());
    }

    #[test]
    fn rows_go_side_by_side_where_one_would_be_too_long() {
        let wide = Room { wide: 1072.0, columns: 9, ..ROOM };
        let (places, long) = wide.home([0..0, 0..0], 3);
        assert_eq!((places[1].at.w, places[2].at.x, places[2].at.y, places[3].at.y, long), (536.0, 536.0, 32.0, 76.0, 32.0 + 2.0 * 44.0));
        // What is found goes down first, as in a narrow one, and then down the next column.
        let found: Vec<usize> = (0..wide.most()).collect();
        let (places, long) = wide.results(&found, true);
        assert_eq!((places.len(), places[7].at.x, places[8].at.x, places[8].at.y, long), (16, 0.0, 536.0, 0.0, 352.0));
        assert_eq!(toward(&places, Some(1), Way::Down), Some(2));
        assert_eq!(toward(&places, Some(1), Way::Right), Some(9));
        assert_eq!(ROOM.most(), 8);
    }

    #[test]
    fn nothing_found_is_told_from_not_read_yet() {
        assert_eq!(ROOM.results(&[], true).0[0].key, Key::Nothing);
        assert_eq!(ROOM.results(&[], false).0[0].key, Key::Reading);
        assert_eq!(ROOM.results(&[7, 2], true).0[1], Place { key: Key::Thing(2), at: Shape { x: 0.0, y: 44.0, w: 576.0, h: 44.0, r: 14.0 } });
    }

    #[test]
    fn the_arrows_go_along_the_grid_and_down_to_the_list() {
        assert_eq!(from(Key::Pin(0), Way::Right), Some(Key::Pin(1)));
        assert_eq!(from(Key::Pin(1), Way::Down), Some(Key::Pin(7)));
        assert_eq!(from(Key::Pin(7), Way::Down), Some(Key::Thing(0)));
        assert_eq!(from(Key::Thing(0), Way::Down), Some(Key::Thing(1)));
        assert_eq!(from(Key::Thing(1), Way::Up), Some(Key::Thing(0)));
        // From the middle of the list to the nearest pin of the last line.
        assert_eq!(from(Key::Thing(0), Way::Up), Some(Key::Pin(7)));
    }

    #[test]
    fn at_an_end_the_arrows_stay() {
        assert_eq!(from(Key::Pin(5), Way::Right), None);
        assert_eq!(from(Key::Pin(6), Way::Left), None);
        assert_eq!(from(Key::Pin(3), Way::Up), None);
        assert_eq!(from(Key::Thing(2), Way::Down), None);
    }

    #[test]
    fn with_none_chosen_down_is_the_first() {
        let (places, _) = ROOM.home(PINS, 3);
        assert_eq!(toward(&places, None, Way::Down), Some(1));
        assert_eq!(toward(&places, None, Way::Up), None);
        assert_eq!(toward(&ROOM.results(&[], true).0, None, Way::Down), None);
    }

    #[test]
    fn the_strip_moves_only_as_much_as_it_must() {
        let row = |y| Shape { x: 0.0, y, w: 576.0, h: 44.0, r: 14.0 };
        assert_eq!(shows(row(100.0), 50.0, &ROOM, false), 50.0); // it shows already
        assert_eq!(shows(row(400.0), 0.0, &ROOM, false), 92.0); // its foot at the list's foot
        assert_eq!(shows(row(100.0), 300.0, &ROOM, false), 100.0); // its top at the list's top
        assert_eq!(shows(row(32.0), 300.0, &ROOM, true), 0.0); // the first: with the words over it
    }
}
