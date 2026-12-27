//! From the old lumbak (v1) to this one: what its `settings.json` and `state.json` say, as our `Settings` and `State`; what is
//! left behind; and how its bar looked, for who draws it. `docs/MIGRATE.md` has the whole table.
//!
//! Only what means the same goes over; the rest stays at our own default and is told by kind. A file that is broken, cut
//! short or of an older v1 gives what can be read of it. Nothing it says is opened or started here: an app is a name, kept
//! as text.
use crate::accent::Accent;
use crate::ai::Ai;
use crate::devices;
use crate::edge::Edge;
use crate::files::{OWN, Search};
use crate::folders::{self, Folder};
use crate::icon_look::{IconLook, Rgb, Tint};
use crate::json::{Json, mended};
use crate::settings::{AiShows, AltTab, AltTabBehind, AltTabSize, Channel, Glass, Language, Load, Look, Order, Part, Screens, Settings, StartIcon, StartMenu, StartPlace, ValueLook, Widget};
use crate::state::{State, arrange, find};
use std::fmt;
use std::path::{Path, PathBuf};

/// The most a file may have, in bytes. (The pictures the user gave v1 are inside its settings.)
pub const LARGEST: u64 = 16 << 20;
/// No bar has so many things of a kind, nor any app so long a name: what is past that v1 didn't write.
const MOST: usize = 500;
const LONG: usize = 1024;

/// v1's own accent: with it, nobody chose one.
const BLUE: &str = "#4f9dff";
/// v1's glasses by name. With any other, the user made their own.
const GLASSES: [&str; 6] = ["glass", "clear", "frosted", "midnight", "black", "white"];

/// All that was read of the old one.
#[derive(Clone, Debug, PartialEq)]
pub struct Old {
    pub settings: Settings,
    pub state: State,
    pub glimpse: Glimpse,
    pub report: Report,
}

/// What is told of it: kinds of things and how many of each, never a name nor a path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Only what is not as it was here.
    pub brought: Vec<(Goes, usize)>,
    pub left: Vec<(Stays, usize)>,
    /// Some of what the old one wrote could not be read.
    pub damaged: bool,
}

/// The old bar, to draw it as it was. (Sizes in px at 100 %, within what v1's settings let choose.)
#[derive(Clone, Debug, PartialEq)]
pub struct Glimpse {
    pub edge: Edge,
    /// Off the edge of the screen, with round corners; or against it.
    pub floating: bool,
    /// From side to side of its screen, or only as long as what is on it.
    pub wide: bool,
    /// "glass", "clear", "frosted", "midnight", "black" or "white"; "custom": of the user's own colour.
    pub glass: &'static str,
    pub icon: f32,
    /// How round it was, floating. (Against the edge it is square.)
    pub corners: f32,
    pub accent: Rgb,
    /// Pins on the bar, those in folders too.
    pub pins: usize,
}

/// What goes over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goes {
    Pins,
    Folders,
    StartPins,
    TrayIcons,
    Look,
    Place,
    Screens,
    Hiding,
    Glass,
    Corners,
    Accent,
    IconLook,
    Order,
    Widgets,
    Clock,
    Start,
    AltTab,
    Notifications,
    Language,
    Updates,
}

/// What doesn't.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stays {
    OddPins,
    IconPictures,
    IconEffects,
    AppNames,
    FolderLooks,
    MonitorOrders,
    TileSizes,
    Floats,
    Lyrics,
    Widgets,
    IconSize,
    Thickness,
    Magnifier,
    GlassColour,
    Alignment,
    Side,
    StartKind,
    StartPicture,
    Previews,
    OverFullScreen,
    NumberKeys,
    Charms,
    SearchFolders,
    Sound,
    Language,
}

/// And why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Here it is a part of the look, and not chosen by itself.
    TheLooks,
    /// There is nothing like it here.
    NoEqual,
    /// It is nothing that can be kept: too long, or no app of this PC.
    NotKept,
}

impl Stays {
    pub fn why(self) -> Why {
        match self {
            Stays::OddPins => Why::NotKept,
            Stays::IconSize | Stays::Thickness | Stays::GlassColour | Stays::Alignment | Stays::Side | Stays::StartKind => Why::TheLooks,
            _ => Why::NoEqual,
        }
    }
}

/// (For `--migrate`, which speaks to who tries it. What the user reads is the app's.)
impl fmt::Display for Goes {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Goes::Pins => "pins",
            Goes::Folders => "folders",
            Goes::StartPins => "pins of the Start menu",
            Goes::TrayIcons => "tray icons in their places",
            Goes::Look => "the look",
            Goes::Place => "the edge it is at",
            Goes::Screens => "which screens have it, and what each shows",
            Goes::Hiding => "hiding by itself",
            Goes::Glass => "the glass",
            Goes::Corners => "the corners",
            Goes::Accent => "the accent",
            Goes::IconLook => "the look of the icons",
            Goes::Order => "the order of the parts",
            Goes::Widgets => "the widgets",
            Goes::Clock => "the clock",
            Goes::Start => "the Start menu",
            Goes::AltTab => "Alt+Tab",
            Goes::Notifications => "Windows' banners kept quiet",
            Goes::Language => "the language",
            Goes::Updates => "which updates",
        })
    }
}

impl fmt::Display for Stays {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Stays::OddPins => "pins that name no app of this PC",
            Stays::IconPictures => "pictures of the user's for apps",
            Stays::IconEffects => "icons with an outline, a glow, a shadow or a background colour",
            Stays::AppNames => "names of the user's for apps",
            Stays::FolderLooks => "folders with a colour or a picture",
            Stays::MonitorOrders => "monitors with an order of their own",
            Stays::TileSizes => "sizes of Start's tiles",
            Stays::Floats => "panels floating on the desktop",
            Stays::Lyrics => "players that showed the lyrics",
            Stays::Widgets => "widgets there are none of",
            Stays::IconSize => "the icons' size",
            Stays::Thickness => "the bar's thickness",
            Stays::Magnifier => "the magnifier",
            Stays::GlassColour => "the glass's colour",
            Stays::Alignment => "the apps to one end",
            Stays::Side => "a Windows look at a side of the screen",
            Stays::StartKind => "that kind of Start menu",
            Stays::StartPicture => "the picture on the Start button",
            Stays::Previews => "no previews",
            Stays::OverFullScreen => "coming over full-screen apps",
            Stays::NumberKeys => "Win and a number left to Windows",
            Stays::Charms => "the charms bar",
            Stays::SearchFolders => "folders to search in",
            Stays::Sound => "the notifications' sound",
            Stays::Language => "that language",
        })
    }
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Why::TheLooks => "here the look decides it",
            Why::NoEqual => "there is nothing like it here",
            Why::NotKept => "it can't be kept",
        })
    }
}

/// The state there is here with the old one's over it: the user's own of before stay, after them, and so does what only
/// this program knows (the updates, Windows' pins).
pub fn onto(mut old: State, mut s: State) -> State {
    s.pins = arrange(&old.pins, &s.pins, &[]);
    // (First those there are here: they keep their numbers, by which their pictures are known.)
    s.folders.append(&mut old.folders);
    s.start = old.start.or(s.start);
    s.plain = arrange(&old.plain, &s.plain, &[]);
    old.looks.append(&mut s.looks);
    s.looks = old.looks;
    if !(old.tray_shown.is_empty() && old.tray_hidden.is_empty()) {
        (s.tray_shown, s.tray_hidden) = (old.tray_shown, old.tray_hidden);
    }
    folders::tidy(&mut s);
    s
}

