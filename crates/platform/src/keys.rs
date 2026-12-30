//! The keyboard hook behind `lumbak_core::keys`, which decides; here is only what Windows needs.
//!
//! It lives on a thread of its own that does nothing else. Windows waits for a low-level hook only so
//! long (`LowLevelHooksTimeout`, 1 s at most) before passing the key on, and removes one that is late
//! without a word: on a thread that also draws, one slow frame is enough for that Win to open
//! Windows' Start, and every Win after it too.
//!
//! It reads which key, up or down, and when; it keeps no keys and writes none down.
//!
//! With an administrator's window in front Windows doesn't call it. Alt+Tab comes all the same, as a hot key
//! (see [`HotKeys`]); the Windows key opens Windows' Start there, as the volume's keys show its sign, unless the user has the helper (`crate::admin`), where this same
//! hook runs meanwhile.

use crate::wins::SENT;
use lumbak_core::keys::{Action, Event, Keys, Wants};
use lumbak_core::rolled::{Answer as First, OVERLAP, Rolled};
use lumbak_core::switch::{ALT, Answer, Ask, NOTHING, Switch, TAB, Takes};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::SeqCst};
use std::sync::{Mutex, OnceLock, PoisonError, mpsc};
use std::thread::{self, JoinHandle};
use windows::Win32::Foundation::{E_FAIL, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_HIGHEST};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyboardLayout, HKL, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    MAPVK_VK_TO_CHAR, MOD_ALT, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, MapVirtualKeyExW, RegisterHotKey, SendInput, SetFocus, UnregisterHotKey, VIRTUAL_KEY, VK_CONTROL, VK_DOWN, VK_LEFT, VK_LWIN, VK_RWIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DefWindowProcW, DispatchMessageW, GetForegroundWindow, KillTimer, GetMessageW, GetShellWindow, GetWindowThreadProcessId, HHOOK,
    KBDLLHOOKSTRUCT, LLKHF_INJECTED, LLKHF_UP, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, RegisterClassExW, SetForegroundWindow, SetTimer,
    SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_APP, WM_HOTKEY, WM_QUIT, WM_SYSCOMMAND, WM_TIMER, WNDCLASSEXW, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_POPUP, WS_VISIBLE,
};
use windows::core::{Result, w};

/// How often the thread puts in a fresh hook. Windows has no way to ask whether it is still there.
const REHOOK_MS: u32 = 30_000;

/// The hook's thread and its id. The hook itself never takes this lock.
static RUNNING: Mutex<Option<(u32, JoinHandle<()>)>> = Mutex::new(None);

/// The keys of the volume are the bar's.
static VOLUME: AtomicBool = AtomicBool::new(false);

/// The keys of the volume come as [`Action::Volume`] from now on, or go to Windows, which shows its own sign for them. For
/// while the bar shows the volume itself; it needs the hook ([`start`]). It costs nothing: at any time, as often as one likes.
pub fn volume(on: bool) {
    if VOLUME.swap(on, SeqCst) != on {
        crate::admin::others();
    }
}

pub(crate) fn ours_is_volume() -> bool {
    VOLUME.load(SeqCst)
}

thread_local! {
    /// The hook thread's. A `Cell`, copied out and in: Windows may call the hook again from inside
    /// itself (`SendInput`), and nothing is borrowed when it does.
    static STATE: Cell<Option<(Keys, fn(Action))>> = const { Cell::new(None) };
    /// The same: what is typed right after the Windows key, and the timer of the letter that waits.
    static ROLLED: Cell<Rolled> = const { Cell::new(Rolled::new()) };
    static WAITS: Cell<usize> = const { Cell::new(0) };
}

/// The letter that was typed over the Windows key (0: none): the Start that opens asks for it.
// ponytail: over an administrator's window it is the helper that hears it, and the letter stays there. A number of its own to the bar, if missed.
static TYPED: AtomicU32 = AtomicU32::new(0);
/// What a letter that waited is typed again with: it is the user's, and `Rolled` has heard it.
const AGAIN: usize = SENT ^ 1;

