//! The quick settings, what of them can be decided without Windows: which tiles there are and what each does, for both
//! the status pill's panel and Windows 10's; how that panel is laid out in sections, in pages when they don't fit; and
//! what its edit mode does to the user's tiles.

/// Something quick to reach. It switches, opens a list in the panel, or opens something of Windows'.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    // The wide ones: under their name they say how things are, and they have a list.
    Network,
    Bluetooth,
    Sound,
    Power,
    // The small ones that switch something, and are lit while it is on.
    Quiet,
    Dark,
    Awake,
    // The small ones that open something. Windows has no documented way to switch these from outside, or they are a
    // window of its own.
    Night,
    Saver,
    Airplane,
    Hotspot,
    Snip,
    Picker,
    Cast,
    Project,
    Access,
    Captions,
    Sharing,
    Settings,
}

impl Tile {
    /// All of them, by the names they have in the settings.
    pub const ALL: [(Tile, &'static str); 19] = [
        (Tile::Network, "network"),
        (Tile::Bluetooth, "bluetooth"),
        (Tile::Sound, "sound"),
        (Tile::Power, "power"),
        (Tile::Quiet, "quiet"),
        (Tile::Dark, "dark"),
        (Tile::Night, "night_light"),
        (Tile::Awake, "keep_awake"),
        (Tile::Snip, "screenshot"),
        (Tile::Picker, "color_picker"),
        (Tile::Cast, "cast"),
        (Tile::Project, "project"),
        (Tile::Saver, "energy_saver"),
        (Tile::Airplane, "airplane"),
        (Tile::Hotspot, "hotspot"),
        (Tile::Access, "accessibility"),
        (Tile::Captions, "captions"),
        (Tile::Sharing, "sharing"),
        (Tile::Settings, "windows_settings"),
    ];
    pub const WIDE: [Tile; 4] = [Tile::Network, Tile::Bluetooth, Tile::Sound, Tile::Power];
    /// The small ones until the user says otherwise.
    pub const FIRST: [Tile; 8] = [Tile::Quiet, Tile::Dark, Tile::Night, Tile::Awake, Tile::Snip, Tile::Picker, Tile::Cast, Tile::Project];

    pub fn is_wide(self) -> bool {
        Tile::WIDE.contains(&self)
    }

    /// Where Windows has what the tile is about. By address, never by keys (what was typed for it may end in the app in
    /// front), and never made of anything read. The colour picker is ours.
    pub fn page(self) -> Option<&'static str> {
        Some(match self {
            Tile::Network => NETWORKS,
            Tile::Bluetooth => "ms-settings:bluetooth",
            Tile::Sound => "ms-settings:sound",
            Tile::Power | Tile::Awake => "ms-settings:powersleep",
            Tile::Quiet => "ms-settings:quiethours",
            Tile::Dark => "ms-settings:colors",
            Tile::Night => "ms-settings:nightlight",
            Tile::Saver => "ms-settings:batterysaver",
            Tile::Airplane => "ms-settings:network-airplanemode",
            Tile::Hotspot => "ms-settings:network-mobilehotspot",
            Tile::Snip => "ms-screenclip:",
            Tile::Cast => "ms-settings-connectabledevices:devicediscovery",
            Tile::Project => "ms-settings-displays-topology:projection",
            Tile::Access => "ms-settings:easeofaccess-display",
            Tile::Captions => "ms-settings:easeofaccess-closedcaptioning",
            Tile::Sharing => "ms-settings:crossdevice",
            Tile::Settings => "ms-settings:",
            Tile::Picker => return None,
        })
    }
}

/// Windows' own list of networks, and the page of its settings.
pub const NETWORKS: &str = "ms-availablenetworks:";
pub const NETWORK: &str = "ms-settings:network-status";

/// How hard the PC may work, as Windows 11 has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Efficiency,
    Balanced,
    Performance,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Efficiency, Mode::Balanced, Mode::Performance];
}

