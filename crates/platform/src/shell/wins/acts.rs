//! What is done to a window, and where it is: brought forward, put on a monitor, closed; and starting an app.

use super::*;

/// What the keys lumbak types itself carry (`dwExtraInfo`), "LMBK" as in v1: a Win key hook lets
/// these through untouched.
pub const SENT: usize = 0x4C4D_424B;

/// Where a window is, in screen px: what is seen of it (its own box has borders nobody draws).
/// Minimised: where it goes back to.
pub fn place(hwnd: isize) -> Option<RECT> {
    let h = HWND(hwnd as _);
    unsafe {
        if IsIconic(h).as_bool() {
            let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            GetWindowPlacement(h, &mut p).ok()?;
            // ponytail: this box is in px of the work area, which are the screen's unless a taskbar
            // is at the top or the left. Taken away when a bar of ours can be there.
            if p.flags.0 & 2 == 0 {
                return Some(p.rcNormalPosition);
            }
            // It was filling its monitor, and will again.
            let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            return GetMonitorInfoW(MonitorFromRect(&p.rcNormalPosition, MONITOR_DEFAULTTONEAREST), &mut m).as_bool().then_some(m.rcWork);
        }
        let mut r = RECT::default();
        DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as _, size_of::<RECT>() as u32).ok()?;
        Some(r)
    }
}

/// The window in front, or the one it belongs to that is `listed` (a dialog in front is its app's window for a
/// switcher). None: the desktop, a panel of the shell's or of ours.
pub fn front(listed: impl Fn(isize) -> bool) -> Option<isize> {
    let mut h = crate::keys::front();
    while !h.is_invalid() {
        if listed(h.0 as isize) {
            return Some(h.0 as isize);
        }
        h = unsafe { GetWindow(h, GW_OWNER) }.ok()?;
    }
    None
}

/// The monitor a window is on, by its number; minimised, the one it goes back to.
pub fn monitor(hwnd: isize) -> isize {
    unsafe { MonitorFromWindow(HWND(hwnd as _), MONITOR_DEFAULTTONEAREST) }.0 as isize
}

/// And the one the pointer is on.
pub fn monitor_pointed() -> isize {
    let mut at = POINT::default();
    unsafe {
        _ = GetCursorPos(&mut at);
        MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST).0 as isize
    }
}

