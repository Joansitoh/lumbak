//! An option just chosen is on trial: the settings there were are kept beside the new ones for a while, and if lumbak falls meanwhile
//! the one that starts after it puts them back, and says so. On a PC where some option can't be, choosing it costs a blink and not
//! the taskbar.
//!
//! One that keeps falling with nothing just chosen starts with the options of the first day, or nearly: the user's stay on the disk.
use crate::say;
use lumbak_core::settings::Settings;
use lumbak_platform::dialog::{self, Question};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// An option that has run this long is good.
const GOOD: Duration = Duration::from_secs(30);
/// After so many falls in a row the user's options are left aside; after so many more, the bar's look too.
const PLAIN: u32 = 3;
const PLAINER: u32 = 5;

/// What was done about a fall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undone {
    /// What was chosen last is as it was.
    Last,
    /// Nothing of the user's but the bar's look and place is in use.
    All,
}

fn before(data: &Path) -> PathBuf {
    data.join("before")
}

/// The settings to start with after so many falls in a row, and what was done to them.
pub fn begin(data: &Path, falls: u32) -> (Settings, Option<Undone>) {
    let before = before(data);
    let there = falls > 0 && Settings::are_there(&before);
    let was = there.then(|| Settings::load(&before));
    _ = std::fs::remove_dir_all(&before);
    if let Some(was) = was {
        if let Err(e) = was.save(data) {
            eprintln!("lumbak: the settings there were couldn't be put back: {e}");
        }
        return (was, Some(Undone::Last));
    }
    let chosen = Settings::load(data);
    if falls < PLAIN { (chosen, None) } else { (plain(chosen, falls), Some(Undone::All)) }
}

fn plain(was: Settings, falls: u32) -> Settings {
    let Settings { language, screens, start_with_windows, update_channel, .. } = was;
    let new = Settings { language, screens, start_with_windows, update_channel, ..Settings::default() };
    if falls < PLAINER { Settings { look: was.look, position: was.position, hide_automatically: was.hide_automatically, hide_only_covered: was.hide_only_covered, ..new } } else { new }
}

/// Said in a dialog of Windows': the bar may not be there to say it.
pub fn tell(undone: Undone, trial: bool) {
    let (main, text) = match undone {
        Undone::Last => (
            say("The last option you changed made lumbak fail, so it has been undone", "La última opción que cambiaste hacía fallar lumbak y se ha deshecho"),
            say("Everything else is as you had it.", "Todo lo demás está como lo tenías."),
        ),
        Undone::All => (
            say("lumbak kept failing and has started with its basic options", "lumbak fallaba una y otra vez y ha arrancado con las opciones básicas"),
            say("Yours are still saved: they come back the next time it starts, unless you change something in Settings.", "Las tuyas siguen guardadas: vuelven la próxima vez que arranque, salvo que cambies algo en Ajustes."),
        ),
    };
    if trial {
        return eprintln!("would say: {main}. {text}");
    }
    lumbak_core::aside::spawn(move || {
        if let Err(e) = dialog::ask(&Question { title: "lumbak", main, text, yes: None, no: say("OK", "Aceptar"), check: None }) {
            eprintln!("lumbak: there is no saying what was undone: {e}");
        }
    });
}

pub struct Proof {
    /// Where the settings are. None: a trial, with no folder of its own.
    data: Option<PathBuf>,
    /// When the last option was chosen, while they are on trial.
    since: Option<Instant>,
}

impl Proof {
    pub fn new(data: Option<&Path>) -> Self {
        Proof { data: data.map(Into::into), since: None }
    }

    /// Something else was chosen, in place of what there `was`. (The oldest is what is known to run.)
    pub fn of(&mut self, was: &Settings) {
        let Some(data) = &self.data else { return };
        if self.since.is_none() {
            let before = before(data);
            if let Err(e) = std::fs::create_dir_all(&before).and_then(|_| was.save(&before)) {
                return eprintln!("lumbak: the settings there were couldn't be kept: {e}");
            }
        }
        self.since = Some(Instant::now());
    }

    pub fn on(&self) -> bool {
        self.since.is_some()
    }

    /// Each time the clock changes.
    pub fn tick(&mut self) {
        if self.since.is_some_and(|since| since.elapsed() > GOOD) {
            self.over();
        }
    }

    /// They are good: they have run a while, or lumbak ends as it should.
    pub fn over(&mut self) {
        if let (Some(data), Some(_)) = (&self.data, self.since.take()) {
            lumbak_core::store::settle(); // (they may not be written yet)
            _ = std::fs::remove_dir_all(before(data));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_core::settings::Look;

    #[test]
    fn what_makes_it_fall_is_undone_and_nothing_else_is() {
        let data = std::env::temp_dir().join(format!("lumbak2-proof-{}", std::process::id()));
        std::fs::create_dir_all(&data).unwrap();
        let first = Settings { look: Look::Base, clock_seconds: true, ..Settings::default() };
        let joined = Settings { clock_in_status: true, ..first.clone() };
        // Chosen, and it falls: the next one is without it, and so are those that come after.
        let mut proof = Proof::new(Some(&data));
        proof.of(&first);
        proof.of(&joined);
        joined.save(&data).unwrap();
        assert!(proof.on());
        assert_eq!(begin(&data, 1), (first.clone(), Some(Undone::Last)));
        assert_eq!(begin(&data, 0), (first.clone(), None));
        // It ran for a while, or it ended as it should: a later fall is no fault of it.
        for falls in [0, 1] {
            proof.of(&first);
            proof.over();
            joined.save(&data).unwrap();
            assert_eq!(begin(&data, falls), (joined.clone(), None));
        }
        // Not after a fall (the PC was turned off): it stays.
        proof.of(&first);
        assert_eq!(begin(&data, 0), (joined.clone(), None));
        assert_eq!(begin(&data, 1), (joined.clone(), None));
        // It goes on falling: without the user's options, which are not lost.
        let (used, undone) = begin(&data, PLAIN);
        assert_eq!((used.look, used.clock_in_status, used.clock_seconds, undone), (Look::Base, false, Settings::default().clock_seconds, Some(Undone::All)));
        assert_eq!(begin(&data, PLAINER).0.look, Settings::default().look);
        assert_eq!(begin(&data, 0).0, joined);
        _ = std::fs::remove_dir_all(&data);
    }
}
