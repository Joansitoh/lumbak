//! Antigravity's command line, `agy`, run for the accounts that are signed in to from here: the sign-in, how much is used, and
//! Lumbi. The first account is the program's own, and is only read (`crate::ai`): for it nothing is ever run.
//!
//! **Why it is run as it is.** By itself `agy` takes the sign-in there is in Windows' vault, and writes over it: once that changed the
//! account of somebody who only wanted to see their numbers. So it is always told, with no way here to run it otherwise ([`dress`]):
//! - that its home is a folder of lumbak's, one for each account; and so are the folders Windows gives a user's programs;
//! - that it keeps its sign-in in a file of that home, and not in the vault;
//! - that there is nobody at this screen, as in a session from afar: it prints a link and waits for the code its page gives, and
//!   opens no browser of its own.
//!
//! One of before it could be told the second isn't run at all: the name of it is looked for in the program's own file (`knows`).
//!
//! The sign-in's file is the program's: lumbak looks whether it is there, and never opens it nor copies it. An account is left by deleting its
//! folder: the program isn't told, since nothing says that its own way out keeps to the file. What it says, the link and the code go
//! nowhere: not to stderr, nor into a panic. All here blocks: on a thread of its own.
use crate::brain;
use crate::claude::{Ended, SIGN_IN, Stop, delete, folder, said, turn_of};
use crate::wins;
use lumbak_core::ai::{Account, Fail, Usage, antigravity_page, antigravity_usage};
use std::ffi::OsStr;
use std::fs;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};
use windows::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};

/// How long it may take to say how much is used.
const USAGE: Duration = Duration::from_secs(60);
/// From one look at a sign-in to the next.
const LOOK: Duration = Duration::from_millis(100);
/// The most that is heard of a sign-in.
const SAID: usize = 1 << 20;
/// Where it keeps its sign-in, in its home.
const TOKEN: &str = ".gemini/antigravity-cli/antigravity-oauth-token";

/// What tells it to keep its sign-in in that file, and not in Windows' vault.
const IN_A_FILE: &str = "AGY_CLI_FORCE_FILE_TOKEN_STORAGE";

/// `<lumbak's data>\antigravity`.
static OURS: OnceLock<PathBuf> = OnceLock::new();
static TURN: Mutex<()> = Mutex::new(());
/// The account of lumbak's that Lumbi goes by; 0, none.
static LUMBIS: AtomicU8 = AtomicU8::new(0);

/// Where lumbak keeps what is its own: before anything else here, once.
pub fn keeps_in(data: &Path) {
    if let Ok(data) = std::path::absolute(data) {
        _ = OURS.set(data.join("antigravity"));
    }
}

/// It is on this PC.
pub fn there() -> bool {
    brain::find("agy").is_some()
}

/// Whether somebody is signed in to that account of lumbak's. (Who, only the program knows.)
pub fn signed(number: u8) -> Option<Fail> {
    (!OURS.get().is_some_and(|ours| kept(ours, number).is_some())).then_some(Fail::SignedOut)
}

/// How much is used of the plan of that account of lumbak's.
pub fn ask(number: u8) -> Usage {
    let _turn = turn_of(&TURN);
    match Own::here() {
        Some(own) => own.ask(number),
        None => Usage::failed(Account::default(), Fail::SignedOut),
    }
}

/// Sign in to that account (2 to 9) in the person's browser. `opened`: its page is there, and the code it gives is waited for by
/// [`Stop::give`].
pub fn sign_in(number: u8, stop: &Stop, opened: &dyn Fn()) -> Result<(), Ended> {
    Own::here().ok_or(Ended::Failed)?.sign_in(number, stop, SIGN_IN, &|page| {
        wins::launch(page);
        opened();
    })
}

/// That account (2 to 9) is gone from this PC, with its folder. False if something of it is left.
pub fn sign_out(number: u8) -> bool {
    let _turn = turn_of(&TURN);
    OURS.get().is_none_or(|ours| delete(ours, number))
}

