//! The orders understood on the PC, with no model: whole phrases in English and Spanish, and nothing between the lines.
//! What isn't one of them is `None`, and nobody guesses.
use crate::{search::fold, timer};
use std::time::Duration;

/// How loud, or how bright: so much, or so much more or less.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level { Set(u8), By(i8) }

/// How far "up" goes.
const STEP: i8 = 10;

impl Level {
    pub fn from(self, current: u8) -> u8 {
        match self {
            Self::Set(n) => n.min(100),
            Self::By(n) => (i16::from(current) + i16::from(n)).clamp(0, 100) as u8,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum App { Open, Close, Switch }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Switch { Wifi, Bluetooth, Quiet, Mute }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page { Settings, Display, Sound, Wifi, Bluetooth, Night, Notifications, Apps, Update }

/// (With no `Debug`: it has the person's own words.)
#[derive(Clone, PartialEq, Eq)]
pub enum Action {
    Stop, Listen,
    /// What it can do is asked, which it says by itself.
    Help,
    App(App, String), Volume(Level), Brightness(Level), Switch(Switch, bool),
    Play(bool), Next, Previous, Screenshot, Lock, Desktop, Timer(Duration), Web(String), Page(Page),
}

impl Action {
    /// Its words don't say of what: of the PC, or of what was last done.
    pub fn vague(&self) -> bool { matches!(self, Self::Switch(Switch::Mute, _) | Self::Play(_) | Self::Next | Self::Previous) }

    pub fn valid(&self) -> bool {
        match self {
            Self::Stop | Self::Listen | Self::Help => false,
            Self::App(_, s) => name(s),
            Self::Timer(d) => (1..=86400).contains(&d.as_secs()),
            // (Figures alone may be a code or a card's, which have no business in a search.)
            Self::Web(s) => s.len() <= 200 && s.chars().any(char::is_alphabetic) && !s.chars().any(char::is_control),
            Self::Volume(Level::Set(n)) | Self::Brightness(Level::Set(n)) => *n <= 100,
            _ => true,
        }
    }
}

fn name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 60 && s.starts_with(char::is_alphanumeric)
        && s.chars().all(|c| c.is_alphanumeric() || " +-()&'".contains(c))
}

fn after<'a>(s: &'a str, starts: &[&str]) -> Option<&'a str> {
    starts.iter().find_map(|p| s.strip_prefix(p)?.strip_prefix(' '))
}

/// Without its article: "el bloc de notas", "my browser".
fn bare(s: &str) -> &str {
    after(s, &["the", "my", "el", "la", "los", "las", "mi"]).unwrap_or(s)
}

fn page(s: &str) -> Option<Page> {
    Some(match s {
        "settings" | "configuracion" | "ajustes" | "windows settings" | "configuracion de windows" | "ajustes de windows" => Page::Settings,
        "display" | "screen" | "pantalla" => Page::Display,
        "sound" | "sonido" => Page::Sound,
        "wifi" | "wi-fi" | "red" | "network" => Page::Wifi,
        "bluetooth" => Page::Bluetooth,
        "night light" | "luz nocturna" => Page::Night,
        "notifications" | "notification" | "notificaciones" => Page::Notifications,
        "apps" | "aplicaciones" => Page::Apps,
        "windows update" | "actualizaciones" => Page::Update,
        _ => return None,
    })
}

/// The figure a word says, and whether another may follow it ("cuarenta y cinco", "forty five").
fn figure(w: &str) -> Option<(u32, bool)> {
    const WORDS: [(&[&str], u32); 38] = [
        (&["zero", "cero"], 0), (&["one", "uno"], 1), (&["two", "dos"], 2), (&["three", "tres"], 3), (&["four", "cuatro"], 4), (&["five", "cinco"], 5),
        (&["six", "seis"], 6), (&["seven", "siete"], 7), (&["eight", "ocho"], 8), (&["nine", "nueve"], 9), (&["ten", "diez"], 10), (&["eleven", "once"], 11),
        (&["twelve", "doce"], 12), (&["thirteen", "trece"], 13), (&["fourteen", "catorce"], 14), (&["fifteen", "quince"], 15), (&["sixteen", "dieciseis"], 16),
        (&["seventeen", "diecisiete"], 17), (&["eighteen", "dieciocho"], 18), (&["nineteen", "diecinueve"], 19), (&["twenty", "veinte"], 20),
        (&["veintiuno"], 21), (&["veintidos"], 22), (&["veintitres"], 23), (&["veinticuatro"], 24), (&["veinticinco"], 25), (&["veintiseis"], 26),
        (&["veintisiete"], 27), (&["veintiocho"], 28), (&["veintinueve"], 29), (&["thirty", "treinta"], 30), (&["forty", "cuarenta"], 40), (&["fifty", "cincuenta"], 50),
        (&["sixty", "sesenta"], 60), (&["seventy", "setenta"], 70), (&["eighty", "ochenta"], 80), (&["ninety", "noventa"], 90), (&["hundred", "cien"], 100),
    ];
    let n = WORDS.iter().find(|(words, _)| words.contains(&w))?.1;
    Some((n, (20..100).contains(&n) && n % 10 == 0))
}

