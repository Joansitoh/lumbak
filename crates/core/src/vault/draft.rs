//! What the user is editing: an item opened to be changed, or a new one. The page fills it and asks for it to be saved
//! ([`Write::Save`](super::write::Write::Save)); what is made of it for the server is [`write`](super::write)'s.
//!
//! It is all in clear, and wiped when it is dropped. What an item has that isn't here (a passkey, its files, whatever comes in other versions)
//! isn't lost: it is in the item as the server gave it, that goes with this.
use super::item::{CARD, IDENTITY};
use super::write::MOST;
use super::{Id, Kind, Secret};
use crate::json::Json;

pub const NAME: &str = "name";
pub const NOTES: &str = "notes";
pub const USER: &str = "username";
pub const PASSWORD: &str = "password";
/// The key its codes are made with, as [`totp`](super::totp) reads it. **There is no such line** in an account that may not have codes.
pub const CODE: &str = "totp";

/// One of the things with a place of their own: its name, a card's number...
pub struct Line {
    /// How the format calls it, and which one it is: [`NAME`], [`PASSWORD`]...
    pub part: &'static str,
    /// What the user is told that it is, in English.
    pub shown: &'static str,
    pub hidden: bool,
    pub text: Secret,
}

/// When an address is taken for the same page as another, as the format counts it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Match {
    /// As the user has it for all.
    #[default]
    Usual,
    Domain,
    Host,
    Start,
    Exact,
    Pattern,
    Never,
    /// One that isn't known here: it stays as it is while nobody chooses another.
    Other(i64),
}

impl Match {
    pub const ALL: [Match; 7] = [Match::Usual, Match::Domain, Match::Host, Match::Start, Match::Exact, Match::Pattern, Match::Never];

    fn of(number: Option<i64>) -> Match {
        number.map_or(Match::Usual, |n| usize::try_from(n).ok().and_then(|n| Match::ALL[1..].get(n)).copied().unwrap_or(Match::Other(n)))
    }

    pub(super) fn number(self) -> Option<i64> {
        match self {
            Match::Usual => None,
            Match::Other(n) => Some(n),
            _ => Match::ALL[1..].iter().position(|one| *one == self).map(|n| n as i64),
        }
    }
}

pub struct Site {
    pub address: Secret,
    pub how: Match,
    /// Which of those it had this one is. (So that what isn't shown of it stays with it.)
    pub(super) from: Option<usize>,
}

impl Site {
    pub fn new(address: Secret) -> Site {
        Site { address, how: Match::Usual, from: None }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Text,
    Hidden,
    /// Its value is "true" or "false".
    Flag,
    /// One that points at another part, or of a sort that isn't known: it is shown, **isn't edited**, and stays even if it is taken out of the list.
    Stays,
}

impl Sort {
    fn of(number: Option<i64>) -> Sort {
        match number {
            Some(0) => Sort::Text,
            Some(1) => Sort::Hidden,
            Some(2) => Sort::Flag,
            _ => Sort::Stays,
        }
    }

    pub(super) fn number(self) -> &'static str {
        match self {
            Sort::Hidden => "1",
            Sort::Flag => "2",
            Sort::Text | Sort::Stays => "0",
        }
    }
}

/// A field of the user's own.
pub struct Own {
    pub name: Secret,
    pub value: Secret,
    pub sort: Sort,
    pub(super) from: Option<usize>,
}

impl Own {
    pub fn new(sort: Sort) -> Own {
        Own { name: none(), value: Secret::new(if sort == Sort::Flag { "false" } else { "" }.into()), sort, from: None }
    }
}

/// What doesn't let it be saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrong {
    NoName,
    /// That one is too long for the server. (Which one of its list.)
    Line(usize),
    Site(usize),
    Field(usize),
    /// More addresses, or more fields, than are read back.
    TooMany,
}

/// Something that was changed here and there, each its own way ([`Draft::onto`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clash {
    Line(&'static str),
    Sites,
    Fields,
}

/// The longest that part may be, for the server, once it is sealed; and so more than can be written of it. (Of a field of the user's own: its name, and what it says.)
pub fn most(part: &str) -> usize {
    match part {
        NOTES => 10_000,
        PASSWORD => VALUE,
        _ => SHORT,
    }
}
pub const SHORT: usize = 1_000;
pub const VALUE: usize = 5_000;
pub const ADDRESS: usize = 10_000;

