//! Windows 10's Start menu, for that look (`docs/WINDOWS10.md`, "Start menu"): a rail of buttons at the left, all the
//! apps under their letters, and the pins as tiles at the right. Square and dark, on the bar's top edge at the left
//! of the screen, where it comes up from behind the bar.
//!
//! Only the layout is its own. What it shows, what is found, the keys and the icons are start.rs's: the same
//! [`Start`], [`Field`], places and arrows. Something typed takes the whole menu for what it finds; the list and
//! the tiles wait behind it as they were.
//!
//! As there, each thing is painted once, when it comes near what shows, and what moves is moved by the
//! compositor. The light doesn't glide here: in Windows 10 it comes up where it is wanted while it goes
//! out where it was. Closed, nothing of it is left.
use super::*;

use lumbak_compose::{Rise, rise};
use lumbak_core::search::fold;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CHAR, WM_KEYDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL};

/// Windows 7's, under this one for its columns that roll.
#[path = "start7.rs"]
pub(super) mod start7;

// Its measures, px at 100 % (the paper's).
const WIDE: f32 = 648.0;
const HIGH: f32 = 600.0;
/// The rail, and a button of it.
const RAIL: f32 = 48.0;
const LIST: f32 = 272.0;
const ROW: f32 = 36.0;
/// From the menu's top to the first letter and the tiles' heading, which are on one line.
const TOP: f32 = 10.0;
/// From the list's side to an icon, and to a name.
const PAD: f32 = 16.0;
const NAME: f32 = 48.0;
/// Where the tiles are, a tile, and from one to the next. As many to a line.
const TILES: f32 = 324.0;
const TILE: f32 = 100.0;
const STEP: f32 = 104.0;
const COLUMNS: usize = 3;
/// The most used, before all the apps: so many at most, as Windows 10 had.
const OFTEN: usize = 6;
const FIELD: f32 = 40.0;
/// What the power button and the user's bring: at least this wide, its rows, and over and under them.
const WAYS: f32 = 192.0;
const WAY: f32 = 32.0;
const AIR: f32 = 8.0;

const PANE: Color = Color { A: 240, R: 31, G: 31, B: 31 };
/// A row or a button under the pointer; a tile, and what one under the pointer has over that, and its edge.
const LIT: Color = Color { A: 26, ..WHITE };
const FACE: Color = Color { A: 26, ..WHITE };
const RAISED: Color = Color { A: 17, ..WHITE };
const EDGE: Color = Color { A: 128, ..WHITE };
const FAINT: Color = Color { A: 153, ..WHITE };
const THUMB: Color = Color { A: 77, ..WHITE };
// ponytail: Windows 10's own blue. The user's accent, once the bar of this look reads it.
const BLUE: Color = Color { A: 255, R: 0, G: 120, B: 215 };
/// What the ways of leaving are on, the lit one, and the line around.
const BOX: [Color; 3] = [Color { A: 255, R: 32, G: 34, B: 35 }, Color { A: 255, R: 56, G: 57, B: 58 }, Color { A: 255, R: 21, G: 22, B: 23 }];
/// A button's name, and the line around it.
const TIP: [Color; 2] = [Color { A: 255, R: 43, G: 43, B: 43 }, Color { A: 255, R: 118, G: 118, B: 118 }];

/// The rail's buttons, from the top: a sign, and what it opens. The first and the last bring their [`ways`].
const DOORS: [(&str, &str); 5] = [("\u{E77B}", ""), ("\u{E7C3}", "shell:Personal"), ("\u{EB9F}", "shell:My Pictures"), ("\u{E713}", "ms-settings:"), ("\u{E7E8}", "")];
pub(super) const USER: usize = 0;
pub(super) const POWER: usize = 4;

/// Something of the menu that can be lit and clicked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    /// By its place in the list, or among what was found.
    App(usize),
    Tile(usize),
    Door(usize),
    /// Among the ways that show.
    Way(usize),
    /// Anywhere else while they show: they go.
    Shut,
}

fn door_name(door: usize, user: &str) -> &str {
    match door {
        USER if user.is_empty() => crate::say("Account", "Cuenta"),
        USER => user,
        1 => crate::say("Documents", "Documentos"),
        2 => crate::say("Pictures", "Imágenes"),
        3 => crate::say("Settings", "Configuración"),
        _ => crate::say("Power", "Inicio/Apagado"),
    }
}

/// What the user's button and the power button offer.
pub(super) fn ways(door: usize) -> [(&'static str, &'static str, Ask); 3] {
    use power::Action::*;
    if door == USER {
        [
            ("\u{E77B}", crate::say("Change account settings", "Cambiar la configuración de la cuenta"), Ask::Account),
            ("\u{E72E}", crate::say("Lock", "Bloquear"), Ask::Power(Lock)),
            ("\u{F3B1}", crate::say("Sign out", "Cerrar sesión"), Ask::Power(SignOut)),
        ]
    } else {
        [
            ("\u{E708}", crate::say("Sleep", "Suspender"), Ask::Power(Sleep)),
            ("\u{E7E8}", crate::say("Shut down", "Apagar"), Ask::Power(ShutDown)),
            ("\u{E777}", crate::say("Restart", "Reiniciar"), Ask::Power(Restart)),
        ]
    }
}

// ---- Where things go

/// The letter a name goes under: without its accent, and one sign for all that begins with none.
pub(super) fn letter(name: &str) -> char {
    fold(name).chars().next().filter(|c| c.is_alphabetic()).and_then(|c| c.to_uppercase().next()).unwrap_or('#')
}

/// The most used under their heading, if any; then the apps, by name as they come, each letter over its own. And
/// how long the strip is.
fn lettered<'a>(room: &Room, top: f32, often: &[usize], names: impl Iterator<Item = &'a str>) -> (Vec<Place>, f32) {
    let (mut places, mut y, mut was) = (Vec::new(), top, None);
    for key in often.first().map(|_| Key::Used).into_iter().chain(often.iter().map(|i| Key::Often(*i))) {
        places.push(room.line(key, y, room.row));
        y += room.row;
    }
    for (i, name) in names.enumerate() {
        let is = letter(name);
        if was.replace(is) != Some(is) {
            places.push(room.line(Key::Letter(i), y, room.row));
            y += room.row;
        }
        places.push(room.line(Key::Thing(i), y, room.row));
        y += room.row;
    }
    (places, y + top)
}

/// The tiles under their heading. `cell` is a tile, and `step` from one to the next.
fn tiled(room: &Room, top: f32, step: f32, pins: usize) -> (Vec<Place>, f32) {
    let first = top + room.label;
    let mut places = vec![room.line(Key::Pinned, top, room.label)];
    places.extend((0..pins).map(|i| Place { key: Key::Pin(i), at: Shape { x: step * (i % room.columns) as f32, y: first + step * (i / room.columns) as f32, w: room.cell.0, h: room.cell.1, r: 0.0 } }));
    (places, first + step * pins.div_ceil(room.columns) as f32 + top)
}

/// The same, with the apps of the open folder.
fn tiles_of(room: &Room, start: &Start, px: impl Fn(f32) -> f32) -> (Vec<Place>, f32) {
    folder::spread(tiled(room, px(TOP), px(STEP), start.pins.len()), start.unfolded(), room.columns, (px(STEP), px(STEP)), px)
}

