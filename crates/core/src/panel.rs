//! Where everything goes in the quick settings' panel: the user's sections and tiles, arranged as the theme says, in pages when they
//! don't fit.
use crate::quick::{Place, Section};
use crate::theme::{Form, Ground, Mixer, Slide, Status, Theme, Tiles, own};

/// How high the rest is, px at 100 %: a screen's name over its slider, the volume mixer's button under it, the dots of the pages,
/// what is said over everything (in a line, or in a number), and the foot.
const NAME: f32 = 18.0;
const MIXER: f32 = 34.0;
const PAGES: f32 = 24.0;
const LINE: f32 = 24.0;
const NUMBER: f32 = 74.0;
const FOOT: f32 = 32.0;
const THEME: f32 = 44.0;
/// What a card has around the things of a section that are all in it.
const PAD: f32 = 5.0;

/// What there is to lay out.
#[derive(Clone, Copy, Debug)]
pub struct Asked<'a> {
    pub sections: &'a [Section],
    pub wide: usize,
    /// Each slider, and whether it has a name over it.
    pub sliders: &'a [bool],
    /// With the button of the volume mixer, which is the first one's.
    pub mixer: bool,
    pub small: usize,
    pub page: usize,
    /// In the edit mode a section with no tile is there too, for one to be put in; and there are so many to add, and that page
    /// of them shows.
    pub edits: bool,
    /// Over all of it, the way to the themes.
    pub themes: bool,
    pub more: usize,
    pub shelf: usize,
    /// As high as the panel can be.
    pub most: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// What is said over everything.
    Status,
    /// The way to the themes.
    Theme,
    /// The card behind all of a section. It comes before what is on it.
    Under(Section),
    Wide(usize),
    Name(usize),
    Slider(usize),
    Mixer,
    Small(usize),
    /// In the place of the tiles of a section with none.
    Empty(Section),
    /// The dots of the pages.
    Pages,
    /// What is said over the tiles there are to add, those, and the dots of their pages.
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

/// How the tiles there are to add are: as the small ones, unless those are in lines, which would take all the panel.
pub fn shelf(theme: &Theme) -> &Tiles {
    if theme.small.columns >= 4 { &theme.small } else { &own().small }
}

