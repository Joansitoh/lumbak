//! The options, all of them: `docs/OPTIONS.md` says which exist and why no others do. Each is said once, in the table of [`Settings`]; how the
//! table is read is in `settings/kept.rs`, what an option is one of in `choices.rs`, and what they decide together in the rest of the folder.
use crate::accent::Accent;
use crate::ai::{self, Ai};
use crate::blocks::Menu;
use crate::devices::{self, Kind};
use crate::edge::Edge;
use crate::files::Search;
use crate::hook::{self, Hook};
use crate::icon_look::{IconLook, Rgb, Tint};
use crate::lumbi::Maker;
use crate::mac::{self, Card, Strip};
use crate::mail::Mailbox;
use crate::order::Cuts;
use crate::quick::{Section, Tile};
use crate::shortcut::{self, Shortcut};
use crate::store::{self, Table, Value};
use crate::tint::Dye;
use crate::vault::lock::After;
use std::io;
use std::path::Path;

#[macro_use]
mod kept;
mod choices;
mod language;
mod pills;
mod place;
pub use choices::*;
pub use language::Language;
pub use pills::PILL;

const FILE: &str = "settings.toml";

options! {
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Settings {
        look: Look;
        position: Edge;
        hide_automatically: bool = false;
        /// And that only while a window is over its place.
        hide_only_covered: bool = false;
        screens: Screens;
        /// With a bar on each monitor: each shows only the windows that are on its own (`crate::wins::there`).
        apps_by_monitor: bool = false;
        /// Names beside the icons. Ours have none, whatever this says.
        app_names: bool = false;
        start_with_windows: bool = true;
        /// After Windows starts again, offer to open the apps that were open (`crate::resume`).
        resume_apps: bool = false;
        /// With a Start of ours, what Windows' own and its search hold and don't use goes back to Windows (`lumbak_platform::rest`).
        rest_windows: bool = false;
        /// What moves does it the short way: panels fade in whole, nothing swings, and nothing moves by itself.
        light_motion: bool = false;
        /// Only for `Look::Windows11`.
        windows11_apps: Apps;
        /// The edge of the liquid glass shines where the pointer is.
        pointer_light: bool = false;
        /// Only for ours, `Look::Islands` and `Look::Base`.
        islands_glass: Glass;
        font: Font;
        /// The colour of that glass and of all that comes out of the bar; and how much of it covers what is behind, in
        /// hundredths ([`Dye`]).
        bar_tint: Tint = Tint::Own;
        bar_tint_strength: u8 as hundredths = Dye::OWN;
        /// How blurred what is behind it is, in hundredths ([`crate::tint::blurs`]).
        bar_blur: u8 as hundredths = Dye::OWN;
        /// Those that are on, each once.
        widgets: Vec<Widget> = vec![Widget::Load];
        alt_tab: AltTab;
        // Only with an `alt_tab` of ours.
        /// What each key does, in a line along its bottom.
        alt_tab_keys: bool = true;
        /// Typing while it is open finds a window by its title or its app.
        alt_tab_search: bool = true;
        /// Minimised windows too; only those of the pointer's monitor; one for each app, not for each window.
        alt_tab_minimized: bool = true;
        alt_tab_here: bool = false;
        alt_tab_apps: bool = false;
        alt_tab_size: AltTabSize;
        alt_tab_behind: AltTabBehind;
        /// It comes out of the bar, as an island, in place of in the middle of the monitor.
        alt_tab_docked: bool = false;
        win_tab: WinTab;
        /// Win+C brings the charms, as in Windows 8.
        charms: bool = true;
        /// The pills' corners, px at 100 %: 0 is square, 20 a whole pill.
        corners: u8 = 20 => |n| n.min(20);
        /// The colour of what is on or chosen.
        accent: Accent = Accent::Own;
        overflow: Overflow;
        /// The main pill tells of a notification that comes, and of what plays, with its waves.
        pill_notifications: bool = true;
        /// They show over a full-screen app too, each on its card alone.
        notices_full_screen: bool = true;
        /// The one monitor they come out on, as `platform::wins::places` calls it, or [`MAIN`]; with [`ALL`], every one that has a bar.
        notices_on: String = MAIN.into() => |on| if on.is_empty() { MAIN.into() } else { on.chars().filter(char::is_ascii_alphanumeric).take(16).collect() };
        /// A new message in one of the mailboxes is a notification of lumbak's own.
        mail_notices: bool = true;
        /// The code to sign in with that a notification brings is shown big, to be copied; and the text of a message that has just come is looked at for one.
        code_notices: bool = true;
        pill_media: bool = true;
        pill_waves: bool = true;
        /// Who sings it is written under the song's name.
        pill_artist: bool = true;
        /// Windows' own banners are kept quiet while the pill tells of the notifications.
        quiet_banners: bool = false;
        /// How the status pill's panel looks (`crate::theme`); its colour, in place of the theme's; and how much blacker than the theme says it is, 0 to 100.
        quick_theme: &'static str as theme = crate::theme::own().id;
        quick_accent: Tint = Tint::Own;
        quick_black: u8 as hundredths = 0;
        /// That panel's parts, in their order (the foot is always the last); and in them the wide tiles and
        /// the small ones: any of them in either, and in one at most. Windows 10's panel has the same tiles.
        quick_sections: Vec<Section> = Section::ALL.map(|(section, _)| section).to_vec();
        quick_wide: Vec<Tile> = Tile::WIDE.to_vec();
        quick_small: Vec<Tile> = Tile::FIRST.to_vec();
        /// In the macOS look, what the notification center has under the notifications.
        center_cards: Vec<Card> = Card::FIRST.to_vec();
        /// The keys the user has given to some of those tiles (`crate::shortcut`).
        quick_keys: Vec<(Tile, Shortcut)>;
        /// What the load's pill tells, in this order (none: as with its widget off), and how. A click on
        /// it opens its history, or Windows' task manager.
        load_values: Vec<Load> = vec![Load::Cpu, Load::Ram];
        /// Of those, the ones that aren't on the pill: only its history tells of them.
        load_panel: Vec<Load>;
        load_look: ValueLook;
        load_disks: LoadDisks;
        load_history: bool = true;
        /// Whose plans the AI widget tells of (one that isn't signed in on this PC is not told), how, and what of each limit.
        ai_providers: Vec<Ai> = vec![Ai::CLAUDE, Ai::CODEX];
        /// Of those, the ones that aren't on the pill: only the panel tells of them.
        ai_panel: Vec<Ai>;
        /// What the user calls some of those, to tell the accounts of one provider apart.
        ai_names: Vec<(Ai, String)>;
        // (Nobody keeps how the plans have been: they have no charts.)
        ai_look: ValueLook => |look| if look == ValueLook::Charts { ValueLook::Numbers } else { look };
        /// On each bar of its panel, a mark where an even pace would be by now.
        ai_pace: bool = false;
        ai_shows: AiShows;
        /// The mailboxes whose messages the quick settings show, in the order they were added: only their addresses, and the server of
        /// one whose provider isn't known (`crate::mail`). The passwords are in Windows' vault.
        mail_boxes: Vec<Mailbox>;
        /// After how long with nobody using it a vault of passwords locks. It is all that is here of them.
        vault_lock: After;
        /// Which kinds of device the peripherals' widget tells of; how many on its pill, those with least battery; whether with
        /// their number or only what they are; from how much down (of 100) one is low; and whether only those that are go there.
        devices_kinds: Vec<Kind> = Kind::ALL.map(|(kind, _)| kind).to_vec();
        devices_many: u8 = 1 => |n| n.clamp(1, devices::PILL);
        devices_numbers: bool = true;
        devices_low: u8 = 20 => |n| n.clamp(1, 99);
        devices_only_low: bool = false;
        /// How long a call has lasted is always on its pill, not only while the pointer is there.
        talk_time: bool = false;
        /// Lumbi: its panel has a key to speak; and it answers when it is called, for which the microphone stays open.
        lumbi_mic: bool = true;
        lumbi_wake: bool = false;
        /// Who thinks of what it can't do by itself (`lumbi::Maker`), and with which of its models. Empty: nobody; the one it is set to.
        lumbi_ai: String => |id| Maker::of(&id).map_or(String::new(), |maker| maker.id.into());
        lumbi_model: String => |id| only(id, crate::lumbi::wire::model);
        /// How much that model is to think, in its provider's word. Empty: as is best for what is quick. It is about the model: with
        /// another it is empty again.
        lumbi_effort: String => |word| only(word, crate::lumbi::wire::effort);
        /// The microphone Lumbi hears by, as Windows' audio devices have it. Empty: Windows' default one.
        lumbi_microphone: String => |id| only(id, |id| id.len() <= 200 && id.bytes().all(|b| b.is_ascii_graphic() && b != b'"' && b != b'\\'));
        /// It may see the window in front without asking in each task. It is about who thinks: with another it is off again.
        lumbi_sees: bool = false;
        /// It does what it doesn't know with no question: never what matters (`lumbi::judge`). As the one before, it is about who thinks.
        lumbi_free: bool = false;
        /// Who hears what is said to it (`lumbi::live::known`): empty, whoever is best of what there is; whether it reads its answers
        /// aloud; and the makers the person let hear them, by their ids.
        lumbi_hears: String => |who| only(who, crate::lumbi::live::known);
        lumbi_aloud: bool = false;
        lumbi_lent: String => |ids| ids.split(' ').filter_map(Maker::of).map(|maker| maker.id).collect::<Vec<_>>().join(" ");
        /// A mark under an app for each of its windows (up to three), not one. A click on the app in
        /// front goes to its next window, not out of the way.
        window_marks: bool = true;
        /// An app's menu offers to end its task: the process is cut, with nothing asked of it.
        end_task: bool = true;
        /// The bar's parts can't be dragged to another place, nor the Start button. (Its apps can.)
        lock_bar: bool = false;
        /// A live picture can be dragged out of the previews: the window goes where it is dropped.
        drag_previews: bool = true;
        /// The Start menu's apps wear the look the bar's icons have.
        icons_in_start: bool = false;
        start_menu: StartMenu;
        /// Of our own Start menu, in our own looks. The mark is its tile's: with none, not read.
        start_icon: StartIcon;
        /// The picture's file (or a program, which has one), for the mark that is the user's own. Empty: none was chosen.
        start_image: String;
        /// What the mark is painted in; its own colours, else.
        start_tint: Tint = Tint::Own;
        start_place: StartPlace;
        /// How many sections each edge of the screen has for what is hooked there.
        hook_sections: u8 = 5 => |n| if hook::SECTIONS.contains(&n) { n } else { 5 };
        /// What is hooked at the edge that faces the bar's is on a bar too, from end to end, and windows stop at it. ([`Settings::far_bar_at`].)
        far_bar: bool = false;
        /// The parts that were taken off the bar, and where on the other edges of the screen they are. ([`Settings::hooked`] says which count.)
        hooks: Vec<Hook>;
        /// Of Windows' own Start too, whose button our looks have.
        start_side: StartSide;
        /// The Windows key opens it. Off, the key is Windows', and the tile or the pill still opens ours.
        start_key: bool = true;
        /// What it shows: the pins, the apps started most from it, the user's name, locking and leaving; and, only in
        /// the main pill's, the greeting with the day and the time.
        start_pins: bool = true;
        /// With the pins, those of Windows' own Start (`State::windows`).
        start_windows: bool = true;
        start_used: bool = false;
        start_user: bool = true;
        start_power: bool = true;
        start_greeting: bool = true;
        /// What it is made of, as the user arranged it with its pencil (`crate::blocks`). Empty: as it comes, by the switches above.
        start_blocks: Menu;
        /// The last arrangement that was the user's own work, to come back to from a ready-made one ([`Settings::arrange`]).
        start_own: Menu;
        /// Where the menu's search looks for files.
        search: Search as search;
        hours: Hours;
        clock_seconds: bool = false;
        clock_date: bool = false;
        /// The month comes out of the clock, by itself. Off, it is in the main pill's panel, which a click on the clock opens too.
        calendar_on_clock: bool as month = false;
        /// The clock goes at the end of the status pill, and its month under the quick settings. (Ours only: a flat bar is one already.)
        clock_in_status: bool = false;
        notifications: News;
        /// A folder of pictures named after apps, which are those apps' icons (`crate::own_icons`). Empty: none.
        icon_pack: String;
        /// A look that is as a system's was brings its icons (`crate::icon_packs::of_look`), in place of that pack while it is on.
        look_icons: bool = false;
        /// What is done to the bar's icons, all of them.
        icon_look: IconLook as icon_look;
        /// Where new versions come from, and whether they are put in place without asking.
        update_channel: Channel;
        /// The parts of the bar, from the left. Always all of them, once each.
        order: Order as order = Part::FIRST;
        /// How many of them are at each end of the bar, the rest being in its middle; none: as the look has them (`Settings::cuts`).
        order_cuts: Option<Cuts> as cuts = None;
        language: Language;
        /// Of `Look::Macos`: the Dock's icons grow under the pointer; and how much more than they are, at the most, in hundredths.
        dock_grows: bool = true;
        dock_growth: u8 as hundredths = 50 => |much| much.max(mac::LEAST);
        /// Never written down: these are the options of that strip of the look (`crate::mac::dress`), and not everybody's.
        strip: Option<Strip> as nowhere = None;
    }
}

