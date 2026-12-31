//! What is done in it: what is typed and pasted, the keys, and what each act asks of the vaults.
use super::*;

/// What was copied elsewhere, for the line it was asked for.
pub(super) static PASTED: Mutex<Option<(Slot, Secret)>> = Mutex::new(None);

impl Bar {
    /// Something was typed. What it asks for, if it is something.
    pub fn vault_typed(&mut self, unit: u16) -> Option<Act> {
        let desk = &mut self.quick.vault;
        match unit {
            0x02 /* Ctrl+B */ => return Some(Act::Copy(Field::User)),
            0x14 /* Ctrl+T */ => return Some(Act::Copy(Field::Code)),
            // Ctrl+S, Ctrl+N and Ctrl+E.
            0x13 if desk.edits() => return Some(Act::Save),
            0x0E if desk.told.iter().any(|one| one.held.is_some()) => return Some(Act::New),
            0x05 if desk.edit.is_none() => return match desk.page {
                Page::Item => Some(Act::Edit),
                Page::List => desk.found.get(desk.chosen).map(|(_, at)| Act::EditOf(*at)),
                _ => None,
            },
            // Ctrl+C and Ctrl+X, of what is selected in the line.
            0x03 | 0x18 if !desk.slots().is_empty() => return Some(Act::Words(desk.form.on, if unit == 3 { Words::Copy } else { Words::Cut })),
            0x20 if desk.edits() && let Slot::Press(put) = desk.form.on => return Some(Act::Put(put)),
            0x08 if desk.slots().is_empty() => return Some(Act::Back),
            // (With nothing to write in, a letter alone is enough. Seen bigger, it is for the search.)
            0x45 | 0x65 if desk.page == Page::Item && desk.slots().is_empty() && !desk.reads() => return Some(Act::Edit),
            _ => {}
        }
        if unit >= 0x20 && desk.reads() {
            desk.turn(Page::List);
        }
        if desk.writes().is_some_and(|line| line.typed(unit)) {
            desk.typed();
        }
        None
    }

    /// Ctrl+V: what was copied is on its way (`WM_VAULT`). `made_up`: what the user has copied isn't read.
    pub fn vault_paste(&self, made_up: bool) {
        let desk = &self.quick.vault;
        if desk.slots().is_empty() {
            return;
        }
        let slot = desk.form.on;
        // (More than it can keep is not brought.)
        let most = if desk.line(slot).is_kept() { lumbak_core::vault::draft::most(NOTES) } else { PASSWORD };
        lumbak_core::aside::spawn(move || {
            let text = if made_up { Some("demo".to_string()) } else { lumbak_platform::clipboard::text(most) };
            *lumbak_core::held(&PASTED) = text.map(|text| (slot, Secret::new(text)));
            crate::post(crate::WM_VAULT);
        });
    }

