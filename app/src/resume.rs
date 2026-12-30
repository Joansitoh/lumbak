//! The apps of the last Windows session, on the loop's side: they are remembered while this one lasts and written down as it
//! ends; and at the first start in another, the pill asks whether to open them, and they open one after another. What is
//! decided is `lumbak_core::resume`'s, what Windows is asked `lumbak_platform::resume`'s, and how it looks `bar/resume.rs`'.
//!
//! At rest it has no timer nor thread of its own: it hears of the windows when the bar does, and waits with the pill's timer.
use super::*;
use lumbak_core::resume::{self as rules, App, Back, Do, Memory, Place};
use lumbak_platform::resume as pc;

/// What is remembered of this session, and where it goes at its end.
struct Kept {
    dir: PathBuf,
    session: i64,
    memory: Memory,
    /// The apps that can be opened again, each with its windows.
    open: Vec<(String, Vec<isize>)>,
    /// Of each window, whether its program runs as administrator: it is asked once.
    raised: HashMap<isize, bool>,
}

thread_local! {
    /// (Here for the bars' windows, which hear of the end with no loop to go back to.)
    static KEPT: RefCell<Option<Kept>> = const { RefCell::new(None) };
}

/// What the last session left, read by a worker.
static FOUND: Mutex<Vec<App>> = Mutex::new(Vec::new());

impl Kept {
    fn renew(&mut self, ending: bool) {
        // (Only its places are read each time: a window that moves tells nobody here.)
        let app = |(id, windows): &(String, Vec<isize>)| {
            let places: Vec<Place> = windows.iter().filter_map(|window| pc::place(*window)).collect();
            (!places.is_empty()).then(|| App { id: id.clone(), places })
        };
        let open = self.open.iter().filter_map(app).collect();
        self.memory.saw(open, ending || pc::ending(), Instant::now());
    }
}

/// These are the apps there are now.
pub fn saw(all: &[wins::Button]) {
    KEPT.with_borrow_mut(|kept| {
        let Some(kept) = kept else { return };
        kept.raised.retain(|window, _| all.iter().any(|b| b.recent == *window));
        kept.open.clear();
        for b in all.iter().filter(|b| !b.windows.is_empty() && rules::starts(&b.app) && !wins::ours(b.recent)) {
            if !*kept.raised.entry(b.recent).or_insert_with(|| pc::raised(b.recent)) {
                kept.open.push((b.app.clone(), b.windows.iter().map(|w| w.hwnd).collect()));
            }
        }
        kept.renew(false);
    });
}

/// The session may be about to end; or it does (`now`), and this is the last that is heard. `why` is what Windows says with it:
/// an installer that has this program closed says it too, and that is no end of anything.
pub fn ending(why: LPARAM, now: bool) {
    const CLOSEAPP: isize = 1;
    if why.0 & CLOSEAPP != 0 {
        return;
    }
    KEPT.with(|kept| {
        let Ok(mut kept) = kept.try_borrow_mut() else { return };
        if let Some(kept) = &mut *kept {
            kept.renew(true);
        }
        // (Every bar's window hears it: the first writes.)
        if let Some(kept) = kept.take_if(|_| now) {
            _ = rules::save(&kept.dir, kept.session, &kept.memory.last(Instant::now()));
        }
    });
}

/// The question on the pill, and what follows.
pub struct Again {
    /// Where it is kept. None: a trial, with no folder of its own.
    dir: Option<PathBuf>,
    back: Option<Back>,
    /// When it is to look again by itself.
    wakes: Option<Instant>,
    fake: bool,
}

impl Again {
    pub fn new(dir: Option<&std::path::Path>, fake: bool) -> Self {
        Again { dir: dir.map(Into::into), back: None, wakes: None, fake }
    }

    /// The option is that now. Off, what is kept goes. (And so in a flat look, which has no pill to ask on.)
    pub fn want(&mut self, chosen: &Settings, state: &mut pill::State) {
        let Some(dir) = &self.dir else { return };
        let on = chosen.resume_apps && !is_flat(chosen);
        if on && KEPT.with_borrow(Option::is_none) {
            // (With no way to tell this session from the next, there is nothing to keep it for.)
            let kept = pc::session().map(|session| Kept { dir: dir.clone(), session, memory: Memory::default(), open: Vec::new(), raised: HashMap::new() });
            KEPT.set(kept);
        } else if !on {
            KEPT.set(None);
            (self.back, state.resume) = (None, None);
            if let Err(e) = rules::forget(dir) {
                eprintln!("lumbak: what was kept of the open apps wasn't deleted: {e}");
            }
        }
    }

