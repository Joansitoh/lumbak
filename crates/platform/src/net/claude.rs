//! Claude Code, the program, run and asked: who is signed in, and how much is used of the plan.
//!
//! **Why this way.** Anthropic's terms don't let an app use the sign-in of a subscriber. So lumbak has none: it never opens, reads,
//! copies nor lists what Claude Code keeps, neither the user's (`~/.claude`) nor what is in the folders below, and asks Anthropic
//! nothing itself. The official program, as it comes, is asked for its own `/usage`, and only what it answers is read.
//!
//! The first account is the one the user has in their terminal, and lumbak never signs it in nor out. The others, 2 to 9, are signed
//! in from here with the program's own `auth login`, each with a folder of its own in lumbak's (`CLAUDE_CONFIG_DIR`, which is how
//! its makers have several accounts).
//!
//! What it says, whose the account is and where its folder is go nowhere but to who asks: not to stderr, nor into a panic. All here
//! blocks: on a thread of its own. (How a sign-in is ended, a program heard and a folder deleted is `crate::antigravity`'s too.)
use lumbak_core::held;
use crate::ai::now;
use crate::brain::{self, Halt};
use crate::install::linked;
use lumbak_core::ai::{ACCOUNTS, Account, Fail, Got, Usage, claude_desktop, claude_status, claude_usage, claude_version};
use lumbak_core::mail::Secret;
use std::ffi::OsStr;
use std::fs;
use std::io::{Read, Write};
use std::os::windows::{ffi::OsStrExt, io::AsRawHandle, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Duration;
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::JobObjects::*;
use windows::Win32::System::Threading::{
    BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
};
use windows::core::{Owned, PWSTR};

/// How long it has to say how much is used (some 5 s, and the first time 17), and to say anything else.
const USAGE: Duration = Duration::from_secs(60);
const SOON: Duration = Duration::from_secs(10);
/// And the person, to sign in in their browser.
pub(crate) const SIGN_IN: Duration = Duration::from_secs(5 * 60);
/// The most that is heard of what it says; and of what its desktop app writes down.
const SAID: u64 = 1 << 20;
const FILE: u64 = 8 << 20;

/// `<lumbak's data>\claude`.
static OURS: OnceLock<PathBuf> = OnceLock::new();
/// One of it at a time; but for a sign-in, which waits for a person.
static TURN: Mutex<()> = Mutex::new(());

/// Where lumbak keeps what is its own: before anything else here, once.
pub fn keeps_in(data: &Path) {
    if let Ok(data) = std::path::absolute(data) {
        _ = OURS.set(data.join("claude"));
    }
}

fn turn() -> MutexGuard<'static, ()> {
    held(&TURN)
}

/// Claude Code on this PC, and which version it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Program {
    Missing,
    /// It has to be updated: that one can't be asked.
    Old(String),
    Ready(String),
}

pub fn program() -> Program {
    let _turn = turn();
    Code::here().map_or(Program::Missing, |code| code.version().map_or(Program::Old(String::new()), |(version, asks)| if asks { Program::Ready(version) } else { Program::Old(version) }))
}

/// Whose that account is, or why there is none to ask of.
pub fn signed(number: u8) -> (Account, Option<Fail>) {
    let _turn = turn();
    match Code::here() {
        Some(code) => code.status(number),
        None => (Account::default(), desktop(number).err()),
    }
}

/// How much is used of that account's plan.
pub fn ask(number: u8) -> Usage {
    let _turn = turn();
    match Code::here() {
        Some(code) => code.ask(number),
        None => match desktop(number) {
            Ok(limits) => Usage { account: Account::default(), limits, fail: None },
            Err(fail) => Usage::failed(Account::default(), fail),
        },
    }
}

/// How a sign-in ended, if it wasn't well.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// By [`Stop::stop`].
    Cancelled,
    /// By itself, with nobody signed in.
    Closed,
    /// It couldn't begin: there is no such program, or it is an old one.
    Failed,
    /// The code that was given isn't that of its page.
    Code,
    /// Nobody signed in in five minutes.
    Late,
}

/// What ends a sign-in, from any thread; and what takes the code its page gives, while it is waited for.
pub struct Stop(Halt, Mutex<Option<ChildStdin>>);

impl Stop {
    pub fn new() -> Option<Stop> {
        Some(Stop(Halt::new().ok()?, Mutex::new(None)))
    }

    /// The code is handed to the program, and nothing of it is left here. False: nobody waits for one.
    pub fn give(&self, code: &str) -> bool {
        let line = Secret::new([code, "\n"].concat());
        held(&self.1).as_mut().is_some_and(|to| to.write_all(line.text().as_bytes()).and_then(|()| to.flush()).is_ok())
    }

