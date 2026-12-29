//! What is in a Bitwarden vault, from what the server sent of it ("sync", in JSON): the names, users and sites opened, for the
//! list and the search; and the rest **as it came, sealed**, each opened by itself when it is asked for.
//!
//! What doesn't open is there as [`Kind::Unread`]: one item that is wrong never takes the rest with it.
use super::bitwarden::Key;
use super::cbor::{self, Cbor};
use super::ciphers::{Ciphers, Raw};
use super::draft::Draft;
use super::write::{self, Sent, Write};
use super::{Entry, Fail, Field, Fixed, Held, Id, Kind, Place, Secret, Sort, wipe};
use crate::json::Json;
use std::collections::HashMap;
use std::sync::{PoisonError, RwLock};
use std::time::Duration;

/// What a server may send, at most.
const LONG: usize = 64 << 20;
const ITEMS: usize = 50_000;
const EXTRAS: usize = 500;
/// How many folders, and collections of all the organisations; and how many of these one item may be in.
const PLACES: usize = 5_000;
const WITHIN: usize = 50;

/// How the parts of what isn't a login are called in the format, how they are shown, and whether they are hidden.
pub(super) type Parts = &'static [(&'static str, &'static str, bool)];
pub(super) const CARD: Parts = &[("number", "Number", true), ("expMonth", "Expiry month", false), ("expYear", "Expiry year", false), ("code", "Security code", true), ("brand", "Brand", false)];
pub(super) const KEY: Parts = &[("privateKey", "Private key", true), ("publicKey", "Public key", false), ("keyFingerprint", "Fingerprint", false), ("fingerprint", "Fingerprint", false)];
pub(super) const IDENTITY: Parts = &[
    ("title", "Title", false), ("firstName", "First name", false), ("middleName", "Middle name", false), ("lastName", "Last name", false), ("company", "Company", false),
    ("email", "Email", false), ("phone", "Phone", false), ("address1", "Address", false), ("address2", "Address 2", false), ("address3", "Address 3", false), ("city", "City", false),
    ("state", "State", false), ("postalCode", "Postal code", false), ("country", "Country", false), ("ssn", "Social security number", true),
    ("passportNumber", "Passport number", true), ("licenseNumber", "Licence number", true),
];

/// A vault that is open.
pub struct Opened {
    with: &'static dyn Ciphers,
    /// The user's, and then each organisation's. None is left once it is [shut](Opened::shut).
    keys: RwLock<Vec<Key>>,
    entries: Vec<Entry>,
    places: Vec<Place>,
    kept: Vec<Kept>,
    /// The user's own items may have codes.
    codes: bool,
}

/// What an entry has besides what is in the list: all of it sealed.
#[derive(Default)]
struct Kept {
    /// Which of the keys opens it, or opens its own key if it has one.
    owner: usize,
    own: Option<String>,
    /// May the user see what is hidden? (An organisation can lend a login to be used and not seen.)
    seen: bool,
    /// May they have its codes?
    codes: bool,
    how: How,
}

#[derive(Default)]
enum How {
    #[default]
    Not,
    /// Each thing in a string of its own: the item as it came.
    Apart(String),
    /// All in one, with a key for it.
    Whole { key: String, envelope: String },
}

impl Kept {
    /// This, if `item` is the one it was read from and nothing of it is otherwise.
    // ponytail: only of the first format. The other isn't written from here, so it comes again only when it is brought.
    fn same(&self, item: Json, owner: usize, codes: bool) -> Option<Kept> {
        let How::Apart(was) = &self.how else { return None };
        let same = self.codes == codes && *was == write::once(item);
        same.then(|| Kept { owner, own: self.own.clone(), seen: self.seen, codes, how: How::Apart(was.clone()) })
    }
}

impl Opened {
    /// `sync`: what the server sent, whole. An error is of all of it: it isn't a sync at all.
    pub fn new(with: &'static dyn Ciphers, sync: &str, user: Key) -> Result<Opened, Fail> {
        Self::after(with, sync, user, None)
    }

