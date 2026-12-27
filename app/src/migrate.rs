//! What the old lumbak had, for the offer to bring it (`bar::sheet::moved`): what its bar looked like, a line for each thing there
//! is to bring, and the answer. And `--migrate`, for who tries it with no window. On stderr only kinds and numbers are said,
//! never a name nor a path.
use crate::bar::{self, moved};
use crate::say;
use lumbak_core::migrate::{Glimpse, Goes, Old, Report};
use lumbak_core::settings::Settings;
use lumbak_core::state::State;
use lumbak_platform::migrate::{Gone, all_of, bring, bring_onto, forget, found as read, old_folder, roaming};
use std::fmt::Display;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Once;

/// `--migrate`: whether it was done, or could be.
pub fn main(from: Option<PathBuf>, data: &Path, over: bool, trial: bool) -> bool {
    let Some(old) = from.or_else(old_folder) else {
        eprintln!("there is no %APPDATA%");
        return false;
    };
    // (Not the settings there are, in a trial: reading a file that makes no sense puts it away.)
    let done = if trial { read(&old, &Settings::default()).map(|had| had.map(|had| had.report)) } else { bring(&old, data, over).map(Some) };
    match &done {
        Ok(Some(report)) => tell(report, trial),
        Ok(None) => eprintln!("trial: there is no old lumbak"),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => eprintln!("not migrated: there are settings here already (--over writes over them)"),
        Err(e) => eprintln!("not migrated: {e}"),
    }
    matches!(done, Ok(Some(_)))
}

fn tell(report: &Report, trial: bool) {
    eprintln!("{}", if trial { "trial: would bring" } else { "brought" });
    let line = |what: &dyn Display, n: usize, why: &dyn Display| eprintln!("  {what}{}{why}", if n > 1 { format!(" ({n})") } else { String::new() });
    report.brought.iter().for_each(|(what, n)| line(what, *n, &""));
    eprintln!("left behind");
    report.left.iter().for_each(|(what, n)| line(what, *n, &format_args!(": {}", what.why())));
    if report.damaged {
        eprintln!("some of what the old one wrote could not be read");
    }
}

/// The old lumbak of that folder: its bar, and what would be brought from it over the settings there are here, in the language
/// in use. One that can't be read is none.
pub fn found(old: &Path, here: &Settings) -> Option<(moved::Old, Vec<String>)> {
    static SAID: Once = Once::new();
    match read(old, here) {
        Ok(had) => had.map(|had| (likeness(&had.glimpse), lines(&had))),
        Err(e) => {
            SAID.call_once(|| eprintln!("lumbak: what the old lumbak had can't be read: {}", e.kind()));
            None
        }
    }
}

/// (One that floated from side to side is drawn as one against its edge, which is what it looks more like.)
fn likeness(was: &Glimpse) -> moved::Old {
    moved::Old { edge: was.edge, floating: !was.wide, icon: was.icon, corners: was.corners, accent: was.accent, pins: was.pins }
}

/// Those that tell most, first: past a few, the offer only says how many more there are.
const TOLD: [Goes; 18] = [
    Goes::Pins,
    Goes::Folders,
    Goes::Look,
    Goes::Accent,
    Goes::Widgets,
    Goes::StartPins,
    Goes::TrayIcons,
    Goes::IconLook,
    Goes::Start,
    Goes::Clock,
    Goes::Corners,
    Goes::Glass,
    Goes::Hiding,
    Goes::Screens,
    Goes::Order,
    Goes::AltTab,
    Goes::Notifications,
    Goes::Language,
];

