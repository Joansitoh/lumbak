//! Windows 7's Start menu, for that look (docs/WINDOWS7.md, section 5): a sheet of dark glass in the corner over the orb,
//! with a white pane at the left, the programs and under them the box to search in, and at the right the user's picture
//! and name, their folders, the PC's places and the button that shuts it down.
//!
//! Only the layout is its own, as Windows 10's is (start10.rs, and it is under it for what they share: a column that
//! rolls, [`Pane`], and what paints what comes near). The pins stand first, a line, and those used most as far as there
//! is room; "All Programs" has them all in their place, in their folders, and something typed takes the white pane to the menu's other side
//! for what it finds.
//!
//! Nothing here moves by itself but the pane as it widens: all fades, where it is.
//!
//! Windows Vista's is the same menu cut another way ([`Cut`], docs/VISTA.md): the box is in the glass under the pane, which stays as
//! wide as it is; the links are others; and instead of one button there are the one that puts the PC to sleep, the one
//! that locks it, and the arrow.

use super::*;
use lumbak_compose::{Coat, DOWN, shaded};
use std::collections::BTreeMap;

const fn ink(a: u8, rgb: u32) -> Color {
    Color { A: a, R: (rgb >> 16) as u8, G: (rgb >> 8) as u8, B: rgb as u8 }
}

// Its measures, px at 100 % (the paper's).
const ROW: f32 = 38.0;
/// From the menu's edge to the white pane, how wide that is, and from it to a row.
const INSIDE: f32 = 9.0;
const SHEET: f32 = 250.0;
const AIR: f32 = 2.0;
/// The line between the pins and the most used; a row of all the programs, one of what is found, and a heading there.
const SPLIT: f32 = 9.0;
const SMALL: f32 = 19.0;
const FOUND: f32 = 21.0;
const HEAD: f32 = 27.0;
/// "All Programs", and the band under the pane with the box in it.
const TURN: f32 = 23.0;
const BAND: f32 = 45.0;
const BOX: f32 = 22.0;
/// An icon's side, by a big row and by a small one; how far in it is, and the names.
const ICONS: [f32; 2] = [32.0, 16.0];
const ASIDE: f32 = 3.0;
/// The first link's middle, from one to the next, how much more a line between two takes, and a link's height.
const FIRST: f32 = 60.0;
const LINK: f32 = 35.0;
const MORE: f32 = 3.0;
const HIGH: f32 = 33.0;
/// The user's picture, the glass around it, and how much of that is out of the menu.
const FACE: f32 = 48.0;
const FRAMED: f32 = 56.0;
const OUT: f32 = 24.0;
/// The button that shuts down, without its arrow, and that; and what the arrow brings.
const SHUT: f32 = 74.0;
const ARROW: f32 = 20.0;
/// In Windows Vista: the one that sleeps, as wide as the one that locks; what is between them; and from the pane's foot to the box and to
/// the menu's.
const SLEEP: f32 = 50.0;
const BETWEEN: f32 = 2.0;
const UNDER: f32 = 6.0;
const GLASS: f32 = 39.0;
const WAY: f32 = 22.0;
const WAYS: f32 = 150.0;

const INK: Color = ink(255, 0);
const GREY: Color = ink(255, 0x6D6D6D);
const TITLE: Color = ink(255, 0x003399);
const BLUE: Color = ink(255, 0x4A7EBB);
const RULE: Color = ink(255, 0xD6E5F5);
/// A folder, from the system's own icon font.
const YELLOW: Color = ink(255, 0xE9B949);
const FOLDER: &str = "\u{E8D5}";
/// The white pane: around it, and its band with the line over it.
const FOOT: [Color; 2] = [ink(255, 0xF1F5FB), ink(255, 0xCCD9EA)];
const CLEAR: Color = ink(0, 0);

/// Under the pointer, on the white pane and on the glass; the glass around the picture; and the blue button, and a part
/// of it under the pointer.
const HOT: Coat = Coat { ramp: &[(0.0, ink(255, 0xD2E6FC)), (1.0, ink(255, 0xB4D5FC))], to: DOWN, line: ink(255, 0x7099C9), inner: ink(255, 0xE8F1FD), page: None };
const LIT: Coat = Coat { ramp: &[(0.0, ink(92, 0xD8E8F8)), (0.48, ink(58, 0xB4CCE4)), (0.481, ink(20, 0x7898B8)), (1.0, ink(66, 0xA8CCEC))], to: DOWN, line: ink(150, 0xA8C4DC), inner: ink(40, 0xFFFFFF), page: None };
const FRAME: Coat = Coat { ramp: &[(0.0, ink(200, 0xEAF2FA)), (0.48, ink(150, 0xC0D4E6)), (0.481, ink(120, 0x8CA8C0)), (1.0, ink(170, 0xC4DCF0))], to: DOWN, line: ink(230, 0x1B3346), inner: ink(190, 0xF0F8FF), page: None };
const DOOR: Coat = Coat { ramp: &[(0.0, ink(255, 0x8FA9C1)), (0.48, ink(255, 0x5F7F9C)), (0.481, ink(255, 0x3B5D7D)), (1.0, ink(255, 0x5B86AC))], to: DOWN, line: ink(255, 0x1E3850), inner: ink(110, 0xFFFFFF), page: None };
const PRESS: Coat = Coat { ramp: &[(0.0, ink(120, 0xE8F6FF)), (0.48, ink(80, 0xA8DCFF)), (0.481, ink(60, 0x40A8F0)), (1.0, ink(150, 0x90E0FF))], to: DOWN, line: CLEAR, inner: ink(120, 0xE0F4FF), page: None };
/// The same in Windows Vista: on the pane, on the black glass, and around the picture; and its buttons, the one that sleeps in amber.
const HOT_VISTA: Coat = Coat { ramp: &[(0.0, ink(255, 0xEDF7FD)), (1.0, ink(255, 0xD3ECFA))], to: DOWN, line: ink(255, 0xB8E2F8), inner: ink(150, 0xFFFFFF), page: None };
const LIT_VISTA: Coat = Coat { ramp: &[(0.0, ink(96, 0xFFFFFF)), (0.48, ink(40, 0xFFFFFF)), (0.481, ink(120, 0x05080C)), (1.0, ink(40, 0x8CB4D8))], to: DOWN, line: ink(230, 0x05080C), inner: ink(96, 0xFFFFFF), page: None };
const FRAME_VISTA: Coat = Coat { ramp: &[(0.0, ink(190, 0xE6F2F8)), (0.48, ink(140, 0x9CC4D4)), (0.481, ink(120, 0x48808C)), (1.0, ink(200, 0x14C2DC))], to: DOWN, line: ink(235, 0x0A1A24), inner: ink(210, 0xE8FAFF), page: None };
const AMBER: Coat = Coat { ramp: &[(0.0, ink(255, 0xBCB495)), (0.1, ink(255, 0xA09567)), (0.48, ink(255, 0x675F5A)), (0.481, ink(255, 0x302721)), (1.0, ink(255, 0x403822))], to: DOWN, line: ink(255, 0x05080C), inner: ink(70, 0xFFFFFF), page: None };
const STEEL: Coat = Coat { ramp: &[(0.0, ink(255, 0xB9BDC4)), (0.1, ink(255, 0x9CA2AA)), (0.48, ink(255, 0x525964)), (0.481, ink(255, 0x141E2D)), (1.0, ink(255, 0x323E50))], to: DOWN, line: ink(255, 0x05080C), inner: ink(70, 0xFFFFFF), page: None };

/// What a link says, in both languages, and what it opens.
type Link = (fn() -> &'static str, &'static str);

/// What each of the two menus has its own way. (px at 100 %.)
struct Cut {
    wide: f32,
    /// How many programs it has room for at the least, and all that is over and under them.
    rows: usize,
    rest: f32,
    /// Where the names are, by a big icon and by a small one.
    names: [f32; 2],
    /// The box is on a band of the pane; or in the glass under it, which goes on beside what is found.
    band: bool,
    /// The links at the right, from the top; the first says the user's name. After which of them there is a line.
    links: &'static [Link],
    splits: &'static [usize],
    /// The pane's two lines.
    rim: [Color; 2],
    ground: &'static Coat,
    hot: &'static Coat,
    lit: &'static Coat,
    frame: &'static Coat,
}

// (Windows 7 had "Games" too, which Windows no longer has. Vista also.)
const SEVEN: Cut = Cut {
    wide: 411.0,
    rows: 10,
    rest: 96.0,
    names: [42.0, 24.0],
    band: true,
    links: &[
        PERSONAL, DOCUMENTS, PICTURES, MUSIC, COMPUTER, CONTROL,
        (|| crate::say("Devices and Printers", "Dispositivos e impresoras"), "ms-settings:connecteddevices"),
        PROGRAMS, HELP,
    ],
    splits: &[3, 4],
    rim: [ink(255, 0xC6D5EC), ink(255, 0x324663)],
    ground: &skin::DARK,
    hot: &HOT,
    lit: &LIT,
    frame: &FRAME,
};

const VISTA: Cut = Cut {
    wide: 405.0,
    rows: 12,
    rest: 86.0,
    names: [38.0, 23.0],
    band: false,
    links: &[
        PERSONAL, DOCUMENTS, PICTURES, MUSIC,
        (|| crate::say("Search", "Buscar"), "search-ms:"),
        (|| crate::say("Recent Items", "Elementos recientes"), "shell:Recent"),
        COMPUTER,
        (|| crate::say("Network", "Red"), "shell:NetworkPlacesFolder"),
        (|| crate::say("Connect To", "Conectar a"), "ms-settings:network"),
        CONTROL, PROGRAMS, HELP,
    ],
    splits: &[3, 8],
    rim: [ink(255, 0x979DA6), ink(255, 0x3A3A3A)],
    ground: &skin::VISTA_DARK,
    hot: &HOT_VISTA,
    lit: &LIT_VISTA,
    frame: &FRAME_VISTA,
};

const PERSONAL: Link = (|| crate::say("Personal folder", "Carpeta personal"), "shell:Profile");
const DOCUMENTS: Link = (|| crate::say("Documents", "Documentos"), "shell:Personal");
const PICTURES: Link = (|| crate::say("Pictures", "Imágenes"), "shell:My Pictures");
const MUSIC: Link = (|| crate::say("Music", "Música"), "shell:My Music");
const COMPUTER: Link = (|| crate::say("Computer", "Equipo"), "shell:MyComputerFolder");
const CONTROL: Link = (|| crate::say("Control Panel", "Panel de control"), "shell:ControlPanelFolder");
const PROGRAMS: Link = (|| crate::say("Default Programs", "Programas predeterminados"), "ms-settings:defaultapps");
const HELP: Link = (|| crate::say("Help and Support", "Ayuda y soporte técnico"), "ms-contact-support:");
fn link_name(link: &Link, user: &str) -> String {
    if link.1 == PERSONAL.1 && !user.is_empty() { user.to_string() } else { (link.0)().to_string() }
}

