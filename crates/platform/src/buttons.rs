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
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Child, ChildStdout, Command, Stdio};
    use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Memory::{PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualProtect};
    use windows::Win32::UI::Controls::{ILC_COLOR32, ImageList_Create, ImageList_ReplaceIcon};
    use windows::Win32::UI::Shell::{ITaskbarList3, SHAllocShared, SHFreeShared, THB_BITMAP, THB_FLAGS, THB_ICON, THB_TOOLTIP, THBF_DISABLED, THBF_ENABLED, THBF_HIDDEN, THUMBBUTTON, TaskbarList};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GWLP_WNDPROC, GetMessageW, IDI_APPLICATION, IDI_ERROR, IDI_WARNING, LoadIconW, MSG, SendMessageW, SetWindowLongPtrW, WINDOW_EX_STYLE,
        WS_POPUP,
    };
    use windows::core::{PCSTR, w};

    /// (Windows with numbers no window has, nor any block.)
    #[test]
    fn what_is_no_block_is_not_looked_at() {
        let count = |n: u32| buttons::size(n);
        for lp in [0, 1, 0x1234, 0xBFFF, 0xC000, 0xFFFF, 0x10000, -1, isize::MIN, &raw const KEPT as isize] {
            assert!(shared(lp, count).is_none(), "{lp:#x}");
        }
        assert!(!hear(ADD, -71, 0xC123) && of(-71).is_empty());
        press(-71, 1);
    }

    #[test]
    fn a_window_that_is_no_more_has_none() {
        pretend(-72, vec![Put::new(1, "", Arc::new(Picture { w: 1, h: 1, bgra: vec![255; 4] }), 0)]);
        assert_eq!(of(-72).len(), 1);
        tidy();
        assert!(of(-72).is_empty());
    }

    /* Windows' own code for it, between three processes of this test: a program that puts buttons, us, and one in Explorer's place.
       Nothing of it reaches the taskbar there is. */

    const PART: &str = "LUMBAK_TEST_PART";
    const TO: &str = "LUMBAK_TEST_TO";

    /// This test again, as a process with that part.
    fn part(name: &str, to: isize) -> (Child, BufReader<ChildStdout>) {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["buttons::tests::windows_sends_what_is_read", "--exact", "--ignored", "--nocapture"])
            .envs([(PART, name.to_string()), (TO, to.to_string())])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        (child, out)
    }

    /// The number that process says after that word.
    fn says(out: &mut impl BufRead, word: &str) -> isize {
        out.lines().map_while(std::io::Result::ok).find_map(|l| l.split_once(word)?.1.trim().parse().ok()).expect("it says so")
    }

    fn window(answers: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT) -> HWND {
        unsafe {
            let h = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!(""), WS_POPUP, 0, 0, 0, 0, None, None, None, None).unwrap();
            SetWindowLongPtrW(h, GWLP_WNDPROC, answers as *const () as isize);
            h
        }
    }

    /// In Explorer's place: how much of the block it can read.
    unsafe extern "system" fn explorer(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        match msg {
            ADD | UPDATE => LRESULT(shared(lp.0, buttons::size).map_or(0, |b| b.len() as isize)),
            PICTURES => LRESULT(shared(lp.0, |n| Some(n as usize + 4)).map_or(0, |b| b.len() as isize)),
            _ => unsafe { DefWindowProcW(h, msg, wp, lp) },
        }
    }

    static EXPLORER: AtomicIsize = AtomicIsize::new(0);
    static ANSWERS: Mutex<Vec<(u32, bool, isize)>> = Mutex::new(Vec::new());

    /// Us: it is kept, and goes on as it came.
    unsafe extern "system" fn ours(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        if !matches!(msg, ADD | UPDATE | PICTURES) {
            return unsafe { DefWindowProcW(h, msg, wp, lp) };
        }
        let other = hear(msg, wp.0 as isize, lp.0);
        let answer = unsafe { SendMessageW(HWND(EXPLORER.load(Relaxed) as _), msg, Some(wp), Some(lp)) };
        held(&ANSWERS).push((msg, other, answer.0));
        answer
    }

    /// `GetPropW` for the taskbar's own code in the program's process, and there alone: the window it is to send to is ours.
    unsafe extern "system" fn named(_: HWND, _: PCSTR) -> HANDLE {
        HANDLE(std::env::var(TO).ok().and_then(|t| t.parse::<isize>().ok()).unwrap_or(0) as _)
    }

    /// In this process, that dll calls ours in place of that function of `user32`.
    unsafe fn instead(dll: *const u8, name: &[u8], ours: usize) -> bool {
        unsafe {
            let u32_at = |at: usize| dll.add(at).cast::<u32>().read_unaligned() as usize;
            let header = u32_at(0x3C);
            let mut import = u32_at(header + 0x18 + 0x70 + 8);
            while u32_at(import + 12) != 0 {
                let (names, places) = (u32_at(import), u32_at(import + 16));
                for n in 0.. {
                    let entry = dll.add(names + 8 * n).cast::<u64>().read_unaligned();
                    if entry == 0 {
                        break;
                    }
                    if entry >> 63 == 0 && std::slice::from_raw_parts(dll.add(entry as usize + 2), name.len()) == name {
                        let place = dll.add(places + 8 * n).cast::<usize>().cast_mut();
                        let mut was = PAGE_PROTECTION_FLAGS(0);
                        VirtualProtect(place.cast(), 8, PAGE_READWRITE, &mut was).unwrap();
                        place.write(ours);
                        return VirtualProtect(place.cast(), 8, was, &mut was).is_ok();
                    }
                }
                import += 20;
            }
            false
        }
    }

    /// The program: it puts its buttons, and changes them.
    fn program() {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).unwrap();
            let list: ITaskbarList3 = CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER).unwrap();
            let dll = GetModuleHandleW(w!("explorerframe.dll")).unwrap();
            // (Before anything is sent: without this it would go to the real taskbar.)
            assert!(instead(dll.0 as *const u8, b"GetPropW\0", named as *const () as usize), "it can't be tried on this Windows");
            let own = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!(""), WS_POPUP, 0, 0, 0, 0, None, None, None, None).unwrap();
            println!("window {}", own.0 as isize);
            let icon = |id| LoadIconW(None, id).unwrap();
            let pictures = ImageList_Create(20, 20, ILC_COLOR32, 2, 1);
            [IDI_APPLICATION, IDI_ERROR].into_iter().for_each(|id| _ = ImageList_ReplaceIcon(pictures, -1, icon(id)));
            list.ThumbBarSetImageList(own, pictures).unwrap();
            let one = |id: u32, tip: &str, flags| {
                let mut b = THUMBBUTTON { dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS, iId: id, hIcon: icon(IDI_WARNING), dwFlags: flags, ..Default::default() };
                b.szTip.iter_mut().zip(tip.encode_utf16()).for_each(|(to, c)| *to = c);
                b
            };
            let listed = THUMBBUTTON { dwMask: THB_BITMAP | THB_FLAGS, iId: 12, iBitmap: 1, ..Default::default() };
            list.ThumbBarAddButtons(own, &[one(11, "Añadir", THBF_ENABLED), listed, one(13, "", THBF_HIDDEN)]).unwrap();
            list.ThumbBarUpdateButtons(own, &[one(11, "Quitar", THBF_DISABLED)]).unwrap();
            println!("done 1");
        }
        // (Its window is there until it is told that all was looked at.)
        _ = std::io::stdin().read_line(&mut String::new());
    }

    fn pump(until: impl Fn() -> bool) {
        unsafe {
            let mut m = MSG::default();
            while !until() && GetMessageW(&mut m, None, 0, 0).as_bool() {
                DispatchMessageW(&m);
            }
        }
    }

    /// By hand (`cargo test -p lumbak-platform windows_sends -- --ignored`): it changes what a dll of Windows calls, in a process
    /// of its own, and another Windows may have it otherwise.
    #[test]
    #[ignore]
    fn windows_sends_what_is_read() {
        match std::env::var(PART).as_deref() {
            Ok("program") => return program(),
            Ok("explorer") => {
                println!("window {}", window(explorer).0 as isize);
                _ = std::io::stdout().flush();
                return pump(|| false);
            }
            _ => {}
        }
        let (mut theirs, mut out) = part("explorer", 0);
        EXPLORER.store(says(&mut out, "window "), Relaxed);
        let us = window(ours);
        let to = us.0 as isize;
        let asked = std::thread::spawn(move || {
            let (mut app, mut out) = part("program", to);
            let its = says(&mut out, "window ");
            let ended = says(&mut out, "done ");
            let shown = of(its);
            _ = app.kill();
            _ = app.wait();
            // (So that the loop turns.)
            _ = unsafe { PostMessageW(Some(HWND(to as _)), WM_USER, WPARAM(0), LPARAM(0)) };
            (ended, shown)
        });
        pump(|| asked.is_finished());
        _ = theirs.kill();
        _ = theirs.wait();
        let (_, shown) = asked.join().unwrap();

        let answers = held(&ANSWERS).clone();
        assert_eq!(answers.iter().map(|a| (a.0, a.1)).collect::<Vec<_>>(), [(PICTURES, true), (ADD, true), (UPDATE, true)]);
        assert!(answers[0].2 > 4 && answers[1].2 == 4 + 3 * 0x21C && answers[2].2 == 4 + 0x21C, "Explorer reads the same block: {answers:?}");
        assert_eq!(shown.iter().map(|b| (b.id, &*b.tip, b.on)).collect::<Vec<_>>(), [(11, "Quitar", false), (12, "", true)]);
        let sizes: Vec<_> = shown.iter().map(|b| b.picture.as_ref().map(|p| (p.w, p.h, p.bgra.iter().any(|v| *v != 0)))).collect();
        assert!(sizes[0].is_some_and(|p| p.2) && sizes[1] == Some((20, 20, true)), "{sizes:?}");
    }

    /// A block for this very process is no atom: only its own code makes one so, and it isn't read.
    #[test]
    fn a_block_of_our_own_is_not_taken() {
        unsafe {
            let own = SHAllocShared(None, 4 + 0x21C, GetCurrentProcessId());
            assert!(shared(own.0 as isize, buttons::size).is_none());
            _ = SHFreeShared(own, GetCurrentProcessId());
        }
    }
}
