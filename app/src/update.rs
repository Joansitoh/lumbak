//! The program updates itself: when it asks for a newer version, what it tells of it in the settings, and the
//! moment it changes places with it. What is decided is `lumbak_core::update`, what is trusted and how the
//! files change is `lumbak_platform::update`; `docs/UPDATES.md` has how a release is published.
//!
//! It asks GitHub for the releases of its repository, as the old lumbak did, and believes the hash GitHub gives of a
//! file ([`BASE`], [`FROM`]); with a [`KEY`], signed feeds of ours instead. With [`BASE`] empty nothing here runs.
//! Nor does it in a copy that isn't in place as the taskbar (`placed`). At rest it is a look at the
//! clock when that changes its minute: its thread lives while it asks, and nothing else is there.
use crate::{MAIN, WM_UPDATE, post, say};
use lumbak_core::settings::{Channel, Settings};
use lumbak_core::state::State;
use lumbak_core::update::{Version, due};
use lumbak_platform::awake;
use lumbak_platform::dialog::{self, Question};
use lumbak_platform::update::{self as platform, Asker, Files, Found, MARK, Trouble};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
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
    /// Nothing newer, asked then (seconds since 1970).
    Newest(i64),
    /// It waits to be put in place.
    Ready(Version),
    /// It was, and did not run.
    Refused(Version),
    Trouble(Trouble),
}

static NEWS: Mutex<News> = Mutex::new(News::Unpublished);
/// What a look brought: for which channel, and whether the feed answered.
static BROUGHT: Mutex<Option<(Channel, News, bool)>> = Mutex::new(None);

const FEED_TIME: Duration = Duration::from_secs(30);
const FILE_TIME: Duration = Duration::from_secs(300);
/// How long the pill offers one.
pub const ASKS: Duration = Duration::from_secs(30);
/// `WM_UPDATE`'s, for lumbak to start again.
pub const RESTART: usize = 2;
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
    /// When it last asked, answered or not.
    asked: i64,
    busy: bool,
    /// The old file has been thrown away: this one has run a while.
    settled: bool,
    leaving: bool,
}

impl Updater {
    pub fn new(placed: bool, data: &Path, state: &State) -> Updater {
        // (Nothing reads it here, and the linker leaves out what nobody uses: with no mark no release would be taken.)
        std::hint::black_box(&MARKED);
        *NEWS.lock().unwrap() = match published() {
            false => News::Unpublished,
            true if placed && state.update_asked > 0 => News::Newest(state.update_asked),
            true => News::Unasked,
        };
        Updater { awake: placed && published(), data: data.to_path_buf(), began: Instant::now(), looked: false, asked: 0, busy: false, settled: false, leaving: false }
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
        let ask = due(now(), state.update_asked, self.asked);
        if ask || !self.looked {
            self.look(ask, false, chosen, state);
        }
        let News::Ready(version) = *NEWS.lock().unwrap() else { return false };
        let version = version.to_string();
        // (With the screen off or locked nobody would see it.)
        if [&state.update_tried, &state.update_told].contains(&&version) || !awake::now() || !quiet() {
            return false;
        }
        state.update_told = version;
        if let Err(e) = state.save(&self.data) {
            eprintln!("lumbak: that the user was told of an update wasn't saved: {e}");
        }
        true
    }

    /// See whether one waits, and `ask` the channel, on a thread that ends with it.
    fn look(&mut self, ask: bool, by_hand: bool, chosen: &Settings, state: &State) {
        if self.busy {
            return;
        }
        (self.busy, self.looked) = (true, true);
        if ask {
            self.asked = now();
            *NEWS.lock().unwrap() = News::Looking;
        }
        let (data, channel, tried, before) = (self.data.clone(), chosen.update_channel, state.update_tried.clone(), state.update_asked);
        std::thread::spawn(move || {
            let (news, answered) = look(&data, channel, &tried, by_hand, ask, before);
            *BROUGHT.lock().unwrap() = Some((channel, news, answered));
            post(WM_UPDATE);
        });
    }

    /// The user chose another channel: what is known is of the other one.
    pub fn turned(&mut self, chosen: &Settings, state: &State) {
        if self.awake {
            self.look(true, false, chosen, state);
        }
    }