/// What the arrow by the button brings. (Windows Vista's button is another.)
fn leaving(cut: &Cut) -> Vec<(&'static str, power::Action)> {
    use power::Action::*;
    let mut all = vec![(crate::say("Log off", "Cerrar sesión"), SignOut), (crate::say("Lock", "Bloquear"), Lock), (crate::say("Restart", "Reiniciar"), Restart), (crate::say("Sleep", "Suspender"), Sleep)];
    if !cut.band {
        all.push((crate::say("Shut down", "Apagar"), ShutDown));
    }
    all
}

/// Something of the menu that can be lit and clicked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    /// By its place among the programs that show, or among what was found.
    App(usize),
    /// "All Programs", or "Back".
    Turn,
    Link(usize),
    /// The user's picture.
    Face,
    Shut,
    /// Windows Vista's, that locks.
    Lock,
    /// The arrow by that, and what it brings.
    More,
    Way(usize),
    /// The cross at the end of the box.
    Cross,
    /// Anywhere else while the ways of leaving show: they go.
    Away,
}

/// The user's picture as it was last read, for the next time too; and whether that is news to the menu.
pub(in crate::bar::start) static READ: Mutex<Read> = Mutex::new(Read { face: None, new: false });

pub(in crate::bar::start) struct Read {
    pub face: Option<Icon>,
    pub new: bool,
}

/// It is read, that big, off this thread, and `tell` called if it is another than it was. (The user may have chosen
/// another since. Not in a test: it is theirs.)
pub(in crate::bar::start) fn read_face(tell: fn(), side: u32) {
    if cfg!(test) {
        return;
    }
    std::thread::spawn(move || {
        let face = programs::face(side);
        let mut read = READ.lock().unwrap_or_else(|e| e.into_inner());
        if face.is_some() && face.as_ref().map(|p| &p.bgra) != read.face.as_ref().map(|p| &p.bgra) {
            *read = Read { face, new: true };
            drop(read);
            tell();
        }
    });
}

/// Somebody, for who has chosen no picture, in the box of that side.
pub(in crate::bar::start) fn somebody(dc: &Context, side: f32, of: [Color; 2]) -> Result<()> {
    shaded(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: 0.0 }, &[(0.0, of[0]), (1.0, of[1])])?;
    logo(dc, "M12 4.5A4.2 4.2 0 0 1 12 12.9A4.2 4.2 0 0 1 12 4.5zM3.5 24C3.5 17.8 7.2 14.6 12 14.6C16.8 14.6 20.5 17.8 20.5 24z", (0.0, 0.0), side, ink(235, 0xFFFFFF))
}

// ---- Where things go

/// How many programs there is room for: the pins, and some of the most used after them, of `most` that fit.
fn rows(pins: usize, least: usize, most: usize) -> usize {
    (pins + 3).clamp(least, most.max(least))
}

/// How many of the most used there is room for under so many pins, whole.
fn room_for(high: f32, row: f32, split: f32, pins: usize) -> usize {
    ((high - row * pins as f32 - if pins > 0 { split } else { 0.0 }) / row).max(0.0) as usize
}

/// The pins, a line, and the most used. And how long the strip is.
fn homed(room: &Room, split: f32, pins: usize, often: &[usize]) -> (Vec<Place>, f32) {
    let mut places: Vec<Place> = (0..pins).map(|i| room.line(Key::Pin(i), room.row * i as f32, room.row)).collect();
    let mut y = room.row * pins as f32;
    if pins > 0 && !often.is_empty() {
        places.push(room.line(Key::Used, y, split));
        y += split;
    }
    places.extend(often.iter().enumerate().map(|(n, i)| room.line(Key::Often(*i), y + room.row * n as f32, room.row)));
    (places, y + room.row * often.len() as f32)
}

/// What a thing found is, which is the group it goes in.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Group {
    Programs,
    Settings,
    Files,
}

const GROUPS: [Group; 3] = [Group::Programs, Group::Settings, Group::Files];

/// The words over a group of what was found: how many there are in it, and which it is.
/// (Another number is another heading, and is painted anew.)
fn heading(many: usize, group: Group) -> Key {
    Key::Letter(GROUPS.len() * many + group as usize)
}

/// What was found, the best first, each with what it is: in their groups under their headings, first the one that has the
/// best.
fn grouped(room: &Room, found: &[(usize, Group)], read: bool) -> (Vec<Place>, f32) {
    let Some((_, best)) = found.first() else { return (vec![room.line(if read { Key::Nothing } else { Key::Reading }, 0.0, room.label)], room.label) };
    let (mut places, mut y) = (Vec::new(), 0.0);
    for group in std::iter::once(*best).chain(GROUPS.into_iter().filter(|group| group != best)) {
        let many = found.iter().filter(|f| f.1 == group).count();
        if many > 0 {
            places.push(room.line(heading(many, group), y, room.label));
            y += room.label;
        }
        for (i, _) in found.iter().filter(|f| f.1 == group) {
            places.push(room.line(Key::Thing(*i), y, room.row));
            y += room.row;
        }
    }
    (places, y)
}

/// All the programs, each by the folder it is in: first those in none, then the folders by name, and in one that is open
/// what is in it, `inner` px further in.
fn shelved(room: &Room, inner: f32, folders: &[&str], open: &[Box<str>]) -> (Vec<Place>, f32) {
    let mut shelves: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    folders.iter().enumerate().for_each(|(i, folder)| shelves.entry(folder.to_lowercase()).or_default().push(i));
    let mut places: Vec<Place> = Vec::with_capacity(folders.len());
    let mut add = |key, by: f32| {
        let line = room.line(key, room.row * places.len() as f32, room.row);
        places.push(Place { at: Shape { x: line.at.x + by, w: line.at.w - by, ..line.at }, ..line });
    };
    // (No name comes before every name.)
    for apps in shelves.values() {
        let name = folders[apps[0]];
        if !name.is_empty() {
            add(Key::Folder(apps[0]), 0.0);
            if !open.iter().any(|o| **o == *name) {
                continue;
            }
        }
        let by = if name.is_empty() { 0.0 } else { inner };
        apps.iter().for_each(|i| add(Key::Thing(*i), by));
    }
    let long = room.row * places.len() as f32;
    (places, long)
}

/// A link's middle, from the menu's top.
fn middle(i: usize, splits: &[usize]) -> f32 {
    FIRST + LINK * i as f32 + MORE * splits.iter().filter(|after| i > **after).count() as f32
}

/// The link nearest to that height, of those with their middles there.
fn nearest(links: &[Shape], y: f32) -> usize {
    let far = |at: &Shape| (at.y + at.h / 2.0 - y).abs() as i32;
    links.iter().enumerate().min_by_key(|(_, at)| far(at)).map_or(0, |(i, _)| i)
}

// ---- What is on it

struct Ways {
    /// In the menu, though it may be out of it.
    at: Shape,
    row: f32,
    light: Light,
    _words: Vec<Surface>,
    view: View,
    _sheet: Plate,
}

impl Ways {
    fn way(&self, i: usize) -> Shape {
        Shape { x: ASIDE, y: ASIDE + self.row * i as f32, w: self.at.w - 2.0 * ASIDE, h: self.row, r: ASIDE }
    }
}

/// The menu while it is open.
pub(in crate::bar) struct Seven {
    at: Shape,
    scale: f32,
    cut: &'static Cut,
    user: String,
    field: Field,
    /// Enter came before there was anything to choose from: it is done when there is.
    hurry: bool,
    near: Option<(f32, f32)>,
    /// What is lit, which is what Enter is for; and whether the keys took the light there.
    on: Option<Spot>,
    keyed: bool,
    pens: Pens,
    /// What is on the glass is written with.
    word: Text,
    home: Pane,
    /// All of them, and whether they show.
    list: Pane,
    all: bool,
    /// The folders that are open in them.
    open: Vec<Box<str>>,
    found: Pane,
    turn: Shape,
    turned: Light,
    /// What it says: "All Programs", and "Back".
    says: [Surface; 2],
    links: Vec<Shape>,
    names: Vec<Surface>,
    lit: Light,
    /// The white pane: the line around it, itself, its band and the line over that.
    pane: [Plate; 4],
    hint: Surface,
    /// The magnifier, and the cross.
    ends: [Surface; 2],
    line: Surface,
    caret: Plate,
    /// The box all that is in.
    boxed: Shape,
    /// The button, its arrow, and the one that locks, which is nowhere in Windows 7's.
    doors: [Shape; 3],
    pressed: Light,
    ways: Option<Ways>,
    /// Where the user's picture is, and that.
    framed: Shape,
    face: Surface,
    _kept: (Vec<Plate>, Vec<Surface>),
    /// What gives way to what is found: the links, and what is under the programs; and the picture.
    side: View,
    under: View,
    over: View,
    _still: View,
    body: Rise,
}

impl Seven {
    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    fn searching(&self) -> bool {
        !self.field.text().is_empty()
    }

    /// The column that shows, and what it is written with.
    fn pane(&mut self) -> (&mut Pane, &Pens) {
        (if !self.field.text().is_empty() { &mut self.found } else if self.all { &mut self.list } else { &mut self.home }, &self.pens)
    }

    fn shown(&self) -> &Pane {
        if self.searching() { &self.found } else if self.all { &self.list } else { &self.home }
    }

    /// Where the cross answers.
    fn cross(&self) -> Shape {
        let side = self.px(BOX);
        Shape { x: self.boxed.x + self.boxed.w - side, y: self.boxed.y, w: side, h: side, r: 0.0 }
    }

    /// What is found has all the menu.
    fn alone(&self) -> bool {
        self.searching() && self.cut.band
    }

    /// The buttons, as they stand.
    fn buttons(&self) -> &'static [Spot] {
        if self.cut.band { &[Spot::Shut, Spot::More] } else { &[Spot::Shut, Spot::Lock, Spot::More] }
    }

    /// What is at that point of the menu.
    fn pick(&self, x: f32, y: f32) -> Option<Spot> {
        if let Some(ways) = &self.ways {
            let (left, down) = (x - ways.at.x, y - ways.at.y);
            return if within(ways.at, x, y) { (0..ways._words.len()).find(|i| within(ways.way(*i), left, down)).map(Spot::Way) } else { Some(Spot::Away) };
        }
        if let Some(i) = self.doors.iter().position(|at| within(*at, x, y)) {
            return Some([Spot::Shut, Spot::More, Spot::Lock][i]);
        }
        if self.searching() && within(self.cross(), x, y) {
            return Some(Spot::Cross);
        }
        if self.alone() {
            return self.found.under(x, y).map(Spot::App);
        }
        if within(self.framed, x, y) {
            return Some(Spot::Face);
        }
        if !self.searching() && within(self.turn, x, y) {
            return Some(Spot::Turn);
        }
        self.links.iter().position(|at| within(*at, x, y)).map(Spot::Link).or_else(|| self.shown().under(x, y).map(Spot::App))
    }

    /// Its light goes under that, or out.
    fn light(&mut self, spot: Spot, on: bool) -> Result<()> {
        match spot {
            Spot::App(i) => {
                let (pane, _) = self.pane();
                pane.light.go(pane.places.get(i).filter(|_| on).map(|p| p.at))
            }
            Spot::Turn => self.turned.go(on.then_some(self.turn)),
            Spot::Link(i) => self.lit.go(self.links.get(i).copied().filter(|_| on)),
            Spot::Shut | Spot::More | Spot::Lock => self.pressed.go(on.then_some(self.doors[match spot { Spot::Shut => 0, Spot::More => 1, _ => 2 }])),
            Spot::Way(i) => self.ways.as_mut().map_or(Ok(()), |ways| ways.light.go(on.then(|| ways.way(i)))),
            Spot::Face | Spot::Cross | Spot::Away => Ok(()),
        }
    }

    /// What Tab goes through.
    fn stops(&self) -> Vec<Spot> {
        let links = if self.alone() { 0 } else { self.links.len() };
        (!self.searching()).then_some(Spot::Turn).into_iter().chain((0..links).map(Spot::Link)).chain(self.buttons().iter().copied()).collect()
    }
}

