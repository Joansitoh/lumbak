//! What some of the options are one of, each with its word in the file.
use super::kept::Words;

words! {
    #[derive(Default)]
    pub enum Look {
        Windows11 = "windows11",
        Windows10 = "windows10",
        Windows81 = "windows81",
        Windows7 = "windows7",
        WindowsVista = "windowsvista",
        /// Ours: pills that float.
        #[default]
        Islands = "islands",
        /// Ours: one bar against the edge.
        Base = "base",
        /// As today's macOS has it: a Dock at the bottom and a menu bar at the top, each a bar with some of the parts (`crate::mac`).
        Macos = "macos",
    }

    /// Which screens have a bar.
    #[derive(Default)]
    pub enum Screens {
        #[default]
        All = "all",
        MainOnly = "main",
    }

    /// Where the Windows 11 look puts the apps.
    #[derive(Default)]
    pub enum Apps {
        #[default]
        Centred = "centred",
        Left = "left",
    }

    /// What comes up with Alt+Tab.
    #[derive(Default)]
    pub enum AltTab {
        /// Windows' own.
        #[default]
        Windows = "windows",
        /// Ours: live pictures of the windows, in rows.
        Pictures = "pictures",
        /// Ours: the apps' icons, in a row.
        Icons = "icons",
        /// Ours: live pictures of them stacked in depth, the one chosen in front.
        Carousel = "carousel",
        /// Ours: the titles, one under another, and a picture of the one chosen.
        List = "list",
    }

    /// How the hours of a day are counted, wherever a time is written.
    #[derive(Default)]
    pub enum Hours {
        /// As the user's region has them in Windows.
        #[default]
        Windows = "windows",
        Twelve = "12",
        Whole = "24",
    }

    /// What comes up with Win+Tab.
    #[derive(Default)]
    pub enum WinTab {
        /// Windows' own.
        Windows = "windows",
        /// Ours: every window at once, each on its monitor, and the desktops.
        #[default]
        Lumbak = "lumbak",
    }

    /// How big the windows are in ours, while there is room.
    #[derive(Default)]
    pub enum AltTabSize {
        Small = "small",
        #[default]
        Medium = "medium",
        Large = "large",
    }

    /// What there is behind ours.
    #[derive(Default)]
    pub enum AltTabBehind {
        /// The screen as it is.
        #[default]
        Nothing = "none",
        /// The screen, darker.
        Dim = "dim",
    }

    /// What lumbak writes with, but in Windows' looks, which write with theirs.
    #[derive(Default)]
    pub enum Font {
        #[default]
        Inter = "inter",
        /// Segoe UI, Windows' own.
        Windows = "windows",
    }

    /// What the pills of Islands are made of, and the bar of Base.
    #[derive(Default)]
    pub enum Glass {
        #[default]
        Blur = "blur",
        Liquid = "liquid",
    }

    /// What the bar of Islands does when it is wider than its monitor, and what is on the one of Base.
    #[derive(Default)]
    pub enum Overflow {
        /// Its parts give up room, what is missed the least first; what is still too wide scrolls.
        #[default]
        Compress = "compress",
        /// It keeps its sizes and scrolls.
        Scroll = "scroll",
    }

    /// How big the buttons of the apps are, and their icons with them.
    #[derive(Default)]
    pub enum ButtonSize {
        #[default]
        Normal = "normal",
        Small = "small",
        /// As narrow as an icon of 16 px lets it be: twice as many fit as in the first.
        Compact = "compact",
    }

    /// What the load's pill tells, each thing it can.
    pub enum Load {
        Cpu = "cpu",
        Ram = "ram",
        Gpu = "gpu",
        Vram = "vram",
        /// The space used on the drives (`LoadDisks`).
        Disk = "disk",
        /// What the network brings and takes.
        Down = "down",
        Up = "up",
    }

    /// Which drives the load's disk is: the one Windows is on, or every fixed one.
    #[derive(Default)]
    pub enum LoadDisks {
        #[default]
        Windows = "windows",
        All = "all",
    }

    /// How a widget's pill tells each of its values: its number, a ring beside it that fills with it, or a small line of how it
    /// has been this last minute (the load's only: nobody keeps the plans').
    #[derive(Default)]
    pub enum ValueLook {
        #[default]
        Numbers = "numbers",
        Rings = "rings",
        Charts = "charts",
    }

    /// What is told of each limit of a plan.
    #[derive(Default)]
    pub enum AiShows {
        #[default]
        Used = "used",
        Left = "left",
    }

    /// Which versions of the program are offered: those that are done, or each one on the way too.
    #[derive(Default)]
    pub enum Channel {
        #[default]
        Stable = "stable",
        Nightly = "nightly",
    }

    /// What comes up with the Windows key.
    #[derive(Default)]
    pub enum StartMenu {
        /// Ours, out of its own tile among the apps.
        Tile = "tile",
        /// Ours, out of the main pill: there is no tile.
        #[default]
        Pill = "pill",
        /// Windows' own.
        Windows = "windows",
    }

    /// The mark on the tile our Start menu comes out of.
    #[derive(Default)]
    pub enum StartIcon {
        /// Four panes with round corners.
        #[default]
        Tiles = "tiles",
        /// Windows' own: the four are square, and closer.
        Windows = "windows",
        Dots = "dots",
        /// lumbak's own mark: a bar with two eyes, and a line under it.
        Lumbak = "lumbak",
        Circle = "circle",
        /// A picture of the user's (`Settings::start_image`).
        Own = "own",
    }

    /// Where our own Start menu opens.
    #[derive(Default)]
    pub enum StartPlace {
        /// Over its tile; or, in the main pill, where that is.
        #[default]
        Tile = "tile",
        /// In the middle of the screen, over the bar.
        Middle = "middle",
    }

    /// Which end of the apps the Start button is at, in our own looks. (At a side of the screen they start at the top.)
    #[derive(Default)]
    pub enum StartSide {
        #[default]
        Start = "start",
        End = "end",
    }

    /// Where the notifications are.
    #[derive(Default)]
    pub enum News {
        /// In the main pill: their icons at its end, and all of them in its panel.
        #[default]
        Pill = "pill",
        /// In a pill of their own, that is there only while there are any (`Widget::Notes`).
        Own = "own",
        /// In the clock's panel, with their icons by the time while there are any.
        Clock = "clock",
    }

    /// What the user adds to the bar, or takes off it. (Where it is among the rest, `Settings::order` says.)
    pub enum Widget {
        /// How busy the PC is: the pill of the `load_` options.
        Load = "load",
        /// What is left of the plans of the AI programs: the pill of the `ai_` options.
        Ai = "ai",
        /// The battery of the mouse, the headset and the rest: the pill of the `devices_` options.
        Devices = "devices",
        /// The call going on, and who calls: a pill that is there only meanwhile (`crate::talk`).
        Talk = "talk",
        /// The notifications, there only while there are any: it is `News` that puts it on the bar, and not the user's list.
        Notes = "notes",
    }

    /// The parts of the bar, which the user can put in another order.
    pub enum Part {
        Load = "load",
        Pill = "pill",
        Apps = "apps",
        Status = "status",
        Clock = "clock",
        Ai = "ai",
        Devices = "devices",
        Talk = "talk",
        Notes = "notes",
    }
}

