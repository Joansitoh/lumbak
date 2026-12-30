//! The side of a screen the bar sits at, and the one idea that makes every bar the same one: all of it is laid out as
//! if it lay on the bottom of its screen, and each box is [turned](Edge::turn) to its edge at the end. So what is said
//! of a box while it is laid is where it is *along* the bar (its x and its width) and how *deep* it is in the screen
//! (its y and its height, more towards the edge). For a bar at a side "along" is down, and the screen is one that lies:
//! as wide as it is high.
//!
//! Only boxes are turned. What one holds is written as always, and says itself what of it goes along ([`Edge::pair`]).

/// The side of a screen the bar sits at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edge {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

/// x, y, width and height.
type Box4 = [f32; 4];

impl Edge {
    pub const ALL: [Edge; 4] = [Edge::Bottom, Edge::Top, Edge::Left, Edge::Right];

    /// The bar stands: it runs from the top of its screen to the bottom.
    pub fn stands(self) -> bool {
        matches!(self, Edge::Left | Edge::Right)
    }

    /// The one that faces it.
    pub fn across(self) -> Edge {
        match self {
            Edge::Bottom => Edge::Top,
            Edge::Top => Edge::Bottom,
            Edge::Left => Edge::Right,
            Edge::Right => Edge::Left,
        }
    }

    /// What it has along the bar and across it, as x and y; or x and y as along and across: twice is the first again.
    pub fn pair<T>(self, (a, b): (T, T)) -> (T, T) {
        if self.stands() { (b, a) } else { (a, b) }
    }

    /// Where a box laid out for the bottom goes, on a screen `deep` px from the bar's edge to the other.
    pub fn turn(self, [x, y, w, h]: Box4, deep: f32) -> Box4 {
        match self {
            Edge::Bottom => [x, y, w, h],
            Edge::Top => [x, deep - y - h, w, h],
            Edge::Left => [deep - y - h, x, h, w],
            Edge::Right => [y, x, h, w],
        }
    }

    /// And the way back: a box of the screen, as it would be laid out.
    pub fn lay(self, [x, y, w, h]: Box4, deep: f32) -> Box4 {
        match self {
            Edge::Left => [y, deep - x - w, h, w],
            // (The others are their own way back.)
            _ => self.turn([x, y, w, h], deep),
        }
    }

    /// So many px towards the edge, as x and y.
    pub fn towards(self, by: f32) -> (f32, f32) {
        match self {
            Edge::Bottom => (0.0, by),
            Edge::Top => (0.0, -by),
            Edge::Left => (-by, 0.0),
            Edge::Right => (by, 0.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pill 300 along and 40 deep, 6 px from its edge, on a screen of 1440.
    const PILL: Box4 = [9.0, 1394.0, 300.0, 40.0];

    #[test]
    fn a_box_is_as_far_from_its_edge_whichever_that_is() {
        assert_eq!(Edge::ALL.map(|e| e.turn(PILL, 1440.0)), [PILL, [9.0, 6.0, 300.0, 40.0], [6.0, 9.0, 40.0, 300.0], [1394.0, 9.0, 40.0, 300.0]]);
        // Out of sight under one, and past the others.
        assert_eq!(Edge::ALL.map(|e| e.turn([9.0, 1448.0, 300.0, 40.0], 1440.0)).map(|b| (b[0], b[1])), [(9.0, 1448.0), (9.0, -48.0), (-48.0, 9.0), (1448.0, 9.0)]);
    }

    #[test]
    fn a_turned_box_is_laid_back_where_it_was() {
        for edge in Edge::ALL {
            assert_eq!(edge.lay(edge.turn(PILL, 1440.0), 1440.0), PILL, "{edge:?}");
            assert_eq!(edge.pair(edge.pair((1, 2))), (1, 2));
        }
    }

    #[test]
    fn towards_the_edge_is_out_of_the_screen() {
        for edge in Edge::ALL {
            let ([x, y, ..], (dx, dy)) = (edge.turn(PILL, 1440.0), edge.towards(10.0));
            let [_, deep, ..] = edge.lay([x + dx, y + dy, edge.pair((300.0, 40.0)).0, edge.pair((300.0, 40.0)).1], 1440.0);
            assert_eq!(deep, PILL[1] + 10.0, "{edge:?}");
        }
    }
}