    pub(crate) fn halt(&self) -> &Halt {
        &self.0
    }

    pub(crate) fn takes(&self, to: Option<ChildStdin>) {
        *held(&self.1) = to;
    }

    pub(crate) fn done(&self) {
        self.takes(None);
    }

    pub fn stopped(&self) -> bool {
        !self.0.live()
    }

    /// Claude Code ends, and not the browser: it may be the user's own, with all they had in it, and begun from there.
    pub fn stop(&self) {
        self.0.close();
        end(&self.0);
    }
}

/// Sign in to that account (2 to 9) in the user's browser. Whose it is, once somebody has.
pub fn sign_in(number: u8, stop: &Stop) -> Result<Account, Ended> {
    Code::here().ok_or(Ended::Failed)?.sign_in(number, stop, SIGN_IN)
}

/// That account (2 to 9) is signed out, and its folder is gone. False if something of it is left.
pub fn sign_out(number: u8) -> bool {
    let _turn = turn();
    let Some(ours) = OURS.get() else { return true };
    if let Some(code) = Code::here() {
        code.sign_out(number);
    }
    delete(ours, number)
}

/// The program, and lumbak's folder for the accounts that are signed in from it.
struct Code {
    exe: PathBuf,
    ours: PathBuf,
}

impl Code {
    fn here() -> Option<Code> {
        Some(Code { exe: brain::find("claude")?, ours: OURS.get()?.clone() })
    }

    /// The program for that account, to be told what to do. None: it has no folder to go by.
    fn command(&self, number: u8) -> Option<Command> {
        // (An empty one: what it reads of the folder it is in isn't anybody's.)
        let empty = self.ours.join("empty");
        if linked(&self.ours) || linked(&empty) {
            return None;
        }
        fs::create_dir_all(&empty).ok()?;
        let mut command = Command::new(&self.exe);
        for (name, _) in std::env::vars_os().filter(|(name, _)| theirs(name, number == 1)) {
            command.env_remove(name);
        }
        if number != 1 {
            command.env("CLAUDE_CONFIG_DIR", folder(&self.ours, number)?);
        }
        // (An npm one is a script, which must not find another's `node` in the folder it is in.)
        command.env("NoDefaultCurrentDirectoryInExePath", "1").current_dir(empty).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0 | BELOW_NORMAL_PRIORITY_CLASS.0);
        Some(command)
    }

    /// What it says to that, whether or not it says that it went well. Nothing is left of it afterwards.
    fn says(&self, number: u8, args: &[&str], within: Duration) -> Result<String, Fail> {
        let mut command = self.command(number).ok_or(Fail::Unexpected)?;
        command.args(args).env("DISABLE_AUTOUPDATER", "1").stdin(Stdio::null()).stdout(Stdio::piped());
        said(&mut command, within).ok_or(Fail::Unexpected)
    }

    fn version(&self) -> Option<(String, bool)> {
        claude_version(&self.says(1, &["--version"], SOON).ok()?)
    }

    fn status(&self, number: u8) -> (Account, Option<Fail>) {
        if number != 1 && !folder(&self.ours, number).is_some_and(|folder| folder.is_dir()) {
            return (Account::default(), Some(Fail::SignedOut));
        }
        match self.version() {
            Some((_, true)) => {}
            Some((_, false)) => return (Account::default(), Some(Fail::Old)),
            None => return (Account::default(), Some(Fail::Unexpected)),
        }
        match self.says(number, &["auth", "status"], SOON) {
            Ok(said) => claude_status(&said),
            Err(fail) => (Account::default(), Some(fail)),
        }
    }

    fn ask(&self, number: u8) -> Usage {
        let (account, fail) = self.status(number);
        if let Some(fail) = fail {
            return Usage::failed(account, fail);
        }
        // (With nothing of the user's own: no hooks, servers, plugins nor settings, and nothing written of a talk that isn't one.)
        const ARGS: [&str; 10] = ["--safe-mode", "--strict-mcp-config", "--setting-sources", "", "--no-session-persistence", "-p", "/usage", "--output-format", "stream-json", "--verbose"];
        match self.says(number, &ARGS, USAGE).and_then(|said| claude_usage(&said, !account.plan.is_empty())) {
            Ok(limits) => Usage { account, limits, fail: None },
            Err(fail) => Usage::failed(account, fail),
        }
    }

    fn sign_in(&self, number: u8, stop: &Stop, within: Duration) -> Result<Account, Ended> {
        let halt = &stop.0;
        let folder = folder(&self.ours, number).ok_or(Ended::Failed)?;
        let new = {
            let _turn = turn();
            if !matches!(self.version(), Some((_, true))) {
                return Err(Ended::Failed);
            }
            let new = !folder.exists();
            fs::create_dir_all(&folder).map_err(|_| Ended::Failed)?;
            new
        };
        let came = self.signs_in(number, halt, within).and_then(|()| {
            let _turn = turn();
            match self.status(number) {
                _ if !halt.live() => Err(Ended::Cancelled),
                (_, Some(Fail::SignedOut)) => Err(Ended::Closed),
                (account, _) => Ok(account),
            }
        });
        if came.is_err() && new {
            let _turn = turn();
            delete(&self.ours, number);
        }
        came
    }

    /// The program's own sign-in, until it ends or is ended.
    fn signs_in(&self, number: u8, halt: &Halt, within: Duration) -> Result<(), Ended> {
        let mut command = self.command(number).ok_or(Ended::Failed)?;
        // (It would take a code from its input, and it is held open so that it doesn't take its end for one. What it says isn't heard.)
        command.args(["auth", "login"]).stdin(Stdio::piped()).stdout(Stdio::null());
        let child = brain::start(&mut command, halt);
        let ended = match child {
            None if halt.live() => Err(Ended::Failed),
            None => Err(Ended::Cancelled),
            Some(mut child) => {
                let ended = ends(&child, within);
                match child.try_wait() {
                    _ if !halt.live() => Err(Ended::Cancelled),
                    _ if !ended => Err(Ended::Late),
                    Ok(Some(how)) if how.success() => Ok(()),
                    _ => Err(Ended::Closed),
                }
            }
        };
        end(halt);
        release(halt);
        ended
    }

    fn sign_out(&self, number: u8) {
        // (With no folder there is nobody to sign out.)
        if number != 1 && folder(&self.ours, number).is_some_and(|folder| folder.is_dir()) && matches!(self.version(), Some((_, true))) {
            _ = self.says(number, &["auth", "logout"], SOON);
        }
    }
}

