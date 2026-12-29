//! The passwords' subview: the user's vaults, searched all at once; an entry with what it has; a new password; the vaults, each with
//! how it is; and connecting one. The head and the search stay, what is under them rolls, and at the foot stays what is done with all
//! of them. Who holds the vaults is a [`Holds`]: here they are only shown, and what the user wants of them is asked of that.
//!
//! **All of it is secret** (docs/PASSWORDS.md). What is typed as a password is a dot for each letter, and is handed over in a
//! [`Secret`] and wiped. What an entry keeps is opened to be painted or copied and dropped there and then: no piece's [`Key`] has
//! it, nor a name, only which entry it is ([`At::tag`]) and which time it was shown. At most one is shown, and not for long. A
//! vault that locks takes its rows, its index and its pictures with it. Nothing here is printed, nor could be: [`Act`] has only
//! places and kinds.
mod company;
mod edit;
mod fields;
mod loose;
mod making;
mod menu;
mod order;
mod page;
mod stays;
mod wide;

pub use loose::{called, elsewhere, pinned};
pub use edit::Put;
pub use making::{Set, recipe};
pub use menu::Text as Words;
pub(in crate::bar) use page::Bit;
pub(in crate::bar) use wide::Cols;
pub(super) use wide::KEYS;

use edit::Edit;
use order::{Asks, Naming, Noted, Notice};
use super::form::{CORNER, HUES, IN, WARNS};
use super::*;
use lumbak_core::field::{Field as Line, Way};
use lumbak_core::mail::told::{hue, letter};
use lumbak_core::pill::Code;
use lumbak_core::vault::lock::After;
use lumbak_core::vault::find::{self, At, Group, Index, Only, Shelf};
use lumbak_core::vault::draft::{NOTES, SHORT};
use lumbak_core::vault::write::Write;
use lumbak_core::vault::{Ask, COPIED, Entry as Item, Fail, Field, Fixed, Held, Kind as Of, Secret, Server, Stage, Step, Told as Vault, make};
use lumbak_core::vault::make::{Recipe, What};
use lumbak_platform::hello::Click;
use std::cell::{Cell, RefCell};
use std::hash::RandomState;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::SystemTime;

/// Who holds the user's vaults.
pub trait Holds {
    /// All there are, in the user's order; and with `id` 0 the one that is being connected, while it is. Open is one with `held`: one
    /// that is being brought again, or whose master password is checked, is `Stage::Working` and still has it.
    fn told(&self) -> Vec<Vault>;
    /// What the user asks of that vault: 0, of the one being connected. It answers at once by what it tells (`Stage::Working`, with no
    /// `fail` and nothing `checked`), and what comes later is said with `WM_VAULT`. `Ask::Connect` of an account there is already fails (`Fail::Here`).
    /// (`click`: of the user's, there and then, for what Windows Hello is asked for.)
    fn asks(&mut self, id: u32, what: Ask, click: Option<Click>);
    /// `WM_VAULT` came: what its threads left is taken in.
    fn came(&mut self);
    /// The user does something in the page, or opens it: what is open stays so for as long again.
    fn used(&mut self) {}
    /// They lock by themselves after so long.
    fn choose(&mut self, _after: After) {}
    /// When the first of them locks by itself, if nobody uses them until then.
    fn locks(&self) -> Option<Instant> {
        None
    }
    /// That timer is one of theirs, and it is as if `WM_VAULT` came.
    fn rings(&mut self, _timer: usize) -> bool {
        false
    }
}

/// The code that `key` gives at that moment (s since 1970), how much is left of it and how long each lasts, s.
fn digits(key: &Secret, at: u64) -> Option<(Secret, u64, u64)> {
    let codes = lumbak_core::vault::totp::Codes::read(key.text())?;
    let now = codes.at(&lumbak_platform::cng::Cng, at)?;
    Some((now.code, now.left.into(), codes.period.into()))
}

const BITWARDEN: &str = "Bitwarden";
/// The most that is written in a line, in bytes; and in one for a password.
const LONG: usize = 320;
const PASSWORD: usize = 512;
/// A shown password hides by itself.
const SHOWN: Duration = Duration::from_secs(10);
/// What was copied and doesn't go from the clipboard is said for so long.
const SAID: Duration = Duration::from_secs(3);
/// A code in its last seconds, when the one after is told too.
const LAST: u64 = 5;
/// For how long the pill offers the code of the password that was copied.
const OFFERED: Duration = Duration::from_secs(60);
/// So long before a vault locks by itself, it is said to who has something there that isn't saved.
const SOON: Duration = Duration::from_secs(60);
/// What is gone from the page may still be fading: until then no capture has it.
const FADES: Duration = Duration::from_millis(600);

/// Which entry is which, in this run of the program and no other.
pub(super) static SEED: LazyLock<RandomState> = LazyLock::new(RandomState::new);
/// How many times something locked them all: Windows' lock, a sleep. (With each one locked already, nothing told of them changes.)
pub static LOCKS: AtomicUsize = AtomicUsize::new(0);

/// So many until now. (A test locks its own, and not those of whichever goes beside it.)
fn locked() -> usize {
    #[cfg(test)]
    {
        tests::LOCKED.get()
    }
    #[cfg(not(test))]
    {
        LOCKS.load(Relaxed)
    }
}
/// Something said to be copied wasn't.
static LOST: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// The entries last used, the last one first, by their tags: only in memory, and it says nothing of what they are.
    static LATELY: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

/// Since 1970.
fn now() -> Duration {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default()
}

/// What was asked for goes to the clipboard, off the loop. `hides`: out of Windows' history, and gone from there in 30 s though the panel is
/// shut. In a trial, and in a test, the user's stays as it is.
fn copies(what: Secret, hides: bool) {
    if crate::only_said() {
        return;
    }
    std::thread::spawn(move || {
        use lumbak_platform::clipboard;
        let copied = if hides { clipboard::copy_secret(what.text()).map(Some) } else { clipboard::copy(what.text()).map(|_| None) };
        drop(what);
        match copied {
            Ok(Some(number)) => {
                std::thread::sleep(Duration::from_secs(COPIED));
                clipboard::forget(number);
            }
            Ok(None) => {}
            Err(_) => {
                LOST.store(true, Relaxed);
                crate::post(crate::WM_VAULT);
            }
        }
    });
}

/// In the order they are from left to right.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd)]
enum Page {
    /// The only vault there is, locked; or one of several.
    Unlock(u32),
    #[default]
    List,
    /// What a new one is; an entry, that may be being written; and the folders.
    New,
    Item,
    Folders,
    Make,
    Vaults,
    /// Which manager; its server and the address; how one signs in: the master password, or their company's page; that page, in the browser; the second step,
    /// or the API key; and the master password, once the company let them in.
    Choose,
    Connect,
    Enter,
    Away,
    Step,
    Key,
    Master,
}

impl Page {
    /// Of one that is being connected, or signed in to again.
    fn connects(self) -> bool {
        self >= Page::Connect
    }

    /// What is asked for once that has begun.
    fn begun(self) -> bool {
        self >= Page::Away
    }
}

/// A line to write in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Search,
    Server,
    Email,
    Master,
    Step,
    Id,
    Key,
    /// The user's own address, and their domain, that a name for an account is made of.
    Address,
    Domain,
    /// Of an entry that is being written: each thing with a place of its own, an address, and what one of the user's own fields is called and says;
    /// and what isn't written but pressed.
    Part(usize),
    Site(u32),
    Named(u32),
    Own(u32),
    Press(Put),
    /// What a folder is called.
    Folder,
}

/// What a click in the subview does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// The manager is chosen; and which server it is on: .com, .eu or the user's own.
    Manager,
    Server(usize),
    Slot(Slot),
    /// On with what is written, or with the entry chosen.
    Go,
    /// The page where the API key is.
    Web,
    /// In through the user's company; and its page once more.
    Company,
    Again,
    Hello(u32),
    UseHello(u32, bool),
    /// To what opens that vault.
    Open(u32),
    /// An entry, by its place in the list; and of the open one, what is copied, shown or opened.
    Row(usize),
    Copy(Field),
    Eye(Field),
    Site(usize),
    /// The menu's, of that entry wherever it is by now: what is copied of it, one of its websites, and its page.
    Take(At, Field),
    Visit(At, usize),
    See(At),
    /// The entry there is, or that one, is written; what of it is pressed, and seen. And how it ends: saved, or let go of, or not yet.
    Edit,
    EditOf(At),
    Put(Put),
    Shows(Slot),
    Save,
    AsNew,
    Keep,
    Drop,
    /// The menu's, of the line there.
    Words(Slot, Words),
    /// A new entry: the page, of which kind, and in which vault.
    New,
    Kind(Of),
    Into(u32),
    /// Done with that entry: a favourite or not, to another folder, to the bin, back from there; and back at once.
    Star(At),
    Move(At),
    Trash(At),
    Restore(At),
    Undo,
    /// The folders; to that one of its vault's places, or to none; one to be called something, or a new one; and it is.
    Folders,
    In(Option<usize>),
    Name(Option<usize>),
    Named,
    /// Something new: the page, another one, how it is made, and that one copied.
    Make,
    Another,
    Set(Set),
    CopyMade,
    Sync,
    Lock,
    Vaults,
    /// It is seen bigger, or as it was; and then, only those in the list.
    Wide,
    Shelf(Only),
    /// They leave the bar for a card of their own on the screen, or go back to it; and that card goes. All three are the loop's to do.
    Free(bool),
    Shut,
    /// That vault goes from this PC, at the second press.
    Forget(u32),
    /// To connect one.
    Add,
    Back,
}

