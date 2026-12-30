//! The program installs and removes itself: what the user is asked and told. What is done, and in which order, is
//! `lumbak_core::install`; who does it, `lumbak_platform::install`; what it is all about, `docs/INSTALL.md`.
//!
//! It runs before anything of the bar, and only for `--install`, `--uninstall`, or the file opened with nothing said
//! from outside its place; or for what the old lumbak starts its updates with. Any other start goes by it with a look at its flags.
use crate::program::update::VERSION;
use crate::{lang, say};
use lumbak_core::install::{self as plan, Asked, Offer, Old, Roots, Step, What};
use lumbak_core::names::{EXE, NAME};
use lumbak_core::settings::Settings;
use lumbak_core::update::Version;
use lumbak_platform::admin;
use lumbak_platform::dialog::{self, Question};
use lumbak_platform::install::{self as platform, Done, Trouble};
use lumbak_platform::{old, update};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};

/// If this process was started for any of it, do it, and the exit code to leave with.
pub fn main() -> Option<i32> {
    let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    if let Some(pid) = platform::rest_args(&args) {
        return Some(!platform::roots().is_ok_and(|roots| platform::rest(pid, &roots)) as i32);
    }
    let asked = plan::asked(&args);
    if asked == Asked::Run {
        return None;
    }
    let roots = match platform::roots() {
        Ok(roots) => roots,
        // (With nowhere to be installed, a bare start is what it always was.)
        Err(_) if asked == Asked::Bare => return None,
        Err(e) => {
            eprintln!("{EXE}: {e}");
            return Some(1);
        }
    };
    let (what, quiet, trial) = match asked {
        Asked::Run => return None,
        Asked::Bare if platform::in_place(&roots) => return None,
        Asked::Bare => (What::Install, false, false),
        Asked::Do { what, quiet, trial } => (what, quiet, trial),
        Asked::Wrong => {
            eprintln!("{EXE}: --install or --uninstall, with --quiet, --trial or nothing else");
            return Some(2);
        }
    };
    if trial {
        rehearse(what, quiet, &roots);
        return Some(0);
    }
    unsafe { _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let chosen = Settings::load(&roots.data);
    lang::choose(chosen.language);
    let done = match what {
        What::Install => install(&roots, quiet, chosen.start_with_windows),
        What::Remove => remove(&roots, quiet),
    };
    Some(!done as i32)
}

/// `--trial`: each thing it would do. Nothing is asked, written, ended nor started.
fn rehearse(what: What, quiet: bool, roots: &Roots) {
    let list = |steps: &[Step]| {
        for step in steps {
            let none = matches!(step, Step::Delete(at) if !at.exists());
            eprintln!("trial: would {step}{}", if none { " (it isn't there)" } else { "" });
        }
    };
    match what {
        What::Install => {
            let (mine, there) = (version(), platform::there(roots));
            let there = there.map_or("nothing".into(), |v| v.map_or("one that says no version".into(), |v| v.to_string()));
            eprintln!("trial: this is {mine}; in its place there is {there}");
            let found = platform::found(roots);
            if found.old != Old::None {
                eprintln!("trial: the old lumbak is installed");
            }
            // (Without `--quiet` a box asks for it: as it begins on a PC with no settings.)
            list(&plan::install(roots, &found, mine, with_windows(roots, &found.old).or((!quiet).then_some(true))));
        }
        What::Remove => {
            let found = platform::found(roots);
            let keeps = plan::remove(roots, &found, None);
            list(&keeps);
            if !quiet {
                eprintln!("trial: and with the settings, if their box is ticked:");
                let all = plan::remove(roots, &found, Some(&platform::names_in(&roots.data)));
                list(&all.into_iter().filter(|step| !keeps.contains(step)).collect::<Vec<_>>());
            }
            if admin::there() {
                eprintln!("trial: and {}", if quiet { "would say that the helper for administrators' windows stays" } else { "would have Windows ask to take away the helper for administrators' windows" });
            }
        }
    }
}

/// Who had the old one not starting with Windows doesn't get this one starting. None: as the option says.
fn with_windows(roots: &Roots, was: &Old) -> Option<bool> {
    (*was != Old::None && !old::starts(roots)).then_some(false)
}

fn version() -> Version {
    Version::parse(VERSION).unwrap_or(Version::LEAST)
}

/// Whether it is installed. One the user thought better of is nothing gone wrong.
fn install(roots: &Roots, quiet: bool, starts: bool) -> bool {
    if platform::in_place(roots) {
        return tell(quiet, say("lumbak is already installed", "lumbak ya está instalado"), "");
    }
    let found = platform::found(roots);
    let goes = matches!(found.old, Old::Goes { .. });
    let why = if goes && platform::called_as_the_old_one() {
        Some(say("The old lumbak has to go first, and it would close this one, which is called the same. Rename this file and open it again.", "Antes tiene que irse el lumbak de antes, y cerraría este, que se llama igual. Cambia el nombre de este archivo y ábrelo otra vez."))
    } else if !goes && old::runs(roots) {
        Some(say("The old lumbak is running. Quit it and try again.", "El lumbak de antes está en marcha. Ciérralo y vuelve a intentarlo."))
    } else {
        stopped(roots)
    };
    if let Some(why) = why {
        return tell(quiet, say("lumbak was not installed", "lumbak no se ha instalado"), why);
    }
    let mine = version();
    let mut chosen = with_windows(roots, &found.old);
    if !quiet {
        let (main, text, yes) = if found.old == Old::None { offered(mine, plan::offer(mine, platform::there(roots))) } else { instead(mine) };
        let check = (say("Start with Windows", "Iniciar con Windows"), chosen.unwrap_or(starts));
        let question = Question { title: NAME, main, text: &text, yes: Some((yes, true)), no: say("Close", "Cerrar"), check: Some(check) };
        match dialog::ask(&question) {
            Ok(Some(on)) => chosen = Some(on),
            Ok(None) => return true,
            Err(e) => {
                eprintln!("{EXE}: there is no asking: {e}");
                return false;
            }
        }
    }
    let steps = plan::install(roots, &found, mine, chosen);
    match platform::carry_out(&steps, roots, &update::run) {
        Ok(mut done) => {
            if done.old_stays {
                done.left.push(say("The old lumbak's files are still there: its uninstaller wasn't found.", "Los archivos del lumbak de antes siguen ahí: no se ha encontrado su desinstalador.").into());
            }
            finished(quiet, &done, say("lumbak is installed, but not all of it", "lumbak está instalado, pero no del todo"))
        }
        Err(Trouble::Start(false)) if goes => tell(
            quiet,
            say("lumbak was not installed", "lumbak no se ha instalado"),
            say("It did not run on this PC. The old one is already gone, and Windows' taskbar is back.", "No ha funcionado en este PC. El de antes ya no está, y ha vuelto la barra de tareas de Windows."),
        ),
        Err(trouble) => tell(quiet, say("lumbak was not installed", "lumbak no se ha instalado"), &words(&trouble)),
    }
}

/// What it says where the old lumbak is.
fn instead(mine: Version) -> (&'static str, String, &'static str) {
    (
        say("Update lumbak?", "¿Actualizar lumbak?"),
        say(
            format!("The old lumbak is uninstalled, and this one, {mine}, takes its place. What to do with its settings is asked afterwards."),
            format!("Se desinstala el lumbak de antes y este, el {mine}, ocupa su lugar. Qué hacer con sus ajustes se pregunta después."),
        ),
        say("Update", "Actualizar"),
    )
}

/// What the dialog says of this file: the question, more about it, and the button.
fn offered(mine: Version, offer: Offer) -> (&'static str, String, &'static str) {
    let install = say("Install", "Instalar");
    let update = (say("Update lumbak?", "¿Actualizar lumbak?"), say("Update", "Actualizar"));
    let (main, text, yes) = match offer {
        Offer::New => (
            say("Install lumbak?", "¿Instalar lumbak?"),
            say("It takes the place of Windows' taskbar. To remove it: Windows' settings, Installed apps.", "Ocupa el lugar de la barra de tareas de Windows. Para quitarlo: Configuración de Windows, Aplicaciones instaladas.").to_string(),
            install,
        ),
        Offer::Update(Some(there)) => (update.0, say(format!("Version {there} is installed. This one is {mine}."), format!("Está instalada la versión {there}. Esta es la {mine}.")), update.1),
        Offer::Update(None) => (update.0, say(format!("Another version is installed. This one is {mine}."), format!("Hay otra versión instalada. Esta es la {mine}.")), update.1),
        Offer::Back(there) => (
            say("Go back to an older version?", "¿Volver a una versión anterior?"),
            say(format!("Version {there} is installed. This one is {mine}, which is older."), format!("Está instalada la versión {there}. Esta es la {mine}, que es anterior.")),
            say("Go back", "Volver"),
        ),
        Offer::Same => (say("Install lumbak again?", "¿Instalar lumbak otra vez?"), say(format!("Version {mine} is already installed."), format!("La versión {mine} ya está instalada.")), install),
    };
    (main, text, yes)
}

fn remove(roots: &Roots, quiet: bool) -> bool {
    let failed = say("lumbak was not removed", "lumbak no se ha quitado");
    if let Some(why) = stopped(roots) {
        return tell(quiet, failed, why);
    }
    let mut settings = false;
    if !quiet {
        let question = Question {
            title: NAME,
            main: say("Remove lumbak?", "¿Quitar lumbak?"),
            text: say("Windows' taskbar comes back.", "Vuelve la barra de tareas de Windows."),
            // (Enter doesn't remove it.)
            yes: Some((say("Remove", "Quitar"), false)),
            no: say("Cancel", "Cancelar"),
            check: Some((say("Delete its settings too", "Borrar también sus ajustes"), false)),
        };
        match dialog::ask(&question) {
            Ok(Some(ticked)) => settings = ticked,
            Ok(None) => return true,
            Err(e) => {
                eprintln!("{EXE}: there is no asking: {e}");
                return false;
            }
        }
    }
    let names = settings.then(|| platform::names_in(&roots.data));
    let mut done = match platform::carry_out(&plan::remove(roots, &platform::found(roots), names.as_deref()), roots, &update::run) {
        Ok(done) => done,
        Err(trouble) => return tell(quiet, failed, &words(&trouble)),
    };
    // (The bar has ended, and the helper with it. Windows asks the user, who may say no.)
    if admin::there() && (quiet || admin::set(false, 0) != admin::Consent::Done) {
        let at = admin::place().and_then(|exe| exe.parent().map(|folder| folder.display().to_string())).unwrap_or_default();
        done.left.push(say(
            format!("The part that works with administrator windows. To remove it, delete this folder: {at}"),
            format!("La parte que controla las ventanas de administrador. Para quitarla, borra esta carpeta: {at}"),
        ));
    }
    let mut good = finished(quiet, &done, say("lumbak is removed, but not all of it", "lumbak se ha quitado, pero no del todo"));
    // The very last thing: who deletes this file waits for this process to end.
    if done.me && let Err(e) = platform::go_after_me() {
        good = tell(quiet, say("lumbak is removed, but not all of it", "lumbak se ha quitado, pero no del todo"), &format!("{}: {e}", roots.exe().display()));
    }
    good
}

/// Why it can't even be asked.
fn stopped(roots: &Roots) -> Option<&'static str> {
    if platform::elevated() {
        return Some(say("It is only for you: open it again without “Run as administrator”.", "Es solo para ti: ábrelo otra vez sin «Ejecutar como administrador»."));
    }
    platform::another_runs(roots).then(|| say("Another copy of lumbak is running. Quit it and try again.", "Hay otra copia de lumbak en marcha. Ciérrala y vuelve a intentarlo."))
}