/// Whether that variable stays out of what is run: what a Claude Code that started us told its own; and, for an account of
/// lumbak's, all that says who the user is and where it is kept. (Where the user has Git's shell isn't that: without it an old one doesn't start.)
fn theirs(name: &OsStr, first: bool) -> bool {
    let name = name.to_string_lossy().to_ascii_uppercase();
    name != "CLAUDE_CODE_GIT_BASH_PATH" && (name == "CLAUDECODE" || name.starts_with("CLAUDE_CODE_") || !first && (name.starts_with("CLAUDE_") || name.starts_with("ANTHROPIC_")))
}

/// All that a program says until it ends. None: it doesn't in that time, says too much, or can't be run. It and all it started are
/// gone afterwards.
pub(crate) fn said(command: &mut Command, within: Duration) -> Option<String> {
    let halt = Arc::new(Halt::new().ok()?);
    let mut child = brain::start(command, &halt)?;
    let (from, too_much) = (child.stdout.take()?, halt.clone());
    let (send, all) = sync_channel(1);
    std::thread::Builder::new().spawn(move || {
        let mut said = Vec::new();
        let whole = from.take(SAID + 1).read_to_end(&mut said).is_ok() && said.len() as u64 <= SAID;
        if !whole {
            too_much.stop();
        }
        _ = send.send(whole.then_some(said));
    }).ok()?;
    let ended = ends(&child, within);
    // (Whatever it left running has the other end of what is read.)
    halt.stop();
    let said = all.recv_timeout(Duration::from_secs(2)).ok().flatten()?;
    ended.then(|| String::from_utf8_lossy(&said).into_owned())
}

/// It ends by itself in that time.
fn ends(child: &Child, within: Duration) -> bool {
    unsafe { WaitForSingleObject(HANDLE(child.as_raw_handle()), within.as_millis() as u32) == WAIT_OBJECT_0 }
}

/// Of what a sign-in started, what is Claude Code's ends. (It has the browser opened, which isn't.)
fn end(halt: &Halt) {
    for process in running(halt) {
        unsafe {
            let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE, false, process) else { continue };
            let process = Owned::new(process);
            // (A number may be another's by now.)
            if halt.has(*process) && image(*process).is_some_and(|name| ["claude.exe", "node.exe", "cmd.exe"].contains(&&*name)) {
                _ = TerminateProcess(*process, 1);
            }
        }
    }
}

/// The file it is run from, by its name.
fn image(process: HANDLE) -> Option<String> {
    let (mut path, mut long) = ([0u16; 1024], 1024);
    unsafe { QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut long) }.ok()?;
    let path = String::from_utf16_lossy(path.get(..long as usize)?);
    Some(path.rsplit('\\').next()?.to_ascii_lowercase())
}

