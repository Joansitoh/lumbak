//! What may be pressed and written in, in somebody else's window. What it says of itself is only a name: it can make a thing
//! be asked about or left alone, and never be trusted more. **What isn't known is asked about.**
use super::{Chord, How, Key};
use crate::search::fold;

/// What a control is, as Windows' accessibility tells it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Kind { Button, Check, Link, Tab, Item, Menu, Combo, Edit, Document, Slider, #[default] Other }

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Button => "button", Self::Check => "switch", Self::Link => "link", Self::Tab => "tab", Self::Item => "item", Self::Menu => "menu item",
            Self::Combo => "list", Self::Edit => "text box", Self::Document => "document", Self::Slider => "slider", Self::Other => "something else",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict { Go, Ask, Never }

/// Whose window that is, by its program's file name.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place { Plain, /** Where what is typed runs. */ Commands, /** Windows' files: their box runs what is typed in it too. */ Files, /** Its settings change the PC. */ Settings }

/// What matters, by how its words begin: in English and in Spanish. (One with a space after it is that word and no longer one: a
/// page isn't a payment, nor is a subject something sent up.) **All of it is asked about whatever the person lets go by itself.**
const MATTERS: &[&str] = &[
    "send", "post", "publish", "submit", "buy", "pay", "order", "checkout", "purchas", "subscri", "unsubscri", "delet", "remov", "eras", "uninstall", "install", "download", "sign", "log ", "login", "logout", "logoff", "logging", "confirm", "accept", "agree", "allow", "grant",
    "transfer", "donat", "reset", "format", "clos", "exit", "quit", "leave", "discard", "replac", "overwrit", "share", "invit", "call", "answer", "account", "secur", "privacy", "admin", "run", "execut", "empty", "clear", "cancel", "shut", "restart", "block", "report", "book", "bid", "vote", "follow", "reply", "forward", "upload", "enable", "disable", "turn", "join", "voice ", "video ", "videocall", "dial", "ring ", "switch ", "kick ", "ban ",
    "envi", "public", "compr", "paga", "pago", "pedi", "pedir", "suscri", "elimin", "borr", "quit", "desinstal", "instal", "descarg", "inici", "cerr", "confirm", "acept", "permit", "conced", "transfer", "donar", "dona ", "dono ", "donac", "donat", "restablec", "formate", "sali", "salir", "descart", "reemplaz", "sobrescrib", "compart", "invit", "llam", "respond", "cuenta", "segur", "privac", "ejecut", "vaci", "cancel", "apag", "reinici", "bloque", "denunci", "reserv", "puj", "vot", "segui", "reenvi", "sube ", "subir", "subid", "unir", "unete", "voz ", "videol", "marcar ", "expuls", "activ", "desactiv", "encend",
];

/// The same, by several words.
const MATTER: &[&str] = &["don t save", "no guardar", "end meeting", "sin guardar"];

/// These only put back what is seen or heard, however they begin.
const BACK: &[&str] = &[
    "exit full screen", "exit fullscreen", "turn off full screen", "salir de pantalla completa", "salir de la pantalla completa", "salir del modo de pantalla completa",
    "quitar silencio", "quitar el silencio", "desactivar silencio", "desactivar el silencio", "activar sonido", "activar el sonido",
];

/// Paying is the person's own to do.
const PAYS: &[&str] = &["pay", "paga", "pagar", "pay now", "place order", "place your order", "pagar ahora", "realizar pedido", "realizar el pago", "confirm payment", "confirm purchase", "confirmar pago", "confirmar compra", "confirmar el pago"];

/// What gives something to somebody else to read.
const SENDS: &[&str] = &["send", "post ", "publish", "submit", "reply", "forward", "share", "envi", "public", "responder", "reenvi", "compart", "tweet"];

