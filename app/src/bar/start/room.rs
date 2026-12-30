//! Where the things of a list go, and where the arrows, the roll and Tab go among them. Sizes in, places out.
use super::*;

impl Place {
    pub(super) fn can_be_chosen(&self) -> bool {
        matches!(self.key, Key::Pin(_) | Key::In(_) | Key::Thing(_) | Key::Often(_) | Key::Folder(_) | Key::Near(..))
    }
}

impl Room {
    pub(super) fn line(&self, key: Key, y: f32, h: f32) -> Place {
        Place { key, at: Shape { x: 0.0, y, w: self.wide, h, r: self.round } }
    }

    /// How many rows go side by side.
    pub(super) fn abreast(&self) -> usize {
        self.columns.div_ceil(ABREAST)
    }

    /// The row at that column and line of them, from `y` down.
    fn cell_of(&self, key: Key, (column, line): (usize, usize), y: f32) -> Place {
        let all = self.abreast() as f32;
        let from = |n: usize| (self.wide * n as f32 / all).round();
        Place { key, at: Shape { x: from(column), y: y + self.row * line as f32, w: from(column + 1) - from(column), h: self.row, r: self.round } }
    }

    /// Those from `y` down, one beside another before the next line. Where they end.
    pub(super) fn rows(&self, places: &mut Vec<Place>, keys: impl ExactSizeIterator<Item = Key>, y: f32) -> f32 {
        let (n, all) = (keys.len(), self.abreast());
        places.extend(keys.enumerate().map(|(i, key)| self.cell_of(key, (i % all, i / all), y)));
        y + self.row * n.div_ceil(all) as f32
    }

    /// Those of `Start::pins`, in lines from `y` down. Where they end.
    pub(super) fn grid(&self, places: &mut Vec<Place>, some: Range<usize>, y: f32) -> f32 {
        self.cells(places, some, Key::Pin, y)
    }

    pub(super) fn cells(&self, places: &mut Vec<Place>, some: Range<usize>, key: fn(usize) -> Key, y: f32) -> f32 {
        let ((w, h), first) = (self.cell, some.start);
        let lines = some.len().div_ceil(self.columns);
        places.extend(some.map(|i| {
            let n = i - first;
            Place { key: key(i), at: Shape { x: w * (n % self.columns) as f32, y: y + h * (n / self.columns) as f32, w, h, r: self.round } }
        }));
        y + h * lines as f32
    }

    /// The first pins, in one line with no words over it, and the most used in another. And how high they are.
    pub(super) fn row(&self, [pins, used]: [Range<usize>; 2]) -> (Vec<Place>, f32) {
        let mut places = Vec::new();
        let mut y = self.grid(&mut places, pins.start..pins.end.min(self.columns), 0.0);
        if !used.is_empty() {
            places.push(self.line(Key::Used, y, self.label));
            y = self.grid(&mut places, used, y + self.label);
        }
        (places, y)
    }

    /// With nothing typed: the pins, the most used, and under them the apps. And how long the strip is.
    pub(super) fn home(&self, ahead: [Range<usize>; 2], apps: usize) -> (Vec<Place>, f32) {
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
    pub(super) fn most(&self) -> usize {
        (self.high / self.row) as usize * self.abreast()
    }

    /// With something typed: what it found, the best first; down the first column, and then down the next.
    pub(super) fn results(&self, found: &[usize], read: bool) -> (Vec<Place>, f32) {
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

/// Where an arrow goes from `from`: the next one that way, in the line it is on or in the nearest one
/// above or below, and there the closest. From nowhere, down is the first. None: it stays.
pub(super) fn toward(places: &[Place], from: Option<usize>, way: Way) -> Option<usize> {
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
pub(super) fn shows(at: Shape, down: f32, room: &Room, first: bool) -> f32 {
    if first {
        return 0.0;
    }
    down.clamp((at.y + at.h - room.high).max(0.0), at.y.max(0.0))
}

/// Where Tab goes among the `n` buttons of the foot, or Shift+Tab (`back`), from one or from the list (none):
/// through all of them and to the list again.
pub(super) fn tab(at: Option<usize>, n: usize, back: bool) -> Option<usize> {
    match (at, back) {
        (None, false) => (n > 0).then_some(0),
        (None, true) => n.checked_sub(1),
        (Some(i), false) => Some(i + 1).filter(|i| *i < n),
        (Some(i), true) => i.checked_sub(1),
    }
}
