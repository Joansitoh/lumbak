//! The pill's panel: the day, what is playing, a timer, the last notifications and a month. It is a
//! stack of pieces standing on the pill's foot, each painted when what it says changes, and moved
//! by the compositor. What was painted is written down as it goes: the spots a click can land on.
use crate::bar::main_pill::cover::Art;
use crate::bar::main_pill::reply::{self, Answer};
use crate::bar::main_pill::sources::{Among, Deck};
use crate::bar::main_pill::song::{Along, REACH, TIMES};
use crate::bar::*;
use crate::feeds::plan::Does;
use lumbak_core::quick::{Mode, Tile};
use lumbak_compose::{Level, Piece, Rail, Ring, Sash, Stand, Swing};
use lumbak_core::blocks::Kind;
use lumbak_core::buttons::Button;
use lumbak_core::cover::main_colour;
use lumbak_core::settings::News;
use lumbak_core::tint;
use lumbak_core::month::{self, Date, First};
use lumbak_core::pill::Track;
use lumbak_core::played::{Played, figures};
use lumbak_core::toast::Extra;
use lumbak_core::todo::Thing;
use std::time::{Instant, SystemTime};

// (Of this one: it is made of the same pieces.)
pub mod player;

pub(in crate::bar) const WIDE: f32 = 456.0;
pub(in crate::bar) const EDGE: f32 = 22.0;
/// Its head (greeting, day, time), what is playing, the timer's row, a notification, the month's
/// name, the days' names, and a week.
const HEAD: f32 = 84.0;
pub(in crate::bar) const PLAYING: f32 = 116.0;
const ROW: f32 = 36.0;
pub(in crate::bar) const NOTE: f32 = 64.0;
/// On the card of what is playing: from its edge to the cover, which is as high as all it says, and from that to the rest;
/// the app's icon where there is no cover, and the note; the mark of where it plays. From the card's top: the middle of the
/// line, and the buttons with the line and without it. And a button's room, and the round one's.
const COVER: f32 = 92.0;
const AIR: f32 = (PLAYING - COVER) / 2.0;
pub(in crate::bar) const BESIDE: f32 = 16.0;
pub(in crate::bar) const APP: f32 = 48.0;
/// The least there is room for the cover in, with the buttons between the two times beside it.
const COVERS: f32 = 326.0;
const LINE: f32 = 60.0;
/// The middle of who sings it, under its name.
pub(in crate::bar) const SINGER: f32 = 38.0;
const KEYS: (f32, f32) = (71.0, 60.0);
const KEY: f32 = 34.0;
const APART: f32 = 12.0;
/// A drop of glass of that colour, lit from above: its rim catches the light on top and loses it at the foot, and a gleam lies
/// across its upper half. `line`: how thick the rim is.
// ponytail: painted, not a lens as the bar's liquid glass: there is nothing behind it but its card to bend.
fn drop_of_glass(dc: &Context, at: Shape, tint: Color, line: f32) -> Result<()> {
    let to = |other: Color, much: f32| {
        let part = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * much).round() as u8;
        Color { A: tint.A, R: part(tint.R, other.R), G: part(tint.G, other.G), B: part(tint.B, other.B) }
    };
    let (black, white) = (Color { A: 255, R: 0, G: 0, B: 0 }, |a: u8| Color { A: a, ..WHITE });
    lumbak_compose::shaded(dc, at, &[(0.0, to(WHITE, 0.6)), (0.45, to(WHITE, 0.12)), (1.0, to(black, 0.3))])?;
    let body = Shape { x: at.x + line, y: at.y + line, w: at.w - 2.0 * line, h: at.h - 2.0 * line, r: (at.r - line).max(0.0) };
    lumbak_compose::shaded(dc, body, &[(0.0, to(WHITE, 0.16)), (0.5, tint), (1.0, to(black, 0.14))])?;
    let gleam = Shape { x: at.x + at.w * 0.16, y: at.y + line * 2.0, w: at.w * 0.68, h: at.h * 0.42, r: at.r };
    lumbak_compose::shaded(dc, gleam, &[(0.0, white(84)), (1.0, white(0))])?;
    // (And the light that gathers at its foot, having gone through.)
    let foot = Shape { x: at.x + at.w * 0.2, y: at.y + at.h * 0.56, w: at.w * 0.6, h: at.h * 0.4, r: 0.0 };
    lumbak_compose::ball(dc, foot, (0.5, 0.85), &[(0.0, white(46)), (1.0, white(0))])
}

/// What each row of a notification's parts adds to it (its box to answer in, its buttons); how high they are, and from
/// its side to them and to its words.
const PARTS: f32 = 40.0;
/// From the word over the notifications to the first: the light on "Clear all" ends a little before it.
const NEWS: f32 = 34.0;
/// The same where they are what the panel is about, and that is its head; and how much there is of an app's colour on its cards,
/// and how far along them.
const HEADS: f32 = 58.0;
const TINT: (u8, f32) = (78, 0.72);
pub(in crate::bar) const PART: f32 = 32.0;
pub(in crate::bar) const WORDS: f32 = 64.0;
/// On its card: its app's icon, and from the edge to it; the room at its right, of when it came and of its two keys; how round it is;
/// from its words to its parts; and the most lines its text takes.
pub(in crate::bar) const FACE: f32 = 40.0;
pub(in crate::bar) const INSET: f32 = 12.0;
const ASIDE: f32 = 82.0;
pub(in crate::bar) const ROUND: f32 = 16.0;
const UNDER: f32 = 10.0;
const LINES: usize = 8;
pub(in crate::bar) const MONTH: f32 = 34.0;
pub(in crate::bar) const DAYS: f32 = 22.0;
pub(in crate::bar) const WEEK: f32 = 38.0;
/// What stands out a little from the glass: a card, a button.
pub(in crate::bar) const RAISED: Color = Color { A: 17, ..WHITE };

/// In a block of the Start menu: the least there is room in for the time beside the day, and the most notifications (in a
/// panel of their own, stacks of them).
// ponytail: the rest wait until one of these goes, as in the main pill's; a list that rolls, if anybody keeps so many.
const BOTH: f32 = 250.0;
pub(in crate::bar) const MANY: usize = 10;
/// The box to write something to do in is asked for as a notification's is, by this id, which none of Windows' has.
pub const TODO: u32 = u32::MAX;
/// A thing to do: how high it is. A timer with its ring: the least there is room in for it, and the most it is across; its line.
pub(in crate::bar) const DO: f32 = 34.0;
const DIAL: (f32, f32) = (110.0, 150.0);
const THICK: f32 = 6.0;

/// Windows' id of a notification, its app, its title and its text, what else it carries, who sends it, by name, and when it came.
pub type Noted<'a> = (u32, &'a str, &'a str, &'a str, &'a Extra, &'a str, SystemTime);

/// How the card of one is: what its cross does; all of it shows, or its first line; whether the cross stays at the card's foot, which is what
/// is still in a panel that grows up; and whether the pointer is on it. In a `block` of the Start menu all it can be asked shows, with a line
/// of its text. And whether there is a key on it, its stack's or its own, under when it came.
pub(in crate::bar) struct Card {
    pub cross: Spot,
    pub open: bool,
    pub up: bool,
    pub near: bool,
    pub block: bool,
    pub keyed: bool,
}

/// What is over the notifications: in a panel that is about them, the day and how many there are; in the main pill's, that they are;
/// and in a block, that and what clears them.
#[derive(Clone, Copy, PartialEq)]
enum Top<'a> {
    Day(&'a str, usize),
    Word,
    Block,
}

/// How a notification is laid out with all of it seen, px: from its top to its title, how high its text is, from the top to its parts,
/// and all of it.
struct Laid {
    top: f32,
    said: f32,
    parts: f32,
    high: f32,
}

/// Whether they are quiet, in words.
fn hushed(quiet: bool) -> &'static str {
    if quiet { crate::say("Do not disturb is on", "No molestar activado") } else { crate::say("Do not disturb is off", "No molestar desactivado") }
}

/// The notification whose card that is on.
pub(in crate::bar) fn card_of(spot: Spot) -> Option<u32> {
    match spot {
        Spot::Note(id) | Spot::Dismiss(id) | Spot::Act(id, _) | Spot::Answer(id) | Spot::Send(id) | Spot::Copy(id) | Spot::Forget(id) | Spot::Whole(id) => Some(id),
        _ => None,
    }
}

/// An app whose notifications have just been turned off, which can still be undone: whose they are, its key, and which place its stack had.
#[derive(Clone, Copy)]
pub struct Off<'a> {
    pub who: &'a str,
    pub app: &'a str,
    pub place: usize,
}

/// What the panel shows.
#[derive(Clone)]
pub struct Home<'a> {
    pub greeting: &'a str,
    pub date: &'a str,
    pub time: &'a str,
    pub today: Date,
    /// The month shown (year, month), its name with the year, and the days' initials from Monday.
    pub shown: (i32, u8),
    pub month: &'a str,
    pub days: [&'a str; 7],
    pub track: Option<&'a Track>,
    pub cover: Option<&'a Arc<Icon>>,
    /// All that have something to play, with that one among them; none where it is the only thing known.
    pub among: Option<&'a Among>,
    /// What else its app offers for it, as the like (`core::buttons::beside`).
    pub own: Option<&'a Button>,
    /// Where it is, if it has a length.
    pub played: Option<Played>,
    /// A timer: what is left, what it is, and whether it is paused.
    pub timer: Option<(String, &'a str, bool)>,
    /// How much of it is left, 0 to 1.
    pub part: f32,
    /// What the user wrote that there is to do.
    pub todo: &'a [Thing],
    /// The newest notifications; whether Windows has them quiet (none: it can't say); and the app that was just turned off.
    pub notes: &'a [Noted<'a>],
    pub quiet: Option<bool>,
    pub off: Option<Off<'a>>,
    /// The volume, of 100, and whether it is muted, while it is news: open, the panel is where the pill says it.
    pub volume: Option<(u8, bool)>,
}

/// How a month is laid: from the left of the panel to its name; and whether that and the arrows are under the days, not over them.
#[derive(Clone, Copy)]
pub(in crate::bar) struct Head {
    pub name: f32,
    pub under: bool,
}

/// The month to be shown: today, which one it is, its name, and those of the days from Monday. `big`: in the calendar, with a title, six
/// weeks always, and arrows of its own.
pub(in crate::bar) struct Days<'a> {
    pub today: Date,
    pub shown: (i32, u8),
    pub name: &'a str,
    pub days: [&'a str; 7],
    pub big: bool,
}

/// What a click in the panel can land on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    /// What is playing, anywhere on its card but its buttons: its player's window comes.
    Player,
    /// The dot of that one of all that have something to play.
    Source(usize),
    Previous,
    Play,
    Next,
    /// Its app's own button, as the like.
    Own,
    /// The line of what is playing: go elsewhere in it. (Held, it is a slider: `Bar::grab`.)
    Seek,
    /// Start one of so many minutes; true for a focus session.
    Timer(u64, bool),
    Pause,
    End,
    /// A notification, by Windows' id: do what it is for, or put it away.
    Note(u32),
    Dismiss(u32),
    /// Of that notification: one of its buttons, by its place; the box to answer in; and what sends it.
    Act(u32, usize),
    Answer(u32),
    Send(u32),
    /// Something to do: it is done, or not yet after all; or it goes.
    Did(u32),
    Undo(u32),
    /// The code that notification brings goes to the clipboard.
    Copy(u32),
    /// All of that notification shows, or its first line.
    Whole(u32),
    /// On the pill: open again the apps that were open, or not (`resume.rs`).
    Resume(bool),
    Clear,
    Earlier,
    Later,
    Today,
    /// The day, in the place of what is over the month, or that again.
    Daily,
    // The status pill's panel. A slider answers how far along it the point is (see `Hit::Quick`).
    Mute,
    Volume,
    /// The sound goes to that output, in the order shown.
    Output(usize),
    /// How bright that screen is, in the order shown.
    Bright(usize),
    /// By its number, how loud an app is, and muting it.
    App(isize),
    Hush(isize),
    /// What that tile does, for whoever has it: the panel or Windows 10's quick actions.
    Tile(Tile),
    /// Its subview; what the button in the head of that widget's panel does, in the one with that panel; and in the power's, how hard
    /// the PC may work.
    View(Tile),
    Head(lumbak_core::settings::Widget),
    Mode(Mode),
    /// And in the mail's, all it has.
    Mail(crate::bar::quick::Act),
    /// And in the passwords'; and the code the pill offers.
    Vault(crate::bar::quick::vault::Act),
    Code,
    /// A key of the calculator.
    Calc(lumbak_core::calc::Key),
    /// Something of the notes, and of the calendar: a day of any month too.
    Desk(crate::feeds::desk::Does),
    Plan(crate::feeds::plan::Does),
    /// Somewhere of Windows', by its address.
    Go(&'static str),
    /// A page of the small tiles.
    Page(usize),
    /// The edit mode of the tiles, on or off. In it: one of the user's, to drag; away with it; one there is to add; and a
    /// page of those.
    Edit(bool),
    Hold(Tile),
    Away(Tile),
    Add(Tile),
    Shelf(usize),
    /// The keys of the tile they are being chosen for go.
    Unkey,
    /// Among the themes: the one before or the next, that one, a colour for it, and how dark it is (a slider).
    Turn(bool),
    Theme(usize),
    Hue(lumbak_core::icon_look::Tint),
    Black,
    /// lumbak's own settings; and the page of the AI accounts in them.
    Settings,
    Connect,
    /// A new version of lumbak waits: where the settings tell of it, and what puts it in place.
    Updates,
    Update,
    Lock,
    /// Show the ways of leaving, or put them away; and one of them: sleep, restart, shut down.
    Leaving,
    Leave(usize),
    // Windows 10's flyouts' own: where else the sound can go, shown or put away.
    Outputs,
    /// Windows' own settings for the notifications.
    Manage,
    /// Of the notification center of macOS: which of its cards there are is chosen, or that is done; and in that, one comes or goes.
    Cards,
    Card(lumbak_core::mac::Card),
    /// By the id of its newest notification, an app: all of its show, or a few; and all of them away.
    Group(u32),
    Forget(u32),
    /// The app that was just turned off notifies again.
    Allow,
    /// The quick actions: all the rows of them, or one.
    Fold,
    /// Of Windows 8.1's pane: what that tile has over it, shown or put away; and what is open there, or the day over a month, where it answers nothing.
    Over(lumbak_core::charm::One),
    Ground,
    // Of the big player: back to the panel (and from a subview of the status pill's); the window of its app comes; its songs in no order, and again.
    Back,
    Bring,
    Shuffle,
    Repeat,
    /// Its lyrics, shown or put away; and them, where a line is.
    Lyrics,
    Verses,
    /// It leaves its bar, to be free on the screen, or goes back to it; and, free, it goes back and closes.
    Pin,
    Shut,
}

