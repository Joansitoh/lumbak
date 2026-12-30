//! Windows' virtual desktops. Which there are, how they are called and which is in use is read from where Windows keeps
//! it, and never written there; to go to another, make one or close one, its own keys are typed (Win+Ctrl and an arrow, D or
//! F4), for there is no documented door to any of it. So does a window to another ([`carry`]).
use crate::icons::{self, Icon};
use crate::keys::send;
use crate::wins;
use lumbak_core::task_view::{self, DESKS, Id, NAMED};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::UI::Shell::{IVirtualDesktopManager, VirtualDesktopManager};
use windows::Win32::UI::WindowsAndMessaging::{GetLastActivePopup, IsHungAppWindow, IsWindowVisible, SW_HIDE, SW_SHOWNA, ShowWindow};
use windows::core::{GUID, HSTRING, PCWSTR, h, w};

const KEY: &HSTRING = h!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops");

/// One of them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Desk {
    pub id: Id,
    /// The name its user gave it, if any.
    pub name: Option<String>,
    /// The file of its wallpaper, if it has one of its own.
    pub wall: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Desks {
    /// In their order; never none.
    pub all: Vec<Desk>,
    /// The one in use.
    pub now: usize,
}

impl Desks {
    /// Whether that one's wallpaper is the one that shows now.
    pub fn as_now(&self, n: usize) -> bool {
        self.all[n].wall.is_none() || self.all[n].wall == self.all[self.now].wall
    }
}

/// The ones there are; one with no name if Windows doesn't say (it writes them down with the first one made).
pub fn read() -> Desks {
    let (all, now) = (binary(w!("VirtualDesktopIDs"), 16 * DESKS), binary(w!("CurrentVirtualDesktop"), 16));
    match task_view::desks(&all, &now) {
        Some((ids, now)) => Desks { all: ids.into_iter().map(|id| Desk { id, name: text(&id, w!("Name")).and_then(|t| task_view::named(&t)), wall: text(&id, w!("Wallpaper")).filter(|t| !t.is_empty()) }).collect(), now },
        None => Desks { all: vec![Desk::default()], now: 0 },
    }
}

/// Nothing if it isn't there, or is longer than that.
fn binary(value: PCWSTR, most: usize) -> Vec<u8> {
    let (mut data, mut size) = (vec![0u8; most], most as u32);
    let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, KEY, value, RRF_RT_REG_BINARY, None, Some(data.as_mut_ptr().cast()), Some(&mut size)) };
    data.truncate(if read.is_ok() { size as usize } else { 0 });
    data
}

/// What it has of its own by that name.
fn text(id: &Id, value: PCWSTR) -> Option<String> {
    let key = HSTRING::from(format!(r"{KEY}\Desktops\{}", task_view::braced(id)));
    let mut data = [0u16; 4 * NAMED + 260];
    let mut size = size_of_val(&data) as u32;
    unsafe { RegGetValueW(HKEY_CURRENT_USER, &key, value, RRF_RT_REG_SZ, None, Some(data.as_mut_ptr().cast()), Some(&mut size)) }.ok().ok()?;
    let long = data.iter().position(|c| *c == 0).unwrap_or(data.len());
    Some(String::from_utf16_lossy(&data[..long]))
}

// ---- What there is on the others

/// A window of another desktop, and where it is on the screen.
#[derive(Clone, Debug)]
pub struct Far {
    pub desk: Id,
    pub window: isize,
    pub app: String,
    pub at: RECT,
}

pub enum Found {
    /// All there are, those in front first.
    Windows(Vec<Far>),
    /// A desktop's own wallpaper, small.
    Wall(Id, Icon),
}

/// What the desktops not in use have on that monitor, and their wallpapers, no less than `px` across: on a thread of its own, for the shell
/// is asked about each window and a wallpaper is a big file. Nothing at all with one desktop.
pub fn look(desks: &Desks, monitor: isize, px: u32) -> Option<Receiver<Found>> {
    if desks.all.len() < 2 {
        return None;
    }
    let (desks, (tell, told)) = (desks.clone(), channel());
    std::thread::Builder::new().spawn(move || unsafe {
        let up = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        find(&desks, monitor, px, &tell);
        if up {
            CoUninitialize();
        }
    }).ok()?;
    Some(told)
}

fn find(desks: &Desks, monitor: isize, px: u32, tell: &Sender<Found>) {
    let all: Vec<Id> = desks.all.iter().map(|desk| desk.id).collect();
    let others = |id: &Id| desks.all.iter().enumerate().any(|(n, desk)| n != desks.now && desk.id == *id);
    // (Documented: it says which desktop any window is on. It only moves those of the program that asks: see `carry`.)
    if let Ok(shell) = unsafe { CoCreateInstance::<_, IVirtualDesktopManager>(&VirtualDesktopManager, None, CLSCTX_INPROC_SERVER) } {
        let on = |h: HWND| {
            let id = unsafe { shell.GetWindowDesktopId(h) }.ok()?;
            all.iter().find(|one| guid(one) == id).copied().filter(others)
        };
        let far = |h: HWND| {
            let window = h.0 as isize;
            let desk = (wins::monitor(window) == monitor).then(|| on(h))??;
            Some(Far { desk, window, app: wins::app_key(h).unwrap_or_else(|| wins::fallback_key(h)), at: wins::place(window)? })
        };
        if tell.send(Found::Windows(wins::elsewhere().into_iter().filter_map(far).collect())).is_err() {
            return;
        }
    }
    for n in (0..desks.all.len()).filter(|n| !desks.as_now(*n)) {
        // (Only a file on a drive: one of a server that doesn't answer would be waited for.)
        let file = desks.all[n].wall.as_deref().filter(|f| matches!(f.as_bytes(), [d, b':', b'\\', ..] if d.is_ascii_alphabetic()));
        if let Some(wall) = file.and_then(|file| icons::picture(file, px))
            && tell.send(Found::Wall(desks.all[n].id, wall)).is_err()
        {
            return;
        }
    }
}

