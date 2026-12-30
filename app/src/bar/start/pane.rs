//! A column that rolls, as Windows 10's menu and Windows 7's have them, and the light that all the looks' menus put under what is
//! lit. And how any strip has on it what is near what shows, and no more: each thing is painted once, when it comes near.
use super::*;

const THUMB: Color = Color { A: 77, ..WHITE };

/// What an arrow goes to in the other column: the nearest to that height of its strip, the first of its line.
pub(super) fn level(places: &[Place], y: f32) -> Option<usize> {
    let far = |at: Shape| ((at.y + at.h / 2.0 - y).abs() as i32, at.x as i32);
    places.iter().enumerate().filter(|p| p.1.can_be_chosen()).min_by_key(|p| far(p.1.at)).map(|p| p.0)
}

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
pub(super) struct Pane {
    /// Where it is in the menu; its size is its room's.
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) room: Room,
    pub(super) places: Vec<Place>,
    pub(super) long: f32,
    pub(super) things: Vec<Thing>,
    pub(super) light: Light,
    /// How far down it is, when it doesn't all fit.
    pub(super) thumb: Plate,
    pub(super) thin: f32,
    pub(super) roll: Roll,
    pub(super) view: View,
}

impl Pane {
    pub(super) fn new(painter: &Painter, (x, y): (f32, f32), room: Room, lit: Color, thin: f32) -> Result<Self> {
        let view = View::new(painter, room.wide, room.high)?;
        view.place(x, y)?;
        let (roll, light) = (view.roll()?, Light::new(painter, lit)?);
        light.plates.iter().try_for_each(|p| roll.hold(p.visual()))?;
        let thumb = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, THUMB)?;
        view.visual().Children()?.InsertAtTop(thumb.visual())?;
        Ok(Pane { x, y, room, places: Vec::new(), long: 0.0, things: Vec::new(), light, thumb, thin, roll, view })
    }

    pub(super) fn set(&mut self, (places, long): (Vec<Place>, f32)) -> Result<()> {
        (self.places, self.long) = (places, long);
        self.roll.go(self.roll.to().min(self.end()))?;
        self.thumb.put(self.thumb())
    }

    /// The furthest down it goes.
    pub(super) fn end(&self) -> f32 {
        (self.long - self.room.high).max(0.0)
    }

    pub(super) fn thumb(&self) -> Shape {
        let (part, high) = (self.room.high / self.long.max(1.0), self.room.high);
        let w = if part < 1.0 { self.thin } else { 0.0 };
        Shape { x: self.room.wide - 2.0 * self.thin, y: (self.roll.to() * part).round(), w, h: (high * part.min(1.0)).round(), r: 0.0 }
    }

    /// Roll there. Where it was.
    pub(super) fn go(&self, down: f32) -> Result<f32> {
        let was = self.roll.to();
        self.roll.go(down)?;
        self.thumb.go(self.thumb())?;
        Ok(was)
    }

    pub(super) fn holds(&self, x: f32, y: f32) -> bool {
        Shape { x: self.x, y: self.y, w: self.room.wide, h: self.room.high, r: 0.0 }.has(x, y)
    }

    /// What of it is at that point of the menu.
    pub(super) fn under(&self, x: f32, y: f32) -> Option<usize> {
        let (x, down) = (x - self.x, y - self.y + self.roll.to());
        self.places.iter().position(|p| p.can_be_chosen() && p.at.has(x, down)).filter(|_| self.holds(x + self.x, y))
    }

    /// The height, in the menu, of the middle of that place.
    pub(super) fn height(&self, i: usize) -> f32 {
        let at = self.places[i].at;
        self.y + at.y + at.h / 2.0 - self.roll.to()
    }

    /// And the place nearest to a height of the menu.
    pub(super) fn at_height(&self, y: f32) -> Option<usize> {
        level(&self.places, y - self.y + self.roll.to())
    }

    pub(super) fn first(&self) -> Option<usize> {
        self.places.iter().position(Place::can_be_chosen)
    }
}