/// The first letter of what is typed in a Start that has just been asked for, once: it goes to whoever has the keyboard now.
pub fn type_first() {
    let vk = TYPED.swap(0, SeqCst);
    if vk != 0 {
        send([(vk, false), (vk, true)]);
    }
}

/// Takes the keys `wants` names, in place of what an earlier call took. With none, no hook is put in.
///
/// `on_action` runs inside the hook, on its thread: it may only post a message and return. Anything
/// slower gets the hook removed, and anything that waits for the thread calling `start` or `stop`
/// (a `SendMessage`, a lock) hangs both.
pub fn start(wants: Wants, on_action: fn(Action)) -> Result<()> {
    stop();
    if wants == Wants::default() {
        return Ok(());
    }
    let (tx, rx) = mpsc::channel();
    let thread = thread::Builder::new().name("keys".into()).spawn(move || {
        let mut keys = Keys::new(wants);
        keys.join(down);
        STATE.set(Some((keys, on_action)));
        let mut m = MSG::default();
        unsafe {
            _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE); // makes its queue, for `stop`
            // With the processor full it must have its turn all the same: late too often, the hook is removed.
            _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        }
        match hook() {
            Ok(h) => {
                _ = tx.send(Ok(unsafe { GetCurrentThreadId() }));
                pump(h);
            }
            Err(e) => _ = tx.send(Err(e)),
        }
    })?;
    let id = rx.recv().unwrap_or(Err(E_FAIL.into()))?;
    *RUNNING.lock().unwrap_or_else(PoisonError::into_inner) = Some((id, thread));
    Ok(())
}

/// Gives the keys back to Windows. The hook is out when it returns. Not from `on_action`.
pub fn stop() {
    let running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some((id, thread)) = running {
        unsafe { _ = PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0)) };
        _ = thread.join();
    }
}

fn hook() -> Result<HHOOK> {
    unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), Some(GetModuleHandleW(None)?.into()), 0) }
}

/// The hook is called from this loop.
fn pump(mut h: HHOOK) {
    let mut m = MSG::default();
    let mut hot = HotKeys::default();
    hot.follow(true);
    unsafe {
        // Should Windows drop the hook all the same (a stall longer than its timeout, a machine at
        // its limit), a fresh one now and then. The new one goes in before the old one goes, and
        // neither runs in between: no gap, and the state is the thread's, not the hook's.
        // ponytail: it wakes this thread twice a minute at rest, and the keys can be Windows' for up
        // to 30 s after a drop; Windows tells nobody. (But Alt+Tab, which then comes as a hot key, and puts it back.)
        SetTimer(None, 0, REHOOK_MS, None);
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            if m.message == WM_TIMER && m.wParam.0 == WAITS.get() {
                again(None);
                continue;
            }
            if matches!(m.message, WM_TIMER | WM_HOTKEY | THEIRS)
                && let Ok(new) = hook()
            {
                _ = UnhookWindowsHookEx(std::mem::replace(&mut h, new));
            }
            match m.message {
                // (The keyboard's language may be another, or a program that had one of them gone.)
                WM_TIMER => hot.follow(false),
                WM_HOTKEY => hot_key(&m),
                TABBED if m.hwnd.is_invalid() => hot_key(&m),
                FOLLOW if m.hwnd.is_invalid() => hot.follow(true),
                THEIRS if m.hwnd.is_invalid() => theirs(),
                _ => _ = DispatchMessageW(&m),
            }
        }
        _ = UnhookWindowsHookEx(h);
        // Its window goes with the thread, and so do the hot keys.
        CATCHER.store(0, SeqCst);
    }
}

