//! The icons programs put in the notification area, without Explorer's taskbar.
//!
//! `Shell_NotifyIcon` finds the tray with `FindWindow("Shell_TrayWnd")` and sends it a WM_COPYDATA. We register a
//! topmost window of that class so programs talk to us first, keep our own copy of their icons, and pass every message
//! on to Explorer's real tray so it stays in sync (and nothing is lost if lumbak ends or crashes).
//!
//! **Order.** `taskbar::set_bypass(tray::bypass)` once, before `taskbar::hide`; then `start`. After
//! `taskbar::sync_explorer`, `raise`. On the way out, also from a panic hook, `stop` and only then `taskbar::restore`.
//!
//! **Who may wait.** `click` and `dismiss_menu` borrow the foreground, which can wait on a busy program: call them on a
//! thread of their own. `bypass` waits for what it runs. `stop` waits 2 s at most for a hung tray thread. The rest
//! answers at once.

mod act;
mod kept;
pub(crate) mod picture;
mod promoted;
mod wire;

pub use act::{Button, Hover, click, dismiss_menu, hover, menu_open};
pub use promoted::promoted;

use lumbak_core::held;
use lumbak_core::hide::Monitor;
use crate::{calls, fullscreen};
use crate::icons::Icon;
use crate::taskbar::explorer_tray;
use crate::wins;
use lumbak_core::talk::{Says, says};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::Shell::{QUNS_ACCEPTS_NOTIFICATIONS, QUNS_BUSY};
use windows::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, EVENT_OBJECT_REORDER, FindWindowW,
    GetMessageW, GetWindowThreadProcessId, HWND_BOTTOM, HWND_BROADCAST, HWND_MESSAGE, HWND_NOTOPMOST, HWND_TOPMOST, InSendMessage,
    IsWindow, KillTimer, MSG, MSGFLT_ALLOW, PostMessageW, PostQuitMessage, RegisterClassExW, RegisterWindowMessageW, SMTO_ABORTIFHUNG,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SendMessageTimeoutW, SetParent, SetTimer, SetWindowPos, WINEVENT_OUTOFCONTEXT, WM_CLOSE, WM_COMMAND,
    WM_COPYDATA, WM_TIMER, WM_USER, WNDCLASSEXW, WS_CHILD, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};
use windows::core::{GUID, PCWSTR, w};
use wire::{AskRect, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION, Notify};

/* ---------------- the list ---------------- */

#[derive(Default)]
struct Entry {
    hwnd: isize,
    uid: u32,
    guid: Option<GUID>,
    /// Whose it is (`wins::canonical_app`), read once: it's asked for on every change, also with its window gone.
    app: String,
    /// Its program took it out: it stays `GRACE`, for one that puts it back at once (`update`).
    gone: Option<Instant>,
    callback: u32,
    hicon: isize,
    tip: String,
    /// Its tooltip is ours to draw even from a version 4 icon (`NIF_SHOWTIP`).
    showtip: bool,
    version: u32,
    hidden: bool,
    /// From the last lumbak (`kept`); its program hasn't said anything since.
    restored: bool,
    /// At the size its program gave it.
    icon: Option<Arc<Icon>>,
    /// `icon` at the smaller sizes asked for: one per scale in use.
    small: Vec<(u32, Arc<Icon>)>,
    /// Where the bar said it was, on screen: what `Shell_NotifyIconGetRect` answers.
    rect: Option<RECT>,
}

impl Entry {
    fn key(&self) -> String {
        self.guid.map_or_else(|| format!("{}:{}", self.hwnd, self.uid), |g| format!("{g:?}"))
    }

    fn id(&self) -> String {
        self.guid.map_or_else(|| format!("{}:{}", self.app, self.uid), |g| format!("{g:?}"))
    }

    /// The program shows something of its own over it in place of our tooltip.
    fn own_tip(&self) -> bool {
        self.version >= 4 && !self.showtip && self.callback != 0
    }

    fn is(&self, guid: Option<GUID>, hwnd: isize, uid: u32) -> bool {
        self.guid == guid && (guid.is_some() || self.hwnd == hwnd && self.uid == uid)
    }

    fn set_icon(&mut self, new: Icon) {
        // The same pixels keep the old ones: nothing to redraw.
        if !self.icon.as_ref().is_some_and(|o| o.w == new.w && o.h == new.h && o.bgra == new.bgra) {
            self.icon = Some(Arc::new(new));
            self.small.clear();
        }
    }

