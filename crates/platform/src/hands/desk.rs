//! The monitors and the windows of other programs: which there are, whose, and where they go. **What isn't to be touched isn't
//! told of either.**
use lumbak_core::line_up::LineUp;
use super::*;
use lumbak_core::wins::{Area, Monitor, beside, placed};
use windows::Win32::Foundation::LPARAM;
use windows::core::BOOL;

/// How long an app is waited for to show its window.
const OPENS: Duration = Duration::from_secs(20);

#[derive(Clone, PartialEq)]
pub(super) struct Target { pub handle: isize, pub pid: u32, pub app: String, pub place: Place, pub rect: Sides }

/// What kind of place that program's windows are. None: not to be touched.
fn place(exe: &str, class: &str) -> Option<Place> {
    let file = exe.rsplit('\\').next().unwrap_or_default().to_lowercase();
    let shell = ["searchhost.exe", "searchui.exe", "searchapp.exe", "startmenuexperiencehost.exe", "shellexperiencehost.exe", "lockapp.exe", "textinputhost.exe", "taskmgr.exe", "credentialuibroker.exe", "useraccountcontrolsettings.exe"];
    if file.is_empty() || pc::guarded(exe) || shell.contains(&&*file) { return None }
    if pc::commands(exe) || class == "ConsoleWindowClass" || class == "CASCADIA_HOSTING_WINDOW_CLASS" { return Some(Place::Commands) }
    // (Explorer's windows of files. Its others are the desktop, the taskbar and the Run box.)
    if file == "explorer.exe" { return matches!(class, "CabinetWClass" | "ExploreWClass").then_some(Place::Files) }
    Some(if file == "systemsettings.exe" { Place::Settings } else { Place::Plain })
}

pub(super) fn target(h: HWND) -> Res<Target> {
    let (pid, mut rect) = (wins::pid_of(h), RECT::default());
    if wins::ours(h.0 as isize) { return Err(NOT_THIS.into()) }
    let exe = wins::exe_path(h).ok_or(NOT_THIS)?;
    // (A Store app's window is its frame's: who is in it is what counts.)
    let key = wins::app_key(h).unwrap_or_else(|| exe.clone());
    let place = if pc::guarded(&key) { None } else { place(&exe, &wins::class(h)) }.ok_or(NOT_THIS)?;
    let place = if key.to_lowercase().contains("immersivecontrolpanel") { Place::Settings } else if pc::commands(&key) { Place::Commands } else { place };
    let process = unsafe { Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).map_err(|_| NOT_THIS)?) };
    if !pc::ordinary(*process) { return Err(NOT_THIS.into()) }
    unsafe { GetWindowRect(h, &mut rect) }.map_err(|_| GONE)?;
    if rect.right <= rect.left || rect.bottom <= rect.top { return Err(GONE.into()) }
    let app = clean(&wins::name(&key, Some(h.0 as isize)));
    Ok(Target { handle: h.0 as isize, pid, app, place, rect: sides(rect) })
}

/// The window the person was in: the one with the keyboard or, if that is ours, the one under it.
pub(super) fn front() -> Res<Target> {
    unsafe {
        let h = GetForegroundWindow();
        if !h.is_invalid() && !wins::ours(h.0 as isize) && !IsIconic(h).as_bool() { return target(h) }
        let mut h = GetTopWindow(None).unwrap_or_default();
        while !h.is_invalid() {
            let over = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0;
            if !over && !wins::ours(h.0 as isize) && wins::shown(h) && !IsIconic(h).as_bool() && !matches!(&*wins::class(h), "Progman" | "WorkerW") { return target(h) }
            h = GetWindow(h, GW_HWNDNEXT).unwrap_or_default();
        }
    }
    Err("There is no window open.".into())
}

