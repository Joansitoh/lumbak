//! What opens a panel shuts it from the same spot: a pill grows into its panel, and then something of it, a tile or a button,
//! may be under the pointer that opened it. Until that pointer goes elsewhere, a click there is one more on what it opened.
use crate::bar::{Hit, Panel};
use windows::Win32::Foundation::HWND;

/// How far a hand that rests may tremble, in px of 100 %.
const STILL: f32 = 6.0;

/// The last click: where, on what, and what was open before it.
#[derive(Default)]
pub struct Opener(Option<(HWND, (f32, f32), Hit, Option<Panel>)>);

impl Opener {
    /// What a click there is on, with that open; `hit` is what there is to be seen.
    pub fn click(&mut self, bar: HWND, at: (f32, f32), scale: f32, hit: Option<Hit>, open: Option<Panel>) -> Option<Hit> {
        if self.rests(bar, at, scale, open) {
            return self.0.take().map(|(_, _, hit, _)| hit);
        }
        self.0 = hit.map(|hit| (bar, at, hit, open));
        hit
    }

    /// Whether the pointer, now there, is still where it opened what is open. If it went elsewhere it is forgotten.
    pub fn rests(&mut self, bar: HWND, (x, y): (f32, f32), scale: f32, open: Option<Panel>) -> bool {
        let still = STILL * scale;
        if self.0.as_ref().is_some_and(|(of, at, ..)| *of != bar || (at.0 - x).abs() > still || (at.1 - y).abs() > still) {
            self.0 = None;
        }
        open.is_some() && self.0.as_ref().is_some_and(|(.., before)| before.is_none())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bar::Spot;

    const TILE: Option<Hit> = Some(Hit::Quick(Spot::Settings, 0.0));

    fn on(n: isize) -> HWND {
        HWND(n as _)
    }

    #[test]
    fn a_second_click_on_the_same_spot_is_on_what_opened_it() {
        let mut opener = Opener::default();
        assert!(opener.click(on(1), (100.0, 10.0), 1.0, Some(Hit::System), None) == Some(Hit::System));
        assert!(opener.rests(on(1), (103.0, 12.0), 1.0, Some(Panel::Quick)));
        assert!(opener.click(on(1), (103.0, 12.0), 1.0, TILE, Some(Panel::Quick)) == Some(Hit::System));
        // It is shut, and the next one opens it again.
        assert!(opener.click(on(1), (103.0, 12.0), 1.0, Some(Hit::System), None) == Some(Hit::System));
    }

    #[test]
    fn once_the_pointer_has_moved_a_tile_is_a_tile() {
        let mut opener = Opener::default();
        opener.click(on(1), (100.0, 10.0), 1.0, Some(Hit::System), None);
        assert!(!opener.rests(on(1), (100.0, 40.0), 1.0, Some(Panel::Quick)));
        // (And back there too.)
        assert!(opener.click(on(1), (100.0, 10.0), 1.0, TILE, Some(Panel::Quick)) == TILE);
        // A second click on that tile is on the tile, for it opened nothing.
        assert!(opener.click(on(1), (100.0, 10.0), 1.0, TILE, Some(Panel::Quick)) == TILE);
    }

    #[test]
    fn another_bar_and_a_click_that_opened_nothing_are_not_it() {
        let mut opener = Opener::default();
        opener.click(on(1), (100.0, 10.0), 1.0, Some(Hit::System), None);
        assert!(opener.click(on(2), (100.0, 10.0), 1.0, TILE, Some(Panel::Quick)) == TILE);
        let mut opener = Opener::default();
        opener.click(on(1), (100.0, 10.0), 1.0, Some(Hit::App(0)), None);
        assert!(opener.click(on(1), (100.0, 10.0), 1.0, Some(Hit::App(0)), None) == Some(Hit::App(0)));
    }
}
