//! Installing the program, replacing it by hand and removing it: what `lumbak_core::install` plans, done. Per user, with
//! no installer: the program puts itself in its place. What the user is asked and told is the app's.
//!
//! Every place comes in [`Roots`], so the tests have theirs. Nothing here goes through a shell, and nothing asks to
//! be administrator. What is deleted is deleted by its name, one file at a time, and never through a link.
use lumbak_core::line_up::LineUp;
use crate::{autostart, banners, old, status, taskbar, update};
use lumbak_core::install::{Found, Old, Roots, Step, Value, entry};
use lumbak_core::migrate::LINKS;
use lumbak_core::names::{EXE, FOLDER, ID};
use lumbak_core::settings::Settings;
use lumbak_core::store;
use lumbak_core::update::{Version, kept};
use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::OsStringExt;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use std::{env, fs, io};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, GENERIC_READ, HANDLE, HANDLE_FLAG_INHERIT, LPARAM, SetHandleInformation, WAIT_OBJECT_0, WIN32_ERROR, WPARAM};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION_TYPE, TOKEN_QUERY, TokenElevationType, TokenElevationTypeFull};
use windows::Win32::Storage::FileSystem::{DELETE, FILE_FLAG_DELETE_ON_CLOSE, FILE_SHARE_DELETE, FILE_SHARE_READ};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree, IPersistFile};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_DWORD, REG_SZ, RegDeleteKeyW, RegSetKeyValueW};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, GetCurrentProcess, OpenMutexW, OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
    QueryFullProcessImageNameW, SYNCHRONIZATION_SYNCHRONIZE, WaitForSingleObject,
};
use windows::Win32::UI::Shell::{FOLDERID_Programs, IShellLinkW, KF_FLAG_DEFAULT, SHGetKnownFolderPath, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetWindowThreadProcessId, PostMessageW, WM_CLOSE};
use windows::core::{HSTRING, Interface, Owned, PWSTR, w};

/// Where Windows keeps the user's installed apps.
const APPS: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";

/// This PC's own places.
pub fn roots() -> io::Result<Roots> {
    let local = env::var_os("LOCALAPPDATA").map(PathBuf::from).filter(|p| p.is_absolute()).ok_or_else(|| io::Error::other("no %LOCALAPPDATA%"))?;
    let menu = unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_Programs, KF_FLAG_DEFAULT, None)?;
        let menu = PathBuf::from(OsString::from_wide(path.as_wide()));
        CoTaskMemFree(Some(path.0.cast()));
        menu
    };
    Ok(Roots { place: local.join("Programs").join(FOLDER), menu, data: store::default_dir(), entry: format!(r"{APPS}\{ID}"), task: autostart::name(), old: old::roots(&local) })
}

/// The name of what lets only one copy run.
pub fn only_one() -> HSTRING {
    HSTRING::from(format!(r"Local\{ID}"))
}

// ---- What there is

/// Whether this process runs from the program's place.
pub fn in_place(roots: &Roots) -> bool {
    env::current_exe().is_ok_and(|me| same(&me, &roots.exe()))
}

/// The same file, both there, however it is written.
fn same(a: &Path, b: &Path) -> bool {
    matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b)
}

pub fn found(roots: &Roots) -> Found {
    let old = old::found(roots);
    Found { entry: old == Old::None && old::entry(roots).is_some(), shortcut: roots.shortcut().exists(), old }
}

/// The program in its place, and the version it says it is.
pub fn there(roots: &Roots) -> Option<Option<Version>> {
    roots.exe().exists().then(|| fs::read(roots.exe()).ok().and_then(|file| version_in(&file)))
}

/// (The mark is also there by itself, for who looks for it.)
fn version_in(file: &[u8]) -> Option<Version> {
    let mark = update::MARK.as_bytes();
    let after = file.windows(mark.len()).enumerate().filter(|(_, at)| *at == mark).map(|(n, _)| &file[n + mark.len()..]);
    after.filter_map(|rest| std::str::from_utf8(rest.split(|b| *b == b';').next().filter(|v| v.len() < 40)?).ok()).find_map(Version::parse)
}