unsafe extern "system" fn on_key(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let next = || unsafe { CallNextHookEx(None, code, wp, lp) };
    let Some((mut keys, on_action)) = STATE.get().filter(|_| code >= 0) else { return next() };
    let k = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
    let e = Event {
        vk: k.vkCode,
        up: k.flags.contains(LLKHF_UP),
        ours: k.flags.contains(LLKHF_INJECTED) && k.dwExtraInfo == SENT,
        time: k.time,
    };
    if e.vk == TAB && !e.up {
        HEARD.store(e.time.max(1), SeqCst);
    }
    if let Some(taken) = switch_key(e, &next) {
        return taken;
    }
    if !e.ours && k.dwExtraInfo != AGAIN && keys.wants().start {
        let mut rolled = ROLLED.get();
        let first = rolled.key(e, down);
        ROLLED.set(rolled);
        match first {
            First::Pass => {}
            First::Swallow => return LRESULT(1),
            First::Wait => {
                WAITS.set(unsafe { SetTimer(None, 0, OVERLAP, None) });
                return LRESULT(1);
            }
            First::After(vk) => {
                again(Some(vk));
                // (This same hook was called for it.)
                if let Some((now, _)) = STATE.get() {
                    keys = now;
                }
            }
            First::Typed(vk) => {
                rested();
                TYPED.store(vk, SeqCst);
            }
        }
    }
    keys.takes_volume(VOLUME.load(SeqCst));
    let v = keys.key(e, down);
    STATE.set(Some((keys, on_action)));
    // Keys refused: the real release goes through, or Win would be left down for every program.
    if v.swallow && v.send.is_none_or(send) {
        if let Some(a) = v.action {
            on_action(a);
        }
        return LRESULT(1);
    }
    let r = next();
    if r.0 != 0
        && !e.up
        && !e.ours
        && let Some((mut keys, _)) = STATE.get()
    {
        keys.refused(e.vk);
        STATE.set(Some((keys, on_action)));
    }
    r
}

/// Nothing waits any more.
fn rested() {
    let timer = WAITS.replace(0);
    if timer != 0 {
        _ = unsafe { KillTimer(None, timer) };
    }
}

/// The letter that waited was a shortcut's: its press is typed again. (None: the one whose moment is over.)
fn again(vk: Option<u32>) {
    rested();
    let mut rolled = ROLLED.get();
    let vk = vk.or_else(|| rolled.late());
    ROLLED.set(rolled);
    if let Some(vk) = vk {
        let mut press = input(VIRTUAL_KEY(vk as u16), false);
        press.Anonymous.ki.dwExtraInfo = AGAIN;
        unsafe { SendInput(&[press], size_of::<INPUT>() as i32) };
    }
}

/// Whether Windows has `vk` down. It is told of a key only after the hook, so inside it this is how
/// things were before the event.
pub(crate) fn down(vk: u32) -> bool {
    unsafe { GetAsyncKeyState(vk as i32) < 0 }
}

/// Those keys at once in that window, once it has the keyboard back from a menu of ours; if another gets it, in none.
pub fn press_in(window: isize, keys: &'static [u32]) {
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    let there = move || unsafe { GetForegroundWindow() }.0 as isize == window;
    std::thread::spawn(move || {
        let wait = |ms| std::thread::sleep(std::time::Duration::from_millis(ms));
        if (0..60).any(|_| there() || { wait(10); false }) {
            wait(30); // (it says which of its boxes has it)
            if there() {
                send(keys.iter().map(|vk| (*vk, false)).chain(keys.iter().rev().map(|vk| (*vk, true))).collect::<Vec<_>>());
            }
        }
    });
}

/// Types `keys` (key, released), all at once: nothing else that is typed comes between them. Whether Windows took
/// them all.
pub(crate) fn send(keys: impl AsRef<[(u32, bool)]>) -> bool {
    let inputs: Vec<INPUT> = keys.as_ref().iter().map(|&(vk, up)| input(VIRTUAL_KEY(vk as u16), up)).collect();
    unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) == inputs.len() as u32 }
}

fn input(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    let mut flags = if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) };
    // (And the arrows, or they would be those of the number pad.)
    if vk == VK_LWIN || vk == VK_RWIN || (VK_LEFT.0..=VK_DOWN.0).contains(&vk.0) {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    let ki = KEYBDINPUT { wVk: vk, dwFlags: flags, dwExtraInfo: SENT, ..Default::default() };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}

// ---- Alt+Tab: `lumbak_core::switch` decides

/// Which keys are ours ([`Takes`]), and the switcher is open. That one is the hook's to say, but for a switcher that
/// closed by itself ([`switcher_closed`]).
static SWITCHES: AtomicBool = AtomicBool::new(false);
static SEARCH: AtomicBool = AtomicBool::new(false);
static OPEN: AtomicBool = AtomicBool::new(false);
static ASKED: OnceLock<fn(Ask)> = OnceLock::new();

