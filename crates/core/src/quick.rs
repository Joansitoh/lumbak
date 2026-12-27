//! The quick settings, what of them can be decided without Windows: which tiles there are and what each does, for both
//! the status pill's panel and Windows 10's; how that panel is laid out in sections, in pages when they don't fit; and
//! what its edit mode does to the user's tiles.
use crate::settings::Widget;

/// Something quick to reach. It switches, opens a subview of the panel, or opens something of Windows'.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    // With a subview of what there is to choose or to see.
    Network,
    Bluetooth,
    Sound,
    Power,
    // They switch something, and are lit while it is on.
    Quiet,
    Dark,
    Awake,
    // They open something. Windows has no documented way to switch these from outside, or they are a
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
    // With a widget's panel as their subview, whether it is on the bar or not. (Not the notifications', which are a
    // panel already, nor Lumbi's, who is written to in his; and with no call there is nothing to tell of one.)
    Load,
    Ai,
    Devices,
    // And the user's mailboxes.
    Mail,
    // With something of lumbak's own as their subview.
    Calc,
    Notes,
}

impl Tile {
    /// All of them, by the names they have in the settings.
    pub const ALL: [(Tile, &'static str); 25] = [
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
        (Tile::Load, "system_load"),
        (Tile::Ai, "ai_usage"),
        (Tile::Devices, "peripherals"),
        (Tile::Mail, "mail"),
        (Tile::Calc, "calculator"),
        (Tile::Notes, "notes"),
    ];
    /// The wide ones, and the small, until the user says otherwise: each can be either.
    pub const WIDE: [Tile; 4] = [Tile::Network, Tile::Bluetooth, Tile::Sound, Tile::Power];
    pub const FIRST: [Tile; 8] = [Tile::Quiet, Tile::Dark, Tile::Night, Tile::Awake, Tile::Snip, Tile::Picker, Tile::Cast, Tile::Project];

    /// Whether it goes among the wide ones when it is added and nobody says where: as at first, if that section shows.
    pub fn goes_wide(self, sections: &[Section]) -> bool {
        let wide = Tile::WIDE.contains(&self);
        wide == sections.contains(if wide { &Section::Wide } else { &Section::Small })
    }

    /// Those there are to add: in neither of the two sections of tiles, or in one that doesn't show. (With neither showing, none.)
    pub fn loose(sections: &[Section], wide: &[Tile], small: &[Tile]) -> Vec<Tile> {
        let [wide, small] = [(Section::Wide, wide), (Section::Small, small)].map(|(of, mine)| sections.contains(&of).then_some(mine));
        let mine = |tile: &Tile| [wide, small].into_iter().flatten().any(|all| all.contains(tile));
        Tile::ALL.iter().map(|(tile, _)| *tile).filter(|tile| (wide.is_some() || small.is_some()) && !mine(tile)).collect()
    }

    /// The widget whose panel its subview is.
    pub fn widget(self) -> Option<Widget> {
        match self {
            Tile::Load => Some(Widget::Load),
            Tile::Ai => Some(Widget::Ai),
            Tile::Devices => Some(Widget::Devices),
            _ => None,
        }
    }

    /// Whether what it opens is only in our own panel: the looks of Windows haven't it.
    pub fn is_ours(self) -> bool {
        self.widget().is_some() || matches!(self, Tile::Mail | Tile::Calc | Tile::Notes)
    }

    /// Where Windows has what the tile is about. By address, never by keys (what was typed for it may end in the app in
    /// front), and never made of anything read. The colour picker is ours, and so
    /// are the widgets.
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
            Tile::Picker | Tile::Load | Tile::Ai | Tile::Devices | Tile::Mail | Tile::Calc | Tile::Notes => return None,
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
    /// Opens its subview.
    View,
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

    /// Whether it has a subview to open in the panel.
    pub fn views(&self, tile: Tile) -> bool {
        self.has(tile) && (tile.is_ours() || matches!(tile, Tile::Network | Tile::Bluetooth | Tile::Sound) || tile == Tile::Power && self.mode.is_some())
    }

    pub fn does(&self, tile: Tile) -> Does {
        match (self.on(tile), tile.page()) {
            (Some(on), _) => Does::Switch(!on),
            _ if self.views(tile) => Does::View,
            (None, Some(page)) => Does::Open(page),
            (None, None) => Does::Pick,
        }
    }

    /// The tiles there are to add in the edit mode: of those that are [loose](Tile::loose), what this PC has.
    pub fn spare(&self, sections: &[Section], wide: &[Tile], small: &[Tile]) -> Vec<Tile> {
        self.there(&Tile::loose(sections, wide, small))
    }

    /// Of the tiles the user chose, those this PC has.
    pub fn there(&self, chosen: &[Tile]) -> Vec<Tile> {
        chosen.iter().copied().filter(|tile| self.has(*tile)).collect()
    }
}

/// What the edit mode does to the user's tiles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// It goes after the rest, of the wide ones (true) or of the small.
    Add(Tile, bool),
    Away(Tile),
    /// It goes among the wide ones (true) or the small, and those of them that show go in this order.
    Put(Tile, bool, Vec<Tile>),
}

