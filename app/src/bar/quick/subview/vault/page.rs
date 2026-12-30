//! How the pages of the passwords' subview are laid. Of the list only what is near what shows is there at all: a vault may have thousands.
mod list;
mod doors;
mod item;
use super::*;
use lumbak_core::mail::told::{Day, day};
use lumbak_core::month::Date;
use super::fields::Twin;
use std::hash::BuildHasher;
use windows::core::w;

/// The search and the air under it; and the keys at the foot, and the air over them.
pub(super) const SEARCH: f32 = 48.0;
pub(super) const STRIP: f32 = 42.0;
pub(super) const FOOT: f32 = 34.0;
/// From a card's top to its first entry, under what is said over them; an entry; its circle, and where its words start.
const NAMED: f32 = 32.0;
const ENTRY: f32 = 52.0;
const CIRCLE: f32 = 32.0;
const WORDS: f32 = 56.0;
/// The same circle on the entry's page, and how big its name is written there; and how big both are in the list, of that.
pub(super) const FACE: f32 = 40.0;
pub(super) const TITLE: f32 = 15.0;
const LESS: [f32; 2] = [CIRCLE / FACE, 13.0 / TITLE];
/// When a row's own begin to come under what went back to it, a hair from its place by then, and how long they take, ms (`Surface::fade`).
const LANDS: u32 = THERE + 70;
const COMES: u32 = 120;
/// What an entry has: each with its name over it; the code; and a key at their end.
const FIELD: f32 = 50.0;
const CODED: f32 = 62.0;
pub(super) const PRESS: f32 = 34.0;
/// A code, and the one after beside it, of that; and what empties.
const DIGITS: f32 = 26.0;
const AFTER: f32 = 0.6;
const DIAL: f32 = 22.0;
const THICK: f32 = 2.5;
/// Which vault an entry is of, on its circle.
const MARK: f32 = 15.0;
/// What takes a vault away, at the second press; and the last seconds of a code.
const RED: Color = Color { A: 255, R: 196, G: 43, B: 28 };
const LATE: Color = Color { A: 255, R: 255, G: 92, B: 84 };
const DOTS: &str = "••••••••••";
/// How many lines of the notes are shown.
// ponytail: more than that isn't there. In parts, as a message of the mail, if somebody keeps a book in them.
const LINES: usize = 80;
const LOCK: &str = "\u{E72E}";
const TICK: &str = "\u{E73E}";
const COPY: &str = "\u{E8C8}";

/// What a piece of it is. Of an entry, only which one it is: neither what it is called nor what it keeps.
#[derive(PartialEq)]
pub enum Bit {
    /// Behind the entry that Enter is for.
    Chosen,
    /// What is said over some entries, and the card under them; and the other cards.
    Over(Group),
    Under(Group),
    Card(u32),
    /// An entry of the list, whether it says whose it is, and which of what it has it says under its name ([`Bar::vault_why`]); and in place of its user, what of it was copied.
    Row(u64, bool, u8),
    Copied(u32),
    /// One of the columns, by its body; and one of the shelves, with how many there are on it.
    Column(u32),
    Shelf(Only, usize),
    /// Of the open one: its circle, its name; what each thing it has is called, whether it was just copied, and what it is, by which
    /// time it is shown; its code, by which one it is; and its notes.
    Round(u64),
    Name(u64),
    Label(u64, Field, bool),
    Value(u64, Field, u32),
    Site(u64, usize),
    Code(u64, u64),
    Notes(u64),
    /// What empties: for a code, which one and whether it is in its last seconds; for what was copied, which time.
    Dial(u64, bool),
    Rest(u32),
    /// What turns while the browser is waited for.
    Turns,
    /// A key, by what it does, and as it is now; and the tick on it.
    Press(Act, bool),
    Tick(u32),
    /// Of one that is being written: a line, and what it was; what is said over it; what it is elsewhere, by which time that was found; what was made for it.
    Write(Slot, Twin),
    Call(Slot),
    Theirs(u32, usize, bool),
    Offer,
    /// A folder, by a number that only it has, and whether it is the one; what the keyboard is at; and what became of what was asked for, by which time.
    Place(u64, bool),
    Ring,
    Note(u32),
    /// Fixed words, or a manager's name.
    Said(String),
    Goes(String),
    Button(String, bool),
    Slot(Slot),
    /// Behind the one chosen of some, by which these are; and each of them.
    Among(u8),
    One(u8, usize),
    /// What was made, by which one it is, and what it is worth; how many of something; how long, along a line; and a choice of how it is made.
    Made(u32),
    Worth(make::Strength),
    Many(making::Count, u8),
    Track,
    Turn(Set),
    /// A manager, and how it is.
    Vault(u32, String),
    Switch(u32),
    When(String),
}

