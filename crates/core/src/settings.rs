//! The options, all of them: `docs/OPTIONS.md` says which exist and why no others do.
use crate::accent::Accent;
use crate::ai::{self, Ai};
use crate::blocks::Menu;
use crate::devices::{self, Kind};
use crate::edge::Edge;
use crate::files::Search;
use crate::hook::{self, Hook};
use crate::icon_look::{IconLook, Rgb, Tint};
use crate::mac::{self, Card, Strip};
use crate::mail::Mailbox;
use crate::tint::Dye;
use crate::order::Cuts;
use crate::quick::{Section, Tile};
use crate::shortcut::{self, Shortcut};
use crate::store::{self, Table, Value};
use crate::vault::lock::After;
use std::io;
use std::path::Path;

const FILE: &str = "settings.toml";
/// How many of the AI's providers the pill has room for. (The panel has it for all.)
pub const PILL: usize = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    Windows11,
    Windows10,
    Windows81,
    Windows7,
    WindowsVista,
    /// Ours: pills that float.
    #[default]
    Islands,
    /// Ours: one bar against the edge.
    Base,
    /// As today's macOS has it: a Dock at the bottom and a menu bar at the top, each a bar with some of the parts (`crate::mac`).
    Macos,
}

impl Look {
    const NAMES: [(Look, &'static str); 8] = [
        (Look::Windows11, "windows11"),
        (Look::Windows10, "windows10"),
        (Look::Windows81, "windows81"),
        (Look::Windows7, "windows7"),
        (Look::WindowsVista, "windowsvista"),
        (Look::Islands, "islands"),
        (Look::Base, "base"),
        (Look::Macos, "macos"),
    ];

    /// What it goes by in the settings.
    fn name(self) -> &'static str {
        Look::NAMES.iter().find(|(look, _)| *look == self).map_or("", |(_, name)| name)
    }

    fn called(name: &str) -> Option<Look> {
        Look::NAMES.iter().find(|(_, one)| *one == name).map(|(look, _)| *look)
    }

    /// One Windows had, on a bar from side to side: it has the panels and the Start menu of its Windows.
    pub fn flat(self) -> bool {
        matches!(self, Look::Windows10 | Look::Windows81 | Look::Windows7 | Look::WindowsVista)
    }
}

/// Which screens have a bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screens {
    #[default]
    All,
    MainOnly,
}

/// Where the Windows 11 look puts the apps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Apps {
    #[default]
    Centred,
    Left,
}

/// What comes up with Alt+Tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AltTab {
    /// Windows' own.
    #[default]
    Windows,
    /// Ours: live pictures of the windows, in rows.
    Pictures,
    /// Ours: the apps' icons, in a row.
    Icons,
    /// Ours: live pictures of them stacked in depth, the one chosen in front.
    Carousel,
    /// Ours: the titles, one under another, and a picture of the one chosen.
    List,
}

/// How the hours of a day are counted, wherever a time is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hours {
    /// As the user's region has them in Windows.
    #[default]
    Windows,
    Twelve,
    Whole,
}

/// What comes up with Win+Tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WinTab {
    /// Windows' own.
    Windows,
    /// Ours: every window at once, each on its monitor, and the desktops.
    #[default]
    Lumbak,
}

/// How big the windows are in ours, while there is room.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AltTabSize {
    Small,
    #[default]
    Medium,
    Large,
}

/// What there is behind ours.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AltTabBehind {
    /// The screen as it is.
    #[default]
    Nothing,
    /// The screen, darker.
    Dim,
}

/// What lumbak writes with, but in Windows' looks, which write with theirs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Font {
    #[default]
    Inter,
    /// Segoe UI, Windows' own.
    Windows,
}

/// What the pills of Islands are made of, and the bar of Base.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Glass {
    #[default]
    Blur,
    Liquid,
}

/// What the bar of Islands does when it is wider than its monitor, and what is on the one of Base.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Overflow {
    /// Its parts give up room, what is missed the least first; what is still too wide scrolls.
    #[default]
    Compress,
    /// It keeps its sizes and scrolls.
    Scroll,
}

/// What the load's pill tells, each thing it can.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    Cpu,
    Ram,
    Gpu,
    Vram,
    /// The space used on the drives (`LoadDisks`).
    Disk,
    /// What the network brings and takes.
    Down,
    Up,
}

impl Load {
    pub const ALL: [(Load, &'static str); 7] =
        [(Load::Cpu, "cpu"), (Load::Ram, "ram"), (Load::Gpu, "gpu"), (Load::Vram, "vram"), (Load::Disk, "disk"), (Load::Down, "down"), (Load::Up, "up")];

    /// It is told in bytes per second: the others are so much of 100.
    pub fn is_rate(self) -> bool {
        matches!(self, Load::Down | Load::Up)
    }
}

/// Which drives the load's disk is: the one Windows is on, or every fixed one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoadDisks {
    #[default]
    Windows,
    All,
}

/// How a widget's pill tells each of its values: its number, a ring beside it that fills with it, or a small line of how it
/// has been this last minute (the load's only: nobody keeps the plans').
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ValueLook {
    #[default]
    Numbers,
    Rings,
    Charts,
}

impl ValueLook {
    fn read(name: Option<&str>) -> ValueLook {
        match name {
            Some("rings") => ValueLook::Rings,
            Some("charts") => ValueLook::Charts,
            _ => ValueLook::Numbers,
        }
    }

    fn name(self) -> &'static str {
        match self {
            ValueLook::Numbers => "numbers",
            ValueLook::Rings => "rings",
            ValueLook::Charts => "charts",
        }
    }
}

/// What is told of each limit of a plan.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AiShows {
    #[default]
    Used,
    Left,
}

/// Which versions of the program are offered: those that are done, or each one on the way too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Channel {
    #[default]
    Stable,
    Nightly,
}

impl Channel {
    /// As the settings and the feed's address have it.
    pub fn name(self) -> &'static str {
        if self == Channel::Nightly { "nightly" } else { "stable" }
    }
}

/// What comes up with the Windows key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StartMenu {
    /// Ours, out of its own tile among the apps.
    Tile,
    /// Ours, out of the main pill: there is no tile.
    #[default]
    Pill,
    /// Windows' own.
    Windows,
}

/// The mark on the tile our Start menu comes out of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StartIcon {
    /// Four panes with round corners.
    #[default]
    Tiles,
    /// Windows' own: the four are square, and closer.
    Windows,
    Dots,
    /// lumbak's own mark: a bar with two eyes, and a line under it.
    Lumbak,
    Circle,
    /// A picture of the user's (`Settings::start_image`).
    Own,
}

impl StartIcon {
    pub const ALL: [(StartIcon, &'static str); 6] =
        [(StartIcon::Tiles, "tiles"), (StartIcon::Windows, "windows"), (StartIcon::Dots, "dots"), (StartIcon::Lumbak, "lumbak"), (StartIcon::Circle, "circle"), (StartIcon::Own, "own")];
}

/// Where our own Start menu opens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StartPlace {
    /// Over its tile; or, in the main pill, where that is.
    #[default]
    Tile,
    /// In the middle of the screen, over the bar.
    Middle,
}

/// Which end of the apps the Start button is at, in our own looks. (At a side of the screen they start at the top.)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StartSide {
    #[default]
    Start,
    End,
}

/// What lumbak's texts and dates are in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// Windows' own.
    #[default]
    Auto,
    En,
    Es,
    PtBr,
    Ca,
    Fr,
    De,
    It,
    Nl,
    Pl,
    Cs,
    Ru,
    Uk,
    Tr,
    Ja,
    Ko,
    ZhCn,
    ZhTw,
}

impl Language {
    /// Those lumbak speaks: how each is written in the file, and its number in Windows (a `LANGID`). English and Spanish
    /// go first, which are written at each text; the rest have a table (`app/src/lang.rs`).
    pub const ALL: [(Language, &'static str, u16); 17] = [
        (Language::En, "en", 0x0409),
        (Language::Es, "es", 0x0C0A),
        (Language::PtBr, "pt-br", 0x0416),
        (Language::Ca, "ca", 0x0403),
        (Language::Fr, "fr", 0x040C),
        (Language::De, "de", 0x0407),
        (Language::It, "it", 0x0410),
        (Language::Nl, "nl", 0x0413),
        (Language::Pl, "pl", 0x0415),
        (Language::Cs, "cs", 0x0405),
        (Language::Ru, "ru", 0x0419),
        (Language::Uk, "uk", 0x0422),
        (Language::Tr, "tr", 0x041F),
        (Language::Ja, "ja", 0x0411),
        (Language::Ko, "ko", 0x0412),
        (Language::ZhCn, "zh-cn", 0x0804),
        (Language::ZhTw, "zh-tw", 0x0404),
    ];

    /// How it is written in the file.
    pub fn code(self) -> &'static str {
        Language::ALL.iter().find(|l| l.0 == self).map_or("auto", |l| l.1)
    }

    /// The one the texts are in, never `Auto`: for that, the nearest to Windows' own (`windows`, its number), the same one
    /// or one of another country. English for a Windows in a language we don't speak.
    pub fn spoken(self, windows: u16) -> Language {
        if self != Language::Auto {
            return self;
        }
        // (Hong Kong and Macau write as Taiwan does, and all of Chinese is one language by its number.)
        let windows = if matches!(windows, 0x0C04 | 0x1404) { 0x0404 } else { windows };
        let find = |like: &dyn Fn(u16) -> bool| Language::ALL.iter().find(|l| like(l.2)).map(|l| l.0);
        find(&|l| l == windows).or_else(|| find(&|l| primary(l) == primary(windows))).unwrap_or(Language::En)
    }

    /// Whether dates stay as the user's region writes them: always, if no language was chosen; else only if that
    /// region speaks it (a Mexican who chooses Spanish keeps Mexico's dates, not Spain's).
    pub fn keeps_region(self, region: u16) -> bool {
        Language::ALL.iter().find(|l| l.0 == self).is_none_or(|l| primary(l.2) == primary(region))
    }
}

/// The language of a `LANGID`, without the country.
fn primary(language: u16) -> u16 {
    language & 0x3FF
}

/// Where the notifications are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum News {
    /// In the main pill: their icons at its end, and all of them in its panel.
    #[default]
    Pill,
    /// In a pill of their own, that is there only while there are any (`Widget::Notes`).
    Own,
    /// In the clock's panel, with their icons by the time while there are any.
    Clock,
}

/// What the user adds to the bar, or takes off it. (Where it is among the rest, `Settings::order` says.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Widget {
    /// How busy the PC is: the pill of the `load_` options.
    Load,
    /// What is left of the plans of the AI programs: the pill of the `ai_` options.
    Ai,
    /// The battery of the mouse, the headset and the rest: the pill of the `devices_` options.
    Devices,
    /// The call going on, and who calls: a pill that is there only meanwhile (`crate::talk`).
    Talk,
    /// The notifications, there only while there are any: it is `News` that puts it on the bar, and not the user's list.
    Notes,
    Lumbi,
}

