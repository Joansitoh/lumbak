//! What is sent to a vault's server to change it, and what its answers make of the copy on this PC.
//!
//! **The danger is losing what the user has.** The server takes an item whole and throws away what isn't in it. So an edit is made out of the item as the server has just
//! given it: only what the user changed is sealed anew, and everything else goes back letter by letter, known here or not. An item with something that couldn't go back
//! so isn't edited at all ([`odd`]). And what is to be sent is read again before it goes: it has to say what the user wrote.
//!
//! The names of things are those of the public description of the API; `docs/PASSWORDS.md` says which pages.
use crate::line_up::LineUp;
use super::bitwarden::Key;
use super::ciphers::Ciphers;
use super::draft::{CODE, Draft, NAME, NOTES, Own, PASSWORD, Site, Sort, inside};
use super::item::{CARD, IDENTITY};
use super::{Fail, Id, Kind, Secret};
use crate::json::Json;
use crate::lumbi::wire;
use crate::month;
use crate::store::quote;
use std::borrow::Cow;
use std::time::Duration;

/// How many addresses or fields an item may have to be edited: no more are read of it.
pub(super) const MOST: usize = 500;
/// How many old passwords an item remembers, in all the clients.
const REMEMBERED: usize = 5;

/// All that can be changed: one thing of one item or folder each time. **Nothing here deletes an item for good.**
pub enum Write {
    /// A new item, or an edited one: what [`Draft::id`] says.
    Save(Draft),
    Favourite { id: Id, yes: bool },
    /// To a folder, or out of all of them.
    Move { id: Id, to: Option<Id> },
    /// To the trash, where the server keeps it for 30 days.
    Trash(Id),
    /// Back from it.
    Restore(Id),
    NewFolder(Secret),
    NameFolder(Id, Secret),
    /// Only the folder goes: what was in it stays, in none.
    DropFolder(Id),
}

impl Write {
    /// Which item or folder it is of. None: a new one.
    pub fn of(&self) -> Option<&Id> {
        match self {
            Write::Save(draft) => draft.id(),
            Write::Favourite { id, .. } | Write::Move { id, .. } | Write::Trash(id) | Write::Restore(id) | Write::NameFolder(id, _) | Write::DropFolder(id) => Some(id),
            Write::NewFolder(_) => None,
        }
    }

    /// Whether the item has to be read at the server first: what is sent has what isn't being changed too.
    pub fn looks(&self) -> Option<&Id> {
        self.of().filter(|_| matches!(self, Write::Save(_) | Write::Favourite { .. } | Write::Move { .. }))
    }
}

/// The body of a request that changes something. **It can only be made here**, and all of the user's that is in it is sealed.
pub struct Sent(String);

impl Sent {
    pub(super) fn text(&self) -> &str {
        &self.0
    }

    /// For what is all said by its address.
    pub(super) fn nothing() -> Sent {
        Sent("{}".into())
    }

    pub(super) fn folder(with: &dyn Ciphers, user: &Key, name: &Secret) -> Result<Sent, Fail> {
        let sealed = user.seal(with, name.text())?;
        if name.text().trim().is_empty() || sealed.len() > 1_000 { Err(Fail::Refused) } else { Ok(Sent(object([("name", quote(&sealed))]))) }
    }

    /// For what is of the user and not of the item: the server has both in one request, so what isn't being changed is what the item has (`fresh`, just read).
    pub(super) fn partial(fresh: Json, favourite: Option<bool>, folder: Option<&Option<Id>>) -> Sent {
        let had = |name: &str, none: &str| fresh.get(name).map_or(none, Json::raw).to_owned();
        let folder = folder.map_or_else(|| had("folderId", "null"), number);
        Sent(object([("folderId", folder), ("favorite", favourite.map_or_else(|| had("favorite", "false"), |yes| yes.to_string()))]))
    }

