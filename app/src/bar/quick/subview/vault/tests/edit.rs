//! An entry changed in its place, a new one, and what is done with whole entries and with folders: all of it by what is pressed and typed.
use super::*;
use crate::bar::quick::subview::vault::edit::{Busy, Put};
use crate::bar::quick::subview::vault::order::Noted;
use lumbak_core::vault::Wrote;
use lumbak_core::vault::draft::{CODE, Clash, Draft, NAME, NOTES, PASSWORD as PASS, Sort as Is, USER};

const UP: usize = 0x26;
const TAB: usize = 0x09;
const SAVE: &str = "\u{13}";

impl Trial {
    fn draft(&mut self) -> &mut Draft { &mut self.desk().edit.as_mut().unwrap_or_else(|| panic!("nothing is being written")).draft }

    fn slot(&mut self, part: &str) -> Slot { self.desk().edit.as_ref().and_then(|edit| edit.part(part)).unwrap_or_else(|| panic!("no {part}")) }

    /// All that is written there gives its place to that.
    fn writes(&mut self, slot: Slot, text: &str) -> Result<()> {
        self.does(Act::Slot(slot))?;
        self.types("\u{1}\u{8}")?;
        self.types(text)
    }

    fn part(&mut self, part: &str, text: &str) -> Result<()> {
        let slot = self.slot(part);
        self.writes(slot, text)
    }

    /// The entry of that name, being written.
    pub fn edits(&mut self, name: &str) -> Result<()> {
        self.opens(name)?;
        self.does(Act::Edit)?;
        assert!(self.desk().edits(), "{name}");
        Ok(())
    }

    fn at(&mut self, name: &str) -> At {
        let desk = self.desk();
        let held = desk.held(1).unwrap();
        let entry = held.entries().iter().position(|entry| entry.name == name).unwrap_or_else(|| panic!("no {name}"));
        At { vault: 1, entry, tag: find::tag(1, &held.entries()[entry], &SEED) }
    }

    fn noted(&mut self) -> Option<Noted> { self.desk().notice.as_ref().map(|notice| notice.what) }
}

#[test]
fn an_entry_is_changed_in_its_place() -> Result<()> {
    let mut p = fake("open")?;
    p.opens("Dentist")?;
    let was = p.t.bar.quick.body.as_ref().unwrap().roll.to();
    // (Seen small, a letter is enough.)
    p.types("e")?;
    assert!(p.desk().edits() && p.desk().form.on == Slot::Part(0) && p.t.bar.quick.body.as_ref().unwrap().roll.to() == was);
    assert!(p.has(Act::Save) && p.has(Act::Back) && !p.has(Act::Sync));
    p.types(" of mine")?;
    p.key(TAB)?;
    p.types("\u{1}vera@example.com")?;
    let (first, own) = (p.slot(PASS), p.desk().edit.as_ref().unwrap().owns.clone());
    p.writes(first, "Another-1")?;
    p.does(Act::Shows(first))?;
    p.writes(Slot::Own(own[1]), "9999")?;
    p.does(Act::Put(Put::Site))?;
    p.types("dentist.example.org")?;
    p.part(NOTES, "One line")?;
    p.key(ENTER)?;
    p.types("and another")?;
    p.does(Act::Put(Put::Own(Is::Flag)))?;
    p.types("Paid")?;
    let paid = *p.desk().edit.as_ref().unwrap().owns.last().unwrap();
    p.key(TAB)?;
    p.types(" ")?;
    p.does(Act::Put(Put::Favourite))?;
    // Nothing is sent until it is saved, and then only once.
    assert!(p.draft().changed() && p.vaults.told()[0].wrote == Wrote::Nothing);
    assert_eq!(p.desk().edit.as_ref().unwrap().own(paid).map(|own| own.value.text()), Some("true"));
    p.types(SAVE)?;
    assert!(p.desk().edit.as_ref().unwrap().busy == Busy::Saves && p.vaults.told()[0].wrote == Wrote::Saving && !p.has(Act::Save) && !p.has(Act::Back));
    p.types("more")?;
    p.does(Act::Back)?;
    assert!(p.desk().edits());
    p.comes()?;
    let fail = p.desk().edit.as_ref().and_then(|edit| edit.fail);
    assert!(p.page() == Page::Item && !p.desk().edits() && p.noted() == Some(Noted::Saved), "{:?} {fail:?}", p.page());
    let at = p.at("Dentist of mine");
    let held = p.desk().told[0].held.clone().unwrap();
    let draft = held.draft(at.entry).unwrap_or_else(|_| panic!());
    assert!(draft.text(USER) == "vera@example.com" && draft.text(PASS) == "Another-1" && draft.text(NOTES) == "One line\nand another" && draft.favourite);
    assert!(draft.sites.iter().map(|site| site.address.text()).eq(["https://dentist.example.com/sign-in", "dentist.example.org"]));
    assert!(draft.fields.iter().map(|own| (own.name.text(), own.value.text())).eq([("Patient number", "It can be seen"), ("PIN", "9999"), ("Paid", "true")]));
    Ok(())
}