/// How it writes.
pub(super) struct Pens {
    pub(super) name: Text,
    /// In the field.
    pub(super) typed: Text,
    pub(super) sign: Text,
}

/// Of a strip that goes down, what shows of its `high`, or will while it rolls from `was`; what is far from there is on it no more.
pub(super) fn passing<'a>(places: &'a [Place], things: &mut Vec<Thing>, roll: &Roll, high: f32, was: f32) -> impl Iterator<Item = &'a Place> + use<'a> {
    let to = roll.to();
    let (least, most) = (to - 3.0 * high, to + 4.0 * high);
    things.retain(|t| t.at.y + t.at.h > least && t.at.y < most);
    let (from, until) = (was.min(to).max(least), (was.max(to) + high).min(most));
    places.iter().filter(move |p| p.at.y + p.at.h > from && p.at.y < until)
}

/// Each of those places has its thing on the strip, made if it isn't there. `seen`: it comes in from so far aside and down, for it
/// appears among others that are being looked at. How many were made.
pub(super) fn stocked<'a>(things: &mut Vec<Thing>, roll: &Roll, near: impl Iterator<Item = &'a Place>, seen: Option<(f32, f32)>, mut make: impl FnMut(&Place) -> Result<Thing>) -> Result<usize> {
    let mut made = 0;
    for place in near {
        if things.iter().any(|t| t.key == place.key) {
            continue;
        }
        let thing = make(place)?;
        roll.hold(thing.face.visual())?;
        if place.key == Key::Reading {
            thing.face.enter_after(400, 0.0, 0.0)?; // (most times it has been read by then)
        } else if let Some((x, y)) = seen {
            thing.face.enter(x, y)?;
        }
        things.push(thing);
        made += 1;
    }
    Ok(made)
}

impl Bar {
    /// Everything that shows of a column, or will while it rolls from `was`, is on it. `seen`: what comes is seen to. How many
    /// were painted.
    pub(super) fn supply(&self, painter: &Painter, start: &mut Start, pane: &mut Pane, pens: &Pens, was: f32, seen: bool) -> Result<usize> {
        let near = passing(&pane.places, &mut pane.things, &pane.roll, pane.room.high, was);
        let (seen, searching) = ((seen && was == pane.roll.to()).then(|| (0.0, self.way(8.0))), pane.y > 0.0);
        let painted = stocked(&mut pane.things, &pane.roll, near, seen, |place| {
            if self.aero() {
                let mut thing = self.seven_thing(painter, start, pens, place)?;
                return self.seven_dress(painter, start, &mut thing, false).map(|()| thing);
            }
            let mut thing = self.ten_thing(painter, start, pens, place, searching)?;
            self.ten_dress(painter, start, &mut thing, false).map(|()| thing)
        })?;
        start.icons.fetch(start.tell[1]);
        Ok(painted)
    }

    /// The keys took the light to that place: the column rolls as little as it must to show it.
    pub(super) fn pane_shows(&self, painter: &Painter, start: &mut Start, pane: &mut Pane, pens: &Pens, i: usize) -> Result<()> {
        let at = pane.places[i].at;
        let first = pane.first().is_some_and(|f| pane.places[f].at.y == at.y);
        let was = pane.go(shows(at, pane.roll.to(), &pane.room, first))?;
        self.supply(painter, start, pane, pens, was, true).map(|_| ())
    }

    /// The wheel turned over it.
    pub(super) fn pane_turns(&self, painter: &Painter, start: &mut Start, pane: &mut Pane, pens: &Pens, notches: f32) -> Result<()> {
        let was = pane.go((pane.roll.to() - (notches * 3.0 * pane.room.row).round()).min(pane.end()).max(0.0))?;
        self.supply(painter, start, pane, pens, was, true).map(|_| ())
    }
}