    /// The same, with what was open of it a moment ago, with that same key: what comes letter by letter as it was isn't opened again.
    pub fn after(with: &'static dyn Ciphers, sync: &str, user: Key, had: Option<&Opened>) -> Result<Opened, Fail> {
        let sync = Json::of(sync).filter(|_| sync.len() <= LONG).ok_or(Fail::Broken)?;
        let (profile, items) = sync.get("profile").zip(sync.get("ciphers")).ok_or(Fail::Changed)?;
        let yes = |json: Json, name: &str| json.get(name).and_then(Json::flag) == Some(true);
        let premium = yes(profile, "premium") || yes(profile, "premiumFromOrganization");

        let private = private(profile).and_then(|w| user.private(with, &w).ok());
        let mut keys = vec![user];
        let mut opened = Opened { with, keys: RwLock::default(), entries: Vec::new(), places: Vec::new(), kept: Vec::new(), codes: premium };
        // Which of the places has that number of the server's. (One whose name doesn't open isn't there: what is in it is, all the same.)
        let mut known: HashMap<(Sort, String), usize> = HashMap::new();
        let mut place = |places: &mut Vec<Place>, sort, json: Json, name: Option<Secret>, of| {
            if let Some((id, name)) = json.get("id").and_then(Json::text).zip(name.filter(|name| !name.text().is_empty())) {
                let its = Id::of(&id);
                known.insert((sort, id), places.len());
                places.push(Place { id: its, sort, name: name.text().to_owned(), of });
            }
        };
        // Whose each organisation's items are, and whether it has codes; and which place it is.
        let mut theirs = Vec::new();
        for one in profile.get("organizations").into_iter().flat_map(Json::items).take(1000) {
            let key = one.get("key").and_then(Json::text).zip(private.as_ref()).and_then(|(sealed, private)| Key::shared(with, private, &sealed).ok());
            if let (Some(id), Some(key)) = (one.get("id").and_then(Json::text), key) {
                let at = opened.places.len();
                // (Its name isn't sealed.)
                place(&mut opened.places, Sort::Organisation, one, one.get("name").and_then(Json::text).map(Secret::new), None);
                theirs.push((id, keys.len(), yes(one, "useTotp"), (opened.places.len() > at).then_some(at)));
                keys.push(key);
            }
        }
        let list = |name: &str| sync.get(name).into_iter().flat_map(Json::items).take(PLACES);
        let named = |json: Json, key: &Key| key.text(with, &json.get("name")?.text()?).ok();
        for one in list("folders") {
            place(&mut opened.places, Sort::Folder, one, named(one, &keys[0]), None);
        }
        for one in list("collections") {
            let of = one.get("organizationId").and_then(Json::text).and_then(|id| theirs.iter().find(|(of, ..)| *of == id));
            if let Some((_, key, _, at)) = of {
                place(&mut opened.places, Sort::Collection, one, named(one, &keys[*key]), *at);
            }
        }
        let within = |item: Json| -> Vec<usize> {
            let one = |sort, id: Option<Json>| known.get(&(sort, id?.text()?)).copied();
            let shared = item.get("collectionIds").into_iter().flat_map(Json::items).take(WITHIN);
            let all = [one(Sort::Folder, item.get("folderId")), one(Sort::Organisation, item.get("organizationId"))];
            all.into_iter().flatten().chain(shared.filter_map(|id| one(Sort::Collection, Some(id)))).collect()
        };
        keys.iter().for_each(|key| key.stays(with));
        let before: HashMap<&Id, usize> = had.iter().flat_map(|had| had.entries.iter().enumerate()).filter_map(|(at, entry)| Some((entry.id.as_ref()?, at))).collect();
        for (item, trashed) in items.items().filter(|item| !trashed(*item)).map(|item| (item, false)).chain(items.items().filter(|item| trashed(*item)).map(|item| (item, true))).take(ITEMS) {
            let owner = match item.get("organizationId").filter(|id| !id.is_null()) {
                None => Some((0, premium)),
                Some(id) => id.text().and_then(|id| theirs.iter().find(|(of, ..)| *of == id)).map(|(_, at, codes, _)| (*at, premium || *codes)),
            };
            let id = item.get("id").and_then(Json::text).as_deref().and_then(Id::of);
            let mut entry = Entry::default();
            let same = had.zip(owner).zip(id.as_ref().and_then(|id| before.get(id)));
            let same = same.and_then(|((had, (owner, codes)), at)| Some((had.kept[*at].same(item, owner, codes)?, had.entries[*at].clone())));
            let kept = match same {
                Some((kept, was)) => {
                    entry = was;
                    Some(kept)
                }
                None => owner.and_then(|(owner, codes)| opened.item(item, &keys, owner, codes, &mut entry)),
            };
            if kept.is_none() {
                // (Its name stays if it did open: it says which one it is.)
                let name = std::mem::take(&mut entry.name);
                forget(&mut entry);
                entry = Entry { name, fixed: Some(Fixed::Kind), ..Entry::default() };
            }
            entry.id = id;
            // (With no number there is no saying which one to change.)
            entry.fixed = entry.fixed.or(entry.id.is_none().then_some(Fixed::Odd));
            entry.trashed = trashed;
            entry.files = item.get("attachments").map_or(0, |all| all.items().count());
            entry.favourite = yes(item, "favorite");
            entry.again = item.get("reprompt").and_then(Json::number).is_some_and(|n| n != 0.0);
            entry.places = within(item);
            opened.entries.push(entry);
            opened.kept.push(kept.unwrap_or_default());
        }
        opened.keys = RwLock::new(keys);
        Ok(opened)
    }

