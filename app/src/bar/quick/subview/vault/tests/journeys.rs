//! Whole ways through the page, with those who really hold the vaults and a server that does as the real one is said to: what is pressed and typed at one end, and at
//! the other what that server has, looked at whole. Whatever nobody touched has to be there as it was, letter by letter.
use super::*;
use crate::bar::quick::subview::vault::edit::Put;
use crate::bar::quick::subview::vault::order::Noted;
use crate::feeds::vaults::tests::writes::whole::{CARD, LOGIN, Net, PAPER, PERSON};
use crate::feeds::vaults::tests::{Played, WHO};
use lumbak_core::vault::draft::{CODE, Clash, NAME, NOTES, PASSWORD as PASS, Sort as Is, USER};
use std::rc::Rc;

const SAVE: &str = "\u{13}";

struct Way {
    p: Trial,
    there: Rc<RefCell<Played>>,
}

impl std::ops::Deref for Way {
    type Target = Trial;
    fn deref(&self) -> &Trial { &self.p }
}
impl std::ops::DerefMut for Way {
    fn deref_mut(&mut self) -> &mut Trial { &mut self.p }
}

impl Way {
    fn new(name: &str, many: usize) -> Result<Way> {
        let there = Rc::new(RefCell::new(Played::full(name, many)));
        let mut p = Trial::new(Look::Islands, Edge::Bottom, TALL, Box::new(Shared(there.clone())), "")?;
        // (Of Hello nothing is wanted here.)
        if p.has(Act::UseHello(1, false)) {
            p.does(Act::UseHello(1, false))?;
        }
        Ok(Way { p, there })
    }

    fn items(&self) -> Vec<String> { self.there.borrow().items() }

    fn differs(&self, was: &[String]) -> Vec<String> { self.there.borrow().differs(was) }

    fn wrote(&self) -> Vec<String> { self.there.borrow().wrote() }

    fn net(&self, is: Net) { self.there.borrow().net(is) }

    fn puts(&mut self, part: &str, text: &str) -> Result<()> {
        let slot = self.desk().edit.as_ref().and_then(|edit| edit.part(part)).unwrap_or_else(|| panic!("no {part}"));
        self.fills(slot, text)
    }

    fn fills(&mut self, slot: Slot, text: &str) -> Result<()> {
        self.does(Act::Slot(slot))?;
        self.types("\u{1}\u{8}")?;
        self.types(text)
    }

    fn says(&mut self, part: &str) -> String { self.desk().edit.as_ref().unwrap().draft.text(part).to_owned() }

    fn begins(&mut self, name: &str) -> Result<()> {
        self.opens(name)?;
        self.does(Act::Edit)?;
        assert!(self.desk().edits(), "{name}");
        Ok(())
    }

    fn saves(&mut self) -> Result<()> {
        self.types(SAVE)?;
        self.comes()
    }

    fn fail(&mut self) -> Option<Fail> { self.desk().edit.as_ref().and_then(|edit| edit.fail) }

    /// Saved, seen, and the same everywhere.
    fn went(&mut self) {
        let fail = self.fail();
        assert!(self.page() == Page::Item && self.desk().edit.is_none() && self.desk().notice.as_ref().is_some_and(|notice| notice.what == Noted::Saved), "{fail:?}");
        self.there.borrow_mut().agrees();
    }
}

