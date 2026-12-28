//! Windows' virtual desktops. Which there are, how they are called and which is in use is read from where Windows keeps
//! it, and never written there; to go to another, make one or close one, its own keys are typed (Win+Ctrl and an arrow, D or
//! F4), for there is no documented door to any of it.
use crate::icons::{self, Icon};
use crate::keys::send;
use crate::wins;
use lumbak_core::task_view::{self, DESKS, Id, NAMED};
use std::sync::mpsc::{Receiver, Sender, channel};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::UI::Shell::{IVirtualDesktopManager, VirtualDesktopManager};
use windows::core::{HSTRING, PCWSTR, h, w};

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
    let others = |id: &Id| desks.all.iter().enumerate().any(|(n, desk)| n != desks.now && desk.id == *id);
    // (Documented: it says which desktop any window is on. It only moves those of the program that asks.)
    if let Ok(shell) = unsafe { CoCreateInstance::<_, IVirtualDesktopManager>(&VirtualDesktopManager, None, CLSCTX_INPROC_SERVER) } {
        let on = |h: HWND| {
            let id = unsafe { shell.GetWindowDesktopId(h) }.ok()?;
            let [a, b] = [id.data2, id.data3].map(u16::to_le_bytes);
            <Id>::try_from([&id.data1.to_le_bytes()[..], &a, &b, &id.data4].concat()).ok().filter(others)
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