/// (With no `Debug` and no `Clone`: see [`Draft::copy`].)
pub struct Draft {
    kind: Kind,
    /// Which one it is. None: a new one.
    id: Option<Id>,
    lines: Vec<Line>,
    /// Of a login. Those left empty aren't saved.
    pub sites: Vec<Site>,
    /// Those with neither name nor value aren't saved.
    pub fields: Vec<Own>,
    pub favourite: bool,
    /// The master password is asked for before it is shown.
    pub again: bool,
    pub folder: Option<Id>,
    /// As it was when it was opened.
    was: Option<Box<Draft>>,
    /// The item as the server gave it then, sealed.
    base: String,
}

fn none() -> Secret {
    Secret::new(String::new())
}

impl Draft {
    /// A new one. None: of these, none is made here.
    pub fn new(kind: Kind, codes: bool) -> Option<Draft> {
        let lines = parts(kind, codes)?.into_iter().map(|(part, shown, hidden)| Line { part, shown, hidden, text: none() }).collect();
        Some(Draft { kind, id: None, lines, sites: Vec::new(), fields: Vec::new(), favourite: false, again: false, folder: None, was: None, base: String::new() }.begun(None, String::new()))
    }

    /// The item that is `item`. None: something in it doesn't open, or isn't how it should be.
    pub(super) fn read(kind: Kind, item: Json, codes: bool, open: &dyn Fn(&str) -> Option<Secret>) -> Option<Draft> {
        let within = item.get(inside(kind)).filter(|v| !v.is_null());
        // None: it is there and doesn't open.
        let text = |json: Option<Json>| match json.filter(|v| !v.is_null()) {
            None => Some(none()),
            Some(json) => json.text().and_then(|text| if text.is_empty() { Some(none()) } else { open(&text) }),
        };
        let number = |json: Json, name: &str| json.get(name).and_then(Json::number).map(|n| n as i64);
        let list = |json: Option<Json<'_>>| -> Vec<String> { json.into_iter().flat_map(Json::items).map(|one| one.raw().to_owned()).collect() };
        let mut draft = Draft::new(kind, codes)?;
        for line in &mut draft.lines {
            line.text = text(if [NAME, NOTES].contains(&line.part) { item.get(line.part) } else { within.and_then(|within| within.get(line.part)) })?;
        }
        if kind == Kind::Login {
            for (at, one) in list(within.and_then(|within| within.get("uris"))).iter().enumerate() {
                let one = Json::of(one)?;
                draft.sites.push(Site { address: text(one.get("uri"))?, how: Match::of(number(one, "match")), from: Some(at) });
            }
        }
        for (at, one) in list(item.get("fields")).iter().enumerate() {
            let one = Json::of(one)?;
            draft.fields.push(Own { name: text(one.get("name"))?, value: text(one.get("value"))?, sort: Sort::of(number(one, "type")), from: Some(at) });
        }
        draft.favourite = item.get("favorite").and_then(Json::flag) == Some(true);
        draft.again = number(item, "reprompt").is_some_and(|n| n != 0);
        draft.folder = item.get("folderId").and_then(Json::text).as_deref().and_then(Id::of);
        let id = item.get("id").and_then(Json::text).as_deref().and_then(Id::of);
        Some(draft.begun(id, item.raw().to_owned()))
    }

    /// This is how the one with that number is: what is changed from here on is what there is to save. (For who makes a vault up.)
    pub fn begun(mut self, id: Option<Id>, base: String) -> Draft {
        self.was = None;
        self.was = Some(Box::new(Draft { id: id.clone(), ..self.copy() }));
        (self.id, self.base) = (id, base);
        self
    }

