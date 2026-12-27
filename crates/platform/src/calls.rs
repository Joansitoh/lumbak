//! What programs say on their buttons of the taskbar (`ITaskbarList3`): how far something has got, and a badge. (The buttons
//! they put under their windows' previews come this way too: `buttons.rs`.)
//!
//! **How it reaches us.** Windows' code for it runs inside the program, and sends each thing as a message to the window that
//! the property `TaskbandHWND` of the first `Shell_TrayWnd` names. That is our tray's window (`tray.rs`), so it names one of
//! ours: we keep what the bar draws, and every message goes on to Explorer's own, whose taskbar is right when it comes back.
//! Nothing of ours is inside another program. The window lives on the tray's thread, which only answers: the program waits.
//!
//! **Who asked before us.** A program looks for that window once, and again only when the one it knew is gone. So Explorer's
//! tray names ours too (`claim`), and every window is told once that the taskbar's buttons are new (`nudge`), as Explorer
//! does when it starts again. Leaving, by any way, Explorer's names its own again (`give_back`, from `taskbar::restore`,
//! which the guard and `--restore` also call). What is left if nobody could is the name of a window that is no more, and with
//! that a program looks again.
//!
//! **What never comes to us.** Store apps give their number to Windows (WhatsApp, pinned ones that don't run), and some
//! program may still talk to Explorer. Explorer's hidden taskbar shows those, and says them of each button to whoever reads
//! the screen to somebody: a thread asks it for that (`listen`). It sleeps until Windows says that one changed, or somebody
//! wants a look (`look`); and as nobody promises that Windows says it, it looks by itself now and then.
//!
//! **Who says nothing.** Some never say it to anybody, or not always (Discord), and their notifications are there: those that came
//! since the app was last in front are its number (`waits`), until it says one of its own. And Discord says in the tray whether
//! anything waits, but for during a call.
//!
//! **Private.** Who has how many messages is kept here in memory and goes nowhere but to the bar: not to stderr, not to a file.

use crate::buttons;
use crate::icons::Icon;
use crate::taskbar::{explorer_tray, taskbars};
use crate::tray::picture;
use crate::wins;
use lumbak_core::calls::{self, Calls, Change, Picture, Told, Waits};
use lumbak_core::talk::mutes_itself;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomation2, IUIAutomationCacheRequest, IUIAutomationCondition, IUIAutomationElement, IUIAutomationElementArray,
    IUIAutomationPropertyChangedEventHandler, IUIAutomationPropertyChangedEventHandler_Impl, TreeScope, TreeScope_Children, TreeScope_Descendants,
    TreeScope_Subtree, UIA_AutomationIdPropertyId, UIA_ClassNamePropertyId, UIA_HelpTextPropertyId, UIA_PROPERTY_ID,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx, CreateWindowExW, DefWindowProcW, DestroyWindow, EnumChildWindows, EnumWindows, FindWindowExW, GetForegroundWindow, GetPropW,
    GetWindowThreadProcessId, IsWindow, MSGFLT_ALLOW, RegisterClassExW, RegisterWindowMessageW, SMTO_ABORTIFHUNG, SendMessageTimeoutW,
    SendNotifyMessageW, SetPropW, WM_APP, WM_CLOSE, WM_USER, WNDCLASSEXW, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::{BOOL, BSTR, GUID, Interface, PCWSTR, Ref, Result, implement, w};

/// What `CTaskbarList` sends, undocumented; the window it is about is in wParam.
const VALUE: u32 = WM_USER + 64;
const STATE: u32 = WM_USER + 65;
const OVERLAY: u32 = WM_USER + 79;
const NAME: PCWSTR = w!("TaskbandHWND");

/// The most windows something is kept of, and the longest side of a badge's picture (16 px at 300 %).
const MANY: usize = 256;
const SIDE: u32 = 48;

/* ---------------- what is kept ---------------- */

