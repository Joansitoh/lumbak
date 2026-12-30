//! How big a menu with blocks is, and where: the columns there is room for, its sides, and the glass that takes that size.
use super::*;

impl Bar {
    /// The blocks the user arranged, if the menu shows them: not Windows' looks, nor the pill's panel opened to see the day.
    pub(in crate::bar::start) fn blocks(&self) -> Option<Laid> {
        let plain = self.plain && self.start_in_pill();
        (!self.chosen.start_blocks.is_empty() && !plain && !self.ten_look()).then(|| self.fits(&self.chosen.start_blocks))
    }

    /// That menu with the columns there is room for, if it is not for all it has.
    pub(super) fn fits(&self, menu: &Menu) -> Laid {
        let most = self.start.as_ref().and_then(|open| open.grid.as_ref()).map_or_else(|| self.cells().1, |grid| grid.most);
        menu.at(menu.columns.min(most))
    }

    /// Whether the pill's panel shows them in the place of what it says, open or about to be.
    pub(in crate::bar) fn in_blocks(&self) -> bool {
        self.start_in_pill() && self.start.as_ref().map_or_else(|| self.blocks().is_some(), |open| open.grid.is_some())
    }

    /// Whether that block is on the screen.
    pub(in crate::bar) fn has_block(&self, kind: Kind) -> bool {
        self.start.as_ref().and_then(|open| open.grid.as_ref()).is_some_and(|grid| grid.has(kind))
    }

    /// Whether the blocks are being arranged.
    pub(in crate::bar::start) fn arranging_blocks(&self) -> bool {
        self.start.as_ref().is_some_and(Open::arranging)
    }

    /// What the menu gathers its apps by, with those blocks or as it comes: the settings, and how many of the most used go.
    pub(in crate::bar::start) fn gathered(&self, blocks: Option<&[Block]>) -> (Settings, usize) {
        let mut chosen = self.chosen.clone();
        let Some(blocks) = blocks else { return (chosen, if self.start_in_pill() { FEW } else { COLUMNS }) };
        let used = blocks.iter().find(|b| b.kind == Kind::Used);
        (chosen.start_pins, chosen.start_used) = (blocks.iter().any(|b| b.kind == Kind::Pins), used.is_some());
        let most = used.map_or(0, |b| {
            let at = placed(b, CELLS, APART, 0.0);
            let fits = |room: f32, one: f32| (room / one).floor().max(1.0) as usize;
            let (x, y) = air(Kind::Used);
            fits(at.w - 2.0 * x, CELL.0) * fits(at.h - 2.0 * y - LABEL, CELL.1)
        });
        (chosen, most)
    }

    /// How big the grid's cells are, for the columns it comes with to go across this screen; and how many it has room for.
    pub(in crate::bar::start) fn cells(&self) -> ((f32, f32), i32) {
        let pill = self.start_in_pill();
        let edge = if pill { self.home_wide().1 } else { self.px(EDGE) };
        let bar = if self.stands() { self.floor().min(self.px(80.0)).max(0.0) } else { 0.0 };
        let room = self.screen.size().0 - 2.0 * (edge + self.px(AIR)) - bar + self.px(APART);
        let wide = self.px(CELLS.0).min((room / blocks::COLUMNS as f32).floor()).max(1.0);
        // (The pill is in a row with the rest, which stay on the screen; unless it goes to the middle, over them.)
        let beside = if pill && self.is_row() && !self.centred() { self.beside_pill() } else { 0.0 };
        ((wide, self.px(CELLS.1)), (((room - beside) / wide) as i32).clamp(blocks::COLUMNS, blocks::MOST))
    }

    /// How much of the row the rest takes, all of it closed, with the air between one and another.
    fn beside_pill(&self) -> f32 {
        let widgets = Widget::ALL.iter().filter(|(widget, _)| self.has(widget.part())).map(|(widget, _)| self.widget_wide(*widget) + 2.0 * self.ends());
        let apps = self.px(self.first()) + self.step() * self.shown.len() as f32 + self.px(self.last());
        let clock = if self.joined() { None } else { Some(self.clock_long()) };
        widgets.chain([apps, self.status_long()]).chain(clock).map(|w| w + self.gap()).sum()
    }

    /// How wide so many columns are.
    pub(super) fn wide(&self, columns: i32) -> f32 {
        self.cells().0.0 * columns as f32 - self.px(APART)
    }

    /// Where the glass of a menu that goes there is: there, or in the pill's place in its row.
    fn on_screen(&mut self, at: Shape) -> Shape {
        if !self.start_in_pill() {
            return at;
        }
        let was = std::mem::replace(&mut self.home.size, (at.w, at.h));
        let at = self.panel_at(Panel::Home);
        self.home.size = was;
        at
    }

    /// Which sides of the menu go out as it has more columns: the left, and the right.
    fn sides(&mut self, columns: i32, most: i32, high: f32) -> [bool; 2] {
        let mut at = |columns| {
            let at = self.grid_frame(columns, high, 0.0, List::Blocks, None).at;
            self.on_screen(at)
        };
        let (one, other) = (at(columns), at(if columns < most { columns + 1 } else { columns - 1 }));
        [one.x - other.x, one.x + one.w - other.x - other.w].map(|by| by.abs() > 1.0)
    }

