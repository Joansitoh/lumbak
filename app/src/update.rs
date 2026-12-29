//! The program updates itself: when it asks for a newer version, what it tells of it in the settings, and the
//! moment it changes places with it. What is decided is `lumbak_core::update`, what is trusted and how the
//! files change is `lumbak_platform::update`; `docs/UPDATES.md` has how a release is published.
//!
//! It asks GitHub for the releases of its repository, as the old lumbak did, and believes the hash GitHub gives of a
//! file ([`BASE`], [`FROM`]); with a [`KEY`], signed feeds of ours instead. With [`BASE`] empty nothing here runs.
//! Nor does it in a copy that isn't in place as the taskbar (`placed`). At rest it is a look at the
//! clock when that changes its minute: its thread lives while it asks, and nothing else is there.
//!
//! What there is to tell is [`told`], the settings' card (`bar::sheet::updates`); and for as long as a version waits, [`waits`]: a dot on the
//! way to that card, a row in the quick settings and one in the bar's menu.
use crate::{MAIN, TRIAL, WM_UPDATE, post, say};
use lumbak_core::settings::{Channel, Settings};
use lumbak_core::state::State;
use lumbak_core::update::{Version, due};
use lumbak_platform::awake;
use lumbak_platform::dialog::{self, Question};
use lumbak_platform::update::{self as platform, Asker, Files, Found, MARK, Trouble};
use lumbak_platform::wins;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::WindowsAndMessaging::PostThreadMessageW;

/// Where to ask. With no key, GitHub's list of the releases; with one, where the feeds are, `<BASE>/stable.toml` and
/// `<BASE>/nightly.toml`: https, with no slash at the end.
const BASE: &str = "https://api.github.com/repos/Joansitoh/lumbak/releases?per_page=30";
/// With no key, a release's file is taken only from here.
const FROM: &str = "https://github.com/Joansitoh/lumbak/releases/download/";
/// What each release changes, for people: this and its version.
const NOTES: &str = "https://github.com/Joansitoh/lumbak/releases/tag/v";
/// The public half of the key releases are signed with, in hexadecimal. There is none: see `docs/UPDATES.md`.
const KEY: &str = "";

/// The commit this was built from and when it was made (`build.rs`); nothing where there is no git.
pub const BUILD: &str = env!("LUMBAK_BUILD");

/// The version as the settings say it: with the build, when it is known.
pub fn said_version() -> String {
    if BUILD.is_empty() { format!("v{VERSION}") } else { format!("v{VERSION} ({BUILD})") }
}