    /// Looks for what the last session left, off the loop: the disk and the shell are asked about each app.
    pub fn begin(&self) {
        let Some(dir) = self.dir.clone().filter(|dir| KEPT.with_borrow(Option::is_some) && dir.join(rules::FILE).exists()) else { return };
        std::thread::spawn(move || {
            let mut found = rules::take(&dir, pc::session());
            // (All at once: the shell takes its time for each as Windows has just started. And their names are known by the time they are said.)
            let there: Vec<bool> = std::thread::scope(|all| {
                let asked: Vec<_> = found.iter().map(|app| all.spawn(|| pc::exists(&app.id) && !wins::name(&app.id, None).is_empty())).collect();
                asked.into_iter().map(|one| one.join().unwrap_or(false)).collect()
            });
            let mut there = there.into_iter();
            found.retain(|_| there.next() == Some(true));
            if !found.is_empty() {
                *FOUND.lock().unwrap_or_else(PoisonError::into_inner) = found;
                post(WM_RESUME);
            }
        });
    }

    /// It has been read: the pill asks, if there is still something to open. Or it is time to look again.
    pub fn came(&mut self, state: &mut pill::State, apps: &mut Apps) {
        let found = std::mem::take(&mut *FOUND.lock().unwrap_or_else(PoisonError::into_inner));
        if !found.is_empty() {
            // (In a trial nothing opens, so nothing is waited for.)
            let wait = if only_said() { Duration::from_millis(1300) } else { rules::WAIT };
            self.back = Some(Back::new(found, wait, Instant::now()));
        }
        self.look(state, apps);
    }

    /// The windows are others, or the time is over. True: the pill has something else to say.
    pub fn look(&mut self, state: &mut pill::State, apps: &mut Apps) -> bool {
        let Some(back) = &mut self.back else { return false };
        let does = back.look(windows_of(apps, self.fake), Instant::now());
        self.go(does, state, apps)
    }

    pub fn answer(&mut self, yes: bool, state: &mut pill::State, apps: &mut Apps) {
        let Some(back) = &mut self.back else { return };
        let does = if yes { back.yes(windows_of(apps, self.fake), Instant::now()) } else { Vec::new() };
        if !yes {
            self.back = None;
        }
        self.go(does, state, apps);
    }

    fn go(&mut self, does: Vec<Do>, state: &mut pill::State, apps: &mut Apps) -> bool {
        for one in does {
            match one {
                Do::Open(id) if only_said() => eprintln!("would open {id}"),
                Do::Open(id) => apps.go(&id, Click::Start),
                Do::Put(..) if only_said() => eprintln!("would put a window where it was"),
                Do::Put(window, place) => pc::put_back(window, &place),
            }
        }
        self.back.take_if(|back| back.over());
        let says = self.back.as_ref().and_then(|back| {
            let (asks, until) = (back.asks(windows_of(apps, self.fake)), back.until());
            // (With nothing more to say there are still windows to put in their places.)
            if self.wakes != Some(until) {
                self.wakes = Some(until);
                std::thread::spawn(move || {
                    std::thread::sleep(until.saturating_duration_since(Instant::now()));
                    post(WM_RESUME);
                });
            }
            let says = match back.opening() {
                Some((id, n, of)) => pill::Resume::Opening(wins::name(id, None), n, of),
                None if !asks.is_empty() => pill::Resume::Offer(asks.into_iter().take(3).map(Into::into).collect()),
                None => return None,
            };
            Some((says, back.says_until()))
        });
        let other = says != state.resume;
        state.resume = says;
        other
    }

    /// A step of the trial: the pointer goes onto Yes, and away; and the answers.
    pub fn play(&mut self, step: usize, bar: &mut Bar, state: &mut pill::State, apps: &mut Apps) -> Result<()> {
        match step {
            OVER => bar.point(bar.resume_middle())?,
            OUT => bar.point(None)?,
            _ => self.answer(step == YES, state, apps),
        }
        Ok(())
    }
}

/// The windows an app has now. (Of a trial's made-up ones, none is open.)
fn windows_of(apps: &Apps, fake: bool) -> impl Fn(&str) -> Vec<isize> {
    move |id| apps.all.iter().find(|b| !fake && wins::same_key(&b.app, id)).map_or_else(Vec::new, |b| b.windows.iter().map(|w| w.hwnd).collect())
}

// ---- `--fake-resume`

const OVER: usize = 0;
const OUT: usize = 1;
const YES: usize = 2;
const NO: usize = 3;

