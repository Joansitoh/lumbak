//! One monitor's bar, in the Islands look: the pill that says what is going on, a pill with the
//! apps, one with the tray's icons and the network, sound and battery, and one with the clock. It
//! says where things go and paints what changed; the compositor moves them. (In Windows 10's look it is
//! one flat bar, with these parts on it: `flat` is what `bar/flat.rs` has of it, and what it changes. In our look Base the
//! pills are on one glass, `base`: `bar/base.rs`.)
use crate::accent;
use lumbak_compose::{Accent, Context, Digits, Engine, Glass, Look, Painter, Plate, Result, Screen, Shape, Slide, Sound, Surface, Text, Thumb, Tint, arrive, arrive_still, fill, leave, logo, picture};
use lumbak_core::edge::Edge;
use lumbak_core::folders as folding;
use lumbak_core::pill::{self, Face};
use lumbak_core::settings::{Part, StartSide, Widget};
use lumbak_core::state::COMING;
use lumbak_core::timer;
use lumbak_core::wins::Marks;
use lumbak_platform::icons::Icon;
use lumbak_platform::status;
use lumbak_platform::wins::{self, Button};
use std::any::Any;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};
use windows::UI::Color;
use windows::Win32::Foundation::RECT;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::WindowsAndMessaging::SetTimer;

mod aero;
pub mod afloat;
mod arrange;
mod away;
mod base;
mod calls;
mod center;
mod carousel;
mod cover;
mod devices;
mod dock;
mod drawer;
mod far;
mod fit;
pub mod flat;
pub mod flyout;
mod folders;
mod home;
mod hint;
mod hooked;
mod hud;
pub mod joined;
mod load;
mod loud;
mod mac;
mod marks;
mod marks81;
mod menu;
mod music;
mod notice;
pub mod own_icons;
mod packs;
mod plans;
mod peek_controls;
mod pull;
mod quick;
mod resume;
mod rows;
pub mod reply;
#[cfg(test)]
mod post_marks;
#[cfg(test)]
pub(crate) mod seen;
mod sheet;
mod skin;
mod song;
pub(crate) mod sources;
mod stacks;
mod standing;
mod start;
mod starting;
mod stem;
mod tips;
pub mod titles;
mod widget;
pub mod words;
mod zones;
#[cfg(test)]
pub use fit::tests::Trial;
use skin::Kind;
pub use arrange::Dropped;
pub use dock::{COMES, GOES};
pub use drawer::{Moved, Sign, Stowed};
pub use folders::Pulled;
pub use mac::{pinned, pretend as pretend_dock, with_apps};
pub use home::{Home, Noted, Off, Spot, TODO, player};
pub use sources::{Among, Song};
pub use menu::{About, Act, Of};
pub use notice::Notice;
pub use peek_controls::{Control, Player};
pub use plans::{brand, reason, told};
pub use hint::{ENOUGH as HOOKS_ENOUGH, LEARNT as HOOKS_LEARNT};
pub use quick::{Quick, told as tile_told, REACHES, keys, themes, beam as note_beam, mail as mail_view, vault as vault_view};
pub use sheet::{Said, Sheet, edges, looks};
pub use sheet::latest::{self, Latest};
pub use sheet::moved::{self, Old, Scene};
pub use sheet::welcome::{Welcome, moves, pretend as welcome_pretend};
pub(crate) use widget::lumbi::mascot;
pub use widget::{go, talk};
pub use reply::label;
pub use start::{Ask, Pick, Start, Touch, asks as start_asks, file as start_file, keep as start_keeps, pretend as start_pretend, steps as start_steps, tell as start_tell, widens as start_widens};

/// What a pill can grow into: the pill its panel, the status pill the quick settings.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Panel {
    Home,
    Quick,
    /// The clock, the month (with that option, `calendar_on_clock`) and the notifications (`News::Clock`); or, in the status pill, them
    /// alone.
    Month,
    /// A widget's pill, what it has more to tell.
    Widget(Widget),
    /// Not a pill grown: a glass that comes out of its tile.
    Start,
    /// The same, out of the tray's arrow: the icons kept away.
    Drawer,
    /// The same, out of a folder among the apps: those it holds.
    Folder,
    /// Windows 10's own (`flyout.rs`), which come up in the corner.
    Volume,
    Calendar,
    Notes,
    /// And Windows 7's, over those signs: how the network is, and the battery.
    Network,
    Power,
}

/// The timer that tells the loop to drop what has left the bars ([`Bar::tidy`]); 0 with none.
pub static TIDY: AtomicUsize = AtomicUsize::new(0);

/// Something is leaving. One timer for all, pushed back by each: half a second after the last.
fn tidy_soon() {
    TIDY.store(unsafe { SetTimer(None, TIDY.load(Relaxed), 500, None) }, Relaxed);
}

pub const WHITE: Color = Color { A: 255, R: 255, G: 255, B: 255 };
const TINT: Color = Color { A: 120, R: 22, G: 26, B: 34 };

/// The picture of a face of the pill, from the pill's end to it, and from it to the words. px at 100 %.
const FACE: (f32, f32, f32) = (26.0, 9.0, 10.0);

// The look, in logical px.
/// How high the islands are. (A flat bar has its look's: `Bar::high` says which.)
const HEIGHT: f32 = 36.0;
/// What one app takes of the pill, and the icon in it.
const SLOT: f32 = 40.0;
const ICON: f32 = 22.0;
const PAD: f32 = 4.0;
const GAP: f32 = 8.0;
/// From the ends of a short pill (the load, the status, the clock) to what it says.
const ENDS: f32 = 14.0;
/// Between the pills and the edge of the screen when the bar is the taskbar.
pub const MARGIN: f32 = 6.0;
/// A window's card among the live pictures of an app: its title over its picture. And the space
/// around the cards, and from the panel to the pill.
const CARD: (f32, f32) = (230.0, 170.0);
const NAME: f32 = 32.0;
const AROUND: f32 = 8.0;
const ABOVE: f32 = 10.0;
/// What a tray icon takes of its pill, and the icon in it; and what a glyph takes, and its size.
const CELL: f32 = 26.0;
const SMALL: f32 = 16.0;
const SIGN: f32 = 24.0;
const GLYPH: f32 = 15.0;

/// An icon as it is asked for: of that app, so many px, and with the look the bar's have (`own_icons`) or as it is.
type Key = (String, u32, bool);

/// Every icon asked for so far. One that isn't here yet is read on a worker
/// thread (files, COM: a few ms each), which says so with `WM_ICONS`; until then, and if the app has
/// none, a letter stands in.
pub struct Icons {
    have: HashMap<Key, Option<Icon>>,
    wanted: Vec<Key>,
    /// Asked for and not here yet.
    asked: Vec<Key>,
    /// Those that came in place of another, the last time (`own_icons`).
    fresh: Vec<Key>,
    /// How many times they were asked for again: what was read before the last of them no longer counts.
    round: u32,
    from: Receiver<own_icons::Read>,
    to: Sender<own_icons::Read>,
}

impl Icons {
    pub fn new() -> Self {
        let (to, from) = channel();
        Icons { have: HashMap::new(), wanted: Vec::new(), asked: Vec::new(), fresh: Vec::new(), round: 0, from, to }
    }

    /// The app's icon as it is.
    pub fn get(&mut self, app: &str, px: u32) -> Option<&Icon> {
        self.ask(app, px, false)
    }

    /// The same, to be kept.
    fn copy(&mut self, app: &str, px: u32) -> Option<Icon> {
        self.get(app, px).map(|p| Icon { w: p.w, h: p.h, bgra: p.bgra.clone() })
    }

    /// And with the look the user gave the bar's: only for the bar's own apps and folders.
    pub fn dressed(&mut self, app: &str, px: u32) -> Option<&Icon> {
        if folding::is(app) { self.folder(app, px) } else { self.ask(app, px, true) }
    }

    fn ask(&mut self, app: &str, px: u32, dressed: bool) -> Option<&Icon> {
        // (What has no sender; and the place of what is being dragged in is empty.)
        if app.is_empty() || app == COMING {
            return None;
        }
        let key = (app.to_string(), px, dressed);
        if !self.have.contains_key(&key) {
            self.have.insert(key.clone(), None);
            self.wanted.push(key.clone());
            self.asked.push(key.clone());
        }
        self.have[&key].as_ref()
    }

    /// Whether that one, asked for, is still being read; or any that a folder's may be made of. (If not, and there is none,
    /// the app has none.)
    fn waits(&self, app: &str, px: u32, dressed: bool) -> bool {
        self.asked.iter().any(|a| (a.1, a.2) == (px, dressed) && (a.0 == folding::own(app) || folding::is(app) && folding::inside(app).any(|one| a.0 == one)))
    }

    /// Read what was asked for and isn't here, off this thread. `tell` runs there after each one.
    pub fn fetch(&mut self, tell: fn()) {
        if self.wanted.is_empty() {
            return;
        }
        let (wanted, round, to) = (std::mem::take(&mut self.wanted), self.round, self.to.clone());
        std::thread::spawn(move || {
            unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
            for key in wanted {
                let app = key.0.clone();
                let icon = own_icons::read(&key.0, key.1, key.2);
                if to.send(own_icons::Read { round, again: false, key, icon }).is_err() {
                    break;
                }
                tell();
                if !folding::is(&app) && !lumbak_core::mail::marks::is(&app) {
                    wins::name(&app, None); // known by the time a menu says it
                }
            }
        });
    }

    /// Take in what the worker read. True if any icon came or is another, or one is now known not to be.
    pub fn arrived(&mut self) -> bool {
        let mut any = false;
        self.fresh.clear();
        for own_icons::Read { again, key, icon, .. } in self.from.try_iter().filter(|r| r.round == self.round) {
            any |= !self.have.contains_key(&key);
            self.asked.retain(|a| *a != key);
            if !own_icons::same(self.have.get(&key).and_then(Option::as_ref), icon.as_ref()) {
                any = true;
                self.fresh.extend(again.then(|| key.clone()));
            }
            self.have.insert(key, icon);
        }
        any
    }
}

/// What the pointer is on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    Widget(Widget),
    /// The button in the load's panel: Task Manager.
    Tasks,
    /// The button in the AI's panel: asking the providers again.
    Again,
    /// The button in the peripherals' panel: Windows' settings of Bluetooth and devices.
    Bluetooth,
    /// Of the call going on or the one that comes in: a key, or whose it is.
    Talk(talk::Key),
    Lumbi(crate::lumbi::Button),
    /// In the AI's panel, the button to the next page of it, or to the one before.
    Page(bool),
    Pill,
    /// Something in the pill's panel.
    Home(Spot),
    /// Something in the status pill's panel, and how far across it (a slider's value), 0 to 1.
    Quick(Spot, f32),
    /// A window among the live pictures, by its place.
    Peek(usize),
    /// What has a menu at the left of the menu bar, in the look of macOS.
    Word(words::Word),
    /// The magnifier there.
    Seek,
    /// The Start menu's tile; and something in the menu, or nothing in particular.
    Start,
    Found(Option<Pick>),
    App(usize),
    /// An app of the open folder, by its place; its name, at its head; and the folder where there is nothing.
    Inside(usize),
    Head,
    Folder,
    /// A tray icon, by its place: those on the bar, then those in the drawer.
    Tray(usize),
    /// The arrow of the drawer; and the drawer where there is no icon.
    Arrow,
    Drawer,
    /// What has the drawer hold all the icons for a click to take one to the other group (true), or ends that; and an icon in it
    /// meanwhile, counted as the tray's.
    Choose(bool),
    Choice(usize),
    /// The network, the sound and the battery: one button, as in Windows.
    System,
    /// On a flat bar each of the three by itself, and Windows' notifications and the desktop.
    Sign(usize),
    Notes,
    Desktop,
    /// Beside Start in Windows Vista's, all the windows to go to one.
    Switch,
    /// There too, the arrow to the row of apps before the one that shows, or to the next (true).
    Turn(bool),
    /// In one of Windows 10's flyouts, where there is nothing.
    Flyout,
    Clock,
    /// Beside what is hooked at the edge that faces the bar's, what makes that a bar too.
    Far,
}

