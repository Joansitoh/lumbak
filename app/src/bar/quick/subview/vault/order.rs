//! What is done with whole entries and with folders: a new one of which kind, favourites, another folder, to the bin and back; and folders made and called
//! otherwise. Each is one thing sent by one press, and what became of it is said at the foot, with what undoes it where there is one.
//!
//! **Nothing here deletes for good**: that, and emptying the bin, is Bitwarden's own app's and website's, and the page says so.
use lumbak_core::line_up::LineUp;
use super::fields::sign_of;
use super::page::{PRESS, brought, key, said};
use super::*;
use crate::bar::quick::subview::form::{PRESSED, WRITES};
use lumbak_core::vault::draft::SHORT;
use lumbak_core::vault::write::Write;
use lumbak_core::vault::{Id, Place, Sort, Wrote};
use std::hash::BuildHasher;

/// For how long what was put in the bin can be brought back from the foot; and what didn't go is said.
const UNDO: Duration = Duration::from_secs(8);
const FAILED: Duration = Duration::from_secs(12);
/// Those that are made here, in the order they are offered.
const KINDS: [Of; 4] = [Of::Login, Of::Card, Of::Identity, Of::Note];
pub(super) const FOLDER: &str = "\u{E8B7}";
pub(super) const PENCIL: &str = "\u{E70F}";

pub(super) const BIN: &str = "\u{E74D}";

/// What became of something the user did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Noted {
    Saved,
    Binned,
    Back,
    Moved,
    Starred(bool),
    /// A folder is made, or called otherwise.
    Made,
    Named,
    Not(Fail),
}

impl Noted {
    /// None: it is said over the foot, for it takes more words.
    pub(super) fn says(self) -> Option<&'static str> {
        let say = crate::say::<&'static str>;
        Some(match self {
            Noted::Saved => say("Saved", "Guardado"),
            Noted::Binned => say("In the bin", "En la papelera"),
            Noted::Back => say("Back from the bin", "Fuera de la papelera"),
            Noted::Moved => say("Moved", "Movida"),
            Noted::Starred(true) => say("In your favourites", "En tus favoritas"),
            Noted::Starred(false) => say("Not a favourite any more", "Ya no es favorita"),
            Noted::Made => say("Folder made", "Carpeta creada"),
            Noted::Named => say("Folder renamed", "Carpeta renombrada"),
            Noted::Not(_) => return None,
        })
    }
}

pub(super) struct Notice {
    pub what: Noted,
    pub until: Instant,
    pub n: u32,
    /// What brings it back: of which vault, and which entry.
    pub undo: Option<(u32, Id)>,
}

/// Something that was asked for, until it is known how it went.
pub(super) struct Asks {
    vault: u32,
    what: Noted,
    id: Option<Id>,
}

/// Which folder is being called otherwise. None: a new one.
pub(super) type Naming = Option<Option<usize>>;

impl Desk {
    pub(super) fn notes(&mut self, what: Noted, undo: Option<(u32, Id)>) {
        self.n += 1;
        let lasts = if matches!(what, Noted::Not(_)) { FAILED } else if undo.is_some() { UNDO } else { SAID };
        self.notice = Some(Notice { what, until: Instant::now() + lasts, n: self.n, undo });
    }

    fn sent(&mut self, vaults: &mut dyn Holds, vault: u32, what: Write, noted: Noted) {
        if self.asks.is_some() {
            return;
        }
        (self.asks, self.notice) = (Some(Asks { vault, what: noted, id: what.of().cloned() }), None);
        vaults.asks(vault, Ask::Write(what), None);
    }

    /// The vaults were told anew: how what was asked for went.
    pub(super) fn order_hears(&mut self) {
        let Some(asks) = self.asks.take_if(|_| self.sends.is_none()) else { return };
        let wrote = self.vault(asks.vault).filter(|one| one.held.is_some()).map(|one| one.wrote.clone());
        match wrote {
            // (Locked meanwhile: there is nobody to tell.)
            None => {}
            Some(Wrote::Saving) => self.asks = Some(asks),
            Some(Wrote::Saved(id)) => {
                let undo = asks.id.filter(|_| asks.what == Noted::Binned).map(|id| (asks.vault, id));
                if matches!(asks.what, Noted::Made | Noted::Named) {
                    self.naming = None;
                    // (Made while an entry is being written, it is for that one.)
                    if let (Some(id), Some(_), Noted::Made) = (id, &self.edit, asks.what) {
                        self.edit_moves(Some(id));
                    }
                }
                self.notes(asks.what, undo);
            }
            Some(Wrote::Not(Fail::Again)) => {
                // (On its own page it asks for the master password, and then it goes on.)
                if let Some(at) = asks.id.and_then(|id| self.by_id(asks.vault, &id)) {
                    self.opened(at);
                    self.open = self.open.map(|open| Opened { wants: Some(Act::Trash(at)), ..open });
                }
            }
            Some(wrote) => self.notes(Noted::Not(if let Wrote::Not(fail) = wrote { fail } else { Fail::Offline }), None),
        }
    }

