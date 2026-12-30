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
use super::*;
use super::form::{CORNER, HUES, IN, WARNS};
use crate::mail::{Kept, Lock, Mail, Sees, Turn};
use crate::bar::menu::{self, About, Of, Offer};
use lumbak_core::field::{Field, Way};
use lumbak_core::mail::body::Body as Says;
use lumbak_core::mail::marks;
use lumbak_core::mail::told::{Day, day, hue, letter, short};
use lumbak_core::mail::{Change, Fail, Mailbox, Provider, Secret, Which, oauth};
use lumbak_core::month::Date;
use lumbak_platform::hello::{Click, Refused};
use std::sync::{Mutex, PoisonError};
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
        let subject = crate::mail::subject_of(m);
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

/// What is known of the address that is being written.
enum Stage {
    /// Not enough of it yet.
    Writing,
    Known(&'static Provider),
    /// Of a domain of somebody's: its server has to be found, or said.
    Own,
    /// Its user signs in on Microsoft's page. (None: of somebody's domain, there.)
    Microsoft(Option<&'static Provider>),
    /// The same, before lumbak is registered there: it can't be added.
    Refused,
}

/// The mailbox that is being added.
struct Form {
    address: Field,
    server: Field,
    password: Field,
    on: Slot,
    /// The address of a domain nobody knows, once the user said that it is all of it.
    settled: String,
    /// Its server wasn't found, so it is asked for.
    asks: bool,
    /// That domain is at Microsoft's, the user said.
    microsoft: bool,
    /// The provider's page was opened: the panel stays while the user is at it.
    went: bool,
    /// It is being tried.
    sent: bool,
    fail: Option<Fail>,
}

impl Form {
    fn new(address: &str) -> Form {
        let mut form = Form { address: Field::long(LONG), server: Field::long(LONG), password: Field::secret(LONG), on: Slot::Address, settled: address.into(), asks: false, microsoft: false, went: false, sent: false, fail: None };
        if form.address.paste(address) {
            form.on = Slot::Password;
        }
        form
    }

    fn stage(&self) -> Stage {
        let text = self.address.text();
        match Mailbox::of(text, "").map(|of| (of.provider(), of.is_microsoft())) {
            Ok((provider, true)) => Stage::Microsoft(provider),
            Ok((Some(provider), _)) => Stage::Known(provider),
            Ok((None, _)) if self.settled == text => if self.microsoft { Stage::Microsoft(None) } else { Stage::Own },
            Err(Fail::Microsoft) => Stage::Refused,
            _ => Stage::Writing,
        }
    }

    /// The lines there are now, down the page.
    fn slots(&self) -> &'static [Slot] {
        match self.stage() {
            Stage::Writing | Stage::Microsoft(_) | Stage::Refused => &[Slot::Address],
            Stage::Own if self.asks => &[Slot::Address, Slot::Server, Slot::Password],
            Stage::Known(_) | Stage::Own => &[Slot::Address, Slot::Password],
        }
    }

    fn field(&self, slot: Slot) -> &Field {
        match slot {
            Slot::Address => &self.address,
            Slot::Server => &self.server,
            Slot::Password => &self.password,
        }
    }

    /// The line that has the keyboard, if anything can be written now.
    fn line(&mut self) -> Option<&mut Field> {
        if self.sent {
            return None;
        }
        self.fail = None;
        Some(match self.on {
            Slot::Address => &mut self.address,
            Slot::Server => &mut self.server,
            Slot::Password => &mut self.password,
        })
    }

    /// On with it: the address is all there, or the server is to be asked. (The password is gone from here once it is handed over.)
    fn goes(&mut self, mails: &mut Mail) {
        if self.sent {
            return;
        }
        self.fail = None;
        match self.stage() {
            Stage::Refused => {}
            Stage::Microsoft(_) => self.signs(mails),
            Stage::Writing => match Mailbox::of(self.address.text(), "") {
                Ok(_) => (self.settled, self.on) = (self.address.text().into(), Slot::Password),
                Err(fail) => (self.fail, self.on) = (Some(fail), Slot::Address),
            },
            Stage::Own if self.asks && self.server.text().is_empty() => self.on = Slot::Server,
            // (By the server that was written, it is one of those too.)
            Stage::Own if self.asks && Mailbox::of(self.address.text(), self.server.text()).is_ok_and(|of| of.is_microsoft()) => self.signs(mails),
            Stage::Known(_) | Stage::Own if self.password.text().is_empty() => self.on = Slot::Password,
            Stage::Known(_) | Stage::Own => match mails.add(self.address.text(), self.password.text(), self.server.text()) {
                Ok(()) => {
                    self.password.clear();
                    self.sent = true;
                }
                Err(fail) => (self.fail, self.on) = (Some(fail), if self.asks { Slot::Server } else { Slot::Address }),
            },
        }
    }

    /// To Microsoft's page, which opens in the browser: the panel waits for the user.
    fn signs(&mut self, mails: &mut Mail) {
        if self.sent {
            return;
        }
        self.password.clear();
        self.on = Slot::Address;
        match mails.sign(self.address.text()) {
            Ok(()) => (self.settled, self.microsoft, self.went, self.sent, self.fail) = (self.address.text().into(), true, true, true, None),
            Err(fail) => self.fail = Some(fail),
        }
    }

    /// The last line there is has the keyboard.
    fn last(&mut self) {
        self.on = self.slots().last().copied().unwrap_or(Slot::Address);
    }

    /// It couldn't be added.
    fn fails(&mut self, fail: Fail) {
        (self.sent, self.fail) = (false, Some(fail));
        self.last();
        if matches!(self.stage(), Stage::Own) && matches!(fail, Fail::NoServer | Fail::Offline | Fail::Server | Fail::Untrusted) {
            (self.asks, self.on) = (true, Slot::Server);
        }
    }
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

/// The whole date of a message.
fn whole(at: &SYSTEMTIME) -> String {
    format!("{}, {}", begun(&crate::lang::date(at, w!("dddd d MMM yyyy"))), crate::lang::time(Some(at), false))
}

/// How long a file is.
fn size(bytes: usize) -> String {
    match bytes as f32 / 1024.0 {
        kb @ ..1000.0 => format!("{:.0} KB", kb.max(1.0)),
        kb => format!("{:.1} MB", kb / 1024.0).replace('.', &crate::lang::numbers().point),
    }
}

/// A text in parts that are painted one by one, each with whole lines of it, unless one is as long as all that.
fn in_parts(text: &str) -> Vec<&str> {
    let (mut all, mut rest) = (Vec::new(), text);
    while !rest.is_empty() {
        let (mut lines, mut end, mut space) = (0, None, None);
        let mut letters = rest.char_indices();
        for (at, c) in letters.by_ref().take(TOGETHER.0) {
            match c {
                '\n' => (lines, end) = (lines + 1, Some(at)),
                ' ' => space = Some(at),
                _ => {}
            }
            if lines == TOGETHER.1 {
                break;
            }
        }
        // (What is left is all of it, or it is cut at a line's end, at a word's, or wherever.)
        let over = letters.next().map(|(at, _)| at);
        let Some(at) = over.map(|over| end.or(space).unwrap_or(over)) else {
            all.push(rest);
            break;
        };
        let (part, more) = rest.split_at(at);
        all.push(part);
        rest = more.strip_prefix(['\n', ' ']).unwrap_or(more);
    }
    all
}

/// How much of `text` fits in a line of `room`, by its words. (None fits: all of it.)
fn first_line(pen: &Text, text: &str, room: f32) -> Result<usize> {
    let mut end = 0;
    for at in text.match_indices(' ').map(|(at, _)| at).chain([text.len()]) {
        if pen.measure(text.get(..at).unwrap_or_default())?.0 > room {
            break;
        }
        end = at;
    }
    Ok(if end == 0 { text.len() } else { end })
}

/// How a mailbox is, in plain words.
fn state(kept: &Kept, now: i64) -> String {
    let say = crate::say::<&'static str>;
    match (kept.fail, kept.ago()) {
        _ if kept.busy => say("Reading…", "Leyendo…").into(),
        (Some(Fail::Rejected), _) => say("Password refused. Click here to paste a new one.", "Contraseña rechazada. Haz clic aquí para pegar otra.").into(),
        (Some(Fail::SignIn), _) => say("Microsoft wants you to sign in again. Click here.", "Microsoft pide que vuelvas a iniciar sesión. Haz clic aquí.").into(),
        (Some(fail), _) => why(fail).into(),
        (None, Some(ago)) if kept.inbox.is_some() => {
            let time = crate::lang::time(Some(&crate::lang::local(now - ago.as_secs() as i64)), false);
            crate::say(format!("Last read at {time}"), format!("Última lectura: {time}"))
        }
        _ => say("Not read yet", "Sin leer todavía").into(),
    }
}

/// Why one can't be read or added, and what to do.
fn why(fail: Fail) -> &'static str {
    let say = crate::say::<&'static str>;
    match fail {
        Fail::Address => say("That isn't a whole address. Write it like name@example.com.", "Esa dirección no está completa. Escríbela como nombre@ejemplo.com."),
        Fail::Server => say("That isn't the name of a server. Write it like imap.example.com.", "Eso no es el nombre de un servidor. Escríbelo como imap.ejemplo.com."),
        Fail::Microsoft => say("Outlook, Hotmail and Microsoft 365 can't be added yet: they only let in programs registered with Microsoft.", "Outlook, Hotmail y Microsoft 365 no se pueden añadir todavía: solo admiten programas registrados en Microsoft."),
        Fail::SignIn => say("The sign-in with Microsoft is over. Sign in again.", "El inicio de sesión con Microsoft ha terminado. Vuelve a iniciar sesión."),
        Fail::Denied => say("Microsoft gave no permission. If you didn't say no, your organization may have to approve lumbak first.", "Microsoft no ha dado permiso. Si no lo has rechazado tú, puede que tu organización tenga que aprobar lumbak antes."),
        Fail::Shut => say("The mailbox didn't open. Check that IMAP is on in it, and that you signed in with this same address.", "El buzón no se ha abierto. Comprueba que tiene IMAP activado y que has iniciado sesión con esta misma dirección."),
        Fail::NoServer => say("lumbak didn't find its server. Write it here: your provider's help has it, as IMAP.", "lumbak no ha encontrado su servidor. Escríbelo aquí: está en la ayuda de tu proveedor, como IMAP."),
        Fail::Offline => say("Its server doesn't answer. Check your connection and try again.", "Su servidor no responde. Revisa tu conexión y vuelve a probar."),
        Fail::Untrusted => say("The server couldn't prove who it is, so your password wasn't sent. Check its name, or try on another network.", "El servidor no ha podido demostrar quién es y no se le ha enviado tu contraseña. Revisa su nombre o prueba en otra red."),
        Fail::Rejected => say("The address or the password was refused. Paste it again, or make a new one.", "Ha rechazado la dirección o la contraseña. Vuelve a pegarla o crea otra."),
        Fail::Busy => say("Its server is busy. Try again in a few minutes.", "Su servidor está ocupado. Prueba dentro de unos minutos."),
        Fail::Unexpected => say("Its server answered something lumbak doesn't understand. Try again later.", "Su servidor ha respondido algo que lumbak no entiende. Prueba más tarde."),
        Fail::Gone => say("This message isn't in the mailbox any more.", "Este mensaje ya no está en el buzón."),
        Fail::NotKept => say("Windows didn't keep what opens the mailbox. Try again.", "Windows no ha guardado lo que abre el buzón. Vuelve a probar."),
    }
}

/// Why Windows Hello didn't.
fn stuck(why: Refused) -> &'static str {
    let say = crate::say::<&'static str>;
    match why {
        Refused::Gone => say("Windows Hello can't open it any more: its PIN or its key is another. Take the lock off and write the password of each mailbox again.", "Windows Hello ya no puede abrirlo: su PIN o su clave son otros. Quita el bloqueo y vuelve a escribir la contraseña de cada buzón."),
        _ => say("Windows Hello can't be used now. Check in Windows' settings that it is set up.", "Windows Hello no se puede usar ahora. Comprueba en la configuración de Windows que está activado."),
    }
}