/// What is over the thing the pointer rests on: what it is in words (an app's name, the day over
/// the clock), or an app's windows as live pictures, each with its title. One glass for all: it
/// goes from one thing to the next, and what it holds changes in it.
struct Peek {
    on: Hit,
    /// None of them: the name alone.
    windows: Vec<isize>,
    /// What it says, with no windows.
    name: String,
    at: Shape,
    /// The card the pointer is on.
    hot: Option<usize>,
    /// The card whose volume the wheel moved from the app's icon: its controls show as if the pointer were on it, until it
    /// is on another.
    turned: Option<usize>,
    held: Held,
    glass: Glass,
    /// The window's title, by itself over its picture, in Windows Vista's look.
    said: Option<(Glass, Surface)>,
}

/// What a peek's glass holds, from the bottom: the light under the pointer's card, the words (the name, or
/// each card's title), the pictures, and what each card can be asked.
struct Held {
    light: Plate,
    words: Vec<Surface>,
    pictures: Vec<Thumb>,
    cards: Vec<peek_controls::Card>,
}

/// A window looked at whole: the monitor dimmed, and on that its live picture where the window is.
struct Gaze {
    of: isize,
    picture: Option<Thumb>,
    dim: Plate,
}

pub struct Bar {
    peek: Option<Peek>,
    gaze: Option<Gaze>,
    /// A live picture pulled out of the previews, in the air over this screen.
    flying: Option<pull::Flying>,
    menu: Option<menu::Menu>,
    start: Option<start::Open>,
    /// Windows 10's, in that look.
    ten: Option<start::Ten>,
    eight: Option<start::Eight>,
    pad: Option<start::Pad>,
    seven: Option<start::Seven>,
    pill: Glass,
    /// What the pill says is on one of these; the other holds what it said before, fading away.
    faces: [Surface; 2],
    said: Option<Face>,
    /// What the face for music has besides its words.
    music: music::Music,
    /// The line and the number of a volume that is being turned.
    loud: loud::Loud,
    /// The ring of the apps that open again, and the keys that ask for it.
    asked: resume::Asked,
    stale: bool,
    /// The accent its face was last painted with.
    tint: Color,
    /// What the pill grows into, and whether it has.
    home: home::Pieces,
    /// While the big player shows, it is in the place of `home`'s pieces.
    player: Option<Box<player::Player>>,
    /// It is free on the screen, and this bar has nothing else (`bar/afloat.rs`).
    afloat: Option<afloat::Afloat>,
    /// The clock's panel.
    dates: home::Pieces,
    /// Of the notification center of macOS, which of its cards there are is being chosen (center.rs).
    choosing: bool,
    /// What its cards with rings say, as their readers last told.
    gauges: center::Gauges,
    /// The status pill's panel.
    quick: quick::Pieces,
    open: Option<Panel>,
    /// What is typed in a notification's box, in the panel that is open.
    draft: Option<reply::Draft>,
    drafts: Vec<reply::Draft>,
    /// The notification that has just come, while it shows; and where the pointer is, which keeps it there.
    notice: Option<notice::Card>,
    pointer: Option<(f32, f32)>,
    /// What a click in the panel can land on, as it was painted.
    spots: Vec<(Shape, Spot)>,
    title: Text,
    pub dim: Text,
    pub big: Text,
    apps: Glass,
    status: Glass,
    clock: Glass,
    /// What the user adds to the bar, each at its place in `Widget`: its pill, and what is on it and in its panel.
    widgets: [widget::Shown; Widget::ALL.len()],
    talk: talk::Talk,
    lumbi: Option<widget::lumbi::Face>,
    news: widget::notes::Notes,
    /// What there is with the clock in the status pill (`bar/joined.rs`).
    joint: joined::Joint,
    /// What is hooked to another edge of the screen, and what is in the hand on its way there (`bar/hooked.rs`).
    hooks: hooked::Hooks,
    /// The button of the load's panel, while it is open.
    button: Option<widget::Button>,
    /// Which page the AI's panel is on, and how many it has.
    page: usize,
    pages: usize,
    /// Under the pointer, in the apps' pill. The other like it stays on Start's tile while its menu is open; then, whether
    /// the pointer is on the tile (`hold_start`).
    light: Surface,
    held: Surface,
    holds: Option<bool>,
    /// What the Start menu's tile shows is on the first of these; the other had its mark before.
    flags: [Surface; 2],
    /// The user's own picture for it, once read.
    start_own: Option<Icon>,
    /// How far along the apps' pill the tile was last sent (`seat_start`).
    seat: f32,
    /// When one last came through the other.
    signed: Option<std::time::Instant>,
    /// One per app, in their order.
    tiles: Vec<Surface>,
    /// What the tiles show: each app, and the marks under it (a pin that isn't open has none).
    shown: Vec<(String, Marks)>,
    /// Those marks, app by app (`mark`).
    marks: Vec<Vec<Plate>>,
    /// And what each app says on its button (`bar/calls.rs`).
    worn: Vec<calls::Worn>,
    /// Some tile was painted without its icon, which is still being read.
    waits: bool,
    folding: folders::Folding,
    /// The tray's icons, here and in the drawer; and after them the glyphs of `system`, one picture.
    tray: drawer::Tray,
    signs: Surface,
    system: String,
    pub glyph: Text,
    /// The options as last given (`set`): each part reads its own here.
    chosen: lumbak_core::settings::Settings,
    time: Surface,
    face: Text,
    pub letter: Text,
    hot: Option<usize>,
    /// The apps a click has started, until they show it.
    begun: Vec<starting::Begun>,
    /// The marks of the bar's two ends and its middle, while a pill is taken from one to another (`bar/zones.rs`).
    zones: Option<[zones::Zone; 3]>,
    /// What the pills are made of.
    pub look: Look,
    /// The window switcher is on this monitor ([`Bar::lend`]).
    lent: bool,
    /// And came out of this bar, which stays while it is there (`bar/dock.rs`).
    docked: bool,
    /// The pill the button went down on: it gives a little until the button comes up.
    pressed: Option<usize>,
    /// From the edge of the screen to the pills' foot, logical px.
    lift: f32,
    away: away::Away,
    /// What a bar at a side writes with, besides the rest (`bar/standing.rs`).
    pens: Option<standing::Pens>,
    /// All that a flat bar has more than this. (Its pill is never seen, nor painted.)
    flat: Option<flat::Flat>,
    /// Which of the two of macOS' look it is, and what that one has (`bar/mac.rs`).
    mac: Option<mac::Mac>,
    /// The one glass of our look Base.
    base: Option<base::Base>,
    /// The panels' glasses where they are not a pill grown, in the order of `flat::BOARDS`: made the first time each opens,
    /// and out of sight after.
    boards: [Option<Glass>; flat::BOARDS.len()],
    risen: stem::Risen,
    /// What the button went down on, if it can be dragged; and the pills' marks while one of them is.
    hand: Option<arrange::Hand>,
    starts: start::Held,
    grips: Vec<arrange::Grip>,
    /// What the row's parts give up for it to fit (`bar/fit.rs`).
    fit: fit::Given,
    /// What the pills are in, to go along with a row wider than the screen; none on a flat bar. How far along it was
    /// left; the app that was in front when it was last looked at; and whether the pills are masked at the edges.
    slide: Option<Rc<Slide>>,
    wish: f32,
    front: Option<String>,
    veiled: bool,
    /// While a widget's lines are told in a block of the Start menu: how wide that is (`in_block`).
    framed: Option<f32>,
    /// The pill's panel was asked for to see the day or the notifications: it opens without the user's blocks.
    pub plain: bool,
    /// It has the place back that the user's blocks had, and is to be told again; and they have arranged them otherwise, and
    /// nobody has written it down (`Bar::arranged`).
    untold: bool,
    /// The day a panel shows in the place of what is over its month.
    days: quick::Days,
    kept: bool,
    /// How the blocks of the Start menu were at each step since they were first arranged, to undo.
    steps: Vec<lumbak_core::blocks::Menu>,
    /// What is leaving (fading, shrinking), kept until it has gone.
    gone: Vec<Box<dyn Any>>,
    /// The character, on its way in from the welcome tour, and until when.
    guest: Option<(Instant, Box<dyn Any>)>,
    /// What is dragged from other programs is heard of (`crate::drops`), while its window is there.
    pub drops: Option<lumbak_platform::drops::Accepts>,
    /// Last: its windows go after what was drawn in them.
    pub screen: Screen,
}

/// What there is for each part of the bar, at its place in `Part`.
type Row = [Shape; Part::ALL.len()];