impl Act {
    /// What a key with only its sign is for.
    pub fn called(self) -> Option<&'static str> {
        let say = crate::say::<&'static str>;
        Some(match self {
            Act::Copy(_) => say("Copy", "Copiar"),
            Act::Eye(_) => say("Show or hide", "Mostrar u ocultar"),
            Act::Site(_) => say("Open the website", "Abrir el sitio web"),
            Act::Make | Act::Put(Put::Make) => say("Make a password", "Crear una contraseña"),
            Act::Shows(_) => say("Show or hide", "Mostrar u ocultar"),
            Act::Edit => say("Edit", "Editar"),
            Act::New => say("New entry", "Entrada nueva"),
            Act::Name(Some(_)) => say("Rename", "Renombrar"),
            Act::Put(Put::NoSite(_) | Put::NoOwn(_)) => say("Remove", "Quitar"),
            Act::Set(set) => return set.called(),
            Act::Sync => say("Update now", "Actualizar ahora"),
            Act::Lock => say("Lock", "Cerrar con llave"),
            Act::Vaults => say("Your managers", "Tus gestores"),
            Act::Wide => say("Bigger or smaller", "Más grande o más pequeño"),
            // (As the big player's.)
            Act::Free(true) => say("Keep it on the screen", "Dejarlo en pantalla"),
            Act::Free(false) => say("Back to the bar", "Volver a la barra"),
            Act::Shut => say("Close", "Cerrar"),
            _ => return None,
        })
    }
}

/// What an [`Act`] leaves for the loop.
pub enum Asked {
    Nothing,
    /// That page opens, and the panel stays for what is brought from it.
    Page(String),
    /// That one, and the panel goes.
    Web(String),
}

/// What is written in the pages that ask for something.
struct Form {
    /// Which server, of the three.
    server: usize,
    own: Line,
    email: Line,
    master: Line,
    step: Line,
    id: Line,
    key: Line,
    on: Slot,
    /// It can't even be asked.
    fail: Option<Fail>,
}

impl Default for Form {
    fn default() -> Self {
        let (line, secret) = (|| Line::long(LONG), || Line::secret(PASSWORD));
        Form { server: 0, own: line(), email: line(), master: secret(), step: secret(), id: line(), key: secret(), on: Slot::Search, fail: None }
    }
}

/// An entry that is open.
#[derive(Clone, Copy)]
struct Opened {
    at: At,
    /// The master password was asked for once more, and was that.
    passed: bool,
    /// What the user wanted when it was asked for; and it is being looked at.
    wants: Option<Act>,
    asks: bool,
}

/// What is shown of an entry, for a while; `n`, of all that have been.
#[derive(Clone, Copy)]
struct Shown {
    field: Field,
    until: Instant,
    n: u32,
}

/// What was copied, of which entry (none: a new password).
#[derive(Clone, Copy)]
struct Copied {
    tag: Option<u64>,
    field: Field,
    /// It goes from the clipboard then.
    hides: bool,
    until: Instant,
    n: u32,
}

/// What it showed the last time it was laid.
#[derive(Clone, Copy, PartialEq)]
struct Laid {
    page: Page,
    /// The entry that was open, and whether it was being written.
    open: Option<u64>,
    edits: bool,
}

/// What is known of a column from one time to the next: as `Desk`'s own of the same names, which are those of the one being laid.
#[derive(Default)]
struct Strip {
    laid: Option<Laid>,
    at: f32,
    trail: Option<(page::Span, f32, Instant)>,
    homing: Vec<Part>,
}

/// How the user's vaults are, all of them: nothing of what they are called or have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::bar) enum Locked {
    /// There are none.
    None,
    /// Each wants the master password, or Windows Hello.
    All,
    /// At least one is open.
    No,
    /// One is being signed in to, and waits for the user.
    Waits,
}

impl Locked {
    fn of(told: &[Vault]) -> Locked {
        if told.iter().any(|one| matches!(one.stage, Stage::Browser | Stage::Needs(_))) {
            Locked::Waits
        } else if told.iter().any(|one| one.held.is_some()) {
            Locked::No
        } else if told.iter().any(|one| one.id != 0 && (one.stage != Stage::Nothing || one.fail.is_some())) {
            Locked::All
        } else {
            Locked::None
        }
    }

    /// The padlock the tile has.
    pub(in crate::bar::quick) fn sign(self) -> Option<&'static str> {
        match self {
            Locked::None => None,
            Locked::All => Some("\u{E72E}"),
            Locked::No => Some("\u{E785}"),
            Locked::Waits => Some("\u{E823}"),
        }
    }

    /// And what it says, if it is wide.
    pub(in crate::bar::quick) fn says(self) -> &'static str {
        match self {
            Locked::None => crate::say("Connect", "Conectar"),
            Locked::All => crate::say("Locked", "Cerradas"),
            Locked::No => crate::say("Open", "Abiertas"),
            Locked::Waits => crate::say("Half done", "A medias"),
        }
    }
}

/// What the subview has, while it is open.
pub(in crate::bar) struct Desk {
    page: Page,
    told: Vec<Vault>,
    /// It has been told of them since it opened.
    heard: bool,
    index: Index,
    query: Line,
    found: Vec<(Group, At)>,
    chosen: usize,
    form: Form,
    /// Something was written since what was asked for failed: it isn't said any more.
    hushed: bool,
    /// The line that shakes its head, the next time it is laid.
    shakes: Option<Slot>,
    open: Option<Opened>,
    shown: Option<Shown>,
    copied: Option<Copied>,
    /// The vault just connected, which could be opened with Windows Hello.
    offers: Option<u32>,
    armed: Option<u32>,
    /// Whose second step is asked for: 0, the one being connected; or one there is, that signs in again.
    signs: u32,
    /// The page to unlock one is for that, though it is open; and that one would now protect the password less: the user has to say that it was them.
    again: bool,
    weaker: Option<u32>,
    /// The second step was left for the page before: that one goes no further.
    leaves: Option<u32>,
    /// The page is as it was when the panel closed, with something asked for by then ([`stays`]).
    asked_for: bool,
    /// What was made, while its page is open; what of the user's it is made of, never written down; and how high it has been, px.
    made: Option<(Secret, u32)>,
    address: Line,
    domain: Line,
    room: Cell<f32>,
    /// How many times something was shown, copied or made; and how many the vaults were told anew: what was painted of before is of another.
    n: u32,
    epoch: u64,
    /// [`LOCKS`], when they were last told; and the vaults are others since a menu came up.
    locks: usize,
    moved: bool,
    laid: Option<Laid>,
    /// How far down the list was when an entry was opened, and how high the panel has been with it, px.
    at: f32,
    tall: f32,
    /// The list goes to its top, or to where the chosen one is seen; it only rolls; and where it has been in the last moment, px.
    tops: bool,
    seeks: bool,
    rolls: bool,
    trail: Option<(page::Span, f32, Instant)>,
    /// The circle and the name of the entry that was left, on their way to its row; gone a moment after (`Bar::tidy`).
    homing: Vec<Part>,
    /// The user wants it bigger; how high it was then, px; the columns there are; whether the one of the page is being laid, and what is known
    /// of the one that isn't.
    wide: bool,
    pub(in crate::bar::quick::subview) high: f32,
    pub(in crate::bar::quick::subview) cols: Cols,
    side: bool,
    other: Strip,
    /// What the list has; and all it could.
    only: Only,
    shelves: Vec<Shelf>,
    /// The entry that is being written; what is to be sent for it, or for another, as soon as the loop has the vaults at hand; what else was asked for;
    /// and what became of that.
    edit: Option<Edit>,
    sends: Option<(u32, Write)>,
    asks: Option<Asks>,
    notice: Option<Notice>,
    /// What is being moved; the folder that is being called something, and what; which one the arrows are at; and the vault new things go to.
    moves: Option<At>,
    naming: Naming,
    folder: Line,
    picked: usize,
    into: u32,
    /// How much there is over the keys at the foot, px at 100 %; and a vault is about to lock.
    grown: f32,
    locks_soon: bool,
    /// How they all are, for the tile, which says it with the page shut too: none, before anybody has told.
    pub(in crate::bar::quick) lock: Option<Locked>,
    /// What the pill offers, which is of use though the page is shut: the entry whose password was copied, and its digits.
    offer: Option<At>,
    pub pill: Option<Secret>,
    /// No capture has the window it is on; and until when, once there is nothing secret there.
    veiled: bool,
    fades: Option<Instant>,
    /// In a test, what time it is.
    #[cfg(test)]
    time: Option<Duration>,
}

