//! Where each thing goes on a flat bar, edge to edge: Start and the apps from the left, the rest from the right
//! (docs/WINDOWS10.md). All in whole px across the screen; the sizes here are of 100 %, and what changes from one look to
//! another is in its [`Measures`].

use crate::settings::Widget;
use crate::titles::Lane;

pub const WIDGETS: usize = Widget::ALL.len();
/// A button of the bar, and from the left of one to the next.
pub const BUTTON: f32 = 48.0;
pub const EVERY: f32 = 49.0;
/// What a tray icon, the arrow or a system sign takes.
pub const CELL: f32 = 24.0;
/// From the sides of the clock's button to its words.
pub const BESIDE: f32 = 7.0;
/// Between the notifications button and the desktop's strip, and the strip: a line of 1 px and the rest of it.
const BEFORE: f32 = 4.0;
const HIGH: f32 = 40.0;
pub const STRIP: f32 = 5.0;
/// The column of the two arrows that go from one row of apps to another: as wide as a scroll bar.
const ARROWS: f32 = 17.0;
/// The sizes along the bar that a look has of its own, at 100 %: the ones above are Windows 10's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measures {
    /// How high the bar is.
    pub high: f32,
    /// Start's button, which is at the left edge; and from there to the first app's.
    pub start: f32,
    pub first: f32,
    /// An app's button, and from the left of one to the next.
    pub button: f32,
    pub every: f32,
    pub cell: f32,
    pub beside: f32,
    /// The notifications' button; and whether it is among the signs, before the system's, and not after the clock.
    pub notes: f32,
    pub flag: bool,
    /// Between what is before the desktop's strip and it; and the strip.
    pub before: f32,
    pub strip: f32,
    /// How an app's window has a button with its title, if it has.
    pub titles: Option<Titles>,
}

/// Of a look whose windows have a button each, with its title: `button` is then how wide one is at the most, and `every` from it to
/// the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Titles {
    /// From one of the small icons beside Start to the next, how many of them are the bar's own, and from the last to the first window.
    pub quick: f32,
    pub own: usize,
    pub gap: f32,
    /// How narrow a window's button gets, before those of an app are one, and after that before there are more rows.
    pub least: f32,
}

impl Measures {
    pub const WINDOWS10: Measures = Measures { high: HIGH, titles: None, start: BUTTON, first: EVERY, button: BUTTON, every: EVERY, cell: CELL, beside: BESIDE, notes: BUTTON, flag: false, before: BEFORE, strip: STRIP };
    /// Windows 8.1's (docs/WINDOWS81.md).
    pub const WINDOWS81: Measures = Measures { high: HIGH, titles: None, start: 50.0, first: 51.0, button: 60.0, every: 62.0, cell: CELL, beside: 6.0, notes: CELL, flag: true, before: 0.0, strip: 8.0 };
    /// Windows 7's (docs/WINDOWS7.md).
    pub const WINDOWS7: Measures = Measures { high: HIGH, titles: None, start: 54.0, first: 59.0, button: 60.0, every: 62.0, cell: CELL, beside: BESIDE, notes: CELL, flag: true, before: 0.0, strip: 15.0 };
    /// Windows Vista's (docs/VISTA.md).
    pub const VISTA: Measures = Measures {
        high: 30.0,
        titles: Some(Titles { quick: 23.0, own: 2, gap: 10.0, least: 68.0 }),
        start: 60.0,
        first: 62.0,
        button: 158.0,
        every: 160.0,
        cell: 20.0,
        beside: 8.0,
        notes: 20.0,
        flag: true,
        before: 8.0,
        strip: 0.0,
    };

    /// The same with apps `button` wide, as far from each other and from Start as they were.
    pub const fn with_buttons(self, button: f32) -> Measures {
        Measures { button, every: button + self.every - self.button, ..self }
    }

    /// The button of the app in place `n` of its row.
    pub fn app(&self, n: usize, scale: f32) -> Span {
        Span { x: px(self.first, scale) + px(self.every, scale) * n as f32, w: px(self.button, scale) }
    }