impl Bar {
    /// A bar of the look there is in `chosen`, for as long as it lives.
    pub fn new(engine: &Engine, painter: &Painter, sound: &Sound, screen: Screen, lift: f32, chosen: &lumbak_core::settings::Settings) -> Result<Self> {
        let scale = screen.scale;
        let px = move |v: f32| (v * scale).round();
        titles::forget(screen.input());
        let (skin, edge) = (skin::Skin::of(chosen.look), screen.edge);
        let (is_flat, is_base) = (skin.is_some(), chosen.look == lumbak_core::settings::Look::Base);
        let high = chosen.strip.map_or_else(|| standing::high(skin, is_base, edge.stands()), mac::high);
        // (What it has along the bar, and across it.)
        let sized = |along: f32, across: f32| {
            let (w, h) = edge.pair((along, across));
            Surface::new(painter, w as u32, h as u32)
        };
        // (Windows 10 writes with the typeface before Windows 11's.)
        let written = |size, weight, colour| if is_flat { Text::named(painter, "Segoe UI", size, weight, colour) } else { Text::new(painter, size, weight, colour) };
        let pens = if edge.stands() { Some(standing::Pens::new(written(px(standing::LITTLE), 400, WHITE)?)) } else { None };
        let face = written(px(13.0), 600, WHITE)?;
        let dim = written(px(12.5), 400, Color { A: 168, ..WHITE })?;
        let letter = written(px(14.0), 600, WHITE)?;
        let (w, h) = face.measure("00:00")?;
        let time = Surface::new(painter, w as u32 + 2, h as u32)?;
        let light = || -> Result<Surface> {
            let light = sized(px(if chosen.strip.is_some() { mac::SLOT } else { SLOT } - 4.0), px(high - 8.0))?;
            light.paint(|dc| fill(dc, Shape { x: 0.0, y: 0.0, w: light.size().0 as f32, h: light.size().1 as f32, r: px(16.0) }, Color { A: 30, ..WHITE }))?;
            light.visual().SetOpacity(0.0)?;
            Ok(light)
        };
        let (light, held) = (light()?, light()?);
        let flags = [Surface::new(painter, 1, 1)?, Surface::new(painter, 1, 1)?];

        let nowhere = Shape { x: 0.0, y: 0.0, w: 1.0, h: 1.0, r: 0.0 };
        // On one bar only the ground is glass: these are boxes on it.
        let glass = |screen: &Screen, at| if is_flat || is_base { Glass::bare(engine, screen, at) } else { Glass::new(engine, screen, at, if chosen.strip.is_some() { mac::CLEAR } else { TINT }) };
        let none = || glass(&screen, nowhere);
        let (pill, apps, status, clock) = (none()?, none()?, none()?, none()?);
        let flat = skin.map(|skin| flat::Flat::new(engine, painter, &screen, skin)).transpose()?;
        let base = if is_base { Some(base::Base::new(engine, painter, &screen, chosen.strip.is_none())?) } else { None };
        let lift = if is_flat || is_base { lift - MARGIN } else { lift };
        let shown = || widget::Shown::new(painter, scale, none()?);
        let widgets = [shown()?, shown()?, shown()?, shown()?, shown()?, shown()?];
        let news = widget::notes::Notes::new(painter, scale, edge.pair((1.0, px(high))))?;
        let faces = [sized(1.0, px(high))?, sized(1.0, px(high))?];
        let (signs, glyph) = (sized(1.0, px(high))?, if is_flat { Text::named(painter, flat::ICONS, px(GLYPH), 400, WHITE)? } else { Text::glyphs(painter, px(GLYPH), WHITE)? });
        let tray = match &flat {
            // (At a side it has two of them beside each other.)
            Some(f) => drawer::Tray::new(painter, (&f.arrow, f.skin.arrow.0), (f.skin.sizes.cell, high), if edge.stands() { 2 } else { 1 }, scale, edge)?,
            None => drawer::Tray::new(painter, (&glyph.tinted(Color { A: 200, ..WHITE }), if chosen.strip.is_some() { drawer::UNFOLD } else { drawer::ARROW }), (if chosen.strip.is_some() { mac::CELL } else { CELL }, high), 1, scale, edge)?,
        };
        let slide = if is_flat { None } else { Some(Rc::new(Slide::new(painter, &screen)?)) };
        let (home, dates, quick) = (home::Pieces::new(painter, scale)?, home::Pieces::new(painter, scale)?, quick::Pieces::new(painter, scale, is_flat)?);
        let music = music::Music::new(painter, sound, scale, chosen.strip == Some(lumbak_core::mac::Strip::Menu))?;
        let loud = loud::Loud::new(painter, &face, scale, px(high), edge, accent::LIVE)?;
        let asked = resume::Asked::new(painter, scale, px(high))?;
        let (title, big) = (written(px(19.0), 600, WHITE)?, written(px(30.0), 600, WHITE)?);
        let mac = chosen.strip.map(|strip| mac::Mac::new(painter, strip, scale, edge)).transpose()?;
        let mut bar = Bar { mac, chosen: Default::default(), zones: None, peek: None, gaze: None, flying: None, menu: None, start: None, ten: None, eight: None, pad: None, seven: None, drops: None, screen, pill, faces, said: None, music, loud, asked, stale: false, tint: accent::now(), home, dates, choosing: false, gauges: Default::default(), quick, open: None, draft: None, drafts: Vec::new(), notice: None, pointer: None, spots: Vec::new(), title, dim, big, apps, status, clock, widgets, button: None, page: 0, pages: 1, light, held, holds: None, flags, start_own: None, seat: px(PAD), signed: None, tiles: Vec::new(), shown: Vec::new(), marks: Vec::new(), worn: Vec::new(), waits: false, folding: Default::default(), signs, tray, system: String::new(), glyph, time, face, letter, hot: None, begun: Vec::new(), look: Look::Glass, lent: false, docked: false, pressed: None, lift, player: None, afloat: None, away: away::Away::default(), pens, flat, base, boards: Default::default(), risen: Default::default(), hand: None, starts: Default::default(), grips: Vec::new(), fit: Default::default(), slide, wish: 0.0, front: None, veiled: false, framed: None, plain: false, untold: false, days: Default::default(), kept: false, steps: Vec::new(), talk: Default::default(), lumbi: None, news, joint: joined::Joint::new(painter)?, hooks: Default::default(), gone: Vec::new(), guest: None };
        // Made where they belong but under the edge of the screen: they come up from there.
        let below = |at: Shape| bar.screen.turn(Shape { y: bar.screen.deep() + px(8.0), ..bar.screen.lay(at) });
        // (A widget with nothing to tell yet waits there already; on a flat bar, in its place.)
        let row = bar.shapes();
        let [_, pill, apps, status, clock, ..] = row.map(below);
        for (widget, _) in Widget::ALL {
            let at = row[widget.part() as usize];
            bar.widgets[widget as usize].glass = glass(&bar.screen, if is_flat { below(at) } else { at })?;
        }
        bar.pill = glass(&bar.screen, pill)?;
        for face in &bar.faces {
            face.visual().SetOpacity(0.0)?;
            bar.pill.hold(face.visual())?;
            bar.news.lean.rests(&bar.pill, face.visual())?;
        }
        bar.music.on(&bar.pill, px(high))?;
        bar.loud.on(&bar.pill, px(high))?;
        bar.asked.on(&bar.pill, px(high), px(resume::RING))?;
        bar.apps = glass(&bar.screen, apps)?;
        bar.status = glass(&bar.screen, status)?;
        bar.clock = glass(&bar.screen, clock)?;
        bar.tray.on(&bar.status, &bar.signs, px(high))?;
        bar.joint.on(&bar.tray)?;
        if let Some(slide) = &bar.slide {
            bar.glasses().into_iter().try_for_each(|glass| glass.ride(slide))?;
        }
        // (The panels that are glasses of their own are made when they open.)
        if !bar.apart() {
            Widget::ALL.into_iter().try_for_each(|(w, _)| bar.stand_of(w).on(&bar.widgets[w as usize].glass))?;
            bar.home.stand.on(&bar.pill)?;
            bar.quick.stand.on(&bar.status)?;
            bar.dates.stand.on(&bar.clock)?;
        }
        // (And a flat bar's lights are plates.)
        if !is_flat {
            let start = edge.pair((px(bar.pad()), 0.0));
            let light = edge.pair((px(bar.pad() + 2.0), px(4.0)));
            bar.light.place(light.0, light.1)?;
            bar.apps.hold(bar.light.visual())?;
            bar.apps.hold(bar.held.visual())?;
            for flag in &bar.flags {
                flag.visual().SetOpacity(0.0)?;
                flag.place(start.0, start.1)?;
                bar.apps.hold(flag.visual())?;
            }
            // (As the options the bar has until it is told the user's: `set` goes from there.)
            bar.swells()?;
            bar.paint_flag()?;
            bar.mark_menu()?;
            bar.flags[0].visual().SetOpacity(if bar.start_in_pill() { 0.0 } else { 1.0 })?;
        }
        // (It stays on the row while its pill grows into its panel. A flat bar's goes where `tell_flat` says.)
        if is_flat {
            bar.clock.hold(bar.time.visual())?;
        } else {
            bar.news.day.visual().Children()?.InsertAtTop(bar.time.visual())?;
            bar.news.day.on(&bar.clock, px(high))?;
        }
        Ok(bar)
    }

    fn px(&self, v: f32) -> f32 {
        (v * self.screen.scale).round()
    }

    /// Keep `thing`, which is leaving (tell it to fade first), until it has gone; then it is dropped.
    /// Nothing leaves in a cut, and nothing that left stays in memory.
    pub fn bin(&mut self, thing: impl Any) {
        self.gone.push(Box::new(thing));
        tidy_soon();
    }

    /// Drop what has gone. The loop calls it when `TIDY` fires.
    pub fn tidy(&mut self) {
        self.gone.clear();
        self.tidy_card();
        self.mac.iter_mut().for_each(|mac| mac.hud.tidy());
        self.quick.vault.tidies();
        self.still();
        self.tidy_risen();
        self.unveil();
        self.withdraw();
        if self.guest.as_ref().is_some_and(|guest| guest.0 > Instant::now()) {
            tidy_soon();
        } else {
            self.guest = None;
        }
    }

    /// Keep `thing` for that long, whatever else leaves meanwhile: `bin` is only for what goes at once.
    fn welcome(&mut self, thing: impl Any, stays: Duration) {
        self.guest = Some((Instant::now() + stays, Box::new(thing)));
        tidy_soon();
    }

    /// Where on the screen somebody who comes from outside lands: the main pill, or the end of the bar that Start is at.
    fn landing(&self) -> Shape {
        let [_, pill, apps, ..] = self.shapes();
        let side = apps.w.min(apps.h);
        if pill.w.min(pill.h) > 0.0 {
            return pill;
        }
        let (x, y) = self.pair((if self.start_end() == StartSide::End { self.run(apps).1 - side } else { 0.0 }, 0.0));
        Shape { x: apps.x + x, y: apps.y + y, w: side, h: side, ..apps }
    }

    /// How wide the tray's icons and the glyphs are together, with what a flat bar has between them. (All that is "wide" of a
    /// bar is along it.)
    fn signs_width(&self) -> f32 {
        self.px(self.cell()) * self.tray.wide().div_ceil(self.abreast()) as f32 + self.system_width() + self.between()
    }

    fn system_width(&self) -> f32 {
        self.px(self.sign_wide()) * self.system.chars().count().div_ceil(self.abreast()) as f32
    }

    /// Where the pills belong now, each at its place in `Part` whatever their order on the screen (`order`).
    fn shapes(&self) -> Row {
        let row = self.in_row();
        if self.unrowed() {
            let mut row = row;
            row[Part::Pill as usize] = self.lone(&row).unwrap_or(row[Part::Pill as usize]);
            return row;
        }
        self.beside_row(row)
    }

    /// The same, before a panel leaves its row for the side of a bar that stands.
    fn in_row(&self) -> Row {
        let (row, most) = self.laid();
        let (x, y) = self.pair((self.along(&row, most), 0.0));
        row.map(|s| Shape { x: s.x - x, y: s.y - y, ..s })
    }

    /// The same with the row at its start, and how far along it can go: nothing, if the screen has room for all of it.
    /// One row, centred as a whole: when one changes width, its neighbours give way.
    /// Out of the way, as many px under the edge. All of it is worked out for the bottom edge, and turned to the bar's
    /// own at the end (`lumbak_core::edge`): "wide" is along the bar, and "high" from its edge into the screen.
    fn laid(&self) -> (Row, f32) {
        if self.floats() {
            let mut row = [Shape { x: 0.0, y: self.screen.deep() + self.px(8.0), w: 0.0, h: 0.0, r: 0.0 }; Part::ALL.len()];
            row[self.free_part() as usize] = self.at();
            return (row, 0.0);
        }
        if let Some(row) = self.tab_row() {
            return (row, 0.0);
        }
        if let Some(flat) = &self.flat {
            return (self.flat_shapes(flat), 0.0);
        }
        let (width, height) = (self.screen.long(), self.screen.deep());
        let (h, foot, gap) = (self.px(self.high()), height - self.px(self.lift) + self.sunk(), self.gap());
        let sizes = self.part_sizes();
        // (What a call's time takes, out of an end of its pill, moves only those on that side of it.)
        let (before, more) = self.time_out().unwrap_or((true, 0.0));
        let mut widths = sizes.map(|s| s.0);
        widths[Part::Talk as usize] -= more;
        let gaps = widths.iter().filter(|w| **w > 0.0).count() as f32 - 1.0;
        let (total, air) = (widths.iter().sum::<f32>() + gaps * gap, self.air());
        let most = (total + 2.0 * air - width).max(0.0).ceil();
        let mut row = widths.map(|w| Shape { x: 0.0, y: foot - h, w, h, r: self.round_part(h) });
        let order = self.order();
        let in_order = order.map(|part| widths[part as usize]);
        let mut places = lumbak_core::order::places(in_order, self.cuts(), width, gap, air);
        if let Some(held) = order.iter().position(|part| *part == Part::Talk).filter(|_| more > 0.0) {
            places = lumbak_core::order::stretch(places, in_order, held, more, before, gap);
            row[Part::Talk as usize].w += more;
        }
        for (part, x) in order.into_iter().zip(places) {
            row[part as usize].x = x;
        }
        for (at, (w, tall)) in row.iter_mut().zip(sizes) {
            *at = match w {
                0.0 => Shape { y: height + self.px(8.0), w: h, ..*at },
                _ => Shape { y: foot - tall, h: tall, r: if tall > h { self.corner(self.px(28.0)) } else { self.round_part(h) }, ..*at },
            };
        }
        if self.joined() {
            row[Part::Clock as usize] = self.clock_in(row[Part::Status as usize], Shape { x: 0.0, y: foot - h, w: h, h, r: self.corner(h / 2.0) });
        }
        (row.map(|s| self.screen.turn(s)), most)
    }

