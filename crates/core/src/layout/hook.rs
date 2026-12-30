//! A part of the bar that the user took off it and hooked to another edge of the screen: which one, where along that edge, and
//! where a thing in the hand would hook. Each edge has so many sections, as the user wants, and they are the same on two that face each
//! other, so that what is on one side is level with what is on the other. Those in the same section are one piece, in their order in the
//! settings; the others keep apart, whatever each is long ([`pack`]).
use crate::edge::Edge;
use crate::settings::Part;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hook {
    pub part: Part,
    pub edge: Edge,
    /// Where its middle is along what is free of the edge, of [`WHOLE`]: that of a section.
    pub place: u16,
}

/// All of an edge.
pub const WHOLE: u16 = 10_000;
/// Those that can be taken off the bar: all but the apps, which are what it is there for.
pub const PARTS: [Part; 9] = [Part::Load, Part::Pill, Part::Status, Part::Clock, Part::Ai, Part::Devices, Part::Talk, Part::Notes, Part::Lumbi];
/// How many sections an edge may have.
pub const SECTIONS: [u8; 4] = [3, 5, 7, 9];

pub(crate) const EDGES: [(Edge, &str); 4] = [(Edge::Bottom, "bottom"), (Edge::Top, "top"), (Edge::Left, "left"), (Edge::Right, "right")];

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

/// The middle of section `n` of so many.
pub fn middle(n: u8, of: u8) -> u16 {
    ((2 * u32::from(n) + 1) * u32::from(WHOLE) / (2 * u32::from(of))) as u16
}

/// The section that a part so far along the edge (0 to 1) is in.
pub fn section(along: f32, of: u8) -> u8 {
    ((along * f32::from(of)).max(0.0) as u8).min(of - 1)
}

/// The same place with so many sections: the middle of the one it is in.
pub fn settled(place: u16, of: u8) -> u16 {
    middle(section(f32::from(place) / f32::from(WHOLE), of), of)
}

/// The edge that a thing let go at that point of a screen so big would hook to, and how far it is: the nearest. None: that is the bar's own,
/// and it goes back to it.
pub fn aims((x, y): (f32, f32), (w, h): (f32, f32), bar: Edge) -> Option<(Edge, f32)> {
    let far = |edge: Edge| match edge {
        Edge::Bottom => h - y,
        Edge::Top => y,
        Edge::Left => x,
        Edge::Right => w - x,
    };
    Edge::ALL.into_iter().map(|edge| (edge, far(edge))).min_by(|a, b| a.1.total_cmp(&b.1)).filter(|aim| aim.0 != bar)
}

/// Where each starts of what is that long and would start there, one after another in their order: as near to that as they can be with `gap`
/// between them, those that would be over each other giving way as much on one side as on the other, and between those two ends. (With no
/// room for all, the last ones are past the end.)
pub fn pack(wished: &[(f32, f32)], (from, to): (f32, f32), gap: f32) -> Vec<f32> {
    // (With what goes before each taken off, they are in order if no one is under the one before: what isn't is given the middle of both.)
    let before: Vec<f32> = wished.iter().scan(0.0, |all, (_, long)| Some(std::mem::replace(all, *all + long + gap))).collect();
    let mut runs: Vec<(f32, usize)> = Vec::new();
    for ((start, _), before) in wished.iter().zip(&before) {
        let mut run = (start - before, 1);
        while let Some(last) = runs.pop_if(|last| last.0 / last.1 as f32 > run.0 / run.1 as f32) {
            run = (run.0 + last.0, run.1 + last.1);
        }
        runs.push(run);
    }
    let total = before.last().zip(wished.last()).map_or(0.0, |(before, last)| before + last.1);
    let places = runs.into_iter().flat_map(|(sum, n)| std::iter::repeat_n(sum / n as f32, n));
    places.zip(before).map(|(at, before)| at.clamp(from, (to - total).max(from)) + before).collect()
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn it_is_read_as_it_was_written_and_nothing_else_is() {
        for (edge, part) in Edge::ALL.into_iter().flat_map(|edge| PARTS.map(|part| (edge, part))) {
            let hook = Hook { part, edge, place: 1234 };
            assert_eq!(hook.told().as_deref().and_then(Hook::read), Some(hook));
        }
        for line in ["", "load", "load:right", "load:right:10001", "load:right:-1", "load:right:1:2", "load:up:1", "apps:right:1", "nobody:right:1"] {
            assert_eq!(Hook::read(line), None, "{line}");
        }
    }

    #[test]
    fn each_section_has_its_middle_and_a_place_is_that_of_its_own() {
        for of in SECTIONS {
            assert_eq!(settled(WHOLE / 2, of), WHOLE / 2);
            assert_eq!((section(-0.2, of), section(1.0, of), section(1.4, of)), (0, of - 1, of - 1));
            for n in 0..of {
                assert_eq!(settled(middle(n, of), of), middle(n, of), "{n} of {of}");
                assert!(WHOLE.abs_diff(middle(n, of) + middle(of - 1 - n, of)) <= 1, "{n} of {of}: level with the other side");
            }
        }
    }

    #[test]
    fn none_is_over_another_and_those_with_room_stay() {
        let ends = (10.0, 1000.0);
        assert_eq!(pack(&[(100.0, 50.0), (400.0, 50.0)], ends, 6.0), [100.0, 400.0]);
        // As much on one side as on the other.
        assert_eq!(pack(&[(100.0, 100.0), (150.0, 100.0)], ends, 6.0), [72.0, 178.0]);
        // Not past the ends, and pushed from there.
        assert_eq!(pack(&[(-40.0, 100.0), (60.0, 100.0)], ends, 6.0), [10.0, 116.0]);
        assert_eq!(pack(&[(850.0, 100.0), (950.0, 100.0)], ends, 6.0), [794.0, 900.0]);
        assert_eq!(pack(&[], ends, 6.0), [0.0; 0]);
        let many: Vec<(f32, f32)> = (0..9).map(|n| ((n * 37 % 11) as f32 * 80.0, 40.0 + n as f32 * 9.0)).collect();
        let at = pack(&many, ends, 6.0);
        assert!((1..9).all(|n| at[n] >= at[n - 1] + many[n - 1].1 + 5.99), "{at:?}");
        assert!(at[0] >= 10.0 && at[8] + many[8].1 <= 1000.01, "{at:?}");
        // With no room for all it starts where it can.
        assert_eq!(pack(&[(0.0, 700.0), (500.0, 700.0)], ends, 6.0), [10.0, 716.0]);
    }

    #[test]
    fn it_hooks_to_the_nearest_edge_and_goes_back_to_the_bar_near_it() {
        let screen = (1920.0, 1080.0);
        assert_eq!(aims((30.0, 500.0), screen, Edge::Bottom).map(|aim| aim.0), Some(Edge::Left));
        assert_eq!(aims((1800.0, 500.0), screen, Edge::Bottom).map(|aim| aim.0), Some(Edge::Right));
        assert_eq!(aims((900.0, 100.0), screen, Edge::Bottom).map(|aim| aim.0), Some(Edge::Top));
        assert_eq!(aims((900.0, 900.0), screen, Edge::Bottom), None);
        assert_eq!(aims((900.0, 900.0), screen, Edge::Left).map(|aim| aim.0), Some(Edge::Bottom));
        assert_eq!(aims((30.0, 500.0), screen, Edge::Bottom).map(|aim| aim.1), Some(30.0));
    }
}