#[test]
fn leaving_with_something_changed_asks_once() -> Result<()> {
    let mut p = fake("open")?;
    p.edits("Bakery")?;
    // With nothing changed it is only let go of.
    p.does(Act::Back)?;
    assert!(p.page() == Page::Item && p.desk().edit.is_none());
    p.does(Act::Edit)?;
    p.types("x")?;
    assert!(p.t.bar.vault_waits());
    p.does(Act::Back)?;
    assert!(p.has(Act::Keep) && p.has(Act::Drop) && !p.has(Act::Save));
    // What is typed at the question goes nowhere.
    p.types("y")?;
    assert_eq!(p.draft().text(NAME), "Bakery clubx");
    // Esc is to stay, and so is what is lit first.
    p.does(Act::Back)?;
    assert!(p.desk().edits() && p.has(Act::Save));
    p.does(Act::Vaults)?;
    p.key(ENTER)?;
    assert!(p.desk().edits() && p.has(Act::Save));
    p.does(Act::Vaults)?;
    p.key(TAB)?;
    p.key(ENTER)?;
    assert!(p.page() == Page::Vaults && p.desk().edit.is_none() && !p.t.bar.vault_waits());
    p.does(Act::Back)?;
    p.does(Act::Row(0))?;
    assert!(p.vaults.told()[0].wrote == Wrote::Nothing);
    Ok(())
}

#[test]
fn a_shut_panel_keeps_what_is_being_written_and_a_lock_does_not() -> Result<()> {
    let mut p = fake("open")?;
    p.edits("Bakery")?;
    p.types("x")?;
    let shuts = |p: &mut Trial| -> Result<()> {
        p.desk().shut();
        p.t.bar.quick.view = None;
        tell(&mut p.t, 3)?;
        p.turn().map(drop)
    };
    shuts(&mut p)?;
    p.t.bar.quick_view(Tile::Vault);
    p.tell()?;
    assert!(p.desk().edits() && p.draft().text(NAME) == "Bakery clubx" && p.desk().open.is_some());
    // Nobody sees it, and its vault is locked.
    shuts(&mut p)?;
    assert!(p.desk().edit.is_some());
    p.vaults.asks(1, Ask::Lock, None);
    p.t.bar.vaults(&*p.vaults);
    assert!(p.desk().edit.is_none());
    // And with the page open.
    p.t.bar.quick_view(Tile::Vault);
    p.anew("open")?;
    p.edits("Bakery")?;
    p.types("x")?;
    p.vaults.asks(1, Ask::Lock, None);
    p.tell()?;
    assert!(p.desk().edit.is_none() && p.page() == Page::Unlock(1));
    Ok(())
}

