//! An administrator's windows, from the bar's side. The bar never is one, so Windows keeps it from acting on their windows
//! (UIPI) and from hearing the keys while one is in front. Where `wins` can't do a thing by itself, it is asked here of the
//! helper: the same program with an administrator's rights, no window, and next to nothing it can be asked (`helper`). It is
//! there only if the user wanted it, and put there by `setup`, with their consent.
//!
//! What is asked and by whom is `lumbak_core::admin`'s. Nothing here waits on the calling thread, and with no helper all is as if
//! this weren't here.
mod helper;
mod setup;

use crate::{autostart, install, programs, status, taskbar, wins};
use lumbak_core::admin::{ANSWER, Answer, Ask, Do, EXE, Role, Sid, folder, pipe, task};
use lumbak_core::keys::Wants;
use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::os::windows::ffi::OsStringExt;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Mutex, OnceLock, PoisonError, mpsc};
use std::time::{Duration, Instant};
use std::{env, fs, thread};
use windows::Win32::Foundation::{ERROR_CANCELLED, ERROR_PIPE_BUSY, HANDLE, HWND};
use windows::Win32::Security::{GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TOKEN_MANDATORY_LABEL, TOKEN_QUERY, TokenElevationTypeLimited, TokenIntegrityLevel};
use windows::Win32::Storage::FileSystem::SECURITY_IDENTIFICATION;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::SystemServices::SECURITY_MANDATORY_HIGH_RID;
use windows::Win32::System::Threading::{GetCurrentProcess, GetExitCodeProcess, INFINITE, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION, WaitForSingleObject};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{FOLDERID_ProgramFiles, KF_FLAG_DEFAULT, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, SHGetKnownFolderPath, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, WM_APP};
use windows::core::{BSTR, HSTRING, Owned, PCWSTR, w};

/// What the helper posts to the bar's thread: a key was pressed over an administrator's window, by its number
/// (`lumbak_core::admin::heard`).
pub const WM_KEY: u32 = WM_APP + 81;

/// Asked and not answered in this long, there is nobody.
const SOON: Duration = Duration::from_millis(300);

/// What the bar is told, on any thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// Something the user did to a window came to nothing, for it is an administrator's.
    Refused,
    /// The helper is there and answers.
    On,
    /// It answers, and is from before some of the keys wanted now: it hears the rest.
    Old,
    /// It is there and it is of no use: of another version, or it doesn't start.
    Stale,
    Off,
}

/// The helper is there, and this copy of the bar is one that uses it.
static ON: AtomicBool = AtomicBool::new(false);
static TELL: OnceLock<fn(News)> = OnceLock::new();
/// The keys the bar wants for itself.
static WANTS: Mutex<Wants> = Mutex::new(Wants { start: false, numbers: false, notes: false, quick: false, view: false, charms: false, tabs: false });
/// The one there is refused some of the keys.
static OLD: AtomicBool = AtomicBool::new(false);

fn tell(news: News) {
    if let Some(tell) = TELL.get() {
        tell(news);
    }
}

// ---- Who is who

fn user() -> Option<&'static Sid> {
    static USER: OnceLock<Option<Sid>> = OnceLock::new();
    USER.get_or_init(|| programs::sid().ok().and_then(|sid| Sid::parse(&sid))).as_ref()
}

/// The programs' folder, which only administrators write in. Asked of Windows, not of the variables: those are the user's to change.
fn programs_folder() -> windows::core::Result<PathBuf> {
    unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_ProgramFiles, KF_FLAG_DEFAULT, None)?;
        let folder = PathBuf::from(OsString::from_wide(path.as_wide()));
        CoTaskMemFree(Some(path.0.cast()));
        Ok(folder)
    }
}

/// The helper's file, whether it is there or not.
pub fn place() -> Option<PathBuf> {
    Some(folder(&programs_folder().ok()?, user()?).join(EXE))
}

/// The user wanted it, and it is there.
pub fn there() -> bool {
    place().is_some_and(|exe| exe.is_file())
}

/// This account is an administrator's, and this process isn't one: there is something to be given. (Any other account
/// would be asked for somebody else's password, for nothing.)
pub fn offered() -> bool {
    install::kind(unsafe { GetCurrentProcess() }) == Some(TokenElevationTypeLimited)
}

fn session_of(process: u32) -> Option<u32> {
    let mut session = 0;
    unsafe { ProcessIdToSessionId(process, &mut session) }.is_ok().then_some(session)
}

