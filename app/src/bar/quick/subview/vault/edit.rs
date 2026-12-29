//! An entry that is changed in its place, or a new one: what is written, where the keyboard is, and what became of saving it. How it is laid is
//! [`fields`](super::fields)'s, and what else is done with entries and folders [`order`](super::order)'s.
//!
//! What is typed is as secret as what is in the vault: each line is wiped as it goes, the [`Draft`] is the one there is of it all, and it goes with its vault
//! the moment that one locks. **Nothing is sent but by [`Act::Save`]**, one item each time, and nothing typed is let go of until it is saved or the user says so.
use super::*;
use lumbak_core::vault::draft::{self, ADDRESS, CODE, Clash, Draft, NAME, NOTES, Own, PASSWORD as PASS, SHORT, Site, Sort as Is, VALUE, Wrong};
use lumbak_core::vault::write::Write;
use lumbak_core::vault::{Id, Wrote};

/// Twice there in this time takes a word.
const TWICE: Duration = Duration::from_millis(500);

/// Something of the form that is pressed and not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Put {
    /// The page that makes a password, which comes back with it; and the one that is offered.
    Make,
    Offer,
    /// Another address, or that one no more; and the same of the fields of the user's own.
    Site,
    NoSite(u32),
    Own(Is),
    NoOwn(u32),
    Flag(u32),
    Folder,
    Favourite,
    Again,
    /// Of what was changed here and elsewhere, that one as it was left there.
    Theirs(usize),
}

/// What it is waiting for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Busy {
    No,
    /// The master password is looked at, and then it is saved.
    Checks,
    Saves,
}

pub(super) struct Edit {
    pub vault: u32,
    /// Which one it is. None: a new one.
    pub at: Option<At>,
    /// What there is to save, always as it is written.
    pub draft: Draft,
    lines: Vec<(Slot, Line)>,
    /// Which one each address and each field is, for those left to stay where they are when another goes.
    pub sites: Vec<u32>,
    pub owns: Vec<u32>,
    next: u32,
    /// The line that had the keyboard, while another page is up.
    on: Slot,
    pub shown: Option<Slot>,
    /// What the user went for with something not saved: they are asked; and whether what is lit is to stay.
    pub leaves: Option<(Act, bool)>,
    pub busy: Busy,
    pub fail: Option<Fail>,
    pub wrong: Option<(Slot, &'static str)>,
    /// What was changed elsewhere too, and which time that was.
    pub clashes: Vec<Clash>,
    pub time: u32,
    /// The master password is wanted before it is saved.
    pub asks: bool,
    pub offer: Option<Secret>,
    clicked: Option<(Instant, Slot)>,
    /// The first of the notes' rows that shows.
    pub top: Cell<usize>,
    /// What was searched, that a new one is called to begin with.
    given: Secret,
}

fn own(text: &str) -> Secret {
    Secret::new(text.to_owned())
}

impl Edit {
    fn new(vault: u32, at: Option<At>, draft: Draft) -> Edit {
        let mut edit = Edit { vault, at, draft, lines: Vec::new(), sites: Vec::new(), owns: Vec::new(), next: 0, on: Slot::Part(0), shown: None, leaves: None, busy: Busy::No, fail: None, wrong: None, clashes: Vec::new(), time: 0, asks: false, offer: None, clicked: None, top: Cell::new(0), given: own("") };
        edit.fills();
        edit
    }

    /// The lines say what the draft does.
    fn fills(&mut self) {
        let draft = &self.draft;
        self.sites = (0..draft.sites.len() as u32).collect();
        self.owns = (0..draft.fields.len() as u32).collect();
        self.next = self.sites.len().max(self.owns.len()) as u32;
        let parts = draft.lines().iter().enumerate().map(|(n, line)| (Slot::Part(n), Line::of(line.text.text(), draft::most(line.part), line.part == NOTES)));
        let sites = draft.sites.iter().zip(&self.sites).map(|(site, id)| (Slot::Site(*id), Line::of(site.address.text(), ADDRESS, false)));
        let fields = draft.fields.iter().zip(&self.owns).flat_map(|(one, id)| [(Slot::Named(*id), Line::of(one.name.text(), SHORT, false)), (Slot::Own(*id), Line::of(one.value.text(), VALUE, false))]);
        self.lines = parts.chain(sites).chain(fields).collect();
    }