    /// Where everything goes.
    pub fn row(&self, p: Parts) -> Row {
        let px = |v| px(v, p.scale);
        // From the right edge: the last pixel of the screen is the strip's.
        let mut right = p.width;
        let mut take = |w: f32| {
            right -= w;
            Span { x: right, w }
        };
        let strip = take(px(self.strip));
        take(px(self.before));
        let bell = if p.main { px(self.notes) } else { 0.0 };
        let after = take(if self.flag { 0.0 } else { bell });
        let clock = take(p.clock + 2.0 * px(self.beside));
        let signs = take(px(self.cell) * p.signs as f32);
        let notes = if self.flag { take(bell) } else { after };
        let tray = take(px(self.cell) * p.tray as f32);
        // (The first of them is the one at the left.)
        let mut widgets = [Span::default(); WIDGETS];
        widgets.iter_mut().zip(p.widgets).rev().for_each(|(place, w)| *place = take(w));
        let own = Span { x: px(self.first), w: self.titles.map_or(0.0, |t| px(t.quick) * t.own as f32) };
        let (first, every) = (own.end(), px(self.every));
        let room = widgets[0].x - first;
        let lane = match self.titles {
            Some(titles) => Lane::titled(&titles, p, first, room, (px(self.button), every), px(ARROWS)),
            None => Lane { x: first, quick: 0, step: every, gap: 0.0, button: px(self.button), every, each: rows(p.apps, every, room, px(ARROWS)).0 },
        };
        let rows = p.apps.div_ceil(lane.each).max(1);
        let apps = Span { x: first, w: lane.long(p.apps) };
        let arrows = take(if rows > 1 { px(ARROWS) } else { 0.0 });
        Row { start: Span { x: 0.0, w: px(self.start) }, own, apps, lane, each: lane.each, rows, room, arrows, widgets, tray, signs, clock, notes, strip }
    }

    /// How many windows have a button each in that room, with so many small icons before them.
    pub fn fits(&self, room: f32, quick: usize, scale: f32) -> usize {
        self.titles.map_or(usize::MAX, |t| ((room - px(t.quick, scale) * quick as f32 - px(t.gap, scale)) / px(t.least + self.every - self.button, scale)).max(0.0) as usize)
    }
}

/// The line at an open app's foot: how high, and what it leaves at each side when its app is not in front.
pub const TALL: f32 = 2.0;
const IN: f32 = 4.0;
/// How much of the sheet behind an app's shows, in Windows 8.1's.
const BEHIND: f32 = 4.0;

/// A stretch across the bar. Of no width: that thing isn't there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Span {
    pub x: f32,
    pub w: f32,
}

impl Span {
    pub fn end(&self) -> f32 {
        self.x + self.w
    }

    pub fn has(&self, x: f32) -> bool {
        x >= self.x && x < self.end()
    }
}

/// What there is to place.
#[derive(Clone, Copy, Debug)]
pub struct Parts {
    /// The screen's width, px, and its scale.
    pub width: f32,
    pub scale: f32,
    pub apps: usize,
    /// How many of them, the first ones, are small icons and no window's button. (Only of a look with titles.)
    pub quick: usize,
    /// How wide each widget is, px, in the order of `Widget::ALL`: 0 if it isn't there.
    pub widgets: [f32; WIDGETS],
    /// How many cells of the tray show, its arrow among them, and how many system signs.
    pub tray: usize,
    pub signs: usize,
    /// How wide the clock's words are, px.
    pub clock: f32,
    /// This is the main monitor's bar: only that one has the notifications button. (Nor have the others a tray or
    /// signs: they are given none.)
    pub main: bool,
}

/// Where each goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Row {
    pub start: Span,
    /// The bar's own small icons beside it.
    pub own: Span,
    /// The apps' buttons of one row (`lane` says where each is), how many go in it, and how many rows there are: those
    /// that don't fit go to the next one, and one row shows at a time. App `n` is in row `n / each`.
    pub apps: Span,
    pub lane: Lane,
    /// How much there is for them, without arrows.
    pub room: f32,
    pub each: usize,
    pub rows: usize,
    /// The two arrows, one over the other: with more than one row.
    pub arrows: Span,
    pub widgets: [Span; WIDGETS],
    pub tray: Span,
    pub signs: Span,
    pub clock: Span,
    pub notes: Span,
    pub strip: Span,
}

pub(crate) fn px(v: f32, scale: f32) -> f32 {
    (v * scale).round()
}

/// How wide the arrows are.
pub fn arrows(scale: f32) -> f32 {
    px(ARROWS, scale)
}

/// The button of the app in place `n` of its row, in Windows 10's.
pub fn app(n: usize, scale: f32) -> Span {
    Measures::WINDOWS10.app(n, scale)
}

/// How many apps go in a row, one every `every` px, and how many rows that makes, always one. Where they don't all fit
/// in `room` the arrows take their part of it, so that there may be one less to a row than there were.
fn rows(apps: usize, every: f32, room: f32, arrows: f32) -> (usize, usize) {
    let fit = |room: f32| ((room / every).max(1.0)) as usize;
    let each = if apps <= fit(room) { fit(room) } else { fit(room - arrows) };
    (each, apps.div_ceil(each).max(1))
}

/// Where everything goes on Windows 10's.
pub fn row(p: Parts) -> Row {
    Measures::WINDOWS10.row(p)
}