/// Buttons that only show, look for or move through something; and a calculator's.
const HARMLESS: &[&str] = &[
    "search", "find", "back", "go back", "refresh", "reload", "home", "menu", "show more", "see more", "more", "expand", "collapse", "zoom in", "zoom out", "new tab", "play", "pause", "page up", "page down", "top", "bottom",
    "buscar", "atras", "volver", "actualizar", "recargar", "inicio", "mostrar mas", "ver mas", "expandir", "contraer", "acercar", "alejar", "nueva pestana", "reproducir", "pausar", "pausa", "arriba", "abajo",
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "plus", "minus", "multiply by", "divide by", "equals", "decimal separator",
    "cero", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "mas", "menos", "multiplicar por", "dividir por", "es igual a", "separador decimal",
];

/// Where nothing is ever written nor pressed: what is secret, and what pays.
const SECRET: &[&str] = &[
    "password", "passcode", "passphrase", "contrasena", "clave", "pin", "otp", "2fa", "cvv", "cvc", "cvv2", "iban", "card number", "credit card", "debit card", "security code", "verification code", "one time", "authentication code", "recovery", "seed phrase", "expiry", "expiration",
    "numero de tarjeta", "tarjeta de credito", "tarjeta de debito", "codigo de seguridad", "codigo de verificacion", "caducidad", "un solo uso", "frase de recuperacion", "senha", "cartao",
];

fn words(name: &str) -> String {
    let name = fold(name);
    let mut out = String::from(" ");
    for word in name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) { out += word; out.push(' '); }
    out
}

/// What it is called says that nobody else is to know what is in it.
pub fn secret(name: &str) -> bool {
    let name = words(name);
    SECRET.iter().any(|s| name.contains(&format!(" {s} ")))
}

fn begins(name: &str, any: &[&str]) -> bool { words(name).split(' ').any(|word| !word.is_empty() && !word.starts_with("borrador") && any.iter().any(|m| m.strip_suffix(' ').map_or_else(|| word.starts_with(m), |m| word == m))) }

fn phrase(name: &str, any: &[&str]) -> bool { let name = words(name); any.iter().any(|p| name.contains(&format!(" {p} "))) }

fn matters(name: &str) -> bool { !BACK.iter().any(|b| words(name).starts_with(&format!(" {b} "))) && (begins(name, MATTERS) || phrase(name, MATTER)) }

/// The same, of a control. What is in a list is called by what it holds too, as a chat by the last thing said in it, and so are some long
/// ones: only how they begin says what they do.
fn does(kind: Kind, name: &str) -> bool {
    let all = words(name);
    let (all, first): (Vec<&str>, _) = (all.split_whitespace().collect(), if kind == Kind::Item { 3 } else { 4 });
    matters(&if kind == Kind::Item || all.len() > 8 { all[..all.len().min(first)].join(" ") } else { all.join(" ") })
}

/// That is a key to send or to publish something.
pub fn sends(name: &str) -> bool { begins(name, SENDS) }

/// All those words are in what was said, together and in their order: however they are written.
pub fn said(order: &str, what: &str) -> bool {
    let what = words(what);
    !what.trim().is_empty() && words(order).contains(&what)
}

/// The app's name is in what was said: whole, or the word of it that people call it by.
pub fn named(order: &str, app: &str) -> bool {
    const MAKERS: [&str; 10] = ["microsoft", "google", "windows", "desktop", "escritorio", "mozilla", "adobe", "apple", "para", "with"];
    said(order, app) || words(app).split(' ').any(|w| w.chars().count() >= 4 && !MAKERS.contains(&w) && said(order, w))
}

/// Who gets what is written in a box called so, in a window with that title: as they say it. Empty, if they don't.
pub fn whom(name: &str, title: &str) -> String {
    const BEFORE: [&str; 17] = ["send a message to", "send message to", "type a message to", "write a message to", "message to", "message", "enviar un mensaje a", "enviar mensaje a", "envia un mensaje a", "escribe un mensaje a", "escribir a", "escribe a", "mensaje para", "mensaje a", "responder a", "reply to", "write to"];
    let all: Vec<&str> = name.split_whitespace().collect();
    let after = BEFORE.iter().find_map(|p| {
        let n = p.split(' ').count();
        (all.len() > n && fold(&all[..n].join(" ")) == **p).then(|| all[n..].join(" "))
    }).filter(|to| !matches!(&*fold(to), "body" | "text" | "box" | "input" | "field" | "content" | "..."));
    after.unwrap_or_else(|| {
        // (A title is "who - app", with how many there are to read before it.)
        let title = title.trim_start_matches(|c: char| "(0123456789) ".contains(c));
        [" - ", " | ", " — ", " – "].iter().filter_map(|by| title.split_once(by)).map(|t| t.0).min_by_key(|t| t.len()).unwrap_or_default().trim().into()
    })
}