#[test]
fn every_kind_of_field_is_changed_and_nothing_else() -> Result<()> {
    let mut way = Way::new("page-fields", 0)?;
    let was = way.items();
    way.begins("Made-up")?;
    way.fills(Slot::Part(0), "Another lighthouse")?;
    way.puts(USER, "samantha")?;
    way.puts(PASS, "typed & ñ")?;
    way.puts(CODE, "otpauth://totp/x?secret=JBSWY3DPEHPK3PXP&digits=8")?;
    way.puts(NOTES, "one")?;
    way.key(ENTER)?;
    way.types("two")?;
    let (sites, owns) = (way.desk().edit.as_ref().unwrap().sites.clone(), way.desk().edit.as_ref().unwrap().owns.clone());
    way.fills(Slot::Site(sites[1]), "https://other.example.com/in")?;
    way.fills(Slot::Own(owns[0]), "paid")?;
    way.fills(Slot::Own(owns[1]), "9999")?;
    way.does(Act::Put(Put::Flag(owns[2])))?;
    way.does(Act::Put(Put::Favourite))?;
    way.does(Act::Put(Put::Folder))?;
    way.does(Act::In(None))?;
    way.does(Act::Put(Put::Again))?;
    // Nothing goes until it is said, and then it goes once.
    assert!(way.wrote().is_empty() && way.differs(&was).is_empty());
    way.saves()?;
    way.went();
    assert_eq!(way.wrote(), [format!("PUT /ciphers/{LOGIN}")]);
    // (The second address is sealed again; the first, with the kind of match and what nobody knows, isn't.)
    assert_eq!(way.differs(&was), [
        "0.favorite", "0.fields[0].value", "0.fields[1].value", "0.fields[2].value", "0.folderId", "0.login.password", "0.login.passwordRevisionDate", "0.login.totp", "0.login.uris[1].uri", "0.login.uris[1].uriChecksum", "0.login.username", "0.name",
        "0.notes", "0.passwordHistory", "0.reprompt", "0.revisionDate",
    ]);
    let there = way.there.borrow().there(LOGIN);
    assert!(there.text(NAME) == "Another lighthouse" && there.text(USER) == "samantha" && there.text(PASS) == "typed & ñ" && there.text(NOTES) == "one\ntwo" && there.text(CODE).starts_with("otpauth://totp/x"));
    assert!(there.favourite && there.again && there.folder.is_none() && there.sites[1].address.text() == "https://other.example.com/in");
    assert!(there.fields.iter().filter(|own| own.sort != Is::Stays).map(|own| own.value.text()).eq(["paid", "9999", "true"]));
    Ok(())
}

#[test]
fn a_card_an_identity_and_a_note_too() -> Result<()> {
    let mut way = Way::new("page-kinds", 0)?;
    for (name, id, n, part, text, is) in [
        ("Travel", CARD, 1, "number", "5500005555555559", "card.number"), ("Travel", CARD, 1, "expMonth", "012", "card.expMonth"), ("Sam at", PERSON, 2, "city", "Harbour", "identity.city"), ("Sam at", PERSON, 2, "middleName", "Lee", "identity.middleName"),
        ("Wi-fi", PAPER, 3, NOTES, "it says another thing", "notes"),
    ] {
        let was = way.items();
        way.begins(name)?;
        way.puts(part, text)?;
        way.saves()?;
        way.went();
        assert_eq!(way.differs(&was), [format!("{n}.{is}"), format!("{n}.revisionDate")]);
        assert_eq!(way.there.borrow().there(id).text(part), if part == "expMonth" { "12" } else { text });
    }
    // One that is only lent has no way in, and says why.
    way.opens("Lent")?;
    assert!(!way.has(Act::Edit) && way.wrote().len() == 5);
    way.types("e")?;
    assert!(!way.desk().edits());
    Ok(())
}

#[test]
fn new_ones_are_there_once_and_as_they_were_written() -> Result<()> {
    let mut way = Way::new("page-new", 0)?;
    for (kind, parts) in [
        (Of::Login, &[(NAME, "New login"), (USER, "sam"), (PASS, "secret one"), (CODE, "JBSWY3DPEHPK3PXP"), (NOTES, "noted")][..]),
        (Of::Card, &[(NAME, "New card"), ("cardholderName", "Sam"), ("number", "4111"), ("expYear", "2031")]),
        (Of::Identity, &[(NAME, "New person"), ("firstName", "Sam"), ("email", "sam@example.com")]),
        (Of::Note, &[(NAME, "New note"), (NOTES, "only this")]),
    ] {
        let was = way.items();
        if way.page() != Page::List {
            way.does(Act::Back)?;
        }
        way.does(Act::New)?;
        way.does(Act::Kind(kind))?;
        for (part, text) in parts {
            way.puts(part, text)?;
        }
        way.saves()?;
        way.went();
        assert!(way.differs(&was) == [format!("{} is new", was.len())] && way.wrote() == ["POST /ciphers"], "{kind:?}");
        let id = way.items().last().and_then(|item| Some(item.split("\"id\":\"").nth(1)?[..36].to_owned())).unwrap();
        let there = way.there.borrow().there(&id);
        assert!(there.kind() == kind && parts.iter().all(|(part, text)| there.text(part) == *text), "{kind:?}");
    }
    Ok(())
}

