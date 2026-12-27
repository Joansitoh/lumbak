//! One local step, on a short worker. Never send keys, follow a shortcut supplied by a caller,
//! or pick a window by its title. The only address with a variable part is a search.
use crate::{brightness, media, notes, power, programs, radios, status, wins};
use lumbak_core::lumbi::{Action, App, Page, Switch, Ticket};
use lumbak_core::search::{Item, fold};
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::Shell::{IShellDispatch, Shell, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::{SW_SHOWNORMAL, SwitchToThisWindow};
use windows::core::{HSTRING, Owned, PCWSTR, w};

pub fn last_input() -> Option<u32> {
    let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, ..Default::default() };
    unsafe { GetLastInputInfo(&mut info) }.as_bool().then_some(info.dwTime)
}

fn ordinary(process: HANDLE) -> bool {
    unsafe {
        let (mut h, mut e, mut size) = (HANDLE::default(), TOKEN_ELEVATION::default(), 0);
        if OpenProcessToken(process, TOKEN_QUERY, &mut h).is_err() { return false }
        let h = Owned::new(h);
        GetTokenInformation(*h, TokenElevation, Some((&raw mut e).cast()), size_of_val(&e) as u32, &mut size).is_ok() && e.TokenIsElevated == 0
    }
}

fn protected(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    ["sechealth", "securityhealth", "windows security", "seguridad de windows", "lumbak", "consent.exe", "logonui",
        "credentialui", "cmd.exe", "powershell", "pwsh", "terminal", "wscript", "cscript", "mshta", "rundll32", "regedit",
        "msiexec", "unins", "install", "setup.exe"].iter().any(|needle| value.contains(needle))
}

fn installed(items: &[Item], name: &str) -> Option<String> {
    let mut found = items.iter().filter(|i| fold(&i.name) == name);
    let i = found.next()?;
    if found.next().is_some() || [&i.name, &i.key, &i.target].into_iter().any(|s| protected(s)) { return None }
    // A package id has no arguments. For a desktop shortcut take only its installed program,
    // never its arguments, working directory or verb.
    if i.target.is_empty() && let Some(id) = i.key.strip_prefix(r"shell:AppsFolder\")
        && id.contains('!') && id.chars().all(|c| c.is_ascii_alphanumeric() || ".-_!".contains(c)) {
        return Some(i.key.clone());
    }
    let exe = if i.target.is_empty() { &i.key } else { &i.target };
    let bytes = exe.as_bytes();
    (bytes.first()?.is_ascii_alphabetic() && bytes.get(1..3) == Some(b":\\") && exe.to_ascii_lowercase().ends_with(".exe")
        && !exe[3..].contains([':', '"', '/', '\0']) && !exe.contains(r"\..\")).then(|| exe.clone())
}

/// The exact window shown in a close question must still be the only matching window.
#[derive(Clone, PartialEq, Eq)]
pub struct Window {
    handle: isize,
    pid: u32,
    key: String,
}

fn window(key: &str, windows: &[isize]) -> Option<Window> {
    let mut found = None;
    for &handle in windows {
        let h = HWND(handle as _);
        if wins::ours(handle) || !wins::is_app_window(h) { continue }
        let pid = wins::pid_of(h);
        let Some(exe) = wins::exe_path(h) else { continue };
        if protected(&exe) || !(wins::same_key(key, &exe) || wins::same_key(key, &wins::canonical_app(&exe))) { continue }
        let process = unsafe { Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?) };
        if found.is_some() || !ordinary(*process) || wins::pid_of(h) != pid { return None }
        found = Some(Window { handle, pid, key: key.into() });
    }
    found
}

fn app(name: &str) -> Option<String> {
    installed(&programs::apps(Default::default()).ok()?, name)
}

pub fn closing(name: &str, windows: &[isize]) -> Option<Window> {
    status::com();
    window(&app(name)?, windows)
}

fn page(p: Page) -> &'static str {
    match p {
        Page::Settings => "ms-settings:", Page::Sound => "ms-settings:sound", Page::Display => "ms-settings:display",
        Page::Night => "ms-settings:nightlight", Page::Wifi => "ms-settings:network-wifi", Page::Bluetooth => "ms-settings:bluetooth",
        Page::Notifications => "ms-settings:notifications", Page::Apps => "ms-settings:appsfeatures", Page::Update => "ms-settings:windowsupdate",
    }
}

pub const SEARCH: &str = "https://www.google.com/search?q=";

pub fn search(query: &str) -> String {
    use std::fmt::Write;
    let mut url = SEARCH.to_string();
    for b in query.bytes() {
        if b.is_ascii_alphanumeric() { url.push(char::from(b)); }
        else { _ = write!(url, "%{b:02X}"); }
    }
    url
}

/// The app owns the timer. Every other step uses one of Windows' own operations.
pub fn run(action: &Action, ticket: &Ticket, input: u32, bar: isize, windows: &[isize], closing: Option<&Window>) -> bool {
    let live = || ticket.allows(action) && last_input() == Some(input);
    if !action.valid() || !live() || !ordinary(unsafe { GetCurrentProcess() }) { return false }
    status::com();
    let launch = |what: &str| {
        let what = HSTRING::from(what);
        live() && unsafe { ShellExecuteW(None, w!("open"), &what, PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) }.0 as isize > 32
    };
    match action {
        Action::App(how, name) => {
            let Some(key) = app(name) else { return false };
            if *how == App::Open { return launch(&key) }
            let Some(w) = window(&key, windows) else { return false };
            if !live() { return false }
            if *how == App::Close {
                if Some(&w) != closing { return false }
                wins::close_window(w.handle);
            } else {
                unsafe { SwitchToThisWindow(HWND(w.handle as _), true) };
            }
            true
        }
        Action::Volume(_) | Action::Switch(Switch::Mute, _) => {
            let Ok(out) = status::enumerator().and_then(|en| status::output(&en)) else { return false };
            unsafe {
                if let Action::Volume(change) = action {
                    let Ok(now) = out.GetMasterVolumeLevelScalar() else { return false };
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
        Action::Play(_) | Action::Next | Action::Previous => media::ask(|s| {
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
        Action::Stop | Action::Listen | Action::Timer(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_unique_installed_program() {
        let item = |target: &str| Item { name: "Paint".into(), target: target.into(), ..Default::default() };
        let ok = item(r"C:\Apps\paint.exe");
        assert!(installed(std::slice::from_ref(&ok), "paint").is_some());
        assert!(installed(&[ok.clone(), ok], "paint").is_none());
        for target in [r"C:\a.cmd", r"\\server\paint.exe", "https://example.com", r"C:\cmd.exe", r"C:\a.exe -x", r"C:\setup.exe"] {
            assert!(installed(&[item(target)], "paint").is_none());
        }
    }

    #[test]
    fn no_second_parameter() {
        assert_eq!(search("a&b +"), "https://www.google.com/search?q=a%26b%20%2B");
    }
}
