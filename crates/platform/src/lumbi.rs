//! One order done on the PC, on a short worker, with what Windows has for it: no key is typed and nothing is clicked. No
//! window is chosen by its title, and the only address with something of the person's in it is a search.
use crate::{brightness, media, notes, power, programs, radios, status, wins};
use lumbak_core::lumbi::{Action, App, Page, Switch, Ticket, Tool};
use lumbak_core::search::{Index, Item, Started, fold};
use std::sync::{Arc, Mutex, PoisonError};
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::Shell::{IShellDispatch, Shell, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::{SW_SHOWNORMAL, SwitchToThisWindow};
use windows::core::{HSTRING, Owned, PCWSTR, w};

/// That process has no more rights than its user does.
pub(crate) fn ordinary(process: HANDLE) -> bool {
    unsafe {
        let (mut h, mut e, mut size) = (HANDLE::default(), TOKEN_ELEVATION::default(), 0);
        if OpenProcessToken(process, TOKEN_QUERY, &mut h).is_err() { return false }
        let h = Owned::new(h);
        GetTokenInformation(*h, TokenElevation, Some((&raw mut e).cast()), size_of_val(&e) as u32, &mut size).is_ok() && e.TokenIsElevated == 0
    }
}

/// What is never opened, closed nor touched: what guards Windows, what changes it, and ourselves.
pub(crate) fn guarded(value: &str) -> bool {
    has(value, &["sechealth", "securityhealth", "windows security", "seguridad de windows", "segurança do windows", "lumbak", "consent.exe", "logonui", "credentialui", "regedit", "mmc.exe", "wscript", "cscript", "mshta", "rundll32", "msiexec", "unins", "setup.exe"])
}

/// Where what is typed is an order for the PC. Only the person opens one, and nothing is typed there.
pub(crate) fn commands(value: &str) -> bool {
    has(value, &["cmd.exe", "powershell", "pwsh", "terminal", "wsl", "bash", "conhost", "alacritty", "wezterm", "mintty"])
}

fn has(value: &str, any: &[&str]) -> bool {
    let value = value.to_lowercase();
    any.iter().any(|one| value.contains(one))
}

/// The installed apps, as Windows' Start lists them, and what finds one by its name.
type Apps = Arc<(Vec<Item>, Index)>;

/// They are read when something was installed or removed since, and let go with the widget.
static APPS: Mutex<Option<(u64, Apps)>> = Mutex::new(None);

/// Tens of ms the first time: ask before it is needed, on a worker.
pub fn apps() -> Option<Apps> {
    status::com();
    let stamp = programs::stamp();
    let mut kept = APPS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((of, apps)) = &*kept && *of == stamp { return Some(apps.clone()) }
    let items = programs::apps(Default::default()).ok()?;
    let apps = Arc::new((items.clone(), Index::new(items)));
    *kept = Some((stamp, apps.clone()));
    Some(apps)
}

pub fn forget_apps() {
    *APPS.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// The app that is called so: by its whole name or, as in Start, by the one that is found best, a typo included.
pub(crate) fn called<'a>((items, index): &'a (Vec<Item>, Index), name: &str) -> Option<&'a Item> {
    let mut same = items.iter().filter(|i| fold(&i.name) == name);
    let found = match (same.next(), same.next()) {
        (Some(one), None) => one,
        (Some(_), Some(_)) => return None,
        _ => {
            let apps = index.apps();
            let key = index.search(name, &Started::default(), usize::MAX).into_iter().find_map(|n| apps.get(n)).map(|e| &e.key)?;
            items.iter().find(|i| *i.key == **key)?
        }
    };
    (![&found.name, &found.key, &found.target].into_iter().any(|s| guarded(s))).then_some(found)
}

/// The exact window a question was about.
#[derive(Clone, PartialEq, Eq)]
pub struct Window {
    pub(crate) handle: isize,
    pid: u32,
    key: String,
    /// What its app is called.
    pub name: String,
}

/// The first of those windows, front-most first, that is that app's; for `only`, none if there is another.
pub(crate) fn window(app: &Item, windows: &[isize], only: bool) -> Option<Window> {
    let mut found: Option<Window> = None;
    for &handle in windows {
        let h = HWND(handle as _);
        if wins::ours(handle) || !wins::is_app_window(h) { continue }
        let pid = wins::pid_of(h);
        let Some(exe) = wins::exe_path(h) else { continue };
        if guarded(&exe) || !(wins::same_key(&app.key, &exe) || wins::app_key(h).is_some_and(|k| wins::same_key(&app.key, &k)) || !app.target.is_empty() && wins::same_key(&app.target, &exe)) { continue }
        if found.is_some() { return None }
        let process = unsafe { Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?) };
        if !ordinary(*process) || wins::pid_of(h) != pid { return None }
        found = Some(Window { handle, pid, key: app.key.clone(), name: app.name.clone() });
        if !only { break }
    }
    found
}

/// The window an order to close that app is about. None: it has none, or several.
pub fn closing(name: &str, windows: &[isize]) -> Option<Window> {
    window(called(&*apps()?, name)?, windows, true)
}

fn page(p: Page) -> &'static str {
    match p {
        Page::Settings => "ms-settings:", Page::Sound => "ms-settings:sound", Page::Display => "ms-settings:display",
        Page::Night => "ms-settings:nightlight", Page::Wifi => "ms-settings:network-wifi", Page::Bluetooth => "ms-settings:bluetooth",
        Page::Notifications => "ms-settings:notifications", Page::Apps => "ms-settings:appsfeatures", Page::Update => "ms-settings:windowsupdate",
    }
}