/// A window of commands inside another's program.
fn commands(name: &str) -> bool { words(name).split(' ').any(|word| ["terminal", "console", "consola", "command", "commands", "comando", "comandos", "powershell", "shell", "repl"].contains(&word)) }

/// Before pressing that one, or clicking on it.
pub fn press(kind: Kind, name: &str, password: bool, place: Place) -> Verdict {
    let known = !words(name).trim().is_empty();
    match kind {
        Kind::Edit | Kind::Combo if password || secret(name) => Verdict::Never,
        _ if password => Verdict::Never,
        // (Never of what is only in a list: a song may be called so.)
        Kind::Button | Kind::Link | Kind::Menu | Kind::Other if phrase(name, PAYS) && words(name).split(' ').count() < 9 => Verdict::Never,
        // (To put the caret there. A document may be anything that is drawn: a page's own button too.)
        Kind::Edit => Verdict::Go,
        _ if !known => Verdict::Ask,
        // (What it is set to is the last word of its name, and of what matters.)
        Kind::Tab => if words(name).split(' ').any(|w| w.starts_with("clos") || w.starts_with("cerr")) { Verdict::Ask } else { Verdict::Go },
        Kind::Item | Kind::Link | Kind::Combo if !does(kind, name) && place != Place::Files => Verdict::Go,
        Kind::Button if place != Place::Settings && HARMLESS.contains(&words(name).trim()) => Verdict::Go,
        _ => Verdict::Ask,
    }
}

/// Before the pointer does that on it. `what`: what it is for, as whoever thinks says it, which can only have it asked about or left;
/// but where the control has no name it is what there is to judge by. `free`: the person lets what isn't known be done.
pub fn touch(how: How, kind: Kind, name: &str, what: &str, password: bool, place: Place, free: bool) -> Verdict {
    let some = |s: &str| !words(s).trim().is_empty();
    let verdict = press(kind, name, password, place);
    if verdict == Verdict::Never || kind != Kind::Edit && (secret(what) || phrase(what, PAYS)) { return Verdict::Never }
    match how {
        How::Rest => return Verdict::Go,
        // (Where what is typed runs, that button pastes. Else it only shows a menu.)
        How::Right => return if place == Place::Commands || commands(name) { Verdict::Never } else { Verdict::Go },
        How::Once | How::Twice => {}
    }
    if kind == Kind::Edit { return verdict }
    if matters(what) && kind != Kind::Item { return Verdict::Ask }
    if verdict == Verdict::Ask && free && place == Place::Plain && (some(name) || some(what)) && !does(kind, name) { Verdict::Go } else { verdict }
}

/// Before one thing is dragged to another.
pub fn drag(from: (Kind, &str, bool), to: (Kind, &str, bool), what: &str, place: Place, free: bool) -> Verdict {
    let names = [from.1, to.1, what];
    if from.2 || to.2 || place == Place::Commands || names.iter().any(|n| secret(n) || commands(n) || phrase(n, PAYS)) { return Verdict::Never }
    if free && place == Place::Plain && !names.iter().any(|n| matters(n)) { Verdict::Go } else { Verdict::Ask }
}

/// Before the wheel is turned over it: what has a value would change with it.
pub fn scroll(kind: Kind, name: &str, password: bool, free: bool) -> Verdict {
    if password || secret(name) { Verdict::Never } else if matches!(kind, Kind::Slider | Kind::Combo) && !free { Verdict::Ask } else { Verdict::Go }
}