impl Default for Desk {
    fn default() -> Self {
        Desk {
            page: Page::List,
            told: Vec::new(),
            heard: false,
            index: Index::default(),
            query: Line::long(LONG),
            found: Vec::new(),
            chosen: 0,
            form: Form::default(),
            hushed: false,
            shakes: None,
            open: None,
            shown: None,
            copied: None,
            offers: None,
            armed: None,
            signs: 0,
            again: false,
            weaker: None,
            leaves: None,
            asked_for: false,
            made: None,
            address: Line::long(LONG),
            domain: Line::long(LONG),
            room: Cell::new(0.0),
            n: 0,
            epoch: 0,
            locks: locked(),
            moved: false,
            laid: None,
            at: 0.0,
            tall: 0.0,
            tops: false,
            seeks: false,
            rolls: false,
            trail: None,
            homing: Vec::new(),
            wide: false,
            high: 0.0,
            cols: Cols::One,
            side: false,
            other: Strip::default(),
            only: Only::All,
            shelves: Vec::new(),
            edit: None,
            sends: None,
            asks: None,
            notice: None,
            moves: None,
            naming: None,
            folder: Line::of("", SHORT, false),
            picked: usize::MAX,
            into: 0,
            grown: 0.0,
            locks_soon: false,
            lock: None,
            offer: None,
            pill: None,
            veiled: false,
            fades: None,
            #[cfg(test)]
            time: None,
        }
    }
}

impl Desk {
    fn now(&self) -> Duration {
        #[cfg(test)]
        if let Some(time) = self.time {
            return time;
        }
        now()
    }

    /// The subview opens: at the list, and at what is there of it once it is told.
    pub fn opens(&mut self) {
        if self.told.is_empty() {
            self.page = Page::List;
            self.waited();
        }
    }