/// A word in a raised pill (its ends as round as `soft` says, 0 to 1), and a glyph in a box: both answer where they are.
pub(in crate::bar) fn chip(dc: &Context, face: &Text, scale: f32, soft: f32, x: f32, y: f32, text: &str) -> Result<Shape> {
    let px = |v: f32| (v * scale).round();
    let (tw, th) = face.measure(text)?;
    let at = Shape { x, y, w: tw + px(26.0), h: px(32.0), r: px(16.0) * soft };
    fill(dc, at, RAISED)?;
    face.draw(dc, text, x + px(13.0), y + ((at.h - th) / 2.0).round(), f32::MAX)?;
    Ok(at)
}

pub(in crate::bar) fn sign(dc: &Context, glyph: &Text, scale: f32, x: f32, y: f32, what: &str) -> Result<Shape> {
    let px = |v: f32| (v * scale).round();
    let (at, (gw, gh)) = (Shape { x, y, w: px(34.0), h: px(32.0), r: px(16.0) }, glyph.measure(what)?);
    glyph.draw(dc, what, x + ((at.w - gw) / 2.0).round(), y + ((at.h - gh) / 2.0).round(), f32::MAX)?;
    Ok(at)
}

/// The spot at that point among those painted, and how far across it the point is, 0 to 1 (its
/// round ends are the two ends of the scale).
pub(in crate::bar) fn spot_at(spots: &[(Shape, Spot)], x: f32, y: f32) -> Option<(Spot, f32)> {
    // The last painted is on top: a notification's cross is over its row.
    let (s, spot) = spots.iter().rev().find(|(s, _)| x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h)?;
    Some((*spot, along(*s, x)))
}

pub(in crate::bar) fn along(s: Shape, x: f32) -> f32 {
    ((x - s.x - s.h / 2.0) / (s.w - s.h).max(1.0)).clamp(0.0, 1.0)
}

/// What the panel is made of. Each piece is painted by itself, and only when what it says changes; one
/// that wasn't there comes in, one that is no longer wanted goes, and the rest make room.
#[derive(PartialEq)]
pub(in crate::bar) enum Key {
    /// The time, and the line under it all. Beside it who it greets and the day; or, while the volume is news, that in
    /// their place: one goes up as the other comes from under it, and the time stays as it is.
    Head,
    Greets,
    Loud,
    /// The card of what is playing, and on it: its cover, which goes over the last one; the song, and the app that plays it;
    /// how long it is, and the line of how far along; the buttons, and what the middle one says (it pauses, or plays).
    /// Another takes the place of each.
    Card,
    Cover(Art),
    Song(String, String),
    Mark(String),
    Length(String),
    Along,
    /// (The last two are of an accent: with another, others take their place too. So is the day of the month's.)
    Keys(Color),
    Sign(bool, Color),
    /// Its app's like: whether it is liked, and whether that can be changed now. Another comes through it.
    Own(bool, bool),
    /// So many, one for each that has something to play.
    Dots(usize),
    /// The timers to start; or the one that runs and, by itself, its time: what is painted each second.
    Chips,
    Running,
    /// (What it is and whether it is paused, in words and on its button: another takes the place of each.)
    Doing(String),
    Pause(bool),
    Left,
    Title,
    /// How many they are; what puts them all away; their settings; and what quiets them, by whether they are.
    Many(String),
    Clear,
    Gear,
    /// The way to the mail, in the quick settings.
    Post,
    Quiet(bool),
    /// At the right of a notification's card, while the pointer is on it: what shows all of it, and its cross.
    Tools(u32),
    /// With so many rows of parts: with others, another takes its place.
    Note(u32, usize),
    /// Of a stack of them (`stacks.rs`), by whose they are: the edges of those behind; what unfolds it, by what it says and whether it is; and what is in
    /// its place once its app is turned off.
    Behind(String),
    More(String, String, bool),
    Off(String),
    /// And of one: the arrow that shows all of it, and whether it does.
    Whole(u32, bool),
    /// In blocks of the Start menu, of the timer: its ring; and what starts one.
    Dial(Color),
    Go,
    /// This week; the box to write what there is to do in; and one of those things, done or not: another takes its place.
    Week(Color),
    Write,
    Do(u32, bool),
    /// In one with nothing to tell: that.
    Nothing(&'static str),
    /// The day, with what it stands on; what shows it and puts it away; and what is on that day in the month.
    Daily,
    Unfold,
    Chosen,
    /// The month's arrows, and the days' names; and the month (year, month).
    Frame,
    Names,
    Month(i32, u8, Color),
    /// Under the quick settings: the line between both, what folds the month, and the day, which is all there is of it folded.
    Line,
    Fold,
    Day,
    /// A piece of the big player, and one of the calendar.
    Big(player::What),
    Plan(crate::bar::quick::Planned),
    /// On the card of a notification that has just come (`notice.rs`): who sends it, with how many more wait; and what puts
    /// it away. And what stays seen when the card closes into the pill's line, and from one of the same to the next: the sender's
    /// picture, the title, and the text (and whether that is one line).
    Sender(String, usize),
    Face(String),
    Named(String),
    Said(String, bool),
    Cross,
    /// What copies the code that one brings; and the same once it is copied.
    Copy(u32, bool),
    /// In the notification center of macOS (`center.rs`): the glass under a card, by the notification's id or a number of its own; what is on
    /// a card that is only there; and, while they are chosen, what is over each and the word at the foot.
    Pane(u32),
    Of(lumbak_core::mac::Card),
    Gauge(lumbak_core::mac::Card, usize, bool),
    Veil(lumbak_core::mac::Card, bool, usize),
    Choose(bool),
}

pub(in crate::bar) type Spots = Vec<(Shape, Spot)>;

pub(in crate::bar) struct Part {
    pub key: Key,
    /// What is painted on it.
    pub says: String,
    pub piece: Piece,
    /// Where it goes: from the panel's left and from its top.
    pub x: f32,
    pub y: f32,
    /// What a click on it can land on, from its own top.
    pub spots: Spots,
    /// The box to answer in, of a notification that has one.
    pub answer: Option<Answer>,
    /// What moves on the line of what is playing.
    pub along: Option<Along>,
    /// The volume's line and number, in the head.
    loud: Option<Loud>,
    /// The timer's ring, or that of a card of the notification center, and how full it is.
    pub ring: Option<(Level, Ring)>,
    /// On a notification's card: when it came, in words; and once all of it has been asked for, what shows more or less of it.
    when: Option<(String, Surface)>,
    pub whole: Option<Whole>,
    pub pane: Option<crate::bar::main_pill::center::Pane>,
    /// The day that is shown in the place of what is over the month.
    pub daily: Option<Box<crate::bar::quick::Daily>>,
    pub new: bool,
    pub way: Way,
}

/// A notification's card that can be all of it: painted whole, behind what shows so much. And its text, on a line and on all it takes: one goes
/// through the other.
pub(in crate::bar) struct Whole {
    pub sash: Sash,
    pub high: f32,
    open: bool,
    text: Option<(String, [Surface; 2])>,
}

/// It is of what plays: on the card, and goes across with it.
pub(in crate::bar) fn on_card(key: &Key) -> bool {
    matches!(key, Key::Cover(_) | Key::Song(..) | Key::Mark(_) | Key::Length(_) | Key::Along | Key::Keys(_) | Key::Sign(..) | Key::Own(..))
}

/// How one comes or goes, if not as the rest of its kind.
#[derive(Clone, Copy, Default)]
pub(in crate::bar) enum Way {
    #[default]
    Own,
    /// From so far over the foot, on the panel's own swing; in the place of another, over it; and it is on its way already, and fades in so many ms.
    From(f32),
    Over,
    Back(u32),
    /// It is on what comes, and seen already.
    Faced,
}

/// The volume in the head: its line and its number. The compositor moves both: a step paints nothing.
struct Loud {
    rail: Rail,
    figures: Digits,
}

/// The panel: its pieces as last shown, standing on the pill's foot.
pub(in crate::bar) struct Pieces {
    pub stand: Stand,
    pub parts: Vec<Part>,
    /// The card of what is playing, where there is one.
    pub deck: Option<Deck>,
    /// Rings when the time played says another second (`song.rs`); 0 with nothing to count.
    pub timer: usize,
    /// When something else in it is due (a line of the big player's lyrics).
    pub due: Option<Instant>,
    pub size: (f32, f32),
    /// The room the Start menu takes of it, over the head and under the month, px (`Bar::start_room`).
    pub over: f32,
    pub under: f32,
    /// The stacks of notifications as last shown; whose are unfolded, in the order they were; and how much higher the panel is for that,
    /// and whether it grew up (`stacks.rs`).
    pub piles: Vec<crate::bar::main_pill::stacks::Pile>,
    pub unfolded: Vec<String>,
    pub grown: (f32, bool),
    /// The notifications of which all shows, in the order they were opened, and the one that is to be; and the one the pointer is on.
    pub whole: Vec<u32>,
    pub asked: Option<u32>,
    pub near: Option<u32>,
    /// Under the pointer, over what a click would land on; and that.
    light: Plate,
    hot: Option<Spot>,
}

/// A panel being told again: the pieces it had, and those it has now.
pub(in crate::bar) struct Told<'a> {
    pub stand: &'a Stand,
    pub old: Vec<Part>,
    pub parts: Vec<Part>,
}

impl Told<'_> {
    /// The piece `key` at that place, of that size: the one there was, painted again only if it says
    /// something else now.
    pub fn show(&mut self, key: Key, at: (f32, f32), size: (f32, f32), says: String, draw: &mut dyn FnMut(&Context, &mut Spots) -> Result<()>) -> Result<()> {
        self.shows(None, key, at, size, says, draw)
    }

    /// The same on another piece, if it isn't there yet.
    pub fn show_on(&mut self, on: &Piece, key: Key, at: (f32, f32), size: (f32, f32), says: String, draw: &mut dyn FnMut(&Context, &mut Spots) -> Result<()>) -> Result<()> {
        self.shows(Some(on), key, at, size, says, draw)
    }

    fn shows(&mut self, on: Option<&Piece>, key: Key, (x, y): (f32, f32), (w, h): (f32, f32), says: String, draw: &mut dyn FnMut(&Context, &mut Spots) -> Result<()>) -> Result<()> {
        let mut part = match self.old.iter().position(|p| p.key == key) {
            Some(i) => Part { x, y, new: false, way: Way::Own, ..self.old.swap_remove(i) },
            None => Part { key, says: String::new(), piece: on.map_or_else(|| self.stand.piece(w as u32, h as u32), |on| self.stand.within(on, w as u32, h as u32))?, x, y, spots: Vec::new(), answer: None, along: None, loud: None, ring: None, when: None, whole: None, pane: None, daily: None, new: true, way: Way::Own },
        };
        if part.new || part.says != says {
            part.spots.clear();
            part.piece.surface.resize(w as u32, h as u32)?;
            part.piece.surface.paint(|dc| draw(dc, &mut part.spots))?;
            part.says = says;
        }
        self.parts.push(part);
        Ok(())
    }
}

/// What a click can land on in those, from the panel's top.
pub(in crate::bar) fn spots_of(parts: &[Part]) -> Spots {
    parts.iter().flat_map(|p| p.spots.iter().map(|(s, spot)| (Shape { x: s.x + p.x, y: s.y + p.y, ..*s }, *spot))).collect()
}

/// Those of the last time; `opening`, without the cards that were unfolded: they begin again as the rest.
pub(in crate::bar) fn kept(mut old: Vec<Part>, opening: bool) -> Vec<Part> {
    old.retain(|p| !opening || p.whole.is_none());
    old
}

/// How far the month shown now comes from, where another was: a later one from the right, an earlier one from the left,
/// and from nowhere the same one in another accent.
pub(in crate::bar) fn turned(old: &[Part], shown: (i32, u8), by: f32) -> f32 {
    match old.iter().find_map(|p| if let Key::Month(year, month, _) = p.key { Some((year, month)) } else { None }) {
        Some(was) if was == shown => 0.0,
        Some(was) if was > shown => -by,
        _ => by,
    }
}

fn month_comes(month: &Surface, way: f32) -> Result<()> {
    if way == 0.0 { month.enter(0.0, 0.0) } else { month.enter_after(15, way, 0.0) }
}

/// (The two are seen together for a moment: that is what tells the way.)
fn month_goes(month: &Surface, way: f32) -> Result<()> {
    if way == 0.0 { month.leave() } else { month.exit(-way, 0.0).and(month.fade(0.0)) }
}

/// What of the panel fits in `room` px of a screen, besides the `rest`, which always shows: how many of the
/// notifications (`notes` says how high each is, and `title` what is over them all), and whether the `month`. The month
/// goes when there is no place for it and one of them.
fn fits(room: f32, rest: f32, notes: &[f32], title: f32, month: f32) -> (usize, bool) {
    let high = |n: usize| if n == 0 { 0.0 } else { title + notes[..n].iter().sum::<f32>() };
    let most = |room: f32| (1..=notes.len()).rev().find(|n| rest + high(*n) <= room);
    match most(room - month) {
        Some(n) => (n, true),
        None if notes.is_empty() => (0, rest + month <= room),
        None => (most(room).unwrap_or(0), false),
    }
}

pub(in crate::bar) fn image(dc: &Context, p: &Icon, x: f32, y: f32, side: f32) -> Result<()> {
    let scale = (side / p.w.max(p.h) as f32).min(1.0);
    let (w, h) = ((p.w as f32 * scale).round(), (p.h as f32 * scale).round());
    picture(dc, &p.bgra, (p.w, p.h), (x + ((side - w) / 2.0).round(), y + ((side - h) / 2.0).round()), (w, h))
}

/// Those there are now go to their places as `swing` says, counted from `high` px over the foot, and the new ones come in: what needs
/// room, `after` px from there, and another month `way` px from its side.
pub(in crate::bar) fn comes(parts: &[Part], old: &[Part], high: f32, how: (Swing, f32, f32), px: impl Fn(f32) -> f32) -> Result<()> {
    come(parts, old, high, how, &px)
}

