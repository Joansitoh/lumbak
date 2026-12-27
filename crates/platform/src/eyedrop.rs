//! The colour picker: the next click anywhere on the screen gives the colour under it, and nothing under the pointer
//! gets that click. The right button gives up, and so does half a minute.
//!
//! It is v1's: a hook on the mouse, on a thread of its own that ends with it. Nothing of it is there otherwise.
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{CLR_INVALID, GetDC, GetPixel, ReleaseDC};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, KillTimer, MSG, MSLLHOOKSTRUCT, PostMessageW, SetTimer, SetWindowsHookExW, UnhookWindowsHookEx, WH_MOUSE_LL, WM_APP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN,
    WM_RBUTTONUP, WM_TIMER,
};

/// Left for the thread by its hook: a click there, and that its button came up again (or that it gives up).
const TAKEN: u32 = WM_APP;
const OVER: u32 = WM_APP + 1;
const PATIENCE: u32 = 30_000;

thread_local! {
    /// The button that went down was taken: its coming up is too.
    static DOWN: Cell<bool> = const { Cell::new(false) };
}

/// `done` gets the colour picked, red, green and blue, or none if the user gave up. It runs on the thread of this, which
/// ends after it. False: one is being picked already.
pub fn pick(done: impl FnOnce(Option<[u8; 3]>) + Send + 'static) -> bool {
    static BUSY: AtomicBool = AtomicBool::new(false);
    if BUSY.swap(true, Relaxed) {
        return false;
    }
    std::thread::spawn(move || {
        let colour = wait();
        BUSY.store(false, Relaxed);
        done(colour);
    });
    true
}

fn wait() -> Option<[u8; 3]> {
    unsafe {
        let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), Some(GetModuleHandleW(None).ok()?.into()), 0).ok()?;
        let timer = SetTimer(None, 0, PATIENCE, None);
        let (mut msg, mut colour) = (MSG::default(), None);
        // (0 is the end, and -1 an error.)
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            match msg.message {
                TAKEN => colour = at(msg.wParam.0 as i32, msg.lParam.0 as i32),
                OVER | WM_TIMER => break,
                _ => {}
            }
        }
        _ = KillTimer(None, timer);
        _ = UnhookWindowsHookEx(hook);
        colour
    }
}

fn at(x: i32, y: i32) -> Option<[u8; 3]> {
    let colour = unsafe {
        let dc = GetDC(None);
        let colour = GetPixel(dc, x, y);
        ReleaseDC(None, dc);
        colour.0
    };
    // (Blue is the high one.)
    (colour != CLR_INVALID).then_some([colour as u8, (colour >> 8) as u8, (colour >> 16) as u8])
}

/// It only leaves word: every movement of the mouse in the PC waits for it.
unsafe extern "system" fn on_mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    let say = |what, x: i32, y: i32| unsafe { _ = PostMessageW(None, what, WPARAM(x as usize), LPARAM(y as isize)) };
    if code >= 0 {
        match w.0 as u32 {
            WM_LBUTTONDOWN => {
                DOWN.set(true);
                if let Some(mouse) = unsafe { (l.0 as *const MSLLHOOKSTRUCT).as_ref() } {
                    say(TAKEN, mouse.pt.x, mouse.pt.y);
                }
                return LRESULT(1);
            }
            WM_RBUTTONDOWN => {
                DOWN.set(true);
                return LRESULT(1);
            }
            WM_LBUTTONUP | WM_RBUTTONUP if DOWN.take() => {
                say(OVER, 0, 0);
                return LRESULT(1);
            }
            _ => {}
        }
    }
    unsafe { CallNextHookEx(None, code, w, l) }
}