    /// The menu's, and the page's: something done with that entry, wherever it is by now.
    pub(super) fn orders(&mut self, act: Act, vaults: &mut dyn Holds) {
        let (Act::Star(was) | Act::Move(was) | Act::Trash(was) | Act::Restore(was) | Act::EditOf(was)) = act else { return };
        let Some((at, id)) = self.index.still(was).and_then(|at| Some((at, self.entry(at)?.id.clone()?))) else { return };
        let Some((favourite, again)) = self.entry(at).map(|entry| (entry.favourite, entry.again)) else { return };
        match act {
            Act::EditOf(_) => self.begins(at),
            Act::Star(_) => self.sent(vaults, at.vault, Write::Favourite { id, yes: !favourite }, Noted::Starred(!favourite)),
            Act::Move(_) => {
                (self.moves, self.naming, self.picked) = (Some(at), None, usize::MAX);
                self.turn(Page::Folders);
            }
            Act::Trash(_) if again && self.open.is_none_or(|open| open.at != at || !open.passed) => {
                self.opened(at);
                self.open = self.open.map(|open| Opened { wants: Some(Act::Trash(at)), ..open });
            }
            Act::Trash(_) => {
                self.sent(vaults, at.vault, Write::Trash(id), Noted::Binned);
                if self.open.is_some_and(|open| open.at == at) {
                    self.turn(Page::List);
                }
            }
            _ => self.sent(vaults, at.vault, Write::Restore(id), Noted::Back),
        }
    }

    pub(super) fn undoes(&mut self, vaults: &mut dyn Holds) {
        if let Some((vault, id)) = self.notice.take().and_then(|notice| notice.undo) {
            self.sent(vaults, vault, Write::Restore(id), Noted::Back);
        }
    }

    /// The folders of the vault the page is about, by their names: which of its places each is.
    fn folders(&self) -> Vec<(usize, &Place)> {
        let Some(held) = self.held(self.folders_of()) else { return Vec::new() };
        let mut all: Vec<_> = held.places().iter().enumerate().filter(|(_, place)| place.sort == Sort::Folder && place.id.is_some()).collect();
        all.line_up_by_cached_key(|(_, place)| place.name.to_lowercase());
        all
    }

    fn folders_of(&self) -> u32 {
        self.edit.as_ref().map(|edit| edit.vault).or(self.moves.map(|at| at.vault)).unwrap_or_else(|| self.home())
    }

    /// It is chosen among them, and not only ordered.
    fn chooses(&self) -> bool {
        self.edit.is_some() || self.moves.is_some()
    }

    /// The one that what is being moved is in now.
    fn folder_now(&self) -> Option<Id> {
        match &self.edit {
            Some(edit) => edit.draft.folder.clone(),
            None => {
                let at = self.moves?;
                let places = self.held(at.vault)?.places();
                self.entry(at)?.places.iter().map(|n| &places[*n]).find(|place| place.sort == Sort::Folder).and_then(|place| place.id.clone())
            }
        }
    }

    /// That folder, by which of the places it is; or none.
    pub(super) fn goes_in(&mut self, n: Option<usize>, vaults: &mut dyn Holds) {
        let vault = self.folders_of();
        let to = n.and_then(|n| self.held(vault)?.places().get(n)?.id.clone());
        if n.is_some() && to.is_none() {
            return;
        }
        if self.edit.is_some() {
            return self.edit_moves(to);
        }
        let Some(id) = self.moves.and_then(|at| self.entry(at)?.id.clone()) else { return };
        if self.folder_now() != to {
            self.sent(vaults, vault, Write::Move { id, to }, Noted::Moved);
        }
        self.back();
    }