    /// It is gone, and all that was in it. (Not what the pill offers, nor what the user wrote of an entry and isn't saved: that is there while its vault is open.)
    pub fn shut(&mut self) {
        if !self.heard && self.told.is_empty() && self.laid.is_none() {
            return;
        }
        self.waits();
        let edit = self.edit_stays();
        *self = Desk { edit, epoch: self.epoch, n: self.n, offer: self.offer, pill: self.pill.take(), homing: std::mem::take(&mut self.homing), lock: self.lock, veiled: self.veiled, fades: self.fades, #[cfg(test)] time: self.time, ..Desk::default() };
    }

    /// What was going back to its row has got there.
    pub fn tidies(&mut self) {
        self.homing.clear();
        self.other.homing.clear();
    }

    /// The user's own: not the one that is being connected.
    fn mine(&self) -> impl Iterator<Item = &Vault> {
        self.told.iter().filter(|one| one.id != 0)
    }

    fn vault(&self, id: u32) -> Option<&Vault> {
        self.told.iter().find(|one| one.id == id)
    }

    fn held(&self, id: u32) -> Option<&(dyn Held + Send + Sync)> {
        self.vault(id)?.held.as_deref()
    }

    fn entry(&self, at: At) -> Option<&Item> {
        self.held(at.vault)?.entries().get(at.entry)
    }

    /// Of which vault is what the page asks for.
    fn asked(&self) -> u32 {
        match self.page {
            Page::Unlock(id) => id,
            Page::Item => self.edit.as_ref().map(|edit| edit.vault).or(self.open.map(|open| open.at.vault)).unwrap_or(0),
            page if page.begun() => self.signs,
            _ => 0,
        }
    }

    /// That one is thinking.
    fn works(&self) -> bool {
        if let Some(edit) = self.edit.as_ref().filter(|_| self.edits()) {
            return edit.busy != edit::Busy::No;
        }
        if self.page == Page::Folders {
            return self.asks.is_some();
        }
        self.vault(self.asked()).is_some_and(|one| one.stage == Stage::Working) && (self.page != Page::Item || self.open.is_some_and(|open| open.asks))
    }

    /// Why what the page asked for didn't go.
    fn fails(&self) -> Option<Fail> {
        self.form.fail.or_else(|| self.vault(self.asked()).and_then(|one| one.fail)).filter(|_| !self.hushed)
    }

    /// The page before, if there is one.
    pub(in crate::bar::quick::subview) fn before(&self) -> bool {
        self.goes_to().is_some()
    }

    fn goes_to(&self) -> Option<Page> {
        let several = self.mine().count() > 1;
        Some(match self.page {
            Page::Unlock(id) if several || self.held(id).is_some() => Page::List,
            Page::Folders if self.open.is_some() => Page::Item,
            Page::Folders if self.moves.is_none() => Page::New,
            Page::Item | Page::Make | Page::Vaults | Page::New | Page::Folders => Page::List,
            // (In the small view the bin is a page of its own.)
            Page::List if self.only == Only::Trash && self.cols == Cols::One => Page::List,
            Page::Choose if self.mine().next().is_some() => Page::Vaults,
            Page::Connect => Page::Choose,
            Page::Enter => Page::Connect,
            Page::Away | Page::Step | Page::Key | Page::Master if self.signs != 0 => Page::Unlock(self.signs),
            Page::Away | Page::Step | Page::Key | Page::Master => Page::Enter,
            Page::Unlock(_) | Page::List | Page::Choose => return None,
        })
    }

    /// There is something to keep on the screen: a vault of the user's, open or not.
    pub(in crate::bar::quick::subview) fn pins(&self) -> bool {
        self.mine().next().is_some()
    }

    /// To the page before. False: there is none.
    pub fn back(&mut self) -> bool {
        if self.naming.take().is_some() || self.edit_back() {
            self.place();
            return true;
        }
        (self.shown, self.armed, self.made) = (None, None, None);
        let Some(to) = self.goes_to() else { return false };
        if self.page.connects() {
            self.leaves = Some(self.signs);
            let told = std::mem::take(&mut self.told);
            self.told = self.left(told);
        }
        if self.page == Page::List {
            self.looks_at(Only::All);
        }
        self.turn(to);
        true
    }

    /// Without what was left half way, that whoever holds them hasn't been told of yet.
    fn left(&self, mut told: Vec<Vault>) -> Vec<Vault> {
        if let Some(id) = self.leaves {
            told.retain(|one| one.id != id || id != 0);
            for one in told.iter_mut().filter(|one| one.id == id) {
                // (One that was open is so still.)
                one.stage = if one.held.is_some() { Stage::Open { as_of: now().as_secs(), sign_in: true } } else { Stage::Locked { hello: one.hello == Some(true) } };
            }
        }
        told
    }

    /// To that page, with nothing of the one before written in it.
    fn turn(&mut self, to: Page) {
        let keeps = self.page.connects() && to.connects();
        self.edit_goes();
        if !matches!(to, Page::Item | Page::Folders) && self.edit.is_none() {
            self.open = None;
        }
        if to != Page::Folders {
            (self.moves, self.naming) = (None, None);
        }
        // (The first one is where the arrows begin, once they are used.)
        self.picked = usize::MAX;
        if to != Page::Make {
            self.made = None;
        }
        let was = std::mem::take(&mut self.form);
        if keeps {
            self.form = Form { server: was.server, own: was.own, email: was.email, ..Form::default() };
        }
        (self.page, self.hushed) = (to, true);
        self.place();
        if self.page == Page::Item {
            self.edit_returns();
        }
    }

    /// The page there can be with the vaults there are, and the line of it that has the keyboard.
    fn place(&mut self) {
        let stage = |id: u32| self.vault(id).map(|one| one.stage);
        // (One there is may have to sign in again, with its second step.)
        match self.page {
            Page::Unlock(id) if matches!(stage(id), Some(Stage::Needs(_) | Stage::Browser)) => (self.signs, self.page) = (id, Page::Step),
            page if page.begun() && self.signs != 0 && !matches!(stage(self.signs), Some(Stage::Needs(_) | Stage::Browser | Stage::Working)) => self.page = Page::Unlock(self.signs),
            _ => {}
        }
        let coming = self.vault(self.signs).map(|one| one.stage);
        self.page = match (self.page, coming) {
            (page, Some(Stage::Browser)) if page.connects() => Page::Away,
            (page, Some(Stage::Needs(step))) if page.connects() => match step {
                Step::NotHere => Page::Key,
                Step::Master => Page::Master,
                _ => Page::Step,
            },
            // (With nobody's address there is nothing to go on with.)
            (page, Some(Stage::Nothing) | None) if page > Page::Connect => if self.form.email.text().is_empty() { Page::Connect } else { Page::Enter },
            (page, _) if page >= Page::Choose => page,
            _ if !self.heard => self.page,
            _ if self.mine().next().is_none() => Page::Choose,
            (Page::Unlock(id), _) if self.vault(id).is_none_or(|one| matches!(one.stage, Stage::Open { .. }) && !self.again) => Page::List,
            (Page::Item, _) if self.edit.is_none() && self.open.is_none_or(|open| self.entry(open.at).is_none()) => Page::List,
            (Page::New | Page::Folders, _) if self.mine().all(|one| one.held.is_none()) => Page::List,
            (page, _) => page,
        };
        // (With only one, and locked, there is nothing to list.)
        if let (Page::List, [id]) = (self.page, &self.mine().filter(|_| self.heard).map(|one| one.id).collect::<Vec<_>>()[..])
            && self.held(*id).is_none()
        {
            self.page = Page::Unlock(*id);
        }
        // (What is being written is what there is, until it is saved or let go of.)
        if self.page == Page::List && self.edit.is_some() && self.heard {
            self.page = Page::Item;
        }
        if self.page != Page::Item {
            self.open = self.open.filter(|_| self.edit.is_some() || self.page == Page::Folders);
            self.shown = None;
        }
        if !self.page.begun() {
            self.signs = 0;
            if !matches!(self.page, Page::Unlock(_)) {
                (self.again, self.weaker) = (false, None);
            }
        }
        let slots = self.slots();
        if !slots.contains(&self.form.on) {
            self.form.on = slots.first().copied().unwrap_or(Slot::Search);
        }
    }

    /// The lines the page has, down it.
    fn slots(&self) -> Vec<Slot> {
        match self.page {
            Page::List if self.over() > 0.0 => vec![Slot::Search],
            Page::Unlock(id) if self.by_company(id) => Vec::new(),
            Page::Unlock(_) | Page::Enter | Page::Master => vec![Slot::Master],
            Page::Item if self.barred() => vec![Slot::Master],
            Page::Item => self.edit.as_ref().map_or(Vec::new(), Edit::stops),
            Page::Folders if self.naming.is_some() => vec![Slot::Folder],
            Page::Connect if self.form.server == 2 => vec![Slot::Server, Slot::Email],
            Page::Connect => vec![Slot::Email],
            Page::Step => vec![Slot::Step],
            Page::Key => vec![Slot::Id, Slot::Key],
            Page::Make => self.makes_of().into_iter().collect(),
            _ => Vec::new(),
        }
    }

    fn line(&self, slot: Slot) -> &Line {
        match slot {
            Slot::Search => &self.query,
            Slot::Server => &self.form.own,
            Slot::Email => &self.form.email,
            Slot::Master => &self.form.master,
            Slot::Step => &self.form.step,
            Slot::Id => &self.form.id,
            Slot::Key => &self.form.key,
            Slot::Address => &self.address,
            Slot::Domain => &self.domain,
            Slot::Folder => &self.folder,
            // (What is pressed says nothing.)
            _ => self.edit.as_ref().and_then(|edit| edit.line(slot)).unwrap_or(&self.query),
        }
    }

    /// The line that has the keyboard, if anything can be written now: what failed isn't said any more.
    fn writes(&mut self) -> Option<&mut Line> {
        if self.slots().is_empty() || self.works() || self.edit.as_ref().is_some_and(|edit| edit.leaves.is_some()) {
            return None;
        }
        (self.hushed, self.form.fail) = (true, None);
        Some(match self.form.on {
            Slot::Search => &mut self.query,
            Slot::Server => &mut self.form.own,
            Slot::Email => &mut self.form.email,
            Slot::Master => &mut self.form.master,
            Slot::Step => &mut self.form.step,
            Slot::Id => &mut self.form.id,
            Slot::Key => &mut self.form.key,
            Slot::Address => &mut self.address,
            Slot::Domain => &mut self.domain,
            Slot::Folder => &mut self.folder,
            slot => self.edit.as_mut()?.line_mut(slot)?,
        })
    }

    /// The open entry wants the master password first.
    fn barred(&self) -> bool {
        self.open.is_some_and(|open| !open.passed && self.entry(open.at).is_some_and(|entry| entry.again))
    }

    /// What is searched for is found again. (Only then does the order change: one just used goes to the top the next time, not from
    /// under the pointer.)
    fn search(&mut self) {
        self.found = LATELY.with_borrow(|lately| self.index.find(self.query.text(), lately, self.only));
        self.chosen = self.chosen.min(self.found.len().saturating_sub(1));
    }

    /// How the vaults are now.
    pub fn hear(&mut self, told: Vec<Vault>) {
        let told = self.left(told);
        if LOST.swap(false, Relaxed) {
            self.copied = None;
        }
        let was = std::mem::replace(&mut self.told, told);
        let before = |id: u32| was.iter().find(|one| one.id == id);
        let same = |a: &Vault, b: &Vault| a.id == b.id && match (&a.held, &b.held) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        // (What was typed or made goes with the first that is locked: it may be on the screen, and nobody at the PC.)
        let locks = locked();
        let all = std::mem::replace(&mut self.locks, locks) != locks;
        if all || was.iter().any(|old| old.held.is_some() && self.held(old.id).is_none()) {
            self.empties();
            // (And who was signing in.)
            if all && self.page.connects() {
                (self.form, self.page) = (Form::default(), if self.signs == 0 { Page::Connect } else { Page::Unlock(self.signs) });
            }
        }
        // (The panel is open again: it ended while nobody saw it, or it is still waited for.)
        if !self.heard {
            stays::over();
        }
        if !self.heard && std::mem::take(&mut self.asked_for) && self.vault(self.signs).is_none() {
            self.page = Page::List;
        }
        if let Some(one) = self.told.iter().find(|one| !self.heard && !self.page.connects() && matches!(one.stage, Stage::Browser | Stage::Needs(_))) {
            (self.signs, self.page) = (one.id, Page::Away);
        }
        // (With none open there is no list for the panel to be as high as.)
        if self.told.iter().all(|one| one.held.is_none()) {
            self.tall = 0.0;
        }
        let others = was.len() != self.told.len() || !was.iter().zip(&self.told).all(|(a, b)| same(a, b));
        // What was asked for has come to something.
        let (asked, connects) = (self.asked(), self.page >= Page::Choose);
        let goes = |one: &Vault| matches!(one.stage, Stage::Working | Stage::Browser);
        let settled = |one: &&Vault| !goes(one) && before(one.id).is_none_or(goes);
        if let Some(fail) = self.told.iter().filter(settled).find(|one| one.id == asked).and_then(|one| one.fail) {
            self.hushed = false;
            self.shakes = (fail == Fail::Wrong).then_some(self.form.on);
            if fail == Fail::Weaker {
                self.weaker = Some(asked);
            }
        } else if self.told.iter().filter(settled).any(|one| one.id == asked && one.held.is_some()) {
            self.again = false;
        } else if self.page == Page::Connect && self.told.iter().filter(settled).any(|one| one.id == 0 && one.stage == Stage::Nothing) {
            // (Its server doesn't say how that account comes in: the user does.)
            self.turn(Page::Enter);
        }
        if let Some(new) = self.told.iter().find(|one| self.heard && connects && one.held.is_some() && before(one.id).is_none_or(|old| old.held.is_none())) {
            (self.page, self.offers) = (Page::List, (new.hello == Some(false)).then_some(new.id));
        } else if connects && before(0).is_some() && self.vault(0).is_none() {
            // (It was there already, and has signed in again.)
            self.page = Page::List;
        }
        let checked = self.vault(asked).filter(|one| one.stage != Stage::Working).map(|one| one.checked);
        let mut wanted = None;
        if let (Some(open), Some(passed)) = (self.open.as_mut().filter(|open| open.asks), checked) {
            (open.asks, open.passed) = (false, passed);
            wanted = open.wants.take_if(|_| passed);
        }
        let before_all = std::mem::replace(&mut self.heard, true);
        if others {
            // (What is left of one that is locked goes here: its index, and what was found in it.)
            let open: Vec<find::Open> = self.told.iter().filter_map(|one| one.held.as_ref().map(|held| (one.id, held.entries(), held.places()))).collect();
            self.index = Index::new(&open, &SEED);
            self.shelves = find::shelves(&open, &self.index, &SEED);
            let many = self.binned();
            if many > 0 {
                self.shelves.push(Shelf { only: Only::Trash, at: None, many });
            }
            if !self.shelves.iter().any(|shelf| shelf.only == self.only) {
                self.only = Only::All;
            }
            (self.epoch, self.moved) = (self.epoch.wrapping_add(1), true);
            self.tidies();
            self.search();
            let index = &self.index;
            self.open = self.open.and_then(|open| Some(Opened { at: index.still(open.at)?, ..open }));
            self.moves = self.moves.and_then(|at| index.still(at));
            self.copied = self.copied.filter(|copied| copied.tag.is_none_or(|tag| index.tagged(tag).is_some()));
            self.shown = self.shown.filter(|_| self.open.is_some());
        }
        self.offers = self.offers.filter(|id| self.vault(*id).is_some_and(|one| one.hello == Some(false) && one.held.is_some()));
        self.armed = self.armed.filter(|id| self.vault(*id).is_some());
        // (The panel is open again, with what was being written when it went.)
        if let Some(edit) = self.edit.as_ref().filter(|_| !before_all) {
            self.open = edit.at.map(|at| Opened { at, passed: false, wants: None, asks: false });
            self.edit_returns();
        }
        self.edit_hears();
        self.order_hears();
        self.place();
        match wanted {
            Some(Act::Edit) => _ = self.open.map(|open| self.begins(open.at)),
            Some(Act::Trash(at)) => self.bins(at),
            Some(Act::Copy(field)) => self.copy(field),
            Some(Act::Eye(field)) => self.show(field),
            _ => {}
        }
    }

    /// Nothing the user typed is left, nor what was made for them.
    fn empties(&mut self) {
        self.form = Form { server: self.form.server, ..Form::default() };
        (self.query, self.address, self.domain) = (Line::long(LONG), Line::long(LONG), Line::long(LONG));
        (self.made, self.chosen) = (None, 0);
        (self.edit, self.sends, self.asks, self.notice, self.moves, self.naming) = (None, None, None, None, None, None);
        self.folder = Line::of("", SHORT, false);
        if matches!(self.page, Page::Make | Page::New | Page::Folders) {
            self.page = Page::List;
        }
        self.search();
    }

    /// What the head says.
    pub fn title(&self) -> String {
        let say = crate::say::<&'static str>;
        let of = |id: u32| self.vault(id).map_or(String::new(), |one| one.name.clone());
        match self.page {
            Page::Item if self.edit.is_some() && !self.barred() => match self.edit.as_ref().filter(|edit| edit.draft.id().is_none()).map(|edit| edit.draft.kind()) {
                None => say("Edit", "Editar"),
                Some(Of::Card) => say("New card", "Tarjeta nueva"),
                Some(Of::Identity) => say("New identity", "Identidad nueva"),
                Some(Of::Note) => say("New note", "Nota nueva"),
                Some(_) => say("New login", "Cuenta nueva"),
            }.into(),
            Page::List if self.only == Only::Trash && self.cols == Cols::One => say("Bin", "Papelera").into(),
            Page::New => say("New", "Nueva").into(),
            Page::Folders if self.edit.is_some() || self.moves.is_some() => say("Move to a folder", "Mover a una carpeta").into(),
            Page::Folders => say("Folders", "Carpetas").into(),
            Page::List | Page::Item | Page::Choose => say("Passwords", "Contraseñas").into(),
            Page::Unlock(id) => of(id),
            Page::Make => say("Make a new one", "Crear una nueva").into(),
            Page::Vaults => say("Your managers", "Tus gestores").into(),
            Page::Connect | Page::Enter | Page::Away | Page::Step | Page::Master => BITWARDEN.into(),
            Page::Key => say("API key", "Clave de API").into(),
        }
    }

    /// How high the search is, which doesn't roll.
    pub fn over(&self) -> f32 {
        if self.lays() == Page::List && !self.side && self.told.iter().any(|one| one.held.is_some()) { page::SEARCH } else { 0.0 }
    }

    /// And what stays at the foot, once there is a vault.
    pub fn strip(&self) -> f32 {
        let there = self.cols != Cols::One || matches!(self.page, Page::List | Page::Unlock(_) | Page::Item | Page::Make | Page::Vaults | Page::New | Page::Folders) && self.mine().next().is_some();
        if there { page::STRIP + self.grown } else { 0.0 }
    }

    /// What is copied of the open entry; or first the master password, if it is one that asks for it.
    fn copy(&mut self, field: Field) {
        let Some(open) = self.open else { return };
        if self.barred() && field != Field::User {
            self.open = Some(Opened { wants: Some(Act::Copy(field)), ..open });
            return;
        }
        self.copy_of(open.at, field);
    }

    fn copy_of(&mut self, at: At, field: Field) {
        let Some((held, entry)) = self.held(at.vault).zip(self.entry(at)) else { return };
        let what = match field {
            Field::User => Some(Secret::new(entry.user.clone())).filter(|user| !user.text().is_empty()),
            Field::Code => held.open(at.entry, field).and_then(|key| digits(&key, self.now().as_secs())).map(|code| code.0),
            _ => held.open(at.entry, field),
        };
        let hides = match field {
            Field::User => false,
            Field::Extra(n) => entry.extras.get(n).is_none_or(|extra| extra.1),
            _ => true,
        };
        let coded = field == Field::Password && entry.code;
        let Some(what) = what else { return };
        copies(what, hides);
        self.said(Some(at.tag), field, hides);
        LATELY.with_borrow_mut(|lately| {
            lately.retain(|tag| *tag != at.tag);
            lately.insert(0, at.tag);
            lately.truncate(50);
        });
        if coded {
            self.offer = Some(at);
        }
    }

    fn said(&mut self, tag: Option<u64>, field: Field, hides: bool) {
        self.n += 1;
        self.copied = Some(Copied { tag, field, hides, until: Instant::now() + if hides { Duration::from_secs(COPIED) } else { SAID }, n: self.n });
    }

    /// That one is seen, and no other; or not any more.
    fn show(&mut self, field: Field) {
        if self.barred() {
            self.open = self.open.map(|open| Opened { wants: Some(Act::Eye(field)), ..open });
            return;
        }
        self.n += 1;
        self.shown = if self.shown.is_some_and(|shown| shown.field == field) { None } else { Some(Shown { field, until: Instant::now() + SHOWN, n: self.n }) };
    }


    /// When something here changes by itself, if it does: a code, what is shown, what was copied.
    fn due(&self) -> Option<Duration> {
        let at = Instant::now();
        let code = self.open.filter(|_| self.page == Page::Item && !self.barred() && self.edit.is_none()).and_then(|open| {
            let key = self.held(open.at.vault).filter(|_| self.entry(open.at).is_some_and(|entry| entry.code))?.open(open.at.entry, Field::Code)?;
            Some(turns(self.now(), &key))
        });
        let ends = [self.shown.map(|shown| shown.until), self.copied.map(|copied| copied.until), self.notice.as_ref().map(|notice| notice.until)].into_iter().flatten().map(|until| until.saturating_duration_since(at));
        ends.chain(code.flatten()).min()
    }

    /// What had its time and is over.
    fn ends(&mut self) {
        let at = Instant::now();
        self.shown = self.shown.filter(|shown| shown.until > at);
        self.copied = self.copied.filter(|copied| copied.until > at);
        self.notice.take_if(|notice| notice.until <= at);
    }

    /// On with what is written, of the page that asks for something.
    fn goes(&mut self, vaults: &mut dyn Holds) {
        if self.works() {
            return;
        }
        // (The first line with nothing in it is the next one to write.)
        if let Some(empty) = self.slots().iter().find(|slot| self.line(**slot).text().trim().is_empty()) {
            self.form.on = *empty;
            return;
        }
        if let Page::Unlock(id) = self.page
            && self.by_company(id)
        {
            return self.goes_by_company(vaults);
        }
        let form = &mut self.form;
        let (id, what) = match self.page {
            Page::Connect | Page::Enter => {
                let Some((server, email)) = self.who() else { return };
                (0, if self.page == Page::Connect { Ask::Look { server, email } } else { Ask::Connect { server, email, password: taken(&mut self.form.master) } })
            }
            Page::Away => (self.signs, Ask::Page),
            Page::Step => (self.signs, Ask::Step(taken(&mut form.step))),
            Page::Master if self.weaker == Some(self.signs) => (self.signs, Ask::Weaker(taken(&mut form.master))),
            Page::Master => (self.signs, Ask::Step(taken(&mut form.master))),
            Page::Key => (self.signs, Ask::ApiKey { id: form.id.text().trim().into(), secret: taken(&mut form.key) }),
            Page::Unlock(id) if self.weaker == Some(id) => (id, Ask::Weaker(taken(&mut form.master))),
            Page::Unlock(id) => (id, Ask::Unlock(taken(&mut form.master))),
            Page::Item => {
                let Some(open) = self.open.as_mut() else { return };
                open.asks = true;
                (open.at.vault, Ask::Check(taken(&mut form.master)))
            }
            _ => return,
        };
        (self.form.fail, self.hushed) = (None, false);
        vaults.asks(id, what, None);
    }
}

/// What is written there, which is let go of.
fn taken(line: &mut Line) -> Secret {
    let mut all = String::with_capacity(line.text().len());
    all.push_str(line.text());
    line.clear();
    Secret::new(all)
}

/// How much is left of what lasts so many seconds, all of them at the same moment.
pub fn left(each: u64) -> Duration {
    let (now, each) = (now(), each.max(1));
    Duration::from_secs((now.as_secs() / each + 1) * each).saturating_sub(now)
}

/// How long until the code of that key is another, or is in its last seconds.
fn turns(now: Duration, key: &Secret) -> Option<Duration> {
    let (_, left, _) = digits(key, now.as_secs())?;
    let left = if left > LAST { left - LAST } else { left };
    Some(Duration::from_secs(now.as_secs() + left).saturating_sub(now))
}

/// The host, and the port if it has one, of the server the user wrote: only by TLS.
fn server(text: &str) -> Option<String> {
    let page = find::page(text)?;
    let rest = page.strip_prefix("https://")?;
    Some(rest[..rest.find(['/', '?', '#']).unwrap_or(rest.len())].to_string())
}

/// What was copied elsewhere, for the line it was asked for.
static PASTED: Mutex<Option<(Slot, Secret)>> = Mutex::new(None);

/// What of the passwords shows on some bar, and what the pill offers. The loop's.
#[derive(Default)]
pub struct Seen {
    views: bool,
    connects: bool,
    /// The entry whose code is offered, and until when; and the code that shows.
    offer: Option<(At, Instant)>,
    code: Option<Code>,
    timer: usize,
    /// How a new password is made, as it was last remembered.
    recipe: Recipe,
}

/// What there is to tell after a turn of the loop.
#[derive(Default)]
pub struct Due {
    /// The bars' vaults, and the panels with them.
    pub tell: bool,
    /// The pill: what it offers is another code, or nothing any more.
    pub code: Option<Option<Code>>,
    /// How a new password is made, to be remembered: another way than before, once its page is left.
    pub recipe: Option<String>,
}

impl Seen {
    /// `recipe`: how the last one was made, as it was remembered.
    pub fn new(recipe: &str) -> Seen {
        let recipe = Recipe::read(recipe);
        making::remember(recipe);
        Seen { recipe, ..Seen::default() }
    }