    pub fn line(&self, slot: Slot) -> Option<&Line> {
        self.lines.iter().find(|(of, _)| *of == slot).map(|(_, line)| line)
    }

    pub fn line_mut(&mut self, slot: Slot) -> Option<&mut Line> {
        self.lines.iter_mut().find(|(of, _)| *of == slot).map(|(_, line)| line)
    }

    pub fn part(&self, part: &str) -> Option<Slot> {
        self.draft.lines().iter().position(|line| line.part == part).map(Slot::Part)
    }

    /// The part that line is, as the format calls it.
    pub fn part_of(&self, slot: Slot) -> Option<&'static str> {
        match slot {
            Slot::Part(n) => self.draft.lines().get(n).map(|line| line.part),
            _ => None,
        }
    }

    pub fn own(&self, id: u32) -> Option<&Own> {
        self.draft.fields.get(self.owns.iter().position(|of| *of == id)?)
    }

    /// It is a dot for each letter until it is asked for.
    pub fn hides(&self, slot: Slot) -> bool {
        match slot {
            Slot::Part(n) => self.draft.lines().get(n).is_none_or(|line| line.hidden),
            Slot::Own(id) => self.own(id).is_none_or(|own| own.sort != Is::Text),
            _ => false,
        }
    }

    /// Where the keyboard stops, down the form.
    pub fn stops(&self) -> Vec<Slot> {
        let put = Slot::Press;
        let mut all = Vec::new();
        let login = self.draft.kind() == Of::Login;
        for (n, line) in self.draft.lines().iter().enumerate() {
            if line.part == NOTES && login {
                all.extend(self.sites.iter().map(|id| Slot::Site(*id)));
                all.push(put(Put::Site));
            }
            all.push(Slot::Part(n));
            if line.part == PASS && self.offers() {
                all.push(put(Put::Offer));
            }
        }
        for (id, field) in self.owns.iter().zip(&self.draft.fields).filter(|(_, field)| field.sort != Is::Stays) {
            all.extend([Slot::Named(*id), if field.sort == Is::Flag { put(Put::Flag(*id)) } else { Slot::Own(*id) }]);
        }
        all.extend([Put::Own(Is::Text), Put::Own(Is::Hidden), Put::Own(Is::Flag), Put::Folder, Put::Favourite, Put::Again].map(put));
        if self.asks {
            all.push(Slot::Master);
        }
        all
    }

    /// Something in it was written by the user, and not only put there for them.
    fn has_theirs(&self) -> bool {
        let mut rest = self.draft.copy();
        if rest.id().is_none() && rest.text(NAME) == self.given.text() {
            rest.set(NAME, own(""));
        }
        rest.changed()
    }

    /// The password made for a new one is offered while there is none.
    pub fn offers(&self) -> bool {
        self.offer.is_some() && self.draft.text(PASS).is_empty()
    }

    /// What is written there is what there is to save.
    fn keeps(&mut self, slot: Slot) {
        let Some(text) = self.line(slot).map(|line| own(line.text())) else { return };
        let at = |all: &[u32], id| all.iter().position(|of| *of == id);
        match slot {
            Slot::Part(_) => _ = self.part_of(slot).map(|part| self.draft.set(part, text)),
            Slot::Site(id) => _ = at(&self.sites, id).map(|n| self.draft.sites[n].address = text),
            Slot::Named(id) => _ = at(&self.owns, id).map(|n| self.draft.fields[n].name = text),
            Slot::Own(id) => _ = at(&self.owns, id).map(|n| self.draft.fields[n].value = text),
            _ => return,
        }
        self.wrong = self.wrong.filter(|(of, _)| *of != slot);
        self.hushes();
    }

    /// What failed was read, for something is done about it. (That there are two of it is said until it is saved.)
    fn hushes(&mut self) {
        self.fail = self.fail.filter(|fail| matches!(fail, Fail::Conflict | Fail::Gone | Fail::Again));
    }

    /// What a line says, by who isn't typing.
    fn writes(&mut self, slot: Slot, text: &str) {
        if let Some(line) = self.line_mut(slot) {
            line.clear();
            line.paste(text);
        }
        self.keeps(slot);
    }