    /// How big each part is, shut or open, along the bar and off its edge. (Of no width: it isn't in the row.)
    fn part_sizes(&self) -> [(f32, f32); Part::ALL.len()] {
        let h = self.px(self.high());
        let apps_w = self.apps_long(self.step());
        // (A tray icon and a glyph have some air of their own in their cells.)
        let status_w = self.status_long();
        // Open, the pill is its panel: the same glass, its foot where it was. (At a side it leaves its row: `beside_row`. On one bar it
        // stays as it is, and so it does with the Start menu in the middle.)
        let open = self.open.filter(|panel| !self.stands() && !self.own_glass(*panel));
        let (pill_w, pill_h) = if open == Some(Panel::Home) { self.home_size() } else if self.unrowed() { (0.0, h) } else if let Some(card) = self.notice_size().filter(|_| !self.stands() && !self.apart()) { card } else { (self.pill_long(), h) };
        let (status_w, status_h) = match open {
            Some(Panel::Quick) => self.quick_size(),
            Some(Panel::Month) if self.joined() => self.dates_size(),
            _ => (status_w, h),
        };
        // (In the status pill it takes no place of its own: it is at the end of that one.)
        let clock = if self.joined() { (0.0, h) } else if open == Some(Panel::Month) { self.dates_size() } else { (self.clock_long(), h) };
        // With nothing to tell yet, a widget's pill takes no place: it waits under the edge of the screen.
        let [load, ai, devices, talk, notes, lumbi] = Widget::ALL.map(|(widget, _)| self.widget_size(widget));
        let mut sizes = [load, (pill_w, pill_h), (apps_w, h), (status_w, status_h), clock, ai, devices, talk, notes, lumbi];
        for (part, _) in Part::ALL.into_iter().filter(|(part, _)| self.is_gone(*part)) {
            sizes[part as usize] = (0.0, h);
        }
        sizes
    }

    /// From the ends of the screen to the first pill and the last.
    // (One bar goes to the very ends of its edge, and so do the parts there: the corners of the screen are theirs.)
    fn air(&self) -> f32 {
        match self.mac_strip() {
            Some(_) => self.px(mac::AIR),
            None if self.base.is_some() => 0.0,
            None => self.px(GAP),
        }
    }

    /// So many px towards what a panel stands on: its foot, or its top in one that hangs.
    fn edgeward(&self, by: f32) -> f32 {
        if self.screen.hangs() { -by } else { by }
    }

    /// The top of the pills' row in a pill that may be open: its foot, or its top in a bar at the top. (Its left, in one
    /// that stands.)
    fn row_in(&self, pill: Shape) -> f32 {
        match self.screen.edge {
            Edge::Bottom => pill.y + pill.h - self.px(self.high()),
            Edge::Top => pill.y,
            Edge::Left | Edge::Right => pill.x,
        }
    }

    /// Whether that point of the screen's window is as deep as the pills' row, or between it and the edge: of an open
    /// panel, where its pill was.
    pub fn on_row(&self, at: (f32, f32)) -> bool {
        if let Some(on) = self.on_tab(at) {
            return on;
        }
        self.screen.point(at).1 >= self.screen.deep() - self.px(self.lift) + self.sunk() - self.px(self.high())
    }

    /// The pills are made of this from now on: the blur, or the liquid look.
    pub fn look(&mut self, look: Look) -> Result<()> {
        if self.flat() {
            return Ok(());
        }
        self.look = look;
        if let Some(menu) = &self.menu {
            menu.look(&self.screen, look)?;
        }
        if let Some(start) = &self.start {
            start.look(&self.screen, look)?;
        }
        if self.holds_part(Part::Status) {
            self.tray.look(&self.screen, look)?;
        }
        if self.is_tab() && self.base.is_none() {
            return self.tab_looks();
        }
        // (Its pills, or its one bar and the panels it has had.)
        let own = match &self.base {
            Some(b) => std::iter::once(&b.ground).chain(self.boards.iter().flatten()).collect(),
            None => self.glasses().to_vec(),
        };
        self.look_risen()?;
        own.into_iter().chain(self.peek.as_ref().map(|p| &p.glass)).try_for_each(|glass| glass.look(&self.screen, look))
    }

    /// The options are these now: at the bar's start and after every change in the settings. Each part
    /// that follows one does here what the change asks of it.
    pub fn set(&mut self, chosen: &lumbak_core::settings::Settings) -> Result<()> {
        let own = self.own_options(chosen).or_else(|| self.mac_strip().map(|strip| lumbak_core::mac::dress(chosen, strip)));
        let chosen = own.as_ref().unwrap_or(chosen);
        let (first, tile) = (self.first(), !self.start_in_pill());
        let was = std::mem::replace(&mut self.chosen, chosen.clone());
        if (was.pill_waves, was.pill_artist) != (chosen.pill_waves, chosen.pill_artist) {
            self.track_set()?;
        }
        if (was.order, was.cuts()) != (chosen.order, chosen.cuts()) {
            self.ordered()?;
        }
        if was.clock_in_status != chosen.clock_in_status {
            self.join()?;
        }
        if self.open == Some(Panel::Month) && self.flyout_of(self.opens_month()) != Some(Panel::Month) {
            self.open(None)?; // (what it had is in another panel now)
        }
        if was.corners != chosen.corners || was.overflow != chosen.overflow || was.hooks != chosen.hooks {
            self.lay()?;
        }
        if (was.start_icon, was.start_tint) != (chosen.start_icon, chosen.start_tint) {
            self.start_sign(tile)?;
        }
        self.start_set(first, tile)
    }

    pub fn chosen(&self) -> &lumbak_core::settings::Settings {
        &self.chosen
    }

    /// A corner that is `whole` px when the pills are whole pills, as round as the options say.
    fn corner(&self, whole: f32) -> f32 {
        (whole * self.chosen.corners as f32 / 20.0).round()
    }

    pub fn opened(&self) -> Option<Panel> {
        self.open
    }

    /// For the log, as something fails: how the bar is, what is open and what kind of thing the pointer is on. (Places and numbers:
    /// never what any of it says.)
    pub fn doing(&self) -> String {
        let on = self.pointer.and_then(|(x, y)| self.hit(x, y));
        format!("{:?} {:?}, open {:?}, pointer on {on:?}", self.chosen.look, self.screen.edge, self.open)
    }

    /// A pill becomes its panel, or goes back: one piece of glass. What it held leaves fast and
    /// what it holds now comes in softly, while its neighbours give way. One panel at a time.
    /// (Paint it first: `head`, `quick`.)
    pub fn open(&mut self, to: Option<Panel>) -> Result<()> {
        tidy_soon();
        self.menu_away()?;
        self.hand_back()?;
        if to.is_some() {
            self.offer_away()?;
            self.notice_away()?;
        }
        if to == Some(Panel::Quick) {
            self.vault_comes();
        }
        if self.open != to {
            if matches!(self.peek, Some(Peek { on: Hit::Quick(..), .. })) {
                self.peek_away()?;
            }
            self.draft = None;
            self.drafts.clear();
            if let Some(panel) = to {
                self.comes_from(panel)?;
            }
        }
        // (From one panel of the status pill to the other, what the pill shows stays out of sight.)
        let swaps = self.under_panel() && matches!(to, Some(Panel::Quick | Panel::Month));
        for (panel, small, big) in [(Panel::Home, &[self.faces[0].visual()][..], self.home.stand.visual()), (Panel::Quick, &self.status_ends()[..], self.quick.stand.visual()), (Panel::Month, &(if self.joined() { self.status_ends() } else { self.day_ends() })[..], self.dates.stand.visual())] {
            let (was, is) = (self.open == Some(panel), to == Some(panel));
            if was != is {
                // (On one bar what the panel came out of stays as it was, and so does the pill whose menu is in the middle.)
                let small = if self.apart() || swaps || panel == Panel::Home && self.has_risen() { &[][..] } else { small };
                let (leaves, arrives) = if is { (small, &[big][..]) } else { (&[big][..], small) };
                leaves.iter().try_for_each(|v| leave(v))?;
                // (Of glasses, it is as big as it is from the first moment.)
                let whole = is && self.cornered(panel);
                arrives.iter().try_for_each(|v| if whole { arrive_still(v) } else { arrive(v) })?;
            }
        }
        self.turn_widgets(to)?;
        self.turn_boards(to)?;
        self.ground_shows(to == Some(Panel::Quick))?;
        self.hold_start(to == Some(Panel::Start))?;
        // And the Start menu into its tile, or with the pill's panel.
        if let Some(start) = self.start.take_if(|start| to != Some(start.panel())) {
            start.leave(self.dock_from(start.at), self.flat())?;
            self.bin(start);
        }
        self.ten_away(to)?;
        self.eight_away(to)?;
        self.pad_away(to)?;
        self.seven_away(to)?;
        // (With the card of the folder that was open.)
        if !self.starting() {
            self.card_leaves();
        }
        if to != Some(Panel::Drawer) {
            self.drawer_away()?;
        }
        if to != Some(Panel::Folder) {
            self.folder_away()?;
        }
        if to != Some(Panel::Quick) {
            self.quick.let_all_go()?;
        }
        if to != Some(Panel::Home) {
            self.home.still()?;
            (self.plain, self.untold) = (false, false);
            self.ungrow();
        }
        self.open = to;
        if to.is_some() {
            self.point_dock(None)?;
            self.screen.keep_over();
        }
        self.lay()?;
        self.stage()
    }

    /// What takes the pointer, with the pills there.
    fn take_pointer(&self, row: &Row) {
        let [load, pill, apps, status, clock, ai, devices, talk, notes, lumbi] = *row;
        let [line, ground] = self.edge(row);
        let reach = |s: Shape| RECT { left: s.x as i32, top: s.y as i32, right: (s.x + s.w) as i32, bottom: (s.y + s.h) as i32 };
        let peek = self.peek.as_ref().filter(|p| !p.windows.is_empty()).map_or(pill, |p| p.at);
        let menu = self.menu.as_ref().map_or(pill, |m| m.at);
        let start = self.start_at().unwrap_or(pill);
        let drawer = self.tray.at().or(self.folder_at()).unwrap_or(pill); // (one panel at a time)
        // (With the switcher on it, or a pill that can leave the bar in the hand, all of the monitor takes the pointer, for the switcher.)
        let whole = Shape { x: 0.0, y: 0.0, w: self.screen.size().0, h: self.screen.size().1, r: 0.0 };
        let line = if self.lent || self.gripped() { reach(whole) } else { line };
        let flat = if self.apart() { self.flat_reach() } else { [pill; 3] };
        self.screen.reach(&[reach(flat[0]), reach(flat[1]), reach(flat[2]), reach(load), reach(ai), reach(devices), reach(talk), reach(notes), reach(lumbi), reach(pill), reach(if self.is_dock() { self.dock_box(self.above()) } else { apps }), reach(status), reach(clock), reach(self.hole().unwrap_or(pill)), reach(peek), reach(menu), reach(start), reach(drawer), reach(self.offer_reach().unwrap_or(pill)), line, ground]);
    }

