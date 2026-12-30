//! The blocks are made, each with what it says, and made again when they are of another size or the menu is another.
use super::*;

impl Bar {
    /// A grid with those blocks, on that view, and nothing said in them yet.
    pub(in crate::bar::start) fn grid(&self, painter: &Painter, view: &View, laid: Laid) -> Result<Grid> {
        let light = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, Color { A: 22, ..WHITE })?.hidden()?;
        let roll = view.roll()?;
        roll.hold(light.visual())?;
        let (cells, most) = self.cells();
        let mut grid = Grid { most: most.max(laid.columns), laid, tiles: Vec::new(), edit: None, chosen: None, heard: None, light, lit: None, cells, apart: self.px(APART), round: self.round(CORNER), scale: self.screen.scale, roll };
        for block in grid.laid.blocks.clone() {
            self.add_tile(painter, &mut grid, block, false)?;
        }
        Ok(grid)
    }

    pub(super) fn add_tile(&self, painter: &Painter, grid: &mut Grid, block: Block, seen: bool) -> Result<()> {
        let at = grid.place(&block);
        let (frame, ground) = (Surface::new(painter, 1, 1)?, Plate::new(painter, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?);
        frame.visual().Children()?.InsertAtTop(ground.visual())?;
        frame.place(at.x, at.y)?;
        grid.roll.hold(frame.visual())?;
        if seen {
            frame.enter_after(60, 0.0, self.px(10.0))?;
        }
        let mut tile = Tile { kind: block.kind, at, inside: None, marks: None, ground, glow: None, frame };
        if grid.edit.is_some() {
            self.mark_tile(painter, grid, &mut tile)?;
        }
        grid.tiles.push(tile);
        grid.on_top()
    }

    /// The cross and the grip of a block come.
    pub(super) fn mark_tile(&self, painter: &Painter, grid: &Grid, tile: &mut Tile) -> Result<()> {
        let (px, soft) = (|v: f32| self.px(v), self.soft());
        let cross = Surface::new(painter, px(CROSS) as u32, px(CROSS) as u32)?;
        cross.paint(|dc| {
            // (As that of a tile of the quick settings.)
            fill(dc, Shape { x: 0.0, y: 0.0, w: px(CROSS), h: px(CROSS), r: px(CROSS / 2.0) * soft }, Color { A: 235, ..WHITE })?;
            let sign = self.quick.cross();
            let (w, h) = sign.measure("\u{E711}")?;
            sign.draw(dc, "\u{E711}", ((px(CROSS) - w) / 2.0).round(), ((px(CROSS) - h) / 2.0).round(), f32::MAX)
        })?;
        let (grip, side) = (Surface::new(painter, px(CROSS) as u32, px(CROSS) as u32)?, px(CROSS));
        grip.paint(|dc| {
            let tint = Color { A: 200, ..WHITE };
            if !self.flat() {
                return lumbak_compose::logo(dc, ROUNDS, (0.0, 0.0), px(24.0), tint);
            }
            let (thick, long, off) = (px(3.0), px(11.0), px(IN));
            fill(dc, Shape { x: side - off - long, y: side - off - thick, w: long, h: thick, r: 0.0 }, tint)?;
            fill(dc, Shape { x: side - off - thick, y: side - off - long, w: thick, h: long - thick, r: 0.0 }, tint)
        })?;
        cross.place(tile.at.w - px(CROSS) - (grid.apart * IN / APART).round(), (grid.apart * IN / APART).round())?;
        grip.place(tile.at.w - side, tile.at.h - side)?;
        for mark in [&cross, &grip] {
            tile.frame.visual().Children()?.InsertAtTop(mark.visual())?;
            mark.enter_after(80, 0.0, 0.0)?;
        }
        tile.marks = Some([cross, grip]);
        Ok(())
    }

    /// Every block has what it says, as big as it is now: made for those that have none or are of another size, which only comes
    /// when they are told. Asked at the end of each turn of the loop, and as the menu opens.
    pub(in crate::bar::start) fn furnish(&mut self, painter: &Painter, start: &mut Start, open: &mut Open) -> Result<()> {
        let Some(mut grid) = open.grid.take() else { return Ok(()) };
        let furnished = self.furnish_grid(painter, start, &mut grid);
        open.grid = Some(grid);
        furnished
    }

    fn furnish_grid(&mut self, painter: &Painter, start: &mut Start, grid: &mut Grid) -> Result<()> {
        let lacks = |grid: &Grid, tile: &Tile| tile.inside.as_ref().is_none_or(|i| i.size != grid.inner(tile).1);
        if !grid.tiles.iter().any(|t| lacks(grid, t)) {
            return Ok(());
        }
        if grid.tiles.iter().any(|t| lacks(grid, t) && matches!(t.kind, Kind::Used | Kind::Pins)) {
            // (How many of the most used there are goes with the block's size, and whether the pins are among them.)
            let (chosen, most) = self.gathered(Some(&grid.laid));
            let anew = start.gather(&start.buttons(), &chosen, most);
            grid.pages().for_each(|(_, page, ..)| start.follow(&mut page.things));
            if anew {
                self.fill_grid(painter, start, grid, false)?;
            }
        }
        for i in 0..grid.tiles.len() {
            if !lacks(grid, &grid.tiles[i]) {
                continue;
            }
            let (kind, (off, size)) = (grid.tiles[i].kind, grid.inner(&grid.tiles[i]));
            let view = View::new(painter, size.0.max(1.0), size.1.max(1.0))?;
            view.place(off.0, off.1)?;
            let (mut long, mut told) = (0.0, false);
            let has = match kind {
                Kind::Pins | Kind::Apps | Kind::Used | Kind::Places | Kind::Files => {
                    if matches!(kind, Kind::Places | Kind::Files) && grid.tiles[i].inside.is_none() {
                        start.near.recall(kind, start.tell[0]); // (it has just come, as the menu opened or later)
                    }
                    let columns = (size.0 / self.px(CELL.0)).floor().max(1.0);
                    let room = Room { wide: size.0, columns: columns as usize, cell: ((size.0 / columns).floor(), self.px(CELL.1)), row: self.px(ROW), label: self.px(LABEL), round: self.round(ROUND), high: size.1 };
                    let mut page = page(painter, &view, List::Blocks, &room)?;
                    (page.places, page.long) = listed(kind, &room, start);
                    (long, told) = (page.long, true);
                    self.stock_in(painter, start, &mut page, room.high, 0.0, false)?;
                    Has::List(page, room)
                }
                Kind::Mixer => {
                    grid.heard = None;
                    let (roll, sliders) = (view.roll()?, quick::Sliders::new(painter, size.0)?);
                    roll.hold(sliders.stand.visual())?;
                    arrive(sliders.stand.visual())?;
                    Has::Mix(roll, sliders)
                }
                Kind::Space | Kind::Devices => {
                    let (roll, rings) = (view.roll()?, rings::Gauges::new(painter, size.0)?);
                    roll.hold(rings.stand.visual())?;
                    arrive(rings.stand.visual())?;
                    Has::Rings(roll, rings)
                }
                Kind::Load | Kind::Ai => {
                    let (roll, lines) = (view.roll()?, widget::Lines::new(painter, size.0)?);
                    roll.hold(lines.stand.visual())?;
                    arrive(lines.stand.visual())?;
                    Has::Lines(roll, lines)
                }
                Kind::Date | Kind::Calendar | Kind::Playing | Kind::Timer | Kind::Notes | Kind::Week | Kind::Todo => {
                    let (roll, pieces) = (view.roll()?, home::Pieces::new(painter, self.screen.scale)?);
                    roll.hold(pieces.stand.visual())?;
                    arrive(pieces.stand.visual())?;
                    Has::Home(roll, pieces, Vec::new())
                }
            };
            let tile = &mut grid.tiles[i];
            tile.frame.visual().Children()?.InsertAbove(view.visual(), tile.ground.visual())?;
            let new = Inside { has, off, size, long, told, view };
            new.fades()?;
            if let Some(old) = tile.inside.replace(new) {
                leave(old.view.visual())?;
                self.bin(old);
                let new = tile.inside.as_ref().map(|i| i.view.visual());
                new.map_or(Ok(()), arrive)?;
            }
        }
        // (The one chosen may be in another place.)
        let chosen = grid.chosen.filter(|c| grid.thing(*c).is_some_and(|p| p.can_be_chosen()));
        grid.pick(chosen)
    }

    /// The pins, or the apps there are, are others: each list goes by them. `anew`: nothing in them is what it was.
    pub(in crate::bar::start) fn fill_grid(&mut self, painter: &Painter, start: &mut Start, grid: &mut Grid, anew: bool) -> Result<()> {
        grid.pick(None)?;
        for (kind, page, room, long) in grid.pages() {
            (page.places, page.long) = listed(kind, room, start);
            *long = page.long;
            if anew { self.start_leaves(std::mem::take(&mut page.things))? } else { self.start_settle(&page.places, &mut page.things)? }
            let was = page.roll.to();
            page.roll.go(was.min((page.long - room.high).max(0.0)))?;
            self.stock_in(painter, start, page, room.high, was, true)?;
        }
        grid.tiles.iter().filter_map(|tile| tile.inside.as_ref()).try_for_each(Inside::fades)
    }

    /// The menu is made again on the glass it is in, one through the other: with those blocks, or as it comes.
    pub(in crate::bar::start) fn regrid(&mut self, painter: &Painter, start: &mut Start, blocks: Option<Laid>) -> Result<()> {
        let Some(mut old) = self.start.take() else { return Ok(()) };
        // (An open folder's card is on what leaves.)
        start.shut();
        self.card_leaves();
        let pill = old.glass.is_none();
        let (glass, near) = (old.glass.take(), old.near.take());
        old.stand.visual().SetIsHitTestVisible(false)?;
        leave(old.stand.visual())?;
        if pill {
            // What the panel says gives them its place, or comes back; told again (`untold`), for it was not while they were there.
            if blocks.is_some() { leave(self.home.stand.visual())? } else { arrive(self.home.stand.visual())? }
            self.home.still()?;
            std::mem::take(&mut self.home.parts).into_iter().for_each(|part| self.bin(part));
            self.spots.clear();
            self.untold = blocks.is_none();
        }
        let (chosen, most) = self.gathered(blocks.as_deref());
        start.gather(&start.buttons(), &chosen, most);
        if pill && blocks.is_none() {
            self.make_room(start);
        }
        self.bin(old);
        let open = self.make(painter, start, glass, blocks)?;
        if let Some(glass) = &open.glass {
            glass.go(open.at)?;
        }
        if pill && open.grid.is_some() {
            self.home.size = (open.at.w, open.at.h);
        }
        self.lay_menu(open)?;
        self.point_start(near)
    }
}

/// What a block has to start: under its name, those of the menu as it comes.
fn listed(kind: Kind, room: &Room, start: &Start) -> (Vec<Place>, f32) {
    let ([pins, used], none) = (start.ahead(), || 0..0);
    let (words, (places, long)) = match kind {
        Kind::Pins => (Key::Pinned, room.home([pins, none()], 0)),
        Kind::Used => (Key::Used, room.home([none(), used], 0)),
        Kind::Places | Kind::Files => return near::listed(kind, room, &start.near),
        _ => (if start.stamp.is_some() { Key::All } else { Key::Reading }, room.home([none(), none()], start.index.apps().len())),
    };
    // (With nothing in it, it still says what it is.)
    if places.is_empty() { (vec![room.line(words, 0.0, room.label)], room.label) } else { (places, long) }
}
