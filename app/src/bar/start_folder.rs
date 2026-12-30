//! Folders among the Start menu's pins: those of `lumbak_core::folders`, by the same rules as the bar's. One is a pin like the
//! others, with the small icons of its apps. A click opens it: beside it, as a menu of its own, floats a [`Card`] with its name and
//! its apps, over the rest, which is dimmed and stays as it is; and a click anywhere out of it closes it, on the folder too. Windows 7's list has none: there each app is a pin.
//!
//! The folder's face and the card are the same thing: the card grows out of the one, which stays, and goes back into it, and with it each app's
//! icon goes from its small place on the face to its own and back, all on one spring; the names and the scrim only fade. There is
//! one card for all the menus, held over whatever each has; what its apps look like is each menu's own ([`Bar::card_thing`]).
use super::pins::Hand;
use super::start10::Light;
use super::*;
use lumbak_core::blocks::Kind;
use lumbak_core::folder_face;
use lumbak_core::folders::{self, FACE, Folder};

/// The card: from its sides to its apps, its head with the name, the air under them, and the least there is around it.
const SIDE: f32 = 16.0;
const HEAD: f32 = 56.0;
const UNDER: f32 = 14.0;
const AROUND: f32 = 12.0;
/// And between it and its folder.
const BESIDE: f32 = 4.0;
/// An app of it in our own menus, and its icon. So many go in a line, if there is room.
const BOX: (f32, f32) = (96.0, 98.0);
const BIG: f32 = 48.0;
/// And in macOS'.
const MAC: ((f32, f32), f32) = ((110.0, 102.0), 59.0);
const ABREAST: usize = 5;
/// What the menu is dimmed with, and what the card is of in our own.
const SCRIM: Color = Color { A: 90, R: 0, G: 0, B: 0 };
const PALE: Color = Color { A: 44, ..WHITE };
/// The name's box and what is under it, with the pointer there and while it is written; and with no name, what it is.
const NAMED: f32 = 34.0;
const LIT: Color = Color { A: 34, ..WHITE };
const POINTED: f32 = 0.6;
const UNNAMED: Color = Color { A: 140, ..WHITE };
const CARET: (f32, f32) = (1.0, 20.0);
/// How long the name takes to be another, ms.
const TURN: u32 = 160;
/// How big a folder's face is: in our menus, on Windows 10's tiles and on Windows 8.1's; and how much over the middle in these.
const OURS: f32 = 40.0;
const TEN: f32 = 56.0;
const EIGHT: f32 = 88.0;
const BIGGEST: f32 = 230.0;
const UP: f32 = 6.0;
/// When the face of a closed one is another, in ms: once the pin that goes into it is on it.
const KEPT: u32 = 200;
/// And when the names come, as it opens: till then what flies goes over their places.
const NAMES: u32 = 90;

/// The spring of all that closes: [`Glass::pack`]'s.
fn closes() -> Swing {
    Swing::slow(0.034)
}

/// The folders of the pins there are, and the open one.
#[derive(Default)]
pub(super) struct Folding {
    pub all: Vec<Folder>,
    /// Which is open, whatever it holds (`folders::own`); its place among the pins; and its apps, with their names.
    open: Option<String>,
    at: Option<usize>,
    pub inside: Vec<(String, String)>,
    /// What the pins and the open one's apps were before the last time they were told.
    pub was: [Vec<(String, String)>; 2],
    /// Its name is to be written as soon as it is open.
    names: bool,
}

/// What is done with a folder or a pin on a menu that is open.
#[derive(Default)]
pub(in crate::bar) struct Held {
    pub(super) hand: Option<Hand>,
    /// A tile of Windows 8.1's by its corner.
    pub(super) sizing: Option<super::pins::Sizing>,
    card: Option<Card>,
}

/// An open folder.
pub(super) struct Card {
    /// Which (`folders::own`), and its name as it is painted; none, it has none.
    folder: String,
    said: String,
    /// The name while it is written.
    field: Option<Field>,
    /// Where the pointer was last, and whether that is on the name.
    near: Option<(f32, f32)>,
    pointed: bool,
    /// Its folder's place among the pins, and where it is, from the left end of the menu's foot.
    pin: usize,
    at: Shape,
    /// Its apps: how much of their strip shows, and how much may.
    shown: f32,
    full: f32,
    long: f32,
    places: Vec<Place>,
    chosen: Option<usize>,
    things: Vec<Thing>,
    light: Light,
    roll: Roll,
    view: View,
    /// Holds the view, and with it goes against the card as that grows: what is in it is never cut on its way.
    inner: Surface,
    caret: Plate,
    line: Surface,
    lit: Plate,
    glass: Glass,
    scrim: Plate,
    _over: Surface,
}

/// Where a card of that size goes in a menu of that one, beside its folder's pin, for the pointer to have it near: under it, or over it, or at a
/// side; where there is room for none, over the pin. All from the left end of the menu's foot.
fn beside(pin: Shape, (w, h): (f32, f32), menu: (f32, f32), (air, gap): (f32, f32)) -> (f32, f32) {
    let (across, up) = (|x: f32| x.min(menu.0 - air - w).max(air).round(), |y: f32| y.min(-air - h).max(air - menu.1).round());
    let (x, y) = (across(pin.x + (pin.w - w) / 2.0), up(pin.y));
    let [under, over] = [pin.y + pin.h + gap, pin.y - gap - h];
    let [right, left] = [pin.x + pin.w + gap, pin.x - gap - w];
    match () {
        _ if under + h <= -air => (x, under.round()),
        _ if over >= air - menu.1 => (x, over.round()),
        _ if right + w <= menu.0 - air => (right.round(), y),
        _ if left >= air => (left.round(), y),
        _ => (x, up(under)),
    }
}

/// Where a card of so many apps goes, and what is in it.
struct Laid {
    at: Shape,
    shown: f32,
    long: f32,
    places: Vec<Place>,
}

impl Card {
    /// The light goes under that app, or out.
    fn choose(&mut self, to: Option<usize>) -> Result<()> {
        self.chosen = to;
        let f = self.places.first().map_or(0.0, |p| p.at.x); // (its frame, that there is room for around them all)
        self.light.go(to.map(|i| self.places[i].at).map(|at| Shape { x: at.x - f, y: at.y - f, w: at.w + 2.0 * f, h: at.h + 2.0 * f, ..at }))
    }

    fn light_name(&self) -> Result<()> {
        self.lit.show(if self.field.is_some() { 1.0 } else if self.pointed { POINTED } else { 0.0 }, TURN.into())
    }

    fn end(&self) -> f32 {
        (self.long - self.shown).max(0.0)
    }
}

/// The strip the pins are on, of whichever menu is open: where its window is on the screen, how much of it shows, and whether it
/// goes sideways. Or that of the open folder's apps.
pub(super) struct Lane<'a> {
    pub places: &'a [Place],
    pub things: &'a [Thing],
    pub roll: &'a Roll,
    pub corner: (f32, f32),
    pub size: (f32, f32),
    pub aside: bool,
}

impl Lane<'_> {
    pub fn place(&self, key: Key) -> Option<Shape> {
        self.places.iter().find(|p| p.key == key).map(|p| p.at)
    }

    /// Where its corner is on the screen, as far as it has rolled.
    pub fn from(&self) -> (f32, f32) {
        let down = self.roll.to();
        if self.aside { (self.corner.0 - down, self.corner.1) } else { (self.corner.0, self.corner.1 - down) }
    }
}

impl Start {
    /// The app of a pin or of an open folder, and its name.
    pub(super) fn pin(&self, key: Key) -> Option<&(String, String)> {
        match key {
            Key::Pin(i) => self.pins.get(i),
            Key::In(i) => self.folding.inside.get(i),
            _ => None,
        }
    }

    /// What a click on it asks for: to start it, or for its folder to open or close.
    pub(super) fn starts(&self, key: Key) -> Option<Ask> {
        let app = &self.pin(key)?.0;
        Some(if folders::is(app) { Ask::Keep(offers::Do::Open, app.clone()) } else { Ask::Start(app.clone()) })
    }

    /// That folder opens, or closes if it is open. `names`: it is open, for its name to be written.
    pub fn turn(&mut self, folder: &str, names: bool) {
        let folder = Some(folders::own(folder).to_string());
        self.folding.open = folder.clone().filter(|_| names || self.folding.open != folder);
        self.folding.names = names;
    }

    /// Whichever is open closes, once the menu is told its pins.
    pub(super) fn shut(&mut self) {
        self.folding.open = None;
    }

    /// The menu is closed, and with it the folder.
    pub(super) fn fold(&mut self) {
        let was = std::mem::take(&mut self.folding);
        self.folding.all = was.all;
    }

    /// Its folder's name; with none, what it is.
    pub(super) fn folder_name(&self, folder: &str) -> String {
        folders::of(&self.folding.all, folder).map(|f| f.name.clone()).filter(|name| !name.is_empty()).unwrap_or_else(|| crate::say("Folder", "Carpeta").into())
    }

