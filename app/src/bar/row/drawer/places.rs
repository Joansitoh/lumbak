//! Where each icon and each button is, and what is under the pointer.
use super::*;

impl Bar {
    /// What an icon takes of the drawer, and around them all.
    pub(super) fn side_of(&self) -> f32 {
        self.px(if self.flat() { FLAT_BOX } else { BOX })
    }

    /// The icons of a row; and how high what is under them is.
    pub(super) fn columns(&self) -> usize {
        if self.aero() { COLUMNS_7 } else { COLUMNS }
    }

    pub(super) fn band(&self) -> f32 {
        if self.aero() { self.px(flyout::BAND) } else { 0.0 }
    }

    pub(super) fn edge_of(&self) -> f32 {
        if self.aero() {
            return self.px(flyout::INSIDE + AROUND_7);
        }
        self.px(if self.flat() { FLAT_EDGE } else { EDGE })
    }

    /// The arrow, as a round drop on the pill: the drawer comes out of it.
    pub(super) fn arrow_box(&self) -> Shape {
        let ((x, y), cell) = (self.on_tray(self.tray.before()), self.px(self.cell()));
        Shape { x: (x - cell / 2.0).round(), y: (y - cell / 2.0).round(), w: cell, h: cell, r: cell / 2.0 }
    }

    /// The middle of the tray's cell in that place on the bar, its arrow among them.
    fn on_tray(&self, n: usize) -> (f32, f32) {
        let status = self.shapes()[3];
        self.cell_middle(n, self.run(status).0 + self.before_tray(), self.row_in(status))
    }

    /// The place of the cell so far from the first of them, along the bar and across it.
    pub(super) fn tray_slot(&self, along: f32, across: f32) -> usize {
        let abreast = self.abreast();
        let column = (across / (self.px(self.high()) / abreast as f32)).max(0.0) as usize;
        (along / self.px(self.cell())).floor().max(0.0) as usize * abreast + column.min(abreast - 1)
    }

    /// The middle of an icon's place in the screen's window. In the drawer, only while that is open.
    pub(super) fn tray_middle(&self, place: Place) -> Option<(f32, f32)> {
        let (taken, hole) = self.tray.gap(place.group);
        let n = drawer::slot(place.at, taken, hole)?;
        match place.group {
            Group::Bar => Some(self.on_tray(self.tray.before() + self.tray.out as usize + n)),
            Group::Drawer if self.tray.spread => Some(self.on_tray(n)),
            _ => self.drawer_middle(place),
        }
    }

    /// The same in the drawer, if its group is there.
    pub(super) fn drawer_middle(&self, place: Place) -> Option<(f32, f32)> {
        let (taken, hole) = self.tray.gap(place.group);
        let (d, n) = (self.tray.drawer.as_ref()?, drawer::slot(place.at, taken, hole)?);
        d.plan.cell(place.group, n).map(|at| (d.at.x + at.x + at.w / 2.0, d.at.y + at.y + at.h / 2.0))
    }

    /// The pencil or an icon in the drawer, within the screen's window.
    pub(in crate::bar) fn drawer_box(&self, on: Hit) -> Option<Shape> {
        let d = self.tray.drawer.as_ref()?;
        let cell = |n| {
            let place = self.place_of(n);
            d.plan.cell(place.group, place.at)
        };
        let at = match on {
            Hit::Choose(_) => d.plan.button,
            Hit::Choice(n) => cell(n)?,
            Hit::Tray(n) if self.in_drawer(n) => cell(n)?,
            _ => return None,
        };
        Some(Shape { x: d.at.x + at.x, y: d.at.y + at.y, ..at })
    }

    /// Icon `n` of all of them, one group after another. (Past the last: of the last one.)
    pub(super) fn place_of(&self, mut n: usize) -> Place {
        for group in [Group::Bar, Group::Drawer] {
            let many = self.tray.of(group).len();
            if n < many {
                return Place { group, at: n };
            }
            n -= many;
        }
        Place { group: Group::Hidden, at: n }
    }

