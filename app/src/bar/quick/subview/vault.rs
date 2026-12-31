//! The passwords' subview: the user's vaults, searched all at once; an entry with what it has; a new password; the vaults, each with
//! how it is; and connecting one. The head and the search stay, what is under them rolls, and at the foot stays what is done with all
//! of them. Who holds the vaults is a [`Holds`]: here they are only shown, and what the user wants of them is asked of that.
//!
//! **All of it is secret** (docs/PASSWORDS.md). What is typed as a password is a dot for each letter, and is handed over in a
//! [`Secret`] and wiped. What an entry keeps is opened to be painted or copied and dropped there and then: no piece's [`Key`] has
//! it, nor a name, only which entry it is ([`At::tag`]) and which time it was shown. At most one is shown, and not for long. A
//! vault that locks takes its rows, its index and its pictures with it. Nothing here is printed, nor could be: [`Act`] has only
//! places and kinds.
mod desk;
mod watch;
mod does;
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

pub(in crate::bar) use desk::Desk;
use desk::{taken, turns};
pub use watch::Seen;
use watch::grouped;
use does::PASTED;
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
use std::sync::{LazyLock, Mutex};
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
    lumbak_core::aside::spawn(move || {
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

/// How much is left of what lasts so many seconds, all of them at the same moment.
pub fn left(each: u64) -> Duration {
    let (now, each) = (now(), each.max(1));
    Duration::from_secs((now.as_secs() / each + 1) * each).saturating_sub(now)
}

/// The host, and the port if it has one, of the server the user wrote: only by TLS.
fn server(text: &str) -> Option<String> {
    let page = find::page(text)?;
    let rest = page.strip_prefix("https://")?;
    Some(rest[..rest.find(['/', '?', '#']).unwrap_or(rest.len())].to_string())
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
        let mut pasted = lumbak_core::held(&PASTED);
        // (For another line it came too late, and isn't kept.)
        if let Some((_, text)) = pasted.take().filter(|(of, _)| *of == slot)
            && let Some(line) = desk.writes()
        {
            line.paste(text.text());
            desk.typed();
        }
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
    /// That entry's page.
    fn opened(&mut self, at: At) {
        self.open = Some(Opened { at, passed: false, wants: None, asks: false });
        self.copied = None;
        self.turn(Page::Item);
    }
}

#[cfg(test)]
mod tests;