/// Two in a row, and then one that somebody else got to first: theirs stays where the user wrote nothing, both are seen where they did, and only their word decides.
#[test]
fn two_saves_and_what_somebody_else_did() -> Result<()> {
    let mut way = Way::new("page-conflict", 0)?;
    for text in ["first", "second"] {
        way.begins("Wi-fi")?;
        way.puts(NOTES, text)?;
        way.saves()?;
        way.went();
    }
    assert_eq!(way.wrote().len(), 2);
    way.does(Act::Edit)?;
    way.puts(NAME, "Mine by name")?;
    way.puts(NOTES, "mine")?;
    way.there.borrow().elsewhere(PAPER, "theirs");
    way.saves()?;
    assert!(way.fail() == Some(Fail::Conflict) && way.wrote().is_empty() && way.there.borrow().there(PAPER).text(NOTES) == "theirs");
    assert!(way.desk().edit.as_ref().unwrap().clashes == [Clash::Line(NOTES)] && way.says(NOTES) == "mine" && way.says(NAME) == "Mine by name");
    // It goes on being theirs until it is said otherwise, though they do it again.
    way.there.borrow().elsewhere(PAPER, "theirs again");
    way.saves()?;
    assert!(way.fail() == Some(Fail::Conflict) && way.wrote().is_empty());
    way.does(Act::Put(Put::Theirs(0)))?;
    way.saves()?;
    way.went();
    let there = way.there.borrow().there(PAPER);
    assert!(there.text(NOTES) == "theirs again" && there.text(NAME) == "Mine by name" && way.wrote().len() == 1);
    Ok(())
}

#[test]
fn whatever_the_network_does_nothing_is_lost_nor_there_twice() -> Result<()> {
    let mut way = Way::new("page-network", 0)?;
    // It didn't get there: all that was written is still there, and goes the next time.
    for (net, fail) in [(Net::Off, Fail::Offline), (Net::Busy, Fail::Wait)] {
        let (was, text) = (way.items(), format!("with {net:?}"));
        way.begins("Wi-fi")?;
        way.puts(NOTES, &text)?;
        way.net(net);
        way.saves()?;
        assert!(way.fail() == Some(fail) && way.says(NOTES) == text && way.differs(&was).is_empty() && way.has(Act::Save), "{net:?}");
        way.net(Net::Good);
        // (By itself, never.)
        way.turn()?;
        way.comes()?;
        assert!(way.wrote().is_empty() && way.desk().edits());
        way.saves()?;
        way.went();
        assert_eq!(way.wrote().len(), 1);
    }
    // It got there and it wasn't heard: it is found, and not sent again.
    for net in [Net::Cut, Net::Lost] {
        way.begins("Wi-fi")?;
        let text = format!("with {net:?}");
        way.puts(NOTES, &text)?;
        way.net(net);
        way.saves()?;
        way.went();
        assert!(way.wrote().len() == 1 && way.there.borrow().there(PAPER).text(NOTES) == text);
        way.net(Net::Good);
    }
    // A new one of which nobody knows, saved again by the user: there is one.
    let was = way.items().len();
    way.does(Act::Back)?;
    way.does(Act::New)?;
    way.does(Act::Kind(Of::Note))?;
    way.puts(NAME, "Nobody knows")?;
    way.net(Net::Dies);
    way.saves()?;
    assert!(way.fail() == Some(Fail::Unsure) && way.says(NAME) == "Nobody knows" && way.items().len() == was + 1);
    way.net(Net::Good);
    way.saves()?;
    way.went();
    assert!(way.items().len() == was + 1 && way.wrote().len() == 1);
    Ok(())
}

#[test]
fn a_lock_in_the_middle_leaves_nothing_of_it_here() -> Result<()> {
    let mut way = Way::new("page-lock", 0)?;
    let was = way.items();
    way.begins("Wi-fi")?;
    way.puts(NOTES, "half written")?;
    way.there.borrow().locks();
    way.comes()?;
    assert!(way.page() == Page::Unlock(1) && way.desk().edit.is_none() && !way.t.bar.vault_waits() && way.differs(&was).is_empty());
    way.types(WHO.1)?;
    way.does(Act::Go)?;
    way.comes()?;
    // As it is being sent: the server may have it, whole, or not at all.
    way.begins("Wi-fi")?;
    assert_eq!(way.says(NOTES), "what it says");
    way.puts(NOTES, "on its way")?;
    way.types(SAVE)?;
    way.there.borrow().locks();
    way.comes()?;
    assert!(way.page() == Page::Unlock(1) && way.desk().edit.is_none() && way.desk().sends.is_none());
    let there = way.there.borrow().there(PAPER).text(NOTES).to_owned();
    assert!(["what it says", "on its way"].contains(&&there[..]) && way.wrote().len() <= 1, "{there}");
    way.types(WHO.1)?;
    way.does(Act::Go)?;
    way.comes()?;
    way.does(Act::Sync)?;
    way.comes()?;
    way.there.borrow_mut().agrees();
    Ok(())
}