    /// The whole item, new or edited. `fresh`: as the server has just given it; or what a new one starts from ([`blank`]).
    pub(super) fn item(with: &dyn Ciphers, key: &Key, fresh: Json, draft: &Draft, now: Duration) -> Result<Sent, Fail> {
        if draft.wrong().is_some() {
            return Err(Fail::Refused);
        }
        let (kind, was) = (draft.kind(), draft.was());
        let seal = |text: &str| if text.is_empty() { Ok("null".to_owned()) } else { Ok(quote(&key.seal(with, text)?)) };
        let inner = fresh.get(inside(kind)).ok_or(Fail::Fixed)?;
        let mut outer: Vec<(&str, String)> = Vec::new();
        let mut within: Vec<(&str, String)> = Vec::new();
        for line in draft.lines().iter().filter(|line| line.text.text() != was.text(line.part)) {
            (if [NAME, NOTES].contains(&line.part) { &mut outer } else { &mut within }).push((line.part, seal(line.text.text())?));
        }
        let mut old = forgotten(draft).into_iter().map(|text| seal(text.text())).collect::<Result<Vec<_>, _>>()?;
        if kind == Kind::Login {
            let sites: Vec<Json> = inner.get("uris").into_iter().flat_map(Json::items).collect();
            let all = draft.sites().map(|(_, site)| self::site(with, key, &sites, was, site)).collect::<Result<Vec<_>, _>>()?;
            if !all.iter().map(|one| &one[..]).eq(sites.iter().map(|one| one.raw())) {
                within.push(("uris", list(all)));
            }
            if !was.text(PASSWORD).is_empty() && draft.text(PASSWORD) != was.text(PASSWORD) {
                old.push(inner.get(PASSWORD).ok_or(Fail::Conflict)?.raw().to_owned());
                within.push(("passwordRevisionDate", quote(&stamp(now))));
            }
        }
        let fields: Vec<Json> = fresh.get("fields").into_iter().flat_map(Json::items).collect();
        let mut all = draft.fields().map(|one| field(&seal, &fields, was, one)).collect::<Result<Vec<_>, _>>()?;
        all.extend(was.fields.iter().enumerate().filter(|(at, one)| one.sort == Sort::Stays && !draft.fields.iter().any(|f| f.from == Some(*at))).filter_map(|(at, _)| Some(fields.get(at)?.raw().to_owned())));
        if !all.iter().map(|one| &one[..]).eq(fields.iter().map(|one| one.raw())) {
            outer.push(("fields", list(all)));
        }
        if !old.is_empty() {
            let new = old.into_iter().map(|sealed| object([("password", sealed), ("lastUsedDate", quote(&stamp(now)))]));
            let had = fresh.get("passwordHistory").into_iter().flat_map(Json::items).map(|one| one.raw().to_owned());
            outer.push(("passwordHistory", list(new.chain(had).take(REMEMBERED))));
        }
        if draft.favourite != was.favourite {
            outer.push(("favorite", draft.favourite.to_string()));
        }
        if draft.again != was.again {
            outer.push(("reprompt", u8::from(draft.again).to_string()));
        }
        if draft.folder != was.folder {
            outer.push(("folderId", number(&draft.folder)));
        }
        // (The first address is in there twice, and sent so the server would have it twice.)
        outer.push((inside(kind), changed(inner, &["uri"], within)));
        if draft.id().is_some() {
            // The server's own look at whether somebody was here first. Without it there is none, and nothing is written over what isn't known.
            let revision = fresh.get("revisionDate").filter(|at| at.text().is_some()).ok_or(Fail::Fixed)?;
            outer.push(("lastKnownRevisionDate", revision.raw().to_owned()));
        }
        let sent = changed(fresh, &ANSWERED, outer);
        let again = Json::of(&sent).and_then(|sent| Draft::read(kind, sent, draft.lines().iter().any(|line| line.part == CODE), &|text| key.text(with, text).ok()));
        if again.is_some_and(|again| again.same(draft)) { Ok(Sent(sent)) } else { Err(Fail::Broken) }
    }
}

/// What the server says of an item and isn't sent back: it isn't the item's, or nobody but the server may say it. (`data` is the whole item once more, as
/// it is stored: **sent back it wins over all the rest**, and the edit is lost.)
const ANSWERED: [&str; 16] = [
    "id", "object", "organizationUseTotp", "revisionDate", "creationDate", "deletedDate", "edit", "viewPassword", "permissions", "collectionIds", "sharedFolderIds", "attachments", "data", "partialData", "lastKnownRevisionDate",
    "attachments2",
];

