//! Windows 8.1's Start, for that look (docs/WINDOWS81.md, section 4): all of the screen in a dark shade of the
//! accent, with the bar out of sight until the pointer gets to its edge (`away.rs`), the pins as tiles in their icons' colours, and under them, by an arrow, all the apps under their letters. Both
//! go down and then across, and roll sideways. Something typed brings a pane from the right with what it finds.
//!
//! As with [Windows 10's](super::ten), only the layout is its own: what it shows, what is found and the icons are
//! start.rs's. Each thing is painted once, when it comes near what shows; the tiles and the apps are two pages of one
//! strip, and the compositor moves them. Closed, nothing of it is left.
use super::ten::{POWER, USER, ways};
use super::*;
use lumbak_compose::{Coat, Rise, rise};
use lumbak_core::tiles::{self, What};
use lumbak_core::tint;

// Its measures, px at 100 % (the paper's, section 4). Where all begins at the left, and the first tile and the first app.
const LEFT: f32 = 120.0;
const TOP: f32 = 185.0;
/// What there is under the last one: the arrow.
const UNDER: f32 = 72.0;
const TITLE: (f32, f32) = (56.0, 36.0);
pub(super) const TILE: f32 = 150.0;
pub(super) const PICTURE: f32 = 64.0;
pub(super) const GAP: f32 = 10.0;
const ROWS: usize = 6;
/// An app: its column, all it takes of that, its row, and its plate.
const COLUMN: f32 = 208.0;
const WORDS: f32 = 196.0;
const ROW: f32 = 60.0;
const PLATE: f32 = 40.0;
const SMALL: f32 = 28.0;
/// The user's picture, by their name.
const FACE: f32 = 40.0;
/// How far a tile is from its light's edge, which is its frame.
pub(super) const FRAME: f32 = 3.0;
/// The signs at the top right: how far from the edge, how big, and between two; and where their middle is.
const EDGE: f32 = 46.0;
const DOOR: f32 = 34.0;
const APART: f32 = 12.0;
const HEAD: f32 = 66.0;
/// The search: the pane, its sides, its title's middle, the field and the first thing found.
const PANE: f32 = 345.0;
const SIDE: f32 = 24.0;
const SEARCH: f32 = 42.0;
const FIELD: (f32, f32) = (76.0, 36.0);
const FOUND: f32 = 128.0;
/// The ways of the user's name and of the power's sign: a row, over and under them, and the least they are wide.
const WAY: f32 = 36.0;
const ENDS: f32 = 4.0;
const WIDE: f32 = 150.0;
/// ms: from the tiles to the apps, and the pane there and back.
const TURN: i64 = 250;
const BACK: i64 = 167;

const LIT: Color = Color { A: 38, ..WHITE };
pub(super) const AROUND: Color = Color { A: 110, ..WHITE };
/// The corner of a tile that it is made bigger by.
const HOLD: f32 = 26.0;
const FAINT: Color = Color { A: 168, ..WHITE };
const LINE: Color = Color { A: 64, ..WHITE };
const NOBODY: Color = Color { A: 255, R: 0x9A, G: 0xA3, B: 0xAB };
const SHADE: Color = Color { A: 20, R: 0, G: 0, B: 0 };
/// The light on a tile, from its left side to its right, and its line.
const SHINE: Coat = Coat { ramp: &[(0.0, Color { A: 0, ..WHITE }), (1.0, Color { A: 30, ..WHITE })], to: (1.0, 0.0), line: Color { A: 36, ..WHITE }, inner: Color { A: 0, R: 0, G: 0, B: 0 }, page: None };

/// The buttons: the arrow, the user's name, the power and the search.
const MORE: usize = 0;
const NAME: usize = 1;
const LEAVE: usize = 2;
const SEEK: usize = 3;
const DOORS: usize = 4;

/// Something of it that can be lit and clicked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    /// By its place among the tiles, the apps, or what was found.
    Tile(usize),
    App(usize),
    Found(usize),
    Door(usize),
    /// Among the ways that show.
    Way(usize),
    /// Anywhere else while they show, or the search does: they go.
    Shut,
}

mod open;
mod strip;
use strip::{is_big, lettered, tiled, toward};

/// The tiles, the apps or what was found: a strip behind a window.
struct Strip {
    /// Where its window is on the screen, while it shows.
    at: Shape,
    /// How much more of it is brought with what the keys go to.
    margin: f32,
    places: Vec<Place>,
    long: f32,
    things: Vec<Thing>,
    light: Light,
    /// How much bigger than what it is under the light is.
    frame: f32,
    roll: Roll,
    view: View,
}

/// What a thing's icon is on, in a colour from it; and on a tile the light over that, and the name.
pub(super) struct Ground {
    pub(super) plate: Plate,
    pub(super) shine: Option<Plate>,
    pub(super) says: Option<Surface>,
}

/// How it writes: what things are called, a setting's kind, a letter over its apps, and the signs.
pub(super) struct Pens {
    name: Text,
    faint: Text,
    letter: Text,
    typed: Text,
    head: Text,
    sign: Text,
}

/// The ways of the user's name or of the power's sign, in a white box under it.
struct Ways {
    door: usize,
    at: Shape,
    light: Light,
    _still: (Plate, Vec<Surface>),
    view: View,
}