/// Before one of the shortcuts goes to what has the keyboard. `own`: what there is to paste is what it copied itself.
pub fn chord(chord: Chord, kind: Kind, name: &str, password: bool, place: Place, own: bool) -> Verdict {
    if password || secret(name) || place == Place::Commands || commands(name) { return Verdict::Never }
    match chord {
        Chord::Paste if !own => Verdict::Never,
        Chord::Cut | Chord::Paste | Chord::Undo => match write(kind, name, password, place, false) { Verdict::Go => Verdict::Go, _ => Verdict::Never },
        // (In Windows' files these are of the files themselves.)
        Chord::Copy | Chord::Address | Chord::Search if place == Place::Files => Verdict::Never,
        _ => Verdict::Go,
    }
}

/// Before typing that in what has the keyboard. `lines`: there are new lines in it, and the box isn't known to take them. Where it
/// doesn't, Enter with Shift may send.
pub fn write(kind: Kind, name: &str, password: bool, place: Place, lines: bool) -> Verdict {
    if password || secret(name) || matches!(place, Place::Commands | Place::Files) || commands(name) { return Verdict::Never }
    match kind {
        _ if lines && kind != Kind::Document => if looks(name) || address_box(name) || kind != Kind::Edit { Verdict::Never } else { Verdict::Ask },
        Kind::Edit | Kind::Combo => Verdict::Go,
        // (Editors, and some pages: what is written there is seen, and nothing is sent by it.)
        Kind::Document => if place == Place::Plain { Verdict::Go } else { Verdict::Never },
        _ => Verdict::Never,
    }
}

/// Before a letter alone goes to what has the keyboard, where that isn't written in: it is the page's or the player's own shortcut.
pub fn letter(kind: Kind, name: &str, password: bool, place: Place) -> bool {
    !password && !secret(name) && !commands(name) && place == Place::Plain && !matches!(kind, Kind::Edit | Kind::Combo | Kind::Document)
}

/// A box to look for something, or to go to somebody: Enter there sends nothing.
fn looks(name: &str) -> bool {
    const OF: &[&str] = &["search", "find", "filter", "quick switcher", "switcher", "go to", "jump to", "would you like to go", "buscar", "busca", "busqueda", "encontrar", "filtrar", "conmutador rapido", "ir a", "quieres ir", "te gustaria ir", "pesquisar", "pesquisa"];
    // (“Search the messages” is one, and “Message the search team” isn't.)
    phrase(name, OF) && (!talks(name) || words(name).split_whitespace().next().is_some_and(|first| OF.contains(&first)))
}

/// A box to write to somebody in.
fn talks(name: &str) -> bool { begins(name, &["message", "mensaje", "mensagem", "reply", "responder", "respuesta", "comment", "comentari", "chat "]) }

fn address_box(name: &str) -> bool { phrase(name, &["address", "direccion", "direcciones", "url", "endereco", "enderecos"]) }

/// Before that key goes to what has the keyboard. `holds`: what is written there, if it says. `looking`: it is the box that the app's
/// own shortcut to look for something opened.
#[expect(clippy::too_many_arguments, reason = "all there is to know of one thing")]
pub fn key(key: Key, kind: Kind, name: &str, password: bool, place: Place, holds: &str, looking: bool, free: bool) -> Verdict {
    if password || secret(name) || place == Place::Commands || commands(name) { return Verdict::Never }
    match key {
        Key::Enter => {
            if place == Place::Files { return Verdict::Never }
            match kind {
                Kind::Edit | Kind::Combo if address_box(name) => if !address(holds) { Verdict::Never } else if free { Verdict::Go } else { Verdict::Ask },
                // (Whatever else it is, what is in a box may be sent by it: that is asked with everything let go too.)
                Kind::Edit | Kind::Combo => if looks(name) || looking && !talks(name) { Verdict::Go } else { Verdict::Ask },
                // (On a thing that is pressed it presses it.)
                Kind::Button | Kind::Link | Kind::Tab | Kind::Item | Kind::Menu => if press(kind, name, password, place) == Verdict::Never { Verdict::Never } else if free { touch(How::Once, kind, name, "", password, place, true) } else { Verdict::Ask },
                _ => Verdict::Ask,
            }
        }
        // (In what is written it takes a letter; in a list it deletes what is chosen in it, or goes back.)
        Key::Backspace | Key::Delete if !matches!(kind, Kind::Edit | Kind::Combo | Kind::Document) => Verdict::Ask,
        // (It moves a setting.)
        Key::Up | Key::Down | Key::Left | Key::Right | Key::Home | Key::End | Key::PageUp | Key::PageDown if matches!(kind, Kind::Slider | Kind::Check) || place == Place::Settings && kind == Kind::Combo => Verdict::Ask,
        _ => Verdict::Go,
    }
}