/// So one shows where another did.
fn change(goes: &View, comes: &View) -> Result<()> {
    leave(goes.visual())?;
    rise(comes.visual(), 0.0)
}

/// A light with that finish.
fn light(painter: &Painter, scale: f32, coat: &'static Coat) -> Result<Light> {
    flyout::light(painter, scale, coat)
}

impl Bar {
    fn cut(&self) -> &'static Cut {
        if self.titled() { &VISTA } else { &SEVEN }
    }

    /// The menu comes. The pins are told, and what there is to find is being read ([`Bar::start`]).
    pub(in crate::bar::start) fn seven_open(&mut self, painter: &Painter, start: &mut Start, begun: Instant) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let word = Text::plain(painter, px(12.0), 400, WHITE)?;
        // As wide as the longest link needs, and as high as the pins.
        let left = px(INSIDE + SHEET);
        let cut = self.cut();
        let mut w = px(cut.wide);
        for link in &cut.links[1..] {
            w = w.max(left + px(15.0) + word.measure(&link_name(link, ""))?.0 + px(17.0));
        }
        // (With the picture out of its top, that has to be on the screen too.)
        let tallest = self.tallest() - if self.screen.edge == Edge::Top { 0.0 } else { px(OUT) };
        let rest = px(cut.rest);
        let most = ((tallest - rest) / px(ROW)) as usize;
        let h = (rest + px(ROW) * rows(start.pins.len(), cut.rows.min(most), most) as f32).min(tallest);
        let at = Shape { r: px(6.0), ..self.on_foot(self.ten_foot(), 0.0, (w, h), 0.0) };
        let dye = self.flat.as_ref().ok_or(windows::Win32::Foundation::E_UNEXPECTED)?.dye();
        let body = dye.rise(painter, &self.screen, at, cut.ground)?;
        body.flush()?;
        let view = |shown: bool| -> Result<View> {
            let view = View::new(painter, w, h)?;
            view.visual().SetOpacity(if shown { 1.0 } else { 0.0 })?;
            Ok(view)
        };
        let plate = |on: &View, at: Shape, tint: Color| -> Result<Plate> {
            let plate = Plate::new(painter, at, tint)?;
            on.visual().Children()?.InsertAtTop(plate.visual())?;
            Ok(plate)
        };
        let lights = |on: &View, coat| -> Result<Light> {
            let light = light(painter, scale, coat)?;
            light.plates.iter().try_for_each(|p| on.visual().Children()?.InsertAtTop(p.visual()))?;
            Ok(light)
        };
        let put = |on: &View, what: &Surface, x: f32, y: f32| -> Result<()> {
            what.place(x, y)?;
            on.visual().Children()?.InsertAtTop(what.visual())
        };
        let (mut plates, mut signs) = (Vec::new(), Vec::new());

        // The dark side. (At the top edge the picture has the bar over it: it stands in the menu, and all under it.)
        let side = view(true)?;
        body.hold(side.visual())?;
        let lit = lights(&side, cut.lit)?;
        let down = if body.hangs() { 32.0 } else { 0.0 };
        let links: Vec<Shape> = (0..cut.links.len()).map(|i| Shape { x: left + px(3.0), y: px(middle(i, cut.splits) + down) - px(HIGH / 2.0), w: w - left - px(3.0 + 6.0), h: px(HIGH), r: px(3.0) }).collect();
        for i in cut.splits {
            let y = px((middle(*i, cut.splits) + middle(i + 1, cut.splits)) / 2.0 + down);
            for (n, tint) in [ink(110, 0x000000), ink(46, 0xD8E8F8)].into_iter().enumerate() {
                plates.push(plate(&side, Shape { x: left + px(15.0), y: y + n as f32, w: w - left - px(15.0 + 13.0), h: 1.0, r: 0.0 }, tint)?);
            }
        }
        let names = links.iter().zip(cut.links).map(|(at, link)| self.seven_link(painter, &word, &side, *at, &link_name(link, &start.user))).collect::<Result<Vec<_>>>()?;

        // The white pane, over it: it is the one that widens.
        let sheet = Shape { x: px(INSIDE), y: px(INSIDE), w: px(SHEET), h: h - px(INSIDE) - px(if cut.band { INSIDE } else { GLASS }), r: px(3.0) };
        // (Without one, it is a line that isn't seen at the pane's foot.)
        let tall = if cut.band { px(BAND) } else { 0.0 };
        let band = Shape { y: sheet.y + sheet.h - tall.max(1.0), h: (tall - 1.0).max(1.0), x: sheet.x + 1.0, w: sheet.w - 2.0, r: if cut.band { px(2.0) } else { 0.0 } };
        let foot = if cut.band { FOOT } else { [CLEAR; 2] };
        let pane = [
            Plate::new(painter, Shape { x: sheet.x - 1.0, y: sheet.y - 1.0, w: sheet.w + 2.0, h: sheet.h + 2.0, r: sheet.r + 1.0 }, cut.rim[0])?,
            Plate::new(painter, sheet, WHITE)?,
            Plate::new(painter, band, foot[0])?,
            Plate::new(painter, Shape { h: 1.0, r: 0.0, ..band }, foot[1])?,
        ];
        pane[1].edge(1.0, cut.rim[1])?;
        pane.iter().try_for_each(|p| body.hold(p.visual()))?;

        let list_at = (sheet.x + px(AIR), sheet.y + px(AIR));
        let wide = |sheet: f32| sheet - 2.0 * px(AIR);
        let room = Room { wide: wide(sheet.w), columns: 1, cell: (0.0, 0.0), row: px(ROW), label: px(HEAD), round: px(3.0), high: h - rest };
        let made = |room: Room| -> Result<Pane> {
            let mut pane = Pane::new(painter, list_at, room, CLEAR, px(2.0))?;
            pane.light = light(painter, scale, cut.hot)?;
            pane.light.plates.iter().try_for_each(|p| pane.roll.hold(p.visual()))?;
            pane.thumb.tint(ink(90, 0))?;
            Ok(pane)
        };
        let (home, list) = (made(room)?, made(Room { row: px(SMALL), ..room })?);
        let found = made(Room { wide: if cut.band { wide(w - 2.0 * px(INSIDE)) } else { room.wide }, row: px(FOUND), high: sheet.h - tall - 2.0 * px(AIR), ..room })?;
        for (pane, shown) in [(&home, 1.0), (&list, 0.0), (&found, 0.0)] {
            pane.view.visual().SetOpacity(shown)?;
            body.hold(pane.view.visual())?;
        }

        // "All Programs", under a line.
        let pens = Pens { name: Text::plain(painter, px(12.0), 400, INK)?, typed: Text::plain(painter, px(12.0), 400, INK)?, sign: Text::plain_glyphs(painter, px(13.0), BLUE)? };
        let under = view(true)?;
        body.hold(under.visual())?;
        let turn = Shape { x: list_at.0, y: band.y - px(AIR) - px(TURN), w: room.wide, h: px(TURN), r: px(3.0) };
        plates.push(plate(&under, Shape { x: sheet.x + px(12.0), y: turn.y - px(4.0), w: sheet.w - px(24.0), h: 1.0, r: 0.0 }, RULE)?);
        let turned = lights(&under, cut.hot)?;
        let says_all = if cut.band { pens.name.clone() } else { Text::named(painter, "Segoe UI", px(12.0), 700, INK)? };
        let says = [(crate::say("All Programs", "Todos los programas"), "M8 5L15 12L8 19z"), (crate::say("Back", "Atrás"), "M15 5L8 12L15 19z")].map(|(what, sign)| -> Result<Surface> {
            let on = Surface::new(painter, turn.w as u32, turn.h as u32)?;
            let side = px(12.0);
            on.paint(|dc| {
                logo(dc, sign, (px(6.0), ((turn.h - side) / 2.0).round()), side, INK)?;
                says_all.draw(dc, what, px(cut.names[0]), ((turn.h - says_all.measure(what)?.1) / 2.0).round(), f32::MAX)
            })?;
            put(&under, &on, turn.x, turn.y)?;
            Ok(on)
        });
        let [all, back] = says;
        let says = [all?, back?];
        says[1].visual().SetOpacity(0.0)?;

        // The box in the band.
        let still = view(true)?;
        body.hold(still.visual())?;
        let field = if cut.band {
            Shape { x: px(INSIDE + 12.0), y: band.y + ((px(BAND) - px(BOX)) / 2.0).round(), w: sheet.w - px(28.0), h: px(BOX), r: px(1.0) }
        } else {
            Shape { x: sheet.x - 1.0, y: sheet.y + sheet.h + px(UNDER), w: sheet.w + 2.0, h: px(BOX), r: px(2.0) }
        };
        let on = plate(&still, field, WHITE)?;
        on.edge(1.0, ink(255, 0xA9B5C6))?;
        plates.push(on);
        let hint = flyout::words(painter, &Text::leaning(painter, px(12.0), GREY)?, if cut.band { crate::say("Search programs and settings", "Buscar programas y ajustes") } else { crate::say("Start Search", "Iniciar búsqueda") })?;
        put(&still, &hint, field.x + px(8.0), field.y + ((field.h - hint.size().1 as f32) / 2.0).round())?;
        let ends = [("\u{E721}", 13.0), ("\u{E711}", 8.0)].map(|(sign, size)| -> Result<Surface> {
            let on = flyout::words(painter, &Text::plain_glyphs(painter, px(size), BLUE)?, sign)?;
            let (sw, sh) = (on.size().0 as f32, on.size().1 as f32);
            put(&still, &on, field.x + field.w - px(BOX / 2.0) - (sw / 2.0).round(), field.y + ((field.h - sh) / 2.0).round())?;
            Ok(on)
        });
        let [glass, cross] = ends;
        let ends = [glass?, cross?];
        ends[1].visual().SetOpacity(0.0)?;
        let line = Surface::new(painter, (field.w - px(8.0) - px(BOX)) as u32, field.h as u32)?;
        put(&still, &line, field.x + px(8.0), field.y)?;
        let caret = Plate::new(painter, Shape { x: -px(3.0), y: px(4.0), w: px(1.0), h: field.h - 2.0 * px(4.0), r: 0.0 }, INK)?;
        line.visual().Children()?.InsertAtTop(caret.visual())?;

        // The button that shuts down, with its arrow in it; or, each by itself, the one that sleeps, the one that locks and the arrow.
        let says_shut = if cut.band { crate::say("Shut down", "Apagar") } else { "" };
        let shut = Shape { x: left + px(8.0), y: field.y, w: if cut.band { px(SHUT).max(word.measure(says_shut)?.0 + px(16.0)) } else { px(SLEEP) }, h: field.h, r: px(3.0) };
        let lock = Shape { x: shut.x + shut.w + px(BETWEEN), w: if cut.band { 0.0 } else { shut.w }, ..shut };
        let more = Shape { x: if cut.band { shut.x + shut.w } else { lock.x + lock.w + px(BETWEEN) }, w: px(ARROW), ..shut };
        let whole = Shape { w: more.x + more.w - shut.x, ..shut };
        for (at, coat) in if cut.band { vec![(whole, &DOOR)] } else { vec![(shut, &AMBER), (lock, &STEEL), (more, &STEEL)] } {
            let button = Plate::new(painter, at, CLEAR)?.coated(coat)?;
            still.visual().Children()?.InsertAtTop(button.visual())?;
            plates.push(button);
        }
        let pressed = lights(&still, &PRESS)?;
        if cut.band {
            plates.push(plate(&still, Shape { x: more.x, y: more.y + 1.0, w: 1.0, h: more.h - 2.0, r: 0.0 }, ink(170, 0x1E3850))?);
        }
        let on = Surface::new(painter, whole.w as u32, whole.h as u32)?;
        on.paint(|dc| {
            let ((sw, sh), side) = (word.measure(says_shut)?, px(10.0));
            word.draw(dc, says_shut, ((shut.w - sw) / 2.0).round(), ((shut.h - sh) / 2.0).round(), f32::MAX)?;
            let sign = pens.sign.tinted(WHITE);
            for (at, what) in [(shut, "\u{E7E8}"), (lock, "\u{E72E}")].into_iter().filter(|_| !cut.band) {
                let (gw, gh) = sign.measure(what)?;
                sign.draw(dc, what, at.x - shut.x + ((at.w - gw) / 2.0).round(), ((at.h - gh) / 2.0).round(), f32::MAX)?;
            }
            logo(dc, "M8 5L15 12L8 19z", (more.x - shut.x + ((more.w - side) / 2.0).round(), ((shut.h - side) / 2.0).round()), side, WHITE)
        })?;
        put(&still, &on, shut.x, shut.y)?;
        signs.push(on);

        // The picture, half out of the menu's top.
        let framed = Shape { x: left + ((w - left - px(FRAMED)) / 2.0).round(), y: if body.hangs() { px(8.0) } else { -px(OUT) }, w: px(FRAMED), h: px(FRAMED), r: px(4.0) };
        let over = View::new(painter, framed.w, framed.h)?;
        over.place(framed.x, framed.y)?;
        let glass = Plate::new(painter, Shape { x: 0.0, y: 0.0, ..framed }, CLEAR)?.coated(cut.frame)?;
        over.visual().Children()?.InsertAtTop(glass.visual())?;
        plates.push(glass);
        let face = Surface::new(painter, px(FACE) as u32, px(FACE) as u32)?;
        face.paint(|dc| somebody(dc, px(FACE), [ink(255, 0xB4DDF4), ink(255, 0x2F7DBE)]))?;
        put(&over, &face, px((FRAMED - FACE) / 2.0), px((FRAMED - FACE) / 2.0))?;
        body.over(over.visual())?;
            let mut seven = Seven {
            at, scale, cut, user: start.user.clone(), field: Field::default(), hurry: false, near: None, on: None, keyed: false, pens, word, home, list, all: false, open: Vec::new(), found, turn, turned, says, links, names, lit, pane,
            hint, ends, line, caret, boxed: field, doors: [shut, more, lock], pressed, ways: None, framed, face, _kept: (plates, signs), side, under, over, _still: still, body,
        };
        self.seven_home(start, &mut seven)?;
        self.supply(painter, start, &mut seven.home, &seven.pens, 0.0, false)?;
        self.seven_write(&seven)?;
        self.seven_face(painter, &mut seven, false)?;
        seven.body.come(0.0)?;
        rise(seven.over.visual(), 0.0)?;
        self.seven = Some(seven);
        // (An orb that is out over the bar is over the menu's foot too.)
        if let Some(aero) = self.flat.as_ref().and_then(|f| f.aero.as_ref()) {
            aero.raise()?;
        }
        read_face(start.tell[1], px(FACE) as u32);
        if start.timing {
            eprintln!("start: open in {:.1} ms", ms(begun.elapsed()));
        }
        self.lay()
    }
    /// The menu goes, for `to`, or stays if that is what it is.
    pub(in crate::bar) fn seven_away(&mut self, to: Option<Panel>) -> Result<()> {
        if let Some(seven) = self.seven.take_if(|_| to != Some(Panel::Start)) {
            seven.body.go()?;
            leave(seven.over.visual())?;
            self.bin(seven);
        }
        Ok(())
    }

    pub(in crate::bar::start) fn seven_at(&self) -> Option<Shape> {
        self.seven.as_ref().map(|seven| seven.at)
    }

    pub(in crate::bar::start) fn seven_text(&self) -> Option<&str> {
        self.seven.as_ref().map(|seven| seven.field.text())
    }

    /// What of the menu is at that point of the screen's window.
    // ponytail: what of the picture is out of the menu's top takes no click: that would need a second place for the pointer.
    pub(in crate::bar) fn hit_seven(&self, x: f32, y: f32) -> Option<Hit> {
        let seven = self.seven.as_ref().filter(|seven| within(seven.at, x, y))?;
        Some(Hit::Found(seven.pick(x - seven.at.x, y - seven.at.y).map(Pick::Seven)))
    }

    /// The words of a link, on `side`.
    fn seven_link(&self, painter: &Painter, word: &Text, side: &View, at: Shape, says: &str) -> Result<Surface> {
        let (inset, room) = (self.px(12.0), at.w - self.px(12.0 + 8.0));
        let (w, h) = word.measure(says)?;
        let on = Surface::new(painter, w.min(room) as u32, h as u32)?;
        on.paint(|dc| word.draw(dc, says, 0.0, 0.0, room))?;
        on.place(at.x + inset, at.y + ((at.h - h) / 2.0).round())?;
        side.visual().Children()?.InsertAtTop(on.visual())?;
        Ok(on)
    }

    /// The user's picture as it was last read, over what was there. `late`: it is seen to come, if it is another.
    fn seven_face(&mut self, painter: &Painter, seven: &mut Seven, late: bool) -> Result<()> {
        let mut read = READ.lock().unwrap_or_else(|e| e.into_inner());
        if !std::mem::take(&mut read.new) && late {
            return Ok(());
        }
        let Some(p) = &read.face else { return Ok(()) };
        let side = seven.px(FACE);
        let on = Surface::new(painter, side as u32, side as u32)?;
        on.paint(|dc| picture(dc, &p.bgra, (p.w, p.h), (0.0, 0.0), (side, side)))?;
        let inset = seven.px((FRAMED - FACE) / 2.0);
        on.place(inset, inset)?;
        seven.over.visual().Children()?.InsertAtTop(on.visual())?;
        if late {
            on.enter(0.0, 0.0)?;
        }
        self.bin(std::mem::replace(&mut seven.face, on));
        Ok(())
    }

    /// The pins and the most used have their places.
    fn seven_home(&self, start: &Start, seven: &mut Seven) -> Result<()> {
        let (room, split, pins) = (seven.home.room, seven.px(SPLIT), start.pins.len());
        let most = room_for(room.high, room.row, split, pins); // (always there, as in Windows 7: `start_used` is of the other menus)
        let pinned = |i: &usize| start.pins.iter().any(|p| p.0.eq_ignore_ascii_case(&start.entry(*i).key));
        let often: Vec<usize> = start.often(most + pins).into_iter().filter(|i| !pinned(i)).take(most).collect();
        seven.home.set(homed(&room, split, pins, &often))
    }

    /// And all the programs, by name, in their folders.
    fn seven_all(&self, start: &Start, seven: &mut Seven) -> Result<()> {
        let room = seven.list.room;
        let places = if start.stamp.is_some() {
            let folders: Vec<&str> = start.index.apps().iter().map(|e| &*e.folder).collect();
            shelved(&room, seven.px(ICONS[1]), &folders, &seven.open)
        } else {
            (vec![room.line(Key::Reading, 0.0, room.label)], 0.0)
        };
        seven.list.set(places)
    }

    /// The folder in that place opens, or closes: what is under it makes room, and what is in it is brought into sight, as
    /// much of it as there is room for under its name.
    fn seven_unfold(&mut self, painter: &Painter, start: &mut Start, seven: &mut Seven, at: usize, first: usize) -> Result<()> {
        let folder = start.entry(first).folder.clone();
        match seven.open.iter().position(|o| *o == folder) {
            Some(i) => _ = seven.open.swap_remove(i),
            None => seven.open.push(folder),
        }
        let was = seven.list.roll.to();
        self.seven_all(start, seven)?;
        let list = &mut seven.list;
        self.start_settle(&list.places, &mut list.things)?.into_iter().for_each(|thing| self.bin(thing));
        let folder = list.places[at].at;
        let last = list.places[at + 1..].iter().take_while(|p| p.at.x > folder.x).last().map_or(folder, |p| p.at);
        let down = shows(last, list.roll.to(), &list.room, false);
        list.go(shows(folder, down, &list.room, false))?;
        self.supply(painter, start, list, &seven.pens, was, true)?;
        Ok(())
    }

    /// What goes in that place of the white pane, with its words painted.
    pub(super) fn seven_thing(&self, painter: &Painter, start: &Start, pens: &Pens, place: &Place) -> Result<Thing> {
        let (at, names) = (place.at, self.cut().names);
        let made = |w: f32| -> Result<Thing> {
            let face = Surface::new(painter, w.min(at.w).max(1.0) as u32, at.h as u32)?;
            face.place(at.x, at.y)?;
            Ok(Thing::new(place.key, at, face))
        };
        let words = |pen: &Text, what: &str, x: f32| -> Result<Thing> {
            let (w, h) = pen.measure(what)?;
            let thing = made(x + w)?;
            thing.face.paint(|dc| pen.draw(dc, what, x, ((at.h - h) / 2.0).round(), at.w - x - self.px(4.0)))?;
            Ok(thing)
        };
        // A line from there to the end.
        let rule = |dc: &Context, x: f32| fill(dc, Shape { x, y: (at.h / 2.0).round(), w: at.w - x - self.px(8.0), h: 1.0, r: 0.0 }, RULE);
        match place.key {
            Key::Pin(i) => words(&pens.name, &start.pins[i].1, self.px(names[0])),
            Key::Often(i) => words(&pens.name, &start.entry(i).name, self.px(names[0])),
            Key::Thing(i) => words(&pens.name, &start.entry(i).name, self.px(names[1])),
            Key::Folder(i) => {
                let thing = words(&pens.name, &start.entry(i).folder, self.px(names[1]))?;
                let sign = self.flat.as_ref().map_or(&self.glyph, |f| &f.glyph).tinted(YELLOW);
                let h = sign.measure(FOLDER)?.1;
                let on = Surface::new(painter, self.px(names[1]) as u32, at.h as u32)?;
                on.paint(|dc| sign.draw(dc, FOLDER, self.px(ASIDE), ((at.h - h) / 2.0).round(), f32::MAX))?;
                thing.face.visual().Children()?.InsertAtTop(on.visual())?;
                Ok(Thing { icon: Some(on), ..thing })
            }
            Key::Used => {
                let thing = made(at.w)?;
                thing.face.paint(|dc| rule(dc, self.px(8.0)))?;
                Ok(thing)
            }
            Key::Letter(n) => {
                let group = match GROUPS[n % GROUPS.len()] {
                    Group::Programs => crate::say("Programs", "Programas"),
                    Group::Settings => crate::say("Settings", "Configuración"),
                    Group::Files => crate::say("Files", "Archivos"),
                };
                let says = format!("{group} ({})", n / GROUPS.len());
                let (pen, x) = (pens.name.tinted(TITLE), self.px(6.0));
                let (w, h) = pen.measure(&says)?;
                let thing = made(at.w)?;
                thing.face.paint(|dc| {
                    pen.draw(dc, &says, x, ((at.h - h) / 2.0).round(), f32::MAX)?;
                    rule(dc, x + w + self.px(6.0))
                })?;
                Ok(thing)
            }
            Key::Nothing => words(&pens.name.tinted(GREY), crate::say("No items match your search.", "Ningún elemento coincide con la búsqueda."), self.px(6.0)),
            _ => words(&pens.name.tinted(GREY), start.waiting(), self.px(6.0)),
        }
    }

    /// Its icon goes on it, once it has been read.
    pub(super) fn seven_dress(&self, painter: &Painter, start: &mut Start, thing: &mut Thing, late: bool) -> Result<()> {
        if thing.icon.is_some() {
            return Ok(());
        }
        let side = self.px(ICONS[usize::from(matches!(thing.key, Key::Thing(_)))]);
        let Some(icon) = self.icon_of(painter, start, thing.key, side)? else { return Ok(()) };
        icon.place(self.px(ASIDE), ((thing.at.h - side) / 2.0).round())?;
        if late {
            icon.enter(0.0, 0.0)?;
        }
        thing.face.visual().Children()?.InsertAtTop(icon.visual())?;
        thing.icon = Some(icon);
        Ok(())
    }

    /// The pins are these, or the most used are others: what stays makes room, or closes in. (start_item.rs)
    // ponytail: the menu keeps the height it opened with; the pins it has no room for are under the wheel.
    pub(in crate::bar::start) fn seven_pinned(&mut self, painter: &Painter, start: &mut Start, pins: &[String]) -> Result<()> {
        let Some(mut seven) = self.seven.take() else { return Ok(()) };
        self.seven_choose(&mut seven, None, false)?;
        start.gather(pins, &self.chosen, COLUMNS);
        start.follow(&mut seven.home.things)?;
        self.seven_home(start, &mut seven)?;
        self.start_settle(&seven.home.places, &mut seven.home.things)?.into_iter().for_each(|thing| self.bin(thing));
        let to = seven.home.roll.to();
        self.supply(painter, start, &mut seven.home, &seven.pens, to, true)?;
        self.seven = Some(seven);
        Ok(())
    }

    /// What is in that place, or in the one that is lit, and its box on the screen. (start_item.rs)
    pub(in crate::bar::start) fn seven_place(&self, spot: Option<Spot>) -> Option<(Key, Shape)> {
        let seven = self.seven.as_ref()?;
        let Spot::App(i) = spot.or(seven.on)? else { return None };
        let pane = seven.shown();
        let place = pane.places.get(i)?;
        Some((place.key, Shape { x: seven.at.x + pane.x + place.at.x, y: seven.at.y + pane.height(i) - place.at.h / 2.0, ..place.at }))
    }

    /// An Enter that was waiting for the apps isn't any more.
    pub(in crate::bar::start) fn seven_calm(&mut self) {
        if let Some(seven) = &mut self.seven {
            seven.hurry = false;
        }
    }

    /// The light goes under that, or out.
    fn seven_choose(&mut self, seven: &mut Seven, to: Option<Spot>, keyed: bool) -> Result<()> {
        seven.keyed = keyed && to.is_some();
        let was = std::mem::replace(&mut seven.on, to);
        if was == to {
            return Ok(());
        }
        if let Some(was) = was.filter(|was| to.is_none_or(|to| std::mem::discriminant(&to) != std::mem::discriminant(was))) {
            seven.light(was, false)?;
        }
        to.map_or(Ok(()), |to| seven.light(to, true))
    }

    /// The ways of leaving show over their arrow, or go.
    fn seven_ways(&mut self, painter: &Painter, seven: &mut Seven, show: bool, keyed: bool) -> Result<()> {
        if let Some(old) = seven.ways.take() {
            leave(old.view.visual())?;
            self.bin(old);
        }
        self.seven_choose(seven, None, false)?;
        if !show {
            return Ok(());
        }
        let (all, pen, row, inset) = (leaving(seven.cut), &seven.pens.name, seven.px(WAY), seven.px(12.0));
        let mut w = seven.px(WAYS);
        for (says, _) in &all {
            w = w.max(pen.measure(says)?.0 + 2.0 * inset);
        }
        let h = row * all.len() as f32 + 2.0 * ASIDE;
        // (All of it in the menu, where the pointer is asked for.)
        let more = seven.doors[1];
        let sheet = if seven.cut.band { &skin::SHEET } else { &skin::VISTA_SHEET };
        let at = Shape { x: more.x.min(seven.at.w - w - seven.px(4.0)), y: more.y - h - seven.px(2.0), w, h, r: 0.0 };
        let view = View::new(painter, w, h)?;
        view.place(at.x, at.y)?;
        let sheet = Plate::new(painter, Shape { x: 0.0, y: 0.0, ..at }, CLEAR)?.coated(sheet)?;
        let light = light(painter, seven.scale, seven.cut.hot)?;
        [&sheet, &light.plates[0], &light.plates[1]].into_iter().try_for_each(|p| view.visual().Children()?.InsertAtTop(p.visual()))?;
        let mut ways = Ways { at, row, light, _words: Vec::new(), view, _sheet: sheet };
        for (i, (says, _)) in all.iter().enumerate() {
            let (on, line) = (flyout::words(painter, pen, says)?, ways.way(i));
            on.place(inset, line.y + ((line.h - on.size().1 as f32) / 2.0).round())?;
            ways.view.visual().Children()?.InsertAtTop(on.visual())?;
            ways._words.push(on);
        }
        seven.body.hold(ways.view.visual())?;
        rise(ways.view.visual(), 0.0)?;
        seven.ways = Some(ways);
        if keyed { self.seven_choose(seven, Some(Spot::Way(0)), true) } else { Ok(()) }
    }

    /// All the programs show, or the first ones again.
    fn seven_turn(&mut self, painter: &Painter, start: &mut Start, seven: &mut Seven) -> Result<()> {
        self.seven_choose(seven, None, false)?;
        seven.all = !seven.all;
        if seven.all {
            self.seven_all(start, seven)?;
            seven.list.roll.put(0.0)?;
            seven.list.thumb.put(seven.list.thumb())?;
            self.supply(painter, start, &mut seven.list, &seven.pens, 0.0, false)?;
        }
        let n = usize::from(seven.all);
        seven.says[1 - n].fade(0.0)?;
        seven.says[n].fade(1.0)?;
        if seven.all { change(&seven.home.view, &seven.list.view) } else { change(&seven.list.view, &seven.home.view) }
    }

    /// The box's line: what is typed, and the caret after it.
    fn seven_write(&self, seven: &Seven) -> Result<()> {
        written(&seven.line, &seven.caret, &seven.pens.typed, &seven.field, "", seven.scale)?;
        seven.caret.blink()
    }

    /// What is typed is other: what it finds takes the menu, or gives it back. `was`: whether there was anything before.
    fn seven_sought(&mut self, painter: &Painter, start: &mut Start, seven: &mut Seven, was: bool) -> Result<()> {
        let (begun, is) = (Instant::now(), seven.searching());
        seven.hurry = false;
        if seven.ways.is_some() {
            self.seven_ways(painter, seven, false, false)?;
        }
        if was != is {
            // (A place of the one is no place of the other.)
            seven.on = None;
            [&mut seven.home, &mut seven.list, &mut seven.found].into_iter().map(|pane| &mut pane.light).chain([&mut seven.turned, &mut seven.lit]).try_for_each(|light| light.go(None))?;
            // (Windows Vista's stays, and the links beside it.)
            let by = seven.at.w - 2.0 * seven.px(INSIDE) - seven.px(SHEET);
            for plate in seven.pane.iter().filter(|_| seven.cut.band) {
                let to = plate.to();
                plate.go(Shape { w: if is { to.w + by } else { to.w - by }, ..to })?;
            }
            let shown = if seven.all { &seven.list.view } else { &seven.home.view };
            for view in [shown, &seven.under, &seven.side, &seven.over].into_iter().take(if seven.cut.band { 4 } else { 2 }) {
                if is { leave(view.visual())? } else { rise(view.visual(), 0.0)? }
            }
            if is { rise(seven.found.view.visual(), 0.0)? } else { leave(seven.found.view.visual())? }
            let (gone, seen) = if is { (0.0, 1.0) } else { (1.0, 0.0) };
            seven.hint.fade(gone)?;
            seven.ends[0].fade(gone)?;
            seven.ends[1].fade(seen)?;
        }
        self.seven_write(seven)?;
        if !is {
            return Ok(());
        }
        let found = &mut seven.found;
        if !was {
            found.things.clear();
        }
        // (With room for all the headings.)
        let most = ((found.room.high - GROUPS.len() as f32 * found.room.label) / found.room.row).max(1.0) as usize;
        let group = |entry: &Entry| if entry.file() { Group::Files } else if entry.page() { Group::Settings } else { Group::Programs };
        let ids: Vec<(usize, Group)> = start.results(seven.field.text(), most).into_iter().map(|i| (i, group(start.entry(i)))).collect();
        let searched = begun.elapsed();
        found.set(grouped(&found.room, &ids, start.knows()))?;
        self.start_settle(&found.places, &mut found.things)?.into_iter().for_each(|thing| self.bin(thing));
        let painted = self.supply(painter, start, found, &seven.pens, 0.0, was)?;
        let best = found.first().map(Spot::App);
        // (Another may be in the place that was lit.)
        self.seven_choose(seven, None, false)?;
        self.seven_choose(seven, best, false)?;
        if start.timing {
            eprintln!("start: \"{}\" searched in {:.0} µs, {painted} painted, {:.1} ms in all", seven.field.text(), searched.as_secs_f64() * 1e6, ms(begun.elapsed()));
        }
        Ok(())
    }

    /// An icon was read, or the user's picture.
    pub(in crate::bar::start) fn seven_icons(&mut self, painter: &Painter, start: &mut Start) -> Result<()> {
        let Some(mut seven) = self.seven.take() else { return Ok(()) };
        for thing in [&mut seven.home, &mut seven.list, &mut seven.found].into_iter().flat_map(|pane| &mut pane.things) {
            self.seven_dress(painter, start, thing, true)?;
        }
        self.seven_face(painter, &mut seven, true)?;
        self.seven = Some(seven);
        Ok(())
    }

    /// What there is to find, or the user's name, was read.
    pub(in crate::bar::start) fn seven_read(&mut self, painter: &Painter, start: &mut Start, other: Option<bool>) -> Result<Option<Ask>> {
        let Some(mut seven) = self.seven.take() else { return Ok(None) };
        if seven.user != start.user {
            seven.user.clone_from(&start.user);
            let new = self.seven_link(painter, &seven.word, &seven.side, seven.links[0], &link_name(&seven.cut.links[0], &seven.user))?;
            new.enter(0.0, 0.0)?;
            let old = std::mem::replace(&mut seven.names[0], new);
            old.leave()?;
            self.bin(old);
        }
        let mut ask = None;
        if start.only_found() {
            if seven.searching() {
                let lit = match seven.on { Some(Spot::App(i)) => Some(i), _ => None };
                let (hurry, kept) = (seven.hurry, found::gone_to(&seven.found.places, lit));
                self.seven_sought(painter, start, &mut seven, true)?;
                if let Some(i) = found::again(&seven.found.places, kept) {
                    self.seven_choose(&mut seven, Some(Spot::App(i)), false)?;
                }
                if let (true, Some(best)) = (hurry, seven.on) {
                    ask = self.seven_do(painter, start, &mut seven, best, false)?;
                }
                seven.hurry = hurry && ask.is_none() && start.looking();
            }
        } else if other.is_some() {
            // What was in a place isn't what is there now.
            if matches!(seven.on, Some(Spot::App(_))) {
                self.seven_choose(&mut seven, None, false)?;
            }
            for old in [&mut seven.home, &mut seven.list, &mut seven.found].into_iter().flat_map(|pane| std::mem::take(&mut pane.things)) {
                old.face.leave()?;
                self.bin(old);
            }
            self.seven_home(start, &mut seven)?;
            let to = seven.home.roll.to();
            self.supply(painter, start, &mut seven.home, &seven.pens, to, true)?;
            if seven.all {
                self.seven_all(start, &mut seven)?;
                let to = seven.list.roll.to();
                self.supply(painter, start, &mut seven.list, &seven.pens, to, true)?;
            }
            if seven.searching() {
                let hurry = seven.hurry;
                self.seven_sought(painter, start, &mut seven, true)?;
                if let (true, Some(best)) = (hurry, seven.on) {
                    ask = self.seven_do(painter, start, &mut seven, best, false)?;
                }
            }
        }
        self.seven = Some(seven);
        Ok(ask)
    }

    /// Something was typed.
    pub(in crate::bar::start) fn seven_typed(&mut self, painter: &Painter, start: &mut Start, unit: u16) -> Result<()> {
        let Some(mut seven) = self.seven.take() else { return Ok(()) };
        let (was, before, first) = (seven.searching(), seven.field.text().len(), seven.field.selected());
        if seven.field.typed(unit) {
            if first || seven.field.text().len() != before {
                self.seven_sought(painter, start, &mut seven, was)?;
            } else {
                self.seven_write(&seven)?; // all of it selected is the same text
            }
        }
        self.seven = Some(seven);
        Ok(())
    }

    /// The light goes there by the keys, and the column rolls as little as it must to show it.
    fn seven_go(&mut self, painter: &Painter, start: &mut Start, seven: &mut Seven, to: Spot) -> Result<()> {
        self.seven_choose(seven, Some(to), true)?;
        let Spot::App(i) = to else { return Ok(()) };
        let (pane, pens) = seven.pane();
        let at = pane.places[i].at;
        let was = pane.go(shows(at, pane.roll.to(), &pane.room, pane.first() == Some(i)))?;
        self.supply(painter, start, pane, pens, was, true).map(|_| ())
    }

    /// A key that isn't text. As in the other looks' menus, but that the arrows go on from the programs to "All Programs",
    /// and to the sides between them and the links.
    pub(in crate::bar::start) fn seven_key(&mut self, painter: &Painter, start: &mut Start, key: usize) -> Result<Option<Ask>> {
        let Some(mut seven) = self.seven.take() else { return Ok(None) };
        let ask = self.seven_does(painter, start, &mut seven, key);
        self.seven = Some(seven);
        ask
    }

    fn seven_does(&mut self, painter: &Painter, start: &mut Start, seven: &mut Seven, key: usize) -> Result<Option<Ask>> {
        const TAB: usize = 0x09;
        const ENTER: usize = 0x0D;
        const ESC: usize = 0x1B;
        let way = match key {
            0x25 => Some(Way::Left),
            0x26 => Some(Way::Up),
            0x27 => Some(Way::Right),
            0x28 => Some(Way::Down),
            _ => None,
        };
        let back = key == TAB && !cfg!(test) && unsafe { GetKeyState(VK_SHIFT.0.into()) } < 0;
        let on = seven.on;
        if seven.ways.is_some() {
            let (all, at) = (leaving(seven.cut).len(), if let Some(Spot::Way(i)) = on { Some(i) } else { None });
            match (key, way) {
                (ESC, _) | (_, Some(Way::Left)) => {
                    self.seven_ways(painter, seven, false, false)?;
                    self.seven_choose(seven, Some(Spot::More), true)?;
                }
                (ENTER, _) => return at.map_or(Ok(None), |i| self.seven_do(painter, start, seven, Spot::Way(i), true)),
                // Round and round, as in a menu.
                (TAB, _) | (_, Some(Way::Up | Way::Down)) => {
                    let to = if back || way == Some(Way::Up) { at.unwrap_or(0) + all - 1 } else { at.map_or(0, |i| i + 1) };
                    self.seven_choose(seven, Some(Spot::Way(to % all)), true)?;
                }
                _ => {}
            }
            return Ok(None);
        }
        let (last, searching, alone, buttons) = (seven.links.len() - 1, seven.searching(), seven.alone(), seven.buttons());
        let to = match (key, on) {
            (ESC, _) => {
                if seven.field.clear() {
                    self.seven_sought(painter, start, seven, true)?;
                    self.seven_choose(seven, None, false)?;
                } else if seven.all {
                    self.seven_turn(painter, start, seven)?;
                } else {
                    return Ok(Some(Ask::Close));
                }
                None
            }
            (ENTER, Some(on)) => return self.seven_do(painter, start, seven, on, true),
            (ENTER, None) => {
                seven.hurry = start.looking() && searching;
                None
            }
            (TAB, _) => {
                let stops = seven.stops();
                let to = tab(stops.iter().position(|s| Some(*s) == on), stops.len(), back).map(|i| stops[i]);
                if to.is_none() {
                    let best = seven.found.first().map(Spot::App).filter(|_| searching);
                    self.seven_choose(seven, best, false)?;
                }
                to
            }
            (_, Some(Spot::Turn)) if way.is_some() => match way {
                Some(Way::Up) => seven.shown().at_height(seven.turn.y).map(Spot::App),
                Some(Way::Right) => Some(Spot::Link(nearest(&seven.links, seven.turn.y))),
                _ => None,
            },
            (_, Some(Spot::Link(i))) if way.is_some() => match way {
                Some(Way::Up) => Some(Spot::Link(i.saturating_sub(1))),
                Some(Way::Down) => Some(if i < last { Spot::Link(i + 1) } else { Spot::Shut }),
                Some(Way::Left) => {
                    let at = seven.links[i];
                    seven.shown().at_height(at.y + at.h / 2.0).map(Spot::App)
                }
                _ => None,
            },
            (_, Some(at)) if way.is_some() && let Some(n) = buttons.iter().position(|b| *b == at) => match way {
                Some(Way::Up) if !alone => Some(Spot::Link(last)),
                Some(Way::Right) => buttons.get(n + 1).copied(),
                Some(Way::Left) if n > 0 => Some(buttons[n - 1]),
                Some(Way::Left) if !searching => Some(Spot::Turn),
                _ => None,
            },
            _ => {
                let from = if let Some(Spot::App(i)) = on { Some(i) } else { None };
                let pane = seven.shown();
                let step = |from, way| toward(&pane.places, from, way);
                let leap = |way| (1..(pane.room.high / pane.room.row) as usize).fold(from, |at, _| step(at, way).or(at));
                match (key, way) {
                    (0x21 /* Page Up */, _) => leap(Way::Up).map(Spot::App),
                    (0x22 /* Page Down */, _) => leap(Way::Down).map(Spot::App),
                    (0x24 /* Home */, _) => pane.first().map(Spot::App),
                    (0x23 /* End */, _) => pane.places.iter().rposition(Place::can_be_chosen).map(Spot::App),
                    (_, Some(Way::Right)) if !alone => Some(Spot::Link(nearest(&seven.links, from.map_or(0.0, |i| pane.height(i))))),
                    (_, Some(Way::Down)) => step(from, Way::Down).map(Spot::App).or((!searching).then_some(Spot::Turn)),
                    (_, Some(way)) => step(from, way).map(Spot::App),
                    _ => None,
                }
            }
        };
        if let Some(to) = to {
            self.seven_go(painter, start, seven, to)?;
        }
        Ok(None)
    }

    /// The wheel turned with the pointer there: what the white pane has rolls.
    pub(in crate::bar::start) fn seven_wheel(&mut self, painter: &Painter, start: &mut Start, at: (f32, f32), notches: f32) -> Result<()> {
        let Some(mut seven) = self.seven.take() else { return Ok(()) };
        if seven.ways.is_none() {
            let (pane, pens) = seven.pane();
            let was = pane.go((pane.roll.to() - (notches * 3.0 * pane.room.row).round()).min(pane.end()).max(0.0))?;
            self.supply(painter, start, pane, pens, was, true)?;
        }
        seven.near = None;
        self.seven = Some(seven);
        self.seven_point(Some(at))
    }

    /// The pointer moved, or left. What it is on is lit; on nothing, nothing is, but what the keys chose and the best that
    /// was found.
    pub(in crate::bar::start) fn seven_point(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let Some(mut seven) = self.seven.take_if(|seven| seven.near != at) else { return Ok(()) };
        seven.near = at;
        let over = at.filter(|(x, y)| within(seven.at, *x, *y)).and_then(|(x, y)| seven.pick(x - seven.at.x, y - seven.at.y));
        let over = over.filter(|spot| !matches!(spot, Spot::Away | Spot::Cross | Spot::Face));
        if over.is_some() {
            self.seven_choose(&mut seven, over, false)?;
        } else if !seven.keyed {
            let best = seven.found.first().map(Spot::App).filter(|_| seven.searching() && seven.ways.is_none());
            self.seven_choose(&mut seven, best, false)?;
        }
        self.seven = Some(seven);
        Ok(())
    }

    /// A click on that.
    pub(in crate::bar::start) fn seven_pick(&mut self, painter: &Painter, start: &mut Start, spot: Spot) -> Result<Option<Ask>> {
        let Some(mut seven) = self.seven.take() else { return Ok(None) };
        let ask = self.seven_do(painter, start, &mut seven, spot, false);
        self.seven = Some(seven);
        ask
    }

    fn seven_do(&mut self, painter: &Painter, start: &mut Start, seven: &mut Seven, spot: Spot, keyed: bool) -> Result<Option<Ask>> {
        Ok(match spot {
            Spot::App(at) if let Some(Key::Folder(first)) = seven.shown().places.get(at).map(|p| p.key) => {
                self.seven_unfold(painter, start, seven, at, first)?;
                None
            }
            Spot::App(i) => seven.shown().places.get(i).and_then(|place| match place.key {
                Key::Pin(i) => Some(Ask::Start(start.pins[i].0.clone())),
                Key::Thing(i) | Key::Often(i) => Some(start.opens(i)),
                _ => None,
            }),
            Spot::Turn => {
                self.seven_turn(painter, start, seven)?;
                self.seven_choose(seven, Some(Spot::Turn), keyed)?;
                None
            }
            Spot::Link(i) => Some(Ask::Open(seven.cut.links[i].1)),
            Spot::Face => Some(Ask::Account),
            Spot::Shut => Some(Ask::Power(if seven.cut.band { power::Action::ShutDown } else { power::Action::Sleep })),
            Spot::Lock => Some(Ask::Power(power::Action::Lock)),
            Spot::Way(i) => leaving(seven.cut).get(i).map(|way| Ask::Power(way.1)),
            Spot::More => {
                self.seven_ways(painter, seven, true, keyed)?;
                None
            }
            Spot::Away => {
                self.seven_ways(painter, seven, false, false)?;
                None
            }
            Spot::Cross => {
                seven.field.clear();
                self.seven_sought(painter, start, seven, true)?;
                None
            }
        })
    }

    /// The menu is played by itself, with messages to the bar's own window: the pointer over the programs, the links and the
    /// button, all the programs and the wheel, things typed, the arrows, and a way of leaving that a trial only says; after
    /// `first`, which leaves it open.
    pub(super) fn pretend_seven(&self, first: impl FnOnce() + Send + 'static) {
        let Some(seven) = &self.seven else { return };
        let (bar, screen, at, scale) = (self.screen.input().0 as isize, self.screen.rect, seven.at, seven.scale);
        let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
        let (links, turn, [shut, more]) = (seven.links.iter().copied().map(middle).collect::<Vec<_>>(), middle(seven.turn), {
            let [shut, more, _] = seven.doors;
            [shut, more].map(middle)
        });
        let cross = middle(seven.cross());
        std::thread::spawn(move || {
            first();
            let post = |message, what: usize, l: isize| unsafe { _ = PostMessageW(Some(HWND(bar as _)), message, WPARAM(what), LPARAM(l)) };
            let begun = Instant::now();
            let wait = |ms| std::thread::sleep(std::time::Duration::from_millis(ms));
            let step = |what: &str| eprintln!("step {:.1} s: {what}", begun.elapsed().as_secs_f32());
            // (px of the menu's own corner.)
            let two = |x: f32, y: f32| (((at.y + y) as i32) << 16 | (at.x + x) as i32 & 0xFFFF) as isize;
            let point = |(x, y): (f32, f32)| post(WM_MOUSEMOVE, 0, two(x, y));
            let click = |to: (f32, f32)| {
                point(to);
                wait(300);
                post(WM_LBUTTONUP, 0, two(to.0, to.1))
            };
            let wheel = |notches: i32| post(WM_MOUSEWHEEL, ((notches * 120) << 16) as u32 as usize, two(100.0 * scale + screen.left as f32, 200.0 * scale + screen.top as f32));
            let press = |key, times| (0..times).for_each(|_| { post(WM_KEYDOWN, key, 0); wait(250) });
            let write = |what: &str| what.encode_utf16().for_each(|unit| { post(WM_CHAR, unit as usize, 0); wait(90) });
            let [tab, enter, esc, left, up, right, down]: [usize; 7] = [0x09, 0x0D, 0x1B, 0x25, 0x26, 0x27, 0x28];
            step("open");
            wait(2000);
            step("the pointer down the programs, and down the links");
            (0..5).for_each(|i| { point((100.0 * scale, (30.0 + ROW * i as f32) * scale)); wait(200) });
            links.iter().for_each(|link| { point(*link); wait(200) });
            wait(400);
            step("all the programs, the wheel there and back, and Back");
            click(turn);
            wait(1000);
            (0..3).for_each(|_| { wheel(-2); wait(200) });
            wait(700);
            wheel(6);
            wait(700);
            click(turn);
            wait(900);
            step("typed: what it finds takes the menu");
            write("calc");
            wait(1400);
            write("\u{8}\u{8}\u{8}onf");
            wait(900);
            press(down, 3);
            wait(500);
            step("nothing found, and the cross: all is back");
            write("zzqx");
            wait(900);
            click(cross);
            wait(1100);
            step("the arrows: the programs, across to the links, and back");
            press(down, 3);
            press(right, 1);
            press(down, 3);
            press(left, 1);
            press(up, 1);
            wait(600);
            step("Tab: All Programs, and on; Shut down under the pointer, not clicked");
            press(tab, 3);
            wait(500);
            point(shut);
            wait(900);
            step("its arrow: the ways of leaving; one by the keys, only said");
            click(more);
            wait(900);
            press(esc, 1);
            wait(500);
            press(enter, 1);
            wait(500);
            press(down, 1);
            wait(700);
            press(enter, 1);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::seen::Seen;
    use super::*;
    use lumbak_core::search::Item;
    use lumbak_core::settings::Look;

    const ROOM: Room = Room { wide: 246.0, columns: 1, cell: (0.0, 0.0), row: 38.0, label: 27.0, round: 3.0, high: 380.0 };
    const NAMES: [&str; 30] = [
        "7-Zip File Manager", "Access", "Atlas", "Banco", "Bloc de notas", "Calculator", "Calendar", "Camera", "Character Map", "Command Prompt", "Control Panel", "Excel", "File Explorer", "Firefox",
        "Internet Information Services (IIS) Manager", "Maps", "Music", "Notepad", "Outlook", "Paint", "Photos", "PowerPoint", "Recorder", "Snipping Tool", "Steam", "Sticky Notes", "Terminal", "Weather", "Word", "Xbox",
    ];

    fn key(n: usize) -> String {
        format!(r"C:\Made up\s{n}.exe")
    }

    /// Start of a made-up user, with those apps read, `pins` of them pinned and six others used.
    fn start(pins: usize, scale: f32) -> Start {
        let mut start = Start::new(PathBuf::new(), [|| {}, || {}], false);
        let item = |n: usize, name: &str| Item { name: name.into(), key: key(n), target: String::new(), folder: if n % 5 == 2 { "Made-up tools" } else if n % 7 == 3 { "Games" } else { "" }.into(), ..Default::default() };
        let page = |name: &str, id: &str| Item { key: format!("page:{id}"), sign: Some('\u{E7F4}'), ..item(0, name) };
        start.index = Index::new(NAMES.iter().enumerate().map(|(n, name)| item(n, name)).chain([page("Calibrate the display", "display"), page("Camera privacy", "camera")]).collect());
        start.stamp = Some(Default::default());
        start.reading = true;
        start.user = "Somebody Else".into();
        for (n, side) in (0..NAMES.len()).flat_map(|n| ICONS.map(|side| (n, (side * scale).round() as u32))) {
            let [r, g, b] = [[46, 125, 214], [232, 98, 44], [53, 168, 83], [232, 181, 42], [138, 80, 200]][n * 7 % 5];
            let of = |i: u32| if (i % side).abs_diff(side / 2).max((i / side).abs_diff(side / 2)) < side * 2 / 5 { [b, g, r, 255] } else { [0; 4] };
            // (Every fourth has none.)
            start.icons.have.insert((key(n), side, false), (n % 4 != 3).then(|| Icon { w: side, h: side, bgra: (0..side * side).flat_map(of).collect() }));
        }
        start.pins = (0..pins).map(|n| (key(n), NAMES[n].into())).collect();
        (18..24).for_each(|n| start.started.add("", &key(n)));
        start
    }

    fn open(hangs: bool, scale: f32, pins: usize) -> Result<(Seen, Start)> {
        open_in(Look::Windows7, hangs, scale, pins)
    }

    fn open_in(look: Look, hangs: bool, scale: f32, pins: usize) -> Result<(Seen, Start)> {
        let (mut seen, mut start) = (Seen::new(look, hangs, scale)?, start(pins, scale));
        (seen.bar.chosen.icons_in_start, seen.bar.chosen.start_used) = (false, true);
        let keys: Vec<String> = start.pins.iter().map(|p| p.0.clone()).collect();
        let Seen { bar, engine, painter, .. } = &mut seen;
        bar.start(engine, painter, &mut start, &keys)?;
        Ok((seen, start))
    }

    fn write(seen: &mut Seen, start: &mut Start, what: &str) -> Result<()> {
        what.encode_utf16().try_for_each(|unit| seen.bar.start_typed(&seen.painter, start, unit))
    }

    /// The middle of that, on the screen.
    fn middle(seen: &Seen, of: impl Fn(&Seven) -> Shape) -> Option<(f32, f32)> {
        let seven = seen.bar.seven.as_ref()?;
        let at = of(seven);
        Some((seven.at.x + at.x + at.w / 2.0, seven.at.y + at.y + at.h / 2.0))
    }

    /// A click there does that.
    fn click(seen: &mut Seen, start: &mut Start, of: impl Fn(&Seven) -> Shape) -> Result<Option<Ask>> {
        let at = middle(seen, of);
        seen.bar.point(at)?;
        match at.and_then(|(x, y)| seen.bar.hit(x, y)) {
            Some(Hit::Found(Some(pick))) => seen.bar.start_pick(&seen.painter, start, pick),
            _ => panic!("nothing of Start there"),
        }
    }

    fn keys(places: &[Place]) -> Vec<Key> {
        places.iter().map(|p| p.key).collect()
    }

    #[test]
    fn the_most_used_stand_under_the_pins_after_a_line() {
        let (places, long) = homed(&ROOM, 9.0, 2, &[7, 4]);
        assert_eq!(keys(&places), [Key::Pin(0), Key::Pin(1), Key::Used, Key::Often(7), Key::Often(4)]);
        assert_eq!((places[3].at.y, long), (76.0 + 9.0, 4.0 * 38.0 + 9.0));
        assert_eq!(keys(&homed(&ROOM, 9.0, 1, &[]).0), [Key::Pin(0)]);
        assert_eq!(keys(&homed(&ROOM, 9.0, 0, &[3]).0), [Key::Often(3)]);
    }

    #[test]
    fn as_many_of_the_most_used_as_fit_whole() {
        assert_eq!([0, 4, 10, 12].map(|pins| room_for(380.0, 38.0, 9.0, pins)), [10, 5, 0, 0]);
        assert_eq!([rows(3, 10, 20), rows(12, 10, 20), rows(30, 10, 20), rows(3, 10, 5)], [10, 15, 20, 10]);
    }

    #[test]
    fn what_is_found_is_in_two_groups_and_the_best_one_first() {
        let (places, long) = grouped(&ROOM, &[(5, Group::Settings), (1, Group::Programs), (6, Group::Settings)], true);
        assert_eq!(keys(&places), [heading(2, Group::Settings), Key::Thing(5), Key::Thing(6), heading(1, Group::Programs), Key::Thing(1)]);
        assert_eq!(long, 2.0 * 27.0 + 3.0 * 38.0);
        assert_eq!(keys(&grouped(&ROOM, &[], true).0), [Key::Nothing]);
        assert_eq!(keys(&grouped(&ROOM, &[], false).0), [Key::Reading]);
    }

    #[test]
    fn the_folders_are_after_the_programs_and_an_open_one_has_its_own_further_in() {
        let folders = ["", "Tools", "Games", "", "tools"];
        assert_eq!(keys(&shelved(&ROOM, 16.0, &folders, &[]).0), [Key::Thing(0), Key::Thing(3), Key::Folder(2), Key::Folder(1)]);
        let (places, long) = shelved(&ROOM, 16.0, &folders, &["Games".into()]);
        assert_eq!(keys(&places), [Key::Thing(0), Key::Thing(3), Key::Folder(2), Key::Thing(2), Key::Folder(1)]);
        assert_eq!((places[3].at.x - places[2].at.x, places[3].at.y, long), (16.0, 3.0 * 38.0, 5.0 * 38.0));
    }

    #[test]
    fn a_click_on_a_folder_opens_it_where_it_is_and_another_closes_it() -> Result<()> {
        let (mut seen, mut start) = open(false, 1.0, 4)?;
        click(&mut seen, &mut start, |seven| seven.turn)?;
        // At the end of all: what is in it comes into sight.
        seen.bar.start_wheel(&seen.painter, &mut start, (100.0, 300.0), -20.0)?;
        let last = |seven: &Seven| seven.list.places.iter().rposition(|p| matches!(p.key, Key::Folder(_))).unwrap_or(0);
        let folder = move |seven: &Seven| {
            let i = last(seven);
            let at = seven.list.places[i].at;
            Shape { x: seven.list.x + at.x, y: seven.list.height(i) - at.h / 2.0, ..at }
        };
        let many = |seen: &Seen| seen.bar.seven.as_ref().map_or(0, |seven| seven.list.places.len());
        let shut = many(&seen);
        assert_eq!(click(&mut seen, &mut start, folder)?, None);
        assert_eq!(many(&seen), shut + 6);
        assert!(seen.bar.seven.as_ref().is_some_and(|seven| seven.list.end() > 0.0 && seven.list.roll.to() == seven.list.end()));
        seen.seen("start7-folder")?;
        click(&mut seen, &mut start, folder)?;
        assert_eq!(many(&seen), shut);
        Ok(())
    }

    #[test]
    fn a_line_between_two_links_moves_those_under_it() {
        assert_eq!([0, 3, 4, 5, 8].map(middle_of), [60.0, 165.0, 203.0, 241.0, 346.0]);
    }

    fn middle_of(i: usize) -> f32 {
        super::middle(i, SEVEN.splits)
    }

    #[test]
    fn it_opens_over_the_orb_and_a_click_on_a_program_starts_it() -> Result<()> {
        let (mut seen, mut start) = open(false, 1.0, 4)?;
        let at = seen.bar.start_at().ok_or_else(windows::core::Error::empty)?;
        assert_eq!((at.x, at.y + at.h, at.h), (0.0, 600.0, 476.0));
        assert!(at.w >= SEVEN.wide);
        let row = |i: usize| move |seven: &Seven| { let p = seven.home.places[i].at; Shape { x: seven.home.x + p.x, y: seven.home.y + p.y, ..p } };
        assert_eq!(click(&mut seen, &mut start, row(1))?, Some(Ask::Start(key(1))));
        seen.seen("start7")?;
        // (The line between the pins and the others is nothing to click on.)
        assert_eq!(click(&mut seen, &mut start, row(5))?, Some(Ask::Start(key(23)))); // (the last one started)
        Ok(())
    }

    #[test]
    fn the_links_and_the_button_say_what_they_open() -> Result<()> {
        let (mut seen, mut start) = open(false, 1.0, 7)?;
        for (i, link) in SEVEN.links.iter().enumerate() {
            assert_eq!(click(&mut seen, &mut start, |seven| seven.links[i])?, Some(Ask::Open(link.1)));
        }
        seen.seen("start7-link")?;
        assert_eq!(click(&mut seen, &mut start, |seven| seven.doors[0])?, Some(Ask::Power(power::Action::ShutDown)));
        assert_eq!(click(&mut seen, &mut start, |seven| seven.doors[1])?, None);
        let way = |i: usize| move |seven: &Seven| seven.ways.as_ref().map_or(seven.at, |ways| { let at = ways.way(i); Shape { x: ways.at.x + at.x, y: ways.at.y + at.y, ..at } });
        assert_eq!(click(&mut seen, &mut start, way(1))?, Some(Ask::Power(power::Action::Lock)));
        seen.seen("start7-ways")?;
        // Anywhere else they go, and nothing else is done.
        assert_eq!(click(&mut seen, &mut start, |seven| seven.links[2])?, None);
        assert!(seen.bar.seven.as_ref().is_some_and(|seven| seven.ways.is_none()));
        Ok(())
    }

    #[test]
    fn all_the_programs_take_the_pane_and_esc_goes_back_and_then_out() -> Result<()> {
        const ESC: usize = 0x1B;
        let (mut seen, mut start) = open(false, 1.25, 7)?;
        assert!(seen.bar.seven.as_ref().is_some_and(|seven| seven.at.y + seven.framed.y >= 0.0), "all of the picture is on the screen");
        click(&mut seen, &mut start, |seven| seven.turn)?;
        seen.seen("start7-all")?;
        seen.bar.start_wheel(&seen.painter, &mut start, (100.0, 300.0), -20.0)?;
        assert!(seen.bar.seven.as_ref().is_some_and(|seven| seven.all && seven.list.roll.to() == seven.list.end() && seven.list.end() > 0.0));
        seen.seen("start7-all-end")?;
        assert_eq!(seen.bar.start_key(&seen.painter, &mut start, ESC)?, None);
        assert!(seen.bar.seven.as_ref().is_some_and(|seven| !seven.all));
        assert_eq!(seen.bar.start_key(&seen.painter, &mut start, ESC)?, Some(Ask::Close));
        Ok(())
    }

    #[test]
    fn what_is_typed_takes_the_menu_and_enter_starts_the_best() -> Result<()> {
        let (mut seen, mut start) = open(false, 1.0, 7)?;
        let wide = |seen: &Seen| seen.bar.seven.as_ref().map(|seven| seven.pane[1].to().w);
        let before = wide(&seen);
        write(&mut seen, &mut start, "ca")?;
        seen.seen("start7-found")?;
        assert!(wide(&seen) > before);
        assert!(matches!(seen.bar.start_key(&seen.painter, &mut start, 0x0D)?, Some(Ask::Start(key)) if start.index.find(&key).is_some_and(|i| start.entry(i).name.starts_with("Ca"))));
        write(&mut seen, &mut start, "zzz")?;
        seen.seen("start7-nothing")?;
        assert_eq!(seen.bar.start_key(&seen.painter, &mut start, 0x0D)?, None);
        // The cross empties the box, and all is as it was.
        assert_eq!(click(&mut seen, &mut start, |seven| seven.cross())?, None);
        assert_eq!((wide(&seen), seen.bar.start_text()), (before, ""));
        seen.seen("start7-back")?;
        Ok(())
    }

    #[test]
    fn the_arrows_go_down_the_programs_and_across_to_the_links() -> Result<()> {
        let (mut seen, mut start) = open(false, 1.0, 2)?;
        let mut go = |key: usize| -> Result<Option<Spot>> {
            seen.bar.start_key(&seen.painter, &mut start, key)?;
            Ok(seen.bar.seven.as_ref().and_then(|seven| seven.on))
        };
        let [left, up, right, down] = [0x25, 0x26, 0x27, 0x28];
        assert_eq!((go(down)?, go(down)?, go(down)?), (Some(Spot::App(0)), Some(Spot::App(1)), Some(Spot::App(3))));
        assert_eq!((go(0x23)?, go(down)?, go(up)?), (Some(Spot::App(8)), Some(Spot::Turn), Some(Spot::App(8))));
        assert_eq!((go(0x24)?, go(right)?, go(down)?, go(left)?), (Some(Spot::App(0)), Some(Spot::Link(0)), Some(Spot::Link(1)), Some(Spot::App(3))));
        Ok(())
    }

    #[test]
    fn unpinned_the_rest_closes_in_and_the_menu_stays() -> Result<()> {
        let (mut seen, mut start) = open(false, 1.0, 4)?;
        let at = seen.bar.start_at();
        seen.bar.start_pinned(&seen.painter, &mut start, &[key(0), key(2)])?;
        seen.seen("start7-unpinned")?;
        let seven = seen.bar.seven.as_ref().ok_or_else(windows::core::Error::empty)?;
        assert_eq!(keys(&seven.home.places)[..3], [Key::Pin(0), Key::Pin(1), Key::Used]);
        assert!(seen.bar.start_at() == at);
        Ok(())
    }

    #[test]
    fn under_a_bar_at_the_top_the_picture_is_in_it() -> Result<()> {
        let (seen, _) = open(true, 1.0, 4)?;
        assert!(seen.bar.seven.as_ref().is_some_and(|seven| seven.framed.y > 0.0 && seven.at.y == 40.0));
        seen.seen("start7-top")?;
        Ok(())
    }

    /// Windows Vista's: the pane stays as it is beside what is typed, with the links there; and its three buttons.
    #[test]
    fn vistas_keeps_its_links_and_has_a_button_for_each_thing() -> Result<()> {
        let (mut seen, mut start) = open_in(Look::WindowsVista, false, 1.0, 5)?;
        let at = seen.bar.start_at().ok_or_else(windows::core::Error::empty)?;
        assert_eq!((at.x, at.y + at.h, at.w, at.h), (0.0, 610.0, 405.0, 542.0));
        seen.seen("vista-start")?;
        for (i, link) in VISTA.links.iter().enumerate() {
            assert_eq!(click(&mut seen, &mut start, |seven| seven.links[i])?, Some(Ask::Open(link.1)));
        }
        seen.seen("vista-start-link")?;
        for (door, does) in [(0, power::Action::Sleep), (2, power::Action::Lock)] {
            assert_eq!(click(&mut seen, &mut start, |seven| seven.doors[door])?, Some(Ask::Power(does)));
        }
        click(&mut seen, &mut start, |seven| seven.doors[1])?;
        seen.seen("vista-start-ways")?;
        click(&mut seen, &mut start, |seven| seven.links[0])?;
        click(&mut seen, &mut start, |seven| seven.turn)?;
        seen.seen("vista-start-all")?;
        let wide = |seen: &Seen| seen.bar.seven.as_ref().map(|seven| seven.pane[1].to().w);
        let before = wide(&seen);
        write(&mut seen, &mut start, "ca")?;
        seen.seen("vista-start-found")?;
        assert_eq!((wide(&seen), click(&mut seen, &mut start, |seven| seven.links[1])?), (before, Some(Ask::Open(DOCUMENTS.1))));
        Ok(())
    }

    #[test]
    fn it_goes_with_all_it_has() -> Result<()> {
        let (mut seen, _) = open(false, 1.0, 4)?;
        seen.bar.open(None)?;
        assert!(!seen.bar.starting());
        Ok(())
    }
}