    fn icon_at(&mut self, px: u32) -> Option<Arc<Icon>> {
        let whole = self.icon.as_ref()?;
        if whole.w.max(whole.h) <= px {
            return Some(whole.clone());
        }
        if let Some((_, i)) = self.small.iter().find(|(p, _)| *p == px) {
            return Some(i.clone());
        }
        let i = Arc::new(picture::shrink(whole, px));
        self.small.push((px, i.clone()));
        Some(i)
    }
}

/// An icon in the notification area.
pub struct Item {
    /// What `click` and `hover` take. Another one if the program restarts, unless it names its icon with a GUID.
    pub key: String,
    /// The same across restarts, for remembering which icons the user pinned. Two windows of one program may share it.
    pub id: String,
    pub tip: String,
    /// The same `Arc` as last time while the picture is the same.
    pub icon: Arc<Icon>,
    /// The program asked for it not to be shown (`NIS_HIDDEN`).
    pub hidden: bool,
    /// The window it answers to, and the message it hears clicks with.
    pub hwnd: isize,
    pub callback: u32,
}

static ICONS: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

/// The icons, in the order they came, with their pictures `px` pixels on the longer side; smaller when the program
/// gave a smaller one (never scaled up). Those without a picture are left out.
///
/// Nothing tells when a program dies without taking its icon out: this drops them, so call it too when a window
/// closes or the pointer comes over the icons.
pub fn items(px: u32) -> Vec<Item> {
    list(&mut held(&ICONS), px)
}

/// What Discord says there of the user: that of the apps that are `whose`. (It may have more than one icon, and an old one that says nothing new: the one that says
/// the most.) None: it says nothing, or we don't have the tray.
pub fn talks(whose: impl Fn(&str) -> bool) -> Option<Says> {
    held(&ICONS).iter().filter(|i| i.gone.is_none() && whose(&i.app)).filter_map(|i| says(&i.icon.as_ref()?.bgra)).max()
}

/// Whether Discord says there that something waits to be read. None: it is in a call, or isn't there.
pub(crate) fn unread() -> Option<bool> {
    held(&ICONS).iter().filter(|i| i.gone.is_none() && lumbak_core::talk::mutes_itself(&i.app)).filter_map(|i| lumbak_core::talk::unread(&i.icon.as_ref()?.bgra)).max()
}

/// Windows' own sound, network and battery, which Explorer adds like any other program: the bar has its own of each.
const SYSTEM: [GUID; 3] = [
    GUID::from_u128(0x7820ae73_23e3_4229_82c1_e41cb67d5b9c),
    GUID::from_u128(0x7820ae74_23e3_4229_82c1_e41cb67d5b9c),
    GUID::from_u128(0x7820ae75_23e3_4229_82c1_e41cb67d5b9c),
];

fn list(icons: &mut Vec<Entry>, px: u32) -> Vec<Item> {
    icons.retain(|i| i.gone.map_or_else(|| unsafe { IsWindow(Some(HWND(i.hwnd as _))) }.as_bool(), |t| t.elapsed() < GRACE));
    // One whose picture couldn't be read when it came: read again (cheap, and only for those).
    for i in icons.iter_mut().filter(|i| i.icon.is_none() && i.hicon != 0) {
        i.icon = picture::read(i.hicon).map(Arc::new);
    }
    let item = |i: &mut Entry| {
        let icon = i.icon_at(px)?;
        Some(Item { key: i.key(), id: i.id(), tip: i.tip.clone(), icon, hidden: i.hidden, hwnd: i.hwnd, callback: i.callback })
    };
    icons.iter_mut().filter(|i| i.guid.is_none_or(|g| !SYSTEM.contains(&g))).filter_map(item).collect()
}

/// The process of window `hwnd` (0: no such window).
fn pid_of(hwnd: isize) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(HWND(hwnd as _), Some(&mut pid)) };
    pid
}

/// The app of window `hwnd`. By its program and not `wins::app_key`, which asks the shell: the sender is waiting.
fn app_of(hwnd: isize) -> String {
    wins::canonical_app(&wins::exe_path(HWND(hwnd as _)).unwrap_or_default())
}