pub(super) fn key(bit: Bit) -> Key {
    Key::Vault(bit)
}

pub(super) fn said(text: &str) -> Key {
    key(Bit::Said(text.into()))
}

/// The sign of a line to write in, and what it says with nothing in it.
pub(super) fn hint(slot: Slot) -> (&'static str, &'static str) {
    let say = crate::say::<&'static str>;
    match slot {
        Slot::Search => ("\u{E721}", say("Search by name, user or website", "Busca por nombre, usuario o web")),
        Slot::Server => ("\u{E774}", say("Your server, like vault.example.com", "Tu servidor, como vault.ejemplo.com")),
        Slot::Email => ("\u{E715}", say("Your e-mail address", "Tu dirección de correo")),
        Slot::Master => (LOCK, say("Master password", "Contraseña maestra")),
        Slot::Step => ("\u{E8D7}", say("The code", "El código")),
        Slot::Id => ("\u{E77B}", "client_id"),
        Slot::Key => (LOCK, "client_secret"),
        Slot::Address => ("\u{E715}", say("Your e-mail address", "Tu dirección de correo")),
        Slot::Domain => ("\u{E774}", say("Your domain, like example.com", "Tu dominio, como ejemplo.com")),
        Slot::Folder => (super::order::FOLDER, say("Name", "Nombre")),
        // (Those of an entry have their name over them.)
        Slot::Part(_) | Slot::Site(_) | Slot::Named(_) | Slot::Own(_) | Slot::Press(_) => ("", ""),
    }
}