/// Which version this is. A release is built with it in `LUMBAK_VERSION`.
pub const VERSION: &str = match option_env!("LUMBAK_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};

/// The version where who verifies this file looks for it: `lumbak-version:1.2.3;`.
static MARKED: [u8; MARK.len() + VERSION.len() + 1] = {
    let mut out = [b';'; MARK.len() + VERSION.len() + 1];
    let mut n = 0;
    while n < out.len() - 1 {
        out[n] = if n < MARK.len() { MARK.as_bytes()[n] } else { VERSION.as_bytes()[n - MARK.len()] };
        n += 1;
    }
    out
};

/// What there is to say.
#[derive(Clone, Copy, PartialEq)]
enum News {
    Unpublished,
    /// Nobody has asked yet.
    Unasked,
    Looking,
    /// There is one and its file comes: how much of a hundred, if that is known.
    Loading(Version, Option<u8>),
    /// Nothing newer, asked then (seconds since 1970).
    Newest(i64),
    /// It waits to be put in place.
    Ready(Version),
    /// The user said so: it is about to be.
    Placing(Version),
    /// It was, and did not run.
    Refused(Version),
    Trouble(Trouble),
}

/// What there is to say now, to read or to change.
#[cfg(not(test))]
fn news<T>(ask: impl FnOnce(&mut News) -> T) -> T {
    static NOW: Mutex<News> = Mutex::new(News::Unpublished);
    ask(&mut NOW.lock().unwrap_or_else(PoisonError::into_inner))
}

/// The tests run at once, each in its thread: what one says is only its own.
#[cfg(test)]
fn news<T>(ask: impl FnOnce(&mut News) -> T) -> T {
    thread_local!(static NOW: std::cell::RefCell<News> = const { std::cell::RefCell::new(News::Unpublished) });
    NOW.with_borrow_mut(ask)
}

/// What a look brought: for which channel, and whether the feed answered.
static BROUGHT: Mutex<Option<(Channel, News, bool)>> = Mutex::new(None);

const FEED_TIME: Duration = Duration::from_secs(30);
const FILE_TIME: Duration = Duration::from_secs(300);
/// How long the pill offers one.
pub const ASKS: Duration = Duration::from_secs(30);
/// `WM_UPDATE`'s: there is something to tell (0), the button was pressed, lumbak is to start again, or it is to end now for the new one.
const PRESSED: usize = 1;
pub const RESTART: usize = 2;
const GO: usize = 3;
/// After the button turns into another, how long a press is still of what it was: one more click by inertia is no yes.
const TURNS: Duration = Duration::from_millis(500);
/// How long it is said that the new one is being put in place before this one goes.
const SAYS: Duration = Duration::from_millis(700);
/// From one word of how much of the file has come to the next, at the least.
const EACH: Duration = Duration::from_millis(100);
/// How long a new version is watched before it is believed to run.
const WATCH: Duration = Duration::from_secs(30);

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs() as i64)
}

fn published() -> bool {
    !BASE.is_empty() && Version::parse(VERSION).is_some()
}

pub struct Updater {
    /// This copy is the one in place, and there is somewhere to ask.
    awake: bool,
    data: PathBuf,
    began: Instant,
    /// The first look has been: whether one waits since the last run, and what the network says if it is time.
    looked: bool,
    busy: bool,
    /// When there was a version ready.
    readied: Option<Instant>,
    /// The old file has been thrown away: this one has run a while.
    settled: bool,
    leaving: bool,
}

impl Updater {
    pub fn new(placed: bool, data: &Path, state: &State) -> Updater {
        // (Nothing reads it here, and the linker leaves out what nobody uses: with no mark no release would be taken.)
        std::hint::black_box(&MARKED);
        let first = match published() {
            false => News::Unpublished,
            true if placed && state.update_asked > 0 => News::Newest(state.update_asked),
            true => News::Unasked,
        };
        news(|now| *now = first);
        Updater { awake: placed && published(), data: data.to_path_buf(), began: Instant::now(), looked: false, busy: false, readied: None, settled: false, leaving: false }
    }

    /// Each time the clock changes. Whether the user is to be told now that there is a newer version: once for each, when it is
    /// `quiet`. It is only put in place when they say so. Never told of one that was put in place before and did not run.
    pub fn tick(&mut self, chosen: &Settings, state: &mut State, quiet: impl FnOnce() -> bool) -> bool {
        let up = self.began.elapsed();
        // (The start is as fast as it was: nothing before ten seconds.)
        if !self.awake || self.leaving || up < Duration::from_secs(10) {
            return false;
        }
        if !self.settled && up > 2 * WATCH {
            self.settled = true;
            if let Some(files) = files(&self.data) {
                _ = std::fs::remove_file(files.old);
            }
        }
        let ask = due(now(), state.update_asked, state.update_sought, !self.looked);
        if ask || !self.looked {
            self.look(ask, false, chosen, state);
        }
        let News::Ready(version) = news(|now| *now) else { return false };
        let version = version.to_string();
        // (With the screen off or locked nobody would see it.)
        if [&state.update_tried, &state.update_told].contains(&&version) || !awake::now() || !quiet() {
            return false;
        }
        state.update_told = version;
        self.keep(state);
        true
    }