    /// The box of tray icon `n` within the screen's window. (One whose drawer has closed: the arrow's.)
    pub(in crate::bar) fn tray_cell(&self, n: usize) -> Shape {
        let place = self.place_of(n);
        let side = self.side_of();
        let (w, h) = if place.group == Group::Bar || self.tray.spread { self.pair((self.px(self.cell()), self.px(self.high()) / self.abreast() as f32)) } else { (side, side) };
        self.tray_middle(place).map_or_else(|| self.arrow_box(), |(x, y)| Shape { x: x - w / 2.0, y: y - h / 2.0, w, h, r: 0.0 })
    }

    /// Where tray icon `n` is on the screen, for the program it belongs to.
    pub fn tray_box(&self, n: usize) -> RECT {
        let (cell, screen) = (self.tray_cell(n), self.screen.rect);
        let (left, top) = (screen.left + cell.x as i32, screen.top + cell.y as i32);
        RECT { left, top, right: left + cell.w as i32, bottom: top + cell.h as i32 }
    }

    /// What of the drawer is at that point: an icon, or nothing in particular.
    pub(in crate::bar) fn hit_drawer(&self, x: f32, y: f32) -> Option<Hit> {
        let d = self.tray.drawer.as_ref().filter(|d| d.at.has(x, y))?;
        let (x, y) = (x - d.at.x, y - d.at.y);
        if d.plan.button.has(x, y) {
            return Some(Hit::Choose(!d.sorts));
        }
        let icon = (self.tray.of(Group::Bar).len()..self.tray.signs.iter().map(Vec::len).sum()).find(|n| {
            let place = self.place_of(*n);
            d.plan.cell(place.group, place.at).is_some_and(|at| at.has(x, y))
        });
        Some(icon.map_or(Hit::Drawer, |n| if d.sorts { Hit::Choice(n) } else { Hit::Tray(n) }))
    }

    /// What of the tray is that far into the status pill, along the bar and across it. None: it is past the icons.
    pub(in crate::bar) fn hit_tray(&self, (along, across): (f32, f32)) -> Option<Hit> {
        let (n, before) = (self.tray_slot(along - self.before_tray(), across), self.tray.before());
        if n < before {
            return Some(Hit::Tray(self.tray.of(Group::Bar).len() + n));
        }
        match (n - before).checked_sub(self.tray.out as usize) {
            None => Some(Hit::Arrow),
            Some(n) => self.tray.signs[0].get(n).map(|one| match one.icon {
                Drawn::Icon(_) => Hit::Tray(n),
                Drawn::Glyph(c) if crate::feeds::writing::is(c) => self.told_sign(c),
                Drawn::Glyph(_) => Hit::System,
            }),
        }
    }

    /// That one by its place among the signs, by which its words are known.
    fn told_sign(&self, c: char) -> Hit {
        self.system.chars().position(|one| one == c).map_or(Hit::System, Hit::Sign)
    }

    /// Which of the bar's icons is there, if it is one of the system's signs.
    pub(in crate::bar) fn sign_there(&self, x: f32, y: f32) -> Option<usize> {
        if !self.mixed() || self.open == Some(Panel::Quick) && !self.apart() || !matches!(self.hit(x, y), Some(Hit::System | Hit::Sign(_))) {
            return None;
        }
        let status = self.shapes()[3];
        let (x, y) = self.in_dock((x, y));
        let n = Some(self.along_at(x, y) - self.run(status).0 - self.before_tray()).filter(|along| *along >= 0.0 && status.has(x, y)).map(|along| self.tray_slot(along, 0.0))?;
        let n = n.checked_sub(self.tray.before() + self.tray.out as usize)?;
        self.tray.of(Group::Bar).get(n).filter(|one| one.is_system()).map(|_| n)
    }

    /// Where that of the system's signs is, among the icons.
    pub(in crate::bar) fn mixed_box(&self, is: impl Fn(char) -> bool) -> Option<Shape> {
        self.tray.of(Group::Bar).iter().position(|one| matches!(one.icon, Drawn::Glyph(c) if is(c))).map(|n| self.tray_cell(n))
    }

    /// What the words over the bar are of with the pointer there, on that: each of the system's signs has its own.
    pub fn tip_there(&self, on: Hit, (x, y): (f32, f32)) -> Hit {
        let sign = self.sign_there(x, y).filter(|_| on == Hit::System).map(|n| &self.tray.of(Group::Bar)[n].icon);
        if let Some(Drawn::Glyph(c)) = sign { self.told_sign(*c) } else { on }
    }
}