/// Lumbi goes by that account from now on, or by none.
pub fn lumbis(number: Option<u8>) {
    LUMBIS.store(number.unwrap_or(0), Relaxed);
}

/// Its home, if somebody is signed in to it.
pub(crate) fn for_lumbi() -> Option<PathBuf> {
    kept(OURS.get()?, LUMBIS.load(Relaxed))
}

/// The home of that account of lumbak's, with a sign-in in it.
fn kept(ours: &Path, number: u8) -> Option<PathBuf> {
    folder(ours, number).filter(|home| home.join(TOKEN).metadata().is_ok_and(|of| of.is_file() && of.len() > 0))
}

/// It is run with that home and no other. False: the home can't be made, or it is one of before it could be told to leave the vault
/// alone; and it must not be run.
#[must_use]
pub(crate) fn dress(command: &mut Command, home: &Path) -> bool {
    if !knows(Path::new(command.get_program())) {
        return false;
    }
    for (name, _) in std::env::vars_os().filter(|(name, _)| theirs(name)) {
        command.env_remove(name);
    }
    command.env("USERPROFILE", home).env("HOME", home);
    for (name, at) in [("APPDATA", "AppData/Roaming"), ("LOCALAPPDATA", "AppData/Local"), ("TEMP", "AppData/Local/Temp"), ("TMP", "AppData/Local/Temp")] {
        let at = home.join(at);
        if fs::create_dir_all(&at).is_err() {
            return false;
        }
        command.env(name, at);
    }
    command.envs([("SSH_CONNECTION", "127.0.0.1 0 127.0.0.1 0"), (IN_A_FILE, "1"), ("AGY_CLI_DISABLE_AUTO_UPDATE", "true"), ("NoDefaultCurrentDirectoryInExePath", "1")]);
    true
}

/// That program knows of [`IN_A_FILE`]: the name is in its own file, which is all that can be known without running it. (It has 300 MB:
/// 0.3 s, and once for each version of it.)
fn knows(exe: &Path) -> bool {
    static LAST: Mutex<Option<(PathBuf, u64, SystemTime)>> = Mutex::new(None);
    let Some(now) = exe.metadata().ok().and_then(|of| Some((exe.to_path_buf(), of.len(), of.modified().ok()?))) else { return false };
    let mut last = turn_of(&LAST);
    if last.as_ref() == Some(&now) {
        return true;
    }
    let knows = fs::File::open(exe).is_ok_and(|file| has(file, IN_A_FILE.as_bytes()));
    if knows {
        *last = Some(now);
    }
    knows
}

/// Those bytes are in it, one after another.
fn has(mut from: impl Read, what: &[u8]) -> bool {
    let (mut some, mut kept) = (vec![0; 1 << 20], 0);
    while let Ok(n @ 1..) = from.read(&mut some[kept..]) {
        let all = kept + n;
        if some[..all].windows(what.len()).any(|at| at == what) {
            return true;
        }
        // (It may be cut in two by the end of what was read.)
        let from = all.saturating_sub(what.len() - 1);
        some.copy_within(from..all, 0);
        kept = all - from;
    }
    false
}

/// Whether that variable stays out of what is run: all that could say who the person is, or where their own things are.
fn theirs(name: &OsStr) -> bool {
    let name = name.to_string_lossy().to_ascii_uppercase();
    ["HOMEDRIVE", "HOMEPATH"].contains(&&*name) || ["AGY_", "ANTIGRAVITY_", "GEMINI_", "GOOGLE_", "CLOUDSDK_", "XDG_"].iter().any(|of| name.starts_with(of))
}

/// The program, and lumbak's folder for the accounts that are signed in from it.
struct Own {
    exe: PathBuf,
    ours: PathBuf,
}

impl Own {
    fn here() -> Option<Own> {
        Some(Own { exe: brain::find("agy")?, ours: OURS.get()?.clone() })
    }