impl Widget {
    pub const ALL: [(Widget, &'static str); 6] = [(Widget::Load, "load"), (Widget::Ai, "ai"), (Widget::Devices, "devices"), (Widget::Talk, "talk"), (Widget::Notes, "notes"), (Widget::Lumbi, "lumbi")];
    /// Those the user adds by themselves, in the Widgets page. (Lumbi has its own.)
    pub const OFFERED: [Widget; 4] = [Widget::Load, Widget::Ai, Widget::Devices, Widget::Talk];

    /// Its place on the bar.
    pub fn part(self) -> Part {
        match self {
            Widget::Load => Part::Load,
            Widget::Ai => Part::Ai,
            Widget::Devices => Part::Devices,
            Widget::Talk => Part::Talk,
            Widget::Notes => Part::Notes,
            Widget::Lumbi => Part::Lumbi,
        }
    }
}

/// The parts of the bar, which the user can put in another order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Load,
    Pill,
    Apps,
    Status,
    Clock,
    Ai,
    Devices,
    Talk,
    Notes,
    Lumbi,
}

/// The parts from the left, each once.
pub type Order = [Part; Part::ALL.len()];

impl Part {
    /// (In the order of the enum, which is not the one they start in: `FIRST` is.)
    pub const ALL: [(Part, &'static str); 10] = [(Part::Load, "load"), (Part::Pill, "pill"), (Part::Apps, "apps"), (Part::Status, "status"), (Part::Clock, "clock"), (Part::Ai, "ai"), (Part::Devices, "devices"), (Part::Talk, "talk"), (Part::Notes, "notes"), (Part::Lumbi, "lumbi")];
    pub const FIRST: Order = [Part::Load, Part::Ai, Part::Devices, Part::Talk, Part::Lumbi, Part::Pill, Part::Apps, Part::Notes, Part::Status, Part::Clock];
}

/// Of `notices_on`: the main monitor, whichever that is; and every one.
pub const MAIN: &str = "main";
pub const ALL: &str = "all";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub look: Look,
    pub position: Edge,
    pub hide_automatically: bool,
    /// And that only while a window is over its place.
    pub hide_only_covered: bool,
    pub screens: Screens,
    /// With a bar on each monitor: each shows only the windows that are on its own (`crate::wins::there`).
    pub apps_by_monitor: bool,
    /// Names beside the icons. Ours have none, whatever this says.
    pub app_names: bool,
    pub start_with_windows: bool,
    /// After Windows starts again, offer to open the apps that were open (`crate::resume`).
    pub resume_apps: bool,
    /// With a Start of ours, what Windows' own and its search hold and don't use goes back to Windows (`lumbak_platform::rest`).
    pub rest_windows: bool,
    /// What moves does it the short way: panels fade in whole, nothing swings, and nothing moves by itself.
    pub light_motion: bool,
    /// Only for `Look::Windows11`.
    pub windows11_apps: Apps,
    /// Only for ours, `Look::Islands` and `Look::Base`.
    pub islands_glass: Glass,
    /// The edge of the liquid one shines where the pointer is.
    pub pointer_light: bool,
    pub font: Font,
    /// The colour of that glass and of all that comes out of the bar; and how much of it covers what is behind, in
    /// hundredths ([`Dye`]).
    pub bar_tint: Tint,
    pub bar_tint_strength: u8,
    /// How blurred what is behind it is, in hundredths ([`crate::tint::blurs`]).
    pub bar_blur: u8,
    /// Those that are on, each once.
    pub widgets: Vec<Widget>,
    pub alt_tab: AltTab,
    // Only with an `alt_tab` of ours.
    /// What each key does, in a line along its bottom.
    pub alt_tab_keys: bool,
    /// Typing while it is open finds a window by its title or its app.
    pub alt_tab_search: bool,
    /// Minimised windows too; only those of the pointer's monitor; one for each app, not for each window.
    pub alt_tab_minimized: bool,
    pub alt_tab_here: bool,
    pub alt_tab_apps: bool,
    pub alt_tab_size: AltTabSize,
    pub alt_tab_behind: AltTabBehind,
    /// It comes out of the bar, as an island, in place of in the middle of the monitor.
    pub alt_tab_docked: bool,
    pub win_tab: WinTab,
    /// Win+C brings the charms, as in Windows 8.
    pub charms: bool,
    /// The pills' corners, px at 100 %: 0 is square, 20 a whole pill.
    pub corners: u8,
    /// The colour of what is on or chosen.
    pub accent: Accent,
    pub overflow: Overflow,
    /// The main pill tells of a notification that comes, and of what plays, with its waves.
    pub pill_notifications: bool,
    /// They show over a full-screen app too, each on its card alone.
    pub notices_full_screen: bool,
    /// The one monitor they come out on, as `platform::wins::places` calls it, or [`MAIN`]; with [`ALL`], every one that has a bar.
    pub notices_on: String,
    /// A new message in one of the mailboxes is a notification of lumbak's own.
    pub mail_notices: bool,
    /// The code to sign in with that a notification brings is shown big, to be copied; and the text of a message that has just come is looked at for one.
    pub code_notices: bool,
    pub pill_media: bool,
    pub pill_waves: bool,
    /// Who sings it is written under the song's name.
    pub pill_artist: bool,
    /// Windows' own banners are kept quiet while the pill tells of the notifications.
    pub quiet_banners: bool,
    /// The status pill's panel: its parts, in their order (the foot is always the last); and in them the wide tiles and
    /// the small ones: any of them in either, and in one at most. Windows 10's panel has the same tiles.
    pub quick_sections: Vec<Section>,
    /// How that panel looks (`crate::theme`); its colour, in place of the theme's; and how much blacker than the theme says it is, 0 to 100.
    pub quick_theme: &'static str,
    pub quick_accent: Tint,
    pub quick_black: u8,
    pub quick_wide: Vec<Tile>,
    pub quick_small: Vec<Tile>,
    /// In the macOS look, what the notification center has under the notifications.
    pub center_cards: Vec<Card>,
    /// The keys the user has given to some of those tiles (`crate::shortcut`).
    pub quick_keys: Vec<(Tile, Shortcut)>,
    /// What the load's pill tells, in this order (none: as with its widget off), and how. A click on
    /// it opens its history, or Windows' task manager.
    pub load_values: Vec<Load>,
    /// Of those, the ones that aren't on the pill: only its history tells of them.
    pub load_panel: Vec<Load>,
    pub load_look: ValueLook,
    pub load_disks: LoadDisks,
    pub load_history: bool,
    /// Whose plans the AI widget tells of (one that isn't signed in on this PC is not told), how, and what of each limit.
    pub ai_providers: Vec<Ai>,
    /// Of those, the ones that aren't on the pill: only the panel tells of them.
    pub ai_panel: Vec<Ai>,
    /// What the user calls some of those, to tell the accounts of one provider apart.
    pub ai_names: Vec<(Ai, String)>,
    pub ai_look: ValueLook,
    pub ai_shows: AiShows,
    /// On each bar of its panel, a mark where an even pace would be by now.
    pub ai_pace: bool,
    /// The mailboxes whose messages the quick settings show, in the order they were added: only their addresses, and the server of
    /// one whose provider isn't known (`crate::mail`). The passwords are in Windows' vault.
    pub mail_boxes: Vec<Mailbox>,
    /// After how long with nobody using it a vault of passwords locks. It is all that is here of them.
    pub vault_lock: After,
    /// Which kinds of device the peripherals' widget tells of; how many on its pill, those with least battery; whether with
    /// their number or only what they are; from how much down (of 100) one is low; and whether only those that are go there.
    pub devices_kinds: Vec<Kind>,
    pub devices_many: u8,
    pub devices_numbers: bool,
    pub devices_low: u8,
    pub devices_only_low: bool,
    /// How long a call has lasted is always on its pill, not only while the pointer is there.
    pub talk_time: bool,
    /// Lumbi: its panel has a key to speak; and it answers when it is called, for which the microphone stays open.
    pub lumbi_mic: bool,
    pub lumbi_wake: bool,
    /// Who thinks of what it can't do by itself (`lumbi::Maker`), and with which of its models. Empty: nobody; the one it is set to.
    pub lumbi_ai: String,
    pub lumbi_model: String,
    /// How much that model is to think, in its provider's word. Empty: as is best for what is quick. It is about the model: with
    /// another it is empty again.
    pub lumbi_effort: String,
    /// The microphone Lumbi hears by, as Windows' audio devices have it. Empty: Windows' default one.
    pub lumbi_microphone: String,
    /// It may see the window in front without asking in each task. It is about who thinks: with another it is off again.
    pub lumbi_sees: bool,
    /// It does what it doesn't know with no question: never what matters (`lumbi::judge`). As the one before, it is about who thinks.
    pub lumbi_free: bool,
    /// Who hears what is said to it (`lumbi::live::known`): empty, whoever is best of what there is; whether it reads its answers
    /// aloud; and the makers the person let hear them, by their ids.
    pub lumbi_hears: String,
    pub lumbi_aloud: bool,
    pub lumbi_lent: String,
    /// A mark under an app for each of its windows (up to three), not one. A click on the app in
    /// front goes to its next window, not out of the way. A live picture can be dragged out of the
    /// previews: the window goes where it is dropped.
    pub window_marks: bool,
    pub drag_previews: bool,
    /// The Start menu's apps wear the look the bar's icons have.
    pub icons_in_start: bool,
    /// An app's menu offers to end its task: the process is cut, with nothing asked of it.
    pub end_task: bool,
    /// The bar's parts can't be dragged to another place, nor the Start button. (Its apps can.)
    pub lock_bar: bool,
    /// The parts that were taken off the bar, and where on the other edges of the screen they are. ([`Settings::hooked`] says which count.)
    pub hooks: Vec<Hook>,
    /// How many sections each edge has for them.
    pub hook_sections: u8,
    /// What is hooked at the edge that faces the bar's is on a bar too, from end to end, and windows stop at it. ([`Settings::far_bar_at`].)
    pub far_bar: bool,
    pub start_menu: StartMenu,
    /// Of our own Start menu, in our own looks. The mark is its tile's: with none, not read.
    pub start_icon: StartIcon,
    /// The picture's file (or a program, which has one), for the mark that is the user's own. Empty: none was chosen.
    pub start_image: String,
    /// What the mark is painted in; its own colours, else.
    pub start_tint: Tint,
    pub start_place: StartPlace,
    /// Of Windows' own Start too, whose button our looks have.
    pub start_side: StartSide,
    /// The Windows key opens it. Off, the key is Windows', and the tile or the pill still opens ours.
    pub start_key: bool,
    /// What it shows: the pins, the apps started most from it, the user's name, locking and leaving; and, only in
    /// the main pill's, the greeting with the day and the time.
    pub start_pins: bool,
    /// With the pins, those of Windows' own Start (`State::windows`).
    pub start_windows: bool,
    pub start_used: bool,
    pub start_user: bool,
    pub start_power: bool,
    pub start_greeting: bool,
    /// What it is made of, as the user arranged it with its pencil (`crate::blocks`). Empty: as it comes, by the switches above.
    pub start_blocks: Menu,
    /// The last arrangement that was the user's own work, to come back to from a ready-made one ([`Settings::arrange`]).
    pub start_own: Menu,
    /// Where the menu's search looks for files.
    pub search: Search,
    pub hours: Hours,
    pub clock_seconds: bool,
    pub clock_date: bool,
    /// The month comes out of the clock, by itself. Off, it is in the main pill's panel, which a click on the clock opens too.
    pub calendar_on_clock: bool,
    /// The clock goes at the end of the status pill, and its month under the quick settings. (Ours only: a flat bar is one already.)
    pub clock_in_status: bool,
    pub notifications: News,
    /// A folder of pictures named after apps, which are those apps' icons (`crate::own_icons`). Empty: none.
    pub icon_pack: String,
    /// A look that is as a system's was brings its icons (`crate::icon_packs::of_look`), in place of that pack while it is on.
    pub look_icons: bool,
    /// What is done to the bar's icons, all of them: `icon_tint`, `icon_tint_strength`, `icon_plate`, `icon_plate_corners`,
    /// `icon_border`, `icon_border_width`, `icon_glow` and `icon_scale`.
    pub icon_look: IconLook,
    /// Where new versions come from, and whether they are put in place without asking.
    pub update_channel: Channel,
    /// The parts of the bar, from the left. Always all of them, once each.
    pub order: Order,
    /// How many of them are at each end of the bar, the rest being in its middle; none: as the look has them (`Settings::cuts`).
    pub order_cuts: Option<Cuts>,
    pub language: Language,
    /// Of `Look::Macos`: the Dock's icons grow under the pointer; and how much more than they are, at the most, in hundredths.
    pub dock_grows: bool,
    pub dock_growth: u8,
    /// Never written down: these are the options of that strip of the look (`crate::mac::dress`), and not everybody's.
    pub strip: Option<Strip>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            look: Look::default(),
            position: Edge::Bottom,
            hide_automatically: false,
            hide_only_covered: false,
            screens: Screens::default(),
            apps_by_monitor: false,
            app_names: false,
            start_with_windows: true,
            resume_apps: false,
            rest_windows: false,
            light_motion: false,
            windows11_apps: Apps::default(),
            islands_glass: Glass::default(),
            pointer_light: false,
            font: Font::default(),
            bar_tint: Tint::Own,
            bar_tint_strength: Dye::OWN,
            bar_blur: Dye::OWN,
            widgets: vec![Widget::Load],
            alt_tab: AltTab::default(),
            alt_tab_keys: true,
            alt_tab_search: true,
            alt_tab_minimized: true,
            alt_tab_here: false,
            alt_tab_apps: false,
            alt_tab_size: AltTabSize::default(),
            alt_tab_behind: AltTabBehind::default(),
            alt_tab_docked: false,
            win_tab: WinTab::default(),
            charms: true,
            corners: 20,
            accent: Accent::Own,
            overflow: Overflow::default(),
            pill_notifications: true,
            notices_full_screen: true,
            notices_on: MAIN.into(),
            mail_notices: true,
            code_notices: true,
            pill_media: true,
            pill_waves: true,
            pill_artist: true,
            quiet_banners: false,
            quick_theme: crate::theme::own().id,
            quick_accent: Tint::Own,
            quick_black: 0,
            quick_sections: Section::ALL.map(|(section, _)| section).to_vec(),
            quick_wide: Tile::WIDE.to_vec(),
            quick_small: Tile::FIRST.to_vec(),
            center_cards: Card::FIRST.to_vec(),
            quick_keys: Vec::new(),
            load_values: vec![Load::Cpu, Load::Ram],
            load_panel: Vec::new(),
            load_look: ValueLook::default(),
            load_disks: LoadDisks::default(),
            load_history: true,
            ai_providers: vec![Ai::CLAUDE, Ai::CODEX],
            ai_panel: Vec::new(),
            ai_names: Vec::new(),
            ai_look: ValueLook::default(),
            ai_shows: AiShows::default(),
            ai_pace: false,
            mail_boxes: Vec::new(),
            vault_lock: After::default(),
            devices_kinds: Kind::ALL.map(|(kind, _)| kind).to_vec(),
            devices_many: 1,
            devices_numbers: true,
            devices_low: 20,
            devices_only_low: false,
            talk_time: false,
            lumbi_mic: true,
            lumbi_wake: false,
            lumbi_ai: String::new(),
            lumbi_model: String::new(),
            lumbi_effort: String::new(),
            lumbi_microphone: String::new(),
            lumbi_sees: false,
            lumbi_free: false,
            lumbi_hears: String::new(),
            lumbi_aloud: false,
            lumbi_lent: String::new(),
            window_marks: true,
            end_task: true,
            lock_bar: false,
            hooks: Vec::new(),
            hook_sections: 5,
            far_bar: false,
            drag_previews: true,
            icons_in_start: false,
            start_menu: StartMenu::default(),
            start_icon: StartIcon::default(),
            start_image: String::new(),
            start_tint: Tint::Own,
            start_place: StartPlace::default(),
            start_side: StartSide::default(),
            start_key: true,
            start_pins: true,
            start_windows: true,
            start_used: false,
            start_user: true,
            start_power: true,
            start_greeting: true,
            start_blocks: Menu::default(),
            start_own: Menu::default(),
            search: Search::default(),
            hours: Hours::default(),
            clock_seconds: false,
            clock_date: false,
            calendar_on_clock: false,
            clock_in_status: false,
            notifications: News::default(),
            icon_pack: String::new(),
            look_icons: false,
            icon_look: IconLook::default(),
            update_channel: Channel::default(),
            order: Part::FIRST,
            order_cuts: None,
            language: Language::default(),
            dock_grows: true,
            dock_growth: 50,
            strip: None,
        }
    }
}