/// What was copied, for the line it was asked for.
static PASTED: Mutex<Option<(Slot, Secret)>> = Mutex::new(None);

/// It came: into its line, if that is still the one being written. (A password must not end where letters are seen.)
pub fn pasted(bars: &mut [Bar]) {
    let Some((slot, text)) = PASTED.lock().unwrap_or_else(PoisonError::into_inner).take() else { return };
    let form = bars.iter_mut().filter(|bar| bar.mail_writes()).find_map(|bar| bar.quick.mail.form.as_mut()).filter(|form| form.on == slot);
    if let Some(line) = form.and_then(Form::line) {
        line.paste(text.text());
    }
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

    /// Something was typed.
    pub fn mail_typed(&mut self, unit: u16) {
        if let Some(line) = self.quick.mail.form.as_mut().and_then(Form::line) {
            line.typed(unit);
        }
    }

    /// Ctrl+V: what was copied is on its way (`WM_MAIL`; see `pasted`). `made_up`: what the user has copied isn't read.
    pub fn mail_paste(&self, made_up: bool) {
        let Some(slot) = self.quick.mail.form.as_ref().map(|form| form.on) else { return };
        std::thread::spawn(move || {
            let text = if made_up { Some(if slot == Slot::Address { "vera@gmail.com" } else { "abcd efgh ijkl mnop" }.to_string()) } else { lumbak_platform::clipboard::text(LONG) };
            *PASTED.lock().unwrap_or_else(PoisonError::into_inner) = text.map(|text| (slot, Secret::new(text)));
            crate::post(crate::WM_MAIL);
        });
    }

    /// A key that isn't text. (`words`: with Ctrl; `keeps`: with Shift.) What it asks for, if it is something.
    pub fn mail_key(&mut self, key: usize, words: bool, keeps: bool) -> Option<Act> {
        let form = self.quick.mail.form.as_mut()?;
        let way = match key {
            0x0D /* Enter */ => return Some(Act::Go),
            0x09 /* Tab */ => {
                let slots = form.slots();
                let now = slots.iter().position(|slot| *slot == form.on).unwrap_or(0);
                form.on = slots[(now + if keeps { slots.len() - 1 } else { 1 }) % slots.len()];
                return None;
            }
            0x2E /* Delete */ => {
                form.line().map(|line| line.delete(words));
                return None;
            }
            0x23 => Way::End,
            0x24 => Way::Home,
            0x25 => Way::Left,
            0x27 => Way::Right,
            _ => return None,
        };
        // (Where the words of a password are is nobody's business.)
        let words = words && form.on != Slot::Password;
        form.line().map(|line| line.go(way, words, keeps));
        None
    }

    /// The menu of the message there: of the row under it, or of the open one, anywhere on its page. False: there is none.
    pub fn mail_menu(&mut self, engine: &Engine, painter: &Painter, beneath: Option<Hit>, point: (f32, f32)) -> Result<bool> {
        let desk = &mut self.quick.mail;
        if self.quick.view != Some(Tile::Mail) || self.open != Some(Panel::Quick) { return Ok(false) }
        let m = match (beneath, &desk.open) {
            (Some(Hit::Quick(Spot::Mail(Act::Message(n)), _)), _) => desk.told.as_ref().and_then(|told| told.messages.get(n)),
            (Some(Hit::Quick(..) | Hit::System), Some(open)) if desk.page == Page::Message => Some(&open.m),
            _ => None,
        };
        let Some(m) = m.cloned() else { return Ok(false) };
        let say = crate::say::<&'static str>;
        let one = |pick, sign, name: &str| Offer { act: menu::Act::Mail(Act::Menu(pick)), sign, name: name.into() };
        let mut first = vec![if m.unread { one(Pick::Change(Change::Seen(true)), OPENED, say("Mark as read", "Marcar como leído")) } else { one(Pick::Change(Change::Seen(false)), ENVELOPE, say("Mark as unread", "Marcar como no leído")) }];
        if desk.page == Page::List { first.insert(0, one(Pick::Open, "\u{E8E5}", say("Open", "Abrir"))); }
        let mut offers = vec![first, vec![one(Pick::Change(Change::Archive), BOX, say("Archive", "Archivar")), one(Pick::Change(Change::Bin), BIN, say("Delete", "Eliminar"))]];
        if let Some(to) = m.web.map(|of| of.name) { offers.push(vec![one(Pick::Web, AWAY, &crate::say(format!("Go to {to}"), format!("Ir a {to}")))]); }
        let about = About { on: beneath.unwrap_or(Hit::System), name: &m.from, of: Of::Offers(&offers) };
        // (It is told by itself, and not by its place: others may come meanwhile.)
        desk.menued = Some(m.clone());
        self.menu(engine, painter, point, Some(&about)).map(|()| true)
    }

    /// A click there, or Enter.
    pub fn mail_does(&mut self, act: Act, mails: &mut Mail, chosen: &mut lumbak_core::settings::Settings) -> Asked {
        let desk = &mut self.quick.mail;
        let armed = std::mem::take(&mut desk.armed);
        desk.left = false;
        match act {
            Act::Which(which) => desk.which = Some(which),
            Act::Only(n) => desk.only = desk.address(n).filter(|one| desk.only.as_ref() != Some(one)),
            Act::Message(n) => desk.opened(n, 0.0),
            Act::Step(next) => {
                if let Some(n) = desk.beside(next) {
                    desk.opened(n, if next { 1.0 } else { -1.0 });
                }
            }
            Act::Retry => {
                if let Some(open) = &mut desk.open {
                    open.came = None;
                    mails.reads_again();
                }
            }
            Act::Change(what) => {
                let Some(open) = &desk.open else { return Asked::Nothing };
                mails.change(&open.m.to, open.m.id, what);
                // (Gone from here, there is nothing more to see of it.)
                if !matches!(what, Change::Seen(_)) {
                    desk.back();
                }
            }
            Act::Menu(pick) => {
                let Some(m) = desk.menued.take() else { return Asked::Nothing };
                match pick {
                    Pick::Open => (desk.open, desk.page) = (Some(Open { m, came: None, from: 0.0 }), Page::Message),
                    Pick::Web => return m.web.map_or(Asked::Nothing, |of| Asked::Web(of.web)),
                    Pick::Change(what) => {
                        mails.change(&m.to, m.id, what);
                        if !matches!(what, Change::Seen(_)) && desk.open.is_some() { desk.back(); }
                    }
                }
            }
            Act::Web => return desk.open.as_ref().and_then(|open| open.m.web).map_or(Asked::Nothing, |of| Asked::Web(of.web)),
            Act::Again => {
                mails.again();
                if !mails.boxes().iter().any(|kept| kept.busy) {
                    // (All were read a moment ago: one turn says that it was heard.)
                    let button = self.quick.parts.iter().find(|p| p.key == Key::Mail(Bit::Again));
                    _ = button.map(|part| part.piece.surface.round());
                }
            }
            Act::Boxes => (desk.page, desk.form) = (if desk.page == Page::List { Page::Boxes } else { Page::List }, None),
            Act::New => (desk.page, desk.form) = (Page::Add, Some(Form::new(""))),
            Act::Box(n) => {
                if let Some(one) = desk.told.as_ref().and_then(|told| told.boxes.get(n)) {
                    let mut form = Form { microsoft: one.microsoft, ..Form::new(&one.address) };
                    form.last();
                    (desk.page, desk.form) = (Page::Add, Some(form));
                }
            }
            Act::Bin(n) => {
                let Some(address) = desk.address(n) else { return Asked::Nothing };
                if armed.as_ref() == Some(&address) {
                    desk.left = !mails.remove(&address, chosen);
                    return Asked::Others;
                }
                desk.armed = Some(address);
            }
            Act::Slot(slot) => {
                if let Some(form) = &mut desk.form {
                    form.on = slot;
                }
            }
            Act::Page => {
                if let Some(form) = &mut desk.form
                    && let Stage::Known(provider) | Stage::Microsoft(Some(provider)) = form.stage()
                {
                    form.went = true;
                    form.last();
                    return Asked::Page(provider.page);
                }
            }
            Act::Sign => {
                if let Some(form) = &mut desk.form {
                    form.signs(mails);
                }
            }
            // (`look` tells whoever waits.)
            Act::Stop => {
                if let Some(form) = &mut desk.form {
                    (form.sent, form.went) = (false, false);
                }
            }
            Act::Go => {
                if let Some(form) = &mut desk.form {
                    form.goes(mails);
                }
            }
            Act::Lock(turn) => mails.turns(turn, Click::now(self.screen.input().0 as isize)),
        }
        Asked::Nothing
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

    /// Beside the lists, from `x`: each mailbox, by its mark and its name while there is room for them, to see only what came to it.
    // ponytail: some seven fit by their marks alone. A page of them if anyone has more.
    fn mail_owners(&self, laying: &mut Laying, x: f32, told: &Told) -> Result<()> {
        if told.boxes.len() < 2 {
            return Ok(());
        }
        let (px, high, soft) = (|v: f32| self.px(v), self.px(CHIP), self.soft());
        let (y, side, end) = (px(EDGE) + px(HEAD) + px(AIR), px(OWNER), px(WIDE) - px(EDGE));
        let mut wide = Vec::new();
        for one in &told.boxes {
            wide.push(px(7.0) + side + px(5.0) + self.dim.measure(&one.short)?.0.ceil() + px(10.0));
        }
        let from = x + px(6.0);
        let named = from + wide.iter().sum::<f32>() + px(5.0) * (wide.len() - 1) as f32 <= end;
        // (Against the end: they are another kind of choice than the two before them.)
        let step = |w: f32| w + px(5.0);
        let all = wide.iter().map(|w| step(if named { *w } else { high })).sum::<f32>() - px(5.0);
        let mut x = (end - all).max(from);
        for (n, one) in told.boxes.iter().enumerate() {
            let at = Shape { x, y, w: if named { wide[n] } else { high }, h: high, r: high / 2.0 * soft };
            if at.x + at.w > end {
                break;
            }
            let on = self.quick.mail.only.as_ref() == Some(&one.address);
            laying.spots.push((at, Spot::Mail(Act::Only(n))));
            laying.piece(Key::Mail(Bit::Only(one.address.clone(), on, named)), at, |dc| {
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, if on { self.accent(false) } else { RAISED })?;
                let left = if named { px(7.0) } else { ((high - side) / 2.0).round() };
                self.mail_mark(dc, (one.mark, &one.address), Shape { x: left, y: ((high - side) / 2.0).round(), w: side, h: side, r: side / 2.0 }, on)?;
                if named {
                    let pen = self.dim.tinted(if on { accent::ink(self.accent(false), accent::WORDS) } else { WHITE });
                    pen.draw(dc, &one.short, left + side + px(5.0), ((high - pen.measure(&one.short)?.1) / 2.0).round(), f32::MAX)?;
                }
                Ok(())
            })?;
            x += step(at.w);
        }
        Ok(())
    }

    /// A mailbox's mark: its provider's, or its letter if nobody knows it. `on`: over the accent, which may be of its colours.
    fn mail_mark(&self, dc: &Context, (mark, address): (&str, &str), at: Shape, on: bool) -> Result<()> {
        match marks::of(mark).filter(|_| mark != marks::ANY) {
            Some(of) => {
                if on {
                    let out = self.px(2.0);
                    fill(dc, Shape { x: at.x - out, y: at.y - out, w: at.w + 2.0 * out, h: at.h + 2.0 * out, r: at.r + out }, WHITE)?;
                }
                lumbak_compose::mark(dc, of, (at.x, at.y), at.w)
            }
            None => self.form_circle(dc, at, (&letter(address), hue(address, "", HUES.len())), &self.quick.style.little),
        }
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

    /// Who a message is from and its subject go `into` its page from its row in the list, which is `y` px down, or back to it: those of
    /// the page are what is seen of them meanwhile.
    fn mail_travels(&self, stand: &Stand, (row, y): (&Part, f32), page: &[Part], into: bool) -> Result<()> {
        let (places, swing) = (self.mail_places(row.at)?, Swing::alone());
        let all = stand.visual().Children()?;
        for p in page {
            let n = match p.key {
                Key::Mail(Bit::Round(_)) => 0,
                Key::Mail(Bit::From(_)) => 1,
                Key::Mail(Bit::About(_, true)) => 2,
                _ => continue,
            };
            let (x, up, less) = (row.at.x + places[n].x, -(y + places[n].y), LESS[n]);
            // (It is over all that comes and goes.)
            all.Remove(p.piece.surface.visual())?;
            all.InsertAtTop(p.piece.surface.visual())?;
            if into {
                p.piece.put(x, up)?;
                p.piece.size(less, 1.0, swing)?;
                p.piece.go(p.at.x, -p.at.y, swing)?;
            } else {
                p.piece.size(1.0, less, swing)?;
                p.piece.go(x, up, swing)?;
                p.piece.surface.fade_after(THERE, 0.0)?;
            }
        }
        let Inside::Row(words, _) = &row.inside else { return Ok(()) };
        if into {
            return row.piece.surface.visual().Children()?.RemoveAll();
        }
        words.visual().SetOpacity(0.0)?;
        words.fade_after(THERE, 1.0)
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

    /// Where in a message's row its circle, who it is from and its subject are.
    fn mail_places(&self, row: Shape) -> Result<[Shape; 3]> {
        let px = |v: f32| self.px(v);
        let (left, side, nh, sh) = (px(WORDS), px(ROUND), self.face.measure("0")?.1, self.dim.measure("0")?.1);
        let (top, w) = (((row.h - nh - sh) / 2.0).round(), row.w - left - px(10.0));
        Ok([Shape { x: px(14.0), y: ((row.h - side) / 2.0).round(), w: side, h: side, r: side / 2.0 }, Shape { x: left, y: top, w, h: nh, r: 0.0 }, Shape { x: left, y: top + nh, w, h: sh, r: 0.0 }])
    }

    /// The messages, a card for each day.
    fn mail_list(&self, painter: &Painter, laying: &mut Laying, told: &Told) -> Result<f32> {
        let (px, (x, w), (left, inner)) = (|v: f32| self.px(v), self.form_room(), self.form_inside());
        let mut y = 0.0;
        let failed: Vec<&Shown> = told.boxes.iter().filter(|one| one.fails).collect();
        let warns = match &failed[..] {
            [] => None,
            [one] => Some(crate::say(format!("{} can't be read", one.address), format!("No se puede leer {}", one.address))),
            some => Some(crate::say(format!("{} mailboxes can't be read", some.len()), format!("No se pueden leer {} buzones", some.len()))),
        };
        if let Some(text) = &warns {
            y = self.mail_goes(laying, y, (WARNS, text), Act::Boxes)? + px(GAP);
        }
        if let Some(fail) = told.refused {
            let text = match fail {
                Fail::Unexpected => crate::say("Its server wouldn't do that. Do it in the mailbox's own page.", "Su servidor no ha querido hacerlo. Hazlo desde la página de tu correo."),
                fail => why(fail),
            };
            y = self.mail_warns(laying, (left, y, inner), text)? + px(GAP);
        }
        if told.messages.is_empty() {
            let text = if told.busy && !told.boxes.iter().all(|one| one.read) {
                crate::say("Reading…", "Leyendo…")
            } else if self.quick.mail.which() == Which::Unread {
                crate::say("You have read them all.", "Los has leído todos.")
            } else if told.boxes.iter().any(|one| one.read) {
                crate::say("There are no messages.", "No hay mensajes.")
            } else {
                return Ok(y); // (why is said over it)
            };
            let end = self.mail_says(laying, (left, y + px(IN), inner), text, &self.dim)? + px(IN);
            return Ok(self.mail_card(painter, laying, "", (y, end))? - px(GAP));
        }
        let mut n = 0;
        for of_day in told.messages.chunk_by(|a, b| a.day == b.day) {
            let (from, day) = (y, &of_day[0].day);
            laying.piece(Key::Mail(Bit::Day(day.clone())), Shape { x: left, y: y + px(10.0), w: inner, h: px(OVER - 4.0), r: 0.0 }, |dc| self.dim.draw(dc, day, 0.0, 0.0, inner))?;
            y += px(DAY);
            for m in of_day {
                let at = Shape { x: x + px(4.0), y, w: w - px(8.0), h: px(MESSAGE) - px(2.0), r: self.form_round(CORNER - 4.0) };
                laying.spots.push((at, Spot::Mail(Act::Message(n))));
                let [circle, from, about] = self.mail_places(at)?;
                let time = self.dim.measure(&m.time)?;
                let part = laying.piece(Key::Mail(Bit::Message(m.key.clone())), at, |dc| {
                    if m.unread {
                        let dot = px(6.0);
                        fill(dc, Shape { x: px(4.0), y: ((at.h - dot) / 2.0).round(), w: dot, h: dot, r: dot / 2.0 }, self.accent(false))?;
                    }
                    self.dim.draw(dc, &m.time, at.w - px(10.0) - time.0, from.y + ((from.h - time.1) / 2.0).round(), f32::MAX)
                })?;
                if part.new {
                    // (By themselves: they are what goes to the message's page.)
                    let words = Surface::new(painter, at.w as u32, at.h as u32)?;
                    words.paint(|dc| {
                        let (name, subject) = if m.unread { (self.face.clone(), self.dim.tinted(Color { A: 225, ..WHITE })) } else { (self.face.tinted(Color { A: 190, ..WHITE }), self.dim.clone()) };
                        self.form_circle(dc, circle, (&m.letter, m.hue), &self.face)?;
                        name.draw(dc, &m.from, from.x, from.y, from.w - time.0 - px(10.0))?;
                        // (Whose it is, at the corner of who it is from and by its name under the time.)
                        let mut room = about.w;
                        if let Some((mark, short)) = &m.owner {
                            let side = px(BESIDE);
                            let corner = Shape { x: circle.x + circle.w - side + px(4.0), y: circle.y + circle.h - side + px(3.0), w: side, h: side, r: side / 2.0 };
                            let round = px(1.5);
                            fill(dc, Shape { x: corner.x - round, y: corner.y - round, w: side + 2.0 * round, h: side + 2.0 * round, r: side / 2.0 + round }, WHITE)?;
                            self.mail_mark(dc, (mark, &m.to), corner, false)?;
                            let pen = self.dim.tinted(Color { A: 130, ..WHITE });
                            let w = pen.measure(short)?.0.min(about.w * 0.4);
                            pen.draw(dc, short, about.x + about.w - w, about.y, w)?;
                            room -= w + px(10.0);
                        }
                        subject.draw(dc, &m.subject, about.x, about.y, room)
                    })?;
                    part.piece.surface.visual().Children()?.InsertAtTop(words.visual())?;
                    part.inside = Inside::Row(words, true);
                }
                (y, n) = (y + px(MESSAGE), n + 1);
            }
            y = self.mail_card(painter, laying, day, (from, y + px(2.0)))?;
        }
        y -= px(GAP);
        if told.more > 0 {
            let more = told.more;
            y = self.mail_says(laying, (left, y + px(12.0), inner), &crate::say(format!("And {more} more unread, on its page"), format!("Y {more} más sin leer, en su página")), &self.dim)?;
        }
        Ok(y)
    }

    /// What there is to do with the open message, over it: read or not, kept or thrown away; its mailbox on the web, and the messages at its sides.
    fn mail_keys(&self, laying: &mut Laying) -> Result<()> {
        let (px, desk) = (|v: f32| self.px(v), &self.quick.mail);
        let (y, h, r, end) = (px(EDGE) + px(HEAD) + px(AIR), px(CHIP), self.form_round(CHIP / 2.0), px(WIDE) - px(EDGE));
        let key = |laying: &mut Laying, x: f32, bit: Bit, sign: &str, act: Option<Act>| -> Result<()> {
            let (at, ink) = (Shape { x, y, w: px(STEP), h, r }, Color { A: if act.is_some() { 255 } else { 70 }, ..WHITE });
            laying.spots.extend(act.map(|act| (at, Spot::Mail(act))));
            laying.piece(Key::Mail(bit), at, |dc| {
                let (w, high) = self.quick.style.mark.measure(sign)?;
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
                self.quick.style.mark.tinted(ink).draw(dc, sign, ((at.w - w) / 2.0).round(), ((h - high) / 2.0).round(), f32::MAX)
            })?;
            Ok(())
        };
        let Some(open) = &desk.open else { return Ok(()) };
        let seen = if open.m.unread { (OPENED, Change::Seen(true)) } else { (ENVELOPE, Change::Seen(false)) };
        for (n, (sign, what)) in [seen, (BOX, Change::Archive), (BIN, Change::Bin)].into_iter().enumerate() {
            key(laying, px(EDGE + n as f32 * (STEP + 6.0)), Bit::Does(sign), sign, Some(Act::Change(what)))?;
        }
        if let Some(of) = open.m.web {
            let (text, mark) = (of.name.to_string(), &self.quick.style.mark);
            let ((w, high), (mw, mh)) = (self.face.measure(&text)?, mark.measure(AWAY)?);
            let w = w + mw + px(32.0);
            let at = Shape { x: end - px(2.0 * STEP + 12.0) - w, y, w, h, r };
            laying.spots.push((at, Spot::Mail(Act::Web)));
            laying.piece(Key::Mail(Bit::Web(text.clone())), at, |dc| {
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
                self.face.draw(dc, &text, px(12.0), ((h - high) / 2.0).round(), f32::MAX)?;
                mark.draw(dc, AWAY, at.w - px(12.0) - mw, ((h - mh) / 2.0).round(), f32::MAX)
            })?;
        }
        // (Each in its place, and seen, also with no other there: a gap would look like a mistake.)
        for (next, sign, x) in [(false, "\u{E70E}", end - px(2.0 * STEP + 6.0)), (true, "\u{E70D}", end - px(STEP))] {
            let there = desk.beside(next).is_some();
            key(laying, x, Bit::Step(next, there), sign, there.then_some(Act::Step(next)))?;
        }
        Ok(())
    }

    /// A message: who, what about, when and to which mailbox; what it says; and what is attached.
    fn mail_message(&self, painter: &Painter, laying: &mut Laying, open: &Open) -> Result<f32> {
        let (px, (x, w), m) = (|v: f32| self.px(v), self.form_inside(), &open.m);
        let (face, big, dim) = (self.form_pen(painter, FROM)?, self.form_pen(painter, ABOUT)?, &self.dim);
        let (circle, beside) = (Shape { x: 0.0, y: 0.0, w: px(FACE), h: px(FACE), r: px(FACE) / 2.0 }, px(FACE + 12.0));
        laying.piece(Key::Mail(Bit::Round(m.which.clone())), Shape { x, y: px(IN), ..circle }, |dc| self.form_circle(dc, circle, (&m.letter, m.hue), &self.form_pen(painter, 13.0 / LESS[0])?))?;
        // (With no name, the address is what is in its place.)
        let address = if m.address == m.from { "" } else { &m.address };
        let ((_, nh), (_, ah), room) = (face.measure("0")?, dim.measure("0")?, w - beside);
        let top = px(IN) + ((circle.h - nh - if address.is_empty() { 0.0 } else { ah }) / 2.0).round();
        laying.piece(Key::Mail(Bit::From(m.which.clone())), Shape { x: x + beside, y: top, w: room, h: nh, r: 0.0 }, |dc| face.draw(dc, &m.from, 0.0, 0.0, room))?;
        if !address.is_empty() {
            self.mail_says(laying, (x + beside, top + nh, room), address, dim)?;
        }
        // The subject, whole: its first line is what was in the list.
        let mut y = px(IN) + circle.h + px(12.0);
        let (first, rest) = m.subject.split_at(first_line(&big, &m.subject, w)?);
        for (text, is_first) in [(first, true), (rest.trim_start(), false)].into_iter().filter(|(text, _)| !text.is_empty()) {
            let high = big.high(text, w, 8)?;
            laying.piece(Key::Mail(Bit::About(m.which.clone(), is_first)), Shape { x, y, w, h: high, r: 0.0 }, |dc| big.write(dc, text, (0.0, 0.0), w, 8))?;
            y += high;
        }
        y += px(8.0);
        for text in [m.when.clone(), crate::say(format!("To {}", m.to), format!("Para {}", m.to))].iter().filter(|text| !text.is_empty()) {
            y = self.mail_says(laying, (x, y, w), text, dim)?;
        }
        let from = self.mail_card(painter, laying, "head", (0.0, y + px(IN)))?;
        // What it says.
        y = from + px(IN);
        let says = match &open.came {
            None => {
                y = self.mail_says(laying, (x, y, w), crate::say("Reading…", "Leyendo…"), dim)?;
                None
            }
            Some(Err(fail)) => {
                y = self.mail_warns(laying, (x, y, w), why(*fail))? + px(12.0);
                y = self.mail_button(painter, laying, (x, y, w), (crate::say("Try again", "Reintentar"), false), Some(Act::Retry))?;
                None
            }
            Some(Ok(says)) => Some(says),
        };
        let Some(says) = says else { return Ok(self.mail_card(painter, laying, "says", (from, y + px(IN)))? - px(GAP)) };
        let pen = dim.tinted(Color { A: 235, ..WHITE });
        for part in in_parts(&says.text) {
            let lines = part.len() + 1; // (more than it can take)
            let high = pen.high(part, w, lines)?;
            laying.piece(Key::Mail(Bit::Text(part.into())), Shape { x, y, w, h: high, r: 0.0 }, |dc| pen.write(dc, part, (0.0, 0.0), w, lines))?;
            y += high;
        }
        let ends = match (says.text.is_empty(), says.more) {
            (true, _) => Some(crate::say("There is no text in this message that can be shown here.", "Este mensaje no tiene texto que se pueda mostrar aquí.")),
            (_, true) => Some(crate::say("The message goes on, but no more of it is shown here.", "El mensaje sigue, pero aquí no se muestra más.")),
            _ => None,
        };
        if let Some(text) = ends {
            y = self.mail_says(laying, (x, if says.text.is_empty() { y } else { y + px(12.0) }, w), text, dim)?;
        }
        y = self.mail_card(painter, laying, "says", (from, y + px(IN)))?;
        if says.files.is_empty() && !says.cut {
            return Ok(y - px(GAP));
        }
        // What is attached: only told.
        let from = y;
        y = self.mail_says(laying, (x, y + px(12.0), w), crate::say("Attachments", "Adjuntos"), dim)? + px(4.0);
        for (n, file) in says.files.iter().enumerate() {
            let name = if file.name.is_empty() { crate::say("No name", "Sin nombre") } else { &file.name };
            let long = file.size.map(size).unwrap_or_default();
            laying.piece(Key::Mail(Bit::File(format!("{n}\n{name}\n{long}"))), Shape { x, y, w, h: px(FILE), r: 0.0 }, |dc| {
                let ((_, gh), (_, h), (lw, lh)) = (self.glyph.measure(CLIP)?, pen.measure(name)?, dim.measure(&long)?);
                self.glyph.draw(dc, CLIP, 0.0, ((px(FILE) - gh) / 2.0).round(), f32::MAX)?;
                pen.draw(dc, name, px(26.0), ((px(FILE) - h) / 2.0).round(), w - px(26.0 + 10.0) - lw)?;
                dim.draw(dc, &long, w - lw, ((px(FILE) - lh) / 2.0).round(), f32::MAX)
            })?;
            y += px(FILE);
        }
        if says.cut {
            y = self.mail_says(laying, (x, y + px(4.0), w), crate::say("The message is too long to tell all it has.", "El mensaje es demasiado largo para decir todos los que tiene."), dim)?;
        }
        Ok(self.mail_card(painter, laying, "files", (from, y + px(12.0)))? - px(GAP))
    }

    /// The mailboxes, each with how it is and what takes it away; and at the end, adding one.
    fn mail_boxes(&self, painter: &Painter, laying: &mut Laying, told: &Told) -> Result<f32> {
        let (px, (x, w), r) = (|v: f32| self.px(v), self.form_room(), self.form_round(CORNER));
        let mut y = self.mail_left(laying)?;
        for (n, one) in told.boxes.iter().enumerate() {
            let armed = self.quick.mail.armed.as_ref() == Some(&one.address);
            let says = if armed { crate::say("Press again to take it away, and its password with it.", "Pulsa otra vez para quitarlo, y su contraseña con él.") } else { &one.says };
            let (left, bin, side) = (px(WORDS + 4.0), px(34.0), px(ROUND));
            let room = w - left - bin - px(14.0);
            let ((_, nh), sh) = (self.face.measure(&one.address)?, self.dim.high(says, room, 4)?);
            let at = Shape { x, y, w, h: (nh + sh + px(22.0)).max(px(MAILBOX)), r };
            if one.refused {
                laying.spots.push((at, Spot::Mail(Act::Box(n))));
            }
            laying.piece(Key::Mail(Bit::Box(one.address.clone(), says.into())), at, |dc| {
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
                let circle = Shape { x: px(IN), y: ((at.h - side) / 2.0).round(), w: side, h: side, r: side / 2.0 };
                // (One of nobody known has its letter.)
                match marks::of(one.mark).filter(|_| one.mark != marks::ANY) {
                    Some(mark) => lumbak_compose::mark(dc, mark, (circle.x + px(MARK), circle.y + px(MARK)), side - 2.0 * px(MARK))?,
                    None => self.form_circle(dc, circle, (&letter(&one.address), hue(&one.address, "", HUES.len())), &self.face)?,
                }
                let top = ((at.h - nh - sh) / 2.0).round();
                self.face.draw(dc, &one.address, left, top, room)?;
                self.dim.write(dc, says, (left, top + nh), room, 4)
            })?;
            let away = Shape { x: x + w - bin - px(8.0), y: y + ((at.h - px(32.0)) / 2.0).round(), w: bin, h: px(32.0), r: self.form_round(16.0) };
            laying.spots.push((away, Spot::Mail(Act::Bin(n))));
            laying.piece(Key::Mail(Bit::Bin(one.address.clone(), armed)), away, |dc| {
                if armed {
                    fill(dc, Shape { x: 0.0, y: 0.0, ..away }, RED)?;
                }
                sign(dc, &self.glyph, self.screen.scale, 0.0, 0.0, BIN).map(drop)
            })?;
            y += at.h + px(GAP);
        }
        y = self.mail_goes(laying, y, ("\u{E710}", crate::say("Add a mailbox", "Añadir un buzón")), Act::New)? + px(GAP);
        self.mail_lock(painter, laying, y)
    }

    /// Whether Windows Hello opens the mail, and what that is; and what locks it now.
    fn mail_lock(&self, painter: &Painter, laying: &mut Laying, from: f32) -> Result<f32> {
        let (px, say, (x, w), desk) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside(), &self.quick.mail);
        let on = match desk.turning {
            Some(Turn::On) => true,
            Some(Turn::Off) => false,
            _ => desk.lock != Lock::Off,
        };
        let (high, room) = (px(36.0), w - px(SWITCH.0) - px(12.0));
        let (y, text) = (from + px(6.0), say("Lock with Windows Hello", "Bloquear con Windows Hello"));
        let (_, th) = self.face.measure(text)?;
        self.mail_says(laying, (x, y + ((high - th) / 2.0).round(), room), text, &self.face)?;
        self.form_switch(painter, laying, (Key::Mail(Bit::Switch), Spot::Mail(Act::Lock(if on { Turn::Off } else { Turn::On }))), (x + w - px(SWITCH.0), y, high), on)?;
        let mut y = self.mail_says(laying, (x, y + high, w), say("Your passwords stay sealed until you open the mail with your face, finger or PIN. While it is locked nothing is read and no notifications come.", "Tus contraseñas quedan selladas hasta que abras el correo con tu cara, tu huella o tu PIN. Mientras está bloqueado no se lee nada ni llegan notificaciones."), &self.dim)?;
        if let Some(why) = desk.stuck {
            y = self.mail_warns(laying, (x, y + px(10.0), w), stuck(why))?;
        }
        if desk.lock == Lock::Open {
            y = self.mail_button(painter, laying, (x, y + px(12.0), w), (say("Lock now", "Bloquear ahora"), false), Some(Act::Lock(Turn::Shut)))?;
        }
        Ok(self.mail_card(painter, laying, "lock", (from, y + px(IN)))? - px(GAP))
    }

    /// It is locked: what opens it.
    fn mail_locked(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, say, (x, w), desk) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside(), &self.quick.mail);
        let mut y = self.mail_heads(painter, laying, (0.0, PADLOCK), (say("Your mail is locked", "El correo está bloqueado"), say("Once open, it stays so until you lock it or lumbak closes.", "Una vez abierto, sigue así hasta que lo bloquees o se cierre lumbak.")))?;
        if let Some(why) = desk.stuck {
            y = self.mail_warns(laying, (x, y, w), stuck(why))? + px(12.0);
        }
        // (While Windows asks there is nothing to press here.)
        let free = desk.turning.is_none();
        y = if desk.stuck == Some(Refused::Gone) {
            self.mail_button(painter, laying, (x, y, w), (say("Take the lock off", "Quitar el bloqueo"), true), free.then_some(Act::Lock(Turn::Lose)))?
        } else {
            self.mail_button(painter, laying, (x, y, w), (say("Open with Windows Hello", "Abrir con Windows Hello"), true), free.then_some(Act::Lock(Turn::Open)))?
        };
        Ok(self.mail_card(painter, laying, "locked", (0.0, y + px(IN)))? - px(GAP))
    }

    /// What a card is for, beside its sign, from so far down. Where the rest begins.
    fn mail_heads(&self, painter: &Painter, laying: &mut Laying, (from, of): (f32, &str), (name, says): (&str, &str)) -> Result<f32> {
        let (px, (x, w)) = (|v: f32| self.px(v), self.form_inside());
        let (side, beside, y) = (px(BADGE), px(BADGE + 14.0), from + px(IN));
        let high = self.face.high(name, w - beside, 2)? + px(2.0) + self.dim.high(says, w - beside, 8)?;
        let badge = Shape { x, y: y + ((high - side) / 2.0).round().max(0.0), w: side, h: side, r: self.form_round(16.0) };
        laying.piece(Key::Mail(Bit::Card(of.into())), badge, |dc| {
            let glyph = if self.flat() { Text::plain_glyphs(painter, px(26.0), WHITE)? } else { Text::glyphs(painter, px(26.0), WHITE)? };
            let (gw, gh) = glyph.measure(of)?;
            fill(dc, Shape { x: 0.0, y: 0.0, ..badge }, RAISED)?;
            glyph.draw(dc, of, ((side - gw) / 2.0).round(), ((side - gh) / 2.0).round(), f32::MAX)
        })?;
        let under = self.mail_says(laying, (x + beside, y + ((side - high) / 2.0).round().max(0.0), w - beside), name, &self.face)? + px(2.0);
        self.mail_says(laying, (x + beside, under, w - beside), says, &self.dim)?;
        Ok(y + high.max(side) + px(IN))
    }

    /// That a mailbox went but Windows kept its password, if so. Where it ends.
    fn mail_left(&self, laying: &mut Laying) -> Result<f32> {
        if !self.quick.mail.left {
            return Ok(0.0);
        }
        let (text, (x, w)) = (crate::say("Windows kept its password: delete it in Windows' Credential Manager.", "Windows ha conservado su contraseña: bórrala en el Administrador de credenciales de Windows."), self.form_room());
        Ok(self.mail_warns(laying, (x, 0.0, w), text)? + self.px(12.0))
    }

    /// A mailbox is added, all of it in a card: what it is for, its address, what its provider asks for, and its password.
    fn mail_form(&self, painter: &Painter, laying: &mut Laying, form: &Form) -> Result<f32> {
        let (px, say, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside());
        let from = self.mail_left(laying)?;
        let mut y = self.mail_heads(painter, laying, (from, ENVELOPE), (say("See your last messages here", "Mira aquí tus últimos mensajes"), say("lumbak only reads, and changes nothing. The password stays in Windows, on this PC.", "lumbak solo lee, no cambia nada. La contraseña se queda en Windows, en este PC.")))?;
        y = self.mail_line(painter, laying, (x, y, w), form, Slot::Address)? + px(12.0);
        let stage = form.stage();
        match &stage {
            Stage::Refused => {
                y = self.mail_warns(laying, (x, y, w), why(Fail::Microsoft))?;
                return Ok(self.mail_card(painter, laying, "add", (from, y + px(IN)))? - px(GAP));
            }
            Stage::Microsoft(outlook) => {
                let asks = if outlook.is_some() {
                    say("You sign in on Microsoft's page, in your browser. First turn on IMAP in Outlook on the web: Settings > Mail > Forwarding and IMAP.", "Inicias sesión en la página de Microsoft, en tu navegador. Antes activa IMAP en Outlook en la web: Configuración > Correo > Reenvío e IMAP.")
                } else {
                    say("You sign in on Microsoft's page, in your browser. Your organization may have to approve lumbak first.", "Inicias sesión en la página de Microsoft, en tu navegador. Puede que tu organización tenga que aprobar lumbak antes.")
                };
                y = self.mail_says(laying, (x, y, w), asks, &self.dim)? + px(12.0);
                if let Some(fail) = form.fail {
                    y = self.mail_warns(laying, (x, y, w), why(fail))? + px(12.0);
                }
                // (What stops it isn't where what began it was: a second click there does nothing.)
                y = if form.sent {
                    let y = self.mail_button(painter, laying, (x, y, w), (say("Waiting for Microsoft…", "Esperando a Microsoft…"), false), None)? + px(8.0);
                    self.mail_button(painter, laying, (x, y, w), (say("Cancel", "Cancelar"), false), Some(Act::Stop))?
                } else {
                    self.mail_button(painter, laying, (x, y, w), (say("Sign in with Microsoft", "Iniciar sesión con Microsoft"), true), Some(Act::Sign))?
                };
                if let Some(outlook) = outlook.filter(|_| !form.sent && form.fail == Some(Fail::Shut)) {
                    let name = outlook.name;
                    y = self.mail_button(painter, laying, (x, y + px(8.0), w), (&crate::say(format!("Open the {name} page"), format!("Abrir la página de {name}")), false), Some(Act::Page))?;
                }
                return Ok(self.mail_card(painter, laying, "add", (from, y + px(IN)))? - px(GAP));
            }
            Stage::Known(provider) => {
                let name = provider.name;
                let asks = if provider.app_password {
                    crate::say(format!("{name} asks for a password made only for lumbak. Create it on its page and paste it here."), format!("{name} pide una contraseña hecha solo para lumbak. Créala en su página y pégala aquí."))
                } else {
                    crate::say(format!("It is your usual {name} password. First let other programs read your mail: its page says how."), format!("Es tu contraseña de siempre de {name}. Antes permite que otros programas lean tu correo: su página dice cómo."))
                };
                y = self.mail_says(laying, (x, y, w), &asks, &self.dim)? + px(10.0);
                let opens = if form.went { say("Open the page again", "Abrir la página otra vez").into() } else { crate::say(format!("Open the {name} page"), format!("Abrir la página de {name}")) };
                y = self.mail_button(painter, laying, (x, y, w), (&opens, !form.went), Some(Act::Page))? + px(10.0);
            }
            Stage::Own if form.asks => y = self.mail_line(painter, laying, (x, y, w), form, Slot::Server)? + px(10.0),
            Stage::Own => y = self.mail_says(laying, (x, y, w), say("lumbak will look for its server.", "lumbak buscará su servidor."), &self.dim)? + px(10.0),
            Stage::Writing => {}
        }
        if !matches!(stage, Stage::Writing) {
            y = self.mail_line(painter, laying, (x, y, w), form, Slot::Password)? + px(12.0);
        }
        if let Some(fail) = form.fail {
            y = self.mail_warns(laying, (x, y, w), why(fail))? + px(12.0);
        }
        // (What it is for now stands out once there is something to go on with.)
        let (what, ready) = match &stage {
            Stage::Writing => (say("Continue", "Continuar"), !form.address.text().is_empty()),
            _ if form.sent => (say("Connecting…", "Conectando…"), false),
            _ => (say("Connect", "Conectar"), !form.password.text().is_empty()),
        };
        y = self.mail_button(painter, laying, (x, y, w), (what, ready), (!form.sent).then_some(Act::Go))?;
        // (Nothing in such an address says whether it is.)
        if matches!(stage, Stage::Own) && !form.sent && oauth::client().is_some() {
            y = self.mail_button(painter, laying, (x, y + px(8.0), w), (say("Sign in with Microsoft", "Iniciar sesión con Microsoft"), false), Some(Act::Sign))?;
        }
        Ok(self.mail_card(painter, laying, "add", (from, y + px(IN)))? - px(GAP))
    }

    fn mail_button(&self, painter: &Painter, laying: &mut Laying, at: (f32, f32, f32), (text, lit): (&str, bool), act: Option<Act>) -> Result<f32> {
        self.form_button(painter, laying, Key::Mail(Bit::Button(text.into(), lit)), at, (text, lit), act.map(Spot::Mail))
    }

    /// A line of the page that adds one.
    fn mail_line(&self, painter: &Painter, laying: &mut Laying, at: (f32, f32, f32), form: &Form, slot: Slot) -> Result<f32> {
        let looks = match slot {
            Slot::Address => (ENVELOPE, crate::say("Your e-mail address", "Tu dirección de correo")),
            Slot::Server => ("\u{E774}", crate::say("Its server, like imap.example.com", "Su servidor, como imap.ejemplo.com")),
            Slot::Password => ("\u{E72E}", crate::say("Paste the password here", "Pega aquí la contraseña")),
        };
        self.form_line(painter, laying, (Key::Mail(Bit::Slot(slot)), Spot::Mail(Act::Slot(slot))), at, looks, (form.field(slot), form.on == slot && !form.sent))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{at, has, open, tell};
    use super::*;
    use crate::bar::seen::{Seen as Shot, looked_at};
    use lumbak_core::mail::PROVIDERS;
    use lumbak_core::settings::{Language, Look, Settings};

    fn chosen(look: Look, position: Edge, boxes: &[&str]) -> Settings {
        Settings { look, position, quick_small: vec![Tile::Quiet, Tile::Mail], mail_boxes: boxes.iter().map(|a| Mailbox::of(a, "imap.example.com").unwrap()).collect(), ..Settings::default() }
    }

    const TWO: [&str; 2] = ["vera@gmail.com", "vera.montes@example.org"];

    /// A bar with the mail open, as the loop has it, and nobody's mail.
    struct Desk {
        t: Shot,
        mails: Mail,
        chosen: Settings,
        seen: Seen,
    }

    impl Desk {
        fn new(look: Look, position: Edge, scale: f32, size: (i32, i32), boxes: &[&str]) -> Result<Desk> {
            let mut chosen = chosen(look, position, boxes);
            let mails = Mail::watch(&mut chosen, false, false, |_| {});
            let mut desk = Desk { t: open(chosen.clone(), scale, size).and_then(|t| crate::accent::tell(&t.painter, &chosen, true).map(|()| t))?, mails, chosen, seen: Seen::default() };
            desk.turn()?;
            desk.t.bar.quick_view(Tile::Mail);
            desk.tell()?;
            desk.turn()?;
            Ok(desk)
        }

        fn tell(&mut self) -> Result<()> {
            self.t.bar.mail(&self.mails);
            tell(&mut self.t, 3)?;
            self.t.bar.quick_is_sound("the mail");
            Ok(())
        }

        /// The end of a turn of the loop.
        fn turn(&mut self) -> Result<()> {
            if look(std::slice::from_ref(&self.t.bar), &mut self.mails, &mut self.seen) { self.tell() } else { Ok(()) }
        }

        fn does(&mut self, act: Act) -> Result<Asked> {
            let asked = self.t.bar.mail_does(act, &mut self.mails, &mut self.chosen);
            self.tell()?;
            self.turn()?;
            Ok(asked)
        }

        fn types(&mut self, text: &str) -> Result<()> {
            text.encode_utf16().for_each(|unit| self.t.bar.mail_typed(unit));
            self.tell()
        }

        /// Until nothing is being read nor added.
        fn wait(&mut self) -> Result<()> {
            let end = Instant::now() + Duration::from_secs(20);
            while self.mails.boxes().iter().any(|k| k.busy) || self.mails.adding() == Some(None) || self.mails.lock().1.is_some() {
                assert!(Instant::now() < end);
                std::thread::sleep(Duration::from_millis(20));
                self.mails.came(0, &mut self.chosen);
            }
            self.tell()?;
            self.turn()
        }

        /// Until what the open message says has come.
        fn read(&mut self) -> Result<()> {
            let end = Instant::now() + Duration::from_secs(20);
            while self.open().came.is_none() {
                assert!(Instant::now() < end);
                std::thread::sleep(Duration::from_millis(20));
                self.mails.came(0, &mut self.chosen);
                self.t.bar.mail(&self.mails);
            }
            self.tell()
        }

        fn open(&self) -> &Open { self.t.bar.quick.mail.open.as_ref().unwrap() }

        fn has(&self, act: Act) -> bool { has(&self.t.bar, Spot::Mail(act)) }

        fn page(&self) -> Page { self.t.bar.quick.mail.page }

        fn form(&self) -> &Form { self.t.bar.quick.mail.form.as_ref().unwrap() }

        fn keep(&self, name: &str) -> Result<()> { looked_at(&self.t, &format!("mail-{name}")) }
    }

    fn islands(boxes: &[&str]) -> Result<Desk> { Desk::new(Look::Islands, Edge::Bottom, 1.0, (1000, 1000), boxes) }

    #[test]
    fn with_no_mailbox_it_goes_straight_to_adding_one_and_then_to_its_list() -> Result<()> {
        let mut desk = islands(&[])?;
        assert!(desk.page() == Page::Add && desk.t.bar.mail_writes() && !desk.has(Act::Boxes) && !desk.has(Act::Slot(Slot::Password)));
        desk.keep("first")?;
        desk.types("vera@gmail")?;
        desk.does(Act::Go)?;
        assert_eq!(desk.form().fail, Some(Fail::Address));
        desk.keep("not-whole")?;
        desk.types(".com")?;
        assert!(desk.form().fail.is_none() && desk.has(Act::Page) && desk.has(Act::Slot(Slot::Password)));
        desk.keep("gmail")?;
        // Its page is the one of the table, and the panel waits while the user is there.
        assert!(!desk.t.bar.mail_waits());
        assert!(matches!(desk.does(Act::Page)?, Asked::Page("https://myaccount.google.com/apppasswords")));
        assert!(desk.t.bar.mail_waits() && desk.form().on == Slot::Password && desk.has(Act::Page));
        desk.types("wrong")?;
        desk.keep("password")?;
        assert_eq!(desk.t.bar.mail_key(0x0D, false, false), Some(Act::Go));
        desk.does(Act::Go)?;
        assert!(desk.form().sent && desk.form().password.text().is_empty() && !desk.has(Act::Go));
        desk.keep("connecting")?;
        // (Nothing is written meanwhile.)
        desk.types("more")?;
        assert!(desk.form().password.text().is_empty());
        desk.wait()?;
        assert_eq!((desk.form().fail, desk.form().sent, desk.mails.adding()), (Some(Fail::Rejected), false, None));
        desk.keep("refused")?;
        desk.types("right")?;
        desk.does(Act::Go)?;
        desk.wait()?;
        assert!(desk.page() == Page::List && desk.t.bar.quick.mail.form.is_none() && desk.chosen.mail_boxes.len() == 1 && !desk.t.bar.mail_waits());
        assert!(desk.has(Act::Message(0)));
        Ok(())
    }

    #[test]
    fn of_a_domain_nobody_knows_the_server_is_asked_for_only_if_it_is_not_found() -> Result<()> {
        let mut desk = islands(&[])?;
        desk.types("offline@example.net")?;
        // (It may go on: only the user knows that this is all of it.)
        assert!(!desk.has(Act::Slot(Slot::Password)));
        desk.does(Act::Go)?;
        assert!(desk.has(Act::Slot(Slot::Password)) && !desk.has(Act::Slot(Slot::Server)) && desk.form().on == Slot::Password);
        desk.keep("own-domain")?;
        desk.types("p")?;
        desk.does(Act::Go)?;
        desk.wait()?;
        assert!(desk.has(Act::Slot(Slot::Server)) && desk.form().on == Slot::Server);
        desk.types("no server")?;
        desk.keep("own-server")?;
        // What is no server is said, and the password that wasn't handed over is still there.
        desk.does(Act::Slot(Slot::Password))?;
        desk.types("p")?;
        desk.does(Act::Go)?;
        assert_eq!((desk.form().fail, desk.form().on, desk.form().password.text()), (Some(Fail::Server), Slot::Server, "p"));
        Ok(())
    }

    #[test]
    fn microsofts_has_nothing_to_write_but_its_address() -> Result<()> {
        let mut desk = islands(&[])?;
        desk.types("vera@hotmail.es")?;
        assert!(!desk.has(Act::Slot(Slot::Password)) && !desk.has(Act::Go) && !desk.has(Act::Page));
        assert_eq!(desk.has(Act::Sign), oauth::client().is_some());
        desk.keep("microsoft")
    }

    /// (The rest of it takes lumbak to be registered: until then there is only that it isn't offered.)
    #[test]
    fn microsofts_is_signed_in_to_on_its_page() -> Result<()> {
        let mut desk = islands(&[])?;
        desk.types("vera@example.net")?;
        desk.does(Act::Go)?;
        assert_eq!(desk.has(Act::Sign), oauth::client().is_some());
        if oauth::client().is_none() {
            return Ok(());
        }
        desk.keep("own-domain-microsoft")?;
        // One of somebody's domain: the panel waits while the user is there, and may be told not to.
        desk.does(Act::Sign)?;
        assert!(desk.form().sent && desk.t.bar.mail_waits() && desk.has(Act::Stop) && !desk.has(Act::Sign) && !desk.has(Act::Slot(Slot::Password)));
        desk.keep("microsoft-waits")?;
        desk.does(Act::Stop)?;
        assert!(!desk.form().sent && desk.mails.adding().is_none() && desk.has(Act::Sign) && !desk.t.bar.mail_waits());
        desk.does(Act::Sign)?;
        desk.wait()?;
        assert!(desk.page() == Page::List && desk.chosen.mail_boxes[0].line() == "vera@example.net outlook.office365.com");
        Ok(())
    }

    #[test]
    fn a_password_is_only_dots_and_goes_with_the_subview() -> Result<()> {
        let mut desk = islands(&[])?;
        desk.types("vera@gmail.com")?;
        desk.t.bar.mail_key(0x09, false, false);
        desk.types("secret")?;
        let body = desk.t.bar.quick.body.as_ref().unwrap();
        let line = body.parts().iter().find(|p| p.key == Key::Mail(Bit::Slot(Slot::Password))).unwrap();
        let Inside::Line(line) = &line.inside else { panic!("no line") };
        assert_eq!(line.drawn.as_ref().unwrap().0, "••••••");
        // Shut while the user is at the page: what was written of the address is there again, and not the password.
        desk.does(Act::Page)?;
        desk.t.bar.open(None)?;
        assert!(desk.form().password.text().is_empty() && !desk.t.bar.mail_writes());
        desk.t.bar.open(Some(Panel::Quick))?;
        desk.t.bar.quick_view(Tile::Mail);
        desk.tell()?;
        assert!(desk.page() == Page::Add && desk.form().address.text() == "vera@gmail.com" && desk.form().went);
        // And back is back for good.
        desk.t.bar.quick_back();
        desk.tell()?;
        assert!(!desk.t.bar.viewing() && desk.t.bar.quick.mail.form.is_none());
        Ok(())
    }

    #[test]
    fn one_that_is_left_is_not_added() -> Result<()> {
        let mut desk = islands(&TWO)?;
        desk.does(Act::Boxes)?;
        desk.does(Act::New)?;
        desk.types("vera@yahoo.es")?;
        desk.t.bar.mail_key(0x09, false, false);
        desk.types("right")?;
        desk.does(Act::Go)?;
        assert_eq!(desk.mails.adding(), Some(None));
        desk.t.bar.quick_back();
        desk.tell()?;
        desk.turn()?;
        assert!(desk.page() == Page::Boxes && desk.mails.adding().is_none());
        Ok(())
    }

    #[test]
    fn the_gear_goes_and_comes_from_the_same_place() -> Result<()> {
        let mut desk = islands(&TWO)?;
        desk.wait()?;
        let gear = at(&desk.t.bar, Spot::Mail(Act::Boxes));
        desk.does(Act::Boxes)?;
        assert!(desk.page() == Page::Boxes && at(&desk.t.bar, Spot::Mail(Act::Boxes)).map(|p| p.0) == gear.map(|p| p.0));
        desk.does(Act::New)?;
        assert!(desk.page() == Page::Add && desk.has(Act::Boxes) && !desk.has(Act::Again));
        // Back goes a page at a time.
        for page in [Page::Boxes, Page::List] {
            desk.t.bar.quick_back();
            desk.tell()?;
            assert!(desk.page() == page && desk.t.bar.viewing());
        }
        desk.t.bar.quick_back();
        desk.tell()?;
        assert!(!desk.t.bar.viewing());
        Ok(())
    }

    #[test]
    fn a_mailbox_goes_away_at_the_second_press() -> Result<()> {
        let mut desk = islands(&TWO)?;
        desk.keep("reading")?;
        desk.wait()?;
        desk.does(Act::Boxes)?;
        assert!(matches!(desk.does(Act::Bin(0))?, Asked::Nothing) && desk.chosen.mail_boxes.len() == 2);
        desk.keep("boxes-armed")?;
        // Something else forgets it.
        desk.does(Act::Again)?;
        assert!(matches!(desk.does(Act::Bin(0))?, Asked::Nothing));
        assert!(matches!(desk.does(Act::Bin(1))?, Asked::Nothing));
        assert!(matches!(desk.does(Act::Bin(1))?, Asked::Others) && desk.chosen.mail_boxes.len() == 1);
        desk.does(Act::Bin(0))?;
        assert!(matches!(desk.does(Act::Bin(0))?, Asked::Others) && desk.page() == Page::Add);
        Ok(())
    }

    /// A message opens inside; its key opens its mailbox's page, and one of no known one has none.
    /// With several mailboxes each message says whose it is; one of them can be seen alone, and pressed again all are back.
    #[test]
    fn only_one_mailbox_is_seen_if_it_is_wanted() -> Result<()> {
        let mut desk = islands(&["vera@gmail.com", "vera@example.org"])?;
        desk.wait()?;
        let seen = |desk: &Desk| desk.t.bar.quick.mail.told.as_ref().unwrap().messages.iter().map(|m| (m.to.clone(), m.owner.is_some())).collect::<std::collections::BTreeSet<_>>();
        let both = seen(&desk);
        assert_eq!(both, [("vera@example.org".into(), true), ("vera@gmail.com".into(), true)].into());
        desk.does(Act::Only(1))?;
        assert_eq!(seen(&desk), [("vera@example.org".into(), false)].into(), "alone, there is no need to say whose they are");
        desk.does(Act::Which(Which::Unread))?;
        assert_eq!(seen(&desk).len(), 1);
        desk.t.bar.quick_is_sound("one mailbox");
        desk.keep("only")?;
        desk.does(Act::Which(Which::All))?;
        desk.does(Act::Only(1))?;
        assert_eq!(seen(&desk), both);
        drop(desk);
        let mut desk = islands(&["vera@gmail.com"])?;
        desk.wait()?;
        assert!(!desk.has(Act::Only(0)) && seen(&desk) == [("vera@gmail.com".into(), false)].into());
        Ok(())
    }

    #[test]
    fn a_message_opens_in_the_subview_and_its_mailbox_by_its_key() -> Result<()> {
        {
            let mut desk = islands(&["vera@gmail.com"])?;
            desk.wait()?;
            assert!(!desk.has(Act::Web) && matches!(desk.does(Act::Message(1))?, Asked::Nothing));
            assert!(desk.page() == Page::Message && desk.has(Act::Web) && !desk.has(Act::Boxes) && desk.open().came.is_none());
            desk.keep("message-reading")?;
            desk.read()?;
            assert!(desk.open().came.is_some());
            assert!(matches!(desk.does(Act::Web)?, Asked::Web("https://mail.google.com/")));
            // (One that isn't there opens nothing.)
            desk.t.bar.quick_back();
            assert!(matches!(desk.does(Act::Message(900))?, Asked::Nothing) && desk.page() == Page::List && matches!(desk.does(Act::Web)?, Asked::Nothing));
        }
        let mut desk = islands(&["vera@example.org"])?;
        desk.wait()?;
        desk.does(Act::Message(0))?;
        assert!(desk.page() == Page::Message && !desk.has(Act::Web) && matches!(desk.does(Act::Web)?, Asked::Nothing));
        Ok(())
    }

    /// Its menu, by the right button, is of that very message, also with others in its place by then; and of the open one.
    #[test]
    fn a_message_has_its_own_menu() -> Result<()> {
        let mut desk = islands(&["vera@gmail.com"])?;
        desk.wait()?;
        let row = |n| Some(Hit::Quick(Spot::Mail(Act::Message(n)), 0.5));
        let which = |desk: &Desk, n: usize| desk.t.bar.quick.mail.told.as_ref().unwrap().messages[n].which.clone();
        let offers = |desk: &Desk| desk.t.bar.acts().into_iter().filter_map(|(act, _)| if let menu::Act::Mail(Act::Menu(pick)) = act { Some(pick) } else { None }).collect::<Vec<_>>();
        let asks = |desk: &mut Desk, beneath| desk.t.bar.mail_menu(&desk.t.engine, &desk.t.painter, beneath, (700.0, 600.0));
        assert!(!asks(&mut desk, Some(Hit::System))? && asks(&mut desk, row(1))?);
        let (first, second) = (which(&desk, 0), which(&desk, 1));
        let picks = offers(&desk);
        assert!(picks.len() == 5 && picks[0] == Pick::Open && picks[2..] == [Pick::Change(Change::Archive), Pick::Change(Change::Bin), Pick::Web]);
        desk.keep("menu")?;
        // (The one before it goes: it isn't the second any more.)
        let id = desk.t.bar.quick.mail.told.as_ref().unwrap().messages[0].id;
        desk.mails.change("vera@gmail.com", id, Change::Bin);
        desk.tell()?;
        assert!(which(&desk, 0) == second && first != second);
        desk.does(Act::Menu(Pick::Change(Change::Archive)))?;
        assert!(which(&desk, 0) != second && desk.page() == Page::List);
        asks(&mut desk, row(0))?;
        desk.does(Act::Menu(Pick::Open))?;
        assert!(desk.page() == Page::Message && asks(&mut desk, Some(Hit::System))? && offers(&desk).len() == 4);
        assert!(matches!(desk.does(Act::Menu(Pick::Web))?, Asked::Web(_)) && matches!(desk.does(Act::Menu(Pick::Web))?, Asked::Nothing));
        Ok(())
    }

    /// Read and unread it stays open, with the others at its sides; archived or in the bin it is gone, and the list is there.
    #[test]
    fn what_is_done_to_a_message_shows_at_once() -> Result<()> {
        let mut desk = islands(&["vera@gmail.com"])?;
        desk.wait()?;
        desk.does(Act::Which(Which::Unread))?;
        desk.does(Act::Message(0))?;
        desk.read()?;
        let (which, unread) = (desk.open().m.which.clone(), desk.mails.unread());
        let place = at(&desk.t.bar, Spot::Mail(Act::Change(Change::Seen(true))));
        assert!(place.is_some() && desk.has(Act::Change(Change::Archive)) && desk.has(Act::Change(Change::Bin)));
        desk.does(Act::Change(Change::Seen(true)))?;
        assert!(desk.page() == Page::Message && desk.open().m.which == which && !desk.open().m.unread && desk.has(Act::Step(true)));
        assert!(at(&desk.t.bar, Spot::Mail(Act::Change(Change::Seen(false)))) == place && desk.mails.unread() < unread, "the same place undoes it");
        desk.keep("message-seen")?;
        desk.does(Act::Change(Change::Seen(false)))?;
        assert!(desk.open().m.unread && desk.mails.unread() == unread);
        for what in [Change::Archive, Change::Bin] {
            let which = desk.open().m.which.clone();
            desk.does(Act::Change(what))?;
            assert!(desk.page() == Page::List && desk.t.bar.quick.mail.told.as_ref().is_some_and(|told| told.messages.iter().all(|m| m.which != which)));
            desk.does(Act::Message(0))?;
        }
        Ok(())
    }

    /// What it says is there while it is open, and nowhere once it is shut.
    #[test]
    fn what_a_message_says_goes_as_it_shuts() -> Result<()> {
        let mut desk = islands(&["vera@gmail.com"])?;
        desk.wait()?;
        desk.does(Act::Message(0))?;
        let (to, id) = (desk.open().m.to.clone(), desk.open().m.id);
        desk.read()?;
        assert!(desk.mails.text(&to, id).is_some());
        desk.t.bar.quick_back();
        desk.tell()?;
        desk.turn()?;
        assert!(desk.mails.text(&to, id).is_none() && desk.t.bar.quick.mail.open.is_none() && desk.page() == Page::List && desk.t.bar.viewing());
        desk.does(Act::Message(0))?;
        desk.read()?;
        desk.t.bar.open(None)?;
        desk.turn()?;
        assert!(desk.mails.text(&to, id).is_none() && desk.t.bar.quick.mail.open.is_none() && desk.t.bar.quick.mail.told.is_none());
        Ok(())
    }

    /// From one to the next, up to the ends of the list; and each kind of message there is.
    #[test]
    fn the_messages_at_its_sides_are_a_click_away() -> Result<()> {
        let mut desk = islands(&["vera@gmail.com"])?;
        desk.wait()?;
        desk.does(Act::Message(0))?;
        assert!(!desk.has(Act::Step(false)) && desk.has(Act::Step(true)));
        let place = at(&desk.t.bar, Spot::Mail(Act::Step(true)));
        let (mut seen, mut failed) = (1, 0);
        while desk.has(Act::Step(true)) {
            desk.does(Act::Step(true))?;
            seen += 1;
            assert!(at(&desk.t.bar, Spot::Mail(Act::Step(true))).is_none_or(|now| Some(now) == place));
            // (One of each kind.)
            if seen <= 6 {
                desk.read()?;
                desk.keep(&format!("message-{seen}"))?;
                if desk.has(Act::Retry) {
                    failed += 1;
                    desk.does(Act::Retry)?;
                    assert!(desk.open().came.is_none() && !desk.has(Act::Retry));
                }
            }
        }
        assert!(seen == 10 && desk.has(Act::Step(false)) && failed <= 1);
        Ok(())
    }

    /// The panel has a ceiling, stays as high as the list has been, and back the list is where it was.
    #[test]
    fn it_is_no_higher_than_it_should_and_does_not_jump() -> Result<()> {
        let mut desk = islands(&TWO)?;
        desk.wait()?;
        let high = |desk: &Desk| desk.t.bar.panel_at(Panel::Quick).h;
        assert_eq!(high(&desk), HIGH);
        let down = |desk: &Desk| desk.t.bar.quick.body.as_ref().unwrap().roll.to();
        let panel = desk.t.bar.panel_at(Panel::Quick);
        assert!(desk.t.bar.quick_rolls(&desk.t.painter, (panel.x + 180.0, panel.y + 300.0), -4.0)?);
        let was = down(&desk);
        assert!(was > 0.0);
        let n = (0..MOST).find(|n| desk.has(Act::Message(n + 2)) && !desk.has(Act::Message(0))).unwrap() + 3;
        desk.does(Act::Message(n))?;
        desk.keep("opening")?;
        assert_eq!((high(&desk), down(&desk)), (HIGH, 0.0));
        desk.read()?;
        assert_eq!(high(&desk), HIGH);
        desk.t.bar.quick_back();
        desk.tell()?;
        desk.keep("back")?;
        assert_eq!((high(&desk), down(&desk)), (HIGH, was));
        // One that is out of sight is brought into it.
        desk.does(Act::Message(n))?;
        (0..8).try_for_each(|_| desk.does(Act::Step(true)).map(drop))?;
        desk.t.bar.quick_back();
        desk.tell()?;
        assert!(down(&desk) > was && desk.has(Act::Message(n + 8)));
        for act in [Act::Which(Which::Unread), Act::Boxes, Act::New] {
            desk.does(act)?;
            assert_eq!(high(&desk), HIGH, "{act:?}");
        }
        Ok(())
    }

    /// Who, and the beginning of the subject, are the row's own on their way to the page and back.
    #[test]
    fn what_is_in_the_row_and_on_the_page_goes_from_one_to_the_other() -> Result<()> {
        let mut desk = islands(&["vera@gmail.com"])?;
        desk.wait()?;
        let row = |desk: &Desk| desk.t.bar.quick.body.as_ref().unwrap().parts().iter().find(|p| matches!(p.key, Key::Mail(Bit::Message(_)))).map(|p| p.at).unwrap();
        let at = row(&desk);
        desk.does(Act::Message(0))?;
        let parts = desk.t.bar.quick.body.as_ref().unwrap().parts();
        let on_page = parts.iter().filter(|p| matches!(p.key, Key::Mail(Bit::Round(_) | Bit::From(_) | Bit::About(_, true)))).count();
        assert_eq!(on_page, 3);
        let places = desk.t.bar.mail_places(at)?;
        // As big there as here, once made smaller.
        assert!((places[0].h - FACE * LESS[0]).abs() < 0.01);
        desk.t.bar.quick_back();
        desk.tell()?;
        assert_eq!(row(&desk), at);
        Ok(())
    }

    #[test]
    fn a_long_text_is_in_parts_and_none_of_it_is_lost() {
        let long = format!("{}\n\n{}\n{}", "word ".repeat(700), "a line\n\n".repeat(100), "ñ".repeat(2 * TOGETHER.0 + 7));
        let parts = in_parts(&long);
        let plain = |text: &str| text.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        assert_eq!(plain(&parts.concat()), plain(&long));
        assert!(parts.iter().all(|part| part.chars().count() <= TOGETHER.0 && part.matches('\n').count() <= TOGETHER.1));
        assert_eq!((in_parts(""), in_parts("a\nb")), (vec![], vec!["a\nb"]));
    }

    #[test]
    fn a_files_size_is_told_short() {
        assert_eq!([0, 5, 84_000].map(size), ["1 KB", "1 KB", "82 KB"]);
        assert!(size(3 << 20).starts_with('3') && size(3 << 20).ends_with("0 MB"));
    }

    /// Told again with nothing new nothing is painted, and what is in both lists is only moved.
    #[test]
    fn only_what_is_other_is_painted() -> Result<()> {
        let mut desk = islands(&TWO)?;
        desk.wait()?;
        let news = |desk: &Desk| desk.t.bar.quick.body.as_ref().unwrap().parts().iter().filter(|p| p.new && matches!(p.key, Key::Mail(Bit::Message(_)))).count();
        desk.tell()?;
        assert_eq!(news(&desk), 0);
        desk.does(Act::Which(Which::Unread))?;
        // (Those from before the last ones, which are only here.)
        assert!(news(&desk) < 4, "{}", news(&desk));
        assert_eq!(desk.t.bar.quick.mail.count().as_deref(), Some("8"));
        Ok(())
    }

    /// It is read by itself only while its number shows, and at once as its view opens.
    #[test]
    fn nothing_is_read_unless_something_shows_it() -> Result<()> {
        let mut chosen = chosen(Look::Islands, Edge::Bottom, &TWO);
        let mut mails = Mail::watch(&mut chosen, false, false, |_| {});
        let mut t = Shot::on(chosen.clone(), 1.0, (1000, 1000))?;
        let (mut seen, busy) = (Seen::default(), |mails: &Mail| mails.boxes().iter().filter(|k| k.busy).count());
        assert!(!look(std::slice::from_ref(&t.bar), &mut mails, &mut seen) && busy(&mails) == 0);
        t.bar.open(Some(Panel::Quick))?;
        tell(&mut t, 0)?;
        assert!(look(std::slice::from_ref(&t.bar), &mut mails, &mut seen) && busy(&mails) == 2 && seen.counts);
        t.bar.quick_view(Tile::Sound);
        tell(&mut t, 0)?;
        look(std::slice::from_ref(&t.bar), &mut mails, &mut seen);
        assert!(!seen.counts && !seen.views);
        // Without its tile the panel has nothing of it.
        t.bar.quick_back();
        t.bar.set(&Settings { quick_small: vec![Tile::Quiet], ..chosen })?;
        look(std::slice::from_ref(&t.bar), &mut mails, &mut seen);
        assert!(!seen.counts);
        Ok(())
    }

    #[test]
    fn a_day_is_called_as_one_calls_it() {
        crate::lang::choose(Language::En);
        let of = |year, month, day| SYSTEMTIME { wYear: year, wMonth: month, wDay: day, ..Default::default() };
        let today = Date { year: 2026, month: 12, day: 27 };
        assert_eq!([of(2026, 12, 27), of(2026, 12, 26)].map(|at| called(&at, today)), ["Today", "Yesterday"]);
        assert!(called(&of(2025, 3, 4), today).contains("2025") && !called(&of(2026, 3, 4), today).contains("2026"));
        assert_eq!([0, 99, 100].map(many), ["0", "99", "99+"]);
    }

    /// Every page, on each look, edge and size; on a low screen it rolls.
    #[test]
    fn every_page_is_on_the_screen() -> Result<()> {
        for (look, position, scale, size) in [
            (Look::Islands, Edge::Bottom, 1.0, (1000, 600)),
            (Look::Base, Edge::Bottom, 1.25, (1300, 750)),
            (Look::Islands, Edge::Top, 1.5, (1500, 900)),
            (Look::Base, Edge::Left, 1.0, (1000, 520)),
            (Look::Islands, Edge::Right, 1.25, (1300, 750)),
        ] {
            let name = format!("{look:?}-{position:?}-{}", scale * 100.0);
            let mut desk = Desk::new(look, position, scale, size, &["vera@gmail.com", "offline@example.org"])?;
            desk.keep(&format!("{name}-reading"))?;
            desk.wait()?;
            desk.keep(&format!("{name}-list"))?;
            let panel = desk.t.bar.panel_at(Panel::Quick);
            assert!(panel.y >= 0.0 && panel.y + panel.h <= size.1 as f32 && panel.x >= 0.0 && panel.x + panel.w <= size.0 as f32, "{name}: {panel:?}");
            // (The lists stay while the messages roll.)
            let middle = (panel.x + panel.w / 2.0, panel.y + panel.h / 2.0);
            assert!(desk.t.bar.quick_rolls(&desk.t.painter, middle, -40.0)? && desk.has(Act::Which(Which::Unread)) && !desk.has(Act::Message(0)));
            desk.t.bar.quick_is_sound("rolled");
            desk.keep(&format!("{name}-rolled"))?;
            desk.does(Act::Which(Which::Unread))?;
            assert!(desk.has(Act::Message(0)), "another list begins at its top");
            desk.keep(&format!("{name}-unread"))?;
            desk.does(Act::Message(1))?;
            desk.read()?;
            desk.keep(&format!("{name}-message"))?;
            desk.t.bar.quick_back();
            desk.does(Act::Boxes)?;
            desk.keep(&format!("{name}-boxes"))?;
            desk.does(Act::New)?;
            desk.types("vera@gmx.es")?;
            desk.does(Act::Go)?;
            desk.keep(&format!("{name}-add"))?;
            // And its tile says how many are unread.
            desk.t.bar.quick_back();
            desk.t.bar.quick_back();
            desk.t.bar.quick_back();
            desk.tell()?;
            assert!(has(&desk.t.bar, Spot::Tile(Tile::Mail)));
            desk.keep(&format!("{name}-tile"))?;
        }
        Ok(())
    }

    /// Locked there is nothing but what opens it, and open it is as ever. The panel waits while Windows asks.
    #[test]
    fn it_is_locked_and_opened() -> Result<()> {
        for (look, edge) in [(Look::Islands, Edge::Bottom), (Look::Base, Edge::Top)] {
            let mut desk = Desk::new(look, edge, 1.0, (1000, 1000), &TWO)?;
            desk.wait()?;
            desk.keep(&format!("lock-before-{look:?}"))?;
            desk.does(Act::Boxes)?;
            assert!(desk.has(Act::Lock(Turn::On)) && !desk.has(Act::Lock(Turn::Shut)) && !desk.t.bar.mail_waits());
            desk.keep(&format!("lock-off-{look:?}"))?;
            desk.does(Act::Lock(Turn::On))?;
            assert!(desk.t.bar.mail_waits());
            desk.wait()?;
            assert!(desk.page() == Page::Boxes && desk.has(Act::Lock(Turn::Off)) && desk.has(Act::Lock(Turn::Shut)) && !desk.t.bar.mail_waits());
            desk.keep(&format!("lock-on-{look:?}"))?;
            assert!(desk.mails.unread() > 0);
            desk.does(Act::Lock(Turn::Shut))?;
            desk.wait()?;
            assert!(desk.page() == Page::Locked && desk.mails.unread() == 0 && desk.mails.boxes().iter().all(|kept| kept.inbox.is_none()));
            assert!(desk.has(Act::Lock(Turn::Open)) && !desk.has(Act::Boxes) && !desk.has(Act::Again) && !desk.has(Act::Message(0)));
            desk.does(Act::Again)?;
            assert!(desk.mails.boxes().iter().all(|kept| !kept.busy), "nothing is read");
            desk.keep(&format!("locked-{look:?}"))?;
            desk.t.bar.quick_back();
            desk.tell()?;
            assert!(!desk.t.bar.viewing());
            desk.keep(&format!("locked-tile-{look:?}"))?;
            desk.t.bar.quick_view(Tile::Mail);
            desk.tell()?;
            desk.does(Act::Lock(Turn::Open))?;
            desk.wait()?;
            assert!(desk.page() == Page::List && desk.has(Act::Message(0)) && desk.has(Act::Boxes));
            desk.does(Act::Boxes)?;
            desk.does(Act::Lock(Turn::Off))?;
            desk.wait()?;
            assert!(desk.has(Act::Lock(Turn::On)) && !desk.has(Act::Lock(Turn::Shut)));
        }
        Ok(())
    }

    /// Every word has the room it takes, in each language: what goes in one line, and what goes in several.
    #[test]
    fn no_word_is_cut() -> Result<()> {
        let desk = islands(&TWO)?;
        let bar = &desk.t.bar;
        let (_, wide) = bar.form_inside();
        for (language, ..) in crate::lang::measured() {
            crate::lang::choose(language);
            let fails = [Fail::Address, Fail::Server, Fail::Microsoft, Fail::SignIn, Fail::Denied, Fail::Shut, Fail::NoServer, Fail::Offline, Fail::Untrusted, Fail::Rejected, Fail::Busy, Fail::Unexpected, Fail::NotKept, Fail::Gone];
            for fail in fails {
                // (As in the narrowest place, under a mailbox's address.)
                assert!(crate::lang::fits(why(fail), bar.dim.high(why(fail), wide - 72.0, 9)?, bar.dim.high("0", wide, 1)? * 4.0 + 1.0), "{}", why(fail));
            }
            for provider in &PROVIDERS {
                let name = provider.name;
                let opens = crate::say(format!("Open the {name} page"), format!("Abrir la página de {name}"));
                assert!(crate::lang::fits(&opens, bar.face.measure(&opens)?.0, wide - 24.0), "{opens}");
                assert!(bar.face.measure(name)?.0 + 32.0 + 11.0 + GAP + 5.0 * STEP + 24.0 <= bar.form_room().1, "{name}");
            }
            let hints = [crate::say("Your e-mail address", "Tu dirección de correo"), crate::say("Its server, like imap.example.com", "Su servidor, como imap.ejemplo.com"), crate::say("Paste the password here", "Pega aquí la contraseña")];
            let lock = crate::say("Lock with Windows Hello", "Bloquear con Windows Hello");
            assert!(crate::lang::fits(lock, bar.face.measure(lock)?.0, wide - SWITCH.0 - 12.0), "{lock}");
            for button in [crate::say("Lock now", "Bloquear ahora"), crate::say("Take the lock off", "Quitar el bloqueo"), crate::say("Sign in with Microsoft", "Iniciar sesión con Microsoft"), crate::say("Waiting for Microsoft…", "Esperando a Microsoft…")] {
                assert!(crate::lang::fits(button, bar.face.measure(button)?.0, wide - 24.0), "{button}");
            }
            for hint in hints {
                assert!(crate::lang::fits(hint, bar.face.measure(hint)?.0, wide - 52.0), "{hint}");
            }
            let title = crate::say("Add a mailbox", "Añadir un buzón");
            assert!(crate::lang::fits(title, bar.title.measure(title)?.0 + SIGN + 30.0 + 2.0 * NEAR + 38.0, wide), "{title}");
        }
        crate::lang::choose(Language::En);
        Ok(())
    }
}