/// The names in the settings' folder, and in the one of the shortcuts there is in it.
pub fn names_in(folder: &Path) -> Vec<String> {
    let all = |folder: &Path| fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).collect::<Vec<_>>();
    let (mut names, links) = (all(folder), folder.join(LINKS));
    if !linked(&links) {
        names.extend(all(&links).into_iter().map(|name| format!(r"{LINKS}\{name}")));
    }
    names.line_up();
    names
}

/// Whether this process was started "as administrator", where the user normally isn't: what it wrote and started
/// would be too.
pub fn elevated() -> bool {
    full(unsafe { GetCurrentProcess() }).unwrap_or(false)
}

/// The same of any process. None: Windows won't say, as with those of an administrator asked by who isn't.
pub(crate) fn full(process: HANDLE) -> Option<bool> {
    kind(process).map(|kind| kind == TokenElevationTypeFull)
}

/// Whether it has all of its user's rights, or the ordinary ones of who has more, or the only ones there are.
pub(crate) fn kind(process: HANDLE) -> Option<TOKEN_ELEVATION_TYPE> {
    unsafe {
        let (mut token, mut kind, mut size) = (HANDLE::default(), TOKEN_ELEVATION_TYPE::default(), 0);
        OpenProcessToken(process, TOKEN_QUERY, &mut token).ok()?;
        let token = Owned::new(token);
        GetTokenInformation(*token, TokenElevationType, Some((&raw mut kind).cast()), size_of_val(&kind) as u32, &mut size).ok()?;
        Some(kind)
    }
}

/// Whether a copy that isn't the one in its place runs as the only one: not ours to end, and with it there the
/// installed one would not start.
pub fn another_runs(roots: &Roots) -> bool {
    held(&only_one().to_string_lossy()) && running(&roots.exe()).is_empty()
}

/// Whether somebody holds what lets only one run.
pub(crate) fn held(name: &str) -> bool {
    unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &HSTRING::from(name)).map(|h| Owned::new(h)) }.is_ok()
}

/// Whether the old one's uninstaller would end this very process, whose file is called as its own is.
pub fn called_as_the_old_one() -> bool {
    env::current_exe().is_ok_and(|me| me.file_name().is_some_and(|name| name.eq_ignore_ascii_case("lumbak.exe")))
}

/// The other processes of that file: the taskbar and its guard.
fn running(exe: &Path) -> Vec<(u32, Owned<HANDLE>)> {
    let (mut all, Ok(exe)) = (Vec::new(), fs::canonicalize(exe)) else { return Vec::new() };
    unsafe {
        let Ok(list) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).map(|h| Owned::new(h)) else { return all };
        let mut one = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(*list, &mut one).is_ok();
        while more {
            let name = String::from_utf16_lossy(one.szExeFile.split(|c| *c == 0).next().unwrap_or_default());
            if name.eq_ignore_ascii_case(EXE) && one.th32ProcessID != std::process::id() {
                // (By its file, not by its name: a trial's is called the same.)
                let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, false, one.th32ProcessID).map(|h| Owned::new(h));
                all.extend(process.ok().filter(|p| file_of(**p).and_then(|f| fs::canonicalize(f).ok()).is_some_and(|f| f == exe)).map(|p| (one.th32ProcessID, p)));
            }
            more = Process32NextW(*list, &mut one).is_ok();
        }
    }
    all
}

fn file_of(process: HANDLE) -> Option<PathBuf> {
    let (mut path, mut n) = ([0; 1024], 1024);
    unsafe { QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut n) }.ok()?;
    Some(OsString::from_wide(&path[..n as usize]).into())
}

// ---- Doing it

