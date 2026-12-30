//! What can be done with an entry, in the program's own menu: by the right button on its row or anywhere on its page, and by the keyboard's
//! menu key. Only what that entry has; and one that asks for the master password again asks for it here too.
use super::*;
use crate::bar::apps::menu::{self, About, Of, Offer};

/// The most of an entry's own fields and websites that are offered: past that, its page has them all.
const FIELDS: usize = 4;
const SITES: usize = 3;

/// What is done with what is selected in a line, or with all of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Text {
    Cut,
    Copy,
    Paste,
    All,
}

impl Bar {
    /// The menu of a line to write in: the one under the pointer, or the one that has the keyboard. False: there is none there.
    fn vault_line_menu(&mut self, engine: &Engine, painter: &Painter, beneath: Option<Hit>, point: Option<(f32, f32)>) -> Result<bool> {
        let desk = &mut self.quick.vault;
        let slots = desk.slots();
        let slot = match beneath {
            Some(Hit::Quick(Spot::Vault(Act::Slot(slot)), _)) => slot,
            // (The search has the keyboard all the time: there the menu's key is for the entry that is chosen.)
            None if point.is_none() && desk.form.on != Slot::Search => desk.form.on,
            _ => return Ok(false),
        };
        if matches!(slot, Slot::Press(_)) || !slots.contains(&slot) || desk.works() {
            return Ok(false);
        }
        desk.form.on = slot;
        let Some(name) = self.vault_slot_name(slot) else { return Ok(false) };
        let offers = self.quick.vault.line_offers(slot);
        let point = point.or_else(|| self.quick_spot(Spot::Vault(Act::Slot(slot))).map(|of| (of.x + of.w / 2.0, of.y + of.h / 2.0)));
        let about = About { on: Hit::Quick(Spot::Vault(Act::Slot(slot)), 0.0), name: name.text(), of: Of::Offers(&offers) };
        self.menu(engine, painter, point.unwrap_or_default(), Some(&about)).map(|()| true)
    }

    /// The menu of the entry there: of the row under it, or of the open one; and with no place (the keyboard), of the one chosen. False: there is
    /// none there.
    pub fn vault_menu(&mut self, engine: &Engine, painter: &Painter, beneath: Option<Hit>, point: Option<(f32, f32)>) -> Result<bool> {
        if !self.vaulting() {
            return Ok(false);
        }
        if self.vault_line_menu(engine, painter, beneath, point)? {
            return Ok(true);
        }
        let desk = &mut self.quick.vault;
        // (What is being written has no other menu than its lines'.)
        let written = desk.edits();
        let row = match (desk.page, beneath) {
            (_, Some(Hit::Quick(Spot::Vault(Act::Row(n)), _))) => Some(n),
            (Page::List, None) if point.is_none() => Some(desk.chosen),
            _ => None,
        };
        let at = match (row, desk.open) {
            (Some(row), _) => desk.found.get(row).map(|found| found.1),
            (None, Some(open)) if desk.page == Page::Item && !written && (point.is_none() || matches!(beneath, Some(Hit::Quick(..) | Hit::System)) && !matches!(beneath, Some(Hit::Quick(Spot::Vault(Act::Shelf(_)), _)))) => Some(open.at),
            _ => None,
        };
        let Some((at, (name, offers))) = at.and_then(|at| Some((at, desk.offers(at)?))) else { return Ok(false) };
        // (It is seen which row it is of.)
        if let Some(row) = row {
            desk.chosen = row;
        }
        let point = point.or_else(|| {
            let key = Spot::Vault(row.map_or(Act::Back, Act::Row));
            let of = self.quick_spot(key).unwrap_or_else(|| self.panel_at(Panel::Quick));
            Some((of.x + of.w / 2.0, of.y + of.h.min(self.px(page::SEARCH)) / 2.0))
        });
        let about = About { on: Hit::Quick(Spot::Vault(Act::See(at)), 0.0), name: name.text(), of: Of::Offers(&offers) };
        self.menu(engine, painter, point.unwrap_or_default(), Some(&about)).map(|()| true)
    }