    fn keep(&self, state: &State) {
        if let Err(e) = state.save(&self.data) {
            eprintln!("lumbak: what it knows of its updates wasn't saved: {e}");
        }
    }

    /// See whether one waits, and `ask` the channel, on a thread that ends with it.
    fn look(&mut self, ask: bool, by_hand: bool, chosen: &Settings, state: &mut State) {
        if self.busy {
            return;
        }
        (self.busy, self.looked) = (true, true);
        if ask {
            // (Written down before: one that is started again and again is to know of it.)
            state.update_sought = now();
            self.keep(state);
            // (One that waits goes on waiting, and being told of, while it is seen whether there is another after it.)
            news(|now| if !matches!(now, News::Ready(_)) { *now = News::Looking });
        }
        let (data, channel, tried, before) = (self.data.clone(), chosen.update_channel, state.update_tried.clone(), state.update_asked);
        std::thread::spawn(move || {
            let (is, answered) = look(&data, channel, &tried, by_hand, ask, before);
            *BROUGHT.lock().unwrap_or_else(PoisonError::into_inner) = Some((channel, is, answered));
            post(WM_UPDATE);
        });
    }

    /// The user chose another channel: what is known is of the other one.
    pub fn turned(&mut self, chosen: &Settings, state: &mut State) {
        if self.awake {
            news(|now| *now = News::Looking);
            self.look(true, false, chosen, state);
        }
    }

    /// `WM_UPDATE`: the button was pressed, or there is something to tell. Whether this process has to end now.
    pub fn heard(&mut self, what: usize, chosen: &Settings, state: &mut State) -> bool {
        let is = news(|now| *now);
        match (what, is) {
            (PRESSED, _) if !self.awake => eprintln!("this copy doesn't update itself"),
            (PRESSED, News::Ready(_)) if self.readied.is_some_and(|at| at.elapsed() < TURNS) => {}
            (PRESSED, News::Ready(version)) => {
                news(|now| *now = News::Placing(version));
                later(GO, SAYS);
            }
            (PRESSED, News::Placing(_)) => {}
            (PRESSED, _) => self.look(true, true, chosen, state),
            (GO, News::Placing(_)) => return self.leave(),
            _ => self.brought(chosen, state),
        }
        false
    }

    /// If a look is over, what it brought is what there is to say.
    fn brought(&mut self, chosen: &Settings, state: &mut State) {
        let Some((channel, is, answered)) = BROUGHT.lock().unwrap_or_else(PoisonError::into_inner).take() else { return };
        self.busy = false;
        // (It was asked for the channel there was before.)
        if channel != chosen.update_channel {
            return self.look(true, false, chosen, state);
        }
        let was = news(|now| {
            let was = *now;
            // (The user has said yes to the one there was.)
            if !matches!(was, News::Placing(_)) {
                *now = is;
            }
            was
        });
        if matches!(is, News::Ready(_)) && was != is {
            self.readied = Some(Instant::now());
        }
        if answered {
            state.update_asked = now();
            self.keep(state);
        }
    }

    /// What puts the new version in place is running and waits for this process to end. False: it isn't.
    fn leave(&mut self) -> bool {
        if self.leaving {
            return false;
        }
        match platform::spawn_swap(&self.data) {
            Ok(()) => self.leaving = true,
            Err(e) => {
                eprintln!("lumbak: the update can't be put in place: {e}");
                news(|now| *now = News::Trouble(Trouble::Disk));
            }
        }
        self.leaving
    }
}

/// The program's file and those beside it.
fn files(data: &Path) -> Option<Files> {
    Some(Files::of(&std::env::current_exe().ok()?, data))
}

