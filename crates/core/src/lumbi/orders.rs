use crate::{search::fold, timer};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level { Set(u8), Up, Down }

impl Level {
    pub fn from(self, current: u8) -> u8 {
        match self {
            Self::Set(n) => n,
            Self::Up => current.saturating_add(10).min(100),
            Self::Down => current.saturating_sub(10),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum App { Open, Close, Switch }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Switch { Wifi, Bluetooth, Quiet, Mute }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page { Settings, Display, Sound, Wifi, Bluetooth, Night, Notifications, Apps, Update }

#[derive(Clone, PartialEq, Eq)]
pub enum Action {
    Stop, Listen, App(App, String), Volume(Level), Brightness(Level), Switch(Switch, bool),
    Play(bool), Next, Previous, Screenshot, Lock, Desktop, Timer(Duration), Web(String), Page(Page),
}

impl Action {
    pub fn valid(&self) -> bool {
        match self {
            Self::Stop | Self::Listen => false,
            Self::App(_, s) => name(s),
            Self::Timer(d) => (1..=86400).contains(&d.as_secs()),
            Self::Web(s) => !s.trim().is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_alphabetic() || " -+".contains(c)),
            Self::Volume(Level::Set(n)) | Self::Brightness(Level::Set(n)) => *n <= 100,
            _ => true,
        }
    }
}

fn name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 60 && s.starts_with(char::is_alphanumeric)
        && s.chars().all(|c| c.is_alphanumeric() || " +-()".contains(c))
}

fn after<'a>(s: &'a str, starts: &[&str]) -> Option<&'a str> {
    starts.iter().find_map(|p| s.strip_prefix(p)?.strip_prefix(' '))
}

fn page(s: &str) -> Option<Page> {
    Some(match s {
        "settings" | "configuracion" | "ajustes" | "windows settings" | "configuracion de windows" => Page::Settings,
        "display" | "pantalla" => Page::Display,
        "sound" | "sonido" => Page::Sound,
        "wifi" | "wi-fi" => Page::Wifi,
        "bluetooth" => Page::Bluetooth,
        "night light" | "luz nocturna" => Page::Night,
        "notifications" | "notificaciones" => Page::Notifications,
        "apps" | "aplicaciones" => Page::Apps,
        "windows update" | "actualizaciones" => Page::Update,
        _ => return None,
    })
}

fn level(s: &str) -> Option<Action> {
    let (what, n) = match s.rsplit_once(' ') {
        Some((what, n)) if n.starts_with(|c: char| c.is_ascii_digit()) => {
            let n = n.strip_suffix('%').unwrap_or(n).parse::<u8>().ok()?;
            if n > 100 { return None }
            ([" to", " at", " al", " a"].iter().find_map(|p| what.strip_suffix(p)).unwrap_or(what), Some(n))
        }
        _ => (s, None),
    };
    let up = ["turn up", "raise", "increase", "sube", "subir", "aumenta"];
    let down = ["turn down", "lower", "decrease", "baja", "bajar", "reduce"];
    let (what, by) = if let Some(t) = after(what, &up).or_else(|| what.strip_suffix(" up")) {
        (t, Some(Level::Up))
    } else if let Some(t) = after(what, &down).or_else(|| what.strip_suffix(" down")) {
        (t, Some(Level::Down))
    } else {
        (after(what, &["set", "pon", "ajusta", "poner"]).unwrap_or(what), None)
    };
    let by = n.map(Level::Set).or(by)?;
    Some(match after(what, &["el", "the"]).unwrap_or(what) {
        "volume" | "volumen" | "vol" | "voluem" | "volumn" | "volunen" | "vloume" | "volmen" | "sonido" => Action::Volume(by),
        "brightness" | "brillo" | "brigthness" | "brilo" => Action::Brightness(by),
        _ => return None,
    })
}