/// Why what was asked for didn't go, and what to do.
pub(super) fn why(fail: Fail, page: Page, server: bool) -> &'static str {
    let say = crate::say::<&'static str>;
    match fail {
        Fail::Wrong if page == Page::Enter => say("The address or the master password isn't that one.", "La dirección o la contraseña maestra no es esa."),
        Fail::Wrong if page == Page::Step => say("That's not it", "No es ese"),
        Fail::Wrong => say("That's not it", "No es esa"),
        Fail::Address if server => say("That isn't the name of a server. Write it like vault.example.com.", "Eso no es el nombre de un servidor. Escríbelo como vault.ejemplo.com."),
        Fail::Address => say("That isn't a whole address. Write it like name@example.com.", "Esa dirección no está completa. Escríbela como nombre@ejemplo.com."),
        Fail::Offline => say("Bitwarden doesn't answer. Check your connection and try again.", "Bitwarden no responde. Revisa tu conexión y vuelve a probar."),
        Fail::Wait => say("Bitwarden asks to wait a minute.", "Bitwarden pide esperar un minuto."),
        Fail::Changed if matches!(page, Page::List) => say("Bitwarden has changed something. Your copy still opens; look for an update of lumbak.", "Bitwarden ha cambiado algo. Tu copia sigue abriéndose; busca una actualización de lumbak."),
        Fail::Changed => say("Bitwarden has changed something. Look for an update of lumbak.", "Bitwarden ha cambiado algo. Busca una actualización de lumbak."),
        Fail::NoPassword => say("This account has no master password, and without it lumbak can't open the vault. If you can set one on Bitwarden's page, do it and try again.", "Esta cuenta no tiene contraseña maestra, y sin ella lumbak no puede abrir la bóveda. Si puedes ponerle una en la página de Bitwarden, hazlo y vuelve a probar."),
        Fail::Devices => say("This account has no master password: it opens on the devices your company trusts, and lumbak can't open those yet.", "Esta cuenta no tiene contraseña maestra: se abre en los dispositivos en que confía tu empresa, y lumbak aún no puede abrir esas."),
        Fail::Connector => say("This account has no master password: your company keeps its key (Key Connector), and lumbak can't open those yet.", "Esta cuenta no tiene contraseña maestra: su llave la guarda tu empresa (Key Connector), y lumbak aún no puede abrir esas."),
        Fail::Company => say("This account isn't signed in to with a password, but through your company.", "En esta cuenta no se entra con contraseña, sino con tu empresa."),
        Fail::Other => say("On your company's page you signed in with another account. Try again with this one.", "En la página de tu empresa has entrado con otra cuenta. Prueba otra vez con esta."),
        Fail::Denied => say("Your company's page didn't let lumbak in. Try again, or ask whoever runs your Bitwarden.", "La página de tu empresa no ha dejado entrar a lumbak. Prueba otra vez o pregunta a quien lleva vuestro Bitwarden."),
        Fail::Late => say("Too long went by, and it isn't waited for any more. Start again.", "Ha pasado demasiado tiempo y ya no se espera. Empieza otra vez."),
        Fail::Ports => say("Other programs have what the browser comes back by (ports 8065 to 8070). Close one of them and try again.", "Otros programas ocupan por donde vuelve el navegador (puertos 8065 a 8070). Cierra alguno y vuelve a probar."),
        Fail::Hello if matches!(page, Page::List | Page::Vaults) => say("Windows Hello wasn't turned on. You can try again.", "Windows Hello no se ha activado. Puedes volver a probar."),
        Fail::Weaker => say("Bitwarden no longer protects your password as it did. If you changed your account's security yourself, write it again to go on. If not, don't.", "Bitwarden ya no protege tu contraseña como antes. Si has cambiado tú la seguridad de tu cuenta, escríbela otra vez para seguir. Si no, no lo hagas."),
        Fail::Hello => say("Windows Hello didn't open it. Write your master password.", "Windows Hello no la ha abierto. Escribe tu contraseña maestra."),
        Fail::Broken => say("What is kept on this PC doesn't open. Forget it and connect it again.", "Lo guardado en este PC no se abre. Olvídala y vuelve a conectarla."),
        Fail::Here => say("That account is here already. Go back and open it.", "Esa cuenta ya está aquí. Vuelve atrás y ábrela."),
        Fail::Unheard => say("Windows doesn't tell lumbak yet when it locks, so nothing is opened. Try again in a moment.", "Windows aún no avisa a lumbak cuando se bloquea, así que no se abre nada. Prueba otra vez en un momento."),
        Fail::Conflict => say("This was changed somewhere else, so nothing was saved. Look at it as it is now.", "Esto se ha cambiado en otro sitio, así que no se ha guardado nada. Míralo como está ahora."),
        Fail::Fixed => say("This can't be edited here. Nothing was changed.", "Esto no se puede editar aquí. No se ha cambiado nada."),
        Fail::Refused => say("Bitwarden doesn't take it like this. Nothing was saved.", "Bitwarden no lo acepta así. No se ha guardado nada."),
        Fail::Gone => say("This isn't in your vault any more.", "Esto ya no está en tu bóveda."),
        Fail::Unsure => say("Bitwarden didn't answer, and it may be saved or not. Save it again when there is a connection.", "Bitwarden no ha respondido, y puede que se haya guardado o no. Vuelve a guardar cuando haya conexión."),
        Fail::SignIn => say("Bitwarden wants you to sign in again first.", "Bitwarden pide que antes vuelvas a iniciar sesión."),
        Fail::Again => say("Write your master password first.", "Escribe antes tu contraseña maestra."),
    }
}

/// When a vault was last brought. `offline`: it couldn't be again.
pub(super) fn brought(as_of: u64, offline: bool) -> String {
    let date = |at: &windows::Win32::Foundation::SYSTEMTIME| Date { year: at.wYear.into(), month: at.wMonth as u8, day: at.wDay as u8 };
    let at = crate::lang::local(as_of as i64);
    let day = match day(date(&at), date(&crate::lang::local(now().as_secs() as i64))) {
        Day::Today => crate::say("today", "hoy").into(),
        Day::Yesterday => crate::say("yesterday", "ayer").into(),
        Day::Other { .. } => crate::lang::date(&at, w!("d MMM")),
    };
    let time = crate::lang::time(Some(&at), false);
    if offline { crate::say(format!("As it was {day}, {time}"), format!("Como estaba {day}, {time}")) } else { crate::say(format!("Updated {day}, {time}"), format!("Actualizada {day}, {time}")) }
}

/// The sign of what isn't a login, in place of its letter.
pub(super) fn glyph_of(kind: Of) -> Option<&'static str> {
    Some(match kind {
        Of::Login => return None,
        Of::Card => "\u{E8C7}",
        Of::Identity => "\u{E77B}",
        Of::Note => "\u{E70B}",
        Of::Key => "\u{E8D7}",
        Of::Unread => WARNS,
    })
}