impl Settings {
    /// The pack of icons that goes with the look in use, where the user has that on.
    pub fn look_pack(&self) -> Option<&'static crate::icon_packs::Ready> {
        crate::icon_packs::of_look(self.look).filter(|_| self.look_icons)
    }

    /// How many of the parts are at each end of the bar: those the user took there, or as the look has them.
    pub fn cuts(&self) -> Cuts {
        self.order_cuts.unwrap_or_else(|| self.own_cuts(&self.order))
    }

    /// As the look has them, in that order: on one bar the apps are in the middle and the rest at the ends; islands are together.
    fn own_cuts(&self, order: &Order) -> Cuts {
        let apps = order.iter().position(|part| *part == Part::Apps).unwrap_or(0);
        if self.look == Look::Base { (apps, order.len() - 1 - apps) } else { (0, 0) }
    }

    /// The parts go in that order from now on, so many at each end. (As the look would have them: it still says.)
    pub fn set_order(&mut self, order: Order, cuts: Cuts) {
        self.order_cuts = Some(cuts).filter(|cuts| *cuts != self.own_cuts(&order));
        self.order = order;
    }

    /// Where that part is hooked, if it is off the bar. (Not on the edge that the bar itself is at now: there it is on the bar, until that changes.)
    pub fn hooked(&self, part: Part) -> Option<Hook> {
        self.hooks.iter().copied().find(|hook| hook.part == part && hook.edge != self.row_edge()).map(|hook| Hook { place: hook::settled(hook.place, self.hook_sections), ..hook })
    }

    /// The edge that the widgets are at.
    fn row_edge(&self) -> Edge {
        if self.look == Look::Macos { Edge::Top } else { self.edge() }
    }

    /// Whether there may be a bar at that edge too: the one that faces ours, if ours lies. (macOS' look has one at each.)
    pub fn may_have_bar(&self, edge: Edge) -> bool {
        self.look != Look::Macos && !edge.stands() && edge == self.edge().across()
    }

    /// And whether there is, once something is hooked there.
    pub fn far_bar_at(&self, edge: Edge) -> bool {
        self.far_bar && self.may_have_bar(edge)
    }

    /// It is hooked there from now on, before that other one if it is in the same section, else after all of them; or back on the bar.
    pub fn hook(&mut self, part: Part, to: Option<Hook>, before: Option<Part>) {
        self.hooks.retain(|hook| hook.part != part);
        let Some(to) = to else { return };
        let at = self.hooks.iter().position(|hook| Some(hook.part) == before).unwrap_or(self.hooks.len());
        self.hooks.insert(at, to);
    }


    /// The edge the bar is at: `position`. (Of the two of macOS', the Dock. At a side, one of a flat look lies at the bottom, for now.)
    pub fn edge(&self) -> Edge {
        match self.look {
            look if look.flat() && self.position.stands() => Edge::Bottom,
            // (The top is the menu bar's.)
            Look::Macos if self.position == Edge::Top => Edge::Bottom,
            _ => self.position,
        }
    }

    /// What our glass is dyed with, the accent being `accent`. (Windows' looks have their own colours: nothing in them is.)
    pub fn dye(&self, accent: Rgb) -> Dye {
        if self.look.flat() { Dye::default() } else { Dye::new(self.bar_tint.colour(accent), self.bar_tint_strength) }
    }

    /// That widget is on.
    pub fn has(&self, widget: Widget) -> bool {
        self.widgets.contains(&widget)
    }

    /// That widget is on if it was off, and off if it was on.
    pub fn turn(&mut self, widget: Widget) {
        if self.has(widget) {
            self.widgets.retain(|w| *w != widget);
        } else {
            self.widgets.push(widget);
        }
    }

    /// The load's values that go on the pill, in their order. One always does while there are any: the click that opens the history
    /// is on it; and all do with no history to tell the rest.
    pub fn load_pill(&self) -> Vec<Load> {
        let pill: Vec<Load> = self.load_values.iter().copied().filter(|load| !self.load_panel.contains(load)).collect();
        match self.load_values.first() {
            _ if !self.load_history => self.load_values.clone(),
            Some(first) if pill.is_empty() => vec![*first],
            _ => pill,
        }
    }

    /// Those go on the pill if none of them did, and off it if one did; but not the last there.
    pub fn load_turn(&mut self, of: &[Load]) {
        let mut pill = self.load_pill();
        if pill.iter().any(|load| of.contains(load)) {
            pill.retain(|load| !of.contains(load));
        } else {
            pill.extend(of);
        }
        if !pill.is_empty() {
            self.load_panel = self.load_values.iter().copied().filter(|load| !pill.contains(load)).collect();
        }
    }

    /// Those of the AI's providers that go on the pill, in their order.
    pub fn ai_pill(&self) -> Vec<Ai> {
        self.ai_providers.iter().copied().filter(|ai| !self.ai_panel.contains(ai)).take(PILL).collect()
    }

    /// Another of the AI's providers, after those there are: on the pill too, while there is room.
    pub fn ai_add(&mut self, ai: Ai) {
        if self.ai_providers.contains(&ai) {
            return;
        }
        self.ai_panel.retain(|a| *a != ai);
        if self.ai_pill().len() == PILL {
            self.ai_panel.push(ai);
        }
        self.ai_providers.push(ai);
    }

    pub fn ai_remove(&mut self, ai: Ai) {
        self.ai_providers.retain(|a| *a != ai);
        self.ai_panel.retain(|a| *a != ai);
        self.ai_names.retain(|a| a.0 != ai);
    }

    /// The name the user gave that account.
    pub fn ai_name(&self, ai: Ai) -> Option<&str> {
        self.ai_names.iter().find(|a| a.0 == ai).map(|a| &*a.1)
    }

    /// The user calls it that from now on; or by no name, with nothing in it.
    pub fn ai_call(&mut self, ai: Ai, name: &str) {
        self.ai_names.retain(|a| a.0 != ai);
        self.ai_names.extend(ai::called(name).map(|name| (ai, name)));
    }

    /// What it is told by: its provider's name, with the user's own for it; or, without one, with its number, if another of that
    /// provider's is there. (The first goes by the provider's name alone.)
    pub fn ai_told(&self, ai: Ai) -> String {
        let name = ai.source().name;
        let other = self.ai_providers.iter().any(|a| *a != ai && a.place() == ai.place());
        match self.ai_name(ai) {
            Some(own) => format!("{name} {own}"),
            None if other && ai.number() > 1 => format!("{name} {}", ai.number()),
            None => name.to_string(),
        }
    }

    /// One place up in their order. The first has none above it.
    pub fn ai_up(&mut self, ai: Ai) {
        up(&mut self.ai_providers, ai);
    }

    /// On the pill if it was not, while there is room; and off it if it was.
    pub fn ai_turn(&mut self, ai: Ai) {
        let pill = self.ai_pill();
        if pill.contains(&ai) {
            self.ai_panel.push(ai);
        } else if pill.len() < PILL {
            self.ai_panel.retain(|a| *a != ai);
        }
    }

    /// A tile the user no longer has leaves its keys: with it out of the panel nobody would find them.
    pub fn keys_follow(&mut self) {
        self.quick_keys = owned(std::mem::take(&mut self.quick_keys), &self.quick_wide, &self.quick_small);
    }

    /// The keys Windows is to be asked for: those of the tiles in a section that shows. (The looks of Windows have the tiles without the
    /// sections, and no place for what only our own panel has: there those keys stay everybody's.)
    pub fn keys_live(&self) -> Vec<(Tile, Shortcut)> {
        let flat = self.look.flat();
        let there = |of: Section, all: &[Tile], tile: Tile| (flat || self.quick_sections.contains(&of)) && all.contains(&tile);
        let live = |tile: Tile| !(flat && tile.is_ours()) && (there(Section::Wide, &self.quick_wide, tile) || there(Section::Small, &self.quick_small, tile));
        self.quick_keys.iter().copied().filter(|(tile, _)| live(*tile)).collect()
    }

    /// `settings.toml` in `dir`. What is missing or wrong keeps its default, key by key.
    pub fn load(dir: &Path) -> Settings {
        Settings::from_table(&store::load(dir, FILE))
    }

    pub fn save(&self, dir: &Path) -> io::Result<()> {
        store::save(dir, FILE, &self.values())
    }

    /// Whether anything was ever written down in `dir`. (To be asked before [`Settings::load`], which puts a file that makes no
    /// sense away. One that can't be looked at is there.)
    pub fn are_there(dir: &Path) -> bool {
        dir.join(FILE).try_exists().unwrap_or(true)
    }

    pub(crate) fn from_table(t: &Table) -> Settings {
        let d = Settings::default();
        let hundredths = |key, was: u8| t.real(key).map_or(was, |v| (v * 100.0).round().clamp(0.0, 100.0) as u8);
        let (order, order_cuts) = ordered(t);
        let ai_providers = t.list("ai_providers").map_or(d.ai_providers.clone(), |list| each_once(list.iter().filter_map(|id| Ai::of(id))));
        let (quick_wide, quick_small) = tiles([t.list("quick_wide"), t.list("quick_small")].map(|list| list.map(|names| known(names, &Tile::ALL))), &d);
        Settings {
            look: t.text("look").and_then(Look::called).unwrap_or(d.look),
            position: match t.text("position") {
                Some("top") => Edge::Top,
                Some("left") => Edge::Left,
                Some("right") => Edge::Right,
                _ => Edge::Bottom,
            },
            hide_automatically: t.flag("hide_automatically").unwrap_or(d.hide_automatically),
            hide_only_covered: t.flag("hide_only_covered").unwrap_or(d.hide_only_covered),
            screens: match t.text("screens") {
                Some("main") => Screens::MainOnly,
                _ => Screens::All,
            },
            apps_by_monitor: t.flag("apps_by_monitor").unwrap_or(d.apps_by_monitor),
            app_names: t.flag("app_names").unwrap_or(d.app_names),
            start_with_windows: t.flag("start_with_windows").unwrap_or(d.start_with_windows),
            resume_apps: t.flag("resume_apps").unwrap_or(d.resume_apps),
            rest_windows: t.flag("rest_windows").unwrap_or(d.rest_windows),
            light_motion: t.flag("light_motion").unwrap_or(d.light_motion),
            windows11_apps: match t.text("windows11_apps") {
                Some("left") => Apps::Left,
                _ => Apps::Centred,
            },
            pointer_light: t.flag("pointer_light").unwrap_or(d.pointer_light),
            islands_glass: match t.text("islands_glass") {
                Some("liquid") => Glass::Liquid,
                _ => Glass::Blur,
            },
            font: match t.text("font") {
                Some("windows") => Font::Windows,
                _ => Font::Inter,
            },
            bar_tint: t.text("bar_tint").map_or(d.bar_tint, Tint::parse),
            bar_tint_strength: hundredths("bar_tint_strength", d.bar_tint_strength),
            bar_blur: hundredths("bar_blur", d.bar_blur),
            widgets: match t.list("widgets") {
                Some(list) => known(list, &Widget::ALL),
                // (A file of before there were widgets: the load had a switch of its own.)
                None if t.flag("system_load") == Some(false) => Vec::new(),
                None => d.widgets,
            },
            alt_tab: match t.text("alt_tab") {
                Some("pictures") => AltTab::Pictures,
                Some("icons") => AltTab::Icons,
                Some("carousel") => AltTab::Carousel,
                Some("list") => AltTab::List,
                _ => AltTab::Windows,
            },
            alt_tab_keys: t.flag("alt_tab_keys").unwrap_or(d.alt_tab_keys),
            alt_tab_search: t.flag("alt_tab_search").unwrap_or(d.alt_tab_search),
            alt_tab_minimized: t.flag("alt_tab_minimized").unwrap_or(d.alt_tab_minimized),
            alt_tab_here: t.flag("alt_tab_here").unwrap_or(d.alt_tab_here),
            alt_tab_apps: t.flag("alt_tab_apps").unwrap_or(d.alt_tab_apps),
            alt_tab_size: match t.text("alt_tab_size") {
                Some("small") => AltTabSize::Small,
                Some("large") => AltTabSize::Large,
                _ => AltTabSize::Medium,
            },
            alt_tab_docked: t.flag("alt_tab_docked").unwrap_or(d.alt_tab_docked),
            win_tab: if t.text("win_tab") == Some("windows") { WinTab::Windows } else { WinTab::Lumbak },
            charms: t.flag("charms").unwrap_or(d.charms),
            alt_tab_behind: match t.text("alt_tab_behind") {
                Some("dim") => AltTabBehind::Dim,
                _ => AltTabBehind::Nothing,
            },
            corners: t.int("corners").map_or(d.corners, |n| n.clamp(0, 20) as u8),
            accent: t.text("accent").map_or(d.accent, Accent::parse),
            overflow: match t.text("overflow") {
                Some("scroll") => Overflow::Scroll,
                _ => Overflow::Compress,
            },
            pill_notifications: t.flag("pill_notifications").unwrap_or(d.pill_notifications),
            notices_full_screen: t.flag("notices_full_screen").unwrap_or(d.notices_full_screen),
            notices_on: t.text("notices_on").filter(|on| !on.is_empty()).unwrap_or(MAIN).chars().filter(char::is_ascii_alphanumeric).take(16).collect(),
            mail_notices: t.flag("mail_notices").unwrap_or(d.mail_notices),
            code_notices: t.flag("code_notices").unwrap_or(d.code_notices),
            pill_media: t.flag("pill_media").unwrap_or(d.pill_media),
            pill_waves: t.flag("pill_waves").unwrap_or(d.pill_waves),
            pill_artist: t.flag("pill_artist").unwrap_or(d.pill_artist),
            quiet_banners: t.flag("quiet_banners").unwrap_or(d.quiet_banners),
            quick_theme: t.text("quick_theme").map_or(d.quick_theme, |id| crate::theme::named(id).id),
            quick_accent: t.text("quick_accent").map_or(d.quick_accent, Tint::parse),
            quick_black: hundredths("quick_black", d.quick_black),
            quick_sections: t.list("quick_sections").map_or(d.quick_sections, |list| known(list, &Section::ALL)),
            quick_keys: owned(t.list("quick_keys").map(shortcut::read).unwrap_or_default(), &quick_wide, &quick_small),
            quick_wide,
            quick_small,
            center_cards: t.list("center_cards").map_or(d.center_cards, |names| known(names, &Card::ALL)),
            load_values: t.list("load_values").map_or(d.load_values, |list| known(list, &Load::ALL)),
            load_panel: t.list("load_panel").map_or(d.load_panel, |list| known(list, &Load::ALL)),
            load_look: ValueLook::read(t.text("load_look")),
            load_disks: match t.text("load_disks") {
                Some("all") => LoadDisks::All,
                _ => LoadDisks::Windows,
            },
            load_history: t.flag("load_history").unwrap_or(d.load_history),
            ai_panel: t.list("ai_panel").map_or(d.ai_panel, |list| each_once(list.iter().filter_map(|id| Ai::of(id)))),
            ai_names: ai_names(t.list("ai_names").unwrap_or_default(), &ai_providers),
            ai_providers,
            ai_look: Some(ValueLook::read(t.text("ai_look"))).filter(|look| *look != ValueLook::Charts).unwrap_or_default(),
            ai_pace: t.flag("ai_pace").unwrap_or(d.ai_pace),
            mail_boxes: t.list("mail_boxes").map_or(d.mail_boxes, |list| each_once(list.iter().filter_map(|line| Mailbox::read(line)))),
            vault_lock: t.text("vault_lock").and_then(|name| After::ALL.into_iter().find(|after| after.name() == name)).unwrap_or_default(),
            devices_kinds: t.list("devices_kinds").map_or(d.devices_kinds, |list| known(list, &Kind::ALL)),
            devices_many: t.int("devices_many").map_or(d.devices_many, |n| n.clamp(1, devices::PILL.into()) as u8),
            devices_numbers: t.flag("devices_numbers").unwrap_or(d.devices_numbers),
            devices_low: t.int("devices_low").map_or(d.devices_low, |n| n.clamp(1, 99) as u8),
            devices_only_low: t.flag("devices_only_low").unwrap_or(d.devices_only_low),
            talk_time: t.flag("talk_time").unwrap_or(d.talk_time),
            lumbi_mic: t.flag("lumbi_mic").unwrap_or(d.lumbi_mic),
            lumbi_wake: t.flag("lumbi_wake").unwrap_or(d.lumbi_wake),
            lumbi_ai: t.text("lumbi_ai").and_then(crate::lumbi::Maker::of).map_or(String::new(), |m| m.id.into()),
            lumbi_model: t.text("lumbi_model").filter(|m| crate::lumbi::wire::model(m)).map_or(String::new(), String::from),
            lumbi_effort: t.text("lumbi_effort").filter(|e| crate::lumbi::wire::effort(e)).map_or(String::new(), String::from),
            lumbi_microphone: t.text("lumbi_microphone").filter(|id| id.len() <= 200 && id.bytes().all(|b| b.is_ascii_graphic() && b != b'"' && b != b'\\')).map_or(String::new(), String::from),
            lumbi_sees: t.flag("lumbi_sees").unwrap_or(d.lumbi_sees),
            lumbi_free: t.flag("lumbi_free").unwrap_or(d.lumbi_free),
            lumbi_hears: t.text("lumbi_hears").filter(|h| crate::lumbi::live::known(h)).map_or(String::new(), String::from),
            lumbi_aloud: t.flag("lumbi_aloud").unwrap_or(d.lumbi_aloud),
            lumbi_lent: t.text("lumbi_lent").map_or(String::new(), |l| l.split(' ').filter_map(crate::lumbi::Maker::of).map(|m| m.id).collect::<Vec<_>>().join(" ")),
            ai_shows: if t.text("ai_shows") == Some("left") { AiShows::Left } else { AiShows::Used },
            window_marks: t.flag("window_marks").unwrap_or(d.window_marks),
            end_task: t.flag("end_task").unwrap_or(d.end_task),
            lock_bar: t.flag("lock_bar").unwrap_or(d.lock_bar),
            drag_previews: t.flag("drag_previews").unwrap_or(d.drag_previews),
            icons_in_start: t.flag("icons_in_start").unwrap_or(d.icons_in_start),
            start_menu: match t.text("start_menu") {
                Some("tile") => StartMenu::Tile,
                Some("windows") => StartMenu::Windows,
                _ => d.start_menu,
            },
            start_icon: t.text("start_icon").and_then(|name| StartIcon::ALL.iter().find(|(_, n)| *n == name)).map_or(d.start_icon, |i| i.0),
            start_image: t.text("start_image").unwrap_or_default().to_string(),
            start_tint: t.text("start_tint").map_or(d.start_tint, Tint::parse),
            start_place: match t.text("start_place") {
                Some("middle") => StartPlace::Middle,
                _ => StartPlace::Tile,
            },
            hook_sections: t.int("hook_sections").and_then(|n| hook::SECTIONS.into_iter().find(|of| i64::from(*of) == n)).unwrap_or(d.hook_sections),
            far_bar: t.flag("far_bar").unwrap_or(d.far_bar),
            hooks: t.list("hooks").unwrap_or_default().iter().filter_map(|line| Hook::read(line)).fold(Vec::new(), |mut all, hook| {
                if all.iter().all(|one: &Hook| one.part != hook.part) {
                    all.push(hook);
                }
                all
            }),
            start_side: if t.text("start_side") == Some("end") { StartSide::End } else { StartSide::Start },
            start_key: t.flag("start_key").unwrap_or(d.start_key),
            start_pins: t.flag("start_pins").unwrap_or(d.start_pins),
            start_windows: t.flag("start_windows").unwrap_or(d.start_windows),
            start_used: t.flag("start_used").unwrap_or(d.start_used),
            start_user: t.flag("start_user").unwrap_or(d.start_user),
            start_power: t.flag("start_power").unwrap_or(d.start_power),
            start_greeting: t.flag("start_greeting").unwrap_or(d.start_greeting),
            start_blocks: t.list("start_blocks").map(Menu::read).unwrap_or_default(),
            start_own: t.list("start_own").or(t.list("start_blocks")).map(Menu::read).filter(|own| own.ready().is_none()).unwrap_or_default(),
            search: Search {
                folders: t.list("search_folders").unwrap_or_default().to_vec(),
                leave_out: t.list("search_leave_out").unwrap_or_default().to_vec(),
                hidden: t.flag("search_hidden").unwrap_or(d.search.hidden),
                windows: t.flag("search_windows").unwrap_or(d.search.windows),
            },
            hours: match t.text("hours") {
                Some("12") => Hours::Twelve,
                Some("24") => Hours::Whole,
                _ => Hours::Windows,
            },
            clock_seconds: t.flag("clock_seconds").unwrap_or(d.clock_seconds),
            clock_date: t.flag("clock_date").unwrap_or(d.clock_date),
            // (Once, a joined clock had the month whatever this said: those who had it so keep it.)
            calendar_on_clock: t.flag("month_on_clock").unwrap_or_else(|| ["calendar_on_clock", "clock_in_status"].iter().any(|key| t.flag(key) == Some(true))),
            clock_in_status: t.flag("clock_in_status").unwrap_or(d.clock_in_status),
            notifications: match t.text("notifications") {
                Some("own") => News::Own,
                Some("clock") => News::Clock,
                _ => News::Pill,
            },
            icon_pack: t.text("icon_pack").unwrap_or_default().to_string(),
            look_icons: t.flag("look_icons").unwrap_or(d.look_icons),
            icon_look: IconLook {
                tint: t.text("icon_tint").map_or(d.icon_look.tint, Tint::parse),
                strength: hundredths("icon_tint_strength", d.icon_look.strength),
                plate: t.text("icon_plate").map_or(d.icon_look.plate, Tint::parse_plate),
                round: hundredths("icon_plate_corners", d.icon_look.round),
                border: t.text("icon_border").map_or(d.icon_look.border, Tint::parse),
                thick: hundredths("icon_border_width", d.icon_look.thick),
                glow: hundredths("icon_glow", d.icon_look.glow),
                scale: hundredths("icon_scale", d.icon_look.scale),
            }
            .within(),
            update_channel: match t.text("update_channel") {
                Some("nightly") => Channel::Nightly,
                _ => Channel::Stable,
            },
            order,
            order_cuts,
            language: t.text("language").and_then(|code| Language::ALL.iter().find(|l| l.1 == code)).map_or(Language::Auto, |l| l.0),
            dock_grows: t.flag("dock_grows").unwrap_or(d.dock_grows),
            dock_growth: hundredths("dock_growth", d.dock_growth).max(mac::LEAST),
            strip: None,
        }
    }

    pub(crate) fn values(&self) -> Vec<(&'static str, Value)> {
        let text = |t: &str| Value::Text(t.into());
        let name = |names: &[(Part, &'static str)], part: Part| names.iter().find(|(p, _)| *p == part).map_or(String::new(), |(_, n)| n.to_string());
        vec![
            ("look", text(self.look.name())),
            (
                "position",
                text(match self.position {
                    Edge::Bottom => "bottom",
                    Edge::Top => "top",
                    Edge::Left => "left",
                    Edge::Right => "right",
                }),
            ),
            ("hide_automatically", Value::Bool(self.hide_automatically)),
            ("hide_only_covered", Value::Bool(self.hide_only_covered)),
            ("screens", text(if self.screens == Screens::All { "all" } else { "main" })),
            ("apps_by_monitor", Value::Bool(self.apps_by_monitor)),
            ("app_names", Value::Bool(self.app_names)),
            ("start_with_windows", Value::Bool(self.start_with_windows)),
            ("resume_apps", Value::Bool(self.resume_apps)),
            ("rest_windows", Value::Bool(self.rest_windows)),
            ("light_motion", Value::Bool(self.light_motion)),
            ("windows11_apps", text(if self.windows11_apps == Apps::Left { "left" } else { "centred" })),
            ("pointer_light", Value::Bool(self.pointer_light)),
            ("islands_glass", text(if self.islands_glass == Glass::Liquid { "liquid" } else { "blur" })),
            ("font", text(if self.font == Font::Windows { "windows" } else { "inter" })),
            ("bar_tint", Value::Text(self.bar_tint.text())),
            ("bar_tint_strength", Value::Real(self.bar_tint_strength as f64 / 100.0)),
            ("bar_blur", Value::Real(self.bar_blur as f64 / 100.0)),
            ("widgets", names(&self.widgets, &Widget::ALL)),
            ("alt_tab", text(match self.alt_tab {
                AltTab::Windows => "windows",
                AltTab::Pictures => "pictures",
                AltTab::Icons => "icons",
                AltTab::Carousel => "carousel",
                AltTab::List => "list",
            })),
            ("alt_tab_keys", Value::Bool(self.alt_tab_keys)),
            ("alt_tab_search", Value::Bool(self.alt_tab_search)),
            ("alt_tab_minimized", Value::Bool(self.alt_tab_minimized)),
            ("alt_tab_here", Value::Bool(self.alt_tab_here)),
            ("alt_tab_apps", Value::Bool(self.alt_tab_apps)),
            ("alt_tab_size", text(match self.alt_tab_size {
                AltTabSize::Small => "small",
                AltTabSize::Medium => "medium",
                AltTabSize::Large => "large",
            })),
            ("alt_tab_behind", text(if self.alt_tab_behind == AltTabBehind::Dim { "dim" } else { "none" })),
            ("alt_tab_docked", Value::Bool(self.alt_tab_docked)),
            ("win_tab", text(if self.win_tab == WinTab::Lumbak { "lumbak" } else { "windows" })),
            ("charms", Value::Bool(self.charms)),
            ("corners", Value::Int(self.corners as i64)),
            ("accent", Value::Text(self.accent.text())),
            ("overflow", text(if self.overflow == Overflow::Scroll { "scroll" } else { "compress" })),
            ("pill_notifications", Value::Bool(self.pill_notifications)),
            ("notices_full_screen", Value::Bool(self.notices_full_screen)),
            ("notices_on", text(&self.notices_on)),
            ("mail_notices", Value::Bool(self.mail_notices)),
            ("code_notices", Value::Bool(self.code_notices)),
            ("pill_media", Value::Bool(self.pill_media)),
            ("pill_waves", Value::Bool(self.pill_waves)),
            ("pill_artist", Value::Bool(self.pill_artist)),
            ("quiet_banners", Value::Bool(self.quiet_banners)),
            ("quick_theme", text(self.quick_theme)),
            ("quick_accent", Value::Text(self.quick_accent.text())),
            ("quick_black", Value::Real(self.quick_black as f64 / 100.0)),
            ("quick_sections", names(&self.quick_sections, &Section::ALL)),
            ("quick_wide", names(&self.quick_wide, &Tile::ALL)),
            ("quick_small", names(&self.quick_small, &Tile::ALL)),
            ("center_cards", names(&self.center_cards, &Card::ALL)),
            ("quick_keys", Value::List(shortcut::lines(&self.quick_keys))),
            ("load_values", names(&self.load_values, &Load::ALL)),
            ("load_panel", names(&self.load_panel, &Load::ALL)),
            ("load_look", text(self.load_look.name())),
            ("load_disks", text(if self.load_disks == LoadDisks::All { "all" } else { "windows" })),
            ("load_history", Value::Bool(self.load_history)),
            ("ai_providers", Value::List(self.ai_providers.iter().map(|ai| ai.id()).collect())),
            ("ai_panel", Value::List(self.ai_panel.iter().map(|ai| ai.id()).collect())),
            ("ai_names", Value::List(self.ai_names.iter().map(|(ai, name)| format!("{}={name}", ai.id())).collect())),
            ("ai_look", text(self.ai_look.name())),
            ("ai_pace", Value::Bool(self.ai_pace)),
            ("ai_shows", text(if self.ai_shows == AiShows::Left { "left" } else { "used" })),
            ("mail_boxes", Value::List(self.mail_boxes.iter().map(Mailbox::line).collect())),
            ("vault_lock", text(self.vault_lock.name())),
            ("devices_kinds", names(&self.devices_kinds, &Kind::ALL)),
            ("devices_many", Value::Int(self.devices_many.into())),
            ("devices_numbers", Value::Bool(self.devices_numbers)),
            ("devices_low", Value::Int(self.devices_low.into())),
            ("devices_only_low", Value::Bool(self.devices_only_low)),
            ("talk_time", Value::Bool(self.talk_time)),
            ("lumbi_mic", Value::Bool(self.lumbi_mic)),
            ("lumbi_wake", Value::Bool(self.lumbi_wake)),
            ("lumbi_ai", Value::Text(self.lumbi_ai.clone())),
            ("lumbi_model", Value::Text(self.lumbi_model.clone())),
            ("lumbi_effort", Value::Text(self.lumbi_effort.clone())),
            ("lumbi_microphone", Value::Text(self.lumbi_microphone.clone())),
            ("lumbi_sees", Value::Bool(self.lumbi_sees)),
            ("lumbi_free", Value::Bool(self.lumbi_free)),
            ("lumbi_hears", Value::Text(self.lumbi_hears.clone())),
            ("lumbi_aloud", Value::Bool(self.lumbi_aloud)),
            ("lumbi_lent", Value::Text(self.lumbi_lent.clone())),
            ("window_marks", Value::Bool(self.window_marks)),
            ("end_task", Value::Bool(self.end_task)),
            ("lock_bar", Value::Bool(self.lock_bar)),
            ("drag_previews", Value::Bool(self.drag_previews)),
            ("icons_in_start", Value::Bool(self.icons_in_start)),
            ("start_menu", text(match self.start_menu {
                StartMenu::Tile => "tile",
                StartMenu::Pill => "pill",
                StartMenu::Windows => "windows",
            })),
            ("start_icon", text(StartIcon::ALL.iter().find(|(i, _)| *i == self.start_icon).map_or("", |i| i.1))),
            ("start_image", text(&self.start_image)),
            ("start_tint", Value::Text(self.start_tint.text())),
            ("start_place", text(if self.start_place == StartPlace::Middle { "middle" } else { "tile" })),
            ("hook_sections", Value::Int(self.hook_sections.into())),
            ("far_bar", Value::Bool(self.far_bar)),
            ("hooks", Value::List(self.hooks.iter().filter_map(Hook::told).collect())),
            ("start_side", text(if self.start_side == StartSide::End { "end" } else { "start" })),
            ("start_key", Value::Bool(self.start_key)),
            ("start_pins", Value::Bool(self.start_pins)),
            ("start_windows", Value::Bool(self.start_windows)),
            ("start_used", Value::Bool(self.start_used)),
            ("start_user", Value::Bool(self.start_user)),
            ("start_power", Value::Bool(self.start_power)),
            ("start_greeting", Value::Bool(self.start_greeting)),
            ("start_blocks", Value::List(self.start_blocks.lines())),
            ("start_own", Value::List(self.start_own.lines())),
            ("search_folders", Value::List(self.search.folders.clone())),
            ("search_leave_out", Value::List(self.search.leave_out.clone())),
            ("search_hidden", Value::Bool(self.search.hidden)),
            ("search_windows", Value::Bool(self.search.windows)),
            ("hours", text(match self.hours {
                Hours::Windows => "windows",
                Hours::Twelve => "12",
                Hours::Whole => "24",
            })),
            ("clock_seconds", Value::Bool(self.clock_seconds)),
            ("clock_date", Value::Bool(self.clock_date)),
            ("month_on_clock", Value::Bool(self.calendar_on_clock)),
            ("clock_in_status", Value::Bool(self.clock_in_status)),
            ("notifications", text(match self.notifications {
                News::Pill => "pill",
                News::Own => "own",
                News::Clock => "clock",
            })),
            ("icon_pack", text(&self.icon_pack)),
            ("look_icons", Value::Bool(self.look_icons)),
            ("icon_tint", Value::Text(self.icon_look.tint.text())),
            ("icon_tint_strength", Value::Real(self.icon_look.strength as f64 / 100.0)),
            ("icon_plate", Value::Text(self.icon_look.plate.text())),
            ("icon_plate_corners", Value::Real(self.icon_look.round as f64 / 100.0)),
            ("icon_border", Value::Text(self.icon_look.border.text())),
            ("icon_border_width", Value::Real(self.icon_look.thick as f64 / 100.0)),
            ("icon_glow", Value::Real(self.icon_look.glow as f64 / 100.0)),
            ("icon_scale", Value::Real(self.icon_look.scale as f64 / 100.0)),
            ("update_channel", text(self.update_channel.name())),
            ("order", Value::List(self.order.iter().map(|part| name(&Part::ALL, *part)).collect())),
            // (Below zero: the look says.)
            ("order_left", Value::Int(self.order_cuts.map_or(-1, |cuts| cuts.0 as i64))),
            ("order_right", Value::Int(self.order_cuts.map_or(-1, |cuts| cuts.1 as i64))),
            ("language", text(self.language.code())),
            ("dock_grows", Value::Bool(self.dock_grows)),
            ("dock_growth", Value::Real(self.dock_growth as f64 / 100.0)),
        ]
    }
}

impl Settings {
    /// The Start menu is made of those (of none: as it comes). What the user made by hand is kept for when a ready-made one takes
    /// its place.
    pub fn arrange(&mut self, menu: Menu) {
        if !menu.is_empty() && menu.ready().is_none() {
            self.start_own.clone_from(&menu);
        }
        self.start_blocks = menu;
    }
}

/// That one of the list goes a place up. The first, and one that isn't there, stay.
pub fn up<T: PartialEq>(list: &mut [T], what: T) {
    if let Some(at) = list.iter().position(|w| *w == what).filter(|at| *at > 0) {
        list.swap(at, at - 1);
    }
}

/// Those, by the names `all` has for them.
fn names<T: PartialEq>(list: &[T], all: &[(T, &str)]) -> Value {
    Value::List(list.iter().filter_map(|what| all.iter().find(|(w, _)| w == what)).map(|(_, n)| n.to_string()).collect())
}

/// What a list of names says, of `all` there is: each once, and none that isn't known.
fn known<T: Copy + PartialEq>(list: &[String], all: &[(T, &str)]) -> Vec<T> {
    each_once(list.iter().filter_map(|name| all.iter().find(|(_, n)| n == name)).map(|(what, _)| *what))
}

/// The wide tiles and the small ones. One that is said in both is wide; and where the file says nothing they are as at first, but
/// for those it has in the other.
fn tiles([wide, small]: [Option<Vec<Tile>>; 2], first: &Settings) -> (Vec<Tile>, Vec<Tile>) {
    let but = |all: Vec<Tile>, other: &[Tile]| all.into_iter().filter(|tile| !other.contains(tile)).collect::<Vec<_>>();
    let wide = wide.unwrap_or_else(|| but(first.quick_wide.clone(), small.as_deref().unwrap_or_default()));
    let small = but(small.unwrap_or_else(|| first.quick_small.clone()), &wide);
    (wide, small)
}

/// The names of the accounts there are, each "id=name", and one for each.
fn ai_names(lines: &[String], of: &[Ai]) -> Vec<(Ai, String)> {
    let mut found: Vec<(Ai, String)> = Vec::new();
    for (id, name) in lines.iter().filter_map(|line| line.split_once('=')) {
        let Some((ai, name)) = Ai::of(id).filter(|ai| of.contains(ai)).zip(ai::called(name)) else { continue };
        if found.iter().all(|a| a.0 != ai) {
            found.push((ai, name));
        }
    }
    found
}

/// Of those keys, those of the tiles the user has.
fn owned(mut keys: Vec<(Tile, Shortcut)>, wide: &[Tile], small: &[Tile]) -> Vec<(Tile, Shortcut)> {
    keys.retain(|(tile, _)| wide.contains(tile) || small.contains(tile));
    keys
}

fn each_once<T: PartialEq>(all: impl Iterator<Item = T>) -> Vec<T> {
    let mut found = Vec::new();
    for what in all {
        if !found.contains(&what) {
            found.push(what);
        }
    }
    found
}

/// The parts in the order of the file, and how many the user took to each end. A file of before there was one of these: it
/// comes after the other (or, with 0, before it), at the end where that one is, and the rest stays as the user put it.
fn ordered(t: &Table) -> (Order, Option<Cuts>) {
    let end = |key| t.int(key).and_then(|n| usize::try_from(n).ok());
    let mut cuts = end("order_left").zip(end("order_right"));
    let order = t.list("order").and_then(|list| {
        let mut parts = known(list, &Part::ALL);
        for (new, other, after) in [(Part::Ai, Part::Load, 1), (Part::Devices, Part::Ai, 1), (Part::Talk, Part::Devices, 1), (Part::Lumbi, Part::Talk, 1), (Part::Notes, Part::Status, 0)] {
            if !parts.contains(&new) {
                let at = parts.iter().position(|p| *p == other)?;
                match &mut cuts {
                    Some((left, _)) if at < *left => *left = left.saturating_add(1),
                    Some((_, right)) if parts.len() - at <= *right => *right = right.saturating_add(1),
                    _ => {}
                }
                parts.insert(at + after, new);
            }
        }
        parts.try_into().ok()
    });
    (order.unwrap_or(Part::FIRST), cuts.filter(|(left, right)| left.saturating_add(*right) <= Part::ALL.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icon_look;

    #[test]
    fn a_joined_clock_keeps_the_month_it_had_until_it_is_said_otherwise() {
        let month = |text: &str| Settings::from_table(&store::parse(text)).calendar_on_clock;
        assert!(!month("") && month("calendar_on_clock = true") && month("calendar_on_clock = false\nclock_in_status = true"));
        assert!(!month("month_on_clock = false\nclock_in_status = true"));
    }

    #[test]
    fn the_look_says_what_is_at_the_ends_until_the_user_does() {
        let cuts = |look, text: &str| Settings { look, ..Settings::from_table(&store::parse(text)) }.cuts();
        assert_eq!([cuts(Look::Islands, ""), cuts(Look::Base, "")], [(0, 0), (6, 3)]);
        assert_eq!([cuts(Look::Islands, "order_left = 1\norder_right = 2"), cuts(Look::Base, "order_left = 1\norder_right = 2")], [(1, 2); 2]);
        assert_eq!([cuts(Look::Islands, "order_left = 7\norder_right = 4"), cuts(Look::Islands, "order_left = 9223372036854775807\norder_right = 1")], [(0, 0); 2]);
        let mut s = Settings { look: Look::Base, ..Settings::default() };
        s.set_order(Part::FIRST, (0, 9));
        assert_eq!(s.order_cuts, Some((0, 9)));
        s.set_order(Part::FIRST, (6, 3));
        assert_eq!(s.order_cuts, None);
    }

    #[test]
    fn an_arrangement_of_the_users_own_outlives_a_ready_made_one() {
        use crate::blocks::{Kind, Style, with};
        let ready = |style: Style| Menu::of(style.laid(), 15);
        let own = Menu::of(with(&Style::Essential.laid(), Kind::Timer).unwrap(), 18);
        let mut s = Settings::default();
        s.arrange(ready(Style::Work));
        assert_eq!(s.start_own, Menu::default());
        s.arrange(own.clone());
        s.arrange(ready(Style::Day));
        s.arrange(Menu::default());
        assert!(s.start_own == own && s.start_blocks.is_empty());
        // A file of before it was kept: what the menu is made of, if that is the user's.
        let of = |menu: &Menu| Settings::from_table(&store::parse(&format!("start_blocks = {:?}", menu.lines()))).start_own;
        assert_eq!((of(&own), of(&ready(Style::Work))), (own.clone(), Menu::default()));
    }

    /// Whoever chose Windows' task view keeps it; whoever never chose has ours.
    #[test]
    fn the_task_view_is_ours_until_windows_is_chosen() {
        let of = |text: &str| Settings::from_table(&store::parse(text)).win_tab;
        assert_eq!([of(""), of("alt_tab = \"windows\""), of("win_tab = \"lumbak\""), of("win_tab = \"windows\"")], [WinTab::Lumbak, WinTab::Lumbak, WinTab::Lumbak, WinTab::Windows]);
        let chose = Settings { win_tab: WinTab::Windows, ..Settings::default() };
        assert_eq!(of(&store::write(&chose.values())), WinTab::Windows);
    }

    #[test]
    fn saved_and_loaded() {
        let dir = store::default_dir().join("settings");
        _ = std::fs::remove_dir_all(&dir);
        assert_eq!(Settings::load(&dir), Settings::default());
        // Everything away from its default.
        let mut s = Settings {
            look: Look::Windows11,
            position: Edge::Top,
            hide_automatically: true,
            hide_only_covered: true,
            screens: Screens::MainOnly,
            apps_by_monitor: true,
            app_names: true,
            start_with_windows: false,
            resume_apps: true,
            rest_windows: true,
            light_motion: true,
            windows11_apps: Apps::Left,
            islands_glass: Glass::Liquid,
            pointer_light: true,
            font: Font::Windows,
            bar_tint: Tint::Fixed([0x14, 0x28, 0x50]),
            bar_tint_strength: 85,
            bar_blur: 20,
            widgets: Vec::new(),
            alt_tab: AltTab::List,
            alt_tab_keys: false,
            alt_tab_search: false,
            alt_tab_minimized: false,
            alt_tab_here: true,
            alt_tab_apps: true,
            alt_tab_size: AltTabSize::Small,
            alt_tab_behind: AltTabBehind::Dim,
            alt_tab_docked: true,
            win_tab: WinTab::Windows,
            charms: false,
            corners: 6,
            accent: Accent::Fixed([224, 100, 164]),
            overflow: Overflow::Scroll,
            pill_notifications: false,
            notices_full_screen: false,
            notices_on: "3f9a01c2".into(),
            mail_notices: false,
            code_notices: false,
            pill_media: false,
            pill_waves: false,
            pill_artist: false,
            quiet_banners: true,
            quick_theme: "aurora",
            quick_accent: Tint::Fixed([0x3e, 0xe3, 0x9a]),
            quick_black: 40,
            quick_sections: vec![Section::Small, Section::Wide],
            quick_wide: vec![Tile::Sound, Tile::Night],
            quick_small: vec![Tile::Settings, Tile::Network, Tile::Saver],
            center_cards: vec![Card::Todo, Card::Day],
            quick_keys: vec![(Tile::Night, Shortcut { held: shortcut::CTRL | shortcut::ALT, key: 0x4D }), (Tile::Saver, Shortcut { held: 0, key: 0x78 })],
            load_values: vec![Load::Up, Load::Vram, Load::Disk, Load::Cpu, Load::Down, Load::Gpu],
            load_panel: vec![Load::Disk, Load::Gpu],
            load_look: ValueLook::Charts,
            load_disks: LoadDisks::All,
            load_history: false,
            ai_providers: ["zai", "codex_local", "openrouter", "openrouter:2"].iter().filter_map(|id| Ai::of(id)).collect(),
            ai_panel: ["codex_local", "openrouter:2"].iter().filter_map(|id| Ai::of(id)).collect(),
            ai_names: vec![(Ai::of("openrouter:2").unwrap(), "Work = \"ñ\"".into())],
            ai_look: ValueLook::Rings,
            ai_shows: AiShows::Left,
            ai_pace: true,
            mail_boxes: [("ana@gmail.com", ""), ("ana@example.com", "mail.example.com")].iter().filter_map(|(address, server)| Mailbox::of(address, server).ok()).collect(),
            vault_lock: After::Minutes5,
            devices_kinds: vec![Kind::Audio, Kind::Mouse],
            devices_many: 3,
            devices_numbers: false,
            devices_low: 10,
            devices_only_low: true,
            talk_time: true,
            lumbi_mic: false,
            lumbi_wake: true,
            lumbi_ai: "antigravity".into(),
            lumbi_model: "gemini-x".into(),
            lumbi_effort: "xhigh".into(),
            lumbi_microphone: "{0.0.1.00000000}.{a-b}".into(),
            lumbi_sees: true,
            lumbi_free: true,
            lumbi_hears: "venice".into(),
            lumbi_aloud: true,
            lumbi_lent: "google openai".into(),
            window_marks: false,
            end_task: false,
            lock_bar: true,
            hooks: vec![Hook { part: Part::Load, edge: Edge::Right, place: 2500 }],
            hook_sections: 7,
            far_bar: true,
            drag_previews: false,
            icons_in_start: true,
            start_menu: StartMenu::Tile,
            start_icon: StartIcon::Lumbak,
            start_image: r"C:\a b\ñ.png".into(),
            start_tint: Tint::Fixed([0xF0, 0x80, 0x20]),
            start_place: StartPlace::Middle,
            start_side: StartSide::End,
            start_key: false,
            start_pins: false,
            start_windows: false,
            start_used: true,
            start_user: false,
            start_power: false,
            start_greeting: false,
            start_blocks: Menu::of(crate::blocks::Style::Work.laid(), 16),
            start_own: Menu::of(crate::blocks::first(true, 1, true), 12),
            search: Search { folders: vec![r"D:\".into(), r"C:\Mis 'cosas'".into()], leave_out: vec!["*.bak".into()], hidden: true, windows: false },
            hours: Hours::Twelve,
            clock_seconds: true,
            clock_date: true,
            calendar_on_clock: true,
            clock_in_status: true,
            notifications: News::Own,
            icon_pack: r"D:\Mis iconos".into(),
            look_icons: true,
            icon_look: IconLook { tint: Tint::Fixed([0x5F, 0xD6, 0xA8]), strength: 35, plate: Tint::Fixed([0x12, 0x34, 0x56]), round: 20, border: Tint::Accent, thick: 9, glow: 55, scale: 85 },
            update_channel: Channel::Nightly,
            order: [Part::Clock, Part::Apps, Part::Ai, Part::Pill, Part::Devices, Part::Notes, Part::Talk, Part::Lumbi, Part::Status, Part::Load],
            order_cuts: Some((1, 3)),
            language: Language::En,
            dock_grows: false,
            dock_growth: 85,
            strip: None,
        };
        for look in [Look::Windows11, Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista, Look::Islands, Look::Base, Look::Macos] {
            s.look = look;
            s.save(&dir).unwrap();
            assert_eq!(Settings::load(&dir), s);
        }
        for alt_tab in [AltTab::Windows, AltTab::Pictures, AltTab::Carousel, AltTab::Icons, AltTab::List] {
            s.alt_tab = alt_tab;
            s.save(&dir).unwrap();
            assert_eq!(Settings::load(&dir).alt_tab, alt_tab);
        }
        for (start_icon, _) in StartIcon::ALL {
            s.start_icon = start_icon;
            s.save(&dir).unwrap();
            assert_eq!(Settings::load(&dir).start_icon, start_icon);
        }
        for plate in [Tint::Own, Tint::Accent, Tint::Fixed(icon_look::DARK), Tint::Fixed(icon_look::LIGHT)] {
            s.icon_look.plate = plate;
            s.save(&dir).unwrap();
            assert_eq!(Settings::load(&dir).icon_look, s.icon_look);
        }
        // Every hundredth there is comes back as it was.
        for part in icon_look::SMALLEST..=100 {
            (s.icon_look.strength, s.icon_look.scale, s.icon_look.round, s.icon_look.glow) = (part, part, part, part);
            assert_eq!(Settings::from_table(&store::parse(&store::write(&s.values()))), s);
        }
        s.alt_tab_size = AltTabSize::Large;
        s.save(&dir).unwrap();
        assert_eq!(Settings::load(&dir).alt_tab_size, AltTabSize::Large);
        for language in Language::ALL.map(|l| l.0).into_iter().chain([Language::Auto]) {
            s.language = language;
            s.save(&dir).unwrap();
            assert_eq!(Settings::load(&dir).language, language);
        }
        for after in After::ALL {
            s.vault_lock = after;
            s.save(&dir).unwrap();
            assert_eq!(Settings::load(&dir).vault_lock, after);
        }
        Settings::default().save(&dir).unwrap();
        assert_eq!(Settings::load(&dir), Settings::default());
        for edge in Edge::ALL {
            s.position = edge;
            s.save(&dir).unwrap();
            assert_eq!(Settings::load(&dir).position, edge);
        }
    }

    #[test]
    fn a_flat_look_lies_at_the_bottom_when_a_side_is_asked_for() {
        let at = |look, position| Settings { look, position, ..Settings::default() }.edge();
        for look in [Look::Windows10, Look::Windows81, Look::Windows7, Look::WindowsVista] {
            assert_eq!(Edge::ALL.map(|edge| at(look, edge)), Edge::ALL.map(|edge| if edge == Edge::Top { Edge::Top } else { Edge::Bottom }));
        }
        for look in [Look::Islands, Look::Base] {
            assert_eq!(Edge::ALL.map(|edge| at(look, edge)), Edge::ALL);
        }
        // (The top is the menu bar's.)
        assert_eq!(Edge::ALL.map(|edge| at(Look::Macos, edge)), [Edge::Bottom, Edge::Bottom, Edge::Left, Edge::Right]);
    }

    #[test]
    fn the_language_is_the_nearest_to_windows_until_one_is_chosen() {
        let (spain, mexico, britain, greece, belgium, portugal, singapore, hong_kong) = (0x0C0A, 0x080A, 0x0809, 0x0408, 0x080C, 0x0816, 0x1004, 0x0C04);
        let nearest = [spain, mexico, britain, greece, belgium, portugal, singapore, hong_kong].map(|w| Language::Auto.spoken(w));
        assert_eq!(nearest, [Language::Es, Language::Es, Language::En, Language::En, Language::Fr, Language::PtBr, Language::ZhCn, Language::ZhTw]);
        for (chosen, ..) in Language::ALL {
            assert_eq!([spain, britain].map(|w| chosen.spoken(w)), [chosen; 2]);
        }
    }

    #[test]
    fn dates_are_the_regions_if_it_speaks_the_language_chosen() {
        let (mexico, britain) = (0x080A, 0x0809);
        let keeps = |language: Language| [mexico, britain].map(|region| language.keeps_region(region));
        assert_eq!([keeps(Language::Auto), keeps(Language::En), keeps(Language::Es)], [[true, true], [false, true], [true, false]]);
    }

    /// Nobody's bar changes until they ask for it, whatever their file has; nor does one of Windows' looks.
    #[test]
    fn the_bar_is_dyed_only_when_asked_and_only_in_our_looks() {
        let read = |text: &str| Settings::from_table(&store::parse(text));
        for text in ["", "bar_tint = \"mauve\"", "bar_tint = 7\nbar_tint_strength = \"much\""] {
            assert_eq!(read(text).dye([1, 2, 3]), Dye::default(), "{text}");
        }
        let blue = "bar_tint = \"#102040\"\nbar_tint_strength = 9";
        assert_eq!(read(blue).dye([0; 3]), Dye::new(Some([16, 32, 64]), 100));
        assert_eq!(read("bar_tint = \"accent\"").dye([1, 2, 3]), Dye::new(Some([1, 2, 3]), Dye::OWN));
        for look in ["windows10", "windows81", "windows7", "windowsvista"] {
            assert_eq!(read(&format!("look = \"{look}\"\n{blue}")).dye([0; 3]), Dye::default(), "{look}");
        }
    }

    #[test]
    fn the_icons_look_stays_within_its_limits() {
        let look = |text: &str| Settings::from_table(&store::parse(text)).icon_look;
        assert_eq!(look("icon_tint_strength = 0.02\nicon_scale = 0.1"), IconLook { strength: 10, scale: 60, ..Default::default() });
        assert_eq!(look("icon_plate_corners = 9\nicon_border = \"none\"\nicon_border_width = 0.5\nicon_glow = -1"), IconLook { round: 100, thick: 14, glow: 0, ..Default::default() });
        assert_eq!(look("icon_border = \"#0A0b0C\"\nicon_border_width = 0").border, Tint::Fixed([10, 11, 12]));
        assert_eq!(["dark", "light", "accent"].map(|was| look(&format!("icon_plate = \"{was}\"")).plate), [Tint::Fixed(icon_look::DARK), Tint::Fixed(icon_look::LIGHT), Tint::Accent]);
        assert_eq!(look("icon_tint = \"mauve\"\nicon_tint_strength = 7\nicon_plate = \"wood\"\nicon_scale = -1.5"), IconLook { scale: 60, ..Default::default() });
    }

    #[test]
    fn a_widget_nobody_knows_is_dropped_and_each_is_there_once() {
        let widgets = |text: &str| Settings::from_table(&store::parse(text)).widgets;
        assert_eq!(widgets("widgets = [\"weather\", \"load\", \"load\"]"), [Widget::Load]);
    }

    #[test]
    fn a_load_that_was_off_before_there_were_widgets_stays_off() {
        let widgets = |text: &str| Settings::from_table(&store::parse(text)).widgets;
        assert_eq!([widgets("system_load = false"), widgets("system_load = true"), widgets("system_load = false\nwidgets = [\"load\"]")], [vec![], vec![Widget::Load], vec![Widget::Load]]);
    }

    #[test]
    fn an_order_of_before_a_widget_is_kept_with_it_after_the_others() {
        use Part::*;
        let order = |list: &str| Settings::from_table(&store::parse(&format!("order = [{list}]"))).order;
        assert_eq!(order(r#""clock", "load", "pill", "status", "apps""#), [Clock, Load, Ai, Devices, Talk, Lumbi, Pill, Notes, Status, Apps]);
        assert_eq!(order(r#""ai", "clock", "load", "pill", "status", "apps""#), [Ai, Devices, Talk, Lumbi, Clock, Load, Pill, Notes, Status, Apps]);
        assert_eq!(order(r#""load", "ai", "devices", "talk", "pill", "apps", "status", "clock""#), Part::FIRST);
        assert_eq!([order(r#""clock", "load""#), order(r#""clock", "pill", "status", "apps", "ai""#)], [Part::FIRST; 2]);
    }

    /// One that was the last of an end isn't pushed out of it by the new one, nor is another.
    #[test]
    fn a_new_widget_goes_to_the_end_where_the_one_before_it_is() {
        let cuts = |left: u8, right: u8, list: &str| Settings::from_table(&store::parse(&format!("order = [{list}]\norder_left = {left}\norder_right = {right}"))).order_cuts;
        let was = r#""load", "ai", "devices", "pill", "apps", "status", "clock""#;
        assert_eq!([cuts(3, 2, was), cuts(2, 2, was), cuts(4, 1, was)], [Some((5, 3)), Some((2, 3)), Some((6, 1))]);
        assert_eq!(cuts(1, 2, r#""pill", "load", "ai", "apps", "status", "clock", "devices""#), Some((1, 4)));
    }

    /// The notifications' pill goes with the status one, wherever the user has that: at the left, in the middle, or first of the
    /// right, which it doesn't push it out of.
    #[test]
    fn the_notifications_come_beside_the_status() {
        let read = |left: u8, right: u8, list: &str| Settings::from_table(&store::parse(&format!("order = [{list}]\norder_left = {left}\norder_right = {right}")));
        let was = r#""status", "load", "ai", "devices", "talk", "pill", "apps", "clock""#;
        let s = [read(1, 1, was), read(0, 1, was)];
        assert!(s.iter().all(|s| s.order[..2] == [Part::Notes, Part::Status]));
        assert_eq!(s.map(|s| s.order_cuts), [Some((2, 1)), Some((0, 1))]);
        assert_eq!(read(5, 2, r#""load", "ai", "devices", "talk", "pill", "apps", "status", "clock""#).order_cuts, Some((6, 3)));
    }

    #[test]
    fn a_part_is_found_by_its_place() {
        assert!(Part::ALL.iter().enumerate().all(|(i, (part, _))| *part as usize == i));
        assert!(Widget::ALL.iter().enumerate().all(|(i, (widget, _))| *widget as usize == i));
    }

    #[test]
    fn a_widget_turned_twice_is_as_it_was() {
        let mut s = Settings::default();
        s.turn(Widget::Load);
        assert!(!s.has(Widget::Load));
        s.turn(Widget::Load);
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn the_ai_providers_of_the_first_copies_are_read_and_those_nobody_knows_dropped() {
        let read = |text: &str| Settings::from_table(&store::parse(text));
        assert_eq!(read(r#"ai_providers = ["codex", "nobody", "claude", "claude_cli"]"#).ai_providers, [Ai::CODEX, Ai::CLAUDE]);
        assert_eq!((read("ai_providers = []").ai_providers, read("").ai_providers), (vec![], vec![Ai::CLAUDE, Ai::CODEX]));
    }

    #[test]
    fn the_pill_takes_so_many_and_a_new_one_only_while_there_is_room() {
        let ais: Vec<Ai> = Ai::all().take(6).collect();
        let mut s = Settings::default();
        ais.iter().for_each(|ai| s.ai_add(*ai));
        assert_eq!((s.ai_providers.clone(), s.ai_pill(), s.ai_panel.clone()), (ais.clone(), ais[..4].to_vec(), ais[4..].to_vec()));
        // With no room a turn does nothing; one that leaves makes some, and nobody takes it by themselves.
        s.ai_turn(ais[5]);
        s.ai_turn(ais[0]);
        assert_eq!(s.ai_pill(), ais[1..4]);
        s.ai_turn(ais[5]);
        assert_eq!(s.ai_pill(), [ais[1], ais[2], ais[3], ais[5]]);
        // Written by hand, with more than it takes: the first ones.
        assert_eq!(Settings { ai_providers: ais.clone(), ..Default::default() }.ai_pill(), ais[..4]);
    }

    #[test]
    fn a_provider_goes_up_one_place_and_leaves_nothing_behind() {
        let mut s = Settings::default();
        s.ai_up(Ai::CODEX);
        s.ai_up(Ai::CODEX);
        assert_eq!(s.ai_providers, [Ai::CODEX, Ai::CLAUDE]);
        s.ai_turn(Ai::CODEX);
        s.ai_remove(Ai::CODEX);
        assert_eq!((s.ai_providers, s.ai_panel), (vec![Ai::CLAUDE], vec![]));
    }

    #[test]
    fn two_accounts_of_a_provider_are_two_and_told_apart() {
        let of = |id: &str| Ai::of(id).unwrap();
        let (one, two) = (of("openrouter"), of("openrouter:2"));
        let mut s = Settings { ai_providers: vec![two], ..Default::default() };
        // Alone it needs no number.
        assert_eq!(s.ai_told(two), "OpenRouter");
        s.ai_add(one);
        assert_eq!([s.ai_told(one), s.ai_told(two)], ["OpenRouter", "OpenRouter 2"]);
        s.ai_call(two, "  Work\nand more of what nobody would read ");
        assert_eq!((s.ai_told(one), s.ai_name(two)), ("OpenRouter".to_string(), Some("Workand more of what nob")));
        s.ai_call(two, "Work");
        assert_eq!((s.ai_told(two), s.ai_names.len()), ("OpenRouter Work".to_string(), 1));
        // Each is moved, put off the pill and taken away by itself; its name goes with it.
        s.ai_up(one);
        s.ai_turn(two);
        assert_eq!((s.ai_providers.clone(), s.ai_pill(), s.ai_panel.clone()), (vec![one, two], vec![one], vec![two]));
        s.ai_remove(two);
        assert_eq!((&s.ai_providers, s.ai_panel.len(), s.ai_names.len()), (&vec![one], 0, 0));
        s.ai_call(one, "Home");
        s.ai_call(one, " \t");
        assert!(s.ai_names.is_empty());
    }

    #[test]
    fn a_name_is_an_accounts_that_is_there_and_short() {
        let read = |names: &str| Settings::from_table(&store::parse(&format!("ai_providers = [\"zai\", \"zai:2\"]\nai_names = [{names}]"))).ai_names;
        let all = read(r#""zai:2=Work", "zai:2=Again", "zai=a=b", "zed=Gone", "nobody=x", "zai", "zai:0=x""#);
        assert_eq!(all, [(Ai::of("zai:2").unwrap(), "Work".to_string()), (Ai::of("zai").unwrap(), "a=b".to_string())]);
        assert_eq!(read(&format!("\"zai={}\", \"zai:2= \"", "ñ".repeat(90))), [(Ai::of("zai").unwrap(), "ñ".repeat(24))]);
    }

    #[test]
    fn a_value_of_the_load_can_be_in_its_history_alone() {
        let mut s = Settings { load_values: vec![Load::Cpu, Load::Ram, Load::Down, Load::Up], ..Settings::default() };
        s.load_turn(&[Load::Down, Load::Up]);
        s.load_turn(&[Load::Cpu]);
        assert_eq!((s.load_pill(), &s.load_panel), (vec![Load::Ram], &vec![Load::Cpu, Load::Down, Load::Up]));
        s.load_turn(&[Load::Ram]);
        assert_eq!(s.load_pill(), [Load::Ram], "the last one stays");
        s.load_turn(&[Load::Down, Load::Up]);
        assert_eq!(s.load_pill(), [Load::Ram, Load::Down, Load::Up]);
        // One that was only there and is the only one left is on the pill; and with no history all are.
        assert_eq!(Settings { load_values: vec![Load::Cpu], ..s.clone() }.load_pill(), [Load::Cpu]);
        assert_eq!(Settings { load_history: false, ..s.clone() }.load_pill(), s.load_values);
    }

    #[test]
    fn a_quick_tile_is_wide_or_small_and_never_both() {
        let read = |text: &str| Settings::from_table(&store::parse(text));
        let s = read("quick_sections = [\"small\", \"music\", \"small\"]\nquick_wide = [\"dark\", \"power\"]\nquick_small = [\"power\", \"dark\"]");
        assert_eq!((s.quick_sections, s.quick_wide, s.quick_small), (vec![Section::Small], vec![Tile::Dark, Tile::Power], vec![]));
        let read = |text: &str| { let s = read(text); (s.quick_wide, s.quick_small) };
        let (wide, small) = (Tile::WIDE.to_vec(), Tile::FIRST.to_vec());
        assert_eq!((read(""), read("quick_small = []"), read("quick_wide = []")), ((wide.clone(), small.clone()), (wide.clone(), vec![]), (vec![], small.clone())));
        // Files of before, with each where it could only be.
        assert_eq!(read("quick_wide = [\"sound\", \"network\"]\nquick_small = [\"mail\", \"dark\"]"), (vec![Tile::Sound, Tile::Network], vec![Tile::Mail, Tile::Dark]));
        // Any of them in either; and what the file says of one goes before where it would be at first.
        assert_eq!(read("quick_wide = [\"notes\", \"dark\"]\nquick_small = [\"network\"]"), (vec![Tile::Notes, Tile::Dark], vec![Tile::Network]));
        assert_eq!(read("quick_wide = [\"dark\"]"), (vec![Tile::Dark], [&small[..1], &small[2..]].concat()));
        assert_eq!(read("quick_small = [\"network\"]"), (wide[1..].to_vec(), vec![Tile::Network]));
    }

    #[test]
    fn a_tile_taken_out_takes_its_keys_and_a_hidden_one_only_rests() {
        let text = "quick_wide = [\"mail\"]\nquick_small = [\"dark\", \"load\"]\nquick_keys = [\"mail ctrl+alt+m\", \"dark f9\", \"notes ctrl+alt+n\", \"load\", \"mail f8\", \"\"]";
        let mut s = Settings::from_table(&store::parse(text));
        // Garbage, a second one for the same tile and one of a tile that is not there are nothing.
        assert_eq!(shortcut::lines(&s.quick_keys), ["mail ctrl+alt+m", "dark f9"]);
        assert_eq!(s.keys_live(), s.quick_keys);
        // Its section put away: they stay, and Windows is not asked for them.
        s.quick_sections = vec![Section::Wide];
        assert_eq!((s.keys_live().len(), s.quick_keys.len()), (1, 2));
        // Windows' looks have no sections, and nowhere to open what only our panel has.
        s.look = Look::Windows10;
        assert_eq!(s.keys_live().iter().map(|(tile, _)| *tile).collect::<Vec<_>>(), [Tile::Dark]);
        s.quick_small.retain(|tile| *tile != Tile::Dark);
        s.keys_follow();
        assert_eq!(shortcut::lines(&s.quick_keys), ["mail ctrl+alt+m"]);
    }

    #[test]
    fn a_wrong_value_takes_only_its_own_default() {
        let t = store::parse("look = \"windows95\"\nposition = \"middle\"\nhide_automatically = \"yes\"\nscreens = 2\nlanguage = \"xx\"\naccent = \"#12345\"\napp_names = true\nicon_size = 48\nstart_with_windows = fal");
        assert_eq!(Settings::from_table(&t), Settings { app_names: true, ..Default::default() });
    }
}