/// What there is to say after a look, and whether the feed answered. `before` is when it last did.
fn look(data: &Path, channel: Channel, tried: &str, by_hand: bool, ask: bool, before: i64) -> (News, bool) {
    let (Some(files), Some(mine)) = (files(data), Version::parse(VERSION)) else { return (News::Trouble(Trouble::Disk), false) };
    let who = Asker { mine, key: KEY, from: FROM, channel, tried, by_hand };
    // The one that waits is as good without the network.
    let or_waiting = |else_| files.waiting(&who).map_or(else_, News::Ready);
    if !ask {
        return (or_waiting(if before > 0 { News::Newest(before) } else { News::Unasked }), false);
    }
    let get = |url: &str, most: usize, of: Option<Version>| {
        let Some(version) = of else { return platform::fetch(url, most, FEED_TIME, &|_, _| {}) };
        loading(version, None);
        let told = Cell::new(Instant::now());
        platform::fetch(url, most, FILE_TIME, &|came, whole| {
            let Some(whole) = whole.filter(|whole| *whole > 0) else { return };
            if told.get().elapsed() >= EACH || came >= whole {
                told.set(Instant::now());
                loading(version, Some((came * 100 / whole).min(100) as u8));
            }
        })
    };
    match platform::find(&who, BASE, &files.new, get) {
        Ok(Found::Nothing) => (News::Newest(now()), true),
        Ok(Found::Refused(version)) => (News::Refused(version), true),
        Ok(Found::New(version, feed, file)) => match files.keep(&feed, &file) {
            Ok(()) => {
                platform::warm(&files.new);
                (News::Ready(version), true)
            }
            Err(_) => (News::Trouble(Trouble::Disk), false),
        },
        Err(trouble) => (or_waiting(News::Trouble(trouble)), false),
    }
}

/// That version's file is coming, for whoever looks at it. (With another that waits already, nobody is told until this one does.)
fn loading(version: Version, part: Option<u8>) {
    let tells = news(|now| {
        let tells = matches!(now, News::Looking | News::Loading(..));
        if tells {
            *now = News::Loading(version, part);
        }
        tells
    });
    if tells {
        post(WM_UPDATE);
    }
}

/// If this process was started to put the new version in place, do it, and the exit code to leave with. Whatever
/// goes wrong, the program there was is started again.
pub fn swap_main() -> Option<i32> {
    if let Some(pid) = platform::restart_args() {
        platform::wait_for(pid);
        return Some(std::env::current_exe().and_then(|exe| platform::run(&exe)).is_err() as i32);
    }
    let (pid, data) = platform::swap_args()?;
    platform::wait_for(pid);
    let Some(files) = files(&data) else { return Some(1) };
    // All of it is asked again here: what waited may have been touched meanwhile, or the channel.
    let channel = Settings::load(&data).update_channel;
    let waiting = Version::parse(VERSION).and_then(|mine| files.waiting(&Asker { mine, key: KEY, from: FROM, channel, tried: "", by_hand: true }));
    // Written down before it is tried: whichever runs in the end reads it as it starts. If it can't be, it is not
    // tried: the one there was would try it for ever.
    let ready = waiting.is_some_and(|version| {
        let state = State { update_tried: version.to_string(), ..State::load(&data) };
        state.save(&data).is_ok()
    });
    let done = ready && platform::swap(&files, WATCH, platform::run);
    if !ready {
        _ = platform::run(&files.exe);
    }
    files.forget();
    Some(!done as i32)
}

