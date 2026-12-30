//! What comes to the blocks: a click, a key, the wheel and the pointer.
use super::*;

impl Bar {
    /// A click on something of the blocks.
    pub(in crate::bar::start) fn grid_pick(&mut self, painter: &Painter, start: &mut Start, touch: Touch) -> Result<Option<Ask>> {
        // (The menu with its blocks so, in the columns it has now.)
        let so = |bar: &Self, make: &dyn Fn(&Laid) -> Option<Laid>| {
            let grid = bar.start.as_ref()?.grid.as_ref()?;
            let (mut menu, laid) = (grid.edit.as_ref()?.menu.clone(), make(&grid.laid)?);
            menu.arrange(laid);
            Some(menu)
        };
        match touch {
            Touch::Thing(kind, i) => {
                let Some(open) = &mut self.start else { return Ok(None) };
                open.grid.as_mut().map_or(Ok(()), |grid| grid.pick(Some((kind, i))))?;
                return Ok(chosen(open, start));
            }
            Touch::Edit | Touch::Done | Touch::Back => self.blocks_edit(painter, start, touch == Touch::Edit)?,
            Touch::Hold(_) | Touch::Corner(_) | Touch::Side(_) => {} // (held, not clicked)
            Touch::Undo => {
                let was = self.start.as_mut().and_then(|open| open.grid.as_mut()?.edit.as_mut()).and_then(|edit| {
                    edit.steps.truncate((edit.steps.len() - 1).max(1));
                    edit.steps.last().cloned()
                });
                self.arrange_blocks(painter, start, was)?;
            }
            Touch::Out(kind) => self.arrange_blocks(painter, start, so(self, &|laid| blocks::without(laid, kind)))?,
            Touch::Turn(_) | Touch::Look(_) => {
                let Some(edit) = self.edit().filter(|edit| !edit.all.is_empty()) else { return Ok(None) };
                let many = edit.all.len();
                let to = match touch {
                    Touch::Look(n) => n.min(many - 1),
                    _ => (edit.at + if touch == Touch::Turn(true) { 1 } else { many - 1 }) % many,
                };
                let to = edit.all[to];
                return self.grid_pick(painter, start, to);
            }
            Touch::Add(kind) => self.arrange_blocks(painter, start, so(self, &|laid| blocks::with(laid, kind)))?,
            Touch::Templates(on) => {
                let Some(mut open) = self.start.take() else { return Ok(None) };
                if let Some(edit) = open.grid.as_mut().and_then(|grid| grid.edit.as_mut()).filter(|edit| edit.templates != on) {
                    (edit.templates, edit.way) = (on, if on { 1.0 } else { -1.0 });
                }
                self.shelve(Some(painter), &mut open)?;
                self.reframe(&mut open, List::Blocks)?;
                self.lay_menu(open)?;
            }
            Touch::Page(n) => {
                let Some(mut open) = self.start.take() else { return Ok(None) };
                if let Some(edit) = open.grid.as_mut().and_then(|grid| grid.edit.as_mut()).filter(|edit| edit.page != n) {
                    edit.way = if n > edit.page { 1.0 } else { -1.0 };
                    edit.page = n;
                }
                self.shelve(Some(painter), &mut open)?;
                self.start = Some(open);
            }
            Touch::Mine => self.try_blocks(painter, start, Some(self.chosen.start_own.clone()).filter(|own| !own.is_empty()))?,
            // (How wide the menu is, is part of each.)
            Touch::Style(style) => {
                let edit = self.start.as_ref().and_then(|open| open.grid.as_ref()?.edit.as_ref());
                let new = edit.map(|edit| style.map_or_else(|| edit.first.clone(), Style::menu));
                self.try_blocks(painter, start, new)?;
            }
        }
        Ok(None)
    }

