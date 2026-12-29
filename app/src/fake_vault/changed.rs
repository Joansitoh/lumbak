//! The invented vault once somebody changes it: what was written stays until lumbak is closed, and nothing of it goes anywhere.
//!
//! How it goes is by the first word of the item's name, or of the folder's: `offline`, `wait`, `changed`, `conflict`, `refused`, `gone`, `unsure` and `signin` fail as they say; with
//! any other it is saved.
use super::{Kept, PLACES, entries};
use lumbak_core::vault::draft::{CODE, Draft, NAME, NOTES, Own, PASSWORD, Site, Sort as Is, USER};
use lumbak_core::vault::write::Write;
use lumbak_core::vault::{Entry, Fail, Field, Fixed, Held, Id, Kind, Place, Secret, Sort};

/// An invented number: of an item, or of a folder.
pub(super) fn id(n: usize, folder: bool) -> Option<Id> {
    Id::of(&format!("00000000-0000-4000-{}-{n:012}", if folder { "9000" } else { "8000" }))
}

/// An item: which of the first ones it was, for what is said of it that nobody wrote; and what somebody did.
struct One {
    n: usize,
    draft: Option<Draft>,
}

pub struct Changed {
    first: Kept,
    all: Vec<One>,
    entries: Vec<Entry>,
    places: Vec<Place>,
    /// For the next new one.
    next: usize,
}

impl Changed {
    /// So many, and two more in the trash.
    pub fn new(many: usize) -> Changed {
        let mut first = entries(many + 2);
        for (n, one) in first.iter_mut().enumerate().skip(many) {
            (one.trashed, one.fixed, one.favourite, one.name) = (true, Some(Fixed::Trashed), false, format!("Old thing {}", n - many + 1));
        }
        let all = (0..first.len()).map(|n| One { n, draft: None }).collect();
        let places = PLACES.iter().map(again).collect();
        Changed { entries: first.clone(), first: Kept(first), all, places, next: many + 2 }
    }

    fn copy(&self) -> Changed {
        let all = self.all.iter().map(|one| One { n: one.n, draft: one.draft.as_ref().map(Draft::copy) }).collect();
        Changed { first: Kept(self.first.0.clone()), all, entries: self.entries.clone(), places: self.places.iter().map(again).collect(), next: self.next }
    }

    fn at(&self, id: &Id) -> Option<usize> {
        self.entries.iter().position(|one| one.id.as_ref() == Some(id))
    }

    /// Whether the master password is wanted before that.
    pub fn wants(&self, what: &Write) -> bool {
        matches!(what, Write::Save(_) | Write::Trash(_)) && what.of().and_then(|id| self.at(id)).is_some_and(|at| self.entries[at].again)
    }

    /// The vault after it, and what is said of it.
    pub fn after(&self, what: Write) -> (Option<Changed>, Result<Id, Fail>) {
        let mut new = self.copy();
        let folder = |all: &[Place], id: &Id| all.iter().position(|place| place.id.as_ref() == Some(id));
        let name = match &what {
            Write::Save(draft) => draft.text(NAME).to_owned(),
            Write::NewFolder(name) | Write::NameFolder(_, name) => name.text().to_owned(),
            Write::DropFolder(id) => folder(&self.places, id).map_or(String::new(), |at| self.places[at].name.clone()),
            Write::Favourite { id, .. } | Write::Move { id, .. } | Write::Trash(id) | Write::Restore(id) => self.at(id).map_or(String::new(), |at| self.entries[at].name.clone()),
        };
        let at = what.of().and_then(|id| self.at(id));
        let fail = match &*name.split_whitespace().next().unwrap_or_default().to_lowercase() {
            "offline" => Fail::Offline,
            "wait" => Fail::Wait,
            "changed" => Fail::Changed,
            "refused" => Fail::Refused,
            "unsure" => Fail::Unsure,
            "signin" => Fail::SignIn,
            // (What somebody else did to it meanwhile is there to be seen.)
            "conflict" if at.is_some() => {
                new.edits(at, |draft| _ = draft.set(USER, Secret::new("somebody.else@example.com".into())));
                return (Some(new), Err(Fail::Conflict));
            }
            "gone" if at.is_some() => {
                new.all.remove(at.unwrap_or(0));
                new.entries.remove(at.unwrap_or(0));
                return (Some(new), Err(Fail::Gone));
            }
            _ => match new.does(what) {
                Some(id) => return (Some(new), Ok(id)),
                None => Fail::Gone,
            },
        };
        (None, Err(fail))
    }