#[test]
fn what_failed_stays_written() -> Result<()> {
    let mut p = fake("open")?;
    for (name, fail) in [("Offline", Fail::Offline), ("Wait", Fail::Wait), ("Changed", Fail::Changed), ("Refused", Fail::Refused), ("Unsure", Fail::Unsure)] {
        p.edits("Camping")?;
        p.part(NAME, name)?;
        p.types(SAVE)?;
        p.comes()?;
        assert!(p.desk().edits() && p.desk().edit.as_ref().unwrap().fail == Some(fail) && p.draft().text(NAME) == name && p.has(Act::Save), "{name}");
        // (It goes well the next time.)
        p.part(NAME, "Camping tickets")?;
        p.part(USER, name)?;
        p.types(SAVE)?;
        p.comes()?;
        assert!(p.desk().edit.is_none() && p.noted() == Some(Noted::Saved), "{name}");
    }
    // One that is there no more is saved as a new one, if the user wants.
    p.edits("Camping")?;
    p.part(NAME, "Gone away")?;
    p.types(SAVE)?;
    p.comes()?;
    assert!(p.desk().edits() && p.has(Act::AsNew) && !p.has(Act::Save));
    p.part(NAME, "Back again")?;
    p.does(Act::AsNew)?;
    p.comes()?;
    assert!(p.desk().edit.is_none() && p.at("Back again").vault == 1);
    Ok(())
}

#[test]
fn what_was_changed_elsewhere_is_seen_beside_what_was_written() -> Result<()> {
    let mut p = fake("open")?;
    p.edits("Dentist")?;
    p.part(USER, "mine@example.com")?;
    p.part(NAME, "Conflict here")?;
    p.types(SAVE)?;
    p.comes()?;
    assert_eq!(p.desk().edit.as_ref().unwrap().clashes, [Clash::Line(USER)]);
    assert!(p.draft().text(USER) == "mine@example.com" && p.draft().was().text(USER) == "somebody.else@example.com" && p.has(Act::Put(Put::Theirs(0))));
    p.does(Act::Put(Put::Theirs(0)))?;
    assert!(p.draft().text(USER) == "somebody.else@example.com" && p.draft().text(NAME) == "Conflict here" && !p.has(Act::Put(Put::Theirs(0))));
    p.part(NAME, "Dentist")?;
    // (Nothing is left that is other than there.)
    p.types(SAVE)?;
    assert!(p.desk().edit.is_none() && p.vaults.told()[0].wrote == Wrote::Not(Fail::Conflict));
    Ok(())
}

#[test]
fn what_cannot_be_saved_is_said_beside_it() -> Result<()> {
    let mut p = fake("open")?;
    p.edits("Aurora")?;
    p.part(NAME, "  ")?;
    p.part(CODE, "not a key!")?;
    let wrong = |p: &mut Trial| p.desk().edit.as_ref().unwrap().wrong.map(|wrong| wrong.0);
    p.types(SAVE)?;
    assert!(wrong(&mut p) == Some(Slot::Part(0)) && p.desk().form.on == Slot::Part(0) && p.vaults.told()[0].wrote == Wrote::Nothing);
    p.types("Aurora")?;
    assert!(wrong(&mut p).is_none());
    p.types(SAVE)?;
    assert_eq!(wrong(&mut p), Some(p.slot(CODE)));
    p.types("\u{1}jbsw y3dp ehpk 3pxp")?;
    p.types(SAVE)?;
    p.comes()?;
    assert!(p.desk().edit.is_none());
    // A card's month and brand, as all the others read them.
    p.edits("Blue card")?;
    p.part("expMonth", "13")?;
    p.types(SAVE)?;
    assert_eq!(wrong(&mut p), Some(p.slot("expMonth")));
    p.types("\u{1}07")?;
    p.part("brand", "american express")?;
    p.types(SAVE)?;
    p.comes()?;
    p.does(Act::Edit)?;
    assert!(p.draft().text("expMonth") == "7" && p.draft().text("brand") == "Amex");
    Ok(())
}