    /// `WM_UPDATE`: the button in the settings was pressed, or a look is over. Whether this process has to end now.
    pub fn heard(&mut self, pressed: bool, chosen: &Settings, state: &mut State) -> bool {
        if pressed {
            let ready = matches!(*NEWS.lock().unwrap(), News::Ready(_));
            return match (self.awake, ready) {
                (false, _) => {
                    eprintln!("this copy doesn't update itself");
                    false
                }
                (true, true) => self.leave(),
                (true, false) => {
                    self.look(true, true, chosen, state);
                    false
                }
            };
        }
        let Some((channel, news, answered)) = BROUGHT.lock().unwrap().take() else { return false };
        self.busy = false;
        // (It was asked for the channel there was before.)
        if channel != chosen.update_channel {
            self.look(true, false, chosen, state);
            return false;
        }
        *NEWS.lock().unwrap() = news;
        if answered {
            state.update_asked = now();
            if let Err(e) = state.save(&self.data) {
                eprintln!("lumbak: when it looked for updates wasn't saved: {e}");
            }
        }
        false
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
                *NEWS.lock().unwrap() = News::Trouble(Trouble::Disk);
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
    let get = |url: &str, most: usize| platform::fetch(url, most, if url == BASE || url.ends_with(".toml") { FEED_TIME } else { FILE_TIME });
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
    let get = |url: &str, most: usize| {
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

/// The button of the settings: the loop hears of it.
pub fn press() {
    unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_UPDATE, WPARAM(1), LPARAM(0)) };
}

/// And the one that restarts it.
pub fn restart() {
    unsafe { _ = PostThreadMessageW(MAIN.load(Relaxed), WM_UPDATE, WPARAM(RESTART), LPARAM(0)) };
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

/// What the settings say: the line, its button, and whether that does anything now.
pub fn told() -> (String, &'static str, bool) {
    tell(*NEWS.lock().unwrap())
}

fn tell(news: News) -> (String, &'static str, bool) {
    let look = say("Look now", "Buscar ahora");
    match news {
        News::Unpublished => (say("No updates published yet", "Aún no hay actualizaciones publicadas").into(), look, false),
        News::Unasked => (say("Not looked yet", "Aún no se ha buscado").into(), look, true),
        News::Looking => (say("Looking…", "Buscando…").into(), look, false),
        News::Newest(then) => (format!("{} {}", say("Up to date, looked at", "Al día, buscado a las"), clock(then)), look, true),
        News::Ready(version) => (say(format!("Version {version} is ready"), format!("La versión {version} está lista")), yes(), true),
        News::Refused(version) => (say(format!("Version {version} did not run here"), format!("La versión {version} no funcionó aquí")), look, true),
        News::Trouble(trouble) => {
            let why = match trouble {
                Trouble::Unreachable => say("no answer", "sin respuesta").to_string(),
                Trouble::Answer(status) => say(format!("the server says {status}"), format!("el servidor dice {status}")),
                Trouble::Feed => say("the answer makes no sense", "la respuesta no se entiende").into(),
                Trouble::File => say("the file is not the signed one", "el archivo no es el firmado").into(),
                Trouble::Disk => say("the file can't be saved", "no se puede guardar el archivo").into(),
            };
            (format!("{}: {why}", say("Could not look", "No se pudo buscar")), look, true)
        }
    }
}

/// The time of the user's clock then; with the day before it, if it was another.
fn clock(then: i64) -> String {
    let (at, today) = (crate::lang::local(then), unsafe { GetLocalTime() });
    let time = format!("{:02}:{:02}", at.wHour, at.wMinute);
    if (at.wYear, at.wMonth, at.wDay) == (today.wYear, today.wMonth, today.wDay) { time } else { format!("{time} ({}-{:02}-{:02})", at.wYear, at.wMonth, at.wDay) }
}

/// The longest there is to say of each kind.
#[cfg(test)]
pub fn all_told() -> Vec<(String, &'static str, bool)> {
    let version = Version::parse("10.20.30-nightly.12345").unwrap();
    let troubles = [Trouble::Unreachable, Trouble::Answer(503), Trouble::Feed, Trouble::File, Trouble::Disk].map(News::Trouble);
    let rest = [News::Unpublished, News::Unasked, News::Looking, News::Newest(1), News::Ready(version), News::Refused(version)];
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