/// `settings` and `state`: what the two files have; None for one that isn't there. `here`: the settings this lumbak has, which stay
/// where the old one has nothing to say. It never fails: with nothing to be read it is all as it is here.
pub fn read(settings: Option<&str>, state: Option<&str>, here: &Settings) -> Old {
    let (settings, state) = (Saved::new(settings), Saved::new(state));
    let (settings, state) = (settings.fields(), state.fields());
    let mut left = Vec::new();
    let new = options(&settings, here.clone(), &mut left);
    let kept = arranged(&settings, &state, &mut left);
    let floating = settings.flag("floating", true).unwrap_or(true);
    let within = |key, was: f32, least, most| settings.number(key, was).unwrap_or(was).clamp(least, most);
    let glimpse = Glimpse {
        edge: new.position,
        floating,
        wide: !floating || settings.flag("fullWidth", false).unwrap_or(false),
        glass: settings.text("style", "glass").map_or("glass", |style| GLASSES.into_iter().find(|g| *g == style).unwrap_or("custom")),
        icon: within("iconSize", 28.0, 16.0, 64.0),
        corners: within("radius", 22.0, 0.0, 32.0),
        accent: if let Some(Tint::Fixed(colour)) = settings.text("accent", BLUE).map(|a| Tint::parse(&a)) { colour } else { [0x4f, 0x9d, 0xff] },
        pins: kept.pins.len(),
    };
    left.retain(|(_, n)| *n > 0);
    let report = Report { brought: brought(&new, &kept, here), left, damaged: settings.damaged || state.damaged };
    Old { settings: new, state: kept, glimpse, report }
}

// ---- Its folder, which goes once what to bring was answered

/// Where the old one kept the shortcuts it made (a browser's profile, pinned), in its folder; and where they are in ours.
pub const LINKS: &str = "links";