#[test]
fn a_session_that_ends_as_it_is_saved_asks_for_the_password_and_goes_on() -> Result<()> {
    let mut way = Way::new("page-session", 0)?;
    way.begins("Wi-fi")?;
    way.puts(NOTES, "after signing in")?;
    way.there.borrow().ends_sessions();
    way.saves()?;
    assert!(way.fail() == Some(Fail::SignIn) && way.wrote().is_empty() && way.has(Act::Open(1)));
    way.does(Act::Open(1))?;
    way.types(WHO.1)?;
    way.does(Act::Go)?;
    way.comes()?;
    assert!(way.desk().edits() && way.says(NOTES) == "after signing in" && way.wrote().is_empty());
    way.saves()?;
    way.went();
    assert_eq!(way.there.borrow().there(PAPER).text(NOTES), "after signing in");
    Ok(())
}

/// The master password asked again, and the bin, a favourite and folders: each is one thing asked of the server, by one press.
#[test]
fn whole_entries_are_put_in_order_one_at_a_time() -> Result<()> {
    let mut way = Way::new("page-order", 0)?;
    way.begins("Travel")?;
    way.does(Act::Put(Put::Again))?;
    way.saves()?;
    way.went();
    way.opens("Travel")?;
    way.does(Act::Edit)?;
    assert!(!way.desk().edits(), "it asks for the master password first");
    way.types(WHO.1)?;
    way.does(Act::Go)?;
    way.comes()?;
    way.puts("code", "777")?;
    way.saves()?;
    if way.desk().edit.is_some() {
        assert!(way.desk().edit.as_ref().unwrap().asks);
        way.types(WHO.1)?;
        way.key(ENTER)?;
        way.comes()?;
        way.comes()?;
    }
    way.comes()?;
    way.went();
    assert!(way.there.borrow().there(CARD).text("code") == "777" && way.wrote().len() == 2);
    way.does(Act::Back)?;

    let (was, at) = (way.items(), { way.opens("Wi-fi")?; way.desk().open.unwrap().at });
    way.does(Act::Star(at))?;
    way.comes()?;
    assert_eq!((way.wrote(), way.differs(&was)), (vec![format!("PUT /ciphers/{PAPER}/partial")], vec!["3.favorite".to_owned(), "3.revisionDate".into()]));
    let was = way.items();
    way.does(Act::Move(at))?;
    way.does(Act::Name(None))?;
    way.types("Papers")?;
    way.key(ENTER)?;
    way.comes()?;
    let papers = way.desk().held(1).unwrap().places().iter().position(|place| place.name == "Papers").unwrap();
    way.does(Act::In(Some(papers)))?;
    way.comes()?;
    assert_eq!((way.wrote(), way.differs(&was)), (vec!["POST /folders".into(), format!("PUT /ciphers/{PAPER}/partial")], vec!["3.folderId".to_owned(), "3.revisionDate".into()]));
    let was = way.items();
    way.does(Act::Trash(at))?;
    way.comes()?;
    assert!(way.has(Act::Undo) && way.differs(&was) == ["3.deletedDate", "3.revisionDate"]);
    way.does(Act::Undo)?;
    way.comes()?;
    assert!(way.differs(&was) == ["3.revisionDate"] && way.wrote() == [format!("PUT /ciphers/{PAPER}/delete"), format!("PUT /ciphers/{PAPER}/restore")]);
    way.there.borrow_mut().agrees();
    Ok(())
}

/// `cargo test -p lumbak among_ -- --nocapture` says what it takes.
#[test]
fn among_two_thousand_it_is_the_same() -> Result<()> { among(2_000, "page-many", 1234) }

#[test]
fn among_a_thousand_it_is_the_same() -> Result<()> { among(1_000, "page-thousand", 777) }

fn among(many: usize, named: &str, n: usize) -> Result<()> {
    let mut way = Way::new(named, many)?;
    let was = way.items();
    way.begins(&format!("Filler {n}"))?;
    way.puts(USER, "one of many")?;
    let since = Instant::now();
    way.types(SAVE)?;
    way.vaults.came();
    let took = since.elapsed();
    way.comes()?;
    way.went();
    println!("saved among {many} in {took:?}");
    assert!(way.differs(&was) == [format!("{n}.login.username"), format!("{n}.revisionDate")] && way.wrote().len() == 1);
    Ok(())
}