#[test]
fn one_that_asks_for_the_master_password_asks_for_it_first_and_to_be_saved() -> Result<()> {
    let mut p = fake("open")?;
    p.opens("Mountain")?;
    p.does(Act::Edit)?;
    assert!(!p.desk().edits() && p.desk().barred());
    p.types("demo")?;
    p.does(Act::Go)?;
    p.comes()?;
    assert!(p.desk().edits());
    p.types(" one")?;
    p.types(SAVE)?;
    if p.desk().edit.as_ref().unwrap().asks {
        p.types("nope")?;
        p.key(ENTER)?;
        p.comes()?;
        assert!(p.desk().edits() && p.desk().edit.as_ref().unwrap().fail == Some(Fail::Wrong) && p.desk().form.on == Slot::Master);
        p.types("demo")?;
        p.key(ENTER)?;
        p.comes()?;
    }
    p.comes()?;
    p.comes()?;
    assert!(p.desk().edit.is_none() && p.noted() == Some(Noted::Saved));
    // The next time it is asked for again.
    p.does(Act::Edit)?;
    p.types("s")?;
    p.types(SAVE)?;
    assert!(p.desk().edit.as_ref().unwrap().asks && p.has(Act::Slot(Slot::Master)));
    p.types("demo")?;
    p.key(ENTER)?;
    p.comes()?;
    p.comes()?;
    assert!(p.desk().edit.is_none());
    p.at("Mountain huts ones");
    Ok(())
}

#[test]
fn a_new_one_is_made() -> Result<()> {
    let mut p = fake("open")?;
    p.types("lighthouse")?;
    assert!(p.desk().found.is_empty() && p.has(Act::New));
    p.does(Act::New)?;
    assert!(p.has(Act::Kind(Of::Login)) && p.has(Act::Kind(Of::Note)) && p.has(Act::Folders));
    // By the keyboard: the first is the login.
    p.key(DOWN)?;
    p.key(ENTER)?;
    assert!(p.desk().edits() && p.draft().text(NAME) == "lighthouse" && p.draft().text(PASS).is_empty() && p.has(Act::Put(Put::Offer)));
    p.does(Act::Put(Put::Offer))?;
    assert!(p.draft().text(PASS).len() > 10 && !p.has(Act::Put(Put::Offer)));
    // Another one is made on the page there is for that, and comes back.
    p.does(Act::Put(Put::Make))?;
    assert!(p.page() == Page::Make && p.desk().edit.is_some() && !p.has(Act::Set(Set::What(What::Name))));
    let made = p.desk().made.as_ref().unwrap().0.text().to_owned();
    p.does(Act::CopyMade)?;
    assert!(p.desk().edits() && p.draft().text(PASS) == made && p.desk().copied.is_none());
    p.does(Act::Put(Put::Folder))?;
    assert!(p.page() == Page::Folders && p.has(Act::In(None)));
    p.does(Act::In(Some(1)))?;
    p.does(Act::Save)?;
    p.comes()?;
    let at = p.at("lighthouse");
    assert!(p.page() == Page::Item && p.desk().open.is_some_and(|open| open.at == at) && p.desk().entry(at).unwrap().places == [1]);
    // What was put there for them isn't something to be asked about; what they wrote is, and nothing of it is left anywhere.
    p.does(Act::New)?;
    p.does(Act::Kind(Of::Login))?;
    p.does(Act::Back)?;
    assert!(p.page() == Page::List && p.desk().edit.is_none());
    p.does(Act::New)?;
    p.does(Act::Kind(Of::Card))?;
    p.types("A card")?;
    p.does(Act::Back)?;
    p.does(Act::Drop)?;
    assert!(p.page() == Page::List && p.desk().edit.is_none());
    Ok(())
}