#[derive(Default)]
struct Kept {
    /// What reached us, by window.
    told: BTreeMap<isize, Told>,
    said: Said,
    /// Windows that ask for the user in a trial.
    asks: Vec<isize>,
    waits: Waits,
    /// What Explorer calls the app of each window; known while some app has something.
    ids: HashMap<isize, String>,
    /// The apps that have said something by themselves: their word is enough.
    speak: BTreeSet<String>,
    /// What Discord says in the tray.
    unread: Option<bool>,
}

/// The badges Explorer's taskbar shows, as the number of each ("": it has none), by the app's id in small letters and by window.
#[derive(Default, PartialEq)]
struct Said {
    apps: BTreeMap<String, String>,
    windows: BTreeMap<isize, String>,
}

static KEPT: LazyLock<Mutex<Kept>> = LazyLock::new(Default::default);
static CHANGED: Mutex<Option<fn()>> = Mutex::new(None);
/// Somebody was told, and hasn't looked yet: a program that copies files says so many times a second.
static TOLD: AtomicBool = AtomicBool::new(false);

pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn tell() {
    let f = *lock(&CHANGED);
    if let Some(f) = f
        && !TOLD.swap(true, Relaxed)
    {
        f();
    }
}

/// `changed` is called when some button says something else, on a thread that somebody waits for: it posts a message and
/// does nothing else. It isn't called again until [`heard`].
pub fn on_change(changed: fn()) {
    *lock(&CHANGED) = Some(changed);
}

/// What was told is about to be read.
pub fn heard() {
    TOLD.store(false, Relaxed);
}

/// What app `app` (a key of `wins`) says on its button, with these windows. One without any may have a badge too.
pub fn of(app: &str, windows: &[isize]) -> Calls {
    let mut kept = lock(&KEPT);
    let all = said(&kept, app, windows);
    let key = app.to_lowercase();
    if all.badge.is_some() {
        kept.speak.insert(key);
        return all;
    }
    if kept.speak.contains(&key) {
        return all;
    }
    let names: Vec<&str> = std::iter::once(id_in(&key)).chain(windows.iter().filter_map(|w| Some(&kept.ids.get(w)?[..]))).collect();
    let unread = kept.unread.filter(|_| mutes_itself(app));
    Calls { badge: calls::guessed(kept.waits.number(&names), unread), ..all }
}