fn words(trouble: &Trouble) -> String {
    match trouble {
        Trouble::Linked(at) => {
            let at = at.display();
            say(format!("This folder is a link to another place: {at}"), format!("Esta carpeta es un enlace a otro sitio: {at}"))
        }
        Trouble::Write(at, e) => {
            let at = at.display();
            say(format!("It can't be written: {at}. {e}"), format!("No se puede escribir: {at}. {e}"))
        }
        Trouble::Running => say("The lumbak that is running did not end. Try again in a moment.", "El lumbak que está en marcha no se ha cerrado. Vuelve a intentarlo en un momento.").into(),
        Trouble::Taskbar => say("Windows' taskbar did not come back. Try again in a moment.", "La barra de tareas de Windows no ha vuelto. Vuelve a intentarlo en un momento.").into(),
        Trouble::Old => say("The old lumbak did not go. Try again in a moment.", "El lumbak de antes no se ha ido. Vuelve a intentarlo en un momento.").into(),
        Trouble::Start(false) => say("It did not run on this PC.", "No ha funcionado en este PC.").into(),
        Trouble::Start(true) => say("It did not run on this PC. The version there was is back.", "No ha funcionado en este PC. Ha vuelto la versión que había.").into(),
    }
}

/// Whether all of it was done; what wasn't is told.
fn finished(quiet: bool, done: &Done, main: &str) -> bool {
    done.left.is_empty() || tell(quiet, main, &done.left.join("\n"))
}

/// Say what went wrong. False, for whoever has nothing to add.
fn tell(quiet: bool, main: &str, text: &str) -> bool {
    eprintln!("{EXE}: {main}. {text}");
    if !quiet {
        _ = dialog::ask(&Question { title: NAME, main, text, yes: None, no: say("Close", "Cerrar"), check: None });
    }
    false
}