impl Change {
    /// Done to the wide tiles and the small ones the user has: a tile is in one of the two at most. One this PC lacks keeps its place.
    pub fn done(&self, wide: &mut Vec<Tile>, small: &mut Vec<Tile>) {
        let (tile, to) = match self {
            Change::Add(tile, to) | Change::Put(tile, to, _) => (tile, Some(*to)),
            Change::Away(tile) => (tile, None),
        };
        for (list, of) in [(&mut *wide, true), (&mut *small, false)] {
            if to != Some(of) {
                list.retain(|one| one != tile);
            }
        }
        let Some(to) = to else { return };
        let list = if to { wide } else { small };
        if !list.contains(tile) {
            list.push(*tile);
        }
        if let Change::Put(.., shown) = self {
            crate::order::among(list, shown);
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
/// Sizes in px: the panel's width and its margin; between two tiles, and two sections; and how high each thing is.
#[derive(Clone, Copy, Debug)]
pub struct Sizes {
    pub panel: f32,
    pub edge: f32,
    pub gap: f32,
    pub apart: f32,
    pub wide: f32,
    /// A screen's name over its slider, and a slider.
    pub name: f32,
    pub slider: f32,
    /// The volume mixer's button.
    pub mixer: f32,
    pub small: f32,
    pub pages: f32,
    pub foot: f32,
}

/// What there is to lay out.
#[derive(Clone, Copy, Debug)]
pub struct Asked<'a> {
    pub sections: &'a [Section],
    pub wide: usize,
    /// Each slider, and whether it has a name over it.
    pub sliders: &'a [bool],
    /// Under the first of them there is the button of the volume mixer.
    pub mixer: bool,
    pub small: usize,
    pub page: usize,
    /// In the edit mode a section with no tile is there too, for one to be put in; and there are so many to add, and that page
    /// of them shows.
    pub edits: bool,
    pub more: usize,
    pub shelf: usize,
    /// As high as the panel can be.
    pub most: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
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

/// Where everything goes. When the screen is too low for all of it the tiles to add go in pages first, and then the small
/// ones.
// ponytail: with seven screens to dim, on one 720 px high, it is still higher than there is room for. Then the sliders need
// pages too.
pub fn lay(sizes: &Sizes, asked: &Asked) -> Laid {
    let mut rows = asked.small.div_ceil(SMALL).max(1);
    let mut racks = asked.more.div_ceil(SMALL).max(1);
    loop {
        let laid = with(sizes, asked, rows, racks);
        if laid.high <= asked.most || (racks == 1 && rows == 1) {
            return laid;
        }
        if racks > 1 { racks -= 1 } else { rows -= 1 }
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

/// Which of those places the pointer is nearest to: where a tile in the hand goes. None, if it is further than `reach` over or under
/// that row. (While it moves a section only gets longer than it was, never shorter, so nothing trembles at a border.)
pub fn nearest<T>(places: impl IntoIterator<Item = (T, Place)>, (x, y): (f32, f32), reach: f32) -> Option<T> {
    let out = |from: f32, long: f32, at: f32| (from - at).max(at - from - long).max(0.0);
    let far = |at: Place| out(at.x, at.w, x).hypot(out(at.y, at.h, y));
    places.into_iter().min_by(|a, b| far(a.1).total_cmp(&far(b.1))).filter(|(_, at)| out(at.y, at.h, y) <= reach).map(|(what, _)| what)
}

/// With so many rows of small tiles in a page, and of those to add.
fn with(s: &Sizes, asked: &Asked, rows: usize, racks: usize) -> Laid {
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
    let nothing = |section: &Section| match section {
        Section::Wide => asked.wide == 0 && !asked.edits,
        Section::Sliders => asked.sliders.is_empty(),
        Section::Small => asked.small == 0 && !asked.edits,
        Section::Foot => true,
    };
    for section in asked.sections.iter().filter(|s| !nothing(s)) {
        if y > s.edge {
            y += s.apart;
        }
        match section {
            Section::Wide if asked.wide == 0 => {
                put(What::Empty(Section::Wide), s.edge, y, inner, s.wide);
                y += s.wide;
            }
            Section::Small if asked.small == 0 => {
                put(What::Empty(Section::Small), s.edge, y, inner, s.small);
                y += s.small;
            }
            Section::Wide => {
                for first in (0..asked.wide).step_by(WIDE) {
                    if first > 0 {
                        y += s.gap;
                    }
                    // One that is alone has the row for itself.
                    let many = WIDE.min(asked.wide - first);
                    for n in 0..many {
                        let (x, w) = across(n, many);
                        put(What::Wide(first + n), x, y, w, s.wide);
                    }
                    y += s.wide;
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
                    if n == 0 && asked.mixer {
                        put(What::Mixer, s.edge, y, inner, s.mixer);
                        y += s.mixer + s.gap;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_month_gives_up_its_height_before_it_goes_past_the_screen() {
        let month = |room| under(440.0, 80.0, (24.0, 38.0), room);
        assert_eq!([month(1028.0), month(748.0), month(747.0), month(700.0), month(600.0)], [(true, 38.0), (true, 38.0), (false, 37.0), (false, 30.0), (false, 24.0)]);
    }

    const SIZES: Sizes = Sizes { panel: 360.0, edge: 18.0, gap: 8.0, apart: 14.0, wide: 56.0, name: 18.0, slider: 40.0, mixer: 34.0, small: 68.0, pages: 24.0, foot: 32.0 };
    const SECTIONS: [Section; 4] = [Section::Wide, Section::Sliders, Section::Small, Section::Foot];
    const ASKED: Asked = Asked { sections: &SECTIONS, wide: 4, sliders: &[false, false], mixer: false, small: 8, page: 0, edits: false, more: 0, shelf: 0, most: 1000.0 };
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
    fn a_wide_one_that_has_nothing_to_switch_opens_its_subview() {
        assert_eq!([ALL.does(Tile::Network), NONE.does(Tile::Network)], [Does::Switch(false), Does::View]);
        assert_eq!([ALL.does(Tile::Power), NONE.does(Tile::Power)], [Does::View, Does::Open("ms-settings:powersleep")]);
    }

    #[test]
    fn one_of_ours_opens_its_panel_on_any_pc() {
        let of = Tile::ALL.map(|(tile, _)| tile).into_iter().filter(|tile| tile.is_ours());
        for tile in of.clone() {
            assert_eq!([ALL.does(tile), NONE.does(tile)], [Does::View; 2], "{tile:?}");
            assert!(!Tile::WIDE.contains(&tile) && !Tile::FIRST.contains(&tile), "{tile:?}");
        }
        assert_eq!(of.count(), 6);
        assert!(!NONE.views(Tile::Sound) && NONE.views(Tile::Network));
    }

    #[test]
    fn whatever_opens_is_windows_own_or_ours() {
        for (tile, name) in Tile::ALL {
            assert_eq!(tile.page().is_some_and(|page| page.starts_with("ms-")), tile != Tile::Picker && !tile.is_ours(), "{name}");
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
    fn the_mixers_button_is_under_the_volume() {
        let laid = lay(&SIZES, &Asked { mixer: true, ..ASKED });
        sound(&laid);
        let tops = [What::Slider(0), What::Mixer, What::Slider(1)].map(|w| at(&laid, w).map(|p| p.y));
        assert!(tops.is_sorted() && tops[0].is_some() && laid.high == lay(&SIZES, &ASKED).high + SIZES.mixer + SIZES.gap, "{tops:?}");
    }

    #[test]
    fn with_no_room_the_small_ones_go_in_pages() {
        let asked = Asked { small: 15, ..ASKED };
        let all = lay(&SIZES, &asked);
        assert_eq!((all.pages, all.high <= asked.most), (1, true));
        let paged = lay(&SIZES, &Asked { most: all.high - 1.0, ..asked });
        sound(&paged);
        assert_eq!(paged.pages, 2);
        let low = lay(&SIZES, &Asked { most: 420.0, page: 9, ..asked });
        sound(&low);
        assert!(low.high <= 420.0 && low.pages == 4, "{low:?}");
        // A page past the last is the last, with what is left over.
        assert_eq!((low.page, at(&low, What::Small(14)).is_some(), at(&low, What::Small(11))), (3, true, None));
        assert_eq!(low.high, lay(&SIZES, &Asked { most: 420.0, ..asked }).high);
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
        let to = [(0.0, 0.0), (300.0, 40.0), (100.0, 100.0), (900.0, 150.0), (100.0, 900.0)].map(|at| nearest(wide(), at, 20.0));
        assert_eq!(to, [Some(0), Some(1), Some(2), Some(2), None]);
    }

    #[test]
    fn only_what_the_pc_has_and_shows_can_be_added() {
        let all = [Section::Wide, Section::Small];
        assert_eq!(ALL.spare(&all, &Tile::WIDE[1..], &Tile::FIRST), [Tile::Network, Tile::Saver, Tile::Airplane, Tile::Hotspot, Tile::Access, Tile::Captions, Tile::Sharing, Tile::Settings, Tile::Load, Tile::Ai, Tile::Devices, Tile::Mail, Tile::Calc, Tile::Notes]);
        assert_eq!(NONE.spare(&all, &[Tile::Network], &Tile::FIRST), [Tile::Power, Tile::Access, Tile::Captions, Tile::Sharing, Tile::Settings, Tile::Load, Tile::Ai, Tile::Devices, Tile::Mail, Tile::Calc, Tile::Notes]);
        // What is in a section that doesn't show can be added to the other.
        let less = ALL.spare(&[Section::Wide], &[Tile::Sound], &[Tile::Dark]);
        assert!(less.contains(&Tile::Dark) && !less.contains(&Tile::Sound) && less.len() == Tile::ALL.len() - 1);
        assert!(ALL.spare(&[Section::Sliders], &[], &[]).is_empty());
    }

    #[test]
    fn one_added_goes_where_it_was_at_first_if_that_shows() {
        let goes = |tile: Tile| [&[Section::Wide, Section::Small][..], &[Section::Small], &[Section::Wide]].map(|sections| tile.goes_wide(sections));
        assert_eq!([goes(Tile::Sound), goes(Tile::Dark)], [[true, false, true], [false, false, true]]);
    }

    #[test]
    fn edited_an_empty_section_has_a_place_for_one() {
        for (wide, small) in [(0, 8), (4, 0), (0, 0)] {
            let laid = lay(&SIZES, &Asked { wide, small, more: 5, edits: true, ..ASKED });
            sound(&laid);
            assert_eq!([Section::Wide, Section::Small].map(|of| at(&laid, What::Empty(of)).is_some()), [wide == 0, small == 0]);
            assert!(!lay(&SIZES, &Asked { wide, small, ..ASKED }).places.iter().any(|(what, _)| matches!(what, What::Empty(_))));
        }
    }

    #[test]
    fn the_edit_mode_leaves_a_tile_in_one_section_at_most() {
        let after = |change: Change| {
            let (mut wide, mut small) = (vec![Tile::Network, Tile::Bluetooth, Tile::Sound], vec![Tile::Dark, Tile::Night]);
            change.done(&mut wide, &mut small);
            (wide, small)
        };
        let (wide, small) = (vec![Tile::Network, Tile::Bluetooth, Tile::Sound], vec![Tile::Dark, Tile::Night]);
        assert_eq!(after(Change::Add(Tile::Power, true)), ([&wide[..], &[Tile::Power]].concat(), small.clone()));
        assert_eq!(after(Change::Add(Tile::Mail, true)), ([&wide[..], &[Tile::Mail]].concat(), small.clone()));
        assert_eq!(after(Change::Add(Tile::Dark, false)), (wide.clone(), small.clone()));
        assert_eq!(after(Change::Add(Tile::Dark, true)), ([&wide[..], &[Tile::Dark]].concat(), vec![Tile::Night]));
        assert_eq!(after(Change::Away(Tile::Dark)), (wide.clone(), vec![Tile::Night]));
        // Bluetooth, which this PC lacks and so doesn't show, stays where it was.
        assert_eq!(after(Change::Put(Tile::Sound, true, vec![Tile::Sound, Tile::Network])), (vec![Tile::Sound, Tile::Bluetooth, Tile::Network], small.clone()));
        // From one to the other, and from neither.
        assert_eq!(after(Change::Put(Tile::Night, true, vec![Tile::Night, Tile::Network, Tile::Sound])), (vec![Tile::Night, Tile::Bluetooth, Tile::Network, Tile::Sound], vec![Tile::Dark]));
        assert_eq!(after(Change::Put(Tile::Sound, false, vec![Tile::Dark, Tile::Sound, Tile::Night])), (wide[..2].to_vec(), vec![Tile::Dark, Tile::Sound, Tile::Night]));
        assert_eq!(after(Change::Put(Tile::Notes, false, vec![Tile::Notes, Tile::Dark, Tile::Night])), (wide, vec![Tile::Notes, Tile::Dark, Tile::Night]));
    }
}