/// The app's own id in its key, both in small letters. (Of a program that has none, its path.)
fn id_in(key: &str) -> &str {
    key.strip_prefix(r"shell:appsfolder\").unwrap_or(key)
}

/// What it says itself, or Explorer of it.
fn said(kept: &Kept, app: &str, windows: &[isize]) -> Calls {
    let known = || kept.said.apps.get(app.to_lowercase().strip_prefix(r"shell:appsfolder\")?).map(String::as_str);
    if windows.is_empty() {
        return Calls { badge: calls::badge(None, known(), false), progress: None };
    }
    let asking = wins::asking();
    calls::app(windows.iter().map(|w| {
        let told = kept.told.get(w);
        let said = kept.said.windows.get(w).map(String::as_str).or_else(known);
        Calls { badge: calls::badge(told.and_then(|t| t.overlay.as_ref()), said, asking.contains(w)), progress: told.and_then(|t| t.progress) }
    }))
}

/// These are the notifications there are: the number of each and the key of its app.
pub fn notes<'a>(all: impl Iterator<Item = (u32, &'a str)>) {
    let all: Vec<(u32, String)> = all.map(|(n, app)| (n, id_in(&app.to_lowercase()).to_string())).collect();
    lock(&KEPT).waits.told(all.iter().map(|(n, app)| (*n, &app[..])));
    look();
}

/// Something in the tray is another. Whether that changes what a button says.
pub fn tray() -> bool {
    let now = crate::tray::unread();
    std::mem::replace(&mut lock(&KEPT).unread, now) != now
}

/// The windows that ask for the user (`wins::asking`), and a trial's.
pub fn asking() -> Vec<isize> {
    let mut all = wins::asking();
    all.extend(&lock(&KEPT).asks);
    all
}

/// For a trial: a made-up window says that; and those ask for the user. Nobody else hears of it.
pub fn pretend(window: isize, change: Change) {
    hear(window, change);
    tell();
}

/// The same of what Explorer would say of its badge; "": it has none.
pub fn pretend_number(window: isize, number: &str) {
    let said = &mut lock(&KEPT).said.windows;
    if number.is_empty() { said.remove(&window) } else { said.insert(window, number.into()) };
    tell();
}

pub fn pretend_asks(windows: Vec<isize>) {
    lock(&KEPT).asks = windows;
    tell();
}

/// Whether something is different.
fn hear(window: isize, change: Change) -> bool {
    let told = &mut lock(&KEPT).told;
    if !told.contains_key(&window) && told.len() >= MANY {
        told.retain(|w, _| there(*w));
        if told.len() >= MANY {
            return false;
        }
    }
    let one = told.entry(window).or_default();
    let was = one.clone();
    one.hear(change);
    let (other, empty) = (*one != was, one.is_empty());
    if empty {
        told.remove(&window);
    }
    other
}

pub(crate) fn there(window: isize) -> bool {
    unsafe { IsWindow(Some(HWND(window as _))) }.as_bool()
}

/* ---------------- the window ---------------- */

/// Ours (0: none).
static BAND: AtomicIsize = AtomicIsize::new(0);

/// Take what programs send to the buttons of `tray`, our tray's window; on its thread, which answers for this one too.
pub(crate) fn begin(tray: HWND) {
    unsafe {
        let inst = GetModuleHandleW(None).unwrap_or_default().into();
        let class = WNDCLASSEXW { cbSize: size_of::<WNDCLASSEXW>() as u32, lpfnWndProc: Some(wndproc), hInstance: inst, lpszClassName: w!("lumbak2.buttons"), ..Default::default() };
        RegisterClassExW(&class);
        let Ok(h) = CreateWindowExW(WS_EX_TOOLWINDOW, w!("lumbak2.buttons"), w!(""), WS_POPUP, 0, 0, 0, 0, None, None, Some(inst), None) else { return };
        // (For when lumbak runs as administrator, as in the tray: all that programs send there, not only what we keep.)
        for m in WM_USER..WM_USER + 128 {
            _ = ChangeWindowMessageFilterEx(h, m, MSGFLT_ALLOW, None);
        }
        BAND.store(h.0 as isize, Relaxed);
        _ = SetPropW(tray, NAME, Some(HANDLE(h.0)));
    }
    claim();
    let (tx, rx) = channel();
    let own = tx.clone();
    if std::thread::Builder::new().name("badges".into()).spawn(move || listen(own, &rx)).is_ok() {
        *lock(&READER) = Some(tx);
    }
}

/// No more of it: our tray's window is going. On its thread.
pub(crate) fn end() {
    let h = BAND.swap(0, Relaxed);
    if h != 0 {
        _ = unsafe { DestroyWindow(HWND(h as _)) };
    }
    if let Some(reader) = lock(&READER).take() {
        _ = reader.send(Word::End);
    }
}

/// Explorer's tray names our window too. For when it may be a new one.
pub(crate) fn claim() {
    let ours = HANDLE(BAND.load(Relaxed) as _);
    if let (Some(tray), false) = (explorer_tray(), ours.is_invalid())
        && unsafe { GetPropW(tray, NAME) } != ours
    {
        _ = unsafe { SetPropW(tray, NAME, Some(ours)) };
    }
}

/// Explorer's tray names its own window again, if it names another's or one that is no more; and programs are told to look.
/// From any process, any number of times.
pub(crate) fn give_back() {
    let Some((tray, band)) = explorer_band() else { return };
    let pid = |h: HWND| {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
        pid
    };
    let named = unsafe { GetPropW(tray, NAME) };
    if !named.is_invalid() && pid(HWND(named.0)) != pid(tray) {
        _ = unsafe { SetPropW(tray, NAME, Some(HANDLE(band.0))) };
        nudge();
    }
}

/// Explorer's tray, and the window in it that this is all for. It is found by its place: the property may name ours.
fn explorer_band() -> Option<(HWND, HWND)> {
    let tray = explorer_tray()?;
    let rebar = unsafe { FindWindowExW(Some(tray), None, w!("ReBarWindow32"), None) }.ok()?;
    Some((tray, unsafe { FindWindowExW(Some(rebar), None, w!("MSTaskSwWClass"), None) }.ok()?))
}

/// Tell every program's windows that the taskbar has new buttons: they look for the taskbar again, and say what they had
/// said. It waits for nobody.
pub(crate) fn nudge() {
    unsafe extern "system" fn each(h: HWND, message: LPARAM) -> BOOL {
        if wins::is_app_window(h) {
            _ = unsafe { SendNotifyMessageW(h, message.0 as u32, WPARAM(0), LPARAM(0)) };
        }
        true.into()
    }
    unsafe {
        let message = RegisterWindowMessageW(w!("TaskbarButtonCreated"));
        _ = EnumWindows(Some(each), LPARAM(message as isize));
    }
}

/// Everything here comes from other programs: any window's number, any value, a picture that may be none.
unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_CLOSE {
        return LRESULT(0); // (from a program that closes all it finds)
    }
    if !(WM_USER..WM_APP).contains(&msg) {
        return unsafe { DefWindowProcW(h, msg, wp, lp) };
    }
    let change = match msg {
        VALUE => Some(Change::Value(lp.0)),
        STATE => Some(Change::State(lp.0)),
        // Read now: it is the program's, and sure to be there only while it waits.
        OVERLAY => Some(Change::Overlay((lp.0 != 0).then(|| picture::read(lp.0).map(small)))),
        _ => None,
    };
    let buttons = buttons::hear(msg, wp.0 as isize, lp.0);
    // Explorer first: what it says of the button in words is asked for next.
    let answer = forward(msg, wp, lp);
    if buttons {
        tell();
    }
    if let Some(change) = change.filter(|_| there(wp.0 as isize)) {
        let other = hear(wp.0 as isize, change);
        if msg == OVERLAY {
            // (Its number comes with it: shown at once, the picture would be there for a moment and then the number.)
            wake(Word::News);
        } else if other {
            tell();
        }
    }
    LRESULT(answer)
}

