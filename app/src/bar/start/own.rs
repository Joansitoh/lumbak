//! lumbak's own Start menu while it is open, and what comes to it: an icon, what was read, what is typed, a key, the wheel, the
//! pointer and a click. How it is made and what is on it, open.rs, foot.rs and list.rs; the user's blocks in it, grid.rs.
use super::*;

impl Bar {
    /// An icon was read.
    pub(super) fn own_icons(&mut self, painter: &Painter, start: &mut Start) -> Result<()> {
        let Some(mut open) = self.start.take() else { return Ok(()) };
        let blocks = open.grid.iter_mut().flat_map(Grid::pages).flat_map(|p| &mut p.1.things);
        for thing in open.page.things.iter_mut().chain(blocks) {
            self.dress(painter, start, thing, true)?;
        }
        self.side_icons(painter, start, &mut open)?;
        self.start = Some(open);
        Ok(())
    }

    /// What there is to find, or the user's name, was read.
    pub(super) fn own_read(&mut self, painter: &Painter, start: &mut Start, other: Option<bool>) -> Result<Option<Ask>> {
        let Some(mut open) = self.start.take() else { return Ok(None) };
        let was = open.page.list;
        self.sign_foot(&mut open, start)?;
        self.near_read(painter, start, &mut open)?;
        // (What is found is news only for a list of it.)
        let other = other.filter(|_| !start.only_found() || was == List::Found);
        if let Some(known) = other {
            let kept = found::gone_to(&open.page.places, open.page.chosen).filter(|_| start.only_found());
            self.fill(painter, start, &mut open, known)?;
            if let Some(i) = found::again(&open.page.places, kept) {
                open.page.choose(Some(i))?;
            }
        }
        let ask = if other.is_some() && open.hurry { chosen(&open, start) } else { None };
        open.hurry &= ask.is_none() && start.looking();
        self.put_back(open, was)?;
        Ok(ask)
    }

    /// Something was typed.
    pub(super) fn own_typed(&mut self, painter: &Painter, start: &mut Start, unit: u16) -> Result<()> {
        // (What is typed is to find something: the blocks are as they are to be.)
        if unit >= 0x20 && unit != 0x7F {
            self.blocks_edit(painter, start, false)?;
        }
        let Some(mut open) = self.start.take() else { return Ok(()) };
        open.side_out()?;
        let was = open.page.list;
        if let Some(other) = typed(&mut open.field, unit) {
            if open.keyed {
                open.glow(None, false)?;
            }
            self.write(&open)?;
            if other {
                open.hurry = false;
                self.fill(painter, start, &mut open, false)?;
            }
        }
        self.put_back(open, was)
    }

    /// A key that isn't text. (In the pill, all the apps go between what is typed and the menu.) Tab goes through the foot's
    /// buttons, where the arrows to the sides do too.
    pub(super) fn own_key(&mut self, painter: &Painter, start: &mut Start, key: usize) -> Result<Option<Ask>> {
        if self.grid_key(painter, start, key)? {
            return Ok(None);
        }
        let Some(mut open) = self.start.take() else { return Ok(None) };
        let (mut ask, was) = (None, open.page.list);
        if let Some(ask) = self.side_key(painter, start, &mut open, key)? {
            self.start = Some(open);
            return Ok(ask);
        }
        if key == TAB || open.keyed && matches!((key, Way::of(key)), (ENTER, _) | (_, Some(Way::Left | Way::Right))) {
            return self.foot_key(painter, start, open, key);
        }
        if open.keyed {
            open.glow(None, false)?;
        }
        if open.page.list == List::Blocks
            && let Some(way) = Way::of(key)
        {
            self.grid_step(painter, start, &mut open, way)?;
            self.start = Some(open);
            return Ok(None);
        }
        let to = match key {
            ESC => {
                if open.field.clear() {
                    self.write(&open)?;
                    self.fill(painter, start, &mut open, false)?;
                } else if std::mem::take(&mut open.all) {
                    self.doors(&mut open)?;
                    self.fill(painter, start, &mut open, false)?;
                } else {
                    ask = Some(Ask::Close);
                }
                None
            }
            ENTER => {
                ask = chosen(&open, start);
                open.hurry = ask.is_none() && start.looking() && !open.field.text().is_empty();
                None
            }
            _ => goes(&open.page.places, open.page.chosen, &open.room, key),
        };
        if let Some(to) = to {
            let page = &mut open.page;
            page.choose(Some(to))?;
            let (from, at) = (page.roll.to(), page.places[to].at);
            let first = page.places.iter().find(|p| p.can_be_chosen()).is_some_and(|p| p.at.y == at.y);
            page.roll.go(shows(at, from, &open.room, first))?;
            self.stock(painter, start, &mut open, from, true)?;
        }
        self.put_back(open, was)?;
        Ok(ask)
    }