    /// The keys while the blocks are arranged: the arrows go from one to another, with Ctrl they move it and with Shift they size
    /// it; to the sides with both, it is the menu that is wider or narrower. Del takes it out, Ctrl+Z undoes, and Esc is done. Whether
    /// that key was for them.
    pub(in crate::bar::start) fn grid_key(&mut self, painter: &Painter, start: &mut Start, key: usize) -> Result<bool> {
        // (Not in a test: they would be the keys of whoever is at the PC.)
        let down = |key: i32| !cfg!(test) && unsafe { GetKeyState(key) } < 0;
        let Some(open) = self.start.as_mut().filter(|open| open.arranging()) else { return Ok(false) };
        let way = match key {
            0x1B => return self.blocks_edit(painter, start, false).map(|_| true),
            0x5A if down(0x11) => return self.grid_pick(painter, start, Touch::Undo).map(|_| true),
            0x25 | 0x27 if down(0x11) && down(0x10) => return self.widen_by(painter, start, key as i32 - 0x26).map(|_| true),
            // (On a word of the shelf or of the foot the arrows to the sides, and Enter, are its own.)
            _ if open.keyed && key != 0x26 && key != 0x28 && key != 0x2E => return Ok(false),
            0x25 => blocks::Way::Left,
            0x26 => blocks::Way::Up,
            0x27 => blocks::Way::Right,
            0x28 => blocks::Way::Down,
            0x2E => blocks::Way::Up, // (Del: no way at all)
            _ => return Ok(false),
        };
        open.glow(None, false)?;
        let Some(grid) = &mut open.grid else { return Ok(false) };
        let Some(focus) = grid.edit.as_ref().and_then(|e| e.focus) else {
            let first = grid.laid.first().map(|b| b.kind);
            return grid.focus(first).map(|_| true);
        };
        let new = match key {
            0x2E => blocks::without(&grid.laid, focus),
            _ if down(0x11 /* Ctrl */) => blocks::stepped(&grid.laid, focus, way),
            _ if down(0x10 /* Shift */) => blocks::grown(&grid.laid, focus, way),
            _ => {
                let to = blocks::toward(&grid.laid, focus, way).unwrap_or(focus);
                grid.focus(Some(to))?;
                None
            }
        };
        if key == 0x2E && new.is_some() {
            grid.focus(blocks::toward(&grid.laid, focus, blocks::Way::Up).or_else(|| blocks::toward(&grid.laid, focus, blocks::Way::Down)))?;
        }
        let new = new.zip(grid.edit.as_ref().map(|edit| edit.menu.clone())).map(|(laid, mut menu)| {
            menu.arrange(laid);
            menu
        });
        self.arrange_blocks(painter, start, new)?;
        if let Some(open) = &mut self.start {
            let (high, focus) = (open.room.high, open.grid.as_ref().and_then(|g| g.edit.as_ref()?.focus));
            if let Some(grid) = &open.grid {
                reveal(grid, focus.and_then(|kind| grid.laid.iter().find(|b| b.kind == kind)).map(|b| grid.place(b)), high)?;
            }
        }
        Ok(true)
    }

    /// An arrow, with nothing typed: what is chosen to start is the next that way, in its block or in another.
    pub(in crate::bar::start) fn grid_step(&mut self, painter: &Painter, start: &mut Start, open: &mut Open, way: Way) -> Result<()> {
        let high = open.room.high;
        let Some(grid) = &mut open.grid else { return Ok(()) };
        let all: Vec<(Kind, usize, Place)> = grid.laid.iter().filter_map(|b| Some((b.kind, grid.page(b.kind)?.0.places.len())))
            .flat_map(|(kind, n)| (0..n).map(move |i| (kind, i))).filter_map(|(kind, i)| Some((kind, i, grid.thing((kind, i))?))).filter(|p| p.2.can_be_chosen()).collect();
        let Some(to) = next(&all, grid.chosen, way) else { return Ok(()) };
        grid.pick(Some(to))?;
        for (_, page, room, _) in grid.pages().filter(|p| p.0 == to.0) {
            let (from, at) = (page.roll.to(), page.places[to.1].at);
            let first = page.places.iter().find(|p| p.can_be_chosen()).is_some_and(|p| p.at.y == at.y);
            page.roll.go(shows(at, from, room, first))?;
            self.stock_in(painter, start, page, room.high, from, true)?;
        }
        reveal(grid, grid.tiles.iter().find(|t| t.kind == to.0).map(|t| t.at), high)
    }

