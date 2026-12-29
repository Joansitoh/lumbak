//! What each step of a job is called, for the person who follows it: in few plain words, as whoever does it would say it. And what
//! they are asked before one that matters, with the very words that go out and who gets them.
use super::*;
use lumbak_core::lumbi::judge::{self, Kind};
use lumbak_core::lumbi::{Act, At, Chord, How, Key, Spot, Switch, told};
use lumbak_platform::hands::About;

/// The most of what is written, or of a name, that a step says.
const SOME: usize = 36;

fn some(text: &str) -> String {
    let line = told(text);
    if line.chars().count() <= SOME { line } else { line.chars().take(SOME).collect::<String>().trim_end().to_string() + "…" }
}

/// That step, by its name. `about`: what it is on, once that is known.
pub(super) fn step(tool: &Tool, about: Option<&About>) -> String {
    let nothing = About::default();
    let About { kind, name, app, holds, to } = about.unwrap_or(&nothing);
    let (kind, app) = (*kind, if app.is_empty() { say("the window", "la ventana") } else { app });
    match tool {
        Tool::Local(action) => order(action),
        Tool::Wait(_) => say("Waiting a moment", "Espero un momento").into(),
        Tool::Ask(_) => say("Asking you", "Te pregunto").into(),
        Tool::Windows => say("Seeing which windows are open", "Miro qué ventanas hay").into(),
        Tool::Open(name, None) => say(format!("Opening {name}"), format!("Abro {name}")),
        Tool::Open(name, Some(n)) => say(format!("Opening {name} on monitor {n}"), format!("Abro {name} en el monitor {n}")),
        Tool::Place(_, spot, monitor) => {
            let place = match spot {
                Spot::Front => say(format!("Bringing {app} to the front"), format!("Traigo {app} al frente")),
                Spot::Move => return match monitor {
                    Some(n) => say(format!("Taking {app} to monitor {n}"), format!("Llevo {app} al monitor {n}")),
                    None => say(format!("Bringing {app} to the front"), format!("Traigo {app} al frente")),
                },
                Spot::Left => say(format!("Putting {app} on the left half"), format!("Pongo {app} en la mitad izquierda")),
                Spot::Right => say(format!("Putting {app} on the right half"), format!("Pongo {app} en la mitad derecha")),
                Spot::Top => say(format!("Putting {app} on the top half"), format!("Pongo {app} en la mitad de arriba")),
                Spot::Bottom => say(format!("Putting {app} on the bottom half"), format!("Pongo {app} en la mitad de abajo")),
                Spot::Maximise => say(format!("Maximizing {app}"), format!("Maximizo {app}")),
                Spot::Restore => say(format!("Restoring {app}"), format!("Restauro {app}")),
                Spot::Minimise => say(format!("Minimizing {app}"), format!("Minimizo {app}")),
            };
            match monitor { Some(n) => say(format!("{place}, monitor {n}"), format!("{place}, monitor {n}")), None => place }
        }
        Tool::In(_, act) => match act {
            Act::Look | Act::Controls => say(format!("Looking at {app}"), format!("Miro {app}")),
            Act::Find(words) => { let words = some(words); say(format!("Looking for “{words}”"), format!("Busco «{words}»")) }
            Act::Until(words, _) => { let words = some(words); say(format!("Waiting for “{words}”"), format!("Espero a «{words}»")) }
            Act::Touch(at, how, what) => {
                let what = some(if !name.is_empty() { name } else if let At::Named(name) = at { name } else { what });
                match how {
                    _ if what.is_empty() => say(format!("Clicking in {app}"), format!("Hago clic en {app}")),
                    How::Right => say(format!("Opening the menu of “{what}”"), format!("Abro el menú de «{what}»")),
                    How::Rest => say(format!("Pointing at “{what}”"), format!("Señalo «{what}»")),
                    _ if !to.is_empty() && !holds.is_empty() => sends(to),
                    _ if matches!(kind, Kind::Edit | Kind::Document) => say(format!("Going to “{what}”"), format!("Voy a «{what}»")),
                    _ => say(format!("Pressing “{what}” in {app}"), format!("Pulso «{what}» en {app}")),
                }
            }
            Act::Drag(..) if !name.is_empty() && !to.is_empty() => { let (name, to) = (some(name), some(to)); say(format!("Dragging “{name}” to “{to}”"), format!("Arrastro «{name}» a «{to}»")) }
            Act::Drag(..) => say(format!("Dragging in {app}"), format!("Arrastro en {app}")),
            Act::Type(text, _) => { let text = some(text); say(format!("Writing “{text}”"), format!("Escribo «{text}»")) }
            Act::Key(Key::Enter) if !to.is_empty() && !holds.is_empty() => sends(to),
            Act::Key(Key::Enter) => say("Pressing Enter", "Pulso Intro").into(),
            Act::Key(_) => say("Pressing a key", "Pulso una tecla").into(),
            Act::Chord(chord) => match chord {
                Chord::Find | Chord::Search => say(format!("Opening the search in {app}"), format!("Abro el buscador de {app}")),
                Chord::All => say("Selecting it all", "Lo selecciono todo").into(),
                Chord::Copy => say("Copying it", "Lo copio").into(),
                Chord::Cut => say("Cutting it", "Lo corto").into(),
                Chord::Paste => say("Pasting it", "Lo pego").into(),
                Chord::Undo => say("Undoing it", "Deshago").into(),
                Chord::Address => say("Going to the address bar", "Voy a la barra de direcciones").into(),
                Chord::NewTab => say("Opening a tab", "Abro una pestaña").into(),
                Chord::NextTab | Chord::PreviousTab => say("Changing tabs", "Cambio de pestaña").into(),
                Chord::Back => say("Going back", "Vuelvo atrás").into(),
                Chord::Forward => say("Going forward", "Voy adelante").into(),
                Chord::ZoomIn | Chord::ZoomOut => say("Changing the zoom", "Cambio el zoom").into(),
            },
            Act::Scroll(..) => say(format!("Scrolling in {app}"), format!("Me muevo por {app}")),
        },
    }
}