/// Asked for their icons again (`rebroadcast`), most programs just add them; some (Steam) take theirs out first and
/// take up to 2.5 s to add it. One taken out this soon after we asked stays this long, for it to come back. Any other
/// goes at once, as in Windows.
const GRACE: Duration = Duration::from_secs(5);

/// (whether we took it: what the program is told, whether anything the bar shows or uses changed: some programs send
/// the same icon again several times a second). `asked`: we broadcast less than `GRACE` ago.
fn update(icons: &mut Vec<Entry>, asked: bool, n: &Notify) -> (bool, bool) {
    let (guid, hwnd, uid) = (n.guid, n.hwnd, n.uid);
    let with_picture = n.hicon.is_some_and(|i| i != 0);
    let same = |i: &Entry| i.is(guid, hwnd, uid);
    // A program that answers `rebroadcast` adds all of its icons again: any other kept for it (`kept`) is an old one.
    let had = icons.len();
    if n.message == NIM_ADD && asked && icons.iter().any(|i| i.restored) {
        let pid = pid_of(hwnd);
        icons.retain(|i| !i.restored || same(i) || pid_of(i.hwnd) != pid);
    }
    let dropped = icons.len() != had;
    let mut pos = icons.iter().position(same);
    if n.message == NIM_ADD || (n.message == NIM_MODIFY && with_picture) {
        // Taken out a moment ago (maybe from a window of its program that's gone): the same one is back.
        pos = pos.or_else(|| {
            let app = guid.is_none().then(|| app_of(hwnd)).filter(|a| !a.is_empty())?;
            icons.iter().position(|i| i.gone.is_some() && i.guid.is_none() && i.uid == uid && i.app == app)
        });
        if let Some(i) = pos.map(|p| &mut icons[p]).filter(|i| i.gone.is_some()) {
            (i.gone, i.hwnd, i.callback, i.version, i.hidden) = (None, hwnd, 0, 0, false);
            i.tip.clear();
        }
    } else {
        pos = pos.filter(|&p| icons[p].gone.is_none());
    }

    match n.message {
        NIM_DELETE => {
            let Some(p) = pos else { return (false, false) };
            // Nothing to redraw yet: `GONE_TIMER` says when it's really gone.
            if asked {
                icons[p].gone = Some(Instant::now());
                return (true, false);
            }
            icons.remove(p);
            (true, true)
        }
        NIM_ADD | NIM_MODIFY | NIM_SETVERSION => {
            let state = |i: &Entry| (i.callback, i.version, i.hidden, i.showtip, i.tip.clone(), i.icon.as_ref().map(|r| Arc::as_ptr(r) as usize));
            let before = pos.map(|p| state(&icons[p]));
            let i = match pos {
                Some(p) => &mut icons[p],
                // A modify with its picture for one we never saw added counts as the add: its NIM_ADD can miss us
                // (sent while `bypass` had our window out of the way), and programs like qBittorrent (Qt) then only
                // ever modify it (its tooltip, every few seconds): it never showed.
                None if n.message == NIM_ADD || (n.message == NIM_MODIFY && with_picture) => {
                    icons.push(Entry { hwnd, uid, guid, app: app_of(hwnd), ..Default::default() });
                    icons.last_mut().unwrap()
                }
                None => return (false, false),
            };
            i.restored = false;
            if n.message == NIM_SETVERSION {
                i.version = n.version;
            }
            if let Some(c) = n.callback {
                i.callback = c;
            }
            if let Some(h) = n.hicon {
                // Read every time, not only for a new handle: a program that destroys its icon and makes the next one
                // can get the same handle back (the old picture stayed).
                i.hicon = h;
                // Unreadable (gone by the time we read it, or none): the last picture stays rather than the icon
                // vanishing from the bar; `list` tries again while it has none.
                if let Some(new) = picture::read(h) {
                    i.set_icon(new);
                }
            }
            if let Some((tip, show)) = &n.tip {
                (i.tip, i.showtip) = (tip.clone(), *show);
            }
            if let Some(h) = n.hidden {
                i.hidden = h;
            }
            // One with no picture yet is always news: `list` tries to read it again.
            (true, dropped || i.icon.is_none() || before != Some(state(i)))
        }
        _ => (false, false),
    }
}

/* ---------------- the window ---------------- */