/// Where everything goes in a panel `wide` px wide. When the screen is too low for all of it the tiles to add go in pages first, and
/// then the small ones.
// ponytail: with seven screens to dim, on one 720 px high, it is still higher than there is room for. Then the sliders need
// pages too.
pub fn lay(theme: &Theme, wide: f32, scale: f32, asked: &Asked) -> Laid {
    let mut desk = Desk { theme, asked, wide, scale, stand: 0 };
    // (Pillars have the small tiles that come after them at their side.)
    let shown: Vec<Section> = asked.sections.iter().copied().filter(|section| desk.has(*section)).collect();
    if theme.sliders.form == Slide::Pillar && asked.small > 0 && shown.windows(2).any(|two| two == [Section::Sliders, Section::Small]) {
        desk.stand = asked.sliders.len();
    }
    let columns = theme.small.columns;
    // (So many rows for that many tiles, and never fewer than the pillars take.)
    let rows_of = |tiles: usize| (tiles + 2 * desk.stand).div_ceil(columns).max(2 * desk.stand.div_ceil(columns));
    let (mut rows, least) = (rows_of(asked.small.max(1)), rows_of(1));
    let mut racks = asked.more.div_ceil(shelf(theme).columns).max(1);
    loop {
        let laid = desk.lay(rows, racks);
        if laid.high <= asked.most || (racks == 1 && rows <= least) {
            return laid;
        }
        if racks > 1 { racks -= 1 } else { rows -= 1 }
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

    /// With so many rows of small tiles in a page, and of those to add.
    fn lay(&self, rows: usize, racks: usize) -> Laid {
        let (theme, asked) = (self.theme, self.asked);
        let (edge, gap, apart) = (self.px(theme.edge), self.px(theme.gap), self.px(theme.apart));
        let inner = self.wide - 2.0 * edge;
        let each = rows * theme.small.columns - 2 * self.stand;
        let (pages, page) = paged(asked.small, each, asked.page);
        let shelf_of = shelf(theme);
        let full = racks * shelf_of.columns;
        let (shelves, shelf) = paged(asked.more, full, asked.shelf);
        let mut to = Vec::new();
        let mut y = edge;
        if theme.status != Status::None {
            let high = self.px(if theme.status == Status::Line { LINE } else { NUMBER });
            to.push((What::Status, Place { x: edge, y, w: inner, h: high }));
            y += high;
        }
        if asked.themes {
            to.push((What::Theme, Place { x: edge, y, w: inner, h: self.px(THEME) }));
            y += self.px(THEME);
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
            let ground = match section {
                Section::Wide => theme.wide.ground,
                Section::Sliders if self.stand > 0 => Ground::Card,
                Section::Sliders => theme.sliders.ground,
                Section::Small | Section::Foot => theme.small.ground,
            };
            let (top, under) = (y, to.len());
            let pad = if ground == Ground::Group { self.px(PAD) } else { 0.0 };
            y += pad;
            let room = (edge + pad, inner - 2.0 * pad);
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
            y += pad;
            if ground == Ground::Group {
                to.insert(under, (What::Under(section), Place { x: edge, y: top, w: inner, h: y - top }));
            }
            if (section == Section::Small || stood) && pages > 1 {
                to.push((What::Pages, Place { x: edge, y, w: inner, h: self.px(PAGES) }));
                y += self.px(PAGES);
            }
            if stood && section == Section::Sliders && asked.mixer && theme.sliders.mixer != Mixer::None {
                y = self.mixer(&mut to, y + gap) - gap;
            }
        }
        if asked.more > 0 {
            if y > edge {
                y += apart;
            }
            to.push((What::Add, Place { x: edge, y, w: inner, h: self.px(NAME) }));
            y += self.px(NAME) + self.px(8.0);
            let shown = shelf * full..asked.more.min((shelf + 1) * full);
            y = self.tiles(&mut to, shelf_of, (edge, inner), y, shown, (full.min(asked.more), 0), What::More);
            if shelves > 1 {
                to.push((What::Shelves, Place { x: edge, y, w: inner, h: self.px(PAGES) }));
                y += self.px(PAGES);
            }
        }
        // (A panel with nothing else has it all the same: there is always the way to the settings.)
        if asked.sections.contains(&Section::Foot) || to.iter().all(|(what, _)| *what == What::Status) {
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

    /// The button of the volume mixer, all along.
    fn mixer(&self, to: &mut Vec<(What, Place)>, y: f32) -> f32 {
        let edge = self.px(self.theme.edge);
        to.push((What::Mixer, Place { x: edge, y, w: self.wide - 2.0 * edge, h: self.px(MIXER) }));
        y + self.px(MIXER) + self.px(self.theme.gap)
    }

    /// Those tiles from `y` down, in rows, with `stand` pillars two rows high in the first places. The room is that of a full page
    /// (`most` of them): nothing moves from one to the other. Where that ends.
    fn tiles(&self, to: &mut Vec<(What, Place)>, tiles: &Tiles, room: (f32, f32), y: f32, shown: std::ops::Range<usize>, (most, stand): (usize, usize), one: fn(usize) -> What) -> f32 {
        let (columns, high) = (tiles.columns, self.px(tiles.high));
        // (Lines in one card are told apart by a line, not by a gap.)
        let gap = self.px(self.theme.gap);
        let step = high + if tiles.ground != Ground::Card && columns == 1 { 0.0 } else { gap };
        let taken = |cell: usize| {
            let (column, row) = (cell % columns, cell / columns);
            row / 2 * columns + column < stand
        };
        let (from, end) = (shown.start, shown.end);
        let mut cells = (0..).filter(|cell| !taken(*cell));
        for (at, n) in shown.enumerate() {
            let cell = cells.next().unwrap_or_default();
            // What says how it is has all the row for itself, if it is alone in it.
            let stretches = stand == 0 && matches!(tiles.form, Form::Beside | Form::Above | Form::Line);
            let many = if stretches { columns.min(end - from - at / columns * columns) } else { columns };
            let (x, w) = self.across(room, gap, cell % columns, many);
            to.push((one(n), Place { x, y: y + step * (cell / columns) as f32, w, h: high }));
        }
        let last = (0..).filter(|cell| !taken(*cell)).nth(most.saturating_sub(1)).unwrap_or_default() / columns + 1;
        y + step * last.max(2 * stand.div_ceil(columns)) as f32 - (step - high)
    }

    fn sliders(&self, to: &mut Vec<(What, Place)>, room: (f32, f32), mut y: f32) -> f32 {
        let (sliders, gap) = (&self.theme.sliders, self.px(self.theme.gap));
        let pillar = sliders.form == Slide::Pillar;
        let high = if pillar { 2.0 * self.px(self.theme.small.high) + gap } else { self.px(sliders.high) };
        let between = if sliders.ground == Ground::Card || pillar || matches!(sliders.form, Slide::Block | Slide::Notches | Slide::Dial) { gap } else { 0.0 };
        let all = self.asked.sliders;
        for (row, those) in all.chunks(sliders.columns).enumerate() {
            if row > 0 {
                y += between;
            }
            let first = row * sliders.columns;
            if sliders.columns == 1 && !sliders.is_named() && those == [true] {
                to.push((What::Name(first), Place { x: room.0, y, w: room.1, h: self.px(NAME) }));
                y += self.px(NAME);
            }
            let mixes = row == 0 && self.asked.mixer;
            let beside = mixes && sliders.mixer == Mixer::Beside && sliders.columns == 1;
            let side = high.min(self.px(56.0));
            for n in 0..those.len() {
                let (x, w) = self.across(room, gap, n, those.len());
                to.push((What::Slider(first + n), Place { x, y, w: if beside { w - side - gap } else { w }, h: high }));
            }
            if beside {
                to.push((What::Mixer, Place { x: room.0 + room.1 - side, y: y + ((high - side) / 2.0).round(), w: side, h: side }));
            }
            y += high;
            // (Right under the volume; or under all of them, if there are more in its row or they are in one card.)
            let under = if sliders.columns == 1 && sliders.ground != Ground::Group { row == 0 } else { first + those.len() == all.len() };
            if under && self.asked.mixer && sliders.mixer == Mixer::Under {
                y += between;
                to.push((What::Mixer, Place { x: room.0, y, w: room.1, h: self.px(MIXER) }));
                y += self.px(MIXER);
                if between == 0.0 && first + those.len() < all.len() || between == 0.0 && sliders.ground != Ground::Group {
                    y += gap;
                }
            }
        }
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::all;

    const SECTIONS: [Section; 4] = [Section::Wide, Section::Sliders, Section::Small, Section::Foot];
    const ASKED: Asked = Asked { sections: &SECTIONS, wide: 4, sliders: &[false, false], mixer: true, themes: false, small: 8, page: 0, edits: false, more: 0, shelf: 0, most: 1000.0 };
    const WIDE: f32 = 360.0;
    const PLAIN: Asked = Asked { mixer: false, ..ASKED };

    fn at(laid: &Laid, what: What) -> Option<Place> {
        laid.places.iter().find(|(w, _)| *w == what).map(|(_, at)| *at)
    }

    /// Everything within the margins, and nothing over anything else but on its card.
    fn sound(theme: &Theme, laid: &Laid, scale: f32, when: &str) {
        let edge = (theme.edge * scale).round();
        for (n, (what, a)) in laid.places.iter().enumerate() {
            assert!(a.w > 0.0 && a.x >= edge && a.x + a.w <= WIDE * scale - edge && a.y >= edge && a.y + a.h <= laid.high - edge, "{}, {when}: {what:?} {a:?} in {}", theme.id, laid.high);
            for (other, b) in &laid.places[n + 1..] {
                let apart = a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                let holds = matches!(what, What::Under(_)) && a.x <= b.x && a.y <= b.y && a.x + a.w >= b.x + b.w && a.y + a.h >= b.y + b.h;
                assert!(apart || holds, "{}, {when}: {what:?} {a:?} over {other:?} {b:?}", theme.id);
            }
        }
    }

    #[test]
    fn in_every_theme_all_there_is_has_its_place() {
        for theme in all() {
            for (wide, small, sliders) in [(4, 8, &[false, false][..]), (1, 1, &[false]), (0, 5, &[]), (3, 0, &[false, true, true]), (2, 25, &[false, true, true, true, true]), (0, 0, &[])] {
                for (edits, more) in [(false, 0), (true, 0), (true, 13)] {
                    for scale in [1.0, 1.25, 1.5] {
                        let sections = theme.ordered(&SECTIONS);
                        let asked = Asked { sections: &sections, wide, small, sliders, mixer: !sliders.is_empty(), edits, more, most: f32::MAX, ..ASKED };
                        let laid = lay(theme, WIDE * scale, scale, &asked);
                        sound(theme, &laid, scale, &format!("{wide} {small} {sliders:?} {edits} {more}"));
                        let many = |of: fn(&What) -> bool| laid.places.iter().filter(|(what, _)| of(what)).count();
                        assert_eq!([many(|w| matches!(w, What::Wide(_))), many(|w| matches!(w, What::Small(_))), many(|w| matches!(w, What::Slider(_))), many(|w| matches!(w, What::More(_)))], [wide, small, sliders.len(), more], "{}", theme.id);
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
    fn a_low_screen_puts_those_to_add_in_pages_before_the_small_ones() {
        let asked = Asked { edits: true, more: 12, ..ASKED };
        let whole = lay(own(), WIDE, 1.0, &Asked { most: f32::MAX, ..asked });
        let low = lay(own(), WIDE, 1.0, &Asked { most: whole.high - 1.0, ..asked });
        assert_eq!((whole.shelves, whole.pages, low.shelves, low.pages), (1, 1, 2, 1));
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
        let laid = lay(own(), WIDE, 1.0, &Asked { sections: &[Section::Foot, Section::Small, Section::Sliders, Section::Wide], ..PLAIN });
        sound(own(), &laid, 1.0, "own");
        let tops = [What::Small(0), What::Slider(0), What::Wide(0), What::Foot].map(|w| at(&laid, w).map(|p| p.y));
        assert!(tops.is_sorted() && tops[0] == Some(18.0), "{tops:?}");
    }

    #[test]
    fn a_section_with_nothing_leaves_no_hole() {
        let without = lay(own(), WIDE, 1.0, &Asked { sections: &[Section::Wide, Section::Small, Section::Foot], ..PLAIN });
        assert_eq!(lay(own(), WIDE, 1.0, &Asked { sliders: &[], ..PLAIN }), without);
    }

    #[test]
    fn an_empty_panel_still_has_its_foot() {
        let laid = lay(own(), WIDE, 1.0, &Asked { sections: &[], ..PLAIN });
        assert_eq!((laid.places.len(), at(&laid, What::Foot).map(|p| p.y)), (1, Some(18.0)));
    }

    #[test]
    fn a_wide_one_alone_has_the_row_for_itself() {
        let laid = lay(own(), WIDE, 1.0, &Asked { wide: 3, ..PLAIN });
        assert_eq!([0, 2].map(|n| at(&laid, What::Wide(n)).map(|p| p.w)), [Some(158.0), Some(324.0)]);
    }

    #[test]
    fn the_mixers_button_is_under_the_volume() {
        let laid = lay(own(), WIDE, 1.0, &Asked { mixer: true, ..PLAIN });
        sound(own(), &laid, 1.0, "own");
        let tops = [What::Slider(0), What::Mixer, What::Slider(1)].map(|w| at(&laid, w).map(|p| p.y));
        assert!(tops.is_sorted() && tops[0].is_some() && laid.high == lay(own(), WIDE, 1.0, &PLAIN).high + MIXER + 8.0, "{tops:?}");
    }

    #[test]
    fn with_no_room_the_small_ones_go_in_pages() {
        let asked = Asked { small: 15, ..PLAIN };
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
        let asked = Asked { sections: &[Section::Wide, Section::Small, Section::Foot], more: 7, ..PLAIN };
        let laid = lay(own(), WIDE, 1.0, &asked);
        sound(own(), &laid, 1.0, "own");
        let tops = [What::Small(7), What::Add, What::More(0), What::More(6), What::Foot].map(|w| at(&laid, w).map(|p| p.y));
        assert!(tops.is_sorted() && tops.iter().all(Option::is_some), "{tops:?}");
    }

    #[test]
    fn with_no_room_the_tiles_to_add_go_in_pages_before_the_users() {
        let asked = Asked { sections: &[Section::Wide, Section::Small, Section::Foot], more: 7, ..PLAIN };
        let all = lay(own(), WIDE, 1.0, &asked);
        let paged = lay(own(), WIDE, 1.0, &Asked { most: all.high - 1.0, shelf: 5, ..asked });
        sound(own(), &paged, 1.0, "own");
        assert_eq!((paged.shelves, paged.shelf, paged.pages, at(&paged, What::More(6)).is_some()), (2, 1, 1, true));
        let low = lay(own(), WIDE, 1.0, &Asked { most: 450.0, ..asked });
        sound(own(), &low, 1.0, "own");
        assert!(low.high <= 450.0 && (low.shelves, low.pages) == (2, 2), "{low:?}");
    }

    #[test]
    fn a_tile_in_the_hand_goes_to_the_nearest_place() {
        let laid = lay(own(), WIDE, 1.0, &Asked { wide: 3, ..PLAIN });
        let wide = || laid.places.iter().filter_map(|(what, at)| if let What::Wide(n) = what { Some((*n, *at)) } else { None });
        let to = [(0.0, 0.0), (300.0, 40.0), (100.0, 100.0), (900.0, 150.0), (100.0, 900.0)].map(|at| crate::quick::nearest(wide(), at, 20.0));
        assert_eq!(to, [Some(0), Some(1), Some(2), Some(2), None]);
    }

    #[test]
    fn edited_an_empty_section_has_a_place_for_one() {
        for (wide, small) in [(0, 8), (4, 0), (0, 0)] {
            let laid = lay(own(), WIDE, 1.0, &Asked { wide, small, more: 5, edits: true, ..PLAIN });
            sound(own(), &laid, 1.0, "own");
            assert_eq!([Section::Wide, Section::Small].map(|of| at(&laid, What::Empty(of)).is_some()), [wide == 0, small == 0]);
            assert!(!lay(own(), WIDE, 1.0, &Asked { wide, small, ..PLAIN }).places.iter().any(|(what, _)| matches!(what, What::Empty(_))));
        }
    }
}
