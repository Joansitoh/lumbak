//! Which app a window belongs to: its key, its program, its name.

use super::*;

/// Each pin that goes by another name than its program's file, and that file: None if it isn't only that (it passes arguments).
pub(super) type Programs = HashMap<String, Option<String>>;

/// A window that says no name of its own goes by its program's file, and its pin may go by its shortcut, as those of Windows' taskbar do:
/// it takes the pin's name, and they are one button. The shell is asked for each pin once, on another thread, and then `learned` is
/// called, for the list to be read again: it must only leave word.
pub fn join_pins(windows: &mut [Win], pins: &[String], learned: fn()) {
    static KNOWN: Mutex<Option<Programs>> = Mutex::new(None);
    static ASKING: AtomicBool = AtomicBool::new(false);
    let mut known = lumbak_core::held(&KNOWN);
    let known = known.get_or_insert_default();
    let named = |pin: &str| pin.starts_with(APPS) && !pin.contains('!') || pin.to_ascii_lowercase().ends_with(".lnk");
    let new: Vec<String> = pins.iter().filter(|pin| named(pin) && !known.contains_key(*pin)).cloned().collect();
    for w in windows.iter_mut() {
        if let Some(pin) = pin_of(&w.app, pins, known) {
            w.app = pin.clone();
        }
    }
    if !new.is_empty() && !ASKING.swap(true, Relaxed) {
        lumbak_core::aside::spawn(move || {
            let ask = |pin: String| {
                let plain = !pin.starts_with(APPS) || entry_says(&pin, &PKEY_Link_Arguments).is_none();
                let program = if plain { program_of(&pin) } else { None };
                (pin, program)
            };
            let asked: Programs = new.into_iter().map(ask).collect();
            lumbak_core::held(&KNOWN).get_or_insert_default().extend(asked);
            ASKING.store(false, Relaxed);
            learned();
        });
    }
}

/// The pin of that program file, if it is none by its own name.
pub(super) fn pin_of<'a>(app: &str, pins: &'a [String], known: &Programs) -> Option<&'a String> {
    if !Path::new(app).is_absolute() || pins.iter().any(|pin| same_key(pin, app)) {
        return None;
    }
    let file = app.to_ascii_lowercase();
    pins.iter().find(|pin| known.get(*pin).and_then(Option::as_ref).is_some_and(|program| same_program(program, &file)))
}

pub(super) fn text(h: HWND) -> String {
    let mut buf = [0u16; 512];
    let n = unsafe { GetWindowTextW(h, &mut buf) } as usize;
    // (In one line, whatever the program has put in it.)
    lumbak_core::mail::header::clean(&String::from_utf16_lossy(&buf[..n]), 512)
}

pub(crate) fn class(h: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

pub(crate) fn pid_of(h: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
    pid
}

// ---- The app a window belongs to

/// The program file of the process that owns the window. None when Windows won't say.
pub fn exe_path(h: HWND) -> Option<String> {
    process_exe(pid_of(h))
}

/// The key of the app whose first process (`sounds::root`) is that one, for an app that may have no window.
pub(crate) fn key_of(processes: &[Process], root: u32) -> String {
    let named = || processes.iter().find(|p| p.id == root).map_or_else(|| format!("proc:{root}"), |p| format!("proc:{}", p.name));
    process_exe(root).map_or_else(named, |exe| canonical_app(&exe))
}

pub(crate) fn process_exe(pid: u32) -> Option<String> {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let r = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        _ = CloseHandle(p);
        r.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

/// The app a window belongs to (`Win::app`). Takes ~ms and may ask the shell: `list_windows` keeps it.
///
/// Windows with their own AppUserModelID (Store apps, whose frame carries the app's, and programs
/// that set one) are their own app, as on Windows' taskbar: each Edge or Chrome profile has one.
/// That holds when the Apps folder lists the id or the window says how to start it again (Chromium
/// sets both with several profiles: `MSEdge.UserData.Profile1`, `msedge.exe
/// --profile-directory="Profile 1"`). Without either (Steam's windows, drawn by steamwebhelper.exe)
/// the id names nothing that can be drawn or started: such a window goes by its process instead, or
/// by the program that started it when it's that program's helper (its exe in that program's folder).
pub fn app_key(h: HWND) -> Option<String> {
    let exe = || exe_path(h).map(|p| canonical_app(&p));
    let Some((id, relaunch)) = window_id(h) else { return exe() };
    let known = format!("{APPS}{id}");
    if in_apps_folder(&known) || relaunch.is_some_and(|c| Path::new(command_exe(&c)).is_file()) {
        return Some(known);
    }
    helper_of(h).or_else(exe).or(Some(known))
}

/// A window's own AppUserModelID and, when it sets one, the command that starts it again.
pub(super) fn window_id(h: HWND) -> Option<(String, Option<String>)> {
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(h).ok()?;
        let get = |k| store.GetValue(k).ok().map(|v| v.to_string()).filter(|s| !s.is_empty());
        Some((get(&PKEY_AppUserModel_ID)?, get(&PKEY_AppUserModel_RelaunchCommand)))
    }
}

/// Grouping key for a window whose `app_key` returned `None` (an anti-cheat game, a protected
/// process, a passing refusal of `OpenProcess`), so the window is never dropped from the taskbar.
pub fn fallback_key(h: HWND) -> String {
    process_entry(pid_of(h)).map_or_else(|| format!("hwnd:{}", h.0 as isize), |(_, name)| format!("proc:{name}"))
}

/// Window `h`'s process is a helper of the program that started it (that program's key): its exe
/// lies in the folder of its parent's exe, or below it.
pub(super) fn helper_of(h: HWND) -> Option<String> {
    let exe = exe_path(h)?;
    let parent_exe = process_exe(process_entry(pid_of(h))?.0)?;
    let dir = parent_exe.rsplit_once('\\')?.0.to_ascii_lowercase();
    // Not Windows' own (explorer.exe, svchost.exe start half the programs there are).
    (!dir.starts_with(&windows_dir()) && exe.to_ascii_lowercase().starts_with(&format!("{dir}\\"))).then(|| canonical_app(&parent_exe))
}

/// Process `pid`'s parent and exe file name.
pub(super) fn process_entry(pid: u32) -> Option<(u32, String)> {
    processes().into_iter().find(|p| p.id == pid && pid != 0 && !p.name.is_empty()).map(|p| (p.parent, p.name))
}

/// Every process that runs, from Toolhelp32: it works even when `OpenProcess` is denied (protected and anti-cheat
/// processes). Takes some ms.
pub(crate) fn processes() -> Vec<Process> {
    let mut all = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return all };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = Process32FirstW(snap, &mut e).is_ok();
        while ok {
            let len = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
            all.push(Process { id: e.th32ProcessID, parent: e.th32ParentProcessID, name: String::from_utf16_lossy(&e.szExeFile[..len]) });
            ok = Process32NextW(snap, &mut e).is_ok();
        }
        _ = CloseHandle(snap);
    }
    all
}

