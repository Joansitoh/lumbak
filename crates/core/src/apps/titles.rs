//! Where the windows' buttons go on a bar that has one for each, with its title (docs/VISTA.md): small icons first, the buttons
//! after them, all as wide as there is room for; and which apps have theirs in one, when there isn't.

use crate::flat::{Parts, Span, Titles, px};

/// Where each app is along its row. On a bar without titles all are alike: none is `quick`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lane {
    /// The first one's left.
    pub x: f32,
    /// How many of the first row are small icons, from one of them to the next, and what is between the last and the first button.
    pub quick: usize,
    pub step: f32,
    pub gap: f32,
    /// A button, and from one to the next.
    pub button: f32,
    pub every: f32,
    /// How many go in a row: more than there are, if it is only one.
    pub each: usize,
}

impl Lane {
    /// The buttons have what the small icons leave of `room`, `whole` (one, and to the next) at the most. Under the least one can be, all go
    /// to rows, with `arrows` px less in each.
    // ponytail: in rows the first one, with its small icons, has some room to spare. Each could have as many as it takes.
    pub(crate) fn titled(t: &Titles, p: Parts, x: f32, room: f32, whole: (f32, f32), arrows: f32) -> Lane {
        let (step, gap, between) = (px(t.quick, p.scale), px(t.gap, p.scale), whole.1 - whole.0);
        let (quick, least) = (p.quick.min(p.apps), px(t.least, p.scale) + between);
        let one = ((room - step * quick as f32 - gap) / (p.apps - quick).max(1) as f32).floor();
        let (every, each) = if one >= least || p.apps == quick { (one.clamp(least, whole.1), p.apps + 1) } else { (least, ((room - arrows) / least).max(1.0) as usize) };
        Lane { x, quick, step, gap, button: every - between, every, each }
    }

    /// The place of app `n` in its row.
    pub fn at(&self, n: usize) -> Span {
        let (row, column) = (n / self.each.max(1), n % self.each.max(1));
        match if row == 0 { self.quick } else { 0 } {
            quick if column < quick => Span { x: self.x + self.step * column as f32, w: self.step },
            quick => Span { x: self.x + self.before(quick) + self.every * (column - quick) as f32, w: self.button },
        }
    }

    /// From the row's left to its first button, with so many small icons before.
    fn before(&self, quick: usize) -> f32 {
        if quick > 0 { self.step * quick as f32 + self.gap } else { self.gap }
    }

    /// Which place of that row has the px `x`.
    pub fn find(&self, x: f32, row: usize) -> Option<usize> {
        let (x, quick) = (x - self.x, if row == 0 { self.quick } else { 0 });
        if x < 0.0 {
            return None;
        }
        if x < self.step * quick as f32 {
            return Some((x / self.step) as usize);
        }
        Some(x - self.before(quick)).filter(|x| *x >= 0.0).map(|x| quick + (x / self.every) as usize)
    }

    /// How much so many apps take, all or a row of them.
    pub fn long(&self, apps: usize) -> f32 {
        let last = apps.min(self.each);
        let first = if last > self.quick { self.before(self.quick) + self.every * (last - self.quick) as f32 } else { self.step * last as f32 };
        if apps > self.each { first.max(self.gap + self.every * self.each as f32) } else { first }
    }
}

/// Which apps have their windows in one button, with so many `windows` each, for no more buttons than `fit`: the one with
/// most of them first, and no more than it takes.
pub fn together(windows: &[usize], fit: usize) -> Vec<bool> {
    let mut one = vec![false; windows.len()];
    let mut buttons: usize = windows.iter().sum();
    while buttons > fit {
        // (Of those with as many, the first.)
        let Some(n) = (0..windows.len()).rev().filter(|n| !one[*n] && windows[*n] > 1).max_by_key(|n| windows[*n]) else { break };
        one[n] = true;
        buttons -= windows[n] - 1;
    }
    one
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flat::{Measures, Row, WIDGETS};

    fn row(apps: usize, quick: usize, width: f32, scale: f32) -> Row {
        Measures::VISTA.row(Parts { width, scale, apps, quick, widgets: [0.0; WIDGETS], tray: 3, signs: 3, clock: 40.0 * scale, main: true })
    }

    /// Measured: docs/VISTA.md.
    #[test]
    fn a_window_has_its_button_after_the_small_icons() {
        let row = row(5, 3, 1280.0, 1.0);
        assert_eq!(row.own, Span { x: 62.0, w: 46.0 });
        assert_eq!([0, 2, 3, 4].map(|n| row.lane.at(n)), [Span { x: 108.0, w: 23.0 }, Span { x: 154.0, w: 23.0 }, Span { x: 187.0, w: 158.0 }, Span { x: 347.0, w: 158.0 }]);
        assert_eq!((row.apps.end(), row.clock.end(), row.rows), (507.0, 1272.0, 1));
    }

    #[test]
    fn they_are_narrower_as_there_are_more_and_end_where_the_room_does() {
        let wide = |windows| row(windows, 0, 1280.0, 1.0).lane.button;
        assert_eq!([1, 6, 8, 14].map(wide), [158.0, 157.0, 117.0, 68.0]);
        for scale in [1.0, 1.25, 1.5] {
            for (apps, quick) in [(1, 0), (4, 4), (9, 2), (16, 1), (40, 3), (90, 20), (0, 0)] {
                let row = row(apps, quick, 1366.0, scale);
                let end = if row.rows > 1 { row.arrows.x } else { row.widgets[0].x };
                for n in 0..apps {
                    let at = row.lane.at(n);
                    assert!(at.end() <= end, "{n} of {apps} at {scale}");
                    assert!([at.x, at.end() - 1.0].iter().all(|x| row.lane.find(*x, n / row.each) == Some(n % row.each) && row.apps.has(*x)), "{n} of {apps} at {scale}");
                }
            }
        }
    }

    #[test]
    fn between_the_icons_and_the_buttons_there_is_nothing() {
        let lane = row(3, 1, 1280.0, 1.0).lane;
        assert_eq!([107.0, 108.0, 131.0, 141.0].map(|x| lane.find(x, 0)), [None, Some(0), None, Some(1)]);
    }

    #[test]
    fn as_many_fit_as_there_are_buttons_for() {
        for (width, quick, scale) in [(1280.0, 0, 1.0), (1366.0, 4, 1.25), (1920.0, 12, 1.5)] {
            let room = row(quick, quick, width, scale).room;
            let fits = Measures::VISTA.fits(room, quick, scale);
            assert_eq!([0, 1].map(|more| row(quick + fits + more, quick, width, scale).rows > 1), [false, true], "{fits}");
        }
    }

    #[test]
    fn the_windows_of_an_app_go_together_only_without_room() {
        assert_eq!(together(&[1, 4, 2, 4], 11), [false; 4]);
        assert_eq!(together(&[1, 4, 2, 4], 10), [false, true, false, false]);
        assert_eq!(together(&[1, 4, 2, 4], 5), [false, true, false, true]);
        assert_eq!(together(&[1, 4, 2, 4], 1), [false, true, true, true]);
    }
}