thread_local! {
    /// The hook thread's, as `STATE` is.
    static SWITCH: Cell<Switch> = const { Cell::new(Switch::NEW) };
}

/// Tells the thread that the options are others: its hot keys are to follow. (A message of this thread's, which has
/// none but its own.)
const FOLLOW: u32 = WM_APP;

/// Alt+Tab is ours from now on, with what the options have go with it, or Windows' again. It needs the thread
/// ([`start`]); by itself it starts none.
///
/// `asked` runs inside the hook, as `start`'s: it may only post a message. The first one given stays.
pub fn switcher(takes: Takes, asked: fn(Ask)) {
    _ = ASKED.set(asked);
    SEARCH.store(takes.search, SeqCst);
    let was = SWITCHES.swap(takes.on, SeqCst);
    if !takes.on {
        OPEN.store(false, SeqCst);
    }
    if was != takes.on {
        crate::admin::others();
    }
    if let Some((id, _)) = &*RUNNING.lock().unwrap_or_else(PoisonError::into_inner) {
        unsafe { _ = PostThreadMessageW(*id, FOLLOW, WPARAM(0), LPARAM(0)) };
    }
}

/// Tells the thread that Windows' own switcher is in front.
const THEIRS: u32 = WM_APP + 1;
/// When the hook last heard Tab go down, by Windows' clock of ms. (0: never.)
static HEARD: AtomicU32 = AtomicU32::new(0);

/// Windows' own switcher came in front. If it did in place of ours, the hook wasn't called: a fresh one goes in at once, before
/// everybody else's. It only leaves word: at any time, from any event.
pub fn theirs_came() {
    if let Some((id, _)) = &*RUNNING.lock().unwrap_or_else(PoisonError::into_inner) {
        unsafe { _ = PostThreadMessageW(*id, THEIRS, WPARAM(0), LPARAM(0)) };
    }
}

/// The log says whether the press was heard: if not, another program keeps the keys from us.
fn theirs() {
    let ours = down(ALT) && takes().on || [VK_LWIN, VK_RWIN].iter().any(|vk| down(vk.0 as u32)) && STATE.get().is_some_and(|(keys, _)| keys.wants().view);
    // (With Ctrl it is Windows' for good.)
    if ours && !down(VK_CONTROL.0 as u32) {
        let heard = match HEARD.load(SeqCst) {
            0 => "never heard Tab".to_string(),
            at => format!("heard Tab {} ms ago", unsafe { GetTickCount() }.wrapping_sub(at)),
        };
        eprintln!("lumbak: Windows' own switcher came in place of ours: the hook {heard}");
    }
}

pub(crate) fn ours_are_tabs() -> bool {
    SWITCHES.load(SeqCst)
}

/// Alt+Tab was pressed over an administrator's window, says the helper, which took it: the rest is as when it comes as a hot key.
pub fn tabbed(back: bool) {
    if let Some((id, _)) = &*RUNNING.lock().unwrap_or_else(PoisonError::into_inner) {
        unsafe { _ = PostThreadMessageW(*id, TABBED, WPARAM(back as usize), LPARAM((TAB as isize) << 16)) };
    }
}
/// (As `WM_HOTKEY` comes, with the place in `HOT` and the key.)
const TABBED: u32 = WM_APP + 2;

fn takes() -> Takes {
    Takes { on: SWITCHES.load(SeqCst), search: SEARCH.load(SeqCst) }
}

/// The switcher closed without the keys (a click): they are everybody's again.
pub fn switcher_closed() {
    OPEN.store(false, SeqCst);
}

/// Alt is down, as Windows has it: for whoever shows the switcher to ask now and then. (When the hook does hear Alt go
/// up it has said so before Windows counts it as up, and a message comes before a timer.)
pub fn alt_down() -> bool {
    down(ALT)
}

/// The keyboard as the window in front has it: each has its own language.
fn layout() -> HKL {
    unsafe { GetKeyboardLayout(GetWindowThreadProcessId(front(), None)) }
}

