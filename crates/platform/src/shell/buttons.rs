//! The buttons programs put under the previews of their windows (`ITaskbarList3::ThumbBarAddButtons`): what they say of them,
//! and a press on one. `core::buttons` reads what comes; it comes through the window of `calls.rs`, as the rest of that interface.
//!
//! **What is sent**, undocumented, read in Windows' own `explorerframe.dll` (its public symbols) and tried in processes of the test
//! below: a message with the window in wParam and, in lParam, a block made by `SHAllocShared` for the process of the taskbar's
//! window, ours. That is a number of Windows' table of global atoms, and its text says which process has the memory: we read it,
//! Explorer reads the same one when the message goes on, and the program frees it when the message is answered. So it is copied
//! before that, icons too, and nothing of it is freed here.
//!
//! **Who asked before us** says it again when it hears that the taskbar is new: Windows' own message for that (`calls::nudge`),
//! or for programs made with Electron `TaskbarCreated`, which the tray says for its icons. A program that keeps the interface it
//! used before lumbak started goes on talking to Explorer's window for as long as that lives, and isn't heard until it starts again.
//!
//! **Private.** What they say, in words too, is in memory only and goes to the bar.

use lumbak_core::held;
use crate::calls::{small, tell, there};
use crate::tray::picture;
use crate::wins;
use lumbak_core::buttons::{self, Button, Buttons, Put};
use lumbak_core::calls::Picture;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows::Win32::System::Threading::{GetCurrentProcess, GetCurrentProcessId};
use windows::Win32::UI::Controls::{ILD_TRANSPARENT, ImageList_Destroy, ImageList_GetIcon, ImageList_GetIconSize, ImageList_GetImageCount, ImageList_Read};
use windows::Win32::UI::Shell::{SHCreateMemStream, SHLockShared, SHUnlockShared, THBN_CLICKED};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, PostMessageW, WM_COMMAND, WM_USER};

const ADD: u32 = WM_USER + 76;
const UPDATE: u32 = WM_USER + 77;
const PICTURES: u32 = WM_USER + 78;

/// The most windows they are kept of; and of a window's list of pictures, how long what comes is and how many are kept.
const MANY: usize = 64;
const LONG: usize = 4 << 20;
const LIST: i32 = 32;

/// A window's, and once somebody asked, whose it is.
#[derive(Default)]
struct Kept {
    buttons: Buttons,
    app: Option<String>,
}

static KEPT: Mutex<BTreeMap<isize, Kept>> = Mutex::new(BTreeMap::new());

/// A message about the buttons of `window`, still unanswered: whether they are others now.
pub(crate) fn hear(msg: u32, window: isize, block: isize) -> bool {
    if !matches!(msg, ADD | UPDATE | PICTURES) || !there(window) {
        return false;
    }
    let icon = |icon: u32| picture::read(icon as isize).map(small);
    if msg == PICTURES {
        let Some(list) = shared(block, |long| Some(long as usize).filter(|n| *n <= LONG).map(|n| n + 4)).and_then(|all| pictures(&all[4..])) else { return false };
        return change(window, |b| b.pictures(list));
    }
    let Some(all) = shared(block, buttons::size).and_then(|all| buttons::read(&all, icon)) else { return false };
    change(window, |b| if msg == ADD { b.add(all) } else { b.update(all) })
}

fn change(window: isize, how: impl FnOnce(&mut Buttons)) -> bool {
    let mut kept = held(&KEPT);
    if !kept.contains_key(&window) && kept.len() >= MANY {
        kept.retain(|w, _| there(*w));
        if kept.len() >= MANY {
            return false;
        }
    }
    let buttons = &mut kept.entry(window).or_default().buttons;
    let was = buttons.clone();
    how(buttons);
    *buttons != was
}

