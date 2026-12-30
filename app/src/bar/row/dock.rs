//! The window switcher docked (`alt_tab_docked`): where on this bar its glass is born, where it rests and what makes
//! way for it. In Islands it comes from beside the bar, a little smaller; a flat bar's comes up from its edge
//! as its panels do. What is on the glass is the switcher's (`app/src/switch.rs`).
use crate::bar::*;

/// How the window switcher, and the Start menu, come and go: quick, for they are used all day long; and they go in less than they come.
pub const COMES: (f32, f32) = (0.92, 0.03);
pub const GOES: (f32, f32) = (1.0, 0.026);
/// How big it is when it is born.
const BORN: f32 = 0.86;

impl Bar {
    /// The switcher is on this monitor and came out of this bar.
    pub fn docked(&self) -> bool {
        self.docked
    }

    /// The most it can be wide and high, of `most`: from beside the bar to the other edge of the screen, with some air.
    pub fn dock_most(&self, most: (f32, f32)) -> (f32, f32) {
        let (along, high) = self.pair(most);
        self.pair((along, high.min(self.screen.lay(self.ground()).y - self.above() - self.px(AROUND))))
    }

    /// Where it rests with that size, its corners `r` (logical px).
    pub fn dock(&self, size: (f32, f32), r: f32) -> Shape {
        // (The pills' row is in the middle of the monitor, as all of a flat bar.)
        let row = self.ground();
        let (from, long) = self.run(row);
        let r = if self.flat() { self.curve(Kind::Board) } else { self.round(r) };
        Shape { r, ..self.beside(row, self.above(), from + long / 2.0, size, self.px(AROUND)) }
    }

    /// What it is born as and goes back to, with its place at `at`: a little smaller, its foot where it was. (Not the apps' pill, as it was
    /// at first: from so small, all of the time it had went in growing, and there was nothing to choose from until the end.)
    pub fn dock_from(&self, at: Shape) -> Shape {
        if self.flat() {
            return self.low(at, flat::UP);
        }
        let at = self.screen.lay(at);
        let (w, h) = ((at.w * BORN).round(), (at.h * BORN).round());
        self.screen.turn(Shape { x: at.x + ((at.w - w) / 2.0).round(), y: at.y + at.h - h, w, h, r: at.r })
    }

    /// Its glass, just born.
    pub fn dock_glass(&self, engine: &Engine, at: Shape, tint: Color) -> Result<Glass> {
        self.pane(engine, self.dock_from(at), tint, Kind::Board)
    }

    /// Windows Vista's, in the middle of the monitor or out of the bar: glass as around the pictures of windows.
    pub fn band_glass(&self, engine: &Engine, from: Shape) -> Result<Glass> {
        match &self.flat {
            Some(f) => f.dye().band(&f.ground, &self.screen, from),
            None => self.pane(engine, from, TINT, Kind::Note),
        }
    }

    /// What the bar leaves of its monitor, px: all of it while it is out of the way.
    pub fn leaves(&self) -> Shape {
        let deep = self.screen.deep();
        let h = if self.out() { deep } else { self.screen.lay(self.ground()).y.clamp(0.0, deep) };
        self.screen.turn(Shape { x: 0.0, y: 0.0, w: self.screen.long(), h, r: 0.0 })
    }

    /// Whatever is out of this bar goes back, for the switcher to come.
    pub fn make_way(&mut self, engine: &Engine, painter: &Painter) -> Result<()> {
        if self.peek.is_some() {
            self.peek(engine, painter, None, &[])?;
        }
        if self.open.is_some() || self.menu.is_some() { self.open(None) } else { Ok(()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (f32, f32) = (900.0, 500.0);

    /// Beside that row of a bar at the bottom, or at the top (`hangs`) of a monitor `wide` px across, as [`Bar::dock`] has it.
    fn stands(row: Shape, hangs: bool, gap: f32, size: (f32, f32), wide: f32, air: f32) -> Shape {
        let (edge, deep) = (if hangs { Edge::Top } else { Edge::Bottom }, 1440.0);
        let foot = edge.lay([row.x, row.y, row.w, row.h], deep)[1] - gap;
        standing::on_foot(edge, (wide, deep), foot, row.x + row.w / 2.0, size, air)
    }

    fn row(x: f32, y: f32, w: f32) -> Shape {
        Shape { x, y, w, h: 36.0, r: 0.0 }
    }

    #[test]
    fn over_a_bar_at_the_bottom_in_its_middle() {
        let at = stands(row(0.0, 1398.0, 2560.0), false, 10.0, SIZE, 2560.0, 8.0);
        assert_eq!((at.x, at.y, at.w, at.h), (830.0, 888.0, 900.0, 500.0));
    }

    #[test]
    fn under_a_bar_at_the_top() {
        let at = stands(row(0.0, 6.0, 2560.0), true, 10.0, SIZE, 2560.0, 8.0);
        assert_eq!((at.x, at.y), (830.0, 52.0));
    }

    /// Smaller, for what the search leaves: the side by the bar doesn't move.
    #[test]
    fn it_shrinks_towards_the_bar() {
        let foot = |h| {
            let at = stands(row(0.0, 1398.0, 2560.0), false, 10.0, (400.0, h), 2560.0, 8.0);
            at.y + at.h
        };
        assert_eq!(foot(500.0), foot(120.0));
    }

    #[test]
    fn it_stays_on_the_monitor() {
        let x = |from: f32, wide: f32| stands(row(from, 1398.0, 300.0), false, 10.0, SIZE, wide, 8.0).x;
        assert_eq!((x(0.0, 2560.0), x(2260.0, 2560.0)), (8.0, 2560.0 - 900.0 - 8.0));
        assert_eq!(x(0.0, 800.0), 8.0); // (one it doesn't fit in: its left is there to be seen)
    }
}