    /// Whether that is still the user's key, in what the server sends now. [`Fail::Wrong`]: they have another.
    pub fn fits(with: &dyn Ciphers, sync: &str, user: &Key) -> Result<(), Fail> {
        let private = Json::of(sync).and_then(|sync| private(sync.get("profile")?)).ok_or(Fail::Changed)?;
        user.private(with, &private).map(|_| ())
    }

    /// The user's key, to be sealed by something else or to read a newer sync. None: it is shut.
    pub fn key(&self) -> Option<Raw> {
        self.keys.read().unwrap_or_else(PoisonError::into_inner).first().map(Key::out)
    }

    /// Its keys are gone, whoever else has it: nothing more of it opens. (Its names go when the last one lets go of it.)
    pub fn shut(&self) {
        self.keys.write().unwrap_or_else(PoisonError::into_inner).clear();
    }

    fn item(&self, item: Json, keys: &[Key], owner: usize, codes: bool, entry: &mut Entry) -> Option<Kept> {
        let text = |json: Json, name: &str| json.get(name).filter(|v| !v.is_null()).map(|v| v.text().ok_or(()));
        let mut kept = Kept { owner, own: text(item, "key").transpose().ok()?, seen: item.get("viewPassword").and_then(Json::flag) != Some(false), codes, how: How::Not };
        let kind = kind(item.get("type")?.number()?);
        let own = self.own(keys, &kept);
        let whole = text(item, "data").and_then(Result::ok);
        let Some(whole) = whole.as_deref().and_then(Json::of).filter(|data| data.get("format_version").is_some()) else {
            // (One with no name comes in some other way, that isn't read here.)
            text(item, "name")?.ok()?;
            let key = own?;
            let open = |sealed: Secret| key.as_ref().text(self.with, sealed.text()).ok();
            let parts = parts(kind, Node::Json(item), kept.seen, &open, entry)?;
            told(entry, kind, codes, parts)?;
            entry.fixed = fixed(item, kind, key.as_ref());
            kept.how = How::Apart(write::once(item));
            return Some(kept);
        };
        if whole.get("format_version")?.number()? != 1.0 {
            return None;
        }
        let (key, envelope) = (whole.get("wrapped_cek")?.text()?, whole.get("envelope")?.text()?);
        let raw = own?.as_ref().item(self.with, &key, &envelope).ok()?;
        let parts = of_whole(kind, &raw, kept.seen, entry)?;
        told(entry, kind, codes, parts)?;
        entry.fixed = Some(if trashed(item) { Fixed::Trashed } else { Fixed::Newer });
        kept.how = How::Whole { key, envelope };
        Some(kept)
    }