/// Start while it is open.
pub(in crate::bar) struct Eight {
    pub(super) at: Shape,
    scale: f32,
    user: String,
    pub(super) field: Field,
    /// Enter came before there was anything to choose from: it is done when there is.
    pub(super) hurry: bool,
    near: Option<(f32, f32)>,
    /// What is lit, which is what Enter is for; and whether the keys took the light there.
    on: Option<Spot>,
    keyed: bool,
    /// What a tile is made bigger by, in its corner while the pointer is on it.
    corner: Surface,
    pub(super) pens: Pens,
    /// How many rows of tiles there are, and of apps.
    rows: [usize; 2],
    pins: Strip,
    apps: Strip,
    found: Strip,
    /// Whether the apps show, and the search.
    below: bool,
    seeks: bool,
    doors: [Shape; DOORS],
    lit: Light,
    arrow: Surface,
    who: Option<(Surface, Surface)>,
    line: Surface,
    caret: Plate,
    ways: Option<Ways>,
    _still: ([Plate; 2], Vec<Surface>),
    /// The search's pane, which comes from the right on its strip; and the two pages, one under the other.
    aside: Roll,
    _pane: View,
    pages: Roll,
    over: Roll,
    _all: View,
    pub(super) body: Rise,
}

impl Eight {
    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    /// Where its tiles are, if they show. (folder.rs)
    pub(super) fn lane(&self) -> Option<folder::Lane<'_>> {
        let pins = &self.pins;
        let corner = (self.at.x + pins.at.x, self.at.y + pins.at.y);
        (!self.below && !self.seeks && self.ways.is_none()).then_some(folder::Lane { places: &pins.places, things: &pins.things, roll: &pins.roll, corner, size: (pins.at.w, pins.at.h), aside: true })
    }

    /// What is at that point of it.
    fn pick(&self, x: f32, y: f32) -> Option<Spot> {
        if let Some(ways) = &self.ways {
            let row = |i: usize| Shape { x: ways.at.x, y: ways.at.y + self.px(ENDS) + self.px(WAY) * i as f32, w: ways.at.w, h: self.px(WAY), r: 0.0 };
            return if ways.at.has(x, y) { (0..3).find(|i| row(*i).has(x, y)).map(Spot::Way) } else { Some(Spot::Shut) };
        }
        if self.seeks {
            return if x >= self.at.w - self.px(PANE) { self.found.under(x, y).map(Spot::Found) } else { Some(Spot::Shut) };
        }
        if let Some(i) = (0..DOORS).find(|i| self.doors[*i].has(x, y)) {
            return Some(Spot::Door(i));
        }
        if self.below { self.apps.under(x, y).map(Spot::App) } else { self.pins.under(x, y).map(Spot::Tile) }
    }

    /// The strip that is in, its place there, and what it is written with.
    fn strip(&mut self, of: Spot) -> Option<(&mut Strip, usize, &Pens)> {
        match of {
            Spot::Tile(i) => Some((&mut self.pins, i, &self.pens)),
            Spot::App(i) => Some((&mut self.apps, i, &self.pens)),
            Spot::Found(i) => Some((&mut self.found, i, &self.pens)),
            _ => None,
        }
    }

    /// The strip that shows, over the other.
    fn shown(&self) -> (&Strip, fn(usize) -> Spot) {
        match (self.seeks, self.below) {
            (true, _) => (&self.found, Spot::Found),
            (_, true) => (&self.apps, Spot::App),
            _ => (&self.pins, Spot::Tile),
        }
    }

    /// Its light goes under that, or out.
    fn light(&mut self, spot: Spot, on: bool) -> Result<()> {
        let (ends, way) = (self.px(ENDS), self.px(WAY));
        match spot {
            Spot::Door(i) => self.lit.go(on.then_some(self.doors[i])),
            Spot::Way(i) => self.ways.as_mut().map_or(Ok(()), |ways| ways.light.go(on.then_some(Shape { x: 1.0, y: ends + way * i as f32, w: ways.at.w - 2.0, h: way, r: 0.0 }))),
            Spot::Shut => Ok(()),
            _ => self.strip(spot).map_or(Ok(()), |(strip, i, _)| strip.choose(on.then_some(i))),
        }
    }
}

impl Bar {
    /// What of it is at that point of the screen's window.
    pub(in crate::bar) fn hit_eight(&self, x: f32, y: f32) -> Option<Hit> {
        let eight = self.eight.as_ref().filter(|eight| eight.at.has(x, y) && !self.over_start((x, y)))?;
        Some(Hit::Found(eight.pick(x - eight.at.x, y - eight.at.y).map(Pick::Eight)))
    }

    /// The second page says all the apps, or that they are being read.
    fn eight_apps(&mut self, painter: &Painter, start: &mut Start, eight: &mut Eight) -> Result<()> {
        self.start_leaves(std::mem::take(&mut eight.apps.things))?;
        let reading = Place { key: Key::Reading, at: Shape { x: self.px(LEFT), y: 0.0, w: self.px(2.0 * COLUMN), h: self.px(ROW), r: 0.0 } };
        eight.apps.set(if start.stamp.is_some() { lettered(|v| self.px(v), start.index.apps().iter().map(|a| &*a.name), eight.rows[1]) } else { (vec![reading], 0.0) })?;
        // (Painted when they are to be seen: most times nobody goes there.)
        if !eight.below {
            return Ok(());
        }
        let to = eight.apps.roll.to();
        self.eight_supply(painter, start, &mut eight.apps, &eight.pens, to, true).map(|_| ())
    }