    /// Tab, from anywhere; or, on a button of the foot, Enter for it or an arrow to its sides.
    fn foot_key(&mut self, painter: &Painter, start: &mut Start, mut open: Open, key: usize) -> Result<Option<Ask>> {
        let was = open.page.list;
        if key == ENTER {
            let Some(pick) = open.hot else { return self.put_back(open, was).map(|_| None) };
            self.start = Some(open);
            let ask = self.start_pick(painter, start, pick)?;
            // The foot may have others now: the light stays on the one that brought them.
            if let Some(open) = &mut self.start {
                open.glow(Some(pick), true)?;
            }
            return Ok(ask);
        }
        let back = Way::of(key) == Some(Way::Left) || key == TAB && shift();
        // (The shelf's dots are for the pointer: its arrows go to each of them.)
        let doors: Vec<Pick> = open.doors.iter().map(|d| d.1).filter(|pick| !matches!(pick, Pick::Grid(Touch::Look(_)))).collect();
        let at = doors.iter().position(|pick| open.keyed && Some(*pick) == open.hot);
        let to = tab(at, doors.len(), back);
        // (An arrow stays at the ends; Tab goes on to the list.)
        if to.is_some() || key == TAB {
            // One light at a time: it says what Enter is for.
            let best = open.page.places.iter().position(Place::can_be_chosen).filter(|_| to.is_none() && was == List::Found);
            open.page.choose(best)?;
            open.glow(to.map(|i| doors[i]), true)?;
            open.follow(side::TYPED);
        }
        self.start = Some(open);
        Ok(None)
    }

    /// The wheel turned.
    pub(super) fn own_wheel(&mut self, painter: &Painter, start: &mut Start, at: (f32, f32), notches: f32) -> Result<()> {
        if self.start.as_ref().is_some_and(|open| open.grid().is_some()) {
            return self.grid_wheel(painter, start, at, notches);
        }
        let Some(mut open) = self.start.take() else { return Ok(()) };
        let was = open.page.roll.to();
        open.page.roll.go((was - (notches * 3.0 * open.room.row).round()).min(open.page.long - open.room.high).max(0.0))?;
        self.stock(painter, start, &mut open, was, true)?;
        let at = open.near.take();
        self.start = Some(open);
        self.point_start(at)
    }

    /// The pointer moved.
    pub(super) fn own_point(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let Some(glass) = self.start_at() else { return Ok(()) };
        let Some(open) = &mut self.start else { return Ok(()) };
        if open.near == at {
            return Ok(()); // Windows says so too when only what is under it changed
        }
        open.near = at;
        if open.grid().is_some() {
            return self.point_grid(glass, at);
        }
        let pick = at.and_then(|(x, y)| open.pick(glass, x, y));
        open.side_point(glass, at, matches!(pick, Some(Pick::Thing(_))))?;
        if let Some(Pick::Thing(i)) = pick {
            open.page.choose(Some(i))?;
        }
        open.follow(side::RESTED);
        open.glow(pick.filter(|p| !matches!(p, Pick::Thing(_) | Pick::Do(_))), false)
    }

