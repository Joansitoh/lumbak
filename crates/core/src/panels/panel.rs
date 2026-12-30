//! Where everything goes in the quick settings' panel: the user's sections and tiles, arranged as the theme says, in pages when they
//! don't fit.
use crate::quick::{Place, Section};
use crate::theme::{Form, Slide, Theme, Tiles, own};

/// From the panel's edge, between two things, and between two sections, px at 100 %.
pub const EDGE: f32 = 18.0;
pub const GAP: f32 = 8.0;
pub const APART: f32 = 14.0;
/// How high a slider is; and the rest: a screen's name over its slider, the dots of the pages, and the foot.
const SLIDER: f32 = 40.0;
const NAME: f32 = 18.0;
const PAGES: f32 = 24.0;
const FOOT: f32 = 32.0;
const OFFER: f32 = 44.0;

/// What there is to lay out.
#[derive(Clone, Copy, Debug)]
pub struct Asked<'a> {
    pub sections: &'a [Section],
    /// A new version of lumbak waits: it is said over all the rest.
    pub offer: bool,
    pub wide: usize,
    /// Each slider, and whether it has a name over it.
    pub sliders: &'a [bool],
    pub small: usize,
    pub page: usize,
    /// In the edit mode what can be done in it is said over everything, and a section with no tile is there too, for one to be put in;
    /// and there are so many to add, and that page of them shows.
    pub edits: bool,
    pub more: usize,
    pub shelf: usize,
    /// As high as the panel can be.
    pub most: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Offer,
    /// What can be done in the edit mode.
    Hint,
    Wide(usize),
    Name(usize),
    Slider(usize),
    Small(usize),
    /// What is playing, where the panel is [loose](Theme::loose).
    Playing,
    /// In the place of the tiles of a section with none.
    Empty(Section),
    /// The dots of the pages.
    Pages,
    /// What is said over the tiles there are to add, those, and the dots of their pages, at the end of what is said.
    Add,
    More(usize),
    Shelves,
    Foot,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Laid {
    /// From the panel's top, down.
    pub places: Vec<(What, Place)>,
    pub high: f32,
    /// How many pages the small ones take, and which one shows.
    pub pages: usize,
    pub page: usize,
    /// How many go in a page.
    pub each: usize,
    /// And of the tiles there are to add.
    pub shelves: usize,
    pub shelf: usize,
}

/// How the tiles there are to add are: as the small ones, unless those say no name, for nobody has seen these yet.
pub fn shelf(theme: &Theme) -> &Tiles {
    if theme.small.form == Form::Icon { &own().small } else { &theme.small }
}

/// In a loose panel: from its sides to its modules, and between two of them.
const AIR: f32 = 10.0;
const BETWEEN: f32 = 12.0;

/// Where everything goes in a panel `wide` px wide. The tiles to add are one row, in pages; and so are
/// the small ones when the screen is too low for all of it.
// ponytail: with seven screens to dim, on one 720 px high, it is still higher than there is room for. Then the sliders need
// pages too.
pub fn lay(theme: &Theme, wide: f32, scale: f32, asked: &Asked) -> Laid {
    let mut desk = Desk { theme, asked, wide, scale, stand: 0 };
    if theme.loose && !asked.edits {
        return desk.loose();
    }
    // (Pillars have the small tiles that come after them at their side.)
    let shown: Vec<Section> = asked.sections.iter().copied().filter(|section| desk.has(*section)).collect();
    if theme.sliders.form == Slide::Pillar && asked.small > 0 && shown.windows(2).any(|two| two == [Section::Sliders, Section::Small]) {
        desk.stand = asked.sliders.len();
    }
    let columns = theme.small.columns;
    // (So many rows for that many tiles, and never fewer than the pillars take.)
    let rows_of = |tiles: usize| (tiles + 2 * desk.stand).div_ceil(columns).max(2 * desk.stand.div_ceil(columns));
    let (mut rows, least) = (rows_of(asked.small.max(1)), rows_of(1));
    loop {
        let laid = desk.lay(rows);
        if laid.high <= asked.most || rows <= least {
            return laid;
        }
        rows -= 1;
    }
}

struct Desk<'a> {
    theme: &'a Theme,
    asked: &'a Asked<'a>,
    wide: f32,
    scale: f32,
    /// How many pillars stand among the small tiles.
    stand: usize,
}