    /// The pins are these: the tiles make room, or close in. (item.rs)
    pub(super) fn eight_pinned(&mut self, painter: &Painter, start: &mut Start, pins: &[String]) -> Result<()> {
        let Some(mut eight) = self.eight.take() else { return Ok(()) };
        self.eight_choose(&mut eight, None, false)?;
        start.gather(pins, &self.chosen, COLUMNS);
        start.follow(&mut eight.pins.things);
        eight.pins.set(tiled(|v| self.px(v), &start.sizes_of(), eight.rows[0]))?;
        self.eight_resized(painter, start, &mut eight)?;
        self.start_settle(&eight.pins.places, &mut eight.pins.things)?;
        let was = eight.pins.roll.to();
        self.eight_supply(painter, start, &mut eight.pins, &eight.pens, was, true)?;
        self.eight = Some(eight);
        Ok(())
    }

    /// The tiles that are of another size than they were are made again, and grow, or shrink, out of what they were.
    fn eight_resized(&mut self, painter: &Painter, start: &mut Start, eight: &mut Eight) -> Result<()> {
        for place in &eight.pins.places {
            let Some(n) = eight.pins.things.iter().position(|t| t.key == place.key && (t.at.w, t.at.h) != (place.at.w, place.at.h)) else { continue };
            let old = eight.pins.things.remove(n);
            let mut thing = self.eight_thing(painter, start, &eight.pens, place)?;
            self.eight_dress(painter, start, &mut thing, false)?;
            if let Some(ground) = &thing.ground {
                let (was, whole) = (Shape { x: 0.0, y: 0.0, ..old.at }, Shape { x: 0.0, y: 0.0, ..place.at });
                for plate in [Some(&ground.plate), ground.shine.as_ref()].into_iter().flatten() {
                    plate.put(was)?;
                    plate.go(whole)?;
                }
                ground.says.iter().chain(&thing.icon).try_for_each(|on| on.enter_after(60, 0.0, 0.0))?;
            }
            thing.face.put(old.at.x, old.at.y)?;
            thing.face.slide(place.at.x, place.at.y)?;
            eight.pins.roll.hold(thing.face.visual())?;
            eight.pins.things.push(thing);
            old.face.leave()?;
            self.bin(old);
        }
        Ok(())
    }

    /// The tile whose corner is at that point of the screen, and where that is.
    pub(super) fn eight_corner(&self, (x, y): (f32, f32)) -> Option<(usize, Shape)> {
        let eight = self.eight.as_ref().filter(|_| !self.over_start((x, y)) && !self.start_card())?;
        let Some(Spot::Tile(i)) = eight.pick(x - eight.at.x, y - eight.at.y) else { return None };
        let at = eight.pins.seen(i)?;
        let at = Shape { x: eight.at.x + at.x, y: eight.at.y + at.y, ..at };
        (x >= at.x + at.w - self.px(HOLD) && y >= at.y + at.h - self.px(HOLD)).then_some((i, at))
    }

    /// How many cells a tile with its first corner at `at` takes to reach that point.
    pub(super) fn eight_cells(&self, at: Shape, (x, y): (f32, f32)) -> tiles::Size {
        let of = |far: f32| (far / self.px(TILE + GAP)).round().clamp(1.0, f32::from(tiles::MOST)) as u8;
        (of(x - at.x), of(y - at.y))
    }

    /// The light goes about that tile, or out. (folder.rs)
    pub(super) fn eight_lights(&mut self, tile: Option<usize>) -> Result<()> {
        let Some(mut eight) = self.eight.take() else { return Ok(()) };
        let lit = self.eight_choose(&mut eight, tile.map(Spot::Tile), false);
        self.eight = Some(eight);
        lit
    }

    /// What is in that place, or in the one that is lit, and its box on the screen. (item.rs)
    pub(super) fn eight_place(&mut self, spot: Option<Spot>) -> Option<(Key, Shape)> {
        let eight = self.eight.as_mut()?;
        let (spot, at) = (spot.or(eight.on)?, eight.at);
        let (strip, i, _) = eight.strip(spot)?;
        let on = strip.seen(i)?;
        Some((strip.places[i].key, Shape { x: at.x + on.x, y: at.y + on.y, ..on }))
    }

    /// Everything that shows of a strip, or will while it rolls from `was`, is on it, and what is far from there isn't.
    /// `seen`: what comes is seen to, for it appears among others. How many were painted.
    fn eight_supply(&self, painter: &Painter, start: &mut Start, strip: &mut Strip, pens: &Pens, was: f32, seen: bool) -> Result<usize> {
        let (to, wide) = (strip.roll.to(), strip.at.w);
        strip.things.retain(|t| t.at.x + t.at.w > to - 2.0 * wide && t.at.x < to + 3.0 * wide);
        // (A little more than shows: the tiles come the last bit from the right.)
        let (from, until) = (was.min(to).max(to - 2.0 * wide), (was.max(to) + 1.2 * wide).min(to + 3.0 * wide));
        let near = strip.places.iter().filter(|p| p.at.x + p.at.w > from && p.at.x < until);
        let painted = stocked(&mut strip.things, &strip.roll, near, (seen && was == to).then(|| (self.px(12.0), 0.0)), |place| {
            let mut thing = self.eight_thing(painter, start, pens, place)?;
            self.eight_dress(painter, start, &mut thing, false).map(|()| thing)
        })?;
        start.icons.fetch(start.tell[1]);
        Ok(painted)
    }