    /// The wheel, over the blocks: the one under it rolls if it is longer than it shows; or else all of them, if they are.
    pub(in crate::bar::start) fn grid_wheel(&mut self, painter: &Painter, start: &mut Start, at: (f32, f32), notches: f32) -> Result<()> {
        let Some(glass) = self.start_at() else { return Ok(()) };
        // (Over the shelf, what it has turns: a whole notch at a time.)
        let shelf = self.start.as_ref().map_or(f32::MAX, |open| glass.y + open.top + open.room.high);
        if let Some(edit) = self.edit().filter(|_| at.1 >= shelf) {
            edit.turned += notches;
            if edit.turned.abs() < 1.0 {
                return Ok(());
            }
            let on = std::mem::take(&mut edit.turned) < 0.0;
            let to = if edit.templates { Touch::Turn(on) } else { Touch::Page(if on { (edit.page + 1).min(edit.dots.as_ref().map_or(0, |dots| dots.0 - 1)) } else { edit.page.saturating_sub(1) }) };
            return self.grid_pick(painter, start, to).map(|_| ());
        }
        let Some(mut open) = self.start.take() else { return Ok(()) };
        let by = (notches * 3.0 * open.room.row).round();
        let ((left, top), high) = (open.corner(glass), open.room.high);
        if let Some(grid) = &mut open.grid {
            let (x, y) = (at.0 - left, at.1 - top + grid.roll.to());
            let editing = grid.edit.is_some();
            let over = grid.tiles.iter_mut().find(|t| t.at.has(x, y) && !editing).and_then(|t| t.inside.as_mut()).filter(|i| i.long > i.size.1);
            if let Some(inside) = over {
                let was = inside.roll().to();
                inside.roll().go((was - by).min(inside.long - inside.size.1).max(0.0))?;
                if let Has::List(page, room) = &mut inside.has {
                    self.stock_in(painter, start, page, room.high, was, true)?;
                }
            } else {
                let to = (grid.roll.to() - by).min(grid.high() - high).max(0.0);
                grid.roll.go(to)?;
            }
            grid.shine(None)?;
        }
        let near = open.near.take();
        self.start = Some(open);
        self.point_start(near)
    }

    /// The pointer is there: what is under it, of the menu with its blocks, is lit.
    pub(in crate::bar::start) fn point_grid(&mut self, glass: Shape, at: Option<(f32, f32)>) -> Result<()> {
        let Some(open) = &mut self.start else { return Ok(()) };
        let hit = at.and_then(|(x, y)| open.over(glass, x, y));
        let door = open.doors.iter().map(|d| d.1).find(|pick| hit == Some(Hit::Found(Some(*pick))));
        open.glow(door, false)?;
        open.side(if let Some(Hit::Found(Some(Pick::Grid(Touch::Side(right))))) = hit { Some(right) } else { None })?;
        open.grid.as_mut().map_or(Ok(()), |grid| grid.point(hit))
    }
}

/// The one an arrow goes to from there, of all that can be chosen in all the blocks: the next in its own, or else the nearest
/// that way in another.
fn next(all: &[(Kind, usize, Place)], from: Option<(Kind, usize)>, way: Way) -> Option<(Kind, usize)> {
    let named = |i: usize| (all[i].0, all[i].1);
    let Some(at) = from.and_then(|from| all.iter().position(|p| (p.0, p.1) == from)) else {
        return (way == Way::Down && !all.is_empty()).then(|| named(0));
    };
    let own: Vec<(usize, Place)> = all.iter().enumerate().filter(|(_, p)| p.0 == all[at].0).map(|(i, p)| (i, p.2)).collect();
    let places: Vec<Place> = own.iter().map(|p| p.1).collect();
    if let Some(to) = toward(&places, own.iter().position(|p| p.0 == at), way) {
        return Some(named(own[to].0));
    }
    let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
    let from = middle(all[at].2.at);
    let far = |s: Shape| {
        let (dx, dy) = (middle(s).0 - from.0, middle(s).1 - from.1);
        let (on, aside) = match way {
            Way::Left => (-dx, dy),
            Way::Right => (dx, dy),
            Way::Up => (-dy, dx),
            Way::Down => (dy, dx),
        };
        (on > 0.0).then_some((on + 2.0 * aside.abs()) as i32)
    };
    let others = all.iter().enumerate().filter(|(_, p)| p.0 != all[at].0);
    others.filter_map(|(i, p)| Some((far(p.2.at)?, i))).min().map(|(_, i)| named(i))
}

/// The grid rolls as little as it must for all of `at` to show.
fn reveal(grid: &Grid, at: Option<Shape>, high: f32) -> Result<()> {
    let Some(at) = at else { return Ok(()) };
    grid.roll.go(grid.roll.to().clamp((at.y + at.h - high).max(0.0), at.y.max(at.y + at.h - high)))
}
