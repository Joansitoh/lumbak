//! Windows' notifications, for the tray's bell (Windows 11's, next to the clock): how many wait in
//! the notification center, and whether Do not disturb is on.
//! - How many: `UserNotificationListener`, which works without package identity while the user
//!   lets desktop apps read notifications (Settings > Privacy & security > Notifications, on by
//!   default); otherwise None and the bell shows no number. Its `NotificationChanged` event needs
//!   package identity (it fails with "element not found"), so [`watch`] re-counts when Windows'
//!   notification database (%LOCALAPPDATA%\Microsoft\Windows\Notifications) is written: a
//!   notification arrived or was dismissed.
//! - Do not disturb: the shell's own state, `WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED` (the active
//!   quiet-hours profile: 0 off, else on), read with `NtQueryWnfStateData` and followed with
//!   `RtlSubscribeWnfStateChangeNotification`, both looked up in ntdll at run time (undocumented:
//!   if they're missing, Do not disturb reads as off). Only read: Windows has no stable way to turn
//!   it on or off from outside (sources::toggles).
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::time::{Duration, Instant, SystemTime};
use windows::UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus};
use windows::UI::Notifications::NotificationKinds;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_NOTIFY_CHANGE_SIZE, FindCloseChangeNotification, FindFirstChangeNotificationW};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Threading::{CreateEventW, SetEvent, WaitForMultipleObjects};
use windows::core::{HSTRING, PCWSTR, s, w};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct NotifyNow {
    /// Notifications in the notification center (None: Windows doesn't let lumbak read them).
    pub count: Option<u32>,
    pub dnd: bool,
}

/// How many notifications wait in the notification center. Blocks (WinRT): a worker thread with
/// COM. Never asks for access (that prompt is for packaged apps): None if it isn't allowed.
pub fn count() -> Option<u32> {
    let l = UserNotificationListener::Current().ok()?;
    if l.GetAccessStatus().ok()? != UserNotificationListenerAccessStatus::Allowed {
        return None;
    }
    l.GetNotificationsAsync(NotificationKinds::Toast).ok()?.join().ok()?.Size().ok()
}

/// The quiet-hours profile's state name (WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED).
const QUIET_HOURS: u64 = 0x0D83_063E_A3BF_1C75;

type QueryWnf = unsafe extern "system" fn(name: *const u64, type_id: *const c_void, scope: *const c_void, stamp: *mut u32, buf: *mut c_void, size: *mut u32) -> i32;
type WnfCallback = unsafe extern "system" fn(name: u64, stamp: u32, type_id: *const c_void, ctx: *mut c_void, buf: *const c_void, len: u32) -> i32;
type SubscribeWnf = unsafe extern "system" fn(sub: *mut *mut c_void, name: u64, stamp: u32, cb: WnfCallback, ctx: *mut c_void, type_id: *const c_void, group: u32, flags: u32) -> i32;

/// An ntdll export, None when this Windows hasn't it.
fn ntdll(name: windows::core::PCSTR) -> Option<unsafe extern "system" fn() -> isize> {
    unsafe { GetProcAddress(GetModuleHandleW(w!("ntdll.dll")).ok()?, name) }
}

/// Do not disturb is on, and the state's change stamp (for the subscription). A system call: cheap.
fn quiet_hours() -> Option<(bool, u32)> {
    let f: QueryWnf = unsafe { std::mem::transmute(ntdll(s!("NtQueryWnfStateData"))?) };
    let (mut stamp, mut buf, mut size) = (0u32, [0u32; 4], 16u32);
    let st = unsafe { f(&QUIET_HOURS, std::ptr::null(), std::ptr::null(), &mut stamp, buf.as_mut_ptr().cast(), &mut size) };
    // No data published yet (size 0): off.
    (st >= 0).then_some((size >= 4 && buf[0] != 0, stamp))
}

/// Do not disturb is on (None: this Windows can't tell). Cheap.
pub fn dnd() -> Option<bool> {
    quiet_hours().map(|q| q.0)
}

/// Both. Blocks (the count): a worker thread with COM.
pub fn now() -> NotifyNow {
    NotifyNow { count: count(), dnd: dnd().unwrap_or(false) }
}

static WANT: AtomicBool = AtomicBool::new(true);
/// [`watch`]'s wake-up event (null until it runs).
static WAKE: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

/// Whether anyone shows the bell now: while not, [`watch`] reads nothing (it keeps sleeping).
/// Shown again, it reads at once.
pub fn set_wanted(on: bool) {
    let was = WANT.swap(on, Ordering::AcqRel);
    let ev = WAKE.load(Ordering::Acquire);
    if on && !was && !ev.is_null() {
        unsafe { _ = SetEvent(HANDLE(ev)) };
    }
}

unsafe extern "system" fn on_quiet_hours(_name: u64, _stamp: u32, _type_id: *const c_void, ctx: *mut c_void, _buf: *const c_void, _len: u32) -> i32 {
    unsafe { _ = SetEvent(HANDLE(ctx)) };
    0
}