    pub fn ticks(&self, timer: usize) -> bool {
        self.timer != 0 && self.timer == timer
    }

    /// At the end of each turn of the loop: the vaults are told as the page opens; one that nobody waits for any more isn't connected; the
    /// pill offers what it has to; no capture has a window with any of it; and a timer rings when something of that is due, and only then.
    // ponytail: the key of the code that shows is opened at each turn, some microseconds. When it is due could be kept.
    pub fn look(&mut self, bars: &mut [&mut Bar], vaults: &mut dyn Holds) -> Due {
        let mut due = Due::default();
        let views = bars.iter().any(|bar| bar.vaulting());
        let connects = bars.iter().any(|bar| bar.vaulting() && bar.quick.vault.page.connects());
        let leaves: Vec<u32> = bars.iter_mut().filter_map(|bar| bar.quick.vault.leaves.take()).collect();
        // (The panel closed, whoever signs in is waited for: `stays`. It is over once they go somewhere else in it.)
        if views && std::mem::replace(&mut self.connects, connects) && !connects || !leaves.is_empty() {
            for one in vaults.told() {
                match one.stage {
                    _ if one.id == 0 => vaults.asks(0, Ask::Forget, None),
                    // (One there is stays: as open as it was, or locked.)
                    Stage::Needs(_) | Stage::Browser => vaults.asks(one.id, Ask::Leave, None),
                    // (Its code is on its way already.)
                    Stage::Working if leaves.contains(&one.id) => vaults.asks(one.id, if one.held.is_none() { Ask::Lock } else { Ask::Leave }, None),
                    _ => continue,
                }
                due.tell = views;
            }
        }
        if !bars.iter().any(|bar| bar.quick.vault.page == Page::Make) && std::mem::replace(&mut self.recipe, recipe()) != recipe() {
            due.recipe = Some(recipe().line());
        }
        if !views {
            *PASTED.lock().unwrap_or_else(PoisonError::into_inner) = None;
        }
        if !std::mem::replace(&mut self.views, views) && views {
            vaults.used();
            due.tell = true;
        }
        // (A bar just made, whose tile doesn't know yet.)
        due.tell |= bars.iter().any(|bar| bar.quick.vault.lock.is_none());
        let mut rings: Vec<Duration> = stays::left().into_iter().collect();
        for bar in bars.iter_mut().filter(|bar| bar.vaulting()) {
            let desk = &mut bar.quick.vault;
            if let Some((vault, what)) = desk.sends.take() {
                vaults.asks(vault, Ask::Write(what), None);
                due.tell = true;
            }
            // (What isn't saved goes with its vault: it is said a while before.)
            let left = vaults.locks().filter(|_| desk.unsaved()).map(|at| at.saturating_duration_since(Instant::now()));
            let soon = left.is_some_and(|left| left <= SOON);
            due.tell |= std::mem::replace(&mut desk.locks_soon, soon) != soon;
            rings.extend(left.filter(|_| !soon).map(|left| left - SOON));
            let next = desk.due();
            if next.is_some_and(|next| next.is_zero()) {
                desk.ends();
                due.tell = true;
            }
            rings.extend(desk.due());
        }
        self.offers(bars, &*vaults, &mut due, &mut rings);
        for bar in bars.iter_mut() {
            rings.extend(bar.vault_veils());
        }
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};
            if self.timer != 0 {
                _ = KillTimer(None, self.timer);
            }
            // (Rounded up: one that rings a moment early only asks again.)
            self.timer = rings.into_iter().min().map_or(0, |next| SetTimer(None, 0, next.as_millis() as u32 + 15, None));
        }
        due
    }

    /// The pill offers the code of the entry whose password was just copied, for a while, as it is at each moment.
    fn offers(&mut self, bars: &mut [&mut Bar], vaults: &dyn Holds, due: &mut Due, rings: &mut Vec<Duration>) {
        let at = Instant::now();
        if let Some(new) = bars.iter_mut().find_map(|bar| bar.quick.vault.offer.take()) {
            self.offer = Some((new, at + OFFERED));
        }
        if self.offer.is_none() {
            return;
        }
        // (Opened to be told, and dropped. One whose vault was locked, or that is there no more, isn't offered.)
        let told = vaults.told();
        let moment = now();
        let code = self.offer.filter(|(_, until)| *until > at).and_then(|(of, until)| {
            let key = opened(&told, of, Field::Code)?;
            let (digits, _, each) = digits(&key, moment.as_secs())?;
            rings.push(until - at);
            rings.extend(turns(moment, &key));
            Some((digits, Code { step: moment.as_secs() / each.max(1), each, until }))
        });
        if code.is_none() {
            self.offer = None;
        }
        let now = code.as_ref().map(|code| code.1);
        // (A bar that has just been made again has no digits yet.)
        let other = std::mem::replace(&mut self.code, now) != now;
        if other || now.is_some() && bars.iter().any(|bar| bar.quick.vault.pill.is_none()) {
            for bar in bars {
                bar.quick.vault.pill = code.as_ref().map(|(digits, _)| Secret::new(grouped(digits.text())));
            }
            due.code = Some(now);
        }
    }

    /// The pill's code was pressed: it is copied, and offered no more.
    pub fn takes(&mut self, vaults: &dyn Holds) {
        let Some((of, until)) = &mut self.offer else { return };
        if let Some((code, ..)) = opened(&vaults.told(), *of, Field::Code).and_then(|key| digits(&key, now().as_secs())) {
            copies(code, true);
        }
        *until = Instant::now();
    }
}

