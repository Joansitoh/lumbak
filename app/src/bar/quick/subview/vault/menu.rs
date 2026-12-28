//! What can be done with an entry, in the program's own menu: by the right button on its row or anywhere on its page, and by the keyboard's
//! menu key. Only what that entry has; and one that asks for the master password again asks for it here too.
use super::*;
use crate::bar::menu::{self, About, Of, Offer};

/// The most of an entry's own fields and websites that are offered: past that, its page has them all.
const FIELDS: usize = 4;
const SITES: usize = 3;

impl Bar {
    /// The menu of the entry there: of the row under it, or of the open one; and with no place (the keyboard), of the one chosen. False: there is
    /// none there.
    pub fn vault_menu(&mut self, engine: &Engine, painter: &Painter, beneath: Option<Hit>, point: Option<(f32, f32)>) -> Result<bool> {
        if !self.vaulting() {
            return Ok(false);
        }
        let desk = &mut self.quick.vault;
        let row = match (desk.page, beneath) {
            (_, Some(Hit::Quick(Spot::Vault(Act::Row(n)), _))) => Some(n),
            (Page::List, None) if point.is_none() => Some(desk.chosen),
            _ => None,
        };
        let at = match (row, desk.open) {
            (Some(row), _) => desk.found.get(row).map(|found| found.1),
            (None, Some(open)) if desk.page == Page::Item && (point.is_none() || matches!(beneath, Some(Hit::Quick(..) | Hit::System)) && !matches!(beneath, Some(Hit::Quick(Spot::Vault(Act::Shelf(_)), _)))) => Some(open.at),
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
        let index = &self.quick.vault.index;
        let gone = |act: &menu::Act| matches!(act, menu::Act::Vault(Act::See(at) | Act::Take(at, _) | Act::Visit(at, _)) if moved || index.still(*at).is_none());
        if self.acts().iter().any(|(act, _)| gone(act)) { self.menu_away() } else { Ok(()) }
    }
}

impl Desk {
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
                keeps.push(offer(Act::Take(at, Field::Extra(n)), "\u{E8C8}", with(say("Copy “", "Copiar «"), name, say("”", "»"))));
            }
            if entry.notes {
                keeps.push(offer(Act::Take(at, Field::Notes), "\u{E70B}", say("Copy notes", "Copiar notas").into()));
            }
        }
        let pages: Vec<(usize, &str)> = entry.sites.iter().enumerate().filter(|(_, site)| find::page(site).is_some()).map(|(n, site)| (n, find::host(site))).take(SITES).collect();
        let mut opens: Vec<Offer> = pages.iter().map(|(n, host)| {
            let name = if pages.len() == 1 { say("Open the website", "Abrir el sitio web").into() } else { with(say("Open ", "Abrir "), host, "") };
            offer(Act::Visit(at, *n), AWAY, name)
        }).collect();
        if open.is_none() {
            opens.push(offer(Act::See(at), "\u{E946}", say("Show details", "Ver detalles").into()));
        }
        let all: Vec<Vec<Offer>> = [keeps, opens].into_iter().filter(|group| !group.is_empty()).collect();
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