#[test]
fn it_goes_to_the_bin_and_comes_back() -> Result<()> {
    let mut p = fake("open")?;
    let at = p.at("Bakery club");
    p.does(Act::Trash(at))?;
    p.comes()?;
    assert!(p.noted() == Some(Noted::Binned) && p.has(Act::Undo) && p.desk().binned() == 3);
    p.does(Act::Undo)?;
    p.comes()?;
    assert!(p.noted() == Some(Noted::Back) && !p.has(Act::Undo) && p.desk().binned() == 2);
    // The bin has a page of its own, where nothing is deleted.
    p.does(Act::Shelf(Only::Trash))?;
    assert!(p.desk().found.len() == 2 && p.desk().before());
    p.does(Act::Row(0))?;
    let old = p.desk().open.unwrap().at;
    assert!(p.has(Act::Restore(old)) && !p.has(Act::Edit));
    p.types("e")?;
    assert!(!p.desk().edits());
    p.does(Act::Restore(old))?;
    p.comes()?;
    assert!(p.desk().binned() == 1 && p.has(Act::Edit));
    p.does(Act::Back)?;
    p.does(Act::Back)?;
    assert!(p.page() == Page::List && p.desk().only == Only::All);
    // One that asks for the master password asks for it here too.
    let at = p.at("Mountain huts");
    p.does(Act::Trash(at))?;
    assert!(p.page() == Page::Item && p.desk().barred());
    p.types("demo")?;
    p.does(Act::Go)?;
    p.comes()?;
    p.comes()?;
    assert!(p.desk().binned() == 2 && p.page() == Page::List && p.has(Act::Undo));
    Ok(())
}

#[test]
fn favourites_and_folders() -> Result<()> {
    let mut p = fake("open")?;
    let at = p.at("Bakery club");
    p.does(Act::Star(at))?;
    p.comes()?;
    assert!(p.noted() == Some(Noted::Starred(true)) && p.desk().entry(at).unwrap().favourite);
    p.does(Act::Move(at))?;
    assert!(p.page() == Page::Folders);
    p.does(Act::Name(None))?;
    p.types("Bread")?;
    p.key(ENTER)?;
    p.comes()?;
    assert!(p.page() == Page::Folders && p.noted() == Some(Noted::Made));
    let bread = p.desk().held(1).unwrap().places().iter().position(|place| place.name == "Bread").unwrap();
    p.does(Act::In(Some(bread)))?;
    p.comes()?;
    assert!(p.page() == Page::List && p.noted() == Some(Noted::Moved) && p.desk().entry(at).unwrap().places == [bread]);
    // By themselves, they are only called otherwise.
    p.does(Act::New)?;
    p.does(Act::Folders)?;
    p.does(Act::Name(Some(bread)))?;
    p.types("Bread and cakes")?;
    p.does(Act::Named)?;
    p.comes()?;
    assert!(p.noted() == Some(Noted::Named) && p.desk().held(1).unwrap().places()[bread].name == "Bread and cakes");
    // What fails is said, and nothing is another.
    p.does(Act::Name(Some(bread)))?;
    p.types("offline")?;
    p.does(Act::Named)?;
    p.comes()?;
    assert!(p.noted() == Some(Noted::Not(Fail::Offline)) && p.desk().naming.is_some() && p.desk().held(1).unwrap().places()[bread].name == "Bread and cakes");
    p.does(Act::Back)?;
    assert!(p.page() == Page::Folders && p.desk().naming.is_none());
    p.does(Act::Back)?;
    assert_eq!(p.page(), Page::New);
    Ok(())
}

#[test]
fn signing_in_again_does_not_lose_what_is_written() -> Result<()> {
    let mut p = fake("open")?;
    p.edits("Bakery")?;
    p.part(NAME, "Signin first")?;
    p.types(SAVE)?;
    p.comes()?;
    assert!(p.desk().edits() && p.has(Act::Open(1)));
    p.does(Act::Open(1))?;
    assert_eq!(p.page(), Page::Unlock(1));
    p.types("demo")?;
    p.does(Act::Go)?;
    p.comes()?;
    assert!(p.desk().edits() && p.draft().text(NAME) == "Signin first" && p.has(Act::Save));
    Ok(())
}

