//! Folders among the Start menu's pins: those of `lumbak_core::folders`, by the same rules as the bar's. One is a pin like the
//! others, with the small icons of its apps; a click opens it where it is, and another closes it. Its apps are in the list as
//! pins are, under its row (in Windows 8.1's, after its column), and what was there makes room.
//!
//! The small icons and the apps are the same things: as it opens each app's icon goes from its place on the folder's face to its
//! own, and back as it closes; the names and what is under them only fade. What is in its place is a [`Key::In`], and the band they
//! are on, with the name, is [`Key::Band`]. Windows 7's list has no folders: there each app is a pin.
use super::pins::Hand;
use super::*;
use lumbak_core::blocks::Kind;
use lumbak_core::folder_face;
use lumbak_core::folders::{self, FACE, Folder};

/// The name over the apps, and the air under them: in the band, and out of it.
const HEAD: f32 = 32.0;
const FOOT: f32 = 4.0;
const APART: f32 = 6.0;
const BAND: Color = Color { A: 15, ..WHITE };
const UNNAMED: Color = Color { A: 140, ..WHITE };
/// How big its face is: in our menus, on Windows 10's tiles and on Windows 8.1's; and how much over the middle in these.
const OURS: f32 = 40.0;
const TEN: f32 = 56.0;
const EIGHT: f32 = 88.0;
const UP: f32 = 6.0;
/// When the face is there again, in ms: once the icons are back on it.
const BACK: u32 = 200;
/// The caret of a name that is written, and that line in Windows 8.1's tiles.
const CARET: (f32, f32) = (1.0, 16.0);
const LINE: f32 = 26.0;

/// The folders of the pins there are, and the open one.
#[derive(Default)]
pub(super) struct Folding {
    pub all: Vec<Folder>,
    /// Which is open, whatever it holds (`folders::own`); its place among the pins; and its apps, with their names.
    open: Option<String>,
    pub at: Option<usize>,
    pub inside: Vec<(String, String)>,
    /// What the pins and the open one's apps were before the last time they were told.
    pub was: [Vec<(String, String)>; 2],
    /// The one that is being opened or closed; and that its name is to be written then.
    turned: Option<String>,
    names: bool,
    /// Icons that are fading.
    gone: Vec<Surface>,
}

/// What is done with a folder or a pin on a menu that is open.
#[derive(Default)]
pub(in crate::bar) struct Held {
    pub(super) hand: Option<Hand>,
    name: Option<Naming>,
}

/// The name of the open one, while it is written.
struct Naming {
    folder: String,
    field: Field,
    line: Surface,
    caret: Plate,
}

/// The strip the pins are on, of whichever menu is open: where its window is on the screen, how much of it shows, and whether it
/// goes sideways.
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
        (self.folding.turned, self.folding.names) = (folder, names);
        self.folding.gone.clear(); // (that of the last time went long ago)
    }

    /// If that is the open folder, it closes. Whether it did.
    pub(super) fn shut(&mut self, folder: &str) -> bool {
        let is = folders::is(folder) && self.folding.open.as_deref() == Some(folders::own(folder));
        if is {
            self.turn(folder, false);
        }
        is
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
        let at = self.folding.open.as_ref().filter(|_| self.shows).and_then(|own| self.pins[..self.pinned].iter().position(|p| folders::own(&p.0) == own));
        let inside = at.map_or_else(Vec::new, |i| folders::inside(&self.pins[i].0).map(|app| self.named(app)).collect());
        self.folding.at = at;
        self.folding.was = [had, std::mem::replace(&mut self.folding.inside, inside)];
        if at.is_none() {
            self.folding.open = None;
        }
    }

    /// What was called so before the pins were told again is called so now. An app that is in a folder, which shows it small, has
    /// gone into that.
    fn now(&self, was: Key, open: bool) -> Option<Key> {
        let [pins, inside] = &self.folding.was;
        let (app, name) = match was {
            Key::Pin(i) => pins.get(i)?,
            Key::In(i) => inside.get(i)?,
            Key::Band => {
                // (It has the name on it.)
                let name = |all: &[(String, String)]| self.folding.open.as_ref().and_then(|own| all.iter().find(|p| folders::own(&p.0) == own)).map(|p| p.1.clone());
                return (name(pins) == name(&self.pins)).then_some(Key::Band);
            }
            other => return Some(other),
        };
        let there = |p: &(String, String)| if folders::is(app) { p.1 == *name && (p.0 == *app || open && folders::own(&p.0) == folders::own(app)) } else { p.0.eq_ignore_ascii_case(app) };
        let into = || self.pins[..self.pinned].iter().enumerate().filter(|p| folders::is(&p.1.0)).find_map(|(i, p)| Some(Key::Kept(i, folders::inside(&p.0).position(|x| x.eq_ignore_ascii_case(app))?)));
        self.folding.inside.iter().position(there).map(Key::In).or_else(|| self.ahead().into_iter().flatten().find(|i| there(&self.pins[*i])).map(Key::Pin)).or_else(into)
    }

    /// Each that was painted is called by its new place, once the pins were told again; one that has none, as nothing is, and leaves.
    pub(super) fn follow(&mut self, things: &mut [Thing]) -> Result<()> {
        for thing in things {
            thing.key = self.now(thing.key, thing.open).unwrap_or(Key::Pin(usize::MAX));
            self.refaced(thing)?;
        }
        Ok(())
    }

    /// How far that strip has to roll for the folder that is opening to be seen ([`reveal`]).
    pub(super) fn reveal(&self, places: &[Place], down: f32, room: f32, aside: bool) -> Option<f32> {
        self.folding.turned.as_ref().and_then(|_| reveal(places, self.folding.at, down, room, aside))
    }

    /// The place of the open one among the pins, and how many apps it has.
    pub(super) fn unfolded(&self) -> Option<(usize, usize)> {
        self.folding.at.map(|at| (at, self.folding.inside.len()))
    }

    fn folder(&self, key: Key) -> Option<&str> {
        if let Key::Pin(i) = key { self.pins.get(i).map(|p| &p.0[..]).filter(|p| folders::is(p)) } else { None }
    }

    fn is_open(&self, key: Key) -> bool {
        matches!(key, Key::Pin(i) if self.folding.at == Some(i))
    }

    /// One that has been opened or closed since it was painted has another face: the small icons go at once, for the apps' go
    /// from there; and the arrow fades.
    fn refaced(&mut self, thing: &mut Thing) -> Result<()> {
        let open = self.is_open(thing.key);
        if self.folder(thing.key).is_none() || std::mem::replace(&mut thing.open, open) == open {
            return Ok(());
        }
        if let Some(icon) = thing.icon.take().filter(|_| !open) {
            icon.leave()?;
            self.folding.gone.push(icon);
        }
        Ok(())
    }
}