/// The process whose app is in that window. A Store app's frame is Windows' own, with the app's window inside (but not
/// while it is minimised: then it is the frame's).
pub(crate) fn process_in(hwnd: isize) -> u32 {
    let h = HWND(hwnd as _);
    pid_of(unsafe { FindWindowExW(Some(h), None, w!("Windows.UI.Core.CoreWindow"), None) }.unwrap_or(h))
}

/// An app key as it's made now, from an exe path, a shortcut or a key kept from before. Packaged
/// apps (MSIX: the new Teams, WhatsApp...) run from `...\WindowsApps\<package>\`: keyed by that path
/// they changed with every update (the version is in it), and their windows carry their AUMID only
/// sometimes (Teams sets it on some windows and not others), so one app split into two buttons.
/// Their key is their AUMID, from the package's manifest, as Explorer groups them:
/// `shell:AppsFolder\<family>!<app>`. File Explorer's windows carry no AUMID: keyed by explorer.exe
/// they never met its pin (the Apps folder's File Explorer), so it's that one's key too. A shortcut
/// that carries an AUMID (Edge's own, a browser profile's) is that app. Anything else comes back as
/// it is. The manifest is read once per path.
pub fn canonical_app(app: &str) -> String {
    let lower = app.to_ascii_lowercase();
    let root = windows_dir();
    if lower == format!(r"{root}\explorer.exe") || lower == format!(r"{root}\syswow64\explorer.exe") {
        return format!("{APPS}Microsoft.Windows.Explorer");
    }
    if lower.ends_with(".lnk") {
        return link(app).and_then(|l| l.id).map_or_else(|| app.to_string(), |id| format!("{APPS}{id}"));
    }
    if lower.starts_with("shell:") || !lower.contains(PACKAGES) {
        return app.to_string();
    }
    static CACHE: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);
    let id = CACHE.lock().unwrap().get_or_insert_default().entry(lower).or_insert_with(|| packaged_aumid(app)).clone();
    id.map_or_else(|| app.to_string(), |id| format!("{APPS}{id}"))
}

/// `<family>!<app>` of an exe inside a package folder (Name_Version_Arch_ResourceId_PublisherId).
pub(super) fn packaged_aumid(exe: &str) -> Option<String> {
    let i = exe.to_ascii_lowercase().find(PACKAGES)? + PACKAGES.len();
    let (pkg, rel) = exe[i..].split_once('\\')?;
    let parts: Vec<&str> = pkg.split('_').collect();
    if parts.len() < 5 {
        return None;
    }
    let (name, publisher) = (parts[0], parts[parts.len() - 1]);
    let xml = std::fs::read_to_string(Path::new(&exe[..i]).join(pkg).join("AppxManifest.xml")).ok()?;
    Some(format!("{name}_{publisher}!{}", manifest_app(&xml, name, rel)?))
}