/// The figures said as words, as figures: only where a figure is what is asked for, never in a name nor in what is searched.
pub fn figures(s: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut words = s.split(' ').peekable();
    while let Some(w) = words.next() {
        // ("Un minuto" is one; "un temporizador" isn't.)
        if matches!(w, "un" | "una" | "a" | "an") && words.peek().is_some_and(|w| ["minut", "hora", "hour", "segund", "second"].iter().any(|u| w.starts_with(u))) {
            out.push("1".into());
            continue;
        }
        let Some((mut n, tens)) = figure(w) else {
            out.push(w.into());
            continue;
        };
        let mut ahead = words.clone();
        if tens && let Some(w) = ahead.next() {
            let unit = if w == "y" { ahead.next() } else { Some(w) };
            if let Some((unit @ 1..=9, _)) = unit.and_then(figure) {
                n += unit;
                words = ahead;
            }
        }
        out.push(n.to_string());
    }
    out.join(" ").replace(" por ciento", "%").replace(" percent", "%")
}

fn level(s: &str) -> Option<Action> {
    match s {
        "louder" | "mas alto" | "mas volumen" | "sube la musica" | "sube el sonido" => return Some(Action::Volume(Level::By(STEP))),
        "quieter" | "mas bajo" | "menos volumen" | "baja la musica" | "baja el sonido" => return Some(Action::Volume(Level::By(-STEP))),
        "mas brillo" | "brighter" => return Some(Action::Brightness(Level::By(STEP))),
        "menos brillo" | "dimmer" => return Some(Action::Brightness(Level::By(-STEP))),
        _ => {}
    }
    let s = [" un poco", " a bit", " a little"].iter().find_map(|end| s.strip_suffix(end)).unwrap_or(s);
    // (How much, and whether it is said to be where to go: "a 40", and not "40" more.)
    let (what, n, to) = match s.rsplit_once(' ') {
        Some((what, n)) if n.starts_with(|c: char| c.is_ascii_digit()) => {
            let n = n.strip_suffix('%').unwrap_or(n).parse::<u8>().ok().filter(|n| *n <= 100)?;
            let without = |ends: &[&str]| ends.iter().find_map(|end| what.strip_suffix(end));
            match (without(&[" un", " by", " en"]), without(&[" to", " at", " al", " a"])) {
                (Some(what), _) => (what, Some(n), false),
                (_, Some(what)) => (what, Some(n), true),
                _ => (what, Some(n), false),
            }
        }
        Some((what, "max" | "maximo" | "maximum")) => (what.strip_suffix(" al").or(what.strip_suffix(" to")).unwrap_or(what), Some(100), true),
        Some((what, "min" | "minimo" | "minimum")) => (what.strip_suffix(" al").or(what.strip_suffix(" to")).unwrap_or(what), Some(0), true),
        _ => (s, None, false),
    };
    let up = ["turn up", "raise", "increase", "sube", "subir", "subeme", "aumenta"];
    let down = ["turn down", "lower", "decrease", "baja", "bajar", "bajame", "reduce"];
    let (what, way) = if let Some(t) = after(what, &up).or_else(|| what.strip_suffix(" up")) {
        (t, 1)
    } else if let Some(t) = after(what, &down).or_else(|| what.strip_suffix(" down")) {
        (t, -1)
    } else {
        (after(what, &["set", "put", "pon", "ponme", "ajusta", "poner"]).unwrap_or(what), 0)
    };
    let by = match n {
        Some(n) if to || way == 0 => Level::Set(n),
        Some(n) => Level::By(n as i8 * way),
        None if way != 0 => Level::By(STEP * way),
        None => return None,
    };
    Some(match bare(what.strip_prefix("turn ").unwrap_or(what)) {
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
    let what = after(bare(what), &["modo"]).unwrap_or(bare(what));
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

fn length(s: &str) -> Option<Duration> {
    match s {
        "media hora" | "half an hour" => Some(Duration::from_secs(1800)),
        s => timer::parse(&figures(s)),
    }
}

/// The order `input` is, if it is one. A stop at its start wins, however long or odd the rest is.
pub fn parse(input: &str) -> Option<Action> {
    let input = &input[..input.floor_char_boundary(1024)];
    // (Each word as it was written, and folded: what is searched goes as written.)
    let words: Vec<(&str, String)> = input.split_whitespace().map(|w| w.trim_matches(|c: char| c.is_control() || ",.!?¿¡\"«»“”".contains(c))).map(|w| (w, fold(w))).filter(|w| !w.1.is_empty()).collect();
    let line = words.iter().map(|w| w.1.as_str()).collect::<Vec<_>>().join(" ");
    let mut s = line.as_str();
    while let Some(t) = after(s, &["hey lumbi", "oye lumbi", "ok lumbi", "lumbi", "please", "por favor", "porfa", "can you", "could you", "puedes", "podrias"]) { s = t }
    let mut said = words.len();
    while let Some((t, n)) = [(" por favor", 2), (" please", 1), (" porfa", 1), (" gracias", 1), (" thanks", 1)].iter().find_map(|(end, n)| Some((s.strip_suffix(end)?, n))) {
        (s, said) = (t, said - n);
    }
    // (These begin as a stop, and are the player's. They are another order, which stops the one before as well.)
    if matches!(s, "stop the music" | "stop music" | "stop the song" | "para la musica" | "para la cancion" | "para musica") { return Some(Action::Play(false)) }
    if matches!(s, "what can you do" | "what can you do for me" | "what else can you do" | "what do you do" | "what are you for" | "how can you help me" | "help" | "help me" | "que puedes hacer" | "que puedes hacer por mi" | "que mas puedes hacer"
        | "que sabes hacer" | "que cosas puedes hacer" | "que cosas sabes hacer" | "que haces" | "para que sirves" | "en que puedes ayudarme" | "en que me puedes ayudar" | "ayuda" | "ayudame") { return Some(Action::Help) }
    let stop = after(s, &["no no no", "no no", "nono", "no", "eh", "oye", "espera", "wait"]).unwrap_or(s);
    if matches!(stop.split(' ').next(), Some("stop" | "para" | "parate" | "cancel" | "cancela" | "cancelalo" | "cancelar" | "detente" | "parar" | "quieto")) {
        return Some(if stop.contains("otra cosa") || stop.contains("something else") { Action::Listen } else { Action::Stop });
    }
    // (The end of such a stop, when it was said apart.)
    if matches!(s, "otra cosa" | "vamos a hacer otra cosa" | "something else" | "let's do something else" | "lets do something else") { return Some(Action::Listen) }
    if input.chars().any(char::is_control) { return None }
    let written = |t: &str| words[said - t.split(' ').count()..said].iter().map(|w| w.0).collect::<Vec<_>>().join(" ");
    let action = match s {
        "mute" | "mute sound" | "mute the sound" | "mute volume" | "silencia" | "silencio" | "silenciar" | "silencia el sonido" | "silencia el volumen" | "quita el sonido" => Action::Switch(Switch::Mute, true),
        "unmute" | "unmute sound" | "unmute the sound" | "quita el silencio" | "activa el sonido" | "pon el sonido" => Action::Switch(Switch::Mute, false),
        "play" | "play music" | "resume" | "reproduce" | "reanuda" | "pon musica" | "pon la musica" | "reproduce musica" | "dale al play" => Action::Play(true),
        "pause" | "pause music" | "pause the music" | "pausa" | "pausa la musica" | "pausar" | "quita la musica" => Action::Play(false),
        "next" | "next song" | "next track" | "skip" | "skip this song" | "siguiente" | "siguiente cancion" | "la siguiente" | "pasa de cancion" | "pasa la cancion" | "salta la cancion" => Action::Next,
        "previous" | "previous track" | "previous song" | "anterior" | "cancion anterior" | "la anterior" => Action::Previous,
        "screenshot" | "take a screenshot" | "captura" | "captura de pantalla" | "haz una captura" | "haz una captura de pantalla" | "haz captura" => Action::Screenshot,
        "lock" | "lock pc" | "lock my pc" | "lock the pc" | "lock the computer" | "bloquea el pc" | "bloquea el equipo" | "bloquea el ordenador" => Action::Lock,
        "show desktop" | "show the desktop" | "muestra el escritorio" | "ver escritorio" | "ver el escritorio" | "mostrar escritorio" | "minimiza todo" | "minimize everything" => Action::Desktop,
        _ => {
            if let Some(a) = level(&figures(s)).or_else(|| switch(s)) { return Some(a) }
            if let Some(t) = after(s, &[
                "timer for", "timer", "set a timer for", "start a timer for", "set a timer of", "pon un temporizador de", "pon un temporizador para", "ponme un temporizador de",
                "temporizador de", "temporizador", "pon una alarma en", "pon una alarma dentro de", "avisame en", "avisame dentro de",
            ]) {
                Action::Timer(length(t)?)
            } else if let Some(t) = after(s, &["search the web for", "search for", "search", "google", "busca en internet", "busca en google", "busca", "buscame", "buscar"]) {
                Action::Web(written(t))
            } else if let Some(t) = after(s, &["close", "cierra", "cierrame", "cerrar"]) {
                Action::App(App::Close, bare(t).into())
            } else if let Some(t) = after(s, &["switch to", "go to", "cambia a", "cambia al", "ve a", "ve al", "cambiar a"]) {
                Action::App(App::Switch, bare(t).into())
            } else {
                let t = bare(after(s, &["open", "launch", "start", "abre", "abrir", "abreme", "inicia", "lanza", "opne", "arbe", "abrre"])?);
                let key = after(t, &["configuracion de", "configuracion del", "ajustes de", "ajustes del", "settings for"]).or_else(|| t.strip_suffix(" settings")).map_or(t, bare);
                page(key).map(Action::Page).unwrap_or_else(|| Action::App(App::Open, t.into()))
            }
        }
    };
    action.valid().then_some(action)
}