/// What in `state` names something of the folder `old` names it in `new` from now on: a shortcut of its `links` that is `good`. What
/// else is in there will be gone, so nothing names it any more. Answered: what has to be copied, and where to.
pub fn rehome(state: &mut State, old: &Path, new: &Path, good: impl Fn(&Path) -> bool) -> Vec<(PathBuf, PathBuf)> {
    let (inside, mut copies) = (format!(r"{}\", old.display()), Vec::new());
    let starts = |text: &str, with: &str| text.get(..with.len()).is_some_and(|start| start.eq_ignore_ascii_case(with));
    let mut home = |app: &mut String| -> bool {
        if !starts(app, &inside) {
            return true;
        }
        let name = Some(&app[inside.len()..]).filter(|rest| starts(rest, r"links\")).map(|rest| &rest[LINKS.len() + 1..]);
        let Some(name) = name.filter(|name| !name.contains(['\\', '/', ':']) && name.len() > 4 && name.to_ascii_lowercase().ends_with(".lnk")) else { return false };
        let (from, to) = (old.join(LINKS).join(name), new.join(LINKS).join(name));
        if !good(&from) {
            return false;
        }
        *app = to.to_string_lossy().into_owned();
        if !copies.iter().any(|(_, there)| *there == to) {
            copies.push((from, to));
        }
        true
    };
    let folders = state.folders.iter_mut().map(|folder| &mut folder.apps);
    for apps in [&mut state.pins, &mut state.plain].into_iter().chain(&mut state.start).chain(folders) {
        apps.retain_mut(&mut home);
    }
    state.looks.retain_mut(|(app, _)| home(app));
    folders::tidy(state);
    copies
}

/// Whether `old` is the folder of the old one's settings, the only one that is ever deleted: called `lumbak`, and right in the
/// user's folder of programs' settings.
pub fn is_its_folder(old: &Path, roaming: &Path) -> bool {
    roaming.is_absolute() && old.parent() == Some(roaming) && old.file_name().is_some_and(|name| name.eq_ignore_ascii_case("lumbak"))
}

// ---- Reading what may be broken

struct Saved {
    text: String,
    there: bool,
    whole: bool,
}

/// What a file's object has.
struct Fields<'a> {
    all: Vec<(String, Json<'a>)>,
    /// All of it could be read: what isn't there v1 had at its default.
    whole: bool,
    damaged: bool,
}

impl Saved {
    fn new(text: Option<&str>) -> Saved {
        let given = text.unwrap_or_default();
        Saved { text: mended(given), there: text.is_some(), whole: Json::of(given).is_some() && given.trim_start_matches('\u{feff}').trim_start().starts_with('{') }
    }

    fn fields(&self) -> Fields<'_> {
        Fields { all: Json::as_far_as_it_goes(&self.text).entries().collect(), whole: self.whole, damaged: self.there && !self.whole }
    }
}

/// (Lists come whole and not as iterators, and what is asked over and over is never put in place: each would be written in the exe
/// once for every use, and it runs once in a life.)
impl<'a> Fields<'a> {
    #[inline(never)]
    fn get(&self, key: &str) -> Option<Json<'a>> {
        self.all.iter().find(|(k, _)| k == key).map(|(_, value)| *value)
    }

    // What v1 had there: with nothing saved, or nonsense, its default (`was`). None: it can't be known, the file is broken.

    #[inline(never)]
    fn text(&self, key: &str, was: &str) -> Option<String> {
        self.get(key).and_then(Json::text).or_else(|| self.whole.then(|| was.to_string()))
    }

    /// The same, with nothing for what can't be known.
    #[inline(never)]
    fn word(&self, key: &str, was: &str) -> String {
        self.text(key, was).unwrap_or_default()
    }

    #[inline(never)]
    fn flag(&self, key: &str, was: bool) -> Option<bool> {
        self.get(key).and_then(Json::flag).or(self.whole.then_some(was))
    }

    #[inline(never)]
    fn number(&self, key: &str, was: f32) -> Option<f32> {
        self.get(key).and_then(Json::number).map(|n| n as f32).or(self.whole.then_some(was))
    }

    #[inline(never)]
    fn items(&self, key: &str) -> Vec<Json<'a>> {
        self.get(key).map_or_else(Vec::new, |list| list.items().take(MOST).collect())
    }

    /// The names a list has, those that can be kept.
    fn names(&self, key: &str) -> Vec<String> {
        self.get(key).map_or_else(Vec::new, names)
    }

    #[inline(never)]
    fn entries(&self, key: &str) -> Vec<(String, Json<'a>)> {
        self.get(key).map_or_else(Vec::new, |object| object.entries().take(MOST).collect())
    }
}

#[inline(never)]
fn names(list: Json) -> Vec<String> {
    list.items().take(MOST).filter_map(name).collect()
}

/// A string that can be a name of something: of a length, and with nothing that can't be seen.
fn name(json: Json) -> Option<String> {
    json.text().filter(|t| !t.is_empty() && t.len() <= LONG && !t.contains(char::is_control))
}

/// Whether that names an app or a file of this PC: one of Windows' list, something of its own (the bin), or a file on a drive.
/// Not one on another PC: only drawing its icon would go and ask there for it.
fn is_app(key: &str) -> bool {
    let listed = key.get(..17).is_some_and(|start| start.eq_ignore_ascii_case(r"shell:AppsFolder\")) && key.len() > 17;
    let on_a_drive = matches!(key.as_bytes(), [drive, b':', b'\\', _, ..] if drive.is_ascii_alphabetic());
    listed || on_a_drive || key.starts_with("::{")
}

// ---- The options

/// A widget of the old bar.
struct Had<'a> {
    id: String,
    kind: String,
    group: String,
    in_tray: bool,
    opts: Json<'a>,
}

#[inline(never)]
fn text(opts: Json, key: &str, was: &str) -> String {
    opts.get(key).and_then(Json::text).unwrap_or_else(|| was.to_string())
}

#[inline(never)]
fn leave(left: &mut Vec<(Stays, usize)>, what: Stays, is: bool) {
    left.push((what, is as usize));
}

fn options(old: &Fields, mut s: Settings, left: &mut Vec<(Stays, usize)>) -> Settings {
    let text = |key, was| old.word(key, was);
    let on = |key, was| old.flag(key, was) == Some(true);
    let mut leaves = |what, is| leave(left, what, is);

    let (floating, wide) = (old.flag("floating", true) != Some(false), on("fullWidth", false));
    // (v1's bars of an older Windows are told by how they marked an open app and by their tray, together: either alone is
    // on others too.)
    s.look = match (&*text("indicator", "dots"), &*text("trayStyle", "modern")) {
        ("line", "win10") if !floating => Look::Windows10,
        ("flat", "win8") if !floating => Look::Windows81,
        ("button", "win7") if !floating => Look::Windows7,
        _ if floating && !wide => Look::Islands,
        _ => Look::Base,
    };
    s.position = match &*text("position", "bottom") {
        "top" => Edge::Top,
        "left" => Edge::Left,
        "right" => Edge::Right,
        _ => Edge::Bottom,
    };
    leaves(Stays::Side, s.edge() != s.position);
    s.hide_automatically = on("autoHide", false);
    leaves(Stays::OverFullScreen, on("autoHideFull", false));
    if text("monitors", "all") == "primary" {
        s.screens = Screens::MainOnly;
    }
    s.apps_by_monitor = on("perMonitor", false);

    let style = text("style", "glass");
    // (A file of before the glass had knobs has only its name, and of those only this one bent what is behind.)
    let bends = match old.get("glass").filter(|glass| !glass.is_null()) {
        Some(glass) => glass.get("liquid").and_then(Json::number).is_some_and(|n| n > 0.0),
        None => style == "glass",
    };
    if bends {
        s.islands_glass = Glass::Liquid;
    }
    leaves(Stays::GlassColour, !matches!(&*style, "glass" | ""));
    // (Against the edge v1's was square whatever this said.)
    if let Some(radius) = old.number("radius", 22.0).filter(|_| floating && !wide) {
        s.corners = radius.round().clamp(0.0, 20.0) as u8;
    }
    if let Some(accent) = old.text("accent", BLUE).filter(|a| !a.eq_ignore_ascii_case(BLUE)) {
        s.accent = Accent::parse(&accent);
    }
    leaves(Stays::IconSize, old.number("iconSize", 28.0).is_some_and(|n| n != 28.0));
    leaves(Stays::Thickness, old.number("barSize", 0.0).is_some_and(|n| n > 0.0));
    leaves(Stays::Magnifier, on("magnify", true));
    leaves(Stays::Alignment, !s.look.flat() && matches!(&*text("align", "center"), "left" | "right"));

    start_menu(old, &mut s, &mut leaves);
    alt_tab(old, &mut s, floating && !wide && on("expandWidgets", false));
    s.quiet_banners = text("notifyBanners", "windows") == "lumbak";
    leaves(Stays::Sound, !text("notifySound", "").is_empty());
    leaves(Stays::Previews, old.flag("previews", true) == Some(false));
    leaves(Stays::NumberKeys, old.flag("winNumbers", true) == Some(false));
    leaves(Stays::Charms, on("charms", false));
    leaves(Stays::SearchFolders, !old.items("searchFolders").is_empty());
    // ("pt" was Brazil's.)
    let language = text("lang", "auto");
    s.language = Language::ALL.iter().find(|(_, code, _)| *code == language || language == "pt" && *code == "pt-br").map_or(Language::Auto, |l| l.0);
    leaves(Stays::Language, s.language == Language::Auto && !matches!(&*language, "auto" | ""));
    // (With nothing saved v1 took every build: it is of before it asked.)
    if old.text("updates", "all").is_some_and(|which| which != "stable") {
        s.update_channel = Channel::Nightly;
    }
    if let Some((look, _)) = old.entries("appLooks").into_iter().find(|(app, _)| app == ALL).map(|(_, look)| dressed(look)) {
        s.icon_look = look;
    }
    let others = widgets(old, &mut s);
    left.push((Stays::Widgets, others));
    s
}

/// Where the search looked. (What it left out from the start is left out here with nothing said.)
fn search(old: &Fields) -> Search {
    let list = |key| old.items(key).into_iter().filter_map(Json::text).filter(|one| !one.trim().is_empty()).collect::<Vec<_>>();
    let leave_out = list("searchExclude").into_iter().filter(|one| !OWN.iter().any(|own| own.eq_ignore_ascii_case(one))).collect();
    Search { folders: list("searchFolders"), leave_out, hidden: old.flag("searchHidden", false) == Some(true), windows: old.flag("searchIndex", true) != Some(false) }
}

fn start_menu(old: &Fields, s: &mut Settings, leaves: &mut impl FnMut(Stays, bool)) {
    s.search = search(old);
    let Some(menu) = old.text("startMenu", "windows") else { return };
    s.start_menu = if menu == "windows" { StartMenu::Windows } else { StartMenu::Tile };
    if menu != "windows" {
        // (With no place chosen, those opened in the middle.)
        let place = old.word("startPosition", "");
        if place == "center" || place.is_empty() && matches!(&*menu, "grid" | "board" | "search") {
            s.start_place = StartPlace::Middle;
        }
        s.start_used = old.flag("startFrequent", true) == Some(true);
    }
    // (Each of Windows' looks has its own here too.)
    let its_own = matches!((s.look, &*menu), (Look::Windows10, "win10") | (Look::Windows81, "win8") | (Look::Windows7, "classic"));
    leaves(Stays::StartKind, menu != "windows" && !its_own);
    let icon = old.word("startIcon", "grid");
    s.start_icon = match &*icon {
        "win11" | "win10" | "win8" => StartIcon::Windows,
        "dots" => StartIcon::Dots,
        "orb" => StartIcon::Circle,
        "lumbak" => StartIcon::Lumbak,
        _ => StartIcon::Tiles,
    };
    leaves(Stays::StartPicture, icon == "custom");
}

fn alt_tab(old: &Fields, s: &mut Settings, islands: bool) {
    // (Windows' own: how ours was is nothing they saw.)
    if old.flag("altTab", false) != Some(true) {
        return;
    }
    let text = |key, was| old.word(key, was);
    s.alt_tab = match &*text("altTabView", "thumbs") {
        "icons" => AltTab::Icons,
        "list" => AltTab::List,
        _ => AltTab::Pictures,
    };
    s.alt_tab_size = match &*text("altTabSize", "medium") {
        "small" => AltTabSize::Small,
        "large" => AltTabSize::Large,
        _ => AltTabSize::Medium,
    };
    if matches!(&*text("altTabBehind", "dim"), "dim" | "peek") {
        s.alt_tab_behind = AltTabBehind::Dim;
    }
    s.alt_tab_docked = islands;
    for (key, now) in [
        ("altTabKeys", &mut s.alt_tab_keys),
        ("altTabSearch", &mut s.alt_tab_search),
        ("altTabMinimized", &mut s.alt_tab_minimized),
        ("altTabHere", &mut s.alt_tab_here),
        ("altTabApps", &mut s.alt_tab_apps),
    ] {
        // (All five began as they do here.)
        *now = old.flag(key, *now).unwrap_or(*now);
    }
}

/// How many widgets there are that this one has nothing like.
fn widgets(old: &Fields, s: &mut Settings) -> usize {
    if old.get("widgets").is_none() && !old.whole {
        return 0;
    }
    let all: Vec<Had> = old.items("widgets").into_iter().map(|w| {
        Had { id: text(w, "id", ""), kind: text(w, "type", ""), group: text(w, "group", ""), in_tray: text(w, "place", "") == "tray", opts: w.get("opts").unwrap_or(Json::as_far_as_it_goes("{}")) }
    }).filter(|w| !w.id.is_empty() && !w.kind.is_empty()).collect();
    let first = |kind: &str| all.iter().find(|w| w.kind == kind).map(|w| w.opts);
    s.widgets.clear();
    if let Some(opts) = first("system") {
        s.widgets.push(Widget::Load);
        let shown = opts.get("show").map(names).unwrap_or_else(|| ["cpu", "ram", "gpu"].map(String::from).into());
        let mut values = Vec::new();
        for value in shown {
            // ("disk" was how busy it is; the space on it, which is what we tell, was another.)
            values.extend_from_slice(match &*value {
                "cpu" => &[Load::Cpu],
                "ram" => &[Load::Ram],
                "gpu" => &[Load::Gpu],
                "gpuMem" => &[Load::Vram],
                "diskSpace" => &[Load::Disk],
                "net" => match &*text(opts, "netDir", "down") {
                    "up" => &[Load::Up],
                    "total" => &[Load::Down, Load::Up],
                    _ => &[Load::Down],
                },
                _ => &[],
            });
        }
        let mut once = Vec::new();
        values.into_iter().for_each(|v| if !once.contains(&v) { once.push(v) });
        // (With none we know it would be a widget with nothing in it.)
        if !once.is_empty() {
            s.load_values = once;
        }
        s.load_look = match &*text(opts, "format", "rings") {
            "rings" => ValueLook::Rings,
            "graph" => ValueLook::Charts,
            _ => ValueLook::Numbers,
        };
    }
    if let Some(opts) = first("ai") {
        s.widgets.push(Widget::Ai);
        if let Some(sources) = opts.get("sources").map(names) {
            s.ai_providers.clear();
            sources.iter().filter_map(|id| Ai::of(id)).for_each(|ai| s.ai_add(ai));
        }
        let off = opts.get("hide").map(names).unwrap_or_default();
        off.iter().filter_map(|id| Ai::of(id)).filter(|ai| s.ai_providers.contains(ai) && !s.ai_panel.contains(ai)).collect::<Vec<_>>().into_iter().for_each(|ai| s.ai_panel.push(ai));
        if text(opts, "format", "rings") == "rings" {
            s.ai_look = ValueLook::Rings;
        }
        if text(opts, "emphasis", "used") == "remaining" {
            s.ai_shows = AiShows::Left;
        }
    }
    if let Some(opts) = first("peripherals") {
        s.widgets.push(Widget::Devices);
        // (Its pill had every one that tells its battery.)
        s.devices_many = devices::PILL;
        s.devices_numbers = opts.get("showValue").and_then(Json::flag) != Some(false);
        s.devices_only_low = opts.get("onlyLow").and_then(Json::flag) == Some(true);
    }
    let clock = all.iter().find(|w| w.kind == "clock" && w.in_tray).map(|w| w.opts).or(first("clock"));
    if let Some(opts) = clock {
        s.clock_date = text(opts, "show", "both") != "time";
        s.clock_seconds = opts.get("seconds").and_then(Json::flag) == Some(true);
    } else if old.whole && old.get("schema").is_none() {
        // (From before the clock was a widget: it was always there, with the date.)
        s.clock_date = true;
    }
    if first("media").is_some_and(|opts| opts.get("showArtist").and_then(Json::flag) == Some(false)) {
        s.pill_artist = false;
    }
    if let Some(order) = order(&old.names("bubbleOrder"), &all) {
        s.order = order;
    }
    // (Those of Windows' own icons are the status pill here, the music the main pill, and keeping awake a tile.)
    const HAVE: [&str; 11] = ["system", "ai", "peripherals", "clock", "media", "sound", "network", "battery", "bluetooth", "notifications", "awake"];
    all.iter().filter(|w| !HAVE.contains(&&*w.kind)).count()
}

/// The parts in the order v1 had its bubbles in. None: the user never moved them.
fn order(bubbles: &[String], widgets: &[Had]) -> Option<Order> {
    let mut parts: Vec<Part> = Vec::new();
    let mut add = |part| if !parts.contains(&part) { parts.push(part) };
    for bubble in bubbles {
        let inside = |w: &&Had| match bubble.split_once(':') {
            Some(("w", id)) => w.id == id,
            Some(("g", group)) => w.group == group,
            _ => bubble == "tray" && w.in_tray,
        };
        match &**bubble {
            "main" => add(Part::Apps),
            "tray" => add(Part::Status),
            _ => {}
        }
        for widget in widgets.iter().filter(inside) {
            match &*widget.kind {
                "system" => add(Part::Load),
                "ai" => add(Part::Ai),
                "peripherals" => add(Part::Devices),
                "clock" => add(Part::Clock),
                _ => {}
            }
        }
    }
    parts.iter().position(|p| *p == Part::Apps)?;
    // What had no bubble of its own goes at the end where it is here; and the main pill, which v1 didn't have, before the apps.
    for part in [Part::Talk, Part::Devices, Part::Ai, Part::Load].into_iter().filter(|p| !parts.contains(p)).collect::<Vec<_>>() {
        parts.insert(0, part);
    }
    for part in [Part::Status, Part::Clock].into_iter().filter(|p| !parts.contains(p)).collect::<Vec<_>>() {
        parts.push(part);
    }
    for (new, before) in [(Part::Lumbi, Part::Talk), (Part::Notes, Part::Status), (Part::Pill, Part::Apps)] {
        let at = parts.iter().position(|p| *p == before)?;
        parts.insert(at, new);
    }
    parts.try_into().ok()
}

/// The key v1 had the look of all the icons under.
const ALL: &str = "*";

/// What of an icon's look we have too; and whether it had something else.
fn dressed(look: Json) -> (IconLook, bool) {
    let text = |key| look.get(key).and_then(Json::text).unwrap_or_default();
    let part = |key| look.get(key).and_then(Json::number).map_or(100, |n| (n * 100.0).round().clamp(0.0, 100.0) as u8);
    let (tint, plate) = (Tint::parse(&text("tint")), text("plate"));
    let is = IconLook {
        tint,
        strength: if tint == Tint::Own { 100 } else { part("tintStrength") },
        plate: if plate == "accent" { Tint::Accent } else { Tint::Own },
        scale: part("scale"),
        ..IconLook::NONE
    };
    let more = !matches!(&*plate, "" | "accent") || !text("outline").is_empty() || !text("glow").is_empty() || look.get("shadow").and_then(Json::flag) == Some(true);
    (is.within(), more)
}

// ---- What the user arranged

fn arranged(settings: &Fields, old: &Fields, left: &mut Vec<(Stays, usize)>) -> State {
    let mut odd = 0;
    let mut apps = |list: &mut dyn Iterator<Item = Option<String>>| -> Vec<String> {
        let mut good = Vec::new();
        for app in list {
            match app {
                Some(app) if is_app(&app) => good.push(app),
                _ => odd += 1,
            }
        }
        good
    };
    let pins = apps(&mut old.items("pins").into_iter().map(|pin| pin.get("app").and_then(name)));
    let start = apps(&mut old.items("startPins").into_iter().map(name));
    // Each folder with v1's own name for it, by which its place on the bar is said. (Its number is given by `tidy`.)
    let (mut folders, mut looks) = (Vec::new(), 0);
    let mut room = MOST;
    for folder in settings.items("folders") {
        let text = |key| text(folder, key, "");
        let inside = apps(&mut folder.get("apps").into_iter().flat_map(Json::items).take(room).map(name));
        room -= inside.len();
        looks += (!text("color").is_empty() || !text("icon").is_empty()) as usize;
        folders.push((format!("folder:{}", text("id")), Folder { name: folders::named(&text("name")), apps: inside, ..Folder::default() }));
    }
    let mut bar = Vec::new();
    for button in old.names("layout") {
        match folders.iter().find(|(id, _)| *id == button) {
            Some((_, folder)) => bar.extend_from_slice(&folder.apps),
            None if find(&pins, &button).is_some() => bar.push(button),
            None => {}
        }
    }
    bar.extend(pins);
    let (mut plain, mut own, mut pictures, mut names, mut effects) = (Vec::new(), Vec::new(), 0, 0, 0);
    for (app, look) in settings.entries("appLooks") {
        let has = |key| look.get(key).and_then(Json::text).is_some_and(|t| !t.is_empty());
        let (is, more) = dressed(look);
        effects += more as usize;
        if app == ALL {
            continue;
        }
        pictures += has("image") as usize;
        names += has("name") as usize;
        // (One with something of its own didn't have what all the others had.)
        if (more || is != IconLook::NONE) && is_app(&app) && app.len() <= LONG && !app.contains(char::is_control) {
            crate::own_icons::leave_out(&mut plain, &app, true);
            crate::own_icons::give(&mut own, &app, is);
        }
    }
    let shown = old.names("trayPins");
    let mut state = State {
        pins: arrange(&bar, &[], &[]),
        start: Some(arrange(&start, &[], &[])).filter(|start| !start.is_empty()),
        folders: folders.into_iter().map(|(_, folder)| folder).collect(),
        tray_hidden: arrange(&old.names("trayOrder"), &[], &[]).into_iter().filter(|id| find(&shown, id).is_none()).collect(),
        tray_shown: arrange(&shown, &[], &[]),
        plain,
        looks: own,
        ..State::default()
    };
    folders::tidy(&mut state);
    let count = |key| old.entries(key).len();
    left.extend([
        (Stays::OddPins, odd),
        (Stays::IconPictures, pictures),
        (Stays::IconEffects, effects),
        (Stays::AppNames, names),
        (Stays::FolderLooks, looks),
        (Stays::MonitorOrders, count("layouts")),
        (Stays::TileSizes, count("startTileSizes")),
        (Stays::Floats, count("widgetFloats")),
        (Stays::Lyrics, old.items("lyricsView").len()),
    ]);
    state
}

/// What is not as it is here (`d`).
fn brought(s: &Settings, state: &State, d: &Settings) -> Vec<(Goes, usize)> {
    let alt_tab = |s: &Settings| (s.alt_tab, s.alt_tab_docked);
    let start = |s: &Settings| (s.start_menu, s.start_icon, s.start_place, s.start_used);
    fn widgets(s: &Settings) -> impl PartialEq {
        (&s.widgets, &s.load_values, s.load_look, &s.ai_providers, &s.ai_panel, s.ai_look, s.ai_shows, s.pill_artist, s.devices_many, s.devices_numbers, s.devices_only_low)
    }
    let all = [
        (Goes::Pins, state.pins.len()),
        (Goes::Folders, state.folders.len()),
        (Goes::StartPins, state.start.as_ref().map_or(0, Vec::len)),
        (Goes::TrayIcons, state.tray_shown.len() + state.tray_hidden.len()),
        (Goes::Look, (s.look != d.look) as usize),
        (Goes::Place, (s.position != d.position) as usize),
        (Goes::Screens, ((s.screens, s.apps_by_monitor) != (d.screens, d.apps_by_monitor)) as usize),
        (Goes::Hiding, (s.hide_automatically != d.hide_automatically) as usize),
        (Goes::Glass, (s.islands_glass != d.islands_glass) as usize),
        (Goes::Corners, (s.corners != d.corners) as usize),
        (Goes::Accent, (s.accent != d.accent) as usize),
        (Goes::IconLook, (s.icon_look != d.icon_look || !state.plain.is_empty()) as usize),
        (Goes::Order, (s.order != d.order) as usize),
        (Goes::Widgets, (widgets(s) != widgets(d)) as usize),
        (Goes::Clock, ((s.clock_date, s.clock_seconds) != (d.clock_date, d.clock_seconds)) as usize),
        (Goes::Start, (start(s) != start(d)) as usize),
        (Goes::AltTab, (alt_tab(s) != alt_tab(d)) as usize),
        (Goes::Notifications, (s.quiet_banners != d.quiet_banners) as usize),
        (Goes::Language, (s.language != d.language) as usize),
        (Goes::Updates, (s.update_channel != d.update_channel) as usize),
    ];
    all.into_iter().filter(|(_, n)| *n > 0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Over a lumbak just installed.
    fn read(settings: Option<&str>, state: Option<&str>) -> Old {
        super::read(settings, state, &Settings::default())
    }

    /// The installer's switch, and what else v1 has no word for, is as the user left it.
    #[test]
    fn what_the_old_one_says_nothing_of_stays_as_it_is_here() {
        let here = Settings { start_with_windows: false, end_task: false, accent: Accent::Fixed([1, 2, 3]), ..Settings::default() };
        let old = super::read(Some(r#"{"position":"top"}"#), None, &here);
        assert_eq!((old.settings.start_with_windows, old.settings.end_task, old.settings.accent, old.settings.position), (false, false, here.accent, Edge::Top));
        assert!(old.report.brought.contains(&(Goes::Place, 1)) && !old.report.brought.contains(&(Goes::Accent, 1)));
    }

    fn keys(list: &[&str]) -> Vec<String> {
        list.iter().map(|x| x.to_string()).collect()
    }

    fn options_of(settings: &str) -> Settings {
        read(Some(settings), None).settings
    }

    fn left_of(settings: &str, state: &str) -> Vec<(Stays, usize)> {
        read(Some(settings), Some(state)).report.left
    }

    /// As v1 writes them with nothing touched (what matters here of it).
    const FRESH: &str = r##"{"style":"glass","glass":{"tint":"#ffffff","tintAlpha":0.04,"blur":1.2,"sat":1.4,"glow":0.3,"edge":0.22,"neon":0,"liquid":0},
        "iconSize":28,"barSize":0,"magnify":false,"position":"bottom","fullWidth":false,"align":"center","floating":true,"monitors":"all","perMonitor":false,
        "indicator":"dots","trayStyle":"modern","previews":true,"startMenu":"windows","startIcon":"grid","startFrequent":true,"notifyBanners":"windows","notifySound":"",
        "altTab":false,"altTabBehind":"dim","lang":"auto","updates":"stable","autoHide":false,"autoHideFull":false,"winNumbers":true,"radius":22,"accent":"#4f9dff",
        "appLooks":{},"folders":[],"bubbleOrder":[],"searchFolders":[],"charms":false,"expandWidgets":false,"schema":5,
        "widgets":[{"id":"clock-tray","type":"clock","place":"tray","opts":{"show":"both","seconds":false}}]}"##;

    #[test]
    fn one_nobody_touched_brings_only_what_began_otherwise_there() {
        let old = read(Some(FRESH), Some(r#"{"pins":[],"layout":[],"chevronAt":-1,"startPins":[],"soundWas":null}"#));
        assert_eq!(old.settings, Settings { start_menu: StartMenu::Windows, widgets: Vec::new(), clock_date: true, ..Settings::default() });
        assert_eq!((old.state, old.report), (State::default(), Report { brought: vec![(Goes::Widgets, 1), (Goes::Clock, 1), (Goes::Start, 1)], ..Report::default() }));
    }

    #[test]
    fn what_a_file_doesnt_say_is_as_v1_had_it() {
        assert_eq!(options_of(r#"{"schema":5,"glass":{},"updates":"stable"}"#), Settings { start_menu: StartMenu::Windows, widgets: Vec::new(), ..Settings::default() });
    }

    const ALL_SET: &str = r##"{"style":"frosted","glass":{"liquid":0.6},"iconSize":36,"barSize":60,"magnify":true,"position":"left","align":"left","floating":true,"fullWidth":false,
        "monitors":"primary","perMonitor":true,"autoHide":true,"autoHideFull":true,"radius":8,"accent":"#E0508a","previews":false,"winNumbers":false,"charms":true,
        "startMenu":"board","startPosition":"","startIcon":"dots","startFrequent":false,"notifyBanners":"lumbak","notifySound":"C:\\ding.wav","lang":"pt","updates":"all",
        "altTab":true,"altTabView":"list","altTabSize":"large","altTabBehind":"peek","altTabSearch":false,"altTabHere":true,"altTabKeys":false,"expandWidgets":true,
        "searchFolders":["D:\\things"],"searchExclude":["node_modules","*.bak"],"schema":5,
        "appLooks":{"*":{"tint":"accent","tintStrength":0.4,"scale":0.8,"shadow":true},"C:\\a.exe":{"plate":"accent"},"C:\\b.exe":{"name":"Bee","image":"data:image/png;base64,AAAA"}},
        "folders":[{"id":"f1","name":"Work","apps":["C:\\c.exe","shell:AppsFolder\\D_x!App"],"color":"#ff0000","icon":"","look":""}],
        "widgets":[{"id":"s","type":"system","place":"bubble","group":"g1","opts":{"show":["gpuMem","cpu","cpuTemp","net","diskSpace"],"format":"graph","netDir":"total"}},
            {"id":"w","type":"weather","place":"bubble","group":"g1","opts":{}},{"id":"a","type":"ai","place":"dock","opts":{"sources":["zai","nobody","claude_cli"],"hide":["zai"],"format":"line","emphasis":"remaining"}},
            {"id":"c","type":"clock","place":"tray","opts":{"show":"time","seconds":true}},{"id":"m","type":"media","place":"dock","opts":{"showArtist":false}},
            {"id":"p","type":"peripherals","place":"bubble","opts":{"showValue":false,"onlyLow":true}}],
        "bubbleOrder":["w:a","tray","main","w:p","g:g1"]}"##;

    #[test]
    fn everything_there_is_an_equal_of_goes_over() {
        let expected = Settings {
            look: Look::Islands,
            position: Edge::Left,
            hide_automatically: true,
            screens: Screens::MainOnly,
            apps_by_monitor: true,
            islands_glass: Glass::Liquid,
            widgets: vec![Widget::Load, Widget::Ai, Widget::Devices],
            devices_many: 4,
            devices_numbers: false,
            devices_only_low: true,
            alt_tab: AltTab::List,
            alt_tab_size: AltTabSize::Large,
            alt_tab_behind: AltTabBehind::Dim,
            alt_tab_search: false,
            alt_tab_here: true,
            alt_tab_keys: false,
            alt_tab_docked: true,
            corners: 8,
            accent: Accent::Fixed([0xE0, 0x50, 0x8A]),
            pill_artist: false,
            quiet_banners: true,
            load_values: vec![Load::Vram, Load::Cpu, Load::Down, Load::Up, Load::Disk],
            load_look: ValueLook::Charts,
            ai_providers: ["zai", "claude_cli"].iter().filter_map(|id| Ai::of(id)).collect(),
            ai_panel: Ai::of("zai").into_iter().collect(),
            ai_shows: AiShows::Left,
            start_menu: StartMenu::Tile,
            start_icon: StartIcon::Dots,
            start_place: StartPlace::Middle,
            search: Search { folders: vec![r"D:\things".into()], leave_out: vec!["*.bak".into()], ..Search::default() },
            clock_seconds: true,
            icon_look: IconLook { tint: Tint::Accent, strength: 40, scale: 80, ..IconLook::NONE },
            update_channel: Channel::Nightly,
            order: [Part::Lumbi, Part::Talk, Part::Ai, Part::Notes, Part::Status, Part::Clock, Part::Pill, Part::Apps, Part::Devices, Part::Load],
            language: Language::PtBr,
            ..Settings::default()
        };
        assert_eq!(options_of(ALL_SET), expected);
    }

    #[test]
    fn what_has_no_equal_is_told_by_kind() {
        let state = r#"{"pins":[{"app":"C:\\a.exe","name":"A"}],"layouts":{"m1":["C:\\a.exe"]},"startTileSizes":{"C:\\a.exe":"wide"},"widgetFloats":{"w":{"x":1}},"lyricsView":["m"]}"#;
        let left: Vec<Stays> = left_of(ALL_SET, state).iter().map(|(what, n)| { assert_eq!(*n, 1, "{what}"); *what }).collect();
        use Stays::*;
        assert_eq!(left, [OverFullScreen, GlassColour, IconSize, Thickness, Magnifier, Alignment, StartKind, Sound, Previews, NumberKeys, Charms, SearchFolders, Widgets, IconPictures, IconEffects, AppNames, FolderLooks, MonitorOrders, TileSizes, Floats, Lyrics]);
    }

    #[test]
    fn an_app_with_a_look_of_its_own_is_left_out_of_the_others() {
        let state = read(Some(ALL_SET), None).state;
        assert_eq!((state.plain, state.looks), (keys(&[r"C:\a.exe"]), vec![(r"C:\a.exe".to_string(), IconLook { plate: Tint::Accent, ..IconLook::NONE })]));
    }

    #[test]
    fn what_is_in_the_folder_that_goes_is_ours_or_nobodys() {
        let (old, new) = (Path::new(r"C:\R\lumbak"), Path::new(r"C:\L\lumbak"));
        let all = [
            r"C:\a.exe", r"C:\R\lumbak\links\Work.lnk", r"c:\r\LUMBAK\Links\Año.LNK", r"C:\R\lumbak\links\dead.lnk", r"C:\R\lumbak\links\sub\x.lnk", r"C:\R\lumbak\links\..\x.lnk",
            r"C:\R\lumbak\links\a.exe", r"C:\R\lumbak\links\x.exe:y.lnk", r"C:\R\lumbak\settings.json", r"C:\R\lumbak\links\", r"C:\R\lumbaks\links\b.lnk", "MSEdge",
        ];
        let looks = [r"C:\R\lumbak\links\Work.lnk", r"C:\R\lumbak\x"].map(|app| (app.to_string(), IconLook::NONE)).to_vec();
        let folder = Folder { apps: keys(&[r"C:\R\lumbak\links\Work.lnk", r"C:\a.exe"]), ..Folder::default() };
        let mut state = State { pins: keys(&all), start: Some(keys(&all[1..5])), plain: keys(&all[3..4]), folders: vec![folder], looks, ..State::default() };
        let copies = rehome(&mut state, old, new, |link| !link.ends_with("dead.lnk"));
        let (work, year) = (r"C:\L\lumbak\links\Work.lnk", r"C:\L\lumbak\links\Año.LNK");
        // (Those of a folder are together, in its order.)
        assert_eq!(state.pins, [work, r"C:\a.exe", year, r"C:\R\lumbaks\links\b.lnk", "MSEdge"]);
        assert_eq!((state.start.unwrap(), state.plain, &state.folders[0].apps[..]), (keys(&[work, year]), vec![], &keys(&[work, r"C:\a.exe"])[..]));
        assert_eq!(state.looks, [(work.to_string(), IconLook::NONE)]);
        assert_eq!(copies, [(old.join(r"links\Work.lnk"), work.into()), (old.join(r"links\Año.LNK"), PathBuf::from(year))]);
    }

    #[test]
    fn only_that_folder_is_its() {
        let its = |old: &str, roaming: &str| is_its_folder(Path::new(old), Path::new(roaming));
        assert!(its(r"C:\R\lumbak", r"C:\R") && its(r"C:\R\Lumbak", r"C:\R\"));
        for (old, roaming) in [(r"C:\R\lumbak2", r"C:\R"), (r"C:\R\x\lumbak", r"C:\R"), (r"C:\R", r"C:\"), (r"C:\R", r"C:\R"), (r"lumbak", ""), (r"R\lumbak", "R"), (r"C:\R\lumbak\..", r"C:\R"), (r"C:\R\lumbak\..\x", r"C:\R")] {
            assert!(!its(old, roaming), "{old}");
        }
    }

    /// Whatever v1 had, what it becomes is as if it had been chosen here.
    #[test]
    fn it_is_saved_and_read_back_the_same() {
        let dir = crate::store::default_dir().join("migrated");
        let old = read(Some(ALL_SET), Some(r#"{"pins":[{"app":"C:\\a.exe"}],"trayPins":["C:\\t.exe:3"],"startPins":["C:\\a.exe"]}"#));
        old.settings.save(&dir).unwrap();
        old.state.save(&dir).unwrap();
        assert_eq!((Settings::load(&dir), State::load(&dir)), (old.settings, old.state));
    }

    #[test]
    fn a_bar_of_an_older_windows_is_that_one_here() {
        let look = |indicator, tray, floating: bool| options_of(&format!(r#"{{"indicator":"{indicator}","trayStyle":"{tray}","floating":{floating},"fullWidth":{}}}"#, !floating)).look;
        assert_eq!([look("line", "win10", false), look("flat", "win8", false), look("button", "win7", false)], [Look::Windows10, Look::Windows81, Look::Windows7]);
        assert_eq!([look("line", "win10", true), look("line", "modern", false), look("button", "win10", false)], [Look::Islands, Look::Base, Look::Base]);
    }

    #[test]
    fn the_pins_are_in_the_order_they_had_on_the_bar_with_the_folders_in_their_places() {
        let settings = r#"{"folders":[{"id":"f1","name":"Work","apps":["C:\\c.exe","C:\\d.exe"]},{"id":"f2","name":"One","apps":["C:\\e.exe"]},{"id":"f3","apps":["C:\\f.exe","C:\\g.exe"]}]}"#;
        let state = r#"{"pins":[{"app":"C:\\a.exe","name":"A"},{"app":"C:\\b.exe","name":"B"},{"app":"c:\\A.exe","name":"again"},{"app":"C:\\h.exe"}],
            "layout":["C:\\b.exe","folder:f1","C:\\open.exe","folder:gone","C:\\a.exe","folder:f2"]}"#;
        let old = read(Some(settings), Some(state));
        assert_eq!(old.state.pins, [r"C:\b.exe", r"C:\c.exe", r"C:\d.exe", r"C:\a.exe", r"C:\e.exe", r"C:\h.exe", r"C:\f.exe", r"C:\g.exe"]);
        // (One of a single app is that app.)
        let of = |id, name: &str, apps: &[&str]| Folder { id, name: name.into(), apps: keys(apps), ..Folder::default() };
        assert_eq!(old.state.folders, [of(1, "Work", &[r"C:\c.exe", r"C:\d.exe"]), of(3, "", &[r"C:\f.exe", r"C:\g.exe"])]);
        assert_eq!(old.report.brought[..2], [(Goes::Pins, 8), (Goes::Folders, 2)]);
    }

    #[test]
    fn only_what_names_an_app_of_this_pc_is_pinned() {
        for app in [r"C:\a b\ñ.exe", r"shell:AppsFolder\Some.App_x!App", "::{645FF040-5081-101B-9F08-00AA002F954E}", r"d:\x.lnk"] {
            assert!(is_app(app), "{app}");
        }
        for app in ["", "a.exe", r"C:", r"C:\", r"\\somewhere\share\a.exe", r"\\?\C:\a.exe", "https://a.b", "cmd /c x", r"shell:AppsFolder\", "shell:Startup", "proc:a.exe", "hwnd:7", "ñ:\\a"] {
            assert!(!is_app(app), "{app}");
        }
        let long = "x".repeat(LONG);
        let state = format!(r#"{{"pins":[{{"app":"C:\\{long}.exe"}},{{"app":"C:\\a\n.exe"}},{{"app":7}},{{}},"x",{{"app":"\\\\pc\\a.exe"}},{{"app":"C:\\good.exe"}}]}}"#);
        let old = read(None, Some(&state));
        assert_eq!((old.state.pins, old.report.left), (keys(&[r"C:\good.exe"]), vec![(Stays::OddPins, 6)]));
    }

    #[test]
    fn a_list_without_end_has_one_here() {
        let pins: Vec<String> = (0..5_000).map(|n| format!(r#"{{"app":"C:\\{n}.exe"}}"#)).collect();
        let folders: Vec<String> = (0..100).map(|f| format!(r#"{{"id":"{f}","apps":[{}]}}"#, (0..100).map(|n| format!(r#""C:\\{f}\\{n}.exe""#)).collect::<Vec<_>>().join(","))).collect();
        let old = read(Some(&format!(r#"{{"folders":[{}]}}"#, folders.join(","))), Some(&format!(r#"{{"pins":[{}]}}"#, pins.join(","))));
        assert_eq!(old.state.pins.len(), 2 * MOST);
    }

    #[test]
    fn the_trays_icons_keep_their_places() {
        let state = read(None, Some(r#"{"trayPins":["C:\\t.exe:3","7820AE73-23E3-4229-82C1-E41CB67D5B9C"],"trayOrder":["C:\\u.exe:1","c:\\T.exe:3","C:\\v.exe:0"],"chevronAt":1}"#)).state;
        assert_eq!((state.tray_shown, state.tray_hidden), (keys(&[r"C:\t.exe:3", "7820AE73-23E3-4229-82C1-E41CB67D5B9C"]), keys(&[r"C:\u.exe:1", r"C:\v.exe:0"])));
    }

    /// From before there were widgets, a channel to choose or knobs in the glass.
    #[test]
    fn one_of_an_older_version_is_read_as_that_one_was() {
        let old = read(Some(r##"{"style":"glass","iconSize":40,"position":"top","aiWidget":true,"accent":"#112233"}"##), Some(r#"{"pins":[{"app":"C:\\a.exe","name":"A"}],"layout":["C:\\a.exe"]}"#));
        let expected = Settings { position: Edge::Top, islands_glass: Glass::Liquid, accent: Accent::Fixed([0x11, 0x22, 0x33]), start_menu: StartMenu::Windows, widgets: Vec::new(), clock_date: true, update_channel: Channel::Nightly, ..Settings::default() };
        assert_eq!((old.settings, old.state.pins, old.report.damaged), (expected, keys(&[r"C:\a.exe"]), false));
        assert_eq!(old.report.left, [(Stays::IconSize, 1), (Stays::Magnifier, 1)]);
    }

    #[test]
    fn a_value_that_makes_no_sense_takes_only_its_own_default() {
        let s = options_of(r##"{"position":7,"radius":"round","accent":"#12","floating":"yes","monitors":["primary"],"widgets":{"a":1},"appLooks":[1],"folders":"x","startIcon":null,"autoHide":true,"glass":{"liquid":"a"},"schema":"x","updates":"stable"}"##);
        assert_eq!(s, Settings { hide_automatically: true, start_menu: StartMenu::Windows, widgets: Vec::new(), ..Settings::default() });
    }

    #[test]
    fn garbage_is_a_lumbak_just_installed() {
        for text in ["", "\0\0\0\0", "hello", "[1,2]", "7", "null", "{", "{]", "<html>", "\"{}\"", &"[".repeat(100_000), &"{\"a\":".repeat(100_000)] {
            let old = read(Some(text), Some(text));
            assert_eq!((old.settings, old.state, old.report), (Settings::default(), State::default(), Report { damaged: true, ..Report::default() }), "{:.20}", text);
        }
        let none = read(None, None);
        assert_eq!((none.settings, none.report), (Settings::default(), Report::default()));
    }

    /// Cut anywhere, what comes before is read, and nothing is made up of what was lost.
    #[test]
    fn a_half_written_file_gives_what_it_has() {
        let state = r#"{"pins":[{"app":"C:\\a.exe","name":"A"},{"app":"C:\\b.exe","name":"B"}],"layout":["C:\\b.exe"]}"#;
        let half = read(Some(r##"{"position":"top","autoHide":true,"accent":"#1122"##), Some(&state[..state.find("\"name\":\"B").unwrap()]));
        assert_eq!((half.settings, half.state.pins), (Settings { position: Edge::Top, hide_automatically: true, ..Settings::default() }, keys(&[r"C:\a.exe", r"C:\b.exe"])));
        assert_eq!(half.report, Report { brought: vec![(Goes::Pins, 2), (Goes::Place, 1), (Goes::Hiding, 1)], left: vec![], damaged: true });
        for end in 0..ALL_SET.len() {
            read(Some(&ALL_SET[..end]), state.get(..end));
        }
    }

    #[test]
    fn the_old_bar_is_told_for_who_draws_it() {
        let glimpse = |settings, state| read(settings, state).glimpse;
        let is = Glimpse { edge: Edge::Bottom, floating: true, wide: false, glass: "glass", icon: 28.0, corners: 22.0, accent: [0x4f, 0x9d, 0xff], pins: 0 };
        assert_eq!([glimpse(None, None), glimpse(Some(FRESH), None)], [is.clone(), is.clone()]);
        assert_eq!(glimpse(Some(ALL_SET), Some(r#"{"pins":[{"app":"C:\\a.exe"}]}"#)), Glimpse { edge: Edge::Left, glass: "frosted", icon: 36.0, corners: 8.0, accent: [0xE0, 0x50, 0x8A], pins: 3, ..is.clone() });
        let odd = glimpse(Some(r#"{"style":"C:\\x","iconSize":1e30,"radius":-5,"floating":false,"accent":"accent"}"#), None);
        assert_eq!(odd, Glimpse { floating: false, wide: true, glass: "custom", icon: 64.0, corners: 0.0, ..is });
    }

    #[test]
    fn what_there_is_here_stays_after_what_comes() {
        let old = read(Some(r#"{"folders":[{"id":"f","apps":["C:\\a.exe","C:\\b.exe"]}]}"#), Some(r#"{"pins":[{"app":"C:\\c.exe"}]}"#));
        let folder = |id, apps: &[&str]| Folder { id, apps: keys(apps), ..Folder::default() };
        let here = State { pins: keys(&[r"C:\x.exe", r"C:\y.exe", r"C:\C.exe"]), folders: vec![folder(1, &[r"C:\x.exe", r"C:\y.exe"])], tray_shown: keys(&["t"]), update_asked: 7, ..State::default() };
        let both = onto(old.state.clone(), here);
        assert_eq!(both.pins, [r"C:\c.exe", r"C:\a.exe", r"C:\b.exe", r"C:\x.exe", r"C:\y.exe"]);
        assert_eq!(both.folders, [folder(1, &[r"C:\x.exe", r"C:\y.exe"]), folder(2, &[r"C:\a.exe", r"C:\b.exe"])]);
        assert_eq!((both.tray_shown.clone(), both.update_asked), (keys(&["t"]), 7));
        assert_eq!(onto(old.state, both.clone()), both);
    }
}