/// The processes of that job.
fn running(halt: &Halt) -> Vec<u32> {
    // (Its list, with room for more than a sign-in ever has: a head of two numbers, and one for each.)
    let mut list = [0usize; 1 + 128];
    let size = size_of_val(&list) as u32;
    if unsafe { QueryInformationJobObject(Some(*halt.job), JobObjectBasicProcessIdList, list.as_mut_ptr().cast(), size, None) }.is_err() {
        return Vec::new();
    }
    let many = (list[0] >> 32).min(list.len() - 1);
    list[1..=many].iter().map(|id| *id as u32).collect()
}

/// What is left in that job goes on without it.
// ponytail: until the sign-in is over a browser it had started goes with lumbak, if lumbak ends meanwhile. By a job of the browser's
// own, if anybody is seen to lose one.
fn release(halt: &Halt) {
    let how = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    unsafe { _ = SetInformationJobObject(*halt.job, JobObjectExtendedLimitInformation, (&raw const how).cast(), size_of_val(&how) as u32) };
}

// ---- The folders of lumbak's own accounts

/// That account's folder: only of one that is lumbak's, and only where it is.
pub(crate) fn folder(ours: &Path, number: u8) -> Option<PathBuf> {
    let at = ours.join(number.to_string());
    ((2..=ACCOUNTS).contains(&number) && ours.is_absolute() && !linked(ours) && !linked(&at)).then_some(at)
}

/// That account's folder goes, with all that is in it, and nothing that a link in it leads to. True: there is none any more.
pub(crate) fn delete(ours: &Path, number: u8) -> bool {
    if !(2..=ACCOUNTS).contains(&number) || !ours.is_absolute() || linked(ours) {
        return false;
    }
    let at = ours.join(number.to_string());
    // (What was signed out a moment ago may still be letting go of a file.)
    for again in 0..5 {
        if again > 0 {
            std::thread::sleep(Duration::from_millis(200));
        }
        // (A link in its place goes alone; and the library's own takes one it finds inside for what it is.)
        _ = if linked(&at) { fs::remove_dir(&at) } else { fs::remove_dir_all(&at) };
        if fs::symlink_metadata(&at).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
            return true;
        }
    }
    false
}

/// All the sign-ins made from here go, with the folder they are in if nothing else is. (Of what lumbak leaves on the PC they are
/// what opens an account.) True: there is none any more.
pub fn delete_all(ours: &Path) -> bool {
    if fs::symlink_metadata(ours).is_err() {
        return true;
    }
    let gone = (2..=ACCOUNTS).filter(|number| !delete(ours, *number)).count() == 0;
    if !linked(ours) {
        _ = fs::remove_dir(ours.join("empty"));
        _ = fs::remove_dir(ours);
    }
    gone
}

// ---- Without Claude Code

/// What the desktop app wrote down of the first account's use.
fn desktop(number: u8) -> Got {
    let of = |name| std::env::var_os(name).map(PathBuf::from).filter(|folder| folder.is_absolute());
    let file = (number == 1).then(|| written(of("APPDATA"), of("LOCALAPPDATA"))).flatten().ok_or(Fail::SignedOut)?;
    let mut all = String::new();
    let whole = fs::File::open(file).and_then(|file| file.take(FILE + 1).read_to_string(&mut all));
    if whole.is_err() || all.len() as u64 > FILE { Err(Fail::Unexpected) } else { claude_desktop(&all, now()) }
}

/// The newest of that file, which is where the app was installed from says. Nothing else of the app's is looked at.
fn written(roaming: Option<PathBuf>, local: Option<PathBuf>) -> Option<PathBuf> {
    let inside = |folder: PathBuf| fs::read_dir(folder).into_iter().flatten().flatten();
    let mut folders: Vec<PathBuf> = roaming.into_iter().map(|roaming| roaming.join("Claude")).collect();
    if let Some(local) = local {
        folders.extend(inside(local.join("Claude-Data")).map(|of| of.path()));
        let app = |name: &OsStr| name.encode_wide().zip("Claude_".encode_utf16()).filter(|(a, b)| a == b).count() == 7;
        folders.extend(inside(local.join("Packages")).filter(|of| app(&of.file_name())).map(|of| of.path().join(r"LocalCache\Roaming\Claude")));
    }
    let files = folders.into_iter().map(|folder| folder.join("plan-usage-history.json"));
    files.filter_map(|file| Some((file.metadata().ok().filter(|of| of.is_file())?.modified().ok()?, file))).max().map(|(_, file)| file)
}

/// (A made-up Claude Code, that is a script; and folders of the tests' own. The real one is never run, nor looked for.)
#[cfg(test)]
mod tests;