/// How high the band of so many apps is, and how much further down what is under it goes.
fn high(n: usize, columns: usize, (cell, step): (f32, f32), px: &impl Fn(f32) -> f32) -> (f32, f32) {
    let band = px(HEAD) + step * n.div_ceil(columns.max(1)) as f32 - (step - cell) + px(FOOT);
    (band, band + px(APART))
}

/// The places of a list whose pins go across and then down, `step` from one to the next, with the `open` folder's apps under its
/// row.
pub(super) fn spread((mut places, long): (Vec<Place>, f32), open: Option<(usize, usize)>, columns: usize, step: (f32, f32), px: impl Fn(f32) -> f32) -> (Vec<Place>, f32) {
    let Some((n, at)) = open.and_then(|(pin, n)| Some((n, places.iter().find(|p| p.key == Key::Pin(pin))?.at))) else { return (places, long) };
    let columns = columns.max(1);
    let (foot, (band, by)) = (at.y + step.1, high(n, columns, (at.h, step.1), &px));
    let next = places.iter().position(|p| p.at.y >= foot - 1.0).unwrap_or(places.len());
    places[next..].iter_mut().for_each(|p| p.at.y += by);
    let band = Place { key: Key::Band, at: Shape { x: 0.0, y: foot, w: step.0 * (columns - 1) as f32 + at.w, h: band, r: at.r } };
    let cell = |i: usize| Place { key: Key::In(i), at: Shape { x: step.0 * (i % columns) as f32, y: foot + px(HEAD) + step.1 * (i / columns) as f32, ..at } };
    places.splice(next..next, std::iter::once(band).chain((0..n).map(cell)));
    (places, long + by)
}

/// The same where they go down and then across, `rows` of them: its apps are the columns after its own.
pub(super) fn spread_aside((mut places, long): (Vec<Place>, f32), open: Option<(usize, usize)>, rows: usize, step: f32, px: impl Fn(f32) -> f32) -> (Vec<Place>, f32) {
    let Some((n, at)) = open.and_then(|(pin, n)| Some((n, places.iter().find(|p| p.key == Key::Pin(pin))?.at))) else { return (places, long) };
    let (gap, first, columns) = (step - at.w, at.x + step, n.div_ceil(rows.max(1)) as f32);
    let by = step * columns + 2.0 * gap;
    let next = places.iter().position(|p| p.at.x >= first - 1.0).unwrap_or(places.len());
    places[next..].iter_mut().for_each(|p| p.at.x += by);
    let top = places.first().map_or(0.0, |p| p.at.y);
    let edge = px(3.0);
    let band = Place { key: Key::Band, at: Shape { x: first, y: top - edge, w: step * columns + gap, h: step * n.min(rows) as f32 - gap + 2.0 * edge, r: 0.0 } };
    let cell = |i: usize| Place { key: Key::In(i), at: Shape { x: first + gap + step * (i / rows) as f32, y: top + step * (i % rows) as f32, ..at } };
    places.splice(next..next, std::iter::once(band).chain((0..n).map(cell)));
    (places, long + by)
}