    /// How wide what is in the menu is with that side of it there, or as near as it can be.
    pub(super) fn wide_to(&mut self, right: bool, x: f32, (most, high): (i32, f32)) -> f32 {
        let (mut least, mut wide) = (self.wide(blocks::LEAST), self.wide(most));
        // (It is not said how a menu goes about its place at the ends of the screen, or in a row: it is looked for.)
        while wide - least > 1.0 {
            let half = ((least + wide) / 2.0).floor();
            let at = self.grid_frame(most, high, 0.0, List::Blocks, Some(half)).at;
            let at = self.on_screen(at);
            if if right { at.x + at.w >= x } else { at.x <= x } { wide = half } else { least = half }
        }
        wide
    }

    /// Where the menu goes with a grid of so many columns and so high, a shelf that takes so much, and that list in it. As
    /// [`start_frame`](Self::start_frame), which is for the menu as it comes. `held`: what is in it is that wide, with a side in the
    /// hand.
    fn grid_frame(&self, columns: i32, high: f32, shelf: f32, list: List, held: Option<f32>) -> Frame {
        let own = !self.start_in_pill();
        let (Frame { edge, top, room, .. }, wide, air) = (self.start_frame(), self.wide(columns), self.px(AIR));
        let foot = if own || self.centred() { self.floor() } else { let pill = self.screen.lay(self.panel_at(Panel::Home)); pill.y + pill.h - self.sunk() };
        let under = air + shelf + self.px(FOOT);
        let most = (if self.stands() { self.screen.size().1 - air } else { foot } - air - top - under).max(2.0 * room.row);
        let shows = match list {
            List::Blocks => high.max(2.0 * room.row).min(most),
            _ => room.high.min(most),
        };
        // (As many pins across as the menu as it comes has, in the columns it comes with.)
        let across = columns as usize * COLUMNS / blocks::COLUMNS as usize;
        let room = Room { wide, columns: across, cell: ((wide / across as f32).floor(), room.cell.1), high: shows.floor(), ..room };
        let tile = self.run(self.start_tile());
        let middle = if self.chosen.start_place == StartPlace::Middle { self.screen.long() / 2.0 } else { tile.0 + tile.1 / 2.0 };
        let size = (held.unwrap_or(wide) + 2.0 * edge, top + room.high + under);
        Frame { edge, top, room, at: Shape { r: self.round(28.0), ..self.on_foot(foot, middle, size, air) } }
    }

    /// The frame of a menu that opens with those blocks.
    pub(in crate::bar::start) fn frame_of(&self, laid: &Laid) -> Frame {
        self.grid_frame(laid.columns, blocks::rows(laid) as f32 * self.px(CELLS.1) - self.px(APART), 0.0, List::Blocks, None)
    }

    /// The glass takes the size of what the menu shows now, with `list` in it. (In the pill, whoever lays the bar moves it.)
    pub(in crate::bar::start) fn reframe(&mut self, open: &mut Open, list: List) -> Result<()> {
        let Some(grid) = &mut open.grid else { return Ok(()) };
        let (columns, most, held) = (grid.laid.columns, grid.most, grid.held());
        let frame = self.grid_frame(columns, grid.high(), grid.shelf(), list, held);
        if let Some(edit) = grid.edit.as_mut().filter(|_| held.is_none()) {
            let shows = self.sides(columns, most, frame.room.high);
            edit.grips.iter_mut().zip(shows).for_each(|(grip, shows)| grip.shows = shows);
        }
        let grid = &*grid;
        if frame.room.high != open.room.high {
            open.view.cut((open.full - frame.room.high).max(0.0), CUT)?;
        }
        let most = (grid.high() - frame.room.high).max(0.0);
        if list == List::Blocks && grid.roll.to() > most {
            grid.roll.go(most)?;
        }
        open.room = frame.room;
        if list == List::Blocks {
            open.view.fades(&grid.roll, grid.high(), frame.room.high, self.px(super::start::SOFT))?;
        }
        let line = (frame.room.wide - self.px(NAME) - self.px(PAD)) as u32;
        if held.is_none() && open.line.surface.size().0 != line {
            open.line.surface.resize(line, self.px(FIELD) as u32)?;
            self.write(open)?;
        }
        if frame.at != std::mem::replace(&mut open.at, frame.at) || open.arranging() {
            let size = (frame.at.w, frame.at.h);
            let Some(glass) = &open.glass else {
                self.home.size = size;
                return Ok(());
            };
            if held.is_some() { glass.follow(frame.at)? } else { glass.go(frame.at)? }
            let swing = glass.swing();
            self.ride(open, size, swing)?;
        }
        Ok(())
    }

    /// The menu is back in its place, of the size it was told, and the bar goes with it.
    pub(super) fn lay_menu(&mut self, open: Open) -> Result<()> {
        let pill = open.glass.is_none();
        self.start = Some(open);
        self.lay()?;
        if pill { self.start_rides() } else { Ok(()) }
    }
}
