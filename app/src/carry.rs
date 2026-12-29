//! The configuration out to a file and in from one, on the loop's side (`lumbak_core::carry` has what goes in it): the dialogs and
//! the disk on a thread of their own, what the settings say of it, and the way back from the last one that came.
use super::*;
use lumbak_core::carry as rules;
use lumbak_core::store;
use lumbak_platform::{pc, pick};
use std::cell::{Cell, RefCell};
use std::io::Read;
use std::path::Path;

/// What the settings' buttons ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Out,
    In,
    /// What there was before the last one that came.
    Back,
    /// What is pinned to Windows' taskbar (`bar_pins`).
    Pins,
    /// What to tell those who make lumbak of a fault (`lumbak_core::report`).
    Report,
}

/// How the last thing asked for went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told {
    Nothing,
    Kept,
    NotKept,
    Brought,
    NotRead,
    /// The file is of something else.
    NotOurs,
    Back,
    Reported,
    NotReported,
}

/// What comes to the loop from the thread.
enum Came {
    Kept(bool),
    Reported(bool),
    /// A file, if it could be read. (Nothing of it is known yet.)
    File(Option<String>),
    Back(String),
}

thread_local! {
    // (Here for the settings' window, which asks as it lays its page out.)
    static TOLD: Cell<Told> = const { Cell::new(Told::Nothing) };
    // ponytail: in memory, so there is a way back until lumbak ends. A file of its own, if somebody misses it.
    static BEFORE: RefCell<Option<String>> = const { RefCell::new(None) };
}
static CAME: Mutex<Vec<Came>> = Mutex::new(Vec::new());
static ASKING: AtomicBool = AtomicBool::new(false);

/// The settings' window opens: what it said the last time is old.
pub fn fresh() {
    TOLD.set(Told::Nothing);
}

/// Whether there is something to go back to.
pub fn can_go_back() -> bool {
    BEFORE.with_borrow(Option::is_some)
}

/// What the two rows of the settings say under their names.
pub fn hints() -> [&'static str; 2] {
    let told = TOLD.get();
    let out = match told {
        Told::Kept => say("Exported.", "Exportada."),
        Told::NotKept => say("It couldn't be saved there. Try another folder.", "No se ha podido guardar ahí. Prueba en otra carpeta."),
        _ => say("The options, pins and icons. No accounts or passwords.", "Las opciones, lo anclado y los iconos. Sin cuentas ni contraseñas."),
    };
    let brought = match told {
        Told::Brought => say("Imported.", "Importada."),
        Told::Back => say("Undone. Everything is as you had it.", "Deshecho. Todo está como lo tenías."),
        Told::NotRead => say("The file couldn't be read.", "No se ha podido leer el archivo."),
        Told::NotOurs => say("That file isn't a lumbak configuration.", "Ese archivo no es una configuración de lumbak."),
        _ => say("It replaces what you have now. You can undo it.", "Sustituye a lo que tienes ahora. Se puede deshacer."),
    };
    [out, brought]
}

/// What the report's row says under its name.
pub fn report_hint() -> &'static str {
    match TOLD.get() {
        Told::Reported => say("Saved. Drag it onto the page that opened.", "Guardado. Arrástralo a la página que se ha abierto."),
        Told::NotReported => say("It couldn't be saved there. Try another folder.", "No se ha podido guardar ahí. Prueba en otra carpeta."),
        _ => say("What failed, your PC and your options, in a file you can read. You send it.", "Lo que ha fallado, tu PC y tus opciones, en un archivo que puedes leer. Lo envías tú."),
    }
}

#[cfg(test)]
pub fn tells(told: Told, before: Option<&str>) {
    TOLD.set(told);
    BEFORE.set(before.map(String::from));
}

fn home() -> String {
    std::env::var("USERPROFILE").unwrap_or_default()
}

fn came(what: Came) {
    CAME.lock().unwrap_or_else(PoisonError::into_inner).push(what);
    post(WM_CARRY);
}