    /// Send the pills where they belong, and take the pointer there.
    pub fn lay(&mut self) -> Result<()> {
        if self.floats() {
            return self.lay_afloat();
        }
        if self.open == Some(Panel::Home) {
            self.settle_home()?;
        }
        self.turn_off()?;
        self.lay_rows()?;
        let was = self.fit;
        let words = self.refit()?;
        self.seat_start(true)?;
        self.go_along()?;
        let row = self.shapes();
        self.take_pointer(&row);
        // Pressed, a pill (not a panel) gives a little around its middle, and swings back when let
        // go. What takes the pointer stays where it was. (On one bar it is the light under it that tells.)
        let risen = |i: usize, s: Shape| {
            if self.pair((s.w, s.h)).1 > self.px(self.high()) || self.pressed != Some(i) || self.apart() || self.is_dock() {
                return s;
            }
            let give = ((s.w * 0.0225).round(), (s.h * 0.0225).round());
            if self.is_tab() {
                // (Its foot stays on the edge.)
                let (s, give) = (self.screen.lay(s), self.pair(give));
                return self.screen.turn(Shape { x: s.x + give.0, y: s.y + give.1, w: s.w - 2.0 * give.0, h: s.h - give.1, ..s });
            }
            Shape { x: s.x + give.0, y: s.y + give.1, w: s.w - 2.0 * give.0, h: s.h - 2.0 * give.1, r: s.r - self.pair(give).1 }
        };
        self.glasses().into_iter().zip(row).enumerate().try_for_each(|(i, (glass, place))| match self.rides(i, place) {
            _ if self.is_off(i) => Ok(()), // (its tab has it, and where it waits: `gives`)
            _ if !self.holds_part(Part::ALL[i].0) && self.is_tab() => Ok(()),
            // (Not by a spring that is over at once: one so short had the compositor draw nothing of the bar any more.)
            _ if self.joint.cuts => glass.be(self.lifted(i, place).unwrap_or(place)),
            // (As one with the pill it is in, or beside.)
            Some((place, swing)) => glass.go_as(place, swing),
            None => glass.go(self.lifted(i, place).unwrap_or_else(|| risen(i, place))),
        })?;
        self.lay_tab()?;
        self.flow()?;
        self.lay_flat()?;
        self.lay_base()?;
        if let Some(panel) = self.board().filter(|_| self.apart()) {
            self.glass_of(panel).go(self.panel_at(panel))?;
        }
        self.lay_risen()?;
        self.lay_notice()?;
        self.lay_hud()?;
        if self.fit != was {
            self.give(was)?;
        }
        if words {
            self.stage()?;
        }
        self.tray.follow(&self.status, self.before_tray() - self.status_long() / 2.0, (self.signs_width(), self.px(self.cell()) * self.tray.before() as f32), self.system_width())?;
        self.part_line()?;
        if self.has_here(Part::Status) {
            crate::signs::placed(self.screen.input(), || self.tray_places());
        }
        Ok(())
    }

    /// What has something over it (an app, or anything else that says what it is), and the windows
    /// shown as live pictures there (none: words alone).
    pub fn peeked(&self) -> Option<(Hit, &[isize])> {
        self.peek.as_ref().map(|p| (p.on, &p.windows[..]))
    }

    /// The middle of what the pointer can rest on, along the bar.
    fn middle(&self, on: Hit) -> f32 {
        if let Some(at) = self.span(on) {
            return at.x + at.w / 2.0;
        }
        let row @ [_, pill, apps, status, clock, ..] = self.shapes();
        let (tray, apps) = (self.run(status).0 + self.before_tray(), self.run(apps).0);
        let half = |s: Shape| {
            let (from, long) = self.run(s);
            from + long / 2.0
        };
        match on {
            Hit::App(n) => apps + self.tile_at(n) + self.px(self.slot()) / 2.0,
            Hit::Inside(n) => half(self.folder_cell(n).unwrap_or(row[2])),
            Hit::Start => half(self.start_tile()),
            Hit::Tray(n) => half(self.tray_cell(n)),
            Hit::Arrow => tray + self.px(self.cell()) * (self.tray.before() as f32 + 0.5),
            // (Of those before the magnifier, where there is one.)
            Hit::System => tray + self.signs_width() - self.system_width() / 2.0 - self.seek_box().map_or(0.0, |at| at.w),
            Hit::Seek => half(self.seek_box().unwrap_or(status)),
            Hit::Clock => half(clock),
            Hit::Notes => {
                let (from, long) = self.day_pile();
                from + long / 2.0
            }
            Hit::Widget(widget) => half(row[widget.part() as usize]),
            Hit::Tasks | Hit::Again | Hit::Bluetooth => self.head_button().map_or(0.0, |(_, b)| half(b)),
            Hit::Talk(key) => self.talk_foot(key).map_or(0.0, |at| self.pair(at).0),
            Hit::Home(Spot::Own) => self.own_place().map_or(0.0, half),
            Hit::Home(spot) => half(self.block_spot(spot).or_else(|| self.home_spot(spot)).unwrap_or(pill)),
            Hit::Quick(..) | Hit::Found(_) | Hit::Choose(_) => half(self.sign_at(on).unwrap_or(pill)),
            Hit::Choice(_) => half(self.drawer_box(on).unwrap_or(status)),
            Hit::Lumbi(key) => half(self.lumbi_key(key).unwrap_or(pill)),
            _ => half(pill),
        }
    }

    /// The windows whose previews are out have settled: their pictures are made again ([`Thumb::again`]). (One Windows no longer has a
    /// picture of keeps the one it had.)
    pub fn peek_again(&self) {
        self.peek.iter().flat_map(|p| &p.held.pictures).for_each(|p| _ = p.again());
    }