/// What the PC has of what the tiles are about, and how it is. None: it has no such thing, or Windows doesn't say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub wifi: Option<bool>,
    pub bluetooth: Option<bool>,
    pub quiet: Option<bool>,
    pub dark: Option<bool>,
    pub awake: bool,
    pub mode: Option<Mode>,
    pub sound: bool,
    pub battery: bool,
}

/// What a press on a tile does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// Turns it on or off: that is how it will be.
    Switch(bool),
    /// Opens its list, or puts it away.
    List,
    Open(&'static str),
    /// Has the user take a colour of the screen.
    Pick,
}

impl State {
    /// Whether it is on: only of what really switches, and only while Windows says how it is.
    pub fn on(&self, tile: Tile) -> Option<bool> {
        match tile {
            Tile::Network => self.wifi,
            Tile::Bluetooth => self.bluetooth,
            Tile::Quiet => self.quiet,
            Tile::Dark => self.dark,
            Tile::Awake => Some(self.awake),
            _ => None,
        }
    }

    /// Whether the PC has what the tile is about.
    pub fn has(&self, tile: Tile) -> bool {
        match tile {
            Tile::Bluetooth => self.bluetooth.is_some(),
            Tile::Sound => self.sound,
            Tile::Saver => self.battery,
            Tile::Airplane => self.wifi.is_some() || self.bluetooth.is_some(),
            Tile::Hotspot => self.wifi.is_some(),
            _ => true,
        }
    }

    /// Whether it has a list to open in the panel.
    pub fn lists(&self, tile: Tile) -> bool {
        tile.is_wide() && (tile != Tile::Power || self.mode.is_some())
    }

    pub fn does(&self, tile: Tile) -> Does {
        match (self.on(tile), tile.page()) {
            (Some(on), _) => Does::Switch(!on),
            _ if self.lists(tile) => Does::List,
            (None, Some(page)) => Does::Open(page),
            (None, None) => Does::Pick,
        }
    }

    /// The tiles there are to add in the edit mode: what this PC has, of the sections that show, and the user hasn't.
    pub fn spare(&self, sections: &[Section], wide: &[Tile], small: &[Tile]) -> Vec<Tile> {
        let of = |tile: Tile| if tile.is_wide() { Section::Wide } else { Section::Small };
        Tile::ALL.iter().map(|(tile, _)| *tile).filter(|tile| self.has(*tile) && sections.contains(&of(*tile)) && !wide.contains(tile) && !small.contains(tile)).collect()
    }

    /// Of the tiles the user chose, those this PC has.
    pub fn there(&self, chosen: &[Tile]) -> Vec<Tile> {
        chosen.iter().copied().filter(|tile| self.has(*tile)).collect()
    }
}

/// What the edit mode does to the user's tiles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// It goes after the rest of its kind.
    Add(Tile),
    Away(Tile),
    /// Those of a kind that show go in this order.
    Order(Vec<Tile>),
}

impl Change {
    /// Done to the wide tiles and the small ones the user has. One this PC lacks keeps its place.
    pub fn done(&self, wide: &mut Vec<Tile>, small: &mut Vec<Tile>) {
        let of = match self {
            Change::Add(tile) | Change::Away(tile) => Some(tile),
            Change::Order(shown) => shown.first(),
        };
        let list = if of.is_some_and(|tile| tile.is_wide()) { wide } else { small };
        match self {
            Change::Add(tile) if list.contains(tile) => {}
            Change::Add(tile) => list.push(*tile),
            Change::Away(tile) => list.retain(|one| one != tile),
            Change::Order(shown) => crate::order::among(list, shown),
        }
    }
}

/// A part of the panel. The foot is always the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Wide,
    Sliders,
    Small,
    Foot,
}