/// Windows 8.1's plate under an app with windows, counted from its button's left: with several, it ends sooner and the end
/// of another shows past it, as of sheets one on another.
pub fn sheets(windows: usize, button: f32, scale: f32) -> [Span; 2] {
    let (button, less) = (px(button, scale), if windows > 1 { px(BEHIND, scale) } else { 0.0 });
    // (The one behind begins under the last px of the first, which is its line.)
    [Span { x: 0.0, w: button - less }, Span { x: button - less - px(1.0, scale).max(1.0), w: less + px(1.0, scale).max(1.0) }]
}

/// What is under an app, counted from its button's left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Under {
    /// What is lit with it in front, and the end of its button, which is lit less where there are several windows.
    pub fill: Span,
    pub edge: Span,
    /// The line, and with several windows what is left of it after a cut, at half its strength.
    pub line: Span,
    pub rest: Span,
}

/// What is under an app with so many windows, in a button so wide: with one of them in front, or under the pointer (`wide`), the line is
/// as wide as the button.
pub fn under(windows: usize, wide: bool, button: f32, scale: f32) -> Under {
    let px = |v| px(v, scale);
    let (button, cut) = (px(button), px(button - IN));
    let none = |x| Span { x, w: 0.0 };
    match windows {
        // It comes out of the middle and goes back there.
        0 => Under { fill: Span { x: 0.0, w: button }, edge: none(button), line: none((button / 2.0).round()), rest: none(button) },
        1 if wide => Under { fill: Span { x: 0.0, w: button }, edge: none(button), line: Span { x: 0.0, w: button }, rest: none(button) },
        1 => Under { fill: Span { x: 0.0, w: button }, edge: none(button), line: Span { x: px(IN), w: button - 2.0 * px(IN) }, rest: none(button) },
        _ => {
            let after = cut + px(1.0).max(1.0);
            Under { fill: Span { x: 0.0, w: cut }, edge: Span { x: cut, w: button - cut }, line: Span { x: 0.0, w: cut }, rest: Span { x: after, w: button - after } }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAIN: Parts = Parts { width: 1920.0, scale: 1.0, apps: 5, quick: 0, widgets: [0.0; WIDGETS], tray: 4, signs: 3, clock: 60.0, main: true };

    fn span(x: f32, w: f32) -> Span {
        Span { x, w }
    }

    #[test]
    fn everything_has_its_place_from_its_side() {
        let row = row(Parts { widgets: [120.0, 80.0, 0.0, 0.0, 0.0], ..MAIN });
        assert_eq!((row.start, row.apps), (span(0.0, 48.0), span(49.0, 245.0)));
        assert_eq!((row.strip, row.notes), (span(1915.0, 5.0), span(1863.0, 48.0)));
        assert_eq!((row.clock, row.signs, row.tray), (span(1789.0, 74.0), span(1717.0, 72.0), span(1621.0, 96.0)));
        assert_eq!(row.widgets, [span(1421.0, 120.0), span(1541.0, 80.0), span(1621.0, 0.0), span(1621.0, 0.0), span(1621.0, 0.0)]);
    }

    #[test]
    fn windows_7_has_its_flag_before_the_signs_and_the_clock_by_the_strip() {
        let row = Measures::WINDOWS7.row(Parts { width: 800.0, tray: 1, signs: 2, ..MAIN });
        assert_eq!((row.start, Measures::WINDOWS7.app(1, 1.0)), (span(0.0, 54.0), span(121.0, 60.0)));
        assert_eq!((row.strip, row.clock), (span(785.0, 15.0), span(711.0, 74.0)));
        assert_eq!((row.signs, row.notes, row.tray), (span(663.0, 48.0), span(639.0, 24.0), span(615.0, 24.0)));
    }

    #[test]
    fn the_first_and_the_last_pixel_are_somebodys() {
        for scale in [1.0, 1.25, 1.5, 1.75] {
            let row = row(Parts { scale, width: 2561.0, ..MAIN });
            assert!(row.start.has(0.0) && row.strip.has(2560.0), "{scale}");
        }
    }

    #[test]
    fn from_the_tray_to_the_notifications_there_is_no_gap() {
        let row = row(Parts { scale: 1.25, widgets: [101.0, 57.0, 63.0, 0.0, 0.0], ..MAIN });
        let all = [row.widgets[0], row.widgets[1], row.widgets[2], row.tray, row.signs, row.clock, row.notes];
        assert!(all.windows(2).all(|two| two[0].end() == two[1].x));
    }

    #[test]
    fn another_monitor_has_no_notifications_and_its_clock_goes_there() {
        let row = row(Parts { main: false, tray: 0, signs: 0, ..MAIN });
        assert_eq!((row.notes.w, row.signs.w, row.tray.w), (0.0, 0.0, 0.0));
        assert_eq!((row.clock.end(), row.strip), (1911.0, span(1915.0, 5.0)));
    }

    #[test]
    fn a_widget_that_is_not_there_takes_nothing() {
        let widgets = |widgets| row(Parts { widgets, ..MAIN }).widgets;
        assert_eq!(widgets([0.0, 80.0, 0.0, 0.0, 0.0]), [span(1541.0, 0.0), span(1541.0, 80.0), span(1621.0, 0.0), span(1621.0, 0.0), span(1621.0, 0.0)]);
        assert_eq!(widgets([120.0, 0.0, 0.0, 0.0, 0.0])[0], span(1501.0, 120.0));
    }

    #[test]
    fn too_many_apps_go_to_other_rows_with_two_arrows_before_the_tray() {
        let row = row(Parts { apps: 90, ..MAIN });
        assert_eq!((row.arrows, row.each, row.rows), (span(1604.0, 17.0), 31, 3));
        assert!(row.apps.end() <= row.arrows.x);
    }

    #[test]
    fn a_row_loses_a_place_to_the_arrows_only_when_there_are_some() {
        // (Room for four and a bit; for less than four once the arrows are there.)
        assert_eq!([0, 1, 4].map(|apps| rows(apps, 49.0, 200.0, 17.0)), [(4, 1); 3]);
        assert_eq!([5, 6, 7].map(|apps| rows(apps, 49.0, 200.0, 17.0)), [(3, 2), (3, 2), (3, 3)]);
    }

    #[test]
    fn with_no_room_left_there_is_still_an_app_to_a_row() {
        assert_eq!([rows(3, 49.0, 10.0, 17.0), rows(3, 49.0, -80.0, 17.0)], [(1, 3); 2]);
    }

    #[test]
    fn an_app_is_where_its_button_is_at_any_scale() {
        assert_eq!((app(0, 1.0), app(2, 1.0)), (span(49.0, 48.0), span(147.0, 48.0)));
        assert_eq!((app(0, 1.5), app(1, 1.5)), (span(74.0, 72.0), span(148.0, 72.0)));
    }

    #[test]
    fn the_line_grows_to_the_whole_button() {
        assert_eq!((under(1, false, 48.0, 1.0).line, under(1, true, 48.0, 1.0).line), (span(4.0, 40.0), span(0.0, 48.0)));
    }

    #[test]
    fn several_windows_cut_the_line_and_darken_the_edge() {
        let u = under(3, true, 48.0, 1.0);
        assert_eq!((u.line, u.rest), (span(0.0, 44.0), span(45.0, 3.0)));
        assert_eq!((u.fill, u.edge), (span(0.0, 44.0), span(44.0, 4.0)));
    }

    /// Measured: docs/WINDOWS81.md.
    #[test]
    fn windows_81_has_wider_buttons_and_its_flag_before_the_signs() {
        let look = Measures::WINDOWS81;
        let row = look.row(MAIN);
        assert_eq!((row.start, look.app(0, 1.0), look.app(1, 1.0)), (span(0.0, 50.0), span(51.0, 60.0), span(113.0, 60.0)));
        assert_eq!((row.strip, row.clock, row.signs), (span(1912.0, 8.0), span(1840.0, 72.0), span(1768.0, 72.0)));
        assert_eq!((row.notes, row.tray), (span(1744.0, 24.0), span(1648.0, 96.0)));
        assert_eq!(row.apps, span(51.0, 310.0));
    }

    #[test]
    fn at_any_scale_the_apps_are_where_the_row_has_them() {
        for look in [Measures::WINDOWS10, Measures::WINDOWS81, Measures::WINDOWS7] {
            for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
                let row = look.row(Parts { scale, ..MAIN });
                let last = look.app(MAIN.apps - 1, scale);
                assert!(row.start.end() <= row.apps.x && row.apps.x == look.app(0, scale).x && last.end() <= row.apps.end(), "{look:?} at {scale}");
            }
        }
    }

    #[test]
    fn several_windows_show_the_end_of_the_sheet_behind() {
        assert_eq!(sheets(1, 60.0, 1.0), [span(0.0, 60.0), span(59.0, 1.0)]);
        assert_eq!(sheets(3, 60.0, 1.0), [span(0.0, 56.0), span(55.0, 5.0)]);
    }

    #[test]
    fn a_pin_with_no_windows_has_no_line() {
        let u = under(0, true, 48.0, 1.0);
        assert_eq!((u.line.w, u.rest.w), (0.0, 0.0));
    }
}