pub(crate) fn small(icon: Icon) -> Arc<Picture> {
    let icon = if icon.w.max(icon.h) > SIDE { picture::shrink(&icon, SIDE) } else { icon };
    Arc::new(Picture { w: icon.w, h: icon.h, bgra: icon.bgra })
}

/// Pass it on to Explorer's (another one each time Explorer starts): its answer, or 0.
fn forward(msg: u32, wp: WPARAM, lp: LPARAM) -> isize {
    let Some((_, band)) = explorer_band() else { return 0 };
    let mut answer = 0usize;
    unsafe { SendMessageTimeoutW(band, msg, wp, lp, SMTO_ABORTIFHUNG, 2000, Some(&mut answer)) };
    answer as isize
}

/* ---------------- what Explorer's taskbar says ---------------- */

/// What the thread that asks Explorer is told.
#[derive(Clone, Copy, PartialEq)]
enum Word {
    /// Something may be different.
    Look,
    /// Something is, and nobody was told yet: it waits for the number.
    News,
    End,
}

static READER: Mutex<Option<Sender<Word>>> = Mutex::new(None);

/// With nobody saying anything, it looks this often.
const NOW_AND_THEN: Duration = Duration::from_secs(30);
/// Explorer's buttons change a moment after it is told. And they are asked once a second at most.
const SETTLE: Duration = Duration::from_millis(150);
const APART: Duration = Duration::from_secs(1);
/// So many times the buttons are asked where they were found, before all of the taskbar is gone through again.
const TRUST: u32 = 20;

