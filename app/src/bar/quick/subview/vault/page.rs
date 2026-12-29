//! How the pages of the passwords' subview are laid. Of the list only what is near what shows is there at all: a vault may have thousands.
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
        let (long, to) = match now.page {
            Page::List if !lists => (self.vault_hint(&mut laying, room)?, begins),
            Page::List => self.vault_list(painter, &mut laying, trail, begins, room)?,
            Page::Item if now.edits => {
                let (long, at) = self.vault_edit(painter, &mut laying)?;
                // (What has the keyboard is seen, with what is said over it.)
                (long, at.filter(|_| desk.seeks).map_or(begins, |(from, to)| begins.min(from - self.px(34.0)).max(to + self.px(20.0) - room)))
            }
            Page::Item => (self.vault_item(painter, &mut laying)?, begins),
            Page::New => (self.vault_new(painter, &mut laying)?, begins),
            Page::Folders => {
                let long = self.vault_folders(painter, &mut laying)?;
                let at = laying.parts.iter().find(|p| matches!(p.key, Key::Vault(Bit::Ring | Bit::Slot(Slot::Folder)))).map(|p| p.at.y);
                (long, at.map_or(begins, |y| begins.min(y - self.px(8.0)).max(y + self.px(60.0) - room)))
            }
            Page::Make => (self.vault_make(painter, &mut laying)?, begins),
            Page::Vaults => (self.vault_all(painter, &mut laying)?, begins),
            Page::Choose => (self.vault_choose(painter, &mut laying)?, begins),
            Page::Unlock(id) => (self.vault_unlock(painter, &mut laying, id)?, begins),
            Page::Connect | Page::Step | Page::Key => (self.vault_connect(painter, &mut laying)?, begins),
            Page::Enter => (self.vault_enter(painter, &mut laying)?, begins),
            Page::Away => (self.vault_away(painter, &mut laying)?, begins),
            Page::Master => (self.vault_master(painter, &mut laying)?, begins),
        };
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
        for p in old {
            // (One that has rolled away isn't seen.)
            if !rolls {
                if paged.is_some() && !matches!(p.key, Key::Vault(Bit::Round(_) | Bit::Name(_))) {
                    p.piece.surface.exit(-aside, 0.0)?;
                    leave_in(p.piece.surface.visual(), GOES)?;
                } else if travels.is_none() || paged.is_none() {
                    p.piece.surface.leave()?;
                } else if !into {
                    // (On its way to its row: the entry opened again meanwhile takes it back from wherever it is. Kept as long as `bin` keeps things.)
                    tidy_soon();
                    self.quick.vault.homing.push(p);
                    continue;
                }
                self.bin(p);
            }
        }
        signs.into_iter().for_each(|sign| self.bin(sign));
        Ok(())
    }

    /// The circle and the name of an entry go from its row, whose top is at `y`, to its page; or back from there, and then the row's own take
    /// their place. Turned round half way they go on from where they are: `homing` are those that were still going back.
    fn vault_travels(&self, stand: &Stand, (row, y): (&Part, f32), (page, homing): (&[Part], &[Part]), into: bool) -> Result<()> {
        let (places, swing) = (self.vault_places(row.at)?, Swing::alone());
        let all = stand.visual().Children()?;
        for p in page {
            let n = match p.key {
                Key::Vault(Bit::Round(_)) => 0,
                Key::Vault(Bit::Name(_)) => 1,
                _ => continue,
            };
            let (x, up, less) = (row.at.x + places[n].x, -(y + places[n].y), LESS[n]);
            // (It is over all that comes and goes.)
            all.Remove(p.piece.surface.visual())?;
            all.InsertAtTop(p.piece.surface.visual())?;
            if into {
                // (One that was going to where its row was before a search is no way to it from where it is.)
                let here = |was: &&Part| was.key == p.key && (was.piece.to().0 - x).abs() < 1.0 && (was.piece.to().1 - up).abs() < 1.0;
                match homing.iter().find(here) {
                    Some(was) => p.piece.takes(&was.piece, 1.0, swing)?,
                    None => p.piece.put(x, up).and_then(|()| p.piece.size(less, 1.0, swing))?,
                }
                p.piece.go(p.at.x, -p.at.y, swing)?;
            } else {
                p.piece.size(p.piece.sized(), less, swing)?;
                p.piece.go(x, up, swing)?;
                // (Once the row's own is there under it: with both half seen at once it would blink.)
                p.piece.surface.fade_after(LANDS + COMES, 0.0)?;
            }
        }
        let Inside::Entry(words, ..) = &row.inside else { return Ok(()) };
        if into {
            // (By a fade of nothing: over the one that brought them, a value that is set may be lost.)
            return leave_in(words.visual(), 1);
        }
        words.visual().SetOpacity(0.0)?;
        words.fade_after(LANDS, 1.0)
    }

    /// Where in an entry's row its circle, its name and its user are.
    fn vault_places(&self, row: Shape) -> Result<[Shape; 3]> {
        let px = |v: f32| self.px(v);
        let (left, side, nh, uh) = (px(WORDS), px(CIRCLE), self.face.measure("0")?.1, self.dim.measure("0")?.1);
        let (top, w) = (((row.h - nh - uh) / 2.0).round(), row.w - left - px(12.0));
        Ok([Shape { x: px(12.0), y: ((row.h - side) / 2.0).round(), w: side, h: side, r: side / 2.0 }, Shape { x: left, y: top, w, h: nh, r: 0.0 }, Shape { x: left, y: top + nh, w, h: uh, r: 0.0 }])
    }

    /// What of the vaults there is to say or to do before anything else: those locked, and those that want something.
    fn vault_news(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, desk, (x, w)) = (|v: f32| self.px(v), &self.quick.vault, self.form_inside());
        let mut y = 0.0;
        for one in desk.mine() {
            let name = &one.name;
            if one.held.is_none() {
                let text = crate::say(format!("{name} is locked"), format!("{name} está cerrado"));
                y = self.form_goes(laying, key(Bit::Goes(text.clone())), y, (LOCK, &text), Spot::Vault(Act::Open(one.id)))? + px(GAP);
                continue;
            }
            if let Stage::Open { sign_in: true, .. } = one.stage {
                let text = crate::say(format!("Sign in to {name} again"), format!("Inicia sesión otra vez en {name}"));
                y = self.form_goes(laying, key(Bit::Goes(text.clone())), y, (WARNS, &text), Spot::Vault(Act::Open(one.id)))? + px(GAP);
            }
            if let Some(fail @ (Fail::Wait | Fail::Changed | Fail::Broken | Fail::Hello)) = one.fail {
                let text = why(fail, Page::List, false);
                let end = self.form_warns(laying, said(text), (x, y + px(12.0), w), text)?;
                y = self.form_card(painter, laying, key(Bit::Card(one.id)), (y, end + px(12.0)))?;
            }
        }
        if let Some(id) = desk.offers {
            let (text, from, half) = (crate::say("Open it with Windows Hello next time?", "¿Abrirla con Windows Hello la próxima vez?"), y, ((w - px(GAP)) / 2.0).round());
            y = self.form_says(laying, said(text), (x, y + px(IN), w), text, &self.face)? + px(12.0);
            let words = [crate::say("Yes", "Sí"), crate::say("Not now", "Ahora no")];
            self.form_button(painter, laying, key(Bit::Button(words[0].into(), true)), (x, y, half), (words[0], true), Some(Spot::Vault(Act::UseHello(id, true))))?;
            y = self.form_button(painter, laying, key(Bit::Button(words[1].into(), false)), (x + half + px(GAP), y, half), (words[1], false), Some(Spot::Vault(Act::UseHello(id, false))))?;
            y = self.form_card(painter, laying, key(Bit::Card(0)), (from, y + px(IN)))?;
        }
        Ok(y)
    }

    /// The entries, those of each group in a card: how long all of it is, and how far down it is to go from `begins`. Only what is near `trail`,
    /// where it has been or is going, is laid.
    fn vault_list(&self, painter: &Painter, laying: &mut Laying, trail: Span, begins: f32, room: f32) -> Result<(f32, f32)> {
        let (px, desk, (x, w), (left, inner)) = (|v: f32| self.px(v), &self.quick.vault, self.form_room(), self.form_inside());
        let mut y = self.vault_news(painter, laying)?;
        if desk.found.is_empty() {
            let text = match desk.index.is_empty() {
                _ if desk.over() == 0.0 => return Ok((y - px(GAP), begins)),
                true => crate::say("There is nothing in it.", "No hay nada en ella."),
                false if desk.query.text().trim().is_empty() => crate::say("There is nothing here.", "Aquí no hay nada."),
                false => crate::say("Nothing is found.", "No se encuentra nada."),
            };
            let end = self.form_says(laying, said(text), (left, y + px(IN), inner), text, &self.dim)? + px(IN);
            let mut end = self.form_card(painter, laying, key(Bit::Under(Group::Found)), (y, end))?;
            // (What isn't there can be made, called as it was searched for.)
            let query = desk.query.text().trim();
            if !query.is_empty() && desk.only != Only::Trash {
                let text = crate::say(format!("New “{query}”"), format!("Crear «{query}»"));
                end = self.form_goes(laying, key(Bit::Goes(text.clone())), end, (PLUS, &text), Spot::Vault(Act::New))? + px(GAP);
            }
            return Ok((self.vault_bin(laying, end)? - px(GAP), begins));
        }
        // Where each one goes.
        let (mut places, mut groups) = (Vec::with_capacity(desk.found.len()), Vec::new());
        for group in desk.found.chunk_by(|a, b| a.0 == b.0) {
            let from = y;
            y += px(if group[0].0 == Group::Found { 4.0 } else { NAMED });
            for _ in group {
                places.push(y);
                y += px(ENTRY);
            }
            y += px(2.0);
            groups.push((group[0].0, from, y));
            y += px(GAP);
        }
        let long = self.vault_bin(laying, y)? - px(GAP);
        // (The chosen one is seen: whole, and with what is over it if it is the first.)
        let one = places[desk.chosen.min(places.len() - 1)];
        let to = if !desk.seeks { begins } else if desk.chosen == 0 { 0.0 } else { begins.min(one).max(one + px(ENTRY) - room) };
        let near = Span { from: trail.from.min(to) - room, to: trail.to.max(to) + 2.0 * room };
        let is_near = |from: f32, to: f32| to > near.from && from < near.to;
        let behind = Shape { x: 0.0, y: one, w: w - px(8.0), h: px(ENTRY) - px(2.0), r: self.form_round(CORNER - 4.0) };
        let part = laying.piece(key(Bit::Chosen), Shape { x: x + px(4.0), y: 0.0, w: 1.0, h: 1.0, r: 0.0 }, |_| Ok(()))?;
        if let Inside::Dots(plate) = &part.inside {
            plate.go(behind)?;
        } else {
            let plate = Plate::new(painter, behind, Color { A: 26, ..WHITE })?;
            part.piece.surface.visual().Children()?.InsertAtTop(plate.visual())?;
            part.inside = Inside::Dots(plate);
        }
        for (group, from, end) in groups {
            if !is_near(from, end) {
                continue;
            }
            let name = match group {
                Group::Lately => crate::say("Used lately", "Usadas hace poco"),
                Group::Favourite => crate::say("Favourites", "Favoritas"),
                Group::All => crate::say("All", "Todas"),
                Group::Found => "",
            };
            if !name.is_empty() {
                laying.piece(key(Bit::Over(group)), Shape { x: left, y: from + px(10.0), w: inner, h: px(OVER - 4.0), r: 0.0 }, |dc| self.dim.draw(dc, name, 0.0, 0.0, inner))?;
            }
            // (Its card is cut where nobody sees it: a plate for thousands would be too high for the graphics.)
            let (from, end) = (from.max(near.from - px(300.0)), end.min(near.to + px(300.0)));
            self.form_card(painter, laying, key(Bit::Under(group)), (from, end))?;
            if let (true, Some(Part { inside: Inside::Dots(plate), .. })) = (desk.rolls, laying.parts.last()) {
                plate.put(plate.to())?;
            }
        }
        let many = desk.told.iter().filter(|one| one.held.is_some()).count() > 1;
        for (n, y) in places.into_iter().enumerate() {
            if y >= near.to {
                break;
            }
            let at = desk.found[n].1;
            if let Some(entry) = desk.entry(at).filter(|_| is_near(y, y + px(ENTRY))) {
                let shape = Shape { x: x + px(4.0), y, w: w - px(8.0), h: px(ENTRY) - px(2.0), r: self.form_round(CORNER - 4.0) };
                laying.spots.push((shape, Spot::Vault(Act::Row(n))));
                self.vault_row(painter, laying, shape, (at, entry), many)?;
            }
        }
        Ok((long, to))
    }

    /// An entry: its circle, its name and its user; and once something of it is copied, what, and how long it stays.
    fn vault_row(&self, painter: &Painter, laying: &mut Laying, shape: Shape, (at, entry): (At, &Item), many: bool) -> Result<()> {
        let [circle, name, user] = self.vault_places(shape)?;
        let copied = self.quick.vault.copied.filter(|copied| copied.tag == Some(at.tag));
        let (why, found) = self.vault_why(at, entry);
        let part = laying.piece(key(Bit::Row(at.tag, many, why)), Shape { w: 1.0, h: 1.0, ..shape }, |_| Ok(()))?;
        // (Nothing is painted on the piece itself, but where its words are goes by how big the row is.)
        part.at = shape;
        if part.new {
            let words = Surface::new(painter, shape.w as u32, shape.h as u32)?;
            words.paint(|dc| {
                self.vault_circle(dc, circle, entry, (&self.face, &self.glyph))?;
                if many {
                    self.vault_mark(dc, circle, at.vault)?;
                }
                self.face.draw(dc, &entry.name, name.x, name.y, name.w)
            })?;
            let own = Surface::new(painter, user.w as u32, user.h.ceil() as u32)?;
            own.paint(|dc| self.dim.draw(dc, found.text(), 0.0, 0.0, user.w))?;
            own.place(user.x, user.y)?;
            let inside = part.piece.surface.visual().Children()?;
            inside.InsertAtTop(words.visual())?;
            inside.InsertAtTop(own.visual())?;
            part.inside = Inside::Entry(words, own, true);
        }
        if let Inside::Entry(_, own, shows) = &mut part.inside
            && *shows == copied.is_some()
        {
            *shows = copied.is_none();
            own.fade(if copied.is_some() { 0.0 } else { 1.0 })?;
        }
        let Some(copied) = copied else { return Ok(()) };
        let (text, pen) = (was_copied(copied.field), self.dim.tinted(WHITE));
        laying.piece(key(Bit::Copied(copied.n)), Shape { x: shape.x + user.x, y: shape.y + user.y, w: user.w - self.px(DIAL + 8.0), h: user.h.ceil(), r: 0.0 }, |dc| pen.draw(dc, text, 0.0, 0.0, f32::MAX))?;
        let side = self.px(DIAL);
        self.vault_rest(painter, laying, copied, (shape.x + shape.w - self.px(14.0) - side, shape.y + ((shape.h - side) / 2.0).round(), side))
    }

    /// What is said under an entry's name, and which of what it has that is: its user, or where it is used; and of one that was found by something else, that: so that it
    /// is seen why it is there.
    fn vault_why(&self, at: At, entry: &Item) -> (u8, Secret) {
        let own = if entry.kind == Of::Unread { crate::say("Can't be read here", "No se puede leer aquí") } else if entry.user.is_empty() { entry.sites.first().map_or("", |site| find::host(site)) } else { &entry.user };
        let desk = &self.quick.vault;
        let query: String = lumbak_core::search::folded(desk.query.text().trim()).collect();
        let has = |text: &str, word: &str| lumbak_core::search::folded(text).collect::<String>().contains(word);
        let left = query.split_whitespace().find(|word| !has(&entry.name, word) && !has(own, word));
        let other = left.filter(|_| entry.kind != Of::Unread).and_then(|word| {
            let places = desk.held(at.vault).map_or(&[][..], |held| held.places());
            let sites = entry.sites.iter().map(|site| find::host(site));
            let all = sites.chain(entry.places.iter().filter_map(|n| places.get(*n)).map(|place| &place.name[..])).chain(entry.extras.iter().map(|extra| own_name(&extra.0, entry)));
            all.enumerate().find(|(_, text)| has(text, word))
        });
        match other {
            Some((n, text)) => (n as u8 + 1, Secret::new(if own.is_empty() { text.to_owned() } else { [own, "  ·  ", text].concat() })),
            None => (0, Secret::new(own.to_owned())),
        }
    }

    /// How long what was copied stays there, from when it was. (Nothing for what isn't taken away.)
    pub(super) fn vault_rest(&self, painter: &Painter, laying: &mut Laying, copied: Copied, (x, y, side): (f32, f32, f32)) -> Result<()> {
        if !copied.hides {
            return Ok(());
        }
        let left = copied.until.saturating_duration_since(Instant::now());
        self.vault_dial(painter, laying, key(Bit::Rest(copied.n)), (x, y, side), (left.as_secs_f32() / COPIED as f32, left), self.lit(false))
    }

    /// A ring with so much of it left, that empties in that time by itself.
    fn vault_dial(&self, painter: &Painter, laying: &mut Laying, key: Key, (x, y, side): (f32, f32, f32), (share, left): (f32, Duration), tint: Tint) -> Result<()> {
        let part = laying.piece(key, Shape { x, y, w: side, h: side, r: 0.0 }, |_| Ok(()))?;
        if part.new {
            let level = Level::new(painter)?;
            let ring = Ring::new(painter, &level, side, self.px(THICK), tint, Color { A: 40, ..WHITE }.into())?;
            level.put(share)?;
            level.drain_from(share, left)?;
            part.piece.surface.visual().Children()?.InsertAtTop(ring.visual())?;
            part.inside = Inside::Ring { _left: Some(level), _ring: ring };
        }
        Ok(())
    }

    /// The letter of an entry in a circle of its own colour, or the sign of what it is.
    fn vault_circle(&self, dc: &Context, at: Shape, entry: &Item, (pen, glyph): (&Text, &Text)) -> Result<()> {
        let hue = hue("", &entry.name, HUES.len());
        match glyph_of(entry.kind) {
            Some(sign) => self.form_circle(dc, at, (sign, hue), glyph),
            None => self.form_circle(dc, at, (&letter(&entry.name), hue), pen),
        }
    }

    /// The same, as big as it is on the entry's own page.
    pub(super) fn vault_face(&self, painter: &Painter, dc: &Context, at: Shape, entry: &Item) -> Result<()> {
        let glyph = if self.flat() { Text::plain_glyphs(painter, self.px(20.0), WHITE)? } else { Text::glyphs(painter, self.px(20.0), WHITE)? };
        // (A new one has no letter yet.)
        if entry.name.is_empty() {
            return self.form_circle(dc, at, (super::fields::sign_of(entry.kind), 1), &glyph);
        }
        self.vault_circle(dc, at, entry, (&self.form_pen(painter, 13.0 / LESS[0])?, &glyph))
    }

    /// Whose it is, small, on its circle: the letter of its manager.
    fn vault_mark(&self, dc: &Context, circle: Shape, vault: u32) -> Result<()> {
        let Some(one) = self.quick.vault.vault(vault) else { return Ok(()) };
        let (letter, side) = (letter(&one.name), self.px(MARK));
        let at = Shape { x: circle.x + circle.w - side + self.px(3.0), y: circle.y + circle.h - side + self.px(2.0), w: side, h: side, r: self.form_round(5.0) };
        fill(dc, at, WHITE)?;
        let pen = self.quick.style.little.tinted(Color { A: 255, R: 24, G: 24, B: 24 });
        let (w, h) = pen.measure(&letter)?;
        pen.draw(dc, &letter, at.x + ((side - w) / 2.0).round(), at.y + ((side - h) / 2.0).round(), f32::MAX)
    }

    /// A line to write in.
    pub(super) fn vault_line(&self, painter: &Painter, laying: &mut Laying, at: (f32, f32, f32), slot: Slot) -> Result<f32> {
        let desk = &self.quick.vault;
        self.form_line(painter, laying, (key(Bit::Slot(slot)), Spot::Vault(Act::Slot(slot))), at, hint(slot), (desk.line(slot), desk.form.on == slot && !desk.works()))
    }

    /// The lines of the page, what went wrong, and the button that goes on: `what` it says, and while it does it.
    pub(super) fn vault_asks(&self, painter: &Painter, laying: &mut Laying, mut y: f32, slots: &[Slot], (what, does): (&str, &str)) -> Result<f32> {
        let (px, desk, (x, w)) = (|v: f32| self.px(v), &self.quick.vault, self.form_inside());
        for slot in slots {
            y = self.vault_line(painter, laying, (x, y, w), *slot)? + px(10.0);
        }
        if let Some(fail) = desk.fails().filter(|fail| (*fail != Fail::Weaker || desk.weaker.is_none()) && desk.company_fails().is_none()) {
            let text = why(fail, desk.page, desk.form.on == Slot::Server);
            y = self.form_warns(laying, said(text), (x, y + px(2.0), w), text)? + px(12.0);
        }
        let (works, ready) = (desk.works(), slots.iter().all(|slot| !desk.line(*slot).text().is_empty()));
        let text = if works { does } else { what };
        self.form_button(painter, laying, key(Bit::Button(text.into(), ready && !works)), (x, y + px(2.0), w), (text, ready && !works), (!works).then_some(Spot::Vault(Act::Go)))
    }

    /// Nothing is connected: which manager.
    fn vault_choose(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, say, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, self.form_inside());
        let texts = [say("Find and copy your passwords here", "Busca y copia aquí tus contraseñas"), say("Your vault only changes when you press Save.", "Tu bóveda solo cambia cuando pulsas Guardar.")];
        let mut y = self.form_says(laying, said(texts[0]), (x, px(IN), w), texts[0], &self.face)? + px(2.0);
        y = self.form_says(laying, said(texts[1]), (x, y, w), texts[1], &self.dim)?;
        y = self.form_card(painter, laying, key(Bit::Card(0)), (0.0, y + px(IN)))?;
        y = self.form_goes(laying, key(Bit::Goes(BITWARDEN.into())), y, ("\u{E8D7}", BITWARDEN), Spot::Vault(Act::Manager))? + px(12.0);
        let text = say("lumbak is not affiliated with Bitwarden.", "lumbak no está afiliado a Bitwarden.");
        self.form_says(laying, said(text), (x, y, w), text, &self.dim)
    }

    /// One is connected: its server and the address; or what its second step asks for.
    fn vault_connect(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, say, desk, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, &self.quick.vault, self.form_inside());
        let mut y = px(IN);
        if desk.page == Page::Connect {
            y = self.vault_servers(painter, laying, (x, y, w))? + px(12.0);
        }
        let text = match (desk.page, desk.vault(desk.signs).map(|one| one.stage)) {
            (Page::Key, _) => say("lumbak can't do your second step. Use your API key: it is on Bitwarden's page, in Settings, Security, Keys.", "lumbak no puede hacer tu segundo paso. Usa tu clave de API: está en la página de Bitwarden, en Ajustes, Seguridad, Claves."),
            (Page::Step, Some(Stage::Needs(Step::Mail))) => say("We've asked Bitwarden to mail you a code.", "Hemos pedido a Bitwarden que te mande un código por correo."),
            (Page::Step, Some(Stage::Needs(Step::NewDevice))) => say("Bitwarden doesn't know this PC yet and has mailed you a code.", "Bitwarden aún no conoce este PC y te ha mandado un código por correo."),
            (Page::Step, Some(Stage::Needs(Step::YubiKey))) => say("Touch your YubiKey.", "Toca tu YubiKey."),
            (Page::Step, _) => say("Write the code of your authenticator app.", "Escribe el código de tu app de autenticación."),
            _ => "",
        };
        let page = desk.page == Page::Connect;
        if !page {
            y = self.form_says(laying, said(text), (x, y, w), text, &self.dim)? + px(12.0);
        }
        if desk.page == Page::Key {
            let opens = say("Open Bitwarden's page", "Abrir la página de Bitwarden");
            y = self.form_button(painter, laying, key(Bit::Button(opens.into(), false)), (x, y, w), (opens, false), Some(Spot::Vault(Act::Web)))? + px(10.0);
        }
        let words = if page { (say("Continue", "Continuar"), say("Looking…", "Mirando…")) } else { (say("Continue", "Continuar"), say("Connecting…", "Conectando…")) };
        y = self.vault_asks(painter, laying, y, &desk.slots(), words)?;
        Ok(self.form_card(painter, laying, key(Bit::Card(0)), (0.0, y + px(IN)))? - px(GAP))
    }

    /// Which server it is on.
    fn vault_servers(&self, painter: &Painter, laying: &mut Laying, at: (f32, f32, f32)) -> Result<f32> {
        let names = ["bitwarden.com", "bitwarden.eu", crate::say("My server", "Mi servidor")];
        let all: Vec<(&str, Act, bool)> = names.into_iter().enumerate().map(|(n, name)| (name, Act::Server(n), self.quick.vault.form.server == n)).collect();
        self.vault_among(painter, laying, 0, at, &all)
    }

    /// One that is locked: nothing of what it has, but how it is opened.
    fn vault_unlock(&self, painter: &Painter, laying: &mut Laying, id: u32) -> Result<f32> {
        let (px, say, desk, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, &self.quick.vault, self.form_inside());
        let (mut y, mut words) = (px(IN), (say("Open", "Abrir"), say("Opening…", "Abriendo…")));
        if desk.again {
            words = (say("Sign in", "Iniciar sesión"), say("Signing in…", "Iniciando sesión…"));
        }
        if desk.by_company(id) {
            return self.vault_company_again(painter, laying, id);
        }
        // (It is on the page for as long as going on means a yes.)
        if desk.weaker == Some(id) {
            let text = why(Fail::Weaker, desk.page, false);
            y = self.form_warns(laying, said(text), (x, y, w), text)? + px(12.0);
            words.0 = say("Yes, it was me", "Sí, he sido yo");
        }
        y = self.vault_asks(painter, laying, y, &[Slot::Master], words)?;
        // (Changed since elsewhere, it is through the company that they come in with the new one.)
        if desk.vault(id).is_some_and(|one| one.fail == Some(Fail::Company) || one.company && one.fail == Some(Fail::Wrong)) {
            y = self.vault_by_company(painter, laying, (x, y + px(GAP), w), true)?;
        }
        // (It keeps its place while the vault is opened: nothing goes from under the pointer.)
        if desk.vault(id).is_some_and(|one| one.stage == Stage::Locked { hello: true } || one.stage == Stage::Working && one.hello == Some(true)) {
            let ready = !desk.works();
            let (text, first) = (say("Open with Windows Hello", "Abrir con Windows Hello"), ready && desk.form.master.text().is_empty());
            y = self.form_button(painter, laying, key(Bit::Button(text.into(), first)), (x, y + px(GAP), w), (text, first), ready.then_some(Spot::Vault(Act::Hello(id))))?;
        }
        Ok(self.form_card(painter, laying, key(Bit::Card(id)), (0.0, y + px(IN)))? - px(GAP))
    }

    /// An entry: what it is called, and each thing it has with what is done with it.
    fn vault_item(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, say, desk, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, &self.quick.vault, self.form_inside());
        let Some((open, entry, held)) = desk.open.and_then(|open| Some((open, desk.entry(open.at)?, desk.held(open.at.vault)?))) else { return Ok(0.0) };
        let (tag, id, at) = (open.at.tag, open.at.tag.wrapping_add(desk.epoch), open.at.entry);
        let (face, side, beside) = (self.form_pen(painter, TITLE)?, px(FACE), px(FACE + 12.0));
        let circle = Shape { x: 0.0, y: 0.0, w: side, h: side, r: side / 2.0 };
        laying.piece(key(Bit::Round(tag)), Shape { x, y: px(IN), ..circle }, |dc| self.vault_face(painter, dc, circle, entry))?;
        let several = desk.mine().count() > 1;
        let what = match entry.kind {
            _ if several => desk.vault(open.at.vault).map_or("", |one| &one.name),
            Of::Login => "",
            Of::Card => say("Card", "Tarjeta"),
            Of::Identity => say("Identity", "Identidad"),
            Of::Note => say("Note", "Nota"),
            Of::Key => say("SSH key", "Clave SSH"),
            Of::Unread => say("Can't be read here", "No se puede leer aquí"),
        };
        let ((_, nh), (_, wh)) = (face.measure("0")?, self.dim.measure("0")?);
        let top = px(IN) + ((side - nh - if what.is_empty() { 0.0 } else { wh }) / 2.0).round();
        let writes = entry.fixed.is_none();
        let room = w - beside - if writes { px(PRESS) } else { 0.0 };
        laying.piece(key(Bit::Name(tag)), Shape { x: x + beside, y: top, w: room, h: nh, r: 0.0 }, |dc| face.draw(dc, &entry.name, 0.0, 0.0, room))?;
        if writes {
            self.vault_press(laying, (x + w - px(PRESS - 8.0), px(IN), side), Act::Edit, super::order::PENCIL, false)?;
        }
        if !what.is_empty() {
            self.form_says(laying, said(what), (x + beside, top + nh, w - beside), what, &self.dim)?;
        }
        let from = self.form_card(painter, laying, key(Bit::Card(0)), (0.0, px(IN) + side + px(IN)))?;
        if entry.kind == Of::Unread {
            return Ok(from - px(GAP));
        }
        let mut y = from + px(6.0);
        let user = Secret::new(entry.user.clone());
        if !entry.user.is_empty() {
            y = self.vault_field(painter, laying, y, (id, Field::User, entry), Some(&user), false)?;
        }
        if desk.barred() {
            y = self.vault_sites(laying, y, id, entry)?;
            let text = say("This one asks for the master password again.", "Esta pide otra vez la contraseña maestra.");
            y = self.form_says(laying, said(text), (x, y + px(8.0), w), text, &self.dim)? + px(10.0);
            y = self.vault_asks(painter, laying, y, &[Slot::Master], (say("Continue", "Continuar"), say("Opening…", "Abriendo…")))?;
            return Ok(self.form_card(painter, laying, key(Bit::Card(1)), (from, y + px(IN)))? - px(GAP));
        }
        // (Opened only to be shown, and gone at the end of this line's turn.)
        let shown = |field: Field| desk.shown.filter(|shown| shown.field == field).and_then(|_| held.open(at, field));
        if entry.password {
            y = self.vault_field(painter, laying, y, (id, Field::Password, entry), shown(Field::Password).as_ref(), true)?;
        }
        if entry.code
            && let Some(secret) = held.open(at, Field::Code)
        {
            y = self.vault_code(painter, laying, y, (id, entry), &secret)?;
        }
        y = self.vault_sites(laying, y, id, entry)?;
        for (n, (_, hides)) in entry.extras.iter().enumerate() {
            let field = Field::Extra(n);
            // ponytail: the entry doesn't tell a yes or no from a text, so one that says just that is shown as the other. Its kind in `Entry::extras` if it ever matters.
            let value = if *hides { shown(field) } else { held.open(at, field).map(|value| match value.text() {
                "true" => Secret::new(say("Yes", "Sí").into()),
                "false" => Secret::new(say("No", "No").into()),
                "" => Secret::new("\u{2013}".into()),
                _ => value,
            }) };
            y = self.vault_field(painter, laying, y, (id, field, entry), value.as_ref(), *hides)?;
        }
        if entry.passkey {
            let text = say("It has a passkey, which only your browser can use.", "Tiene una clave de acceso, que solo puede usar tu navegador.");
            y = self.form_says(laying, said(text), (x, y + px(8.0), w), text, &self.dim)? + px(8.0);
        }
        if entry.files > 0 {
            let text = say("It has files, which you can open in Bitwarden.", "Tiene archivos, que puedes abrir en Bitwarden.");
            y = self.form_says(laying, said(text), (x, y + px(8.0), w), text, &self.dim)? + px(8.0);
        }
        if y > from + px(6.0) {
            y = self.form_card(painter, laying, key(Bit::Card(1)), (from, y + px(6.0)))?;
        } else {
            y = from;
        }
        if entry.notes
            && let Some(notes) = held.open(at, Field::Notes)
        {
            let (from, pen) = (y, self.dim.tinted(Color { A: 235, ..WHITE }));
            y = self.vault_label(painter, laying, (y + px(6.0), px(FIELD) - px(10.0)), (id, Field::Notes, entry), false)?;
            let high = pen.high(notes.text(), w, LINES)?;
            laying.piece(key(Bit::Notes(id)), Shape { x, y, w, h: high, r: 0.0 }, |dc| pen.write(dc, notes.text(), (0.0, 0.0), w, LINES))?;
            y = self.form_card(painter, laying, key(Bit::Card(2)), (from, y + high + px(IN)))?;
        }
        Ok(self.vault_fixed(painter, laying, y, (open.at, entry))? - px(GAP))
    }

    /// Where it is used, each with the key that opens it, if it is a web page.
    fn vault_sites(&self, laying: &mut Laying, mut y: f32, id: u64, entry: &Item) -> Result<f32> {
        let (x, w) = self.form_inside();
        for (n, site) in entry.sites.iter().enumerate().filter(|(_, site)| !site.is_empty()).take(6) {
            let (room, label) = (w - self.px(PRESS), crate::say("Website", "Sitio web"));
            let [lh, vh] = [&self.dim, &self.face].map(|pen| pen.measure("0").map_or(0.0, |size| size.1));
            let top = ((self.px(FIELD) - lh - vh) / 2.0).round();
            laying.piece(key(Bit::Site(id, n)), Shape { x, y: y + top, w: room, h: lh + vh, r: 0.0 }, |dc| {
                self.dim.draw(dc, label, 0.0, 0.0, room)?;
                self.face.draw(dc, find::host(site), 0.0, lh, room)
            })?;
            if find::page(site).is_some() {
                self.vault_press(laying, (x + w - self.px(PRESS - 8.0), y, self.px(FIELD)), Act::Site(n), AWAY, false)?;
            }
            y += self.px(FIELD);
        }
        Ok(y)
    }

    /// A key with only its sign, in the middle of something so `high`.
    pub(super) fn vault_press(&self, laying: &mut Laying, (x, y, high): (f32, f32, f32), act: Act, sign: &str, on: bool) -> Result<()> {
        let at = Shape { x, y: y + ((high - self.px(PRESS)) / 2.0).round(), w: self.px(PRESS), h: self.px(PRESS), r: self.form_round(PRESS / 2.0) };
        laying.spots.push((at, Spot::Vault(act)));
        let pen = if sign == AWAY || sign == PLUS { self.quick.style.mark.tinted(WHITE) } else { self.glyph.clone() };
        laying.piece(key(Bit::Press(act, on)), at, |dc| {
            let (w, h) = pen.measure(sign)?;
            pen.draw(dc, sign, ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX)
        }).map(drop)
    }

    /// What a thing of an entry is called, over it, and the keys at its end: what copies it, or that it was; and what shows it, if it `hides`.
    /// Where what it is goes.
    fn vault_label(&self, painter: &Painter, laying: &mut Laying, (y, high): (f32, f32), (id, field, entry): (u64, Field, &Item), hides: bool) -> Result<f32> {
        let (px, desk, (x, w)) = (|v: f32| self.px(v), &self.quick.vault, self.form_inside());
        let copied = desk.copied.filter(|copied| copied.field == field && copied.tag.is_some());
        let ((_, lh), (_, vh)) = (self.dim.measure("0")?, self.face.measure("0")?);
        let (top, room) = (y + ((px(FIELD) - lh - vh) / 2.0).round(), w - px(PRESS) * if hides { 2.0 } else { 1.0 });
        let text = if copied.is_some() { was_copied(field) } else { called(field, entry) };
        laying.piece(key(Bit::Label(id, field, copied.is_some())), Shape { x, y: top, w: room, h: lh, r: 0.0 }, |dc| self.dim.draw(dc, text, 0.0, 0.0, room))?;
        let end = x + w - px(PRESS - 8.0);
        if let Some(copied) = copied {
            let at = Shape { x: end, y: y + ((high - px(PRESS)) / 2.0).round(), w: px(PRESS), h: px(PRESS), r: self.form_round(PRESS / 2.0) };
            laying.spots.push((at, Spot::Vault(Act::Copy(field))));
            laying.piece(key(Bit::Tick(copied.n)), at, |dc| {
                let mark = self.quick.style.mark.tinted(WHITE);
                let (w, h) = mark.measure(TICK)?;
                mark.draw(dc, TICK, ((at.w - w) / 2.0).round(), ((at.h - h) / 2.0).round(), f32::MAX)
            })?;
            let side = px(DIAL + 4.0);
            self.vault_rest(painter, laying, copied, (at.x + ((at.w - side) / 2.0).round(), at.y + ((at.h - side) / 2.0).round(), side))?;
        } else {
            self.vault_press(laying, (end, y, high), Act::Copy(field), COPY, false)?;
        }
        if hides {
            let on = desk.shown.is_some_and(|shown| shown.field == field);
            self.vault_press(laying, (end - px(PRESS), y, high), Act::Eye(field), if on { "\u{ED1A}" } else { "\u{E7B3}" }, on)?;
        }
        Ok(top + lh)
    }

    /// One thing of an entry. `value`: what it is, to be painted and nothing else; none, dots in its place.
    fn vault_field(&self, painter: &Painter, laying: &mut Laying, y: f32, what: (u64, Field, &Item), value: Option<&Secret>, hides: bool) -> Result<f32> {
        let ((x, w), (id, field, _)) = (self.form_inside(), what);
        let room = w - self.px(PRESS) * if hides { 2.0 } else { 1.0 };
        let one = self.face.measure("0")?.1;
        let high = value.map_or(Ok(one), |value| self.face.high(value.text(), room, 8))?.max(one);
        let top = self.vault_label(painter, laying, (y, self.px(FIELD)), what, hides)?;
        // (Which time it is shown, and never what: a key of a piece stays as long as the piece.)
        let time = match (value, self.quick.vault.shown) {
            (None, _) => 0,
            (Some(_), Some(shown)) if hides => shown.n,
            // (By what it says now: it can be changed while it is seen.)
            (Some(value), _) => SEED.hash_one(value.text()) as u32 | 1 << 31,
        };
        laying.piece(key(Bit::Value(id, field, time)), Shape { x, y: top, w: room, h: high, r: 0.0 }, |dc| match value {
            Some(value) => self.face.write(dc, value.text(), (0.0, 0.0), room, 8),
            None => self.face.draw(dc, DOTS, 0.0, 0.0, room),
        })?;
        Ok(y + self.px(FIELD) + high - one)
    }

    /// Its code, big, with what is left of it; and in its last seconds the one after beside it, which comes to its place at its turn.
    fn vault_code(&self, painter: &Painter, laying: &mut Laying, y: f32, (id, entry): (u64, &Item), secret: &Secret) -> Result<f32> {
        let (px, desk, (x, _)) = (|v: f32| self.px(v), &self.quick.vault, self.form_inside());
        let moment = desk.now();
        let Some((now, left, each)) = digits(secret, moment.as_secs()) else { return Ok(y) };
        let top = self.vault_label(painter, laying, (y, px(CODED)), (id, Field::Code, entry), false)?;
        let (step, late) = (moment.as_secs() / each.max(1), left <= LAST);
        let pen = self.form_pen(painter, DIGITS)?;
        let code = |laying: &mut Laying, digits: &Secret, step: u64, x: f32, after: bool| -> Result<f32> {
            let text = Secret::new(grouped(digits.text()));
            let (w, h) = pen.measure(text.text())?;
            let own = if after { AFTER } else { 1.0 };
            let part = laying.piece(key(Bit::Code(id, step)), Shape { x, y: top + ((h - h * own) * 0.8).round(), w: w.ceil() + 2.0, h, r: 0.0 }, |dc| pen.draw(dc, text.text(), 0.0, 0.0, f32::MAX))?;
            let was = if let Inside::Next(was) = part.inside { Some(was) } else { None };
            if was != Some(after) {
                if was.is_some() || after {
                    part.piece.size(if was == Some(true) { AFTER } else { own }, own, Swing::alone())?;
                }
                part.inside = Inside::Next(after);
            }
            Ok(x + w + px(14.0))
        };
        let side = px(DIAL);
        let next = code(laying, &now, step, x + side + px(10.0), false)?;
        if late && let Some((after, ..)) = digits(secret, moment.as_secs() + left) {
            code(laying, &after, step + 1, next, true)?;
        }
        let left = Duration::from_secs(moment.as_secs() + left).saturating_sub(moment);
        let high = pen.measure("0")?.1;
        let tint = if late { LATE.into() } else { self.lit(false) };
        self.vault_dial(painter, laying, key(Bit::Dial(step, late)), (x, top + ((high - side) / 2.0).round(), side), (left.as_secs_f32() / each as f32, left), tint)?;
        Ok(y + px(CODED) + px(4.0))
    }

    /// Every vault, with how it is, whether Windows Hello opens it, and what takes it from this PC; and at the end, another one.
    fn vault_all(&self, painter: &Painter, laying: &mut Laying) -> Result<f32> {
        let (px, say, desk, (x, w)) = (|v: f32| self.px(v), crate::say::<&'static str>, &self.quick.vault, self.form_inside());
        let mut y = 0.0;
        for one in desk.mine() {
            let from = y;
            let state = match one.stage {
                _ if one.held.is_none() => say("Locked", "Cerrada").into(),
                Stage::Open { as_of, .. } => brought(as_of, one.fail == Some(Fail::Offline)),
                _ => say("Updating…", "Actualizando…").into(),
            };
            let (side, left) = (px(CIRCLE), px(CIRCLE + 12.0));
            let ((_, nh), (_, sh)) = (self.face.measure("0")?, self.dim.measure("0")?);
            laying.piece(key(Bit::Vault(one.id, state.clone())), Shape { x, y: y + px(12.0), w, h: side.max(nh + sh), r: 0.0 }, |dc| {
                self.form_circle(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: side / 2.0 }, (&letter(&one.name), hue("", &one.name, HUES.len())), &self.face)?;
                let top = ((side - nh - sh) / 2.0).round();
                self.face.draw(dc, &one.name, left, top.max(0.0), w - left)?;
                self.dim.draw(dc, &state, left, top.max(0.0) + nh, w - left)
            })?;
            y += px(12.0) + side + px(10.0);
            if let Some(on) = one.hello {
                let (text, high) = (say("Open with Windows Hello", "Abrir con Windows Hello"), px(36.0));
                let th = self.face.measure(text)?.1;
                laying.piece(key(Bit::Label(one.id.into(), Field::Password, false)), Shape { x, y: y + ((high - th) / 2.0).round(), w: w - px(SWITCH.0 + 8.0), h: th, r: 0.0 }, |dc| self.face.draw(dc, text, 0.0, 0.0, f32::MAX))?;
                self.form_switch(painter, laying, (key(Bit::Switch(one.id)), Spot::Vault(Act::UseHello(one.id, !on))), (x + w - px(SWITCH.0), y, high), on)?;
                y += high + px(8.0);
            }
            if one.fail == Some(Fail::Hello) {
                let text = why(Fail::Hello, desk.page, false);
                y = self.form_warns(laying, said(text), (x, y, w), text)? + px(10.0);
            }
            let armed = desk.armed == Some(one.id);
            let text = if armed { say("Press again to forget it", "Pulsa otra vez para olvidarla") } else { say("Forget it on this PC", "Olvidarla en este PC") };
            let at = Shape { x, y, w, h: px(super::super::form::PRESSED), r: self.form_round(12.0) };
            laying.spots.push((at, Spot::Vault(Act::Forget(one.id))));
            laying.piece(key(Bit::Press(Act::Forget(one.id), armed)), at, |dc| {
                let (tw, th) = self.face.measure(text)?;
                fill(dc, Shape { x: 0.0, y: 0.0, ..at }, if armed { RED } else { RAISED })?;
                self.face.draw(dc, text, ((w - tw) / 2.0).round(), ((at.h - th) / 2.0).round(), f32::MAX)
            })?;
            y = self.form_card(painter, laying, key(Bit::Card(one.id)), (from, y + at.h + px(IN)))?;
        }
        let text = say("Connect another one", "Conectar otro");
        self.form_goes(laying, key(Bit::Goes(text.into())), y, (PLUS, text), Spot::Vault(Act::Add))
    }
}