/// What an item that isn't there yet starts from.
pub(super) fn blank(kind: Kind) -> String {
    let all = |parts: &[(&'static str, &str, bool)], user| object(std::iter::once(user).chain(parts.iter().map(|part| part.0)).map(|part| (part, "null".to_owned())));
    let (number, inner) = match kind {
        Kind::Card => ("3", all(CARD, "cardholderName")),
        Kind::Identity => ("4", all(IDENTITY, "username")),
        Kind::Login => ("1", r#"{"uris":null,"username":null,"password":null,"passwordRevisionDate":null,"totp":null}"#.into()),
        Kind::Note | Kind::Key | Kind::Unread => ("2", r#"{"type":0}"#.into()),
    };
    let null = || "null".to_owned();
    object([("type", number.to_owned()), ("organizationId", null()), ("folderId", null()), ("favorite", "false".into()), ("reprompt", "0".into()), ("key", null()), (NAME, null()), (NOTES, null()), ("fields", null()), ("passwordHistory", null()), (inside(kind), inner)])
}

/// The old values of the hidden fields that have another now or are gone. The clients keep them with the old passwords, by their names.
fn forgotten(draft: &Draft) -> Vec<Secret> {
    let hidden = |one: &&Own| one.sort == Sort::Hidden && !one.name.text().is_empty() && !one.value.text().is_empty();
    let is = |old: &Own| draft.fields.iter().filter(hidden).any(|new| (new.name.text(), new.value.text()) == (old.name.text(), old.value.text()));
    draft.was().fields.iter().filter(hidden).filter(|old| !is(old)).map(|old| Secret::new([old.name.text(), ": ", old.value.text()].concat())).collect()
}

fn site(with: &dyn Ciphers, key: &Key, had: &[Json], was: &Draft, site: &Site) -> Result<String, Fail> {
    let old = site.from.and_then(|at| Some((*had.get(at)?, was.sites.get(at)?)));
    let mut new = Vec::new();
    if old.is_none_or(|(_, old)| old.address.text() != site.address.text()) {
        // (With the hash of the address, sealed too: without it the clients take an address for one the server put there, and leave it out.)
        let sum = with.sha256(site.address.text().as_bytes()).ok_or(Fail::Broken)?;
        new.extend([("uri", quote(&key.seal(with, site.address.text())?)), ("uriChecksum", quote(&key.seal(with, &wire::base64(&sum))?))]);
    }
    if old.is_none_or(|(_, old)| old.how != site.how) {
        new.push(("match", site.how.number().map_or("null".into(), |n| n.to_string())));
    }
    Ok(onto(old.map(|(raw, _)| raw), new))
}

/// That one with what is new in it; letter by letter as it was if nothing is.
fn onto(old: Option<Json>, new: Vec<(&str, String)>) -> String {
    match old {
        None => object(new),
        Some(old) if new.is_empty() => old.raw().to_owned(),
        Some(old) => changed(old, &[], new),
    }
}

fn field(seal: &dyn Fn(&str) -> Result<String, Fail>, had: &[Json], was: &Draft, field: &Own) -> Result<String, Fail> {
    let old = field.from.and_then(|at| Some((*had.get(at)?, was.fields.get(at)?)));
    if let Some((raw, _)) = old.filter(|(_, old)| old.sort == Sort::Stays) {
        return Ok(raw.raw().to_owned());
    }
    let mut new = Vec::new();
    if old.is_none_or(|(_, old)| old.sort != field.sort) {
        new.push(("type", field.sort.number().to_owned()));
    }
    for (name, text, before) in [("name", &field.name, old.map(|(_, old)| &old.name)), ("value", &field.value, old.map(|(_, old)| &old.value))] {
        if before.is_none_or(|before| before.text() != text.text()) {
            new.push((name, seal(text.text())?));
        }
    }
    Ok(onto(old.map(|(raw, _)| raw), new))
}

// ---- What can go back as it came

/// Whether the item has something that would be lost if it were sent back: it isn't as the description says, or the server has more of it than it tells.
pub(super) fn odd(item: Json, kind: Kind) -> bool {
    fn there<'a>(json: Json<'a>, name: &str) -> Option<Json<'a>> {
        json.get(name).filter(|v| !v.is_null())
    }
    let Some(inner) = there(item, inside(kind)) else { return true };
    let is = |json: Option<Json>, open: char| json.is_none_or(|json| json.raw().starts_with(open));
    let sites = there(inner, "uris");
    let lists = [there(item, "fields"), there(item, "passwordHistory"), sites];
    // One that has only some of what it has. (The server lends such ones.)
    there(item, "partialData").is_some()
        || !is(Some(inner), '{')
        || lists.iter().any(|list| !is(*list, '[') || list.is_some_and(|list| list.items().count() > MOST || list.items().any(|one| !is(Some(one), '{') || twice(one))))
        || twice(item)
        || twice(inner)
        || (there(inner, "uri").is_some() && sites.is_none_or(|sites| sites.items().next().is_none()))
        || there(item, "data").is_some_and(|data| {
            let text = data.text();
            let Some(data) = text.as_deref().map_or(Some(data), Json::of) else { return true };
            !is(Some(data), '{') || data.entries().any(|(name, value)| !told(value, like(inner, &name).filter(|v| !v.is_null()).or_else(|| like(item, &name))))
        })
}

/// Whether what is stored is all in what is told of it. (A text with nothing in it is none: some clients write one.)
fn told(stored: Json, told_: Option<Json>) -> bool {
    if stored.is_null() || matches!(stored.raw(), "[]" | "{}" | "\"\"") {
        return true;
    }
    let Some(given) = told_.filter(|given| !given.is_null()) else { return false };
    match stored.raw().as_bytes()[0] {
        b'{' => stored.entries().all(|(name, value)| told(value, like(given, &name))),
        b'[' => {
            let mut given = given.items();
            stored.items().all(|one| told(one, given.next())) && given.next().is_none()
        }
        _ => true,
    }
}

fn like<'a>(json: Json<'a>, name: &str) -> Option<Json<'a>> {
    json.entries().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, value)| value)
}