    /// One is to be called something, or made.
    pub(super) fn names(&mut self, n: Option<usize>) {
        let name = n.and_then(|n| self.held(self.folders_of())?.places().get(n)).map_or("", |place| &place.name);
        self.folder = Line::of(name, SHORT, false);
        self.folder.typed(1);
        (self.naming, self.form.on, self.shakes) = (Some(n), Slot::Folder, None);
    }

    pub(super) fn named(&mut self, vaults: &mut dyn Holds) {
        let (Some(which), vault) = (self.naming, self.folders_of()) else { return };
        let name = Secret::new(self.folder.text().trim().to_owned());
        if name.text().is_empty() {
            self.shakes = Some(Slot::Folder);
            return;
        }
        match which {
            None => self.sent(vaults, vault, Write::NewFolder(name), Noted::Made),
            Some(n) => {
                let Some(place) = self.held(vault).and_then(|held| held.places().get(n)) else { return };
                let (same, id) = (place.name == name.text(), place.id.clone());
                match id {
                    Some(id) if !same => self.sent(vaults, vault, Write::NameFolder(id, name), Noted::Named),
                    _ => self.naming = None,
                }
            }
        }
    }

    /// What can be chosen in the page by the keyboard, down it.
    pub(super) fn picks(&self) -> Vec<Act> {
        match self.page {
            Page::New => {
                let vaults: Vec<u32> = self.mine().filter(|one| one.held.is_some()).map(|one| one.id).collect();
                let into = vaults.iter().filter(|_| vaults.len() > 1).map(|id| Act::Into(*id));
                into.chain(KINDS.map(Act::Kind)).chain([Act::Folders]).collect()
            }
            Page::Folders if self.naming.is_none() => {
                let all = self.folders();
                let chooses = self.chooses();
                let one = |(n, _): (usize, &Place)| if chooses { Act::In(Some(n)) } else { Act::Name(Some(n)) };
                chooses.then_some(Act::In(None)).into_iter().chain(all.into_iter().map(one)).chain([Act::Name(None)]).collect()
            }
            _ => Vec::new(),
        }
    }

    /// That one goes to the bin once its master password was given again, which is what the user pressed for.
    pub(super) fn bins(&mut self, at: At) {
        let Some(id) = self.index.still(at).and_then(|at| self.entry(at)?.id.clone()) else { return };
        self.asks = Some(Asks { vault: at.vault, what: Noted::Binned, id: Some(id.clone()) });
        self.sends = Some((at.vault, Write::Trash(id)));
        self.turn(Page::List);
    }

    /// How many are in the bin of all that is open.
    pub(super) fn binned(&self) -> usize {
        self.told.iter().filter_map(|one| one.held.as_ref()).map(|held| held.entries().iter().rev().take_while(|entry| entry.trashed).count()).sum()
    }
}