/// Our `Shell_TrayWnd` (0: none).
static OURS: AtomicIsize = AtomicIsize::new(0);
/// Our `TrayNotifyWnd` (child of our Shell_TrayWnd): programs find the tray's rect through it.
static NOTIFY: AtomicIsize = AtomicIsize::new(0);
/// Held while `bypass` has our window out of the way.
static AWAY: Mutex<()> = Mutex::new(());
static CHANGED: Mutex<Option<fn()>> = Mutex::new(None);
/// When we last broadcast TaskbarCreated (our own comes back to our window too).
static BROADCAST: Mutex<Option<Instant>> = Mutex::new(None);

const RESYNC_TIMER: usize = 1;
/// An icon taken out is past its `GRACE`.
const GONE_TIMER: usize = 2;
/// The icons that came or went are written down (`kept`), once no more do for a moment.
const KEEP_TIMER: usize = 3;
const KEEP_MS: u32 = 5000;
/// Where.
static KEEP: Mutex<Option<PathBuf>> = Mutex::new(None);
/// After a missed stretch, wait this long for the dust to settle (Explorer still setting up its tray), then ask the
/// programs for their icons again.
const RESYNC_DELAY_MS: u32 = 1500;
/// Chromium and Electron programs (Discord, Steam, Edge...) miss the TaskbarCreated that `start` broadcasts right away
/// (seen live: their icons stayed with Explorer until a second one). One more, once, this much later; programs
/// already here just add theirs again.
// ponytail: fixed; if some program is still slower, broadcast on its first request instead.
const SECOND_CALL_MS: u32 = 3000;
/// At most this often for `on_reorder`'s resyncs: each one has every program send its icons again.
const RESYNC_EVERY: Duration = Duration::from_secs(30);
/// Explorer re-topmosts its tray now and then: ours is back in front in a few ms, and nothing is asked for. Only past
/// this many ms.
const MISSED_MS: u32 = 300;

/// One of our own messages to the tray window, registered (nothing else sends it by chance).
fn own_msg(cell: &'static OnceLock<u32>, name: PCWSTR) -> u32 {
    *cell.get_or_init(|| unsafe { RegisterWindowMessageW(name) })
}
fn taskbar_created() -> u32 {
    static M: OnceLock<u32> = OnceLock::new();
    own_msg(&M, w!("TaskbarCreated"))
}
/// From `on_reorder`: Explorer's tray was in front a while, so tray messages may have gone to it.
fn resync_msg() -> u32 {
    static M: OnceLock<u32> = OnceLock::new();
    own_msg(&M, w!("lumbak2.tray.resync"))
}
/// From `stop`: destroy the window on its own thread and end that thread.
fn close_msg() -> u32 {
    static M: OnceLock<u32> = OnceLock::new();
    own_msg(&M, w!("lumbak2.tray.close"))
}

/// We broadcast TaskbarCreated less than `d` ago: one arriving now is most likely our own.
fn broadcast_within(d: Duration) -> bool {
    held(&BROADCAST).is_some_and(|t| t.elapsed() < d)
}

fn tell() {
    let f = *held(&CHANGED);
    if let Some(f) = f {
        f();
    }
}

/// Create our tray window and ask every program to add its icons again. False: Windows refused the window.
/// `state_dir`: where the last lumbak left its icons (`tray.bin`): good for 2 minutes after it closed, and whatever their age if
/// it fell, which was just now.
///
/// `changed` is called when the list or an icon changes: time to read `items` again. It runs on the tray's own thread,
/// while the program that sent the icon waits for its answer: it must post a message and do nothing else.
///
/// The window lives on a thread of its own that only answers it. Programs wait for Shell_NotifyIcon's answer a few
/// seconds at most, then go on, and many destroy the icon they passed right away: on a busy thread their messages got
/// read late, the icon already gone (an icon with no picture never shows), and a whole session could start with an
/// empty tray. Here they're read while the program still waits.
pub fn start(state_dir: &Path, changed: fn()) -> bool {
    if OURS.load(Relaxed) != 0 {
        return true;
    }
    *held(&CHANGED) = Some(changed);
    held(&ICONS).extend(kept::read(state_dir, crate::taskbar::falls() > 0));
    *held(&KEEP) = Some(state_dir.into());
    let (tx, rx) = std::sync::mpsc::channel::<isize>();
    _ = lumbak_core::aside::begin("tray", move || unsafe {
        let Some((h, hook)) = create() else { return };
        _ = tx.send(h.0 as isize);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            DispatchMessageW(&m);
        }
        _ = UnhookWinEvent(hook);
    });
    let Ok(h) = rx.recv() else { return false };
    OURS.store(h, Relaxed);
    rebroadcast();
    calls::nudge();
    true
}