    /// How big the picture of a thing is, and the colour it gives it: the accent's, while it isn't here or has none.
    fn eight_tint(&self, start: &mut Start, key: Key, at: Shape) -> (f32, Color) {
        let (app, side) = match key {
            Key::Pin(_) | Key::In(_) => match start.pin(key).filter(|p| !folders::is(&p.0)) {
                Some(pin) => (pin.0.clone(), self.px(if is_big(at, self.px(TILE)) { 2.0 * PICTURE } else { PICTURE })),
                None => return (0.0, self.link()),
            },
            Key::Thing(i) => (super::found::pictured(start.entry(i)), self.px(SMALL)),
            _ => return (0.0, self.link()),
        };
        let page = app.starts_with(lumbak_core::search::PAGE);
        let picture = if page { None } else { start.icons.ask(&app, side as u32, self.chosen.icons_in_start) };
        // (A little darker than the icon, which would be lost on its own colour.)
        (side, picture.and_then(|p| tint::of_icon(&p.bgra)).map_or(self.link(), |rgb| accent::colour(tint::mix(rgb, [0; 3], 0.25))))
    }

    /// What goes in that place, with its words painted and its ground under where its picture goes.
    pub(super) fn eight_thing(&self, painter: &Painter, start: &mut Start, pens: &Pens, place: &Place) -> Result<Thing> {
        let (at, tint) = (place.at, self.eight_tint(start, place.key, place.at).1);
        let made = |w: f32, h: f32| -> Result<Thing> {
            let face = Surface::new(painter, w as u32, h as u32)?;
            face.place(at.x, at.y)?;
            Ok(Thing::new(place.key, at, face))
        };
        let words = |pen: &Text, what: &str| -> Result<Thing> {
            let (thing, high) = (made(at.w, at.h)?, pen.measure(what)?.1);
            thing.face.paint(|dc| pen.draw(dc, what, 0.0, ((at.h - high) / 2.0).round(), at.w))?;
            Ok(thing)
        };
        match place.key {
            // (Its face is only what holds the rest: nothing is painted on it.)
            Key::Pin(_) | Key::In(_) => {
                let (mut thing, inset, whole) = (made(1.0, 1.0)?, self.px(10.0), Shape { x: 0.0, y: 0.0, ..at });
                let (name, room) = (start.pin(place.key).map_or("", |p| &p.1), at.w - 2.0 * inset);
                let high = pens.name.high(name, room, 2)?;
                let says = Surface::new(painter, room as u32, high as u32)?;
                says.paint(|dc| pens.name.write(dc, name, (0.0, 0.0), room, 2))?;
                says.place(inset, at.h - high - self.px(7.0))?;
                let (ground, shine) = (Plate::new(painter, whole, tint)?, Plate::new(painter, whole, WHITE)?.coated(&SHINE)?);
                let on = thing.face.visual().Children()?;
                on.InsertAtTop(ground.visual())?;
                on.InsertAtTop(shine.visual())?;
                on.InsertAtTop(says.visual())?;
                thing.ground = Some(Ground { plate: ground, shine: Some(shine), says: Some(says) });
                Ok(thing)
            }
            Key::Thing(i) => {
                let (mut thing, entry, plate) = (made(at.w, at.h)?, start.entry(i), self.px(PLATE));
                let kind = start.tag(i, crate::say("Settings", "Configuración"));
                let (x, page) = (plate + self.px(10.0), !kind.is_empty());
                let room = at.w - x - self.px(4.0);
                let high = pens.name.high(&entry.name, room, if page { 1 } else { 2 })?;
                let all = high + if page { pens.faint.measure(kind)?.1 } else { 0.0 };
                let y = ((at.h - all) / 2.0).round();
                thing.face.paint(|dc| {
                    pens.name.write(dc, &entry.name, (x, y), room, if page { 1 } else { 2 })?;
                    if page { pens.faint.draw(dc, kind, x, y + high, room) } else { Ok(()) }
                })?;
                let ground = Plate::new(painter, Shape { x: 0.0, y: ((at.h - plate) / 2.0).round(), w: plate, h: plate, r: 0.0 }, tint)?;
                thing.face.visual().Children()?.InsertAtTop(ground.visual())?;
                thing.ground = Some(Ground { plate: ground, shine: None, says: None });
                Ok(thing)
            }
            Key::Letter(i) => {
                let (thing, letter) = (made(at.w, at.h)?, ten::letter(&start.entry(i).name));
                let (high, thin) = (pens.letter.measure("A")?.1, self.px(1.0).max(1.0));
                thing.face.paint(|dc| {
                    let foot = at.h - self.px(8.0);
                    pens.letter.draw(dc, letter.encode_utf8(&mut [0; 4]), 0.0, foot - high - self.px(4.0), f32::MAX)?;
                    fill(dc, Shape { x: 0.0, y: foot, w: at.w, h: thin, r: 0.0 }, LINE)
                })?;
                Ok(thing)
            }
            Key::Nothing => words(&pens.faint, crate::say("Nothing with that name", "No hay nada con ese nombre")),
            _ => words(&pens.faint, crate::say("Reading your apps", "Leyendo tus aplicaciones")),
        }
    }