/// `--fake-update <folder>`: the whole way with nothing real, up to the swap, which is only said. The folder has
/// the feed, `<channel>.toml`; the file it names, by the last part of its address; and `key.txt`, the public
/// key to trust. No network, nothing written.
pub fn rehearse(folder: &Path, channel: Channel) -> bool {
    let key = std::fs::read_to_string(folder.join("key.txt")).unwrap_or_default();
    let Some(mine) = Version::parse(VERSION) else {
        eprintln!("this copy's own version makes no sense: {VERSION}");
        return false;
    };
    let get = |url: &str, most: usize, _: Option<Version>| {
        let name = url.rsplit('/').next().unwrap_or_default();
        let file = std::fs::read(folder.join(name)).map_err(|_| Trouble::Answer(404))?;
        eprintln!("{url}: {name}, {} bytes", file.len());
        if file.len() > most { Err(Trouble::File) } else { Ok(file) }
    };
    let who = Asker { mine, key: key.trim(), from: "", channel, tried: "", by_hand: true };
    // (`had`: a name nobody has. Nothing waits in a rehearsal.)
    match platform::find(&who, "https://nowhere.invalid", &folder.join("nothing.new"), get) {
        Ok(Found::New(version, _, file)) => {
            let at = std::env::current_exe().unwrap_or_default();
            eprintln!("verified. Would put {version} ({} bytes) in place of {mine}: {}", file.len(), at.display());
            true
        }
        Ok(_) => {
            eprintln!("nothing newer than {mine} in the {} channel", channel.name());
            false
        }
        Err(trouble) => {
            eprintln!("refused: {trouble:?}");
            false
        }
    }
}

fn tell_loop(what: usize) {
    unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_UPDATE, WPARAM(what), LPARAM(0)) };
}

fn later(what: usize, wait: Duration) {
    std::thread::spawn(move || {
        std::thread::sleep(wait);
        tell_loop(what);
    });
}

/// The updater's button, wherever it is: the loop hears of it.
pub fn press() {
    tell_loop(PRESSED);
}

/// And the one that restarts it.
pub fn restart() {
    tell_loop(RESTART);
}

/// What the version that waits changes, in the user's browser.
pub fn read_notes() {
    let Some((version, _)) = waits() else { return };
    let page = format!("{NOTES}{version}");
    if TRIAL.load(Relaxed) { eprintln!("would open {page}") } else { wins::launch(&page) }
}

/// Another starts once this one has ended, which it has to do now. False: it can't be.
pub fn again(data: &Path) -> bool {
    platform::spawn_restart(data).inspect_err(|e| eprintln!("lumbak: it can't restart: {e}")).is_ok()
}

/// What the pill says of a newer version.
pub fn question() -> &'static str {
    say("There is a new version of lumbak", "Hay una versión nueva de lumbak")
}

pub fn yes() -> &'static str {
    say("Update", "Actualizar")
}

pub fn no() -> &'static str {
    say("Later", "Más tarde")
}

/// The same in a dialog of Windows', where there is no such pill.
pub fn offer() {
    std::thread::spawn(|| {
        let text = say("The taskbar is back in a moment. You can also do it later, in Settings > System.", "La barra vuelve en un momento. También puedes hacerlo luego, en Ajustes > Sistema.");
        let asked = Question { title: "lumbak", main: question(), text, yes: Some((yes(), true)), no: no(), check: None };
        match dialog::ask(&asked) {
            Ok(Some(_)) => press(),
            Ok(None) => {}
            Err(e) => eprintln!("lumbak: there is no asking: {e}"),
        }
    });
}

/// The version that waits for the user, and whether they have said yes to it: what there is a sign of outside the settings.
pub fn waits() -> Option<(Version, bool)> {
    match news(|now| *now) {
        News::Ready(version) => Some((version, false)),
        News::Placing(version) => Some((version, true)),
        _ => None,
    }
}

fn is_ready(version: Version) -> String {
    say(format!("lumbak {version} is ready"), format!("lumbak {version} está lista"))
}

fn being_placed(version: Version) -> String {
    say(format!("Updating to {version}…"), format!("Actualizando a {version}…"))
}

/// The same in one line, for the quick settings; and what its button says, while it does anything.
pub fn row() -> Option<(String, Option<&'static str>)> {
    waits().map(|(version, placing)| match placing {
        true => (being_placed(version), None),
        // (The number of a nightly has no room beside the button.)
        false if version.is_nightly() => (say("A new nightly is ready", "Hay una nightly nueva").into(), Some(yes())),
        false => (is_ready(version), Some(yes())),
    })
}

fn offered(version: Version) -> String {
    say(format!("Update to {version}"), format!("Actualizar a {version}"))
}