/// The address of that search, all of it in it: nothing in the words can be another part of an address.
pub fn search(query: &str) -> String {
    use std::fmt::Write;
    let mut url = "https://www.google.com/search?q=".to_string();
    for b in query.bytes() {
        if b.is_ascii_alphanumeric() { url.push(char::from(b)); }
        else { _ = write!(url, "%{b:02X}"); }
    }
    url
}

/// What came of an order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Done { Yes, No, NoApp }

/// The order, done. The timer is the app's own, and isn't done here. `windows`: those there are, front-most first. The
/// ticket is looked at after every wait, right before each thing that changes something.
pub fn run(action: &Action, ticket: &Ticket, by_model: bool, bar: isize, windows: &[isize], closing: Option<&Window>) -> Done {
    let tool = Tool::Local(action.clone());
    let live = || crate::awake::now() && ticket.allows(&tool);
    if !action.valid() || !live() || !ordinary(unsafe { GetCurrentProcess() }) { return Done::No }
    status::com();
    let launch = |what: &str| {
        let what = HSTRING::from(what);
        live() && unsafe { ShellExecuteW(None, w!("open"), &what, PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) }.0 as isize > 32
    };
    let done = match action {
        Action::App(how, name) => {
            let Some(apps) = apps() else { return Done::No };
            let Some(app) = called(&apps, name) else { return Done::NoApp };
            if by_model && [&app.name, &app.key, &app.target].into_iter().any(|s| commands(s)) { return Done::No }
            match how {
                // (Its own entry in Windows' list, as Start does: nothing in it comes from who asked.)
                App::Open => launch(&app.key),
                App::Switch => match window(app, windows, false) {
                    Some(w) => live() && { unsafe { SwitchToThisWindow(HWND(w.handle as _), true) }; true },
                    None => return Done::NoApp,
                },
                App::Close => {
                    let same = closing.is_some_and(|w| window(app, windows, true).as_ref() == Some(w));
                    same && live() && { closing.iter().for_each(|w| wins::close_window(w.handle)); true }
                }
            }
        }
        Action::Volume(_) | Action::Switch(Switch::Mute, _) => {
            let Ok(out) = status::enumerator().and_then(|en| status::output(&en)) else { return Done::No };
            unsafe {
                if let Action::Volume(change) = action {
                    let Ok(now) = out.GetMasterVolumeLevelScalar() else { return Done::No };
                    let to = change.from((now * 100.0).round() as u8);
                    live() && out.SetMasterVolumeLevelScalar(f32::from(to) / 100.0, std::ptr::null()).is_ok()
                } else {
                    live() && out.SetMute(matches!(action, Action::Switch(_, true)), std::ptr::null()).is_ok()
                }
            }
        }
        Action::Brightness(by) => brightness::adjust(&brightness::of(bar), |now| live().then(|| by.from(now))),
        Action::Switch(Switch::Quiet, on) => {
            notes::set_quiet_while(*on, live);
            notes::quieted() == Some(*on)
        }
        Action::Switch(kind, on) => radios::set_while(if *kind == Switch::Wifi { radios::Kind::Wifi } else { radios::Kind::Bluetooth }, *on, live),
        Action::Play(_) | Action::Next | Action::Previous => media::ask(media::SHOWN, |s| {
            if !live() { return Ok(false) }
            match action {
                Action::Play(true) => s.TryPlayAsync()?,
                Action::Play(false) => s.TryPauseAsync()?,
                Action::Next => s.TrySkipNextAsync()?,
                _ => s.TrySkipPreviousAsync()?,
            }.join()
        }),
        Action::Desktop => unsafe {
            CoCreateInstance::<_, IShellDispatch>(&Shell, None, CLSCTX_ALL).is_ok_and(|shell| live() && shell.MinimizeAll().is_ok())
        },
        Action::Lock => live() && power::run(power::Action::Lock),
        Action::Screenshot => launch("ms-screenclip:"),
        Action::Page(p) => launch(page(*p)),
        Action::Web(query) => launch(&search(query)),
        Action::Stop | Action::Listen | Action::Help | Action::Timer(_) => false,
    };
    if done { Done::Yes } else { Done::No }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some(names: &[(&str, &str)]) -> (Vec<Item>, Index) {
        let items: Vec<Item> = names.iter().map(|(name, target)| Item { name: (*name).into(), key: format!(r"shell:AppsFolder\{name}"), target: (*target).into(), ..Default::default() }).collect();
        (items.clone(), Index::new(items))
    }

    #[test]
    fn an_app_is_found_as_people_call_it() {
        let apps = some(&[("Google Chrome", r"C:\chrome.exe"), ("Paint", ""), ("Paint 3D", ""), ("Spotify", ""), ("Bloc de notas", ""), ("Visual Studio Code", r"C:\Code.exe")]);
        for (said, is) in [("chrome", "Google Chrome"), ("paint", "Paint"), ("spotfy", "Spotify"), ("bloc de notas", "Bloc de notas"), ("vscode", "Visual Studio Code")] {
            assert_eq!(called(&apps, said).map(|i| i.name.as_str()), Some(is), "{said}");
        }
        assert!(called(&apps, "photoshop").is_none() && called(&apps, "a new document").is_none());
    }

    #[test]
    fn two_with_one_name_and_what_guards_windows_are_not_opened() {
        assert!(called(&some(&[("Paint", "a"), ("Paint", "b")]), "paint").is_none());
        for (name, target) in [("Windows Security", ""), ("Seguridad de Windows", ""), ("Registry", r"C:\Windows\regedit.exe"), ("lumbak", ""), ("Tool", r"C:\Tool\unins000.exe")] {
            assert!(called(&some(&[(name, target)]), &fold(name)).is_none(), "{name}");
        }
    }

    #[test]
    fn a_search_is_only_a_search() {
        assert_eq!(search("a&b +ñ"), "https://www.google.com/search?q=a%26b%20%2B%C3%B1");
    }
}