    /// What opens what is in it.
    fn own<'a>(&self, keys: &'a [Key], kept: &Kept) -> Option<Own<'a>> {
        let owner = keys.get(kept.owner)?;
        match &kept.own {
            Some(own) => owner.key(self.with, own).ok().map(Own::Its),
            None => Some(Own::Owners(owner)),
        }
    }

    /// What there is to send for `write`; and for one that [looks](Write::looks) at the item first, out of `fresh`, as the server has just given it. None: there is
    /// nothing to send, it already is so. [`Fail::Conflict`]: it was changed elsewhere since the user opened it.
    pub fn sent(&self, write: &Write, fresh: &str, now: Duration) -> Result<Option<Sent>, Fail> {
        let keys = self.keys.read().unwrap_or_else(PoisonError::into_inner);
        let user = keys.first().ok_or(Fail::Broken)?;
        let fresh = || Json::of(fresh).ok_or(Fail::Changed);
        Ok(Some(match write {
            Write::Trash(_) | Write::Restore(_) | Write::DropFolder(_) => Sent::nothing(),
            Write::NewFolder(name) | Write::NameFolder(_, name) => Sent::folder(self.with, user, name)?,
            Write::Favourite { yes, .. } => Sent::partial(fresh()?, Some(*yes), None),
            Write::Move { to, .. } => Sent::partial(fresh()?, None, Some(to)),
            Write::Save(draft) => match draft.id() {
                None => Sent::item(self.with, user, Json::of(&write::blank(draft.kind())).ok_or(Fail::Broken)?, draft, now)?,
                Some(id) => {
                    let (fresh, kind) = (fresh()?, draft.kind());
                    let at = self.entries.iter().position(|entry| entry.id.as_ref() == Some(id)).ok_or(Fail::Gone)?;
                    let kept = &self.kept[at];
                    // (Its key as it is now: if it has another it was changed, but it may be with just this.)
                    let its = Kept { owner: kept.owner, own: fresh.get("key").and_then(Json::text), seen: true, codes: kept.codes, how: How::Not };
                    let key = self.own(&keys, &its).ok_or(Fail::Conflict)?;
                    let key = key.as_ref();
                    if !Json::of(draft.base()).is_some_and(|base| write::alike(base, fresh)) {
                        let now = Draft::read(kind, fresh, kept.codes, &|text| key.text(self.with, text).ok());
                        return if now.is_some_and(|now| now.same(draft)) && !trashed(fresh) { Ok(None) } else { Err(Fail::Conflict) };
                    }
                    if !draft.changed() {
                        return Ok(None);
                    }
                    if fixed(fresh, kind, key).is_some() {
                        return Err(Fail::Fixed);
                    }
                    Sent::item(self.with, key, fresh, draft, now)?
                }
            },
        }))
    }

    /// Whether `write` is done, by what this says, that was brought after it. `known`: the [numbers](Opened::ids) there were before, that a new one hasn't.
    pub fn there(&self, write: &Write, known: &[Id]) -> Option<Id> {
        let entry = |id: &Id| self.entries.iter().find(|entry| entry.id.as_ref() == Some(id));
        let folder = |id: &Id| self.places.iter().find(|place| place.sort == Sort::Folder && place.id.as_ref() == Some(id));
        let is = |draft: &Draft, at: usize| self.entries[at].kind == draft.kind() && self.draft(at).is_ok_and(|one| one.same(draft));
        let done = match write {
            Write::Save(draft) => {
                let at = (0..self.entries.len()).find(|at| self.entries[*at].id.as_ref().is_some_and(|id| draft.id().map_or(!known.contains(id), |its| its == id)) && is(draft, *at))?;
                return self.entries[at].id.clone();
            }
            Write::NewFolder(name) => {
                let new = |place: &&Place| place.sort == Sort::Folder && place.name == name.text() && place.id.as_ref().is_some_and(|id| !known.contains(id));
                return self.places.iter().find(new)?.id.clone();
            }
            Write::Favourite { id, yes } => entry(id).is_some_and(|entry| entry.favourite == *yes),
            Write::Move { id, to } => entry(id).is_some_and(|entry| entry.places.iter().map(|at| &self.places[*at]).find(|place| place.sort == Sort::Folder).and_then(|place| place.id.as_ref()) == to.as_ref()),
            Write::Trash(id) => entry(id).is_none_or(|entry| entry.trashed),
            Write::Restore(id) => entry(id).is_some_and(|entry| !entry.trashed),
            Write::NameFolder(id, name) => folder(id).is_some_and(|folder| folder.name == name.text()),
            Write::DropFolder(id) => folder(id).is_none(),
        };
        write.of().filter(|_| done).cloned()
    }

    /// Which items and folders there are.
    pub fn ids(&self) -> Vec<Id> {
        self.entries.iter().filter_map(|entry| entry.id.clone()).chain(self.places.iter().filter_map(|place| place.id.clone())).collect()
    }

    fn clear(&mut self) {
        self.shut();
        self.kept.clear();
        self.entries.iter_mut().for_each(forget);
        self.entries.clear();
        self.places.drain(..).for_each(|place| wipe(&mut place.name.into_bytes()));
    }
}