/// What that thing of an entry is called.
pub(super) fn called(field: Field, entry: &Item) -> &str {
    let say = crate::say::<&'static str>;
    match field {
        Field::User if entry.kind == Of::Card => say("Cardholder", "Titular"),
        Field::User => say("User", "Usuario"),
        Field::Password => say("Password", "Contraseña"),
        Field::Code => say("Code", "Código"),
        Field::Notes => say("Notes", "Notas"),
        Field::Extra(n) => entry.extras.get(n).map_or("", |extra| own_name(&extra.0, entry)),
    }
}

/// What the core calls a part of a card, of an identity or of a key, as it is said.
pub(super) fn shown(part: &str) -> &str {
    let say = crate::say::<&'static str>;
    match part {
        "Name" => say("Name", "Nombre"),
        "User" => say("User", "Usuario"),
        "Password" => say("Password", "Contraseña"),
        "Code key" => say("Code key", "Clave de los códigos"),
        "Notes" => say("Notes", "Notas"),
        "Cardholder" => say("Cardholder", "Titular"),
        "Number" => say("Number", "Número"),
        "Expiry month" => say("Expiry month", "Mes de caducidad"),
        "Expiry year" => say("Expiry year", "Año de caducidad"),
        "Security code" => say("Security code", "Código de seguridad"),
        "Brand" => say("Brand", "Marca"),
        "Title" => say("Title", "Tratamiento"),
        "First name" => say("First name", "Nombre de pila"),
        "Middle name" => say("Middle name", "Segundo nombre"),
        "Last name" => say("Last name", "Apellidos"),
        "Company" => say("Company", "Empresa"),
        "Email" => say("E-mail", "Correo"),
        "Phone" => say("Phone", "Teléfono"),
        "Address" => say("Address", "Dirección"),
        "Address 2" => say("Address 2", "Dirección 2"),
        "Address 3" => say("Address 3", "Dirección 3"),
        "City" => say("City", "Ciudad"),
        "State" => say("State", "Provincia"),
        "Postal code" => say("Postal code", "Código postal"),
        "Country" => say("Country", "País"),
        "Social security number" => say("Social security number", "Número de la seguridad social"),
        "Passport number" => say("Passport number", "Número de pasaporte"),
        "Licence number" => say("Licence number", "Número de carné"),
        "Private key" => say("Private key", "Clave privada"),
        "Public key" => say("Public key", "Clave pública"),
        "Fingerprint" => say("Fingerprint", "Huella"),
        own => own,
    }
}

/// What one of an entry's other things is called: a login and a note have only the user's own, called as they called them.
pub(super) fn own_name<'a>(name: &'a str, entry: &Item) -> &'a str {
    if matches!(entry.kind, Of::Card | Of::Identity | Of::Key) { shown(name) } else { name }
}

/// And that it was copied.
fn was_copied(field: Field) -> &'static str {
    let say = crate::say::<&'static str>;
    match field {
        Field::User => say("User copied", "Usuario copiado"),
        Field::Password => say("Password copied", "Contraseña copiada"),
        Field::Code => say("Code copied", "Código copiado"),
        Field::Notes | Field::Extra(_) => say("Copied", "Copiado"),
    }
}

/// Between two places of what rolls, px from its top.
#[derive(Clone, Copy)]
pub(super) struct Span {
    from: f32,
    to: f32,
}

/// How one page takes the place of another: the row of the entry it is about, and whether it goes into it or out of it; whether its rows
/// turned into lines where they are; and to which side it goes.
#[derive(Clone, Copy)]
struct Turned {
    travels: Option<usize>,
    into: bool,
    turned: bool,
    aside: f32,
}

impl Bar {
    /// The search, which stays under the head.
    pub(in crate::bar::quick::subview) fn vault_over(&self, painter: &Painter, laying: &mut Laying) -> Result<()> {
        if self.quick.vault.over() == 0.0 {
            return Ok(());
        }
        let ((x, w), y) = (self.form_room(), self.px(EDGE) + self.px(HEAD) + self.px(AIR));
        let end = self.vault_line(painter, laying, (x + self.vault_list_at(), y, w - self.px(PRESS)), Slot::Search)?;
        self.vault_press(laying, (x + self.vault_list_at() + w - self.px(PRESS - 6.0), y, end - y), Act::New, PLUS, false)
    }