    /// Another just like it, to be handed over while this one stays with the user.
    pub fn copy(&self) -> Draft {
        let again = |text: &Secret| Secret::new(text.text().to_owned());
        Draft {
            kind: self.kind,
            id: self.id.clone(),
            lines: self.lines.iter().map(|l| Line { text: again(&l.text), ..*l }).collect(),
            sites: self.sites.iter().map(|s| Site { address: again(&s.address), ..*s }).collect(),
            fields: self.fields.iter().map(|f| Own { name: again(&f.name), value: again(&f.value), ..*f }).collect(),
            folder: self.folder.clone(),
            was: self.was.as_ref().map(|was| Box::new(was.copy())),
            base: self.base.clone(),
            ..*self
        }
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    pub fn id(&self) -> Option<&Id> {
        self.id.as_ref()
    }

    pub(super) fn base(&self) -> &str {
        &self.base
    }

    /// As it was when it was opened.
    pub fn was(&self) -> &Draft {
        self.was.as_deref().unwrap_or(self)
    }

    /// The things with a place of their own, in the order they are shown in: the name first and the notes last.
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    /// Empty too if there is no such line.
    pub fn text(&self, part: &str) -> &str {
        self.lines.iter().find(|line| line.part == part).map_or("", |line| line.text.text())
    }

    /// (What was there is wiped.) False: there is no such line.
    pub fn set(&mut self, part: &str, text: Secret) -> bool {
        self.lines.iter_mut().find(|line| line.part == part).map(|line| line.text = text).is_some()
    }

    /// The first thing that doesn't let it be saved.
    pub fn wrong(&self) -> Option<Wrong> {
        let long = |text: &Secret, most: usize| sealed(text.text().len()) > most;
        if self.text(NAME).trim().is_empty() {
            return Some(Wrong::NoName);
        }
        let line = |line: &Line| long(&line.text, most(line.part));
        let line = self.lines.iter().position(line).map(Wrong::Line);
        let site = || self.sites.iter().position(|site| long(&site.address, ADDRESS)).map(Wrong::Site);
        let field = || self.fields.iter().position(|field| long(&field.name, SHORT) || long(&field.value, VALUE)).map(Wrong::Field);
        line.or_else(site).or_else(field).or((self.sites.len().max(self.fields.len()) > MOST).then_some(Wrong::TooMany))
    }

    /// Whether there is anything to save.
    pub fn changed(&self) -> bool {
        !self.same(self.was())
    }

    /// Whether both say the same, whichever items they are of.
    pub fn same(&self, other: &Draft) -> bool {
        let lines = |one: &Draft, two: &Draft| one.lines.iter().all(|line| two.text(line.part) == line.text.text());
        let places = (self.kind, self.favourite, self.again, &self.folder) == (other.kind, other.favourite, other.again, &other.folder);
        places && self.same_sites(other) && self.same_fields(other) && lines(self, other) && lines(other, self)
    }

    fn same_sites(&self, other: &Draft) -> bool {
        self.sites().map(|(_, s)| (s.address.text(), s.how)).eq(other.sites().map(|(_, s)| (s.address.text(), s.how)))
    }

    /// (Those that stay are the item's, and they are looked at there.)
    fn same_fields(&self, other: &Draft) -> bool {
        fn fields(of: &Draft) -> impl Iterator<Item = (&str, &str, Sort)> {
            of.fields().filter(|f| f.sort != Sort::Stays).map(|f| (f.name.text(), f.value.text(), f.sort))
        }
        fields(self).eq(fields(other))
    }

    /// What the user changed in this, done to `fresh`, the same item as somebody else has left it meanwhile; and what both changed, each its own way: of that, this one's
    /// is in it, and the other's is what it [was](Draft::was). (For the user to look at and save: nobody else does it.)
    pub fn onto(&self, mut fresh: Draft) -> (Draft, Vec<Clash>) {
        let (was, mut clashes, again) = (self.was(), Vec::new(), |text: &Secret| Secret::new(text.text().to_owned()));
        for line in self.lines.iter().filter(|line| line.text.text() != was.text(line.part)) {
            let theirs = fresh.text(line.part);
            if theirs != was.text(line.part) && theirs != line.text.text() {
                clashes.push(Clash::Line(line.part));
            }
            fresh.set(line.part, again(&line.text));
        }
        // (Each goes on with what isn't shown of it, if it is still there.)
        if !self.same_sites(was) && !self.same_sites(&fresh) {
            clashes.extend((!was.same_sites(&fresh)).then_some(Clash::Sites));
            let mut left: Vec<usize> = (0..fresh.sites.len()).collect();
            let sites = self.sites.iter().map(|site| {
                let had = site.from.and_then(|at| was.sites.get(at)).and_then(|had| left.iter().position(|at| fresh.sites[*at].address.text() == had.address.text()));
                Site { address: again(&site.address), from: had.map(|n| left.remove(n)), ..*site }
            }).collect();
            fresh.sites = sites;
        }
        if !self.same_fields(was) && !self.same_fields(&fresh) {
            clashes.extend((!was.same_fields(&fresh)).then_some(Clash::Fields));
            let mut left: Vec<usize> = (0..fresh.fields.len()).collect();
            let is = |at: usize, had: &Own| fresh.fields[at].sort == had.sort && fresh.fields[at].name.text() == had.name.text();
            let fields = self.fields.iter().map(|field| {
                let had = field.from.and_then(|at| was.fields.get(at)).and_then(|had| left.iter().position(|at| is(*at, had)));
                Own { name: again(&field.name), value: again(&field.value), from: had.map(|n| left.remove(n)), ..*field }
            }).filter(|field| field.sort != Sort::Stays || field.from.is_some()).collect();
            fresh.fields = fields;
        }
        if self.favourite != was.favourite {
            fresh.favourite = self.favourite;
        }
        if self.again != was.again {
            fresh.again = self.again;
        }
        if self.folder != was.folder {
            fresh.folder = self.folder.clone();
        }
        (fresh, clashes)
    }

    /// The same as a new one, of an item that is there no more. (What wasn't shown of it is gone with it.)
    pub fn anew(&self) -> Draft {
        let mut new = self.copy();
        (new.id, new.base) = (None, String::new());
        new.was = Draft::new(self.kind, self.lines.iter().any(|line| line.part == CODE)).map(Box::new);
        new.fields.retain(|field| field.sort != Sort::Stays);
        new.fields.iter_mut().for_each(|field| field.from = None);
        new.sites.iter_mut().for_each(|site| site.from = None);
        new
    }

    /// The addresses that are saved: not those left empty.
    pub(super) fn sites(&self) -> impl Iterator<Item = (usize, &Site)> {
        self.sites.iter().enumerate().filter(|(_, site)| !site.address.text().trim().is_empty())
    }

    pub(super) fn fields(&self) -> impl Iterator<Item = &Own> {
        self.fields.iter().filter(|f| f.from.is_some() || !f.name.text().is_empty() || !(f.value.text().is_empty() || f.sort == Sort::Flag && f.value.text() == "false"))
    }
}

/// How long the text of so many bytes is once it is sealed: that is what the server counts.
fn sealed(long: usize) -> usize {
    let base64 = |bytes: usize| bytes.div_ceil(3) * 4;
    if long == 0 { 0 } else { 2 + base64(16) + 1 + base64((long / 16 + 1) * 16) + 1 + base64(32) }
}

/// What holds what is of its kind.
pub(super) fn inside(kind: Kind) -> &'static str {
    match kind {
        Kind::Login => "login",
        Kind::Card => "card",
        Kind::Identity => "identity",
        Kind::Note | Kind::Key | Kind::Unread => "secureNote",
    }
}