    /// A click on something of it.
    pub(super) fn own_pick(&mut self, painter: &Painter, start: &mut Start, pick: Pick) -> Result<Option<Ask>> {
        let Some(mut open) = self.start.take() else { return Ok(None) };
        let was = open.page.list;
        let ask = match pick {
            Pick::Thing(i) => {
                open.page.choose(Some(i))?;
                chosen(&open, start)
            }
            Pick::Do(what) => self.side_does(painter, &mut open, what)?,
            Pick::Account => Some(Ask::Account),
            Pick::Power(action) => Some(Ask::Power(action)),
            Pick::Ten(_) | Pick::Eight(_) | Pick::Seven(_) | Pick::Pad(_) | Pick::Grid(_) | Pick::In(_) | Pick::Name | Pick::Out => None,
            Pick::Leaving | Pick::All => {
                if pick == Pick::Leaving {
                    open.leaving = !open.leaving;
                } else {
                    // (From what was found, to all of them.)
                    open.all = open.field.clear() || !open.all;
                    self.write(&open)?;
                    self.fill(painter, start, &mut open, false)?;
                }
                self.doors(&mut open)?;
                self.sign_foot(&mut open, start)?;
                // The button there now is under the pointer without a move of it.
                let at = open.near.take();
                self.put_back(open, was)?;
                self.point_start(at)?;
                return Ok(None);
            }
        };
        self.start = Some(open);
        Ok(ask)
    }

    /// The place of the list `pick` is, or that of what Enter is for: what is there, and its box on the screen.
    pub(super) fn own_spot(&self, pick: Option<Pick>) -> Option<(Key, Shape)> {
        let glass = self.start_at()?;
        let open = self.start.as_ref()?;
        if let Some(grid) = open.grid() {
            let place = match pick {
                Some(Pick::Grid(Touch::Thing(kind, i))) => grid.thing((kind, i))?,
                Some(_) => return None,
                None => grid.picked().filter(|_| !open.keyed)?,
            };
            let (left, top) = (glass.x + (glass.w - open.room.wide) / 2.0, glass.y + open.top - grid.roll.to());
            return Some((place.key, Shape { x: left + place.at.x, y: top + place.at.y, ..place.at }));
        }
        let i = match pick {
            Some(Pick::Thing(i)) => i,
            // (Beside what is found: what is told of there.)
            Some(Pick::Do(_)) => open.page.chosen?,
            Some(_) => return None,
            None => open.page.chosen.filter(|_| !open.keyed)?,
        };
        let place = open.page.places.get(i)?;
        let (left, top) = (glass.x + (glass.w - open.room.wide) / 2.0, glass.y + open.top - open.page.roll.to());
        Some((place.key, Shape { x: left + place.at.x, y: top + place.at.y, ..place.at }))
    }

    /// Where its pins are, if they show.
    pub(super) fn own_lane(&self) -> Option<folder::Lane<'_>> {
        let (glass, open) = (self.start_at()?, self.start.as_ref()?);
        let (page, corner, size) = match (&open.grid, open.page.list) {
            (_, List::Row | List::All) => (&open.page, (open.edge, open.top), (open.room.wide, open.room.high)),
            (Some(grid), List::Blocks) if !grid.editing() => {
                let (page, at) = grid.page(blocks::Kind::Pins)?;
                (page, (open.edge + at.x, open.top - grid.roll.to() + at.y), (at.w, at.h))
            }
            _ => return None,
        };
        Some(folder::Lane { places: &page.places, things: &page.things, roll: &page.roll, corner: (glass.x + corner.0, glass.y + corner.1), size, aside: false })
    }

    /// Nothing of it is lit.
    pub(super) fn own_unlit(&mut self) -> Result<()> {
        let Some(open) = &mut self.start else { return Ok(()) };
        open.page.choose(None)?;
        open.grid.as_mut().map_or(Ok(()), Grid::unlit)
    }

    /// The light goes under the pin at that place, and is alone.
    pub(super) fn own_light(&mut self, i: usize) -> Result<()> {
        self.own_unlit()?;
        let Some(open) = &mut self.start else { return Ok(()) };
        match &mut open.grid {
            Some(grid) if open.page.list == List::Blocks => grid.pick(Some((blocks::Kind::Pins, i))),
            _ => open.page.choose(Some(i)),
        }
    }
}