    /// What stays at the foot of the panel, which is as high as something so `long` needs: when it was last brought, and what is done with all
    /// the vaults.
    pub(in crate::bar::quick::subview) fn vault_foot(&self, painter: &Painter, laying: &mut Laying, long: f32) -> Result<()> {
        let desk = &self.quick.vault;
        if desk.strip() == 0.0 {
            return Ok(());
        }
        let (room, _, around) = self.view_around();
        let (x, w, high) = (self.px(EDGE), self.px(self.quick_wide()) - 2.0 * self.px(EDGE), self.px(FOOT));
        let y = within(around, long, room).1 - self.px(EDGE) - high;
        if desk.page == Page::Item && desk.edit.is_some() {
            return self.vault_edit_foot(painter, laying, y);
        }
        let open: Vec<&Vault> = desk.mine().filter(|one| one.held.is_some()).collect();
        let brings = open.iter().any(|one| one.stage == Stage::Working) && !desk.open.is_some_and(|open| open.asks);
        let mut keys = vec![(Act::Vaults, "\u{E713}"), (Act::Make, "\u{E8B1}")];
        if !open.is_empty() {
            keys.splice(1..1, [(Act::Lock, LOCK), (Act::Sync, "\u{E72C}")]);
        }
        let mut end = x + w + self.px(6.0);
        for (act, what) in keys {
            end -= self.px(PRESS);
            let at = Shape { x: end, y, w: self.px(PRESS), h: self.px(32.0), r: self.form_round(16.0) };
            laying.spots.push((at, Spot::Vault(act)));
            let part = laying.piece(key(Bit::Press(act, false)), at, |dc| sign(dc, &self.glyph, self.screen.scale, 0.0, 0.0, what).map(drop))?;
            if act == Act::Sync && matches!(part.inside, Inside::Spins) != brings {
                part.inside = if brings { Inside::Spins } else { Inside::Nothing };
                part.piece.surface.spin(brings)?;
            }
            end -= self.px(4.0);
        }
        if self.vault_noted(painter, laying, (x, y, end - x))? {
            return Ok(());
        }
        let text = match self.vault_brought() {
            _ if desk.asks.is_some() => crate::say("Saving…", "Guardando…").into(),
            _ if brings => crate::say("Updating…", "Actualizando…").into(),
            Some(text) => text,
            None => return Ok(()),
        };
        let (room, high) = (end - x, self.dim.measure(&text)?.1);
        laying.piece(key(Bit::When(text.clone())), Shape { x, y: y + ((self.px(32.0) - high) / 2.0).round(), w: room, h: high, r: 0.0 }, |dc| self.dim.draw(dc, &text, 0.0, 0.0, room)).map(drop)
    }

    /// The wheel rolled it: the entries that are near by now are there, and those far are not.
    pub(in crate::bar::quick::subview) fn vault_rolls(&mut self, painter: &Painter) -> Result<()> {
        if self.quick.view != Some(Tile::Vault) {
            return Ok(());
        }
        let Some(mut body) = self.quick.body.take() else { return Ok(()) };
        self.quick.vault.rolls = true;
        let told = self.themed(|bar| bar.tell_vault(painter, &mut body, true));
        self.quick.vault.rolls = false;
        self.quick.body = Some(body);
        told
    }

    /// All of that page, from the top. How long it is, and how far down it is to be seen.
    fn vault_lays(&self, painter: &Painter, laying: &mut Laying, now: Laid, (trail, begins, room): (Span, f32, f32)) -> Result<(f32, f32)> {
        let desk = &self.quick.vault;
        let lists = now.page == Page::List && !desk.side;
        Ok(match now.page {
            Page::List if !lists => (self.vault_hint(laying, room)?, begins),
            Page::List => self.vault_list(painter, laying, trail, begins, room)?,
            Page::Item if now.edits => {
                let (long, at) = self.vault_edit(painter, laying)?;
                // (What has the keyboard is seen, with what is said over it.)
                (long, at.filter(|_| desk.seeks).map_or(begins, |(from, to)| begins.min(from - self.px(34.0)).max(to + self.px(20.0) - room)))
            }
            Page::Item => (self.vault_item(painter, laying)?, begins),
            Page::New => (self.vault_new(painter, laying)?, begins),
            Page::Folders => {
                let long = self.vault_folders(painter, laying)?;
                let at = laying.parts.iter().find(|p| matches!(p.key, Key::Vault(Bit::Ring | Bit::Slot(Slot::Folder)))).map(|p| p.at.y);
                (long, at.map_or(begins, |y| begins.min(y - self.px(8.0)).max(y + self.px(60.0) - room)))
            }
            Page::Make => (self.vault_make(painter, laying)?, begins),
            Page::Vaults => (self.vault_all(painter, laying)?, begins),
            Page::Choose => (self.vault_choose(painter, laying)?, begins),
            Page::Unlock(id) => (self.vault_unlock(painter, laying, id)?, begins),
            Page::Connect | Page::Step | Page::Key => (self.vault_connect(painter, laying)?, begins),
            Page::Enter => (self.vault_enter(painter, laying)?, begins),
            Page::Away => (self.vault_away(painter, laying)?, begins),
            Page::Master => (self.vault_master(painter, laying)?, begins),
        })
    }

