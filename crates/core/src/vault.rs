//! The user's password managers, seen from lumbak: what there is of each, what is asked of it and how it is. What changes a vault is a
//! [`Write`](write::Write), one item or one folder each time, and only the user asks for one.
//!
//! What is secret comes out one at a time, as a [`Secret`], when the user asks for it. Nothing here can be printed: neither the
//! secrets nor whose they are ([`Entry`] has no `Debug`, and must not get one).
pub mod argon;
pub mod bitwarden;
pub mod cbor;
pub mod ciphers;
pub mod company;
pub mod door;
pub mod draft;
pub mod find;
pub mod item;
pub mod lock;
pub mod make;
pub mod totp;
pub mod write;

use std::sync::Arc;

pub use crate::mail::{Secret, wipe};

/// [`wipe`], of text as Windows has it.
pub fn wipe_units(units: &mut [u16]) {
    units.fill(0);
    std::hint::black_box(units);
}

/// How long a password or a code that was copied stays in the clipboard, s.
pub const COPIED: u64 = 30;

/// Which one an item or a folder is, for its server. **It goes in an address**, so nothing else can be one: `/folders/all` is all of them.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Id(String);

impl Id {
    /// Only as such numbers are written: 8, 4, 4, 4 and 12 figures of sixteen. (In small letters or in capitals it is the same one.)
    pub fn of(text: &str) -> Option<Id> {
        let parts = text.split('-').map(|part| part.bytes().all(|b| b.is_ascii_hexdigit()).then_some(part.len()));
        parts.eq([8, 4, 4, 4, 12].map(Some)).then(|| Id(text.to_ascii_lowercase()))
    }

    pub fn text(&self) -> &str {
        &self.0
    }
}

/// Why an item can't be edited here. (Nothing of it is ever sent then. What isn't its content goes on: a favourite, its folder, the trash.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixed {
    /// It is in the trash: it has to be brought back first.
    Trashed,
    /// An SSH key, one of a kind that isn't known, or one that doesn't open.
    Kind,
    /// Sealed in the second format, that is only read here.
    Newer,
    /// Its organisation doesn't let this user edit it, or see all of it.
    Lent,
    /// It has something that wouldn't go back as it came.
    Odd,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Kind {
    Login,
    Card,
    Identity,
    Note,
    Key,
    #[default]
    /// It is there, but not for us: of a kind we don't know, or it doesn't open.
    Unread,
}

/// What of an entry is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    User,
    Password,
    /// What its codes are made from: `otpauth://…`, `steam://…` or the bare secret. (Never shown: the code is.)
    Code,
    Notes,
    /// One of [`Entry::extras`].
    Extra(usize),
}

/// One thing kept in a vault, as a list tells it: with nothing secret but that it is there.
#[derive(Clone, Default)]
pub struct Entry {
    /// None: the server gave it none that is one, and nothing can be done with it but read it.
    pub id: Option<Id>,
    /// It is in the trash. These come after all the others, and aren't among them but where it is said ([`find::Only::Trash`]).
    pub trashed: bool,
    /// Why it can't be edited here. None: it can.
    pub fixed: Option<Fixed>,
    pub kind: Kind,
    pub name: String,
    pub user: String,
    /// Where it is used, as it was written there. The first is the one that is opened.
    pub sites: Vec<String>,
    pub password: bool,
    /// It has codes, and its account may see them.
    pub code: bool,
    pub notes: bool,
    /// Its other fields: how each is called, and whether it is to be hidden until asked for.
    pub extras: Vec<(String, bool)>,
    pub passkey: bool,
    /// How many files it has: they are only told of.
    pub files: usize,
    pub favourite: bool,
    /// The user wants the master password asked again for this one.
    pub again: bool,
    /// Where it is kept: which of [`Held::places`].
    pub places: Vec<usize>,
}

/// Where entries are kept, as the user (or who runs an organisation) ordered them.
pub struct Place {
    pub id: Option<Id>,
    pub sort: Sort,
    pub name: String,
    /// A collection's organisation: which of the places.
    pub of: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sort {
    Folder,
    Organisation,
    Collection,
}

/// A vault that is open. Dropped, no key and no name of it is left in memory.
pub trait Held {
    fn entries(&self) -> &[Entry];
    fn places(&self) -> &[Place];
    /// None: it isn't there, or doesn't open.
    fn open(&self, entry: usize, field: Field) -> Option<Secret>;
    /// It, to be edited, **with all that is secret of it opened**: of one that wants the master password again ([`Entry::again`]), only after an
    /// [`Ask::Check`] that went well. Or why it can't be.
    fn draft(&self, _entry: usize) -> Result<draft::Draft, Fixed> {
        Err(Fixed::Kind)
    }
    /// A new one of that kind, to be filled. None: that isn't made here; and in an account of the second format, nothing is, folders neither.
    fn blank(&self, _: Kind) -> Option<draft::Draft> {
        None
    }
}

/// Where a Bitwarden account lives.
#[derive(Clone, PartialEq, Eq)]
pub enum Server {
    Com,
    Eu,
    /// The user's own: only its host, and a port if it has one.
    Own(String),
}

/// What the user asks of a vault.
pub enum Ask {
    /// How that account comes in: [`Stage::Browser`] if its server says that it is through its company, and else [`Stage::Nothing`] with no [`Fail`]: the user says it.
    Look { server: Server, email: String },
    Connect { server: Server, email: String, password: Secret },
    /// Through the user's company, on a page in their browser ([`company`]). None: the account there is, that has to sign in again.
    Company(Option<(Server, String)>),
    /// That page once more: it was closed, or never came.
    Page,
    /// What the step it is at asked for: the code, or the master password once the company let them in ([`Step::Master`]).
    Step(Secret),
    /// In place of a step lumbak can't do: the account's own API key.
    ApiKey { id: String, secret: Secret },
    /// With the master password. Of one that is open and has to sign in again ([`Stage::Open`]'s `sign_in`), it signs in with it.
    Unlock(Secret),
    /// After [`Fail::Weaker`], and only once the user said that it was them: the master password again, that signs in this time.
    Weaker(Secret),
    /// Windows Hello, right after a click of the user's and never by itself: a `hello::Click` goes with it.
    Hello,
    /// Open it with Windows Hello from now on (with a `hello::Click` too), or no more.
    UseHello(bool),
    /// The master password once more, for an entry that wants it ([`Entry::again`]).
    Check(Secret),
    /// Its second step isn't given: one that was open is as it was, and any other is locked.
    Leave,
    /// Something is changed at its server, because the user said so there and then. How it goes is in [`Told::wrote`]. **One at a time**: with one on its way
    /// ([`Wrote::Saving`]) another isn't taken. What was typed is to be kept by who asks until it is [`Wrote::Saved`]: this one is let go of.
    Write(write::Write),
    Lock,
    Sync,
    /// Nothing of it is left on this PC.
    Forget,
}

/// What is still asked for to sign in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Authenticator,
    Mail,
    YubiKey,
    /// A PC the server doesn't know: it has mailed a code.
    NewDevice,
    /// One that needs a web page: the API key does in its place.
    NotHere,
    /// The company let them in, and that opens nothing: the master password does.
    Master,
}