fn switch(s: &str) -> Option<Action> {
    let (what, on) = if let Some(t) = after(s, &["turn on", "enable", "activa", "activar", "enciende", "prende", "pon"]) {
        (t, true)
    } else if let Some(t) = after(s, &["turn off", "disable", "desactiva", "desactivar", "apaga", "quita"]) {
        (t, false)
    } else {
        let (t, on) = s.rsplit_once(' ')?;
        (t.strip_prefix("turn ").unwrap_or(t), match on { "on" => true, "off" => false, _ => return None })
    };
    let what = after(what, &["the", "el modo", "el", "la", "modo"]).unwrap_or(what);
    let kind = match what {
        "wifi" | "wi-fi" | "wi fi" => Switch::Wifi,
        "bluetooth" | "bluetoth" => Switch::Bluetooth,
        "do not disturb" | "no molestar" | "dnd" => Switch::Quiet,
        "mute" | "silencio" => Switch::Mute,
        "night light" | "luz nocturna" => return Some(Action::Page(Page::Night)),
        _ => return None,
    };
    Some(Action::Switch(kind, on))
}

/// A stop at the start wins even over something long or ambiguous. Never correct a target by guessing.
pub fn parse(input: &str) -> Option<Action> {
    let text = fold(&input[..input.floor_char_boundary(1024)]);
    let line = text.split_whitespace().map(|w| w.trim_matches([',', '.', '!', '?', '¿', '¡'])).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    let mut s = line.as_str();
    while let Some(t) = after(s, &["hey lumbi", "oye lumbi", "lumbi", "please", "por favor", "porfa", "can you", "could you", "puedes", "podrias"]) { s = t }
    for end in [" por favor", " please", " porfa", " gracias", " thanks"] {
        s = s.strip_suffix(end).unwrap_or(s);
    }
    let stop = after(s, &["no no", "nono", "no"]).unwrap_or(s);
    if matches!(stop.split_whitespace().next(), Some("stop" | "para" | "parate" | "cancel" | "cancela" | "cancelar" | "detente" | "parar")) {
        return Some(if stop.contains("otra cosa") || stop.contains("something else") { Action::Listen } else { Action::Stop });
    }
    if input.len() > 1024 || input.chars().any(char::is_control) { return None }
    let action = match s {
        "mute" | "mute sound" | "mute volume" | "silencia" | "silencio" | "silenciar" | "silencia el sonido" | "silencia el volumen" => Action::Switch(Switch::Mute, true),
        "unmute" | "unmute sound" | "quita el silencio" | "activa el sonido" => Action::Switch(Switch::Mute, false),
        "play" | "play music" | "resume" | "reproduce" | "reanuda" | "pon musica" | "reproduce musica" => Action::Play(true),
        "pause" | "pause music" | "pausa" | "pausa la musica" | "pausar" => Action::Play(false),
        "next" | "next song" | "next track" | "siguiente" | "siguiente cancion" | "pasa de cancion" => Action::Next,
        "previous" | "previous track" | "anterior" | "cancion anterior" => Action::Previous,
        "screenshot" | "take a screenshot" | "captura" | "captura de pantalla" | "haz una captura" | "haz una captura de pantalla" => Action::Screenshot,
        "lock" | "lock pc" | "lock my pc" | "lock the computer" | "bloquea el pc" | "bloquea el equipo" | "bloquea" => Action::Lock,
        "show desktop" | "show the desktop" | "muestra el escritorio" | "ver escritorio" | "mostrar escritorio" => Action::Desktop,
        _ => {
            if let Some(a) = level(s).or_else(|| switch(s)) { return Some(a) }
            if let Some(t) = after(s, &["timer for", "timer", "set a timer for", "start a timer for", "pon un temporizador de", "temporizador de", "temporizador", "pon una alarma en"]) {
                Action::Timer(timer::parse(t)?)
            } else if let Some(t) = after(s, &["search the web for", "search for", "search", "busca en internet", "busca", "buscar"]) {
                Action::Web(t.into())
            } else if let Some(t) = after(s, &["close", "cierra", "cerrar"]) {
                Action::App(App::Close, t.into())
            } else if let Some(t) = after(s, &["switch to", "go to", "cambia a", "ve a", "cambiar a"]) {
                Action::App(App::Switch, t.into())
            } else {
                let t = after(s, &["open", "launch", "start", "abre", "abrir", "abreme", "inicia", "opne", "arbe"])?;
                let key = after(t, &["configuracion de", "ajustes de", "settings for"]).or_else(|| t.strip_suffix(" settings")).unwrap_or(t);
                page(key).map(Action::Page).unwrap_or_else(|| Action::App(App::Open, t.into()))
            }
        }
    };
    action.valid().then_some(action)
}