    fn command(&self, home: &Path) -> Option<Command> {
        let mut command = Command::new(&self.exe);
        dress(&mut command, home).then_some(())?;
        command.current_dir(home).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0 | BELOW_NORMAL_PRIORITY_CLASS.0);
        Some(command)
    }

    fn ask(&self, number: u8) -> Usage {
        let failed = |fail| Usage::failed(Account::default(), fail);
        // (With nobody in, it isn't run: it could want to sign them in.)
        let Some(home) = kept(&self.ours, number) else { return failed(Fail::SignedOut) };
        let told = self.command(&home).and_then(|mut command| said(command.args(["usage", "--json"]), USAGE)).ok_or(Fail::Unexpected);
        match told.and_then(|told| antigravity_usage(&told)) {
            Ok(limits) => Usage { account: Account::default(), limits, fail: None },
            Err(fail) => failed(fail),
        }
    }

    fn sign_in(&self, number: u8, stop: &Stop, within: Duration, open: &dyn Fn(&str)) -> Result<(), Ended> {
        let home = folder(&self.ours, number).ok_or(Ended::Failed)?;
        let new = !home.exists();
        fs::create_dir_all(&home).map_err(|_| Ended::Failed)?;
        let halt = stop.halt();
        let came = self.signs_in(&home, stop, within, open);
        // (All of it goes: the browser isn't among what it started, but of ours.)
        let cancelled = !halt.live();
        halt.stop();
        stop.done();
        let came = match came {
            _ if cancelled => Err(Ended::Cancelled),
            Ok(()) if kept(&self.ours, number).is_none() => Err(Ended::Closed),
            came => came,
        };
        if came.is_err() && new {
            delete(&self.ours, number);
        }
        came
    }

    /// The program's own sign-in, until it ends or is ended.
    fn signs_in(&self, home: &Path, stop: &Stop, within: Duration, open: &dyn Fn(&str)) -> Result<(), Ended> {
        let mut command = self.command(home).ok_or(Ended::Failed)?;
        command.args(["acp", "--login"]).stdin(Stdio::piped()).stderr(Stdio::piped());
        let mut child = brain::start(&mut command, stop.halt()).ok_or(Ended::Failed)?;
        let heard = Arc::new(Mutex::new(Vec::new()));
        listen(child.stdout.take(), &heard);
        listen(child.stderr.take(), &heard);
        stop.takes(child.stdin.take());
        let words = || String::from_utf8_lossy(&turn_of(&heard)).into_owned();
        // (What it says of a code that isn't its page's.)
        let refused = || words().contains("invalid_grant");
        let (until, mut opened) = (Instant::now() + within, false);
        while stop.halt().live() {
            if !opened && let Some(page) = antigravity_page(&words()) {
                opened = true;
                open(&page);
            }
            match over(&mut child) {
                Some(true) => return Ok(()),
                Some(false) => {
                    // (Its last words may still be on their way.)
                    std::thread::sleep(LOOK);
                    return Err(if refused() { Ended::Code } else { Ended::Closed });
                }
                None if refused() => return Err(Ended::Code),
                None if Instant::now() >= until => return Err(Ended::Late),
                None => std::thread::sleep(LOOK),
            }
        }
        Err(Ended::Cancelled)
    }
}

/// Whether it ended, and well.
fn over(child: &mut Child) -> Option<bool> {
    match child.try_wait() {
        Ok(how) => how.map(|how| how.success()),
        Err(_) => Some(false),
    }
}

/// What it prints, as it comes. (Its thread ends with the program, which is in a job that ends with the sign-in.)
fn listen(from: Option<impl Read + Send + 'static>, to: &Arc<Mutex<Vec<u8>>>) {
    let (Some(mut from), to) = (from, to.clone()) else { return };
    _ = std::thread::Builder::new().spawn(move || {
        let mut some = [0; 4096];
        while let Ok(n @ 1..) = from.read(&mut some) {
            let mut all = turn_of(&to);
            // (More than that is no sign-in: it is read, so that it doesn't wait for us, and not kept.)
            if all.len() < SAID { all.extend_from_slice(&some[..n]); }
        }
    });
}