/// How a vault is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// None is connected.
    Nothing,
    /// Something is asked, or opened.
    Working,
    /// The user is signing in on their company's page, in their browser.
    Browser,
    Needs(Step),
    Locked { hello: bool },
    /// `as_of`: when it was last brought, s since 1970. `sign_in`: the server wants the user to sign in again; what is here goes on opening.
    Open { as_of: u64, sign_in: bool },
}

/// How the last [`Ask::Write`] goes. It is there until something else is asked.
#[derive(Clone, Default, PartialEq, Eq)]
pub enum Wrote {
    #[default]
    Nothing,
    Saving,
    /// It is at the server, and in `held` as the server has it. The item, or the folder, that it is of: a new one is known by it.
    Saved(Option<Id>),
    /// Why it isn't there.
    Not(Fail),
}

/// A vault of the user's, as the page is told of it. Whoever holds the vaults hands over a new one at each change; what the page
/// wants of it goes back as an [`Ask`] with its `id`.
#[derive(Clone)]
pub struct Told {
    /// Of our own making: it says nothing of whose it is.
    pub id: u32,
    /// "Bitwarden", or the name of a file: which one it is among several.
    pub name: String,
    pub stage: Stage,
    /// It is signed in to through the user's company, and not with a password.
    pub company: bool,
    /// What was last asked didn't go. Gone with the next thing asked.
    pub fail: Option<Fail>,
    /// An [`Ask::Check`] just went well.
    pub checked: bool,
    pub wrote: Wrote,
    /// Whether Windows Hello opens it. None: this PC has no Hello.
    pub hello: Option<bool>,
    /// While it is open, and only then. (Let go of at once when told of another: locking waits for nobody.)
    pub held: Option<Arc<dyn Held + Send + Sync>>,
}

/// Why what was asked didn't go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fail {
    /// The password, the code or the key isn't that one.
    Wrong,
    /// Not even a server's name, or not an address.
    Address,
    Offline,
    /// Too many tries: it asks for a minute.
    Wait,
    /// The server says what this lumbak doesn't understand.
    Changed,
    /// The server wants the password to go through less than it did for this account, or with another salt, which could make it easier to break.
    /// **Nothing of it was sent.** To be asked whether the user changed that. With a yes, [`Ask::Weaker`]; else nothing.
    Weaker,
    /// An account with no master password yet.
    NoPassword,
    /// The same, and it will have none: a device the company trusts opens it...
    Devices,
    /// ...or a key that the company keeps.
    Connector,
    /// The server lets this account in only through its company ([`Ask::Company`]).
    Company,
    /// The company's page let somebody else in.
    Other,
    /// The company's page said no, or its server did to what the page gave.
    Denied,
    /// Too long went by.
    Late,
    /// Other programs have all the ports the browser may come back to.
    Ports,
    /// The user closed Windows Hello, or this PC has none. With [`Stage::Locked`] saying that there is no Hello any more, its key is gone or
    /// changed: the master password is asked for.
    Hello,
    /// What is on the disk doesn't open.
    Broken,
    /// That account has a vault here already.
    Here,
    /// Windows doesn't tell when it is locked, so nothing is opened.
    Unheard,
    // Of a [`Write`](write::Write), and of nothing else. None of these wrote anything, but for the one that says so.
    /// It was changed somewhere else since it was opened to be edited. What there is now is in `held`.
    Conflict,
    /// It can't be edited here ([`Fixed`]).
    Fixed,
    /// It can't be saved as it is: something is missing or too long, or the server said no (an organisation may forbid it).
    Refused,
    /// It isn't there any more.
    Gone,
    /// It was sent, nobody answered, and the vault couldn't be brought to see whether it is there. **It may be.** Asked again, that is looked at first.
    Unsure,
    /// The server wants the user to sign in again first.
    SignIn,
    /// The master password first ([`Ask::Check`]): the item wants it.
    Again,
}