/// (Once in the program, and not once for each panel.)
fn come(parts: &[Part], old: &[Part], high: f32, (swing, after, way): (Swing, f32, f32), px: &dyn Fn(f32) -> f32) -> Result<()> {
    let new = |key: Key| parts.iter().any(|p| p.new && p.key == key);
    let (card, title) = (new(Key::Card), new(Key::Title));
    // (What was there before the day comes back once that has mostly gone.)
    let day = old.iter().any(|p| p.key == Key::Daily);
    for p in parts {
        if let (true, Way::From(up)) = (p.new, p.way) {
            p.piece.put(p.x, up)?;
            p.piece.go(p.x, high - p.y, swing)?;
            p.pane.as_ref().map_or_else(|| p.piece.surface.enter(0.0, 0.0), |pane| pane.glass.appear())?;
        } else if p.new {
            p.piece.put(p.x, high - p.y)?;
            if let Some(pane) = &p.pane {
                pane.glass.appear()?;
                continue;
            }
            match p.key {
                _ if matches!(p.way, Way::Faced) => {}
                Key::Tools(_) => {} // (unseen until the pointer is on its card)
                _ if day && !matches!(p.key, Key::Month(..)) => p.piece.surface.enter_after(100, 0.0, 0.0)?,
                _ if matches!(p.way, Way::Over) => p.piece.surface.enter(0.0, -px(10.0))?,
                // These need room: they wait until what is over them has mostly left it, and follow it.
                Key::Card | Key::Title | Key::Note(..) | Key::Daily => p.piece.surface.enter_after(100, 0.0, after)?,
                Key::Many(_) | Key::Clear | Key::Gear | Key::Post | Key::Quiet(_) if title => p.piece.surface.enter_after(100, 0.0, after)?,
                // (And all that is on the card with it.)
                Key::Dots(_) if card => p.piece.surface.enter_after(100, 0.0, after)?,
                _ if card && on_card(&p.key) => p.piece.surface.enter_after(100, 0.0, after)?,
                Key::Cover(_) => match old.iter().find(|o| matches!(o.key, Key::Cover(_))) {
                    Some(last) => {
                        last.piece.go(p.x, high - p.y, swing)?;
                        p.piece.surface.cross(&last.piece.surface, 260)?;
                    }
                    None => p.piece.surface.enter(0.0, 0.0)?,
                },
                Key::Month(..) => month_comes(&p.piece.surface, way)?,
                // The volume comes from under who it greets, who come back from over it.
                Key::Loud => p.piece.surface.enter(0.0, px(10.0))?,
                Key::Greets => p.piece.surface.enter(0.0, -px(10.0))?,
                // The rest take the place of another.
                _ => p.piece.surface.enter(0.0, 0.0)?,
            }
        } else {
            p.piece.go(p.x, high - p.y, swing)?;
        }
    }
    Ok(())
}

/// And one that is no more goes. `card`: what is playing has just come; `stays`: something is.
pub(in crate::bar) fn goes(p: &Part, card: bool, stays: bool, way: f32, px: impl Fn(f32) -> f32) -> Result<()> {
    let up = px(10.0);
    go(p, card, stays, way, up)
}

fn go(p: &Part, card: bool, stays: bool, way: f32, up: f32) -> Result<()> {
    if let Some(pane) = &p.pane {
        return pane.glass.fade(0.0);
    }
    if let Way::Back(ms) = p.way {
        return lumbak_compose::leave_in(p.piece.surface.visual(), ms);
    }
    match p.key {
        // (Seen through the one that crosses it, if the card stays.)
        Key::Cover(_) if !card && stays => Ok(()),
        Key::Month(..) => month_goes(&p.piece.surface, way),
        Key::Greets => p.piece.surface.exit(0.0, -up),
        Key::Loud => p.piece.surface.exit(0.0, up),
        _ => p.piece.surface.leave(),
    }
}

impl Pieces {
    pub fn new(painter: &Painter, scale: f32) -> Result<Self> {
        Self::of(painter, (WIDE * scale).round())
    }

    /// For something else than a panel, `wide` px.
    pub fn of(painter: &Painter, wide: f32) -> Result<Self> {
        let stand = Stand::new(painter, wide)?;
        let light = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 0.0, h: 0.0, r: 0.0 }, Color { A: 22, ..WHITE })?;
        light.visual().SetOpacity(0.0)?;
        stand.visual().Children()?.InsertAtTop(light.visual())?;
        Ok(Pieces { stand, parts: Vec::new(), deck: None, timer: 0, due: None, size: (1.0, 1.0), over: 0.0, under: 0.0, piles: Vec::new(), unfolded: Vec::new(), grown: (0.0, false), whole: Vec::new(), asked: None, near: None, light, hot: None })
    }

    /// What is under the pointer is lit so, on another ground.
    pub fn lit_by(&self, tint: Color) -> Result<()> {
        self.light.tint_now(tint)
    }

    /// Where the light goes for `spot` of those (`Bar::spots`): they count from the panel's top, and it from its foot.
    fn lit(&self, spots: &[(Shape, Spot)], spot: Spot) -> Option<Shape> {
        spots.iter().rev().find(|(_, s)| *s == spot).map(|(at, _)| Shape { y: at.y - self.size.1, ..*at })
    }

    /// The pointer is on `spot` of those, or on none: the light goes there. (The line of what is playing and a box
    /// to write in show by themselves that they have it.)
    pub fn point(&mut self, spots: &[(Shape, Spot)], spot: Option<Spot>) -> Result<()> {
        // (On a card, its keys come where it says when it came.)
        // (The key of a stack is on one of its cards.)
        let near = spot.and_then(|spot| if let Spot::Group(id) = spot { self.piles.iter().find_map(|p| p.key_on(id, self.grown.1)) } else { card_of(spot) });
        let was = std::mem::replace(&mut self.near, near);
        self.parts.iter().filter_map(|p| p.daily.as_ref()).try_for_each(|day| day.near(spot))?;
        if was != near {
            for part in &self.parts {
                match (&part.key, &part.when) {
                    (Key::Tools(id), _) if [was, near].contains(&Some(*id)) => part.piece.surface.fade(if near == Some(*id) { 1.0 } else { 0.0 })?,
                    (Key::Note(id, _), Some((_, when))) if [was, near].contains(&Some(*id)) => when.fade(if near == Some(*id) { 0.0 } else { 1.0 })?,
                    _ => {}
                }
            }
        }
        let spot = spot.filter(|s| !matches!(s, Spot::Seek | Spot::Answer(_) | Spot::Bring | Spot::App(_) | Spot::Verses | Spot::Ground | Spot::Plan(Does::Write)));
        if spot == self.hot {
            return Ok(());
        }
        if let Some(at) = spot.and_then(|s| self.lit(spots, s)) {
            // (It was out: it appears there.)
            if self.hot.is_some() { self.light.go(at)? } else { self.light.put(at)? }
        }
        if spot.is_some() != self.hot.is_some() {
            self.light.fade(if spot.is_some() { 1.0 } else { 0.0 })?;
        }
        self.hot = spot;
        Ok(())
    }

    /// What the light is on.
    #[cfg(test)]
    pub fn lights(&self) -> Option<Spot> {
        self.hot
    }

    /// It has those parts now, which go to their places on `swing`. The light is over everything; and it goes out if what it was on is no longer there.
    pub fn relight(&mut self, parts: &[Part], spots: &[(Shape, Spot)], swing: Swing) -> Result<()> {
        if parts.iter().any(|p| p.new) {
            let all = self.stand.visual().Children()?;
            all.Remove(self.light.visual())?;
            all.InsertAtTop(self.light.visual())?;
        }
        let Some(spot) = self.hot else { return Ok(()) };
        let was = self.light.to();
        match self.lit(spots, spot) {
            Some(at) if at == was => Ok(()),
            // (A card, as it opens or makes room for another.)
            Some(at) if card_of(spot).is_some() => self.light.go_as(at, swing),
            // (The same place, with something longer or shorter in it: the name of another month.)
            Some(at) if (at.x, at.y, at.h) == (was.x, was.y, was.h) => self.light.go(at),
            _ => self.point(spots, None),
        }
    }

    /// The box to answer that notification in.
    pub fn answer(&mut self, id: u32) -> Option<&mut Answer> {
        self.parts.iter_mut().find(|p| matches!(p.key, Key::Note(of, _) if of == id) || id == TODO && p.key == Key::Write)?.answer.as_mut()
    }
}

impl Bar {
    /// How big the panel is now, px.
    pub(in crate::bar) fn home_size(&self) -> (f32, f32) {
        // (A list of the Start menu's may be in its place.)
        let high = self.start.as_ref().filter(|s| s.panel() == Panel::Home).and_then(|s| s.instead());
        (self.home.size.0, high.unwrap_or(self.home.size.1))
    }

    /// How wide it is, whatever it shows, and from its side to what it says.
    pub(in crate::bar) fn home_wide(&self) -> (f32, f32) {
        (self.px(WIDE), self.px(EDGE))
    }

    /// How round the card of a notification is.
    pub(in crate::bar) fn card_round(&self) -> f32 {
        self.px(if self.is_menu() { crate::bar::main_pill::center::ROUND } else { ROUND }) * self.soft()
    }

    /// How big the clock's panel is.
    pub(in crate::bar) fn dates_size(&self) -> (f32, f32) {
        self.dates.size
    }

    /// How high the month is, whichever it is: room for six weeks, for its arrows to stay under the pointer.
    pub(in crate::bar) fn month_high(&self) -> f32 {
        self.px(MONTH + DAYS) + self.px(WEEK) * 6.0
    }

    /// The month, as wide as `inner` from `edge` and from `y` down, with weeks so high: earlier, later and the days' names, which stay; its name (a click goes back to
    /// today) and its days, which are another piece for each month.
    pub(in crate::bar) fn month(&self, home: &Home, at: (f32, f32, f32), week: f32, head: Option<Head>, told: &mut Told) -> Result<()> {
        self.month_of(&Days { today: home.today, shown: home.shown, name: home.month, days: home.days, big: false }, at, week, head, told)
    }

    /// How big the box of a day is.
    pub(in crate::bar) fn day_side(&self, (cell, week): (f32, f32), big: bool) -> f32 {
        self.px(if big { 38.0 } else { 32.0 }).min(week - self.px(2.0)).min(cell)
    }

    /// Each day is a way to the calendar, and has a dot under it if it has something, or two.
    pub(in crate::bar) fn month_of(&self, of: &Days, (edge, y, inner): (f32, f32, f32), week: f32, head: Option<Head>, told: &mut Told) -> Result<()> {
        let (scale, soft, accent) = (self.screen.scale, self.soft(), self.accent(false));
        let px = |v: f32| (v * scale).round();
        let (wide, face, dim) = (edge + inner, &self.face, &self.dim);
        let cell = (inner / 7.0).floor();
        let middle = |dc: &Context, text: &Text, s: &str, x: f32, y: f32, h: f32| -> Result<()> {
            let (tw, th) = text.measure(s)?;
            text.draw(dc, s, x + ((cell - tw) / 2.0).round(), y + ((h - th) / 2.0).round(), f32::MAX)
        };
        let (side, name) = (self.day_side((cell, week), of.big), if of.big { &self.title } else { face });
        let inset = |room: f32| ((room - side) / 2.0).round();
        let head = head.unwrap_or(Head { name: if of.big { edge + inset(cell) } else { edge }, under: false });
        let [earlier, later, back] = if of.big { [Does::Earlier, Does::Later, Does::Today].map(Spot::Plan) } else { [Spot::Earlier, Spot::Later, Spot::Today] };
        let arrows = edge + inner - px(72.0);
        // From `y`: its name and the arrows, the days' names, and the first week.
        let (top, names, first) = if head.under { (px(DAYS) + week * 6.0, 0.0, px(DAYS)) } else { (0.0, px(MONTH), px(MONTH + DAYS)) };
        told.show(Key::Frame, (0.0, y + top), (wide, px(MONTH)), String::new(), &mut |dc, spots| {
            spots.push((sign(dc, &self.glyph, scale, arrows, -px(2.0), "\u{E76B}")?, earlier));
            spots.push((sign(dc, &self.glyph, scale, arrows + px(38.0), -px(2.0), "\u{E76C}")?, later));
            Ok(())
        })?;
        told.show(Key::Names, (0.0, y + names), (wide, px(DAYS)), String::new(), &mut |dc, _| {
            of.days.iter().enumerate().try_for_each(|(i, day)| middle(dc, dim, day, edge + cell * i as f32, 0.0, px(DAYS)))
        })?;
        let faint = |pen: &Text, a: u8| pen.tinted(Color { A: a, ..pen.colour() });
        let (ink, light) = (accent::ink(accent, accent::WORDS), self.accent(true));
        let (today, weekend, outside) = (face.tinted(ink), faint(face, 200), if of.big { faint(face, 100) } else { dim.clone() });
        let (year, month) = of.shown;
        let weeks = if of.big { month::six(year, month, First::Monday, of.today).to_vec() } else { month::grid(year, month, First::Monday, of.today) };
        let marks = crate::feeds::plan::marks(weeks[0][0].date);
        told.show(Key::Month(year, month, accent), (0.0, y), (wide, px(MONTH + DAYS) + week * 6.0), format!("{:?} {week} {marks:?}", of.today), &mut |dc, spots| {
            // (Its light has as much at each side of it.)
            let ((long, tall), high, pad) = (name.measure(of.name)?, px(MONTH - 4.0), px(9.0));
            let long = long.ceil();
            spots.push((Shape { x: head.name - pad, y: top, w: (long + 2.0 * pad).min(arrows - head.name), h: high, r: high / 2.0 * soft }, back));
            name.draw(dc, of.name, head.name, top + if of.big { ((high - tall) / 2.0).round() } else { px(6.0) }, arrows - head.name - px(4.0))?;
            for (row, days) in weeks.iter().enumerate() {
                for (i, day) in days.iter().enumerate() {
                    let (x, y) = (edge + cell * i as f32, first + week * row as f32);
                    let own = Shape { x: x + inset(cell), y: y + inset(week), w: side, h: side, r: px(11.0) * soft };
                    if day.today {
                        fill(dc, own, accent)?;
                    }
                    middle(dc, if day.today { &today } else if day.outside { &outside } else if i > 4 { &weekend } else { face }, &day.date.day.to_string(), x, y, week)?;
                    let (many, dot) = (f32::from(marks[row * 7 + i]), px(4.0));
                    let colour = if day.today { ink } else if day.outside || day.date < of.today { Color { A: 110, ..light } } else { light };
                    let (from, down) = (own.x + ((side - many * dot - (many - 1.0) * px(2.0)) / 2.0).round(), px(11.0).min(side / 2.0 - dot - px(2.0)).round());
                    for n in 0..marks[row * 7 + i] {
                        fill(dc, Shape { x: from + f32::from(n) * (dot + px(2.0)), y: y + (week / 2.0).round() + down, w: dot, h: dot, r: dot / 2.0 }, colour)?;
                    }
                    spots.push((own, Spot::Plan(Does::Day(day.date))));
                }
            }
            Ok(())
        })
    }

    /// The month is the clock's and not the main pill's: by itself, or under the quick settings where the clock is joined to them. (A flat bar's clock has a
    /// calendar of its own.)
    pub(in crate::bar) fn month_apart(&self) -> bool {
        self.chosen.calendar_on_clock && !self.flat()
    }

    /// What the clock's panel is made of, or that of the notifications' own pill.
    pub(in crate::bar) fn aside_of(&mut self, panel: Panel) -> &mut Pieces {
        if panel == Panel::Month { &mut self.dates } else { &mut self.news.pieces }
    }

