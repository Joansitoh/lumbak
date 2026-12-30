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
    Agenda,
    /// The user's passwords, from the manager they keep them in.
    Vault,
    /// Not one of them, but what the edit mode opens as if it were: the themes of the panel. (It is in no list, nor in the settings.)
    Theme,
    /// The same: the page where a tile is given its keys (`crate::shortcut`).
    Keys,
}

impl Tile {
    /// All of them, by the names they have in the settings.
    pub const ALL: [(Tile, &'static str); 27] = [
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
        (Tile::Agenda, "calendar"),
        (Tile::Vault, "passwords"),
    ];
    /// The wide ones, and the small, until the user says otherwise: each can be either.
    pub const WIDE: [Tile; 4] = [Tile::Network, Tile::Bluetooth, Tile::Sound, Tile::Power];
    pub const FIRST: [Tile; 8] = [Tile::Quiet, Tile::Dark, Tile::Night, Tile::Awake, Tile::Snip, Tile::Picker, Tile::Cast, Tile::Project];

    /// Those with something of lumbak's own, by how much they are missed by who never hears of them.
    pub const OURS: [Tile; 8] = [Tile::Mail, Tile::Vault, Tile::Agenda, Tile::Notes, Tile::Ai, Tile::Calc, Tile::Load, Tile::Devices];

    /// Whether it goes among the wide ones when it is added and nobody says where: as at first, if that section shows.
    pub fn goes_wide(self, sections: &[Section]) -> bool {
        let wide = Tile::WIDE.contains(&self);
        wide == sections.contains(if wide { &Section::Wide } else { &Section::Small })
    }

    /// Those there are to add: in neither of the two sections of tiles, or in one that doesn't show. (With neither showing, none.)
    /// Ours go first: Windows' own have a button there already, or are known of.
    pub fn loose(sections: &[Section], wide: &[Tile], small: &[Tile]) -> Vec<Tile> {
        let [wide, small] = [(Section::Wide, wide), (Section::Small, small)].map(|(of, mine)| sections.contains(&of).then_some(mine));
        let mine = |tile: &Tile| [wide, small].into_iter().flatten().any(|all| all.contains(tile));
        let rest = Tile::ALL.iter().map(|(tile, _)| *tile).filter(|tile| !Tile::OURS.contains(tile));
        Tile::OURS.into_iter().chain(rest).filter(|tile| (wide.is_some() || small.is_some()) && !mine(tile)).collect()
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
        self.widget().is_some() || matches!(self, Tile::Mail | Tile::Calc | Tile::Notes | Tile::Agenda | Tile::Vault | Tile::Theme | Tile::Keys)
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
            Tile::Picker | Tile::Load | Tile::Ai | Tile::Devices | Tile::Mail | Tile::Calc | Tile::Notes | Tile::Agenda | Tile::Vault | Tile::Theme | Tile::Keys => return None,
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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// A month goes under a panel `own` px high in `room`, with `rest` px besides its six weeks: whether it fits whole, and how high a week is
/// (from the `least` to a `whole` one) if it is there anyway.
pub fn under(own: f32, rest: f32, (least, whole): (f32, f32), room: f32) -> (bool, f32) {
    let free = room - own - rest;
    (free >= 6.0 * whole, (free / 6.0).floor().clamp(least, whole))
}

/// Which of those places the pointer is nearest to: where a tile in the hand goes. None, if it is further than `reach` over or under
/// that row. (While it moves a section only gets longer than it was, never shorter, so nothing trembles at a border.)
pub fn nearest<T>(places: impl IntoIterator<Item = (T, Place)>, (x, y): (f32, f32), reach: f32) -> Option<T> {
    let out = |from: f32, long: f32, at: f32| (from - at).max(at - from - long).max(0.0);
    let far = |at: Place| out(at.x, at.w, x).hypot(out(at.y, at.h, y));
    places.into_iter().min_by(|a, b| far(a.1).total_cmp(&far(b.1))).filter(|(_, at)| out(at.y, at.h, y) <= reach).map(|(what, _)| what)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_month_gives_up_its_height_before_it_goes_past_the_screen() {
        let month = |room| under(440.0, 80.0, (24.0, 38.0), room);
        assert_eq!([month(1028.0), month(748.0), month(747.0), month(700.0), month(600.0)], [(true, 38.0), (true, 38.0), (false, 37.0), (false, 30.0), (false, 24.0)]);
    }

    /// A PC with all of it, and one with none.
    const ALL: State = State { wifi: Some(true), bluetooth: Some(false), quiet: Some(false), dark: Some(true), awake: false, mode: Some(Mode::Balanced), sound: true, battery: true };
    const NONE: State = State { wifi: None, bluetooth: None, quiet: None, dark: None, awake: false, mode: None, sound: false, battery: false };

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
        assert_eq!(of.count(), 8);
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
    fn only_what_the_pc_has_and_shows_can_be_added() {
        let all = [Section::Wide, Section::Small];
        assert_eq!(ALL.spare(&all, &Tile::WIDE[1..], &Tile::FIRST), [&Tile::OURS[..], &[Tile::Network, Tile::Saver, Tile::Airplane, Tile::Hotspot, Tile::Access, Tile::Captions, Tile::Sharing, Tile::Settings]].concat());
        assert_eq!(NONE.spare(&all, &[Tile::Network], &Tile::FIRST), [&Tile::OURS[..], &[Tile::Power, Tile::Access, Tile::Captions, Tile::Sharing, Tile::Settings]].concat());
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