/// A button was clicked, in the window `owner`: the answer comes with a `WM_CARRY`. A trial asks nobody: the file is `made_up`.
pub fn press(ask: Ask, owner: HWND, chosen: &Settings, pins: &State, made_up: Option<PathBuf>) {
    if ask == Ask::Back {
        return BEFORE.take().into_iter().for_each(|text| came(Came::Back(text)));
    }
    if ASKING.swap(true, Relaxed) {
        return;
    }
    fresh();
    let text = (ask == Ask::Out).then(|| rules::out(chosen, pins, &home()));
    let owner = owner.0 as isize;
    std::thread::spawn(move || {
        let kind = (say("lumbak configuration", "Configuración de lumbak"), "*.toml");
        let path = made_up.map(|path| path.to_string_lossy().into_owned()).or_else(|| match ask {
            Ask::Out => pick::save(owner, say("Export the configuration", "Exportar la configuración"), kind, "lumbak.toml"),
            _ => pick::pick(owner, say("Import a configuration", "Importar una configuración"), Some(kind)),
        });
        ASKING.store(false, Relaxed);
        if let Some(path) = path {
            came(match text {
                Some(text) => Came::Kept(store::replace(Path::new(&path), text.as_bytes()).is_ok()),
                None => Came::File(read(Path::new(&path)).ok()),
            });
        }
    });
}

/// Where a fault is told of.
const ISSUES: &str = "https://github.com/Joansitoh/lumbak/issues/new";

/// The report's button was clicked, in the window `owner`: a file where the user says, and then that file in its folder beside the
/// page where a fault is told of. Nothing is sent: the user reads it, and takes it there or not. The logs are in `data`. A trial
/// asks nobody nor opens anything: the file is `made_up`.
pub fn report(owner: HWND, chosen: &Settings, data: &Path, made_up: Option<PathBuf>) {
    if ASKING.swap(true, Relaxed) {
        return;
    }
    fresh();
    let (owner, chosen, data, used) = (owner.0 as isize, chosen.clone(), data.to_path_buf(), crate::own::look());
    std::thread::spawn(move || {
        let trial = made_up.is_some();
        let path = made_up.map(|path| path.to_string_lossy().into_owned());
        let path = path.or_else(|| pick::save(owner, say("Create a report", "Crear un informe"), (say("Text", "Texto"), "*.txt"), "lumbak-report.txt"));
        ASKING.store(false, Relaxed);
        let Some(path) = path else { return };
        let (version, windows) = (crate::update::said_version(), pc::windows());
        let mb = |bytes: u64| bytes / (1 << 20);
        let about = [
            ("lumbak", version.clone()),
            ("Windows", windows.clone()),
            ("Graphics", pc::cards()),
            ("Monitors", pc::monitors()),
            ("Processors", lumbak_platform::own::processors().to_string()),
            ("Used by lumbak", format!("{:.0} s of processor, {} MB now, {} MB at most", used.used.as_secs_f32(), mb(used.memory), mb(used.peak))),
        ];
        // (A log may end in the middle of a letter, if it fell there.)
        let log = |name: &str| std::fs::read(data.join(name)).map(|bytes| String::from_utf8_lossy(&bytes).into_owned()).unwrap_or_default();
        let logs = [("Log of this run", log("last.log")), ("Log of the run before", log("before.log"))];
        let done = store::replace(Path::new(&path), lumbak_core::report::text(&about, &chosen, &logs, &home()).as_bytes()).is_ok();
        if done && !trial {
            let body = format!("**What happens**\n\n\n**What you were doing**\n\n\n**Report**\n<!-- Drag lumbak-report.txt here -->\n\n\nlumbak {version}, Windows {windows}\n");
            lumbak_platform::programs::show_file(&path);
            lumbak_platform::wins::launch(&lumbak_core::report::issue(ISSUES, &body));
        }
        came(Came::Reported(done));
    });
}

/// What is in it, and no more than a configuration can have. (What isn't text is of no use to anybody: it won't be one.)
fn read(path: &Path) -> std::io::Result<String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?.take(rules::MOST + 1).read_to_end(&mut bytes)?;
    Ok(if bytes.len() as u64 > rules::MOST { String::new() } else { String::from_utf8(bytes).unwrap_or_default() })
}