impl Look {
    /// One Windows had, on a bar from side to side: it has the panels and the Start menu of its Windows.
    pub fn flat(self) -> bool {
        matches!(self, Look::Windows10 | Look::Windows81 | Look::Windows7 | Look::WindowsVista)
    }
}

impl Load {
    /// It is told in bytes per second: the others are so much of 100.
    pub fn is_rate(self) -> bool {
        matches!(self, Load::Down | Load::Up)
    }
}

impl Channel {
    /// As the settings and the feed's address have it.
    pub fn name(self) -> &'static str {
        self.word()
    }
}

impl Widget {
    /// Those the user adds by themselves, in the Widgets page.
    pub const OFFERED: [Widget; 4] = [Widget::Load, Widget::Ai, Widget::Devices, Widget::Talk];

    /// Its place on the bar.
    pub fn part(self) -> Part {
        match self {
            Widget::Load => Part::Load,
            Widget::Ai => Part::Ai,
            Widget::Devices => Part::Devices,
            Widget::Talk => Part::Talk,
            Widget::Notes => Part::Notes,
        }
    }
}

/// The parts from the left, each once.
pub type Order = [Part; Part::ALL.len()];

/// (`Part::ALL` is in the order of the enum, which is not the one they start in: that is `FIRST`.)
impl Part {
    pub const FIRST: Order = [Part::Load, Part::Ai, Part::Devices, Part::Talk, Part::Pill, Part::Apps, Part::Notes, Part::Status, Part::Clock];
}

/// Of `notices_on`: the main monitor, whichever that is; and every one.
pub const MAIN: &str = "main";
pub const ALL: &str = "all";
