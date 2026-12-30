//! The blocks are arranged: the pencil, each step of it, and what is kept.
use super::*;

impl Bar {
    /// The pencil: the blocks can be arranged, or are as they are to be.
    pub fn blocks_edit(&mut self, painter: &Painter, start: &mut Start, on: bool) -> Result<()> {
        if on == self.arranging_blocks() || self.start.is_none() {
            return Ok(());
        }
        if !on {
            let Some(mut open) = self.start.take() else { return Ok(()) };
            let Some(edit) = open.grid.as_mut().and_then(|grid| grid.edit.take()) else { return self.lay_menu(open) };
            for tile in open.grid.iter_mut().flat_map(|grid| &mut grid.tiles) {
                for mark in tile.marks.take().into_iter().flatten() {
                    mark.leave()?;
                    self.bin(mark);
                }
            }
            edit.ring.fade(0.0)?;
            edit.ghost.fade(0.0)?;
            edit.grips.iter().try_for_each(|grip| grip.plate.show(0.0, 160))?;
            let shelf = edit.tabs.iter().map(|one| &one.0).chain(edit.dots.iter().map(|one| &one.1)).chain(&edit.none).chain(edit.cells.iter().map(|one| &one.1));
            for piece in edit.shows.card().into_iter().chain(shelf) {
                piece.surface.exit(0.0, self.px(8.0))?;
            }
            edit.head.surface.exit(-self.px(12.0), 0.0)?;
            edit.undo.iter().try_for_each(|piece| piece.surface.exit(self.px(12.0), 0.0))?;
            open.search(true)?;
            edit.hint.iter().try_for_each(|(_, piece)| piece.surface.leave())?;
            aside(false);
            open.doors.retain(|d| !on_shelf(d.1));
            let as_it_comes = edit.menu == edit.first;
            self.bin(edit);
            if as_it_comes {
                self.start = Some(open);
                return self.regrid(painter, start, None);
            }
            self.doors(&mut open)?;
            let list = open.page.list;
            self.reframe(&mut open, list)?;
            self.sign_foot(&mut open, start)?;
            return self.lay_menu(open);
        }
        self.plain = false;
        let first = self.first_blocks(start);
        let menu = if self.blocks().is_some() { self.chosen.start_blocks.clone() } else { first.clone() };
        if self.start.as_ref().is_some_and(|open| open.grid.is_none()) {
            self.regrid(painter, start, Some(self.fits(&menu)))?;
        }
        let Some(mut open) = self.start.take() else { return Ok(()) };
        // (From what was found, or from all the apps, to the blocks.)
        if open.field.clear() | std::mem::take(&mut open.all) {
            self.write(&open)?;
            self.fill(painter, start, &mut open, false)?;
        }
        if let Some(mut grid) = open.grid.take() {
            let nowhere = Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: grid.round };
            let (ring, ghost) = (Plate::new(painter, nowhere, Color { A: 0, ..WHITE })?.hidden()?, Plate::new(painter, nowhere, Color { A: 28, ..WHITE })?.hidden()?);
            ring.edge(self.px(2.0), self.accent(false))?;
            grid.roll.hold(ring.visual())?;
            grid.roll.visual().Children()?.InsertAtBottom(ghost.visual())?;
            grid.pick(None)?;
            for i in 0..grid.tiles.len() {
                let mut tile = grid.tiles.swap_remove(i);
                self.mark_tile(painter, &grid, &mut tile)?;
                grid.tiles.push(tile);
                let last = grid.tiles.len() - 1;
                grid.tiles.swap(i, last);
            }
            let grip = || -> Result<Grip> {
                let plate = Plate::new(painter, nowhere, WHITE)?.hidden()?;
                let piece = open.stand.piece(1, 1)?;
                piece.surface.visual().Children()?.InsertAtTop(plate.visual())?;
                Ok(Grip { piece, plate, shows: false, hot: false })
            };
            let grips = [grip()?, grip()?];
            for (grip, (side, x)) in grips.iter().zip([(0.0, open.edge / 2.0), (open.at.w, -open.edge / 2.0)]) {
                grip.piece.put(side, 0.0)?;
                grip.plate.put(grip.around((x, open.top + (open.room.high / 2.0).round() - open.at.h), grid.scale))?;
            }
            open.search(false)?;
            let head = open.stand.piece(self.px(260.0) as u32, self.px(FIELD) as u32)?;
            head.surface.paint(|dc| {
                let (mut x, high) = (0.0, self.px(FIELD));
                for (pen, what, wide) in [(&self.glyph, "\u{E72B}", self.px(FIELD)), (&self.glyph, "\u{E70F}", self.px(34.0)), (&self.title, crate::say("Edit the menu", "Editar el menú"), f32::MAX)] {
                    let (w, h) = pen.measure(what)?;
                    pen.draw(dc, what, x + if wide < f32::MAX { ((wide - w) / 2.0).round() } else { self.px(4.0) }, ((high - h) / 2.0).round(), f32::MAX)?;
                    x += wide;
                }
                Ok(())
            })?;
            head.put(open.edge, open.at.h - open.edge)?;
            head.surface.enter_after(60, -self.px(12.0), 0.0)?;
            // (What was done the last time can be undone still.)
            let steps = Some(std::mem::take(&mut self.steps)).filter(|steps| steps.last() == Some(&menu)).unwrap_or_else(|| vec![menu.clone()]);
            grid.edit = Some(Edit { steps, menu, first, focus: None, ring, ghost, hand: None, side: None, grips, head, tabs: None, cells: Vec::new(), none: None, page: 0, dots: None, way: 0.0, undo: None, shows: Carousel::default(), all: Vec::new(), at: 0, painted: None, turned: 0.0, tried: false, hint: None, shelf: 0.0, templates: false });
            open.grid = Some(grid);
        }
        self.sign_foot(&mut open, start)?;
        self.doors(&mut open)?;
        self.shelve(Some(painter), &mut open)?;
        self.reframe(&mut open, List::Blocks)?;
        self.lay_menu(open)
    }

    /// The menu as it comes, in blocks.
    fn first_blocks(&self, start: &Start) -> Menu {
        let lines = if self.chosen.start_pins { start.pinned.div_ceil(COLUMNS) } else { 0 };
        Menu::of(blocks::first(self.start_in_pill(), lines, self.chosen.start_used), blocks::COLUMNS)
    }

    /// The menu is that one: what is new in it comes, what isn't there any more goes, and the rest goes to its place. It is kept.
    pub(super) fn arrange_blocks(&mut self, painter: &Painter, start: &mut Start, new: Option<Menu>) -> Result<()> {
        let Some(new) = new else { return Ok(()) };
        let Some(mut open) = self.start.take_if(|open| open.arranging()) else { return Ok(()) };
        if let Some(grid) = &mut open.grid {
            grid.laid = new.at(new.columns.min(grid.most));
            if let Some(edit) = &mut grid.edit {
                edit.menu = new;
            }
            for i in (0..grid.tiles.len()).rev() {
                if grid.laid.iter().all(|b| b.kind != grid.tiles[i].kind) {
                    let tile = grid.tiles.remove(i);
                    tile.frame.exit(0.0, self.px(8.0))?;
                    self.bin(tile);
                }
            }
            grid.settle(None)?;
            for block in grid.laid.blocks.clone() {
                if !grid.has(block.kind) {
                    self.add_tile(painter, grid, block, true)?;
                }
            }
        }
        self.keep_blocks(&mut open);
        self.shelve(Some(painter), &mut open)?;
        self.reframe(&mut open, List::Blocks)?;
        self.furnish(painter, start, &mut open)?;
        let near = open.near.take();
        self.lay_menu(open)?;
        self.point_start(near)
    }

    /// What there is now is the user's, for whoever writes it down ([`Bar::arranged`]).
    pub(super) fn keep_blocks(&mut self, open: &mut Open) {
        let Some(grid) = &mut open.grid else { return };
        let Some(edit) = &mut grid.edit else { return };
        if grid.laid != edit.menu.at(grid.laid.columns) {
            edit.menu.arrange(grid.laid.clone());
        }
        edit.tried = false;
        if edit.steps.last() != Some(&edit.menu) {
            edit.steps.push(edit.menu.clone());
        }
        self.steps = edit.steps.clone();
        let new = if edit.menu == edit.first { Menu::default() } else { edit.menu.clone() };
        if new != self.chosen.start_blocks {
            self.chosen.arrange(new);
            self.kept = true;
        }
    }

    /// The arrangement the user has just made, if there is one that nobody has written down.
    pub fn arranged(&mut self) -> Option<Menu> {
        std::mem::take(&mut self.kept).then(|| self.chosen.start_blocks.clone())
    }

    pub(super) fn edit(&mut self) -> Option<&mut Edit> {
        self.start.as_mut()?.grid.as_mut()?.edit.as_mut()
    }

    /// The menu is that arrangement, to see how it looks: the last one that was tried so is as if it had not been.
    pub(super) fn try_blocks(&mut self, painter: &Painter, start: &mut Start, new: Option<Menu>) -> Result<()> {
        let Some(edit) = self.edit() else { return Ok(()) };
        if edit.tried && edit.steps.len() > 1 {
            edit.steps.pop();
        }
        let had = edit.steps.len();
        self.arrange_blocks(painter, start, new)?;
        if let Some(edit) = self.edit() {
            edit.tried = edit.steps.len() > had;
        }
        Ok(())
    }

    /// The menu has so many columns more, or less, as far as it can.
    pub(in crate::bar::start) fn widen_by(&mut self, painter: &Painter, start: &mut Start, by: i32) -> Result<()> {
        let Some(Grid { edit: Some(edit), laid, most, .. }) = self.start.as_ref().and_then(|open| open.grid.as_ref()) else { return Ok(()) };
        let (mut new, columns) = (edit.menu.clone(), (laid.columns + by).clamp(blocks::LEAST, *most));
        if columns == laid.columns {
            return Ok(());
        }
        new.columns = columns;
        self.arrange_blocks(painter, start, Some(new))
    }
}