    /// Its picture goes on its ground, which takes its colour, if it has been read.
    pub(super) fn eight_dress(&self, painter: &Painter, start: &mut Start, thing: &mut Thing, late: bool) -> Result<()> {
        if self.dress_folder(painter, start, thing, late)? {
            return Ok(());
        }
        let Some(ground) = thing.ground.as_ref().filter(|_| thing.icon.is_none()) else { return Ok(()) };
        let (side, tint) = self.eight_tint(start, thing.key, thing.at);
        let at = ground.plate.to();
        let Some(icon) = self.icon_of(painter, start, thing.key, side)? else { return Ok(()) };
        icon.place(at.x + (at.w - side) / 2.0, at.y + (at.h - side) / 2.0)?;
        if late {
            ground.plate.tint(tint)?;
            icon.enter(0.0, 0.0)?;
        }
        thing.face.visual().Children()?.InsertAtTop(icon.visual())?;
        thing.icon = Some(icon);
        Ok(())
    }

    /// The light goes under that, or out.
    fn eight_choose(&mut self, eight: &mut Eight, to: Option<Spot>, keyed: bool) -> Result<()> {
        eight.keyed = keyed && to.is_some();
        let Some(out) = turned(&mut eight.on, to) else { return Ok(()) };
        self.eight_corners(eight)?;
        if let Some(out) = out {
            eight.light(out, false)?;
        }
        to.map_or(Ok(()), |to| eight.light(to, true))
    }

    /// The lit tile's corner says that it can be pulled, or none does.
    fn eight_corners(&self, eight: &Eight) -> Result<()> {
        let at = match eight.on {
            Some(Spot::Tile(i)) if !eight.keyed => eight.pins.places.get(i).map(|p| p.at),
            _ => None,
        };
        let Some(at) = at else { return eight.corner.fade_after(0, 0.0) };
        let all = eight.pins.roll.visual().Children()?;
        all.Remove(eight.corner.visual())?;
        all.InsertAtTop(eight.corner.visual())?;
        eight.corner.put(at.x + at.w - self.px(HOLD), at.y + at.h - self.px(HOLD))?;
        eight.corner.fade_after(0, 0.8)
    }

    /// The ways of that button show, or none do.
    fn eight_ways(&mut self, painter: &Painter, eight: &mut Eight, door: Option<usize>, keyed: bool) -> Result<()> {
        if let Some(old) = eight.ways.take() {
            leave(old.view.visual())?;
            self.bin(old);
        }
        self.eight_choose(eight, None, false)?;
        let Some(door) = door else { return Ok(()) };
        let pen = eight.pens.typed.tinted(self.ink(Kind::Menu));
        let all = ways(if door == NAME { USER } else { POWER }).iter().map(|way| flyout::words(painter, &pen, way.1)).collect::<Result<Vec<_>>>()?;
        let (row, ends, side) = (self.px(WAY), self.px(ENDS), self.px(16.0));
        let w = all.iter().fold(self.px(WIDE), |w, words| w.max(words.size().0 as f32 + 2.0 * side));
        let (from, h) = (eight.doors[door], 2.0 * ends + row * all.len() as f32);
        let at = Shape { x: from.x.min(eight.at.w - self.px(EDGE) - w), y: from.y + from.h + self.px(8.0), w, h, r: 0.0 };
        let view = View::new(painter, w, h)?;
        view.place(at.x, at.y)?;
        eight.body.hold(view.visual())?;
        let (on, ground, light) = (view.visual().Children()?, Plate::new(painter, Shape { x: 0.0, y: 0.0, ..at }, self.plain(Kind::Menu))?, Light::new(painter, SHADE)?);
        on.InsertAtTop(ground.visual())?;
        light.plates.iter().try_for_each(|p| on.InsertAtTop(p.visual()))?;
        for (i, words) in all.iter().enumerate() {
            words.place(side, ends + row * i as f32 + (row - words.size().1 as f32) / 2.0)?;
            on.InsertAtTop(words.visual())?;
        }
        rise(view.visual(), -self.px(8.0))?;
        eight.ways = Some(Ways { door, at, light, _still: (ground, all), view });
        if keyed { self.eight_choose(eight, Some(Spot::Way(0)), true) } else { Ok(()) }
    }

    /// From the tiles to the apps, or back: one page goes as the other comes, and the arrow turns over.
    fn eight_turn(&mut self, painter: &Painter, start: &mut Start, eight: &mut Eight, below: bool) -> Result<()> {
        self.eight_choose(eight, None, false)?;
        eight.below = below;
        if below {
            let to = eight.apps.roll.to();
            self.eight_supply(painter, start, &mut eight.apps, &eight.pens, to, false)?;
        }
        eight.arrow.turn(if below { 180.0 } else { 0.0 })?;
        eight.pages.glide(if below { eight.at.h } else { 0.0 }, TURN)
    }