/// How far a strip has to roll for a folder that has just opened to be seen, of which `room` shows from `down`: nothing if the
/// icons of its first apps are, for what opened it is under the pointer to close it.
fn reveal(places: &[Place], open: Option<usize>, down: f32, room: f32, aside: bool) -> Option<f32> {
    let of = |key: Key| places.iter().find(|p| p.key == key).map(|p| if aside { (p.at.x, p.at.w) } else { (p.at.y, p.at.h) });
    let (tile, first, band) = (of(Key::Pin(open?))?, of(Key::In(0))?, of(Key::Band)?);
    (first.0 + 0.6 * first.1 > down + room).then(|| (band.0 + band.1 - room).min(tile.0).max(down).round())
}

impl start81::Ground {
    /// All of it fades in, or out.
    fn come(&self, on: bool) -> Result<()> {
        let to = if on { 1.0 } else { 0.0 };
        for plate in [Some(&self.plate), self.shine.as_ref()].into_iter().flatten() {
            plate.visual().SetOpacity(1.0 - to)?;
            plate.fade(to)?;
        }
        let Some(says) = &self.says else { return Ok(()) };
        says.visual().SetOpacity(1.0 - to)?;
        says.fade(to)
    }
}

impl Thing {
    pub(super) fn new(key: Key, at: Shape, face: Surface) -> Self {
        Thing { key, at, icon: None, face, ground: None, open: false }
    }

    /// Its icon comes from `from`, where it was small, while the rest of it fades in.
    fn grows(&self, from: Shape) -> Result<()> {
        self.ground.iter().try_for_each(|ground| ground.come(true))?;
        let Some(icon) = &self.icon else { return Ok(()) };
        let home = icon.visual().Offset()?;
        icon.fly(Some((from.x - self.at.x, from.y - self.at.y, from.w / icon.size().0 as f32)), (home.X, home.Y, 1.0))
    }