/// What that entry keeps, wherever in its vault it is by now.
fn opened(told: &[Vault], of: At, field: Field) -> Option<Secret> {
    let held = told.iter().find(|one| one.id == of.vault)?.held.as_deref()?;
    let (all, is) = (held.entries(), |entry: &Item| find::tag(of.vault, entry, &SEED) == of.tag);
    let entry = if all.get(of.entry).is_some_and(is) { of.entry } else { all.iter().position(is)? };
    held.open(entry, field)
}

/// A code as it is read: in two halves.
fn grouped(code: &str) -> String {
    match code.len() {
        6 | 8 if code.is_ascii() => format!("{} {}", &code[..code.len() / 2], &code[code.len() / 2..]),
        _ => code.into(),
    }
}

impl Bar {
    /// The passwords' subview is open.
    pub fn vaulting(&self) -> bool {
        self.viewing() && self.quick.view == Some(Tile::Vault)
    }

    /// The user went for a second step or a key, or to their company's page: the panel waits for them, though the keyboard is elsewhere. (The master password isn't
    /// in it by then.) And so it does for what isn't saved: what goes in it may be being copied from somewhere else.
    pub fn vault_waits(&self) -> bool {
        self.vaulting() && (self.quick.vault.page.begun() || self.quick.vault.unsaved())
    }

