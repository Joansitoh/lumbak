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
mod tests {
    use super::*;
    use lumbak_core::install::{OldRoots, install, remove};
    use std::cell::Cell;
    use windows::Win32::System::Registry::{RRF_RT_REG_SZ, RegGetValueW};
    use std::thread;
    use windows::Win32::System::Threading::DETACHED_PROCESS;

    /// Places of one test, which go with it: a folder of its own among the temporary ones, and a key under
    /// `HKCU\Software\lumbak-tests`.
    struct Bench {
        dir: PathBuf,
        roots: Roots,
    }

    impl Bench {
        fn new(test: &str) -> Bench {
            let name = format!("{}-{test}", std::process::id());
            let dir = env::temp_dir().join(format!("lumbak2-install-{name}"));
            _ = fs::remove_dir_all(&dir);
            for folder in ["menu", "data"] {
                fs::create_dir_all(dir.join(folder)).unwrap();
            }
            let roots = Roots {
                place: dir.join(r"some place & more\lumbak2"),
                menu: dir.join("menu"),
                data: dir.join("data"),
                entry: format!(r"Software\lumbak-tests\{name}"),
                task: format!("lumbak-tests {name}"),
                old: OldRoots {
                    place: dir.join("old one"),
                    key: format!(r"Software\lumbak-tests\{name}-old"),
                    one: format!(r"Local\lumbak-tests-{name}"),
                    run: format!(r"Software\lumbak-tests\{name}-run"),
                    approved: format!(r"Software\lumbak-tests\{name}-approved"),
                    value: "lumbak".into(),
                    task: None,
                },
            };
            Bench { dir, roots }
        }

        fn install(&self, with_windows: Option<bool>, seconds: u32) -> (Result<Done, Trouble>, u32) {
            let (steps, started) = (install(&self.roots, &found(&self.roots), Version::parse("1.2.3").unwrap(), with_windows), Cell::new(0));
            let done = carry_out(&steps, &self.roots, &|_| {
                started.set(started.get() + 1);
                stand_in(seconds)
            });
            (done, started.get())
        }

        /// (Not the task: that is asked of a service of the PC's.)
        fn remove(&self, settings: bool) -> Done {
            let names = names_in(&self.roots.data);
            let steps: Vec<_> = remove(&self.roots, &found(&self.roots), settings.then_some(&names[..])).into_iter().filter(|s| !matches!(s, Step::NoTask(_))).collect();
            carry_out(&steps, &self.roots, &|_| panic!("started while removing")).unwrap()
        }