/// Whether Windows holds that process above any ordinary one. None: it won't say.
fn high(process: HANDLE) -> Option<bool> {
    // (The label and the number after it, which are 28 bytes.)
    let (mut token, mut about, mut long) = (HANDLE::default(), [0u64; 8], 0);
    unsafe {
        OpenProcessToken(process, TOKEN_QUERY, &mut token).ok()?;
        let token = Owned::new(token);
        GetTokenInformation(*token, TokenIntegrityLevel, Some(about.as_mut_ptr().cast()), size_of_val(&about) as u32, &mut long).ok()?;
        let sid = (*about.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
        let last = (*GetSidSubAuthorityCount(sid)).checked_sub(1)?;
        Some(*GetSidSubAuthority(sid, last as u32) >= SECURITY_MANDATORY_HIGH_RID as u32)
    }
}

fn high_window(h: HWND) -> bool {
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, wins::pid_of(h)).map(|p| Owned::new(p)) };
    process.ok().and_then(|p| high(*p)).unwrap_or(false)
}

// ---- Asking the helper

/// Sees whether there is a helper, and says so. From then on `tell` is told what there is to know. Only for the copy that is the taskbar.
pub fn begin(news: fn(News)) {
    _ = TELL.set(news);
    look();
}

/// It may be there now, or no more.
pub fn look() {
    thread::spawn(|| {
        ON.store(there(), SeqCst);
        if ON.load(SeqCst) { greet() } else { tell(News::Off) }
    });
}

/// These keys are the bar's from now on, over an administrator's window too.
pub fn keys(wants: Wants) {
    *WANTS.lock().unwrap_or_else(PoisonError::into_inner) = wants;
    others();
}

/// It wants others now: those, or the volume's (`keys::volume`).
pub(crate) fn others() {
    if ON.load(SeqCst) {
        thread::spawn(greet);
    }
}

fn greeting() -> Ask {
    let wants = *WANTS.lock().unwrap_or_else(PoisonError::into_inner);
    Ask::Keys(Wants { tabs: crate::keys::ours_are_tabs(), ..wants }, crate::keys::ours_is_volume())
}

fn greet() {
    // (Again if they are others by now: two of these at once could come to it the wrong way round.)
    loop {
        let asked = greeting();
        if ask(asked) != Some(Answer::Done) {
            return;
        }
        tell(if OLD.load(SeqCst) { News::Old } else { News::On });
        if greeting() == asked {
            return;
        }
    }
}

/// Windows refused the bar something of that window, which the user asked for: the helper does it, or it is said that it couldn't be.
pub(crate) fn instead(what: Do, window: isize) {
    if TELL.get().is_none() {
        return;
    }
    thread::spawn(move || {
        if ask(Ask::Act(what, window)) != Some(Answer::Done) {
            tell(News::Refused);
        }
    });
}

/// Asked of the helper, which is started if it isn't running. It may take two seconds: never on the loop's thread. One that
/// can't be made to answer isn't asked again.
fn ask(what: Ask) -> Option<Answer> {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    if !ON.load(SeqCst) {
        return None;
    }
    let answer = said(what).or_else(|| {
        let greeted = (0..20).find_map(|n| {
            // (More than once: one that is ending, with the bar before this one, counts as there.)
            if n % 5 == 0
                && let Err(e) = start()
            {
                eprintln!("lumbak: the helper for administrators' windows doesn't start: {e}");
            }
            thread::sleep(Duration::from_millis(100));
            said(greeting())
        });
        if greeted == Some(Answer::Done) && !matches!(what, Ask::Keys(..)) { said(what) } else { greeted }
    });
    if matches!(answer, None | Some(Answer::Other)) {
        eprintln!("lumbak: the helper for administrators' windows is of no use: {answer:?}");
        ON.store(false, SeqCst);
        tell(News::Stale);
    }
    answer
}

/// What it says to that; of keys it doesn't know, to the rest of them.
fn said(what: Ask) -> Option<Answer> {
    let answer = heard(what);
    let older = what.older().filter(|_| answer == Some(Answer::No));
    if matches!(what, Ask::Keys(..)) && answer.is_some() {
        OLD.store(older.is_some(), SeqCst);
    }
    older.map_or(answer, heard)
}

/// None: nobody answered in time. (Whoever waits for a pipe waits for good: a thread that does it is left behind.)
fn heard(what: Ask) -> Option<Answer> {
    let (say, hear) = mpsc::channel();
    taskbar::within(SOON, move || _ = say.send(write(what)));
    hear.try_recv().ok()?.ok()
}

fn write(what: Ask) -> io::Result<Answer> {
    let nobody = || io::Error::other("nobody");
    let (user, place) = (user().ok_or_else(nobody)?, place().ok_or_else(nobody)?);
    let name = pipe(user, session_of(std::process::id()).ok_or_else(nobody)?);
    // Whoever made a pipe of that name first has it: only the file that no ordinary program can change is believed.
    let it = |server| wins::process_exe(server).is_some_and(|exe| place.to_str().is_some_and(|place| exe.eq_ignore_ascii_case(place)));
    talk(&name, it, what)
}