enum Own<'a> {
    Its(Key),
    Owners(&'a Key),
}

impl Own<'_> {
    fn as_ref(&self) -> &Key {
        match self {
            Own::Its(key) => key,
            Own::Owners(key) => key,
        }
    }
}

impl Drop for Opened {
    fn drop(&mut self) {
        self.clear();
    }
}

impl Held for Opened {
    fn entries(&self) -> &[Entry] {
        &self.entries
    }

    fn places(&self) -> &[Place] {
        &self.places
    }

    fn open(&self, entry: usize, field: Field) -> Option<Secret> {
        let (entry, kept) = (self.entries.get(entry)?, self.kept.get(entry)?);
        let there = match field {
            Field::User => return (!entry.user.is_empty()).then(|| Secret::new(entry.user.clone())),
            Field::Password => entry.password,
            Field::Code => entry.code,
            Field::Notes => entry.notes,
            Field::Extra(at) => at < entry.extras.len(),
        };
        let keys = self.keys.read().unwrap_or_else(PoisonError::into_inner);
        let key = self.own(&keys, kept).filter(|_| there)?;
        match &kept.how {
            How::Not => None,
            How::Apart(item) => {
                // (Its names aren't opened again: they are only gone past.)
                let all = parts(entry.kind, Node::Json(Json::of(item)?), kept.seen, &Some, &mut Entry::default())?;
                key.as_ref().text(self.with, all.iter().find(|(f, _)| *f == field)?.1.text()).ok()
            }
            How::Whole { key: sealed, envelope } => {
                let raw = key.as_ref().item(self.with, sealed, envelope).ok()?;
                // (Read as it was the first time, for its parts to be in the same order.)
                let mut again = Entry::default();
                let all = of_whole(entry.kind, &raw, kept.seen, &mut again);
                forget(&mut again);
                all?.into_iter().find(|(f, _)| *f == field).map(|(_, secret)| secret)
            }
        }
    }

    fn draft(&self, entry: usize) -> Result<Draft, Fixed> {
        let (entry, kept) = self.entries.get(entry).zip(self.kept.get(entry)).ok_or(Fixed::Kind)?;
        let How::Apart(item) = &kept.how else { return Err(entry.fixed.unwrap_or(Fixed::Kind)) };
        let keys = self.keys.read().unwrap_or_else(PoisonError::into_inner);
        let key = self.own(&keys, kept).ok_or(Fixed::Kind)?;
        match entry.fixed {
            Some(why) => Err(why),
            None => Json::of(item).and_then(|item| Draft::read(entry.kind, item, kept.codes, &|text| key.as_ref().text(self.with, text).ok())).ok_or(Fixed::Odd),
        }
    }

    fn blank(&self, kind: Kind) -> Option<Draft> {
        self.keys.read().unwrap_or_else(PoisonError::into_inner).first().filter(|key| key.seals())?;
        Draft::new(kind, self.codes)
    }
}

fn trashed(item: Json) -> bool {
    item.get("deletedDate").is_some_and(|at| !at.is_null())
}