    /// The pins are told, and `had` were there before: the open folder is where it is now, with what it has. (Not if it is gone,
    /// or the pins don't show.)
    pub(super) fn unfold(&mut self, had: Vec<(String, String)>) {
        let at = self.folding.open.as_ref().filter(|_| self.shows).and_then(|own| self.pin_of(own));
        let inside = at.map_or_else(Vec::new, |i| folders::inside(&self.pins[i].0).map(|app| self.named(app)).collect());
        self.folding.at = at;
        self.folding.was = [had, std::mem::replace(&mut self.folding.inside, inside)];
        if at.is_none() {
            self.folding.open = None;
        }
    }

    /// The place of a folder among the pins, by its own.
    fn pin_of(&self, own: &str) -> Option<usize> {
        self.pins[..self.pinned].iter().position(|p| folders::own(&p.0) == own)
    }

    /// What was called so before the pins were told again is called so now. An app that is in a folder, which shows it small, has
    /// gone into that.
    fn now(&self, was: Key) -> Option<Key> {
        let [pins, inside] = &self.folding.was;
        let there = |(app, name): &(String, String), p: &(String, String)| if folders::is(app) { p == &(app.clone(), name.clone()) } else { p.0.eq_ignore_ascii_case(app) };
        match was {
            Key::In(i) => {
                let app = inside.get(i)?;
                self.folding.inside.iter().position(|p| there(app, p)).map(Key::In)
            }
            Key::Pin(i) => {
                let app = pins.get(i)?;
                let into = || self.pins[..self.pinned].iter().enumerate().filter(|p| folders::is(&p.1.0)).find_map(|(i, p)| Some(Key::Kept(i, folders::inside(&p.0).position(|x| x.eq_ignore_ascii_case(&app.0))?)));
                self.ahead().into_iter().flatten().find(|i| there(app, &self.pins[*i])).map(Key::Pin).or_else(into)
            }
            other => Some(other),
        }
    }

    /// Each that was painted is called by its new place, once the pins were told again; one that has none, as nothing is, and leaves.
    pub(super) fn follow(&self, things: &mut [Thing]) {
        things.iter_mut().for_each(|thing| thing.key = self.now(thing.key).unwrap_or(Key::Pin(usize::MAX)));
    }

    fn folder(&self, key: Key) -> Option<&str> {
        if let Key::Pin(i) = key { self.pins.get(i).map(|p| &p.0[..]).filter(|p| folders::is(p)) } else { None }
    }

    /// The open one's name as the user gave it.
    fn open_name(&self) -> &str {
        self.folding.at.and_then(|i| folders::of(&self.folding.all, &self.pins[i].0)).map_or("", |f| &f.name)
    }
}

impl start81::Ground {
    /// All of it fades in, once the icons are near their places; or out.
    fn come(&self, on: bool) -> Result<()> {
        let (to, wait) = if on { (1.0, NAMES) } else { (0.0, 0) };
        for plate in [Some(&self.plate), self.shine.as_ref()].into_iter().flatten() {
            plate.visual().SetOpacity(1.0 - to)?;
            plate.fade_after(wait, to)?;
        }
        let Some(says) = &self.says else { return Ok(()) };
        says.visual().SetOpacity(1.0 - to)?;
        says.fade_after(wait, to)
    }
}

impl Thing {
    pub(super) fn new(key: Key, at: Shape, face: Surface) -> Self {
        Thing { key, at, icon: None, face, ground: None }
    }

    /// Its icon comes from `from`, where it was small, while the rest of it fades in.
    fn grows(&self, from: Shape, swing: Swing) -> Result<()> {
        self.ground.iter().try_for_each(|ground| ground.come(true))?;
        let Some(icon) = &self.icon else { return Ok(()) };
        let home = icon.visual().Offset()?;
        icon.fly_as(Some((from.x - self.at.x, from.y - self.at.y, from.w / icon.size().0 as f32)), (home.X, home.Y, 1.0), swing)
    }

    /// And goes to where it is small, if there is such a place; or fades.
    fn goes(&self, small: Option<Shape>) -> Result<()> {
        let (Some(to), Some(icon)) = (small, &self.icon) else { return self.face.leave() };
        let k = to.w / icon.size().0 as f32;
        if let Some(ground) = &self.ground {
            ground.come(false)?;
            // (From the hand, what holds it is not in its place.)
            self.face.slide_as(self.at.x, self.at.y, closes())?;
            icon.fly_as(None, (to.x - self.at.x, to.y - self.at.y, k), closes())?;
            return self.face.fade_after(KEPT, 0.0); // (the folder's face is there again)
        }
        // (Its name is on its face with it.)
        let home = icon.visual().Offset()?;
        self.face.fly(None, (to.x - home.X * k, to.y - home.Y * k, k))?;
        self.face.fade_after(KEPT / 2, 0.0)
    }
}

impl Bar {
    /// The things that stay go to their new places; the rest is the answer, on its way out: into the folder that has it now, or
    /// only out of sight.
    pub(super) fn start_settle(&self, places: &[Place], things: &mut Vec<Thing>) -> Result<Vec<Thing>> {
        let mut gone = Vec::new();
        for mut thing in std::mem::take(things) {
            let place = |key: Key| places.iter().find(|p| p.key == key);
            if let Some(p) = place(thing.key) {
                if p.at != thing.at {
                    thing.face.slide(p.at.x, p.at.y)?;
                    thing.at = p.at;
                }
                things.push(thing);
                continue;
            }
            thing.goes(if let Key::Kept(pin, n) = thing.key { place(Key::Pin(pin)).map(|p| self.folder_mini(p.at, n)) } else { None })?;
            gone.push(thing);
        }
        Ok(gone)
    }

    /// Where a folder's face is on a pin that is there.
    fn folder_face(&self, at: Shape) -> Shape {
        let (side, up) = match () {
            // (On a big tile it is big too, and so are the icons on it: each starts its app.)
            _ if self.windows81() => (if self.folder_big(at) { self.px(BIGGEST) } else { self.px(EIGHT) }, self.px(UP)),
            _ if self.ten_look() => (self.px(TEN), self.px(UP)),
            // (In macOS' it is as big as the icons, and where they are.)
            _ if self.tile_side(at.h) > self.px(TILE) => (self.tile_side(at.h), (at.h - self.tile_side(at.h)) / 2.0 - self.px(12.0)),
            _ => (self.px(OURS), at.h / 2.0 - self.px(8.0 + OURS / 2.0)),
        };
        let r = if self.ten_look() { 0.0 } else { side * folder_face::ROUND };
        Shape { x: at.x + ((at.w - side) / 2.0).round(), y: at.y + ((at.h - side) / 2.0 - up).round(), w: side, h: side, r }
    }

    fn folder_big(&self, at: Shape) -> bool {
        self.windows81() && at.w.min(at.h) > 1.5 * self.px(start81::TILE)
    }

    /// The app of that folder whose icon, on its big tile at `at`, is at that point.
    pub(super) fn tile_app(&self, start: &Start, key: Key, at: Shape, (x, y): (f32, f32)) -> Option<String> {
        let folder = start.folder(key).filter(|_| self.folder_big(at))?;
        let on = |n: usize| {
            let icon = self.folder_mini(at, n);
            x >= icon.x && x < icon.x + icon.w && y >= icon.y && y < icon.y + icon.h
        };
        folders::inside(folder).take(FACE).enumerate().find(|(n, _)| on(*n)).map(|(_, app)| app.to_string())
    }

    /// And where on that is the small icon of the `n`th of its apps; past those that show, its middle.
    fn folder_mini(&self, at: Shape, n: usize) -> Shape {
        let face = self.folder_face(at);
        let (x, y, side) = if n < FACE { folder_face::place(face.w as u32, n) } else { (face.w / 2.0, face.w / 2.0, 1.0) };
        Shape { x: face.x + x, y: face.y + y, w: side, h: side, r: 0.0 }
    }

    /// If it is a folder, its face goes on it: the small icons, once they have been read.
    pub(super) fn dress_folder(&self, painter: &Painter, start: &mut Start, thing: &mut Thing, late: bool) -> Result<bool> {
        let Some(folder) = start.folder(thing.key).map(str::to_string) else { return Ok(false) };
        if thing.icon.is_some() {
            return Ok(true);
        }
        let face = self.folder_face(thing.at);
        let (side, px, worn) = (face.w as u32, if self.folder_big(thing.at) { self.folder_mini(thing.at, 0).w } else { self.pin_side() } as u32, self.chosen.icons_in_start);
        // (Those its apps have on the card are read too: they go there at once.)
        folders::inside(&folder).for_each(|app| _ = start.icons.ask(app, self.card_side() as u32, worn));
        let apps: Vec<&str> = folders::inside(&folder).take(FACE).collect();
        apps.iter().for_each(|app| _ = start.icons.ask(app, px, worn));
        if apps.iter().any(|app| start.icons.waits(app, px, worn)) {
            return Ok(true);
        }
        let icons: Vec<Option<folder_face::Picture>> = apps.iter().map(|app| start.icons.have.get(&(app.to_string(), px, worn))?.as_ref().map(|p| (p.w, p.h, &p.bgra[..]))).collect();
        let bgra = folder_face::with_apps(side, (!self.ten_look()).then_some(folder_face::ROUND), px, &icons);
        let icon = Surface::new(painter, side, side)?;
        icon.paint(|dc| picture(dc, &bgra, (side, side), (0.0, 0.0), (face.w, face.w)))?;
        icon.place(face.x - thing.at.x, face.y - thing.at.y)?;
        if late {
            icon.enter_after(KEPT, 0.0, 0.0)?;
        }
        thing.face.visual().Children()?.InsertAtTop(icon.visual())?;
        thing.icon = Some(icon);
        Ok(true)
    }