/// The play, on a thread of its own: it is asked, a notification comes over it, Yes, the three open; and asked again, No. All of
/// it made up: nothing is read, opened nor moved. Each step is told on stderr, and it ends by itself, as it began.
pub fn pretend() {
    let note = notes::Note { id: 1, app: String::new(), app_name: "Trial".into(), title: "Made-up notification".into(), text: "Nothing of the user's".into(), when: std::time::SystemTime::now(), extra: Default::default() };
    let hold = |all: &[notes::Note]| {
        *NOTES.lock().unwrap_or_else(PoisonError::into_inner) = Some(all.to_vec());
        post(WM_NOTES_READ);
    };
    let ask = || {
        let apps = [r"explorer.exe", r"System32\notepad.exe", r"System32\charmap.exe"];
        *FOUND.lock().unwrap_or_else(PoisonError::into_inner) = apps.iter().map(|app| App { id: format!(r"C:\Windows\{app}"), places: vec![Place::default()] }).collect();
        post(WM_RESUME);
    };
    let does = |step: usize| unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_PLAY_RESUME, WPARAM(step), LPARAM(0)) };
    std::thread::spawn(move || {
        let from = Instant::now();
        let step = |what: &str, wait: u64| {
            eprintln!("resume at {:.1} s: {what}", from.elapsed().as_secs_f32());
            std::thread::sleep(Duration::from_millis(wait));
        };
        hold(&[]);
        ask();
        step("it is asked", 1500);
        hold(std::slice::from_ref(&note));
        step("a notification comes over it", 1500);
        hold(&[]);
        step("and goes: it is asked again", 1000);
        does(OVER);
        step("the pointer is on Yes", 700);
        does(YES);
        does(OUT);
        step("yes: three apps, one after another", 4600);
        ask();
        step("asked once more", 1400);
        does(NO);
        step("no", 900);
        unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_core::wins::Area;

    fn app(id: &str) -> App {
        let full = Area { left: 0, top: 0, right: 1920, bottom: 1080 };
        App { id: id.into(), places: vec![Place { area: full, monitor: full, dpi: 96, ..Place::default() }] }
    }

    /// Only the end of the session writes, once: not lumbak closing, nor an installer that has it closed, nor an end called off.
    #[test]
    fn only_the_end_of_the_session_is_kept() {
        let dir = std::env::temp_dir().join(format!("lumbak-resume-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut state = pill::State::default();
        let mut again = Again::new(Some(&dir), false);
        let on = Settings { resume_apps: true, ..Settings::default() };
        again.want(&on, &mut state);
        let there = || dir.join(rules::FILE).exists();
        KEPT.with_borrow_mut(|kept| kept.as_mut().unwrap().memory.saw(vec![app(r"C:\a.exe")], false, Instant::now()));
        ending(LPARAM(1), true);
        ending(LPARAM(0), false);
        assert!(!there());
        ending(LPARAM(0), true);
        assert!(there() && KEPT.with_borrow(Option::is_none));
        // Turned off, or with no pill to ask on, the file goes.
        again.want(&on, &mut state);
        assert!(there());
        again.want(&Settings { look: settings::Look::Windows10, ..on.clone() }, &mut state);
        assert!(!there() && KEPT.with_borrow(Option::is_none));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// (In a test, as in a trial, opening is only said.)
    #[test]
    fn it_asks_opens_and_is_quiet_again() {
        let (mut state, mut apps) = (pill::State::default(), Apps::default());
        let mut again = Again::new(None, true);
        let ids = [r"C:\Made up\1.exe", r"C:\Made up\2.exe", r"C:\Made up\3.exe", r"C:\Made up\4.exe"];
        let asked = || Some(Back::new(ids.map(app).to_vec(), Duration::ZERO, Instant::now()));
        again.back = asked();
        assert!(again.look(&mut state, &mut apps) && !again.look(&mut state, &mut apps));
        assert!(matches!(&state.resume, Some((pill::Resume::Offer(first), _)) if first[..] == ids[..3]));
        again.answer(true, &mut state, &mut apps);
        assert!(matches!(&state.resume, Some((pill::Resume::Opening(name, 1, 4), _)) if !name.contains(r"C:\")), "{:?}", state.resume);
        // (None brings a window: it has nothing more to say, and waits a while for them.)
        again.look(&mut state, &mut apps);
        assert!(state.resume.is_none() && again.back.is_some());
        again.back = asked();
        again.look(&mut state, &mut apps);
        again.answer(false, &mut state, &mut apps);
        assert!(state.resume.is_none() && again.back.is_none());
        assert!(apps.begun.is_empty());
    }
}