/// The letter that key types by itself there, if it types one. (What would only put an accent on the next doesn't.)
fn types(vk: u32) -> Option<char> {
    char::from_u32(unsafe { MapVirtualKeyExW(vk, MAPVK_VK_TO_CHAR, Some(layout())) }).filter(|c| !c.is_control())
}

/// What the switcher does with a key: the hook's answer if it takes it, none if it is the others'.
fn switch_key(e: Event, next: &impl Fn() -> LRESULT) -> Option<LRESULT> {
    let mut switch = SWITCH.get();
    switch.open &= OPEN.load(SeqCst);
    let a = switch.key(e, takes(), down, types);
    if a.swallow {
        // The hooks after ours see it whole, down and up. One that takes the press that would open it (a remote
        // desktop or a virtual machine that has the keyboard) has it: nothing opens.
        let theirs = next();
        if a.opened && theirs.0 != 0 {
            switch.refused();
            SWITCH.set(switch);
            return Some(theirs);
        }
    }
    act(switch, a);
    a.swallow.then_some(LRESULT(1))
}

/// The machine is as `switch` from now on, and what it answered is done.
fn act(switch: Switch, a: Answer) {
    // Written down before anything is typed: Windows calls the hook again from inside `SendInput`.
    SWITCH.set(switch);
    OPEN.store(switch.open, SeqCst);
    if a.cover {
        let keys = [input(VIRTUAL_KEY(NOTHING as u16), false), input(VIRTUAL_KEY(NOTHING as u16), true)];
        unsafe { SendInput(&keys, size_of::<INPUT>() as i32) };
    }
    if let (Some(ask), Some(asked)) = (a.ask, ASKED.get()) {
        asked(ask);
    }
}

// ---- The keys the hook isn't called for: an administrator's window has the keyboard, or Windows took the hook away

/// Each hot key by its number: what it asks for. They are Alt and Tab, with Shift for backwards. After them come Win+Tab and Win+C.
const HOT: [Ask; 2] = [Ask::Next, Ask::Back];
const VIEW: usize = HOT.len();
const CHARMS: usize = VIEW + 1;

/// The same keys, asked of Windows (`RegisterHotKey`): it looks for them itself, after the hooks and before its own
/// switcher, whoever has the keyboard. So one comes only when the hook didn't take that press, and never both.
/// They are the thread's that asks for them: each is the key that Windows has given it there, if any.
#[derive(Default)]
struct HotKeys([Option<u32>; CHARMS + 1]);

impl HotKeys {
    /// They become those the options want now. `say`: tell of one that another program has.
    fn follow(&mut self, say: bool) {
        for (n, has) in self.0.iter_mut().enumerate() {
            let wants = STATE.get().map(|(keys, _)| keys.wants()).unwrap_or_default();
            let wanted = match n {
                VIEW => wants.view.then_some(TAB),
                CHARMS => wants.charms.then_some(lumbak_core::keys::C),
                _ => takes().on.then_some(TAB),
            };
            if *has == wanted {
                continue;
            }
            unsafe {
                if has.take().is_some() {
                    _ = UnregisterHotKey(None, n as i32);
                }
                let Some(vk) = wanted else { continue };
                // (Held down it comes again and again, as it does through the hook.)
                let with = [MOD_ALT, MOD_ALT | MOD_SHIFT, MOD_WIN | MOD_NOREPEAT, MOD_WIN | MOD_NOREPEAT][n];
                match RegisterHotKey(None, n as i32, with, vk) {
                    Ok(()) => *has = Some(vk),
                    // (Windows may well keep Win+Tab for itself.)
                    Err(e) if say => eprintln!("lumbak: {} by hot key is another program's: {e}", ["Alt+Tab", "Shift+Alt+Tab", "Win+Tab", "Win+C"][n]),
                    Err(_) => {}
                }
            }
        }
    }
}