    fn edits(&mut self, at: Option<usize>, does: impl FnOnce(&mut Draft)) {
        let Some((at, mut draft)) = at.and_then(|at| Some((at, self.draft(at).ok()?))) else { return };
        does(&mut draft);
        self.write(at, draft);
    }

    /// What the list has of it, out of what was written.
    fn write(&mut self, at: usize, draft: Draft) {
        let entry = &mut self.entries[at];
        let has = |part| !draft.text(part).is_empty();
        (entry.kind, entry.name, entry.password, entry.code, entry.notes) = (draft.kind(), draft.text(NAME).into(), has(PASSWORD), has(CODE), has(NOTES));
        entry.user = [USER, "cardholderName"].map(|part| draft.text(part)).concat();
        entry.sites = draft.sites.iter().map(|site| site.address.text().to_owned()).filter(|site| !site.is_empty()).collect();
        entry.extras = extras(&draft).map(|(name, hidden, _)| (name.to_owned(), hidden)).collect();
        (entry.favourite, entry.again) = (draft.favourite, draft.again);
        let folder = draft.folder.as_ref().and_then(|id| self.places.iter().position(|place| place.id.as_ref() == Some(id)));
        let places = &self.places;
        entry.places.retain(|at| places[*at].sort != Sort::Folder);
        entry.places.extend(folder);
        self.all[at].draft = Some(draft.begun(entry.id.clone(), String::new()));
    }

    fn does(&mut self, what: Write) -> Option<Id> {
        let of = match what.of() {
            Some(id) => id.clone(),
            None => {
                self.next += 1;
                id(self.next, matches!(what, Write::NewFolder(_)))?
            }
        };
        let at = self.at(&of);
        let place = self.places.iter().position(|place| place.id.as_ref() == Some(&of));
        match what {
            Write::Save(draft) => {
                let at = match draft.id() {
                    Some(_) => at?,
                    // (Before those of the trash, that are the last.)
                    None => {
                        let at = self.entries.iter().position(|one| one.trashed).unwrap_or(self.entries.len());
                        self.entries.insert(at, Entry { id: Some(of.clone()), ..Entry::default() });
                        self.all.insert(at, One { n: 0, draft: None });
                        at
                    }
                };
                self.write(at, draft);
            }
            Write::Favourite { yes, .. } => {
                self.entries[at?].favourite = yes;
                self.edits(at, |draft| draft.favourite = yes);
            }
            Write::Move { to, .. } => {
                let folder = to.as_ref().and_then(|id| self.places.iter().position(|place| place.id.as_ref() == Some(id)));
                let places = &self.places;
                self.entries[at?].places.retain(|at| places[*at].sort != Sort::Folder);
                self.entries[at?].places.extend(folder);
                self.edits(at, |draft| draft.folder = to);
            }
            Write::Trash(_) => {
                let (mut entry, one) = (self.entries.remove(at?), self.all.remove(at?));
                (entry.trashed, entry.fixed) = (true, Some(Fixed::Trashed));
                self.entries.push(entry);
                self.all.push(one);
            }
            Write::Restore(_) => {
                let (mut entry, one) = (self.entries.remove(at?), self.all.remove(at?));
                (entry.trashed, entry.fixed) = (false, fixed(entry.kind));
                self.entries.insert(0, entry);
                self.all.insert(0, one);
            }
            Write::NewFolder(name) => self.places.push(Place { id: Some(of.clone()), sort: Sort::Folder, name: name.text().into(), of: None }),
            Write::NameFolder(_, name) => self.places[place?].name = name.text().into(),
            Write::DropFolder(_) => {
                let gone = place?;
                self.places.remove(gone);
                let after = |at: usize| (at != gone).then_some(at - usize::from(at > gone));
                self.places.iter_mut().for_each(|place| place.of = place.of.and_then(after));
                self.entries.iter_mut().for_each(|one| one.places = one.places.iter().filter_map(|at| after(*at)).collect());
                self.all.iter_mut().filter_map(|one| one.draft.as_mut()).filter(|draft| draft.folder.as_ref() == Some(&of)).for_each(|draft| draft.folder = None);
            }
        }
        Some(of)
    }
}

