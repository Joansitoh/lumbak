//! A part of the bar that the user took off it and hooked to another edge of the screen: which one, where along that edge, and
//! where a thing in the hand would hook. Along each edge there is a grid, the same on two that face each other, so that what is
//! on one side can be put level with what is on the other.
use crate::edge::Edge;
use crate::settings::Part;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hook {
    pub part: Part,
    pub edge: Edge,
    /// Where its middle is along the edge, of [`WHOLE`].
    pub place: u16,
}

/// All of an edge.
pub const WHOLE: u16 = 10_000;
/// Those that can be taken off the bar.
pub const PARTS: [Part; 1] = [Part::Load];
/// From one line of the grid to the next, px at 100 %, or a little more or less.
const STEP: f32 = 24.0;

const EDGES: [(Edge, &str); 4] = [(Edge::Bottom, "bottom"), (Edge::Top, "top"), (Edge::Left, "left"), (Edge::Right, "right")];

impl Hook {
    /// As the settings write it down: "load:right:5000".
    pub fn told(&self) -> Option<String> {
        let part = Part::ALL.iter().find(|p| p.0 == self.part)?.1;
        let edge = EDGES.iter().find(|e| e.0 == self.edge)?.1;
        Some(format!("{part}:{edge}:{}", self.place))
    }

    pub fn read(line: &str) -> Option<Hook> {
        let mut words = line.split(':');
        let (part, edge, place) = (words.next()?, words.next()?, words.next()?);
        let part = Part::ALL.iter().find(|p| p.1 == part).map(|p| p.0).filter(|part| PARTS.contains(part))?;
        let edge = EDGES.iter().find(|e| e.1 == edge)?.0;
        let place = place.parse().ok().filter(|place| *place <= WHOLE && words.next().is_none())?;
        Some(Hook { part, edge, place })
    }
}

/// How many steps the grid has along an edge of `long` px: an even number, for one of its lines to be in the middle.
pub fn steps(long: f32, scale: f32) -> u32 {
    2 * (long / (STEP * scale) / 2.0).round().max(1.0) as u32
}

/// Where that is along an edge of `long` px.
pub fn middle(place: u16, long: f32) -> f32 {
    long * f32::from(place) / f32::from(WHOLE)
}

/// The line of the grid nearest to `at`, of those from `from` to `to` (px).
pub fn snap(at: f32, long: f32, scale: f32, (from, to): (f32, f32)) -> u16 {
    let steps = steps(long, scale) as f32;
    let line = |px: f32| px / long * steps;
    let (first, last) = (line(from).ceil(), line(to).floor());
    (line(at).round().min(last).max(first) / steps * f32::from(WHOLE)).round().clamp(0.0, f32::from(WHOLE)) as u16
}

/// The edge that a thing let go at that point of a screen so big would hook to: the nearest. None: that is the bar's own, and it goes back to it.
pub fn aims((x, y): (f32, f32), (w, h): (f32, f32), bar: Edge) -> Option<Edge> {
    let far = |edge: &Edge| match edge {
        Edge::Bottom => h - y,
        Edge::Top => y,
        Edge::Left => x,
        Edge::Right => w - x,
    };
    Edge::ALL.into_iter().min_by(|a, b| far(a).total_cmp(&far(b))).filter(|edge| *edge != bar)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_read_as_it_was_written_and_nothing_else_is() {
        for edge in Edge::ALL {
            let hook = Hook { part: Part::Load, edge, place: 1234 };
            assert_eq!(hook.told().as_deref().and_then(Hook::read), Some(hook));
        }
        for line in ["", "load", "load:right", "load:right:10001", "load:right:-1", "load:right:1:2", "load:up:1", "apps:right:1", "nobody:right:1"] {
            assert_eq!(Hook::read(line), None, "{line}");
        }
    }

    #[test]
    fn the_grid_has_its_middle_and_ends_where_the_edge_does() {
        for (long, scale) in [(1080.0, 1.0), (1440.0, 1.25), (2160.0, 2.0), (300.0, 1.0)] {
            assert_eq!(snap(long / 2.0 + 3.0, long, scale, (0.0, long)), WHOLE / 2, "{long}");
            assert_eq!((snap(-9.0, long, scale, (0.0, long)), snap(long * 2.0, long, scale, (0.0, long))), (0, WHOLE), "{long}");
            // (Never nearer to an end than it is told.)
            let low = snap(0.0, long, scale, (100.0, long - 60.0));
            let high = snap(long, long, scale, (100.0, long - 60.0));
            assert!(middle(low, long) >= 99.8 && middle(high, long) <= long - 59.8, "{long}: {low} {high}");
        }
    }

    #[test]
    fn it_hooks_to_the_nearest_edge_and_goes_back_to_the_bar_near_it() {
        let screen = (1920.0, 1080.0);
        assert_eq!(aims((30.0, 500.0), screen, Edge::Bottom), Some(Edge::Left));
        assert_eq!(aims((1800.0, 500.0), screen, Edge::Bottom), Some(Edge::Right));
        assert_eq!(aims((900.0, 100.0), screen, Edge::Bottom), Some(Edge::Top));
        assert_eq!(aims((900.0, 900.0), screen, Edge::Bottom), None);
        assert_eq!(aims((900.0, 900.0), screen, Edge::Left), Some(Edge::Bottom));
    }
}