    /// Each piece in its place, or on its way to it; and the new ones come, as what there is becomes what there will be.
    fn vault_comes_in(&self, (there, old): (&[Part], &[Part]), Turned { travels, into, turned, aside }: Turned, shows: bool, rolls: bool) -> Result<()> {
        for (n, p) in there.iter().enumerate() {
            // (Rolled, all is where it was, but for a card cut to what is near.)
            if p.new || rolls && matches!(p.key, Key::Vault(Bit::Under(_))) { p.piece.put(p.at.x, -p.at.y)? } else if !rolls { p.piece.go(p.at.x, -p.at.y, Swing::alone())? }
            if !p.new || !shows || self.quick.vault.laid.is_none() || rolls {
                continue;
            }
            match (&p.key, travels) {
                (Key::Vault(Bit::Round(_) | Bit::Name(_)), Some(_)) if into => {}
                (key, _) if turned && Twin::of(key) != Twin::None && old.iter().any(|p| Twin::of(&p.key) == Twin::of(key)) => {}
                (_, Some(row)) if !into && row == n => p.piece.surface.enter_after(60, 0.0, 0.0)?,
                _ if aside != 0.0 => p.piece.surface.enter_after(50, aside, 0.0)?,
                // (These are in the place of others.)
                (Key::Vault(Bit::Slot(_) | Bit::Said(_) | Bit::Button(..) | Bit::Goes(_)), _) => p.piece.surface.enter_after(60, 0.0, self.px(8.0))?,
                _ => p.piece.surface.enter_after(40, 0.0, 0.0)?,
            }
        }
        Ok(())
    }

    /// What there was goes: with its page to a side, or by itself.
    fn vault_goes_out(&mut self, old: Vec<Part>, Turned { travels, into, aside, .. }: Turned, paged: bool) -> Result<()> {
        for p in old {
            if paged && !matches!(p.key, Key::Vault(Bit::Round(_) | Bit::Name(_))) {
                p.piece.surface.exit(-aside, 0.0)?;
                leave_in(p.piece.surface.visual(), GOES)?;
            } else if travels.is_none() || !paged {
                p.piece.surface.leave()?;
            } else if !into {
                // (On its way to its row: the entry opened again meanwhile takes it back from wherever it is. Kept as long as `bin` keeps things.)
                tidy_soon();
                self.quick.vault.homing.push(p);
                continue;
            }
            self.bin(p);
        }
        Ok(())
    }