/// What goes in a browser's box is words to look for or a page by https, and nothing that runs or opens a file.
pub fn address(text: &str) -> bool {
    let text = text.trim();
    if text.is_empty() || text.chars().any(char::is_control) || text.contains('\\') { return false }
    text.get(..8).is_some_and(|s| s.eq_ignore_ascii_case("https://")) || !text.split_whitespace().next().unwrap_or_default().contains(':')
}

#[cfg(test)]
mod tests {
    use super::*;
    use Verdict::*;

    #[test]
    fn what_matters_is_asked_and_what_is_secret_left_alone() {
        let go = |kind, name| press(kind, name, false, Place::Plain);
        for (kind, name, is) in [
            (Kind::Button, "Enviar", Ask), (Kind::Button, "Send message", Ask), (Kind::Button, "Buscar", Go), (Kind::Button, "Cinco", Go), (Kind::Button, "Frobnicate", Ask), (Kind::Button, "", Ask), (Kind::Button, "Siguiente", Ask), (Kind::Button, "Cerrar", Ask),
            (Kind::Link, "Weather in Rome", Go), (Kind::Link, "Buy now", Ask), (Kind::Link, "Cerrar sesión", Ask), (Kind::Link, "Sign out", Ask), (Kind::Link, "→", Ask), (Kind::Link, "Eliminar cuenta", Ask),
            (Kind::Tab, "Inbox", Go), (Kind::Tab, "Cerrar pestaña", Ask), (Kind::Item, "Song 3", Go), (Kind::Item, "Uninstall", Ask), (Kind::Check, "Dark mode", Ask), (Kind::Menu, "File", Ask),
            (Kind::Edit, "Message", Go), (Kind::Edit, "", Go), (Kind::Edit, "Contraseña", Never), (Kind::Edit, "Card number", Never), (Kind::Edit, "PIN", Never), (Kind::Edit, "Shipping", Go), (Kind::Other, "Canvas", Ask), (Kind::Document, "Page", Ask),
        ] { assert_eq!(go(kind, name), is, "{kind:?} {name}"); }
        assert_eq!(press(Kind::Edit, "Name", true, Place::Plain), Never);
        assert_eq!(press(Kind::Button, "Home", false, Place::Settings), Ask);
        assert_eq!(press(Kind::Item, "holiday.exe", false, Place::Files), Ask);
    }

    /// A chat is called by the last thing said in it: that isn't what pressing on it does.
    #[test]
    fn what_is_in_a_list_is_no_order() {
        let free = |kind, name| touch(How::Once, kind, name, "", false, Place::Plain, true);
        for kind in [Kind::Item, Kind::Button] { assert_eq!(free(kind, "Luis~ 14:07 Borrador: no, lo"), Go); }
        assert_eq!(free(Kind::Item, "Ana ayer te envío el pago"), Go);
        assert_eq!(touch(How::Once, Kind::Item, "Ana ayer hola", "the chat to send it in", false, Place::Plain, true), Go);
        for (kind, name) in [(Kind::Item, "Eliminar chat"), (Kind::Item, "Sign out"), (Kind::Button, "Eliminar borrador"), (Kind::Button, "Borrar"), (Kind::Link, "Click here to delete it"), (Kind::Button, "Compartir pantalla completa")] { assert_eq!(free(kind, name), Ask, "{name}"); }
        for name in ["Salir de pantalla completa (f)", "Quitar silencio (m)", "Exit Fullscreen (f)"] { assert_eq!(free(Kind::Button, name), Go, "{name}"); }
    }