// ---- A window to another

/// The most the shell is waited for, to forget a window or to know of it; and to change desktops.
const HEARS: Duration = Duration::from_millis(500);
const TURNS: Duration = Duration::from_millis(1500);

/// That window goes to that desktop, or to one more that is made for it, and the user ends where they were. Whether it went, once it is
/// known: on a thread of its own, some 0.9 s. Windows only lets a program move its own windows; but one that is shown is of the desktop in
/// use, whatever it was of before it was hidden. So: hidden, there, shown, and back.
/// ponytail: an administrator's window doesn't let itself be hidden, and the shell doesn't forget a Store app's frame: those stay, and nobody goes anywhere.
pub fn carry(window: isize, to: Option<Id>) -> Option<Receiver<bool>> {
    let (tell, told) = channel();
    std::thread::Builder::new().spawn(move || unsafe {
        let up = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        _ = tell.send(taken(HWND(window as _), to).unwrap_or(false));
        if up {
            CoUninitialize();
        }
    }).ok()?;
    Some(told)
}

fn guid(id: &Id) -> GUID {
    let [a, b, c, d, e, f, g, h, rest @ ..] = *id;
    GUID { data1: u32::from_le_bytes([a, b, c, d]), data2: u16::from_le_bytes([e, f]), data3: u16::from_le_bytes([g, h]), data4: rest }
}

fn taken(window: HWND, to: Option<Id>) -> windows::core::Result<bool> {
    unsafe {
        let shell: IVirtualDesktopManager = CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_INPROC_SERVER)?;
        let on = || shell.GetWindowDesktopId(window).ok().filter(|id| *id != GUID::zeroed());
        // (One of ours.)
        if to.is_some_and(|to| shell.MoveWindowToDesktop(window, &guid(&to)).is_ok()) {
            return Ok(true);
        }
        let desks = read();
        let there = to.map_or(Some(desks.all.len()), |to| desks.all.iter().position(|desk| desk.id == to));
        let Some(there) = there.filter(|there| *there != desks.now && !IsHungAppWindow(window).as_bool()) else { return Ok(false) };
        // (With the dialog it waits for, if any.)
        let all = [Some(window), Some(GetLastActivePopup(window)).filter(|dialog| *dialog != window && IsWindowVisible(*dialog).as_bool())];
        all.iter().rev().flatten().for_each(|h| _ = ShowWindow(*h, SW_HIDE));
        let went = until(HEARS, || on().is_none()) && {
            press(if to.is_some() { Key::Go(there as i32 - desks.now as i32) } else { Key::New });
            until(TURNS, || read().now == there)
        };
        // Whatever came of it, it is shown again.
        all.iter().flatten().for_each(|h| _ = ShowWindow(*h, SW_SHOWNA));
        let Some(to) = Some(read()).filter(|_| went).map(|now| guid(&now.all[now.now].id)) else { return Ok(false) };
        let done = until(HEARS, || on() == Some(to));
        press(Key::Go(desks.now as i32 - there as i32));
        until(TURNS, || read().now == desks.now);
        Ok(done)
    }
}

fn until(most: Duration, done: impl Fn() -> bool) -> bool {
    let started = Instant::now();
    loop {
        if done() {
            return true;
        }
        if started.elapsed() > most {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

// ---- Windows' own keys for them

const WIN: u32 = 0x5B;
const CTRL: u32 = 0x11;
const LEFT: u32 = 0x25;
const RIGHT: u32 = 0x27;
const D: u32 = 0x44;
const F4: u32 = 0x73;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    /// So many desktops to the right, or to the left.
    Go(i32),
    /// A new one, after the others, and to it.
    New,
    /// The one in use closes: its windows go to the one beside it, and so does the user.
    Close,
}

pub fn press(key: Key) {
    match key {
        Key::Go(by) => chord(if by < 0 { LEFT } else { RIGHT }, by.unsigned_abs() as usize),
        Key::New => chord(D, 1),
        Key::Close => chord(F4, 1),
    }
}

fn chord(vk: u32, times: usize) {
    let mut keys = vec![(WIN, false), (CTRL, false)];
    (0..times.min(DESKS)).for_each(|_| keys.extend([(vk, false), (vk, true)]));
    keys.extend([(CTRL, true), (WIN, true)]);
    send(keys);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On the real desktops, so only by hand: the first of those windows (`LUMBAK_CARRY`, numbers with commas) goes to one that is made for it, the others there after it, and it closes, which brings them back.
    #[test]
    #[ignore = "it types Windows' own keys"]
    fn windows_of_others_go_to_another_desktop() {
        let windows: Vec<isize> = std::env::var("LUMBAK_CARRY").expect("the windows").split(',').map(|n| n.parse().expect("a number")).collect();
        let (were, mut to) = (read(), None);
        for window in windows {
            let started = Instant::now();
            let went = carry(window, to).expect("a thread").recv();
            let now = read();
            println!("{went:?} in {:?}: {} desktops, back {}", started.elapsed(), now.all.len(), now.now == were.now);
            to = now.all.get(were.all.len()).map(|desk| desk.id);
        }
        if to.is_some() {
            press(Key::Go((were.all.len() - were.now) as i32));
            assert!(until(TURNS, || read().now == were.all.len()));
            press(Key::Close);
            assert!(until(TURNS, || read().all.len() == were.all.len()));
        }
    }
}