/// Of these kinds none is edited, here nor in a real one.
pub(super) fn fixed(kind: Kind) -> Option<Fixed> {
    matches!(kind, Kind::Key | Kind::Unread).then_some(Fixed::Kind)
}

fn again(place: &Place) -> Place {
    Place { id: place.id.clone(), name: place.name.clone(), ..*place }
}

/// What a card or an identity has, and the fields of the user's own.
fn extras(draft: &Draft) -> impl Iterator<Item = (&str, bool, &Secret)> {
    let its = draft.lines().iter().filter(|line| ![NAME, NOTES, USER, PASSWORD, CODE, "cardholderName"].contains(&line.part) && !line.text.text().is_empty());
    its.map(|line| (line.shown, line.hidden, &line.text)).chain(draft.fields.iter().map(|own| (own.name.text(), own.sort == Is::Hidden, &own.value)))
}

impl Held for Changed {
    fn entries(&self) -> &[Entry] { &self.entries }

    fn places(&self) -> &[Place] { &self.places }

    fn open(&self, entry: usize, field: Field) -> Option<Secret> {
        let one = self.all.get(entry)?;
        let Some(draft) = &one.draft else { return self.first.open(one.n, field) };
        let text = match field {
            Field::User => &self.entries[entry].user,
            Field::Password => draft.text(PASSWORD),
            Field::Code => draft.text(CODE),
            Field::Notes => draft.text(NOTES),
            Field::Extra(n) => extras(draft).nth(n)?.2.text(),
        };
        (!text.is_empty() || matches!(field, Field::Extra(_))).then(|| Secret::new(text.to_owned()))
    }

    fn draft(&self, entry: usize) -> Result<Draft, Fixed> {
        let (of, one) = self.entries.get(entry).zip(self.all.get(entry)).ok_or(Fixed::Kind)?;
        if let Some(why) = of.fixed {
            return Err(why);
        }
        if let Some(draft) = &one.draft {
            return Ok(draft.copy());
        }
        let mut draft = Draft::new(of.kind, true).ok_or(Fixed::Kind)?;
        let text = |text: &str| Secret::new(text.to_owned());
        draft.set(NAME, text(&of.name));
        for (part, field) in [(USER, Field::User), (PASSWORD, Field::Password), (CODE, Field::Code), (NOTES, Field::Notes)] {
            _ = self.open(entry, field).filter(|_| part != NOTES || of.notes).map(|text| draft.set(part, text));
        }
        draft.sites = of.sites.iter().map(|site| Site::new(text(site))).collect();
        for (n, (name, hidden)) in of.extras.iter().enumerate() {
            let value = self.open(entry, Field::Extra(n)).unwrap_or_else(|| text(""));
            // (Those that its kind has, and the user's own.)
            if let Some(part) = draft.lines().iter().find(|line| line.shown == name).map(|line| line.part) {
                draft.set(part, value);
                continue;
            }
            let mut own = Own::new(if *hidden { Is::Hidden } else { Is::Text });
            (own.name, own.value) = (text(name), value);
            draft.fields.push(own);
        }
        (draft.favourite, draft.again) = (of.favourite, of.again);
        draft.folder = of.places.iter().map(|at| &self.places[*at]).find(|place| place.sort == Sort::Folder).and_then(|place| place.id.clone());
        Ok(draft.begun(of.id.clone(), String::new()))
    }