fn hot_key(m: &MSG) {
    if let (Some((_, on_action)), VIEW | CHARMS) = (STATE.get(), m.wParam.0) {
        return on_action(if m.wParam.0 == VIEW { Action::View } else { Action::Charms });
    }
    let Some(&ask) = HOT.get(m.wParam.0) else { return };
    let mut switch = SWITCH.get();
    switch.open &= OPEN.load(SeqCst);
    let a = switch.hot((m.lParam.0 >> 16) as u32 & 0xFFFF, ask, takes());
    if a.ask.is_none() {
        return;
    }
    // Alt has just gone down: if Windows says it is up, it isn't telling us of the keys (or it was let go already, and
    // then this lasts as long as it takes to go to the window chosen).
    if !alt_down() {
        catch();
    }
    act(switch, a);
}

/// The window that has the keyboard while the switcher is up over one whose keys we aren't told of, and that one.
static CATCHER: AtomicIsize = AtomicIsize::new(0);
static FROM: AtomicIsize = AtomicIsize::new(0);

/// The keyboard comes to a window of ours that shows nothing. While it has it Windows calls the hook, and says which keys
/// are down: Alt's release is heard. Only from a hot key, which brings with it the right to do it. If Windows refuses, Alt
/// counts as let go, and the switcher goes to the window before: a quick Alt+Tab.
fn catch() {
    let front = unsafe { GetForegroundWindow() };
    if caught(front) {
        return;
    }
    if CATCHER.load(SeqCst) == 0 {
        CATCHER.store(catcher().map_or(0, |h| h.0 as isize), SeqCst);
    }
    FROM.store(front.0 as isize, SeqCst);
    unsafe { _ = SetForegroundWindow(HWND(CATCHER.load(SeqCst) as _)) };
}

/// It has no size, no place among the windows, and never gets the keyboard but by [`catch`].
fn catcher() -> Result<HWND> {
    unsafe extern "system" fn heard(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        // Alt let go alone opens a window's menu, and Alt+F4 closes it. This one has none, and stays.
        if m == WM_SYSCOMMAND { LRESULT(0) } else { unsafe { DefWindowProcW(h, m, wp, lp) } }
    }
    let name = w!("lumbak2-keys");
    unsafe {
        let module = GetModuleHandleW(None)?.into();
        // (Again, on another thread of these, it is there already.)
        RegisterClassExW(&WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(heard), hInstance: module, lpszClassName: name, ..Default::default() });
        CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, name, w!(""), WS_POPUP | WS_VISIBLE, 0, 0, 0, 0, None, None, Some(module), None)
    }
}

fn caught(front: HWND) -> bool {
    !front.is_invalid() && front.0 as isize == CATCHER.load(SeqCst)
}

/// The keyboard is with us in place of whoever had it.
pub fn catching() -> bool {
    caught(unsafe { GetForegroundWindow() })
}

/// The window in front, as the user has it: not the one that hears the keys for the switcher.
pub fn front() -> HWND {
    let front = unsafe { GetForegroundWindow() };
    if caught(front) { HWND(FROM.load(SeqCst) as _) } else { front }
}

/// The keyboard goes back to who had it, unless somebody else has it by now. (Closed meanwhile, to the desktop.)
pub fn give_back() {
    if catching() {
        unsafe { _ = SetForegroundWindow(front()).as_bool() || SetForegroundWindow(GetShellWindow()).as_bool() };
    }
}

/// An input of ours that does nothing, the pointer moved by nothing: the last one is this program's.
pub(crate) fn nudge() {
    unsafe { SendInput(&[INPUT { r#type: INPUT_MOUSE, ..Default::default() }], size_of::<INPUT>() as i32) };
}

/// The keyboard goes to `window`, one of this thread's, though Windows didn't give it when asked. It gives
/// it only to the program with the last input, and a Windows key that the hook took counts as nobody's.
/// v1's way: [`nudge`], and if the program in
/// front still keeps it, asking as if we were part of that program.
pub fn insist(window: HWND) {
    nudge();
    unsafe {
        _ = SetForegroundWindow(window);
        let front = GetForegroundWindow();
        if front != window && !front.is_invalid() {
            let (them, us) = (GetWindowThreadProcessId(front, None), GetCurrentThreadId());
            // (Tied to a program that hangs we would hang with it: only for this one call.)
            if them != us && AttachThreadInput(us, them, true).as_bool() {
                _ = SetForegroundWindow(window);
                _ = AttachThreadInput(us, them, false);
            }
        }
        _ = SetFocus(Some(window));
    }
}