/// It has the keyboard now, or it is brought: then what was in it still is.
pub(super) fn bring(target: &Target, live: &dyn Fn() -> bool) -> Res<()> {
    let h = HWND(target.handle as _);
    let has = || unsafe { GetForegroundWindow() } == h && !unsafe { IsIconic(h) }.as_bool();
    if has() { return Ok(()) }
    if !live() { return Err(GONE.into()) }
    let since = Instant::now();
    if unsafe { IsIconic(h) }.as_bool() {
        _ = unsafe { ShowWindowAsync(h, SW_RESTORE) };
        while unsafe { IsIconic(h) }.as_bool() && live() && since.elapsed() < Duration::from_millis(600) { std::thread::sleep(Duration::from_millis(10)); }
        if !live() { return Err(GONE.into()) }
    }
    unsafe { SwitchToThisWindow(h, true) };
    let mut again = Some(Duration::from_millis(300));
    while !has() {
        // (Windows gives the front only to who had the last input: see `keys::insist`.)
        if again.take_if(|after| since.elapsed() > *after).is_some() {
            crate::keys::nudge();
            _ = unsafe { SetForegroundWindow(h) };
        }
        if since.elapsed() > Duration::from_millis(1200) || !live() { return Err("That window doesn't come to the front.".into()) }
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(60));
    Ok(())
}

/// The windows there are for which that holds, front-most first.
pub(super) fn each(holds: impl Fn(HWND) -> bool) -> Vec<isize> {
    unsafe extern "system" fn one(h: HWND, out: LPARAM) -> BOOL {
        unsafe { &mut *(out.0 as *mut Vec<HWND>) }.push(h);
        true.into()
    }
    let mut all: Vec<HWND> = Vec::new();
    unsafe { _ = EnumWindows(Some(one), LPARAM(&raw mut all as isize)) };
    all.into_iter().filter(|h| holds(*h)).map(|h| h.0 as isize).collect()
}

fn apps() -> Vec<isize> { each(|h| wins::is_app_window(h) && !wins::ours(h.0 as isize)) }

pub(super) fn title(h: isize) -> String {
    let mut buf = [0u16; 512];
    let n = unsafe { GetWindowTextW(HWND(h as _), &mut buf) } as usize;
    clean(&String::from_utf16_lossy(&buf[..n]))
}