/// What the file says, if it can be that; else nothing.
fn only(said: String, can: impl FnOnce(&str) -> bool) -> String {
    if can(&said) { said } else { String::new() }
}

impl Settings {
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

    /// Each as the file says it, and then what one has to do with another.
    pub(crate) fn from_table(t: &Table) -> Settings {
        let mut s = Settings::each(t);
        // (A file of before there were widgets: the load had a switch of its own.)
        if t.list("widgets").is_none() && t.flag("system_load") == Some(false) {
            s.widgets.clear();
        }
        // A tile that is said in both is wide; and where the file says nothing they are as at first, but for those it has in the other.
        if t.list("quick_wide").is_none() {
            s.quick_wide.retain(|tile| !s.quick_small.contains(tile));
        }
        s.quick_small.retain(|tile| !s.quick_wide.contains(tile));
        s.keys_follow();
        s.ai_names.retain(|(ai, _)| s.ai_providers.contains(ai));
        // (A file of before it was kept: what the menu is made of, if that is the user's.)
        if t.list("start_own").is_none() {
            s.start_own.clone_from(&s.start_blocks);
        }
        if s.start_own.ready().is_some() {
            s.start_own = Menu::default();
        }
        s
    }

    /// The pack of icons that goes with the look in use, where the user has that on.
    pub fn look_pack(&self) -> Option<&'static crate::icon_packs::Ready> {
        crate::icon_packs::of_look(self.look).filter(|_| self.look_icons)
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

    /// A tile the user no longer has leaves its keys: with it out of the panel nobody would find them.
    pub fn keys_follow(&mut self) {
        self.quick_keys.retain(|(tile, _)| self.quick_wide.contains(tile) || self.quick_small.contains(tile));
    }

    /// The keys Windows is to be asked for: those of the tiles in a section that shows. (The looks of Windows have the tiles without the
    /// sections, and no place for what only our own panel has: there those keys stay everybody's.)
    pub fn keys_live(&self) -> Vec<(Tile, Shortcut)> {
        let flat = self.look.flat();
        let there = |of: Section, all: &[Tile], tile: Tile| (flat || self.quick_sections.contains(&of)) && all.contains(&tile);
        let live = |tile: Tile| !(flat && tile.is_ours()) && (there(Section::Wide, &self.quick_wide, tile) || there(Section::Small, &self.quick_small, tile));
        self.quick_keys.iter().copied().filter(|(tile, _)| live(*tile)).collect()
    }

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

#[cfg(test)]
mod tests;
