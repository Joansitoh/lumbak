//! The notifications Windows holds from other programs: reading them, hearing when they change, taking them
//! out, and pressing what they carry. From v1's `sources/notifications.rs`.
//!
//! - **Reading** is `UserNotificationListener`, the one way that works for a plain exe. It gives only the text: the
//!   buttons, the box to answer in and what a click does come from Windows' notification database, by the same
//!   number (`toast`). There is nothing to ask the user: `RequestAccessAsync`'s question is for packaged apps. A plain exe
//!   may read while Settings > Privacy & security > Notifications lets desktop apps, as it does by default;
//!   when it doesn't, [`list`] says None, and only the user can change that, there.
//! - **Hearing**: the listener's `NotificationChanged` needs package identity ("element not found" without it).
//!   Windows' notification platform also publishes its state inside the system (WNF, not documented): [`watch`]
//!   subscribes to that. No thread of ours waits and nothing polls.
//! - **Do not disturb** ([`quiet`]) is another of those states.
//!
//! None of this keeps Windows from showing its own banner as well: that is `banners`.

use lumbak_core::line_up::LineUp;
use crate::{toast, wins};
use lumbak_core::toast::{Extra, Go};
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{
    AtomicU32,
    Ordering::{AcqRel, Acquire, Release},
};
use std::sync::{Arc, Once, OnceLock};
use std::time::{Duration, SystemTime};
use windows::UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus};
use windows::UI::Notifications::{KnownNotificationBindings, NotificationKinds, UserNotification};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoIncrementMTAUsage, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::UI::Shell::{IShellItem, KF_FLAG_DEFAULT, SHCreateItemFromParsingName, SHGetKnownFolderPath};
use windows::core::{GUID, HRESULT, HSTRING, IUnknown, Interface, PCSTR, PCWSTR, PWSTR, Result, s, w};

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    /// Windows' own number for it.
    pub id: u32,
    /// The sender's key, as `wins` and `icons` name apps. Empty: Windows doesn't say who sent it. Windows' own
    /// parts (`Windows.SystemToast...`) have a key that is no app: `icons::icon` has nothing for it, and
    /// a click on one that has nothing of its own only puts it away.
    // (Some of those name a picture of their own, which `icons::icon` reads; the rest get the panel's bell.)
    pub app: String,
    /// Its name as Windows shows it.
    pub app_name: String,
    /// Its first line. Empty: it has no text (a picture alone).
    pub title: String,
    /// Its other lines, joined with " · ".
    pub text: String,
    pub when: SystemTime,
    /// What it can be asked besides (nothing, if Windows doesn't say).
    pub extra: Arc<Extra>,
}

/// What of a notification is pressed.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Body,
    /// One of its buttons, by its place.
    Button(usize),
    /// The box to answer in, with what was typed.
    Reply(String),
}

impl Note {
    /// Whoever sent it, by name.
    pub fn sender(&self) -> &str {
        if self.app_name.is_empty() { &self.app } else { &self.app_name }
    }

    /// Its sender's AppUserModelID. Empty: it has none (a tray icon's balloon).
    pub fn id_of_app(&self) -> &str {
        self.app.strip_prefix(APPS).unwrap_or_default()
    }

    /// What pressing that part of it asks for. None: nothing of its own.
    pub fn go(&self, part: &Part) -> Option<&Go> {
        match part {
            Part::Body => self.extra.launch.as_ref(),
            Part::Button(n) => self.extra.buttons.get(*n).map(|b| &b.go),
            Part::Reply(_) => self.extra.reply.as_ref().map(|r| &r.go),
        }
    }
}

/// What Windows holds now, newest first. None: it couldn't be read (the user doesn't let desktop apps, or
/// Windows failed), which is not the same as none left.
///
/// Blocks (it asks Windows' notification service; measured with nine: 284 ms the first time, 143 ms after): call
/// it on a worker thread. That thread needs no COM, and may have it either way.
pub fn list() -> Option<Vec<Note>> {
    let all = held(&listener()?).ok()?;
    let generic = KnownNotificationBindings::ToastGeneric().ok()?;
    let mut notes: Vec<Note> = all.iter().filter_map(|n| read(n, &generic).ok()).collect();
    notes.line_up_by_key(|n| std::cmp::Reverse(n.when));
    let mut extras = toast::extras(&notes.iter().map(|n| (n.id, n.id_of_app())).collect::<Vec<_>>());
    for note in &mut notes {
        note.extra = extras.remove(&note.id).unwrap_or_default();
    }
    Some(notes)
}

