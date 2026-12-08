//! The Windows key alone opens lumbak's Start menu (any `startMenu` but "windows"). A low-level
//! keyboard hook on the UI thread (its loop pumps messages, which LL hooks need) watches the two
//! Win keys: a press and release with no other key in between is ours. Windows' Start is kept shut
//! the usual way: the real Win-up is swallowed and re-sent after a dummy key (VK 0xE8, unassigned),
//! so the shell sees "Win + something" and does nothing. Win+<key> combos pass untouched.
//! Injected input is ignored: our own dummy/Win-up, and `apps::start_menu()`'s synthetic Win press
//! (the "Open Windows Start" path), which must still reach Windows.
//!
//! The charms bar (`charms`, popups/charms.rs) adds Win+C: while that option is on, the C of a
//! Win+C is swallowed (Windows' own Win+C never sees it) and asks for the bar; the Win-up that ends
//! the combo is replaced the same way as a tap's, so Windows' Start doesn't open for a Win whose
//! partner key it never saw. With only the charms on (no lumbak Start style) a lone Win tap passes
//! untouched: Windows' Start works as always.
// Safety / AV note: installed only while a lumbak Start style is selected or the charms bar is on,
// removed otherwise. It reads vkCode and flags, keeps a few booleans, stores and logs no keys.
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_LWIN, VK_RWIN};
use windows::Win32::UI::WindowsAndMessaging::{CallNextHookEx, HHOOK, KBDLLHOOKSTRUCT, LLKHF_INJECTED, LLKHF_UP, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL};

static HOOK: AtomicIsize = AtomicIsize::new(0);
/// A Win key is down (pressed while hooked).
static WIN: AtomicBool = AtomicBool::new(false);
/// Another key went down while it was.
static COMBO: AtomicBool = AtomicBool::new(false);
/// Win was tapped alone: the loop toggles the menu (`take`).
static TAPPED: AtomicBool = AtomicBool::new(false);
/// A lumbak Start style is selected: a lone Win tap is ours.
static START_ON: AtomicBool = AtomicBool::new(false);
/// The charms bar is on: Win+C is ours.
static CHARMS_ON: AtomicBool = AtomicBool::new(false);
/// A C of ours (swallowed) is down: its auto-repeats and its release are swallowed too.
static C_HELD: AtomicBool = AtomicBool::new(false);
/// A Win+C was pressed during this Win hold: its Win-up is swallowed and re-sent like a tap's.
static CHARMED: AtomicBool = AtomicBool::new(false);
/// Win+C was pressed: the loop toggles the charms bar (`take_charms`).
static CHARMS_ASKED: AtomicBool = AtomicBool::new(false);

const VK_C: u32 = 0x43;

fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    let mut f = if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) };
    if vk == VK_LWIN || vk == VK_RWIN {
        f = f | KEYEVENTF_EXTENDEDKEY;
    }
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, dwFlags: f, ..Default::default() } } }
}

unsafe extern "system" fn on_key(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let k = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
    if code >= 0 && k.flags.0 & LLKHF_INJECTED.0 == 0 {
        let up = k.flags.0 & LLKHF_UP.0 != 0;
        let win = k.vkCode == VK_LWIN.0 as u32 || k.vkCode == VK_RWIN.0 as u32;
        // The C of Win+C (charms bar): swallowed down (and while it repeats) and up. Win released
        // first, C still held: its repeats are still ours, else they'd type "c" into the app.
        if k.vkCode == VK_C {
            if !up && CHARMS_ON.load(Ordering::Relaxed) && (WIN.load(Ordering::Relaxed) || C_HELD.load(Ordering::Relaxed)) {
                COMBO.store(true, Ordering::Relaxed);
                CHARMED.store(true, Ordering::Relaxed);
                if !C_HELD.swap(true, Ordering::Relaxed) {
                    CHARMS_ASKED.store(true, Ordering::Release);
                    _ = slint::invoke_from_event_loop(|| {}); // wake the loop
                }
                return LRESULT(1);
            }
            if up && C_HELD.swap(false, Ordering::Relaxed) {
                return LRESULT(1);
            }
        }
        match (win, up) {
            (true, false) => {
                if !WIN.swap(true, Ordering::Relaxed) {
                    COMBO.store(false, Ordering::Relaxed); // a fresh press (not auto-repeat)
                    // A C still repeating after its Win went up set this with no Win to match it:
                    // it must not make this Win's release look like a Win+C.
                    CHARMED.store(false, Ordering::Relaxed);
                }
            }
            (true, true) => {
                let held = WIN.swap(false, Ordering::Relaxed);
                let charm = CHARMED.swap(false, Ordering::Relaxed);
                // A tap is ours only with a lumbak Start style; a Win+C always (see the header).
                let tap = held && !COMBO.load(Ordering::Relaxed) && START_ON.load(Ordering::Relaxed);
                if held && (tap || charm) {
                    // Swallow this Win-up; send dummy down/up + Win-up instead (all injected, so
                    // they skip us). Sent after this event, hence swallowing rather than passing it.
                    let vk = VIRTUAL_KEY(k.vkCode as u16);
                    let seq = [key(VIRTUAL_KEY(0xE8), false), key(VIRTUAL_KEY(0xE8), true), key(vk, true)];
                    if tap {
                        TAPPED.store(true, Ordering::Release);
                    }
                    _ = slint::invoke_from_event_loop(|| {}); // wake the loop
                    // Refused (UIPI: an elevated window is in front): let the real Win-up through so
                    // Win isn't left stuck down; Windows' Start opens too in that case.
                    if unsafe { SendInput(&seq, size_of::<INPUT>() as i32) } == seq.len() as u32 {
                        return LRESULT(1);
                    }
                }
            }
            (false, false) if WIN.load(Ordering::Relaxed) => COMBO.store(true, Ordering::Relaxed),
            _ => {}
        }
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}

/// A lumbak Start style is (`on`) or isn't selected: the Win key alone is ours, or Windows'.
/// Idempotent; UI thread only.
pub fn set(on: bool) {
    START_ON.store(on, Ordering::Relaxed);
    sync();
}

/// The charms bar is (`on`) or isn't on: Win+C is ours, or Windows'. Idempotent; UI thread only.
pub fn set_charms(on: bool) {
    CHARMS_ON.store(on, Ordering::Relaxed);
    sync();
}

/// Install the hook while either feature needs it, remove it otherwise.
fn sync() {
    if START_ON.load(Ordering::Relaxed) || CHARMS_ON.load(Ordering::Relaxed) {
        if HOOK.load(Ordering::Relaxed) == 0 {
            let inst = unsafe { GetModuleHandleW(None).unwrap_or_default() };
            if let Ok(h) = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), Some(inst.into()), 0) } {
                HOOK.store(h.0 as isize, Ordering::Relaxed);
            }
        }
    } else {
        let h = HOOK.swap(0, Ordering::Relaxed);
        if h != 0 {
            unsafe { _ = UnhookWindowsHookEx(HHOOK(h as _)) };
        }
        WIN.store(false, Ordering::Relaxed);
        C_HELD.store(false, Ordering::Relaxed);
        CHARMED.store(false, Ordering::Relaxed);
    }
}

/// The Win key was tapped alone since the last call.
pub fn take() -> bool {
    TAPPED.swap(false, Ordering::Acquire)
}

/// Win+C was pressed since the last call (only while the charms bar is on).
pub fn take_charms() -> bool {
    CHARMS_ASKED.swap(false, Ordering::Acquire)
}