/// Why it was not done. What there was still is as it was, but for the taskbar that may have been ended.
#[derive(Debug)]
pub enum Trouble {
    /// That folder is a link to another place.
    Linked(PathBuf),
    Write(PathBuf, io::Error),
    /// The copy that runs, or its guard, did not end.
    Running,
    /// Windows' taskbar could not be given back.
    Taskbar,
    /// The old lumbak didn't go: its uninstaller couldn't be run, or did not end. How far it got isn't known.
    Old,
    /// The new one did not go on running. Whether there was one before, which is back.
    Start(bool),
}

/// Done, and what of it could not be.
#[derive(Debug, Default)]
pub struct Done {
    /// A file, a key or the task, and what Windows said.
    pub left: Vec<String>,
    /// The files of the old lumbak: its uninstaller wasn't where its installer puts it.
    pub old_stays: bool,
    /// This process runs from the file to delete: `go_after_me` once there is nothing else to do.
    pub me: bool,
}

/// How long the taskbar has to end, and its guard after it: `scripts/live.ps1`'s.
const END: Duration = Duration::from_secs(8);
const GUARD: Duration = Duration::from_secs(10);
/// A new one is watched past what `kept` calls "at once".
const WATCH: Duration = Duration::from_secs(6);

/// Do all of `steps`, in their order. `start` starts the program (`update::run`).
pub fn carry_out(steps: &[Step], roots: &Roots, start: &dyn Fn(&Path) -> io::Result<Child>) -> Result<Done, Trouble> {
    let mut done = Done::default();
    for step in steps {
        if let Err(trouble) = one(step, roots, start, &mut done) {
            // What was written and never took its place.
            if steps.iter().any(|s| matches!(s, Step::Write(_))) && !matches!(trouble, Trouble::Linked(_)) {
                _ = delete(&roots.new_exe());
                _ = fs::remove_dir(&roots.place);
            }
            return Err(trouble);
        }
    }
    Ok(done)
}

fn one(step: &Step, roots: &Roots, start: &dyn Fn(&Path) -> io::Result<Child>, done: &mut Done) -> Result<(), Trouble> {
    let mut left = |what: String, result: io::Result<()>| {
        if let Err(e) = result {
            done.left.push(format!("{what}: {e}"));
        }
    };
    match step {
        Step::MakeFolder(at) => {
            fs::create_dir_all(at).map_err(|e| Trouble::Write(at.clone(), e))?;
            if linked(at) {
                return Err(Trouble::Linked(at.clone()));
            }
        }
        // (Read and written, not copied: a copy brings along Windows' mark of a file that was downloaded, and it would
        // ask about it at each start. The user has already said yes to this one.)
        Step::Write(at) => {
            env::current_exe().and_then(fs::read).and_then(|me| fs::write(at, me)).map_err(|e| Trouble::Write(at.clone(), e))?;
            update::warm(at);
        }
        Step::End(exe) => end(exe)?,
        Step::OldAway { uninstaller, exe } => {
            if !old::away(uninstaller, roots) {
                return Err(Trouble::Old);
            }
            if exe.exists() {
                left(exe.display().to_string(), Err(io::Error::other("the old one's uninstaller left it")));
            }
        }
        Step::OldStays => {
            left(roots.old.value.clone(), old::stop_starting(&roots.old));
            done.old_stays = true;
        }
        Step::WithWindows(on, data) => {
            let settings = Settings::load(data);
            if settings.start_with_windows != *on {
                left("settings.toml".into(), Settings { start_with_windows: *on, ..settings }.save(data));
            }
        }
        Step::Place { new, exe } => {
            let before = exe.exists();
            let files = update::Files::of(exe, &roots.data);
            let good = if before { update::swap(&files, WATCH, start) } else { first(new, exe, start) };
            if !good {
                return Err(Trouble::Start(before));
            }
            // (An update that waited is of the one there was.)
            files.forget();
        }
        Step::Shortcut { at, exe } => left(at.display().to_string(), shortcut(at, exe).map_err(Into::into)),
        Step::Entry { key, version } => left(key.clone(), write_entry(roots, key, version)),
        Step::GiveBack(data) => {
            if !give_back(data) {
                return Err(Trouble::Taskbar);
            }
        }
        Step::NoTask(name) => left(name.clone(), autostart::put(name, None).map_err(Into::into)),
        Step::Delete(at) if *at == roots.exe() && in_place(roots) => done.me = true,
        Step::Delete(at) => left(at.display().to_string(), delete(at)),
        Step::DeleteEntry(key) => {
            // (Not with what is under it: ours has nothing, so one that has isn't ours.)
            let gone = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(key)) };
            left(key.clone(), if gone == ERROR_FILE_NOT_FOUND { Ok(()) } else { ok(gone) });
        }
        Step::SignIns(at) => {
            let gone = crate::claude::delete_all(at);
            left(at.display().to_string(), if gone { Ok(()) } else { Err(io::Error::other("something of it is in use")) });
        }
        // (One with something else in it stays, and that is as it should be.)
        Step::DeleteFolder(at) => {
            if !linked(at) {
                _ = fs::remove_dir(at);
            }
        }
    }
    Ok(())
}

