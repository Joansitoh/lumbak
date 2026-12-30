//! An administrator's windows, on the loop's side: whether the bar can work with them, the switch of the settings that turns it on,
//! and saying so once when something comes to nothing for the lack of it. What does it is `lumbak_platform::admin`.
//!
//! Only for the taskbar in its place, of an account that is an administrator's: for anybody else there is nothing to turn on, and
//! nothing is said. Windows asks for its consent only from a click of the user's.
use super::*;
use lumbak_core::settings::Look;
use lumbak_platform::admin::{self as platform, Consent, News};
use lumbak_platform::dialog::{self, Question};
use std::cell::Cell;

/// How long the pill asks.
const ASKS: Duration = Duration::from_secs(20);

/// How it is, for the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stand {
    /// Not for this account, or this copy.
    Hidden,
    Off,
    On,
    /// Windows is asking the user: it is to be that.
    Asking(bool),
    /// It was turned on, and is from before some of the keys: it hears the rest.
    Old,
    /// It was turned on, and what there is doesn't answer or is of another version.
    Stale,
    /// The user said yes, and it couldn't be.
    Failed,
}

/// What comes to the loop.
#[derive(Clone, Copy, Debug)]
enum Came {
    News(News),
    Set(Consent),
    /// The answer to the dialog.
    Answer(bool),
}

thread_local! {
    /// (Here for the settings' window, which asks as it lays its page out.)
    static STAND: Cell<Stand> = const { Cell::new(Stand::Hidden) };
}
static BROUGHT: Mutex<Vec<Came>> = Mutex::new(Vec::new());

fn bring(came: Came) {
    BROUGHT.lock().unwrap_or_else(PoisonError::into_inner).push(came);
    post(WM_ADMIN);
}

pub fn stand() -> Stand {
    STAND.get()
}

#[cfg(test)]
pub fn stands(stand: Stand) {
    STAND.set(stand);
}

/// What the row of the settings says under its name.
pub fn hint(stand: Stand) -> &'static str {
    match stand {
        Stand::Old => say("It is from an older version. Turn it on again for Alt+Tab and Win+Tab.", "Es de una versión anterior. Vuelve a activarlo para Alt+Tab y Win+Tab."),
        Stand::Stale => say("It no longer answers. Turn it on again.", "Ha dejado de responder. Vuelve a activarlo."),
        Stand::Failed => say("It couldn't be turned on.", "No se ha podido activar."),
        _ => say("The Windows key works over them too. Windows asks you once.", "La tecla Windows también funciona sobre ellas. Windows te pide permiso una vez."),
    }
}

/// The switch was clicked.
pub fn press() {
    match stand() {
        Stand::Hidden | Stand::Asking(_) => {}
        Stand::On => turn(false),
        Stand::Off | Stand::Old | Stand::Stale | Stand::Failed => turn(true),
    }
}

fn turn(on: bool) {
    STAND.set(Stand::Asking(on));
    post(WM_ADMIN); // (for whoever shows it)
    if only_said() {
        eprintln!("would have Windows ask to {} the helper for administrators' windows", if on { "put in place" } else { "take away" });
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(900));
            bring(Came::Set(Consent::Done));
        });
        return;
    }
    // (Windows' question comes over ours, if it is ours that is in front.)
    let front = keys::front().0 as isize;
    let owner = if wins::ours(front) { front } else { 0 };
    std::thread::spawn(move || bring(Came::Set(platform::set(on, owner))));
}

pub struct Admin {
    /// Where that it isn't to be said again is written down.
    keep: Option<PathBuf>,
    /// It was said: once each time the bar runs.
    said: bool,
    /// The last window in front that wasn't Windows' Start, and whether it is an administrator's.
    last: (isize, bool),
}

impl Admin {
    /// `placed`: this copy is the taskbar. `trial`: it is shown as it would be, and does nothing.
    pub fn new(keep: Option<PathBuf>, placed: bool, trial: bool, fake: bool) -> Self {
        if fake || (placed || trial) && platform::offered() {
            STAND.set(Stand::Off);
            if placed {
                platform::begin(|news| bring(Came::News(news)));
            }
        }
        Admin { keep, said: false, last: (0, false) }
    }

    /// Something came. True: the pill may have something else to say.
    pub fn heard(&mut self, chosen: &Settings, pins: &mut State, state: &mut pill::State) -> bool {
        for came in std::mem::take(&mut *BROUGHT.lock().unwrap_or_else(PoisonError::into_inner)) {
            match came {
                Came::News(News::Refused) => self.offer(chosen, pins, state),
                Came::Answer(yes) => self.answer(yes, pins, state),
                Came::News(_) | Came::Set(_) => {
                    let (next, look) = after(stand(), came);
                    STAND.set(next);
                    if look && !only_said() {
                        platform::look();
                    }
                }
            }
        }
        true
    }