    /// How big a pin's icon is, and an open folder's app's.
    fn pin_side(&self) -> f32 {
        if self.windows81() { self.px(start81::PICTURE) } else { self.px(TILE) }
    }

    pub(super) fn card_side(&self) -> f32 {
        if self.ten_look() { self.pin_side() } else { self.px(if self.is_dock() { MAC.1 } else { BIG }) }
    }

    /// What a pin is made of, for an app of the open folder: its words apart from what holds its icon, for they fade while that
    /// goes from one place to another. `says` is on nothing yet.
    pub(super) fn kept(&self, painter: &Painter, place: &Place, says: Surface) -> Result<Thing> {
        let (face, plate) = (Surface::new(painter, 1, 1)?, Plate::new(painter, Shape { x: 0.0, y: 0.0, ..place.at }, Color { A: 0, ..WHITE })?);
        face.place(place.at.x, place.at.y)?;
        face.visual().Children()?.InsertAtTop(says.visual())?;
        Ok(Thing { ground: Some(start81::Ground { plate, shine: None, says: Some(says) }), ..Thing::new(place.key, place.at, face) })
    }

    /// Where the apps of the open folder are; or else the pins, if they show.
    pub(super) fn lane(&self) -> Option<Lane<'_>> {
        let (Some(card), Some(menu)) = (&self.starts.card, self.start_at()) else { return self.pins_lane() };
        let (side, head) = self.card_in();
        let corner = (menu.x + card.at.x + side, menu.y + menu.h + card.at.y + head);
        Some(Lane { places: &card.places, things: &card.things, roll: &card.roll, corner, size: (card.at.w - 2.0 * side, card.shown), aside: false })
    }

    fn pins_lane(&self) -> Option<Lane<'_>> {
        if let Some(ten) = &self.ten {
            return ten.lane();
        }
        if let Some(eight) = &self.eight {
            return eight.lane();
        }
        if let Some(pad) = &self.pad {
            return pad.lane();
        }
        let (glass, open) = (self.start_at()?, self.start.as_ref()?);
        let (page, corner, size) = match (&open.grid, open.page.list) {
            (_, List::Row | List::All) => (&open.page, (open.edge, open.top), (open.room.wide, open.room.high)),
            (Some(grid), List::Blocks) if !grid.editing() => {
                let (page, at) = grid.page(Kind::Pins)?;
                (page, (open.edge + at.x, open.top - grid.roll.to() + at.y), (at.w, at.h))
            }
            _ => return None,
        };
        Some(Lane { places: &page.places, things: &page.things, roll: &page.roll, corner: (glass.x + corner.0, glass.y + corner.1), size, aside: false })
    }

    /// Where that pin is, from the left end of the menu's foot.
    fn pin_at(&self, i: usize) -> Option<Shape> {
        let (menu, lane) = (self.start_at()?, self.pins_lane()?);
        let (at, from) = (lane.place(Key::Pin(i))?, lane.from());
        Some(Shape { x: from.0 + at.x - menu.x, y: from.1 + at.y - menu.y - menu.h, ..at })
    }

    /// Nothing of the menu is lit.
    pub(super) fn start_unlit(&mut self) -> Result<()> {
        if let Some(card) = &mut self.starts.card {
            return card.choose(None);
        }
        if self.eight.is_some() {
            return self.eight_lights(None);
        }
        if self.pad.is_some() {
            return self.pad_lights(None);
        }
        let Some(open) = &mut self.start else { return self.point_start(None) };
        open.page.choose(None)?;
        open.grid.as_mut().map_or(Ok(()), Grid::unlit)
    }

    fn start_light(&mut self, key: Key) -> Result<()> {
        let Some(i) = self.pins_lane().and_then(|lane| lane.places.iter().position(|p| p.key == key)) else { return Ok(()) };
        if self.ten.is_some() {
            return self.ten_lights(i);
        }
        if self.eight.is_some() {
            return self.eight_lights(Some(i));
        }
        if self.pad.is_some() {
            return self.pad_lights(Some(i));
        }
        self.start_unlit()?;
        let Some(open) = &mut self.start else { return Ok(()) };
        match &mut open.grid {
            Some(grid) if open.page.list == List::Blocks => grid.pick(Some((Kind::Pins, i))),
            _ => open.page.choose(Some(i)),
        }
    }

    // ---- The card

    /// The menu has been told what there is: a folder that was opened has its card, one that was closed has none, and one that is
    /// still open has what it has now.
    pub(super) fn start_turned(&mut self, painter: &Painter, start: &mut Start) -> Result<()> {
        self.start_icons(painter, start)?;
        let names = std::mem::take(&mut start.folding.names);
        if let Some(card) = self.starts.card.take_if(|card| start.folding.open.as_ref() != Some(&card.folder)) {
            self.card_goes(start, card)?;
        }
        let Some(at) = start.folding.at else { return Ok(()) };
        match self.starts.card.take() {
            Some(card) => self.card_tells(painter, start, card)?,
            None => self.card_comes(painter, start, at)?,
        }
        if names { self.name_start(painter, start) } else { Ok(()) }
    }

    /// How much bigger than what it is under its light is; and from the card's corner to its apps' strip, which has room for that.
    fn card_edge(&self) -> f32 {
        if self.windows81() { self.px(start81::FRAME) } else { 0.0 }
    }

    fn card_in(&self) -> (f32, f32) {
        (self.px(SIDE) - self.card_edge(), self.px(HEAD) - self.card_edge())
    }

    /// Where it goes, with so many apps, in lines as even as they can be: beside that pin, or in the middle of the menu if it isn't seen.
    fn card_laid(&self, n: usize, pin: usize) -> Option<Laid> {
        let (menu, side, head, air) = (self.start_at()?, self.px(SIDE), self.px(HEAD), self.px(AROUND));
        let (cell, gap) = match () {
            _ if self.windows81() => ((self.px(start81::TILE), self.px(start81::TILE)), self.px(start81::GAP)),
            _ if self.ten_look() => ((self.px(start10::TILE), self.px(start10::TILE)), self.px(start10::STEP - start10::TILE)),
            _ if self.is_dock() => ((self.px(MAC.0.0), self.px(MAC.0.1)), 0.0),
            _ => ((self.px(BOX.0), self.px(BOX.1)), 0.0),
        };
        let (step, r) = ((cell.0 + gap, cell.1 + gap), self.round(ROUND));
        let most = (((menu.w - 2.0 * (air + side) + gap) / step.0) as usize).clamp(1, ABREAST);
        let rows = n.div_ceil(most).max(1);
        let columns = n.div_ceil(rows).max(1);
        let fit = (((menu.h - 2.0 * air - head - self.px(UNDER) + gap) / step.1) as usize).max(1);
        let (high, edge) = (|rows: usize| step.1 * rows as f32 - gap, self.card_edge());
        let (w, h) = (2.0 * side + step.0 * columns as f32 - gap, head + high(rows.min(fit)) + self.px(UNDER));
        let middle = || (((menu.w - w) / 2.0).round(), ((menu.h - h) / 2.0).round() - menu.h);
        let (x, y) = self.pin_at(pin).map_or_else(middle, |pin| beside(pin, (w, h), (menu.w, menu.h), (air, self.px(BESIDE))));
        let at = Shape { x, y, w, h, r: self.round(28.0) };
        let place = |i: usize| Place { key: Key::In(i), at: Shape { x: edge + step.0 * (i % columns) as f32, y: edge + step.1 * (i / columns) as f32, w: cell.0, h: cell.1, r } };
        Some(Laid { at, shown: high(rows.min(fit)) + 2.0 * edge, long: high(rows) + 2.0 * edge, places: (0..n).map(place).collect() })
    }

    /// It grows out of the face of the folder at that place among the pins.
    fn card_comes(&mut self, painter: &Painter, start: &mut Start, pin: usize) -> Result<()> {
        let (Some(menu), Some(from), Some(laid)) = (self.start_at(), self.pin_at(pin), self.card_laid(start.folding.inside.len(), pin)) else {
            (start.folding.open, start.folding.at) = (None, None); // (the pins don't show)
            return Ok(());
        };
        self.start_light(Key::Pin(pin))?;
        let (flat, face) = (self.ten_look(), self.folder_face(from));
        let (side, head) = self.card_in();

        let (over, inner) = (Surface::new(painter, 1, 1)?, Surface::new(painter, 1, 1)?);
        // (A glass may still grow under it: the scrim is for all it can be.)
        let far = if flat { (0.0, 0.0) } else { (menu.w, 2.0 * menu.h) };
        let scrim = Plate::new(painter, Shape { x: -far.0, y: -menu.h - far.1, w: menu.w + 2.0 * far.0, h: menu.h + 2.0 * far.1, r: 0.0 }, SCRIM)?.hidden()?;
        over.visual().Children()?.InsertAtTop(scrim.visual())?;
        let tint = match () {
            _ if self.windows81() => self.plain(super::super::skin::Kind::Side),
            _ if flat => start10::PANE,
            _ => PALE,
        };
        let glass = Glass::within(painter, over.visual(), self.screen.scale, face, tint)?;
        glass.hold(inner.visual())?;
        let lit = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: self.round(NAMED / 2.0) }, LIT)?.hidden()?;
        glass.hold(lit.visual())?;

        let view = View::new(painter, self.px(MAC.0.0.max(start81::TILE + start81::GAP)) * ABREAST as f32, menu.h.max(laid.shown))?;
        view.place(side, head)?;
        inner.visual().Children()?.InsertAtTop(view.visual())?;
        let (roll, light) = (view.roll()?, Light::new(painter, if self.windows81() { start81::AROUND } else { LIGHT })?);
        for plate in &light.plates {
            if flat && !self.windows81() {
                plate.edge(self.px(2.0), start10::EDGE)?;
            }
            roll.hold(plate.visual())?;
        }
        if let Some(pad) = &self.pad {
            over.place(0.0, menu.h)?;
            pad.body.visual().Children()?.InsertAtTop(over.visual())?;
        }
        match (&self.ten, &self.eight, &self.start) {
            (Some(start10::Ten { body, .. }), ..) | (_, Some(start81::Eight { body, .. }), _) => {
                over.place(0.0, menu.h)?;
                body.hold(over.visual())?;
            }
            (.., Some(open)) => open.stand.visual().Children()?.InsertAtTop(over.visual())?,
            _ if self.pad.is_some() => {}
            _ => return Ok(()),
        }
        let (line, caret) = (Surface::new(painter, 1, 1)?, Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, WHITE)?);
        let mut card = Card {
            folder: start.folding.open.clone().unwrap_or_default(), said: start.open_name().into(), field: None, near: None, pointed: false,
            pin, at: laid.at, shown: laid.shown, full: menu.h.max(laid.shown), long: laid.long, places: laid.places, chosen: None, things: Vec::new(), light,
            roll, view, inner, caret, line, lit, glass, scrim, _over: over,
        };
        card.view.cut(card.full - card.shown, 0)?;
        card.view.fades(&card.roll, card.long, card.shown, self.px(SOFT))?;
        self.card_says(painter, &mut card)?;
        card.line.enter_after(60, 0.0, 0.0)?;
        self.card_fill(painter, start, &mut card)?;

        // The glass, what is in it and each icon go on the same spring: the icons are in it all the way.
        let swing = if flat { closes() } else { Swing::grows() };
        for thing in &card.things {
            let Key::In(n) = thing.key else { continue };
            let small = self.folder_mini(from, n);
            thing.grows(Shape { x: small.x - face.x, y: small.y - face.y, ..small }, swing)?;
        }
        card.inner.place(-side, -head)?;
        card.inner.slide_as(0.0, 0.0, swing)?;
        card.glass.go_as(card.at, swing)?;
        card.scrim.fade(1.0)?;
        self.starts.card = Some(card);
        Ok(())
    }

    /// It goes back into the folder's face, wherever that is now; or, with one app left, into the pin that is.
    fn card_goes(&mut self, start: &Start, card: Card) -> Result<()> {
        let (pins, down) = (&start.pins[..start.pinned], card.roll.to());
        let had = &start.folding.was[1];
        let folder = start.pin_of(&card.folder);
        let left = |app: &str| pins.iter().position(|p| p.0.eq_ignore_ascii_case(app));
        let to = folder.or_else(|| had.iter().find_map(|app| left(&app.0))).and_then(|i| Some((i, self.pin_at(i)?)));
        let face = to.map(|(_, at)| self.folder_face(at));
        for thing in &card.things {
            let app = if let Key::In(n) = thing.key { had.get(n) } else { None };
            let small = app.zip(to).and_then(|(app, (i, at))| {
                let face = self.folder_face(at);
                let small = match folder {
                    Some(_) => self.folder_mini(at, folders::inside(&pins[i].0).position(|x| x.eq_ignore_ascii_case(&app.0))?),
                    None if left(&app.0) == Some(i) => { let side = self.pin_side().max(self.tile_side(at.h)); Shape { x: face.x + (face.w - side) / 2.0, y: face.y + (face.h - side) / 2.0, w: side, h: side, r: 0.0 } }
                    None => return None,
                };
                Some(Shape { x: small.x - face.x, y: small.y - face.y + down, ..small })
            });
            thing.goes(small)?;
        }
        card.light.plates.iter().try_for_each(|plate| plate.fade(0.0))?;
        card.line.fade(0.0)?;
        card.lit.fade(0.0)?;
        card.scrim.fade(0.0)?;
        match face {
            Some(face) => {
                let (side, head) = self.card_in();
                card.inner.slide_as(-side, -head, closes())?;
                card.glass.pack(face)?;
            }
            None => card.glass.fade(0.0)?,
        }
        self.bin(card);
        // (The light is for what opens it again.)
        folder.map_or(Ok(()), |pin| self.start_light(Key::Pin(pin)))
    }

    /// The pins were told again and it is still open: it has the apps and the name it has now.
    fn card_tells(&mut self, painter: &Painter, start: &mut Start, mut card: Card) -> Result<()> {
        start.follow(&mut card.things);
        let renamed = card.said != start.open_name();
        card.said = start.open_name().into();
        card.pin = start.folding.at.unwrap_or(card.pin);
        self.card_lies(&mut card, start.folding.inside.len(), Swing::slow(0.045))?;
        for thing in self.start_settle(&card.places, &mut card.things)? {
            self.bin(thing);
        }
        self.card_fill(painter, start, &mut card)?;
        if renamed || card.line.size().0 as f32 != self.card_wide(&card) {
            self.card_says(painter, &mut card)?;
        }
        self.starts.card = Some(card);
        Ok(())
    }

    /// It takes the size of so many apps, beside its folder where that is now.
    fn card_lies(&self, card: &mut Card, n: usize, swing: Swing) -> Result<()> {
        let Some(laid) = self.card_laid(n, card.pin) else { return Ok(()) };
        if laid.places != card.places {
            card.choose(None)?;
        }
        (card.at, card.shown, card.long, card.places) = (laid.at, laid.shown.min(card.full), laid.long, laid.places);
        card.glass.go_as(card.at, swing)?;
        card.view.cut(card.full - card.shown, 160)?;
        card.view.fades(&card.roll, card.long, card.shown, self.px(SOFT))?;
        card.roll.go(card.roll.to().min(card.end()))
    }

    /// The pill it is in is of another size.
    pub(super) fn card_rides(&mut self, swing: Swing) -> Result<()> {
        let Some(mut card) = self.starts.card.take() else { return Ok(()) };
        let n = card.places.len();
        self.card_lies(&mut card, n, swing)?;
        self.starts.card = Some(card);
        Ok(())
    }

    /// Each of its apps that isn't on it yet is painted.
    // ponytail: all of them, also those that don't show: a folder of hundreds would want only those near, as the lists have.
    fn card_fill(&self, painter: &Painter, start: &mut Start, card: &mut Card) -> Result<()> {
        for place in &card.places {
            if card.things.iter().any(|t| t.key == place.key) {
                continue;
            }
            let mut thing = self.card_thing(painter, start, place)?;
            self.card_dress(painter, start, &mut thing, false)?;
            card.roll.hold(thing.face.visual())?;
            card.things.push(thing);
        }
        start.icons.fetch(start.tell[1]);
        Ok(())
    }

    /// An app of it, as the menu it is in has its pins.
    fn card_thing(&self, painter: &Painter, start: &mut Start, place: &Place) -> Result<Thing> {
        match (&self.ten, &self.eight) {
            (Some(ten), _) => self.ten_thing(painter, start, &ten.pens, place, false),
            (_, Some(eight)) => self.eight_thing(painter, start, &eight.pens, place),
            _ => self.thing(painter, start, place, false),
        }
    }

    fn card_dress(&self, painter: &Painter, start: &mut Start, thing: &mut Thing, late: bool) -> Result<()> {
        match () {
            _ if self.ten.is_some() => self.ten_dress(painter, start, thing, late),
            _ if self.eight.is_some() => self.eight_dress(painter, start, thing, late),
            _ => self.dress(painter, start, thing, late),
        }
    }

    /// An icon was read: those of its apps go on them.
    pub(super) fn card_icons(&mut self, painter: &Painter, start: &mut Start) -> Result<()> {
        let Some(mut card) = self.starts.card.take() else { return Ok(()) };
        card.things.iter_mut().try_for_each(|thing| self.card_dress(painter, start, thing, true))?;
        self.starts.card = Some(card);
        Ok(())
    }

    /// It goes with what it is held on.
    pub(in crate::bar) fn card_leaves(&mut self) {
        if let Some(card) = self.starts.card.take() {
            self.bin(card);
        }
    }

    /// Whether a folder is open: then all of the menu is the card's.
    pub fn start_card(&self) -> bool {
        self.starts.card.is_some() && self.starting()
    }

    /// What of it is at that point: one of its apps, its name, or what closes it. None: it isn't on the menu, or none is open.
    pub(in crate::bar) fn hit_card(&self, x: f32, y: f32) -> Option<Hit> {
        let within = |at: Shape, x: f32, y: f32| x >= at.x && x < at.x + at.w && y >= at.y && y < at.y + at.h;
        let menu = self.start_at().filter(|menu| within(*menu, x, y))?;
        let card = self.starts.card.as_ref()?;
        let (left, down) = (x - menu.x - card.at.x, y - menu.y - menu.h - card.at.y);
        if left < 0.0 || left >= card.at.w || down < 0.0 || down >= card.at.h {
            return Some(Hit::Found(Some(Pick::Out)));
        }
        if within(card.lit.to(), left, down) {
            return Some(if card.field.is_some() { Hit::Head } else { Hit::Found(Some(Pick::Name)) });
        }
        let (side, head) = self.card_in();
        let (left, down) = (left - side, down - head);
        let shows = down >= 0.0 && down < card.shown;
        Some(Hit::Found(card.places.iter().position(|p| shows && within(p.at, left, down + card.roll.to())).map(Pick::In)))
    }

    /// The pointer is there.
    pub(super) fn card_point(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let hit = at.and_then(|(x, y)| self.hit_card(x, y));
        let Some(card) = self.starts.card.as_mut().filter(|card| card.near != at) else { return Ok(()) };
        card.near = at;
        if let Some(Hit::Found(Some(Pick::In(i)))) = hit {
            card.choose(Some(i))?;
        }
        let on = matches!(hit, Some(Hit::Head | Hit::Found(Some(Pick::Name))));
        if std::mem::replace(&mut card.pointed, on) == on { Ok(()) } else { card.light_name() }
    }

    /// The wheel rolls its apps, if they don't all fit.
    pub(super) fn card_wheel(&mut self, at: (f32, f32), notches: f32) -> Result<()> {
        let Some(card) = &mut self.starts.card else { return Ok(()) };
        let step = card.places.first().map_or(0.0, |p| p.at.h);
        card.roll.go((card.roll.to() - notches * step).round().clamp(0.0, card.end()))?;
        card.near = None;
        self.card_point(Some(at))
    }

    /// A key, with it open: the arrows go among its apps, Enter starts one, and Esc closes it.
    pub(super) fn card_key(&mut self, start: &Start, key: usize) -> Result<Option<Ask>> {
        let closes = self.card_shuts(start);
        let Some(card) = &mut self.starts.card else { return Ok(None) };
        let way = [(0x25, Way::Left), (0x26, Way::Up), (0x27, Way::Right), (0x28, Way::Down)].into_iter().find(|way| way.0 == key);
        let to = match key {
            0x1B /* Esc */ => return Ok(closes),
            0x0D /* Enter */ => return Ok(card.chosen.and_then(|i| start.starts(Key::In(i)))),
            0x23 /* End */ => card.places.len().checked_sub(1),
            // (From nowhere any arrow goes to the first.)
            _ if way.is_some() && card.chosen.is_some() => way.and_then(|way| toward(&card.places, card.chosen, way.1)),
            _ if way.is_some() || key == 0x24 /* Home */ => Some(0),
            _ => None,
        };
        let Some(to) = to else { return Ok(None) };
        card.choose(Some(to))?;
        let at = card.places[to].at;
        let edge = card.places[0].at.y;
        card.roll.go(card.roll.to().clamp((at.y + at.h + edge - card.shown).max(0.0), at.y - edge))?;
        Ok(None)
    }

    /// What closes it, as a click on its folder does.
    pub(super) fn card_shuts(&self, start: &Start) -> Option<Ask> {
        self.starts.card.as_ref().and(start.folding.at).and_then(|at| start.starts(Key::Pin(at)))
    }

    /// Its app or what closes it, or what Enter is for: what is there, and its box on the screen.
    pub(super) fn card_spot(&self, pick: Option<Pick>) -> Option<(Key, Shape)> {
        let card = self.starts.card.as_ref()?;
        let i = match pick {
            Some(Pick::In(i)) => i,
            Some(_) => return None,
            None => card.chosen?,
        };
        let (place, from) = (card.places.get(i)?, self.lane()?.from());
        Some((place.key, Shape { x: from.0 + place.at.x, y: from.1 + place.at.y, ..place.at }))
    }

    /// Whether that point is clearly out of the card.
    pub(super) fn off_the_card(&self, (x, y): (f32, f32)) -> bool {
        let (Some(card), Some(menu)) = (&self.starts.card, self.start_at()) else { return false };
        let (left, down, air) = (x - menu.x - card.at.x, y - menu.y - menu.h - card.at.y, self.px(AROUND));
        left < -air || left > card.at.w + air || down < -air || down > card.at.h + air
    }

    // ---- Its name

    /// How wide the name may be.
    fn card_wide(&self, card: &Card) -> f32 {
        card.at.w - 2.0 * self.px(SIDE + PAD)
    }

    /// Its name, or what is written of it, on a line that comes through the one there was.
    fn card_says(&mut self, painter: &Painter, card: &mut Card) -> Result<()> {
        let (head, size) = (self.px(HEAD), (self.px(CARET.0), self.px(CARET.1)));
        let line = Surface::new(painter, self.card_wide(card) as u32, head as u32)?;
        let caret = Plate::new(painter, Shape { x: 0.0, y: ((head - size.1) / 2.0).round(), w: size.0, h: size.1, r: 0.0 }, WHITE)?.hidden()?;
        line.visual().Children()?.InsertAtTop(caret.visual())?;
        card.glass.hold(line.visual())?;
        line.cross(&card.line, TURN)?;
        self.bin((std::mem::replace(&mut card.line, line), std::mem::replace(&mut card.caret, caret)));
        self.name_says(card)?;
        card.light_name()
    }

    /// The name is painted, in the middle of the card's head, and its box is as wide as it.
    fn name_says(&self, card: &Card) -> Result<()> {
        let (pen, hint) = (self.title.tinted(WHITE), crate::say("Folder", "Carpeta"));
        let (text, wide) = (card.field.as_ref().map_or(&card.said[..], |field| field.text()), self.card_wide(card));
        let (tw, th) = pen.measure(if text.is_empty() { hint } else { text })?;
        let (tw, left) = (tw.min(wide), |w: f32| ((card.at.w - w) / 2.0).round());
        if let Some(field) = &card.field {
            written(&card.line, &card.caret, &pen, field, hint, self.screen.scale)?;
            card.caret.blink()?;
        } else {
            let pen = if text.is_empty() { pen.tinted(UNNAMED) } else { pen };
            card.line.paint(|dc| pen.draw(dc, if text.is_empty() { hint } else { text }, 0.0, ((self.px(HEAD) - th) / 2.0).round(), wide))?;
        }
        card.line.place(left(tw), 0.0)?;
        let (w, h) = (tw + 2.0 * self.px(PAD), self.px(NAMED));
        card.lit.put(Shape { x: left(w), y: ((self.px(HEAD) - h) / 2.0).round(), w, h, ..card.lit.to() })
    }

    /// The open one's name is written from now on, where it is, with all there was selected.
    pub(super) fn name_start(&mut self, painter: &Painter, start: &Start) -> Result<()> {
        let Some(mut card) = self.starts.card.take_if(|card| card.field.is_none()) else { return Ok(()) };
        let mut field = Field::long(folders::NAME);
        field.paste(start.open_name());
        field.typed(SELECT_ALL);
        card.field = Some(field);
        let said = self.card_says(painter, &mut card);
        self.starts.card = Some(card);
        said
    }

    pub fn naming_start(&self) -> bool {
        self.start_card() && self.starts.card.as_ref().is_some_and(|card| card.field.is_some())
    }

    /// Something was typed in it.
    pub(in crate::bar) fn start_name_typed(&mut self, units: impl Iterator<Item = u16>) -> Result<()> {
        let Some(card) = &mut self.starts.card else { return Ok(()) };
        let Some(field) = &mut card.field else { return Ok(()) };
        let other = units.fold(false, |other, unit| field.typed(unit) | other);
        self.starts.card.as_ref().filter(|_| other).map_or(Ok(()), |card| self.name_says(card))
    }

    /// It is written, and to be kept or as it was: the folder and its name, if that is another. The menu is to be told then.
    pub fn start_named(&mut self, painter: &Painter, start: &Start, keep: bool) -> Result<Option<(String, String)>> {
        let Some(mut card) = self.starts.card.take_if(|card| card.field.is_some()) else { return Ok(None) };
        let name = card.field.take().map(|field| folders::named(field.text())).filter(|name| keep && *name != card.said);
        // (Painted as it is to be: told the same, it is painted no more.)
        if let Some(name) = &name {
            card.said.clone_from(name);
        }
        let said = self.card_says(painter, &mut card);
        self.starts.card = Some(card);
        said.map(|()| Some((start.pins[start.folding.at?].0.clone(), name?)))
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::seen::{Seen, looked_at};
    use super::*;
    use crate::Mind;
    use lumbak_core::blocks::Style;
    use lumbak_core::edge::Edge;
    use lumbak_core::search::Item;
    use lumbak_core::settings::Look;
    use lumbak_core::state::{self, State};

    const APPS: [&str; 28] = [
        "Calculator", "Camera", "Clock", "Editor", "Files", "Mail", "Maps", "Notes", "Paint", "Photos", "Player", "Terminal", "Traffic", "Translator", "Trips", "Video", "Voice", "Wallet", "Weather", "Web", "Whiteboard", "Wiki", "Words", "World",
        "Writer", "Year", "Yoga", "Zip",
    ];
    const HUES: [[u8; 3]; 6] = [[46, 125, 214], [232, 98, 44], [53, 168, 83], [232, 181, 42], [138, 80, 200], [30, 170, 180]];
    const WHOLE: (f32, f32) = (1100.0, 860.0);
    const ESC: usize = 0x1B;
    const ENTER: usize = 0x0D;
    const DOWN: usize = 0x28;
    const RIGHT: usize = 0x27;

    /// A Start menu of one kind on a monitor that isn't there, with made-up pins, two of them in a folder and five in another.
    struct Tried {
        seen: Seen,
        start: Start,
        pins: State,
        mind: Mind,
        name: String,
    }

    impl Tried {
        fn new(name: &str, chosen: Settings, hangs: bool, scale: f32, size: (f32, f32)) -> Result<Tried> {
            let chosen = Settings { position: if hangs { Edge::Top } else { Edge::Bottom }, icons_in_start: false, start_windows: false, ..chosen };
            let size = ((size.0 * scale) as i32, (size.1 * scale) as i32);
            let mut start = Start::of_nobody();
            start.index = Index::new(APPS.iter().enumerate().map(|(n, name)| Item { name: name.to_string(), key: Seen::app(n), ..Item::default() }).collect());
            (start.stamp, start.user) = (Some(1), "Somebody".into());
            for (n, side) in (0..APPS.len()).flat_map(|n| [ICON, TILE, start81::PICTURE, 28.0, BIG].map(|v| (n, (v * scale).round() as u32))) {
                let ([r, g, b], half) = (HUES[n % HUES.len()], side as f32 / 2.0);
                let of = |i: u32| if ((i % side) as f32 + 0.5 - half).hypot((i / side) as f32 + 0.5 - half) < half - 1.0 { [b, g, r, 255] } else { [0; 4] };
                start.icons.have.insert((Seen::app(n), side, false), Some(Icon { w: side, h: side, bgra: (0..side * side).flat_map(of).collect() }));
            }
            let of = |id, name: &str, apps: Range<usize>| Folder { id, name: name.into(), apps: apps.map(Seen::app).collect(), ..Folder::default() };
            let pins = State { pins: (0..11).map(Seen::app).collect(), folders: vec![of(1, "Work", 1..6), of(2, "", 8..10)], ..State::default() };
            let mut tried = Tried { seen: Seen::on(chosen, scale, size)?, start, pins, mind: Mind::new(), name: format!("start-folder-{name}-{}", if hangs { "top" } else { "low" }) };
            tried.show()?;
            Ok(tried)
        }

        /// The menu opens.
        fn show(&mut self) -> Result<()> {
            self.start.on_bar(&self.pins);
            let (pins, Tried { seen, start, mind, .. }) = (self.pins.start_buttons(), &mut *self);
            if seen.bar.start_in_pill() {
                seen.bar.start_room(start, &pins);
                mind.home(|home| seen.bar.head(&seen.painter, home, &mut Icons::new()))?;
                seen.bar.open(Some(Panel::Home))?;
            }
            seen.bar.start(&seen.engine, &seen.painter, start, &pins)?;
            self.turn()
        }

        fn turn(&mut self) -> Result<()> {
            let Tried { seen, start, mind, .. } = self;
            _ = seen.bar.blocks_look(&seen.painter, start)?;
            if seen.bar.untold().is_some() { mind.home(|home| seen.bar.head(&seen.painter, home, &mut Icons::new())) } else { Ok(()) }
        }

        fn look(&self, what: &str) -> Result<()> {
            looked_at(&self.seen, &format!("{}-{what}", self.name))
        }

        /// The same halfway through a change.
        fn half(&self, what: &str) -> Result<()> {
            if std::env::var_os("LUMBAK_SHOTS").is_none() {
                return Ok(());
            }
            lumbak_compose::shot(&self.seen.bar.screen, 90)?.keep(&format!("{}-{what}", self.name)).map_err(windows::core::Error::from).map(|_| ())
        }

        fn has(&self, key: Key) -> bool {
            self.seen.bar.lane().is_some_and(|lane| lane.places.iter().any(|p| p.key == key) && lane.things.iter().any(|t| t.key == key))
        }

        /// Where the pins are, whether a card is over them or not.
        fn pins(&self) -> Vec<Place> {
            self.seen.bar.pins_lane().map_or(Vec::new(), |lane| lane.places.to_vec())
        }

        /// A point of the menu that is out of the card, by its corner.
        fn out(&self) -> (f32, f32) {
            self.seen.bar.start_at().map(|at| (at.x + 6.0, at.y + 6.0)).unwrap()
        }

        fn open(&self) -> usize {
            self.start.folding.inside.len()
        }

        /// The middle of that on the screen.
        fn middle(&self, key: Key) -> (f32, f32) {
            let lane = self.seen.bar.lane().unwrap();
            let (at, from) = (lane.place(key).unwrap_or_else(|| panic!("{key:?} is not there")), lane.from());
            (from.0 + at.x + at.w / 2.0, from.1 + at.y + at.h / 2.0)
        }

        /// The loop does what is asked for.
        fn keep(&mut self, ask: Option<Ask>) -> Result<Option<Ask>> {
            let Some(Ask::Keep(what, key)) = &ask else { return Ok(ask) };
            assert_eq!(*what, offers::Do::Open);
            self.start.turn(key, false);
            self.tell().map(|()| None)
        }

        fn tell(&mut self) -> Result<()> {
            self.start.on_bar(&self.pins);
            self.seen.bar.start_pinned(&self.seen.painter, &mut self.start, &self.pins.start_buttons())?;
            self.turn()
        }

        fn click(&mut self, key: Key) -> Result<Option<Ask>> {
            let at = self.middle(key);
            self.press(at)
        }

        fn press(&mut self, (x, y): (f32, f32)) -> Result<Option<Ask>> {
            self.seen.bar.point(Some((x, y)))?;
            let Some(Hit::Found(Some(pick))) = self.seen.bar.hit(x, y) else { panic!("{}: nothing is found at {x}, {y}", self.name) };
            let ask = self.seen.bar.start_pick(&self.seen.painter, &mut self.start, pick)?;
            self.keep(ask)
        }

        fn key(&mut self, key: usize) -> Result<Option<Ask>> {
            let ask = self.seen.bar.start_key(&self.seen.painter, &mut self.start, key)?;
            self.keep(ask)
        }

        /// That is dragged there, held so long, and let go; `seen`: with it in the hand it is looked at.
        fn drag(&mut self, key: Key, to: (f32, f32), hold: bool, seen: &str) -> Result<()> {
            let from = self.middle(key);
            assert!(self.seen.bar.take_pin(&self.start, from.0, from.1), "{}", self.name);
            for n in 1..=12 {
                let on = |a: f32, b: f32| a + (b - a) * n as f32 / 12.0;
                assert!(self.seen.bar.drag_pin(&self.seen.painter, &mut self.start, (on(from.0, to.0), on(from.1, to.1)))?);
                self.turn()?;
            }
            if hold {
                std::thread::sleep(folders::HOLD);
            }
            if !seen.is_empty() {
                self.look(seen)?;
            }
            let own = self.seen.bar.drop_pin(&self.seen.painter, &mut self.start)?.unwrap();
            state::on_start(&mut self.pins, |now| (now.pins, now.folders) = (own.pins, own.folders));
            self.start.on_bar(&self.pins);
            assert_eq!(self.start.buttons(), self.pins.start_buttons(), "{}", self.name);
            self.turn()
        }
    }

    /// All there is to do with one, in a menu of that kind, below and above, at each scale.
    fn play(name: &str, chosen: Settings) -> Result<()> {
        for (hangs, scale) in [(false, 1.0), (true, 1.5)] {
            let mut t = Tried::new(name, chosen.clone(), hangs, scale, WHOLE)?;
            let bar = (t.pins.pins.clone(), t.pins.folders.clone());
            assert_eq!(t.start.pins.iter().map(|p| &p.1[..]).take(3).collect::<Vec<_>>(), ["Calculator", "Work", "Maps"]);
            t.look("shut")?;
            // A click opens it over the pins, none of which moves; and any click out of it only closes it.
            let was = t.pins();
            assert_eq!(t.click(Key::Pin(1))?, None);
            t.look("open")?;
            assert!(t.open() == 5 && (0..5).all(|n| t.has(Key::In(n))) && t.pins() == was, "{name}: open");
            let (card, menu) = (t.seen.bar.starts.card.as_ref().unwrap().at, t.seen.bar.start_at().unwrap());
            let pin = t.seen.bar.pin_at(1).unwrap();
            assert!(card.x > 0.0 && card.x + card.w < menu.w && card.y > -menu.h && card.y + card.h < 0.0, "{name}: {card:?} in {menu:?}");
            assert!(card.x <= pin.x + pin.w + 8.0 * scale && card.x + card.w >= pin.x - 8.0 * scale && card.y <= pin.y + pin.h + 8.0 * scale && card.y + card.h >= pin.y - 8.0 * scale, "{name}: {card:?} by {pin:?}");
            let out = t.out();
            assert_eq!((t.press(out)?, t.open(), t.pins() == was, t.seen.bar.starting()), (None, 0, true, true), "{name}: out of it");
            assert_eq!(t.seen.bar.start_place(None).map(|p| p.0), Some(Key::Pin(1)), "{name}: its light");
            t.look("closed")?;
            t.click(Key::Pin(1))?;
            t.half("opening")?;
            // (Its own place is out of it too, or under it.)
            let own = t.pins().iter().find(|p| p.key == Key::Pin(1)).unwrap().at;
            let from = t.seen.bar.pins_lane().unwrap().from();
            let own = (from.0 + own.x + own.w / 2.0, from.1 + own.y + 4.0);
            assert!(matches!(t.seen.bar.hit(own.0, own.1), Some(Hit::Found(Some(Pick::Out | Pick::In(_) | Pick::Name) | None))), "{name}: what is under it");
            t.look("open again")?;
            t.press(out)?;
            t.half("closing")?;
            assert!(!t.seen.bar.start_card() && !t.has(Key::In(0)));
            // By the keys: Enter, to its first app, about its apps only, and Enter starts that. Esc closes it and nothing else.
            assert_eq!(t.key(ENTER)?, None);
            let on = |t: &mut Tried| t.seen.bar.start_place(None).map(|p| p.0);
            assert_eq!(on(&mut t), None);
            t.key(DOWN)?;
            assert_eq!(on(&mut t), Some(Key::In(0)), "{name}");
            for _ in 0..12 {
                t.key(RIGHT)?;
                t.key(DOWN)?;
                assert!(matches!(on(&mut t), Some(Key::In(_))), "{name}");
            }
            t.look("keys")?;
            let Some(Key::In(n)) = on(&mut t) else { panic!() };
            assert_eq!(t.key(ENTER)?, Some(Ask::Start(t.start.folding.inside[n].0.clone())));
            assert_eq!(t.click(Key::In(0))?, Some(Ask::Start(Seen::app(1))));
            assert_eq!((t.key(ESC)?, t.open(), t.seen.bar.starting()), (None, 0, true));
            // What is typed closes it, and finds.
            t.click(Key::Pin(1))?;
            let Tried { seen, start, .. } = &mut t;
            seen.bar.start_typed(&seen.painter, start, u16::from(b'c'))?;
            assert_eq!((t.open(), t.seen.bar.start_card(), t.seen.bar.start_text()), (0, false, "c"), "{name}");
            // (Windows 8.1's leaves its search by another.)
            for _ in 0..2 {
                if t.pins().is_empty() || !t.seen.bar.start_text().is_empty() {
                    t.key(ESC)?;
                }
            }
            t.turn()?;
            // Its name is written where it is, by a click on it or from its menu, and is Start's own from then on.
            t.click(Key::Pin(1))?;
            let card = t.seen.bar.starts.card.as_ref().unwrap();
            let line = (menu.x + card.at.x + card.at.w / 2.0, menu.y + menu.h + card.at.y + t.seen.bar.px(HEAD / 2.0));
            t.press(line)?;
            assert!(t.seen.bar.naming() && t.seen.bar.hit(line.0, line.1) == Some(Hit::Head), "{name}");
            crate::folders::named(&mut t.seen.bar, &t.seen.painter, &mut t.start, &mut t.pins, None, false)?;
            assert!(!t.seen.bar.naming(), "{name}");
            t.press(out)?;
            let folder = t.start.pins[1].0.clone();
            t.start.turn(&folder, true);
            t.tell()?;
            assert!(t.seen.bar.naming());
            t.look("selected")?;
            t.seen.bar.name_typed("Office".encode_utf16())?;
            t.look("naming")?;
            crate::folders::named(&mut t.seen.bar, &t.seen.painter, &mut t.start, &mut t.pins, None, true)?;
            assert_eq!((&t.start.pins[1].1[..], t.pins.folders[0].name.as_str(), t.seen.bar.naming(), t.open()), ("Office", "Work", false, 5));
            // One of its apps is put in another order there.
            let first = t.middle(Key::In(0));
            t.drag(Key::In(3), (first.0 + 16.0 * scale, first.1 + 14.0 * scale), false, "dragging")?;
            assert_eq!((&t.start.folding.inside[0].1[..], t.open()), ("Files", 5), "{name}");
            // Out of the card, that goes, and the app is a pin in the hand.
            let to = if name == "81" { (menu.x + menu.w * 0.9, menu.y + menu.h * 0.5) } else { out };
            t.drag(Key::In(0), to, false, "out")?;
            let pinned = |t: &Tried, app: &str| t.start.pins[..t.start.pinned].iter().filter(|p| p.1 == app).count();
            assert_eq!((t.open(), t.seen.bar.start_card(), pinned(&t, "Files")), (0, false, 1), "{name}");
            t.look("shut again")?;
            // And held over the closed one it goes in.
            let (n, folder) = (t.start.pins.iter().position(|p| p.1 == "Files").unwrap(), t.start.pins.iter().position(|p| p.1 == "Office").unwrap());
            t.drag(Key::Pin(n), t.middle(Key::Pin(folder)), true, "")?;
            assert_eq!(pinned(&t, "Files"), 0, "{name}");
            // One that has none left but one is no folder: its card goes too.
            let n = t.start.pins.iter().position(|p| folders::is(&p.0) && p.1 != "Office").unwrap();
            t.click(Key::Pin(n))?;
            t.look("nameless")?;
            assert_eq!(t.open(), 2);
            state::on_start(&mut t.pins, |own| folders::take_out(own, &Seen::app(8)));
            t.tell()?;
            t.half("undone")?;
            assert_eq!((t.open(), t.seen.bar.start_card()), (0, false), "{name}");
            // Held over another they are a folder.
            let n = t.start.pins.iter().position(|p| p.1 == "Maps").unwrap();
            t.drag(Key::Pin(n), t.middle(Key::Pin(n + 1)), true, "over")?;
            assert_eq!(folders::inside(&t.start.pins[n].0).count(), 2, "{name}: {:?}", t.start.pins);
            t.look("two")?;
            // Over the side of what shows it goes past the one that is there, and isn't kept waiting to be in a folder with it.
            if matches!(name, "tile" | "10") {
                let (row, last) = (if name == "10" { 3 } else { 6 }, t.start.pinned - 1);
                let n = if last + 1 >= row { row - 1 } else { last };
                let (was, to) = (t.start.pins[n - 1].0.clone(), t.middle(Key::Pin(n)));
                t.drag(Key::Pin(n - 1), (to.0 + 400.0, to.1), false, "")?;
                assert_eq!(t.start.pins[n].0, was, "{name}: at the side");
            }
            assert_eq!((t.pins.pins.clone(), t.pins.folders.clone()), bar, "the bar's are as they were");
            // More than fit roll, and those that show are under the wheel.
            let all: Vec<String> = (0..APPS.len()).map(Seen::app).collect();
            state::on_start(&mut t.pins, |own| {
                own.pins = all.clone();
                own.folders = vec![Folder { id: 1, name: "All".into(), apps: all.clone(), ..Folder::default() }];
            });
            t.tell()?;
            t.click(Key::Pin(0))?;
            t.look("all")?;
            let lane = t.seen.bar.lane().unwrap();
            let (first, long, shown) = (t.middle(Key::In(0)), t.seen.bar.starts.card.as_ref().unwrap().long, lane.size.1);
            assert!(long > shown, "{name}");
            t.seen.bar.start_wheel(&t.seen.painter, &mut t.start, first, -20.0)?;
            assert_eq!(first.1 - t.middle(Key::In(0)).1, long - shown, "{name}: rolled");
            t.look("rolled")?;
            // One that leaves it goes, and it is still open.
            state::on_start(&mut t.pins, |own| folders::take_out(own, &Seen::app(2)));
            t.tell()?;
            assert_eq!((t.open(), t.seen.bar.start_card(), t.has(Key::In(26)), t.has(Key::In(27))), (27, true, true, false), "{name}");
            t.look("one less")?;
        }
        Ok(())
    }

    fn own(start_menu: StartMenu) -> Settings {
        Settings { start_menu, ..Settings::default() }
    }

    fn of(look: Look, start_menu: StartMenu) -> Settings {
        Settings { look, start_menu, ..Settings::default() }
    }

    fn blocks() -> Settings {
        let mut chosen = own(StartMenu::Tile);
        chosen.start_blocks.arrange(Style::Balanced.laid());
        chosen
    }

    /// By its folder, wherever that is, with as little way for the pointer as there can be.
    #[test]
    fn a_card_is_beside_its_folder() {
        let at = |x, y| beside(Shape { x, y, w: 100.0, h: 80.0, r: 0.0 }, (300.0, 200.0), (800.0, 600.0), (12.0, 4.0));
        assert_eq!(at(350.0, -560.0), (250.0, -476.0), "under it");
        assert_eq!(at(350.0, -120.0), (250.0, -324.0), "no room under it: over it");
        assert_eq!((at(0.0, -560.0).0, at(700.0, -560.0).0), (12.0, 488.0), "within the menu");
        let low = |x| beside(Shape { x, y: -200.0, w: 100.0, h: 80.0, r: 0.0 }, (300.0, 200.0), (800.0, 300.0), (12.0, 4.0));
        assert_eq!((low(100.0), low(600.0)), ((204.0, -212.0), (296.0, -212.0)), "at a side");
    }

    /// The menu is closed with one open and opened again at once: there is none open, and one click opens it.
    #[test]
    fn closed_with_the_menu_it_is_closed() -> Result<()> {
        for (name, chosen) in [("tile", own(StartMenu::Tile)), ("pill", own(StartMenu::Pill)), ("10", of(Look::Windows10, StartMenu::Tile)), ("81", of(Look::Windows81, StartMenu::Tile))] {
            let mut t = Tried::new(&format!("again-{name}"), chosen, false, 1.0, WHOLE)?;
            t.click(Key::Pin(1))?;
            assert_eq!(t.open(), 5, "{name}");
            t.seen.bar.open(None)?;
            t.show()?;
            t.look("again")?;
            assert!(t.open() == 0 && !t.seen.bar.start_card(), "{name}");
            t.click(Key::Pin(1))?;
            assert!(t.open() == 5 && t.seen.bar.start_card(), "{name}");
        }
        Ok(())
    }

    /// On a small screen, and on one with everything bigger, the card is still within its menu.
    #[test]
    fn one_on_a_small_screen() -> Result<()> {
        for (name, chosen) in [("tile", own(StartMenu::Tile)), ("pill", own(StartMenu::Pill)), ("blocks", blocks()), ("10", of(Look::Windows10, StartMenu::Tile)), ("81", of(Look::Windows81, StartMenu::Tile))] {
            let mut t = Tried::new(&format!("small-{name}"), chosen, false, 1.5, (683.0, 512.0))?;
            t.click(Key::Pin(1))?;
            t.look("open")?;
            let (card, menu) = (t.seen.bar.starts.card.as_ref().unwrap(), t.seen.bar.start_at().unwrap());
            assert!(card.at.x >= 0.0 && card.at.w <= menu.w && card.at.h <= menu.h && card.shown > 0.0, "{name}: {:?} in {menu:?}", card.at);
            t.key(DOWN)?;
            assert!(matches!(t.key(ENTER)?, Some(Ask::Start(_))), "{name}");
        }
        Ok(())
    }

    #[test]
    fn one_in_the_menu_of_its_own() -> Result<()> {
        play("tile", own(StartMenu::Tile))
    }

    #[test]
    fn one_in_the_pill() -> Result<()> {
        play("pill", own(StartMenu::Pill))
    }

    #[test]
    fn one_in_the_pins_block() -> Result<()> {
        play("blocks", blocks())
    }

    #[test]
    fn one_among_windows_10s_tiles() -> Result<()> {
        play("10", of(Look::Windows10, StartMenu::Tile))
    }

    #[test]
    fn one_among_windows_81s_tiles() -> Result<()> {
        play("81", of(Look::Windows81, StartMenu::Tile))
    }

    /// A tile of Windows 8.1's is pulled by its corner: it takes two columns, or two of each, and the rest make room; a big folder's icons
    /// start their apps, and the rest of it opens it. And that Start has all the screen, with the bar there only for the pointer.
    #[test]
    fn a_tile_is_made_bigger_by_its_corner() -> Result<()> {
        let mut t = Tried::new("sizes", of(Look::Windows81, StartMenu::Tile), false, 1.0, WHOLE)?;
        let (step, all) = (t.pins()[1].at.y - t.pins()[0].at.y, t.seen.bar.start_at().unwrap());
        assert_eq!((all.w, all.h), WHOLE);
        let from = |t: &Tried| t.seen.bar.pins_lane().unwrap().from();
        let pull = |t: &mut Tried, key: Key, by: (f32, f32), name: &str| -> Result<Shape> {
            let (at, (x, y)) = (t.pins().iter().find(|p| p.key == key).unwrap().at, from(t));
            let corner = (x + at.x + at.w - 6.0, y + at.y + at.h - 6.0);
            t.seen.bar.point(Some(corner))?;
            t.look(&format!("{name}-0"))?;
            assert!(grid::widens() && t.seen.bar.take_pin(&t.start, corner.0, corner.1));
            for n in 1..=6 {
                let to = (corner.0 + by.0 * n as f32 / 6.0, corner.1 + by.1 * n as f32 / 6.0);
                assert!(t.seen.bar.drag_pin(&t.seen.painter, &mut t.start, to)?);
            }
            t.half(&format!("{name}-1"))?;
            let own = t.seen.bar.drop_pin(&t.seen.painter, &mut t.start)?.unwrap();
            assert_eq!(own.pins, t.pins.pins);
            t.pins.tile_sizes = own.tile_sizes;
            t.look(&format!("{name}-2"))?;
            Ok(t.pins().iter().find(|p| p.key == key).unwrap().at)
        };
        let side = t.pins()[0].at.w;
        let big = pull(&mut t, Key::Pin(1), (step, step), "folder")?;
        assert_eq!((big.w, big.h), (step + side, step + side));
        let wide = pull(&mut t, Key::Pin(0), (step, 10.0), "app")?;
        assert_eq!((wide.w, wide.h), (step + side, side));
        assert_eq!(t.pins.tile_sizes.len(), 2);
        let places = t.pins();
        for (n, a) in places.iter().enumerate() {
            assert!(places[n + 1..].iter().all(|b| a.at.x + a.at.w <= b.at.x || b.at.x + b.at.w <= a.at.x || a.at.y + a.at.h <= b.at.y || b.at.y + b.at.h <= a.at.y), "none is over another");
        }
        // Its second icon is its second app; the rest of it is the folder.
        let (at, (x, y)) = (places[1].at, from(&t));
        let icon = t.seen.bar.folder_mini(at, 1);
        assert_eq!(t.press((x + icon.x + icon.w / 2.0, y + icon.y + icon.h / 2.0))?, Some(Ask::Start(Seen::app(2))));
        assert!(t.press((x + at.x + 8.0, y + at.y + at.h - 60.0))?.is_none() && t.open() == 5);
        t.look("open")?;
        t.key(ESC)?;
        // Small again, it is forgotten.
        pull(&mut t, Key::Pin(1), (-step, -step), "small")?;
        assert_eq!(t.pins.tile_sizes.len(), 1);
        // The bar is out until the pointer gets to its edge, and while it is on it.
        let foot = |t: &Tried| t.seen.bar.screen.deep() - t.seen.bar.screen.lay(t.seen.bar.ground()).y;
        assert!(foot(&t) <= 0.0);
        t.seen.bar.point(Some((500.0, WHOLE.1 - 1.0)))?;
        t.look("called")?;
        assert!(foot(&t) > 0.0 && !matches!(t.seen.bar.hit(500.0, WHOLE.1 - 10.0), Some(Hit::Found(_))));
        t.seen.bar.point(Some((500.0, WHOLE.1 - 20.0)))?;
        assert!(foot(&t) > 0.0);
        t.seen.bar.point(Some((500.0, WHOLE.1 - 90.0)))?;
        assert!(foot(&t) <= 0.0);
        t.seen.bar.open(None)?;
        assert!(foot(&t) > 0.0);
        Ok(())
    }

    /// Windows 7's list has each app by itself, and Vista's.
    #[test]
    fn windows_7s_list_is_a_plain_one() -> Result<()> {
        for (name, look) in [("7", Look::Windows7), ("vista", Look::WindowsVista)] {
            let t = Tried::new(name, of(look, StartMenu::Tile), false, 1.0, WHOLE)?;
            assert_eq!((t.start.pinned, &t.start.pins[1].1[..]), (11, "Camera"));
            t.look("list")?;
        }
        Ok(())
    }
}