/// And in the bar's menu, where nothing around it says of what.
pub fn to_menu(version: Version) -> String {
    say(format!("Update lumbak to {version}"), format!("Actualizar lumbak a {version}"))
}

/// How the updater is, for its card to look like it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// Nothing is known.
    Rest,
    Looking,
    /// How much of a hundred has come, if that is known.
    Loading(Option<u8>),
    Newest,
    Ready,
    Placing,
    Wrong,
}

/// What the settings say: how it is, what that is called, a line of it, the button, and whether that does anything now.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub stage: Stage,
    pub title: String,
    pub line: String,
    pub button: String,
    pub awake: bool,
}

pub fn told() -> Told {
    tell(news(|now| *now))
}

fn tell(news: News) -> Told {
    let look = || say("Check for updates", "Buscar actualizaciones").to_string();
    let again = || say("Try again", "Reintentar").to_string();
    // (The number of a nightly is long, and is in the title already.)
    let update = |version: Version| if version.is_nightly() { yes().to_string() } else { offered(version) };
    let mine = || say(format!("You have version {VERSION}."), format!("Tienes la versión {VERSION}."));
    let back = || say("The bar is back in a moment.", "La barra vuelve en un momento.").to_string();
    let (stage, title, line, button, awake) = match news {
        News::Unpublished => (Stage::Rest, say("No updates published yet", "Aún no hay actualizaciones publicadas").into(), mine(), look(), false),
        News::Unasked => (Stage::Rest, say("Not checked yet", "Aún no se ha buscado").into(), mine(), look(), true),
        News::Looking => (Stage::Looking, say("Checking for updates…", "Buscando actualizaciones…").into(), mine(), look(), false),
        News::Loading(version, part) => {
            let line = say("You choose when to install it.", "Tú eliges cuándo instalarla.");
            (Stage::Loading(part), say(format!("Downloading {version}…"), format!("Descargando la {version}…")), line.into(), look(), false)
        }
        News::Newest(then) => (Stage::Newest, say("lumbak is up to date", "lumbak está al día").into(), format!("{} {}", say("Last checked:", "Última comprobación:"), clock(then)), look(), true),
        News::Ready(version) => (Stage::Ready, is_ready(version), back(), update(version), true),
        News::Placing(version) => (Stage::Placing, being_placed(version), back(), update(version), false),
        News::Refused(version) => {
            let line = say("You still have the one that worked.", "Sigues con la que funcionaba.");
            (Stage::Wrong, say(format!("{version} did not run here"), format!("La {version} no funcionó aquí")), line.into(), again(), true)
        }
        News::Trouble(trouble) => {
            let title = if let Trouble::File | Trouble::Disk = trouble { say("The update could not be downloaded", "No se pudo descargar la actualización") } else { say("Could not check for updates", "No se pudo buscar actualizaciones") };
            let why = match trouble {
                Trouble::Unreachable => say("No answer. Is there Internet?", "Sin respuesta. ¿Hay Internet?").to_string(),
                Trouble::Answer(status) => say(format!("The server says {status}."), format!("El servidor dice {status}.")),
                Trouble::Feed => say("The answer makes no sense.", "La respuesta no se entiende.").into(),
                Trouble::File => say("The file is not the published one.", "El archivo no es el publicado.").into(),
                Trouble::Disk => say("The file can't be saved.", "No se puede guardar el archivo.").into(),
            };
            (Stage::Wrong, title.into(), why, again(), true)
        }
    };
    Told { stage, title, line, button, awake }
}

/// The time of the user's clock then, and the day.
fn clock(then: i64) -> String {
    let (at, today) = (crate::lang::local(then), unsafe { GetLocalTime() });
    let time = format!("{:02}:{:02}", at.wHour, at.wMinute);
    if (at.wYear, at.wMonth, at.wDay) == (today.wYear, today.wMonth, today.wDay) { say(format!("today, {time}"), format!("hoy, {time}")) } else { format!("{}-{:02}-{:02}, {time}", at.wYear, at.wMonth, at.wDay) }
}