/// (A made-up `agy`, that is a script, and folders of the tests' own. The real one is never run, nor looked for; nor is a page opened.)
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Temp(PathBuf);

    impl Temp {
        fn new(name: &str) -> Temp {
            let at = std::env::temp_dir().join(format!("lumbak2-agy-{}-{name}", std::process::id()));
            _ = fs::remove_dir_all(&at);
            fs::create_dir_all(&at).unwrap();
            Temp(at)
        }

        /// One that writes down what it is told, and does that.
        fn agy(&self, does: &str) -> Own {
            let exe = self.0.join("agy.cmd");
            fs::write(&exe, format!("@echo off\r\nrem {IN_A_FILE}\r\necho %*>>\"%~dp0asked\"\r\n{}\r\n", does.replace('\n', "\r\n"))).unwrap();
            Own { exe, ours: self.0.join("antigravity") }
        }

        fn asked(&self) -> Vec<String> {
            fs::read_to_string(self.0.join("asked")).unwrap_or_default().lines().map(|line| line.trim().to_string()).collect()
        }

        /// Somebody is signed in to that one.
        fn with(self, number: u8) -> Temp {
            let file = self.0.join(format!("antigravity/{number}")).join(TOKEN);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "made up").unwrap();
            self
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            _ = fs::remove_dir_all(&self.0);
        }
    }

    const PAGE: &str = "https://accounts.google.com/o/oauth2/auth?state=made-up";
    /// It says its page, waits for a code, and signs in with the good one.
    const LOGIN: &str = r#"echo Open this page: 1>&2