/// What an arrow goes to in the other column: the nearest to that height of its strip, the first of its line.
fn level(places: &[Place], y: f32) -> Option<usize> {
    let far = |at: Shape| ((at.y + at.h / 2.0 - y).abs() as i32, at.x as i32);
    places.iter().enumerate().filter(|p| p.1.can_be_chosen()).min_by_key(|p| far(p.1.at)).map(|p| p.0)
}

fn within(at: Shape, x: f32, y: f32) -> bool {
    x >= at.x && x < at.x + at.w && y >= at.y && y < at.y + at.h
}

// ---- What is on it

/// The light under what is chosen: two plates that take turns.
pub(in crate::bar) struct Light {
    pub plates: [Plate; 2],
    now: usize,
    at: Option<Shape>,
}

impl Light {
    pub fn new(painter: &Painter, tint: Color) -> Result<Self> {
        let plate = || -> Result<Plate> {
            let plate = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, tint)?;
            plate.visual().SetOpacity(0.0)?;
            Ok(plate)
        };
        Ok(Light { plates: [plate()?, plate()?], now: 0, at: None })
    }

    pub fn go(&mut self, to: Option<Shape>) -> Result<()> {
        if to == self.at {
            return Ok(());
        }
        if self.at.is_some() {
            self.plates[self.now].fade(0.0)?;
        }
        if let Some(to) = to {
            self.now ^= 1;
            self.plates[self.now].put(to)?;
            self.plates[self.now].fade(1.0)?;
        }
        self.at = to;
        Ok(())
    }
}

/// A column that rolls: the apps, the tiles, or what was found.
struct Pane {
    /// Where it is in the menu; its size is its room's.
    x: f32,
    y: f32,
    room: Room,
    places: Vec<Place>,
    long: f32,
    things: Vec<Thing>,
    light: Light,
    /// How far down it is, when it doesn't all fit.
    thumb: Plate,
    thin: f32,
    roll: Roll,
    view: View,
}

impl Pane {
    fn new(painter: &Painter, (x, y): (f32, f32), room: Room, lit: Color, thin: f32) -> Result<Self> {
        let view = View::new(painter, room.wide, room.high)?;
        view.place(x, y)?;
        let (roll, light) = (view.roll()?, Light::new(painter, lit)?);
        light.plates.iter().try_for_each(|p| roll.hold(p.visual()))?;
        let thumb = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, THUMB)?;
        view.visual().Children()?.InsertAtTop(thumb.visual())?;
        Ok(Pane { x, y, room, places: Vec::new(), long: 0.0, things: Vec::new(), light, thumb, thin, roll, view })
    }

    fn set(&mut self, (places, long): (Vec<Place>, f32)) -> Result<()> {
        (self.places, self.long) = (places, long);
        self.roll.go(self.roll.to().min(self.end()))?;
        self.thumb.put(self.thumb())
    }

    /// The furthest down it goes.
    fn end(&self) -> f32 {
        (self.long - self.room.high).max(0.0)
    }

    fn thumb(&self) -> Shape {
        let (part, high) = (self.room.high / self.long.max(1.0), self.room.high);
        let w = if part < 1.0 { self.thin } else { 0.0 };
        Shape { x: self.room.wide - 2.0 * self.thin, y: (self.roll.to() * part).round(), w, h: (high * part.min(1.0)).round(), r: 0.0 }
    }

    /// Roll there. Where it was.
    fn go(&self, down: f32) -> Result<f32> {
        let was = self.roll.to();
        self.roll.go(down)?;
        self.thumb.go(self.thumb())?;
        Ok(was)
    }

    fn holds(&self, x: f32, y: f32) -> bool {
        within(Shape { x: self.x, y: self.y, w: self.room.wide, h: self.room.high, r: 0.0 }, x, y)
    }

    /// What of it is at that point of the menu.
    fn under(&self, x: f32, y: f32) -> Option<usize> {
        let (x, down) = (x - self.x, y - self.y + self.roll.to());
        self.places.iter().position(|p| p.can_be_chosen() && within(p.at, x, down)).filter(|_| self.holds(x + self.x, y))
    }

    /// The height, in the menu, of the middle of that place.
    fn height(&self, i: usize) -> f32 {
        let at = self.places[i].at;
        self.y + at.y + at.h / 2.0 - self.roll.to()
    }

    /// And the place nearest to a height of the menu.
    fn at_height(&self, y: f32) -> Option<usize> {
        level(&self.places, y - self.y + self.roll.to())
    }

    fn first(&self) -> Option<usize> {
        self.places.iter().position(Place::can_be_chosen)
    }
}

/// How it writes.
struct Pens {
    name: Text,
    /// In the field.
    typed: Text,
    sign: Text,
}

/// The ways of the user's button or of the power button, over it.
struct Ways {
    door: usize,
    /// In the menu, and its rows.
    at: Shape,
    pad: f32,
    row: f32,
    light: Light,
    _words: Surface,
    face: Piece,
}

impl Ways {
    fn way(&self, i: usize) -> Shape {
        Shape { x: 1.0, y: self.pad + self.row * i as f32, w: self.at.w - 2.0, h: self.row, r: 0.0 }
    }
}

/// The menu while it is open.
pub(in crate::bar) struct Ten {
    at: Shape,
    /// A button of the rail, px.
    side: f32,
    user: String,
    field: Field,
    /// Enter came before there was anything to choose from: it is done when there is.
    hurry: bool,
    near: Option<(f32, f32)>,
    /// What is lit, which is what Enter is for; and whether the keys took the light there.
    on: Option<Spot>,
    keyed: bool,
    pens: Pens,
    list: Pane,
    tiles: Pane,
    found: Pane,
    doors: Light,
    _rail: Surface,
    /// The field: its sign and the line under it, and on that what is typed.
    _strip: Surface,
    line: Surface,
    caret: Plate,
    ways: Option<Ways>,
    tip: Option<Piece>,
    /// What comes over the rest: the ways, and a button's name.
    over: Stand,
    /// The list and the tiles; and the field over what was found. One of them shows.
    home: View,
    hunt: View,
    body: Rise,
}

impl Ten {
    fn searching(&self) -> bool {
        !self.field.text().is_empty()
    }