impl Section {
    pub const ALL: [(Section, &'static str); 4] = [(Section::Wide, "wide"), (Section::Sliders, "sliders"), (Section::Small, "small"), (Section::Foot, "foot")];
}

/// How many go in a row, of the wide ones and the small.
pub const WIDE: usize = 2;
pub const SMALL: usize = 4;
/// The most rows a list has, and the fewest it is cut to when the panel doesn't fit.
pub const ROWS: usize = 7;
const FEWEST: usize = 2;

/// Sizes in px: the panel's width and its margin; between two tiles, and two sections; and how high each thing is.
#[derive(Clone, Copy, Debug)]
pub struct Sizes {
    pub panel: f32,
    pub edge: f32,
    pub gap: f32,
    pub apart: f32,
    pub wide: f32,
    /// A row of the open list, and its last one, which goes to Windows' own.
    pub row: f32,
    pub last: f32,
    /// A screen's name over its slider, and a slider.
    pub name: f32,
    pub slider: f32,
    pub small: f32,
    pub pages: f32,
    pub foot: f32,
}

/// What there is to lay out.
#[derive(Clone, Copy, Debug)]
pub struct Asked<'a> {
    pub sections: &'a [Section],
    pub wide: usize,
    /// The list that is open: what it is of (a wide tile, or a slider), and how many rows it has. It is under it.
    pub list: Option<(What, usize)>,
    /// It opens over that instead: in a panel whose foot stays where it is as it grows, so does what was clicked, and another click
    /// there shuts it.
    pub over: bool,
    /// Each slider, and whether it has a name over it.
    pub sliders: &'a [bool],
    /// Under the first of them there is the button of the volume mixer.
    pub mixer: bool,
    pub small: usize,
    pub page: usize,
    /// In the edit mode, how many tiles there are to add, and which page of them shows.
    pub more: usize,
    pub shelf: usize,
    /// As high as the panel can be.
    pub most: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Wide(usize),
    /// A row of the open list, by its place among those that show.
    Row(usize),
    Name(usize),
    Slider(usize),
    Mixer,
    Small(usize),
    /// The dots of the pages.
    Pages,
    /// What is said over the tiles there are to add, those, and the dots of their pages.
    Add,
    More(usize),
    Shelves,
    Foot,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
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

/// Where everything goes. When the screen is too low for all of it the tiles to add go in pages first, then the small ones,
/// and then the open list is cut.
// ponytail: with seven screens to dim, on one 720 px high, it is still higher than there is room for. Then the sliders need
// pages too.
pub fn lay(sizes: &Sizes, asked: &Asked) -> Laid {
    let mut rows = asked.small.div_ceil(SMALL).max(1);
    let mut racks = asked.more.div_ceil(SMALL).max(1);
    let mut list = asked.list.map_or(0, |(_, rows)| rows.min(ROWS));
    loop {
        let laid = with(sizes, asked, rows, racks, list);
        if laid.high <= asked.most || (racks == 1 && rows == 1 && list <= FEWEST) {
            return laid;
        }
        match () {
            _ if racks > 1 => racks -= 1,
            _ if rows > 1 => rows -= 1,
            _ => list -= 1,
        }
    }
}

/// A month goes under a panel `own` px high in `room`, with `rest` px besides its six weeks: whether it fits whole, and how high a week is
/// (from the `least` to a `whole` one) if it is there anyway.
pub fn under(own: f32, rest: f32, (least, whole): (f32, f32), room: f32) -> (bool, f32) {
    let free = room - own - rest;
    (free >= 6.0 * whole, (free / 6.0).floor().clamp(least, whole))
}

/// How many of `all` the small tiles go in a page of so many rows, how many pages those are, and which one shows.
fn paged(all: usize, rows: usize, page: usize) -> (usize, usize, usize) {
    let each = rows * SMALL;
    let pages = all.div_ceil(each).max(1);
    (each, pages, page.min(pages - 1))
}

/// Which of those places something whose middle is there is nearest to: where a tile in the hand goes. (They stay still
/// while it moves, so nothing trembles at a border.)
pub fn nearest(places: impl IntoIterator<Item = (usize, Place)>, x: f32, y: f32) -> Option<usize> {
    let out = |from: f32, long: f32, at: f32| (from - at).max(at - from - long).max(0.0);
    let far = |at: Place| out(at.x, at.w, x).hypot(out(at.y, at.h, y));
    places.into_iter().min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|(n, _)| n)
}

/// With so many rows of small tiles in a page, of those to add, and of the list.
fn with(s: &Sizes, asked: &Asked, rows: usize, racks: usize, list: usize) -> Laid {
    let inner = s.panel - 2.0 * s.edge;
    // (The rounding of each goes to the next, not to the end of the row.)
    let across = |n: usize, of: usize| {
        let from = |n: usize| ((inner + s.gap) * n as f32 / of as f32).round();
        (s.edge + from(n), from(n + 1) - from(n) - s.gap)
    };
    let mut places = Vec::new();
    let mut y = s.edge;
    let (each, pages, page) = paged(asked.small, rows, asked.page);
    let (_, shelves, shelf) = paged(asked.more, racks, asked.shelf);
    let mut put = |what, x: f32, y: f32, w: f32, h: f32| places.push((what, Place { x, y, w, h }));
    let of = asked.list.map(|(of, _)| of);
    // A page of small tiles, from `y` down, with the dots under it. Every page is as high as the first, so that nothing
    // moves from one to the other.
    let grid = |put: &mut dyn FnMut(What, f32, f32, f32, f32), y: f32, all: usize, rows: usize, page: usize, one: fn(usize) -> What, dots: What| {
        let (each, pages, page) = paged(all, rows, page);
        for n in page * each..all.min((page + 1) * each) {
            let at = n - page * each;
            let (x, w) = across(at % SMALL, SMALL);
            put(one(n), x, y + (s.small + s.gap) * (at / SMALL) as f32, w, s.small);
        }
        let end = y + (s.small + s.gap) * rows.min(all.div_ceil(SMALL)) as f32 - s.gap;
        if pages > 1 {
            put(dots, s.edge, end, inner, s.pages);
            return end + s.pages;
        }
        end
    };
    // (The last row may be of another height than the rest.)
    let listed = |n: usize| if n + 1 == list { s.last } else { s.row };
    let nothing = |section: &Section| match section {
        Section::Wide => asked.wide == 0,
        Section::Sliders => asked.sliders.is_empty(),
        Section::Small => asked.small == 0,
        Section::Foot => true,
    };
    for section in asked.sections.iter().filter(|s| !nothing(s)) {
        if y > s.edge {
            y += s.apart;
        }
        match section {
            Section::Wide => {
                for first in (0..asked.wide).step_by(WIDE) {
                    if first > 0 {
                        y += s.gap;
                    }
                    // One that is alone has the row for itself.
                    let many = WIDE.min(asked.wide - first);
                    let lists = matches!(of, Some(What::Wide(of)) if of / WIDE == first / WIDE);
                    if lists && asked.over {
                        for n in 0..list {
                            put(What::Row(n), s.edge, y, inner, listed(n));
                            y += listed(n);
                        }
                        y += s.gap;
                    }
                    for n in 0..many {
                        let (x, w) = across(n, many);
                        put(What::Wide(first + n), x, y, w, s.wide);
                    }
                    y += s.wide;
                    if lists && !asked.over {
                        y += s.gap;
                        for n in 0..list {
                            put(What::Row(n), s.edge, y, inner, listed(n));
                            y += listed(n);
                        }
                    }
                }
            }
            Section::Sliders => {
                for (n, named) in asked.sliders.iter().enumerate() {
                    if *named {
                        put(What::Name(n), s.edge, y, inner, s.name);
                        y += s.name;
                    }
                    put(What::Slider(n), s.edge, y, inner, s.slider);
                    y += s.slider;
                    // (The mixer's button is between the slider and its list, or after both.)
                    let button = n == 0 && asked.mixer;
                    if button && !asked.over {
                        put(What::Mixer, s.edge, y, inner, s.last);
                        y += s.last + s.gap;
                    }
                    if of == Some(What::Slider(n)) {
                        for n in 0..list {
                            put(What::Row(n), s.edge, y, inner, listed(n));
                            y += listed(n);
                        }
                        if button && asked.over {
                            y += s.gap;
                        }
                    }
                    if button && asked.over {
                        put(What::Mixer, s.edge, y, inner, s.last);
                        y += s.last + s.gap;
                    }
                }
            }
            Section::Small => y = grid(&mut put, y, asked.small, rows, page, What::Small, What::Pages),
            Section::Foot => {}
        }
    }
    if asked.more > 0 {
        if y > s.edge {
            y += s.apart;
        }
        put(What::Add, s.edge, y, inner, s.name);
        y = grid(&mut put, y + s.name + s.gap, asked.more, racks, shelf, What::More, What::Shelves);
    }
    // (A panel with nothing else has it all the same: there is always the way to the settings.)
    if y == s.edge || asked.sections.contains(&Section::Foot) {
        if y > s.edge {
            y += s.apart;
        }
        put(What::Foot, s.edge, y, inner, s.foot);
        y += s.foot;
    }
    Laid { places, high: y + s.edge, pages, page, each, shelves, shelf }
}

/// Which rows of a list show when there is room for `room` of its `all`: the first ones, but always the one that is
/// chosen, and the last, which goes to Windows' own settings.
pub fn kept(all: usize, chosen: Option<usize>, room: usize) -> Vec<usize> {
    if room >= all {
        return (0..all).collect();
    }
    let Some(few) = room.checked_sub(1) else { return Vec::new() };
    let mut rows: Vec<usize> = (0..few).collect();
    if let (Some(chosen), Some(last)) = (chosen.filter(|c| *c + 1 < all && *c >= few), rows.last_mut()) {
        *last = chosen;
    }
    rows.push(all - 1);
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_month_gives_up_its_height_before_it_goes_past_the_screen() {
        let month = |room| under(440.0, 80.0, (24.0, 38.0), room);
        assert_eq!([month(1028.0), month(748.0), month(747.0), month(700.0), month(600.0)], [(true, 38.0), (true, 38.0), (false, 37.0), (false, 30.0), (false, 24.0)]);
    }

    const SIZES: Sizes = Sizes { panel: 360.0, edge: 18.0, gap: 8.0, apart: 14.0, wide: 56.0, row: 34.0, last: 34.0, name: 18.0, slider: 40.0, small: 68.0, pages: 24.0, foot: 32.0 };
    const SECTIONS: [Section; 4] = [Section::Wide, Section::Sliders, Section::Small, Section::Foot];
    const ASKED: Asked = Asked { sections: &SECTIONS, wide: 4, list: None, over: false, sliders: &[false, false], mixer: false, small: 8, page: 0, more: 0, shelf: 0, most: 1000.0 };
    /// A PC with all of it, and one with none.
    const ALL: State = State { wifi: Some(true), bluetooth: Some(false), quiet: Some(false), dark: Some(true), awake: false, mode: Some(Mode::Balanced), sound: true, battery: true };
    const NONE: State = State { wifi: None, bluetooth: None, quiet: None, dark: None, awake: false, mode: None, sound: false, battery: false };

    fn at(laid: &Laid, what: What) -> Option<Place> {
        laid.places.iter().find(|(w, _)| *w == what).map(|(_, at)| *at)
    }

    /// Everything within the margins, and nothing over anything else.
    fn sound(laid: &Laid) {
        for (n, (what, a)) in laid.places.iter().enumerate() {
            assert!(a.x >= SIZES.edge && a.x + a.w <= SIZES.panel - SIZES.edge && a.y >= SIZES.edge && a.y + a.h <= laid.high - SIZES.edge, "{what:?} {a:?}");
            for (other, b) in &laid.places[n + 1..] {
                assert!(a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y, "{what:?} {a:?} over {other:?} {b:?}");
            }
        }
    }

    #[test]
    fn every_tile_has_a_name_and_only_one() {
        for (n, (tile, name)) in Tile::ALL.iter().enumerate() {
            assert!(Tile::ALL[..n].iter().all(|(t, n)| t != tile && n != name), "{name}");
        }
    }

    #[test]
    fn a_tile_switches_only_what_windows_says_how_it_is() {
        for (tile, name) in Tile::ALL {
            assert_eq!(matches!(ALL.does(tile), Does::Switch(_)), ALL.on(tile).is_some(), "{name}");
        }
        assert_eq!([ALL.does(Tile::Quiet), NONE.does(Tile::Quiet)], [Does::Switch(true), Does::Open("ms-settings:quiethours")]);
        assert_eq!([ALL.does(Tile::Dark), NONE.does(Tile::Dark)], [Does::Switch(false), Does::Open("ms-settings:colors")]);
    }

    #[test]
    fn a_wide_one_that_has_nothing_to_switch_opens_its_list() {
        assert_eq!([ALL.does(Tile::Network), NONE.does(Tile::Network)], [Does::Switch(false), Does::List]);
        assert_eq!([ALL.does(Tile::Power), NONE.does(Tile::Power)], [Does::List, Does::Open("ms-settings:powersleep")]);
    }

    #[test]
    fn whatever_opens_is_windows_own() {
        for (tile, name) in Tile::ALL {
            assert_eq!(tile.page().is_some_and(|page| page.starts_with("ms-")), tile != Tile::Picker, "{name}");
        }
    }

    #[test]
    fn what_the_pc_lacks_has_no_tile() {
        assert_eq!(NONE.there(&Tile::WIDE), [Tile::Network, Tile::Power]);
        assert_eq!(NONE.there(&[Tile::Saver, Tile::Airplane, Tile::Hotspot, Tile::Night]), [Tile::Night]);
        assert_eq!(ALL.there(&Tile::WIDE), Tile::WIDE);
    }

    #[test]
    fn the_sections_go_in_the_users_order_and_the_foot_last() {
        let laid = lay(&SIZES, &Asked { sections: &[Section::Foot, Section::Small, Section::Sliders, Section::Wide], ..ASKED });
        sound(&laid);
        let tops = [What::Small(0), What::Slider(0), What::Wide(0), What::Foot].map(|w| at(&laid, w).map(|p| p.y));
        assert!(tops.is_sorted() && tops[0] == Some(SIZES.edge), "{tops:?}");
    }

    #[test]
    fn a_section_with_nothing_leaves_no_hole() {
        let without = lay(&SIZES, &Asked { sections: &[Section::Wide, Section::Small, Section::Foot], ..ASKED });
        assert_eq!(lay(&SIZES, &Asked { sliders: &[], ..ASKED }), without);
    }

    #[test]
    fn an_empty_panel_still_has_its_foot() {
        let laid = lay(&SIZES, &Asked { sections: &[], ..ASKED });
        assert_eq!((laid.places.len(), at(&laid, What::Foot).map(|p| p.y)), (1, Some(SIZES.edge)));
    }

    #[test]
    fn a_wide_one_alone_has_the_row_for_itself() {
        let laid = lay(&SIZES, &Asked { wide: 3, ..ASKED });
        assert_eq!([0, 2].map(|n| at(&laid, What::Wide(n)).map(|p| p.w)), [Some(158.0), Some(324.0)]);
    }

    #[test]
    fn a_list_opens_under_its_row_and_the_rest_goes_down() {
        let (shut, open) = (lay(&SIZES, &ASKED), lay(&SIZES, &Asked { list: Some((What::Wide(1), 3)), ..ASKED }));
        sound(&open);
        let y = |laid: &Laid, what| at(laid, what).map_or(0.0, |p| p.y);
        assert_eq!((y(&open, What::Row(0)), y(&open, What::Wide(0))), (SIZES.edge + SIZES.wide + SIZES.gap, SIZES.edge));
        assert_eq!([What::Wide(2), What::Slider(0), What::Small(7), What::Foot].map(|w| y(&open, w) - y(&shut, w)), [open.high - shut.high; 4]);
    }

    /// From the panel's foot, what was clicked and all under it stay where they are.
    #[test]
    fn a_list_that_opens_over_what_was_clicked_moves_nothing_under_it() {
        let over = Asked { over: true, mixer: true, ..ASKED };
        let shut = lay(&SIZES, &over);
        for (of, clicked) in [(0, What::Wide(0)), (3, What::Wide(3)), (9, What::Mixer)] {
            let open = lay(&SIZES, &Asked { list: Some((if of == 9 { What::Slider(0) } else { What::Wide(of) }, 3)), ..over });
            sound(&open);
            assert!(open.high > shut.high);
            let from_foot = |laid: &Laid, what| at(laid, what).map(|p| laid.high - p.y);
            let under = shut.places.iter().skip_while(|(what, _)| *what != clicked).filter(|(what, _)| !matches!(what, What::Wide(_)) || *what == clicked);
            under.for_each(|(what, _)| assert_eq!(from_foot(&open, *what), from_foot(&shut, *what), "{of}: {what:?}"));
        }
    }

    #[test]
    fn a_list_opens_under_its_slider_with_its_last_row_as_high_as_it_is() {
        let sizes = Sizes { row: 56.0, ..SIZES };
        let (shut, open) = (lay(&sizes, &ASKED), lay(&sizes, &Asked { list: Some((What::Slider(0), 3)), ..ASKED }));
        sound(&open);
        sound(&lay(&sizes, &Asked { list: Some((What::Slider(0), 3)), mixer: true, ..ASKED }));
        assert_eq!([What::Slider(1), What::Foot].map(|w| at(&open, w).map_or(0.0, |p| p.y) - at(&shut, w).map_or(0.0, |p| p.y)), [2.0 * 56.0 + 34.0; 2]);
        assert_eq!([0, 2].map(|n| at(&open, What::Row(n)).map(|p| p.h)), [Some(56.0), Some(34.0)]);
    }

    #[test]
    fn with_no_room_the_small_ones_go_in_pages_and_then_the_list_is_cut() {
        let asked = Asked { small: 15, list: Some((What::Wide(0), 6)), ..ASKED };
        let all = lay(&SIZES, &asked);
        assert_eq!((all.pages, all.high <= asked.most), (1, true));
        let paged = lay(&SIZES, &Asked { most: all.high - 1.0, ..asked });
        sound(&paged);
        assert_eq!((paged.pages, at(&paged, What::Row(5)).is_some()), (2, true));
        let cut = lay(&SIZES, &Asked { most: 540.0, page: 9, ..asked });
        sound(&cut);
        assert!(cut.high <= 540.0 && cut.pages == 4 && at(&cut, What::Row(5)).is_none() && at(&cut, What::Row(1)).is_some(), "{cut:?}");
        // A page past the last is the last, with what is left over.
        assert_eq!((cut.page, at(&cut, What::Small(14)).is_some(), at(&cut, What::Small(11))), (3, true, None));
        assert_eq!(cut.high, lay(&SIZES, &Asked { most: 540.0, ..asked }).high);
    }

    #[test]
    fn the_tiles_to_add_go_over_the_foot() {
        let asked = Asked { sections: &[Section::Wide, Section::Small, Section::Foot], more: 7, ..ASKED };
        let laid = lay(&SIZES, &asked);
        sound(&laid);
        let tops = [What::Small(7), What::Add, What::More(0), What::More(6), What::Foot].map(|w| at(&laid, w).map(|p| p.y));
        assert!(tops.is_sorted() && tops.iter().all(Option::is_some), "{tops:?}");
    }

    #[test]
    fn with_no_room_the_tiles_to_add_go_in_pages_before_the_users() {
        let asked = Asked { sections: &[Section::Wide, Section::Small, Section::Foot], more: 7, ..ASKED };
        let all = lay(&SIZES, &asked);
        let paged = lay(&SIZES, &Asked { most: all.high - 1.0, shelf: 5, ..asked });
        sound(&paged);
        assert_eq!((paged.shelves, paged.shelf, paged.pages, at(&paged, What::More(6)).is_some()), (2, 1, 1, true));
        let low = lay(&SIZES, &Asked { most: 450.0, ..asked });
        sound(&low);
        assert!(low.high <= 450.0 && (low.shelves, low.pages) == (2, 2), "{low:?}");
    }

    #[test]
    fn a_tile_in_the_hand_goes_to_the_nearest_place() {
        let laid = lay(&SIZES, &Asked { wide: 3, ..ASKED });
        let wide = || laid.places.iter().filter_map(|(what, at)| if let What::Wide(n) = what { Some((*n, *at)) } else { None });
        let to = [(0.0, 0.0), (300.0, 40.0), (100.0, 100.0), (900.0, 900.0)].map(|(x, y)| nearest(wide(), x, y));
        assert_eq!(to, [Some(0), Some(1), Some(2), Some(2)]);
    }

    #[test]
    fn only_what_the_pc_has_and_shows_can_be_added() {
        let all = [Section::Wide, Section::Small];
        assert_eq!(ALL.spare(&all, &Tile::WIDE[1..], &Tile::FIRST), [Tile::Network, Tile::Saver, Tile::Airplane, Tile::Hotspot, Tile::Access, Tile::Captions, Tile::Sharing, Tile::Settings]);
        assert_eq!(NONE.spare(&all, &[Tile::Network], &Tile::FIRST), [Tile::Power, Tile::Access, Tile::Captions, Tile::Sharing, Tile::Settings]);
        assert_eq!(ALL.spare(&[Section::Wide], &[Tile::Sound], &[]), [Tile::Network, Tile::Bluetooth, Tile::Power]);
    }

    #[test]
    fn the_edit_mode_changes_only_the_tiles_of_that_kind() {
        let after = |change: Change| {
            let (mut wide, mut small) = (vec![Tile::Network, Tile::Bluetooth, Tile::Sound], vec![Tile::Dark, Tile::Night]);
            change.done(&mut wide, &mut small);
            (wide, small)
        };
        let (wide, small) = (vec![Tile::Network, Tile::Bluetooth, Tile::Sound], vec![Tile::Dark, Tile::Night]);
        assert_eq!(after(Change::Add(Tile::Power)), ([&wide[..], &[Tile::Power]].concat(), small.clone()));
        assert_eq!(after(Change::Add(Tile::Dark)), (wide.clone(), small.clone()));
        assert_eq!(after(Change::Away(Tile::Dark)), (wide.clone(), vec![Tile::Night]));
        // Bluetooth, which this PC lacks and so doesn't show, stays where it was.
        assert_eq!(after(Change::Order(vec![Tile::Sound, Tile::Network])), (vec![Tile::Sound, Tile::Bluetooth, Tile::Network], small.clone()));
        assert_eq!(after(Change::Order(Vec::new())), (wide, small));
    }

    #[test]
    fn a_cut_list_keeps_the_chosen_and_the_last() {
        assert_eq!(kept(3, Some(0), 3), [0, 1, 2]);
        assert_eq!(kept(8, Some(5), 4), [0, 1, 5, 7]);
        assert_eq!(kept(8, Some(1), 4), [0, 1, 2, 7]);
        assert_eq!(kept(8, None, 2), [0, 7]);
        assert_eq!(kept(8, Some(3), 0), []);
    }
}