#[test]
fn the_keyboard_is_enough() -> Result<()> {
    let mut p = fake("open")?;
    p.edits("Dentist")?;
    let stops = p.desk().slots();
    for slot in stops.iter().skip(1) {
        p.key(TAB)?;
        assert_eq!(p.desk().form.on, *slot);
        // It is seen, wherever it is.
        let act = match *slot { Slot::Press(put) => Act::Put(put), slot => Act::Slot(slot) };
        assert!(p.has(act), "{slot:?}");
    }
    p.key(TAB)?;
    p.key(DOWN)?;
    p.key(DOWN)?;
    p.key(UP)?;
    assert_eq!(p.desk().form.on, stops[1]);
    // In the notes the arrows go from row to row, and out of them at their ends.
    p.part(NOTES, "one")?;
    p.key(ENTER)?;
    p.types("two")?;
    p.key(UP)?;
    p.types("!")?;
    assert_eq!(p.draft().text(NOTES), "one!\ntwo");
    p.key(UP)?;
    let notes = p.slot(NOTES);
    assert_ne!(p.desk().form.on, notes);
    Ok(())
}

#[test]
fn what_is_written_is_in_no_key_of_what_is_painted() -> Result<()> {
    let mut p = fake("open")?;
    p.edits("Dentist")?;
    p.part(PASS, "Not-to-be-seen")?;
    let slot = p.slot(PASS);
    p.does(Act::Shows(slot))?;
    let said = p.t.bar.quick.body.as_ref().unwrap().parts().iter().any(|part| match (&part.key, &part.inside) {
        (Key::Vault(Bit::Said(text) | Bit::Goes(text) | Bit::Button(text, _)), _) => text.contains("Not-to-be-seen"),
        (_, Inside::Line(line)) => line.drawn.as_ref().is_some_and(|drawn| drawn.0.contains("Not-to-be-seen")),
        _ => false,
    });
    assert!(!said);
    Ok(())
}

/// Every state of it, to be looked at.
fn seen_on(look: Look, position: Edge, sized: (f32, (i32, i32)), named: &'static str) -> Result<()> {
    let mut p = Trial::new(look, position, sized, Box::new(Fake::new("open", 40)), named)?;
    p.keep("50-list")?;
    p.opens("Aurora")?;
    p.keep("51-item")?;
    p.does(Act::Edit)?;
    p.keep("52-edit")?;
    let slot = p.slot(PASS);
    p.does(Act::Slot(slot))?;
    p.does(Act::Shows(slot))?;
    p.keep("53-edit-password")?;
    for _ in 0..4 { p.key(TAB)? }
    p.keep("54-edit-below")?;
    p.part(NOTES, "First line of a note.")?;
    p.key(ENTER)?;
    p.types("A second one that is long enough to need more than the row it starts in, which is told by how it is cut.")?;
    p.key(ENTER)?;
    p.key(ENTER)?;
    p.types("The last.")?;
    p.keep("55-edit-notes")?;
    p.does(Act::Put(Put::Own(Is::Text)))?;
    p.types("Branch")?;
    p.does(Act::Put(Put::Own(Is::Flag)))?;
    p.types("Paper letters")?;
    p.key(TAB)?;
    p.types(" ")?;
    p.keep("56-edit-fields")?;
    for _ in 0..6 { p.key(TAB)? }
    p.keep("57-edit-end")?;
    p.does(Act::Back)?;
    p.keep("58-leave")?;
    p.does(Act::Keep)?;
    p.part(NAME, "")?;
    p.types(SAVE)?;
    p.keep("59-no-name")?;
    p.types("Offline bank")?;
    p.types(SAVE)?;
    p.keep("60-saving")?;
    p.comes()?;
    p.keep("61-offline")?;
    p.part(NAME, "Aurora")?;
    p.types(SAVE)?;
    p.comes()?;
    p.keep("62-saved")?;
    p.edits("Dentist")?;
    p.part(USER, "mine@example.com")?;
    p.part(NAME, "Conflict here")?;
    p.types(SAVE)?;
    p.comes()?;
    p.keep("63-conflict")?;
    p.does(Act::Back)?;
    p.does(Act::Drop)?;
    p.opens("Mountain")?;
    p.does(Act::Edit)?;
    p.keep("64-again")
}