/// A line for each thing that would be brought. (The update channel is nothing one misses, and goes unsaid.)
fn lines(had: &Old) -> Vec<String> {
    let many = |of: Goes| had.report.brought.iter().find(|(what, _)| *what == of).map_or(0, |(_, n)| *n);
    let counted = |n: usize, one: &str, more: &str| if n == 1 { one.to_string() } else { more.replace("{many}", &n.to_string()) };
    let line = |what: Goes| -> Option<String> {
        let n = many(what);
        // (Its place and its style are one line, and one of them is enough.)
        if n == 0 && !(what == Goes::Look && many(Goes::Place) > 0) {
            return None;
        }
        Some(match what {
            Goes::Pins => counted(n, say("1 pinned app", "1 app anclada"), say("{many} pinned apps", "{many} apps ancladas")),
            Goes::Folders => counted(n, say("1 folder", "1 carpeta"), say("{many} folders", "{many} carpetas")),
            Goes::Look => {
                let edge = bar::edges().into_iter().find(|e| e.0 == had.settings.edge())?.1;
                let look = bar::looks().into_iter().find(|l| l.0 == had.settings.look)?.1;
                say("The bar: {place}, {style}", "La barra: {place}, {style}").replace("{place}", edge).replace("{style}", look)
            }
            Goes::Widgets => match had.settings.widgets.len() {
                0 => return None,
                n => counted(n, "1 widget", "{many} widgets"),
            },
            Goes::StartPins => counted(n, say("1 app pinned to Start", "1 app anclada en Inicio"), say("{many} apps pinned to Start", "{many} apps ancladas en Inicio")),
            Goes::TrayIcons => say("The tray's icons, in their places", "Los iconos de la bandeja, en su sitio").into(),
            Goes::IconLook => say("The look of the icons", "El aspecto de los iconos").into(),
            Goes::Accent => say("Accent color", "Color de acento").into(),
            Goes::Start => say("Start menu", "Menú Inicio").into(),
            Goes::Clock => say("Clock", "Reloj").into(),
            Goes::Corners => say("Corners", "Esquinas").into(),
            Goes::Glass => say("Background effect", "Efecto de fondo").into(),
            Goes::Hiding => say("Hide automatically", "Ocultar automáticamente").into(),
            Goes::Screens => say("Monitors", "Monitores").into(),
            Goes::Order => say("Order of the bar", "Orden de la barra").into(),
            Goes::AltTab => "Alt + Tab".into(),
            Goes::Notifications => say("Notifications", "Notificaciones").into(),
            Goes::Language => say("Language", "Idioma").into(),
            Goes::Place | Goes::Updates => return None,
        })
    };
    TOLD.into_iter().filter_map(line).collect()
}

/// The user wants the old settings: they are written in `data` over what there is here. `pins` is the
/// state from now on, and the settings are answered. None: it couldn't be done, and all is as it was.
pub fn answer(old: &Path, data: &Path, chosen: &Settings, pins: &mut State) -> Option<Settings> {
    let had = bring_onto(old, data, chosen, pins).inspect_err(|e| eprintln!("lumbak: what the old lumbak had wasn't brought, and it will be asked again: {}", e.kind())).ok()?;
    tell(&had.report, false);
    *pins = had.state;
    Some(had.settings)
}

/// What to bring from the folder `old` was answered, and done: it is deleted, by the lumbak that is installed (`placed`). Any other
/// only says what would go.
// ponytail: once, and by itself. If lumbak ends in that second, what was left stays for good: nothing looks for it again, for by then it
// could be of an old lumbak installed anew.
pub fn done_with(old: PathBuf, placed: bool) {
    std::thread::spawn(move || {
        if !placed {
            return eprintln!("trial: would delete the old settings: {}", all_told(&all_of(&old)));
        }
        match roaming().map_or(Ok(0), |roaming| forget(&old, &roaming)) {
            Ok(0) => {}
            Ok(left) => eprintln!("lumbak: of the old settings, {left} files or folders can't be deleted"),
            Err(e) => eprintln!("lumbak: the old settings weren't deleted: {}", e.kind()),
        }
    });
}

fn all_told(all: &[Gone]) -> String {
    let files = all.iter().filter(|one| matches!(one, Gone::File(_))).count();
    format!("{files} files and {} folders", all.len() - files)
}

/// For `--fake-moved`: the folder in `data` of an old lumbak with those `apps` on its bar, two of them in a folder. If there is one already
/// it stays, for who wants to try another.
pub fn pretend(data: &Path, apps: &[String]) -> Option<PathBuf> {
    let old = data.join("made-up old lumbak");
    if !old.exists() {
        write(&old, apps).inspect_err(|e| eprintln!("the made-up old lumbak wasn't written: {e}")).ok()?;
    }
    Some(old)
}