/// How many of `all` go in pages of `each`: how many pages those are, and which one shows.
fn paged(all: usize, each: usize, page: usize) -> (usize, usize) {
    let pages = all.div_ceil(each.max(1)).max(1);
    (pages, page.min(pages - 1))
}

impl Desk<'_> {
    fn px(&self, v: f32) -> f32 {
        (v * self.scale).round()
    }

    fn has(&self, section: Section) -> bool {
        match section {
            Section::Wide => self.asked.wide > 0 || self.asked.edits,
            Section::Sliders => !self.asked.sliders.is_empty(),
            Section::Small => self.asked.small > 0 || self.asked.edits,
            Section::Foot => false,
        }
    }

    /// The `n`th of `of` in a row between those two: its left, and how wide it is. (The rounding of each goes to the next, not to
    /// the end of the row.)
    fn across(&self, (left, inner): (f32, f32), gap: f32, n: usize, of: usize) -> (f32, f32) {
        let from = |n: usize| ((inner + gap) * n as f32 / of as f32).round();
        (left + from(n), from(n + 1) - from(n) - gap)
    }

    /// Each module by itself on a grid of four: what is playing takes two by two at the right, and by it go the wide tiles, with two of the
    /// small ones after each of the first two; then the sliders, and the rest of the small ones, in pages if the screen is too low.
    // ponytail: the order is this one, whatever the sections' own is.
    fn loose(&self) -> Laid {
        let asked = self.asked;
        let (edge, gap, foot) = (self.px(AIR), self.px(BETWEEN), self.px(FOOT));
        let cell = ((self.wide - 2.0 * edge - 3.0 * gap) / 4.0).floor();
        let many = |section: Section, all: usize| if asked.sections.contains(&section) { all } else { 0 };
        let (wide, small) = (many(Section::Wide, asked.wide), many(Section::Small, asked.small));
        let mut to = Vec::new();
        let mut y = edge;
        if asked.offer {
            to.push((What::Offer, Place { x: edge, y, w: self.wide - 2.0 * edge, h: self.px(OFFER) }));
            y += self.px(OFFER) + gap;
        }
        let at = |y: f32, (row, column): (usize, usize), (w, h): (usize, usize)| {
            let long = |of: usize| cell * of as f32 + gap * (of - 1) as f32;
            Place { x: edge + (cell + gap) * column as f32, y: y + (cell + gap) * row as f32, w: long(w), h: long(h) }
        };
        to.push((What::Playing, at(y, (0, 2), (2, 2))));
        // (Which cells are taken, row by row.)
        let mut rows = vec![[false, false, true, true]; 2];
        let mut next = |across: usize, more: bool| loop {
            let free = rows.iter().enumerate().find_map(|(n, row)| Some((n, (0..=4 - across).find(|from| row[*from..from + across].iter().all(|cell| !cell))?)));
            match free {
                Some((row, column)) => {
                    rows[row][column..column + across].fill(true);
                    return Some((row, column));
                }
                None if more => rows.push([false; 4]),
                None => return None,
            }
        };
        let (mut first, mut last) = (0, 1);
        for n in 0..wide {
            let Some(cell) = next(2, true) else { break };
            last = last.max(cell.0);
            to.push((What::Wide(n), at(y, cell, (2, 1))));
            for _ in 0..if n < 2 { 2.min(small - first) } else { 0 } {
                let Some(cell) = next(1, true) else { break };
                last = last.max(cell.0);
                to.push((What::Small(first), at(y, cell, (1, 1))));
                first += 1;
            }
        }
        while first < small && let Some(cell) = next(1, false) {
            to.push((What::Small(first), at(y, cell, (1, 1))));
            first += 1;
        }
        y += (cell + gap) * (last + 1) as f32;
        for n in 0..many(Section::Sliders, asked.sliders.len()) {
            to.push((What::Slider(n), at(y, (0, 0), (4, 1))));
            y += cell + gap;
        }
        // What is left of the small ones, in as many rows as there is room for.
        let rest = small - first;
        let left = asked.most - y - foot - edge;
        let fit = |rows: usize, more: f32| rows as f32 * (cell + gap) + more <= left;
        let all = rest.div_ceil(4);
        let shown = (1..=all).rev().find(|rows| fit(*rows, if *rows < all { self.px(PAGES) } else { 0.0 })).unwrap_or(1);
        let each = (shown * 4).max(1);
        let (pages, page) = paged(rest, each, asked.page);
        for (n, one) in (page * each..rest.min((page + 1) * each)).enumerate() {
            to.push((What::Small(first + one), at(y, (n / 4, n % 4), (1, 1))));
        }
        y += (cell + gap) * shown.min(all) as f32;
        if pages > 1 {
            to.push((What::Pages, Place { x: edge, y: y - gap, w: self.wide - 2.0 * edge, h: self.px(PAGES) }));
            y += self.px(PAGES);
        }
        to.push((What::Foot, Place { x: edge, y, w: self.wide - 2.0 * edge, h: foot }));
        Laid { places: to, high: y + foot + edge, pages, page, each, shelves: 1, shelf: 0 }
    }

    /// With so many rows of small tiles in a page.
    fn lay(&self, rows: usize) -> Laid {
        let (theme, asked) = (self.theme, self.asked);
        let (edge, gap, apart) = (self.px(EDGE), self.px(GAP), self.px(APART));
        let inner = self.wide - 2.0 * edge;
        let each = rows * theme.small.columns - 2 * self.stand;
        let (pages, page) = paged(asked.small, each, asked.page);
        let shelf_of = shelf(theme);
        // (With nothing else in its panel to give room to, two rows of them.)
        let full = shelf_of.columns * if theme.loose { 2 } else { 1 };
        let (shelves, shelf) = paged(asked.more, full, asked.shelf);
        let mut to = Vec::new();
        let mut y = edge;
        if asked.offer {
            to.push((What::Offer, Place { x: edge, y, w: inner, h: self.px(OFFER) }));
            y += self.px(OFFER);
        }
        if asked.edits {
            to.push((What::Hint, Place { x: edge, y, w: inner, h: self.px(NAME) }));
            y += self.px(NAME);
        }
        let mut stood = false;
        for section in asked.sections.iter().copied().filter(|section| self.has(*section)) {
            // (Those that were laid beside the pillars.)
            if section == Section::Small && stood {
                continue;
            }
            if y > edge {
                y += apart;
            }
            let room = (edge, inner);
            match section {
                Section::Wide if asked.wide == 0 => y = self.empty(&mut to, section, y, room),
                Section::Small if asked.small == 0 => y = self.empty(&mut to, section, y, room),
                Section::Wide => y = self.tiles(&mut to, &theme.wide, room, y, 0..asked.wide, (asked.wide, 0), What::Wide),
                Section::Small => {
                    let shown = page * each..asked.small.min((page + 1) * each);
                    y = self.tiles(&mut to, &theme.small, room, y, shown, (each.min(asked.small), 0), What::Small);
                }
                Section::Sliders if self.stand > 0 => {
                    stood = true;
                    let (columns, step) = (theme.small.columns, self.px(theme.small.high) + gap);
                    for n in 0..self.stand {
                        let (x, w) = self.across(room, gap, n % columns, columns);
                        to.push((What::Slider(n), Place { x, y: y + 2.0 * step * (n / columns) as f32, w, h: 2.0 * step - gap }));
                    }
                    let shown = page * each..asked.small.min((page + 1) * each);
                    y = self.tiles(&mut to, &theme.small, room, y, shown, (each.min(asked.small), self.stand), What::Small);
                }
                Section::Sliders => y = self.sliders(&mut to, room, y),
                Section::Foot => {}
            }
            if (section == Section::Small || stood) && pages > 1 {
                to.push((What::Pages, Place { x: edge, y, w: inner, h: self.px(PAGES) }));
                y += self.px(PAGES);
            }
        }
        if asked.more > 0 {
            if y > edge {
                y += apart;
            }
            let (name, dots) = (self.px(NAME), if shelves > 1 { self.px(PAGES) * shelves as f32 } else { 0.0 });
            to.push((What::Add, Place { x: edge, y, w: inner - dots, h: name }));
            if shelves > 1 {
                to.push((What::Shelves, Place { x: edge + inner - dots, y: y - ((self.px(PAGES) - name) / 2.0).round(), w: dots, h: self.px(PAGES) }));
            }
            y += name + self.px(8.0);
            let shown = shelf * full..asked.more.min((shelf + 1) * full);
            y = self.tiles(&mut to, shelf_of, (edge, inner), y, shown, (full.min(asked.more), 0), What::More);
        }
        // (A panel with nothing else has it all the same: there is always the way to the settings.)
        if asked.sections.contains(&Section::Foot) || to.iter().all(|(what, _)| *what == What::Offer) {
            if y > edge {
                y += apart;
            }
            to.push((What::Foot, Place { x: edge, y, w: inner, h: self.px(FOOT) }));
            y += self.px(FOOT);
        }
        Laid { places: to, high: y + edge, pages, page, each, shelves, shelf }
    }

    fn empty(&self, to: &mut Vec<(What, Place)>, section: Section, y: f32, (x, w): (f32, f32)) -> f32 {
        let h = self.px(56.0);
        to.push((What::Empty(section), Place { x, y, w, h }));
        y + h
    }

    /// Those tiles from `y` down, in rows, with `stand` pillars two rows high in the first places. The room is that of a full page
    /// (`most` of them): nothing moves from one to the other. Where that ends.
    fn tiles(&self, to: &mut Vec<(What, Place)>, tiles: &Tiles, room: (f32, f32), y: f32, shown: std::ops::Range<usize>, (most, stand): (usize, usize), one: fn(usize) -> What) -> f32 {
        let (columns, high) = (tiles.columns, self.px(tiles.high));
        let gap = self.px(GAP);
        let step = high + gap;
        let taken = |cell: usize| {
            let (column, row) = (cell % columns, cell / columns);
            row / 2 * columns + column < stand
        };
        let (from, end) = (shown.start, shown.end);
        let mut cells = (0..).filter(|cell| !taken(*cell));
        for (at, n) in shown.enumerate() {
            let cell = cells.next().unwrap_or_default();
            // What says how it is has all the row for itself, if it is alone in it.
            let stretches = stand == 0 && tiles.tells();
            let many = if stretches { columns.min(end - from - at / columns * columns) } else { columns };
            let (x, w) = self.across(room, gap, cell % columns, many);
            to.push((one(n), Place { x, y: y + step * (cell / columns) as f32, w, h: high }));
        }
        let last = (0..).filter(|cell| !taken(*cell)).nth(most.saturating_sub(1)).unwrap_or_default() / columns + 1;
        y + step * last.max(2 * stand.div_ceil(columns)) as f32 - (step - high)
    }

    fn sliders(&self, to: &mut Vec<(What, Place)>, room: (f32, f32), mut y: f32) -> f32 {
        let (gap, all) = (self.px(GAP), self.asked.sliders);
        let pillar = self.theme.sliders.form == Slide::Pillar;
        let (columns, high) = if pillar { (self.theme.small.columns, 2.0 * self.px(self.theme.small.high) + gap) } else { (1, self.px(if self.theme.sliders.form == Slide::Module { 72.0 } else { SLIDER })) };
        // (A bar is less high than its row; the rest are all of it.)
        let between = if self.theme.sliders.form == Slide::Bar { 0.0 } else { gap };
        for (row, those) in all.chunks(columns).enumerate() {
            if row > 0 {
                y += between;
            }
            let first = row * columns;
            if !matches!(self.theme.sliders.form, Slide::Pillar | Slide::Module) && those == [true] {
                to.push((What::Name(first), Place { x: room.0, y, w: room.1, h: self.px(NAME) }));
                y += self.px(NAME);
            }
            for n in 0..those.len() {
                let (x, w) = self.across(room, gap, n, those.len());
                to.push((What::Slider(first + n), Place { x, y, w, h: high }));
            }
            y += high;
        }
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::all;

    const SECTIONS: [Section; 4] = [Section::Wide, Section::Sliders, Section::Small, Section::Foot];
    const ASKED: Asked = Asked { sections: &SECTIONS, offer: false, wide: 4, sliders: &[false, false], small: 8, page: 0, edits: false, more: 0, shelf: 0, most: 1000.0 };
    const WIDE: f32 = 360.0;

    fn at(laid: &Laid, what: What) -> Option<Place> {
        laid.places.iter().find(|(w, _)| *w == what).map(|(_, at)| *at)
    }

    /// Everything within the margins, and nothing over anything else.
    fn sound(theme: &Theme, laid: &Laid, scale: f32, when: &str) {
        let edge = (EDGE * scale).round();
        for (n, (what, a)) in laid.places.iter().enumerate() {
            assert!(a.w > 0.0 && a.x >= edge && a.x + a.w <= WIDE * scale - edge && a.y >= edge && a.y + a.h <= laid.high - edge, "{}, {when}: {what:?} {a:?} in {}", theme.id, laid.high);
            for (other, b) in &laid.places[n + 1..] {
                let apart = a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                assert!(apart, "{}, {when}: {what:?} {a:?} over {other:?} {b:?}", theme.id);
            }
        }
    }

    /// The panel grows by it at its top, and the rest is as far from the foot as it was; on a low screen it takes its room as any other.
    #[test]
    fn what_says_a_new_version_waits_moves_nothing_else() {
        for theme in all() {
            let (without, with) = (lay(theme, WIDE, 1.0, &ASKED), lay(theme, WIDE, 1.0, &Asked { offer: true, ..ASKED }));
            sound(theme, &with, 1.0, "with an offer");
            assert_eq!(with.places[0].0, What::Offer);
            let up = |laid: &Laid, from: usize| laid.places[from..].iter().map(|(what, at)| (*what, at.x, laid.high - at.y)).collect::<Vec<_>>();
            assert_eq!(up(&without, 0), up(&with, 1), "{}", theme.id);
            let low = Asked { offer: true, small: 25, most: with.high, ..ASKED };
            assert!(lay(theme, WIDE, 1.0, &low).high <= with.high, "{}", theme.id);
        }
        assert!(at(&lay(own(), WIDE, 1.0, &Asked { sections: &[], offer: true, wide: 0, sliders: &[], small: 0, ..ASKED }), What::Foot).is_some());
    }

    #[test]
    fn in_every_theme_all_there_is_has_its_place() {
        for theme in all() {
            for (wide, small, sliders) in [(4, 8, &[false, false][..]), (1, 1, &[false]), (0, 5, &[]), (3, 0, &[false, true, true]), (2, 25, &[false, true, true, true, true]), (0, 0, &[])] {
                for (edits, more) in [(false, 0), (true, 0), (true, 13)] {
                    for scale in [1.0, 1.25, 1.5] {
                        let sections = theme.ordered(&SECTIONS);
                        let asked = Asked { sections: &sections, wide, small, sliders, edits, more, most: f32::MAX, ..ASKED };
                        let laid = lay(theme, WIDE * scale, scale, &asked);
                        sound(theme, &laid, scale, &format!("{wide} {small} {sliders:?} {edits} {more}"));
                        let many = |of: fn(&What) -> bool| laid.places.iter().filter(|(what, _)| of(what)).count();
                        assert_eq!([many(|w| matches!(w, What::Wide(_))), many(|w| matches!(w, What::Small(_))), many(|w| matches!(w, What::Slider(_))), many(|w| matches!(w, What::More(_)))], [wide, small, sliders.len(), more.min(shelf(theme).columns)], "{}", theme.id);
                    }
                }
            }
        }
    }

    #[test]
    fn in_every_theme_what_does_not_fit_goes_in_pages() {
        for theme in all() {
            let sections = theme.ordered(&SECTIONS);
            let whole = lay(theme, WIDE, 1.0, &Asked { sections: &sections, small: 25, most: f32::MAX, ..ASKED });
            let asked = Asked { sections: &sections, small: 25, most: whole.high - 1.0, ..ASKED };
            let first = lay(theme, WIDE, 1.0, &asked);
            assert!(whole.pages == 1 && first.high < whole.high && first.pages > 1, "{}: {}", theme.id, first.high);
            let mut seen = 0;
            for page in 0..first.pages {
                let laid = lay(theme, WIDE, 1.0, &Asked { page, ..asked });
                sound(theme, &laid, 1.0, "in pages");
                assert_eq!(laid.high, first.high, "{}: every page is as high", theme.id);
                seen += laid.places.iter().filter(|(what, _)| matches!(what, What::Small(_))).count();
            }
            assert_eq!(seen, 25, "{}", theme.id);
        }
    }

    #[test]
    fn those_to_add_are_one_row_in_pages_and_each_is_seen_once() {
        let asked = Asked { edits: true, more: 10, ..ASKED };
        let pages: Vec<Laid> = (0..3).map(|shelf| lay(own(), WIDE, 1.0, &Asked { shelf, ..asked })).collect();
        let seen = |laid: &Laid| laid.places.iter().filter_map(|(what, _)| if let What::More(n) = what { Some(*n) } else { None }).collect::<Vec<_>>();
        assert_eq!(pages.iter().flat_map(seen).collect::<Vec<_>>(), (0..10).collect::<Vec<_>>());
        assert!(pages.iter().all(|laid| (laid.shelves, laid.pages, laid.high) == (3, 1, pages[0].high)));
        assert_eq!(at(&lay(own(), WIDE, 1.0, &Asked { most: 0.0, page: 9, shelf: 9, ..asked }), What::Small(4)).map(|at| at.x), Some(18.0));
    }

    #[test]
    fn with_nothing_chosen_there_is_the_foot() {
        for theme in all() {
            let laid = lay(theme, WIDE, 1.0, &Asked { sections: &[], ..ASKED });
            assert!(at(&laid, What::Foot).is_some());
        }
    }

    // Lumbak's own, which the rest start from.

    #[test]
    fn the_sections_go_in_the_users_order_and_the_foot_last() {
        let laid = lay(own(), WIDE, 1.0, &Asked { sections: &[Section::Foot, Section::Small, Section::Sliders, Section::Wide], ..ASKED });
        sound(own(), &laid, 1.0, "own");
        let tops = [What::Small(0), What::Slider(0), What::Wide(0), What::Foot].map(|w| at(&laid, w).map(|p| p.y));
        assert!(tops.is_sorted() && tops[0] == Some(18.0), "{tops:?}");
    }

    #[test]
    fn a_section_with_nothing_leaves_no_hole() {
        let without = lay(own(), WIDE, 1.0, &Asked { sections: &[Section::Wide, Section::Small, Section::Foot], ..ASKED });
        assert_eq!(lay(own(), WIDE, 1.0, &Asked { sliders: &[], ..ASKED }), without);
    }

    #[test]
    fn an_empty_panel_still_has_its_foot() {
        let laid = lay(own(), WIDE, 1.0, &Asked { sections: &[], ..ASKED });
        assert_eq!((laid.places.len(), at(&laid, What::Foot).map(|p| p.y)), (1, Some(18.0)));
    }

    #[test]
    fn a_wide_one_alone_has_the_row_for_itself() {
        let laid = lay(own(), WIDE, 1.0, &Asked { wide: 3, ..ASKED });
        assert_eq!([0, 2].map(|n| at(&laid, What::Wide(n)).map(|p| p.w)), [Some(158.0), Some(324.0)]);
    }

    #[test]
    fn with_no_room_the_small_ones_go_in_pages() {
        let asked = Asked { small: 15, ..ASKED };
        let all = lay(own(), WIDE, 1.0, &asked);
        assert_eq!((all.pages, all.high <= asked.most), (1, true));
        let paged = lay(own(), WIDE, 1.0, &Asked { most: all.high - 1.0, ..asked });
        sound(own(), &paged, 1.0, "own");
        assert_eq!(paged.pages, 2);
        let low = lay(own(), WIDE, 1.0, &Asked { most: 420.0, page: 9, ..asked });
        sound(own(), &low, 1.0, "own");
        assert!(low.high <= 420.0 && low.pages == 4, "{low:?}");
        // A page past the last is the last, with what is left over.
        assert_eq!((low.page, at(&low, What::Small(14)).is_some(), at(&low, What::Small(11))), (3, true, None));
        assert_eq!(low.high, lay(own(), WIDE, 1.0, &Asked { most: 420.0, ..asked }).high);
    }

    #[test]
    fn the_tiles_to_add_go_over_the_foot() {
        let asked = Asked { sections: &[Section::Wide, Section::Small, Section::Foot], more: 7, ..ASKED };
        let laid = lay(own(), WIDE, 1.0, &asked);
        sound(own(), &laid, 1.0, "own");
        let tops = [What::Small(7), What::Add, What::More(0), What::More(3), What::Foot].map(|w| at(&laid, w).map(|p| p.y));
        assert!(tops.is_sorted() && tops.iter().all(Option::is_some), "{tops:?}");
    }

    #[test]
    fn with_no_room_the_users_go_in_pages_too() {
        let asked = Asked { sections: &[Section::Wide, Section::Small, Section::Foot], more: 7, ..ASKED };
        let paged = lay(own(), WIDE, 1.0, &Asked { shelf: 5, ..asked });
        sound(own(), &paged, 1.0, "own");
        assert_eq!((paged.shelves, paged.shelf, paged.pages, at(&paged, What::More(6)).is_some()), (2, 1, 1, true));
        let low = lay(own(), WIDE, 1.0, &Asked { most: 450.0, ..asked });
        sound(own(), &low, 1.0, "own");
        assert!(low.high <= 450.0 && (low.shelves, low.pages) == (2, 2), "{low:?}");
    }

    #[test]
    fn a_tile_in_the_hand_goes_to_the_nearest_place() {
        let laid = lay(own(), WIDE, 1.0, &Asked { wide: 3, ..ASKED });
        let wide = || laid.places.iter().filter_map(|(what, at)| if let What::Wide(n) = what { Some((*n, *at)) } else { None });
        let to = [(0.0, 0.0), (300.0, 40.0), (100.0, 100.0), (900.0, 150.0), (100.0, 900.0)].map(|at| crate::quick::nearest(wide(), at, 20.0));
        assert_eq!(to, [Some(0), Some(1), Some(2), Some(2), None]);
    }

    #[test]
    fn edited_an_empty_section_has_a_place_for_one() {
        for (wide, small) in [(0, 8), (4, 0), (0, 0)] {
            let laid = lay(own(), WIDE, 1.0, &Asked { wide, small, more: 5, edits: true, ..ASKED });
            sound(own(), &laid, 1.0, "own");
            assert_eq!([Section::Wide, Section::Small].map(|of| at(&laid, What::Empty(of)).is_some()), [wide == 0, small == 0]);
            assert!(!lay(own(), WIDE, 1.0, &Asked { wide, small, ..ASKED }).places.iter().any(|(what, _)| matches!(what, What::Empty(_))));
        }
    }

    /// Nothing over anything else, all of it in the panel, and as high as there is room for.
    #[test]
    fn loose_each_thing_has_cells_of_its_own() {
        let theme = crate::theme::control();
        for (wide, small, sliders) in [(4, 8, &[false, false][..]), (1, 1, &[false]), (0, 5, &[]), (3, 0, &[false, true, true]), (2, 25, &[false]), (0, 0, &[]), (5, 3, &[false])] {
            for (offer, most) in [(false, f32::MAX), (true, f32::MAX), (false, 640.0)] {
                let asked = Asked { wide, small, sliders, offer, most, ..ASKED };
                let laid = lay(theme, WIDE, 1.0, &asked);
                for (n, (what, a)) in laid.places.iter().enumerate() {
                    assert!(a.x >= AIR && a.x + a.w <= WIDE - AIR && a.y >= AIR && a.y + a.h <= laid.high - AIR, "{what:?} {a:?}");
                    assert!(laid.places[n + 1..].iter().all(|(_, b)| a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y), "{what:?} {a:?} of {wide} {small}");
                }
                let mut seen: Vec<What> = (0..laid.pages).flat_map(|page| lay(theme, WIDE, 1.0, &Asked { page, ..asked }).places).map(|(what, _)| what).filter(|what| matches!(what, What::Small(_))).collect();
                seen.dedup();
                assert!((0..small).all(|n| seen.contains(&What::Small(n))), "{seen:?}");
            }
        }
        // As macOS has them: a capsule and two circles beside what is playing, and a capsule with two circles under it.
        let laid = lay(theme, WIDE, 1.0, &ASKED);
        let of = |what| at(&laid, what).map(|at| (at.x, at.y)).unwrap();
        assert_eq!([What::Wide(0), What::Small(0), What::Small(1), What::Playing].map(of), [(10.0, 10.0), (10.0, 98.0), (98.0, 98.0), (186.0, 10.0)]);
        assert_eq!([What::Wide(1), What::Small(2), What::Small(3)].map(of), [(10.0, 186.0), (186.0, 186.0), (274.0, 186.0)]);
    }
}