    /// The windows are others. With an administrator's in front the Windows key isn't ours to hear: if Windows' own Start comes over
    /// one, that is what happened. True: the pill has something else to say.
    // ponytail: Windows' search comes the same way with Win+S, which was never ours: whoever uses that there is told as well, once.
    pub fn saw(&mut self, chosen: &Settings, pins: &State, state: &mut pill::State) -> bool {
        if self.said || pins.admin_told || !matches!(stand(), Stand::Off | Stand::Stale) || only_said() || !wants(chosen).start {
            return false;
        }
        let front = keys::front().0 as isize;
        if front == self.last.0 || front == 0 {
            return false;
        }
        if !wins::start_in_front() {
            self.last = (front, !wins::ours(front) && lumbak_platform::resume::raised(front));
            return false;
        }
        if self.last.1 {
            self.offer(chosen, pins, state);
        }
        self.last.1
    }

    /// Says once that it can be turned on: on the pill, or in a dialog of Windows' where there is none with room for words.
    fn offer(&mut self, chosen: &Settings, pins: &State, state: &mut pill::State) {
        if self.said || pins.admin_told || !matches!(stand(), Stand::Off | Stand::Stale) {
            return;
        }
        self.said = true;
        if !in_dialog(chosen) {
            state.admin = Some(Instant::now() + ASKS);
        } else if only_said() {
            eprintln!("would ask in a dialog: {}", question());
        } else {
            std::thread::spawn(|| {
                let text = say(
                    "The bar can't minimize, open or close them, and the Windows key opens Windows' Start over them. If you turn it on, Windows asks you once.",
                    "La barra no puede minimizarlas, abrirlas ni cerrarlas, y la tecla Windows abre sobre ellas el Inicio de Windows. Si lo activas, Windows te pide permiso una vez.",
                );
                let asked = Question { title: "lumbak", main: question(), text, yes: Some((yes(), true)), no: no(), check: None };
                match dialog::ask(&asked) {
                    Ok(answer) => bring(Came::Answer(answer.is_some())),
                    Err(e) => eprintln!("lumbak: there is no asking: {e}"),
                }
            });
        }
    }

    pub fn answer(&mut self, yes: bool, pins: &mut State, state: &mut pill::State) {
        state.admin = None;
        if yes {
            if matches!(stand(), Stand::Off | Stand::Old | Stand::Stale | Stand::Failed) {
                turn(true);
            }
        } else if !std::mem::replace(&mut pins.admin_told, true) {
            keep_seen(pins, self.keep.as_deref());
        }
    }

    /// A step of the trial.
    pub fn play(&mut self, step: usize, bar: &mut Bar, pins: &mut State, state: &mut pill::State) -> Result<()> {
        match step {
            ASK => {
                (self.said, pins.admin_told) = (false, false);
                STAND.set(Stand::Off);
                bring(Came::News(News::Refused));
            }
            OVER => bar.point(bar.resume_middle())?,
            OUT => bar.point(None)?,
            YES | NO => self.answer(step == YES, pins, state),
            STALE => bring(Came::News(News::Stale)),
            _ => {
                STAND.set(Stand::Asking(true));
                bring(Came::Set(if step == FAIL { Consent::Failed } else { Consent::No }));
            }
        }
        Ok(())
    }
}

/// The pill isn't there, or stands and has no room for the question.
pub fn in_dialog(chosen: &Settings) -> bool {
    match chosen.look {
        Look::Islands | Look::Base => chosen.edge().stands(),
        // (That one has it in the menu bar, whatever the edge the Dock is at.)
        Look::Macos => false,
        _ => true,
    }
}

/// What it says.
pub fn question() -> &'static str {
    say("lumbak can't control administrator windows", "lumbak no puede controlar ventanas de administrador")
}

pub fn yes() -> &'static str {
    say("Allow it", "Permitirlo")
}

pub fn no() -> &'static str {
    say("Don't ask again", "No volver a preguntar")
}

