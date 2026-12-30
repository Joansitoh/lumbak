//! The mail's subview: the last messages of all the user's mailboxes, by day; one of them, with what it says and what can be done
//! with it (read or not, archived, to the bin); the mailboxes, each
//! with how it is; and adding one. Four pages of the same subview, in cards: a click on a message goes to it, the gear from the list
//! to the mailboxes and back, and with no mailbox there is only the last. The panel stays as high as the list has been. What is read,
//! when, and what is kept is `crate::mail`'s: here it is only shown, from a copy that lasts while it is seen.
//!
//! **All of it is the user's mail.** Nothing here is printed or written anywhere, a password is a dot for each letter from the
//! moment it is typed and is cleared as soon as it is handed over or the subview goes, and what a message says is somebody
//! else's text, already cleaned by `core::mail`: its links are words, and nothing in it is opened. A page that is opened is always
//! one of the fixed ones of `core::mail::PROVIDERS`.
mod adding;
mod list;
mod message;
mod boxes;
mod does;

use adding::{Form, Stage};
use message::whole;
use boxes::{state, why};
pub use does::pasted;
use super::*;
use super::form::{CORNER, HUES, IN, WARNS};
use crate::feeds::mail::{Kept, Lock, Mail, Sees, Turn};
use crate::bar::apps::menu::{self, About, Of, Offer};
use lumbak_core::field::{Field, Way};
use lumbak_core::mail::body::Body as Says;
use lumbak_core::mail::marks;
use lumbak_core::mail::told::{Day, day, hue, letter, short};
use lumbak_core::mail::{Change, Fail, Mailbox, Provider, Secret, Which, oauth};
use lumbak_core::month::Date;
use lumbak_platform::hello::{Click, Refused};
use std::sync::Mutex;
use windows::Win32::Foundation::SYSTEMTIME;
use windows::core::w;

/// The most that is written in a line, in bytes: an address, a server, and any password a server takes.
const LONG: usize = 320;
/// The most messages that are shown.
// ponytail: each is a picture of its own, some 64 KB at 100 %. Painting only those near what shows if more are missed.
const MOST: usize = 40;
/// The panel is never higher with the mail in it.
pub(super) const HIGH: f32 = 560.0;
/// The lists, or what there is to do with a message, and what they and the air under them take from what rolls.
const CHIP: f32 = 28.0;
const LISTS: f32 = CHIP + 8.0;
/// A mailbox's mark in its list's chip, and at the corner of the circle of a message that came to it.
const OWNER: f32 = 16.0;
const BESIDE: f32 = 15.0;
const DAY: f32 = 32.0;
/// A message, and the least of a mailbox; the circle of who it is from, and where its words start.
const MESSAGE: f32 = 52.0;
const MAILBOX: f32 = 56.0;
const ROUND: f32 = 32.0;
/// How much smaller on each side a provider's mark is.
const MARK: f32 = 3.0;
const WORDS: f32 = 56.0;
/// The same circle on the message's page; and how big who it is from and its subject are written there.
const FACE: f32 = 40.0;
const FROM: f32 = 15.0;
const ABOUT: f32 = 16.0;
/// How big those three are in the list, of what they are on the page. (The bar's `face` and `dim`.)
const LESS: [f32; 3] = [ROUND / FACE, 13.0 / FROM, 12.5 / ABOUT];
/// The arrows to the messages at its sides; and a file's line.
const STEP: f32 = 34.0;
/// The mail's sign where one is added.
const BADGE: f32 = 52.0;
const FILE: f32 = 26.0;
/// How much of a text is painted together, in letters and in lines.
const TOGETHER: (usize, usize) = (1500, 60);
/// What takes a mailbox away, at the second press.
const RED: Color = Color { A: 255, R: 196, G: 43, B: 28 };
const BIN: &str = "\u{E74D}";
const CLIP: &str = "\u{E723}";
const ENVELOPE: &str = "\u{E715}";
const OPENED: &str = "\u{E8C3}";
const BOX: &str = "\u{E7B8}";
const PADLOCK: &str = "\u{E72E}";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    /// Nothing is read until the user opens it with Windows Hello.
    Locked,
    #[default]
    List,
    Boxes,
    Add,
    Message,
}