#[test]
fn it_is_seen_on_islands() -> Result<()> { seen_on(Look::Islands, Edge::Bottom, TALL, "islands") }

#[test]
fn it_is_seen_on_the_flat_bar() -> Result<()> { seen_on(Look::Base, Edge::Bottom, TALL, "base") }

#[test]
fn it_is_seen_on_a_small_monitor_with_the_bar_at_a_side() -> Result<()> { seen_on(Look::Islands, Edge::Left, (1.5, (1366, 768)), "small") }

/// And the rest: what is new, the folders, the bin, and it all seen bigger.
#[test]
fn the_rest_is_seen_too() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, TALL, Box::new(Fake::new("many", 40)), "rest")?;
    p.types("lighthouse")?;
    p.keep("70-not-found")?;
    p.does(Act::New)?;
    p.key(DOWN)?;
    p.keep("71-new")?;
    p.does(Act::Kind(Of::Login))?;
    p.keep("72-new-login")?;
    p.does(Act::Put(Put::Make))?;
    p.keep("73-make-for-it")?;
    p.does(Act::Back)?;
    p.does(Act::Put(Put::Folder))?;
    p.keep("74-folder")?;
    p.does(Act::Name(None))?;
    p.types("Coast")?;
    p.keep("75-new-folder")?;
    p.does(Act::Back)?;
    p.does(Act::Back)?;
    p.does(Act::Back)?;
    p.does(Act::Drop)?;
    for (kind, name) in [(Of::Card, "76-new-card"), (Of::Identity, "77-new-identity"), (Of::Note, "78-new-note")] {
        p.does(Act::New)?;
        p.does(Act::Kind(kind))?;
        p.keep(name)?;
        p.does(Act::Back)?;
        if p.has(Act::Drop) { p.does(Act::Drop)?; }
    }
    assert_eq!(p.page(), Page::List);
    p.types("\u{1}\u{8}")?;
    let at = p.at("Bakery club");
    p.does(Act::Trash(at))?;
    p.comes()?;
    p.keep("79-undo")?;
    p.does(Act::Shelf(Only::Trash))?;
    p.keep("80-bin")?;
    p.does(Act::Row(0))?;
    p.keep("81-binned")?;
    p.does(Act::Back)?;
    p.does(Act::Back)?;
    p.types("free time")?;
    p.keep("82-found-by-folder")?;
    for name in ["University", "Server at", "Electricity"] {
        p.opens(name)?;
        p.keep(&format!("83-{}", name.replace(' ', "-")))?;
    }
    p.edits("Electricity")?;
    for _ in 0..9 { p.key(TAB)? }
    p.keep("84-stays-as-it-is")?;
    p.does(Act::Back)?;
    p.edits("Blue card")?;
    p.keep("85-card")
}

/// Seen bigger the entry is written in its own column, and the list beside it asks before it takes its place.
#[test]
fn seen_bigger_it_is_written_beside_the_list() -> Result<()> {
    for (sized, named) in [((1.0, (1200, 1000)), "wide"), ((1.5, (1366, 768)), "two")] {
        let mut p = Trial::new(Look::Islands, Edge::Bottom, sized, Box::new(Fake::new("open", 40)), named)?;
        p.opens("Dentist")?;
        p.does(Act::Wide)?;
        p.does(Act::Edit)?;
        p.keep("90-edit")?;
        p.types("!")?;
        // Made small and big again, it goes on.
        p.does(Act::Wide)?;
        assert!(p.desk().edits() && p.draft().text(NAME) == "Dentist!");
        p.does(Act::Wide)?;
        p.does(Act::Shelf(Only::Favourites))?;
        assert!(p.desk().edits() && p.draft().text(NAME) == "Dentist!");
        if p.has(Act::Keep) {
            p.keep("91-leave")?;
            p.does(Act::Keep)?;
        }
        p.does(Act::Save)?;
        p.comes()?;
        assert!(p.desk().edit.is_none() && p.noted() == Some(Noted::Saved));
        p.keep("92-saved")?;
        p.does(Act::New)?;
        p.keep("93-new")?;
        p.does(Act::Kind(Of::Login))?;
        p.keep("94-new-login")?;
        p.does(Act::Back)?;
        p.does(Act::Shelf(Only::Trash))?;
        p.keep("95-bin")?;
    }
    Ok(())
}

