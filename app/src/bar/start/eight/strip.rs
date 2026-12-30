//! A strip of Windows 8.1's Start, which rolls sideways behind its window: where the tiles and the apps go on it, down and then
//! across, and where the arrows go from there.
use super::*;

/// Where an arrow goes from there, by the way things go here: down and then across. None: it stays.
pub(super) fn toward(places: &[Place], from: usize, way: Way) -> Option<usize> {
    let can = |i: &usize| places[*i].can_be_chosen();
    let far = |i: &usize| {
        let (to, at) = (places[*i].at, places[from].at);
        ((to.x - at.x).abs() as i32, (to.y - at.y).abs() as i32)
    };
    match way {
        Way::Up => (0..from).rev().find(can),
        Way::Down => (from + 1..places.len()).find(can),
        Way::Left => (0..from).filter(|i| can(i) && places[*i].at.x < places[from].at.x).min_by_key(far),
        Way::Right => (from + 1..places.len()).filter(|i| can(i) && places[*i].at.x > places[from].at.x).min_by_key(far),
    }
}

/// The letter a name goes under (`ten::letter`), and how many apps in a row have the same, by the first of each.
fn groups<'a>(names: impl Iterator<Item = &'a str>) -> Vec<(usize, usize)> {
    let (mut all, mut was) = (Vec::<(usize, usize)>::new(), None);
    for (i, name) in names.enumerate() {
        let is = ten::letter(name);
        match all.last_mut() {
            Some(last) if was == Some(is) => last.1 += 1,
            _ => all.push((i, 1)),
        }
        was = Some(is);
    }
    all
}

/// Where the pins go, each as big as that, `rows` of them down and then across; and how long that is with the same room at both ends.
pub(super) fn tiled(px: impl Fn(f32) -> f32, pins: &[tiles::Size], rows: usize) -> (Vec<Place>, f32) {
    let (gap, step, left, frame) = (px(GAP), px(TILE + GAP), px(LEFT), px(FRAME));
    let (places, columns) = tiles::packed(pins, rows);
    let long = |cells: usize| step * cells as f32 - gap;
    let place = |(i, ((column, row), (w, h))): (usize, ((usize, usize), &tiles::Size))| {
        Place { key: Key::Pin(i), at: Shape { x: left + step * column as f32, y: frame + step * row as f32, w: long((*w).into()), h: long(usize::from(*h).min(rows)), r: 0.0 } }
    };
    (places.into_iter().zip(pins).enumerate().map(place).collect(), 2.0 * left + long(columns.max(1)))
}

/// A tile as big as they come: what is on it is big too.
pub(super) fn is_big(at: Shape, side: f32) -> bool {
    at.w > 1.5 * side && at.h > 1.5 * side
}

/// And the apps, under their letters.
pub(super) fn lettered<'a>(px: impl Fn(f32) -> f32, names: impl Iterator<Item = &'a str>, rows: usize) -> (Vec<Place>, f32) {
    let (groups, left, frame) = (groups(names), px(LEFT), px(FRAME));
    let many: Vec<usize> = groups.iter().map(|g| g.1).collect();
    let all = tiles::columns(&many, rows);
    let columns = all.last().map_or(0, |last| last.1 + 1);
    let place = |(what, column, row): (What, usize, usize)| {
        let key = match what {
            What::Letter(n) => Key::Letter(groups[n].0),
            What::App(i) => Key::Thing(i),
        };
        Place { key, at: Shape { x: left + px(COLUMN) * column as f32, y: frame + px(ROW) * row as f32, w: px(WORDS), h: px(ROW), r: 0.0 } }
    };
    (all.into_iter().map(place).collect(), 2.0 * left + px(COLUMN) * columns as f32)
}

impl Strip {
    /// `down`: how much further down what holds it it goes.
    pub(super) fn new(painter: &Painter, at: Shape, down: f32, margin: f32, (lit, frame): (Color, f32)) -> Result<Self> {
        let view = View::new(painter, at.w, at.h)?;
        view.place(at.x, at.y + down)?;
        let (roll, light) = (view.roll_aside()?, Light::new(painter, lit)?);
        light.plates.iter().try_for_each(|p| roll.hold(p.visual()))?;
        Ok(Strip { at, margin, places: Vec::new(), long: 0.0, things: Vec::new(), light, frame, roll, view })
    }

    pub(super) fn set(&mut self, (places, long): (Vec<Place>, f32)) -> Result<()> {
        (self.places, self.long) = (places, long);
        self.roll.go(self.roll.to().min(self.end()))
    }

    /// The furthest it goes.
    pub(super) fn end(&self) -> f32 {
        (self.long - self.at.w).max(0.0)
    }

    /// Roll by so much, or as little as shows that place. Where it was.
    pub(super) fn go(&self, by: f32) -> Result<f32> {
        let was = self.roll.to();
        self.roll.go((was + by).round().clamp(0.0, self.end()))?;
        Ok(was)
    }

    pub(super) fn bring(&self, i: usize) -> Result<f32> {
        let (at, was) = (self.places[i].at, self.roll.to());
        self.go(tiles::shows((at.x - self.margin, at.x + at.w + self.margin), was, self.at.w, self.long) - was)
    }

    /// Where that place is on the screen.
    pub(super) fn seen(&self, i: usize) -> Option<Shape> {
        let at = self.places.get(i)?.at;
        Some(Shape { x: self.at.x + at.x - self.roll.to(), y: self.at.y + at.y, ..at })
    }

    pub(super) fn under(&self, x: f32, y: f32) -> Option<usize> {
        let (left, down) = (x - self.at.x + self.roll.to(), y - self.at.y);
        self.places.iter().position(|p| p.can_be_chosen() && p.at.has(left, down)).filter(|_| self.at.has(x, y))
    }

    pub(super) fn first(&self) -> Option<usize> {
        self.places.iter().position(Place::can_be_chosen)
    }

    pub(super) fn choose(&mut self, i: Option<usize>) -> Result<()> {
        let f = self.frame;
        self.light.go(i.and_then(|i| self.places.get(i)).map(|p| Shape { x: p.at.x - f, y: p.at.y - f, w: p.at.w + 2.0 * f, h: p.at.h + 2.0 * f, r: 0.0 }))
    }
}
