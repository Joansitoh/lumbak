//! The apps pinned to Windows' own taskbar, brought to lumbak's: by themselves to who is new here, and by a button of the settings to
//! anybody else. Only added: nothing pinned here is taken away or moved, and nothing of Windows' is written.
use super::*;
use lumbak_platform::start_pins;
use std::cell::Cell;
use std::path::Path;

/// How it went the last time it was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told {
    Nothing,
    /// So many that weren't here.
    Brought(usize),
    NotRead,
}

thread_local! {
    // (Here for the settings' window, which asks as it lays its page out.)
    static TOLD: Cell<Told> = const { Cell::new(Told::Nothing) };
}
/// Each app by its key, and the program it starts. None: Windows didn't say.
type Pins = Option<Vec<(String, String)>>;
static CAME: Mutex<Option<Pins>> = Mutex::new(None);
static ASKING: AtomicBool = AtomicBool::new(false);

/// The settings' window opens: what it said the last time is old.
pub fn fresh() {
    TOLD.set(Told::Nothing);
}

pub fn hint() -> String {
    match TOLD.get() {
        Told::Nothing => say("Adds the ones you don't have here yet, in the same order.", "Añade las que aún no tienes aquí, en el mismo orden.").into(),
        Told::Brought(0) => say("You already have them all.", "Ya las tienes todas.").into(),
        Told::Brought(1) => say("1 app added.", "1 app añadida.").into(),
        Told::Brought(n) => say(format!("{n} apps added."), format!("{n} apps añadidas.")),
        Told::NotRead => say("Windows didn't say which ones they are.", "Windows no ha dicho cuáles son.").into(),
    }
}

#[cfg(test)]
pub fn tells(told: Told) {
    TOLD.set(told);
}

/// They come with a `WM_BAR_PINS`: Windows is asked off the loop. A trial has `made_up` ones, and asks nobody.
pub fn ask(made_up: bool) {
    if ASKING.swap(true, Relaxed) {
        return;
    }
    std::thread::spawn(move || {
        let pins = if made_up { Some([r"C:\Windows\System32\notepad.exe", r"C:\Windows\System32\charmap.exe"].map(|app| (app.to_string(), app.to_string())).to_vec()) } else { start_pins::of_taskbar() };
        *CAME.lock().unwrap_or_else(PoisonError::into_inner) = Some(pins);
        ASKING.store(false, Relaxed);
        post(WM_BAR_PINS);
    });
}

/// They came: `pins` has those it hadn't, written down in `keep` (none: nowhere). Whether there is any.
pub fn come(pins: &mut State, keep: Option<&Path>) -> bool {
    let Some(came) = CAME.lock().unwrap_or_else(PoisonError::into_inner).take() else { return false };
    let told = came.map_or(Told::NotRead, |theirs| Told::Brought(state::bring(pins, &theirs)));
    TOLD.set(told);
    let any = matches!(told, Told::Brought(1..));
    if any && let Some(Err(e)) = keep.map(|dir| std::fs::create_dir_all(dir).and_then(|_| pins.save(dir))) {
        eprintln!("lumbak: what is pinned wasn't saved: {}", e.kind());
    }
    any
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Those that weren't there, once, and written down; and it is said how many.
    #[test]
    fn they_come_once() {
        let dir = std::env::temp_dir().join(format!("lumbak-bar-pins-{}", std::process::id()));
        let mut pins = State { pins: vec![r"C:\mine.exe".into()], ..State::default() };
        let mut comes = |what: Pins| {
            *CAME.lock().unwrap() = Some(what);
            (come(&mut pins, Some(&dir)), TOLD.get(), pins.pins.len())
        };
        let theirs = || Some([r"C:\a.exe", r"c:\MINE.exe", r"C:\b.exe"].map(|app| (app.to_string(), app.to_string())).to_vec());
        assert_eq!(comes(theirs()), (true, Told::Brought(2), 3));
        assert_eq!(comes(theirs()), (false, Told::Brought(0), 3));
        assert_eq!(comes(None), (false, Told::NotRead, 3));
        assert!(!come(&mut pins, None), "nothing came");
        assert_eq!(State::load(&dir).pins, [r"C:\mine.exe", r"C:\a.exe", r"C:\b.exe"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