/// A copy of the block a program shares with us, which begins with a number: `size` says how long it is from that.
fn shared(block: isize, size: impl FnOnce(u32) -> Option<usize>) -> Option<Vec<u8>> {
    // (Any other number Windows would take for a place in our own memory, and look there.)
    if !(0xC000..=0xFFFF).contains(&block) {
        return None;
    }
    unsafe {
        let at = SHLockShared(HANDLE(block as _), GetCurrentProcessId());
        if at.is_null() {
            return None;
        }
        // (By Windows, as if it were another's: where there isn't so much of it, it says no in place of ending us.)
        let copy = |long: usize| {
            let mut all = vec![0u8; long];
            ReadProcessMemory(GetCurrentProcess(), at, all.as_mut_ptr().cast(), long, None).ok().map(|()| all)
        };
        let all = copy(4).and_then(|n| size(u32::from_le_bytes(n.try_into().ok()?))).and_then(copy);
        _ = SHUnlockShared(at);
        all
    }
}

/// A window's list of pictures, as `ImageList_Write` writes it: that of today's common controls, read by us, or that of the ones
/// before, which are this process'.
fn pictures(written: &[u8]) -> Option<Vec<Option<Arc<Picture>>>> {
    if let Some(all) = buttons::listed(written, LIST as usize, picture::MAX_SIDE) {
        return Some(all);
    }
    unsafe {
        let list = ImageList_Read(&SHCreateMemStream(Some(written))?);
        if list.is_invalid() {
            return None;
        }
        let (mut w, mut h) = (0, 0);
        let fits = ImageList_GetIconSize(list, Some(&mut w), Some(&mut h)).as_bool() && w.max(h) <= picture::MAX_SIDE as i32;
        let count = if fits { ImageList_GetImageCount(list).clamp(0, LIST) } else { 0 };
        let all = (0..count).map(|n| {
            let icon = ImageList_GetIcon(list, n, ILD_TRANSPARENT);
            let picture = picture::read(icon.0 as isize).map(small);
            _ = DestroyIcon(icon);
            picture
        });
        let all = all.collect();
        _ = ImageList_Destroy(Some(list));
        Some(all)
    }
}

/// What is known of windows that are no more goes.
pub(crate) fn tidy() {
    held(&KEPT).retain(|w, _| there(*w));
}

/// Those of that window to be seen, in their order.
pub fn of(window: isize) -> Vec<Button> {
    held(&KEPT).get(&window).map(|k| k.buttons.shown()).unwrap_or_default()
}

/// What goes beside the song of `app`, if it is one of the players that have such a button; and in which window.
pub fn beside(app: &str) -> Option<(isize, Button)> {
    if !buttons::same_player(app, app) {
        return None;
    }
    let all: Vec<(isize, Option<String>)> = held(&KEPT).iter().map(|(w, k)| (*w, k.app.clone())).collect();
    all.into_iter().filter(|(w, _)| there(*w)).find_map(|(w, key)| {
        // (Asked once of each window, and not with the lock: a program may be waiting for it.)
        let key = key.unwrap_or_else(|| {
            let key = wins::app_key(HWND(w as _)).unwrap_or_default();
            held(&KEPT).entry(w).and_modify(|k| k.app = Some(key.clone()));
            key
        });
        Some((w, buttons::beside(app, &of(w)).filter(|_| buttons::same_player(app, &key))?))
    })
}

/// The user pressed that one of `window`: the window is told as Explorer would.
pub fn press(window: isize, id: u32) {
    if there(window) && of(window).iter().any(|b| b.id == id && b.answers) {
        // (Of its id, only the lower half fits.)
        let what = (id & 0xFFFF) as usize | (THBN_CLICKED as usize) << 16;
        _ = unsafe { PostMessageW(Some(HWND(window as _)), WM_COMMAND, WPARAM(what), LPARAM(0)) };
    }
}

/// For a trial: a window of its own has put those.
pub fn pretend(window: isize, all: Vec<Put>) {
    change(window, |b| b.add(all));
    tell();
}

#[cfg(test)]
mod tests;