    /// A key that isn't text. (`words`: with Ctrl; `keeps`: with Shift.) What it asks for, if it is something.
    pub fn vault_key(&mut self, key: usize, words: bool, keeps: bool) -> Option<Act> {
        let desk = &mut self.quick.vault;
        let picks = desk.picks();
        if matches!(key, 0x26 | 0x28) && picks.is_empty() && desk.reads() {
            desk.turn(Page::List);
        }
        let slots = desk.slots();
        let next = |desk: &mut Desk, back: bool| {
            let now = slots.iter().position(|slot| *slot == desk.form.on).unwrap_or(0);
            desk.form.on = slots[(now + if back { slots.len() - 1 } else { 1 }) % slots.len()];
            desk.seeks = desk.page == Page::Item;
        };
        // While an entry is written: the question there may be has the keys first.
        if let Some((_, stays)) = desk.edit.as_mut().and_then(|edit| edit.leaves.as_mut()) {
            match key {
                0x0D => return Some(if *stays { Act::Keep } else { Act::Drop }),
                0x09 | 0x25 | 0x27 => *stays = !*stays,
                _ => {}
            }
            return None;
        }
        if desk.edits() {
            let on = desk.form.on;
            match (key, on) {
                (0x0D, _) if words => return Some(Act::Save),
                (0x0D, Slot::Master) => return Some(Act::Save),
                (0x0D, Slot::Press(put)) => return Some(Act::Put(put)),
                (0x0D, _) => {
                    if desk.writes().is_some_and(Line::enter) { desk.typed() } else { next(desk, false) }
                    return None;
                }
                (0x26 | 0x28, _) => {
                    if !self.vault_climbs(key == 0x28, keeps) {
                        next(&mut self.quick.vault, key == 0x26);
                    }
                    return None;
                }
                _ => {}
            }
        }
        let way = match key {
            0x0D if !picks.is_empty() => return picks.get(desk.picked).copied(),
            0x26 | 0x28 if !picks.is_empty() => {
                let last = picks.len() - 1;
                desk.picked = match (key, desk.picked) {
                    (_, usize::MAX) => 0,
                    (0x28, n) => (n + 1).min(last),
                    (_, n) => n.min(last).saturating_sub(1),
                };
                desk.seeks = true;
                return None;
            }
            0x0D /* Enter */ => return Some(match desk.page { Page::Make => Act::CopyMade, Page::Folders => Act::Named, _ => Act::Go }),
            0x09 /* Tab */ if !slots.is_empty() => {
                next(desk, keeps);
                return None;
            }
            0x26 | 0x28 if desk.page == Page::List => {
                let last = desk.found.len().saturating_sub(1);
                desk.chosen = if key == 0x28 { (desk.chosen + 1).min(last) } else { desk.chosen.saturating_sub(1) };
                desk.seeks = true;
                return None;
            }
            0x25 | 0x27 if desk.page == Page::Make && slots.is_empty() => {
                let count = match recipe().what {
                    What::Password => making::Count::Long,
                    What::Phrase => making::Count::Words,
                    What::Name => return None,
                };
                return Some(Act::Set(Set::More(count, key == 0x27)));
            }
            0x2E /* Delete */ => {
                if desk.writes().is_some_and(|line| line.delete(words)) {
                    desk.typed();
                }
                return None;
            }
            0x23 => Way::End,
            0x24 => Way::Home,
            0x25 => Way::Left,
            0x27 => Way::Right,
            _ => return None,
        };
        if slots.is_empty() {
            return None;
        }
        // (Where the words of a password are is nobody's business.)
        let hidden = |on: Slot| desk.line(on).is_secret() && desk.edit.as_ref().is_none_or(|edit| edit.hides(on) && edit.shown != Some(on));
        let words = words && !hidden(desk.form.on);
        desk.writes().map(|line| line.go(way, words, keeps));
        None
    }