fn sends(to: &str) -> String { let to = some(to); say(format!("Sending it to {to}"), format!("Se lo envío a {to}")) }

fn order(action: &Action) -> String {
    match action {
        Action::App(App::Open, name) => say(format!("Opening {name}"), format!("Abro {name}")),
        Action::App(App::Switch, name) => say(format!("Going to {name}"), format!("Voy a {name}")),
        Action::App(App::Close, name) => say(format!("Closing {name}"), format!("Cierro {name}")),
        Action::Web(words) => { let words = some(words); say(format!("Searching the web for “{words}”"), format!("Busco «{words}» en la web")) }
        Action::Volume(_) => say("Setting the volume", "Ajusto el volumen").into(),
        Action::Brightness(_) => say("Setting the brightness", "Ajusto el brillo").into(),
        Action::Switch(Switch::Mute, on) => if *on { say("Muting the sound", "Silencio el sonido") } else { say("Unmuting the sound", "Devuelvo el sonido") }.into(),
        Action::Switch(Switch::Quiet, on) => if *on { say("Turning Do not disturb on", "Activo No molestar") } else { say("Turning Do not disturb off", "Quito No molestar") }.into(),
        Action::Switch(kind, on) => {
            let what = if *kind == Switch::Wifi { "Wi-Fi" } else { "Bluetooth" };
            if *on { say(format!("Turning {what} on"), format!("Enciendo el {what}")) } else { say(format!("Turning {what} off"), format!("Apago el {what}")) }
        }
        Action::Play(on) => if *on { say("Playing", "Reproduzco") } else { say("Pausing", "Pauso") }.into(),
        Action::Next | Action::Previous => say("Changing songs", "Cambio de canción").into(),
        Action::Screenshot => say("Taking a screenshot", "Hago una captura").into(),
        Action::Lock => say("Locking the PC", "Bloqueo el PC").into(),
        Action::Desktop => say("Showing the desktop", "Muestro el escritorio").into(),
        Action::Timer(_) => say("Starting a timer", "Pongo un temporizador").into(),
        Action::Page(_) => say("Opening Windows' settings", "Abro la configuración de Windows").into(),
        Action::Stop | Action::Listen | Action::Help => String::new(),
    }
}

/// Why that wasn't done, in two or three words beside it.
pub(super) fn why(tool: &Tool) -> &'static str {
    match tool {
        Tool::In(_, Act::Until(..)) => say("it didn't come", "no ha aparecido"),
        Tool::In(_, Act::Find(_)) => say("not found", "no está"),
        _ => say("it couldn't be done", "no ha podido ser"),
    }
}

/// What is asked before a step of its own, naming it.
pub(super) fn of_the_pc(action: &Action) -> String {
    match action {
        Action::Web(words) => say(format!("Search the web for “{words}”? Google will see it."), format!("¿Buscar «{words}» en la web? Google lo verá.")),
        Action::Lock => say("Lock this PC?", "¿Bloquear este PC?").into(),
        Action::Switch(kind, on) => {
            let what = if *kind == Switch::Wifi { "Wi-Fi" } else { "Bluetooth" };
            if *on { say(format!("Turn {what} on?"), format!("¿Encender el {what}?")) } else { say(format!("Turn {what} off?"), format!("¿Apagar el {what}?")) }
        }
        _ => String::new(),
    }
}