    /// The clock's panel, or that of the notifications' own pill, shows what of `home` is there and not in the main pill's: the
    /// notifications, as many as there is room for, and under them the month, which is always as high. Told before it opens,
    /// and while it is open. (Any other panel: nothing.)
    pub fn aside(&mut self, painter: &Painter, panel: Panel, home: &Home, icons: &mut Icons) -> Result<()> {
        if !matches!(panel, Panel::Month | Panel::Widget(Widget::Notes)) {
            return Ok(());
        }
        if self.centered(panel) {
            return self.center(painter, home, icons);
        }
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (edge, air, wide) = (px(EDGE), px(EDGE - 6.0), px(WIDE));
        let (inner, tall, dates) = (wide - 2.0 * edge, self.month_high(), panel == Panel::Month);
        // (Joined, the month is under the quick settings.)
        // The day may be there, over the month in the place of all the rest or under it.
        let day = self.day_in(panel);
        let over = day.filter(|day| !day.under);
        let (news, calendar) = ((!dates || self.news_in() == News::Clock) && over.is_none(), dates && self.month_apart() && !self.joined());
        let (gap, mut piles) = (px(6.0), if news { self.piles(panel, home, MANY) } else { Vec::new() });
        let mut tops = news && self.tops(panel, home, !piles.is_empty());
        let highs: Vec<f32> = piles.iter().map(|p| self.pile_high(p) + gap).collect();
        if self.open != Some(panel) && calendar {
            self.joint.as_left();
        }
        let mut bare = 2.0 * air + day.filter(|day| day.under).map_or(0.0, |day| day.high) + if tops && piles.is_empty() { px(HEADS) } else { 0.0 };
        let one = self.one_whole(&piles, home, inner)?;
        let (some, month) = fits(self.tallest(), bare + one, &highs, px(HEADS), if calendar { tall + px(8.0) } else { 0.0 });
        // Folded it leaves its room to the notifications, but where they are over what folds it: it would go from under the pointer.
        let shut = calendar && self.joint.folded();
        let line = if shut { px(MONTH) } else { tall };
        let kept_high = if self.screen.hangs() { tall } else { line };
        let some = if month && kept_high < tall { fits(self.tallest(), bare + one, &highs, px(HEADS), kept_high + px(8.0)).0 } else { some };
        piles.truncate(some);
        let month = calendar && (month || some == 0);
        // (Over the month only if there is room for both, and where Windows lets us know.)
        let knows = piles.is_empty() && news && home.quiet.is_some();
        let fits = |more: f32| !month || bare + kept_high + more <= self.tallest();
        let heads = if knows && !tops && fits(px(HEADS)) { px(HEADS) } else { 0.0 };
        let says = piles.is_empty() && (!month || knows && fits(heads + px(NOTE + 8.0)));
        let none = if !says { 0.0 } else { px(if month { NOTE + 8.0 } else { NOTE }) };
        (tops, bare) = (tops || heads > 0.0, bare + heads);
        if dates {
            self.joint.aside = month;
        }
        // How high it is with every stack folded; and the room that leaves is for those that aren't.
        let after = |month: bool| if month { px(8.0) } else { -gap };
        let folded = bare + if month { kept_high } else { 0.0 } + if piles.is_empty() { none } else { px(HEADS) + highs[..some].iter().sum::<f32>() + after(month) };
        let grown = self.pieces(panel).grown;
        // (With the day in their place, the stacks wait as they were.)
        if over.is_none() {
            self.give_room(panel, home, &mut piles, (wide, folded), gap)?;
        }

        let opening = self.open != Some(panel);
        let old = kept(std::mem::take(&mut self.aside_of(panel).parts), opening);
        let mut told = Told { stand: if dates { &self.dates.stand } else { &self.news.pieces.stand }, old, parts: Vec::new() };
        let (mut y, mut can) = (over.map_or(air, |day| day.high), None);
        if tops {
            self.news((edge, y, inner), Top::Day(home.date, home.notes.len()), (home.quiet, piles.iter().any(|p| !p.is_off())), &mut told)?;
            y += px(HEADS);
        }
        if !piles.is_empty() {
            y = self.show_piles((painter, panel), home, &piles, icons, ((edge, y, inner), gap), &mut told)? + after(month);
        } else if says {
            self.no_news((edge, y, inner), home.quiet.filter(|_| !tops), &mut told)?;
            y += none;
        }
        if month {
            // (The day is over the notifications already.)
            self.folding_month(home, (edge, y, inner), px(WEEK), if tops { home.month } else { home.date }, &mut told)?;
            if !shut {
                can = self.day_beside(panel, home, (edge, y, inner), air, !self.screen.hangs(), &mut told)?;
            }
            y += line + day.filter(|day| day.under).map_or(0.0, |day| day.high);
        }
        let Told { old, parts, .. } = told;
        self.day_is(can, home);
        self.aside_is(painter, (panel, home), (old, parts), (piles, grown), (wide, y + air))
    }

    /// Such a panel is those parts now, where it was the `old` ones, and of that size; its stacks had `grown` so much.
    pub(in crate::bar) fn aside_is(&mut self, painter: &Painter, (panel, home): (Panel, &Home), (mut old, mut parts): (Vec<Part>, Vec<Part>), (piles, grown): (Vec<crate::bar::main_pill::stacks::Pile>, (f32, bool)), (wide, high): (f32, f32)) -> Result<()> {
        let (scale, opening) = (self.screen.scale, self.open != Some(panel));
        let px = move |v: f32| (v * scale).round();
        self.boxes(painter, home, &mut parts, opening)?;
        self.day_told(painter, &mut parts)?;

        let spots = spots_of(&parts);
        let pieces = self.aside_of(panel);
        let moved = grown != pieces.grown;
        let was = std::mem::replace(&mut pieces.size, (wide, high)).1;
        self.spots = spots;
        if panel != Panel::Month {
            self.widgets[Widget::Notes as usize].size = (wide, high);
        }
        if opening {
            // Nobody sees it: everything is in its place, and what is gone is dropped.
            self.panes(&parts, None)?;
            let spots = std::mem::take(&mut self.spots);
            let pieces = self.aside_of(panel);
            pieces.relight(&parts, &spots, Swing::alone())?;
            (pieces.parts, pieces.piles) = (parts, piles);
            pieces.stand.tall(high, None)?;
            pieces.parts.iter().try_for_each(|p| p.piece.put(p.x, high - p.y))?;
            self.spots = spots;
            let parts = std::mem::take(&mut self.aside_of(panel).parts);
            let turned = self.unfolds(&parts, &[], true);
            self.aside_of(panel).parts = parts;
            return turned;
        }
        // (With the glass as it was, its last swing is one of long ago: what is moved by that would begin again from where it was then.)
        let swing = if was != high || moved {
            self.lay()?;
            self.glass_of(panel).swing()
        } else {
            Swing::alone()
        };
        let (swing, way) = (swing, crate::bar::row::joined::turns(&old, &parts, home.shown, px(40.0)));
        self.slides(&piles, &mut parts, &mut old, high, swing)?;
        self.panes(&parts, Some(swing))?;
        let after = self.edgeward(if high > was { px(10.0) } else { -px(10.0) });
        let spots = std::mem::take(&mut self.spots);
        let pieces = self.aside_of(panel);
        pieces.relight(&parts, &spots, swing)?;
        pieces.stand.tall(high, Some(swing))?;
        self.spots = spots;
        comes(&parts, &old, high, (swing, after, way), px)?;
        self.unfolds(&parts, &old, false)?;
        let writes = parts.iter().any(|p| p.key == Key::Write);
        let pieces = self.aside_of(panel);
        (pieces.parts, pieces.piles) = (parts, piles);
        for p in old {
            goes(&p, false, false, way, px)?;
            self.bin(p);
        }
        self.keep_draft(painter, |id| id == TODO && writes || home.notes.iter().any(|n| n.0 == id))
    }

    /// That there are none, on a card as one of them would have; and whether they are `quiet`, where nothing over it says so.
    fn no_news(&self, (edge, y, inner): (f32, f32, f32), quiet: Option<bool>, told: &mut Told) -> Result<()> {
        let (px, what) = (|v: f32| self.px(v), crate::say("No new notifications", "No hay notificaciones nuevas"));
        let ((_, th), (_, line), room) = (self.face.measure(what)?, self.dim.measure("0")?, inner - px(WORDS + INSET));
        let top = ((px(NOTE) - th - if quiet.is_some() { line } else { 0.0 }) / 2.0).round();
        told.show(Key::Nothing(what), (edge, y), (inner, px(NOTE)), format!("{top}"), &mut |dc, _| {
            fill(dc, Shape { x: 0.0, y: 0.0, w: inner, h: px(NOTE), r: px(ROUND) * self.soft() }, RAISED)?;
            sign(dc, &self.glyph, self.screen.scale, px(INSET + 3.0), px(INSET + 4.0), "\u{EA8F}")?;
            self.face.draw(dc, what, px(WORDS), top, room)
        })?;
        // (Another line takes the place of this one, and the card stays.)
        let Some(quiet) = quiet else { return Ok(()) };
        let says = hushed(quiet);
        told.show(Key::Many(says.into()), (edge + px(WORDS), y + top + th), (room, line.ceil()), String::new(), &mut |dc, _| self.dim.draw(dc, says, 0.0, 0.0, room))
    }

    /// What is beside the cover on a card so wide: from its left, and how wide.
    pub(in crate::bar) fn song_beside(&self, inner: f32) -> (f32, f32) {
        let (px, covers) = (|v: f32| self.px(v), inner >= self.px(COVERS));
        let x = px(AIR) + if covers { px(COVER) + px(BESIDE) } else { 0.0 };
        (x, inner - px(if covers { BESIDE } else { AIR }) - x)
    }