fn ok(answer: WIN32_ERROR) -> io::Result<()> {
    answer.ok().map_err(Into::into)
}

/// A link or a junction: what is in it is somewhere else.
pub(crate) fn linked(at: &Path) -> bool {
    fs::symlink_metadata(at).is_ok_and(|m| m.is_symlink())
}

/// That file, if it is there. (One that is a link goes, and not what it leads to.)
fn delete(at: &Path) -> io::Result<()> {
    if at.parent().is_some_and(linked) {
        return Err(io::Error::other("its folder is a link to another place"));
    }
    match update::patiently(|| fs::remove_file(at)) {
        Err(e) if matches!(e.kind(), io::ErrorKind::NotFound) => Ok(()),
        done => done,
    }
}

/// With none there before: the file takes its name and is started. If it doesn't go on running it doesn't stay.
fn first(new: &Path, exe: &Path, start: &dyn Fn(&Path) -> io::Result<Child>) -> bool {
    let good = update::rename(new, exe).is_ok() && start(exe).is_ok_and(|child| kept(update::ended(child, WATCH)));
    if !good {
        _ = delete(exe);
    }
    good
}

/// What comes with our own `WM_CLOSE` (its wParam). Any other is some program closing all it finds, and a taskbar stays.
pub const END_US: usize = 0x6C75_6D62;

/// Ask the copy that runs from `exe` to end as a click on Quit would, so that it puts things back, and wait for it and
/// for its guard. Nobody is killed.
fn end(exe: &Path) -> Result<(), Trouble> {
    let (all, mut asked, mut h) = (running(exe), Vec::new(), None);
    while let Ok(window) = unsafe { FindWindowExW(None, h, w!("lumbak2-input"), None) } {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
        if !asked.contains(&pid) && all.iter().any(|(id, _)| *id == pid) {
            asked.push(pid);
            _ = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(END_US), LPARAM(0)) };
        }
        h = Some(window);
    }
    // (The guard ends a moment after the one it guards.)
    let (bars, others): (Vec<_>, Vec<_>) = all.into_iter().partition(|(pid, _)| asked.contains(pid));
    if wait(&bars, END) && wait(&others, GUARD) { Ok(()) } else { Err(Trouble::Running) }
}

/// Whether all of them ended before `most`, for all together.
fn wait(all: &[(u32, Owned<HANDLE>)], most: Duration) -> bool {
    let until = Instant::now() + most;
    all.iter().all(|(_, process)| unsafe { WaitForSingleObject(**process, until.saturating_duration_since(Instant::now()).as_millis() as u32) } == WAIT_OBJECT_0)
}

/// Windows' taskbar and banners, if one that was killed with its guard left them hidden. Explorer may never answer.
fn give_back(data: &Path) -> bool {
    let (said, heard) = std::sync::mpsc::channel();
    let dir = data.to_path_buf();
    taskbar::within(Duration::from_secs(5), move || _ = said.send(banners::restore(&dir) && (!taskbar::taken(&dir) || taskbar::restore(&dir))));
    heard.try_recv().unwrap_or(false)
}