/// Bring a window to the front (restoring it if minimized).
pub fn activate(hwnd: isize) {
    // One that waits for a dialog of its own can't take the keyboard: the dialog can. (Minimised, the dialog is
    // hidden with it, and it is the window that comes back.)
    let h = HWND(hwnd as _);
    let itself = unsafe { IsWindowEnabled(h).as_bool() || IsIconic(h).as_bool() };
    let hwnd = if itself { hwnd } else { unsafe { GetLastActivePopup(h) }.0 as isize };
    let front = || unsafe { GetForegroundWindow() };
    let start = is_start_host(front());
    // A minimised one is put back by Windows itself, and brought once it is back. Brought as it is, it is told to come
    // back by a message of its own, and one program was seen to stay minimised with the keyboard, with Windows' error
    // sound, until a second click.
    if unsafe { IsIconic(HWND(hwnd as _)).as_bool() } {
        if told(hwnd, |h| unsafe { ShowWindowAsync(h, SW_RESTORE).ok() }, SC_RESTORE, Do::Bring) {
            lumbak_core::aside::spawn(move || {
                for _ in 0..20 {
                    if !unsafe { IsIconic(HWND(hwnd as _)).as_bool() } {
                        break;
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                unsafe { SwitchToThisWindow(HWND(hwnd as _), true) };
            });
        }
    } else {
        // Unlike SetForegroundWindow this isn't blocked for a non-foreground caller.
        unsafe { SwitchToThisWindow(HWND(hwnd as _), true) };
    }
    // ...but it does nothing while Windows' Start holds the focus: it is closed with Escape. Then
    // retry until the window has the focus (Start gives it back to the previous window a moment later).
    // ponytail: only Start and search. Quick Settings and notifications hold the focus the same way;
    // v1 closes them on the press (`flyouts::press`), and once that file is here a press that closed
    // one must take this path too (v1: `flyouts::pressed`).
    if start {
        unsafe {
            keybd_event(VK_ESCAPE.0 as u8, 0, KEYBD_EVENT_FLAGS(0), SENT);
            keybd_event(VK_ESCAPE.0 as u8, 0, KEYEVENTF_KEYUP, SENT);
        }
        lumbak_core::aside::spawn(move || {
            for _ in 0..20 {
                thread::sleep(Duration::from_millis(50));
                unsafe {
                    SwitchToThisWindow(HWND(hwnd as _), true);
                    if GetForegroundWindow() == HWND(hwnd as _) {
                        return;
                    }
                }
            }
        });
    }
}

/// `h` is Windows' Start or its search: Windows 11's hosts, Windows 10's two (SearchUI before 2004).
/// Windows' Start or its search has the keyboard: [`activate`] would have to close it.
pub fn start_in_front() -> bool {
    is_start_host(unsafe { GetForegroundWindow() })
}

pub(super) fn is_start_host(h: HWND) -> bool {
    let exe = exe_path(h).unwrap_or_default().to_ascii_lowercase();
    ["\\startmenuexperiencehost.exe", "\\searchhost.exe", "\\searchapp.exe", "\\searchui.exe"].iter().any(|s| exe.ends_with(*s))
}

/// Those that would have a button if Windows didn't keep them off the screen, from the front, without the minimised: most are of another
/// desktop, and some of a Store app that sleeps.
pub(crate) fn elsewhere() -> Vec<HWND> {
    every().into_iter().filter(|h| visible(*h) && !owned(*h) && cloaked(*h) && !unsafe { IsIconic(*h) }.as_bool()).collect()
}

/// The dialogs and the like that are on the screen: of some app, with no button of their own.
pub fn loose() -> Vec<isize> {
    every().into_iter().filter(|h| shown(*h) && !is_app_window(*h) && !unsafe { IsIconic(*h) }.as_bool()).map(|h| h.0 as isize).collect()
}

/// Minimize a window, without waiting for it: it may hang.
pub fn minimize(hwnd: isize) {
    told(hwnd, |h| unsafe { ShowWindowAsync(h, SW_MINIMIZE).ok() }, SC_MINIMIZE, Do::Minimize);
}

/// As the button of its frame does: as big as its monitor, or back to the size it had.
pub fn grow(hwnd: isize) {
    let h = HWND(hwnd as _);
    unsafe { _ = PostMessageW(Some(h), WM_SYSCOMMAND, WPARAM(if IsZoomed(h).as_bool() { SC_RESTORE } else { SC_MAXIMIZE } as usize), LPARAM(0)) };
}

/// Back from minimised.
pub fn bring_back(hwnd: isize) {
    unsafe { _ = PostMessageW(Some(HWND(hwnd as _)), WM_SYSCOMMAND, WPARAM(SC_RESTORE as usize), LPARAM(0)) };
}

/// `tell` tells a window something, and whether it was told. Windows keeps from the bar those of an administrator (UIPI: "access
/// denied"). What the buttons of its own frame send it has been seen to come through, so that is what it is sent then; and if it
/// doesn't, the helper is asked (`crate::admin`).
pub(super) fn told(hwnd: isize, tell: impl Fn(HWND) -> Result<()>, button: u32, what: Do) -> bool {
    let h = HWND(hwnd as _);
    let refused = |r: Result<()>| r.is_err_and(|e| e.code() == ERROR_ACCESS_DENIED.to_hresult());
    // (It may fail for no reason said: then the last one would be somebody else's.)
    unsafe { SetLastError(WIN32_ERROR(0)) };
    if !refused(tell(h)) || !refused(unsafe { PostMessageW(Some(h), WM_SYSCOMMAND, WPARAM(button as usize), LPARAM(0)) }) {
        return true;
    }
    admin::instead(what, hwnd);
    false
}

/// Whether this process made that window: all a trial may touch.
pub fn ours(hwnd: isize) -> bool {
    pid_of(HWND(hwnd as _)) == unsafe { GetCurrentProcessId() }
}

/// The monitors there are, for `core` to choose among.
pub(crate) fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, to: LPARAM) -> BOOL {
        unsafe { (*(to.0 as *mut Vec<Monitor>)).extend(monitor_of(m)) };
        true.into()
    }
    let mut all = Vec::new();
    unsafe { _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&raw mut all as isize)) };
    all
}