    /// The search comes from the right, or goes back there with nothing typed.
    fn eight_seek(&mut self, painter: &Painter, start: &mut Start, eight: &mut Eight, on: bool) -> Result<()> {
        if on == eight.seeks {
            return Ok(());
        }
        if eight.ways.is_some() {
            self.eight_ways(painter, eight, None, false)?;
        }
        self.eight_choose(eight, None, false)?;
        eight.seeks = on;
        if on {
            eight.aside.glide(0.0, TURN)?;
            return self.eight_sought(painter, start, eight);
        }
        eight.field.clear();
        eight.caret.fade(0.0)?;
        eight.aside.glide(-self.px(PANE), BACK)
    }

    /// What is typed is other: the pane shows what it finds, and the best of it is lit.
    fn eight_sought(&mut self, painter: &Painter, start: &mut Start, eight: &mut Eight) -> Result<()> {
        let begun = Instant::now();
        eight.hurry = false;
        self.eight_choose(eight, None, false)?;
        written(&eight.line, &eight.caret, &eight.pens.typed, &eight.field, crate::say("Apps, files and settings", "Aplicaciones, archivos y ajustes"), eight.scale)?;
        eight.caret.blink()?;
        let (row, side, wide) = (self.px(ROW), self.px(SIDE), self.px(PANE - 2.0 * SIDE));
        let most = (eight.found.at.h / row) as usize;
        let ids = start.results(eight.field.text(), most);
        let searched = begun.elapsed();
        let place = |key, n: usize| Place { key, at: Shape { x: side, y: row * n as f32, w: wide, h: row, r: 0.0 } };
        let places = match (&ids[..], eight.field.text()) {
            ([], "") => Vec::new(),
            ([], _) => vec![place(if start.knows() { Key::Nothing } else { Key::Reading }, 0)],
            _ => ids.iter().enumerate().map(|(n, i)| place(Key::Thing(*i), n)).collect(),
        };
        eight.found.set((places, 0.0))?;
        self.start_settle(&eight.found.places, &mut eight.found.things)?;
        let painted = self.eight_supply(painter, start, &mut eight.found, &eight.pens, 0.0, true)?;
        let best = eight.found.first().map(Spot::Found);
        self.eight_choose(eight, best, false)?;
        start.searched(eight.field.text(), searched, painted, begun);
        Ok(())
    }

    /// An icon was read.
    pub(super) fn eight_icons(&mut self, painter: &Painter, start: &mut Start) -> Result<()> {
        let Some(mut eight) = self.eight.take() else { return Ok(()) };
        for thing in [&mut eight.pins, &mut eight.apps, &mut eight.found].into_iter().flat_map(|strip| &mut strip.things) {
            self.eight_dress(painter, start, thing, true)?;
        }
        self.eight_who(painter, start, &mut eight)?; // (or their picture)
        self.eight = Some(eight);
        Ok(())
    }

    /// What there is to find, or the user's name, was read.
    pub(super) fn eight_read(&mut self, painter: &Painter, start: &mut Start, other: Option<bool>) -> Result<Option<Ask>> {
        let Some(mut eight) = self.eight.take() else { return Ok(None) };
        self.eight_who(painter, start, &mut eight)?;
        let mut ask = None;
        if start.only_found() {
            if eight.seeks {
                let lit = match eight.on { Some(Spot::Found(i)) => Some(i), _ => None };
                let (hurry, kept) = (eight.hurry, found::gone_to(&eight.found.places, lit));
                ask = self.eight_again(painter, start, &mut eight, kept)?;
                eight.hurry = hurry && ask.is_none() && start.looking();
            }
        } else if other.is_some() {
            // What was in a place isn't what is there now.
            if matches!(eight.on, Some(Spot::App(_) | Spot::Found(_))) {
                self.eight_choose(&mut eight, None, false)?;
            }
            self.eight_apps(painter, start, &mut eight)?;
            self.start_leaves(std::mem::take(&mut eight.found.things))?;
            if eight.seeks {
                ask = self.eight_again(painter, start, &mut eight, None)?;
            }
        }
        self.eight = Some(eight);
        Ok(ask)
    }

    /// What is typed is looked for once more: what the user had gone to is lit, if it is still there, and an Enter that was waiting
    /// is answered.
    fn eight_again(&mut self, painter: &Painter, start: &mut Start, eight: &mut Eight, kept: Option<Key>) -> Result<Option<Ask>> {
        let hurry = eight.hurry;
        self.eight_sought(painter, start, eight)?;
        if let Some(i) = found::again(&eight.found.places, kept) {
            self.eight_choose(eight, Some(Spot::Found(i)), false)?;
        }
        eight.on.filter(|_| hurry).map_or(Ok(None), |best| self.eight_do(painter, start, eight, best, false))
    }