fn parts(kind: Kind, codes: bool) -> Option<Vec<(&'static str, &'static str, bool)>> {
    let its: Vec<_> = match kind {
        Kind::Login => [(USER, "User", false), (PASSWORD, "Password", true), (CODE, "Code key", true)].into_iter().filter(|(part, ..)| codes || *part != CODE).collect(),
        Kind::Card => [("cardholderName", "Cardholder", false)].iter().chain(CARD).copied().collect(),
        Kind::Identity => IDENTITY[..4].iter().chain(&[(USER, "User", false)]).chain(&IDENTITY[4..]).copied().collect(),
        Kind::Note => Vec::new(),
        Kind::Key | Kind::Unread => return None,
    };
    Some([(NAME, "Name", false)].into_iter().chain(its).chain([(NOTES, "Notes", false)]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(text: &str) -> Secret {
        Secret::new(text.into())
    }

    fn login() -> Draft {
        let item = r#"{"id":"11111111-2222-4333-8444-555555555555","name":"n","login":{"username":"u","password":null,"uris":[{"uri":"a","match":3},{"uri":"b","match":9}]},"fields":[{"type":3,"name":"l","value":null,"linkedId":100},{"type":1,"name":"PIN","value":"1"}]}"#;
        Draft::read(Kind::Login, Json::of(item).unwrap(), true, &|text| Some(Secret::new(text.to_owned()))).unwrap_or_else(|| panic!("not read"))
    }

    #[test]
    fn it_is_what_the_item_says() {
        let draft = login();
        assert!(draft.text(NAME) == "n" && draft.text(USER) == "u" && draft.text(PASSWORD).is_empty() && draft.id().is_some());
        assert!(draft.sites.iter().map(|s| s.how).eq([Match::Exact, Match::Other(9)]) && draft.fields.iter().map(|f| f.sort).eq([Sort::Stays, Sort::Hidden]));
        assert!(Match::ALL.iter().all(|how| Match::of(how.number()) == *how) && Match::Other(9).number() == Some(9));
    }

    #[test]
    fn only_what_the_user_changes_is_a_change() {
        let mut draft = login();
        assert!(!draft.changed());
        draft.sites.push(Site::new(secret(" ")));
        draft.fields.push(Own::new(Sort::Flag));
        assert!(!draft.changed() && !draft.copy().changed());
        assert!(draft.set(PASSWORD, secret("x")) && draft.changed() && draft.set(PASSWORD, secret("")) && !draft.changed() && !draft.set("ssn", secret("x")));
        draft.sites.swap(0, 1);
        assert!(draft.changed());
    }

    #[test]
    fn it_says_what_is_wrong_with_it() {
        let mut draft = Draft::new(Kind::Login, false).unwrap_or_else(|| panic!());
        assert_eq!((draft.wrong(), draft.lines().len()), (Some(Wrong::NoName), 4));
        draft.set(NAME, secret("a"));
        assert_eq!(draft.wrong(), None);
        // (The server counts the letters of what is sealed: 687 bytes are all that fit in its 1,000.)
        assert!(sealed(687) <= 1_000 && sealed(688) > 1_000 && sealed(1) == 2 + 24 + 1 + 24 + 1 + 44);
        draft.set(USER, secret(&"a".repeat(700)));
        assert_eq!(draft.wrong(), Some(Wrong::Line(1)));
        draft.set(USER, secret(""));
        draft.fields = (0..=MOST).map(|_| Own::new(Sort::Text)).collect();
        assert_eq!(draft.wrong(), Some(Wrong::TooMany));
        assert!(Draft::new(Kind::Key, true).is_none());
    }

    /// Changed here and there: each keeps what the other didn't touch, and what both did is told.
    #[test]
    fn what_was_changed_in_two_places_is_put_together() {
        let (mut mine, mut theirs) = (login(), login());
        mine.set(USER, secret("me"));
        mine.set(NAME, secret("mine"));
        mine.sites[0].address = secret("a2");
        mine.fields[1].value = secret("2");
        mine.favourite = true;
        theirs.set(NAME, secret("theirs"));
        theirs.set(NOTES, secret("a note"));
        theirs.sites.remove(0);
        theirs.again = true;
        let theirs = theirs.begun(None, "fresh".into());
        let (now, clashes) = mine.onto(theirs.copy());
        assert_eq!(clashes, [Clash::Line(NAME), Clash::Sites]);
        assert!(now.text(NAME) == "mine" && now.was().text(NAME) == "theirs" && now.text(USER) == "me" && now.text(NOTES) == "a note" && now.base() == "fresh");
        assert!(now.favourite && now.again && now.fields[1].value.text() == "2" && now.fields[1].from == Some(1));
        // (The one that was taken away there is a new one now.)
        assert!(now.sites.iter().map(|s| (s.address.text(), s.from)).eq([("a2", None), ("b", Some(0))]));
        // What nobody else touched isn't a clash, nor what both left the same.
        let (now, clashes) = mine.onto(login());
        assert!(clashes.is_empty() && now.same(&mine) && now.sites[0].from == Some(0));
        let mut same = login();
        same.set(NAME, secret("mine"));
        assert!(mine.onto(same.begun(None, String::new())).1.is_empty());
    }

    #[test]
    fn what_is_there_no_more_is_a_new_one() {
        let new = login().anew();
        assert!(new.id().is_none() && new.changed() && new.text(USER) == "u" && new.sites[1].how == Match::Other(9) && new.fields.len() == 1 && new.fields[0].from.is_none());
    }

    #[test]
    fn a_copy_stands_by_itself() {
        let mut draft = login();
        draft.fields[1].value = secret("2");
        let copy = draft.copy();
        drop(draft);
        assert!(copy.changed() && copy.fields[1].value.text() == "2" && copy.was().fields[1].value.text() == "1");
    }
}