        /// An old lumbak whose uninstaller is that program of Windows', and which starts with Windows.
        fn old(&self, stand_in: &str) -> PathBuf {
            let (old, set) = (&self.roots.old, |key: &str, name: &str, text: String| {
                let bytes: Vec<u8> = text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
                ok(unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(key), &HSTRING::from(name), REG_SZ.0, Some(bytes.as_ptr().cast()), bytes.len() as u32) }).unwrap();
            });
            let uninstaller = old.place.join("uninstall.exe");
            fs::create_dir_all(&old.place).unwrap();
            fs::copy(system(stand_in), &uninstaller).unwrap();
            fs::write(old.place.join("lumbak.exe"), "the old one").unwrap();
            fs::write(self.roots.shortcut(), "the old one's").unwrap();
            set(&self.roots.entry, "UninstallString", format!("\"{}\"", uninstaller.display()));
            set(&old.run, "lumbak", format!("\"{}\" --autostart", old.place.join("lumbak.exe").display()));
            uninstaller
        }

        fn text(&self, name: &str) -> Option<String> {
            let (mut buf, mut bytes) = ([0u16; 512], 1024);
            let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(&self.roots.entry), &HSTRING::from(name), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut bytes)) };
            read.is_ok().then(|| String::from_utf16_lossy(&buf[..bytes as usize / 2 - 1]))
        }
    }

    impl Drop for Bench {
        fn drop(&mut self) {
            // (The one above stays, empty: another test may be making its own in it, which fails while that is deleted.)
            for key in [&self.roots.entry, &self.roots.old.key, &self.roots.old.run] {
                _ = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(key)) };
            }
            _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn system(name: &str) -> PathBuf {
        Path::new(&env::var_os("SystemRoot").unwrap()).join("System32").join(name)
    }

    /// Windows' own `ping` in place of the program: it runs for that long, and ends well.
    fn stand_in(seconds: u32) -> io::Result<Child> {
        let count = (seconds + 1).to_string();
        Command::new(system("ping.exe")).args(["-n", &count, "127.0.0.1"]).stdout(Stdio::null()).creation_flags(DETACHED_PROCESS.0).spawn()
    }

    #[test]
    fn installed_and_removed_it_leaves_only_the_settings() {
        let bench = Bench::new("round");
        let roots = &bench.roots;
        let (done, started) = bench.install(Some(false), 8);
        assert!(done.unwrap().left.is_empty() && started == 1);
        assert!(fs::read(roots.exe()).unwrap() == fs::read(env::current_exe().unwrap()).unwrap() && names_in(&roots.place) == [EXE]);
        let link = crate::wins::link(&roots.shortcut().display().to_string()).unwrap();
        assert!(link.args && same(Path::new(&link.target), &roots.exe()));
        assert_eq!(bench.text("UninstallString").unwrap(), format!("\"{}\" --uninstall", roots.exe().display()));
        assert_eq!(bench.text("DisplayVersion").as_deref(), Some("1.2.3"));
        assert!(!Settings::load(&roots.data).start_with_windows && found(roots).entry);

        let done = bench.remove(false);
        assert!(done.left.is_empty() && !done.me, "{done:?}");
        assert!(!roots.place.exists() && names_in(&roots.menu).is_empty() && bench.text("DisplayName").is_none());
        assert_eq!(names_in(&roots.data), ["settings.toml"]);
    }

    /// Its uninstaller is Windows' `cmd` here, which ends well and does nothing; a thread does what the real one's copy does, in its order,
    /// a while after. Whatever has the names of both is ours in the end.
    #[test]
    fn the_old_one_is_gone_before_ours_has_its_names() {
        let bench = Bench::new("away");
        bench.old("cmd.exe");
        let (roots, exe) = (&bench.roots, bench.roots.old.place.join("lumbak.exe"));
        assert!(matches!(found(roots), Found { entry: false, shortcut: true, old: Old::Goes { .. } }) && old::starts(roots));
        let (done, started) = thread::scope(|s| {
            s.spawn(|| {
                thread::sleep(Duration::from_millis(700));
                fs::remove_file(&exe).unwrap();
                fs::remove_file(roots.shortcut()).unwrap();
                thread::sleep(Duration::from_millis(400));
                ok(unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(&roots.entry)) }).unwrap();
            });
            bench.install(None, 8)
        });
        let done = done.unwrap();
        assert!(done.left.is_empty() && !done.old_stays && started == 1, "{done:?}");
        assert!(matches!(found(roots), Found { entry: true, shortcut: true, old: Old::None }) && bench.text("DisplayVersion").is_some());
        assert_eq!(crate::wins::link(&roots.shortcut().display().to_string()).map(|link| link.args), Some(true));
    }

    /// (Windows' `where` doesn't know what it is asked, and ends badly.)
    #[test]
    fn an_old_one_that_does_not_go_stops_it() {
        let bench = Bench::new("stays");
        bench.old("where.exe");
        let (done, started) = bench.install(None, 8);
        assert!(matches!(done, Err(Trouble::Old)) && started == 0 && !bench.roots.place.exists());
        assert!(matches!(found(&bench.roots).old, Old::Goes { .. }) && fs::read(bench.roots.shortcut()).unwrap() == b"the old one's");
    }

    #[test]
    fn an_uninstaller_that_is_not_in_its_place_is_not_run() {
        let bench = Bench::new("elsewhere");
        let uninstaller = bench.old("cmd.exe");
        fs::remove_file(uninstaller).unwrap();
        assert_eq!(found(&bench.roots).old, Old::Stays);
        let (done, started) = bench.install(None, 8);
        assert!(done.unwrap().old_stays && started == 1 && !old::starts(&bench.roots));
        assert!(bench.roots.old.place.join("lumbak.exe").exists() && found(&bench.roots).entry);
    }

    #[test]
    fn a_first_one_that_does_not_run_leaves_nothing() {
        let bench = Bench::new("first");
        let (done, started) = bench.install(None, 0);
        assert!(matches!(done, Err(Trouble::Start(false))) && started == 1);
        assert!(!bench.roots.place.exists() && !found(&bench.roots).entry && !bench.roots.shortcut().exists());
    }

    #[test]
    fn a_new_one_that_does_not_run_leaves_the_one_there_was() {
        let bench = Bench::new("back");
        fs::create_dir_all(&bench.roots.place).unwrap();
        fs::write(bench.roots.exe(), "the one before").unwrap();
        let (done, started) = bench.install(None, 0);
        assert!(matches!(done, Err(Trouble::Start(true))) && started == 2);
        assert!(fs::read(bench.roots.exe()).unwrap() == b"the one before" && names_in(&bench.roots.place) == [EXE]);
    }

    #[test]
    fn a_place_that_can_not_be_written_is_told_before_anything_ends() {
        let bench = Bench::new("closed");
        fs::write(bench.dir.join("some place & more"), "a file where the folder would be").unwrap();
        let (done, started) = bench.install(None, 8);
        assert!(matches!(done, Err(Trouble::Write(..))) && started == 0);
    }

    #[test]
    fn what_is_not_ours_stays_with_its_folder() {
        let bench = Bench::new("others");
        fs::create_dir_all(&bench.roots.place).unwrap();
        fs::create_dir(bench.roots.data.join("links")).unwrap();
        for file in [bench.roots.exe(), bench.roots.place.join("mine.txt"), bench.roots.data.join("mine.txt"), bench.roots.data.join("state.toml"), bench.roots.data.join(r"links\a.lnk")] {
            fs::write(file, "").unwrap();
        }
        let sign_in = bench.roots.data.join(r"claude\2");
        for sign_in in [&sign_in, &bench.roots.data.join(r"antigravity\2")] {
            fs::create_dir_all(sign_in).unwrap();
            fs::write(sign_in.join("a"), "").unwrap();
        }
        fs::create_dir(bench.roots.data.join(r"claude\empty")).unwrap();
        assert!(bench.remove(false).left.is_empty() && sign_in.join("a").exists());
        fs::write(bench.roots.exe(), "").unwrap();
        assert!(bench.remove(true).left.is_empty());
        assert_eq!((names_in(&bench.roots.place), names_in(&bench.roots.data)), (vec!["mine.txt".to_string()], vec!["mine.txt".to_string()]));
    }

    /// A junction, which needs no permission to be made. (By Windows' `cmd`: only here, with a path of the test's.)
    #[test]
    fn nothing_is_deleted_nor_written_through_a_link() {
        let bench = Bench::new("link");
        let real = bench.dir.join("real");
        fs::create_dir_all(&real).unwrap();
        fs::write(real.join(EXE), "somebody's").unwrap();
        fs::create_dir_all(bench.roots.place.parent().unwrap()).unwrap();
        let made = Command::new(system("cmd.exe")).args(["/d", "/c", "mklink", "/J"]).arg(&bench.roots.place).arg(&real).stdout(Stdio::null()).creation_flags(DETACHED_PROCESS.0).status().unwrap();
        assert!(made.success() && linked(&bench.roots.place));
        assert!(!bench.remove(false).left.is_empty());
        assert!(matches!(bench.install(None, 8).0, Err(Trouble::Linked(_))));
        assert_eq!((names_in(&real), fs::read(real.join(EXE)).unwrap()), (vec![EXE.to_string()], b"somebody's".to_vec()));
        fs::remove_dir(&bench.roots.place).unwrap();
    }

    #[test]
    fn an_entry_with_something_under_it_is_not_ours_to_delete() {
        let bench = Bench::new("entry");
        let under = HSTRING::from(format!(r"{}\under", bench.roots.entry));
        ok(unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &under, w!("a"), REG_DWORD.0, Some([0u8; 4].as_ptr().cast()), 4) }).unwrap();
        assert_eq!(bench.remove(false).left.len(), 1);
        ok(unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, &under) }).unwrap();
    }

    /// The program's file, and a process that has no window to be asked through: it is waited for, and not killed.
    #[test]
    fn one_that_runs_from_the_place_is_found_by_its_file() {
        let bench = Bench::new("runs");
        fs::create_dir_all(&bench.roots.place).unwrap();
        fs::copy(system("ping.exe"), bench.roots.exe()).unwrap();
        assert!(running(&bench.roots.exe()).is_empty());
        let mut child = Command::new(bench.roots.exe()).args(["-n", "3", "127.0.0.1"]).stdout(Stdio::null()).creation_flags(DETACHED_PROCESS.0).spawn().unwrap();
        assert_eq!(running(&bench.roots.exe()).iter().map(|(pid, _)| *pid).collect::<Vec<_>>(), [child.id()]);
        assert!(end(&bench.roots.exe()).is_ok() && child.try_wait().unwrap().is_some());
    }

    /// As it goes for real: the copy (Windows' `cmd` here) starts what outlives it, and ends.
    #[test]
    fn the_copy_that_deletes_goes_after_it_ends() {
        let bench = Bench::new("goes");
        let at = bench.dir.join("goes.exe");
        let ping = system("ping.exe");
        let args: [&OsStr; 9] = ["/d".as_ref(), "/c".as_ref(), "start".as_ref(), "/b".as_ref(), ping.as_ref(), "-n".as_ref(), "4".as_ref(), "127.0.0.1".as_ref(), ">nul".as_ref()];
        let mut child = one_that_goes(&fs::read(system("cmd.exe")).unwrap(), &at, &args).unwrap();
        assert!(child.wait().unwrap().success() && at.exists());
        // (More than its own three seconds: what other tests start meanwhile has it open too.)
        let until = Instant::now() + Duration::from_secs(20);
        while at.exists() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(!at.exists());
    }

    #[test]
    fn the_version_is_read_from_the_file() {
        let version = |file: &[u8]| version_in(file).map(|v| v.to_string());
        assert_eq!(version(b"lumbak-version:lumbak-version:1.2.3-nightly.4; more").as_deref(), Some("1.2.3-nightly.4"));
        assert_eq!(version(b"lumbak-version:; lumbak-version:1.2;"), None);
    }

    #[test]
    fn who_does_the_rest_is_told_only_whom_to_wait_for() {
        let args = |args: &[&str]| rest_args(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>());
        assert_eq!(args(&[REST, "42"]), Some(42));
        for bad in [&[REST][..], &[REST, "x"], &[REST, "42", r"C:\"], &["--take", "42"]] {
            assert_eq!(args(bad), None);
        }
    }
}