fn listener() -> Option<UserNotificationListener> {
    // COM for the whole process, for good: whoever calls in needs no `CoInitializeEx`.
    static UP: Once = Once::new();
    UP.call_once(|| unsafe { _ = CoIncrementMTAUsage() });
    let l = UserNotificationListener::Current().ok()?;
    (l.GetAccessStatus().ok()? == UserNotificationListenerAccessStatus::Allowed).then_some(l)
}

fn held(l: &UserNotificationListener) -> Result<Vec<UserNotification>> {
    let all = l.GetNotificationsAsync(NotificationKinds::Toast)?.join()?;
    // One that goes while it is read is left out.
    Ok((0..all.Size()?).filter_map(|i| all.GetAt(i).ok()).collect())
}

fn read(n: &UserNotification, generic: &HSTRING) -> Result<Note> {
    let info = n.AppInfo().ok();
    let id = info.as_ref().and_then(|a| a.AppUserModelId().ok()).unwrap_or_default().to_string();
    let app_name = info.and_then(|a| a.DisplayInfo().ok()?.DisplayName().ok()).unwrap_or_default().to_string();
    let lines = || -> Result<Vec<String>> {
        let all = n.Notification()?.Visual()?.GetBinding(generic)?.GetTextElements()?;
        Ok((0..all.Size()?).filter_map(|i| Some(all.GetAt(i).ok()?.Text().ok()?.to_string())).collect())
    };
    let (title, text) = title_and_text(&lines().unwrap_or_default());
    Ok(Note { id: n.Id()?, app: sender(&id), app_name, title, text, when: time(n.CreationTime()?.UniversalTime), extra: Arc::default() })
}

/// The app key of the sender with AppUserModelID `id`.
fn sender(id: &str) -> String {
    // A tray icon's balloon: Windows makes an id for the icon, and keeps the program under the same number in
    // its list of tray icons (seen on Windows 11, not documented).
    if let Some(program) = balloon(id).and_then(tray_program) {
        return wins::canonical_app(&program);
    }
    app_key(id)
}

/// The program of tray icon `number`, from the list behind Settings > Taskbar > Other system tray icons.
fn tray_program(number: &str) -> Option<String> {
    let key = HSTRING::from(format!(r"Control Panel\NotifyIconSettings\{number}"));
    let mut buf = [0u16; 1024];
    let mut bytes = size_of_val(&buf) as u32;
    let to = Some(buf.as_mut_ptr().cast());
    unsafe { RegGetValueW(HKEY_CURRENT_USER, &key, w!("ExecutablePath"), RRF_RT_REG_SZ, None, to, Some(&mut bytes)) }.ok().ok()?;
    let path = String::from_utf16_lossy(&buf[..(bytes as usize / 2).saturating_sub(1)]);
    let Some((folder, rest)) = known_folder(&path) else { return Some(path) };
    unsafe {
        let p = SHGetKnownFolderPath(&folder, KF_FLAG_DEFAULT, None).ok()?;
        let dir = p.to_string();
        CoTaskMemFree(Some(p.0 as _));
        Some(format!("{}{rest}", dir.ok()?))
    }
}

// ---- Hearing about changes

/// The states Windows' notification platform publishes (seen on Windows 11). One changes once per notification
/// posted, whether its banner is shown or not: one that replaces another leaves the count as it was.
const POSTED: u64 = 0x0D83_063E_A3BD_0035;
/// A count of the notification center's, which v1 saw change as one arrives or goes. Not how many it holds (it
/// said 0 with nine there: perhaps the unseen ones), so its number is not used.
const COUNT: u64 = 0x0D83_063E_A3BC_1035;
/// The shell's quiet-hours profile (WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED): 0 off, else on.
const QUIET: u64 = 0x0D83_063E_A3BF_1C75;

type Query = unsafe extern "system" fn(name: *const u64, kind: *const c_void, scope: *const c_void, stamp: *mut u32, buf: *mut c_void, size: *mut u32) -> i32;
type Hear = unsafe extern "system" fn(name: u64, stamp: u32, kind: *const c_void, ctx: *mut c_void, buf: *const c_void, len: u32) -> i32;
type Subscribe = unsafe extern "system" fn(sub: *mut *mut c_void, name: u64, stamp: u32, hear: Hear, ctx: *mut c_void, kind: *const c_void, group: u32, flags: u32) -> i32;

static CHANGED: OnceLock<fn()> = OnceLock::new();

