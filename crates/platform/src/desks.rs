//! Windows' virtual desktops. Which there are, how they are called and which is in use is read from where Windows keeps
//! it, and never written there; to go to another, make one or close one, its own keys are typed (Win+Ctrl and an arrow, D or
//! F4), for there is no documented door to any of it.
use crate::keys::send;
use lumbak_core::task_view::{self, DESKS, NAMED};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegGetValueW};
use windows::core::{HSTRING, PCWSTR, h, w};

const KEY: &HSTRING = h!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops");

pub struct Desks {
    /// In their order, each with the name its user gave it, if any.
    pub names: Vec<Option<String>>,
    /// The one in use.
    pub now: usize,
}

/// The ones there are; one with no name if Windows doesn't say (it writes them down with the first one made).
pub fn read() -> Desks {
    let (all, now) = (binary(w!("VirtualDesktopIDs"), 16 * DESKS), binary(w!("CurrentVirtualDesktop"), 16));
    match task_view::desks(&all, &now) {
        Some((ids, now)) => Desks { names: ids.iter().map(name).collect(), now },
        None => Desks { names: vec![None], now: 0 },
    }
}

/// Nothing if it isn't there, or is longer than that.
fn binary(value: PCWSTR, most: usize) -> Vec<u8> {
    let (mut data, mut size) = (vec![0u8; most], most as u32);
    let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, KEY, value, RRF_RT_REG_BINARY, None, Some(data.as_mut_ptr().cast()), Some(&mut size)) };
    data.truncate(if read.is_ok() { size as usize } else { 0 });
    data
}

fn name(id: &task_view::Id) -> Option<String> {
    let key = HSTRING::from(format!(r"{KEY}\Desktops\{}", task_view::braced(id)));
    let mut data = [0u16; 4 * NAMED];
    let mut size = size_of_val(&data) as u32;
    unsafe { RegGetValueW(HKEY_CURRENT_USER, &key, w!("Name"), RRF_RT_REG_SZ, None, Some(data.as_mut_ptr().cast()), Some(&mut size)) }.ok().ok()?;
    let long = data.iter().position(|c| *c == 0).unwrap_or(data.len());
    task_view::named(&String::from_utf16_lossy(&data[..long]))
}

const WIN: u32 = 0x5B;
const CTRL: u32 = 0x11;
const LEFT: u32 = 0x25;
const RIGHT: u32 = 0x27;
const D: u32 = 0x44;
const F4: u32 = 0x73;

/// So many desktops to the right, or to the left.
pub fn go(by: i32) {
    chord(if by < 0 { LEFT } else { RIGHT }, by.unsigned_abs() as usize);
}

/// A new one, and to it.
pub fn new() {
    chord(D, 1);
}

/// The one in use closes: its windows go to the one beside it.
pub fn close() {
    chord(F4, 1);
}

fn chord(vk: u32, times: usize) {
    let mut keys = vec![(WIN, false), (CTRL, false)];
    (0..times.min(DESKS)).for_each(|_| keys.extend([(vk, false), (vk, true)]));
    keys.extend([(CTRL, true), (WIN, true)]);
    send(keys);
}