    /// How the vaults are now, to be shown the next time the panel is told how things are.
    pub fn vaults(&mut self, vaults: &dyn Holds) {
        let (told, desk) = (vaults.told(), &mut self.quick.vault);
        desk.lock = Some(Locked::of(&told));
        if self.quick.view != Some(Tile::Vault) {
            // (What was being written goes with its vault also while nobody sees it.)
            let locks = locked();
            if desk.edit.as_ref().is_some_and(|edit| locks != desk.locks || !told.iter().any(|one| one.id == edit.vault && one.held.is_some())) {
                desk.edit = None;
            }
            desk.locks = locks;
            return;
        }
        let slot = desk.form.on;
        desk.hear(told);
        let mut pasted = PASTED.lock().unwrap_or_else(PoisonError::into_inner);
        // (For another line it came too late, and isn't kept.)
        if let Some((_, text)) = pasted.take().filter(|(of, _)| *of == slot)
            && let Some(line) = desk.writes()
        {
            line.paste(text.text());
            desk.typed();
        }
    }

    /// Something was typed. What it asks for, if it is something.
    pub fn vault_typed(&mut self, unit: u16) -> Option<Act> {
        let desk = &mut self.quick.vault;
        match unit {
            0x02 /* Ctrl+B */ => return Some(Act::Copy(Field::User)),
            0x14 /* Ctrl+T */ => return Some(Act::Copy(Field::Code)),
            // Ctrl+S, Ctrl+N and Ctrl+E.
            0x13 if desk.edits() => return Some(Act::Save),
            0x0E if desk.told.iter().any(|one| one.held.is_some()) => return Some(Act::New),
            0x05 if desk.edit.is_none() => return match desk.page {
                Page::Item => Some(Act::Edit),
                Page::List => desk.found.get(desk.chosen).map(|(_, at)| Act::EditOf(*at)),
                _ => None,
            },
            // Ctrl+C and Ctrl+X, of what is selected in the line.
            0x03 | 0x18 if !desk.slots().is_empty() => return Some(Act::Words(desk.form.on, if unit == 3 { Words::Copy } else { Words::Cut })),
            0x20 if desk.edits() && let Slot::Press(put) = desk.form.on => return Some(Act::Put(put)),
            0x08 if desk.slots().is_empty() => return Some(Act::Back),
            // (With nothing to write in, a letter alone is enough. Seen bigger, it is for the search.)
            0x45 | 0x65 if desk.page == Page::Item && desk.slots().is_empty() && !desk.reads() => return Some(Act::Edit),
            _ => {}
        }
        if unit >= 0x20 && desk.reads() {
            desk.turn(Page::List);
        }
        if desk.writes().is_some_and(|line| line.typed(unit)) {
            desk.typed();
        }
        None
    }

    /// Ctrl+V: what was copied is on its way (`WM_VAULT`). `made_up`: what the user has copied isn't read.
    pub fn vault_paste(&self, made_up: bool) {
        let desk = &self.quick.vault;
        if desk.slots().is_empty() {
            return;
        }
        let slot = desk.form.on;
        // (More than it can keep is not brought.)
        let most = if desk.line(slot).is_kept() { lumbak_core::vault::draft::most(NOTES) } else { PASSWORD };
        std::thread::spawn(move || {
            let text = if made_up { Some("demo".to_string()) } else { lumbak_platform::clipboard::text(most) };
            *PASTED.lock().unwrap_or_else(PoisonError::into_inner) = text.map(|text| (slot, Secret::new(text)));
            crate::post(crate::WM_VAULT);
        });
    }

    /// A key that isn't text. (`words`: with Ctrl; `keeps`: with Shift.) What it asks for, if it is something.
    pub fn vault_key(&mut self, key: usize, words: bool, keeps: bool) -> Option<Act> {
        let desk = &mut self.quick.vault;
        let picks = desk.picks();
        if matches!(key, 0x26 | 0x28) && picks.is_empty() && desk.reads() {
            desk.turn(Page::List);
        }
        let slots = desk.slots();
        let next = |desk: &mut Desk, back: bool| {
            let now = slots.iter().position(|slot| *slot == desk.form.on).unwrap_or(0);
            desk.form.on = slots[(now + if back { slots.len() - 1 } else { 1 }) % slots.len()];
            desk.seeks = desk.page == Page::Item;
        };
        // While an entry is written: the question there may be has the keys first.
        if let Some((_, stays)) = desk.edit.as_mut().and_then(|edit| edit.leaves.as_mut()) {
            match key {
                0x0D => return Some(if *stays { Act::Keep } else { Act::Drop }),
                0x09 | 0x25 | 0x27 => *stays = !*stays,
                _ => {}
            }
            return None;
        }
        if desk.edits() {
            let on = desk.form.on;
            match (key, on) {
                (0x0D, _) if words => return Some(Act::Save),
                (0x0D, Slot::Master) => return Some(Act::Save),
                (0x0D, Slot::Press(put)) => return Some(Act::Put(put)),
                (0x0D, _) => {
                    if desk.writes().is_some_and(Line::enter) { desk.typed() } else { next(desk, false) }
                    return None;
                }
                (0x26 | 0x28, _) => {
                    if !self.vault_climbs(key == 0x28, keeps) {
                        next(&mut self.quick.vault, key == 0x26);
                    }
                    return None;
                }
                _ => {}
            }
        }
        let way = match key {
            0x0D if !picks.is_empty() => return picks.get(desk.picked).copied(),
            0x26 | 0x28 if !picks.is_empty() => {
                let last = picks.len() - 1;
                desk.picked = match (key, desk.picked) {
                    (_, usize::MAX) => 0,
                    (0x28, n) => (n + 1).min(last),
                    (_, n) => n.min(last).saturating_sub(1),
                };
                desk.seeks = true;
                return None;
            }
            0x0D /* Enter */ => return Some(match desk.page { Page::Make => Act::CopyMade, Page::Folders => Act::Named, _ => Act::Go }),
            0x09 /* Tab */ if !slots.is_empty() => {
                next(desk, keeps);
                return None;
            }
            0x26 | 0x28 if desk.page == Page::List => {
                let last = desk.found.len().saturating_sub(1);
                desk.chosen = if key == 0x28 { (desk.chosen + 1).min(last) } else { desk.chosen.saturating_sub(1) };
                desk.seeks = true;
                return None;
            }
            0x25 | 0x27 if desk.page == Page::Make && slots.is_empty() => {
                let count = match recipe().what {
                    What::Password => making::Count::Long,
                    What::Phrase => making::Count::Words,
                    What::Name => return None,
                };
                return Some(Act::Set(Set::More(count, key == 0x27)));
            }
            0x2E /* Delete */ => {
                if desk.writes().is_some_and(|line| line.delete(words)) {
                    desk.typed();
                }
                return None;
            }
            0x23 => Way::End,
            0x24 => Way::Home,
            0x25 => Way::Left,
            0x27 => Way::Right,
            _ => return None,
        };
        if slots.is_empty() {
            return None;
        }
        // (Where the words of a password are is nobody's business.)
        let hidden = |on: Slot| desk.line(on).is_secret() && desk.edit.as_ref().is_none_or(|edit| edit.hides(on) && edit.shown != Some(on));
        let words = words && !hidden(desk.form.on);
        desk.writes().map(|line| line.go(way, words, keeps));
        None
    }