/// Why that one can't be edited, of those that aren't sealed whole. `key`: what opens it.
fn fixed(item: Json, kind: Kind, key: &Key) -> Option<Fixed> {
    let flag = |name: &str| item.get(name).and_then(Json::flag);
    // (Of an organisation's it has to be said that it may; of the user's own, that it may not.)
    let own = item.get("organizationId").is_none_or(Json::is_null);
    match () {
        () if trashed(item) => Some(Fixed::Trashed),
        () if matches!(kind, Kind::Key | Kind::Unread) => Some(Fixed::Kind),
        () if !key.seals() => Some(Fixed::Newer),
        () if flag("viewPassword") == Some(false) || !flag("edit").unwrap_or(own) => Some(Fixed::Lent),
        () => write::odd(item, kind).then_some(Fixed::Odd),
    }
}

/// The user's private key as the server has it, sealed.
fn private(profile: Json) -> Option<String> {
    profile.at(&["accountKeys", "publicKeyEncryptionKeyPair", "wrappedPrivateKey"]).and_then(Json::text).or_else(|| profile.get("privateKey")?.text())
}

fn forget(entry: &mut Entry) {
    let texts = [&mut entry.name, &mut entry.user].into_iter().chain(&mut entry.sites).chain(entry.extras.iter_mut().map(|e| &mut e.0));
    texts.for_each(|text| wipe(&mut std::mem::take(text).into_bytes()));
    *entry = Entry::default();
}

fn kind(number: f64) -> Kind {
    match number as u32 {
        1 => Kind::Login,
        2 => Kind::Note,
        3 => Kind::Card,
        4 => Kind::Identity,
        5 => Kind::Key,
        _ => Kind::Unread,
    }
}

/// The entry says which of them it has; and what there is but may not be had isn't kept. None: of a kind that isn't read here.
fn told(entry: &mut Entry, kind: Kind, codes: bool, mut parts: Vec<(Field, Secret)>) -> Option<Vec<(Field, Secret)>> {
    if kind == Kind::Unread {
        return None;
    }
    parts.retain(|(field, _)| codes || *field != Field::Code);
    let has = |field| parts.iter().any(|(f, _)| *f == field);
    (entry.kind, entry.password, entry.code, entry.notes) = (kind, has(Field::Password), has(Field::Code), has(Field::Notes));
    Some(parts)
}

/// The two ways an item is written, read as one.
#[derive(Clone, Copy)]
enum Node<'a> {
    Json(Json<'a>),
    Cbor(&'a Cbor<'a>),
}

impl<'a> Node<'a> {
    /// (Of the new ones it isn't published whether their names go `likeThis` or `like_this`: both are the same here.)
    fn get(self, name: &str) -> Option<Node<'a>> {
        let like = |a: &str| a.bytes().filter(|b| *b != b'_').map(|b| b.to_ascii_lowercase()).eq(name.bytes().map(|b| b.to_ascii_lowercase()));
        match self {
            Node::Json(json) => json.get(name).filter(|v| !v.is_null()).map(Node::Json),
            Node::Cbor(Cbor::Map(all)) => all.iter().find(|(n, _)| matches!(n, Cbor::Text(n) if like(n))).map(|(_, v)| Node::Cbor(v)),
            Node::Cbor(_) => None,
        }
    }

    fn items(self) -> Vec<Node<'a>> {
        match self {
            Node::Json(json) => json.items().take(EXTRAS).map(Node::Json).collect(),
            Node::Cbor(Cbor::List(all)) => all.iter().take(EXTRAS).map(Node::Cbor).collect(),
            Node::Cbor(_) => Vec::new(),
        }
    }

    /// What it has by that name, unless it is empty.
    fn text(self, name: &str) -> Option<Secret> {
        match self.get(name)? {
            Node::Json(json) => json.text(),
            Node::Cbor(Cbor::Text(text)) => Some((*text).to_owned()),
            Node::Cbor(_) => None,
        }
        .filter(|text| !text.is_empty())
        .map(Secret::new)
    }

    fn number(self) -> Option<i64> {
        match self {
            Node::Json(json) => json.number().map(|n| n as i64),
            Node::Cbor(cbor) => cbor.int(),
        }
    }
}

