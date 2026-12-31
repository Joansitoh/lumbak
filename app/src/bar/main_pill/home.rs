//! The pill's panel: the day, what is playing, a timer, the last notifications and a month. It is a
//! stack of pieces standing on the pill's foot, each painted when what it says changes, and moved
//! by the compositor. What was painted is written down as it goes: the spots a click can land on.
pub(in crate::bar) use pieces::{Part, Pieces, Spots, Told, Way, Whole, comes, goes, kept, on_card, softened, spots_of, turned};
use pieces::Loud;
pub(in crate::bar) use dates::{Days, Head};
pub use notes::Noted;
pub(in crate::bar) use notes::{Card, card_of};
use notes::Top;
use song::drop_of_glass;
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

mod pieces;
mod dates;
mod notes;
mod song;
mod day;
mod aside;
mod greets;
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
    /// The stacks that don't fit: to those under the ones that show, or back to the first.
    Rest,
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
    let at = Shape { x, y, w: px(34.0), h: px(32.0), r: px(16.0) };
    glyph.centred(dc, what, at)?;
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
    /// Under them all, how many there are in the stacks that don't fit.
    Rest(String),
    /// In blocks of the Start menu, of the timer: its ring; and what starts one.
    Dial(Color),
    Go,
    /// This week; the box to write what there is to do in; and one of those things, done or not: another takes its place.
    Week(Color),
    Write,
    Do(u32, bool),
    /// In one with nothing to tell: that.
    Nothing(&'static str),
    /// The day, with what it stands on; what shows it and puts it away, that sign on its button, which says what it does; and what is on that day in the month.
    Daily,
    Unfold,
    Unfolds(Color),
    UnfoldSays(&'static str),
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

/// An app's icon in that square.
pub(in crate::bar) fn image(dc: &Context, p: &Icon, x: f32, y: f32, side: f32) -> Result<()> {
    fitted(dc, p, side, Shape { x, y, w: side, h: side, r: 0.0 })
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
        let ((some, month), line) = self.with_rest(Panel::Home, gap, |line| fits(room, rest + one + line, &highs, px(NEWS) + px(8.0), tall));
        let rest = rest + line;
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

        let mut deck = self.home.deck.take();
        let mut told = Told { stand: &self.home.stand, old: kept(std::mem::take(&mut self.home.parts), opening), parts: Vec::new() };
        // The head: who it greets and the day, the time across from them.
        let (mut y, mut can) = (over, None);
        let mut loud = None;
        if greets {
            loud = self.greets(home, y, &mut told)?;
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
        if let Some(loud) = loud {
            self.volume_is(painter, loud, &mut parts, opening)?;
        }

        self.moves(painter, home, &mut parts, opening)?;
        self.day_is(can, home);
        self.day_told(painter, &mut parts)?;

        let grows = high > self.home.size.1;
        self.home.size = (wide, high);
        self.spots = spots_of(&parts, self.soft());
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
mod tests;
