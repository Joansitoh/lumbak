//! The user's password managers, seen from lumbak: what there is of each, what is asked of it and how it is. It is all **only
//! read**: nothing here changes a vault, nor could.
//!
//! What is secret comes out one at a time, as a [`Secret`], when the user asks for it. Nothing here can be printed: neither the
//! secrets nor whose they are ([`Entry`] has no `Debug`, and must not get one).
pub mod argon;
pub mod bitwarden;
pub mod cbor;
pub mod ciphers;
pub mod door;
pub mod find;
pub mod item;
pub mod lock;
pub mod make;
pub mod totp;

use std::sync::Arc;

pub use crate::mail::{Secret, wipe};

/// [`wipe`], of text as Windows has it.
pub fn wipe_units(units: &mut [u16]) {
    units.fill(0);
    std::hint::black_box(units);
}

/// How long a password or a code that was copied stays in the clipboard, s.
pub const COPIED: u64 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Login,
    Card,
    Identity,
    Note,
    Key,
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
#[derive(Clone)]
pub struct Entry {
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
    pub favourite: bool,
    /// The user wants the master password asked again for this one.
    pub again: bool,
    /// Where it is kept: which of [`Held::places`].
    pub places: Vec<usize>,
}

/// Where entries are kept, as the user (or who runs an organisation) ordered them.
pub struct Place {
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
    Connect { server: Server, email: String, password: Secret },
    /// What the second step asked for.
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
    Lock,
    Sync,
    /// Nothing of it is left on this PC.
    Forget,
}

/// The second step of signing in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Authenticator,
    Mail,
    YubiKey,
    /// A PC the server doesn't know: it has mailed a code.
    NewDevice,
    /// One that needs a web page: the API key does in its place.
    NotHere,
}

/// How a vault is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// None is connected.
    Nothing,
    /// Something is asked, or opened.
    Working,
    Needs(Step),
    Locked { hello: bool },
    /// `as_of`: when it was last brought, s since 1970. `sign_in`: the server wants the user to sign in again; what is here goes on opening.
    Open { as_of: u64, sign_in: bool },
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
    /// What was last asked didn't go. Gone with the next thing asked.
    pub fail: Option<Fail>,
    /// An [`Ask::Check`] just went well.
    pub checked: bool,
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
    /// An account with no master password.
    NoPassword,
    /// The user closed Windows Hello, or this PC has none. With [`Stage::Locked`] saying that there is no Hello any more, its key is gone or
    /// changed: the master password is asked for.
    Hello,
    /// What is on the disk doesn't open.
    Broken,
    /// That account has a vault here already.
    Here,
    /// Windows doesn't tell when it is locked, so nothing is opened.
    Unheard,
}