// ---- The made-up run

/// `--fake-new-version`: each thing there is to say, one after another, made up: nothing is asked, fetched nor written. The loop hears of each as
/// of the real ones. Each step is told on stderr, and it ends by itself.
pub fn pretend() {
    let Some(new) = Version::parse("99.1.0") else { return };
    std::thread::spawn(move || {
        let from = Instant::now();
        let step = |is: News, what: &str, wait: u64| {
            news(|now| *now = is);
            post(WM_UPDATE);
            if !what.is_empty() {
                eprintln!("new version at {:.1} s: {what}", from.elapsed().as_secs_f32());
            }
            std::thread::sleep(Duration::from_millis(wait));
        };
        let panel = |opens: bool, wait: u64| {
            eprintln!("new version at {:.1} s: the quick settings {}", from.elapsed().as_secs_f32(), if opens { "open" } else { "close" });
            crate::accent::panel(opens);
            std::thread::sleep(Duration::from_millis(wait));
        };
        step(News::Newest(now() - 7 * 3600), "up to date", 1500);
        step(News::Looking, "looking", 1500);
        step(News::Newest(now()), "nothing newer", 1500);
        step(News::Looking, "looking again", 1200);
        step(News::Loading(new, None), "there is one: its file comes", 500);
        (0..=20).for_each(|n| step(News::Loading(new, Some(n * 5)), "", 100));
        step(News::Ready(new), "it is ready", 3000);
        panel(true, 2500);
        step(News::Placing(new), "the user says yes", 1200);
        panel(false, 800);
        step(News::Trouble(Trouble::Unreachable), "something went wrong", 1500);
        step(News::Refused(new), "it did not run", 1500);
        step(News::Newest(now()), "up to date", 1500);
        tell_quit();
    });
}

fn tell_quit() {
    unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), windows::Win32::UI::WindowsAndMessaging::WM_QUIT, WPARAM(0), LPARAM(0)) };
}

/// For a test to see that said.
#[cfg(test)]
pub fn says(what: Said) {
    let version = |text| Version::parse(text).unwrap();
    let is = match what {
        Said::Newest => News::Newest(1),
        Said::Looking => News::Looking,
        Said::Loading(part) => News::Loading(version("2.9.1"), part),
        Said::Ready => News::Ready(version("2.9.1")),
        Said::Nightly => News::Ready(version("10.20.30-nightly.12345")),
        Said::Placing => News::Placing(version("2.9.1")),
        Said::Wrong => News::Trouble(Trouble::Unreachable),
    };
    news(|now| *now = is);
}

#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub enum Said {
    Newest,
    Looking,
    Loading(Option<u8>),
    Ready,
    Nightly,
    Placing,
    Wrong,
}