    /// A click there, or a key.
    pub fn vault_does(&mut self, act: Act, vaults: &mut dyn Holds) -> Asked {
        vaults.used();
        let (click, high) = (Click::now(self.screen.input().0 as isize), self.quick.size.1);
        let desk = &mut self.quick.vault;
        let armed = std::mem::take(&mut desk.armed);
        // (What is being written has no place in what the user goes for: it is let go of, or they are asked.)
        if desk.leaves_it(act) && !desk.may_leave(act) {
            return Asked::Nothing;
        }
        let all = |desk: &Desk| desk.mine().filter(|one| one.held.is_some()).map(|one| one.id).collect::<Vec<_>>();
        match act {
            Act::Edit => _ = desk.open.map(|open| desk.begins(open.at)),
            Act::Put(put) => desk.puts(put),
            Act::Shows(slot) => desk.edit_shows(slot),
            // (Its master password first, to go on with what was written.)
            Act::Save if desk.barred() => desk.goes(vaults),
            Act::Save => desk.saves(vaults),
            Act::AsNew => {
                desk.as_new();
                desk.saves(vaults);
            }
            Act::Keep => _ = desk.edit.as_mut().map(|edit| edit.leaves = None),
            Act::Drop => {
                if let Some(act) = desk.drops() {
                    return self.vault_does(act, vaults);
                }
            }
            Act::Words(slot, what) => {
                desk.words(slot, what);
                if what == Words::Paste && desk.form.on == slot {
                    self.vault_paste(crate::only_said());
                }
            }
            Act::New if desk.page == Page::New => _ = desk.back(),
            Act::New => desk.turn(Page::New),
            Act::Kind(kind) => desk.begins_new(kind),
            Act::Into(id) => desk.into = id,
            Act::Star(_) | Act::Move(_) | Act::Trash(_) | Act::Restore(_) | Act::EditOf(_) => desk.orders(act, vaults),
            Act::Undo => desk.undoes(vaults),
            Act::Folders => desk.turn(Page::Folders),
            Act::In(n) => desk.goes_in(n, vaults),
            Act::Name(n) => desk.names(n),
            Act::Named => desk.named(vaults),
            Act::Manager => desk.turn(Page::Connect),
            Act::Server(n) => {
                (desk.form.server, desk.form.fail) = (n, None);
                desk.form.on = if n == 2 { Slot::Server } else { Slot::Email };
            }
            Act::Slot(slot) => {
                if slot == Slot::Search && desk.page != Page::List {
                    desk.turn(Page::List);
                }
                desk.form.on = slot;
                if desk.edits() {
                    self.vault_points(slot);
                }
            }
            Act::Wide => {
                desk.wide = desk.cols == Cols::One;
                if desk.wide {
                    (desk.high, desk.tall) = (high, desk.tall.max(high));
                }
            }
            Act::Shelf(only) => desk.looks_at(only),
            Act::Go if desk.page == Page::List => {
                let Some((_, at)) = desk.found.get(desk.chosen).copied() else { return Asked::Nothing };
                if desk.entry(at).is_some_and(|entry| entry.password && !entry.again) {
                    desk.copy_of(at, Field::Password);
                } else {
                    desk.opened(at);
                    desk.copy(Field::Password);
                }
            }
            Act::Go if desk.page == Page::Item && !desk.barred() => desk.copy(Field::Password),
            Act::Go => desk.goes(vaults),
            Act::Web => {
                let host = match desk.form.server {
                    0 => "vault.bitwarden.com".into(),
                    1 => "vault.bitwarden.eu".into(),
                    _ => match server(desk.form.own.text()) {
                        Some(host) => host,
                        None => return Asked::Nothing,
                    },
                };
                return Asked::Page(format!("https://{host}/#/settings/security/security-keys"));
            }
            Act::Company => desk.goes_by_company(vaults),
            Act::Again => vaults.asks(desk.signs, Ask::Page, None),
            Act::Hello(id) => {
                desk.hushed = false;
                vaults.asks(id, Ask::Hello, Some(click));
            }
            Act::UseHello(id, on) => {
                let offered = desk.offers.take().is_some();
                // (That it isn't wanted needs no asking: it isn't used until it is said.)
                if on || !offered {
                    vaults.asks(id, Ask::UseHello(on), Some(click));
                }
            }
            Act::Open(id) => {
                desk.again = desk.held(id).is_some();
                desk.turn(Page::Unlock(id));
            }
            Act::Row(n) => {
                if let Some((_, at)) = desk.found.get(n).copied() {
                    desk.chosen = n;
                    desk.opened(at);
                }
            }
            // (From the list, by the keyboard: of the chosen one.)
            Act::Copy(field) if desk.page == Page::List => {
                let Some((_, at)) = desk.found.get(desk.chosen).copied() else { return Asked::Nothing };
                if field != Field::User && desk.entry(at).is_some_and(|entry| entry.again) {
                    desk.opened(at);
                    desk.copy(field);
                } else {
                    desk.copy_of(at, field);
                }
            }
            Act::Copy(field) => desk.copy(field),
            Act::Eye(field) => desk.show(field),
            Act::Site(n) => {
                let page = desk.open.and_then(|open| find::page(desk.entry(open.at)?.sites.get(n)?));
                return page.map_or(Asked::Nothing, Asked::Web);
            }
            Act::Take(..) | Act::Visit(..) | Act::See(_) => return desk.offered(act),
            // (What opened it closes it.)
            Act::Make if desk.page == Page::Make => _ = desk.back(),
            Act::Make => {
                desk.turn(Page::Make);
                desk.makes();
            }
            Act::Another => desk.makes(),
            Act::Set(set) => desk.sets(set),
            Act::CopyMade if desk.edit.is_some() => desk.takes_made(),
            Act::CopyMade => {
                if let Some((made, _)) = &desk.made {
                    // (A name for an account isn't a secret.)
                    let hides = recipe().what != What::Name;
                    copies(Secret::new(made.text().into()), hides);
                    desk.said(None, if hides { Field::Password } else { Field::User }, hides);
                }
            }
            Act::Sync => all(desk).into_iter().for_each(|id| vaults.asks(id, Ask::Sync, None)),
            Act::Lock => all(desk).into_iter().for_each(|id| vaults.asks(id, Ask::Lock, None)),
            Act::Vaults if desk.page == Page::Vaults => _ = desk.back(),
            Act::Vaults => desk.turn(Page::Vaults),
            Act::Forget(id) if armed == Some(id) => vaults.asks(id, Ask::Forget, None),
            Act::Forget(id) => desk.armed = Some(id),
            Act::Add => desk.turn(Page::Choose),
            Act::Back => _ = desk.back(),
            Act::Free(_) | Act::Shut => {}
        }
        Asked::Nothing
    }
}