    /// Something was typed: the search comes, if it wasn't there.
    pub(super) fn eight_typed(&mut self, painter: &Painter, start: &mut Start, unit: u16) -> Result<()> {
        let Some(mut eight) = self.eight.take() else { return Ok(()) };
        if eight.field.typed(unit) {
            if eight.seeks {
                self.eight_sought(painter, start, &mut eight)?;
            } else if !eight.field.text().is_empty() {
                self.eight_seek(painter, start, &mut eight, true)?;
            }
        }
        self.eight = Some(eight);
        Ok(())
    }

    /// The light goes there by the keys, and the strip rolls as little as it must to show it.
    fn eight_go(&mut self, painter: &Painter, start: &mut Start, eight: &mut Eight, to: Spot) -> Result<()> {
        self.eight_choose(eight, Some(to), true)?;
        let Some((strip, i, pens)) = eight.strip(to) else { return Ok(()) };
        let was = strip.bring(i)?;
        self.eight_supply(painter, start, strip, pens, was, true).map(|_| ())
    }

    /// A key that isn't text. The arrows go about what shows, Tab through the buttons, and Esc goes back a step: from the
    /// ways, from what is typed, from the search, from the apps; and then it closes.
    pub(super) fn eight_key(&mut self, painter: &Painter, start: &mut Start, eight: &mut Eight, key: usize) -> Result<Option<Ask>> {
        let (way, back) = (Way::of(key), key == TAB && shift());
        if let Some(ways) = &eight.ways {
            let (door, at) = (ways.door, if let Some(Spot::Way(i)) = eight.on { Some(i) } else { None });
            match (key, way) {
                (ESC, _) => {
                    self.eight_ways(painter, eight, None, false)?;
                    self.eight_choose(eight, Some(Spot::Door(door)), true)?;
                }
                (ENTER, _) => return at.map_or(Ok(None), |i| self.eight_do(painter, start, eight, Spot::Way(i), true)),
                // Round and round, as in a menu.
                (TAB, _) | (_, Some(Way::Up | Way::Down)) => {
                    let to = next_way(at, 3, back || way == Some(Way::Up));
                    self.eight_choose(eight, Some(Spot::Way(to)), true)?;
                }
                _ => {}
            }
            return Ok(None);
        }
        let on = eight.on;
        let (strip, spot) = eight.shown();
        let from = match on {
            Some(Spot::Tile(i) | Spot::App(i) | Spot::Found(i)) => Some(i),
            _ => None,
        };
        // (From nowhere, any arrow is the first that shows.)
        let step = |from: Option<usize>, way| match from {
            None => strip.places.iter().position(|p| p.can_be_chosen() && p.at.x >= strip.roll.to()),
            Some(from) => toward(&strip.places, from, way),
        };
        let leap = |way| (0..(strip.at.w / strip.places.first().map_or(1.0, |p| p.at.w)) as usize).fold(from, |at, _| step(at, way).or(at));
        let to = match key {
            ESC => {
                if eight.field.clear() {
                    self.eight_sought(painter, start, eight)?;
                } else if eight.seeks {
                    self.eight_seek(painter, start, eight, false)?;
                } else if eight.below {
                    self.eight_turn(painter, start, eight, false)?;
                } else {
                    return Ok(Some(Ask::Close));
                }
                None
            }
            ENTER => {
                if let Some(on) = on {
                    return self.eight_do(painter, start, eight, on, true);
                }
                eight.hurry = start.looking() && !eight.field.text().is_empty();
                None
            }
            TAB if !eight.seeks => {
                let at = if let Some(Spot::Door(i)) = on { Some(i) } else { None };
                let to = tab(at, DOORS, back).map(Spot::Door);
                if to.is_none() {
                    self.eight_choose(eight, None, false)?;
                }
                to
            }
            PAGE_UP => leap(Way::Left).map(spot),
            PAGE_DOWN => leap(Way::Right).map(spot),
            HOME => strip.first().map(spot),
            END => strip.places.iter().rposition(Place::can_be_chosen).map(spot),
            _ => way.and_then(|way| step(from, way)).map(spot),
        };
        if let Some(to) = to {
            self.eight_go(painter, start, eight, to)?;
        }
        Ok(None)
    }

    /// The wheel turned: what shows rolls, a column a notch.
    pub(super) fn eight_wheel(&mut self, painter: &Painter, start: &mut Start, at: (f32, f32), notches: f32) -> Result<()> {
        let Some(mut eight) = self.eight.take() else { return Ok(()) };
        if eight.ways.is_none() && !eight.seeks {
            let (by, spot) = if eight.below { (COLUMN, Spot::App(0)) } else { (TILE + GAP, Spot::Tile(0)) };
            if let Some((strip, _, pens)) = eight.strip(spot) {
                let was = strip.go(-notches * self.px(by))?;
                self.eight_supply(painter, start, strip, pens, was, true)?;
            }
        }
        eight.near = None;
        self.eight = Some(eight);
        self.eight_point(Some(at))
    }

    /// The pointer moved, or left. What it is on is lit; on nothing, nothing is, but what the keys chose and the best
    /// that was found.
    pub(super) fn eight_point(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let corner = at.is_some_and(|at| self.eight_corner(at).is_some());
        let Some(mut eight) = self.eight.take_if(|eight| eight.near != at) else { return Ok(()) };
        grid::points(if corner { grid::Pointer::Corner } else { grid::Pointer::Usual });
        eight.near = at;
        let over = at.filter(|(x, y)| eight.at.has(*x, *y) && !self.over_start((*x, *y))).and_then(|(x, y)| eight.pick(x - eight.at.x, y - eight.at.y)).filter(|spot| *spot != Spot::Shut);
        if over.is_some() {
            self.eight_choose(&mut eight, over, false)?;
        } else if !eight.keyed {
            let best = eight.found.first().map(Spot::Found).filter(|_| eight.seeks);
            self.eight_choose(&mut eight, best, false)?;
        }
        self.eight = Some(eight);
        Ok(())
    }