    /// Over `on` (what the pointer rests on, and what it is called): the `windows` of an app as
    /// live pictures, each with its title, or with none the words alone. Nothing: what is there
    /// goes back where it came from. From one thing to the next, and from the name to the
    /// pictures, the same glass goes there while what it held fades and what it holds now comes in.
    pub fn peek(&mut self, engine: &Engine, painter: &Painter, on: Option<(Hit, &str)>, windows: &[(isize, &str)]) -> Result<()> {
        // (With a button for each window: what it says whole, and only one's picture.)
        let whole = on.and_then(|on| self.whole_title(on.0));
        let (on, windows) = (on.map(|on| (on.0, whole.as_deref().unwrap_or(on.1))), if whole.is_some() && windows.len() > 1 { &[] } else { windows });
        if let (Some(_), Some(on), Some(p)) = (&whole, on, &self.peek)
            && windows.is_empty() && p.windows.is_empty() && (p.on, &p.name[..]) == on
        {
            return Ok(());
        }
        // (Where a name and the pictures are not of the same stuff, one goes and the other comes.)
        let (skin, kind) = (self.skin(), if windows.is_empty() { Kind::Name } else { Kind::Note });
        if skin.is_some_and(|s| s.aero()) && self.peek.as_ref().is_some_and(|p| p.windows.is_empty() != windows.is_empty()) {
            self.peek_away()?;
        }
        let Some((on, name)) = on else {
            self.peek_away()?;
            return self.lay();
        };
        let mut before = self.peek.take();
        if let Some((glass, word)) = before.as_mut().and_then(|p| p.said.take()) {
            glass.fade(0.0)?;
            self.bin((glass, word));
        }
        let ((card, around), title) = (self.cards(), self.px(skin.map_or(NAME, |s| s.title)));
        // (On a flat bar a name and the previews may be of another colour each, and so what is written on them.)
        let word = self.flat.as_ref().map(|f| f.word.tinted(self.ink(kind)));
        let (face, dim) = word.as_ref().map_or((&self.face, &self.dim), |word| (word, word));
        let said = face.measure(name)?;
        // Four cards to a row at most. The name: a pill as wide as it is long, within reason; one of several lines
        // (a tray icon's may be) as high as they are, and less round.
        let round = |bar: &Bar, whole: f32| if bar.flat() { bar.curve(kind) } else { bar.corner(bar.px(whole)) };
        let (w, h, r) = match windows.len() {
            0 => (said.0.min(self.px(280.0)) + self.px(22.0), if name.contains('\n') { said.1 + self.px(10.0) } else { self.px(skin.map_or(26.0, |s| s.name)) }, round(self, 13.0)),
            n => (2.0 * around + card.0 * n.min(4) as f32, 2.0 * around + card.1 * n.div_ceil(4) as f32, round(self, 24.0)),
        };
        let at = self.peek_at(on, (w, h, r));
        let place = |i: usize| self.card_place(i);
        let mut words = Vec::new();
        if windows.is_empty() {
            let word = Surface::new(painter, w as u32, h as u32)?;
            word.paint(|dc| face.draw(dc, name, self.px(11.0), ((h - said.1) / 2.0).round(), w - self.px(22.0)))?;
            words.push(word);
        }
        // (Each title by itself: those left close in when a window closes.)
        for (i, (_, title_of)) in windows.iter().enumerate() {
            let word = Surface::new(painter, card.0 as u32, title as u32)?;
            // (Over the picture it is by itself, further down.)
            word.paint(|dc| if whole.is_some() { Ok(()) } else {
                let th = dim.measure(title_of)?.1;
                // (Windows 10 has the app's icon before each.)
                let icon = match (&self.flat, on) {
                    (Some(f), Hit::App(n)) => f.icons.get(n).and_then(Option::as_ref),
                    (Some(_), Hit::Inside(n)) => self.folder_small(n),
                    _ => None,
                };
                let mut before = self.px(10.0);
                if let Some(p) = icon {
                    picture(dc, &p.bgra, (p.w, p.h), (before, ((title - p.h as f32) / 2.0).round()), (p.w as f32, p.h as f32))?;
                    before += self.px(SMALL + 8.0);
                }
                dim.draw(dc, title_of, before, ((title - th) / 2.0).round(), card.0 - before - self.px(10.0) - self.cross_room())
            })?;
            word.place(place(i).0, place(i).1)?;
            words.push(word);
        }
        // A window Windows has no picture of is a card with its title only.
        let inset = self.px(peek_controls::INSET);
        let pictures: Vec<Thumb> = windows
            .iter()
            .enumerate()
            .filter_map(|(i, (window, _))| {
                let (x, y) = place(i);
                Thumb::new(engine, &self.screen, *window, Shape { x: x + inset, y: y + title, w: card.0 - 2.0 * inset, h: card.1 - title - inset, r: self.round(9.0) }).ok()
            })
            .collect();
        let light = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: self.round(16.0) }, Color { A: if self.flat() { 9 } else { 28 }, ..WHITE })?;
        light.visual().SetOpacity(0.0)?;
        let light = if self.windows81() { self.card_plate(light)? } else { light };
        let (glass, way) = match before {
            // The glass that is there: what it held fades in it. The words come from the side it
            // is going to.
            Some(Peek { glass, held, on: was, windows: had, .. }) => {
                // (From a name to previews: on a flat bar they may not be of the same colour.)
                let other = self.plain(if had.is_empty() { Kind::Name } else { Kind::Note });
                if other != self.plain(kind) {
                    glass.tint(self.plain(kind))?;
                }
                held.words.iter().try_for_each(Surface::leave)?;
                held.cards.iter().try_for_each(peek_controls::Card::leave)?;
                held.light.fade(0.0)?;
                held.pictures.iter().try_for_each(|p| p.fade(None, 0.0))?;
                self.bin(held);
                (glass, self.pair((self.px(14.0) * (self.middle(on) - self.middle(was)).clamp(-1.0, 1.0), 0.0)))
            }
            None => {
                let glass = self.pane(engine, self.peek_from(on, at), TINT, kind)?;
                if self.flat() {
                    glass.appear()?;
                }
                (glass, self.screen.edge.towards(self.px(6.0)))
            }
        };
        glass.hold(light.visual())?;
        words.iter().try_for_each(|w| glass.hold(w.visual()))?;
        for p in &pictures {
            glass.hold(p.visual())?;
            p.fade(Some(0.0), 1.0)?;
        }
        words.iter().try_for_each(|w| w.enter(way.0, way.1))?;
        let cards = self.new_cards(painter, &glass, windows.len())?;
        glass.go(at)?;
        let said = match &whole {
            Some(title) if !windows.is_empty() => Some(self.said_over(engine, painter, title, at)?),
            _ => None,
        };
        self.peek = Some(Peek { said, on, windows: windows.iter().map(|w| w.0).collect(), name: name.to_string(), at, hot: None, turned: None, held: Held { light, words, pictures, cards }, glass });
        self.lay()
    }

    /// The words that are up say this now, where they are: what they are of has changed under the pointer (the volume, by the wheel).
    pub fn reword(&mut self, name: &str) -> Result<()> {
        let Some(mut peek) = self.peek.take_if(|p| p.windows.is_empty() && p.name != name) else { return Ok(()) };
        let face = self.flat.as_ref().map_or_else(|| self.face.clone(), |f| f.word.tinted(self.ink(Kind::Name)));
        let (wide, high) = face.measure(name)?;
        let size = (wide.min(self.px(280.0)) + self.px(22.0), peek.at.h, peek.at.r);
        if let Some(word) = peek.held.words.first_mut() {
            word.resize(size.0 as u32, size.1 as u32)?;
            word.paint(|dc| face.draw(dc, name, self.px(11.0), ((size.1 - high) / 2.0).round(), size.0 - self.px(22.0)))?;
        }
        peek.name = name.to_string();
        peek.at = self.peek_at(peek.on, size);
        peek.glass.go(peek.at)?;
        self.peek = Some(peek);
        self.lay()
    }

    /// What is over something goes back where it came from.
    fn peek_away(&mut self) -> Result<()> {
        let Some(p) = self.peek.take() else { return Ok(()) };
        p.glass.go(self.peek_from(p.on, p.at))?;
        p.glass.fade(0.0)?;
        p.said.iter().try_for_each(|(glass, _)| glass.fade(0.0))?;
        self.bin(p);
        Ok(())
    }

    /// What it comes out of beside `on`: the apps, but for what is in something that came out of the bar.
    fn peek_over(&self, on: Hit) -> Shape {
        let apps = self.shapes()[2];
        match on {
            // (What is in the drawer has the words over it, there; and a panel's button, over its panel, or under the
            // button itself where the panel hangs: over it there is only the edge of the screen.)
            Hit::Tray(_) | Hit::Choice(_) => self.drawer_box(on).map_or(apps, |cell| {
                let (x, y) = self.pair((0.0, self.px(4.0)));
                Shape { x: cell.x + x, y: cell.y + y, w: cell.w - 2.0 * x, h: cell.h - 2.0 * y, ..cell }
            }),
            Hit::Tasks | Hit::Again | Hit::Bluetooth => match self.head_button() {
                Some((widget, _)) if self.screen.edge != Edge::Top => self.panel_at(Panel::Widget(widget)),
                Some((_, button)) => button,
                None => apps,
            },
            Hit::Inside(_) => self.folder_at().unwrap_or(apps),
            Hit::Home(Spot::Own) => self.own_place().unwrap_or(apps),
            Hit::Home(spot) => self.block_spot(spot).or_else(|| self.home_spot(spot)).unwrap_or(apps),
            Hit::Quick(..) | Hit::Found(_) | Hit::Choose(_) => self.sign_at(on).unwrap_or(apps),
            Hit::Lumbi(key) => self.lumbi_key(key).unwrap_or(apps),
            _ if self.is_dock() => self.dock_box(0.0),
            _ => apps,
        }
    }

    /// What it is born as and goes back to: a drop on the thing. (A flat one comes a little up, there.)
    fn peek_from(&self, on: Hit, at: Shape) -> Shape {
        if self.flat() {
            return self.low(at, flat::UP_LITTLE);
        }
        let (w, h) = (self.px(self.slot()), self.px(24.0));
        if self.floats() {
            let over = self.peek_over(on);
            return Shape { x: self.middle(on) - w / 2.0, y: over.y - self.above() - h, w, h, r: self.corner(h / 2.0) };
        }
        self.screen.turn(Shape { x: self.middle(on) - w / 2.0, y: self.screen.lay(self.peek_over(on)).y - self.above() - h, w, h, r: self.corner(h / 2.0) })
    }

    /// Where one of that size and corners goes for `on`: beside what it comes out of, over the middle of the thing; or at a
    /// side of an open folder with no room there.
    fn peek_at(&self, on: Hit, (w, h, r): (f32, f32, f32)) -> Shape {
        let (edge, over) = (self.skin().map_or(self.apart_by(8.0), |s| self.px(s.gap)), self.peek_over(on));
        let at = Shape { r, ..self.beside(over, self.above(), self.middle(on), (w, h), edge) };
        let there = self.screen.lay(at);
        match on {
            Hit::Inside(n) if there.y < edge || there.y + there.h > self.screen.deep() - edge => {
                // (At a side, x for y and back.)
                let swap = |s: Shape| {
                    let ((x, y), (w, h)) = (self.pair((s.x, s.y)), self.pair((s.w, s.h)));
                    Shape { x, y, w, h, ..s }
                };
                swap(folders::aside(swap(at), swap(over), swap(self.folder_cell(n).unwrap_or(over)), self.above(), (self.screen.long(), self.screen.deep()), edge))
            }
            // (Over it, whatever a free one hangs from; but that may be at the top of the screen.)
            _ if self.floats() => {
                let up = over.y - self.above() - h;
                Shape { y: if up < edge { over.y + over.h + self.above() } else { up }, ..at }
            }
            _ => at,
        }
    }

    /// A window's card among the live pictures, and what is around them all.
    fn cards(&self) -> ((f32, f32), f32) {
        let (card, around) = self.skin().map_or((CARD, self.apart_by(AROUND)), |s| (s.card, self.px(s.around)));
        ((self.px(card.0), self.px(card.1)), around)
    }

    /// Whether something covers this monitor, bar or no bar: a window looked at whole, a picture in
    /// the air, or the switcher.
    pub fn gazing(&self) -> bool {
        self.gaze.is_some() || self.flying.is_some() || self.lent
    }

    /// The window switcher comes to this monitor, or has done with it. Its windows are there for it, over
    /// everything and taking the pointer anywhere on the monitor, also with the bar out of the way. `docked`: it comes
    /// out of the bar.
    pub fn lend(&mut self, on: bool, docked: bool) -> Result<()> {
        (self.lent, self.docked) = (on, docked);
        if on {
            self.screen.show(true);
        }
        // (Otherwise as `settle` leaves it: the bar's own pointer, or the edge that calls it.)
        let edge = self.edge(&self.shapes())[0] != RECT::default();
        self.screen.listen(on || !self.out() || edge || self.only_card());
        self.lay()
    }

    /// Look at a window whole (it, and its box in screen px, which is on this monitor): the rest is
    /// dimmed and its live picture shown where the window is, under the bar. None: no more. From
    /// one window to another the dark stays and the pictures change through each other.
    pub fn gaze(&mut self, engine: &Engine, painter: &Painter, window: Option<(isize, RECT)>) -> Result<()> {
        if self.is_tab() {
            return Ok(()); // (its bar shows it)
        }
        if self.gaze.as_ref().map(|g| g.of) == window.map(|w| w.0) {
            return Ok(());
        }
        let before = self.gaze.take();
        let Some((of, at)) = window else {
            if let Some(g) = before {
                g.dim.fade(0.0)?; // and the picture with it: it is on the dark
                self.bin(g);
            }
            return Ok(());
        };
        let screen = self.screen.rect;
        let dim = match before {
            Some(Gaze { picture, dim, .. }) => {
                picture.iter().try_for_each(|p| p.fade(None, 0.0))?;
                self.bin(picture);
                dim
            }
            None => {
                let all = Shape { x: 0.0, y: 0.0, w: (screen.right - screen.left) as f32, h: (screen.bottom - screen.top) as f32, r: 0.0 };
                let dim = Plate::new(painter, all, Color { A: 120, R: 0, G: 0, B: 0 })?;
                dim.visual().SetOpacity(0.0)?;
                self.screen.under(dim.visual())?;
                dim.fade(1.0)?;
                dim
            }
        };
        // One Windows has no picture of: the dark alone.
        let at = Shape { x: (at.left - screen.left) as f32, y: (at.top - screen.top) as f32, w: (at.right - at.left) as f32, h: (at.bottom - at.top) as f32, r: 0.0 };
        let picture = Thumb::new(engine, &self.screen, of, at).ok();
        if let Some(p) = &picture {
            dim.visual().Children()?.InsertAtTop(p.visual())?;
            p.fade(Some(0.0), 1.0)?;
        }
        self.gaze = Some(Gaze { of, picture, dim });
        Ok(())
    }

    /// What the pill says must be painted again though it says the same (a picture came).
    pub fn stale(&mut self) {
        self.stale = true;
    }

    /// The pill says `face`. The same thing as before (the volume a little higher, a second less) is
    /// painted in place; another comes in softly while the old one leaves quickly and the glass
    /// takes its size. `cover` is the picture of what is playing.
    pub fn say(&mut self, face: &Face, icons: &mut Icons, cover: Option<&Arc<Icon>>) -> Result<()> {
        if self.flat() || !self.holds_part(Part::Pill) {
            return Ok(());
        }
        // (In the menu bar of macOS' look a volume has a card of its own, and the pill goes on with what it said.)
        let was;
        let face = if self.is_menu() {
            let turned = match face {
                Face::Volume(v) => Some((None, *v)),
                Face::App(app, v) => Some((Some(&app[..]), *v)),
                _ => None,
            };
            self.hud(turned, icons)?;
            was = turned.map(|_| self.said.clone().unwrap_or(Face::Idle(pill::Greeting::Morning)));
            was.as_ref().unwrap_or(face)
        } else {
            face
        };
        // (Of another accent, what is painted with it gives its place as another face would.)
        let tint = accent::now();
        let tinted = matches!(face, Face::Idle(_)) && std::mem::replace(&mut self.tint, tint) != tint;
        if self.said.as_ref() == Some(face) && !std::mem::take(&mut self.stale) && !tinted {
            return Ok(());
        }
        let same = !tinted && self.said.as_ref().is_some_and(|s| pill::identity(s) == pill::identity(face));
        let before = self.said.replace(face.clone());
        if !same {
            self.faces.swap(0, 1);
        }
        let (h, pad) = (self.px(self.high()), self.px(ENDS));
        let middle = |th: f32| ((h - th) / 2.0).round();
        match face {
            Face::Volume(v) => self.say_loud(None, *v, icons, !same)?,
            Face::App(app, v) => self.say_loud(Some(app), *v, icons, !same)?,
            Face::Resume(what) => self.say_resume(what, icons)?,
            Face::Code(_) => self.say_code()?,
            _ if self.stands() && !matches!(face, Face::Media(_)) => self.say_standing(face, icons)?,
            Face::Idle(greeting) => {
                let greeting = crate::greeting(*greeting);
                let (w, th) = self.face.measure(greeting)?;
                let dot = self.px(7.0);
                self.faces[0].resize((pad + dot + self.px(10.0) + w + pad) as u32, h as u32)?;
                self.faces[0].paint(|dc| {
                    fill(dc, Shape { x: pad, y: middle(dot), w: dot, h: dot, r: dot / 2.0 }, tint)?;
                    self.face.draw(dc, greeting, pad + dot + self.px(10.0), middle(th), f32::MAX)
                })?;
            }
            // Its sender's icon, or a bell.
            Face::Notification(n) => {
                // (A provider's mark is whole, as on the card: a circle would cut what reaches its corners.)
                let round = if lumbak_core::mail::marks::is(&n.sender) { 0.25 } else { 0.5 };
                self.card(icons.get(&n.sender, self.px(FACE.0) as u32).map(|icon| (icon, round)), '\u{EA8F}', &n.title, &n.text, (150.0, 330.0))?
            }
            Face::Media(t) => {
                // Its picture and whether it plays change without a word painted again.
                if !matches!(&before, Some(Face::Media(b)) if (&b.title, &b.artist) == (&t.title, &t.artist)) {
                    self.track(&t.title, &t.artist)?;
                }
                self.art(&t.app, icons, cover)?
            }
            Face::Timer { kind, left, paused, .. } => {
                let kind = match (paused, kind) {
                    (true, _) => crate::say("Paused", "En pausa"),
                    (_, timer::Kind::Focus) => crate::say("Focus", "Concentración"),
                    _ => crate::say("Timer", "Temporizador"),
                };
                self.card(None, '\u{E916}', &timer::label(*left), kind, (60.0, 160.0))?
            }
        }
        // Open, it is the panel that shows: the face waits under it for the pill to come back.
        if !same && !self.unfaced() {
            self.faces[1].leave()?;
            self.faces[0].arrive()?;
        } else if !same {
            self.faces[1].visual().SetOpacity(0.0)?;
        }
        self.lay()?;
        self.stage()
    }

    /// The pill is its panel now, or a notification's card, and its face is not seen.
    fn unfaced(&self) -> bool {
        !self.apart() && (self.noticed() || self.parting() || self.open == Some(Panel::Home) && !self.has_risen())
    }

    /// A face of two lines beside a picture (or a glyph, with none), as wide as its words within
    /// those limits.
    // ponytail: the picture's corners are square. Round ones when pictures can be cut to a shape.
    fn card(&self, image: Option<(&Icon, f32)>, glyph: char, title: &str, text: &str, (least, most): (f32, f32)) -> Result<()> {
        let (h, side, edge) = (self.px(self.high()), self.px(FACE.0), self.px(FACE.1));
        let (tw, sw) = (self.face.measure(title)?.0, self.dim.measure(text)?.0);
        let room = tw.max(sw).clamp(self.px(least), self.px(most));
        let x = edge + side + self.px(FACE.2);
        self.faces[0].resize((x + room + self.px(16.0)) as u32, h as u32)?;
        self.faces[0].paint(|dc| {
            match image {
                // In its square, as round as the pills are: a circle in a whole pill, as a song's cover.
                Some((p, round)) => lumbak_compose::cover(dc, &p.bgra, (p.w, p.h), Shape { x: edge, y: ((h - side) / 2.0).round(), w: side, h: side, r: self.corner(side * round) })?,
                None => {
                    let mut one = [0; 4];
                    let glyph = &*glyph.encode_utf8(&mut one);
                    let (gw, gh) = self.glyph.measure(glyph)?;
                    self.glyph.draw(dc, glyph, edge + ((side - gw) / 2.0).round(), ((h - gh) / 2.0).round(), f32::MAX)?
                }
            }
            self.lines(dc, title, text, x, room)
        })
    }

    /// Two lines at `x` in a face, one over the other in its middle; or the first alone.
    fn lines(&self, dc: &Context, title: &str, text: &str, x: f32, room: f32) -> Result<()> {
        let (top, second) = self.line_tops(title, text)?;
        self.face.draw(dc, title, x, top, room)?;
        if text.is_empty() { Ok(()) } else { self.dim.draw(dc, text, x, second, room) }
    }

    /// How far down each of the two is.
    fn line_tops(&self, title: &str, text: &str) -> Result<(f32, f32)> {
        let (h, th) = (self.px(self.high()), self.face.measure(title)?.1);
        if text.is_empty() {
            return Ok((((h - th) / 2.0).round(), h));
        }
        // (Closer than their line boxes, which have air of their own: the two read as one thing.)
        let closer = self.px(3.0);
        let top = ((h - th - self.dim.measure(text)?.1 + closer) / 2.0).round();
        Ok((top, top + th - closer))
    }

    /// The size tray icons are wanted at here, px.
    pub fn small(&self) -> u32 {
        self.px(SMALL) as u32
    }

    /// [`Bar::show`], but for what the apps say. Paints only if a tile changed.
    fn show_apps(&mut self, painter: &Painter, icons: &mut Icons, apps: &[Button], front: isize) -> Result<()> {
        let asking = lumbak_platform::calls::asking();
        let marks = |b: &Button| {
            let windows: Vec<isize> = b.windows.iter().map(|w| w.hwnd).collect();
            // (A flat look has its own way for several windows, a folder's too; ours has one mark under a folder.)
            let each = self.flat() || self.chosen.window_marks && !folding::is(&b.app) && !self.is_dock();
            let marks = lumbak_core::wins::marks(&windows, front, each);
            Marks { asks: asking.iter().any(|w| windows.contains(w)), window: if self.titled() && windows.len() == 1 { windows[0] } else { 0 }, ..marks }
        };
        let now: Vec<(String, Marks)> = apps.iter().map(|b| (b.app.clone(), marks(b))).collect();
        if now == self.shown {
            return Ok(());
        }
        self.room_for(&now)?;
        self.reseat(&now)?;
        let (wide, h, icon) = (self.px(self.tile_wide()), self.px(self.high()), self.px(self.icon()));
        self.mark(painter, &now)?;
        self.line_dock(&now)?;
        // The same apps: only their marks changed, and those are not painted.
        if now.len() == self.shown.len() && now.iter().zip(&self.shown).all(|(a, b)| arrange::same(a, b)) {
            self.shown = now;
            self.began()?;
            return if self.follow() { self.lay() } else { Ok(()) };
        }
        // The tiles there are, and where.
        let (carried, resized) = (self.carried(), now.len() != self.shown.len());
        let mut before: Vec<(usize, (String, Marks), Surface)> = std::mem::take(&mut self.shown).into_iter().zip(std::mem::take(&mut self.tiles)).enumerate().map(|(n, (shown, tile))| (n, shown, tile)).collect();
        // (Not the first apps of a new bar, nor all of them painted again because an icon came: those are just there.)
        let seen = before.iter().any(|b| !b.1.0.is_empty());
        if let Some(f) = &mut self.flat {
            let small = (SMALL * self.screen.scale).round() as u32;
            // (A folder has no pictures over it but those of the apps in it.)
            f.icons = now.iter().map(|(app, _)| if folding::is(app) { None } else { icons.copy(app, small) }).collect();
            if f.aero.is_some() {
                let hue = |app: &str, icons: &mut Icons| icons.dressed(app, icon as u32).map_or(lumbak_core::aero::PALE, |p| lumbak_core::aero::dominant(&p.bgra));
                f.hues = now.iter().map(|(app, _)| hue(app, icons)).collect();
            }
        }
        let (mut tiles, mut gone) = (Vec::new(), Vec::new());
        for (i, one @ (app, _)) in now.iter().enumerate() {
            // One that stays goes to its place. (The one in the hand is where the pointer has it. And an icon that opens is the button of
            // its window from then on, as this is the icon again when it closes.)
            let there = before.iter().position(|b| arrange::same(&b.1, one)).or_else(|| before.iter().position(|b| b.1.0 == *app && !now.iter().any(|n| arrange::same(n, &b.1))));
            if let Some(n) = there {
                let (was, _, tile) = before.swap_remove(n);
                if was != i && carried != Some(was) {
                    gone.extend(self.reseat_tile(&tile, self.tile_to(was), self.tile_to(i))?);
                }
                tiles.push(tile);
                continue;
            }
            let (tw, th) = self.pair((wide, h));
            let tile = Surface::new(painter, tw as u32, th as u32)?;
            let at = self.icon_at(app);
            tile.paint(|dc| if app == COMING { Ok(()) } else { self.app_icon(dc, icons.dressed(app, icon as u32), app, at, icon) })?;
            self.hold_tile(tile.visual())?;
            self.grow_tile(painter, icons, &tile, app)?;
            let (x, y) = self.tile_to(i);
            match before.iter().find(|b| folding::is(&b.1.0) && folding::kin(&b.1.0, app)) {
                // Out of a folder that was there: from its place. Or it is that one, with other apps in it.
                Some((was, _, old)) => {
                    let from = if self.stands() { (x, self.tile_at(*was)) } else { (self.tile_at(*was), y) };
                    tile.place(from.0, from.1)?;
                    tile.slide(x, y)?;
                    if folding::is(app) { tile.cross(old, 200)? } else { tile.enter(0.0, 0.0)? }
                }
                None => {
                    tile.place(x, y)?;
                    if seen {
                        tile.enter(0.0, 0.0)?;
                    }
                }
            }
            tiles.push(tile);
        }
        // Those that are no more go: into the folder that has them now, or where they are.
        for (was, (app, _), tile) in before.into_iter().filter(|b| !b.1.0.is_empty()) {
            match now.iter().position(|(key, _)| folding::is(key) && folding::kin(key, &app)) {
                Some(n) if !folding::is(&app) => {
                    let (x, y) = self.tile_to(n);
                    tile.sink(x, y)?
                }
                Some(_) => {} // (the same folder: its new face is fading in over it)
                // (It is squeezed out by those that close the gap.)
                None => {
                    let (x, y) = self.tile_to(was);
                    tile.sink(x, y)?
                }
            }
            gone.push(tile);
        }
        self.waits = now.iter().any(|(app, _)| icons.waits(app, icon as u32, true) || icons.waits(app, self.px(SMALL) as u32, false));
        self.tiles = tiles;
        if !gone.is_empty() {
            self.bin(gone);
        }
        self.shown = now;
        self.began()?;
        if self.skin().is_some_and(|s| s.aero()) {
            // (The new tiles stand where the frames under them ask.)
            (0..self.shown.len()).try_for_each(|i| self.underline(i, self.shown[i].1))?;
        }
        // (After the first apps of a new bar, the tile is just there too.)
        self.seat_start(seen)?;
        if self.follow() | resized { self.lay() } else { Ok(()) }
    }

    /// An icon came: paint the tiles again, if any was without its own.
    pub fn refresh(&mut self, painter: &Painter, icons: &mut Icons, apps: &[Button], front: isize) -> Result<()> {
        if self.is_tab() {
            return self.start_picture(icons);
        }
        self.folder_icons(icons)?;
        self.start_picture(icons)?;
        if !std::mem::take(&mut self.waits) {
            return Ok(());
        }
        self.shown.iter_mut().for_each(|t| t.0.clear());
        self.show(painter, icons, apps, front)
    }

    /// The clock says `text`.
    pub fn tell(&mut self, text: &str) -> Result<()> {
        if !self.holds_part(Part::Clock) {
            return Ok(());
        }
        if self.flat() {
            return self.tell_flat();
        }
        if self.stands() {
            return self.tell_standing(text);
        }
        // (With the seconds or the date it is longer: the clock's pill takes that width on its springs.)
        let (w, h) = self.face.measure(text)?;
        let (was, high) = (self.time.size().0 as f32, self.px(self.high()));
        let size = (w as u32 + 2, high as u32);
        let grows = self.time.size() != size;
        if grows {
            self.time.resize(size.0, size.1)?;
        }
        self.time.paint(|dc| self.face.draw(dc, text, 1.0, ((high - h) / 2.0).round(), f32::MAX))?;
        // (Longer or shorter by more than a figure, an option did it: it is seen to come.)
        // (Not over its panel, where it isn't seen.)
        if was > 2.0 && (was - w).abs() > self.px(14.0) && (self.open != Some(Panel::Month) || self.apart()) {
            self.time.arrive()?;
        }
        if grows { self.lay().and_then(|()| self.set_day(true)) } else { Ok(()) }
    }

    /// What is at that point of the screen's window. While a menu shows, nothing: the pointer is the
    /// menu's (`on_menu`) until it goes.
    pub fn hit(&self, x: f32, y: f32) -> Option<Hit> {
        if self.menu.is_none() { self.beneath(x, y) } else { None }
    }

    /// What is at that point, whether a menu shows or not.
    pub fn beneath(&self, x: f32, y: f32) -> Option<Hit> {
        // With something in the hand there is nothing under it to rest on.
        if self.carrying() {
            return None;
        }
        let (x, y) = self.in_dock((x, y));
        let row @ [_, pill, apps, status, clock, ..] = self.shapes();
        let within = |s: Shape| x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h;
        if self.on_offer((x, y)) {
            return Some(Hit::Far);
        }
        // (With a folder of the Start menu open, all of the menu is its card's.)
        if let Some(hit) = self.hit_card(x, y) {
            return Some(hit);
        }
        if let (Some(start), Some(at)) = (&self.start, self.start_at().filter(|at| within(*at))) {
            if start.grid().is_some() {
                return Some(match start.over(at, x, y) {
                    None if start.panel() == Panel::Home && self.on_row((x, y)) && !self.on_field(at, x, y) => Hit::Pill,
                    hit => hit.unwrap_or(Hit::Found(None)),
                });
            }
            match start.pick(at, x, y) {
                // (In a bar at the top the field is in the row the pill was in: a click on it isn't one on the pill.)
                None if start.panel() == Panel::Home && self.on_row((x, y)) && self.on_field(at, x, y) => return Some(Hit::Found(None)),
                // In the pill, what isn't the menu's is its panel's; and in its foot, the pill's.
                None if start.panel() == Panel::Home && start.instead().is_none() => {}
                None if start.panel() == Panel::Home && self.on_row((x, y)) => return Some(Hit::Pill),
                pick => return Some(Hit::Found(pick)),
            }
        }
        // (What is over an app of an open folder may have had room nowhere but on it.)
        if let Some(hit) = self.hit_peek(x, y).filter(|_| self.peek.as_ref().is_some_and(|p| matches!(p.on, Hit::Inside(_)))) {
            return Some(hit);
        }
        if self.hole().is_some_and(within) {
            return Some(Hit::Pill);
        }
        if let Some(hit) = self.hit_ten(x, y).or_else(|| self.hit_eight(x, y)).or_else(|| self.hit_seven(x, y)).or_else(|| self.hit_pad(x, y)).or_else(|| self.hit_drawer(x, y)).or_else(|| self.hit_folder(x, y)) {
            return Some(hit);
        }
        if let Some(key) = self.lumbi_at(x, y) { return Some(Hit::Lumbi(key)) }
        if let Some(key) = self.talk_at(x, y) {
            return Some(Hit::Talk(key));
        }
        if let Some((widget, _)) = self.head_button().filter(|(_, at)| within(*at)) {
            return Some(widget::button_of(widget).0);
        }
        if let Some(next) = self.page_button(x, y) {
            return Some(Hit::Page(next));
        }
        if let Some((widget, _)) = Widget::ALL.into_iter().find(|(widget, _)| within(row[widget.part() as usize]) && !self.flat()) {
            // (Open, the notifications' is its panel: one of its spots, or nothing in particular.)
            let at = row[widget.part() as usize];
            return Some(if self.open == Some(Panel::Widget(Widget::Notes)) && widget == Widget::Notes && !self.apart() { self.note_at(x - at.x, y - at.y) } else { Hit::Widget(widget) });
        }
        if let Some(hit) = self.hit_peek(x, y) {
            return Some(hit);
        }
        if let Some(flat) = &self.flat {
            return self.flat_hit(flat, x, y);
        }
        if let Some(hit) = self.hit_board(x, y).or_else(|| self.hit_notice(x, y)) {
            return Some(hit);
        }
        if within(clock) && !self.under_panel() {
            // Open, it is its panel: one of its spots, or nothing in particular.
            let spot = home::spot_at(&self.spots, x - clock.x, y - clock.y).filter(|_| self.open == Some(Panel::Month) && !self.apart());
            let shut = if self.on_day_pile(self.along_at(x, y)) { Hit::Notes } else { Hit::Clock };
            return Some(spot.map_or(shut, |(spot, _)| Hit::Home(spot)));
        }
        if within(pill) {
            // The player's buttons, while the pointer has them out.
            if let Some(key) = self.music_key(x, pill).or_else(|| self.resume_key(x, y, pill)) {
                return Some(Hit::Home(key));
            }
            // Open, it is the panel: one of its spots, or nothing in particular.
            let spot = home::spot_at(&self.spots, x - pill.x, y - pill.y).filter(|_| self.unfaced());
            return Some(spot.map_or(Hit::Pill, |(spot, _)| Hit::Home(spot)));
        }
        if within(status) && self.open == Some(Panel::Quick) && !self.apart() {
            // Open, it is its panel: one of its spots, or nothing in particular.
            return Some(home::spot_at(&self.quick.spots, x - status.x, y - status.y).map_or(Hit::System, |(spot, part)| Hit::Quick(spot, part)));
        }
        if within(status) && self.under_panel() {
            return Some(home::spot_at(&self.spots, x - status.x, y - status.y).map_or(Hit::Notes, |(spot, _)| Hit::Home(spot)));
        }
        let along = self.along_at(x, y);
        if within(status) {
            if self.on_seek(x, y) {
                return Some(Hit::Seek);
            }
            return Some(self.hit_tray((along - self.run(status).0, 0.0)).unwrap_or(Hit::System));
        }
        // (The pill's end is the tile's too; where there is no tile, that app's.)
        if self.is_menu() {
            return self.word_at(x, y).map(Hit::Word);
        }
        let i = ((along - self.run(apps).0 - self.px(self.first())) / self.step()).floor();
        let on_tile = if self.start_end() == StartSide::End { i >= self.shown.len() as f32 } else { i < 0.0 };
        if within(apps) && on_tile && !self.start_in_pill() {
            return Some(Hit::Start);
        }
        (within(apps) && (i as usize) < self.shown.len()).then_some(Hit::App(i as usize))
    }

    /// The window's card there, among the live pictures that are out.
    fn hit_peek(&self, x: f32, y: f32) -> Option<Hit> {
        let p = self.peek.as_ref().filter(|p| !p.windows.is_empty() && x >= p.at.x && x < p.at.x + p.at.w && y >= p.at.y && y < p.at.y + p.at.h)?;
        let (card, around) = self.cards();
        let (column, row) = (((x - p.at.x - around) / card.0).floor(), ((y - p.at.y - around) / card.1).floor());
        let i = (row.max(0.0) * 4.0 + column.clamp(0.0, 3.0)) as usize;
        Some(Hit::Peek(i.min(p.windows.len() - 1)))
    }

    /// The button went down there, or came up.
    pub fn press(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        let menu = self.press_menu(at)?;
        if self.flat() {
            return self.press_flat(at.is_some() && !menu);
        }
        let pressed = at.filter(|_| !menu).and_then(|(x, y)| self.shapes().iter().position(|s| x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h));
        if pressed == self.pressed {
            return Ok(());
        }
        self.pressed = pressed;
        self.press_base(at.is_some() && !menu)?;
        self.lay()
    }

    /// The pointer is there, or gone: the light goes under that app.
    pub fn point(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        if self.nears(at) {
            self.lay()?;
        }
        self.pointer = at;
        self.over_talk(at)?;
        if self.menu.is_some() {
            return self.point_menu(at);
        }
        self.point_offer(at)?;
        self.point_start(at)?;
        self.point_base(at)?;
        self.point_dock(at)?;
        let pill = self.shapes()[1];
        self.over(self.held_part().is_none() && at.is_some_and(|(x, y)| x >= pill.x && x < pill.x + pill.w && y >= pill.y && y < pill.y + pill.h))?;
        let hit = at.and_then(|(x, y)| self.hit(x, y));
        // Among the live pictures, a light goes under the card.
        let card = match hit {
            Some(Hit::Peek(n)) => Some(n),
            _ => None,
        };
        let (size, around) = self.cards();
        if let Some(p) = self.peek.as_mut().filter(|p| p.hot != card) {
            if let Some(n) = card {
                let at = Shape { x: around + size.0 * (n % 4) as f32, y: around + size.1 * (n / 4) as f32, w: size.0, h: size.1, r: p.held.light.to().r };
                match p.hot {
                    Some(_) => p.held.light.go(at)?,
                    None => p.held.light.put(at)?, // it was out: it appears there
                }
            }
            if card.is_some() != p.hot.is_some() {
                p.held.light.fade(if card.is_some() { 1.0 } else { 0.0 })?;
            }
            p.hot = card;
        }
        self.point_controls(at)?;
        // In the drawer, under the icon.
        self.point_drawer(hit)?;
        self.point_folder(hit)?;
        self.point_button(hit)?;
        self.point_talk(hit)?;
        self.point_lumbi(if let Some(Hit::Lumbi(key)) = hit { Some(key) } else { None })?;
        self.point_page(match hit {
            Some(Hit::Page(next)) => Some(next),
            _ => None,
        })?;
        self.point_flyout(at)?;
        self.point_notice(hit)?;
        self.point_song(hit == Some(Hit::Home(Spot::Seek)))?;
        self.light_key(if let Some(Hit::Home(Spot::Resume(yes))) = hit { Some(yes) } else { None })?;
        // In the pill's panel, or the clock's, over what can be clicked.
        let on = |panel| match hit {
            // (A block of the open Start menu's lights what is under the pointer by itself: `point_grid`.)
            Some(Hit::Home(spot)) if self.open == Some(panel) && !(self.start.is_some() && self.in_blocks()) => Some(spot),
            _ => None,
        };
        let (spot, day, note) = (on(Panel::Home), on(Panel::Month), on(Panel::Widget(Widget::Notes)));
        self.home.point(&self.spots, spot)?;
        self.dates.point(&self.spots, day)?;
        self.news.pieces.point(&self.spots, note)?;
        // And in the quick settings, over what can be clicked.
        self.quick.point(match hit {
            Some(Hit::Quick(spot, _)) if self.open == Some(Panel::Quick) => Some(spot),
            _ => None,
        })?;
        if self.flat() {
            if let Some((x, _)) = at {
                self.trail(x)?;
            }
            let down = self.pushed() && !self.carrying();
            return self.glow(self.carried().map(Hit::App).or(hit), down);
        }
        let hot = match hit {
            Some(Hit::Start) => Some(0),
            Some(Hit::App(i)) => Some(i + 1),
            _ => None,
        };
        // (Under an app that is dragged, or the tile, where it would be let go.)
        self.shine(self.carried().map(|i| i + 1).or(self.start_carried().then_some(0)).or(hot))
    }

    fn light_at(&self, tile: usize) -> f32 {
        tile.checked_sub(1).map_or(self.start_from(), |n| self.tile_at(n)) + self.px(2.0)
    }

    /// The light goes under that tile (0 is the Start menu's, and the apps' follow), or out.
    fn shine(&mut self, hot: Option<usize>) -> Result<()> {
        if self.flat() {
            return self.glow(hot.map(|i| if i == 0 { Hit::Start } else { Hit::App(i - 1) }), false);
        }
        let hot = self.besides(hot);
        // (On the Dock it is the icon that tells, which grows.)
        if hot == self.hot || self.is_dock() {
            return Ok(());
        }
        if let Some(i) = hot {
            let (x, y) = self.pair((self.light_at(i), self.px(4.0)));
            match self.hot {
                Some(_) => self.glide(&self.light, self.light_at(i), self.px(4.0))?,
                None => self.light.place(x, y)?, // it was out: it appears there
            }
        }
        if hot.is_some() != self.hot.is_some() {
            self.light.fade(if hot.is_some() { 1.0 } else { 0.0 })?;
        }
        self.hot = hot;
        Ok(())
    }
}