fn write(old: &Path, apps: &[String]) -> io::Result<()> {
    let apps: Vec<String> = apps.iter().map(|app| app.replace('\\', r"\\")).collect();
    let [first, second, rest @ ..] = &apps[..] else { return Ok(()) };
    let settings = format!(
        r##"{{"schema":5,"floating":true,"position":"bottom","accent":"#e0508a","radius":8,"startMenu":"grid","startIcon":"dots","updates":"stable",
"folders":[{{"id":"f1","name":"Work","apps":["{first}","{second}"]}}],"appLooks":{{"{}":{{"tint":"accent"}},"{}":{{"plate":"accent","scale":0.8}}}},
"widgets":[{{"id":"s","type":"system","opts":{{"show":["cpu","ram"],"format":"rings"}}}},{{"id":"c","type":"clock","place":"tray","opts":{{"show":"both","seconds":true}}}}]}}"##,
        rest.first().unwrap_or(first),
        rest.last().unwrap_or(second),
    );
    let pins: Vec<String> = apps.iter().map(|app| format!(r#"{{"app":"{app}"}}"#)).collect();
    let layout: Vec<String> = ["folder:f1"].into_iter().chain(rest.iter().map(String::as_str)).map(|app| format!(r#""{app}""#)).collect();
    std::fs::create_dir_all(old)?;
    std::fs::write(old.join("settings.json"), settings)?;
    std::fs::write(old.join("state.json"), format!(r#"{{"pins":[{}],"layout":[{}]}}"#, pins.join(","), layout.join(",")))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use lumbak_core::accent::Accent;
    use lumbak_core::settings::Language;
    use lumbak_platform::wins::{Button, Win};

    /// One of whom everything there is a line for is brought.
    const SETTINGS: &str = r##"{"schema":5,"floating":true,"position":"top","accent":"#e0508a","radius":8,"glass":{"liquid":0.5},"autoHide":true,"monitors":"primary",
        "startMenu":"board","altTab":true,"altTabView":"list","notifyBanners":"lumbak","lang":"es","updates":"all","bubbleOrder":["tray","main"],
        "folders":[{"id":"f","name":"Secret","apps":["C:\\b.exe","C:\\c.exe"]}],"appLooks":{"*":{"scale":0.8}},
        "widgets":[{"id":"s","type":"system"},{"id":"a","type":"ai"},{"id":"c","type":"clock","place":"tray","opts":{"seconds":true}}]}"##;
    const STATE: &str = r#"{"pins":[{"app":"C:\\Secret.exe"}],"layout":["folder:f"],"startPins":["C:\\Secret.exe"],"trayPins":["C:\\Secret.exe:1"]}"#;

    /// The lines of that one, in the language in use.
    pub fn all_lines() -> Vec<String> {
        lines(&lumbak_core::migrate::read(Some(SETTINGS), Some(STATE), &Settings::default()))
    }

    /// A folder of one test, with that old lumbak in it, which goes with it.
    struct Bench(PathBuf);

    impl Bench {
        fn new(test: &str) -> Bench {
            let dir = std::env::temp_dir().join(format!("lumbak2-moved-{}-{test}", std::process::id()));
            _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("old")).unwrap();
            std::fs::write(dir.join("old").join("settings.json"), SETTINGS).unwrap();
            std::fs::write(dir.join("old").join("state.json"), STATE).unwrap();
            Bench(dir)
        }

        fn at(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for Bench {
        fn drop(&mut self) {
            _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn what_would_be_brought_is_told_in_the_language_in_use_and_by_no_name() {
        let bench = Bench::new("lines");
        let said = |language| {
            crate::lang::choose(language);
            found(&bench.at("old"), &Settings::default()).unwrap()
        };
        let (old, english) = said(Language::En);
        assert_eq!(old, moved::Old { edge: lumbak_core::edge::Edge::Top, floating: true, icon: 28.0, corners: 8.0, accent: [0xe0, 0x50, 0x8a], pins: 3 });
        assert_eq!(english, [
            "3 pinned apps", "1 folder", "The bar: Top, Islands", "Accent color", "2 widgets", "1 app pinned to Start", "The tray's icons, in their places", "The look of the icons", "Start menu",
            "Clock", "Corners", "Background effect", "Hide automatically", "Monitors", "Order of the bar", "Alt + Tab", "Notifications", "Language",
        ]);
        let (_, spanish) = said(Language::Es);
        assert_eq!(spanish, [
            "3 apps ancladas", "1 carpeta", "La barra: Arriba, Islas", "Color de acento", "2 widgets", "1 app anclada en Inicio", "Los iconos de la bandeja, en su sitio", "El aspecto de los iconos",
            "Menú Inicio", "Reloj", "Esquinas", "Efecto de fondo", "Ocultar automáticamente", "Monitores", "Orden de la barra", "Alt + Tab", "Notificaciones", "Idioma",
        ]);
        // (What is here as it was there isn't to be brought.)
        let here = lumbak_core::migrate::read(Some(SETTINGS), None, &Settings::default()).settings;
        assert_eq!(found(&bench.at("old"), &here).unwrap().1.len(), 4);
    }

    #[test]
    fn with_no_old_one_or_one_that_cant_be_read_there_is_nothing_to_ask() {
        let bench = Bench::new("none");
        assert!(found(&bench.at("not there"), &Settings::default()).is_none());
        std::fs::remove_file(bench.at("old").join("state.json")).unwrap();
        std::fs::create_dir(bench.at("old").join("state.json")).unwrap();
        assert!(found(&bench.at("old"), &Settings::default()).is_none());
    }

    #[test]
    fn once_brought_it_is_what_there_is_and_what_was_seen_stays_seen() {
        let bench = Bench::new("brought");
        // (What is in the memory counts, and not what the disk has.)
        let mut pins = State { pins: vec!["mine".into()], welcomed: true, tiles_unfolded: true, update_asked: 7, ..State::default() };
        let now = answer(&bench.at("old"), &bench.at("new"), &Settings { start_with_windows: false, ..Settings::default() }, &mut pins).unwrap();
        assert_eq!((now.accent, now.corners, now.start_with_windows), (Accent::Fixed([0xe0, 0x50, 0x8a]), 8, false));
        assert_eq!(pins.pins, [r"C:\b.exe", r"C:\c.exe", r"C:\Secret.exe", "mine"]);
        assert_eq!((pins.folders.len(), pins.welcomed, pins.moved, pins.tiles_unfolded, pins.update_asked), (1, true, true, true, 7));
        assert_eq!((Settings::load(&bench.at("new")), State::load(&bench.at("new"))), (now, pins));
    }

    #[test]
    fn what_couldnt_be_brought_changes_nothing_and_is_asked_again() {
        let bench = Bench::new("failed");
        let (chosen, was) = (Settings::default(), State { pins: vec!["mine".into()], ..State::default() });
        was.save(&bench.at("new")).unwrap();
        let mut pins = was.clone();
        assert!(answer(&bench.at("not there"), &bench.at("new"), &chosen, &mut pins).is_none());
        std::fs::create_dir(bench.at("new").join("settings.toml")).unwrap(); // (so the settings can't be written)
        assert!(answer(&bench.at("old"), &bench.at("new"), &chosen, &mut pins).is_none());
        assert_eq!((&pins, State::load(&bench.at("new"))), (&was, was.clone()));
        assert!(!pins.moved);
    }

    #[test]
    fn the_trials_old_lumbak_changes_the_bar_and_another_may_take_its_place() {
        let bench = Bench::new("trial");
        let old = pretend(&bench.0, &crate::made_up_pins()).unwrap();
        let had = read(&old, &Settings::default()).unwrap().unwrap();
        assert_eq!((had.state.pins.len(), had.state.folders.len(), had.report.damaged), (7, 1, false));
        assert_eq!(all_told(&all_of(&old)), "2 files and 1 folders");
        assert!([Goes::Accent, Goes::Corners, Goes::IconLook, Goes::Widgets, Goes::Clock, Goes::Start].iter().all(|goes| had.report.brought.iter().any(|b| b.0 == *goes)));
        std::fs::write(old.join("settings.json"), r#"{"position":"top"}"#).unwrap();
        let had = read(&pretend(&bench.0, &[]).unwrap(), &Settings::default()).unwrap().unwrap();
        assert_eq!(had.settings.position, lumbak_core::edge::Edge::Top);
    }

    /// As at a start with them: the pins, and what is only open after them all, wherever it was.
    #[test]
    fn the_brought_pins_come_before_what_is_only_open() {
        // (Windows and apps that no other test has: `folders::lend` knows of theirs.)
        let window = |app: &str, hwnd| Win { hwnd, title: String::new(), app: app.into(), minimized: false };
        let open = |app: &str, hwnd| Button { app: app.into(), windows: vec![window(app, hwnd)], recent: hwnd };
        let mut apps = crate::Apps { all: vec![open("only open", 9001), open("pinned", 9002)], ..Default::default() };
        apps.reorder(&[], &State { pins: vec!["first".into(), "pinned".into()], ..State::default() }, &Settings::default());
        assert_eq!(apps.list.iter().map(|b| &b.app[..]).collect::<Vec<_>>(), ["first", "pinned", "only open"]);
    }
}