/// Whether it has something twice.
fn twice(json: Json) -> bool {
    let mut names: Vec<String> = json.entries().map(|(name, _)| name.to_ascii_lowercase()).collect();
    let many = names.len();
    names.line_up();
    names.dedup();
    names.len() < many
}

/// Whether there is the same in both, of what an edit would send back or write over.
pub(super) fn alike(one: Json, two: Json) -> bool {
    let skip = |name: &str| name != "deletedDate" && ANSWERED.contains(&name);
    let has = |a: Json, b: Json| a.entries().filter(|(name, value)| !skip(name) && !value.is_null()).all(|(name, value)| b.get(&name).is_some_and(|b| b.raw() == value.raw()));
    has(one, two) && has(two, one)
}

// ---- The copy, with what was changed in it

/// `sync` once that is done, and which item or folder it was: with what the server answered, that is what counts, or with what is known to have happened where it
/// answers nothing. None: that is no answer to it.
pub fn done(sync: &str, write: &Write, answer: &str, now: Duration) -> Option<(String, Id)> {
    let (sync, id) = match write {
        Write::Save(_) | Write::Favourite { .. } | Write::Move { .. } => with_item(sync, answer, false)?,
        Write::Restore(id) => with_item(&with_trash(sync, id, None)?, answer, false)?,
        Write::NewFolder(_) | Write::NameFolder(..) => with_folder(sync, answer)?,
        Write::Trash(id) => (with_trash(sync, id, Some(now))?, id.clone()),
        Write::DropFolder(id) => (without_folder(sync, id)?, id.clone()),
    };
    write.of().is_none_or(|of| *of == id).then_some((sync, id))
}

/// `sync` with that item as the server has just given it.
pub fn seen(sync: &str, item: &str) -> Option<String> {
    with_item(sync, item, true).map(|(sync, _)| sync)
}

/// The item without the second time it is all in it: it is big, and it is what is kept of each.
pub(super) fn once(item: Json) -> String {
    changed::<&str>(item, &["data"], Vec::new())
}

/// `sync` with that item in place of the one it had, or besides the rest. What the answer doesn't say of it stays as it was, if it is the server's to say or the answer
/// is only a part (`whole`: nothing does).
/// None: that isn't an item, or that isn't a sync.
fn with_item(sync: &str, item: &str, whole: bool) -> Option<(String, Id)> {
    let item = Json::of(item)?;
    let id = Id::of(&item.get("id")?.text()?)?;
    // (Kept as it was, what the server let go of would look as if somebody had taken it away.)
    let all = item.get("name").is_some();
    let sync = each(sync, "ciphers", &id, |old| {
        let gone: Vec<String> = old.entries().map(|(name, _)| name).filter(|name| whole || all && !ANSWERED.contains(&&name[..])).collect();
        let gone: Vec<&str> = gone.iter().map(|name| &name[..]).collect();
        Some(changed(old, &gone, item.entries().map(|(name, value)| (name, value.raw().to_owned())).collect()))
    }, Some(item.raw()))?;
    Some((sync, id))
}