/// The parts of an item that came whole, which is `raw`: the version of what is inside, and that.
fn of_whole(kind: Kind, raw: &Raw, seen: bool, entry: &mut Entry) -> Option<Vec<(Field, Secret)>> {
    // (What follows it is what filled it up.)
    let (read, _) = cbor::read(raw)?;
    let read = Node::Cbor(&read);
    if !matches!(read.get("version")?, Node::Cbor(Cbor::Text("1"))) {
        return None;
    }
    parts(kind, read.get("content")?, seen, &Some, entry)
}

/// Reads an item. What the list has of it goes to `entry`, through `open`; and the rest is given back just as it was.
fn parts(kind: Kind, item: Node, seen: bool, open: &dyn Fn(Secret) -> Option<Secret>, entry: &mut Entry) -> Option<Vec<(Field, Secret)>> {
    // None of it: well. There and not opening: the item is wrong.
    let show = |text: Option<Secret>, to: &mut String| match text.map(open) {
        None => true,
        Some(None) => false,
        Some(Some(text)) => {
            text.text().clone_into(to);
            true
        }
    };
    if !show(item.text("name"), &mut entry.name) {
        return None;
    }
    // (And one name that is always in it.)
    let (within, always, list): (&str, &str, Parts) = match kind {
        Kind::Login => ("login", "uris", &[]),
        Kind::Card => ("card", "number", CARD),
        Kind::Identity => ("identity", "firstName", IDENTITY),
        Kind::Key => ("sshKey", "privateKey", KEY),
        Kind::Note | Kind::Unread => ("secureNote", "", &[]),
    };
    let data = match item.get("typeData") {
        // (Under the name of its kind; or, for it isn't published, with nothing in between.)
        Some(data) => data.get(within).unwrap_or(data),
        None => item.get(within).unwrap_or(item),
    };
    // Written in a third way: better one that can't be read than one that seems to have no password.
    if matches!(item, Node::Cbor(_)) && !always.is_empty() && data.get(always).is_none() {
        return None;
    }
    let mut kept = Vec::new();
    let mut keep = |field, text: Option<Secret>| kept.extend(text.map(|text| (field, text)));
    keep(Field::Notes, item.text("notes"));
    if kind == Kind::Login {
        if seen {
            keep(Field::Password, data.text("password"));
            keep(Field::Code, data.text("totp"));
        }
        for site in data.get("uris").map(Node::items).unwrap_or_default() {
            let mut text = String::new();
            if !show(site.text("uri"), &mut text) {
                return None;
            }
            if !text.is_empty() {
                entry.sites.push(text);
            }
        }
        entry.passkey = data.get("fido2Credentials").is_some_and(|all| !all.items().is_empty());
    }
    let user = match kind {
        Kind::Card => "cardholderName",
        _ => "username",
    };
    if matches!(kind, Kind::Login | Kind::Card | Kind::Identity) && !show(data.text(user), &mut entry.user) {
        return None;
    }
    for (name, shown, hidden) in list {
        if let Some(text) = data.text(name).filter(|_| seen || !hidden) {
            keep(Field::Extra(entry.extras.len()), Some(text));
            entry.extras.push(((*shown).to_owned(), *hidden));
        }
    }
    for field in item.get("fields").map(Node::items).unwrap_or_default() {
        // Text, hidden, yes or no, and one that only points at another. (Of what isn't known, better hidden.)
        let hidden = match field.get("type").and_then(Node::number) {
            Some(0 | 2) => false,
            Some(3) => continue,
            _ => true,
        };
        if hidden && !seen {
            continue;
        }
        let mut name = String::new();
        if !show(field.text("name"), &mut name) {
            return None;
        }
        // (Empty, it is there all the same: it is the user's.)
        if let Some(value) = field.text("value") {
            keep(Field::Extra(entry.extras.len()), Some(value));
            entry.extras.push((name, hidden));
        }
    }
    Some(kept)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vault::ciphers::Hash;

    /// Who opens nothing: these are of what is around the ciphers. (With them, the tests are `lumbak_platform::cng`'s.)
    struct Nobody;

    impl Ciphers for Nobody {
        fn sha256(&self, _: &[u8]) -> Option<[u8; 32]> { None }
        fn hmac(&self, _: Hash, _: &[u8], _: &[u8]) -> Option<Raw> { None }
        fn pbkdf2(&self, _: &[u8], _: &[u8], _: u32) -> Option<Raw> { None }
        fn expand(&self, _: &[u8], _: &[u8]) -> Option<Raw> { None }
        fn cbc(&self, _: &[u8], _: &[u8], _: &[u8]) -> Option<Raw> { None }
        fn gcm(&self, _: &[u8], _: &[u8], _: &[u8], _: &[u8]) -> Option<Raw> { None }
        fn xaes(&self, _: &[u8], _: &[u8], _: &[u8], _: &[u8]) -> Option<Raw> { None }
        fn oaep(&self, _: Hash, _: &[u8], _: &[u8]) -> Option<Raw> { None }
    }

    fn opened(sync: &str) -> Result<Opened, Fail> {
        Opened::new(&Nobody, sync, Key::back(&[7; 64]).unwrap())
    }

    #[test]
    fn what_does_not_open_is_there_and_the_deleted_comes_last() {
        let sync = r#"{"profile":{"premium":true},"ciphers":[{"type":1,"name":"2.","deletedDate":"2026-01-01T00:00:00Z"},{"type":1,"name":"2.AA==|AA==|AA==","favorite":true},{},7]}"#;
        let opened = opened(sync).unwrap_or_else(|_| panic!("not read"));
        assert_eq!(opened.entries.iter().map(|e| e.kind).collect::<Vec<_>>(), [Kind::Unread; 4]);
        assert!(opened.entries.iter().map(|e| (e.trashed, e.favourite)).eq([(false, true), (false, false), (false, false), (true, false)]) && opened.entries.iter().all(|e| e.fixed.is_some()));
        assert!([Field::User, Field::Password, Field::Code, Field::Notes, Field::Extra(0)].iter().all(|f| opened.open(0, *f).is_none() && opened.open(9, *f).is_none()));
    }

    #[test]
    fn what_is_no_sync_is_an_error_of_its_kind() {
        let fail = |text: &str| opened(text).err();
        assert_eq!([fail(""), fail("{\"profile\":{}"), fail("{}"), fail("[]"), fail(r#"{"profile":{}}"#)], [Some(Fail::Broken), Some(Fail::Broken), Some(Fail::Changed), Some(Fail::Changed), Some(Fail::Changed)]);
    }

    #[test]
    fn there_is_a_most_of_what_is_read() {
        let many = format!(r#"{{"profile":{{}},"ciphers":[{}7]}}"#, "7,".repeat(ITEMS + 10));
        assert_eq!(opened(&many).map(|open| open.entries.len()).ok(), Some(ITEMS));
        let long = [r#"{"profile":{},"ciphers":[]}"#, &" ".repeat(LONG)].concat();
        assert!(opened(&long).is_err() && opened(long.trim_end()).is_ok());
        let string = |long| Key::back(&[7; 64]).unwrap().text(&Nobody, &format!("2.{}", "A".repeat(long))).err();
        assert_eq!([string(100), string(4 << 20)], [Some(Fail::Broken), Some(Fail::Changed)]);
    }

    #[test]
    fn once_locked_it_is_as_a_new_one() {
        let mut open = opened(r#"{"profile":{},"ciphers":[{"type":1}]}"#).unwrap_or_else(|_| panic!("not read"));
        open.entries[0] = Entry { name: "a made up name".into(), sites: vec!["https://example.com".into()], extras: vec![("PIN".into(), true)], ..Entry::default() };
        open.clear();
        assert!(open.key().is_none() && open.kept.is_empty() && open.entries.is_empty());
    }

    #[test]
    fn what_an_entry_said_is_wiped() {
        let mut entry = Entry { name: "a made up name".into(), user: "sam".into(), sites: vec!["https://example.com".into()], extras: vec![("PIN".into(), true)], ..Entry::default() };
        forget(&mut entry);
        assert!(entry.name.is_empty() && entry.user.is_empty() && entry.sites.is_empty() && entry.extras.is_empty() && entry.kind == Kind::Unread);
    }
}