fn shortcut(at: &Path, exe: &Path) -> windows::core::Result<()> {
    status::com();
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let path = HSTRING::from(exe.as_os_str());
        link.SetPath(&path)?;
        // (As the taskbar. With it running already, that one stays and this ends.)
        link.SetArguments(w!("--take"))?;
        link.SetWorkingDirectory(&HSTRING::from(exe.parent().unwrap_or(exe).as_os_str()))?;
        link.SetIconLocation(&path, 0)?;
        link.cast::<IPersistFile>()?.Save(&HSTRING::from(at.as_os_str()), true)
    }
}

fn write_entry(roots: &Roots, key: &str, version: &str) -> io::Result<()> {
    let key = HSTRING::from(key);
    for (name, value) in entry(roots, version, fs::metadata(roots.exe())?.len()) {
        let (kind, bytes): (_, Vec<u8>) = match value {
            Value::Text(text) => (REG_SZ, text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()),
            Value::Number(n) => (REG_DWORD, n.to_le_bytes().into()),
        };
        ok(unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &key, &HSTRING::from(name), kind.0, Some(bytes.as_ptr().cast()), bytes.len() as u32) })?;
    }
    Ok(())
}

// ---- A program can't delete its own file while it runs

const REST: &str = "--uninstall-rest";

/// Start who deletes the program's file and its folder once this process has ended: a copy of it among Windows'
/// temporary files, which goes by itself a moment after it ends. The last thing to do.
pub fn go_after_me() -> io::Result<()> {
    let at = env::temp_dir().join(format!("{ID}-remove-{}.exe", std::process::id()));
    one_that_goes(&fs::read(env::current_exe()?)?, &at, &[REST.as_ref(), std::process::id().to_string().as_ref()]).map(|_| ())
}

/// Whether this process is that copy, and the one to wait for.
pub fn rest_args(args: &[String]) -> Option<u32> {
    match args {
        [role, pid] if role == REST => pid.parse().ok(),
        _ => None,
    }
}

/// What that copy does. The places are the PC's own, never told.
pub fn rest(pid: u32, roots: &Roots) -> bool {
    update::wait_for(pid);
    let gone = delete(&roots.exe()).is_ok();
    if !linked(&roots.place) {
        _ = fs::remove_dir(&roots.place);
    }
    // (If it can't be: the copy stays among the temporary files, where Windows cleans.)
    _ = outlive();
    gone
}

/// Start something of Windows' that has open what this process has, and ends some three seconds from now: `ping`, to
/// this same PC. A process closes its files before its own file is let go of, so a file that is to be deleted when
/// the last one closes it stays if that one is the program running from it.
fn outlive() -> io::Result<Child> {
    let mut folder = [0; 260];
    let n = unsafe { GetSystemDirectoryW(Some(&mut folder)) } as usize;
    let ping = PathBuf::from(OsString::from_wide(&folder[..n])).join("ping.exe");
    Command::new(ping).args(["-n", "4", "127.0.0.1"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW.0).spawn()
}

/// Write `program` at `at` and start it, with the file to be deleted by Windows once nobody has it open: that process has,
/// for as long as it lives, and so has what it starts (`outlive`).
fn one_that_goes(program: &[u8], at: &Path, args: &[&OsStr]) -> io::Result<Child> {
    use io::Write;
    fs::File::create_new(at)?.write_all(program)?;
    let started = (|| {
        let file = fs::OpenOptions::new()
            .access_mode(GENERIC_READ.0 | DELETE.0)
            .share_mode(FILE_SHARE_READ.0 | FILE_SHARE_DELETE.0)
            .custom_flags(FILE_FLAG_DELETE_ON_CLOSE.0)
            .open(at)?;
        unsafe { SetHandleInformation(HANDLE(file.as_raw_handle()), HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT)? };
        // (Not in the folder it is to delete, which a process that is in it would hold.)
        Command::new(at)
            .args(args)
            .current_dir(at.parent().unwrap_or(at))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()
    })();
    started.inspect_err(|_| _ = fs::remove_file(at))
}

#[cfg(test)]
mod tests;