    /// A click on that, or Enter for it.
    pub(super) fn eight_do(&mut self, painter: &Painter, start: &mut Start, eight: &mut Eight, spot: Spot, keyed: bool) -> Result<Option<Ask>> {
        match spot {
            Spot::Tile(_) | Spot::App(_) | Spot::Found(_) => {
                // (On a big folder's, an app of it is there to be clicked.)
                if let (Spot::Tile(i), Some((x, y)), false) = (spot, eight.near, keyed)
                    && let (Some(on), Some(place)) = (eight.pins.seen(i), eight.pins.places.get(i))
                    && let Some(app) = self.tile_app(start, place.key, on, (x - eight.at.x, y - eight.at.y))
                {
                    return Ok(Some(Ask::Start(app)));
                }
                return Ok(eight.strip(spot).and_then(|(strip, i, _)| match strip.places.get(i)?.key {
                    key @ (Key::Pin(_) | Key::In(_)) => start.starts(key),
                    Key::Thing(i) => Some(start.opens(i)),
                    _ => None,
                }));
            }
            Spot::Way(i) => {
                let door = eight.ways.as_ref().map(|w| if w.door == NAME { USER } else { POWER });
                return Ok(door.and_then(|door| ways(door).into_iter().nth(i)).map(|way| way.2));
            }
            Spot::Door(MORE) => {
                self.eight_turn(painter, start, eight, !eight.below)?;
                if keyed {
                    self.eight_choose(eight, Some(spot), true)?;
                }
            }
            Spot::Door(SEEK) => self.eight_seek(painter, start, eight, true)?,
            Spot::Door(door) => self.eight_ways(painter, eight, Some(door), keyed)?,
            Spot::Shut if eight.ways.is_some() => self.eight_ways(painter, eight, None, false)?,
            Spot::Shut => self.eight_seek(painter, start, eight, false)?,
        }
        Ok(None)
    }

    /// It is played by itself: the pointer over the tiles, the wheel, the apps and back, a search, the arrows, the user's ways, and a
    /// way of leaving that a trial only says; after `first`, which leaves it open.
    pub(super) fn play_eight(&self, first: impl FnOnce() + Send + 'static) {
        let Some(eight) = &self.eight else { return };
        let (player, at, scale, doors, rows) = (self.player(150), eight.at, eight.scale, eight.doors, eight.rows[0]);
        lumbak_core::aside::spawn(move || {
            first();
            let p = player.begins();
            // (px of Start's own corner.)
            let from = |x: f32, y: f32| (at.x + x, at.y + y);
            let (door, middle) = (|i: usize| from(doors[i].x + doors[i].w / 2.0, doors[i].y + doors[i].h / 2.0), from(at.w / 2.0, at.h / 2.0));
            let [enter, esc, tab, left, up, right, down]: [usize; 7] = [0x0D, 0x1B, 0x09, 0x25, 0x26, 0x27, 0x28];
            p.step("open");
            p.wait(1800);
            p.step("the pointer over the tiles");
            (0..rows.max(3)).for_each(|i| { p.point(from((LEFT + 75.0 + 160.0 * (i / rows) as f32) * scale, (TOP + 75.0 + 160.0 * (i % rows) as f32) * scale)); p.wait(350) });
            p.step("the arrow: all the apps, and the wheel there and back");
            p.click(door(MORE));
            p.wait(1200);
            (0..4).for_each(|_| { p.wheel(middle, -1); p.wait(180) });
            p.wait(700);
            p.wheel(middle, 4);
            p.wait(800);
            p.step("the arrows about them, a page on, and back to the tiles");
            p.press(right, 2);
            p.press(down, 3);
            p.press(0x22, 1);
            p.wait(600);
            p.press(left, 1);
            p.press(up, 1);
            p.click(door(MORE));
            p.wait(900);
            p.step("typed: the search comes");
            p.write("calc");
            p.wait(1300);
            p.write("\u{8}\u{8}\u{8}onf");
            p.wait(900);
            p.press(down, 2);
            p.step("nothing found, and Esc twice: it is emptied, and goes");
            p.write("zzqx");
            p.wait(900);
            p.press(esc, 1);
            p.wait(700);
            p.press(esc, 1);
            p.wait(800);
            p.step("the search by its sign, and a click beside it");
            p.click(door(SEEK));
            p.wait(900);
            p.click(from(300.0 * scale, 60.0 * scale));
            p.wait(700);
            p.step("the user's name, by the keys");
            p.press(tab, 2);
            p.press(enter, 1);
            p.press(down, 1);
            p.wait(600);
            p.press(esc, 2);
            p.wait(700);
            p.step("it closed; the last word is the Start button's");
        });
    }
}

#[cfg(test)]
mod tests;