/// The program app `key` starts, for `same_program`: to tell a window and a pin that name one app
/// two ways (a pin by its Apps-folder entry, its window by its program file). Its exe, lowercase; a
/// shortcut's target when it passes no arguments (a profile's does: it stays apart); a Store app's
/// package (`pkg:<name>_<publisher>`), from its AUMID or its exe's folder. None: no program to tell
/// (a profile, a document, an entry without a file). May block (it asks the shell): keep the answer.
pub fn program_of(key: &str) -> Option<String> {
    let low = key.to_ascii_lowercase();
    if let Some(id) = low.strip_prefix(r"shell:appsfolder\") {
        if let Some((family, _)) = id.split_once('!').filter(|(f, _)| f.contains('_')) {
            return Some(format!("pkg:{family}"));
        }
        return program_of_file(&entry_target(key)?);
    }
    program_of_file(key)
}

pub(super) fn program_of_file(path: &str) -> Option<String> {
    let mut exe = path.to_ascii_lowercase();
    if exe.ends_with(".lnk") {
        exe = link(path).filter(|l| !l.args)?.target.to_ascii_lowercase();
    }
    if !exe.ends_with(".exe") {
        return None;
    }
    Some(package_of(&exe).unwrap_or(exe))
}

/// What a shortcut says: the file it points to ("" when it's not a file), whether it passes
/// arguments, and the AUMID it carries.
pub(crate) struct Link {
    pub target: String,
    pub args: bool,
    pub id: Option<String>,
}

pub(crate) fn link(lnk: &str) -> Option<Link> {
    com();
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(lnk), STGM_READ).ok()?;
        let (mut path, mut args) = ([0u16; 1024], [0u16; 1024]);
        _ = l.GetPath(&mut path, std::ptr::null_mut(), 0);
        let n = path.iter().position(|&c| c == 0).unwrap_or(0);
        let id = l.cast::<IPropertyStore>().and_then(|s| s.GetValue(&PKEY_AppUserModel_ID)).ok().map(|v| v.to_string());
        Some(Link {
            target: String::from_utf16_lossy(&path[..n]),
            args: l.GetArguments(&mut args).is_ok() && args[0] != 0,
            id: id.filter(|s| !s.is_empty()),
        })
    }
}

/// The first question to the Apps folder takes some 70 ms, once for the whole process (Windows loads its list of apps):
/// asked from a thread of its own as the program starts, the first list of windows finds half of that done.
pub fn warm() {
    lumbak_core::aside::spawn(|| in_apps_folder(&format!("{APPS}Microsoft.Windows.Explorer")));
}

/// The Apps folder has an entry for `key` (`shell:AppsFolder\<AUMID>`).
pub(crate) fn in_apps_folder(key: &str) -> bool {
    com();
    unsafe { SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(key), None).is_ok() }
}

/// The file an Apps-folder entry starts (none for Store apps).
pub(crate) fn entry_target(key: &str) -> Option<String> {
    entry_says(key, &PKEY_Link_TargetParsingPath)
}

pub(super) fn entry_says(key: &str, what: &PROPERTYKEY) -> Option<String> {
    com();
    unsafe {
        let item: IShellItem2 = SHCreateItemFromParsingName(&HSTRING::from(key), None).ok()?;
        let p = item.GetString(what).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s.filter(|s| !s.is_empty())
    }
}

/// What people call `app`: what the Apps folder says; else what the program's file says of itself (of
/// `window`'s program, for a key that names no file: a browser's profile); else the key's last part.
/// The first time for each app it asks the shell (a few ms); then it is kept.
// ponytail: on the calling thread. A program on a disk that sleeps would hold it: ask on a worker if
// that ever shows.
pub fn name(app: &str, window: Option<isize>) -> String {
    static KNOWN: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
    if let Some(name) = KNOWN.lock().unwrap().as_ref().and_then(|k| k.get(app)) {
        return name.clone();
    }
    com();
    let said = |p: PWSTR| {
        let s = unsafe { p.to_string() }.unwrap_or_default().trim().to_string();
        unsafe { CoTaskMemFree(Some(p.0 as _)) };
        Some(s).filter(|s| !s.is_empty())
    };
    let item = |key: &str| unsafe { SHCreateItemFromParsingName::<_, _, IShellItem2>(&HSTRING::from(key), None).ok() };
    let shown = || said(unsafe { item(app)?.GetDisplayName(SIGDN_NORMALDISPLAY) }.ok()?);
    let of_file = |exe: &str| said(unsafe { item(exe)?.GetString(&PKEY_FileDescription) }.ok()?);
    // (A shortcut, a document or a folder is called as the user sees it, whatever its program says of itself.)
    let listed = app.starts_with("shell:") || app.starts_with("::{") || Path::new(app).is_absolute() && !app.to_ascii_lowercase().ends_with(".exe");
    let name = if listed { shown() } else { of_file(app) }.or_else(|| of_file(&exe_path(HWND(window? as _))?));
    // (With no window to ask there may be a better answer later.)
    let sure = name.is_some() || window.is_some();
    let name = name.unwrap_or_else(|| last_part(app).to_string());
    if sure {
        KNOWN.lock().unwrap().get_or_insert_default().insert(app.to_string(), name.clone());
    }
    name
}

/// COM on the calling thread, for the shell. Nothing happens where it's already up.
pub(super) fn com() {
    unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
}

/// `C:\Windows`, lowercase.
pub(crate) fn windows_dir() -> String {
    std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()).to_ascii_lowercase()
}

// ---- Acting on a window