    /// What is on the card of what is playing, on its `face` (`sources.rs`). Where it is too narrow for all, without the cover.
    pub(in crate::bar) fn song_face(&self, painter: &Painter, home: &Home, icons: &mut Icons, (edge, y, inner): (f32, f32, f32), told: &mut Told, on: &Piece) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let soft = self.soft();
        let (face, dim, glyph, accent) = (&self.face, &self.dim, &self.glyph, self.accent(false));
        let covers = inner >= px(COVERS);
        let sign = |dc: &Context, x: f32, y: f32, what: &str| sign(dc, glyph, scale, x, y, what);
        // What is playing: its cover or what stands for it, and beside it its name, how far along it is, and its buttons.
        let Some(track) = home.track else { return Ok(()) };
        let icon = if home.cover.is_none() { icons.get(&track.app, px(APP) as u32) } else { None };
        let (side, art) = (px(COVER), Art::of(&track.app, home.cover, icon.is_some()));
        if covers {
            told.show_on(on, Key::Cover(art.clone()), (edge + px(AIR), y + px(AIR)), (side, side), String::new(), &mut |dc, _| {
                art.paint(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: px(12.0) * soft }, icon, px(APP), &Text::glyphs(painter, px(34.0), Color { A: 190, ..WHITE })?)
            })?;
        }
        let (x, long) = self.song_beside(inner);
        let (x, dots) = (edge + x, self.dots_room(home));
        // (Where the cover is the app's icon already, it isn't said twice.)
        let mark = match art {
            // (And with several it is what tells them apart.)
            Art::Picture(_) if covers || dots > 0.0 => icons.get(&track.app, px(SMALL) as u32),
            _ => None,
        };
        let ((_, th), room) = (face.measure(&track.title)?, long - if mark.is_some() { px(SMALL + 10.0) } else { 0.0 });
        let song = (px(LINE) - px(REACH) / 2.0 - px(AIR)).max(1.0);
        told.show_on(on, Key::Song(track.title.clone(), track.artist.clone()), (x, y + px(AIR)), (long, song), format!("{room} {dots}"), &mut |dc, _| {
            // (With no artist, the name in the middle of the room of both.)
            let top = if track.artist.is_empty() { ((song - th) / 2.0).round() } else { 0.0 };
            face.draw(dc, &track.title, 0.0, top, room)?;
            dim.draw(dc, &track.artist, 0.0, th, long - dots)
        })?;
        if let Some(icon) = mark {
            told.show_on(on, Key::Mark(track.app.clone()), (x + long - px(SMALL), y + px(AIR) + ((th - px(SMALL)) / 2.0).round()), (px(SMALL), px(SMALL)), String::new(), &mut |dc, _| image(dc, icon, 0.0, 0.0, px(SMALL)))?;
        }
        if let Some(played) = &home.played {
            let (length, middle) = (figures(played.length), px(REACH) / 2.0);
            let (lw, lh) = dim.measure(&length)?;
            told.show_on(on, Key::Length(length.clone()), (x + long - lw, y + px(LINE) + px(TIMES)), (lw, lh), String::new(), &mut |dc, _| dim.draw(dc, &length, 0.0, 0.0, f32::MAX))?;
            // (What moves on it is on it: `Along`.)
            told.show_on(on, Key::Along, (x, y + px(LINE) - middle), (long, middle + px(TIMES) + lh), played.seeks.to_string(), &mut |_, spots| {
                if played.seeks {
                    spots.push((Shape { x: 0.0, y: 0.0, w: long, h: px(REACH), r: 0.0 }, Spot::Seek));
                }
                Ok(())
            })?;
        }
        // The buttons, in the middle: between the two times, or of all there is under the name.
        let (key, step) = (px(KEY), px(KEY) + px(APART));
        let at = (x + ((long - key - 2.0 * step) / 2.0).round(), y + px(if home.played.is_some() { KEYS.0 } else { KEYS.1 }));
        told.show_on(on, Key::Keys(accent), at, (key + 2.0 * step, key), String::new(), &mut |dc, spots| {
            drop_of_glass(dc, Shape { x: step, y: 0.0, w: key, h: key, r: key / 2.0 * soft }, accent, px(1.0))?;
            spots.push((Shape { x: step, y: 0.0, w: key, h: key, r: key / 2.0 * soft }, Spot::Play));
            spots.push((sign(dc, 0.0, px(1.0), "\u{E892}")?, Spot::Previous));
            spots.push((sign(dc, 2.0 * step, px(1.0), "\u{E893}")?, Spot::Next));
            Ok(())
        })?;
        let ink = &glyph.tinted(accent::ink(accent, accent::SIGNS));
        told.show_on(on, Key::Sign(track.playing, accent), (at.0 + step, at.1), (key, key), String::new(), &mut |dc, _| self::sign(dc, ink, scale, 0.0, px(1.0), if track.playing { "\u{E769}" } else { "\u{E768}" }).map(|_| ()))?;
        // And after them its app's own. They stay where they are: it is in what they leave free.
        // ponytail: not where the length needs that room (an hour or more), nor in a block that narrow. The big player has it always.
        if let Some((own, liked)) = home.own.and_then(|own| Some((own, own.like?))) {
            let length = home.played.map_or(Ok(0.0), |played| dim.measure(&figures(played.length)).map(|size| size.0))?;
            let (left, box_of) = (at.0 + 3.0 * step, Shape { x: 0.0, y: px(1.0), w: key, h: px(32.0), r: px(16.0) });
            if left + key - px(8.0) + length <= x + long {
                told.show_on(on, Key::Own(liked, own.on), (left, at.1), (key, key), String::new(), &mut |dc, spots| {
                    spots.push((box_of, Spot::Own));
                    peek_controls::heart(dc, glyph, (liked, own.on), box_of)
                })?;
            }
        }
        Ok(())
    }

    /// The timers there are to start, or the one that runs, in the same way.
    fn timers(&self, home: &Home, (edge, y, inner): (f32, f32, f32), told: &mut Told) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let soft = self.soft();
        let (face, dim, title, glyph, wide) = (&self.face, &self.dim, &self.title, &self.glyph, edge + inner);
        let sign = |dc: &Context, x: f32, y: f32, what: &str| sign(dc, glyph, scale, x, y, what);
        // A timer: three to start with, or the one that runs.
        match &home.timer {
            None => told.show(Key::Chips, (0.0, y), (wide, px(ROW)), String::new(), &mut |dc, spots| {
                let mut x = edge;
                let focus = crate::say("Focus 25 min", "Concentración 25 min");
                for (text, spot) in [("5 min", Spot::Timer(5, false)), ("15 min", Spot::Timer(15, false)), (focus, Spot::Timer(25, true))] {
                    // (In a narrow block, as many as there is room for.)
                    if x + face.measure(text)?.0 + px(26.0) > edge + inner {
                        break;
                    }
                    let at = chip(dc, face, scale, soft, x, px(2.0), text)?;
                    x += at.w + px(8.0);
                    spots.push((at, spot));
                }
                Ok(())
            })?,
            Some((left, kind, paused)) => {
                // Every figure has the room of a 0, so that what follows the time stays still.
                let (lw, lh) = title.measure(&left.replace(|c: char| c.is_ascii_digit(), "0"))?;
                told.show(Key::Running, (0.0, y), (wide, px(ROW)), String::new(), &mut |dc, spots| {
                    spots.push((sign(dc, edge + inner - px(34.0), px(2.0), "\u{E711}")?, Spot::End));
                    Ok(())
                })?;
                let (kw, kh) = dim.measure(kind)?;
                told.show(Key::Doing(kind.to_string()), (edge + lw + px(10.0), y + ((px(ROW) - kh) / 2.0).round() + px(2.0)), (kw.ceil() + 2.0, kh.ceil()), String::new(), &mut |dc, _| dim.draw(dc, kind, 0.0, 0.0, f32::MAX))?;
                told.show(Key::Pause(*paused), (edge + inner - px(72.0), y + px(2.0)), (px(34.0), px(32.0)), String::new(), &mut |dc, spots| {
                    spots.push((sign(dc, 0.0, 0.0, if *paused { "\u{E768}" } else { "\u{E769}" })?, Spot::Pause));
                    Ok(())
                })?;
                told.show(Key::Left, (edge, y + ((px(ROW) - lh) / 2.0).round()), (lw + px(2.0), lh), left.clone(), &mut |dc, _| title.draw(dc, left, 0.0, 0.0, f32::MAX))?;
            }
        }
        Ok(())
    }

    /// What is over the notifications, in the same way: that they are, or the day and how many; and at its right the keys, each always at the
    /// same place: what puts them all away, if there are any to `clear`, their settings, and what quiets them, if it is known whether they are.
    fn news(&self, (edge, y, inner): (f32, f32, f32), top: Top, (quiet, clear): (Option<bool>, bool), told: &mut Told) -> Result<()> {
        let (px, dim, scale, soft) = (|v| self.px(v), &self.dim, self.screen.scale, self.soft());
        let (key, step) = ((px(34.0), px(32.0)), px(38.0));
        // (The way to the mail, for who has it in the quick settings.)
        let mail = top != Top::Block && !self.flat() && [&self.chosen.quick_wide, &self.chosen.quick_small].into_iter().any(|all| all.contains(&Tile::Mail));
        let post = f32::from(u8::from(mail));
        let room = inner - (3.0 + post) * step - px(4.0);
        let middle = if let Top::Day(day, many) = top {
            // (It begins a line of its own: "sunday" in the middle of one isn't how it is written there.)
            let mut letters = day.chars();
            let day = &letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect());
            let (title, (_, h), (_, dh)) = (&self.title, self.title.measure(day)?, dim.measure("0")?);
            told.show(Key::Title, (edge, y), (room, h.ceil()), day.to_string(), &mut |dc, _| title.draw(dc, day, 0.0, 0.0, room))?;
            let says = match many {
                0 => hushed(quiet == Some(true)).to_string(),
                1 => crate::say("1 notification", "1 notificación").to_string(),
                _ => crate::say(format!("{many} notifications"), format!("{many} notificaciones")),
            };
            told.show(Key::Many(says.clone()), (edge, y + h.ceil()), (room, dh.ceil()), String::new(), &mut |dc, _| dim.draw(dc, &says, 0.0, 0.0, room))?;
            (h + dh) / 2.0
        } else {
            let word = crate::say("Notifications", "Notificaciones");
            let (w, h) = dim.measure(word)?;
            told.show(Key::Title, (edge, y), (w.ceil() + 1.0, px(26.0)), String::new(), &mut |dc, _| dim.draw(dc, word, 0.0, px(2.0), f32::MAX))?;
            px(2.0) + h / 2.0
        };
        // (From the right, with their lights as far from the edge as the cards are.)
        let at = |n: f32| (edge + inner - key.0 - step * n, y + (middle - key.1 / 2.0).round());
        let quiet_too = f32::from(u8::from(quiet.is_some()));
        if let Some(quiet) = quiet {
            let accent = self.accent(false);
            told.show(Key::Quiet(quiet), at(0.0), key, format!("{accent:?}"), &mut |dc, spots| {
                let pen = if quiet { self.glyph.tinted(accent::ink(accent, accent::SIGNS)) } else { self.glyph.clone() };
                if quiet {
                    fill(dc, Shape { x: 0.0, y: 0.0, w: key.0, h: key.1, r: px(16.0) * soft }, accent)?;
                }
                spots.push((sign(dc, &pen, scale, 0.0, 0.0, "\u{E708}")?, Spot::Tile(Tile::Quiet)));
                Ok(())
            })?;
        }
        if top != Top::Block {
            told.show(Key::Gear, at(quiet_too), key, String::new(), &mut |dc, spots| {
                spots.push((sign(dc, &self.glyph, scale, 0.0, 0.0, "\u{E713}")?, Spot::Settings));
                Ok(())
            })?;
        }
        if mail {
            told.show(Key::Post, at(quiet_too + 1.0), key, String::new(), &mut |dc, spots| {
                spots.push((sign(dc, &self.glyph, scale, 0.0, 0.0, "\u{E715}")?, Spot::Tile(Tile::Mail)));
                Ok(())
            })?;
        }
        if clear {
            told.show(Key::Clear, at(if top == Top::Block { 0.0 } else { quiet_too + post + 1.0 }), key, String::new(), &mut |dc, spots| {
                spots.push((sign(dc, &self.glyph, scale, 0.0, 0.0, "\u{E74D}")?, Spot::Clear));
                Ok(())
            })?;
        }
        Ok(())
    }

    /// How that notification is with all of it seen on a card `inner` wide, its text on `lines` at most.
    fn note_laid(&self, (_, _, _, text, extra, ..): &Noted, inner: f32, lines: usize) -> Result<Laid> {
        let px = |v: f32| self.px(v);
        let (th, line) = (self.face.measure("0")?.1, if text.is_empty() { 0.0 } else { self.dim.measure("0")?.1 });
        let top = ((px(NOTE) - th - line) / 2.0).round();
        let said = if text.is_empty() { 0.0 } else { self.dim.high(text, inner - px(WORDS + ASIDE), lines)?.max(line) };
        let (end, rows) = (top + th + said, reply::rows(extra) as f32);
        let parts = end + px(UNDER);
        // (Exactly as the rest if its line is all there is: what is rounded is no more to see.)
        let high = if rows > 0.0 { parts + px(PARTS) * rows - px(PARTS - PART) + px(INSET) } else if said > line { end + top } else { px(NOTE) };
        Ok(Laid { top, said, parts, high })
    }

    /// How high the card of one is with all of it seen.
    pub(in crate::bar) fn whole_high(&self, note: &Noted, inner: f32) -> Result<f32> {
        Ok(self.note_laid(note, inner, LINES)?.high)
    }

    /// A notification, in the same way; and how high its card is.
    pub(in crate::bar) fn note(&self, painter: &Painter, note: &Noted, card: Card, icons: &mut Icons, (edge, y, inner): (f32, f32, f32), told: &mut Told) -> Result<f32> {
        let (id, app, name, text, extra, _, when) = *note;
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let soft = self.soft();
        let (face, dim, glyph, wide, plain) = (&self.face, &self.dim, &self.glyph, edge + inner, self.dim.tinted(WHITE));
        let rows = reply::Rows { high: px(PART), step: px(PARTS), gap: px(8.0), round: px(PART / 2.0) * soft, loose: true };
        let (laid, (_, th), (_, line)) = (self.note_laid(note, inner, if card.block { 1 } else { LINES })?, face.measure("0")?, dim.measure("0")?);
        let (x, room, low) = (edge + px(WORDS), inner - px(WORDS + ASIDE), px(NOTE));
        let high = if card.open { laid.high } else { low };
        // Once it has been asked for, all of it is painted, and how much of it shows is the compositor's.
        let key = Key::Note(id, reply::rows(extra));
        let deep = !card.block && (card.open || told.old.iter().any(|p| p.key == key && p.whole.is_some()));
        let (all, both) = (if deep || card.block { laid.high } else { low }, deep && laid.said > line);
        let parts = reply::parts(id, extra, (x, laid.parts), room, &rows, &plain)?;
        let icon = icons.get(app, px(FACE) as u32);
        let round = self.card_round();
        told.show(key, (0.0, y), (wide, all), format!("{name}\n{text}\n{all} {deep} {both}\n{}\n{}", icon.is_some(), reply::says(extra)), &mut |dc, _| {
            let row = Shape { x: edge, y: 0.0, w: inner, h: all, r: if deep { 0.0 } else { round } };
            fill(dc, row, RAISED)?;
            // (Whose it is, at a glance: its icon's colour, from its side.)
            let colour = |icon: &Icon| tint::of_icon(&icon.bgra).or(main_colour(&icon.bgra).map(|(r, g, b)| [r, g, b]));
            if let Some([r, g, b]) = icon.filter(|_| soft > 0.0).and_then(colour) {
                let of = |a| Color { A: a, R: r, G: g, B: b };
                lumbak_compose::washed(dc, row, &[(0.0, of(TINT.0)), (TINT.1, of(0)), (1.0, of(0))])?;
            }
            match icon {
                Some(icon) => image(dc, icon, edge + px(INSET), px(INSET), px(FACE))?,
                // Whoever sent it has no picture anywhere: a bell, as Windows puts its own.
                None => _ = sign(dc, glyph, scale, edge + px(INSET + 3.0), px(INSET + 4.0), "\u{EA8F}")?,
            }
            face.draw(dc, name, x, laid.top, room)?;
            if !both {
                dim.write(dc, text, (x, laid.top + th), room, 1)?;
            }
            if all > low { reply::paint(dc, extra, &parts, &plain, RAISED, None) } else { Ok(()) }
        })?;
        let Some(part) = told.parts.last_mut() else { return Ok(high) };
        let on = part.piece.surface.visual().Children()?;
        part.spots = vec![(Shape { x: edge, y: 0.0, w: inner, h: high, r: round }, Spot::Note(id))];
        if card.open {
            part.spots.extend(parts);
        }
        if deep {
            let whole = match &mut part.whole {
                Some(whole) => whole,
                none => none.insert(Whole { sash: Sash::new(part.piece.surface.visual(), Shape { x: edge, y: 0.0, w: inner, h: low, r: round })?, high, open: false, text: None }),
            };
            whole.high = high;
            if whole.text.as_ref().map(|t| &t.0[..]) != both.then_some(text) {
                whole.text = None;
                if both {
                    let of = |lines: usize, high: f32, seen: bool| -> Result<Surface> {
                        let words = Surface::new(painter, room as u32, high.ceil() as u32)?;
                        words.paint(|dc| dim.write(dc, text, (0.0, 0.0), room, lines))?;
                        words.place(x, laid.top + th)?;
                        words.visual().SetOpacity(if seen { 1.0 } else { 0.0 })?;
                        on.InsertAtTop(words.visual())?;
                        Ok(words)
                    };
                    whole.text = Some((text.into(), [of(1, line, !whole.open)?, of(LINES, laid.said, whole.open)?]));
                }
            }
            if std::mem::replace(&mut whole.open, card.open) != card.open
                && let Some((_, [short, long])) = &whole.text
            {
                short.fade(if card.open { 0.0 } else { 1.0 })?;
                long.fade(if card.open { 1.0 } else { 0.0 })?;
            }
        }
        // When it came; and its keys, which are there in place of that while the pointer is on it.
        if !card.block {
            let says = crate::bar::start::ago(when);
            if part.when.as_ref().is_none_or(|w| w.0 != says) {
                let (w, h) = dim.measure(&says)?;
                let words = Surface::new(painter, w as u32, h as u32)?;
                words.paint(|dc| dim.draw(dc, &says, 0.0, 0.0, f32::MAX))?;
                words.place(wide - px(INSET + 2.0) - w, laid.top + ((th - h) / 2.0).round())?;
                words.visual().SetOpacity(if card.near { 0.0 } else { 1.0 })?;
                on.InsertAtTop(words.visual())?;
                part.when = Some((says, words));
            }
        }
        let (w, h) = (px(34.0), px(32.0));
        let at = (wide - px(8.0) - w, y + if card.keyed { px(3.0) } else { ((low - h) / 2.0).round() } + if card.up { high - low } else { 0.0 });
        told.show(Key::Tools(id), at, (w, h), format!("{:?}", card.cross), &mut |dc, spots| {
            spots.push((sign(dc, glyph, scale, 0.0, 0.0, "\u{E711}")?, card.cross));
            Ok(())
        })?;
        let Some(tools) = told.parts.last_mut() else { return Ok(high) };
        if tools.new && !card.near {
            tools.piece.surface.visual().SetOpacity(0.0)?;
        }
        Ok(high)
    }

    /// What moves on the line of what is playing goes on it. (Held, it stays with the pointer.) `opening`: nobody sees it yet.
    pub(in crate::bar) fn moves(&self, painter: &Painter, home: &Home, parts: &mut [Part], opening: bool) -> Result<()> {
        let (scale, dim) = (self.screen.scale, &self.dim);
        let soft = self.soft();
        if let Some(played) = home.played {
            for part in parts.iter_mut().filter(|p| p.key == Key::Along) {
                match &mut part.along {
                    Some(along) if along.is(&played) && !opening => {}
                    Some(along) => along.follow(played, !opening)?,
                    None => {
                        let along = part.along.insert(Along::new(painter, &part.piece.surface, scale, soft == 0.0, dim, self.lit(false), played)?);
                        along.follow(played, false)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Over what was painted with room for one, the box to write in.
    fn boxes(&self, painter: &Painter, home: &Home, parts: &mut [Part], opening: bool) -> Result<()> {
        for part in parts.iter_mut().filter(|p| p.answer.is_none() || opening) {
            let hint = match part.key {
                Key::Note(id, _) => home.notes.iter().find(|n| n.0 == id).and_then(|n| n.4.reply.as_ref()).map(|r| &r.hint[..]),
                Key::Write => Some(crate::say("Something to do", "Algo que hacer")),
                _ => None,
            };
            if let (Some(hint), Some((at, _))) = (hint, part.spots.iter().find(|s| matches!(s.1, Spot::Answer(_)))) {
                part.answer = Some(Answer::new(painter, &part.piece.surface, *at, hint, (&self.dim.tinted(WHITE), &self.glyph), self.screen.scale, None)?);
            }
        }
        Ok(())
    }

    /// A timer with room for its ring: what is left of it is how full that is, with the time and what starts or stops it inside; and beside
    /// it, if there is room, two more to start, or what it is.
    pub(in crate::bar) fn dial(&self, painter: &Painter, home: &Home, (wide, room): (f32, f32), told: &mut Told) -> Result<()> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let soft = self.soft();
        let (face, dim, title, glyph, accent) = (&self.face, &self.dim, &self.title, &self.glyph, self.accent(false));
        let sign = |dc: &Context, x: f32, y: f32, what: &str| sign(dc, glyph, scale, x, y, what);
        let side = room.min(wide).min(px(DIAL.1));
        let beside = wide - side - px(16.0);
        let more = beside >= px(76.0);
        let (x, y) = (if more { 0.0 } else { ((wide - side) / 2.0).round() }, ((room - side) / 2.0).round());
        told.show(Key::Dial(accent), (x, y), (side, side), String::new(), &mut |_, _| Ok(()))?;
        let left = home.timer.as_ref().map_or("25:00", |t| &t.0);
        let (lw, lh) = title.measure(&left.replace(|c: char| c.is_ascii_digit(), "0"))?;
        let mid = y + (side / 2.0).round();
        told.show(Key::Left, (x + ((side - lw) / 2.0).round(), mid - lh + px(4.0)), (lw + px(2.0), lh), left.to_string(), &mut |dc, _| title.draw(dc, left, 0.0, 0.0, f32::MAX))?;
        let (under, right) = ((x + ((side - px(34.0)) / 2.0).round(), mid + px(6.0)), x + side + px(16.0));
        match &home.timer {
            None => {
                told.show(Key::Go, under, (px(34.0), px(32.0)), String::new(), &mut |dc, spots| {
                    spots.push((sign(dc, 0.0, 0.0, "\u{E768}")?, Spot::Timer(25, true)));
                    Ok(())
                })?;
                if more {
                    told.show(Key::Chips, (right, mid - px(36.0)), (beside, px(72.0)), String::new(), &mut |dc, spots| {
                        for (n, (text, minutes)) in [("5 min", 5), ("15 min", 15)].into_iter().enumerate() {
                            spots.push((chip(dc, face, scale, soft, 0.0, px(40.0) * n as f32, text)?, Spot::Timer(minutes, false)));
                        }
                        Ok(())
                    })?;
                }
            }
            Some((_, kind, paused)) => {
                told.show(Key::Pause(*paused), under, (px(34.0), px(32.0)), String::new(), &mut |dc, spots| {
                    spots.push((sign(dc, 0.0, 0.0, if *paused { "\u{E768}" } else { "\u{E769}" })?, Spot::Pause));
                    Ok(())
                })?;
                let kh = dim.measure(kind)?.1;
                if more {
                    told.show(Key::Doing(kind.to_string()), (right, mid - kh - px(4.0)), (beside, kh.ceil()), String::new(), &mut |dc, _| dim.draw(dc, kind, 0.0, 0.0, beside))?;
                }
                // (Beside it, under what it is; or in the corner the ring leaves.)
                let at = if more { (right - px(8.0), mid) } else { (wide - px(34.0), 0.0) };
                told.show(Key::Running, at, (px(34.0), px(32.0)), String::new(), &mut |dc, spots| {
                    spots.push((sign(dc, 0.0, 0.0, "\u{E711}")?, Spot::End));
                    Ok(())
                })?;
            }
        }
        for part in told.parts.iter_mut().filter(|p| matches!(p.key, Key::Dial(_))) {
            let ring = match &part.ring {
                Some(ring) => ring,
                None => {
                    let level = Level::new(painter)?;
                    let ring = Ring::new(painter, &level, side, THICK * scale, self.lit(false), crate::bar::widget::REST.into())?;
                    part.piece.surface.visual().Children()?.InsertAtTop(ring.visual())?;
                    part.ring.insert((level, ring))
                }
            };
            ring.0.go(home.part)?;
        }
        Ok(())
    }

    /// This week, each day under its initial and today marked, as high as `high` from `y` down.
    fn week(&self, home: &Home, (y, wide, high): (f32, f32, f32), told: &mut Told) -> Result<()> {
        let (accent, cell) = (self.accent(false), (wide / 7.0).floor());
        let today = home.today;
        told.show(Key::Week(accent), (0.0, y), (wide, high), format!("{today:?}"), &mut |dc, _| {
            let weeks = month::grid(today.year, today.month, First::Monday, today);
            let Some(days) = weeks.iter().find(|week| week.iter().any(|day| day.today)) else { return Ok(()) };
            let ((_, dh), (_, nh)) = (self.dim.measure("0")?, self.face.measure("0")?);
            let top = ((high - dh - nh) / 2.0).round();
            for (i, (day, name)) in days.iter().zip(home.days).enumerate() {
                let ink = accent::ink(accent, accent::WORDS);
                let (dim, face) = if day.today { (self.dim.tinted(ink), self.face.tinted(ink)) } else { (self.dim.clone(), self.face.clone()) };
                if day.today {
                    let w = cell.min(self.px(48.0));
                    fill(dc, Shape { x: cell * i as f32 + ((cell - w) / 2.0).round(), y: 0.0, w, h: high, r: if self.flat() { 0.0 } else { self.px(14.0) } }, accent)?;
                }
                for (text, what, y) in [(&dim, name, top), (&face, &*day.date.day.to_string(), top + dh)] {
                    text.draw(dc, what, cell * i as f32 + ((cell - text.measure(what)?.0) / 2.0).round(), y, f32::MAX)?;
                }
            }
            Ok(())
        })
    }

    /// The box to write what there is to do in, and under it all there is; how high they are.
    pub(in crate::bar) fn todo(&self, home: &Home, wide: f32, told: &mut Told) -> Result<f32> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (round, high) = (if self.flat() { 0.0 } else { px(PART / 2.0) }, px(PART));
        told.show(Key::Write, (0.0, 0.0), (wide, high), String::new(), &mut |dc, spots| {
            let at = Shape { x: 0.0, y: 0.0, w: wide, h: high, r: round };
            fill(dc, at, RAISED)?;
            spots.extend([(at, Spot::Answer(TODO)), (Shape { x: wide - high, w: high, ..at }, Spot::Send(TODO))]);
            Ok(())
        })?;
        let mut y = high + px(8.0);
        for thing in home.todo {
            self.to_do(thing, (0.0, y), wide, told)?;
            y += px(DO);
        }
        Ok(y)
    }

    /// One of the things there are to do, there.
    pub(in crate::bar) fn to_do(&self, thing: &Thing, at: (f32, f32), wide: f32, told: &mut Told) -> Result<()> {
        let (px, high) = (|v: f32| self.px(v), self.px(DO));
        told.show(Key::Do(thing.id, thing.done), at, (wide, high), thing.text.clone(), &mut |dc, spots| {
            spots.push((Shape { x: 0.0, y: 0.0, w: wide, h: high, r: if self.flat() { 0.0 } else { px(12.0) } }, Spot::Did(thing.id)));
            self.ticked(dc, (&thing.text, thing.done), high, wide - px(36.0 + 34.0))?;
            spots.push((sign(dc, &self.glyph.tinted(self.dim.colour()), self.screen.scale, wide - px(34.0), px(1.0), "\u{E711}")?, Spot::Undo(thing.id)));
            Ok(())
        })
    }

    /// The round tick of something, and what it says in so much room: crossed out once it is done.
    pub(in crate::bar) fn ticked(&self, dc: &Context, (text, done): (&str, bool), high: f32, room: f32) -> Result<()> {
        let (px, (mark, words)) = (|v: f32| self.px(v), if done { (self.glyph.tinted(self.accent(true)), &self.dim) } else { (self.glyph.clone(), &self.face) });
        sign(dc, &mark, self.screen.scale, 0.0, ((high - px(32.0)) / 2.0).round(), if done { "\u{E930}" } else { "\u{EA3A}" })?;
        let (x, (w, h)) = (px(36.0), words.measure(text)?);
        let y = ((high - h) / 2.0).round();
        words.draw(dc, text, x, y, room)?;
        if done { fill(dc, Shape { x, y: y + (h * 0.55).round(), w: w.min(room), h: px(1.0), r: 0.0 }, words.colour()) } else { Ok(()) }
    }

    /// A block of the Start menu shows that much of `home`, on pieces of its own in `held`, painted as the panel's are: so wide, from
    /// the block's top down, and in the middle of `room` px if it is lower. How high it is, and what a click on it can land on.
    pub(in crate::bar) fn home_block(&mut self, kind: Kind, (wide, room): (f32, f32), held: &mut Pieces, painter: &Painter, home: &Home, icons: &mut Icons) -> Result<(f32, Spots)> {
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let opening = held.parts.is_empty();
        let mut deck = held.deck.take();
        let mut told = Told { stand: &held.stand, old: std::mem::take(&mut held.parts), parts: Vec::new() };
        let mid = |high: f32| ((room - high) / 2.0).round().max(0.0);
        let nothing = |told: &mut Told, what: &'static str| -> Result<f32> {
            let (w, h) = self.dim.measure(what)?;
            let w = w.ceil().min(wide);
            told.show(Key::Nothing(what), (((wide - w) / 2.0).round(), mid(h)), (w + 1.0, h.ceil()), String::new(), &mut |dc, _| self.dim.draw(dc, what, 0.0, 0.0, w + 1.0))?;
            Ok(h)
        };
        let high = match kind {
            Kind::Date => {
                let (big, title, dim) = (&self.big, &self.title, &self.dim);
                let ((tw, th), (_, gh), (_, dh)) = (big.measure(home.time)?, title.measure(home.greeting)?, dim.measure(home.date)?);
                // (Narrow, only the time and the day under it.)
                if wide >= px(BOTH) {
                    let (left, high) = (wide - tw - px(16.0), gh + px(4.0) + dh);
                    told.show(Key::Greets, (0.0, mid(high)), (left, high.ceil()), format!("{}\n{}", home.greeting, home.date), &mut |dc, _| {
                        title.draw(dc, home.greeting, 0.0, 0.0, left)?;
                        dim.draw(dc, home.date, 0.0, gh + px(4.0), left)
                    })?;
                    told.show(Key::Head, (wide - tw.ceil(), mid(th)), (tw.ceil() + 1.0, th.ceil()), home.time.to_string(), &mut |dc, _| big.draw(dc, home.time, 0.0, 0.0, f32::MAX))?;
                } else {
                    let top = mid(th + dh);
                    told.show(Key::Head, (0.0, top), (tw.ceil() + 1.0, th.ceil()), home.time.to_string(), &mut |dc, _| big.draw(dc, home.time, 0.0, 0.0, f32::MAX))?;
                    told.show(Key::Greets, (0.0, top + th), (wide, dh.ceil()), home.date.to_string(), &mut |dc, _| dim.draw(dc, home.date, 0.0, 0.0, wide))?;
                }
                room
            }
            Kind::Calendar => {
                let week = ((room - px(MONTH + DAYS)) / 6.0).floor().clamp(px(20.0), px(WEEK));
                self.month(home, (0.0, 0.0, wide), week, None, &mut told)?;
                px(MONTH + DAYS) + 6.0 * week
            }
            Kind::Playing if home.track.is_none() => nothing(&mut told, crate::say("Nothing is playing", "No suena nada"))?,
            Kind::Playing => {
                self.song_card(painter, home, icons, (0.0, mid(px(PLAYING)), wide), (true, !opening), (&mut told, &mut deck))?;
                px(PLAYING)
            }
            Kind::Timer if room >= px(DIAL.0) => {
                self.dial(painter, home, (wide, room), &mut told)?;
                room
            }
            Kind::Week => {
                let high = room.min(px(60.0));
                self.week(home, (mid(high), wide, high), &mut told)?;
                high
            }
            Kind::Todo => self.todo(home, wide, &mut told)?,
            Kind::Timer => {
                self.timers(home, (0.0, mid(px(ROW)), wide), &mut told)?;
                px(ROW)
            }
            Kind::Notes if home.notes.is_empty() => nothing(&mut told, crate::say("No new notifications", "No hay notificaciones nuevas"))?,
            Kind::Notes => {
                self.news((0.0, 0.0, wide), Top::Block, (None, true), &mut told)?;
                home.notes.iter().take(MANY).try_fold(px(NEWS), |y, note| {
                    let card = Card { cross: Spot::Dismiss(note.0), open: true, up: false, near: true, block: true, keyed: false };
                    self.note(painter, note, card, icons, (0.0, y, wide), &mut told).map(|high| y + high + px(4.0))
                })?
            }
            _ => 0.0,
        };
        let Told { old, mut parts, .. } = told;
        self.boxes(painter, home, &mut parts, opening)?;
        self.moves(painter, home, &mut parts, opening)?;
        let (spots, way, stays) = (spots_of(&parts), turned(&old, home.shown, px(40.0)), home.track.is_some());
        deck.iter_mut().try_for_each(|deck| deck.rides(0.0, None))?;
        held.deck = deck;
        if opening {
            parts.iter().try_for_each(|p| p.piece.put(p.x, -p.y))?;
        } else {
            comes(&parts, &old, 0.0, (Swing::alone(), px(10.0), way), px)?;
        }
        held.parts = parts;
        held.count();
        let card = held.parts.iter().any(|p| p.new && p.key == Key::Card);
        for p in old {
            goes(&p, card, stays, way, px)?;
            self.bin(p);
        }
        Ok((high, spots))
    }

    /// The panel shows this. Only the pieces that say something else are painted. Open, what is new
    /// fades in, what is gone fades out and the rest slide as the pill takes the new height: all of it
    /// the compositor's, on the pill's own springs.
    pub fn head(&mut self, painter: &Painter, home: &Home, icons: &mut Icons) -> Result<()> {
        if self.playing() {
            return self.tell_player(painter, home, icons);
        }
        if self.in_blocks() {
            return self.blocks_say(painter, home, icons);
        }
        let scale = self.screen.scale;
        let px = move |v: f32| (v * scale).round();
        let (edge, wide) = (px(EDGE), px(WIDE));
        let inner = wide - 2.0 * edge;
        // (On a flat bar every corner is square.)
        let soft = self.soft();
        let (over, under) = (self.home.over, self.home.under);
        // The day may be there, over the month in the place of all the rest or under it.
        let day = self.day_in(Panel::Home);
        let (instead, more) = (day.filter(|day| !day.under), day.filter(|day| day.under).map_or(0.0, |day| day.high));
        let (all, bare) = (home, Home { track: None, notes: &[], quiet: None, off: None, volume: None, ..home.clone() });
        let home = if instead.is_some() { &bare } else { home };
        // On a low screen some of it gives way.
        let (tall, last) = (if self.month_apart() { 0.0 } else { self.month_high() }, edge - px(6.0));
        let room = self.home_tall();
        // (With the Start menu in it, the user may want it without its head.)
        let greets = instead.is_none() && (!self.start_in_pill() || self.chosen.start_greeting);
        let rest = over + if greets { px(HEAD) } else { 0.0 } + if home.track.is_some() { px(PLAYING + 12.0) } else { 0.0 } + px(ROW + 12.0) + last + under + more;
        // (With none, a pill of their own isn't there, and this is where they are quiet or not.)
        let (gap, news) = (px(4.0), self.news_in());
        let mut piles = if news == News::Pill { self.piles(Panel::Home, home, 3) } else { Vec::new() };
        let here = news == News::Pill || news == News::Own && home.notes.is_empty();
        let tops = here && self.tops(Panel::Home, home, !piles.is_empty());
        let rest = rest + if tops && piles.is_empty() { px(NEWS) } else { 0.0 };
        let highs: Vec<f32> = piles.iter().map(|p| self.pile_high(p) + gap).collect();
        let one = self.one_whole(&piles, home, inner)?;
        let (some, month) = fits(room, rest + one, &highs, px(NEWS) + px(8.0), tall);
        let (month, tops) = (month && !self.month_apart(), tops && (some > 0 || piles.is_empty()));
        // (With none, what is over them and that there are none give way to the month. Where Windows doesn't let us know, nothing is said.)
        let left = room - rest - if month { tall } else { 0.0 };
        let knows = here && piles.is_empty() && home.quiet.is_some();
        let heads = if knows && !tops && left >= px(NEWS) { px(NEWS) } else { 0.0 };
        let (none, tops) = (knows && left >= heads + px(NOTE + 8.0), tops || heads > 0.0);
        piles.truncate(some);
        // How high it is with every stack folded; and the room that leaves is for those that aren't.
        let folded = rest + heads + if none { px(NOTE + 8.0) } else { 0.0 } + if month { tall } else { 0.0 } + if some > 0 { px(NEWS) + px(8.0) + highs[..some].iter().sum::<f32>() } else { 0.0 };
        // (With the day in their place, the stacks wait as they were.)
        if instead.is_none() {
            self.give_room(Panel::Home, home, &mut piles, (wide, folded), gap)?;
        }
        let opening = self.open != Some(Panel::Home);
        let (face, dim, title, big, glyph) = (&self.face, &self.dim, &self.title, &self.big, &self.glyph);

        let mut deck = self.home.deck.take();
        let mut told = Told { stand: &self.home.stand, old: kept(std::mem::take(&mut self.home.parts), opening), parts: Vec::new() };
        // The head: who it greets and the day, the time across from them.
        let (mut y, mut can) = (over, None);
        // (Where the volume's line and number go on their piece: the line's start and length, its middle, the number.)
        let mut loud = None;
        if greets {
            let (tw, th) = big.measure(home.time)?;
            told.show(Key::Head, (0.0, y), (wide, px(HEAD)), home.time.to_string(), &mut |dc, _| {
                big.draw(dc, home.time, wide - edge - tw, edge - px(4.0), f32::MAX)?;
                fill(dc, Shape { x: edge, y: edge + th + px(8.0), w: inner, h: 1.0, r: 0.0 }, Color { A: 23, ..WHITE })
            })?;
            let (room, high) = (inner - tw - px(16.0), edge + th + px(7.0));
            if let Some((level, muted)) = home.volume {
                // The volume is said here as the pill says it closed: its sign, a line and the number.
                let level = if muted { 0 } else { level };
                let mut one = [0; 4];
                let what = &*status::sound_glyph(&status::Sound { volume: level as f32 / 100.0, muted }).encode_utf8(&mut one);
                let ((gw, sh), (fw, fh), gap) = (glyph.measure(what)?, face.measure("100%")?, px(12.0));
                let (line, mid) = ((room - gw - 2.0 * gap - fw).min(px(150.0)), edge + (th / 2.0).round() - px(4.0));
                loud = Some((level, gw + gap, line, mid, (fh / 2.0).round()));
                told.show(Key::Loud, (edge, y), (room, high), format!("{what}{room}"), &mut |dc, _| glyph.draw(dc, what, 0.0, mid - (sh / 2.0).round(), f32::MAX))?;
            } else {
                told.show(Key::Greets, (edge, y), (room, high), format!("{}\n{}\n{room}", home.greeting, home.date), &mut |dc, _| {
                    let (_, gh) = title.measure(home.greeting)?;
                    title.draw(dc, home.greeting, 0.0, edge, room)?;
                    dim.draw(dc, home.date, 0.0, edge + gh + px(4.0), room)
                })?;
            }
            y += px(HEAD);
        }

        // What is playing.
        if home.track.is_some() {
            self.song_card(painter, home, icons, (edge, y, inner), (false, !opening), (&mut told, &mut deck))?;
            y += px(PLAYING + 12.0);
        }

        match instead {
            Some(day) => y = day.high,
            None => {
                self.timers(home, (edge, y, inner), &mut told)?;
                y += px(ROW + 12.0);
            }
        }

        // The newest notifications.
        if tops {
            self.news((edge, y, inner), Top::Word, (home.quiet, piles.iter().any(|p| !p.is_off())), &mut told)?;
            y += px(NEWS);
        }
        if !piles.is_empty() {
            y = self.show_piles((painter, Panel::Home), home, &piles, icons, ((edge, y, inner), gap), &mut told)? + px(8.0);
        } else if none {
            self.no_news((edge, y, inner), home.quiet, &mut told)?;
            y += px(NOTE + 8.0);
        }

        if month {
            self.month(home, (edge, y, inner), px(WEEK), None, &mut told)?;
            // (Not with the Start menu around it: what is typed is that one's.)
            if over + under == 0.0 {
                can = self.day_beside(Panel::Home, home, (edge, y, inner), last, false, &mut told)?;
            }
            y += tall + more;
        }
        let high = y + last + under;
        let Told { mut old, mut parts, .. } = told;

        // Over a card, once painted, the box to answer in. (Opening, another: what was typed in the last one went with it.)
        self.boxes(painter, home, &mut parts, opening)?;

        // The volume's line goes to where it is now, softly if it was seen elsewhere.
        if let Some((level, x, line, mid, half)) = loud {
            for part in parts.iter_mut().filter(|p| p.key == Key::Loud) {
                // (Painted again, as for another sign, its line is as long as before: the time is as wide.)
                let (seen, loud) = match &mut part.loud {
                    Some(loud) => (!opening, loud),
                    none => {
                        let rail = Rail::new(painter, line, px(6.0), px(3.0), soft == 0.0, [self.lit(false), Color { A: 46, ..WHITE }.into(), self.lit(false)])?;
                        rail.place(x, mid)?;
                        let figures = Digits::new(painter, face, "0123456789%", 4)?;
                        figures.place(x + line + px(12.0), mid - half)?;
                        let all = part.piece.surface.visual().Children()?;
                        all.InsertAtTop(rail.visual())?;
                        all.InsertAtTop(figures.visual())?;
                        (false, none.insert(Loud { rail, figures }))
                    }
                };
                loud.rail.go(level as f32 / 100.0, None, seen)?;
                loud.figures.show(&format!("{level}%"))?;
            }
        }

        self.moves(painter, home, &mut parts, opening)?;
        self.day_is(can, home);
        self.day_told(painter, &mut parts)?;

        let grows = high > self.home.size.1;
        self.home.size = (wide, high);
        self.spots = spots_of(&parts);
        if opening {
            self.home.relight(&parts, &self.spots, Swing::alone())?;
            // Nobody sees it: everything is in its place, and what is gone is dropped.
            (self.home.parts, self.home.piles) = (parts, piles);
            self.home.count();
            self.home.stand.tall(high, None)?;
            deck.iter_mut().try_for_each(|deck| deck.rides(high, None))?;
            self.home.deck = deck;
            return self.home.parts.iter().try_for_each(|p| p.piece.put(p.x, high - p.y));
        }
        self.lay()?;
        let way = turned(&old, home.shown, px(40.0));
        let swing = self.glass_of(Panel::Home).swing();
        self.slides(&piles, &mut parts, &mut old, high, swing)?;
        deck.iter_mut().try_for_each(|deck| deck.rides(high, Some(swing)))?;
        self.home.deck = deck;
        self.home.relight(&parts, &self.spots, swing)?;
        self.home.stand.tall(high, Some(swing))?;
        self.start_rides()?;
        // What needs room comes the way the glass grows.
        let after = self.edgeward(if grows { px(10.0) } else { -px(10.0) });
        let stays = home.track.is_some();
        comes(&parts, &old, high, (swing, after, way), px)?;
        (self.home.parts, self.home.piles) = (parts, piles);
        self.home.count();
        let card = self.home.parts.iter().any(|p| p.new && p.key == Key::Card);
        for p in old {
            goes(&p, card, stays, way, px)?;
            self.bin(p);
        }
        self.keep_draft(painter, |id| all.notes.iter().any(|n| n.0 == id))
    }
}

#[cfg(test)]
mod tests {
    use crate::bar::seen::{SIZE, Seen, looked_at};
    use super::*;
    use lumbak_core::pill::Greeting;
    use lumbak_core::settings::{Look, Settings};
    use std::time::{Duration, Instant};

    /// What there is to show on a day with nothing else, with that month of the year.
    fn day(month: u8) -> Home<'static> {
        Home { among: None, greeting: "Hello", date: "Today", time: "12:34", today: Date { year: 2026, month: 12, day: 26 }, shown: (2026, month), month: "December 2026", days: ["M", "T", "W", "T", "F", "S", "S"], track: None, cover: None, own: None, played: None, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None }
    }

    /// The panel of a bar on a monitor that isn't there, with that track or none. The first time it opens.
    fn shows(bar: &mut Bar, painter: &Painter, track: Option<&Track>, cover: Option<&Arc<Icon>>, played: Option<Played>) -> Result<()> {
        let home = Home { among: None, greeting: "Hello", date: "Today", time: "12:00", today: Date { year: 2026, month: 12, day: 26 }, shown: (2026, 12), month: "December 2026", days: ["M"; 7], track, cover, own: None, played, timer: None, part: 0.0, todo: &[], notes: &[], quiet: None, off: None, volume: None };
        bar.head(painter, &home, &mut Icons::new())?;
        if bar.open.is_none() { bar.open(Some(Panel::Home)) } else { Ok(()) }
    }

    fn track(title: &str, playing: bool) -> Track {
        Track { title: title.into(), artist: "Nobody".into(), app: "made up".into(), playing }
    }

    fn at(secs: u64, rate: f64, seeks: bool) -> Option<Played> {
        Played::new(Duration::from_secs(secs), Instant::now(), Duration::from_secs(200), rate, seeks)
    }

    fn with(test: impl FnOnce(&mut Bar, &Painter) -> Result<()>) -> Result<()> {
        let engine = Engine::new()?;
        let painter = Painter::new(&engine)?;
        let mut bar = Bar::new(&engine, &painter, &Sound::new(&painter)?, Screen::unseen(&engine, 1920, 1080, 1.0)?, 10.0, &Settings::default())?;
        test(&mut bar, &painter)
    }

    /// Those that came with the last change.
    fn new(bar: &Bar) -> usize {
        bar.home.parts.iter().filter(|p| p.new).count()
    }

    /// All that is on the card is inside it, and it is as high with a length as with none.
    #[test]
    fn the_card_holds_all_it_says() -> Result<()> {
        with(|bar, painter| {
            let (one, picture) = (track("One", true), Arc::new(Icon { w: 1, h: 1, bgra: vec![255; 4] }));
            let mut high = Vec::new();
            for (cover, played) in [(None, None), (Some(&picture), at(50, 1.0, true)), (Some(&picture), None)] {
                shows(bar, painter, Some(&one), cover, played)?;
                high.push(bar.home_size().1);
                let top = bar.home.parts.iter().find(|p| p.key == Key::Card).map_or(0.0, |p| p.y);
                for p in bar.home.parts.iter().filter(|p| matches!(p.key, Key::Cover(_) | Key::Song(..) | Key::Mark(_) | Key::Length(_) | Key::Along | Key::Keys(_) | Key::Sign(..))) {
                    let (w, h) = p.piece.surface.size();
                    assert!(p.x > EDGE && p.x + w as f32 <= WIDE - EDGE && p.y > top && p.y + h as f32 <= top + PLAYING, "{} {} {w} {h}", p.x, p.y - top);
                }
                let has = |spot| bar.spots.iter().any(|s| s.1 == spot);
                assert!([Spot::Previous, Spot::Play, Spot::Next].into_iter().all(has));
                assert_eq!(has(Spot::Seek), played.is_some());
            }
            assert!(high.iter().all(|h| *h == high[0]), "{high:?}");
            Ok(())
        })
    }

    /// A seek paints nothing; pausing, the button's sign; another song its words, and its cover if it has one of its own.
    #[test]
    fn only_what_is_another_is_painted() -> Result<()> {
        with(|bar, painter| {
            let (one, two, picture) = (track("One", true), track("Two", true), Arc::new(Icon { w: 1, h: 1, bgra: vec![255; 4] }));
            shows(bar, painter, Some(&one), None, at(50, 1.0, true))?;
            shows(bar, painter, Some(&one), None, at(120, 1.0, true))?;
            assert_eq!(new(bar), 0);
            shows(bar, painter, Some(&track("One", false)), None, at(121, 0.0, true))?;
            assert_eq!(new(bar), 1);
            shows(bar, painter, Some(&two), None, at(0, 1.0, true))?;
            assert_eq!(new(bar), 2);
            shows(bar, painter, Some(&two), Some(&picture), at(0, 1.0, true))?;
            assert_eq!(new(bar), 1);
            Ok(())
        })
    }

    /// Its app's own button is after the player's, which stay where they are, and inside the card; drawn otherwise, it alone is
    /// painted; without one, or by a length that needs its room, there is none. What it is called is over it.
    #[test]
    fn the_like_goes_after_the_players_buttons() -> Result<()> {
        use crate::trial::calls::like;
        let own = |liked| Button { id: 1, tip: "Add to the made-up ones".into(), picture: Some(like(liked)), on: true, answers: true, dismisses: false, like: Some(liked) };
        for (look, position) in [(Look::Islands, Edge::Bottom), (Look::Islands, Edge::Top), (Look::Islands, Edge::Left), (Look::Base, Edge::Bottom)] {
            let mut t = Seen::with(Settings { look, position, ..Settings::default() }, 1.0)?;
            let (one, no, yes) = (track("A made-up song", true), own(false), own(true));
            let tell = |t: &mut Seen, own: Option<&Button>, played| -> Result<usize> {
                t.bar.head(&t.painter, &Home { track: Some(&one), own, played, ..day(12) }, &mut Icons::new())?;
                if t.bar.open.is_none() {
                    t.bar.open(Some(Panel::Home))?;
                }
                Ok(new(&t.bar))
            };
            let at_of = |t: &Seen, spot| t.bar.spots.iter().find(|s| s.1 == spot).map(|s| s.0);
            tell(&mut t, None, at(50, 0.0, true))?;
            let play = at_of(&t, Spot::Play);
            assert!(at_of(&t, Spot::Own).is_none());
            assert_eq!(tell(&mut t, Some(&no), at(50, 0.0, true))?, 1);
            let (next, card, like) = (at_of(&t, Spot::Next).unwrap(), at_of(&t, Spot::Player).unwrap(), at_of(&t, Spot::Own).unwrap());
            assert!(at_of(&t, Spot::Play) == play && like.x >= next.x + next.w && like.y == next.y && like.x + like.w <= card.x + card.w, "{like:?} {next:?} {card:?}");
            assert_eq!([tell(&mut t, Some(&no), at(51, 0.0, true))?, tell(&mut t, Some(&yes), at(51, 0.0, true))?], [0, 1]);

            let on = Hit::Home(Spot::Own);
            let place = t.bar.own_place().unwrap();
            assert!(t.bar.hit(place.x + 5.0, place.y + 5.0) == Some(on) && t.bar.tells(on));
            t.bar.peek(&t.engine, &t.painter, Some((on, &yes.tip)), &[])?;
            let tip = t.bar.peek.as_ref().unwrap().at;
            assert!(tip.x >= 0.0 && tip.y >= 0.0 && tip.x + tip.w <= SIZE.0 as f32 && tip.y + tip.h <= SIZE.1 as f32, "{tip:?}");
            assert!(tip.y + tip.h <= place.y || tip.y >= place.y + place.h || tip.x >= place.x + place.w, "it doesn't cover it: {tip:?} {place:?}");
            looked_at(&t, &format!("like-{look:?}-{position:?}"))?;
            let long = Played::new(Duration::from_secs(4000), Instant::now(), Duration::from_secs(7200), 0.0, true);
            tell(&mut t, Some(&yes), long)?;
            assert!(at_of(&t, Spot::Own).is_none() && at_of(&t, Spot::Play) == play);
        }
        Ok(())
    }

    /// A day with something on it says what as the pointer rests on it, beside that day; one with nothing says nothing.
    #[test]
    fn a_day_says_what_it_has() -> Result<()> {
        crate::feeds::plan::begin(None);
        let (busy, empty) = (Date { year: 2026, month: 12, day: 17 }, Date { year: 2026, month: 12, day: 18 });
        crate::feeds::plan::with(|plan| (0..8).for_each(|n| {
            plan.does(Does::Day(busy));
            plan.field.paste(&if n == 3 { "Dentist 9:30".into() } else { format!("Thing {n}, which is so long that not all of it can be said here") });
            plan.does(Does::Add);
        }));
        let words = crate::feeds::plan::says(busy).unwrap();
        assert_eq!((words.lines().count(), words.lines().filter(|line| line.contains("9:30") || line.ends_with('…') && line.chars().count() <= 40).count()), (6, 5), "{words}");
        for (look, position) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            let mut t = Seen::with(Settings { look, position, ..Settings::default() }, 1.0)?;
            shows(&mut t.bar, &t.painter, None, None, None)?;
            let [on, off] = [busy, empty].map(|day| Hit::Home(Spot::Plan(Does::Day(day))));
            let place = t.bar.home_spot(Spot::Plan(Does::Day(busy))).unwrap();
            assert!(t.bar.hit(place.x + 5.0, place.y + 5.0) == Some(on) && t.bar.tells(on) && !t.bar.tells(off));
            t.bar.peek(&t.engine, &t.painter, Some((on, &words)), &[])?;
            let tip = t.bar.peek.as_ref().unwrap().at;
            assert!(tip.x >= 0.0 && tip.y >= 0.0 && tip.x + tip.w <= SIZE.0 as f32 && tip.y + tip.h <= SIZE.1 as f32, "{tip:?}");
            assert!(tip.y + tip.h <= place.y || tip.y >= place.y + place.h || tip.x >= place.x + place.w || tip.x + tip.w <= place.x, "it doesn't cover it: {tip:?} {place:?}");
            looked_at(&t, &format!("day-{look:?}-{position:?}"))?;
        }
        Ok(())
    }

    /// The seconds are counted only while the panel is open and it plays.
    #[test]
    fn nothing_counts_when_nothing_moves() -> Result<()> {
        with(|bar, painter| {
            let one = track("One", true);
            let mut counts = |played| shows(bar, painter, Some(&one), None, played).map(|_| bar.home.timer != 0);
            assert_eq!([counts(at(50, 1.0, true))?, counts(at(50, 0.0, true))?, counts(None)?, counts(at(200, 1.0, true))?], [true, false, false, false]);
            assert!(counts(at(50, 1.0, true))?);
            let timer = bar.home.timer;
            assert!(bar.ticks(timer) && !bar.ticks(0));
            bar.tick(painter)?;
            assert!(bar.home.timer != 0);
            bar.open(None)?;
            assert_eq!(bar.home.timer, 0);
            Ok(())
        })
    }

    /// In the hand it counts nothing and hears of no player; let go, it says where. Only where the player lets it.
    #[test]
    fn the_line_is_dragged_and_let_go() -> Result<()> {
        with(|bar, painter| {
            let one = track("One", true);
            for _ in 0..2 {
                shows(bar, painter, Some(&one), None, at(50, 1.0, true))?;
            }
            bar.song_hold(0.2)?;
            bar.song_hold(0.75)?;
            shows(bar, painter, Some(&one), None, at(51, 1.0, true))?;
            assert!(bar.holds(Spot::Seek) && bar.home.timer == 0);
            assert_eq!(bar.sought().map(|p| p.at.as_secs_f32().round()), Some(150.0));
            assert!(bar.drop_slider()? && !bar.drop_slider()? && bar.sought().is_none() && bar.home.timer != 0);
            shows(bar, painter, Some(&one), None, at(50, 1.0, false))?;
            bar.song_hold(0.5)?;
            assert!(!bar.holds(Spot::Seek));
            Ok(())
        })
    }

    /// On the clock, the month is out of the main pill's panel, which is that much lower, and has one of its own that comes
    /// out of the clock, whole on the screen at any edge of it, and goes back leaving all as it was.
    #[test]
    fn the_month_goes_to_the_clock() -> Result<()> {
        // (Something on three of its days, one of them today.)
        crate::feeds::plan::begin(None);
        crate::feeds::plan::with(|plan| {
            for ahead in [-3, 0, 2, 2] {
                plan.does(Does::Day(month::date(month::days(day(12).today) + ahead)));
                plan.field.paste("Gym");
                plan.does(Does::Add);
            }
        });
        for (look, position) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            let told = |calendar_on_clock| -> Result<Seen> {
                let mut t = Seen::with(Settings { look, position, calendar_on_clock, ..Settings::default() }, 1.0)?;
                t.bar.say(&Face::Idle(Greeting::Morning), &mut Icons::new(), None)?;
                t.bar.head(&t.painter, &day(12), &mut Icons::new())?;
                Ok(t)
            };
            let has = |t: &Seen, spot| t.bar.spots.iter().any(|s| s.1 == spot);
            // (One at a time: a thread has one compositor.)
            let whole = {
                let t = told(false)?;
                assert!(has(&t, Spot::Earlier) && t.bar.flyout_of(Hit::Clock).is_none());
                t.bar.home_size().1
            };
            let mut t = told(true)?;
            assert!(!has(&t, Spot::Earlier) && has(&t, Spot::Timer(5, false)) && t.bar.flyout_of(Hit::Clock) == Some(Panel::Month), "{look:?} {position:?}");
            assert_eq!(whole - t.bar.home_size().1, t.bar.month_high());

            let (shut, middle) = (t.bar.shapes(), |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0));
            t.bar.aside(&t.painter, Panel::Month, &day(12), &mut t.icons)?;
            t.bar.open(Some(Panel::Month))?;
            let at = t.bar.panel_at(Panel::Month);
            assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= SIZE.0 as f32 && at.y + at.h <= SIZE.1 as f32 && (at.w, at.h) == t.bar.dates_size(), "{look:?} {position:?} {at:?}");
            assert!(t.bar.glass_of(Panel::Month).to() == at);
            // The arrows answer and so does each day, the rest of it is only the panel, and the clock's place on the row puts it away.
            let later = t.bar.spots.iter().find(|s| s.1 == Spot::Later).map(|s| middle(s.0)).unwrap();
            assert!(t.bar.beneath(at.x + later.0, at.y + later.1) == Some(Hit::Home(Spot::Later)));
            let today = Spot::Plan(Does::Day(day(12).today));
            let on = t.bar.spots.iter().find(|s| s.1 == today).map(|s| middle(s.0)).unwrap();
            assert!(t.bar.beneath(at.x + on.0, at.y + on.1) == Some(Hit::Home(today)));
            let nothing = (at.x + 4.0, at.y + at.h / 2.0);
            assert!(t.bar.beneath(nothing.0, nothing.1) == Some(Hit::Clock) && !t.bar.on_row(nothing), "{look:?} {position:?}");
            t.bar.point(Some((at.x + later.0, at.y + later.1)))?;
            assert!(t.bar.dates.hot == Some(Spot::Later) && t.bar.home.hot.is_none());
            if position == Edge::Bottom {
                t.seen(&format!("month-{look:?}"))?;
                let name = t.bar.spots.iter().find(|s| s.1 == Spot::Today).map(|s| middle(s.0)).unwrap();
                t.bar.point(Some((at.x + name.0, at.y + name.1)))?;
                assert!(t.bar.dates.hot == Some(Spot::Today));
                t.seen(&format!("month-{look:?}-name"))?;
            }
            t.bar.open(None)?;
            assert!(t.bar.shapes() == shut, "{look:?} {position:?}");
        }
        Ok(())
    }

    /// Another month is another piece, under the same arrows; the same one paints nothing.
    #[test]
    fn turning_the_clocks_month_paints_the_month_alone() -> Result<()> {
        let mut t = Seen::with(Settings { calendar_on_clock: true, ..Settings::default() }, 1.0)?;
        t.bar.aside(&t.painter, Panel::Month, &day(12), &mut t.icons)?;
        t.bar.open(Some(Panel::Month))?;
        let mut turn = |month| -> Result<usize> {
            t.bar.aside(&t.painter, Panel::Month, &day(month), &mut t.icons)?;
            assert_eq!(t.bar.dates.parts.len(), 5);
            Ok(t.bar.dates.parts.iter().filter(|p| p.new).count())
        };
        assert_eq!([turn(11)?, turn(11)?, turn(12)?], [1, 0, 1]);
        assert_eq!([(2026, 11), (2026, 12), (2027, 1)].map(|shown| turned(&t.bar.dates.parts, shown, 40.0)), [-40.0, 0.0, 40.0]);
        Ok(())
    }

    /// The clock's month folds to its line and back, with what folds it in the same place of the screen at any edge, and nothing
    /// that can be clicked where the clock was. The mail is there for who has it in the quick settings.
    #[test]
    fn the_clocks_month_folds() -> Result<()> {
        let (extra, when) = (Extra::default(), SystemTime::now());
        for (look, position) in [Look::Islands, Look::Base].into_iter().flat_map(|look| Edge::ALL.map(|edge| (look, edge))) {
            let mut quick_small = Settings::default().quick_small;
            quick_small.push(Tile::Mail);
            let mut t = Seen::with(Settings { look, position, calendar_on_clock: true, notifications: lumbak_core::settings::News::Clock, quick_small, ..Settings::default() }, 1.0)?;
            t.bar.say(&Face::Idle(Greeting::Morning), &mut Icons::new(), None)?;
            let notes: [Noted; 2] = [(2, "a", "Ana", "See you at six", &extra, "a", when), (1, "b", "Build", "Done", &extra, "b", when)];
            let home = Home { notes: &notes, quiet: Some(false), date: "Wednesday, September 30", ..day(12) };
            let tell = |t: &mut Seen| t.bar.aside(&t.painter, Panel::Month, &home, &mut t.icons);
            tell(&mut t)?;
            t.bar.open(Some(Panel::Month))?;
            let has = |t: &Seen, spot| t.bar.home_spot(spot);
            let (fold, open) = (has(&t, Spot::Fold).unwrap(), t.bar.dates_size().1);
            assert!(has(&t, Spot::Later).is_some() && has(&t, Spot::Tile(Tile::Mail)).is_some());
            t.seen(&format!("fold-{look:?}-{position:?}-open"))?;
            assert!(t.bar.fold_month());
            tell(&mut t)?;
            assert_eq!((has(&t, Spot::Fold), has(&t, Spot::Later)), (Some(fold), None), "{look:?} {position:?}");
            assert_eq!(open - t.bar.dates_size().1, t.bar.month_high() - t.bar.px(MONTH));
            let (x, y) = (fold.x + fold.w / 2.0, fold.y + fold.h / 2.0);
            assert!(t.bar.beneath(x, y) == Some(Hit::Home(Spot::Fold)), "{look:?} {position:?}");
            t.seen(&format!("fold-{look:?}-{position:?}-shut"))?;
            assert!(!t.bar.fold_month());
            tell(&mut t)?;
            assert_eq!((has(&t, Spot::Fold), t.bar.dates_size().1), (Some(fold), open), "{look:?} {position:?}");
        }
        Ok(())
    }

    /// With 500 px of what always shows and a month of 280, how many of so many notifications, and the month.
    fn on(room: f32, notes: usize) -> (usize, bool) {
        fits(room, 500.0, &[48.0; 3][..notes], 34.0, 280.0)
    }

    #[test]
    fn with_room_everything_shows() {
        assert_eq!(on(958.0, 3), (3, true));
    }

    #[test]
    fn the_older_notifications_give_way_first() {
        assert_eq!((on(957.0, 3), on(862.0, 3)), ((2, true), (1, true)));
    }

    #[test]
    fn one_notification_goes_before_the_month() {
        assert_eq!((on(861.0, 3), on(861.0, 0)), ((3, false), (0, true)));
    }

    #[test]
    fn one_with_buttons_takes_the_place_of_another() {
        assert_eq!(fits(958.0, 500.0, &[128.0, 48.0, 48.0], 34.0, 280.0), (1, true));
    }

    #[test]
    fn on_the_lowest_screen_neither() {
        assert_eq!((on(500.0, 3), on(500.0, 0)), ((0, false), (0, false)));
    }
}