/// A line of the page that adds one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Address,
    Server,
    Password,
}

/// What a click in the subview does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Which(Which),
    /// Only what came to that mailbox, or to any of them again.
    Only(usize),
    /// That message, in the order shown; the one after the open one, or before it; and that one asked for again.
    Message(usize),
    Step(bool),
    Retry,
    /// That is done to the open message.
    Change(Change),
    /// Its mailbox on the web.
    Web,
    /// Of the one whose menu shows.
    Menu(Pick),
    Again,
    /// To the mailboxes, or back from them.
    Boxes,
    /// Of that mailbox: a new password; and away with it, if it is pressed twice.
    Box(usize),
    Bin(usize),
    New,
    Slot(Slot),
    /// The provider's page.
    Page,
    /// It is one of Microsoft's, whatever its domain: to sign in on its page. And nobody waits for that any more.
    Sign,
    Stop,
    /// On with what is written.
    Go,
    /// Windows Hello opens it from now on, or no more; and it is opened, or shut.
    Lock(Turn),
}

/// What the menu of a message offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Open,
    Change(Change),
    Web,
}

/// What an [`Act`] leaves for the loop.
pub enum Asked {
    Nothing,
    /// That page opens, and the panel stays for what is brought from it.
    Page(&'static str),
    /// That one, and the panel goes.
    Web(&'static str),
    /// The settings have other mailboxes: they are to be saved.
    Others,
}

/// What a piece of it is, with all that is painted on it.
#[derive(PartialEq)]
pub enum Bit {
    Again,
    /// Behind the list that shows; and each list, by its name.
    Chosen,
    List(Which, String),
    /// A mailbox among the lists: its address, whether only its messages show, and whether its name is there.
    Only(String, bool, bool),
    /// What is behind some of them; and the name of a day.
    Card(String),
    Day(String),
    Message(String),
    /// Of the open message: who it is from, in a circle and by name, and its subject, whose first line comes from the list; a part of
    /// what it says; a file; and what there is to do with it.
    Round(String),
    From(String),
    About(String, bool),
    Text(String),
    File(String),
    Web(String),
    /// To the one before or after; and whether there is one.
    Step(bool, bool),
    /// What a press does to it: its sign.
    Does(&'static str),
    Said(String),
    /// A row that goes somewhere, by what it says.
    Goes(String),
    /// A mailbox and how it is; and what takes it away, once pressed or not.
    Box(String, String),
    Bin(String, bool),
    Slot(Slot),
    /// A button, by what it says, and whether it is the one to press.
    Button(String, bool),
    Switch,
}

/// What the mailboxes said, to be shown.
struct Told {
    boxes: Vec<Shown>,
    messages: Vec<Message>,
    /// How many are unread of the mailboxes that show; and how many more of them than there is room to show.
    unread: u32,
    more: usize,
    busy: bool,
    /// What was last done to a message couldn't be.
    refused: Option<Fail>,
}

struct Shown {
    address: String,
    /// What it is called where there is little room.
    short: String,
    /// Its provider's mark, by its key.
    mark: &'static str,
    says: String,
    fails: bool,
    /// Its password wasn't taken, or it has to be signed in to again: it asks for that.
    refused: bool,
    /// It is signed in to on Microsoft's page.
    microsoft: bool,
    /// It has said something, sometime.
    read: bool,
}

#[derive(Clone)]
struct Message {
    /// All that is painted, and whose it is; that begins with which one it is.
    key: String,
    which: String,
    /// The mailbox it came to, its mark and what it is called in a few letters, if there are others in the list; and its number there.
    to: String,
    owner: Option<(&'static str, String)>,
    id: u32,
    web: Option<&'static Provider>,
    /// The address it is from, and its whole date.
    address: String,
    when: String,
    letter: String,
    hue: usize,
    from: String,
    subject: String,
    day: String,
    time: String,
    unread: bool,
}

impl Message {
    fn of(of: &Mailbox, m: &lumbak_core::mail::Message, today: Date, short: Option<&str>) -> Message {
        let at = m.at.map(crate::lang::local);
        let (day, time) = at.map_or_else(|| (crate::say("No date", "Sin fecha").into(), String::new()), |at| (called(&at, today), crate::lang::time(Some(&at), false)));
        let subject = crate::feeds::mail::subject_of(m);
        let (which, when) = (format!("{}\n{}\n", of.address(), m.id), at.as_ref().map_or_else(String::new, whole));
        let key = [&*which, &m.from, &subject, &time, if m.unread { "1" } else { "" }, short.unwrap_or_default()].join("\n");
        Message { key, which, to: of.address().into(), owner: short.map(|short| (marks::key(of.provider()), short.into())), id: m.id, web: of.provider(), address: m.address.clone(), when, letter: letter(&m.from), hue: hue(&m.address, &m.from, HUES.len()), from: m.from.clone(), subject, day, time, unread: m.unread }
    }
}

/// The message that is open.
struct Open {
    m: Message,
    /// What it says. None: it is on its way.
    came: Option<std::result::Result<Says, Fail>>,
    /// It took the place of the one before it, 1, or of the one after it, -1.
    from: f32,
}

/// What it showed the last time it was laid.
#[derive(Clone, PartialEq)]
struct Laid {
    page: Page,
    which: Which,
    only: Option<String>,
    /// The message that was open.
    open: String,
}

/// What the subview has, and how many are unread, which its tile says.
#[derive(Default)]
pub(in crate::bar) struct Desk {
    page: Page,
    which: Option<Which>,
    /// Only what came to that mailbox shows.
    only: Option<String>,
    /// None: nobody has told yet.
    told: Option<Told>,
    unread: u32,
    /// Who the newest unread one is from, empty with none unread. None: a mailbox isn't read yet.
    newest: Option<String>,
    form: Option<Form>,
    /// Whether it opens with Windows Hello, which way that is being changed, and why it couldn't be.
    lock: Lock,
    turning: Option<Turn>,
    stuck: Option<Refused>,
    /// The mailbox that goes away at another press; and that one went, but Windows kept its password.
    armed: Option<String>,
    /// The message whose menu shows, or showed last.
    menued: Option<Message>,
    left: bool,
    open: Option<Open>,
    laid: Option<Laid>,
    /// How far down the list was when a message was opened; and how high the panel has been with it, px.
    at: f32,
    tall: f32,
}

impl Desk {
    /// The subview opens: at the list, or where a mailbox was being added.
    pub fn opens(&mut self) {
        (self.page, self.which, self.only) = (if self.form.is_some() { Page::Add } else { Page::List }, None, None);
    }

    /// It is gone. What was being added stays only if the user went for its password or its server is still thinking; and never the password.
    pub fn shut(&mut self) {
        (self.told, self.armed, self.left, self.laid, self.open, self.menued, self.tall) = (None, None, false, None, None, None, 0.0);
        if let Some(form) = self.form.as_mut().filter(|form| form.went || form.sent) {
            form.password.clear();
        } else {
            self.form = None;
        }
    }

    /// To the page before. False: there is none.
    pub fn back(&mut self) -> bool {
        (self.form, self.open) = (None, None);
        (self.armed, self.left) = (None, false);
        let any = self.told.as_ref().is_some_and(|told| !told.boxes.is_empty());
        self.page = match self.page {
            Page::Add if any => Page::Boxes,
            Page::Boxes | Page::Message => Page::List,
            Page::Locked | Page::List | Page::Add => return false,
        };
        true
    }

    fn which(&self) -> Which {
        self.which.unwrap_or(Which::All)
    }

    /// How many are unread, for the tile. None: none are.
    pub fn count(&self) -> Option<String> {
        (self.unread > 0).then(|| many(self.unread))
    }

    /// It is locked.
    pub(in crate::bar::quick) fn is_shut(&self) -> bool { self.lock == Lock::Shut }

    /// Who the newest unread one is from, for the tile; as `core::mail` cleaned it.
    pub fn newest(&self) -> Option<&str> {
        self.newest.as_deref()
    }

    /// What the head says.
    pub fn title(&self) -> &'static str {
        let any = self.told.as_ref().is_some_and(|told| !told.boxes.is_empty());
        match self.page {
            Page::Boxes => crate::say("Mailboxes", "Buzones"),
            Page::Add if any => crate::say("Add a mailbox", "Añadir un buzón"),
            Page::Message => crate::say("Message", "Mensaje"),
            Page::Locked | Page::List | Page::Add => crate::say("Mail", "Correo"),
        }
    }

    /// What is at its end, from there back.
    pub(in crate::bar::quick) fn buttons(&self) -> Vec<(Key, &'static str, Act)> {
        if matches!(self.page, Page::Locked | Page::Message) || self.told.as_ref().is_none_or(|told| told.boxes.is_empty()) {
            return Vec::new();
        }
        let gear = (Key::Aside(Tile::Mail), "\u{E713}", Act::Boxes);
        let again = (Key::Mail(Bit::Again), "\u{E72C}", Act::Again);
        if self.page == Page::Add { vec![gear] } else { vec![gear, again] }
    }

    /// How high the lists are, or what there is to do with a message, which don't roll.
    pub fn over(&self) -> f32 {
        if matches!(self.page, Page::List | Page::Message) && self.told.is_some() { LISTS } else { 0.0 }
    }

    /// That message, of those shown, is opened.
    fn opened(&mut self, n: usize, from: f32) {
        if let Some(m) = self.told.as_ref().and_then(|told| told.messages.get(n)) {
            (self.open, self.page) = (Some(Open { m: m.clone(), came: None, from }), Page::Message);
        }
    }

    /// The one after the open one in the list, or before it.
    fn beside(&self, next: bool) -> Option<usize> {
        let (told, open) = (self.told.as_ref()?, self.open.as_ref()?);
        let now = told.messages.iter().position(|m| m.which == open.m.which)?;
        if next { Some(now + 1).filter(|n| *n < told.messages.len()) } else { now.checked_sub(1) }
    }

    /// How the mailboxes are now. `viewed`: what they say is seen, and not only how many are unread.
    fn hear(&mut self, mails: &Mail, viewed: bool) {
        self.unread = mails.unread();
        ((self.lock, self.turning), self.stuck) = (mails.lock(), mails.stuck());
        let read = mails.boxes().iter().all(|kept| kept.inbox.is_some());
        self.newest = read.then(|| mails.list(Which::Unread).first().map_or_else(String::new, |(_, m)| m.from.clone()));
        if let Some(form) = self.form.as_mut().filter(|form| form.sent) {
            match mails.adding() {
                Some(None) => {}
                Some(Some(fail)) => form.fails(fail),
                None => (self.form, self.page, self.which) = (None, Page::List, None),
            }
        }
        if !viewed {
            return;
        }
        // (Of one that was taken away, all of them.)
        self.only.take_if(|only| mails.boxes().len() < 2 || !mails.boxes().iter().any(|kept| kept.of.is(only)));
        let had = self.told.replace(self.tell(mails));
        // (Read, the open one stays in the list of those that aren't, for its neighbours to be a click away.)
        if let (Some(open), Some(told)) = (&mut self.open, &mut self.told) {
            match told.messages.iter().find(|m| m.which == open.m.which) {
                Some(m) => open.m.unread = m.unread,
                None if open.m.unread != mails.list(Which::Unread).iter().any(|(of, m)| m.id == open.m.id && of.is(&open.m.to)) => open.m.unread ^= true,
                None => {}
            }
            let at = had.as_ref().and_then(|had| had.messages.iter().position(|m| m.which == open.m.which));
            if let Some(at) = at.filter(|_| told.messages.iter().all(|m| m.which != open.m.which)) {
                told.messages.insert(at.min(told.messages.len()), open.m.clone());
            }
        }
        if let Some(open) = self.open.as_mut().filter(|open| open.came.is_none()) {
            open.came = mails.text(&open.m.to, open.m.id).cloned();
        }
        // (With no mailbox there is nothing to see but how one is added.)
        if mails.boxes().is_empty() {
            (self.page, self.open) = (Page::Add, None);
        }
        if self.lock == Lock::Shut {
            (self.page, self.open) = (Page::Locked, None);
        } else if self.page == Page::Locked {
            self.page = Page::List;
        }
        if self.page != Page::Add {
            self.form = None;
        } else if self.form.is_none() {
            self.form = Some(Form::new(""));
        }
    }

    fn tell(&self, mails: &Mail) -> Told {
        let (mut list, now) = (mails.list(self.which()), lumbak_platform::ai::now());
        let shows = |of: &Mailbox| self.only.as_ref().is_none_or(|only| of.is(only));
        list.retain(|(of, _)| shows(of));
        let shorts = short(&mails.boxes().iter().map(|kept| kept.of.address()).collect::<Vec<_>>());
        let short = |of: &Mailbox| mails.boxes().iter().position(|kept| kept.of.is(of.address())).map(|n| &*shorts[n]);
        let several = mails.boxes().len() > 1 && self.only.is_none();
        let today = date(&crate::lang::local(now));
        let shown = |kept: &Kept| Shown { address: kept.of.address().into(), short: short(&kept.of).unwrap_or_default().into(), mark: marks::key(kept.of.provider()), says: state(kept, now), fails: kept.fail.is_some(), refused: kept.fail.is_some_and(Fail::is_theirs), microsoft: kept.of.is_microsoft(), read: kept.inbox.is_some() };
        let unread = mails.boxes().iter().filter(|kept| shows(&kept.of)).filter_map(|kept| kept.inbox.as_ref()).fold(0u32, |all, inbox| all.saturating_add(inbox.unread));
        let more = if self.which() == Which::Unread { (unread as usize).saturating_sub(list.len().min(MOST)) } else { 0 };
        let messages = list.into_iter().take(MOST).map(|(of, m)| Message::of(of, m, today, short(of).filter(|_| several)));
        Told { messages: messages.collect(), unread, more, refused: mails.refused(), busy: mails.boxes().iter().any(|kept| kept.busy), boxes: mails.boxes().iter().map(shown).collect() }
    }

    /// The address of that mailbox, of those shown.
    pub(in crate::bar::quick) fn address(&self, n: usize) -> Option<String> {
        self.told.as_ref()?.boxes.get(n).map(|one| one.address.clone())
    }
}

fn many(count: u32) -> String {
    if count > 99 { "99+".into() } else { count.to_string() }
}

fn date(at: &SYSTEMTIME) -> Date {
    Date { year: at.wYear.into(), month: at.wMonth as u8, day: at.wDay as u8 }
}

/// What the day of that moment is called.
fn called(at: &SYSTEMTIME, today: Date) -> String {
    let how = match day(date(at), today) {
        Day::Today => return crate::say("Today", "Hoy").into(),
        Day::Yesterday => return crate::say("Yesterday", "Ayer").into(),
        Day::Other { this_year: true } => w!("dddd d MMM"),
        Day::Other { this_year: false } => w!("d MMM yyyy"),
    };
    begun(&crate::lang::date(at, how))
}

/// With a capital, as what a line starts with.
pub(super) fn begun(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

/// What of the mail shows on some bar.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Seen {
    counts: bool,
    views: bool,
    adds: bool,
    /// The message that is open.
    reads: Option<u32>,
}

/// What the trial does here.
pub fn plays(bars: &mut [Bar], mails: &mut Mail, chosen: &mut lumbak_core::settings::Settings, what: Sees) -> Result<()> {
    let Some(bar) = bars.first_mut() else { return Ok(()) };
    match what {
        Sees::Opens => {
            bar.open(Some(Panel::Quick))?;
            bar.quick_view(Tile::Mail);
        }
        Sees::Message => _ = bar.mail_does(Act::Message(1), mails, chosen),
        Sees::Next => _ = bar.mail_does(Act::Step(true), mails, chosen),
        Sees::Back => bar.quick_back(),
        Sees::Shuts => bar.open(None)?,
    }
    Ok(())
}

/// At the end of each turn of the loop: by itself the mail is read only while something shows how many are unread, and what is old as
/// its view opens; what a message says while that one is open; and one nobody waits for any more isn't added. True: there is something to tell the bars.
pub fn look(bars: &[Bar], mails: &mut Mail, seen: &mut Seen) -> bool {
    let any = |is: fn(&Bar) -> bool| bars.iter().any(is);
    let open = bars.iter().find_map(Bar::mail_open);
    let now = Seen { counts: any(Bar::mail_counts), views: any(Bar::mailing), adds: any(|bar| bar.quick.mail.form.as_ref().is_some_and(|form| form.sent)), reads: open.map(|open| open.1) };
    let was = std::mem::replace(seen, now);
    if now.counts != was.counts {
        mails.show(now.counts);
    }
    if now.views && !was.views {
        mails.opens();
    }
    if open.is_some() || was.reads.is_some() {
        mails.reads(open);
    }
    if was.adds && !now.adds {
        mails.cancel();
    }
    now != was && (now.counts || now.views)
}

impl Bar {
    /// That message is opened in the mail's subview, which is open or about to be.
    pub fn mail_reads(&mut self, of: &Mailbox, m: &lumbak_core::mail::Message) {
        let today = date(&crate::lang::local(lumbak_platform::ai::now()));
        let desk = &mut self.quick.mail;
        (desk.form, desk.open, desk.page) = (None, Some(Open { m: Message::of(of, m, today, None), came: None, from: 0.0 }), Page::Message);
    }

    /// The mail's subview is open.
    fn mailing(&self) -> bool {
        self.viewing() && self.quick.view == Some(Tile::Mail)
    }

    /// The message that is open: its mailbox, and its number.
    fn mail_open(&self) -> Option<(&str, u32)> {
        self.quick.mail.open.as_ref().filter(|_| self.mailing()).map(|open| (&*open.m.to, open.m.id))
    }

    /// Something shows how many are unread: that subview, or its tile.
    fn mail_counts(&self) -> bool {
        let among = |of, all: &[Tile]| self.chosen.quick_sections.contains(&of) && all.contains(&Tile::Mail);
        let tile = || self.quick.view.is_none() && (among(Section::Small, &self.chosen.quick_small) || among(Section::Wide, &self.chosen.quick_wide));
        self.open == Some(Panel::Quick) && (self.mailing() || tile())
    }

    /// Something can be written there: the keys are for it.
    pub fn mail_writes(&self) -> bool {
        self.mailing() && self.quick.mail.form.is_some()
    }

    /// The user went for a password, or is before Windows Hello: the panel waits, though the keyboard is elsewhere.
    pub fn mail_waits(&self) -> bool {
        self.mailing() && (self.quick.mail.turning.is_some() || self.quick.mail.form.as_ref().is_some_and(|form| form.went))
    }

    /// How the mailboxes are now, to be shown the next time the panel is told how things are.
    pub fn mail(&mut self, mails: &Mail) {
        let viewed = self.quick.view == Some(Tile::Mail);
        self.quick.mail.hear(mails, viewed);
    }

    /// How many are unread, in a tile's corner: that point is the end and the top of it.
    pub(in crate::bar::quick) fn mail_badge(&self, dc: &Context, many: &str, (end, top): (f32, f32)) -> Result<()> {
        let text = self.quick.style.little.tinted(accent::ink(self.accent(false), accent::WORDS));
        let ((w, h), high) = (text.measure(many)?, self.px(16.0));
        let wide = (w + self.px(8.0)).max(high);
        let round = if self.flat() { 0.0 } else { high / 2.0 };
        fill(dc, Shape { x: end - wide, y: top, w: wide, h: high, r: round }, self.accent(false))?;
        text.draw(dc, many, end - wide + ((wide - w) / 2.0).round(), top + ((high - h) / 2.0).round(), f32::MAX)
    }

    /// Under the head, what doesn't roll: each list, and what glides behind the one that shows; or what there is to do with a message. And the arrows of the head turn while it
    /// is read.
    pub(super) fn mail_lists(&self, painter: &Painter, laying: &mut Laying) -> Result<()> {
        let desk = &self.quick.mail;
        let Some(told) = &desk.told else { return Ok(()) };
        if let Some(part) = laying.parts.iter_mut().find(|p| p.key == Key::Mail(Bit::Again))
            && matches!(part.inside, Inside::Spins) != told.busy
        {
            part.inside = if told.busy { Inside::Spins } else { Inside::Nothing };
            part.piece.surface.spin(told.busy)?;
        }
        if desk.page == Page::Message {
            return self.mail_keys(laying);
        }
        if desk.page != Page::List {
            return Ok(());
        }
        let (px, soft) = (|v: f32| self.px(v), self.soft());
        let (left, y, high) = (px(EDGE), px(EDGE) + px(HEAD) + px(AIR), px(CHIP));
        let unread = crate::say("Unread", "Sin leer");
        let lists = [(Which::All, crate::say("All", "Todos").to_string()), (Which::Unread, if told.unread > 0 { format!("{unread}  {}", many(told.unread)) } else { unread.into() })];
        let mut x = 0.0;
        let mut places = [Shape { x: 0.0, y: 0.0, w: 0.0, h: high, r: high / 2.0 * soft }; 2];
        for (place, (_, name)) in places.iter_mut().zip(&lists) {
            (place.x, place.w) = (x, self.face.measure(name)?.0 + px(24.0));
            x += place.w + px(6.0);
        }
        let now = places[usize::from(desk.which() == Which::Unread)];
        let part = laying.piece(Key::Mail(Bit::Chosen), Shape { x: left, y, w: 1.0, h: 1.0, r: 0.0 }, |_| Ok(()))?;
        if let Inside::Dots(plate) = &part.inside {
            plate.go(now)?;
        } else {
            let plate = Plate::new(painter, now, Color { A: 46, ..WHITE })?;
            part.piece.surface.visual().Children()?.InsertAtTop(plate.visual())?;
            part.inside = Inside::Dots(plate);
        }
        self.mail_owners(laying, left + x, told)?;
        for (place, (which, name)) in places.into_iter().zip(lists) {
            let at = Shape { x: left + place.x, y, ..place };
            laying.spots.push((at, Spot::Mail(Act::Which(which))));
            laying.piece(Key::Mail(Bit::List(which, name.clone())), at, |dc| {
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
                self.face.draw(dc, &name, px(12.0), ((high - self.face.measure(&name)?.1) / 2.0).round(), f32::MAX)
            })?;
        }
        Ok(())
    }

    /// The page it is at. `shows`: it was there already, so what is new comes in.
    pub(super) fn tell_mail(&mut self, painter: &Painter, body: &mut Body, shows: bool) -> Result<()> {
        let Content::Rows(stand, parts) = &mut body.content else { return Ok(()) };
        let mut laying = Laying { stand, old: std::mem::take(parts), parts: Vec::new(), signs: Vec::new(), spots: Vec::new() };
        let desk = &self.quick.mail;
        let now = Laid { page: desk.page, which: desk.which(), only: desk.only.clone(), open: desk.open.as_ref().map(|open| open.m.which.clone()).unwrap_or_default() };
        let was = desk.laid.clone();
        let long = match (&desk.told, desk.page) {
            (Some(told), Page::List) => self.mail_list(painter, &mut laying, told)?,
            (Some(_), Page::Locked) => self.mail_locked(painter, &mut laying)?,
            (Some(told), Page::Boxes) => self.mail_boxes(painter, &mut laying, told)?,
            (Some(_), Page::Add) => desk.form.as_ref().map_or(Ok(0.0), |form| self.mail_form(painter, &mut laying, form))?,
            (Some(_), Page::Message) => desk.open.as_ref().map_or(Ok(0.0), |open| self.mail_message(painter, &mut laying, open))?,
            (None, _) => 0.0,
        };
        // As high as the list has been: a click doesn't take what is under the pointer elsewhere.
        let (told, room, around) = (desk.told.is_some(), self.view_room(), self.view_around().2);
        let tall = if now.page == Page::List { desk.tall.max(around + long.min(room)) } else { desk.tall };
        let long = long.max((tall - around).min(room));
        // Another page begins at its top, and the list where it was, with the message that was open in sight.
        let paged = was.as_ref().filter(|was| (was.page, &was.open) != (now.page, &now.open));
        let (into, back) = (paged.is_some_and(|was| was.page == Page::List && now.page == Page::Message), paged.is_some_and(|was| was.page == Page::Message && now.page == Page::List));
        let (from, mut at) = (body.roll.to(), desk.at);
        let row = |parts: &[Part], which: &str| parts.iter().position(|p| matches!(&p.key, Key::Mail(Bit::Message(key)) if key.starts_with(which)));
        // The row that the message goes from, or back to.
        let travels = match paged {
            Some(_) if into => row(&laying.old, &now.open),
            Some(was) if back => row(&laying.parts, &was.open),
            _ => None,
        };
        let mut shift = 0.0;
        if paged.is_some() {
            let mut to = 0.0;
            if into {
                at = from;
            } else if back {
                to = travels.map_or(at, |n| at.max(laying.parts[n].at.y + laying.parts[n].at.h - room).min(laying.parts[n].at.y));
                to = rolled(to, 0.0, long, room);
            }
            // (What was there stays where it is seen, though the strip under it is at another place.)
            shift = to - from;
            for p in laying.old.iter().chain(laying.parts.iter().filter(|p| !p.new)) {
                p.piece.hold(p.piece.goes_across(), p.piece.goes_up() - shift)?;
            }
            body.roll.put(to)?;
            self.quick.point(None)?;
        } else if was.as_ref().is_some_and(|was| (was.which, &was.only) != (now.which, &now.only)) {
            body.roll.go(0.0)?;
        }
        // A page comes from the side it is at, as the subview did.
        let side = |was: &Laid| if was.page == now.page { self.quick.mail.open.as_ref().map_or(0.0, |open| open.from) } else { (now.page as i32 - was.page as i32).signum() as f32 };
        let aside = paged.filter(|_| shows).map_or(0.0, |was| side(was) * self.px(SLIDES));
        let Laying { old, parts: now_there, signs, spots, .. } = laying;
        for (n, p) in now_there.iter().enumerate() {
            if p.new { p.piece.put(p.at.x, -p.at.y)? } else { p.piece.go(p.at.x, -p.at.y, Swing::alone())? }
            if p.new && shows && was.is_some() {
                match (&p.key, travels) {
                    (Key::Mail(Bit::Round(_) | Bit::From(_) | Bit::About(_, true)), Some(_)) if into => {}
                    // (Its words are on their way to it.)
                    (_, Some(row)) if back && row == n => p.piece.surface.enter_after(60, 0.0, 0.0)?,
                    _ if aside != 0.0 => p.piece.surface.enter_after(50, aside, 0.0)?,
                    _ => p.piece.surface.enter_after(60, 0.0, self.px(8.0))?,
                }
            }
        }
        if let Some(n) = travels.filter(|_| shows) {
            let (row, page, y) = if into { (&old[n], &now_there, old[n].at.y + shift) } else { (&now_there[n], &old, now_there[n].at.y) };
            self.mail_travels(stand, (row, y), page, into)?;
        }
        (*parts, body.spots, body.long) = (now_there, spots, long);
        (self.quick.mail.laid, self.quick.mail.at, self.quick.mail.tall) = (told.then_some(now), at, tall);
        for p in old {
            match &p.key {
                Key::Mail(Bit::Round(_) | Bit::From(_) | Bit::About(_, true)) if back && travels.is_some() && shows => {}
                _ if aside != 0.0 => {
                    p.piece.surface.exit(-aside, 0.0)?;
                    leave_in(p.piece.surface.visual(), 150)?;
                }
                _ => p.piece.surface.leave()?,
            }
            self.bin(p);
        }
        signs.into_iter().for_each(|sign| self.bin(sign));
        Ok(())
    }

    fn mail_card(&self, painter: &Painter, laying: &mut Laying, name: &str, down: (f32, f32)) -> Result<f32> {
        self.form_card(painter, laying, Key::Mail(Bit::Card(name.into())), down)
    }

    fn mail_says(&self, laying: &mut Laying, at: (f32, f32, f32), text: &str, pen: &Text) -> Result<f32> {
        self.form_says(laying, Key::Mail(Bit::Said(text.into())), at, text, pen)
    }

    fn mail_warns(&self, laying: &mut Laying, at: (f32, f32, f32), text: &str) -> Result<f32> {
        self.form_warns(laying, Key::Mail(Bit::Said(text.into())), at, text)
    }

    fn mail_goes(&self, laying: &mut Laying, y: f32, what: (&str, &str), act: Act) -> Result<f32> {
        self.form_goes(laying, Key::Mail(Bit::Goes(what.1.into())), y, what, Spot::Mail(act))
    }
}

#[cfg(test)]
mod tests;