/// The longest there is to say of each kind.
#[cfg(test)]
pub fn all_told() -> Vec<Told> {
    let version = Version::parse("10.20.30-nightly.12345").unwrap();
    let troubles = [Trouble::Unreachable, Trouble::Answer(503), Trouble::Feed, Trouble::File, Trouble::Disk].map(News::Trouble);
    let release = News::Ready(Version::parse("10.20.30").unwrap());
    let rest = [News::Unpublished, News::Unasked, News::Looking, News::Loading(version, Some(100)), News::Newest(1), News::Ready(version), release, News::Placing(version), News::Refused(version)];
    rest.into_iter().chain(troubles).map(tell).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_carries_its_own_version() {
        assert_eq!(MARKED, *format!("{MARK}{VERSION};").as_bytes());
        assert!(Version::parse(VERSION).is_some());
    }

    /// It asks its own repository, over https, and takes a file only from there. (No test asks: the first ten
    /// seconds of a copy in place are all that is tried here.)
    #[test]
    fn it_asks_github_for_its_own_releases_and_not_at_once() {
        assert!(published());
        assert!(BASE.starts_with("https://api.github.com/repos/Joansitoh/lumbak/releases") && FROM == "https://github.com/Joansitoh/lumbak/releases/download/");
        let mut state = State::default();
        let mut updater = Updater::new(true, Path::new("nowhere"), &state);
        assert!(updater.awake && !updater.tick(&Settings::default(), &mut state, || true) && !updater.busy);
    }

    /// The button that was "Check for updates" is now "Update": one more click by inertia is no yes, and one that is meant is.
    #[test]
    fn a_click_too_many_is_no_yes() {
        let (chosen, mut state) = (Settings::default(), State::default());
        let mut updater = Updater::new(true, Path::new("nowhere"), &state);
        let ready = News::Ready(Version::parse("99.1.2").unwrap());
        news(|now| *now = News::Looking);
        *BROUGHT.lock().unwrap() = Some((chosen.update_channel, ready, false));
        assert!(!updater.heard(0, &chosen, &mut state) && news(|now| *now) == ready);
        updater.heard(PRESSED, &chosen, &mut state);
        assert!(news(|now| *now) == ready && waits().is_some_and(|(_, placing)| !placing));
        updater.readied = Instant::now().checked_sub(TURNS);
        assert!(!updater.heard(PRESSED, &chosen, &mut state) && waits().is_some_and(|(_, placing)| placing));
        // And pressed again it is the same.
        assert!(!updater.heard(PRESSED, &chosen, &mut state) && waits().is_some_and(|(_, placing)| placing));
    }

    /// While it is seen whether there is another, one that waits is still told of; what comes of a file is not told over it.
    #[test]
    fn one_that_waits_goes_on_being_told_of() {
        let new = Version::parse("99.1.2").unwrap();
        news(|now| *now = News::Ready(new));
        loading(Version::parse("99.1.3").unwrap(), Some(3));
        assert!(waits() == Some((new, false)));
        news(|now| *now = News::Looking);
        loading(new, Some(3));
        assert_eq!((waits(), told().stage), (None, Stage::Loading(Some(3))));
    }

    #[test]
    fn a_copy_that_is_not_in_place_does_nothing() {
        assert!(!Updater::new(false, Path::new("nowhere"), &State::default()).awake);
    }

    /// `--fake-update` with what `docs/UPDATES.md` would leave in the folder, signed by PowerShell 7 with a key
    /// that was never kept; and the same with one letter of the file changed.
    #[test]
    fn a_rehearsal_believes_only_what_is_signed() {
        let dir = std::env::temp_dir().join(format!("lumbak2-rehearse-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let put = |name: &str, what: &str| std::fs::write(dir.join(name), what).unwrap();
        put("key.txt", "6129693ee376dc428eb3a794d2b1961143f2c4a26b372343e0c16491e8b29c359ba27f7bc84f9e5473a4c83fb00675cf5de2a4cbd44ea416adb6e012691a1b60\r\n");
        put("stable.toml", "version = \"99.1.2\"\nurl = \"https://nowhere.invalid/some/lumbak.exe\"\nsha256 = \"DE1F6C777E63BE8D9D5227A57B2EF9F06098461D6C59C06E244C3BE3EA7C8E8B\"\nsignature = \"e67b7066656f9ac8dbd35d46be6f69ac85b11751539c8e2c383daf8ee6fbdb1edddc810442d669176bdb78b8c9d17403e004b439a756e2a09dc69d171b3d7ed0\"\n");
        put("lumbak.exe", "a file; lumbak-version:99.1.2;");
        let good = rehearse(&dir, Channel::Stable);
        put("lumbak.exe", "A file; lumbak-version:99.1.2;");
        let bad = rehearse(&dir, Channel::Stable);
        let none = rehearse(&dir, Channel::Nightly);
        _ = std::fs::remove_dir_all(&dir);
        assert_eq!((good, bad, none), (true, false, false));
    }
}