    /// The first thing that doesn't let it be saved, and why.
    fn stopped(&self) -> Option<(Slot, &'static str)> {
        let say = crate::say::<&'static str>;
        let long = say("This is longer than Bitwarden takes.", "Esto es más largo de lo que admite Bitwarden.");
        let is = |part: &str| (self.draft.text(part) != self.draft.was().text(part)).then(|| self.draft.text(part)).filter(|text| !text.is_empty());
        match self.draft.wrong() {
            Some(Wrong::NoName) => return Some((Slot::Part(0), say("It needs a name.", "Le falta un nombre."))),
            Some(Wrong::Line(n)) => return Some((Slot::Part(n), long)),
            Some(Wrong::Site(n)) => return Some((Slot::Site(*self.sites.get(n)?), long)),
            Some(Wrong::Field(n)) => return Some((if self.draft.fields[n].name.text().len() > self.draft.fields[n].value.text().len() { Slot::Named(self.owns[n]) } else { Slot::Own(self.owns[n]) }, long)),
            Some(Wrong::TooMany) => return Some((Slot::Press(Put::Site), say("That's more than can be kept in one. Take some away.", "Son más de los que caben en una. Quita alguno."))),
            None => {}
        }
        // (What reads a key skips what has no place in one. Here it is somebody's slip.)
        let slip = |text: &str| !text.contains("://") && !text.bytes().all(|b| matches!(b, b'A'..=b'Z' | b'a'..=b'z' | b'2'..=b'7' | b' ' | b'-' | b'='));
        if is(CODE).is_some_and(|text| slip(text.trim()) || lumbak_core::vault::totp::Codes::read(text).is_none()) {
            return Some((self.part(CODE)?, say("No codes come out of this. Paste the key, or the address that starts with otpauth://", "De esto no salen códigos. Pega la clave, o la dirección que empieza por otpauth://")));
        }
        if is("expMonth").is_some_and(|text| !matches!(text.parse(), Ok(1..=12))) {
            return Some((self.part("expMonth")?, say("Write the month as a number, from 1 to 12.", "Escribe el mes con un número, del 1 al 12.")));
        }
        None
    }

    /// The month and the brand of a card as every program of Bitwarden's reads them.
    fn tidies(&mut self) {
        const BRANDS: [(&str, &str); 11] = [("visa", "Visa"), ("mastercard", "Mastercard"), ("american express", "Amex"), ("amex", "Amex"), ("discover", "Discover"), ("diners club", "Diners Club"), ("jcb", "JCB"), ("maestro", "Maestro"), ("unionpay", "UnionPay"), ("rupay", "RuPay"), ("other", "Other")];
        let (month, brand) = (self.draft.text("expMonth").trim(), self.draft.text("brand").trim().to_lowercase());
        let month = month.trim_start_matches('0').to_owned();
        let brand = BRANDS.iter().find(|(is, _)| *is == brand).map(|(_, name)| *name);
        for (part, text) in [("expMonth", Some(&month[..])), ("brand", brand)] {
            if let (Some(slot), Some(text)) = (self.part(part), text.filter(|text| self.draft.text(part) != self.draft.was().text(part) && self.draft.text(part) != *text)) {
                self.writes(slot, text);
            }
        }
    }
}

impl Desk {
    /// The page is an entry that is being written.
    pub(super) fn edits(&self) -> bool {
        self.edit.is_some() && self.page == Page::Item && !self.barred()
    }

    /// There is something the user wrote that is nowhere else.
    pub(super) fn unsaved(&self) -> bool {
        self.edit.as_ref().is_some_and(|edit| edit.busy != Busy::No || edit.has_theirs())
    }

    /// That entry is changed from here on, if it can be; first with its master password, if it asks for it.
    pub(super) fn begins(&mut self, at: At) {
        if self.page != Page::Item || self.open.is_none_or(|open| open.at != at) {
            self.opened(at);
        }
        if self.barred() {
            self.open = self.open.map(|open| Opened { wants: Some(Act::Edit), ..open });
            return;
        }
        let Some(Ok(draft)) = self.held(at.vault).map(|held| held.draft(at.entry)) else { return };
        self.starts(Edit::new(at.vault, Some(at), draft));
    }