echo https://accounts.google.com/o/oauth2/auth?state=made-up 1>&2
set /p code=Code:
if not "%code%"=="good" (echo oauth2: "invalid_grant"& exit /b 1)
md "%USERPROFILE%\.gemini\antigravity-cli"
echo x>"%USERPROFILE%\.gemini\antigravity-cli\antigravity-oauth-token""#;
    const LONG: Duration = Duration::from_secs(20);

    #[test]
    fn it_never_has_the_persons_own_home_nor_the_vault() {
        let temp = Temp::new("home");
        let home = temp.0.join("antigravity").join("3");
        let own = temp.agy("");
        let real: Vec<_> = ["USERPROFILE", "APPDATA", "LOCALAPPDATA"].iter().filter_map(std::env::var_os).collect();
        // As it is run here, and as Lumbi's program is.
        let mut lumbis = Command::new(&own.exe);
        assert!(dress(&mut lumbis, &home));
        for command in [&own.command(&home).unwrap(), &lumbis] {
            let told = |name: &str| command.get_envs().find(|(n, _)| n.eq_ignore_ascii_case(name)).and_then(|(_, value)| value).map(|v| v.to_os_string());
            for name in ["USERPROFILE", "HOME", "APPDATA", "LOCALAPPDATA", "TEMP", "TMP"] {
                let at = told(name).unwrap();
                assert!(Path::new(&at).starts_with(&home) && !real.contains(&at), "{name}");
            }
            assert_eq!(["AGY_CLI_FORCE_FILE_TOKEN_STORAGE", "AGY_CLI_DISABLE_AUTO_UPDATE"].map(told), [Some("1".into()), Some("true".into())]);
            assert!(told("SSH_CONNECTION").is_some());
        }
        let out = |name: &str| theirs(OsStr::new(name));
        assert!(["HOMEPATH", "HomeDrive", "GEMINI_API_KEY", "google_application_credentials", "AGY_X", "XDG_CONFIG_HOME"].iter().all(|name| out(name)) && !["PATH", "SystemRoot", "MY_GEMINI_X"].iter().any(|name| out(name)));
        // The first account is nobody's to run anything for.
        assert!(own.ask(1).fail == Some(Fail::SignedOut) && own.sign_in(1, &Stop::new().unwrap(), LONG, &|_| panic!("a page")) == Err(Ended::Failed) && temp.asked().is_empty());
    }

    /// One that doesn't know of the file would write in the vault: it isn't run for anything.
    #[test]
    fn one_that_would_go_to_the_vault_is_not_run() {
        let temp = Temp::new("old").with(2);
        let own = temp.agy("");
        let text = fs::read_to_string(&own.exe).unwrap().replace(IN_A_FILE, "AGY_CLI_FORCE_FILE");
        fs::write(&own.exe, text).unwrap();
        assert!(!dress(&mut Command::new(&own.exe), &own.ours.join("2")) && !dress(&mut Command::new(temp.0.join("none.exe")), &own.ours.join("2")));
        assert!(own.sign_in(3, &Stop::new().unwrap(), LONG, &|_| panic!("a page")) == Err(Ended::Failed) && own.ask(2).fail == Some(Fail::Unexpected) && temp.asked().is_empty());
        // Wherever it is in the program, though what is read ends in the middle of it.
        for before in [0, (1 << 20) - 5, 3 << 20] {
            let all = [vec![b'A'; before], IN_A_FILE.into(), b"more".to_vec()].concat();
            assert!(has(&all[..], IN_A_FILE.as_bytes()) && !has(&all[..before + 9], IN_A_FILE.as_bytes()));
        }
    }

    #[test]
    fn one_signs_in_by_the_page_and_its_code() {
        let temp = Temp::new("in");
        let own = temp.agy(LOGIN);
        let opened = RefCell::new(Vec::new());
        let sign = |code: &str| {
            let stop = Stop::new().unwrap();
            own.sign_in(2, &stop, LONG, &|page| {
                opened.borrow_mut().push(page.to_string());
                assert!(stop.give(code));
            })
        };
        assert_eq!((sign("bad"), temp.0.join("antigravity/2").exists()), (Err(Ended::Code), false));
        assert_eq!((sign("good"), kept(&own.ours, 2).is_some()), (Ok(()), true));
        // The one there was stays, however another try ends.
        assert!(sign("bad") == Err(Ended::Code) && kept(&own.ours, 2).is_some());
        assert!(*opened.borrow() == [PAGE; 3] && temp.asked() == ["acp --login"; 3]);
    }

    #[test]
    fn a_sign_in_ends_with_all_it_started() {
        let temp = Temp::new("ends");
        let at = temp.0.join("antigravity/2");
        let sign = |does: &str, within, stop: &Stop| temp.agy(does).sign_in(2, stop, Duration::from_millis(within), &|_| stop.stop());
        const FOREVER: &str = "ping -n 30 127.0.0.1 >nul";
        let since = Instant::now();
        assert!(sign(FOREVER, 400, &Stop::new().unwrap()) == Err(Ended::Late) && !at.exists());
        // The person leaves it with the page open; and what was cancelled doesn't begin again.
        let stop = Stop::new().unwrap();
        assert_eq!(sign(&format!("echo {PAGE}\n{FOREVER}"), 20_000, &stop), Err(Ended::Cancelled));
        assert!(!at.exists() && !stop.give("late") && sign(FOREVER, 20_000, &stop) == Err(Ended::Cancelled));
        assert!(since.elapsed() < Duration::from_secs(15));
        // It says that all went well, and nobody is in.
        assert!(sign("exit /b 0", 20_000, &Stop::new().unwrap()) == Err(Ended::Closed) && !at.exists());
    }

    #[test]
    fn what_is_used_is_asked_only_for_who_is_in() {
        let temp = Temp::new("usage").with(2);
        fs::write(temp.0.join("report"), r#"{"command":{"data":{"groups":[{"name":"Gemini Models","buckets":[{"window":"weekly","remaining_fraction":0.9}]}]}}}"#).unwrap();
        let own = temp.agy("type \"%~dp0report\"");
        let usage = own.ask(2);
        assert!(usage.fail.is_none() && usage.limits.len() == 1 && usage.limits[0].used.round() == 10.0);
        assert!(own.ask(3).fail == Some(Fail::SignedOut) && temp.asked() == ["usage --json"]);
        assert_eq!(temp.agy("echo Sign in first").ask(2).fail, Some(Fail::Unexpected));
        assert!(delete(&own.ours, 2) && kept(&own.ours, 2).is_none());
    }
}