/// The right button on a line: what can be done with its words, and with what it is of.
#[test]
fn a_line_has_a_menu_of_its_own() -> Result<()> {
    use crate::bar::quick::subview::vault::Words;
    use crate::bar::{Act as Item, Hit};
    let mut p = Trial::new(Look::Islands, Edge::Bottom, TALL, Box::new(Fake::new("open", 40)), "line")?;
    p.edits("Dentist")?;
    let asked = |p: &mut Trial, slot: Slot| -> Result<Vec<Act>> {
        p.t.bar.menu_away()?;
        assert!(p.t.bar.vault_menu(&p.t.engine, &p.t.painter, Some(Hit::Quick(Spot::Vault(Act::Slot(slot)), 0.5)), Some((700.0, 600.0)))?);
        p.tell()?;
        Ok(p.t.bar.acts().into_iter().filter_map(|(act, _)| if let Item::Vault(act) = act { Some(act) } else { None }).collect())
    };
    let pass = p.slot(PASS);
    let acts = asked(&mut p, pass)?;
    assert!([Act::Words(pass, Words::Cut), Act::Words(pass, Words::Copy), Act::Words(pass, Words::Paste), Act::Words(pass, Words::All), Act::Shows(pass), Act::Put(Put::Make)].iter().all(|act| acts.contains(act)));
    p.keep("96-menu")?;
    p.t.bar.menu_away()?;
    p.does(Act::Words(pass, Words::Cut))?;
    assert!(p.draft().text(PASS).is_empty());
    let site = Slot::Site(p.desk().edit.as_ref().unwrap().sites[0]);
    assert!(asked(&mut p, site)?.contains(&Act::Put(Put::NoSite(match site { Slot::Site(id) => id, _ => 0 }))));
    // Locked, nobody can choose from it.
    p.vaults.asks(1, Ask::Lock, None);
    p.tell()?;
    assert!(!p.t.bar.menu_shown());
    // Of a master password nothing is given out.
    p.types("demo")?;
    let acts = asked(&mut p, Slot::Master)?;
    assert!(acts.contains(&Act::Words(Slot::Master, Words::Paste)) && !acts.iter().any(|act| matches!(act, Act::Words(_, Words::Copy | Words::Cut))));
    Ok(())
}

/// In the longer of the two languages, on the flat bar, where all the words have to fit.
#[test]
fn it_is_seen_in_spanish_too() -> Result<()> {
    crate::lang::choose(lumbak_core::settings::Language::Es);
    let mut p = Trial::new(Look::Base, Edge::Bottom, TALL, Box::new(Fake::new("open", 40)), "es")?;
    p.edits("Dentist")?;
    p.part(NAME, "Conflict aquí")?;
    p.part(USER, "mine@example.com")?;
    p.types(SAVE)?;
    p.comes()?;
    p.keep("100-conflict")?;
    let last = p.desk().edit.as_ref().unwrap().owns[1];
    p.does(Act::Slot(Slot::Own(last)))?;
    for _ in 0..6 { p.key(TAB)? }
    p.keep("101-end")?;
    p.does(Act::Back)?;
    p.keep("102-leave")?;
    p.does(Act::Drop)?;
    p.does(Act::New)?;
    p.does(Act::Kind(Of::Login))?;
    p.keep("103-new")?;
    p.does(Act::Back)?;
    let at = p.at("Bakery club");
    p.does(Act::Trash(at))?;
    p.comes()?;
    p.does(Act::Shelf(Only::Trash))?;
    p.does(Act::Row(0))?;
    p.keep("104-binned")?;
    crate::lang::choose(lumbak_core::settings::Language::En);
    Ok(())
}