/// `it`: whether that process is who we want to talk to.
fn talk(name: &str, it: impl Fn(u32) -> bool, what: Ask) -> io::Result<Answer> {
    let until = Instant::now() + SOON;
    // (It may learn who we are, and never act as us.)
    let open = || fs::OpenOptions::new().read(true).write(true).security_qos_flags(SECURITY_IDENTIFICATION.0).open(name);
    let mut pipe = loop {
        match open() {
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY.0 as i32) && Instant::now() < until => thread::sleep(Duration::from_millis(5)),
            other => break other?,
        }
    };
    let mut server = 0;
    unsafe { GetNamedPipeServerProcessId(HANDLE(pipe.as_raw_handle()), &mut server)? };
    if !it(server) {
        return Err(io::Error::other("somebody else has its name"));
    }
    pipe.write_all(&what.bytes())?;
    let mut answer = [0; ANSWER];
    pipe.read_exact(&mut answer)?;
    Ok(Answer::read(answer))
}

/// The task starts it: that is what makes it an administrator's with nothing asked.
fn start() -> windows::core::Result<()> {
    let Some(user) = user() else { return Ok(()) };
    autostart::in_tasks(|root| unsafe { root.GetTask(&BSTR::from(task(user)))?.Run(&VARIANT::default()).map(|_| ()) })
}

// ---- Putting it there, and taking it away

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Consent {
    Done,
    /// The user said no.
    No,
    Failed,
}

/// The helper is there from now on, or no more: Windows asks the user, in front of `owner`. Only ever from their own click.
/// It waits for the answer: not on the loop's thread. And then it is to be looked for ([`look`]).
pub fn set(on: bool, owner: isize) -> Consent {
    let Some(user) = user().cloned() else { return Consent::Failed };
    consent(if on { Role::On(user) } else { Role::Off(user) }, owner)
}

/// This very program, as an administrator, for that alone.
// ponytail: it is started from a folder the user's own programs can write in, as anything they download is: one that has already taken the
// place of lumbak's file is what the user would be saying yes to. A signed program is the only cure.
fn consent(role: Role, owner: isize) -> Consent {
    // (No test nor trial ever has Windows ask.)
    if cfg!(test) {
        return Consent::Failed;
    }
    let Ok(exe) = env::current_exe() else { return Consent::Failed };
    status::com();
    let (exe, args) = (HSTRING::from(exe.as_os_str()), HSTRING::from(role.args()));
    let mut asked = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        hwnd: HWND(owner as _),
        lpVerb: w!("runas"),
        lpFile: PCWSTR(exe.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    unsafe {
        if let Err(e) = ShellExecuteExW(&mut asked) {
            return if e.code() == ERROR_CANCELLED.to_hresult() { Consent::No } else { Consent::Failed };
        }
        let (process, mut code) = (Owned::new(asked.hProcess), 1);
        WaitForSingleObject(*process, INFINITE);
        _ = GetExitCodeProcess(*process, &mut code);
        if code != 0 {
            eprintln!("lumbak: the helper for administrators' windows stays as it was: step {code}");
        }
        if code == 0 { Consent::Done } else { Consent::Failed }
    }
}

/// If this process was started for any of it, do it, and the exit code to leave with.
pub fn main() -> Option<i32> {
    let args: Vec<String> = env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let role = Role::of(&args)?;
    // (Started by hand, with no more rights than anybody, none of it is anything.)
    if !high(unsafe { GetCurrentProcess() }).unwrap_or(false) {
        return Some(2);
    }
    Some(match role {
        Ok(Role::Helper(user)) => !helper::main(&user) as i32,
        Ok(Role::On(user)) => setup::on(&user).err().unwrap_or(0),
        Ok(Role::Off(user)) => setup::off(&user).err().unwrap_or(0),
        Err(()) => 2,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_place_is_under_the_programs() {
        let place = place().unwrap();
        assert!(place.starts_with(programs_folder().unwrap()) && place.ends_with(EXE));
    }

    #[test]
    fn this_process_is_above_the_ordinary_ones_only_if_it_was_raised() {
        let me = unsafe { GetCurrentProcess() };
        // (Where Windows asks nobody for consent, as on GitHub's machines, every program of an administrator's is.)
        let no_asking = install::kind(me) == Some(windows::Win32::Security::TokenElevationTypeDefault);
        let high = high(me);
        assert!(high == Some(install::elevated()) || high == Some(true) && no_asking);
    }

    #[test]
    fn with_no_helper_nothing_is_asked_and_nobody_waits() {
        assert_eq!(ask(Ask::Act(Do::Close, 1)), None);
    }

    #[test]
    fn no_test_ever_has_windows_ask() {
        assert_eq!(consent(Role::On(user().unwrap().clone()), 0), Consent::Failed);
    }
}