    /// Where its tiles are, if they show. (start_folder.rs)
    pub(super) fn lane(&self) -> Option<folder::Lane<'_>> {
        let tiles = &self.tiles;
        let corner = (self.at.x + tiles.x, self.at.y + tiles.y);
        (!self.searching() && self.ways.is_none()).then_some(folder::Lane { places: &tiles.places, things: &tiles.things, roll: &tiles.roll, corner, size: (tiles.room.wide, tiles.room.high), aside: false })
    }

    fn door(&self, i: usize) -> Shape {
        Shape { x: 0.0, y: self.at.h - self.side * (DOORS.len() - i) as f32, w: self.side, h: self.side, r: 0.0 }
    }

    /// What is at that point of the menu.
    fn pick(&self, x: f32, y: f32) -> Option<Spot> {
        if let Some(ways) = &self.ways {
            let (left, down) = (x - ways.at.x, y - ways.at.y);
            return if within(ways.at, x, y) { (0..3).find(|i| within(ways.way(*i), left, down)).map(Spot::Way) } else { Some(Spot::Shut) };
        }
        if let Some(i) = (0..DOORS.len()).find(|i| within(self.door(*i), x, y)) {
            return Some(Spot::Door(i));
        }
        if self.searching() {
            return self.found.under(x, y).map(Spot::App);
        }
        self.list.under(x, y).map(Spot::App).or_else(|| self.tiles.under(x, y).map(Spot::Tile))
    }

    /// The column that is in, and what it is written with.
    fn pane(&mut self, of: Spot) -> Option<(&mut Pane, &Pens)> {
        match of {
            Spot::App(_) if self.searching() => Some((&mut self.found, &self.pens)),
            Spot::App(_) => Some((&mut self.list, &self.pens)),
            Spot::Tile(_) => Some((&mut self.tiles, &self.pens)),
            _ => None,
        }
    }

    /// Its light goes under that, or out.
    fn light(&mut self, spot: Spot, on: bool) -> Result<()> {
        match spot {
            Spot::App(i) | Spot::Tile(i) => self.pane(spot).map_or(Ok(()), |(pane, _)| pane.light.go(pane.places.get(i).filter(|_| on).map(|p| p.at))),
            Spot::Door(i) => {
                let at = self.door(i);
                self.doors.go(on.then_some(at))
            }
            Spot::Way(i) => self.ways.as_mut().map_or(Ok(()), |ways| ways.light.go(on.then(|| ways.way(i)))),
            Spot::Shut => Ok(()),
        }
    }
}

impl Bar {
    /// Whether Start is Windows 10's (or Windows' own: that is asked elsewhere).
    pub(super) fn ten_look(&self) -> bool {
        self.chosen.look.flat()
    }

    /// How deep what comes out of a flat bar has its foot, px: on the bar's near edge. The only place that says so.
    /// (Where the bar is when it is in: it comes back for the menu.)
    pub(in crate::bar) fn ten_foot(&self) -> f32 {
        self.screen.deep() - self.px(self.lift) - self.px(self.high())
    }

    /// The menu comes up. The pins are told, and what there is to find is being read ([`Bar::start`]).
    pub(super) fn ten_open(&mut self, painter: &Painter, start: &mut Start, begun: Instant) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        // With nothing for the tiles the menu is its list. (`Start::gather` lends them something when nothing is pinned.)
        let (w, h) = (if start.pins.is_empty() { px(RAIL) + px(LIST) } else { px(WIDE) }, px(HIGH).min(self.tallest()));
        // (In the corner at the bar's start, which is where its button is.)
        let at = self.on_foot(self.ten_foot(), 0.0, (w, h), 0.0);
        let body = Rise::new(painter, &self.screen, at, PANE)?;
        let (home, hunt) = (View::new(painter, w, h)?, View::new(painter, w, h)?);
        hunt.visual().SetOpacity(0.0)?;
        body.hold(home.visual())?;
        body.hold(hunt.visual())?;

        let room = Room { wide: px(LIST), columns: COLUMNS, cell: (px(TILE), px(TILE)), row: px(ROW), label: px(ROW), round: 0.0, high: h };
        let list = Pane::new(painter, (px(RAIL), 0.0), room, LIT, px(2.0))?;
        let tiles = Pane::new(painter, (px(TILES), 0.0), Room { wide: (w - px(TILES)).max(0.0), ..room }, RAISED, px(2.0))?;
        for plate in &tiles.light.plates {
            plate.edge(px(2.0), EDGE)?;
        }
        let top = px(FIELD) + px(AIR);
        let found = Pane::new(painter, (px(RAIL), top), Room { wide: w - px(RAIL), high: h - top, ..room }, LIT, px(2.0))?;
        home.visual().Children()?.InsertAtTop(list.view.visual())?;
        home.visual().Children()?.InsertAtTop(tiles.view.visual())?;
        hunt.visual().Children()?.InsertAtTop(found.view.visual())?;

        let pens = Pens { name: Text::plain(painter, px(12.0), 400, WHITE)?, typed: Text::plain(painter, px(14.0), 400, WHITE)?, sign: Text::plain_glyphs(painter, px(16.0), WHITE)? };
        let (doors, side) = (Light::new(painter, LIT)?, px(RAIL));
        doors.plates.iter().try_for_each(|p| body.hold(p.visual()))?;
        let rail = Surface::new(painter, side as u32, side as u32 * DOORS.len() as u32)?;
        rail.place(0.0, h - side * DOORS.len() as f32)?;
        rail.paint(|dc| {
            DOORS.iter().enumerate().try_for_each(|(i, (sign, _))| {
                let (w, h) = pens.sign.measure(sign)?;
                pens.sign.draw(dc, sign, ((side - w) / 2.0).round(), side * i as f32 + ((side - h) / 2.0).round(), f32::MAX)
            })
        })?;
        body.hold(rail.visual())?;
        let strip = Surface::new(painter, (w - side) as u32, px(FIELD) as u32)?;
        strip.place(side, 0.0)?;
        strip.paint(|dc| {
            let (sw, sh) = pens.sign.measure("\u{E721}")?;
            pens.sign.draw(dc, "\u{E721}", px(PAD) + ((px(ICON) - sw) / 2.0).round(), ((px(FIELD) - sh) / 2.0).round(), f32::MAX)?;
            fill(dc, Shape { x: 0.0, y: px(FIELD) - px(2.0), w: w - side, h: px(2.0), r: 0.0 }, BLUE)
        })?;
        hunt.visual().Children()?.InsertAtTop(strip.visual())?;
        let line = Surface::new(painter, (w - side - px(NAME) - px(PAD)) as u32, px(FIELD) as u32)?;
        line.place(px(NAME), 0.0)?;
        strip.visual().Children()?.InsertAtTop(line.visual())?;
        let caret = Plate::new(painter, Shape { x: 0.0, y: px(11.0), w: px(1.0), h: px(18.0), r: 0.0 }, WHITE)?;
        line.visual().Children()?.InsertAtTop(caret.visual())?;
        let over = Stand::new(painter, w)?;
        over.visual().SetOpacity(1.0)?;
        body.hold(over.visual())?;