    /// A new one of that kind: with the name that was searched for, if nothing has it; and for a login, a password that is only offered.
    pub(super) fn begins_new(&mut self, kind: Of) {
        let vault = self.home();
        let Some(draft) = self.held(vault).and_then(|held| held.blank(kind)) else { return };
        let mut edit = Edit::new(vault, None, draft);
        if self.found.is_empty() && !self.index.is_empty() {
            edit.writes(Slot::Part(0), self.query.text().trim());
            edit.given = own(self.query.text().trim());
        }
        if kind == Of::Login {
            edit.offer = fresh();
            edit.draft.sites.push(Site::new(own("")));
            edit.fills();
        }
        self.open = None;
        self.starts(edit);
        self.turn(Page::Item);
    }

    fn starts(&mut self, edit: Edit) {
        (self.shown, self.copied, self.notice) = (None, None, None);
        self.form.on = edit.on;
        self.edit = Some(edit);
    }

    /// The vault a new thing goes to: the one chosen, or the first there is.
    pub(super) fn home(&self) -> u32 {
        let mut all = self.mine().filter(|one| one.held.is_some()).map(|one| one.id);
        let first = all.next().unwrap_or(0);
        if self.held(self.into).is_some() { self.into } else { first }
    }

    /// What the user does that has no place for what is being written.
    pub(super) fn leaves_it(&self, act: Act) -> bool {
        let Some(edit) = &self.edit else { return false };
        let other = |at: At| edit.at.is_none_or(|own| own.tag != at.tag);
        match act {
            Act::Row(_) | Act::See(_) | Act::Slot(Slot::Search) | Act::Vaults | Act::Add | Act::Lock | Act::New | Act::Kind(_) | Act::Folders | Act::Move(_) | Act::Star(_) | Act::Trash(_) | Act::Restore(_) | Act::EditOf(_) | Act::Forget(_) => true,
            Act::Make => self.page != Page::Make,
            Act::Open(id) => id != edit.vault,
            Act::Shelf(_) => self.cols != Cols::Three,
            Act::Take(at, field) => field != Field::User && other(at) && self.entry(at).is_some_and(|entry| entry.again),
            _ => false,
        }
    }

    /// The user goes for that. False: there is something not saved, and they are asked.
    pub(super) fn may_leave(&mut self, act: Act) -> bool {
        if self.unsaved() {
            if self.page != Page::Item {
                self.turn(Page::Item);
            }
            if let Some(edit) = self.edit.as_mut().filter(|edit| edit.busy == Busy::No) {
                edit.leaves = Some((act, true));
            }
            return false;
        }
        self.edit = None;
        true
    }

    /// What was written is let go of. What the user went for, if it is more than going back.
    pub(super) fn drops(&mut self) -> Option<Act> {
        let act = self.edit.take().and_then(|edit| edit.leaves).map(|leaves| leaves.0);
        if self.open.is_none() { self.turn(Page::List) } else { self.place() }
        act.filter(|act| *act != Act::Back)
    }

    /// To what was before, of an entry that is being written. False: it is none.
    pub(super) fn edit_back(&mut self) -> bool {
        let page = self.page;
        let Some(edit) = &mut self.edit else { return false };
        match page {
            Page::Make | Page::Folders => self.turn(Page::Item),
            Page::Item if edit.leaves.take().is_some() || edit.busy != Busy::No => {}
            Page::Item => {
                if self.may_leave(Act::Back) {
                    self.drops();
                }
            }
            _ => return false,
        }
        true
    }

    /// It is saved, if it can be: with the user's own press, and only this one.
    pub(super) fn saves(&mut self, vaults: &mut dyn Holds) {
        let Some(edit) = self.edit.as_mut().filter(|edit| edit.busy == Busy::No) else { return };
        edit.leaves = None;
        if edit.draft.id().is_some() && !edit.draft.changed() {
            self.drops();
            return;
        }
        edit.tidies();
        edit.wrong = edit.stopped();
        if let Some((slot, _)) = edit.wrong {
            (self.form.on, self.shakes, self.seeks) = (slot, Some(slot), true);
            return;
        }
        let (vault, ask) = if !edit.asks {
            edit.busy = Busy::Saves;
            (edit.vault, Ask::Write(Write::Save(edit.draft.copy())))
        } else if self.form.master.text().is_empty() {
            (self.form.on, self.shakes) = (Slot::Master, Some(Slot::Master));
            return;
        } else {
            edit.busy = Busy::Checks;
            (edit.vault, Ask::Check(taken(&mut self.form.master)))
        };
        edit.fail = None;
        vaults.asks(vault, ask, None);
    }