    /// The page it is at. `shows`: it was there already, so what is new comes in.
    pub(in crate::bar::quick::subview) fn tell_vault(&mut self, painter: &Painter, body: &mut Body, shows: bool) -> Result<()> {
        let Content::Rows(stand, parts) = &mut body.content else { return Ok(()) };
        if !self.quick.vault.heard {
            return Ok(());
        }
        let mut laying = Laying { stand, old: std::mem::take(parts), parts: Vec::new(), signs: Vec::new(), spots: Vec::new() };
        let desk = &self.quick.vault;
        let page = desk.lays();
        let open = desk.open.filter(|_| page != Page::List).map(|open| open.at.tag);
        let (now, rolls, room, around) = (Laid { page, open, edits: page == Page::Item && desk.edits() }, desk.rolls, self.view_room(), self.view_around().2);
        let paged = desk.laid.filter(|was| (was.page, was.open) != (now.page, now.open));
        // (Its rows turned into lines where they are, or back: it stays as far down as it was.)
        let turned = shows && paged.is_none() && desk.laid.is_some_and(|was| was.edits != now.edits);
        let from = body.roll.to();
        let lists = now.page == Page::List && !desk.side;
        let begins = match paged {
            Some(_) if lists => desk.at,
            Some(_) => 0.0,
            None if desk.tops => 0.0,
            // (A body of its own, just made: where the list was in the one it takes the place of.)
            None if desk.laid.is_none() => if lists { desk.at } else { 0.0 },
            None => from,
        };
        // Where it has been in the last moment, and is on its way from.
        let trail = match desk.trail {
            Some((span, at, when)) if rolls => { let was = if when.elapsed().as_millis() < 300 { span } else { Span { from: at, to: at } }; Span { from: was.from.min(from), to: was.to.max(from) } }
            _ if paged.is_some() => Span { from: begins, to: begins },
            _ => Span { from: from.min(begins), to: from.max(begins) },
        };
        let (long, to) = self.vault_lays(painter, &mut laying, now, (trail, begins, room))?;
        // As high as the list has been: nothing goes from under the pointer, nor as one types.
        let tall = if lists { desk.tall.max(around + long.min(room)) } else { desk.tall };
        let long = long.max((tall - around).min(room));
        let to = rolled(to, 0.0, long, room);
        let row = |parts: &[Part], tag: Option<u64>| parts.iter().position(|p| matches!(p.key, Key::Vault(Bit::Row(one, ..)) if Some(one) == tag));
        let into = paged.is_some_and(|was| was.page == Page::List && now.page == Page::Item);
        // The row that the entry's page comes from, or goes back to.
        let travels = match paged {
            Some(_) if into => row(&laying.old, now.open),
            Some(was) if lists && was.page == Page::Item => row(&laying.parts, was.open),
            _ => None,
        };
        // (The strip may still be rolling: what is seen is where it is by now.)
        let (at, shift) = (if paged.is_some_and(|was| was.page == Page::List) { from } else { desk.at }, if paged.is_some() { to - body.roll.now() } else { 0.0 });
        if paged.is_some() && shift != 0.0 {
            // (What was there stays where it is seen, or goes on its way, though the strip under it is at another place.)
            for p in laying.old.iter().chain(laying.parts.iter().filter(|p| !p.new)).chain(&desk.homing) {
                p.piece.shift(-shift)?;
            }
        }
        if paged.is_some() {
            body.roll.put(to)?;
            self.quick.point(None)?;
        } else if desk.laid.is_none() {
            body.roll.put(to)?;
        } else if !rolls {
            body.roll.go(to)?;
        }
        let side = |was: Laid| if was.page.partial_cmp(&now.page) == Some(std::cmp::Ordering::Less) { 1.0 } else { -1.0 };
        let aside = paged.filter(|was| shows && was.page != now.page).map_or(0.0, |was| side(was) * self.px(SLIDES));
        let Laying { old, parts: there, signs, spots, .. } = laying;
        self.vault_comes_in((&there, &old), Turned { travels, into, turned, aside }, shows, rolls)?;
        if turned {
            self.vault_turns_into(&there, &old)?;
        }
        // (Those of another entry that were on their way to its row are let go of.)
        let homing = if paged.is_some() { std::mem::take(&mut self.quick.vault.homing) } else { Vec::new() };
        if let Some(n) = travels.filter(|_| shows) {
            let (row, page, y) = if into { (&old[n], &there, old[n].at.y + shift) } else { (&there[n], &old, there[n].at.y) };
            self.vault_travels(stand, (row, y), (page, &homing), into)?;
        }
        for p in homing {
            leave_in(p.piece.surface.visual(), 1)?;
            self.bin(p);
        }
        if let Some(slot) = self.quick.vault.shakes
            && let Some(p) = there.iter().find(|p| p.key == key(Bit::Slot(slot)))
        {
            p.piece.surface.shake(self.px(9.0))?;
            self.quick.vault.shakes = None;
        }
        (*parts, body.spots, body.long) = (there, spots, long);
        let desk = &mut self.quick.vault;
        (desk.laid, desk.at, desk.tall) = (Some(now), at, tall);
        (desk.tops, desk.seeks) = (false, false);
        desk.trail = Some(if rolls { (trail, from, Instant::now()) } else { (Span { from: to, to }, to, Instant::now()) });
        // (One that has rolled away isn't seen.)
        if !rolls {
            self.vault_goes_out(old, Turned { travels, into, turned, aside }, paged.is_some())?;
        }
        signs.into_iter().for_each(|sign| self.bin(sign));
        Ok(())
    }
}