    #[test]
    fn nothing_is_typed_where_it_would_run() {
        assert_eq!(write(Kind::Edit, "Message", false, Place::Plain, false), Go);
        assert_eq!(write(Kind::Document, "Untitled", false, Place::Plain, false), Go);
        for (kind, name, password, place) in [
            (Kind::Edit, "Message", true, Place::Plain), (Kind::Edit, "Clave", false, Place::Plain), (Kind::Edit, "", false, Place::Commands), (Kind::Edit, "Address", false, Place::Files),
            (Kind::Edit, "Terminal 1, pwsh", false, Place::Plain), (Kind::Button, "OK", false, Place::Plain), (Kind::Other, "", false, Place::Plain),
        ] { assert_eq!(write(kind, name, password, place, false), Never, "{name}"); }
    }

    #[test]
    fn enter_is_asked_but_to_search() {
        let enter = |name, place, holds| key(Key::Enter, Kind::Edit, name, false, place, holds, false, false);
        assert_eq!(enter("Buscar", Place::Plain, "gatos"), Go);
        assert_eq!(enter("Message #general", Place::Plain, "hola"), Ask);
        assert_eq!(enter("Address and search bar", Place::Plain, "https://example.com"), Ask);
        for bad in ["javascript:alert(1)", "file:///c:/a.exe", "http://example.com", r"C:\a.exe", ""] { assert_eq!(enter("Barra de direcciones y de búsqueda", Place::Plain, bad), Never, "{bad}"); }
        assert_eq!(enter("Buscar", Place::Files, "cmd"), Never);
        assert_eq!(key(Key::Tab, Kind::Other, "", false, Place::Plain, "", false, false), Go);
        assert_eq!(key(Key::Down, Kind::Slider, "Volume", false, Place::Plain, "", false, false), Ask);
        assert_eq!(key(Key::Down, Kind::Document, "Terminal", false, Place::Plain, "", false, false), Never);
    }

    /// With what isn't known let go by itself, what matters is asked all the same: in both languages, whatever it is on, and by the words it
    /// is said to be for where it has no name.
    #[test]
    fn what_is_let_go_never_sends_buys_nor_deletes() {
        let on = |kind, name, what| touch(How::Once, kind, name, what, false, Place::Plain, true);
        for (kind, name) in [(Kind::Button, "Frobnicate"), (Kind::Button, "Siguiente"), (Kind::Button, "Página siguiente"), (Kind::Check, "Compact view"), (Kind::Menu, "File"), (Kind::Item, "Ana, online"), (Kind::Item, "Donde siempre"), (Kind::Document, "Page"), (Kind::Button, "Subject"), (Kind::Other, "Mensajes")] { assert_eq!(on(kind, name, ""), Go, "{name}"); }
        for name in ["Send", "Enviar", "Publicar", "Post", "Buy now", "Comprar", "Delete", "Eliminar", "Vaciar papelera", "Don't save", "No guardar", "Cerrar", "Install", "Instalar", "Sign in", "Cerrar sesión", "Log out", "Switch account", "Cambiar de cuenta", "Privacy", "Seguridad", "Start voice call", "Llamar", "Videollamada", "General (voice channel)", "Canal de voz General", "Unirse", "Subir archivo", "Transferir"] {
            for kind in [Kind::Button, Kind::Link, Kind::Menu, Kind::Item, Kind::Other] { assert_eq!(on(kind, name, ""), Ask, "{name}"); }
            assert_eq!(on(Kind::Other, "", name), Ask, "{name}");
            assert_eq!(on(Kind::Button, "Go on", name), Ask, "{name}");
        }
        for name in ["Pay", "Pagar", "Pay now", "Pagar ahora", "Place your order", "Confirmar compra"] { assert_eq!((on(Kind::Button, name, ""), on(Kind::Other, "", name)), (Never, Never), "{name}"); }
        assert_eq!((on(Kind::Other, "", "the chat with Ana"), on(Kind::Other, "", ""), on(Kind::Item, "Pay", "")), (Go, Ask, Ask));
        assert_eq!((touch(How::Once, Kind::Other, "", "the chat with Ana", false, Place::Plain, false), touch(How::Once, Kind::Button, "Home", "", false, Place::Settings, true), touch(How::Twice, Kind::Item, "a.exe", "", false, Place::Files, true)), (Ask, Ask, Ask));
        assert_eq!((touch(How::Right, Kind::Item, "Enviar", "", false, Place::Plain, false), touch(How::Rest, Kind::Button, "Send", "", false, Place::Plain, false), touch(How::Right, Kind::Other, "", "", false, Place::Commands, true)), (Go, Go, Never));
        assert_eq!((on(Kind::Edit, "Message", "to send it"), on(Kind::Edit, "Contraseña", "")), (Go, Never));
    }

