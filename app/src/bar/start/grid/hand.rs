//! A block, its corner or a side of the menu in the hand.
use super::*;

impl Bar {
    /// The button went down on a block, on its corner, or on a side of the menu: it is in the hand. Whether it is.
    pub(in crate::bar) fn take_block(&mut self, touch: Touch, (x, y): (f32, f32)) -> Result<bool> {
        let Some(glass) = self.start_at() else { return Ok(false) };
        let Some(open) = &mut self.start else { return Ok(false) };
        let (left, top) = open.corner(glass);
        let Some(grid) = &mut open.grid else { return Ok(false) };
        if let (Touch::Side(right), Some(edit)) = (touch, grid.edit.as_mut()) {
            edit.side = Some(Side { right, off: if right { glass.x + glass.w - x } else { glass.x - x }, wide: None });
            return Ok(true);
        }
        let (Touch::Hold(kind) | Touch::Corner(kind)) = touch else { return Ok(false) };
        let (Some(i), Some(edit)) = (grid.tiles.iter().position(|t| t.kind == kind), grid.edit.as_mut()) else { return Ok(false) };
        let (corner, tile) = (matches!(touch, Touch::Corner(_)), &grid.tiles[i]);
        let (x, y) = (x - left, y - top + grid.roll.to());
        let off = if corner { (tile.at.x + tile.at.w - x, tile.at.y + tile.at.h - y) } else { (x - tile.at.x, y - tile.at.y) };
        edit.hand = Some(Hand { kind, corner, from: (x, y), off, moves: false, was: grid.laid.clone() });
        Ok(true)
    }

    /// A side of the menu goes along with the pointer: the menu is as wide as that at once, and has the columns that fit.
    fn drag_side(&mut self, x: f32) -> Result<bool> {
        let Some(mut open) = self.start.take_if(|open| open.grid.as_ref().is_some_and(|g| g.edit.as_ref().is_some_and(|e| e.side.is_some()))) else { return Ok(false) };
        let high = open.room.high;
        if let Some(grid) = &mut open.grid
            && let Some(edit) = &mut grid.edit
            && let Some(side) = &mut edit.side
        {
            let wide = self.wide_to(side.right, x + side.off, (grid.most, high));
            side.wide = Some(wide);
            let columns = (((wide + grid.apart + self.px(GIVES)) / grid.cells.0) as i32).clamp(blocks::LEAST, grid.most);
            if columns != grid.laid.columns {
                edit.menu.columns = columns;
                grid.laid = edit.menu.at(columns);
                grid.settle(None)?;
                self.shelve(None, &mut open)?;
            }
        }
        self.reframe(&mut open, List::Blocks)?;
        self.lay_menu(open)?;
        Ok(true)
    }

    /// The pointer is there, with a block in the hand: it goes along, or is as large as that; and the rest make room for where it
    /// would go. Whether there is one.
    // ponytail: at the end of a grid that doesn't fit, it doesn't roll by itself: the wheel does. A timer if that is missed.
    pub(in crate::bar) fn drag_block(&mut self, (x, y): (f32, f32)) -> Result<bool> {
        if self.drag_side(x)? {
            return Ok(true);
        }
        let (Some(glass), far) = (self.start_at(), self.px(lumbak_core::order::TRAVEL)) else { return Ok(false) };
        let Some(open) = &mut self.start else { return Ok(false) };
        let ((left, top), room) = (open.corner(glass), (open.room.wide, open.room.high));
        let Some(grid) = &mut open.grid else { return Ok(false) };
        let (cells, apart, down) = (grid.cells, grid.apart, grid.roll.to());
        let Some(hand) = grid.edit.as_mut().and_then(|e| e.hand.as_mut()) else { return Ok(false) };
        let (x, y) = (x - left, y - top + down);
        let (kind, begins) = (hand.kind, !hand.moves);
        if begins && (x - hand.from.0).hypot(y - hand.from.1) < far {
            return Ok(true);
        }
        hand.moves = true;
        let Some(tile) = grid.tiles.iter().find(|t| t.kind == kind) else { return Ok(false) };
        let cell = |v: f32, one: f32| (v / one).round() as i32;
        let new = if hand.corner {
            blocks::sized(&hand.was, kind, (cell(x + hand.off.0 - tile.at.x + apart, cells.0), cell(y + hand.off.1 - tile.at.y + apart, cells.1)))
        } else {
            // (It stays where it can be seen.)
            let to = ((x - hand.off.0).clamp(0.0, (room.0 - tile.at.w).max(0.0)), (y - hand.off.1).clamp(down, (down + room.1 - apart * 5.0).max(down)));
            tile.frame.put(to.0, to.1)?;
            blocks::moved(&hand.was, kind, (cell(to.0, cells.0), cell(to.1, cells.1)))
        };
        let corner = hand.corner;
        if begins {
            // It goes over the rest.
            let all = grid.roll.visual().Children()?;
            all.Remove(tile.frame.visual())?;
            all.InsertAtTop(tile.frame.visual())?;
            grid.on_top()?;
            grid.focus(None)?;
        }
        let changes = new.as_ref().is_some_and(|new| *new != grid.laid);
        if let Some(new) = new {
            grid.laid = new;
        }
        if changes || begins {
            let at = grid.laid.iter().find(|b| b.kind == kind).map(|b| grid.place(b));
            if let (Some(at), Some(edit), false) = (at, &grid.edit, corner) {
                if begins {
                    edit.ghost.put(at)?;
                    edit.ghost.fade(1.0)?;
                } else {
                    edit.ghost.go(at)?;
                }
            }
            grid.settle(None)?;
        }
        Ok(true)
    }

    /// The button came up: the block in the hand goes to its place, or the menu closes in on its columns, and it is kept. Whether
    /// there was one.
    pub(in crate::bar) fn drop_block(&mut self) -> Result<bool> {
        let Some(mut open) = self.start.take_if(|open| open.grid.as_ref().and_then(|g| g.edit.as_ref()).is_some_and(|e| e.hand.is_some() || e.side.is_some())) else { return Ok(false) };
        if let Some(edit) = open.grid.as_mut().and_then(|grid| grid.edit.as_mut()) {
            edit.side = None;
        }
        if let Some(grid) = &mut open.grid
            && let Some(hand) = grid.edit.as_mut().and_then(|e| e.hand.take())
        {
            if let Some(edit) = &grid.edit {
                edit.ghost.fade(0.0)?;
            }
            grid.settle(hand.moves.then_some(hand.kind))?;
            grid.focus(Some(hand.kind))?;
        }
        self.keep_blocks(&mut open);
        self.reframe(&mut open, List::Blocks)?;
        self.lay_menu(open)?;
        Ok(true)
    }
}
