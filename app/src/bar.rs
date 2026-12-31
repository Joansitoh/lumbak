//! One monitor's bar, in the Islands look: the pill that says what is going on, a pill with the
//! apps, one with the tray's icons and the network, sound and battery, and one with the clock. It
//! says where things go and paints what changed; the compositor moves them. (In Windows 10's look it is
//! one flat bar, with these parts on it: `flat` is what `bar/looks/flat.rs` has of it, and what it changes. In our look Base the
//! pills are on one glass, `base`: `bar/looks/base.rs`.)
use icons::Key;
pub use icons::Icons;
use crate::accent;
use lumbak_compose::{Accent, Context, Digits, Engine, Glass, Holds as _, Look, Painter, Plate, Result, Screen, Shape, Slide, Sound, Surface, Text, Thumb, Tint, arrive, arrive_still, fill, leave, logo, picture};
use lumbak_compose::Still;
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

mod icons;
mod made;
mod places;
mod pointer;
mod apps;
use apps::{calls, folders, menu, packs, peek::{Gaze, Peek}, peek_controls, pull, starting};
pub use apps::own_icons;
mod looks;
use looks::{aero, base, mac, marks, marks81, rows, skin};
pub use looks::{flat, titles, words};
mod main_pill;
pub use main_pill::{afloat, reply};
use main_pill::{center, home, loud, music, notice, resume};
pub(crate) use main_pill::sources;
mod row;
use row::{arrange, away, dock, drawer, far, fit, hint, hooked, standing, stem, zones};
pub use row::joined;
mod widget;
use widget::plans;
pub mod flyout;
mod quick;
#[cfg(test)]
pub(crate) mod seen;
mod sheet;
mod start;
#[cfg(test)]
pub use fit::tests::Trial;
use skin::Kind;
pub use arrange::Dropped;
pub use dock::{COMES, GOES};
pub use drawer::{Drawn, Moved, Sign, Stowed};
pub use folders::Pulled;
pub use mac::{pinned, pretend as pretend_dock, with_apps};
pub use home::{Home, Noted, Off, Spot, TODO, player};
pub use sources::{Among, Song};
pub use menu::{About, Act, Of, Offer};
pub use notice::Notice;
pub use peek_controls::{Control, Player};
pub use plans::{brand, reason, told};
pub use hint::{ENOUGH as HOOKS_ENOUGH, LEARNT as HOOKS_LEARNT};
pub use quick::{Quick, told as tile_told, REACHES, keys, themes, beam as note_beam, mail as mail_view, vault as vault_view};
pub use sheet::{Said, Sheet, edges, looks};
pub use sheet::latest::{self, Latest};
pub use sheet::moved::{self, Old, Scene};
pub use sheet::welcome::{Welcome, moves, pretend as welcome_pretend};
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

/// An app's icon as it was read, no bigger than `side`, in the middle of `at`.
pub fn fitted(dc: &Context, p: &Icon, side: f32, at: Shape) -> Result<()> {
    let scale = (side / p.w.max(p.h) as f32).min(1.0);
    let (w, h) = ((p.w as f32 * scale).round(), (p.h as f32 * scale).round());
    picture(dc, &p.bgra, (p.w, p.h), at.middle(w, h), (w, h))
}

/// A sign in the middle of a square `side` px across, by itself.
pub fn stamped(painter: &Painter, pen: &Text, what: &str, side: f32) -> Result<Surface> {
    let on = Surface::new(painter, side as u32, side as u32)?;
    on.paint(|dc| pen.centred(dc, what, Shape::of(side, side, 0.0)))?;
    Ok(on)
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
    /// It is free on the screen, and this bar has nothing else (`bar/main_pill/afloat.rs`).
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
    news: widget::notes::Notes,
    /// What there is with the clock in the status pill (`bar/row/joined.rs`).
    joint: joined::Joint,
    /// What is hooked to another edge of the screen, and what is in the hand on its way there (`bar/row/hooked.rs`).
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
    /// And what each app says on its button (`bar/apps/calls.rs`).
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
    /// The marks of the bar's two ends and its middle, while a pill is taken from one to another (`bar/row/zones.rs`).
    zones: Option<[zones::Zone; 3]>,
    /// What the pills are made of.
    pub look: Look,
    /// The window switcher is on this monitor ([`Bar::lend`]).
    lent: bool,
    /// And came out of this bar, which stays while it is there (`bar/row/dock.rs`).
    docked: bool,
    /// The pill the button went down on: it gives a little until the button comes up.
    pressed: Option<usize>,
    /// From the edge of the screen to the pills' foot, logical px.
    lift: f32,
    away: away::Away,
    /// What a bar at a side writes with, besides the rest (`bar/row/standing.rs`).
    pens: Option<standing::Pens>,
    /// All that a flat bar has more than this. (Its pill is never seen, nor painted.)
    flat: Option<flat::Flat>,
    /// Which of the two of macOS' look it is, and what that one has (`bar/looks/mac.rs`).
    mac: Option<mac::Mac>,
    /// How big the apps' buttons are: as its look, for life.
    size: lumbak_core::settings::ButtonSize,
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
    /// What the row's parts give up for it to fit (`bar/row/fit.rs`).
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
        if (was.start_icon, was.start_icon_windows, was.start_tint) != (chosen.start_icon, chosen.start_icon_windows, chosen.start_tint) {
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

    /// What the pill says must be painted again though it says the same (a picture came).
    pub fn stale(&mut self) {
        self.stale = true;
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
}