fn wake(word: Word) {
    let sent = lock(&READER).as_ref().is_some_and(|r| r.send(word).is_ok());
    if !sent && word == Word::News {
        tell();
    }
}

/// Something happened after which badges tend to be others (a notification came, another window is in front): look at what
/// Explorer says of them. It returns at once; nothing happens when we don't have the taskbar.
pub fn look() {
    wake(Word::Look);
}

fn listen(own: Sender<Word>, words: &Receiver<Word>) {
    _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let Ok(mut eyes) = Eyes::new(own) else {
        lock(&READER).take();
        return tell(); // (what waited for its number)
    };
    // (Not at once: the taskbar has just been hidden, and programs are saying again what they had said.)
    let (mut wait, mut last) = (APART, Instant::now());
    loop {
        let mut all = match words.recv_timeout(wait) {
            Ok(first) => {
                std::thread::sleep(SETTLE.max(APART.saturating_sub(last.elapsed())));
                vec![first]
            }
            Err(RecvTimeoutError::Timeout) => Vec::new(),
            Err(RecvTimeoutError::Disconnected) => vec![Word::End],
        };
        all.extend(words.try_iter());
        if all.contains(&Word::End) {
            break;
        }
        let said = eyes.read();
        let other = {
            let mut kept = lock(&KEPT);
            kept.told.retain(|w, _| there(*w));
            buttons::tidy();
            let was = (kept.waits.is_empty(), kept.ids.len());
            kept.ids.clone_from(&eyes.ids);
            let front = unsafe { GetForegroundWindow() };
            let app = wins::app_key(front).unwrap_or_default().to_lowercase();
            let names = [id_in(&app), eyes.ids.get(&(front.0 as isize)).map_or("", |id| id)];
            kept.waits.read(&names);
            let other = kept.said != said || !was.0 || was != (kept.waits.is_empty(), kept.ids.len());
            kept.said = said;
            other
        };
        if other || all.contains(&Word::News) {
            tell();
        }
        (wait, last) = (NOW_AND_THEN, Instant::now());
    }
    _ = unsafe { eyes.uia.RemoveAllEventHandlers() };
}

/// Windows says that the words of a button are others. Inside its own call: it only leaves word.
#[implement(IUIAutomationPropertyChangedEventHandler)]
struct Heard(Sender<Word>);

impl IUIAutomationPropertyChangedEventHandler_Impl for Heard_Impl {
    fn HandlePropertyChangedEvent(&self, _: Ref<IUIAutomationElement>, _: UIA_PROPERTY_ID, now: &VARIANT) -> Result<()> {
        // (How far something is, many times a second, reaches us by itself.)
        if !BSTR::try_from(now).is_ok_and(|s| calls::is_progress(&s.to_string())) {
            _ = self.0.send(Word::Look);
        }
        Ok(())
    }
}

/// Who asks Explorer.
struct Eyes {
    uia: IUIAutomation,
    buttons: IUIAutomationCondition,
    wanted: IUIAutomationCacheRequest,
    resolver: resolver::IApplicationResolver,
    heard: IUIAutomationPropertyChangedEventHandler,
    bars: Vec<Seen>,
    /// The id of each window, as Explorer has it.
    ids: HashMap<isize, String>,
}

/// One taskbar: where its buttons are, and how many times they were asked there.
struct Seen {
    island: HWND,
    list: Option<(IUIAutomationElement, u32)>,
}