/// The monitors by the number Windows gives them, which is the one people see in its settings.
fn screens() -> Vec<Monitor> {
    unsafe extern "system" fn one(m: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> BOOL {
        let mut of = MONITORINFOEXW::default();
        of.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if unsafe { GetMonitorInfoW(m, (&raw mut of).cast()) }.as_bool() && let Some(monitor) = wins::monitor_of(m) {
            let number: u32 = of.szDevice.iter().filter_map(|c| char::from_u32((*c).into())?.to_digit(10)).fold(0, |n, d| n * 10 + d);
            unsafe { &mut *(out.0 as *mut Vec<(u32, Monitor)>) }.push((number, monitor));
        }
        true.into()
    }
    let mut all: Vec<(u32, Monitor)> = Vec::new();
    unsafe { _ = EnumDisplayMonitors(None, None, Some(one), LPARAM(&raw mut all as isize)) };
    all.line_up_by_key(|m| m.0);
    all.into_iter().map(|m| m.1).collect()
}

/// The one most of it is on.
fn on(screens: &[Monitor], at: Area) -> usize {
    let shared = |m: &Monitor| i64::from((at.right.min(m.all.right) - at.left.max(m.all.left)).max(0)) * i64::from((at.bottom.min(m.all.bottom) - at.top.max(m.all.top)).max(0));
    (0..screens.len()).max_by_key(|n| shared(&screens[*n])).unwrap_or(0)
}

fn seen(h: isize) -> Option<Area> { wins::place(h).map(wins::area) }

pub(super) fn screen(number: Option<u8>) -> Res<()> {
    let there = screens().len();
    if number.is_some_and(|n| usize::from(n) > there) { Err(format!("There are only {there} monitors.")) } else { Ok(()) }
}

/// All of it, told: the monitors, and the windows with their numbers. (A title may be a letter's, or a page's: only those of the apps whose words may be told.)
pub(super) fn told(numbers: &mut Vec<(isize, u32)>, leave: &Leave) -> String {
    let (screens, front) = (screens(), unsafe { GetForegroundWindow() }.0 as isize);
    let main = screens.iter().find(|m| (m.all.left, m.all.top) == (0, 0)).map(|m| m.all).unwrap_or_default();
    let monitors: Vec<String> = screens.iter().enumerate().map(|(n, m)| format!("{} ({}, {}x{})", n + 1, if m.all == main { "the main one" } else { beside(main, m.all) }, m.all.size().0, m.all.size().1)).collect();
    let mut out = format!("Monitors: {}.\nWindows, the last used first:\n", monitors.join("; "));
    for h in apps() {
        let title = title(h);
        if title.is_empty() { continue }
        let Ok(target) = target(HWND(h as _)) else { continue };
        let how = if unsafe { IsIconic(HWND(h as _)) }.as_bool() { ", minimized" } else if h == front { ", in front" } else { "" };
        let title = if leave.tells(&target.app) { format!(" \"{title}\"") } else { String::new() };
        out += &format!("{} {}{title}, monitor {}{how}\n", number(numbers, h, target.pid), target.app, seen(h).map_or(0, |at| on(&screens, at)) + 1);
    }
    out
}

/// The window's number, for as long as the task lasts: the same always, and nobody else's after it.
pub(super) fn number(numbers: &mut Vec<(isize, u32)>, h: isize, pid: u32) -> u32 {
    let at = numbers.iter().position(|w| *w == (h, pid)).unwrap_or_else(|| { numbers.push((h, pid)); numbers.len() - 1 });
    at as u32 + 1
}

/// On which monitor it is, by its number.
pub(super) fn monitor(h: isize) -> usize { seen(h).map_or(0, |at| on(&screens(), at)) + 1 }

/// It goes there. Whoever says it waits for nothing: the window may hang.
pub(super) fn put(target: &Target, spot: Spot, monitor: Option<u8>, live: &dyn Fn() -> bool) -> Res<()> {
    let h = HWND(target.handle as _);
    if !live() { return Err(GONE.into()) }
    let screens = screens();
    let there = seen(target.handle).map_or(0, |at| on(&screens, at));
    let to = match monitor { Some(n) => usize::from(n) - 1, None => there };
    let (from, to) = (screens.get(there).copied().ok_or(GONE)?, screens.get(to).copied().ok_or("There is no such monitor.")?);
    let (whole, away) = unsafe { (IsZoomed(h).as_bool(), IsIconic(h).as_bool()) };
    let moves = |spot| wins::put(target.handle, |seen, resizes| Some(placed(&from, &to, seen, spot, resizes))).map(|_| ()).ok_or_else(|| GONE.to_string());
    let show = |how| _ = unsafe { ShowWindowAsync(h, how) };
    match spot {
        Spot::Minimise => { wins::minimize(target.handle); return Ok(()) }
        Spot::Front if from.all == to.all => {}
        Spot::Restore => {
            if whole || away { show(SW_RESTORE); }
            if from.all != to.all { moves(Spot::Move)?; }
        }
        // (One that filled its monitor fills the other.)
        Spot::Front | Spot::Move | Spot::Maximise => {
            let fills = spot == Spot::Maximise || whole;
            if from.all != to.all { moves(Spot::Move)?; settle(target.handle, live); }
            if fills { show(SW_MAXIMIZE); }
        }
        half => moves(half)?,
    }
    settle(target.handle, live);
    bring(target, live)
}

/// Until it stays where it is, or a moment.
fn settle(h: isize, live: &dyn Fn() -> bool) {
    let (since, mut was) = (Instant::now(), seen(h));
    while live() && since.elapsed() < Duration::from_millis(900) {
        std::thread::sleep(Duration::from_millis(90));
        let now = seen(h);
        if since.elapsed() > Duration::from_millis(180) && now == was { return }
        was = now;
    }
}

/// The app's window, that was there or that comes once it is started. (Its own entry in Windows' list, as Start does: nothing in it
/// comes from who asked.)
pub(super) fn open(name: &str, live: &dyn Fn() -> bool) -> Res<Target> {
    let apps_there = pc::apps().ok_or("Windows doesn't say which apps there are.")?;
    let app = pc::called(&apps_there, &lumbak_core::search::fold(name)).ok_or("There is no app called so. Ask the person, or use another name.")?;
    if [&app.name, &app.key, &app.target].into_iter().any(|s| pc::commands(s)) { return Err("Lumbi doesn't open that one: only the person does.".into()) }
    let was = apps();
    if let Some(window) = pc::window(app, &was, false) {
        bring(&target(HWND(window.handle as _))?, live)?;
        settle(window.handle, live);
        return target(HWND(window.handle as _))
    }
    if !live() { return Err(GONE.into()) }
    let what = HSTRING::from(&app.key);
    if unsafe { ShellExecuteW(None, w!("open"), &what, PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) }.0 as isize <= 32 { return Err("It couldn't be opened.".into()) }
    let (since, mut found): (_, Option<(isize, Instant)>) = (Instant::now(), None);
    while live() && since.elapsed() < OPENS {
        std::thread::sleep(Duration::from_millis(100));
        let now = apps();
        // (One that is started by another program than its own is the new one that has the keyboard, after a while.)
        let new = || {
            let h = unsafe { GetForegroundWindow() }.0 as isize;
            (since.elapsed() > Duration::from_secs(4) && now.contains(&h) && !was.contains(&h)).then_some(h)
        };
        let Some(h) = pc::window(app, &now, false).map(|w| w.handle).or_else(new) else { found = None; continue };
        if found.is_none_or(|f| f.0 != h) { found = Some((h, Instant::now())); }
        // (What only says that it is starting has no frame, and goes.)
        let framed = unsafe { GetWindowLongPtrW(HWND(h as _), GWL_STYLE) } as u32 & (WS_THICKFRAME.0 | WS_MINIMIZEBOX.0) != 0;
        let long = found.map_or(Duration::ZERO, |f| f.1.elapsed());
        if long > Duration::from_millis(if framed { 400 } else { 6000 }) && let Ok(target) = target(HWND(h as _)) {
            // (It may come behind.)
            _ = bring(&target, live);
            return Ok(target)
        }
    }
    Err("It was opened, but its window didn't come. Ask for the windows.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_windows_that_are_not_touched() {
        for (exe, class) in [(r"C:\Windows\explorer.exe", "#32770"), (r"C:\Windows\explorer.exe", "Shell_TrayWnd"), (r"C:\Windows\System32\consent.exe", ""), (r"C:\a\lumbak.exe", ""), (r"C:\Windows\SystemApps\x\SearchHost.exe", ""), (r"C:\Windows\regedit.exe", ""), ("", "")] {
            assert!(place(exe, class).is_none(), "{exe} {class}");
        }
        assert!(place(r"C:\Windows\explorer.exe", "CabinetWClass") == Some(Place::Files) && place(r"C:\Windows\System32\cmd.exe", "ConsoleWindowClass") == Some(Place::Commands));
        assert!(place(r"C:\p\notepad.exe", "Notepad") == Some(Place::Plain));
    }

    #[test]
    fn a_window_keeps_its_number() {
        let mut all = Vec::new();
        assert_eq!([(5, 1), (9, 1), (5, 1), (5, 2)].map(|(h, pid)| number(&mut all, h, pid)), [1, 2, 1, 3], "another window with a handle used before is another");
    }

    #[test]
    fn it_is_on_the_monitor_that_has_most_of_it() {
        let area = |left, right| Area { left, top: 0, right, bottom: 1000 };
        let screens = [area(0, 1000), area(-1000, 0)].map(|all| Monitor { all, work: all, dpi: 96 });
        assert_eq!([area(-100, 500), area(-700, 100), area(-900, -100)].map(|at| on(&screens, at)), [0, 1, 1]);
    }
}