/// And before one in somebody's window: what it is on, and whose. (A name is the window's word, and is in quotes.) `consents`: it is only
/// to see it; `mind`: who will have what is seen.
pub(super) fn question(tool: &Tool, About { kind, name, app, holds, to }: &About, consents: bool, mind: &str) -> String {
    let Tool::In(_, act) = tool else { return String::new() };
    if consents && act.sees() {
        return say(
            format!("May I see {app}? A picture of that window, or the names in it, go to {mind} during this task. If so, press “Allow once”."),
            format!("¿Puedo ver {app}? Una imagen de esa ventana, o los nombres que hay en ella, irán a {mind} durante esta tarea. Si te parece bien, pulsa «Permitir una vez»."),
        )
    }
    match act {
        // (What goes out, whole, and to whom.)
        Act::Key(Key::Enter) | Act::Touch(..) if !holds.is_empty() && !to.is_empty() => say(format!("Send this to {to} in {app}: “{holds}”?"), format!("¿Enviar esto a {to} en {app}: «{holds}»?")),
        Act::Key(Key::Enter) if !holds.is_empty() => say(format!("Press Enter in {app}, with this written: “{holds}”?"), format!("¿Pulsar Intro en {app}, con esto escrito: «{holds}»?")),
        Act::Touch(..) if !holds.is_empty() => say(format!("Press “{name}” in {app}, with this written: “{holds}”?"), format!("¿Pulsar «{name}» en {app}, con esto escrito: «{holds}»?")),
        Act::Key(Key::Enter) => say(format!("Press Enter in {app}?"), format!("¿Pulsar Intro en {app}?")),
        Act::Key(_) => say(format!("Press a key on “{name}” in {app}?"), format!("¿Pulsar una tecla en «{name}» de {app}?")),
        Act::Chord(_) => say(format!("Use a shortcut in {app}?"), format!("¿Usar un atajo en {app}?")),
        Act::Type(text, _) => say(format!("Type this in {app}: “{text}”?"), format!("¿Escribir esto en {app}: «{text}»?")),
        Act::Scroll(..) => say(format!("Turn the wheel over “{name}” in {app}? It may change what it is set to."), format!("¿Girar la rueda sobre «{name}» en {app}? Puede cambiar lo que tiene puesto.")),
        Act::Drag(..) if !name.is_empty() && !to.is_empty() => say(format!("Drag “{name}” to “{to}” in {app}?"), format!("¿Arrastrar «{name}» a «{to}» en {app}?")),
        Act::Drag(_, _, what) => say(format!("Drag that in {app}? It says it is for this: {what}."), format!("¿Arrastrar eso en {app}? Dice que es para esto: {what}.")),
        Act::Touch(_, _, what) if name.is_empty() || *kind == Kind::Other && !judge::said(what, name) => if what.is_empty() {
            say(format!("Click there in {app}? I can't tell what it does."), format!("¿Hacer clic ahí en {app}? No sé qué hace."))
        } else { say(format!("Click there in {app}? It says it is this: {what}."), format!("¿Hacer clic ahí en {app}? Dice que es esto: {what}.")) },
        _ => say(format!("Press “{name}” in {app}?"), format!("¿Pulsar «{name}» en {app}?")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn about(kind: Kind, name: &str, holds: &str, to: &str) -> About { About { kind, name: name.into(), app: "Chat".into(), holds: holds.into(), to: to.into() } }

    /// What goes out is in the question whole, with who gets it, however long it is; and in the list it is a few words.
    #[test]
    fn what_is_sent_is_asked_with_all_its_words() {
        let long = "hola ".repeat(150);
        let enter = Tool::In(None, Act::Key(Key::Enter));
        let asked = question(&enter, &about(Kind::Edit, "Message @Ana", long.trim(), "@Ana"), false, "Claude");
        assert!(asked.contains(long.trim()) && asked.contains("@Ana") && asked.contains("Chat"));
        let button = Tool::In(None, Act::Touch(At::Control(3), How::Once, String::new()));
        assert!(question(&button, &about(Kind::Button, "Send", "hola", "Ana"), false, "Claude").contains("hola"));
        assert!(step(&Tool::In(None, Act::Type(long, None)), None).chars().count() < 60);
        assert!(step(&enter, Some(&about(Kind::Edit, "Message @Ana", "hola", "@Ana"))).contains("@Ana"));
    }

    /// A point with no name is asked about by what whoever thinks says that it is: never as if it were known.
    #[test]
    fn what_has_no_name_says_whose_word_it_is() {
        let click = Tool::In(None, Act::Touch(At::Point(1, 1), How::Once, "the big blue key".into()));
        let asked = question(&click, &about(Kind::Other, "", "", ""), false, "Claude");
        assert!(asked.contains("the big blue key") && asked != question(&click, &about(Kind::Button, "OK", "", ""), false, "Claude"));
        assert!(question(&Tool::In(None, Act::Look), &about(Kind::Other, "", "", ""), true, "Claude").contains("Claude"));
    }
}