impl Eyes {
    fn new(own: Sender<Word>) -> Result<Self> {
        unsafe {
            let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            // An Explorer that hangs doesn't hang this thread for good.
            if let Ok(two) = uia.cast::<IUIAutomation2>() {
                _ = two.SetConnectionTimeout(2000);
                _ = two.SetTransactionTimeout(2000);
            }
            let buttons = uia.CreatePropertyCondition(UIA_ClassNamePropertyId, &VARIANT::from("Taskbar.TaskListButtonAutomationPeer"))?;
            let wanted = uia.CreateCacheRequest()?;
            wanted.AddProperty(UIA_AutomationIdPropertyId)?;
            wanted.AddProperty(UIA_HelpTextPropertyId)?;
            let resolver = CoCreateInstance(&resolver::CLASS, None, CLSCTX_INPROC_SERVER)?;
            Ok(Eyes { uia, buttons, wanted, resolver, heard: Heard(own).into(), bars: Vec::new(), ids: HashMap::new() })
        }
    }

    /// The badges there are now. (On Windows 10, whose taskbar is another, none.)
    fn read(&mut self) -> Said {
        let mut said = Said::default();
        self.bars.retain(|b| there(b.island.0 as isize));
        for island in taskbars().into_iter().filter_map(island) {
            let Ok(buttons) = self.buttons_in(island) else { continue };
            for button in (0..unsafe { buttons.Length() }.unwrap_or(0)).filter_map(|n| unsafe { buttons.GetElement(n) }.ok()) {
                let words = unsafe { button.CachedHelpText() }.unwrap_or_default().to_string();
                let id = unsafe { button.CachedAutomationId() }.unwrap_or_default().to_string();
                if let (false, Some(app)) = (words.is_empty() || calls::is_progress(&words), id.strip_prefix("Appid: ")) {
                    said.apps.insert(app.to_lowercase(), calls::number(&words));
                }
            }
        }
        // (Most of the time there is none, and no window to look for.)
        if !said.apps.is_empty() || !lock(&KEPT).waits.is_empty() {
            let listed = wins::listed();
            self.ids.retain(|w, _| listed.contains(w));
            for w in listed {
                let id = self.ids.entry(w).or_insert_with(|| resolver::id(&self.resolver, HWND(w as _)));
                if let Some(number) = said.apps.get(id) {
                    said.windows.insert(w, number.clone());
                }
            }
        }
        said
    }

    /// The app buttons of the taskbar in `island`.
    fn buttons_in(&mut self, island: HWND) -> Result<IUIAutomationElementArray> {
        let ask = |of: &IUIAutomationElement, how: TreeScope| unsafe { of.FindAllBuildCache(how, &self.buttons, &self.wanted) };
        let known = self.bars.iter().position(|b| b.island == island);
        if let Some((list, asked)) = known.and_then(|n| self.bars[n].list.as_mut()).filter(|l| l.1 < TRUST) {
            *asked += 1;
            // (Asked there it takes a fourth of what going through the whole taskbar does.)
            if let Ok(all) = ask(list, TreeScope_Children)
                && unsafe { all.Length() }.is_ok_and(|n| n > 0)
            {
                return Ok(all);
            }
        }
        unsafe {
            let whole = self.uia.ElementFromHandle(island)?;
            let n = known.unwrap_or_else(|| {
                // A new one: from now on Windows says when the words of its buttons change.
                _ = self.uia.AddPropertyChangedEventHandlerNativeArray(&whole, TreeScope_Subtree, None, &self.heard, &[UIA_HelpTextPropertyId]);
                self.bars.push(Seen { island, list: None });
                self.bars.len() - 1
            });
            let all = ask(&whole, TreeScope_Descendants)?;
            // (Only if one thing holds them all.)
            let list = all.GetElement(0).and_then(|b| self.uia.RawViewWalker()?.GetParentElement(&b)).ok();
            let holds = |list: &IUIAutomationElement| list.FindAll(TreeScope_Children, &self.buttons).and_then(|c| c.Length()).ok() == all.Length().ok();
            self.bars[n].list = list.filter(holds).map(|list| (list, 0));
            Ok(all)
        }
    }
}