/// Call `changed` when a notification arrives or goes, and when Do not disturb is switched: time to read
/// [`list`] and [`quiet`] again. False if this Windows doesn't tell (then read the list when it is opened), or
/// if it was called before.
///
/// One that was already seen may go without a word: read the list again after [`dismiss`] and [`clear`], and when
/// it is opened.
///
/// `changed` runs on one of Windows' threads, or on one of ours that ends right after: it must only post a
/// message. One notification calls it two or three times, the last 400 ms later, so an answer equal to the one
/// before is normal. Any thread may call this, and may end after.
// ponytail: the subscriptions stay for the life of the process; an `unwatch` when something needs one.
pub fn watch(changed: fn()) -> bool {
    if CHANGED.set(changed).is_err() {
        return false;
    }
    // Not `all`: one that fails must not leave the next ones out.
    [POSTED, COUNT, QUIET].into_iter().fold(true, |ok, name| subscribe(name) && ok)
}

fn subscribe(name: u64) -> bool {
    let Some(f) = ntdll(s!("RtlSubscribeWnfStateChangeNotification")) else { return false };
    let f: Subscribe = unsafe { std::mem::transmute(f) };
    // From the state it has now: what was published before is no news.
    let stamp = state(name).map_or(0, |s| s.1);
    let mut sub = std::ptr::null_mut();
    unsafe { f(&mut sub, name, stamp, hear, std::ptr::null_mut(), std::ptr::null(), 0, 0) >= 0 }
}

unsafe extern "system" fn hear(name: u64, _: u32, _: *const c_void, _: *mut c_void, _: *const c_void, _: u32) -> i32 {
    /// Posted since the thread below started; 0: there is none.
    static POSTS: AtomicU32 = AtomicU32::new(0);
    let Some(changed) = CHANGED.get() else { return 0 };
    changed();
    // v1 found that this can come before the listener has the notification. So it is told once more, on a
    // thread that lives for that long (and as long again if another came meanwhile).
    if name == POSTED && POSTS.fetch_add(1, AcqRel) == 0 {
        let later = move || loop {
            let seen = POSTS.load(Acquire);
            std::thread::sleep(Duration::from_millis(400));
            changed();
            if POSTS.compare_exchange(seen, 0, AcqRel, Acquire).is_ok() {
                return;
            }
        };
        if lumbak_core::aside::begin("", later).is_err() {
            POSTS.store(0, Release);
        }
    }
    0
}

/// Do not disturb is on (Focus and Windows' automatic rules too). False as well when this Windows can't say.
/// A system call: cheap, on any thread. [`watch`] tells when it changes.
pub fn quiet() -> bool {
    quieted().unwrap_or(false)
}

/// The same, and None when this Windows can't say.
pub fn quieted() -> Option<bool> {
    state(QUIET).map(|(profile, _)| profile != 0)
}

/// Do not disturb on or off, as Windows' own button has it: the profile that lets only the priority ones through, or
/// none. Not documented; v1 tried it on Windows 11. It blocks a moment (COM): call it on a worker thread. [`watch`]
/// tells when it is done, and nothing that it wasn't: read [`quieted`] again after.
pub fn set_quiet(on: bool) {
    set_quiet_while(on, || true);
}

const ALL_THROUGH: PCWSTR = w!("Microsoft.QuietHoursProfile.Unrestricted");

pub(crate) fn set_quiet_while(on: bool, live: impl FnOnce() -> bool) {
    type Put = unsafe extern "system" fn(this: *mut c_void, profile: PCWSTR) -> HRESULT;
    let profile = if on { w!("Microsoft.QuietHoursProfile.PriorityOnly") } else { ALL_THROUGH };
    let Some(quiet) = quiet_hours() else { return };
    // The profile the user has chosen: the fifth of its functions, after IUnknown's three and the one that reads it.
    unsafe {
        let functions = *quiet.as_raw().cast::<*const Put>();
        if live() { _ = (*functions.add(4))(quiet.as_raw(), profile); }
    }
}

/// Do not disturb is on and the user hasn't turned it on: it is one of Windows' automatic rules. False when this Windows can't
/// say. It blocks a moment (COM): call it on a worker thread.
pub fn ruled() -> bool {
    type Get = unsafe extern "system" fn(this: *mut c_void, profile: *mut PWSTR) -> HRESULT;
    if !quiet() {
        return false;
    }
    let Some(quiet) = quiet_hours() else { return false };
    let mut chosen = PWSTR::null();
    unsafe {
        let functions = *quiet.as_raw().cast::<*const Get>();
        if (*functions.add(3))(quiet.as_raw(), &mut chosen).is_err() || chosen.is_null() {
            return false;
        }
        let is = chosen.as_wide() == ALL_THROUGH.as_wide();
        CoTaskMemFree(Some(chosen.0 as _));
        is
    }
}

