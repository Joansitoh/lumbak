//! What may be pressed and written in, in somebody else's window. What it says of itself is only a name: it can make a thing
//! be asked about or left alone, and never be trusted more. **What isn't known is asked about.**
use super::Key;
use crate::search::fold;

/// What a control is, as Windows' accessibility tells it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Button, Check, Link, Tab, Item, Menu, Combo, Edit, Document, Slider, Other }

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

/// What matters, by how its words begin: in English and in Spanish.
const MATTERS: &[&str] = &[
    "send", "post", "publish", "submit", "buy", "pay", "order", "checkout", "purchas", "subscri", "unsubscri", "delet", "remov", "eras", "uninstall", "install", "download", "sign", "log", "confirm", "accept", "agree", "allow", "grant",
    "transfer", "donat", "reset", "format", "clos", "exit", "quit", "leave", "discard", "replac", "overwrit", "share", "invit", "call", "answer", "account", "secur", "privacy", "admin", "run", "execut", "empty", "clear", "cancel", "shut", "restart", "block", "report", "book", "bid", "vote", "follow", "reply", "forward", "upload", "enable", "disable", "turn",
    "envi", "public", "compr", "pag", "pedi", "pedir", "suscri", "elimin", "borr", "quit", "desinstal", "instal", "descarg", "inici", "cerr", "confirm", "acept", "permit", "conced", "transfer", "don", "restablec", "formate", "sali", "salir", "descart", "reemplaz", "sobrescrib", "compart", "invit", "llam", "respond", "cuenta", "segur", "privac", "ejecut", "vaci", "cancel", "apag", "reinici", "bloque", "denunci", "reserv", "puj", "vot", "segui", "reenvi", "sub", "activ", "desactiv", "encend",
];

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

fn secret(name: &str) -> bool {
    let name = words(name);
    SECRET.iter().any(|s| name.contains(&format!(" {s} ")))
}

fn matters(name: &str) -> bool { words(name).split(' ').any(|word| !word.is_empty() && MATTERS.iter().any(|m| word.starts_with(m))) }

/// A window of commands inside another's program.
fn commands(name: &str) -> bool { words(name).split(' ').any(|word| ["terminal", "console", "consola", "command", "commands", "comando", "comandos", "powershell", "shell", "repl"].contains(&word)) }

/// Before pressing that one, or clicking on it.
pub fn press(kind: Kind, name: &str, password: bool, place: Place) -> Verdict {
    let known = !words(name).trim().is_empty();
    match kind {
        Kind::Edit | Kind::Combo if password || secret(name) => Verdict::Never,
        _ if password => Verdict::Never,
        // (To put the caret there. A document may be anything that is drawn: a page's own button too.)
        Kind::Edit => Verdict::Go,
        _ if !known => Verdict::Ask,
        // (What it is set to is the last word of its name, and of what matters.)
        Kind::Tab => if words(name).split(' ').any(|w| w.starts_with("clos") || w.starts_with("cerr")) { Verdict::Ask } else { Verdict::Go },
        Kind::Item | Kind::Link | Kind::Combo if !matters(name) && place != Place::Files => Verdict::Go,
        Kind::Button if place != Place::Settings && HARMLESS.contains(&words(name).trim()) => Verdict::Go,
        _ => Verdict::Ask,
    }
}

/// Before typing that in what has the keyboard.
pub fn write(kind: Kind, name: &str, password: bool, place: Place) -> Verdict {
    if password || secret(name) || matches!(place, Place::Commands | Place::Files) || commands(name) { return Verdict::Never }
    match kind {
        Kind::Edit | Kind::Combo => Verdict::Go,
        // (Editors, and some pages: what is written there is seen, and nothing is sent by it.)
        Kind::Document => if place == Place::Plain { Verdict::Go } else { Verdict::Never },
        _ => Verdict::Never,
    }
}

/// Before that key goes to what has the keyboard. `holds`: what is written there, if it says.
pub fn key(key: Key, kind: Kind, name: &str, password: bool, place: Place, holds: &str) -> Verdict {
    if password || secret(name) || place == Place::Commands || commands(name) { return Verdict::Never }
    match key {
        Key::Enter => {
            let (box_, name) = (matches!(kind, Kind::Edit | Kind::Combo), words(name));
            let has = |any: &[&str]| any.iter().any(|w| name.contains(&format!(" {w} ")));
            if place == Place::Files { return Verdict::Never }
            if box_ && has(&["address", "direccion", "direcciones", "url", "endereco", "enderecos"]) { return if address(holds) { Verdict::Ask } else { Verdict::Never } }
            if box_ && has(&["search", "buscar", "busqueda", "pesquisar", "pesquisa"]) { Verdict::Go } else { Verdict::Ask }
        }
        // (In a list of files it goes back; in what is written it takes a letter.)
        Key::Backspace if !matches!(kind, Kind::Edit | Kind::Combo | Kind::Document) => Verdict::Ask,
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

    #[test]
    fn nothing_is_typed_where_it_would_run() {
        assert_eq!(write(Kind::Edit, "Message", false, Place::Plain), Go);
        assert_eq!(write(Kind::Document, "Untitled", false, Place::Plain), Go);
        for (kind, name, password, place) in [
            (Kind::Edit, "Message", true, Place::Plain), (Kind::Edit, "Clave", false, Place::Plain), (Kind::Edit, "", false, Place::Commands), (Kind::Edit, "Address", false, Place::Files),
            (Kind::Edit, "Terminal 1, pwsh", false, Place::Plain), (Kind::Button, "OK", false, Place::Plain), (Kind::Other, "", false, Place::Plain),
        ] { assert_eq!(write(kind, name, password, place), Never, "{name}"); }
    }

    #[test]
    fn enter_is_asked_but_to_search() {
        let enter = |name, place, holds| key(Key::Enter, Kind::Edit, name, false, place, holds);
        assert_eq!(enter("Buscar", Place::Plain, "gatos"), Go);
        assert_eq!(enter("Message #general", Place::Plain, "hola"), Ask);
        assert_eq!(enter("Address and search bar", Place::Plain, "https://example.com"), Ask);
        for bad in ["javascript:alert(1)", "file:///c:/a.exe", "http://example.com", r"C:\a.exe", ""] { assert_eq!(enter("Barra de direcciones y de búsqueda", Place::Plain, bad), Never, "{bad}"); }
        assert_eq!(enter("Buscar", Place::Files, "cmd"), Never);
        assert_eq!(key(Key::Tab, Kind::Other, "", false, Place::Plain, ""), Go);
        assert_eq!(key(Key::Down, Kind::Slider, "Volume", false, Place::Plain, ""), Ask);
        assert_eq!(key(Key::Down, Kind::Document, "Terminal", false, Place::Plain, ""), Never);
    }
}
