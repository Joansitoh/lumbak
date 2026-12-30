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