    /// And goes to where it is small, if there is such a place; or fades.
    fn goes(&self, small: Option<Shape>) -> Result<()> {
        let (Some(to), Some(icon)) = (small, &self.icon) else { return self.face.leave() };
        let k = to.w / icon.size().0 as f32;
        if let Some(ground) = &self.ground {
            ground.come(false)?;
            // (From the hand, what holds it is not in its place.)
            self.face.fly(None, (self.at.x, self.at.y, 1.0))?;
            icon.fly(None, (to.x - self.at.x, to.y - self.at.y, k))?;
            return self.face.fade_after(BACK, 0.0); // (the folder's face is there again)
        }
        // (Its name is on its face with it.)
        let home = icon.visual().Offset()?;
        self.face.fly(None, (to.x - home.X * k, to.y - home.Y * k, k))?;
        self.face.fade_after(BACK / 2, 0.0)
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
                    // (The band has another row, or one less.)
                    if let (Key::Band, Some(ground)) = (p.key, &thing.ground) {
                        ground.plate.go(Shape { x: 0.0, y: 0.0, ..p.at })?;
                    }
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
            _ if self.windows81() => (self.px(EIGHT), self.px(UP)),
            _ if self.ten_look() => (self.px(TEN), self.px(UP)),
            _ => (self.px(OURS), at.h / 2.0 - self.px(8.0 + OURS / 2.0)),
        };
        Shape { x: at.x + ((at.w - side) / 2.0).round(), y: at.y + ((at.h - side) / 2.0 - up).round(), w: side, h: side, r: 0.0 }
    }

    /// And where on that is the small icon of the `n`th of its apps; past those that show, its middle.
    fn folder_mini(&self, at: Shape, n: usize) -> Shape {
        let face = self.folder_face(at);
        let (x, y, side) = if n < FACE { folder_face::place(face.w as u32, n) } else { (face.w / 2.0, face.w / 2.0, 1.0) };
        Shape { x: face.x + x, y: face.y + y, w: side, h: side, r: 0.0 }
    }

    /// If it is a folder, its face goes on it: the small icons, once they have been read; or, open, the arrow that says so.
    pub(super) fn dress_folder(&self, painter: &Painter, start: &mut Start, thing: &mut Thing, late: bool) -> Result<bool> {
        let Some(folder) = start.folder(thing.key).map(str::to_string) else { return Ok(false) };
        if thing.icon.is_some() {
            return Ok(true);
        }
        let (open, face) = (start.is_open(thing.key), self.folder_face(thing.at));
        let side = face.w as u32;
        let icon = Surface::new(painter, side, side)?;
        if open {
            let sign = if self.windows81() { "\u{E76B}" } else { "\u{E70E}" };
            let (w, h) = self.glyph.measure(sign)?;
            icon.paint(|dc| self.glyph.draw(dc, sign, ((face.w - w) / 2.0).round(), ((face.w - h) / 2.0).round(), f32::MAX))?;
        } else {
            // (Those its apps have when it opens: they are here by then.)
            let (px, worn) = (self.pin_side() as u32, self.chosen.icons_in_start);
            let apps: Vec<&str> = folders::inside(&folder).take(FACE).collect();
            apps.iter().for_each(|app| _ = start.icons.ask(app, px, worn));
            if apps.iter().any(|app| start.icons.waits(app, px, worn)) {
                return Ok(true);
            }
            let icons: Vec<Option<folder_face::Picture>> = apps.iter().map(|app| start.icons.have.get(&(app.to_string(), px, worn))?.as_ref().map(|p| (p.w, p.h, &p.bgra[..]))).collect();
            let bgra = folder_face::with_apps(side, (!self.ten_look()).then_some(folder_face::ROUND), px, &icons);
            icon.paint(|dc| picture(dc, &bgra, (side, side), (0.0, 0.0), (face.w, face.w)))?;
        }
        icon.place(face.x - thing.at.x, face.y - thing.at.y)?;
        if late {
            icon.enter_after(if open { 0 } else { BACK }, 0.0, 0.0)?;
        }
        thing.face.visual().Children()?.InsertAtTop(icon.visual())?;
        (thing.icon, thing.open) = (Some(icon), open);
        Ok(true)
    }

    /// How big a pin's icon is.
    fn pin_side(&self) -> f32 {
        if self.windows81() { self.px(start81::PICTURE) } else { self.px(TILE) }
    }

    /// What a pin is made of, for an app of the open folder: its words apart from what holds its icon, for they fade while that
    /// goes from one place to another. `says` is on nothing yet.
    pub(super) fn kept(&self, painter: &Painter, place: &Place, says: Surface, tint: Color) -> Result<Thing> {
        let (face, plate) = (Surface::new(painter, 1, 1)?, Plate::new(painter, Shape { x: 0.0, y: 0.0, ..place.at }, tint)?);
        face.place(place.at.x, place.at.y)?;
        let on = face.visual().Children()?;
        on.InsertAtTop(plate.visual())?;
        on.InsertAtTop(says.visual())?;
        Ok(Thing { ground: Some(start81::Ground { plate, shine: None, says: Some(says) }), ..Thing::new(place.key, place.at, face) })
    }

    /// The band the open one's apps are on, and its name over them. (On Windows 8.1's, that is on its tile.)
    pub(super) fn folder_band(&self, painter: &Painter, start: &Start, place: &Place) -> Result<Thing> {
        let (at, head) = (self.head_of(place.at), self.px(HEAD));
        let says = Surface::new(painter, at.w as u32, head as u32)?;
        says.place(at.x - place.at.x, 0.0)?;
        let folder = start.folding.at.map(|i| &start.pins[i]).filter(|_| !self.windows81());
        if let Some((key, name)) = folder {
            let named = folders::of(&start.folding.all, key).is_some_and(|f| !f.name.is_empty());
            let pen = self.dim.tinted(if named { WHITE } else { UNNAMED });
            let th = pen.measure(name)?.1;
            says.paint(|dc| pen.draw(dc, name, 0.0, ((head - th) / 2.0).round(), at.w))?;
        }
        self.kept(painter, place, says, BAND)
    }

    fn head_of(&self, band: Shape) -> Shape {
        Shape { x: band.x + self.px(PAD), w: (band.w - 2.0 * self.px(PAD)).max(1.0), h: self.px(HEAD), ..band }
    }

    /// Something of the folder that has just been opened comes: an app from the small icon it was. False: it is something else.
    pub(super) fn out_of_folder(&self, start: &Start, places: &[Place], thing: &Thing) -> Result<bool> {
        if start.folding.turned.is_none() || !matches!(thing.key, Key::In(_) | Key::Band) {
            return Ok(false);
        }
        let folder = start.folding.at.and_then(|at| places.iter().find(|p| p.key == Key::Pin(at)));
        match (thing.key, folder) {
            (Key::In(n), Some(folder)) if thing.icon.is_some() => thing.grows(self.folder_mini(folder.at, n))?,
            _ => thing.face.enter_after(60, 0.0, 0.0)?,
        }
        Ok(true)
    }

    /// How much higher the pill's line of pins is with the open one's apps under it.
    fn unfolded_high(&self, start: &Start) -> Option<f32> {
        start.unfolded().filter(|(at, _)| *at < FEW).map(|(_, n)| high(n, FEW, (self.px(CELL.1), self.px(CELL.1)), &|v| self.px(v)).1)
    }

    /// In the pill the apps of an open folder are where its panel says its things, which come back when it closes. So the glass
    /// is as high as it was, and what was clicked is still under the pointer.
    pub(super) fn start_covers(&mut self, start: &Start) -> Result<()> {
        if !self.start_in_pill() {
            return Ok(());
        }
        let (over, most, was) = (self.home.over + self.px(AIR) + self.px(FOOT), self.start_frame().at.h, self.home.size.1);
        let covers = self.unfolded_high(start).map(|high| (over + high).min(most).max(was));
        let Some(open) = self.start.as_mut().filter(|o| o.glass.is_none() && o.grid.is_none() && o.covers != covers) else { return Ok(()) };
        let turned = open.covers.is_some() != covers.is_some();
        open.covers = covers;
        if open.page.list != List::Row {
            return Ok(());
        }
        if turned {
            if covers.is_some() { leave(self.home.stand.visual())? } else { arrive(self.home.stand.visual())? }
        }
        self.lay()?;
        self.start_rides()
    }

    /// Where the pins are, if they show.
    pub(super) fn lane(&self) -> Option<Lane<'_>> {
        if let Some(ten) = &self.ten {
            return ten.lane();
        }
        if let Some(eight) = &self.eight {
            return eight.lane();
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

    /// Nothing of the menu is lit.
    pub(super) fn start_unlit(&mut self) -> Result<()> {
        let Some(open) = &mut self.start else { return self.point_start(None) };
        open.page.choose(None)?;
        open.grid.as_mut().map_or(Ok(()), Grid::unlit)
    }

    /// The menu has been told what there is: a folder that was opened or closed has its other face, and the light, which is for what
    /// closes it or opens it again.
    pub(super) fn start_turned(&mut self, painter: &Painter, start: &mut Start) -> Result<()> {
        self.start_icons(painter, start)?;
        let Some(own) = start.folding.turned.take() else { return Ok(()) };
        if let Some(i) = start.pins[..start.pinned].iter().position(|p| folders::own(&p.0) == own) {
            self.start_light(Key::Pin(i))?;
        }
        if std::mem::take(&mut start.folding.names) { self.name_start(painter, start) } else { Ok(()) }
    }

    fn start_light(&mut self, key: Key) -> Result<()> {
        let Some(i) = self.lane().and_then(|lane| lane.places.iter().position(|p| p.key == key)) else { return Ok(()) };
        if self.ten.is_some() {
            return self.ten_lights(i);
        }
        if self.eight.is_some() {
            return self.eight_lights(i);
        }
        self.start_unlit()?;
        let Some(open) = &mut self.start else { return Ok(()) };
        match &mut open.grid {
            Some(grid) if open.page.list == List::Blocks => grid.pick(Some((Kind::Pins, i))),
            _ => open.page.choose(Some(i)),
        }
    }

    /// Esc, with a folder open and nothing typed: it is what closes.
    pub(super) fn start_shuts(&self, start: &Start) -> Option<Ask> {
        let folder = start.folding.at.filter(|_| self.start_text().is_empty())?;
        self.lane()?;
        start.starts(Key::Pin(folder))
    }

    // ---- Its name

    /// The open one's name is written from now on, where it is, with all there was selected.
    fn name_start(&mut self, painter: &Painter, start: &Start) -> Result<()> {
        let Some((folder, _)) = start.folding.at.and_then(|i| start.pins.get(i)) else { return Ok(()) };
        let (pad, line, size) = (self.px(10.0), self.px(LINE), (self.px(CARET.0), self.px(CARET.1)));
        let Some(lane) = self.lane() else { return Ok(()) };
        let Some(at) = lane.place(self.says_on(start)) else { return Ok(()) };
        let at = if self.windows81() { Shape { x: at.x + pad, y: at.y + at.h - line - 2.0, w: at.w - 2.0 * pad, h: line, r: 0.0 } } else { self.head_of(at) };
        self.start_says(start, false)?;
        let on = Surface::new(painter, at.w as u32, at.h as u32)?;
        on.place(at.x, at.y)?;
        let caret = Plate::new(painter, Shape { x: 0.0, y: ((at.h - size.1) / 2.0).round(), w: size.0, h: size.1, r: 0.0 }, if self.flat() { WHITE } else { accent::now() })?;
        on.visual().Children()?.InsertAtTop(caret.visual())?;
        lane.roll.hold(on.visual())?;
        on.enter(0.0, 0.0)?;
        let mut field = Field::long(folders::NAME);
        field.paste(folders::of(&start.folding.all, folder).map_or("", |f| &f.name));
        field.typed(SELECT_ALL);
        self.starts.name = Some(Naming { folder: folder.clone(), field, line: on, caret });
        self.name_says()
    }

    pub fn naming_start(&self) -> bool {
        self.starts.name.is_some() && self.starting()
    }

    /// Something was typed in it. False: no name is being written there.
    pub(in crate::bar) fn start_name_typed(&mut self, units: impl Iterator<Item = u16>) -> Result<()> {
        let Some(naming) = &mut self.starts.name else { return Ok(()) };
        let other = units.fold(false, |other, unit| naming.field.typed(unit) | other);
        if other { self.name_says() } else { Ok(()) }
    }

    fn name_says(&self) -> Result<()> {
        let Some(naming) = &self.starts.name else { return Ok(()) };
        written(&naming.line, &naming.caret, &self.dim.tinted(WHITE), &naming.field, crate::say("Folder", "Carpeta"), self.screen.scale)?;
        naming.caret.blink()
    }

    /// It is written, and to be kept or as it was: the folder and its name, if that is another. The menu is to be told then.
    pub fn start_named(&mut self, start: &Start, keep: bool) -> Result<Option<(String, String)>> {
        let Some(naming) = self.starts.name.take() else { return Ok(None) };
        naming.line.leave()?;
        let (folder, name) = (naming.folder.clone(), folders::named(naming.field.text()));
        self.bin(naming);
        if keep && folders::of(&start.folding.all, &folder).is_some_and(|f| f.name != name) {
            return Ok(Some((folder, name)));
        }
        self.start_says(start, true).map(|()| None)
    }

    /// What the open folder's name is painted on: in Windows 8.1's, its tile.
    fn says_on(&self, start: &Start) -> Key {
        if self.windows81() { Key::Pin(start.folding.at.unwrap_or(usize::MAX)) } else { Key::Band }
    }

    /// It fades, for another to be written, or is back.
    fn start_says(&self, start: &Start, on: bool) -> Result<()> {
        let (lane, key) = (self.lane(), self.says_on(start));
        let says = lane.iter().flat_map(|lane| lane.things).find(|t| t.key == key).and_then(|t| t.ground.as_ref()?.says.as_ref());
        says.map_or(Ok(()), |says| says.fade(if on { 1.0 } else { 0.0 }))
    }

    /// Whether that point is on the name that is being written.
    pub(in crate::bar) fn on_name(&self, x: f32, y: f32) -> bool {
        let Some(naming) = self.starts.name.as_ref().filter(|_| self.starting()) else { return false };
        let (at, (w, h)) = (naming.line.visual().Offset().unwrap_or_default(), naming.line.size());
        self.lane().map(|lane| lane.from()).is_some_and(|(left, top)| x >= left + at.X && x < left + at.X + w as f32 && y >= top + at.Y && y < top + at.Y + h as f32)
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

    const NAMES: [&str; 12] = ["Calculator", "Camera", "Clock", "Editor", "Files", "Mail", "Maps", "Notes", "Paint", "Photos", "Player", "Terminal"];
    const HUES: [[u8; 3]; 6] = [[46, 125, 214], [232, 98, 44], [53, 168, 83], [232, 181, 42], [138, 80, 200], [30, 170, 180]];
    const ESC: usize = 0x1B;
    const ENTER: usize = 0x0D;
    const DOWN: usize = 0x28;
    const RIGHT: usize = 0x27;

    fn at(x: f32, y: f32) -> Shape {
        Shape { x, y, w: 80.0, h: 80.0, r: 0.0 }
    }

    fn places(all: &[(f32, f32)]) -> Vec<Place> {
        all.iter().enumerate().map(|(i, (x, y))| Place { key: Key::Pin(i), at: at(*x, *y) }).collect()
    }

    #[test]
    fn the_apps_of_an_open_one_are_under_its_row_and_the_rest_makes_room() {
        // Two columns of three pins; the first is open, with three apps.
        let pins = places(&[(0.0, 0.0), (90.0, 0.0), (0.0, 90.0)]);
        let (all, long) = spread((pins.clone(), 180.0), Some((0, 3)), 2, (90.0, 90.0), |v| v);
        assert_eq!(all.iter().map(|p| p.key).collect::<Vec<_>>(), [Key::Pin(0), Key::Pin(1), Key::Band, Key::In(0), Key::In(1), Key::In(2), Key::Pin(2)]);
        let band = all[2].at;
        assert_eq!((band.y, band.w, band.h, all[5].at.x, all[5].at.y), (90.0, 170.0, HEAD + 170.0 + FOOT, 0.0, 90.0 + HEAD + 90.0));
        assert_eq!((all[6].at.y - 90.0, long - 180.0), (band.h + APART, band.h + APART));
        assert_eq!(spread((pins.clone(), 180.0), None, 2, (90.0, 90.0), |v| v), (pins, 180.0));
    }

    #[test]
    fn in_columns_they_are_after_its_own() {
        // Two rows, three pins; the second is open, with three apps.
        let (all, long) = spread_aside((places(&[(0.0, 3.0), (0.0, 93.0), (90.0, 3.0)]), 180.0), Some((1, 3)), 2, 90.0, |v| v);
        assert_eq!(all.iter().map(|p| p.key).collect::<Vec<_>>(), [Key::Pin(0), Key::Pin(1), Key::Band, Key::In(0), Key::In(1), Key::In(2), Key::Pin(2)]);
        assert_eq!((all[2].at, long), (Shape { x: 90.0, y: 0.0, w: 190.0, h: 176.0, r: 0.0 }, 380.0));
        assert_eq!([3, 4, 5, 6].map(|i| (all[i].at.x, all[i].at.y)), [(100.0, 3.0), (100.0, 93.0), (190.0, 3.0), (290.0, 3.0)]);
    }

    #[test]
    fn the_strip_rolls_only_if_no_app_would_be_seen() {
        let (all, _) = spread((places(&[(0.0, 400.0)]), 490.0), Some((0, 2)), 2, (90.0, 90.0), |v| v);
        assert_eq!(reveal(&all, Some(0), 100.0, 600.0, false), None);
        assert_eq!(reveal(&all, Some(0), 0.0, 500.0, false), Some(106.0));
        // (Its own row is still there.)
        assert_eq!(reveal(&all, Some(0), 0.0, 90.0, false), Some(400.0));
    }

    /// A Start menu of one kind on a monitor that isn't there, with made-up pins, two of them in a folder and five in another.
    struct Tried {
        seen: Seen,
        start: Start,
        pins: State,
        mind: Mind,
        name: String,
    }

    impl Tried {
        fn new(name: &str, chosen: Settings, hangs: bool, scale: f32) -> Result<Tried> {
            let chosen = Settings { position: if hangs { Edge::Top } else { Edge::Bottom }, icons_in_start: false, start_windows: false, ..chosen };
            let size = ((1100.0 * scale) as i32, (860.0 * scale) as i32);
            let mut start = Start::of_nobody();
            start.index = Index::new(NAMES.iter().enumerate().map(|(n, name)| Item { name: name.to_string(), key: Seen::app(n), ..Item::default() }).collect());
            (start.stamp, start.user) = (Some(1), "Somebody".into());
            for (n, side) in (0..NAMES.len()).flat_map(|n| [ICON, TILE, start81::PICTURE, 28.0].map(|v| (n, (v * scale).round() as u32))) {
                let ([r, g, b], half) = (HUES[n % HUES.len()], side as f32 / 2.0);
                let of = |i: u32| if ((i % side) as f32 + 0.5 - half).hypot((i / side) as f32 + 0.5 - half) < half - 1.0 { [b, g, r, 255] } else { [0; 4] };
                start.icons.have.insert((Seen::app(n), side, false), Some(Icon { w: side, h: side, bgra: (0..side * side).flat_map(of).collect() }));
            }
            let of = |id, name: &str, apps: Range<usize>| Folder { id, name: name.into(), apps: apps.map(Seen::app).collect(), ..Folder::default() };
            let pins = State { pins: (0..11).map(Seen::app).collect(), folders: vec![of(1, "Work", 1..6), of(2, "", 8..10)], ..State::default() };
            let mut tried = Tried { seen: Seen::on(chosen, scale, size)?, start, pins, mind: Mind::new(), name: format!("start-folder-{name}-{}", if hangs { "top" } else { "low" }) };
            tried.start.on_bar(&tried.pins);
            let (pins, Tried { seen, start, mind, .. }) = (tried.pins.start_buttons(), &mut tried);
            if seen.bar.start_in_pill() {
                seen.bar.start_room(start, &pins);
                mind.home(|home| seen.bar.head(&seen.painter, home, &mut Icons::new()))?;
                seen.bar.open(Some(Panel::Home))?;
            }
            seen.bar.start(&seen.engine, &seen.painter, start, &pins)?;
            tried.turn()?;
            Ok(tried)
        }

        fn turn(&mut self) -> Result<()> {
            let Tried { seen, start, mind, .. } = self;
            _ = seen.bar.blocks_look(&seen.painter, start)?;
            if seen.bar.untold() { mind.home(|home| seen.bar.head(&seen.painter, home, &mut Icons::new())) } else { Ok(()) }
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
            let (x, y) = self.middle(key);
            self.seen.bar.point(Some((x, y)))?;
            let Some(Hit::Found(Some(pick))) = self.seen.bar.hit(x, y) else { panic!("{}: {key:?} isn't found", self.name) };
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
            assert!(self.seen.bar.take_pin(from.0, from.1), "{}", self.name);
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
            let mut t = Tried::new(name, chosen.clone(), hangs, scale)?;
            let bar = (t.pins.pins.clone(), t.pins.folders.clone());
            assert_eq!(t.start.pins.iter().map(|p| &p.1[..]).take(3).collect::<Vec<_>>(), ["Calculator", "Work", "Maps"]);
            t.look("shut")?;
            // A click opens it where it is, and it is lit; and another closes it, and so does Esc.
            let was = t.middle(Key::Pin(1));
            assert_eq!(t.click(Key::Pin(1))?, None);
            // (A block has not the room for all of them: the wheel brings the rest.)
            assert!((0..if name == "blocks" { 1 } else { 5 }).all(|n| t.has(Key::In(n))) && t.has(Key::Band) && t.middle(Key::Pin(1)) == was, "{name}: open");
            assert_eq!(t.seen.bar.start_place(None).map(|p| p.0), Some(Key::Pin(1)), "{name}: its light");
            t.look("open")?;
            t.click(Key::Pin(1))?;
            t.click(Key::Pin(1))?;
            t.half("opening")?;
            t.click(Key::Pin(1))?;
            t.half("closing")?;
            assert!(!t.has(Key::In(0)) && !t.has(Key::Band));
            // By the keys: Enter, to its first app, and Enter starts that.
            assert_eq!(t.key(ENTER)?, None);
            t.key(if name == "81" { RIGHT } else { DOWN })?;
            let on = t.seen.bar.start_place(None).map(|p| p.0);
            assert!(matches!(on, Some(Key::In(_))), "{name}: {on:?}");
            assert!(matches!(t.key(ENTER)?, Some(Ask::Start(app)) if folders::inside(&t.start.pins[1].0).any(|x| x == app)));
            assert_eq!((t.key(ESC)?, t.has(Key::In(0)), t.seen.bar.starting()), (None, false, true));
            // Its name is written where it is, and is Start's own from then on.
            let folder = t.start.pins[1].0.clone();
            t.start.turn(&folder, true);
            t.tell()?;
            assert!(t.seen.bar.naming());
            t.seen.bar.name_typed("Office".encode_utf16())?;
            t.look("naming")?;
            let line = t.seen.bar.starts.name.as_ref().map(|n| n.line.visual().Offset()).transpose()?.unwrap();
            let from = t.seen.bar.lane().unwrap().from();
            assert!(t.seen.bar.hit(from.0 + line.X + 4.0, from.1 + line.Y + 4.0) == Some(Hit::Head));
            crate::folders::named(&mut t.seen.bar, &t.seen.painter, &mut t.start, &mut t.pins, None, true)?;
            assert_eq!((&t.start.pins[1].1[..], t.pins.folders[0].name.as_str(), t.seen.bar.naming()), ("Office", "Work", false));
            // One is dragged into it; put in another order there; and out.
            t.drag(Key::Pin(0), t.middle(Key::In(1)), false, "into")?;
            assert_eq!((t.start.folding.inside.len(), &t.start.folding.inside[1].1[..]), (6, "Calculator"), "{name}");
            t.drag(Key::In(1), t.middle(Key::In(0)), false, "")?;
            assert_eq!(&t.start.folding.inside[0].1[..], "Calculator");
            t.look("kept")?;

            let last = t.middle(Key::Pin(0));
            t.drag(Key::In(0), (last.0, last.1), false, "")?;
            assert_eq!((t.start.folding.inside.len(), t.start.pins[..t.start.pinned].iter().filter(|p| p.1 == "Calculator").count()), (5, 1), "{name}");
            t.key(ESC)?;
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
            assert_eq!((t.pins.pins, t.pins.folders), bar, "the bar's are as they were");
        }
        Ok(())
    }

    fn own(start_menu: StartMenu) -> Settings {
        Settings { start_menu, ..Settings::default() }
    }

    fn of(look: Look, start_menu: StartMenu) -> Settings {
        Settings { look, start_menu, ..Settings::default() }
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
        let mut chosen = own(StartMenu::Tile);
        chosen.start_blocks.arrange(Style::Balanced.laid());
        play("blocks", chosen)
    }

    #[test]
    fn one_among_windows_10s_tiles() -> Result<()> {
        play("10", of(Look::Windows10, StartMenu::Tile))
    }

    #[test]
    fn one_among_windows_81s_tiles() -> Result<()> {
        play("81", of(Look::Windows81, StartMenu::Tile))
    }

    /// Windows 7's list has each app by itself, and Vista's.
    #[test]
    fn windows_7s_list_is_a_plain_one() -> Result<()> {
        for (name, look) in [("7", Look::Windows7), ("vista", Look::WindowsVista)] {
            let t = Tried::new(name, of(look, StartMenu::Tile), false, 1.0)?;
            assert_eq!((t.start.pinned, &t.start.pins[1].1[..]), (11, "Camera"));
            t.look("list")?;
        }
        Ok(())
    }
}