/// What Windows' own settings use for do not disturb.
fn quiet_hours() -> Option<IUnknown> {
    const SETTINGS: GUID = GUID::from_u128(0xf53321fa_34f8_4b7f_b9a3_361877cb94cf);
    const QUIET_HOURS: GUID = GUID::from_u128(0x6bff4732_81ec_4ffb_ae67_b6c1bc29631f);
    crate::status::com();
    unsafe {
        let found: IUnknown = CoCreateInstance(&SETTINGS, None, CLSCTX_INPROC_SERVER | CLSCTX_LOCAL_SERVER).ok()?;
        let mut this = std::ptr::null_mut();
        if found.query(&QUIET_HOURS, &mut this).is_err() || this.is_null() {
            return None;
        }
        Some(IUnknown::from_raw(this)) // (let go of when dropped)
    }
}

/// The number a state holds (0: nothing published yet) and its stamp.
fn state(name: u64) -> Option<(u32, u32)> {
    let f: Query = unsafe { std::mem::transmute(ntdll(s!("NtQueryWnfStateData"))?) };
    let (mut stamp, mut buf, mut size) = (0, [0u32; 4], 16);
    let r = unsafe { f(&name, std::ptr::null(), std::ptr::null(), &mut stamp, buf.as_mut_ptr().cast(), &mut size) };
    (r >= 0).then_some((if size >= 4 { buf[0] } else { 0 }, stamp))
}

/// Looked up at run time: these aren't documented, and a Windows without one must still start lumbak.
fn ntdll(name: PCSTR) -> Option<unsafe extern "system" fn() -> isize> {
    unsafe { GetProcAddress(GetModuleHandleW(w!("ntdll.dll")).ok()?, name) }
}

// ---- Acting on one

/// Take one out of Windows' notification center. Asks Windows' service: call it on a worker thread.
pub fn dismiss(id: u32) {
    if let Some(l) = listener() {
        _ = l.RemoveNotification(id);
    }
}

/// Take them all out. Blocks, one question to Windows' service each: call it on a worker thread.
pub fn clear() {
    let Some(l) = listener() else { return };
    // `ClearNotifications` answers that it did, but removes nothing for a program without a package (v1 tested
    // it on Windows 11): one by one.
    for n in held(&l).unwrap_or_default() {
        _ = n.Id().and_then(|id| l.RemoveNotification(id));
    }
}

/// Do what pressing that part of it does in Windows, and then it goes, as there. Its body with nothing of its own, or
/// that nobody takes, goes to its program; so does a button that nobody takes, and then it stays. An answer that nobody
/// takes does nothing else: `done` says so, on the thread that did it, once all of it is over (true: it has gone).
/// Returns at once: the program may have to start, and takes its time.
// ponytail: an app may ask that a toast stays after a button, to say in it how that went ("pendingUpdate"). Here it
// goes all the same, and what the app says comes as another.
pub fn press(note: &Note, part: Part, done: impl FnOnce(bool) + Send + 'static) {
    let note = note.clone();
    lumbak_core::aside::spawn(move || {
        let typed = if let Part::Reply(typed) = &part { Some(&typed[..]) } else { None };
        let taken = note.go(&part).is_some_and(|go| toast::press(note.id_of_app(), &note.extra, go, typed));
        if !taken && typed.is_none() {
            open(&note);
        }
        let goes = taken || part == Part::Body;
        if goes {
            dismiss(note.id);
        }
        done(goes);
    });
}

/// Go to the program that sent it: its window last used, or else start it. Returns at once: the work is done on a
/// thread that ends.
fn open(note: &Note) {
    let app = note.app.clone();
    if app.is_empty() {
        return;
    }
    lumbak_core::aside::spawn(move || unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let windows = wins::list_windows(&mut HashMap::new()).windows;
        let named = windows.iter().find(|w| wins::same_key(&w.app, &app));
        // A window may name its program another way: by its file, while the notification has the program's id.
        let found = named.or_else(|| {
            let program = wins::program_of(&app)?;
            windows.iter().find(|w| wins::program_of(&w.app).is_some_and(|p| wins::same_program(&p, &program)))
        });
        if let Some(w) = found {
            wins::activate(w.hwnd);
        } else if SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(&app), None).is_ok() {
            // Only what is there: the shell would show an error for a sender that is no app.
            wins::launch(&app);
        }
        if com {
            CoUninitialize();
        }
    });
}

