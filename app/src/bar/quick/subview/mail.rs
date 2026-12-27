//! The mail's subview: the last messages of all the user's mailboxes, by day; the mailboxes, each with how it is; and adding one.
//! Three pages of the same subview: the gear goes from the first to the mailboxes and back, and with no mailbox there is only the
//! last. What is read, when, and what is kept is `crate::mail`'s: here it is only shown, from a copy that lasts while it is seen.
//!
//! **All of it is the user's mail.** Nothing here is printed or written anywhere, a password is a dot for each letter from the
//! moment it is typed and is cleared as soon as it is handed over or the subview goes, and what a message says is somebody
//! else's text, already made one short line by `core::mail::header`. A page that is opened is always one of the fixed ones of
//! `core::mail::PROVIDERS`.
use super::*;
use crate::bar::start::written;
use crate::mail::{Kept, Mail};
use lumbak_core::field::{Field, Way};
use lumbak_core::mail::told::{Day, day, hue, letter};
use lumbak_core::mail::{Fail, Mailbox, Provider, Secret, Which};
use lumbak_core::month::Date;
use std::sync::{Mutex, PoisonError};
use windows::Win32::Foundation::SYSTEMTIME;
use windows::core::w;

/// The most that is written in a line, in bytes: an address, a server, and any password a server takes.
const LONG: usize = 320;
/// The most messages that are shown.
// ponytail: each is a picture of its own, some 64 KB at 100 %. Painting only those near what shows if more are missed.
const MOST: usize = 40;
/// The lists, and what they and the air under them take from what rolls.
const CHIP: f32 = 28.0;
const LISTS: f32 = CHIP + 8.0;
/// A message, and the least of a mailbox; the circle of who it is from, and where its words start.
const MESSAGE: f32 = 52.0;
const MAILBOX: f32 = 56.0;
const ROUND: f32 = 32.0;
const WORDS: f32 = 56.0;
/// A box to write in, and a button as wide as the panel.
const WRITES: f32 = 40.0;
const PRESSED: f32 = 36.0;
/// What the circles are painted in: white is read on all of them.
const HUES: [[u8; 3]; 8] = [[128, 84, 208], [38, 104, 208], [192, 80, 40], [36, 126, 76], [178, 60, 132], [10, 124, 136], [148, 102, 16], [86, 102, 138]];
/// What takes a mailbox away, at the second press.
const RED: Color = Color { A: 255, R: 196, G: 43, B: 28 };
const WARNS: &str = "\u{E7BA}";
const BIN: &str = "\u{E74D}";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    List,
    Boxes,
    Add,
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
    /// That message, in the order shown.
    Message(usize),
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
    /// On with what is written.
    Go,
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
    Day(String),
    Message(String),
    Said(String),
    /// A row that goes somewhere, by what it says.
    Goes(String),
    /// A mailbox and how it is; and what takes it away, once pressed or not.
    Box(String, String),
    Bin(String, bool),
    Slot(Slot),
    /// A button, by what it says, and whether it is the one to press.
    Button(String, bool),
}

/// What changes in a line to write in.
pub struct Line {
    /// While it has the keyboard.
    lit: Plate,
    words: Surface,
    caret: Plate,
    /// What is on it, as it is seen: of a password, its dots.
    drawn: Option<(String, usize, std::ops::Range<usize>)>,
    open: bool,
}

/// What the mailboxes said, to be shown.
struct Told {
    boxes: Vec<Shown>,
    messages: Vec<Message>,
    /// How many more are unread than there is room to show.
    more: usize,
    busy: bool,
}

struct Shown {
    address: String,
    says: String,
    fails: bool,
    /// Its password wasn't taken: it asks for another.
    refused: bool,
    /// It has said something, sometime.
    read: bool,
}

struct Message {
    /// All that is painted, and whose it is.
    key: String,
    web: Option<&'static str>,
    letter: String,
    hue: usize,
    from: String,
    subject: String,
    day: String,
    time: String,
    unread: bool,
}

/// What is known of the address that is being written.
enum Stage {
    /// Not enough of it yet.
    Writing,
    Known(&'static Provider),
    /// Of a domain of somebody's: its server has to be found, or said.
    Own,
    Microsoft,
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
    /// The provider's page was opened: the panel stays while the user is at it.
    went: bool,
    /// It is being tried.
    sent: bool,
    fail: Option<Fail>,
}

impl Form {
    fn new(address: &str) -> Form {
        let mut form = Form { address: Field::long(LONG), server: Field::long(LONG), password: Field::secret(LONG), on: Slot::Address, settled: address.into(), asks: false, went: false, sent: false, fail: None };
        if form.address.paste(address) {
            form.on = Slot::Password;
        }
        form
    }