/// The tray is ours.
pub fn on() -> bool {
    OURS.load(Relaxed) != 0
}

/// Hand the tray back to Explorer: drop our window and have programs add their icons with it. Any number of times,
/// from any thread, also from a panic hook: it waits for none of our own locks.
pub fn stop(state_dir: &Path) {
    let h = OURS.swap(0, Relaxed);
    if h == 0 {
        return;
    }
    let h = HWND(h as _);
    // (First of all: whoever ends us may not wait for the rest. `try_lock`: a panic may have come with it held.)
    let keep = || ICONS.try_lock().is_ok_and(|icons| {
        kept::write(state_dir, &icons);
        true
    });
    let done = keep();
    unsafe {
        // Only its own thread can destroy it (`close_msg`; called on that thread, a panic there, it runs right here).
        // Not done (that thread hung): make it unfindable (message-only windows are invisible to FindWindow) so the
        // programs that add theirs again below get Explorer's tray, not a dying one.
        SendMessageTimeoutW(h, close_msg(), WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 2000, None);
        if IsWindow(Some(h)).as_bool() {
            _ = SetParent(h, Some(HWND_MESSAGE));
        }
    }
    // (Its thread is done with the icons.)
    if done || keep() {
        ICONS.try_lock().iter_mut().for_each(|icons| icons.clear());
    }
    rebroadcast();
}

/// Tell every program to add its icons again, with whoever owns the tray now. `start` and `stop` do; alone, it is for
/// whoever tidies up after a lumbak that died without `stop`. The app's own windows hear this `TaskbarCreated` too: it
/// is not Explorer starting again.
pub fn rebroadcast() {
    // (`try_lock`: `stop` may run in a panic hook.)
    if let Ok(mut b) = BROADCAST.try_lock() {
        *b = Some(Instant::now());
    }
    unsafe { _ = PostMessageW(Some(HWND_BROADCAST), taskbar_created(), WPARAM(0), LPARAM(0)) };
}

/// Put our tray window back in front of Explorer's if something got above it; true if it had to. The window sees to it
/// by itself; the app calls this after `taskbar::sync_explorer`. Nothing to do while `bypass` has it out of the way.
pub fn raise() -> bool {
    let Ok(_here) = AWAY.try_lock() else { return false };
    let h = HWND(OURS.load(Relaxed) as _);
    if h.is_invalid() || unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }.is_ok_and(|f| f == h) {
        return false;
    }
    _ = unsafe { SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
    true
}