/// Calls `on` with the state now, then on every change: the notification database written (a
/// notification came or went: re-counted a moment later, once per burst), or Do not disturb
/// switched (the shell's WNF notification). Once; runs for good, asleep in the kernel meanwhile.
/// The directory's notification alone is slow (the database's directory entry is updated lazily),
/// so while the bell shows it also looks at the files every `POLL` (cheap: their sizes and times)
/// and re-counts when they changed, and every `SAFETY` regardless; a missing WNF export leaves Do
/// not disturb to those timers.
pub fn watch(on: fn(NotifyNow)) {
    static ON: AtomicBool = AtomicBool::new(false);
    if ON.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(move || unsafe {
        _ = CoInitializeEx(None, COINIT_MULTITHREADED); // WinRT: the listener
        let dir = std::env::var_os("LOCALAPPDATA").map(|d| HSTRING::from(std::path::Path::new(&d).join(r"Microsoft\Windows\Notifications").as_os_str()));
        let open = || dir.as_ref().and_then(|d| FindFirstChangeNotificationW(d, false, FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_SIZE).ok());
        // Signalled by Do not disturb's WNF callback, and by `set_wanted` (the bell shown again).
        let Ok(quiet) = CreateEventW(None, false, false, PCWSTR::null()) else { return };
        WAKE.store(quiet.0, Ordering::Release);
        if let Some(f) = ntdll(s!("RtlSubscribeWnfStateChangeNotification")) {
            let f: SubscribeWnf = std::mem::transmute(f);
            let mut sub = std::ptr::null_mut();
            let stamp = quiet_hours().map_or(0, |q| q.1);
            _ = f(&mut sub, QUIET_HOURS, stamp, on_quiet_hours, quiet.0, std::ptr::null(), 0, 0);
        }
        let mut db = open();
        let mut last: Option<NotifyNow> = None;
        let mut counted: Option<Option<u32>> = None;
        // The database files as last seen by `stamp`, and when the count was last read.
        let mut seen = stamp();
        let mut read_at = Instant::now();
        // What woke us: 0 the database, 1 Do not disturb, 2 a poll that found nothing new, else the
        // timer (or the first pass).
        let mut why = u32::MAX;
        loop {
            let want = WANT.load(Ordering::Acquire);
            if why == 2 {
                // Nothing changed: back to sleep (no count, the database's handle stays armed).
                let handles: Vec<HANDLE> = db.into_iter().chain([quiet]).collect();
                why = wake(&handles, db.is_some(), want);
                why = poll(why, want, &mut seen, read_at);
                continue;
            }
            if want && why == 0 {
                std::thread::sleep(Duration::from_millis(300)); // a burst of writes: let it settle
            }
            // The database's handle is re-armed by opening it again (a signalled one would wake us at
            // once forever), after counting: a write the count itself made doesn't wake us again.
            if why != 1 || db.is_none() {
                if let Some(h) = db.take() {
                    _ = FindCloseChangeNotification(h);
                }
                if want {
                    counted = Some(count());
                    (seen, read_at) = (stamp(), Instant::now());
                }
                db = open();
            }
            if want {
                if counted.is_none() {
                    counted = Some(count());
                    (seen, read_at) = (stamp(), Instant::now());
                }
                let n = NotifyNow { count: counted.flatten(), dnd: dnd().unwrap_or(false) };
                if last != Some(n) {
                    on(n);
                    last = Some(n);
                }
            } else {
                // Shown again: read and tell the state at once.
                (last, counted) = (None, None);
            }
            let handles: Vec<HANDLE> = db.into_iter().chain([quiet]).collect();
            why = wake(&handles, db.is_some(), want);
            why = poll(why, want, &mut seen, read_at);
        }
    });
}

/// While the bell shows, how often [`watch`] looks at the database files (`stamp`): dismissing a
/// notification writes them at once, but the directory's change notification only fires when
/// their directory entry catches up (lazily, often tens of seconds later).
const POLL: u32 = 1_000;
/// Re-counts at least this often anyway, in case a change slipped by both.
const SAFETY: u32 = 60_000;

/// Sleeps until the database's directory changes (0), Do not disturb switches (1) or the timer
/// runs out (u32::MAX): `POLL` while the bell shows, else `SAFETY`.
fn wake(handles: &[HANDLE], has_db: bool, want: bool) -> u32 {
    let r = unsafe { WaitForMultipleObjects(handles, false, if want { POLL } else { SAFETY }).0 };
    match (has_db, r) {
        (true, 0) => 0,
        (true, 1) | (false, 0) => 1,
        _ => u32::MAX,
    }
}

/// A timer wake-up while the bell shows: 0 (count) if the database files changed or `SAFETY`
/// passed since the last count, else 2 (nothing new). Other wake-ups pass through.
fn poll(why: u32, want: bool, seen: &mut Option<Stamp>, read_at: Instant) -> u32 {
    if why != u32::MAX || !want {
        return why;
    }
    let now = stamp();
    if now != *seen || read_at.elapsed() >= Duration::from_millis(SAFETY as u64) {
        *seen = now;
        0
    } else {
        2
    }
}

/// The database and its write-ahead log: sizes and last writes.
type Stamp = [(u64, Option<SystemTime>); 2];

/// Read through a handle (std's `metadata` opens the file), so it's current even while the
/// directory entry lags behind. None without the folder.
fn stamp() -> Option<Stamp> {
    let dir = std::path::Path::new(&std::env::var_os("LOCALAPPDATA")?).join(r"Microsoft\Windows\Notifications");
    let one = |f: &str| std::fs::metadata(dir.join(f)).map_or((0, None), |m| (m.len(), m.modified().ok()));
    Some([one("wpndatabase.db"), one("wpndatabase.db-wal")])
}