/// A monitor, for the user to choose one: what it is known by, which stays while it is plugged where it is; the number Windows gives
/// it; and where it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub id: String,
    pub number: u32,
    pub at: Area,
}

/// The monitors there are, by where they stand. Asks each its name: a millisecond or two.
pub fn places() -> Vec<Place> {
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, to: LPARAM) -> BOOL {
        unsafe { (*(to.0 as *mut Vec<HMONITOR>)).push(m) };
        true.into()
    }
    let mut all = Vec::new();
    unsafe { _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&raw mut all as isize)) };
    let mut all: Vec<Place> = all.into_iter().filter_map(place_of).collect();
    lumbak_core::order::few(&mut all, |p| (p.at.left, p.at.top));
    all
}

pub(super) fn place_of(m: HMONITOR) -> Option<Place> {
    const INTERFACE: u32 = 1; // (EDD_GET_DEVICE_INTERFACE_NAME)
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    let mut device = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
    unsafe {
        GetMonitorInfoW(m, (&raw mut info).cast()).ok().ok()?;
        _ = EnumDisplayDevicesW(PCWSTR(info.szDevice.as_ptr()), 0, &mut device, INTERFACE);
    }
    let long = |text: &[u16]| text.iter().position(|c| *c == 0).unwrap_or(text.len());
    // (Its make and its number are nobody's business: only a sum of them is kept. One that says nothing goes by its place.)
    let name = if device.DeviceID[0] == 0 { &info.szDevice[..] } else { &device.DeviceID[..] };
    let sum = name[..long(name)].iter().fold(0x811C_9DC5u32, |sum, c| (sum ^ u32::from(*c)).wrapping_mul(0x0100_0193));
    let number = String::from_utf16_lossy(&info.szDevice[..long(&info.szDevice)]).chars().filter(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0);
    Some(Place { id: format!("{sum:08x}"), number, at: area(info.monitorInfo.rcMonitor) })
}

pub(crate) fn monitor_of(m: HMONITOR) -> Option<Monitor> {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let (mut dpi, mut _y) = (96, 96);
    unsafe {
        GetMonitorInfoW(m, &mut info).ok().ok()?;
        _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dpi, &mut _y);
    }
    Some(Monitor { all: area(info.rcMonitor), work: area(info.rcWork), dpi })
}

pub(crate) fn area(r: RECT) -> Area {
    Area { left: r.left, top: r.top, right: r.right, bottom: r.bottom }
}

/// Put a window where its picture was dropped (`lumbak_core::wins::dropped`): back from minimised or maximised first,
/// and to the front. Where it goes, as it is seen there. It waits for nothing: the window may hang. (One of an
/// administrator's stays where it is: Windows lets nobody below move it.)
pub fn drop_at(hwnd: isize, grip: (f32, f32), pointer: (i32, i32)) -> Option<RECT> {
    let to = put(hwnd, |seen, resizes| dropped(&monitors(), seen, grip, pointer, resizes))?;
    activate(hwnd);
    Some(to)
}