    /// The vaults were told anew: what became of what was asked for.
    pub(super) fn edit_hears(&mut self) {
        let index = &self.index;
        let Some(edit) = &mut self.edit else { return };
        edit.at = edit.at.and_then(|at| index.still(at));
        let Some(one) = self.told.iter().find(|one| one.id == edit.vault).filter(|one| one.held.is_some()) else {
            // (Its vault is locked: what was written goes with it.)
            self.edit = None;
            return;
        };
        if edit.fail == Some(Fail::SignIn) && matches!(one.stage, Stage::Open { sign_in: false, .. }) {
            edit.fail = None;
        }
        // (What there is to be sent hasn't been yet.)
        if self.sends.is_some() {
            return;
        }
        let (stage, checked, wrote, fail) = (one.stage, one.checked, one.wrote.clone(), one.fail);
        match (edit.busy, wrote) {
            (Busy::Checks, _) if stage == Stage::Working => {}
            (Busy::Checks, _) if checked => {
                (edit.asks, edit.busy) = (false, Busy::Saves);
                self.sends = Some((edit.vault, Write::Save(edit.draft.copy())));
                if self.form.on == Slot::Master {
                    self.form.on = Slot::Part(0);
                }
            }
            (Busy::Checks, _) => {
                (edit.busy, edit.fail) = (Busy::No, fail.or(Some(Fail::Wrong)));
                (self.form.on, self.shakes) = (Slot::Master, Some(Slot::Master));
            }
            (Busy::No, _) | (Busy::Saves, Wrote::Saving) => {}
            (Busy::Saves, Wrote::Saved(id)) => {
                let (vault, id) = (edit.vault, id.or_else(|| edit.draft.id().cloned()));
                self.edit = None;
                self.open = id.and_then(|id| self.by_id(vault, &id)).map(|at| Opened { at, passed: true, wants: None, asks: false });
                self.notes(Noted::Saved, None);
            }
            (Busy::Saves, wrote) => {
                let fail = if let Wrote::Not(fail) = wrote { fail } else { Fail::Offline };
                (edit.busy, edit.fail) = (Busy::No, Some(fail));
                let vault = edit.vault;
                match fail {
                    Fail::Again => {
                        edit.asks = true;
                        self.form.on = Slot::Master;
                    }
                    Fail::Gone => (edit.at, self.open) = (None, None),
                    Fail::Conflict => {
                        let fresh = edit.draft.id().cloned().and_then(|id| self.by_id(vault, &id)).and_then(|at| self.held(vault)?.draft(at.entry).ok());
                        self.n += 1;
                        if let (Some(edit), Some(fresh)) = (&mut self.edit, fresh) {
                            (edit.draft, edit.clashes) = edit.draft.onto(fresh);
                            edit.time = self.n;
                            edit.fills();
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// The entry that has that number.
    pub(super) fn by_id(&self, vault: u32, id: &Id) -> Option<At> {
        let entries = self.held(vault)?.entries();
        let entry = entries.iter().position(|one| one.id.as_ref() == Some(id))?;
        Some(At { vault, entry, tag: find::tag(vault, &entries[entry], &SEED) })
    }

    /// The master password is to be written before it is saved.
    pub(super) fn asks_master(&self) -> bool {
        self.edits() && self.edit.as_ref().is_some_and(|edit| edit.asks && edit.leaves.is_none())
    }

    /// It is there no more: all that was written is a new one.
    pub(super) fn as_new(&mut self) {
        if let Some(edit) = &mut self.edit {
            edit.draft = edit.draft.anew();
            (edit.fail, edit.clashes) = (None, Vec::new());
            edit.fills();
        }
    }

    /// Something of the form was pressed.
    pub(super) fn puts(&mut self, put: Put) {
        let on = self.form.on;
        let Some(edit) = self.edit.as_mut().filter(|edit| edit.busy == Busy::No) else { return };
        edit.hushes();
        let mut to = Slot::Press(put);
        match put {
            Put::Make => {
                self.form.on = edit.part(PASS).unwrap_or(on);
                self.turn(Page::Make);
                making::only_secrets();
                return self.makes();
            }
            Put::Folder => {
                (self.form.on, self.naming, self.picked) = (to, None, usize::MAX);
                return self.turn(Page::Folders);
            }
            Put::Offer => {
                let slot = edit.part(PASS).unwrap_or(on);
                if let Some(made) = edit.offer.take() {
                    edit.writes(slot, made.text());
                }
                to = slot;
            }
            Put::Site => {
                edit.next += 1;
                edit.sites.push(edit.next);
                edit.draft.sites.push(Site::new(own("")));
                to = Slot::Site(edit.next);
                edit.lines.push((to, Line::of("", ADDRESS, false)));
            }
            Put::Own(sort) => {
                edit.next += 1;
                edit.owns.push(edit.next);
                edit.draft.fields.push(Own::new(sort));
                to = Slot::Named(edit.next);
                edit.lines.extend([(to, Line::of("", SHORT, false)), (Slot::Own(edit.next), Line::of("", VALUE, false))]);
            }
            Put::NoSite(id) => {
                if let Some(n) = edit.sites.iter().position(|of| *of == id) {
                    edit.sites.remove(n);
                    edit.draft.sites.remove(n);
                }
                edit.lines.retain(|(slot, _)| *slot != Slot::Site(id));
                to = Slot::Press(Put::Site);
            }
            Put::NoOwn(id) => {
                if let Some(n) = edit.owns.iter().position(|of| *of == id) {
                    edit.owns.remove(n);
                    edit.draft.fields.remove(n);
                }
                edit.lines.retain(|(slot, _)| ![Slot::Named(id), Slot::Own(id)].contains(slot));
                to = Slot::Press(Put::Own(Is::Text));
            }
            Put::Flag(id) => {
                if let Some(n) = edit.owns.iter().position(|of| *of == id) {
                    let on = edit.draft.fields[n].value.text() == "true";
                    edit.draft.fields[n].value = own(if on { "false" } else { "true" });
                }
            }
            Put::Favourite => edit.draft.favourite = !edit.draft.favourite,
            Put::Again => edit.draft.again = !edit.draft.again,
            Put::Theirs(n) => {
                to = on;
                if n < edit.clashes.len() {
                    let was = edit.draft.was().copy();
                    match edit.clashes.remove(n) {
                        Clash::Line(part) => _ = edit.draft.set(part, own(was.text(part))),
                        Clash::Sites => edit.draft.sites = was.sites,
                        Clash::Fields => edit.draft.fields = was.fields,
                    }
                    edit.fills();
                    self.n += 1;
                    edit.time = self.n;
                }
            }
        }
        self.form.on = to;
        // (Only what is somewhere else is gone for.)
        self.seeks |= !matches!(put, Put::Flag(_) | Put::Favourite | Put::Again | Put::Theirs(_) | Put::NoSite(_) | Put::NoOwn(_));
    }

    /// What was made is the password, and back.
    pub(super) fn takes_made(&mut self) {
        if let (Some(edit), Some((made, _))) = (&mut self.edit, &self.made)
            && let Some(slot) = edit.part(PASS)
        {
            edit.writes(slot, made.text());
            edit.on = slot;
            self.turn(Page::Item);
        }
    }

    /// The line with the keyboard says something else.
    pub(super) fn edit_typed(&mut self) {
        let on = self.form.on;
        self.seeks = true;
        if let Some(edit) = &mut self.edit {
            if on == Slot::Master { edit.fail = None } else { edit.keeps(on) }
        }
    }

    /// What is written there is seen, or not any more.
    pub(super) fn edit_shows(&mut self, slot: Slot) {
        if let Some(edit) = &mut self.edit {
            edit.shown = if edit.shown == Some(slot) { None } else { Some(slot) };
        }
    }

    /// The page is another, or the form again: the keyboard is where it was.
    pub(super) fn edit_goes(&mut self) {
        let on = self.form.on;
        if let Some(edit) = self.edit.as_mut().filter(|_| self.page == Page::Item && on != Slot::Search) {
            edit.on = on;
        }
    }

    /// Back at the form: the keyboard is where it was.
    pub(super) fn edit_returns(&mut self) {
        if let Some(edit) = &self.edit {
            self.form.on = edit.on;
        }
    }

    /// The panel goes with something not saved: that stays, for as long as its vault is open.
    pub(super) fn edit_stays(&mut self) -> Option<Edit> {
        let on = self.form.on;
        self.edit.take().filter(|edit| edit.busy != Busy::No || edit.has_theirs()).map(|edit| Edit { on, shown: None, leaves: None, ..edit })
    }

    /// What of that folder's name the draft goes to, in the place of what it had.
    pub(super) fn edit_moves(&mut self, to: Option<Id>) {
        if let Some(edit) = &mut self.edit {
            edit.draft.folder = to;
        }
        self.turn(Page::Item);
    }
}

/// A password as the last one was made, or as they are to begin with.
fn fresh() -> Option<Secret> {
    let recipe = recipe();
    Recipe { what: if recipe.what == What::Name { What::Password } else { recipe.what }, ..recipe }.make("", lumbak_platform::cng::random)
}

impl Bar {
    /// The pointer went to a line of the form: its caret goes there, and a second time takes the word.
    pub(super) fn vault_points(&mut self, slot: Slot) {
        let Some((x, y)) = self.pointer.zip(self.quick_spot(Spot::Vault(Act::Slot(slot)))).map(|((x, y), at)| (x - at.x, self.cut_above(at) + y - at.y)) else { return };
        let desk = &self.quick.vault;
        let Some((edit, line)) = desk.edit.as_ref().and_then(|edit| Some((edit, edit.line(slot)?))) else { return };
        let x = x - self.px(fields::PAD);
        let at = if edit.part_of(slot) == Some(NOTES) {
            self.letter_at(edit, line, x, y)
        } else {
            // (The name is written bigger there.)
            let size = if edit.part_of(slot) == Some(NAME) { fields::SMALLER } else { 1.0 };
            let seen = if edit.hides(slot) && edit.shown != Some(slot) { Some(line.masked()) } else { None };
            let dot = "•".len();
            crate::bar::start::letter(&self.face, seen.as_ref().unwrap_or(line), x * size).map(|at| if seen.is_some() { line.text().char_indices().nth(at / dot).map_or(line.text().len(), |c| c.0) } else { at })
        };
        let (Ok(at), Some(edit)) = (at, &mut self.quick.vault.edit) else { return };
        let twice = edit.clicked.take().is_some_and(|(when, of)| of == slot && when.elapsed() < TWICE);
        // (Where the words of what is hidden are is nobody's business.)
        let hidden = edit.hides(slot) && edit.shown != Some(slot);
        if let Some(line) = edit.line_mut(slot) {
            match twice {
                true if hidden => _ = line.typed(1),
                true => _ = line.word(at),
                false => _ = line.point(at, false),
            }
        }
        if !twice {
            edit.clicked = Some((Instant::now(), slot));
        }
    }

    /// The caret goes a row up or down in the notes, if it is there. False: there is none, or it was the last.
    pub(super) fn vault_climbs(&mut self, down: bool, keeps: bool) -> bool {
        let desk = &self.quick.vault;
        let Some((slot, edit)) = desk.edit.as_ref().map(|edit| (desk.form.on, edit)).filter(|(slot, edit)| edit.part_of(*slot) == Some(NOTES)) else { return false };
        let Some(line) = edit.line(slot) else { return false };
        let rows = self.notes_rows(line);
        let row = fields::row_of(&rows, line.caret());
        let (true, Some(to)) = (down || row > 0, rows.get(if down { row + 1 } else { row.saturating_sub(1) })) else { return keeps };
        let x = self.face.measure(&line.text()[rows[row].from..line.caret()]).map_or(0.0, |size| size.0);
        let at = to.from + crate::bar::start::letter(&self.face, &Line::of(line.text()[to.from..to.to].trim_end_matches('\n'), 0, false), x).unwrap_or(0);
        if let Some(line) = self.quick.vault.edit.as_mut().and_then(|edit| edit.line_mut(slot)) {
            line.point(at, keeps);
        }
        self.quick.vault.seeks = true;
        true
    }
}