impl Bar {
    /// Something new: of which kind, and in which vault if there are several; and the folders.
    pub(super) fn vault_new(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (say, desk, px, (x, w)) = (crate::say::<&'static str>, &self.quick.vault, |v: f32| self.px(v), self.form_inside());
        let open: Vec<&Vault> = desk.mine().filter(|one| one.held.is_some()).collect();
        let mut y = 0.0;
        if open.len() > 1 {
            let all: Vec<(&str, Act, bool)> = open.iter().map(|one| (&one.name[..], Act::Into(one.id), one.id == desk.home())).collect();
            y = self.vault_among(painter, laying, 4, (x, px(IN), w), &all)?;
            y = self.form_card(painter, laying, key(Bit::Card(0)), (0.0, y + px(IN)))?;
        }
        for kind in KINDS {
            let text = match kind {
                Of::Login => say("Login", "Cuenta"),
                Of::Card => say("Card", "Tarjeta"),
                Of::Identity => say("Identity", "Identidad"),
                _ => say("Note", "Nota"),
            };
            y = self.form_goes(laying, key(Bit::Goes(text.into())), y, (sign_of(kind), text), Spot::Vault(Act::Kind(kind)))? + px(GAP);
        }
        let text = say("Folders", "Carpetas");
        y = self.form_goes(laying, key(Bit::Goes(text.into())), y + px(GAP), (FOLDER, text), Spot::Vault(Act::Folders))?;
        self.vault_picked(painter, laying)?;
        Ok(y)
    }

    /// The folders: to choose where something goes, or only to have them in order. Each can be called otherwise, and there can be another.
    pub(super) fn vault_folders(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (say, desk, px, (x, w)) = (crate::say::<&'static str>, &self.quick.vault, |v: f32| self.px(v), self.form_inside());
        let (vault, chooses, now) = (desk.folders_of(), desk.chooses(), desk.folder_now());
        let mut y = px(6.0);
        let row = |laying: &mut Laying, y: f32, n: Option<usize>, name: &str, there: bool| -> Result<f32> {
            let act = if chooses { Act::In(n) } else { Act::Name(n) };
            let at = Shape { x: x - px(10.0), y, w: w + px(20.0), h: px(WRITES), r: self.form_round(12.0) };
            laying.spots.push((if n.is_some() && chooses { Shape { w: at.w - px(PRESS), ..at } } else { at }, Spot::Vault(act)));
            laying.piece(key(Bit::Place(SEED.hash_one((vault, name)), there)), at, |dc| {
                let ((_, nh), (gw, gh)) = (self.face.measure("0")?, self.glyph.measure(FOLDER)?);
                self.glyph.draw(dc, if there { "\u{E73E}" } else { FOLDER }, (px(20.0) - gw / 2.0).round(), ((at.h - gh) / 2.0).round(), f32::MAX)?;
                self.face.draw(dc, name, px(40.0), ((at.h - nh) / 2.0).round(), at.w - px(40.0 + PRESS))
            })?;
            if n.is_some() {
                self.vault_press(laying, (at.x + at.w - px(PRESS), y, at.h), Act::Name(n), PENCIL, false)?;
            }
            Ok(y + at.h)
        };
        if chooses {
            y = row(laying, y, None, say("No folder", "Sin carpeta"), now.is_none())?;
        }
        for (n, place) in desk.folders() {
            y = if desk.naming == Some(Some(n)) { self.vault_names(painter, laying, (x, y, w), say("Rename", "Renombrar"))? } else { row(laying, y, Some(n), &place.name, chooses && place.id == now)? };
        }
        if desk.naming == Some(None) {
            y = self.vault_names(painter, laying, (x, y + px(4.0), w), say("Create", "Crear"))?;
        } else {
            let text = say("New folder", "Carpeta nueva");
            y = self.form_button(painter, laying, key(Bit::Button(text.into(), false)), (x - px(10.0), y + px(6.0), w + px(20.0)), (text, false), Some(Spot::Vault(Act::Name(None))))?;
        }
        let end = self.form_card(painter, laying, key(Bit::Card(0)), (0.0, y + px(10.0)))?;
        self.vault_picked(painter, laying)?;
        Ok(end - px(GAP))
    }

    /// The name of a folder, being written, and what keeps it.
    fn vault_names(&self, painter: &Painter, laying: &mut Laying, (x, y, w): (f32, f32, f32), does: &'static str) -> Result<f32> {
        let (px, desk) = (|v: f32| self.px(v), &self.quick.vault);
        let saves = desk.asks.is_some();
        let (text, wide) = (if saves { crate::say("Saving…", "Guardando…") } else { does }, px(96.0));
        let room = w + px(20.0) - wide - px(GAP);
        self.vault_line(painter, laying, (x - px(10.0), y, room), Slot::Folder)?;
        self.form_button(painter, laying, key(Bit::Button(text.into(), !saves)), (x - px(10.0) + room + px(GAP), y + ((px(WRITES) - px(PRESSED)) / 2.0).round(), wide), (text, !saves), (!saves).then_some(Spot::Vault(Act::Named)))?;
        Ok(y + px(WRITES) + px(6.0))
    }

    /// Around the one the arrows are at.
    fn vault_picked(&self, painter: &Painter, laying: &mut Laying) -> Result<()> {
        let desk = &self.quick.vault;
        let act = desk.picks().get(desk.picked).copied();
        let at = act.and_then(|act| laying.spots.iter().find(|(_, spot)| *spot == Spot::Vault(act))).map(|(at, _)| *at);
        // (Within it: the first one is at the very top of what is seen.)
        let by = self.px(3.0);
        at.map_or(Ok(()), |at| self.vault_ring(painter, laying, Shape { x: at.x + by, y: at.y + by, w: at.w - 2.0 * by, h: at.h - 2.0 * by, r: at.r - by }))
    }

    /// Why an entry stays as it is, and where that is done; and what of it isn't changed here though the rest is.
    pub(super) fn vault_stays(&self, entry: Option<&Item>, points: usize) -> Vec<String> {
        let say = crate::say::<&'static str>;
        let Some(entry) = entry else { return Vec::new() };
        let mut all: Vec<String> = Vec::new();
        if entry.passkey {
            all.push(say("Its passkey stays as it is. Only your browser can use it.", "Su clave de acceso se queda como está. Solo puede usarla tu navegador.").into());
        }
        match entry.files {
            0 => {}
            1 => all.push(say("It has a file, which stays as it is. Open it in Bitwarden.", "Tiene un archivo, que se queda como está. Ábrelo en Bitwarden.").into()),
            n => all.push(crate::say(format!("It has {n} files, which stay as they are. Open them in Bitwarden."), format!("Tiene {n} archivos, que se quedan como están. Ábrelos en Bitwarden."))),
        }
        if points > 0 {
            all.push(say("Some of its fields can only be changed in Bitwarden. They stay as they are.", "Algunos de sus campos solo se pueden cambiar en Bitwarden. Se quedan como están.").into());
        }
        all
    }

    /// When the vaults were brought, for a foot that has nothing else to say.
    pub(super) fn vault_brought(&self) -> Option<String> {
        let open = || self.quick.vault.mine().filter(|one| one.held.is_some());
        // (Of several, the one that was brought the longest ago.)
        open().filter_map(|one| if let Stage::Open { as_of, .. } = one.stage { Some((as_of, one.fail == Some(Fail::Offline))) } else { None }).min().map(|(as_of, offline)| brought(as_of, offline))
    }

    /// What the small view has under all the entries: the bin. (Seen bigger it is one of the shelves.)
    pub(super) fn vault_bin(&self, laying: &mut Laying, y: f32) -> Result<f32> {
        let desk = &self.quick.vault;
        let many = desk.binned();
        if many == 0 || desk.cols != Cols::One || desk.only != Only::All || !desk.query.text().trim().is_empty() {
            return Ok(y);
        }
        let text = crate::say(format!("Bin ({many})"), format!("Papelera ({many})"));
        Ok(self.form_goes(laying, key(Bit::Goes(text.clone())), y, (BIN, &text), Spot::Vault(Act::Shelf(Only::Trash)))? + self.px(GAP))
    }

    /// Why that entry can't be changed here, and what can be done with it: at the end of its page.
    pub(super) fn vault_fixed(&self, painter: &Painter, laying: &mut Laying, from: f32, (at, entry): (At, &Item)) -> Result<f32> {
        let Some(why) = entry.fixed else { return Ok(from) };
        let (say, px, (x, w)) = (crate::say::<&'static str>, |v: f32| self.px(v), self.form_inside());
        let text = match why {
            Fixed::Trashed => say("It is in the bin. To delete it for good, or to empty the bin, go to Bitwarden's app or website.", "Está en la papelera. Para borrarla del todo, o vaciar la papelera, ve a la app o a la web de Bitwarden."),
            Fixed::Kind if entry.kind == Of::Unread => return Ok(from),
            Fixed::Kind => say("SSH keys are made and changed in Bitwarden's app or website.", "Las claves SSH se crean y se cambian en la app o en la web de Bitwarden."),
            Fixed::Newer => say("Bitwarden keeps this one in a newer way. It can be changed in its app or website.", "Bitwarden guarda esta de una forma más nueva. Puedes cambiarla en su app o en su web."),
            Fixed::Lent => say("Your organisation lets you see it, but not change it.", "Tu organización te deja verla, pero no cambiarla."),
            Fixed::Odd => say("It has something lumbak doesn't know how to keep, so it isn't changed here. Use Bitwarden's app or website.", "Tiene algo que lumbak no sabe conservar, así que no se cambia aquí. Usa la app o la web de Bitwarden."),
        };
        let mut y = self.form_says(laying, said(text), (x, from + px(IN - 2.0), w), text, &self.dim)?;
        if why == Fixed::Trashed && entry.id.is_some() {
            let text = say("Take it out of the bin", "Sacarla de la papelera");
            y = self.form_button(painter, laying, key(Bit::Button(text.into(), true)), (x, y + px(12.0), w), (text, true), Some(Spot::Vault(Act::Restore(at))))?;
        }
        self.form_card(painter, laying, key(Bit::Card(5)), (from, y + px(IN - 2.0)))
    }
}