/// What holds the buttons in a taskbar of Windows 11. It answers while the taskbar is hidden, which then says it has nothing.
fn island(tray: HWND) -> Option<HWND> {
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> BOOL {
        let is = wins::class(h) == "Windows.UI.Composition.DesktopWindowContentBridge";
        if is {
            unsafe { *(out.0 as *mut Option<HWND>) = Some(h) };
        }
        (!is).into()
    }
    let mut found = None;
    unsafe { _ = EnumChildWindows(Some(tray), Some(each), LPARAM(&raw mut found as isize)) };
    found
}

/// Which app a window is, for Explorer: the id its button has. (Undocumented, since Windows 8.)
#[allow(non_snake_case)]
mod resolver {
    use super::*;
    use std::ffi::c_void;
    use windows::core::{HRESULT, IUnknown, IUnknown_Vtbl, PWSTR, interface};

    pub const CLASS: GUID = GUID::from_u128(0x660b90c8_73a9_4b58_8cae_355b7f55341b);

    #[interface("DE25675A-72DE-44b4-9373-05170450C140")]
    pub unsafe trait IApplicationResolver: IUnknown {
        fn GetAppIDForShortcut(&self, item: *mut c_void, id: *mut PWSTR) -> HRESULT;
        fn GetAppIDForShortcutObject(&self, link: *mut c_void, item: *mut c_void, id: *mut PWSTR) -> HRESULT;
        fn GetAppIDForWindow(&self, hwnd: HWND, id: *mut PWSTR, pinning_prevented: *mut BOOL, explicit: *mut BOOL, embedded: *mut BOOL) -> HRESULT;
    }

    /// In small letters; "" if it isn't known.
    pub fn id(resolver: &IApplicationResolver, h: HWND) -> String {
        unsafe {
            let (mut id, mut prevented, mut explicit, mut embedded) = (PWSTR::null(), BOOL(0), BOOL(0), BOOL(0));
            if resolver.GetAppIDForWindow(h, &mut id, &mut prevented, &mut explicit, &mut embedded).is_err() || id.is_null() {
                return String::new();
            }
            let said = id.to_string().unwrap_or_default().to_lowercase();
            CoTaskMemFree(Some(id.0 as _));
            said
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_core::calls::{Kind, Progress};

    /// (Windows with numbers no window has. Nothing here asks Explorer for anything.)
    #[test]
    fn what_a_window_said_is_its_apps() {
        let (one, two) = (-71, -72);
        assert!(hear(one, Change::Value(calls::WHOLE / 4)) && hear(two, Change::Overlay(Some(None))));
        assert!(!hear(one, Change::Value(calls::WHOLE / 4 - 1)), "too little to be news");
        let all = of(r"C:\Made up\a.exe", &[-70, one, two]);
        assert!(all.progress == Some(Progress { kind: Kind::Normal, done: 24 }) && all.badge.is_some());
        assert!(of(r"C:\Made up\a.exe", &[-70]) == Calls::default());
        assert!(hear(one, Change::State(0)) && hear(two, Change::Overlay(None)));
        assert!(of(r"C:\Made up\a.exe", &[one, two]) == Calls::default());
    }

    #[test]
    fn a_pin_that_does_not_run_has_what_explorer_says() {
        lock(&KEPT).said.apps.insert("madeup.app_1!app".into(), "7".into());
        let badge = |app: &str| of(app, &[]).badge.map(|b| b.number);
        assert_eq!(badge(r"shell:AppsFolder\MadeUp.App_1!App").as_deref(), Some("7"));
        assert_eq!(badge(r"C:\Made up\b.exe"), None);
        lock(&KEPT).said.apps.clear();
    }

    #[test]
    fn a_big_picture_is_kept_small() {
        let kept = small(Icon { w: 256, h: 128, bgra: vec![255; 256 * 128 * 4] });
        assert!(kept.w == SIDE && kept.h == SIDE / 2 && kept.bgra.len() as u32 == kept.w * kept.h * 4);
    }
}
