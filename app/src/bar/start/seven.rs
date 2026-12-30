//! Windows 7's Start menu, for that look (docs/WINDOWS7.md, section 5): a sheet of dark glass in the corner over the orb,
//! with a white pane at the left, the programs and under them the box to search in, and at the right the user's picture
//! and name, their folders, the PC's places and the button that shuts it down.
//!
//! Only the layout is its own, as Windows 10's is (ten.rs): a column that rolls, and what paints what comes near, is the same in
//! both ([`Pane`]). The pins stand first, a line, and those used most as far as there
//! is room; "All Programs" has them all in their place, in their folders, and something typed takes the white pane to the menu's other side
//! for what it finds.
//!
//! Nothing here moves by itself but the pane as it widens: all fades, where it is.
//!
//! Windows Vista's is the same menu cut another way ([`Cut`], docs/VISTA.md): the box is in the glass under the pane, which stays as
//! wide as it is; the links are others; and instead of one button there are the one that puts the PC to sleep, the one
//! that locks it, and the arrow.
use super::*;
use lumbak_compose::{Coat, DOWN, Rise, rise};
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
    pub(super) at: Shape,
    scale: f32,
    cut: &'static Cut,
    user: String,
    pub(super) field: Field,
    /// Enter came before there was anything to choose from: it is done when there is.
    pub(super) hurry: bool,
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
            return if ways.at.has(x, y) { (0..ways._words.len()).find(|i| ways.way(*i).has(left, down)).map(Spot::Way) } else { Some(Spot::Away) };
        }
        if let Some(i) = self.doors.iter().position(|at| at.has(x, y)) {
            return Some([Spot::Shut, Spot::More, Spot::Lock][i]);
        }
        if self.searching() && self.cross().has(x, y) {
            return Some(Spot::Cross);
        }
        if self.alone() {
            return self.found.under(x, y).map(Spot::App);
        }
        if self.framed.has(x, y) {
            return Some(Spot::Face);
        }
        if !self.searching() && self.turn.has(x, y) {
            return Some(Spot::Turn);
        }
        self.links.iter().position(|at| at.has(x, y)).map(Spot::Link).or_else(|| self.shown().under(x, y).map(Spot::App))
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
    pub(super) fn seven_open(&mut self, painter: &Painter, start: &mut Start, begun: Instant) -> Result<()> {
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
        start.opened(begun);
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

    /// What of the menu is at that point of the screen's window.
    // ponytail: what of the picture is out of the menu's top takes no click: that would need a second place for the pointer.
    pub(in crate::bar) fn hit_seven(&self, x: f32, y: f32) -> Option<Hit> {
        let seven = self.seven.as_ref().filter(|seven| seven.at.has(x, y))?;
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
        let mut read = FACE_READ.lock().unwrap_or_else(|e| e.into_inner());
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
        self.start_settle(&list.places, &mut list.things)?;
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
    pub(super) fn seven_pinned(&mut self, painter: &Painter, start: &mut Start, pins: &[String]) -> Result<()> {
        let Some(mut seven) = self.seven.take() else { return Ok(()) };
        self.seven_choose(&mut seven, None, false)?;
        start.gather(pins, &self.chosen, COLUMNS);
        start.follow(&mut seven.home.things);
        self.seven_home(start, &mut seven)?;
        self.start_settle(&seven.home.places, &mut seven.home.things)?;
        let to = seven.home.roll.to();
        self.supply(painter, start, &mut seven.home, &seven.pens, to, true)?;
        self.seven = Some(seven);
        Ok(())
    }

    /// What is in that place, or in the one that is lit, and its box on the screen. (start_item.rs)
    pub(super) fn seven_place(&self, spot: Option<Spot>) -> Option<(Key, Shape)> {
        let seven = self.seven.as_ref()?;
        let Spot::App(i) = spot.or(seven.on)? else { return None };
        let pane = seven.shown();
        let place = pane.places.get(i)?;
        Some((place.key, Shape { x: seven.at.x + pane.x + place.at.x, y: seven.at.y + pane.height(i) - place.at.h / 2.0, ..place.at }))
    }

    /// The light goes under that, or out.
    fn seven_choose(&mut self, seven: &mut Seven, to: Option<Spot>, keyed: bool) -> Result<()> {
        seven.keyed = keyed && to.is_some();
        let Some(out) = turned(&mut seven.on, to) else { return Ok(()) };
        if let Some(out) = out {
            seven.light(out, false)?;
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
        self.start_settle(&found.places, &mut found.things)?;
        let painted = self.supply(painter, start, found, &seven.pens, 0.0, was)?;
        let best = found.first().map(Spot::App);
        // (Another may be in the place that was lit.)
        self.seven_choose(seven, None, false)?;
        self.seven_choose(seven, best, false)?;
        start.searched(seven.field.text(), searched, painted, begun);
        Ok(())
    }

    /// An icon was read, or the user's picture.
    pub(super) fn seven_icons(&mut self, painter: &Painter, start: &mut Start) -> Result<()> {
        let Some(mut seven) = self.seven.take() else { return Ok(()) };
        for thing in [&mut seven.home, &mut seven.list, &mut seven.found].into_iter().flat_map(|pane| &mut pane.things) {
            self.seven_dress(painter, start, thing, true)?;
        }
        self.seven_face(painter, &mut seven, true)?;
        self.seven = Some(seven);
        Ok(())
    }

    /// What there is to find, or the user's name, was read.
    pub(super) fn seven_read(&mut self, painter: &Painter, start: &mut Start, other: Option<bool>) -> Result<Option<Ask>> {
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
                ask = self.seven_again(painter, start, &mut seven, kept)?;
                seven.hurry = hurry && ask.is_none() && start.looking();
            }
        } else if other.is_some() {
            // What was in a place isn't what is there now.
            if matches!(seven.on, Some(Spot::App(_))) {
                self.seven_choose(&mut seven, None, false)?;
            }
            self.start_leaves([&mut seven.home, &mut seven.list, &mut seven.found].into_iter().flat_map(|pane| std::mem::take(&mut pane.things)))?;
            self.seven_home(start, &mut seven)?;
            let to = seven.home.roll.to();
            self.supply(painter, start, &mut seven.home, &seven.pens, to, true)?;
            if seven.all {
                self.seven_all(start, &mut seven)?;
                let to = seven.list.roll.to();
                self.supply(painter, start, &mut seven.list, &seven.pens, to, true)?;
            }
            if seven.searching() {
                ask = self.seven_again(painter, start, &mut seven, None)?;
            }
        }
        self.seven = Some(seven);
        Ok(ask)
    }

    /// What is typed is looked for once more: what the user had gone to is lit, if it is still there, and an Enter that was waiting
    /// is answered.
    fn seven_again(&mut self, painter: &Painter, start: &mut Start, seven: &mut Seven, kept: Option<Key>) -> Result<Option<Ask>> {
        let hurry = seven.hurry;
        self.seven_sought(painter, start, seven, true)?;
        if let Some(i) = found::again(&seven.found.places, kept) {
            self.seven_choose(seven, Some(Spot::App(i)), false)?;
        }
        seven.on.filter(|_| hurry).map_or(Ok(None), |best| self.seven_do(painter, start, seven, best, false))
    }

    /// Something was typed.
    pub(super) fn seven_typed(&mut self, painter: &Painter, start: &mut Start, unit: u16) -> Result<()> {
        let Some(mut seven) = self.seven.take() else { return Ok(()) };
        let was = seven.searching();
        match typed(&mut seven.field, unit) {
            Some(true) => self.seven_sought(painter, start, &mut seven, was)?,
            Some(false) => self.seven_write(&seven)?,
            None => {}
        }
        self.seven = Some(seven);
        Ok(())
    }

    /// The light goes there by the keys, and the column rolls as little as it must to show it.
    fn seven_go(&mut self, painter: &Painter, start: &mut Start, seven: &mut Seven, to: Spot) -> Result<()> {
        self.seven_choose(seven, Some(to), true)?;
        let Spot::App(i) = to else { return Ok(()) };
        let (pane, pens) = seven.pane();
        self.pane_shows(painter, start, pane, pens, i)
    }

    /// A key that isn't text. As in the other looks' menus, but that the arrows go on from the programs to "All Programs",
    /// and to the sides between them and the links.
    pub(super) fn seven_key(&mut self, painter: &Painter, start: &mut Start, seven: &mut Seven, key: usize) -> Result<Option<Ask>> {
        let (way, back, on) = (Way::of(key), key == TAB && shift(), seven.on);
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
                    let to = next_way(at, all, back || way == Some(Way::Up));
                    self.seven_choose(seven, Some(Spot::Way(to)), true)?;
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
                let to = goes(&pane.places, from, &pane.room, key).map(Spot::App);
                match way {
                    Some(Way::Right) if !alone => Some(Spot::Link(nearest(&seven.links, from.map_or(0.0, |i| pane.height(i))))),
                    Some(Way::Down) => to.or((!searching).then_some(Spot::Turn)),
                    _ => to,
                }
            }
        };
        if let Some(to) = to {
            self.seven_go(painter, start, seven, to)?;
        }
        Ok(None)
    }

    /// The wheel turned with the pointer there: what the white pane has rolls.
    pub(super) fn seven_wheel(&mut self, painter: &Painter, start: &mut Start, at: (f32, f32), notches: f32) -> Result<()> {
        let Some(mut seven) = self.seven.take() else { return Ok(()) };
        if seven.ways.is_none() {
            let (pane, pens) = seven.pane();
            self.pane_turns(painter, start, pane, pens, notches)?;
        }
        seven.near = None;
        self.seven = Some(seven);
        self.seven_point(Some(at))
    }

    /// The pointer moved, or left. What it is on is lit; on nothing, nothing is, but what the keys chose and the best that
    /// was found.
    pub(super) fn seven_point(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let Some(mut seven) = self.seven.take_if(|seven| seven.near != at) else { return Ok(()) };
        seven.near = at;
        let over = at.filter(|(x, y)| seven.at.has(*x, *y)).and_then(|(x, y)| seven.pick(x - seven.at.x, y - seven.at.y));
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

    /// A click on that, or Enter for it.
    pub(super) fn seven_do(&mut self, painter: &Painter, start: &mut Start, seven: &mut Seven, spot: Spot, keyed: bool) -> Result<Option<Ask>> {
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
    pub(super) fn play_seven(&self, first: impl FnOnce() + Send + 'static) {
        let Some(seven) = &self.seven else { return };
        let (player, at, scale) = (self.player(300), seven.at, seven.scale);
        let middle = |s: Shape| (at.x + s.x + s.w / 2.0, at.y + s.y + s.h / 2.0);
        let (links, turn, [shut, more]) = (seven.links.iter().copied().map(middle).collect::<Vec<_>>(), middle(seven.turn), {
            let [shut, more, _] = seven.doors;
            [shut, more].map(middle)
        });
        let cross = middle(seven.cross());
        std::thread::spawn(move || {
            first();
            let p = player.begins();
            let over = |y: f32| (at.x + 100.0 * scale, at.y + y * scale);
            let [tab, enter, esc, left, up, right, down]: [usize; 7] = [0x09, 0x0D, 0x1B, 0x25, 0x26, 0x27, 0x28];
            p.step("open");
            p.wait(2000);
            p.step("the pointer down the programs, and down the links");
            (0..5).for_each(|i| { p.point(over(30.0 + ROW * i as f32)); p.wait(200) });
            links.iter().for_each(|link| { p.point(*link); p.wait(200) });
            p.wait(400);
            p.step("all the programs, the wheel there and back, and Back");
            p.click(turn);
            p.wait(1000);
            (0..3).for_each(|_| { p.wheel(over(200.0), -2); p.wait(200) });
            p.wait(700);
            p.wheel(over(200.0), 6);
            p.wait(700);
            p.click(turn);
            p.wait(900);
            p.step("typed: what it finds takes the menu");
            p.write("calc");
            p.wait(1400);
            p.write("\u{8}\u{8}\u{8}onf");
            p.wait(900);
            p.press(down, 3);
            p.wait(500);
            p.step("nothing found, and the cross: all is back");
            p.write("zzqx");
            p.wait(900);
            p.click(cross);
            p.wait(1100);
            p.step("the arrows: the programs, across to the links, and back");
            p.press(down, 3);
            p.press(right, 1);
            p.press(down, 3);
            p.press(left, 1);
            p.press(up, 1);
            p.wait(600);
            p.step("Tab: All Programs, and on; Shut down under the pointer, not clicked");
            p.press(tab, 3);
            p.wait(500);
            p.point(shut);
            p.wait(900);
            p.step("its arrow: the ways of leaving; one by the keys, only said");
            p.click(more);
            p.wait(900);
            p.press(esc, 1);
            p.wait(500);
            p.press(enter, 1);
            p.wait(500);
            p.press(down, 1);
            p.wait(700);
            p.press(enter, 1);
        });
    }
}

#[cfg(test)]
mod tests;