    #[test]
    fn enter_in_a_chat_is_asked_whatever_is_let_go() {
        let enter = |kind, name, looking, free| key(Key::Enter, kind, name, false, Place::Plain, "hola", looking, free);
        for name in ["Message @Ana", "Mensaje a Ana", "Escribe un mensaje", "Message Search team", "Untitled"] { for looking in [false, true] { assert_eq!(enter(Kind::Edit, name, looking && name != "Untitled", true), Ask, "{name}"); } }
        assert_eq!((enter(Kind::Edit, "Buscar un chat o un mensaje", false, false), enter(Kind::Edit, "Quick switcher", false, false), enter(Kind::Combo, "Conmutador rápido", false, false), enter(Kind::Edit, "", true, false)), (Go, Go, Go, Go));
        assert_eq!((enter(Kind::Document, "Page", false, true), enter(Kind::Button, "Send", false, true), enter(Kind::Item, "Ana", false, true), enter(Kind::Item, "Ana", false, false)), (Ask, Ask, Go, Ask));
        assert_eq!(key(Key::Delete, Kind::Item, "Song", false, Place::Plain, "", false, true), Ask);
    }

    #[test]
    fn shortcuts_drags_and_new_lines() {
        let go = |c, kind, place, own| chord(c, kind, "Message", false, place, own);
        assert_eq!((go(Chord::Paste, Kind::Edit, Place::Plain, false), go(Chord::Paste, Kind::Edit, Place::Plain, true), go(Chord::Copy, Kind::Edit, Place::Commands, true), go(Chord::Undo, Kind::Item, Place::Files, true), go(Chord::Search, Kind::Item, Place::Plain, false)), (Never, Go, Never, Never, Go));
        assert_eq!(chord(Chord::Copy, Kind::Edit, "Password", false, Place::Plain, true), Never);
        let drag = |to, free| drag((Kind::Item, "Song", false), (Kind::Item, to, false), "", Place::Plain, free);
        assert_eq!((drag("My list", false), drag("My list", true), drag("Eliminar", true)), (Ask, Go, Ask));
        assert_eq!((write(Kind::Edit, "Message", false, Place::Plain, true), write(Kind::Document, "", false, Place::Plain, true), write(Kind::Edit, "Buscar", false, Place::Plain, true)), (Ask, Go, Never));
        assert_eq!((scroll(Kind::Slider, "Volume", false, false), scroll(Kind::Item, "Song", false, false)), (Ask, Go));
    }

    #[test]
    fn who_it_is_for_and_what_the_person_said() {
        for (name, title, who) in [("Message @Ana", "", "@Ana"), ("Enviar mensaje a Ana López", "x", "Ana López"), ("Escribe un mensaje", "(3) Ana - WhatsApp", "Ana"), ("Message body", "Lunch | Mail", "Lunch"), ("", "Notepad", ""), ("Message #general", "", "#general")] { assert_eq!(whom(name, title), who, "{name}"); }
        let order = "Pon Discord en el monitor 2, abre el chat con Ana y escríbele: ¿Quedamos a las 8?";
        assert!(said(order, "¿quedamos a las 8?") && said(order, "@Ana") && !said(order, "Quedamos a las 9") && !said(order, "An") && !said(order, " "));
        assert!(named(order, "Discord") && !named(order, "Slack") && named("abre chrome", "Google Chrome") && !named("busca en google", "Google Chrome"));
    }
}