    /// A click there, or a key.
    pub fn vault_does(&mut self, act: Act, vaults: &mut dyn Holds) -> Asked {
        vaults.used();
        let (click, high) = (Click::now(self.screen.input().0 as isize), self.quick.size.1);
        let desk = &mut self.quick.vault;
        let armed = std::mem::take(&mut desk.armed);
        // (What is being written has no place in what the user goes for: it is let go of, or they are asked.)
        if desk.leaves_it(act) && !desk.may_leave(act) {
            return Asked::Nothing;
        }
        let all = |desk: &Desk| desk.mine().filter(|one| one.held.is_some()).map(|one| one.id).collect::<Vec<_>>();
        match act {
            Act::Edit => _ = desk.open.map(|open| desk.begins(open.at)),
            Act::Put(put) => desk.puts(put),
            Act::Shows(slot) => desk.edit_shows(slot),
            // (Its master password first, to go on with what was written.)
            Act::Save if desk.barred() => desk.goes(vaults),
            Act::Save => desk.saves(vaults),
            Act::AsNew => {
                desk.as_new();
                desk.saves(vaults);
            }
            Act::Keep => _ = desk.edit.as_mut().map(|edit| edit.leaves = None),
            Act::Drop => {
                if let Some(act) = desk.drops() {
                    return self.vault_does(act, vaults);
                }
            }
            Act::Words(slot, what) => {
                desk.words(slot, what);
                if what == Words::Paste && desk.form.on == slot {
                    self.vault_paste(crate::only_said());
                }
            }
            Act::New if desk.page == Page::New => _ = desk.back(),
            Act::New => desk.turn(Page::New),
            Act::Kind(kind) => desk.begins_new(kind),
            Act::Into(id) => desk.into = id,
            Act::Star(_) | Act::Move(_) | Act::Trash(_) | Act::Restore(_) | Act::EditOf(_) => desk.orders(act, vaults),
            Act::Undo => desk.undoes(vaults),
            Act::Folders => desk.turn(Page::Folders),
            Act::In(n) => desk.goes_in(n, vaults),
            Act::Name(n) => desk.names(n),
            Act::Named => desk.named(vaults),
            Act::Manager => desk.turn(Page::Connect),
            Act::Server(n) => {
                (desk.form.server, desk.form.fail) = (n, None);
                desk.form.on = if n == 2 { Slot::Server } else { Slot::Email };
            }
            Act::Slot(slot) => {
                if slot == Slot::Search && desk.page != Page::List {
                    desk.turn(Page::List);
                }
                desk.form.on = slot;
                if desk.edits() {
                    self.vault_points(slot);
                }
            }
            Act::Wide => {
                desk.wide = desk.cols == Cols::One;
                if desk.wide {
                    (desk.high, desk.tall) = (high, desk.tall.max(high));
                }
            }
            Act::Shelf(only) => desk.looks_at(only),
            Act::Go if desk.page == Page::List => {
                let Some((_, at)) = desk.found.get(desk.chosen).copied() else { return Asked::Nothing };
                if desk.entry(at).is_some_and(|entry| entry.password && !entry.again) {
                    desk.copy_of(at, Field::Password);
                } else {
                    desk.opened(at);
                    desk.copy(Field::Password);
                }
            }
            Act::Go if desk.page == Page::Item && !desk.barred() => desk.copy(Field::Password),
            Act::Go => desk.goes(vaults),
            Act::Web => {
                let host = match desk.form.server {
                    0 => "vault.bitwarden.com".into(),
                    1 => "vault.bitwarden.eu".into(),
                    _ => match server(desk.form.own.text()) {
                        Some(host) => host,
                        None => return Asked::Nothing,
                    },
                };
                return Asked::Page(format!("https://{host}/#/settings/security/security-keys"));
            }
            Act::Company => desk.goes_by_company(vaults),
            Act::Again => vaults.asks(desk.signs, Ask::Page, None),
            Act::Hello(id) => {
                desk.hushed = false;
                vaults.asks(id, Ask::Hello, Some(click));
            }
            Act::UseHello(id, on) => {
                let offered = desk.offers.take().is_some();
                // (That it isn't wanted needs no asking: it isn't used until it is said.)
                if on || !offered {
                    vaults.asks(id, Ask::UseHello(on), Some(click));
                }
            }
            Act::Open(id) => {
                desk.again = desk.held(id).is_some();
                desk.turn(Page::Unlock(id));
            }
            Act::Row(n) => {
                if let Some((_, at)) = desk.found.get(n).copied() {
                    desk.chosen = n;
                    desk.opened(at);
                }
            }
            // (From the list, by the keyboard: of the chosen one.)
            Act::Copy(field) if desk.page == Page::List => {
                let Some((_, at)) = desk.found.get(desk.chosen).copied() else { return Asked::Nothing };
                if field != Field::User && desk.entry(at).is_some_and(|entry| entry.again) {
                    desk.opened(at);
                    desk.copy(field);
                } else {
                    desk.copy_of(at, field);
                }
            }
            Act::Copy(field) => desk.copy(field),
            Act::Eye(field) => desk.show(field),
            Act::Site(n) => {
                let page = desk.open.and_then(|open| find::page(desk.entry(open.at)?.sites.get(n)?));
                return page.map_or(Asked::Nothing, Asked::Web);
            }
            Act::Take(..) | Act::Visit(..) | Act::See(_) => return desk.offered(act),
            // (What opened it closes it.)
            Act::Make if desk.page == Page::Make => _ = desk.back(),
            Act::Make => {
                desk.turn(Page::Make);
                desk.makes();
            }
            Act::Another => desk.makes(),
            Act::Set(set) => desk.sets(set),
            Act::CopyMade if desk.edit.is_some() => desk.takes_made(),
            Act::CopyMade => {
                if let Some((made, _)) = &desk.made {
                    // (A name for an account isn't a secret.)
                    let hides = recipe().what != What::Name;
                    copies(Secret::new(made.text().into()), hides);
                    desk.said(None, if hides { Field::Password } else { Field::User }, hides);
                }
            }
            Act::Sync => all(desk).into_iter().for_each(|id| vaults.asks(id, Ask::Sync, None)),
            Act::Lock => all(desk).into_iter().for_each(|id| vaults.asks(id, Ask::Lock, None)),
            Act::Vaults if desk.page == Page::Vaults => _ = desk.back(),
            Act::Vaults => desk.turn(Page::Vaults),
            Act::Forget(id) if armed == Some(id) => vaults.asks(id, Ask::Forget, None),
            Act::Forget(id) => desk.armed = Some(id),
            Act::Add => desk.turn(Page::Choose),
            Act::Back => _ = desk.back(),
            Act::Free(_) | Act::Shut => {}
        }
        Asked::Nothing
    }

    /// It is about to be seen: from now on no capture has the window.
    pub(in crate::bar) fn vault_comes(&mut self) {
        if self.quick.view == Some(Tile::Vault) && !std::mem::replace(&mut self.quick.vault.veiled, true) {
            self.quick.vault.fades = None;
            self.screen.veil(true);
        }
    }

    /// No capture, recording nor shared screen has this bar's window while the page is open or its pill has a code; and once that has gone from
    /// sight, they have it again. How long until then, if it is to be.
    pub(in crate::bar) fn vault_veils(&mut self) -> Option<Duration> {
        let secret = self.vaulting() || matches!(self.said, Some(Face::Code(_))) && self.quick.vault.pill.is_some();
        let desk = &mut self.quick.vault;
        let at = Instant::now();
        if secret {
            desk.fades = None;
        } else if desk.veiled {
            let until = *desk.fades.get_or_insert(at + FADES);
            if until > at {
                return Some(until - at);
            }
        }
        if std::mem::replace(&mut desk.veiled, secret) != secret {
            desk.fades = None;
            self.screen.veil(secret);
        }
        None
    }
}

impl Desk {
    /// What is searched for is another.
    fn typed(&mut self) {
        if self.form.on == Slot::Search && self.page == Page::List {
            (self.chosen, self.tops) = (0, true);
            self.search();
        }
        if self.page == Page::Make {
            self.makes();
        }
        if self.edits() {
            self.edit_typed();
        }
    }

    /// That entry's page.
    fn opened(&mut self, at: At) {
        self.open = Some(Opened { at, passed: false, wants: None, asks: false });
        self.copied = None;
        self.turn(Page::Item);
    }
}

#[cfg(test)]
mod tests;