        let mut ten = Ten { at, side, user: start.user.clone(), field: Field::default(), hurry: false, near: None, on: None, keyed: false, pens, list, tiles, found, doors, _rail: rail, _strip: strip, line, caret, ways: None, tip: None, over, home, hunt, body };
        if !start.pins.is_empty() {
            ten.tiles.set(tiles_of(&ten.tiles.room, start, px))?;
            self.supply(painter, start, &mut ten.tiles, &ten.pens, 0.0, false)?;
        }
        self.ten_list(painter, start, &mut ten)?;
        ten.body.come(px(40.0))?;
        self.ten = Some(ten);
        if start.timing {
            eprintln!("start: open in {:.1} ms", ms(begun.elapsed()));
        }
        self.lay()
    }

    /// The menu goes, for `to`, or stays if that is what it is.
    pub(in crate::bar) fn ten_away(&mut self, to: Option<Panel>) -> Result<()> {
        if let Some(ten) = self.ten.take_if(|_| to != Some(Panel::Start)) {
            ten.body.go()?;
            self.bin(ten);
        }
        Ok(())
    }

    pub(super) fn ten_at(&self) -> Option<Shape> {
        self.ten.as_ref().map(|ten| ten.at)
    }

    pub(super) fn ten_text(&self) -> Option<&str> {
        self.ten.as_ref().map(|ten| ten.field.text())
    }

    /// What of the menu is at that point of the screen's window.
    pub(in crate::bar) fn hit_ten(&self, x: f32, y: f32) -> Option<Hit> {
        let ten = self.ten.as_ref().filter(|ten| within(ten.at, x, y))?;
        Some(Hit::Found(ten.pick(x - ten.at.x, y - ten.at.y).map(Pick::Ten)))
    }

    /// The list says all the apps, or that they are being read.
    fn ten_list(&mut self, painter: &Painter, start: &mut Start, ten: &mut Ten) -> Result<()> {
        let list = &mut ten.list;
        for old in std::mem::take(&mut list.things) {
            old.face.leave()?;
            self.bin(old);
        }
        let read = start.stamp.is_some();
        let often = if self.chosen.start_used { start.often(OFTEN) } else { Vec::new() };
        list.set(if read { lettered(&list.room, self.px(TOP), &often, start.index.apps().iter().map(|a| &*a.name)) } else { (vec![list.room.line(Key::Reading, self.px(TOP), list.room.row)], 0.0) })?;
        let to = list.roll.to();
        self.supply(painter, start, list, &ten.pens, to, false).map(|_| ())
    }

    /// The pins are these, or the most used are others: the tiles and the list make room, or close in. (start_item.rs)
    // ponytail: a menu that opened with no tiles has no room for them: they are there the next time it opens.
    pub(super) fn ten_pinned(&mut self, painter: &Painter, start: &mut Start, pins: &[String]) -> Result<()> {
        let Some(mut ten) = self.ten.take() else { return Ok(()) };
        self.ten_choose(&mut ten, None, false)?;
        let lent = start.lent;
        start.gather(pins, &self.chosen, COLUMNS);
        let (often, tiles) = (if self.chosen.start_used { start.often(OFTEN) } else { Vec::new() }, tiles_of(&ten.tiles.room, start, |v| self.px(v)));
        start.follow(&mut ten.tiles.things)?;
        // (Their heading may say another thing.)
        ten.tiles.things.iter_mut().filter(|t| t.key == Key::Pinned && lent != start.lent).for_each(|t| t.key = Key::Nothing);
        ten.tiles.set(tiles)?;
        if start.stamp.is_some() {
            let list = lettered(&ten.list.room, self.px(TOP), &often, start.index.apps().iter().map(|a| &*a.name));
            ten.list.set(list)?;
        }
        for pane in [&mut ten.tiles, &mut ten.list].into_iter().filter(|pane| pane.room.wide > 0.0) {
            self.start_settle(&pane.places, &mut pane.things)?.into_iter().for_each(|thing| self.bin(thing));
            let mut was = pane.roll.to();
            if let Some(to) = start.reveal(&pane.places, was, pane.room.high, false) {
                was = pane.go(to.min(pane.end()))?;
            }
            self.supply(painter, start, pane, &ten.pens, was, true)?;
        }
        self.ten = Some(ten);
        Ok(())
    }

    /// The light goes under that tile. (start_folder.rs)
    pub(super) fn ten_lights(&mut self, tile: usize) -> Result<()> {
        let Some(mut ten) = self.ten.take() else { return Ok(()) };
        let lit = self.ten_choose(&mut ten, Some(Spot::Tile(tile)), false);
        self.ten = Some(ten);
        lit
    }

    /// What is in that place, or in the one that is lit, and its box on the screen. (start_item.rs)
    pub(super) fn ten_place(&mut self, spot: Option<Spot>) -> Option<(Key, Shape)> {
        let ten = self.ten.as_mut()?;
        let (spot, at) = (spot.or(ten.on)?, ten.at);
        let (Spot::App(i) | Spot::Tile(i)) = spot else { return None };
        let (pane, _) = ten.pane(spot)?;
        let place = pane.places.get(i)?;
        Some((place.key, Shape { x: at.x + pane.x + place.at.x, y: at.y + pane.height(i) - place.at.h / 2.0, ..place.at }))
    }

    /// An Enter that was waiting for the apps isn't any more.
    pub(super) fn ten_calm(&mut self) {
        if let Some(ten) = &mut self.ten {
            ten.hurry = false;
        }
    }

    /// Everything that shows of a column, or will while it rolls from `was`, is on it, and what is far from there
    /// isn't. `seen`: what comes is seen to, for it appears among others. How many were painted.
    fn supply(&self, painter: &Painter, start: &mut Start, pane: &mut Pane, pens: &Pens, was: f32, seen: bool) -> Result<usize> {
        let (to, high) = (pane.roll.to(), pane.room.high);
        let (least, most) = (to - 3.0 * high, to + 4.0 * high);
        pane.things.retain(|t| t.at.y + t.at.h > least && t.at.y < most);
        let (from, until) = (was.min(to).max(least), (was.max(to) + high).min(most));
        let mut painted = 0;
        for place in pane.places.iter().filter(|p| p.at.y + p.at.h > from && p.at.y < until) {
            if pane.things.iter().any(|t| t.key == place.key) {
                continue;
            }
            let mut thing = self.ten_thing(painter, start, pens, place, pane.y > 0.0)?;
            self.ten_dress(painter, start, &mut thing, false)?;
            pane.roll.hold(thing.face.visual())?;
            if place.key == Key::Reading {
                thing.face.enter_after(400, 0.0, 0.0)?; // (most times it has been read by then)
            } else if self.out_of_folder(start, &pane.places, &thing)? {
            } else if seen && was == to {
                thing.face.enter(0.0, self.way(8.0))?;
            }
            pane.things.push(thing);
            painted += 1;
        }
        start.icons.fetch(start.tell[1]);
        Ok(painted)
    }

    /// What goes in that place, with its words painted. `searching`: a setting says that it is one.
    fn ten_thing(&self, painter: &Painter, start: &Start, pens: &Pens, place: &Place, searching: bool) -> Result<Thing> {
        if self.aero() {
            return self.seven_thing(painter, start, pens, place);
        }
        let (at, row) = (place.at, self.px(ROW));
        let made = |w: f32, h: f32| -> Result<Thing> {
            let face = Surface::new(painter, w.min(at.w) as u32, h as u32)?;
            face.place(at.x, at.y)?;
            Ok(Thing::new(place.key, at, face))
        };
        // One line of words, in the middle of a row's height.
        let words = |pen: &Text, what: &str, x: f32| -> Result<Thing> {
            let (w, h) = pen.measure(what)?;
            let thing = made(x + w, row)?;
            thing.face.paint(|dc| pen.draw(dc, what, x, ((row - h) / 2.0).round(), at.w - x))?;
            Ok(thing)
        };
        match place.key {
            Key::Letter(i) => words(&pens.name, letter(&start.entry(i).name).encode_utf8(&mut [0; 4]), self.px(PAD)),
            Key::Thing(i) | Key::Often(i) => {
                let (entry, x, gap) = (start.entry(i), self.px(NAME), self.px(10.0));
                let (kind, dim) = (if searching { start.tag(i, crate::say("Settings", "Configuración")) } else { "" }, pens.name.tinted(FAINT));
                let ((nw, nh), (kw, kh)) = (pens.name.measure(&entry.name)?, dim.measure(kind)?);
                // (It gives way to the name, but not all the way.)
                let kw = kw.min((at.w - x - gap - self.px(AIR) - nw).max((at.w - x) * 0.3));
                let after = if kind.is_empty() { 0.0 } else { gap + kw };
                let room = nw.min(at.w - x - after - self.px(AIR));
                let thing = made(x + room + after, at.h)?;
                thing.face.paint(|dc| {
                    pens.name.draw(dc, &entry.name, x, ((at.h - nh) / 2.0).round(), room)?;
                    if kind.is_empty() { Ok(()) } else { dim.draw(dc, kind, x + room + gap, ((at.h - kh) / 2.0).round(), kw) }
                })?;
                Ok(thing)
            }
            Key::Band => self.folder_band(painter, start, place),
            Key::Pin(_) | Key::In(_) => {
                let (thing, inset) = (made(at.w, at.h)?, self.px(AIR));
                let name = start.pin(place.key).map_or("", |p| &p.1);
                let high = pens.name.measure(name)?.1;
                thing.face.paint(|dc| {
                    fill(dc, Shape { x: 0.0, y: 0.0, ..at }, FACE)?;
                    pens.name.draw(dc, name, inset, at.h - high - self.px(6.0), at.w - 2.0 * inset)
                })?;
                if let Key::Pin(_) = place.key {
                    return Ok(thing);
                }
                thing.face.place(0.0, 0.0)?;
                self.kept(painter, place, thing.face, Color { A: 0, ..WHITE })
            }
            // (Its heading stands on the tiles' left edge.)
            Key::Pinned => words(&pens.name, if start.lent { crate::say("Suggested", "Sugeridas") } else { crate::say("Pinned", "Ancladas") }, 0.0),
            Key::Used => words(&pens.name, crate::say("Most used", "Más usadas"), self.px(PAD)),
            Key::Nothing => words(&pens.name.tinted(FAINT), crate::say("Nothing with that name", "No hay nada con ese nombre"), self.px(NAME)),
            _ => words(&pens.name.tinted(FAINT), start.waiting(), self.px(PAD)),
        }
    }

    /// Its icon goes on it, as in v2's own menu, but where this one has it.
    fn ten_dress(&self, painter: &Painter, start: &mut Start, thing: &mut Thing, late: bool) -> Result<()> {
        if self.aero() {
            return self.seven_dress(painter, start, thing, late);
        }
        if thing.icon.is_some() || self.dress_folder(painter, start, thing, late)? {
            return Ok(());
        }
        self.dress(painter, start, thing, late)?;
        let Some(icon) = &thing.icon else { return Ok(()) };
        let (w, h) = (icon.size().0 as f32, icon.size().1 as f32);
        match thing.key {
            Key::Pin(_) | Key::In(_) => icon.place((thing.at.w - w) / 2.0, (thing.at.h - h) / 2.0),
            _ => icon.place(self.px(PAD), (thing.at.h - h) / 2.0),
        }
    }

    /// The light goes under that, or out, and a button of the rail says its name: in a while with the pointer on
    /// it, at once with the keys.
    fn ten_choose(&mut self, ten: &mut Ten, to: Option<Spot>, keyed: bool) -> Result<()> {
        ten.keyed = keyed && to.is_some();
        let was = std::mem::replace(&mut ten.on, to);
        if was == to {
            return Ok(());
        }
        if let Some(was) = was.filter(|was| to.is_none_or(|to| std::mem::discriminant(&to) != std::mem::discriminant(was))) {
            ten.light(was, false)?;
        }
        if let Some(tip) = ten.tip.take() {
            tip.surface.leave()?;
            self.bin(tip);
        }
        let Some(to) = to else { return Ok(()) };
        ten.light(to, true)?;
        if let Spot::Door(i) = to {
            let (name, at, inset) = (door_name(i, &ten.user), ten.door(i), self.px(AIR));
            let (w, h) = ten.pens.name.measure(name)?;
            let size = (w + 2.0 * inset, h + self.px(AIR));
            let tip = ten.over.piece(size.0 as u32, size.1 as u32)?;
            tip.surface.paint(|dc| {
                fill(dc, Shape { x: 0.0, y: 0.0, w: size.0, h: size.1, r: 0.0 }, TIP[1])?;
                fill(dc, Shape { x: 1.0, y: 1.0, w: size.0 - 2.0, h: size.1 - 2.0, r: 0.0 }, TIP[0])?;
                ten.pens.name.draw(dc, name, inset, self.px(AIR / 2.0), f32::MAX)
            })?;
            // (The stand's foot is the menu's top here: what is on it goes down from there.)
            tip.put(at.w + self.px(4.0), -(at.y + ((at.h - size.1) / 2.0).round()))?;
            tip.surface.enter_after(if keyed { 0 } else { 500 }, 0.0, 0.0)?;
            ten.tip = Some(tip);
        }
        Ok(())
    }

    /// That button's ways show, or none do.
    fn ten_ways(&mut self, painter: &Painter, ten: &mut Ten, door: Option<usize>, keyed: bool) -> Result<()> {
        if let Some(old) = ten.ways.take() {
            old.face.surface.leave()?;
            self.bin(old);
        }
        self.ten_choose(ten, None, false)?;
        let Some(door) = door else { return Ok(()) };
        let (row, pad, all) = (self.px(WAY), self.px(AIR), ways(door));
        let mut w = self.px(WAYS);
        for (_, name, _) in &all {
            w = w.max(self.px(NAME) + ten.pens.name.measure(name)?.0 + self.px(PAD));
        }
        let h = 2.0 * pad + row * all.len() as f32;
        let (whole, at) = (Shape { x: 0.0, y: 0.0, w, h, r: 0.0 }, Shape { x: 0.0, y: (ten.door(door).y - h).max(0.0), w, h, r: 0.0 });
        let face = ten.over.piece(w as u32, h as u32)?;
        face.put(at.x, -at.y)?;
        face.surface.paint(|dc| {
            fill(dc, whole, BOX[2])?;
            fill(dc, Shape { x: 1.0, y: 1.0, w: w - 2.0, h: h - 2.0, r: 0.0 }, BOX[0])
        })?;
        let (light, words) = (Light::new(painter, BOX[1])?, Surface::new(painter, w as u32, h as u32)?);
        light.plates.iter().try_for_each(|p| face.surface.visual().Children()?.InsertAtTop(p.visual()))?;
        words.paint(|dc| {
            all.iter().enumerate().try_for_each(|(i, (sign, name, _))| {
                let (y, (sw, sh), nh) = (pad + row * i as f32, ten.pens.sign.measure(sign)?, ten.pens.name.measure(name)?.1);
                ten.pens.sign.draw(dc, sign, ((ten.side - sw) / 2.0).round(), y + ((row - sh) / 2.0).round(), f32::MAX)?;
                ten.pens.name.draw(dc, name, ten.side, y + ((row - nh) / 2.0).round(), f32::MAX)
            })
        })?;
        face.surface.visual().Children()?.InsertAtTop(words.visual())?;
        face.surface.enter(0.0, self.px(8.0))?;
        ten.ways = Some(Ways { door, at, pad, row, light, _words: words, face });
        if keyed { self.ten_choose(ten, Some(Spot::Way(0)), true) } else { Ok(()) }
    }

    /// The field's line: its sign, what is typed, and the caret after it.
    fn ten_write(&self, ten: &Ten) -> Result<()> {
        let (wide, high) = (ten.line.size().0 as f32, ten.line.size().1 as f32);
        let (text, pen) = (ten.field.text(), &ten.pens.typed);
        let (tw, th) = pen.measure(text)?;
        let y = ((high - th) / 2.0).round();
        // Too long: its end shows.
        let x = (wide - tw - self.px(3.0)).min(0.0);
        ten.line.paint(|dc| {
            if ten.field.selected() {
                fill(dc, Shape { x: 0.0, y, w: tw.min(wide), h: th, r: 0.0 }, BLUE)?;
            }
            pen.draw(dc, text, x, y, f32::MAX)
        })?;
        ten.caret.put(Shape { x: x + tw + 1.0, ..ten.caret.to() })?;
        ten.caret.blink()
    }

    /// What is typed is other: what it finds shows, or the list and the tiles again. `was`: whether there was
    /// anything before.
    fn ten_sought(&mut self, painter: &Painter, start: &mut Start, ten: &mut Ten, was: bool) -> Result<()> {
        let (begun, is) = (Instant::now(), ten.searching());
        ten.hurry = false;
        if ten.ways.is_some() {
            self.ten_ways(painter, ten, None, false)?;
        }
        if was != is {
            // (A place of the one is no place of the other.)
            ten.on = ten.on.filter(|on| matches!(on, Spot::Door(_)));
            for pane in [&mut ten.list, &mut ten.tiles, &mut ten.found] {
                pane.light.go(None)?;
            }
            let (goes, comes) = if is { (&ten.home, &ten.hunt) } else { (&ten.hunt, &ten.home) };
            leave(goes.visual())?;
            rise(comes.visual(), self.px(12.0))?;
        }
        if !is {
            return Ok(());
        }
        self.ten_write(ten)?;
        let found = &mut ten.found;
        if !was {
            found.things.clear();
        }
        let most = (found.room.high / found.room.row) as usize;
        let ids = start.results(ten.field.text(), most);
        let searched = begun.elapsed();
        found.set(found.room.results(&ids, start.knows()))?;
        for mut thing in std::mem::take(&mut found.things) {
            match found.places.iter().find(|p| p.key == thing.key) {
                Some(p) => {
                    if p.at != thing.at {
                        thing.face.slide(p.at.x, p.at.y)?;
                        thing.at = p.at;
                    }
                    found.things.push(thing);
                }
                None => {
                    thing.face.leave()?;
                    self.bin(thing);
                }
            }
        }
        let painted = self.supply(painter, start, found, &ten.pens, 0.0, was)?;
        let best = ten.found.first().map(Spot::App);
        self.ten_choose(ten, best, false)?;
        if start.timing {
            eprintln!("start: \"{}\" searched in {:.0} µs, {painted} painted, {:.1} ms in all", ten.field.text(), searched.as_secs_f64() * 1e6, ms(begun.elapsed()));
        }
        Ok(())
    }

    /// An icon was read.
    pub(super) fn ten_icons(&mut self, painter: &Painter, start: &mut Start) -> Result<()> {
        let Some(mut ten) = self.ten.take() else { return Ok(()) };
        for thing in [&mut ten.list, &mut ten.tiles, &mut ten.found].into_iter().flat_map(|pane| &mut pane.things) {
            self.ten_dress(painter, start, thing, true)?;
        }
        self.ten = Some(ten);
        Ok(())
    }

    /// What there is to find, or the user's name, was read.
    pub(super) fn ten_read(&mut self, painter: &Painter, start: &mut Start, other: Option<bool>) -> Result<Option<Ask>> {
        let Some(mut ten) = self.ten.take() else { return Ok(None) };
        ten.user.clone_from(&start.user);
        let mut ask = None;
        if start.only_found() {
            if ten.searching() {
                let lit = match ten.on { Some(Spot::App(i)) => Some(i), _ => None };
                let (hurry, kept) = (ten.hurry, found::gone_to(&ten.found.places, lit));
                self.ten_sought(painter, start, &mut ten, true)?;
                if let Some(i) = found::again(&ten.found.places, kept) {
                    self.ten_choose(&mut ten, Some(Spot::App(i)), false)?;
                }
                if let (true, Some(best)) = (hurry, ten.on) {
                    ask = self.ten_do(painter, start, &mut ten, best, false)?;
                }
                ten.hurry = hurry && ask.is_none() && start.looking();
            }
        } else if other.is_some() {
            // What was in a place isn't what is there now.
            if matches!(ten.on, Some(Spot::App(_))) {
                self.ten_choose(&mut ten, None, false)?;
            }
            self.ten_list(painter, start, &mut ten)?;
            rise(ten.list.roll.visual(), self.px(12.0))?;
            if ten.searching() {
                let hurry = ten.hurry;
                for old in std::mem::take(&mut ten.found.things) {
                    old.face.leave()?;
                    self.bin(old);
                }
                self.ten_sought(painter, start, &mut ten, true)?;
                if let (true, Some(best)) = (hurry, ten.on) {
                    ask = self.ten_do(painter, start, &mut ten, best, false)?;
                }
            }
        }
        self.ten = Some(ten);
        Ok(ask)
    }

    /// Something was typed.
    pub(super) fn ten_typed(&mut self, painter: &Painter, start: &mut Start, unit: u16) -> Result<()> {
        let Some(mut ten) = self.ten.take() else { return Ok(()) };
        let (was, before, first) = (ten.searching(), ten.field.text().len(), ten.field.selected());
        if ten.field.typed(unit) {
            if first || ten.field.text().len() != before {
                self.ten_sought(painter, start, &mut ten, was)?;
            } else {
                self.ten_write(&ten)?; // all of it selected is the same text
            }
        }
        self.ten = Some(ten);
        Ok(())
    }

    /// The light goes there by the keys, and the column rolls as little as it must to show it.
    fn ten_go(&mut self, painter: &Painter, start: &mut Start, ten: &mut Ten, to: Spot) -> Result<()> {
        self.ten_choose(ten, Some(to), true)?;
        let (Spot::App(i) | Spot::Tile(i), Some((pane, pens))) = (to, ten.pane(to)) else { return Ok(()) };
        let at = pane.places[i].at;
        let first = pane.first().is_some_and(|f| pane.places[f].at.y == at.y);
        let was = pane.go(shows(at, pane.roll.to(), &pane.room, first))?;
        self.supply(painter, start, pane, pens, was, true).map(|_| ())
    }

    /// A key that isn't text. As in v2's own menu, but that the rail goes up and down and the arrows to the
    /// sides go between the list and the tiles.
    pub(super) fn ten_key(&mut self, painter: &Painter, start: &mut Start, key: usize) -> Result<Option<Ask>> {
        let Some(mut ten) = self.ten.take() else { return Ok(None) };
        let ask = self.ten_does(painter, start, &mut ten, key);
        self.ten = Some(ten);
        ask
    }

    fn ten_does(&mut self, painter: &Painter, start: &mut Start, ten: &mut Ten, key: usize) -> Result<Option<Ask>> {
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
        if let Some(ways) = &ten.ways {
            let (door, at) = (ways.door, if let Some(Spot::Way(i)) = ten.on { Some(i) } else { None });
            match (key, way) {
                (ESC, _) | (_, Some(Way::Left)) => {
                    self.ten_ways(painter, ten, None, false)?;
                    self.ten_choose(ten, Some(Spot::Door(door)), true)?;
                }
                (ENTER, _) => return at.map_or(Ok(None), |i| self.ten_do(painter, start, ten, Spot::Way(i), true)),
                // Round and round, as in a menu.
                (TAB, _) | (_, Some(Way::Up | Way::Down)) => {
                    let to = if back || way == Some(Way::Up) { at.unwrap_or(0) + 2 } else { at.map_or(0, |i| i + 1) };
                    self.ten_choose(ten, Some(Spot::Way(to % 3)), true)?;
                }
                _ => {}
            }
            return Ok(None);
        }
        let on = ten.on;
        let to = match (key, on) {
            (ESC, _) => {
                let was = ten.searching();
                if !ten.field.clear() {
                    return Ok(Some(Ask::Close));
                }
                self.ten_sought(painter, start, ten, was)?;
                self.ten_choose(ten, None, false)?;
                None
            }
            (ENTER, Some(on)) => return self.ten_do(painter, start, ten, on, true),
            (ENTER, None) => {
                ten.hurry = start.looking() && ten.searching();
                None
            }
            (TAB, _) => {
                let at = if let Some(Spot::Door(i)) = on { Some(i) } else { None };
                let to = tab(at, DOORS.len(), back).map(Spot::Door);
                if to.is_none() {
                    let best = ten.found.first().map(Spot::App).filter(|_| ten.searching());
                    self.ten_choose(ten, best, false)?;
                }
                to
            }
            (_, Some(Spot::Door(i))) if way.is_some() => match way {
                Some(Way::Up) => Some(Spot::Door(i.saturating_sub(1))),
                Some(Way::Down) => Some(Spot::Door((i + 1).min(DOORS.len() - 1))),
                Some(Way::Right) => {
                    let (at, pane) = (ten.door(i), if ten.searching() { &ten.found } else { &ten.list });
                    pane.at_height(at.y + at.h / 2.0).map(Spot::App)
                }
                _ => None,
            },
            _ => {
                // Among the tiles, in the list, or from neither, which is the list's top.
                let tile = matches!(on, Some(Spot::Tile(_)));
                let from = if let Some(Spot::App(i) | Spot::Tile(i)) = on { Some(i) } else { None };
                let pane = if tile { &ten.tiles } else if ten.searching() { &ten.found } else { &ten.list };
                let spot = if tile { Spot::Tile } else { Spot::App };
                let step = |from, way| toward(&pane.places, from, way);
                let leap = |way| (1..(pane.room.high / pane.room.row) as usize).fold(from, |at, _| step(at, way).or(at));
                let height = from.map_or(0.0, |i| pane.height(i));
                match (key, way) {
                    (0x21 /* Page Up */, _) => leap(Way::Up).map(spot),
                    (0x22 /* Page Down */, _) => leap(Way::Down).map(spot),
                    (0x24 /* Home */, _) => pane.first().map(spot),
                    (0x23 /* End */, _) => pane.places.iter().rposition(Place::can_be_chosen).map(spot),
                    (_, Some(Way::Left)) if tile => step(from, Way::Left).map(spot).or_else(|| ten.list.at_height(height).map(Spot::App)),
                    (_, Some(Way::Right)) if !tile && !ten.searching() => ten.tiles.at_height(height).map(Spot::Tile),
                    (_, Some(way)) => step(from, way).map(spot),
                    _ => None,
                }
            }
        };
        if let Some(to) = to {
            self.ten_go(painter, start, ten, to)?;
        }
        Ok(None)
    }

    /// The wheel turned with the pointer there: the column under it rolls.
    pub(super) fn ten_wheel(&mut self, painter: &Painter, start: &mut Start, at: (f32, f32), notches: f32) -> Result<()> {
        let Some(mut ten) = self.ten.take() else { return Ok(()) };
        let (x, y) = (at.0 - ten.at.x, at.1 - ten.at.y);
        let spot = if !ten.searching() && ten.tiles.holds(x, y) { Spot::Tile(0) } else { Spot::App(0) };
        let still = ten.ways.is_some();
        if let Some((pane, pens)) = ten.pane(spot).filter(|_| !still) {
            let was = pane.go((pane.roll.to() - (notches * 3.0 * pane.room.row).round()).min(pane.end()).max(0.0))?;
            self.supply(painter, start, pane, pens, was, true)?;
        }
        ten.near = None;
        self.ten = Some(ten);
        self.ten_point(Some(at))
    }

    /// The pointer moved, or left. What it is on is lit; on nothing, nothing is, but what the keys chose and
    /// the best that was found.
    pub(super) fn ten_point(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let Some(mut ten) = self.ten.take_if(|ten| ten.near != at) else { return Ok(()) };
        ten.near = at;
        let over = at.filter(|(x, y)| within(ten.at, *x, *y)).and_then(|(x, y)| ten.pick(x - ten.at.x, y - ten.at.y)).filter(|spot| *spot != Spot::Shut);
        if over.is_some() {
            self.ten_choose(&mut ten, over, false)?;
        } else if !ten.keyed {
            let best = ten.found.first().map(Spot::App).filter(|_| ten.searching() && ten.ways.is_none());
            self.ten_choose(&mut ten, best, false)?;
        }
        self.ten = Some(ten);
        Ok(())
    }

    /// A click on that.
    pub(super) fn ten_pick(&mut self, painter: &Painter, start: &mut Start, spot: Spot) -> Result<Option<Ask>> {
        let Some(mut ten) = self.ten.take() else { return Ok(None) };
        let ask = self.ten_do(painter, start, &mut ten, spot, false);
        self.ten = Some(ten);
        ask
    }

    fn ten_do(&mut self, painter: &Painter, start: &Start, ten: &mut Ten, spot: Spot, keyed: bool) -> Result<Option<Ask>> {
        Ok(match spot {
            Spot::App(i) | Spot::Tile(i) => ten.pane(spot).and_then(|(pane, _)| match pane.places.get(i)?.key {
                key @ (Key::Pin(_) | Key::In(_)) => start.starts(key),
                Key::Thing(i) | Key::Often(i) => Some(start.opens(i)),
                _ => None,
            }),
            Spot::Door(door @ (USER | POWER)) => {
                self.ten_ways(painter, ten, Some(door), keyed)?;
                None
            }
            Spot::Door(door) => Some(Ask::Open(DOORS[door].1)),
            Spot::Way(i) => ten.ways.as_ref().and_then(|w| ways(w.door).into_iter().nth(i)).map(|way| way.2),
            Spot::Shut => {
                self.ten_ways(painter, ten, None, false)?;
                None
            }
        })
    }

    /// The menu, if it is this one that is open, is played by itself, with messages to the bar's own window: the
    /// pointer and the wheel over the list and the tiles, things typed, the arrows, the rail, and a way of leaving that
    /// a trial only says; after `first`, which leaves it open. False if it isn't.
    pub fn pretend_ten(&self, first: impl FnOnce() + Send + 'static) -> bool {
        if self.eight.is_some() {
            self.pretend_eight(first);
            return true;
        }
        if self.seven.is_some() {
            self.pretend_seven(first);
            return true;
        }
        let Some(at) = self.ten_at() else { return false };
        let (bar, screen, scale) = (self.screen.input().0 as isize, self.screen.rect, self.screen.scale);
        std::thread::spawn(move || {
            first();
            let post = |message, what: usize, l: isize| unsafe { _ = PostMessageW(Some(HWND(bar as _)), message, WPARAM(what), LPARAM(l)) };
            let begun = Instant::now();
            let wait = |ms| std::thread::sleep(std::time::Duration::from_millis(ms));
            let step = |what: &str| eprintln!("step {:.1} s: {what}", begun.elapsed().as_secs_f32());
            // A place of the menu, px at 100 % from its top left corner (the rail's, from its foot).
            let place = |x: f32, y: f32| ((at.x + x * scale) as i32, (at.y + if y < 0.0 { at.h } else { 0.0 } + y * scale) as i32);
            let two = |x: i32, y: i32| (y << 16 | x & 0xFFFF) as isize;
            let point = |x, y| {
                let (x, y) = place(x, y);
                post(WM_MOUSEMOVE, 0, two(x, y))
            };
            let wheel = |x, y, notches: i32| {
                let (x, y) = place(x, y);
                post(WM_MOUSEWHEEL, ((notches * 120) << 16) as u32 as usize, two(x + screen.left, y + screen.top))
            };
            let click = |x, y| {
                point(x, y);
                let (x, y) = place(x, y);
                post(WM_LBUTTONUP, 0, two(x, y))
            };
            let write = |what: &str| what.encode_utf16().for_each(|unit| { post(WM_CHAR, unit as usize, 0); wait(90) });
            let press = |key, times| (0..times).for_each(|_| { post(WM_KEYDOWN, key, 0); wait(250) });
            let [tab, enter, esc, left, up, right, down]: [usize; 7] = [0x09, 0x0D, 0x1B, 0x25, 0x26, 0x27, 0x28];
            step("open");
            wait(2500);
            step("the pointer down the list");
            (0..6).for_each(|i| { point(150.0, 60.0 + 36.0 * i as f32); wait(150) });
            step("the wheel there");
            (0..3).for_each(|_| { wheel(150.0, 300.0, -1); wait(200) });
            wait(900);
            step("over the tiles, and the wheel");
            [(370.0, 100.0), (470.0, 100.0), (570.0, 200.0)].iter().for_each(|(x, y)| { point(*x, *y); wait(350) });
            (0..3).for_each(|_| { wheel(470.0, 200.0, -1); wait(200) });
            wait(900);
            step("typed");
            write("calc");
            wait(1500);
            write("\u{8}\u{8}\u{8}");
            write("onf");
            wait(700);
            press(down, 3);
            wait(700);
            step("nothing found, and Esc");
            write("zzqx");
            wait(900);
            press(esc, 1);
            wait(1200);
            step("the arrows: the list, the tiles and back");
            press(down, 4);
            press(right, 2);
            press(down, 2);
            press(left, 3);
            press(up, 2);
            wait(700);
            step("the rail");
            press(tab, 1);
            wait(700);
            press(enter, 1);
            wait(1200);
            press(esc, 1);
            press(tab, 3);
            wait(700);
            step("the power button, clicked");
            click(24.0, -24.0);
            wait(700);
            point(90.0, -120.0);
            wait(900);
            click(500.0, 300.0);
            wait(700);
            step("and by the keys");
            press(tab, 5);
            press(enter, 1);
            press(down, 1);
            wait(700);
            press(enter, 1);
        });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Room = Room { wide: 272.0, columns: 3, cell: (100.0, 100.0), row: 36.0, label: 36.0, round: 0.0, high: 600.0 };

    fn keys(places: &[Place]) -> Vec<Key> {
        places.iter().map(|p| p.key).collect()
    }

    #[test]
    fn each_letter_goes_once_over_its_apps() {
        let (places, long) = lettered(&ROOM, 10.0, &[], ["7-Zip", "Águila", "Atlas", "Banco"].into_iter());
        assert_eq!(keys(&places), [Key::Letter(0), Key::Thing(0), Key::Letter(1), Key::Thing(1), Key::Thing(2), Key::Letter(3), Key::Thing(3)]);
        assert_eq!((places[0].at.y, places[6].at.y, long), (10.0, 10.0 + 6.0 * 36.0, 10.0 + 7.0 * 36.0 + 10.0));
    }

    #[test]
    fn the_most_used_stand_under_their_heading_before_the_letters() {
        let (places, long) = lettered(&ROOM, 10.0, &[1, 0], ["Atlas", "Banco"].into_iter());
        assert_eq!(keys(&places), [Key::Used, Key::Often(1), Key::Often(0), Key::Letter(0), Key::Thing(0), Key::Letter(1), Key::Thing(1)]);
        assert_eq!((places[0].at.y, places[3].at.y, long), (10.0, 10.0 + 3.0 * 36.0, 10.0 + 7.0 * 36.0 + 10.0));
    }

    #[test]
    fn a_letter_has_no_accent_and_the_rest_share_a_sign() {

        assert_eq!(["Águila", "ñandú", "7-Zip", "(x)", ""].map(letter), ['A', 'N', '#', '#', '#']);
    }

    #[test]
    fn four_tiles_are_two_lines_under_their_heading() {
        let (places, long) = tiled(&ROOM, 10.0, 104.0, 4);
        assert_eq!(places[3].at, Shape { x: 208.0, y: 46.0, w: 100.0, h: 100.0, r: 0.0 });
        assert_eq!(places[4].at, Shape { x: 0.0, y: 150.0, w: 100.0, h: 100.0, r: 0.0 });
        assert_eq!(long, 46.0 + 208.0 + 10.0);
    }

    #[test]
    fn an_arrow_across_goes_to_the_first_of_the_nearest_line() {
        let (tiles, _) = tiled(&ROOM, 10.0, 104.0, 7);
        assert_eq!(level(&tiles, 0.0).map(|i| tiles[i].key), Some(Key::Pin(0)));
        assert_eq!(level(&tiles, 190.0).map(|i| tiles[i].key), Some(Key::Pin(3)));
        assert_eq!(level(&tiles, 900.0).map(|i| tiles[i].key), Some(Key::Pin(6)));
        assert_eq!(level(&[], 0.0), None);
    }

    #[test]
    fn the_arrows_pass_over_the_letters() {
        let (list, _) = lettered(&ROOM, 10.0, &[], ["Atlas", "Banco"].into_iter());
        let down = |from| toward(&list, from, Way::Down).map(|i| list[i].key);
        assert_eq!((down(None), down(Some(1)), down(Some(3))), (Some(Key::Thing(0)), Some(Key::Thing(1)), None));
    }
}