    fn stage(&self) -> Stage {
        let text = self.address.text();
        match Mailbox::of(text, "").map(|of| of.provider()) {
            Ok(Some(provider)) => Stage::Known(provider),
            Ok(None) if self.settled == text => Stage::Own,
            Err(Fail::Microsoft) => Stage::Microsoft,
            _ => Stage::Writing,
        }
    }

    /// The lines there are now, down the page.
    fn slots(&self) -> &'static [Slot] {
        match self.stage() {
            Stage::Writing | Stage::Microsoft => &[Slot::Address],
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
            Stage::Microsoft => {}
            Stage::Writing => match Mailbox::of(self.address.text(), "") {
                Ok(_) => (self.settled, self.on) = (self.address.text().into(), Slot::Password),
                Err(fail) => (self.fail, self.on) = (Some(fail), Slot::Address),
            },
            Stage::Own if self.asks && self.server.text().is_empty() => self.on = Slot::Server,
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

    /// It couldn't be added.
    fn fails(&mut self, fail: Fail) {
        (self.sent, self.fail, self.on) = (false, Some(fail), Slot::Password);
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
    /// None: nobody has told yet.
    told: Option<Told>,
    unread: u32,
    form: Option<Form>,
    /// The mailbox that goes away at another press; and that one went, but Windows kept its password.
    armed: Option<String>,
    left: bool,
    /// What it showed the last time it was laid.
    laid: Option<(Page, Which)>,
}

impl Desk {
    /// The subview opens: at the list, or where a mailbox was being added.
    pub fn opens(&mut self) {
        (self.page, self.which) = (if self.form.is_some() { Page::Add } else { Page::List }, None);
    }

    /// It is gone. What was being added stays only if the user went for its password or its server is still thinking; and never the password.
    pub fn shut(&mut self) {
        (self.told, self.armed, self.left, self.laid) = (None, None, false, None);
        if let Some(form) = self.form.as_mut().filter(|form| form.went || form.sent) {
            form.password.clear();
        } else {
            self.form = None;
        }
    }

    /// To the page before. False: there is none.
    pub fn back(&mut self) -> bool {
        self.form = None;
        (self.armed, self.left) = (None, false);
        let any = self.told.as_ref().is_some_and(|told| !told.boxes.is_empty());
        self.page = match self.page {
            Page::Add if any => Page::Boxes,
            Page::Boxes => Page::List,
            Page::List | Page::Add => return false,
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

    /// What the head says.
    pub fn title(&self) -> &'static str {
        let any = self.told.as_ref().is_some_and(|told| !told.boxes.is_empty());
        match self.page {
            Page::Boxes => crate::say("Mailboxes", "Buzones"),
            Page::Add if any => crate::say("Add a mailbox", "Añadir un buzón"),
            Page::List | Page::Add => crate::say("Mail", "Correo"),
        }
    }

    /// What is at its end, from there back.
    pub(in crate::bar::quick) fn buttons(&self) -> Vec<(Key, &'static str, Act)> {
        if self.told.as_ref().is_none_or(|told| told.boxes.is_empty()) {
            return Vec::new();
        }
        let gear = (Key::Aside(Tile::Mail), "\u{E713}", Act::Boxes);
        let again = (Key::Mail(Bit::Again), "\u{E72C}", Act::Again);
        if self.page == Page::Add { vec![gear] } else { vec![gear, again] }
    }

    /// How high the lists are, which don't roll.
    pub fn over(&self) -> f32 {
        if self.page == Page::List && self.told.is_some() { LISTS } else { 0.0 }
    }

    /// How the mailboxes are now. `viewed`: what they say is seen, and not only how many are unread.
    fn hear(&mut self, mails: &Mail, viewed: bool) {
        self.unread = mails.unread();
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
        self.told = Some(self.tell(mails));
        // (With no mailbox there is nothing to see but how one is added.)
        if mails.boxes().is_empty() {
            self.page = Page::Add;
        }
        if self.page != Page::Add {
            self.form = None;
        } else if self.form.is_none() {
            self.form = Some(Form::new(""));
        }
    }

    fn tell(&self, mails: &Mail) -> Told {
        let (list, now) = (mails.list(self.which()), lumbak_platform::ai::now());
        let today = date(&crate::lang::local(now));
        let shown = |kept: &Kept| Shown { address: kept.of.address().into(), says: state(kept, now), fails: kept.fail.is_some(), refused: kept.fail == Some(Fail::Rejected), read: kept.inbox.is_some() };
        let more = if self.which() == Which::Unread { (mails.unread() as usize).saturating_sub(list.len().min(MOST)) } else { 0 };
        let messages = list.into_iter().take(MOST).map(|(of, m)| {
            let at = m.at.map(crate::lang::local);
            let (day, time) = at.map_or_else(|| (crate::say("No date", "Sin fecha").into(), String::new()), |at| (called(&at, today), crate::lang::time(Some(&at), false)));
            let subject = if m.subject.is_empty() { crate::say("(No subject)", "(Sin asunto)").into() } else { m.subject.clone() };
            let key = [of.address(), &m.id.to_string(), &m.from, &subject, &time, if m.unread { "1" } else { "" }].join("\n");
            Message { key, web: of.provider().map(|p| p.web), letter: letter(&m.from), hue: hue(&m.address, &m.from, HUES.len()), from: m.from.clone(), subject, day, time, unread: m.unread }
        });
        Told { messages: messages.collect(), more, busy: mails.boxes().iter().any(|kept| kept.busy), boxes: mails.boxes().iter().map(shown).collect() }
    }

    /// The address of that mailbox, of those shown.
    fn address(&self, n: usize) -> Option<String> {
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
    let text = crate::lang::date(at, how);
    let mut letters = text.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

/// How a mailbox is, in plain words.
fn state(kept: &Kept, now: i64) -> String {
    let say = crate::say::<&'static str>;
    match (kept.fail, kept.ago()) {
        _ if kept.busy => say("Reading…", "Leyendo…").into(),
        (Some(Fail::Rejected), _) => say("Password refused. Click here to paste a new one.", "Contraseña rechazada. Haz clic aquí para pegar otra.").into(),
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
        Fail::NoServer => say("lumbak didn't find its server. Write it here: your provider's help has it, as IMAP.", "lumbak no ha encontrado su servidor. Escríbelo aquí: está en la ayuda de tu proveedor, como IMAP."),
        Fail::Offline => say("Its server doesn't answer. Check your connection and try again.", "Su servidor no responde. Revisa tu conexión y vuelve a probar."),
        Fail::Untrusted => say("The server couldn't prove who it is, so your password wasn't sent. Check its name, or try on another network.", "El servidor no ha podido demostrar quién es y no se le ha enviado tu contraseña. Revisa su nombre o prueba en otra red."),
        Fail::Rejected => say("The address or the password was refused. Paste it again, or make a new one.", "Ha rechazado la dirección o la contraseña. Vuelve a pegarla o crea otra."),
        Fail::Busy => say("Its server is busy. Try again in a few minutes.", "Su servidor está ocupado. Prueba dentro de unos minutos."),
        Fail::Unexpected => say("Its server answered something lumbak doesn't understand. Try again later.", "Su servidor ha respondido algo que lumbak no entiende. Prueba más tarde."),
        Fail::NotKept => say("Windows didn't keep the password. Paste it again.", "Windows no ha guardado la contraseña. Vuelve a pegarla."),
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
}

/// At the end of each turn of the loop: by itself the mail is read only while something shows how many are unread, and what is old as
/// its view opens; and one nobody waits for any more isn't added. True: there is something to tell the bars.
pub fn look(bars: &[Bar], mails: &mut Mail, seen: &mut Seen) -> bool {
    let any = |is: fn(&Bar) -> bool| bars.iter().any(is);
    let now = Seen { counts: any(Bar::mail_counts), views: any(Bar::mailing), adds: any(|bar| bar.quick.mail.form.as_ref().is_some_and(|form| form.sent)) };
    let was = std::mem::replace(seen, now);
    if now.counts != was.counts {
        mails.show(now.counts);
    }
    if now.views && !was.views {
        mails.opens();
    }
    if was.adds && !now.adds {
        mails.cancel();
    }
    now != was && (now.counts || now.views)
}

impl Bar {
    /// The mail's subview is open.
    fn mailing(&self) -> bool {
        self.viewing() && self.quick.view == Some(Tile::Mail)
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

    /// The user went for a password: the panel waits for it, though the keyboard is elsewhere.
    pub fn mail_waits(&self) -> bool {
        self.mail_writes() && self.quick.mail.form.as_ref().is_some_and(|form| form.went)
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

    /// A click there, or Enter.
    pub fn mail_does(&mut self, act: Act, mails: &mut Mail, chosen: &mut lumbak_core::settings::Settings) -> Asked {
        let desk = &mut self.quick.mail;
        let armed = std::mem::take(&mut desk.armed);
        desk.left = false;
        match act {
            Act::Which(which) => desk.which = Some(which),
            Act::Message(n) => {
                let web = desk.told.as_ref().and_then(|told| told.messages.get(n)?.web);
                return web.map_or(Asked::Nothing, Asked::Web);
            }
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
                if let Some(address) = desk.address(n) {
                    (desk.page, desk.form) = (Page::Add, Some(Form::new(&address)));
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
                    && let Stage::Known(provider) = form.stage()
                {
                    (form.went, form.on) = (true, Slot::Password);
                    return Asked::Page(provider.page);
                }
            }
            Act::Go => {
                if let Some(form) = &mut desk.form {
                    form.goes(mails);
                }
            }
        }
        Asked::Nothing
    }

    /// How many are unread, in a tile's corner: that point is the end and the top of it.
    pub(in crate::bar::quick) fn mail_badge(&self, dc: &Context, many: &str, (end, top): (f32, f32)) -> Result<()> {
        let text = self.quick.small.tinted(accent::ink(self.accent(false), accent::WORDS));
        let ((w, h), high) = (text.measure(many)?, self.px(16.0));
        let wide = (w + self.px(8.0)).max(high);
        let round = if self.flat() { 0.0 } else { high / 2.0 };
        fill(dc, Shape { x: end - wide, y: top, w: wide, h: high, r: round }, self.accent(false))?;
        text.draw(dc, many, end - wide + ((wide - w) / 2.0).round(), top + ((high - h) / 2.0).round(), f32::MAX)
    }

    /// Under the head, what doesn't roll: each list, and what glides behind the one that shows. And the arrows of the head turn while it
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
        if desk.page != Page::List {
            return Ok(());
        }
        let (px, soft) = (|v: f32| self.px(v), if self.flat() { 0.0 } else { 1.0 });
        let (left, y, high) = (px(EDGE), px(EDGE) + px(HEAD) + px(AIR), px(CHIP));
        let unread = crate::say("Unread", "Sin leer");
        let lists = [(Which::All, crate::say("All", "Todos").to_string()), (Which::Unread, desk.count().map_or_else(|| unread.into(), |many| format!("{unread}  {many}")))];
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
    pub(super) fn tell_mail(&mut self, painter: &Painter, body: &mut Body, shows: bool) -> Result<Option<f32>> {
        let Content::Rows(stand, parts) = &mut body.content else { return Ok(None) };
        let mut laying = Laying { stand, old: std::mem::take(parts), parts: Vec::new(), signs: Vec::new(), spots: Vec::new() };
        let desk = &self.quick.mail;
        let (now, was) = ((desk.page, desk.which()), desk.laid);
        let long = match (&desk.told, desk.page, &desk.form) {
            (Some(told), Page::List, _) => self.mail_list(&mut laying, told)?,
            (Some(told), Page::Boxes, _) => self.mail_boxes(&mut laying, told)?,
            (Some(told), Page::Add, Some(form)) => self.mail_form(painter, &mut laying, form, told.boxes.is_empty())?,
            _ => 0.0,
        };
        let told = desk.told.is_some();
        // A page comes from the side it is at, as the subview did.
        let aside = was.filter(|_| shows).map_or(0.0, |was| (now.0 as i32 - was.0 as i32).signum() as f32 * self.px(SLIDES));
        if was.is_some_and(|was| was != now) {
            body.roll.go(0.0)?;
        }
        let Laying { old, parts: now_there, signs, spots, .. } = laying;
        for p in &now_there {
            if p.new { p.piece.put(p.at.x, -p.at.y)? } else { p.piece.go(p.at.x, -p.at.y, Swing::alone())? }
            if p.new && shows && was.is_some() {
                if aside != 0.0 { p.piece.surface.enter_after(50, aside, 0.0)? } else { p.piece.surface.enter_after(60, 0.0, self.px(8.0))? }
            }
        }
        (*parts, body.spots, body.long) = (now_there, spots, long);
        self.quick.mail.laid = told.then_some(now);
        for p in old {
            if aside != 0.0 {
                p.piece.surface.exit(-aside, 0.0)?;
                leave_in(p.piece.surface.visual(), 150)?;
            } else {
                p.piece.surface.leave()?;
            }
            self.bin(p);
        }
        signs.into_iter().for_each(|sign| self.bin(sign));
        Ok(None)
    }

    /// How wide what is under the head is, and how round a row.
    fn mail_room(&self) -> (f32, f32, f32) {
        (self.px(EDGE), self.px(WIDE) - 2.0 * self.px(EDGE), if self.flat() { 0.0 } else { self.px(12.0) })
    }

    /// Some words from `y` down, in as many lines as they take. Where they end.
    fn mail_says(&self, laying: &mut Laying, y: f32, text: &str, pen: &Text) -> Result<f32> {
        let (x, w, _) = self.mail_room();
        let high = pen.high(text, w, 8)?;
        laying.piece(Key::Mail(Bit::Said(text.into())), Shape { x, y, w, h: high, r: 0.0 }, |dc| pen.write(dc, text, (0.0, 0.0), w, 8))?;
        Ok(y + high)
    }

    /// The same of something that went wrong, with its sign.
    fn mail_warns(&self, laying: &mut Laying, y: f32, text: &str) -> Result<f32> {
        let ((x, w, _), left, pen) = (self.mail_room(), self.px(26.0), self.dim.tinted(Color { A: 235, ..WHITE }));
        let high = pen.high(text, w - left, 8)?;
        laying.piece(Key::Mail(Bit::Said(text.into())), Shape { x, y, w, h: high.max(self.px(18.0)), r: 0.0 }, |dc| {
            self.glyph.draw(dc, WARNS, 0.0, 0.0, f32::MAX)?;
            pen.write(dc, text, (left, 0.0), w - left, 8)
        })?;
        Ok(y + high.max(self.px(18.0)))
    }

    /// A row that goes somewhere else in the subview, with its sign.
    fn mail_goes(&self, laying: &mut Laying, y: f32, (sign, text): (&str, &str), act: Act) -> Result<f32> {
        let (x, w, r) = self.mail_room();
        let at = Shape { x, y, w, h: self.px(PRESSED), r };
        laying.spots.push((at, Spot::Mail(act)));
        laying.piece(Key::Mail(Bit::Goes(text.into())), at, |dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
            let ((sw, sh), (_, h), (iw, ih), mark) = (self.glyph.measure(sign)?, self.face.measure(text)?, self.quick.mark.measure(INTO)?, &self.quick.mark);
            self.glyph.draw(dc, sign, (self.px(20.0) - sw / 2.0).round(), ((at.h - sh) / 2.0).round(), f32::MAX)?;
            self.face.draw(dc, text, self.px(38.0), ((at.h - h) / 2.0).round(), w - self.px(38.0 + 30.0))?;
            mark.draw(dc, INTO, w - self.px(14.0) - iw, ((at.h - ih) / 2.0).round(), f32::MAX)
        })?;
        Ok(y + at.h)
    }

    /// A letter in a circle of its own colour, its left at `x` and in the middle of `high`.
    fn mail_circle(&self, dc: &Context, x: f32, high: f32, letter: &str, hue: usize) -> Result<()> {
        let ([red, green, blue], side) = (HUES[hue], self.px(ROUND));
        let (y, (w, h)) = (((high - side) / 2.0).round(), self.face.measure(letter)?);
        fill(dc, Shape { x, y, w: side, h: side, r: side / 2.0 }, Color { A: 255, R: red, G: green, B: blue })?;
        self.face.draw(dc, letter, x + ((side - w) / 2.0).round(), y + ((side - h) / 2.0).round(), f32::MAX)
    }

    /// The messages, by day.
    fn mail_list(&self, laying: &mut Laying, told: &Told) -> Result<f32> {
        let (px, (x, w, r)) = (|v: f32| self.px(v), self.mail_room());
        let mut y = 0.0;
        let failed: Vec<&Shown> = told.boxes.iter().filter(|one| one.fails).collect();
        let warns = match &failed[..] {
            [] => None,
            [one] => Some(crate::say(format!("{} can't be read", one.address), format!("No se puede leer {}", one.address))),
            some => Some(crate::say(format!("{} mailboxes can't be read", some.len()), format!("No se pueden leer {} buzones", some.len()))),
        };
        if let Some(text) = &warns {
            y = self.mail_goes(laying, y, (WARNS, text), Act::Boxes)? + px(8.0);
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
            return Ok(self.mail_says(laying, y + px(4.0), text, &self.dim)? + px(4.0));
        }
        let mut last = "";
        for (n, m) in told.messages.iter().enumerate() {
            if m.day != last {
                y += if last.is_empty() { 0.0 } else { px(8.0) };
                laying.piece(Key::Mail(Bit::Day(m.day.clone())), Shape { x, y, w, h: px(OVER), r: 0.0 }, |dc| self.dim.draw(dc, &m.day, 0.0, 0.0, w))?;
                (y, last) = (y + px(OVER), &m.day);
            }
            let at = Shape { x, y, w, h: px(MESSAGE) - px(2.0), r };
            // (One of a domain of somebody's has no page that is known.)
            if m.web.is_some() {
                laying.spots.push((at, Spot::Mail(Act::Message(n))));
            }
            laying.piece(Key::Mail(Bit::Message(m.key.clone())), at, |dc| {
                let left = px(WORDS);
                let (name, about) = if m.unread { (self.face.clone(), self.dim.tinted(Color { A: 225, ..WHITE })) } else { (self.face.tinted(Color { A: 190, ..WHITE }), self.dim.clone()) };
                if m.unread {
                    let dot = px(6.0);
                    fill(dc, Shape { x: px(3.0), y: ((at.h - dot) / 2.0).round(), w: dot, h: dot, r: dot / 2.0 }, self.accent(false))?;
                }
                self.mail_circle(dc, px(14.0), at.h, &m.letter, m.hue)?;
                let ((_, nh), (_, sh), (tw, th)) = (name.measure(&m.from)?, about.measure(&m.subject)?, self.dim.measure(&m.time)?);
                let top = ((at.h - nh - sh) / 2.0).round();
                name.draw(dc, &m.from, left, top, w - left - tw - px(20.0))?;
                self.dim.draw(dc, &m.time, w - px(10.0) - tw, top + ((nh - th) / 2.0).round(), f32::MAX)?;
                about.draw(dc, &m.subject, left, top + nh, w - left - px(10.0))
            })?;
            y += px(MESSAGE);
        }
        if told.more > 0 {
            let more = told.more;
            y = self.mail_says(laying, y + px(8.0), &crate::say(format!("And {more} more unread, on its page"), format!("Y {more} más sin leer, en su página")), &self.dim)?;
        }
        Ok(y)
    }

    /// The mailboxes, each with how it is and what takes it away; and at the end, adding one.
    fn mail_boxes(&self, laying: &mut Laying, told: &Told) -> Result<f32> {
        let (px, (x, w, r)) = (|v: f32| self.px(v), self.mail_room());
        let mut y = self.mail_left(laying)?;
        for (n, one) in told.boxes.iter().enumerate() {
            let armed = self.quick.mail.armed.as_ref() == Some(&one.address);
            let says = if armed { crate::say("Press again to take it away, and its password with it.", "Pulsa otra vez para quitarlo, y su contraseña con él.") } else { &one.says };
            let (left, bin) = (px(WORDS), px(34.0));
            let room = w - left - bin - px(14.0);
            let ((_, nh), sh) = (self.face.measure(&one.address)?, self.dim.high(says, room, 4)?);
            let at = Shape { x, y, w, h: (nh + sh + px(18.0)).max(px(MAILBOX)), r };
            if one.refused {
                laying.spots.push((at, Spot::Mail(Act::Box(n))));
            }
            laying.piece(Key::Mail(Bit::Box(one.address.clone(), says.into())), at, |dc| {
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
                self.mail_circle(dc, px(12.0), at.h, &letter(&one.address), hue(&one.address, "", HUES.len()))?;
                let top = ((at.h - nh - sh) / 2.0).round();
                self.face.draw(dc, &one.address, left, top, room)?;
                self.dim.write(dc, says, (left, top + nh), room, 4)
            })?;
            let away = Shape { x: x + w - bin - px(6.0), y: y + ((at.h - px(32.0)) / 2.0).round(), w: bin, h: px(32.0), r: if r > 0.0 { px(16.0) } else { 0.0 } };
            laying.spots.push((away, Spot::Mail(Act::Bin(n))));
            laying.piece(Key::Mail(Bit::Bin(one.address.clone(), armed)), away, |dc| {
                if armed {
                    fill(dc, Shape { x: 0.0, y: 0.0, ..away }, RED)?;
                }
                sign(dc, &self.glyph, self.screen.scale, 0.0, 0.0, BIN).map(drop)
            })?;
            y += at.h + px(GAP);
        }
        self.mail_goes(laying, y, ("\u{E710}", crate::say("Add a mailbox", "Añadir un buzón")), Act::New)
    }

    /// That a mailbox went but Windows kept its password, if so. Where it ends.
    fn mail_left(&self, laying: &mut Laying) -> Result<f32> {
        if !self.quick.mail.left {
            return Ok(0.0);
        }
        let text = crate::say("Windows kept its password: delete it in Windows' Credential Manager.", "Windows ha conservado su contraseña: bórrala en el Administrador de credenciales de Windows.");
        Ok(self.mail_warns(laying, 0.0, text)? + self.px(12.0))
    }

    /// A mailbox is added: its address, what its provider asks for, and its password. `first`: there is none yet.
    fn mail_form(&self, painter: &Painter, laying: &mut Laying, form: &Form, first: bool) -> Result<f32> {
        let (px, say) = (|v: f32| self.px(v), crate::say::<&'static str>);
        let mut y = self.mail_left(laying)?;
        if first {
            y = self.mail_says(laying, y, say("See your last messages here", "Mira aquí tus últimos mensajes"), &self.face)? + px(4.0);
        }
        let reads = say("lumbak reads only who wrote, the subject and the date, and changes nothing. The password stays in Windows, on this PC.", "lumbak solo lee quién escribe, el asunto y la fecha, y no cambia nada. La contraseña se queda en Windows, en este PC.");
        y = self.mail_says(laying, y, reads, &self.dim)? + px(12.0);
        y = self.mail_line(painter, laying, y, form, Slot::Address)? + px(12.0);
        let stage = form.stage();
        match &stage {
            Stage::Microsoft => return self.mail_warns(laying, y, why(Fail::Microsoft)),
            Stage::Known(provider) => {
                let name = provider.name;
                let asks = if provider.app_password {
                    crate::say(format!("{name} asks for a password made only for lumbak. Create it on its page and paste it here."), format!("{name} pide una contraseña hecha solo para lumbak. Créala en su página y pégala aquí."))
                } else {
                    crate::say(format!("It is your usual {name} password. First let other programs read your mail: its page says how."), format!("Es tu contraseña de siempre de {name}. Antes permite que otros programas lean tu correo: su página dice cómo."))
                };
                y = self.mail_says(laying, y, &asks, &self.dim)? + px(10.0);
                let opens = if form.went { say("Open the page again", "Abrir la página otra vez").into() } else { crate::say(format!("Open the {name} page"), format!("Abrir la página de {name}")) };
                y = self.mail_button(painter, laying, y, (&opens, !form.went), Some(Act::Page))? + px(10.0);
            }
            Stage::Own if form.asks => y = self.mail_line(painter, laying, y, form, Slot::Server)? + px(10.0),
            Stage::Own => y = self.mail_says(laying, y, say("lumbak will look for its server.", "lumbak buscará su servidor."), &self.dim)? + px(10.0),
            Stage::Writing => {}
        }
        if !matches!(stage, Stage::Writing) {
            y = self.mail_line(painter, laying, y, form, Slot::Password)? + px(12.0);
        }
        if let Some(fail) = form.fail {
            y = self.mail_warns(laying, y, why(fail))? + px(12.0);
        }
        // (What it is for now stands out once there is something to go on with.)
        let (what, ready) = match &stage {
            Stage::Writing => (say("Continue", "Continuar"), !form.address.text().is_empty()),
            _ if form.sent => (say("Connecting…", "Conectando…"), false),
            _ => (say("Connect", "Conectar"), !form.password.text().is_empty()),
        };
        self.mail_button(painter, laying, y, (what, ready), (!form.sent).then_some(Act::Go))
    }

    /// A button as wide as the panel; `lit`, in the accent.
    fn mail_button(&self, painter: &Painter, laying: &mut Laying, y: f32, (text, lit): (&str, bool), act: Option<Act>) -> Result<f32> {
        let (x, w, r) = self.mail_room();
        let at = Shape { x, y, w, h: self.px(PRESSED), r };
        laying.spots.extend(act.map(|act| (at, Spot::Mail(act))));
        let pen = if lit { self.face.tinted(accent::ink(self.accent(false), accent::WORDS)) } else { self.face.clone() };
        let own = Shape { x: 0.0, y: 0.0, ..at };
        let words = |dc: &Context| {
            let (tw, th) = pen.measure(text)?;
            pen.draw(dc, text, ((w - tw.min(w)) / 2.0).round(), ((at.h - th) / 2.0).round(), w)
        };
        let part = laying.piece(Key::Mail(Bit::Button(text.into(), lit)), at, |dc| if lit { Ok(()) } else { fill(dc, own, RAISED).and_then(|()| words(dc)) })?;
        if part.new && lit {
            // (The plate follows the accent by itself, and the words go over it.)
            let (plate, over) = (Plate::new(painter, own, self.lit(false))?, Surface::new(painter, at.w as u32, at.h as u32)?);
            over.paint(words)?;
            let inside = part.piece.surface.visual().Children()?;
            inside.InsertAtTop(plate.visual())?;
            inside.InsertAtTop(over.visual())?;
            part.inside = Inside::Button { _lit: plate, _words: over };
        }
        Ok(y + at.h)
    }

    /// A line to write in, with its sign, and what is written in it: of the password, a dot for each letter.
    fn mail_line(&self, painter: &Painter, laying: &mut Laying, y: f32, form: &Form, slot: Slot) -> Result<f32> {
        let (px, (x, w, r)) = (|v: f32| self.px(v), self.mail_room());
        let (sign, hint) = match slot {
            Slot::Address => ("\u{E715}", crate::say("Your e-mail address", "Tu dirección de correo")),
            Slot::Server => ("\u{E774}", crate::say("Its server, like imap.example.com", "Su servidor, como imap.ejemplo.com")),
            Slot::Password => ("\u{E72E}", crate::say("Paste the password here", "Pega aquí la contraseña")),
        };
        let (at, left) = (Shape { x, y, w, h: px(WRITES), r }, px(40.0));
        laying.spots.push((at, Spot::Mail(Act::Slot(slot))));
        let part = laying.piece(Key::Mail(Bit::Slot(slot)), at, |dc| {
            fill(dc, Shape { x: 0.0, y: 0.0, ..at }, RAISED)?;
            let (gw, gh) = self.glyph.measure(sign)?;
            self.glyph.draw(dc, sign, (px(20.0) - gw / 2.0).round(), ((at.h - gh) / 2.0).round(), f32::MAX)
        })?;
        if part.new {
            let lit = Plate::new(painter, Shape { x: 0.0, y: 0.0, ..at }, Color { A: 14, ..WHITE })?.hidden()?;
            lit.edge_of(painter, px(1.5), self.lit(false))?;
            let words = Surface::new(painter, (w - left - px(12.0)) as u32, at.h as u32)?;
            words.place(left, 0.0)?;
            let caret = Plate::new(painter, Shape { x: 0.0, y: ((at.h - px(18.0)) / 2.0).round(), w: px(2.0), h: px(18.0), r: px(1.0) }, self.lit(false))?.hidden()?;
            words.visual().Children()?.InsertAtTop(caret.visual())?;
            let inside = part.piece.surface.visual().Children()?;
            inside.InsertAtTop(lit.visual())?;
            inside.InsertAtTop(words.visual())?;
            part.inside = Inside::Line(Line { lit, words, caret, drawn: None, open: false });
        }
        let Inside::Line(line) = &mut part.inside else { return Ok(y + at.h) };
        let field = form.field(slot);
        let masked = (slot == Slot::Password).then(|| field.masked());
        let seen = masked.as_ref().unwrap_or(field);
        let now = (seen.text().to_string(), seen.caret(), seen.selection());
        let other = line.drawn.as_ref() != Some(&now);
        if other {
            written(&line.words, &line.caret, &self.face, seen, hint, self.screen.scale)?;
            field.rolled.set(seen.rolled.get());
            line.drawn = Some(now);
        }
        let open = form.on == slot && !form.sent;
        if open != line.open {
            line.lit.fade(if open { 1.0 } else { 0.0 })?;
        }
        // (Said again, it begins again: it stays lit while one types.)
        if open && (other || !line.open) {
            line.caret.blink()?;
        } else if !open && line.open {
            line.caret.fade(0.0)?;
        }
        line.open = open;
        Ok(y + at.h)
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
            while self.mails.boxes().iter().any(|k| k.busy) || self.mails.adding() == Some(None) {
                assert!(Instant::now() < end);
                std::thread::sleep(Duration::from_millis(20));
                self.mails.came(0, &mut self.chosen);
            }
            self.tell()?;
            self.turn()
        }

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
        desk.keep("microsoft")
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

    #[test]
    fn a_message_opens_its_mailboxs_page_and_one_of_no_known_one_nothing() -> Result<()> {
        {
            let mut desk = islands(&["vera@gmail.com"])?;
            desk.wait()?;
            assert!(matches!(desk.does(Act::Message(0))?, Asked::Web("https://mail.google.com/")));
            assert!(matches!(desk.does(Act::Message(900))?, Asked::Nothing));
        }
        let mut desk = islands(&["vera@example.org"])?;
        desk.wait()?;
        assert!(!desk.has(Act::Message(0)) && matches!(desk.does(Act::Message(0))?, Asked::Nothing));
        Ok(())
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
            assert!(desk.t.bar.quick_rolls(middle, -40.0)? && desk.has(Act::Which(Which::Unread)) && !desk.has(Act::Message(0)));
            desk.t.bar.quick_is_sound("rolled");
            desk.keep(&format!("{name}-rolled"))?;
            desk.does(Act::Which(Which::Unread))?;
            assert!(desk.has(Act::Message(0)), "another list begins at its top");
            desk.keep(&format!("{name}-unread"))?;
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

    /// Every word has the room it takes, in each language: what goes in one line, and what goes in several.
    #[test]
    fn no_word_is_cut() -> Result<()> {
        let desk = islands(&TWO)?;
        let bar = &desk.t.bar;
        let (_, wide, _) = bar.mail_room();
        for (language, ..) in Language::ALL {
            crate::lang::choose(language);
            let fails = [Fail::Address, Fail::Server, Fail::Microsoft, Fail::NoServer, Fail::Offline, Fail::Untrusted, Fail::Rejected, Fail::Busy, Fail::Unexpected, Fail::NotKept];
            for fail in fails {
                // (As in the narrowest place, under a mailbox's address.)
                assert!(bar.dim.high(why(fail), wide - 104.0, 9)? <= bar.dim.high("0", wide, 1)? * 4.0 + 1.0, "{}", why(fail));
            }
            for provider in &PROVIDERS {
                let name = provider.name;
                let opens = crate::say(format!("Open the {name} page"), format!("Abrir la página de {name}"));
                assert!(bar.face.measure(&opens)?.0 <= wide - 24.0, "{opens}");
            }
            let hints = [crate::say("Your e-mail address", "Tu dirección de correo"), crate::say("Its server, like imap.example.com", "Su servidor, como imap.ejemplo.com"), crate::say("Paste the password here", "Pega aquí la contraseña")];
            for hint in hints {
                assert!(bar.face.measure(hint)?.0 <= wide - 52.0, "{hint}");
            }
            assert!(bar.title.measure(crate::say("Add a mailbox", "Añadir un buzón"))?.0 + SIGN + 30.0 + 2.0 * NEAR + 38.0 <= wide);
        }
        crate::lang::choose(Language::En);
        Ok(())
    }
}