/// How it is after that, and whether the helper is to be looked for again.
fn after(now: Stand, came: Came) -> (Stand, bool) {
    match (now, came) {
        // (While Windows asks, only the answer counts.)
        (Stand::Asking(_), Came::News(_)) => (now, false),
        (Stand::Asking(on), Came::Set(Consent::Done)) => (if on { Stand::On } else { Stand::Off }, true),
        // The switch goes back to where it was.
        (Stand::Asking(on), Came::Set(Consent::No)) => (if on { Stand::Off } else { Stand::On }, true),
        (Stand::Asking(on), Came::Set(Consent::Failed)) => (if on { Stand::Failed } else { Stand::On }, true),
        (Stand::Failed, Came::News(News::Off)) => (now, false),
        (_, Came::News(News::On)) => (Stand::On, false),
        (_, Came::News(News::Old)) => (Stand::Old, false),
        (_, Came::News(News::Stale)) => (Stand::Stale, false),
        (_, Came::News(News::Off)) => (Stand::Off, false),
        _ => (now, false),
    }
}

// ---- `--fake-admin`

const ASK: usize = 0;
const OVER: usize = 1;
const OUT: usize = 2;
const YES: usize = 3;
const NO: usize = 4;
const STALE: usize = 5;
const REFUSE: usize = 6;
const FAIL: usize = 7;

/// The play, on a thread of its own: the pill says it, Yes, and the switch of the settings goes on; then the rest of what it can say,
/// and the pill once more, No. Windows is asked nothing. Each step is told on stderr, and it ends by itself.
pub fn pretend() {
    let does = |step: usize| unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_PLAY_ADMIN, WPARAM(step), LPARAM(0)) };
    std::thread::spawn(move || {
        let from = Instant::now();
        for (step, what, wait) in [
            (ASK, "something came to nothing: it is said", 1800),
            (OVER, "the pointer is on Yes", 700),
            (YES, "yes: Windows would ask, and the switch is on", 200),
            (OUT, "the pointer goes", 2000),
            (STALE, "the helper no longer answers", 1600),
            (REFUSE, "turned on, and the user tells Windows no: the switch goes back", 1600),
            (FAIL, "turned on, and it couldn't be", 1600),
            (ASK, "said once more", 1600),
            (NO, "not again", 900),
        ] {
            eprintln!("admin at {:.1} s: {what}", from.elapsed().as_secs_f32());
            does(step);
            std::thread::sleep(Duration::from_millis(wait));
        }
        unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_follows_what_comes_of_it() {
        use Stand::*;
        let set = |now, how| after(now, Came::Set(how)).0;
        assert_eq!((set(Asking(true), Consent::Done), set(Asking(false), Consent::Done)), (On, Off));
        assert_eq!((set(Asking(true), Consent::No), set(Asking(false), Consent::No)), (Off, On), "told no, it goes back");
        assert_eq!((set(Asking(true), Consent::Failed), set(Asking(false), Consent::Failed)), (Failed, On));
        let news = |now, news| after(now, Came::News(news)).0;
        assert_eq!((news(Asking(true), News::Off), news(Asking(false), News::On)), (Asking(true), Asking(false)), "what comes meanwhile doesn't move it");
        assert_eq!((news(Failed, News::Off), news(Failed, News::On), news(On, News::Stale), news(On, News::Old), news(Off, News::On)), (Failed, On, Stale, Old, On));
    }

    /// Once each time, and never again if the user says so. (In a test nothing is asked of Windows.)
    #[test]
    fn it_is_said_once_and_no_more_if_told_so() {
        let (chosen, mut pins, mut state) = (Settings::default(), State::default(), pill::State::default());
        let new = || Admin { keep: None, said: false, last: (0, false) };
        let mut admin = new();
        admin.offer(&chosen, &pins, &mut state);
        assert!(state.admin.is_none(), "not to who has nothing to turn on");
        STAND.set(Stand::Off);
        admin.offer(&chosen, &pins, &mut state);
        assert!(state.admin.take().is_some());
        admin.offer(&chosen, &pins, &mut state);
        assert!(state.admin.is_none());
        let mut admin = new();
        admin.offer(&chosen, &pins, &mut state);
        admin.answer(false, &mut pins, &mut state);
        assert!(pins.admin_told && state.admin.is_none() && stand() == Stand::Off);
        let mut admin = new();
        admin.offer(&chosen, &pins, &mut state);
        assert!(state.admin.is_none());
        // Where there is no pill with room for it, it isn't left waiting on one.
        let flat = Settings { look: Look::Windows10, ..Settings::default() };
        new().offer(&flat, &State::default(), &mut state);
        assert!(state.admin.is_none() && in_dialog(&flat) && in_dialog(&Settings { position: lumbak_core::edge::Edge::Left, ..Settings::default() }));
        // And yes turns it on.
        new().answer(true, &mut pins, &mut state);
        assert_eq!(stand(), Stand::Asking(true));
        STAND.set(Stand::Hidden);
    }
}