// ---- pure: nothing below needs Windows

const APPS: &str = r"shell:AppsFolder\";

/// `shell:AppsFolder\<AUMID>`, as `wins` names an app that has one.
fn app_key(id: &str) -> String {
    if id.is_empty() { String::new() } else { format!("{APPS}{id}") }
}

/// The tray icon's number in the id Windows makes for its balloons.
fn balloon(id: &str) -> Option<&str> {
    id.strip_prefix("NotifyIconGeneratedAumid_").filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// `{6D809377-...}\App\app.exe` -> the known folder and `\App\app.exe`. None: a plain path.
fn known_folder(path: &str) -> Option<(GUID, &str)> {
    let (id, rest) = path.strip_prefix('{')?.split_once('}')?;
    Some((GUID::try_from(id).ok()?, rest))
}

/// The first line that says something, and the others joined. A text may have line breaks of its own.
fn title_and_text(texts: &[String]) -> (String, String) {
    let mut lines = texts.iter().flat_map(|t| t.lines()).map(str::trim).filter(|l| !l.is_empty());
    let title = lines.next().unwrap_or_default().to_string();
    (title, lines.collect::<Vec<_>>().join(" · "))
}

/// Windows' time (100 ns since 1601) as the standard library's.
fn time(ticks: i64) -> SystemTime {
    const TO_1970: i64 = 116_444_736_000_000_000;
    let since = (ticks - TO_1970).max(0) as u64;
    SystemTime::UNIX_EPOCH + Duration::new(since / 10_000_000, (since % 10_000_000) as u32 * 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines() {
        let split = |t: &[&str]| title_and_text(&t.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(split(&["Ann", "hi", "via Web"]), pair("Ann", "hi · via Web"));
        assert_eq!(split(&["", " Ann ", "one\r\n\r\ntwo"]), pair("Ann", "one · two"));
        assert_eq!(split(&["Ann"]), pair("Ann", ""));
        assert_eq!(split(&[]), pair("", ""));
    }

    #[test]
    fn senders() {
        assert_eq!(sender("Acme.Chat_abc123xyz!App"), r"shell:AppsFolder\Acme.Chat_abc123xyz!App");
        assert_eq!(sender(""), "");
        assert_eq!(balloon("NotifyIconGeneratedAumid_123"), Some("123"));
        // Goes into a registry path: digits only.
        assert_eq!(balloon(r"NotifyIconGeneratedAumid_1\..\2"), None);
        assert_eq!(balloon("NotifyIconGeneratedAumid_"), None);
        assert_eq!(balloon("MSEdge"), None);
        // A tray icon Windows no longer lists.
        assert_eq!(sender("NotifyIconGeneratedAumid_0"), r"shell:AppsFolder\NotifyIconGeneratedAumid_0");
    }

    #[test]
    fn tray_paths() {
        let files = GUID::from_u128(0x6d809377_6af0_444b_8957_a3773f02200e);
        assert_eq!(known_folder(r"{6D809377-6AF0-444B-8957-A3773F02200E}\Acme\a.exe"), Some((files, r"\Acme\a.exe")));
        assert_eq!(known_folder(r"C:\Acme\a.exe"), None);
        assert_eq!(known_folder(r"{nope}\a.exe"), None);
    }

    #[test]
    fn times() {
        assert_eq!(time(116_444_736_000_000_000), SystemTime::UNIX_EPOCH);
        assert_eq!(time(116_444_736_015_000_000), SystemTime::UNIX_EPOCH + Duration::from_millis(1500));
        assert_eq!(time(0), SystemTime::UNIX_EPOCH); // Windows gave none
    }

    #[test]
    fn one_posted_is_told_twice() {
        static TOLD: AtomicU32 = AtomicU32::new(0);
        _ = CHANGED.set(|| _ = TOLD.fetch_add(1, AcqRel));
        let post = |name| unsafe { hear(name, 0, std::ptr::null(), std::ptr::null_mut(), std::ptr::null(), 0) };
        post(COUNT);
        assert_eq!(TOLD.load(Acquire), 1);
        post(POSTED);
        assert_eq!(TOLD.load(Acquire), 2); // at once
        std::thread::sleep(Duration::from_millis(200));
        post(POSTED); // while the first one's thread waits: it waits again
        std::thread::sleep(Duration::from_millis(900));
        assert_eq!(TOLD.load(Acquire), 5);
    }
}