/// The same, to where `to` says, by where it is seen now and whether it can be another size; and not to the front.
pub(crate) fn put(hwnd: isize, to: impl FnOnce(Area, bool) -> Option<Area>) -> Option<RECT> {
    let h = HWND(hwnd as _);
    unsafe {
        // Its size when it is neither, and the borders around what is seen of it, that nobody draws.
        // ponytail: a window that comes back from either is taken to have none (some 7 px).
        let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        let back = IsIconic(h).as_bool() || IsZoomed(h).as_bool();
        let (seen, borders) = if back {
            GetWindowPlacement(h, &mut p).ok()?;
            (p.rcNormalPosition, RECT::default())
        } else {
            let (seen, mut whole) = (place(hwnd)?, RECT::default());
            GetWindowRect(h, &mut whole).ok()?;
            (seen, RECT { left: seen.left - whole.left, top: seen.top - whole.top, right: whole.right - seen.right, bottom: whole.bottom - seen.bottom })
        };
        let resizes = GetWindowLongPtrW(h, GWL_STYLE) as u32 & WS_THICKFRAME.0 != 0;
        let to = to(area(seen), resizes)?;
        if back {
            // Straight to its place there, and no longer to be maximised when it comes back.
            p.flags = WPF_ASYNCWINDOWPLACEMENT;
            p.showCmd = SW_SHOWNORMAL.0 as u32;
            p.rcNormalPosition = RECT { left: to.left, top: to.top, right: to.right, bottom: to.bottom };
            _ = SetWindowPlacement(h, &p);
        }
        // Twice: an app that hears that its monitor's scale is another resizes its window by itself, and the first may be
        // what tells it. (It also says a placement in the screen's px, which Windows takes as the work area's.)
        for _ in 0..2 {
            _ = SetWindowPos(h, None, to.left - borders.left, to.top - borders.top, to.right - to.left + borders.left + borders.right, to.bottom - to.top + borders.top + borders.bottom, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
        }
        Some(RECT { left: to.left, top: to.top, right: to.right, bottom: to.bottom })
    }
}

/// Ask a window to close, as its X does: the app may ask to save first.
pub fn close_window(hwnd: isize) {
    told(hwnd, |h| unsafe { PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)) }, SC_CLOSE, Do::Close);
}

/// Which of those windows' processes are cut, each once, and which windows are only asked to close: those of a
/// process that is `spared`, and those whose process is not known (0).
pub(super) fn cut(owners: &[u32], spared: &[u32]) -> (Vec<u32>, Vec<usize>) {
    let (mut cut, mut asked) = (Vec::new(), Vec::new());
    for (n, pid) in owners.iter().enumerate() {
        if *pid == 0 || spared.contains(pid) {
            asked.push(n);
        } else if !cut.contains(pid) {
            cut.push(*pid);
        }
    }
    (cut, asked)
}

/// End the task of those windows: their processes are cut with nothing asked of them, as Task Manager does, so what
/// they had not saved is lost. Never this process nor the shell's (the desktop is its window), nor Windows' frame
/// of a Store app when the app in it can't be told (minimised): those are asked to close, as their X does. A
/// process Windows won't let us cut (one run as administrator) stays as it is.
pub fn end_task(windows: &[isize]) {
    use windows::Win32::UI::WindowsAndMessaging::GetShellWindow;
    let owner = |hwnd: &isize| {
        let pid = process_in(*hwnd);
        let frame = class(HWND(*hwnd as _)) == "ApplicationFrameWindow" && pid == pid_of(HWND(*hwnd as _));
        if frame { 0 } else { pid }
    };
    let owners: Vec<u32> = windows.iter().map(owner).collect();
    let (cut, asked) = cut(&owners, &[unsafe { GetCurrentProcessId() }, pid_of(unsafe { GetShellWindow() })]);
    asked.into_iter().for_each(|n| close_window(windows[n]));
    for pid in cut {
        unsafe {
            if let Ok(process) = OpenProcess(PROCESS_TERMINATE, false, pid) {
                _ = TerminateProcess(process, 1);
                _ = CloseHandle(process);
            }
        }
    }
}

/// The folder an app is started in: its file's own, as Explorer does, for the programs that look for the rest of theirs there. (With none
/// said it would be lumbak's. A shortcut, and what isn't a file, says its own.)
pub(super) fn starts_in(app: &str) -> Option<&std::path::Path> {
    let file = std::path::Path::new(app);
    if !file.is_absolute() || file.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) { None } else { file.parent() }
}

/// Start an app from its key (an exe's path or `shell:AppsFolder\...`), as a double click on it
/// would. Off the calling thread.
pub fn launch(app: &str) {
    if app.starts_with("proc:") || app.starts_with("hwnd:") {
        return; // names a running process, nothing that can be started
    }
    crate::open::open(app, starts_in(app).and_then(|folder| folder.to_str()).unwrap_or_default());
}

// ---- Hearing about changes