    fn blank(&self, kind: Kind) -> Option<Draft> {
        Draft::new(kind, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(all: &Changed, name: &str) -> usize {
        all.entries.iter().position(|one| one.name == name).unwrap_or_else(|| panic!("no {name}"))
    }

    fn secret(text: &str) -> Secret {
        Secret::new(text.into())
    }

    /// (What the page is built with has to be as a real one: what was saved is what is read.)
    #[test]
    fn what_is_written_is_there_afterwards() {
        let mut all = Changed::new(40);
        let mut does = |what: Write| {
            let (new, said) = all.after(what);
            all = new.unwrap();
            said.unwrap()
        };
        let mut draft = Changed::new(40).draft(3).unwrap_or_else(|_| panic!());
        assert!(!draft.changed() && draft.text(USER) == "leo.marsh@example.com" && draft.fields.len() == 2);
        draft.set(NAME, secret("The dentist"));
        draft.fields[1].value = secret("9999");
        let of = does(Write::Save(draft));
        let folder = does(Write::NewFolder(secret("New")));
        does(Write::Move { id: of.clone(), to: Some(folder.clone()) });
        does(Write::Favourite { id: of.clone(), yes: true });
        let mut card = Changed::new(1).blank(Kind::Card).unwrap();
        card.set(NAME, secret("Green card"));
        card.set("number", secret("1234"));
        does(Write::Save(card));
        does(Write::NameFolder(folder.clone(), secret("Newer")));
        let first = id(0, false).unwrap();
        does(Write::Trash(first.clone()));
        let (at, card) = (named(&all, "The dentist"), named(&all, "Green card"));
        let draft = all.draft(at).unwrap_or_else(|_| panic!());
        assert!(draft.fields[1].value.text() == "9999" && draft.folder.as_ref() == Some(&folder) && draft.favourite && !draft.changed());
        assert!(all.entries[at].favourite && all.places[*all.entries[at].places.last().unwrap()].name == "Newer" && all.open(at, Field::Extra(1)).is_some_and(|s| s.text() == "9999"));
        assert!(all.entries[card].kind == Kind::Card && all.open(card, Field::Extra(0)).is_some_and(|s| s.text() == "1234"));
        assert!(all.entries.last().unwrap().id.as_ref() == Some(&first) && all.entries.iter().filter(|one| one.trashed).count() == 3 && all.draft(all.entries.len() - 1).is_err());
        // The folder goes, and what was in it stays.
        let (many, all) = (all.entries.len(), all.after(Write::DropFolder(folder)).0.unwrap());
        assert!(all.entries.len() == many && all.entries[at].places.is_empty() && all.draft(at).is_ok_and(|draft| draft.folder.is_none()));
        assert!(all.after(Write::Restore(first.clone())).0.unwrap().entries[0].id.as_ref() == Some(&first));
    }

    #[test]
    fn it_fails_by_its_name() {
        let all = Changed::new(40);
        for (name, fail, there) in [("Offline shop", Fail::Offline, false), ("unsure", Fail::Unsure, false), ("Conflict", Fail::Conflict, true), ("gone", Fail::Gone, true), ("refused", Fail::Refused, false), ("signin", Fail::SignIn, false)] {
            let mut draft = all.draft(1).unwrap_or_else(|_| panic!());
            draft.set(NAME, secret(name));
            let (new, said) = all.after(Write::Save(draft));
            assert!(said == Err(fail) && new.is_some() == there, "{name}");
        }
        assert!(all.wants(&Write::Trash(id(12, false).unwrap())) && !all.wants(&Write::Trash(id(11, false).unwrap())));
    }
}