/// A `WM_CARRY` came. With a configuration to have: `pins` is the state from now on, written down in `keep` (none: nowhere), and the
/// settings are answered.
pub fn bring(chosen: &Settings, pins: &mut State, keep: Option<&Path>) -> Option<Settings> {
    let mut now = None;
    for what in std::mem::take(&mut *CAME.lock().unwrap_or_else(PoisonError::into_inner)) {
        let (text, back) = match what {
            Came::Kept(done) => {
                TOLD.set(if done { Told::Kept } else { Told::NotKept });
                continue;
            }
            Came::Reported(done) => {
                TOLD.set(if done { Told::Reported } else { Told::NotReported });
                continue;
            }
            Came::File(None) => {
                TOLD.set(Told::NotRead);
                continue;
            }
            Came::File(Some(text)) => (text, false),
            Came::Back(text) => (text, true),
        };
        let Some((settings, state)) = rules::read(&text, chosen, pins, &home()) else {
            TOLD.set(Told::NotOurs);
            continue;
        };
        BEFORE.set((!back).then(|| rules::out(chosen, pins, &home())));
        *pins = state;
        if let Some(Err(e)) = keep.map(|dir| pins.save(dir)) {
            eprintln!("lumbak: what is pinned wasn't saved: {}", e.kind());
        }
        TOLD.set(if back { Told::Back } else { Told::Brought });
        now = Some(settings);
    }
    now
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All but the dialog and the pages it opens: what this run and the one before wrote is in the file, and nobody's folder.
    #[test]
    fn a_report_is_written() {
        let dir = std::env::temp_dir().join(format!("lumbak-report-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("last.log"), format!("this run, in {}\\a", home())).unwrap();
        std::fs::write(dir.join("before.log"), b"panicked at bar.rs:12 \xC3").unwrap();
        let file = dir.join("report.txt");
        report(HWND::default(), &Settings { corners: 7, ..Settings::default() }, &dir, Some(file.clone()));
        let from = std::time::Instant::now();
        while ASKING.load(Relaxed) || !file.exists() {
            assert!(from.elapsed().as_secs() < 20, "it wasn't written");
            std::thread::sleep(Duration::from_millis(10));
        }
        let said = std::fs::read_to_string(&file).unwrap();
        let there = ["Windows: 10.0.", "Used by lumbak: ", "corners = 7", "this run", "panicked at bar.rs:12"];
        assert!(there.iter().all(|s| said.contains(s)) && (home().is_empty() || !said.to_lowercase().contains(&home().to_lowercase())), "{said}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// All but the dialogs: a file that is written, one that comes, and back. Nothing is asked of Windows.
    #[test]
    fn a_configuration_comes_and_goes_back() {
        let dir = std::env::temp_dir().join(format!("lumbak-carry-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.toml");
        let (mine, mut pins) = (Settings { corners: 3, ..Settings::default() }, State { pins: vec![r"C:\mine.exe".into()], ..State::default() });
        let theirs = Settings { corners: 9, ..Settings::default() };
        store::replace(&file, rules::out(&theirs, &State::default(), &home()).as_bytes()).unwrap();
        let come = |what, chosen: &Settings, pins: &mut State| {
            CAME.lock().unwrap().push(what);
            bring(chosen, pins, Some(&dir))
        };
        let now = come(Came::File(read(&file).ok()), &mine, &mut pins).unwrap();
        assert_eq!((now.corners, pins.pins.len(), State::load(&dir).pins.len(), TOLD.get(), can_go_back()), (9, 0, 0, Told::Brought, true));
        // Another that is no good changes nothing, nor takes the way back away.
        std::fs::write(&file, vec![b'a'; rules::MOST as usize + 9]).unwrap();
        assert!(come(Came::File(read(&file).ok()), &now, &mut pins).is_none() && TOLD.get() == Told::NotOurs && can_go_back());
        assert!(come(Came::File(read(&dir.join("none")).ok()), &now, &mut pins).is_none() && TOLD.get() == Told::NotRead);
        let before = BEFORE.take().unwrap();
        let back = come(Came::Back(before), &now, &mut pins).unwrap();
        assert!(back == mine && pins.pins == [r"C:\mine.exe"] && State::load(&dir).pins == pins.pins && !can_go_back());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