/// Run `f`, once, with our tray window out of FindWindow's way: for `taskbar::set_bypass`, which says why. Not inside
/// itself. With no window of ours it just runs `f`, and waits for nothing.
pub fn bypass(f: &mut dyn FnMut()) {
    let h = HWND(OURS.load(Relaxed) as _);
    if h.is_invalid() {
        return f();
    }
    let _away = held(&AWAY); // `raise` leaves it where it is
    let put = |after| _ = unsafe { SetWindowPos(h, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
    put(HWND_NOTOPMOST);
    put(HWND_BOTTOM);
    f();
    put(HWND_TOPMOST);
}

/// The tray window and its TrayNotifyWnd, on the calling thread (`start`'s own), and the hook that keeps it in front.
unsafe fn create() -> Option<(HWND, HWINEVENTHOOK)> {
    unsafe {
        let inst = GetModuleHandleW(None).unwrap_or_default().into();
        let register = |name| {
            let class = WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(wndproc), hInstance: inst, lpszClassName: name, ..Default::default() };
            RegisterClassExW(&class);
        };
        register(w!("Shell_TrayWnd"));
        let ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW;
        let h = CreateWindowExW(ex, w!("Shell_TrayWnd"), w!(""), WS_POPUP, 0, 0, 0, 0, None, None, Some(inst), None).ok()?;
        // Run elevated (as admin), UIPI would drop what programs of a lower level send us: every icon (Explorer lets
        // the same through).
        for m in [WM_COPYDATA, taskbar_created()] {
            _ = ChangeWindowMessageFilterEx(h, m, MSGFLT_ALLOW, None);
        }
        calls::begin(h);
        // Programs that place their menu by the taskbar / tray (FindWindow Shell_TrayWnd, then its TrayNotifyWnd,
        // GetWindowRect) got an empty rect from us: menu in a screen corner.
        register(w!("TrayNotifyWnd"));
        let child = CreateWindowExW(Default::default(), w!("TrayNotifyWnd"), w!(""), WS_CHILD | WS_VISIBLE, 0, 0, 0, 0, Some(h), None, Some(inst), None);
        NOTIFY.store(child.map_or(0, |c| c.0 as isize), Relaxed);
        SetTimer(Some(h), RESYNC_TIMER, SECOND_CALL_MS, None);

        // Explorer re-topmosts its own Shell_TrayWnd now and then; stay in front of it so FindWindow keeps finding
        // ours. Z-order changes fire EVENT_OBJECT_REORDER: no poll. Delivered through this thread's message loop.
        // ponytail: any REORDER (also a program's list view) costs one FindWindow; filter by hwnd if it shows.
        Some((h, SetWinEventHook(EVENT_OBJECT_REORDER, EVENT_OBJECT_REORDER, None, Some(on_reorder), 0, 0, WINEVENT_OUTOFCONTEXT)))
    }
}

unsafe extern "system" fn on_reorder(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, time: u32) {
    if raise() && unsafe { GetTickCount() }.wrapping_sub(time) > MISSED_MS {
        // Meanwhile programs' icons went to Explorer's: ask for them again (wndproc: a moment later, at most every
        // RESYNC_EVERY).
        _ = unsafe { PostMessageW(Some(HWND(OURS.load(Relaxed) as _)), resync_msg(), WPARAM(0), LPARAM(0)) };
    }
}

/// Pass a message on to Explorer's tray: its answer (0 if it gave none). None: there is no Explorer.
fn forward(msg: u32, wp: WPARAM, lp: LPARAM) -> Option<isize> {
    let explorer = explorer_tray()?;
    let mut result = 0usize;
    unsafe { SendMessageTimeoutW(explorer, msg, wp, lp, SMTO_ABORTIFHUNG, 2000, Some(&mut result)) };
    Some(result as isize)
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let timer = |id, ms| _ = unsafe { SetTimer(Some(h), id, ms, None) };
    match msg {
        WM_COPYDATA => return LRESULT(unsafe { copydata(h, wp, lp) }),
        WM_TIMER if wp.0 == RESYNC_TIMER => {
            _ = unsafe { KillTimer(Some(h), RESYNC_TIMER) };
            calls::claim();
            rebroadcast();
        }
        WM_TIMER if wp.0 == GONE_TIMER => {
            _ = unsafe { KillTimer(Some(h), GONE_TIMER) };
            tell();
        }
        WM_TIMER if wp.0 == KEEP_TIMER => {
            _ = unsafe { KillTimer(Some(h), KEEP_TIMER) };
            if let Some(dir) = &*held(&KEEP) {
                kept::write(dir, &held(&ICONS));
            }
        }
        // (From a program that closes all it finds. Windows would destroy it, and every icon be gone.)
        WM_CLOSE => {}
        // Explorer's tray was (re)created (it restarted, or rebuilt its taskbar on a DPI or display change) and told
        // every program: they registered again with whichever "Shell_TrayWnd" FindWindow gave them, maybe its new one,
        // in front of ours. Those icons would be missing for good (programs only add once): ours in front again, then
        // ask them once more. Our own broadcast comes back here too: not that one.
        m if m == taskbar_created() => {
            calls::claim();
            if !broadcast_within(Duration::from_secs(3)) {
                raise();
                timer(RESYNC_TIMER, RESYNC_DELAY_MS);
            }
        }
        m if m == resync_msg() => {
            if !broadcast_within(RESYNC_EVERY) {
                timer(RESYNC_TIMER, RESYNC_DELAY_MS);
            }
        }
        m if m == close_msg() => unsafe {
            calls::end();
            _ = DestroyWindow(h);
            PostQuitMessage(0);
        },
        // (With an Explorer there, the answer is its own, below.)
        MAY_NOTIFY if explorer_tray().is_none() => return LRESULT(may_notify(fullscreen::monitor(fullscreen::front().1))),
        // What else programs and scripts ask the taskbar for (WM_COMMAND: "minimize all", the Run box...) is
        // Explorer's to do. Not the registered ones, broadcast: it has had those itself.
        WM_COMMAND | WM_USER..0xC000 if h.0 as isize != NOTIFY.load(Relaxed) => {
            if unsafe { InSendMessage() }.as_bool() {
                return LRESULT(forward(msg, wp, lp).unwrap_or(0));
            }
            if let Some(explorer) = explorer_tray() {
                _ = unsafe { PostMessageW(Some(explorer), msg, wp, lp) };
            }
        }
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    LRESULT(0)
}

/// What `SHQueryUserNotificationState` sends the taskbar, which chat and mail programs call before they show a notice. Not documented;
/// what it answers is (`QUNS_*`), and 0 is none of them.
const MAY_NOTIFY: u32 = 0x4EF;

/// Busy with an app over the whole screen, or notices are welcome.
// ponytail: Explorer also tells of a locked session, a presentation and exclusive Direct3D; add them if a program minds.
fn may_notify(front: Monitor) -> isize {
    (if front == Monitor::Free { QUNS_ACCEPTS_NOTIFICATIONS } else { QUNS_BUSY }).0 as isize
}

/// A request to the taskbar: ours are read, all go on to Explorer. The answer for its sender.
///
/// Safety: `lp` is a WM_COPYDATA's: null, or a COPYDATASTRUCT that Windows copied here with the bytes it counts.
unsafe fn copydata(h: HWND, wp: WPARAM, lp: LPARAM) -> isize {
    let Some(cds) = (unsafe { (lp.0 as *const COPYDATASTRUCT).as_ref() }) else { return 0 };
    let bytes = match cds.lpData.is_null() {
        true => &[],
        false => unsafe { std::slice::from_raw_parts(cds.lpData as *const u8, cds.cbData as usize) },
    };
    // Shell_NotifyIconGetRect: programs (FortiClient, Electron's tray...) place their menu by it. Explorer would answer
    // with where its own hidden taskbar has the icon, far from the bar: answer with where the bar showed it.
    if cds.dwData == 3
        && let Some(ask) = AskRect::parse(bytes)
        && let Some(r) = held(&ICONS).iter().find(|i| i.is(ask.guid, ask.hwnd, ask.uid)).and_then(|i| i.rect)
    {
        return rect_answer(ask.message, r);
    }
    // 1 = Shell_NotifyIcon. The rest (0 = SHAppBarMessage, 3 for an icon we never showed...) is only Explorer's
    // business. What the program is told for an icon message we keep (None: Explorer's answer):
    let mut ours = None;
    if cds.dwData == 1
        && let Some(n) = Notify::parse(bytes)
    {
        let asked = broadcast_within(GRACE);
        let (applied, changed) = update(&mut held(&ICONS), asked, &n);
        if changed {
            tell();
        }
        if applied && matches!(n.message, NIM_ADD | NIM_DELETE) {
            unsafe { SetTimer(Some(h), KEEP_TIMER, KEEP_MS, None) };
        }
        if applied && asked && n.message == NIM_DELETE {
            unsafe { SetTimer(Some(h), GONE_TIMER, GRACE.as_millis() as u32 + 50, None) };
        }
        if matches!(n.message, NIM_ADD | NIM_MODIFY | NIM_DELETE | NIM_SETVERSION) {
            ours = Some(applied);
        }
    }
    let explorer = forward(WM_COPYDATA, wp, lp);
    // The icons are ours: the program hears whether we took it, not Explorer's answer. Its hidden tray can refuse
    // every icon for a whole session (seen on Windows 11: every NIM_ADD failed, even shell32's own); programs that
    // check then add theirs again and again (FortiClient made a new window and re-added its plain icon every second,
    // so the bar lost its "connected" picture and a click found a window already gone; GlobalProtect retried every 5 s).
    if ours == Some(true) { 1 } else { explorer.unwrap_or(ours.map_or(1, isize::from)) }
}

/// 1: the top left. 2: the size, not the bottom right corner: FortiClient opened its menu at the icon's `right`, which
/// then came out twice as far from the screen's left: at its edge.
fn rect_answer(message: u32, r: RECT) -> isize {
    let (x, y) = if message == 2 { (r.right - r.left, r.bottom - r.top) } else { (r.left, r.top) };
    point(x, y) as i32 as isize
}

/// Two coordinates in one number, as in a mouse message.
fn point(x: i32, y: i32) -> u32 {
    x as u16 as u32 | (y as u16 as u32) << 16
}

#[cfg(test)]
mod tests;