    /// The menu was of an entry that is there no more, its vault locked; or that may not be as it was.
    pub(in crate::bar::quick::subview) fn vault_menu_ends(&mut self) -> Result<()> {
        // (Or the vaults were brought again: a field or a website is told by its place, which may be another's now.)
        let moved = std::mem::take(&mut self.quick.vault.moved);
        let (index, slots) = (&self.quick.vault.index, self.quick.vault.slots());
        let gone = |act: &menu::Act| matches!(act, menu::Act::Vault(Act::See(at) | Act::Take(at, _) | Act::Visit(at, _) | Act::Star(at) | Act::Move(at) | Act::Trash(at) | Act::Restore(at) | Act::EditOf(at)) if moved || index.still(*at).is_none())
            || matches!(act, menu::Act::Vault(Act::Words(slot, _) | Act::Shows(slot)) if !slots.contains(slot));
        if self.acts().iter().any(|(act, _)| gone(act)) { self.menu_away() } else { Ok(()) }
    }
}

impl Desk {
    fn line_offers(&self, slot: Slot) -> Vec<Vec<Offer>> {
        let say = crate::say::<&'static str>;
        let offer = |act: Act, sign, name: &str| Offer { act: menu::Act::Vault(act), sign, name: name.into() };
        let (line, edit) = (self.line(slot), self.edit.as_ref().filter(|_| self.edits()));
        // (A master password, or a key, is only taken.)
        let gives = !line.text().is_empty() && (line.is_kept() || !line.is_secret());
        let mut words = Vec::new();
        if gives {
            words.extend([offer(Act::Words(slot, Text::Cut), "\u{E8C6}", say("Cut", "Cortar")), offer(Act::Words(slot, Text::Copy), "\u{E8C8}", say("Copy", "Copiar"))]);
        }
        words.push(offer(Act::Words(slot, Text::Paste), "\u{E77F}", say("Paste", "Pegar")));
        if !line.text().is_empty() {
            words.push(offer(Act::Words(slot, Text::All), "\u{E8B3}", say("Select all", "Seleccionar todo")));
        }
        let mut own = Vec::new();
        if let Some(edit) = edit {
            if edit.hides(slot) {
                own.push(if edit.shown == Some(slot) { offer(Act::Shows(slot), "\u{ED1A}", say("Hide", "Ocultar")) } else { offer(Act::Shows(slot), "\u{E7B3}", say("Show", "Mostrar")) });
            }
            if edit.part_of(slot) == Some(lumbak_core::vault::draft::PASSWORD) {
                own.push(offer(Act::Put(Put::Make), "\u{E8B1}", say("Make a password…", "Crear una contraseña…")));
            }
            match slot {
                Slot::Site(id) => own.push(offer(Act::Put(Put::NoSite(id)), "\u{E711}", say("Remove this website", "Quitar este sitio web"))),
                Slot::Named(id) | Slot::Own(id) => own.push(offer(Act::Put(Put::NoOwn(id)), "\u{E711}", say("Remove this field", "Quitar este campo"))),
                _ => {}
            }
        }
        [words, own].into_iter().filter(|group| !group.is_empty()).collect()
    }

    /// The menu's, and the keyboard's: what is selected, or else all of it. (What was pasted comes later, and by the bar.)
    pub(super) fn words(&mut self, slot: Slot, what: Text) {
        let hides = self.edit.as_ref().is_some_and(|edit| edit.hides(slot));
        if !self.slots().contains(&slot) {
            return;
        }
        self.form.on = slot;
        let Some(line) = self.writes().filter(|line| line.is_kept() || !line.is_secret()) else {
            // (Nothing of it is given out, but all of it may be selected.)
            if what == Text::All {
                _ = self.writes().map(|line| line.typed(1));
            }
            return;
        };
        if what == Text::All || line.selection().is_empty() {
            line.typed(1);
        }
        let gone = match what {
            Text::Copy => Some(Secret::new(line.chosen().to_owned())),
            Text::Cut => line.cut().map(Secret::new),
            Text::Paste | Text::All => None,
        };
        if let Some(gone) = gone.filter(|gone| !gone.text().is_empty()) {
            copies(gone, hides);
        }
        if what == Text::Cut {
            self.typed();
        }
    }

