//! Windows 8.1's pane at the right edge, what of it can be decided without Windows: the six tiles at its foot, what each
//! does, and where they and what stands over one go (docs/WINDOWS81.md, section 3).
use crate::quick::{Place, State, Tile};

/// One of the six.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum One {
    Network,
    Volume,
    Bright,
    Notes,
    Power,
    Keyboard,
}

/// What a click on one does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// Shows something over it, or puts it away: a slider, or choices.
    Over,
    /// What that quick tile does: it switches.
    As(Tile),
    /// Opens something of Windows', by its address.
    Open(&'static str),
}

impl One {
    /// As 8.1 has them: three a row.
    pub const ALL: [One; 6] = [One::Network, One::Volume, One::Bright, One::Notes, One::Power, One::Keyboard];

    /// Nothing, if the PC has no such thing. `screen`: there is one that can be told how bright to be.
    pub fn does(self, has: &State, screen: bool) -> Option<Does> {
        match self {
            One::Network => Tile::Network.page().map(Does::Open),
            One::Volume => has.has(Tile::Sound).then_some(Does::Over),
            One::Bright => screen.then_some(Does::Over),
            One::Notes => Some(Does::As(Tile::Quiet)),
            One::Power => Some(Does::Over),
            One::Keyboard => Some(Does::Open("ms-settings:regionlanguage")),
        }
    }
}

const COLUMNS: usize = 3;

/// The pane's foot in px: its width, the room at its sides, a tile's height, between two, and what is over them and under.
#[derive(Clone, Copy, Debug)]
pub struct Foot {
    pub wide: f32,
    pub side: f32,
    pub tile: f32,
    pub gap: f32,
    pub over: f32,
    pub under: f32,
}

impl Foot {
    pub fn high(&self) -> f32 {
        let rows = One::ALL.len().div_ceil(COLUMNS) as f32;
        self.over + rows * (self.tile + self.gap) - self.gap + self.under
    }

    /// Where the tile of that place is, from the foot's top. All the columns together are as wide as there is room for.
    pub fn cell(&self, n: usize) -> Place {
        let from = |column: usize| ((self.wide - 2.0 * self.side + self.gap) / COLUMNS as f32 * column as f32).round();
        let (row, column) = (n / COLUMNS, n % COLUMNS);
        Place { x: self.side + from(column), y: self.over + (self.tile + self.gap) * row as f32, w: from(column + 1) - from(column) - self.gap, h: self.tile }
    }

    /// Where something of that size stands over that tile: on its middle, and never past the sides.
    pub fn over(&self, n: usize, (w, h): (f32, f32)) -> Place {
        let cell = self.cell(n);
        let x = (cell.x + (cell.w - w) / 2.0).round().clamp(self.side, (self.wide - self.side - w).max(self.side));
        Place { x, y: cell.y - self.gap - h, w, h }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOOT: Foot = Foot { wide: 345.0, side: 16.0, tile: 88.0, gap: 2.0, over: 12.0, under: 48.0 };

    #[test]
    fn the_six_fill_two_rows_from_side_to_side() {
        assert_eq!((FOOT.cell(0).x, FOOT.cell(2).x + FOOT.cell(2).w), (16.0, 329.0));
        assert_eq!((FOOT.cell(3).y, FOOT.high()), (102.0, 238.0));
    }

    #[test]
    fn what_stands_over_a_tile_is_on_it_and_within_the_sides() {
        assert_eq!(FOOT.over(1, (69.0, 200.0)), Place { x: 138.0, y: -190.0, w: 69.0, h: 200.0 });
        assert_eq!((FOOT.over(0, (150.0, 10.0)).x, FOOT.over(2, (150.0, 10.0)).x), (16.0, 179.0));
    }

    #[test]
    fn a_pc_without_sound_or_a_screen_that_takes_it_has_those_two_asleep() {
        let asleep: Vec<One> = One::ALL.into_iter().filter(|one| one.does(&State::default(), false).is_none()).collect();
        assert_eq!(asleep, [One::Volume, One::Bright]);
        assert!(One::ALL.into_iter().all(|one| one.does(&State { sound: true, ..State::default() }, true).is_some()));
    }
}