/// With the item in the trash since then, or out of it: the server says nothing of the first.
fn with_trash(sync: &str, id: &Id, since: Option<Duration>) -> Option<String> {
    let since = since.map_or("null".to_owned(), |at| quote(&stamp(at)));
    each(sync, "ciphers", id, |old| Some(changed(old, &[], vec![("deletedDate", since.clone())])), None)
}

/// With no such item. (It isn't at the server either: somebody else took it away.)
pub fn without(sync: &str, id: &Id) -> Option<String> {
    each(sync, "ciphers", id, |_| None, None)
}

fn with_folder(sync: &str, folder: &str) -> Option<(String, Id)> {
    let folder = Json::of(folder)?;
    let id = Id::of(&folder.get("id")?.text()?)?;
    folder.get("name")?.text()?;
    let sync = each(sync, "folders", &id, |_| Some(folder.raw().to_owned()), Some(folder.raw()))?;
    Some((sync, id))
}

/// With no such folder, and what was in it in none.
fn without_folder(sync: &str, id: &Id) -> Option<String> {
    let sync = each(sync, "folders", id, |_| None, None)?;
    remade(&sync, "ciphers", |item| match item.get("folderId").and_then(Json::text).is_some_and(|in_| in_.eq_ignore_ascii_case(id.text())) {
        true => Some(changed(item, &[], vec![("folderId", "null".to_owned())]).into()),
        false => Some(item.raw().into()),
    }, None)
}

/// With `does` done to the one with that number, or with `new` if there is none.
fn each(sync: &str, name: &str, id: &Id, does: impl Fn(Json) -> Option<String>, new: Option<&str>) -> Option<String> {
    let is = |one: Json| one.get("id").and_then(Json::text).is_some_and(|its| its.eq_ignore_ascii_case(id.text()));
    let there = Json::of(sync)?.get(name)?.items().any(is);
    remade(sync, name, |one| if is(one) { does(one).map(Cow::Owned) } else { Some(one.raw().into()) }, new.filter(|_| !there))
}

fn remade<'a>(sync: &'a str, name: &str, does: impl Fn(Json<'a>) -> Option<Cow<'a, str>>, new: Option<&'a str>) -> Option<String> {
    let sync = Json::of(sync)?;
    let list = sync.get(name).filter(|list| list.raw().starts_with('['))?;
    let all: Vec<Cow<str>> = list.items().filter_map(does).chain(new.map(Cow::Borrowed)).collect();
    // (It is a stretch of the same text: what is before it and after it isn't touched.)
    let from = list.raw().as_ptr() as usize - sync.raw().as_ptr() as usize;
    Some([&sync.raw()[..from], "[", &all.join(","), "]", &sync.raw()[from + list.raw().len()..]].concat())
}

// ---- Writing it

/// That object with those in place of what it had by their names, or besides it, and without `but`. The rest is as it was written.
fn changed<N: AsRef<str>>(json: Json, but: &[&str], mut new: Vec<(N, String)>) -> String {
    let mut all = Vec::new();
    for (name, value) in json.entries() {
        let at = new.iter().position(|(n, _)| n.as_ref() == name);
        match at.map(|at| new.remove(at).1) {
            Some(value) => all.push((name, value)),
            None if but.contains(&&name[..]) => {}
            None => all.push((name, value.raw().to_owned())),
        }
    }
    all.extend(new.into_iter().map(|(name, value)| (name.as_ref().to_owned(), value)));
    object(all)
}

fn object<N: AsRef<str>>(all: impl IntoIterator<Item = (N, String)>) -> String {
    let all: Vec<String> = all.into_iter().map(|(name, value)| [&quote(name.as_ref()), ":", &value[..]].concat()).collect();
    ["{", &all.join(","), "}"].concat()
}

fn list(all: impl IntoIterator<Item = String>) -> String {
    ["[", &all.into_iter().collect::<Vec<_>>().join(","), "]"].concat()
}

fn number(id: &Option<Id>) -> String {
    id.as_ref().map_or("null".into(), |id| quote(id.text()))
}

/// That moment, since 1970, as the server writes it.
fn stamp(at: Duration) -> String {
    let (s, day) = (at.as_secs(), month::date((at.as_secs() / 86_400) as i64));
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z", day.year, day.month, day.day, s / 3600 % 24, s / 60 % 60, s % 60, at.subsec_millis())
}