    /// What it is called and what is done with it: with what it keeps, if it may be told; with where it is used; and seeing it all.
    fn offers(&self, at: At) -> Option<(Secret, Vec<Vec<Offer>>)> {
        let entry = self.entry(at)?;
        let say = crate::say::<&'static str>;
        let offer = |act: Act, sign, name: String| Offer { act: menu::Act::Vault(act), sign, name };
        // (Written once, in the language there is, and where it stays: it is wiped with the offer.)
        let with = |before: &str, name: &str, after: &str| [before, name, after].concat();
        let open = self.open.filter(|open| self.page == Page::Item && open.at == at);
        // (What it has of its own says something of it: only once it is known that it is the user.)
        let told = !entry.again || open.is_some_and(|open| open.passed);
        let mut keeps = Vec::new();
        for (there, field, sign, name) in [
            (!entry.user.is_empty(), Field::User, "\u{E77B}", say("Copy user", "Copiar usuario")),
            (entry.password, Field::Password, "\u{E8D7}", say("Copy password", "Copiar contraseña")),
            (entry.code, Field::Code, "\u{E916}", say("Copy code", "Copiar código")),
        ] {
            if there {
                keeps.push(offer(Act::Take(at, field), sign, name.into()));
            }
        }
        if told {
            for (n, (name, _)) in entry.extras.iter().enumerate().take(FIELDS) {
                keeps.push(offer(Act::Take(at, Field::Extra(n)), "\u{E8C8}", with(say("Copy “", "Copiar «"), page::own_name(name, entry), say("”", "»"))));
            }
            if entry.notes {
                keeps.push(offer(Act::Take(at, Field::Notes), "\u{E70B}", say("Copy notes", "Copiar notas").into()));
            }
        }
        // (What it is and where, once it may be changed; and of one in the bin, only that it comes back.)
        let mut orders = Vec::new();
        if entry.trashed && entry.id.is_some() {
            orders.push(offer(Act::Restore(at), "\u{E7A7}", say("Take out of the bin", "Sacar de la papelera").into()));
        } else if entry.fixed.is_none() {
            orders.push(offer(Act::EditOf(at), super::order::PENCIL, say("Edit", "Editar").into()));
            orders.push(if entry.favourite { offer(Act::Star(at), "\u{E8D9}", say("Take out of favourites", "Quitar de favoritas").into()) } else { offer(Act::Star(at), "\u{E734}", say("Add to favourites", "Añadir a favoritas").into()) });
            orders.push(offer(Act::Move(at), super::order::FOLDER, say("Move to a folder…", "Mover a una carpeta…").into()));
            orders.push(offer(Act::Trash(at), super::order::BIN, say("Move to the bin", "Mover a la papelera").into()));
        }
        let pages: Vec<(usize, &str)> = entry.sites.iter().enumerate().filter(|(_, site)| find::page(site).is_some()).map(|(n, site)| (n, find::host(site))).take(SITES).collect();
        let mut opens: Vec<Offer> = pages.iter().map(|(n, host)| {
            let name = if pages.len() == 1 { say("Open the website", "Abrir el sitio web").into() } else { with(say("Open ", "Abrir "), host, "") };
            offer(Act::Visit(at, *n), AWAY, name)
        }).collect();
        if open.is_none() {
            opens.push(offer(Act::See(at), "\u{E946}", say("Show details", "Ver detalles").into()));
        }
        let all: Vec<Vec<Offer>> = [keeps, opens, orders].into_iter().filter(|group| !group.is_empty()).collect();
        (!all.is_empty()).then(|| (Secret::new(entry.name.clone()), all))
    }

    /// The menu's: of that entry, wherever it is by now, and never of another.
    pub(super) fn offered(&mut self, act: Act) -> Asked {
        let (Act::See(was) | Act::Take(was, _) | Act::Visit(was, _)) = act else { return Asked::Nothing };
        let Some(at) = self.index.still(was) else { return Asked::Nothing };
        let open = self.page == Page::Item && self.open.is_some_and(|open| open.at == at);
        match act {
            Act::Take(_, field) if open => self.copy(field),
            // (It asks for the master password on its own page.)
            Act::Take(_, field) if field != Field::User && self.entry(at).is_some_and(|entry| entry.again) => {
                self.opened(at);
                self.copy(field);
            }
            Act::Take(_, field) => self.copy_of(at, field),
            Act::Visit(_, n) => return self.entry(at).and_then(|entry| find::page(entry.sites.get(n)?)).map_or(Asked::Nothing, Asked::Web),
            _ => self.opened(at),
        }
        Asked::Nothing
    }
}
