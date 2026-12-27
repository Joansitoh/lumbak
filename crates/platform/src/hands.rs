//! What Lumbi sees of the window in front, and what it does in it. All of it goes on a thread of its own that is there only
//! while a task needs it; the ticket is looked at right before each single thing that is done, and nothing is ever left held
//! down. **The windows it won't touch**: ours, Windows' own (its shell, its security, what asks for a password), those of
//! administrators, and for typing those where what is typed runs. A picture is only in memory, and goes with who asked.
use crate::{awake, lumbi as pc, wins};
use lumbak_core::lumbi::judge::{self, Kind, Place, Verdict};
use lumbak_core::lumbi::wire::{Outcome, base64};
use lumbak_core::lumbi::{Key, Ticket, Tool};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, STREAM_SEEK_SET};
use windows::Win32::System::Threading::{GetCurrentThreadId, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Interface, Owned, Result, w};

/// The most controls that are told, and of a name.
const MANY: usize = 150;
const NAME: usize = 80;
/// The longer side of a picture.
const SIDE: u32 = 1280;
/// What is waited after a step, for the window to show what came of it.
const SETTLE: Duration = Duration::from_millis(350);

/// What a step is about, for the person to be asked.
#[derive(Clone, PartialEq)]
pub struct About { pub kind: Kind, pub name: String, pub app: String, /** What is written in the box Enter is for. */ pub holds: String }

pub enum Weighed { Go(About), Ask(About), Never(&'static str) }

const GONE: &str = "The window isn't as it was. Look at it again.";
const NOT_THIS: &str = "That window isn't to be touched.";

/// What somebody who looks at the screen is shown of a step, by whoever [guides](guide) them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shown { /** It is about to be done there, on the desktop. */ To((i32, i32)), Click, Types }

static GUIDE: OnceLock<fn(Shown) -> Duration> = OnceLock::new();

/// `with` is told of each step that uses the mouse or the keyboard, on the thread that does it, and says how long to wait before
/// it is done. Only to show it: nothing depends on it.
pub fn guide(with: fn(Shown) -> Duration) { _ = GUIDE.set(with); }

fn show(what: Shown) -> Duration { GUIDE.get().map_or(Duration::ZERO, |with| with(what)) }

type Job = Box<dyn FnOnce(&mut Eyes) + Send>;

/// Let go of it, and its thread ends with what it is on.
pub struct Hands(Sender<Job>);

impl Hands {
    pub fn new() -> Option<Self> {
        let (send, jobs) = channel::<Job>();
        std::thread::Builder::new().spawn(move || {
            unsafe { _ = CoInitializeEx(None, COINIT_MULTITHREADED) };
            let Ok(mut eyes) = Eyes::new() else { return };
            for job in jobs { job(&mut eyes); }
        }).ok()?;
        Some(Self(send))
    }

    /// Whether that step can be done, and if it is to be asked about. Nothing is pressed yet.
    pub fn weigh(&self, tool: Tool, ticket: Ticket, tell: impl FnOnce(Weighed) + Send + 'static) {
        _ = self.0.send(Box::new(move |eyes| {
            let came = if ticket.live() && awake::now() { eyes.weigh(&tool, &|| ticket.live()) } else { Err(GONE) };
            let (weighed, kept) = match came {
                Err(why) => (Weighed::Never(why), None),
                Ok((Verdict::Never, _)) => (Weighed::Never("Lumbi doesn't do that there."), None),
                Ok((Verdict::Ask, seen)) => (Weighed::Ask(seen.about.clone()), Some((tool, seen, Verdict::Ask))),
                Ok((Verdict::Go, seen)) => (Weighed::Go(seen.about.clone()), Some((tool, seen, Verdict::Go))),
            };
            eyes.weighed = kept;
            tell(weighed);
        }));
    }

    /// The step that was weighed, done if it is still the same one.
    pub fn go(&self, tool: Tool, ticket: Ticket, tell: impl FnOnce(Outcome) + Send + 'static) {
        _ = self.0.send(Box::new(move |eyes| {
            let out = eyes.go(&tool, &|| awake::now() && ticket.allows(&tool)).unwrap_or_else(Outcome::from);
            tell(out);
        }));
    }

    /// What was seen isn't worth any more: the person was on the PC.
    pub fn forget(&self) {
        _ = self.0.send(Box::new(|eyes| { eyes.list.clear(); eyes.typed.clear(); (eyes.picture, eyes.weighed) = (None, None); }));
    }
}

#[derive(Clone, PartialEq)]
struct Target { handle: isize, pid: u32, app: String, place: Place, rect: (i32, i32, i32, i32) }

/// One control, as it was when it was looked at.
#[derive(Clone, PartialEq)]
struct Seen { about: About, password: bool, at: (i32, i32, i32, i32), target: Target }

struct Eyes {
    uia: IUIAutomation,
    wanted: IUIAutomationCacheRequest,
    which: IUIAutomationCondition,
    /// The last list, and whose it is.
    list: Vec<IUIAutomationElement>,
    listed: Option<Target>,
    picture: Option<Target>,
    weighed: Option<(Tool, Seen, Verdict)>,
    /// What was typed last, for as long as nothing else was done: some boxes don't say what they hold.
    typed: String,
}

const KINDS: [(UIA_CONTROLTYPE_ID, Kind); 17] = [
    (UIA_ButtonControlTypeId, Kind::Button), (UIA_SplitButtonControlTypeId, Kind::Button), (UIA_CheckBoxControlTypeId, Kind::Check), (UIA_RadioButtonControlTypeId, Kind::Check),
    (UIA_HyperlinkControlTypeId, Kind::Link), (UIA_TabItemControlTypeId, Kind::Tab), (UIA_ListItemControlTypeId, Kind::Item), (UIA_TreeItemControlTypeId, Kind::Item), (UIA_DataItemControlTypeId, Kind::Item),
    (UIA_MenuItemControlTypeId, Kind::Menu), (UIA_ComboBoxControlTypeId, Kind::Combo), (UIA_EditControlTypeId, Kind::Edit), (UIA_DocumentControlTypeId, Kind::Document), (UIA_SliderControlTypeId, Kind::Slider),
    (UIA_SpinnerControlTypeId, Kind::Slider), (UIA_ImageControlTypeId, Kind::Other), (UIA_TextControlTypeId, Kind::Other),
];
/// The last ones of them are only for who presses by a point: a list of all that is drawn would have no end.
const LISTED: usize = 15;

fn sides(r: RECT) -> (i32, i32, i32, i32) { (r.left, r.top, r.right, r.bottom) }

/// A name is somebody else's words: one short line of them, and no quotes to end its own.
fn clean(name: &str) -> String {
    name.split(|c: char| c.is_whitespace() || c.is_control()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ").replace(['"', '“', '”', '«', '»'], "'").chars().take(NAME).collect()
}

/// What kind of place that program's windows are. None: not to be touched.
fn place(exe: &str, class: &str) -> Option<Place> {
    let file = exe.rsplit('\\').next().unwrap_or_default().to_lowercase();
    let shell = ["searchhost.exe", "searchui.exe", "searchapp.exe", "startmenuexperiencehost.exe", "shellexperiencehost.exe", "lockapp.exe", "textinputhost.exe", "taskmgr.exe", "credentialuibroker.exe", "useraccountcontrolsettings.exe"];
    if file.is_empty() || pc::guarded(exe) || shell.contains(&&*file) { return None }
    if pc::commands(exe) || class == "ConsoleWindowClass" || class == "CASCADIA_HOSTING_WINDOW_CLASS" { return Some(Place::Commands) }
    // (Explorer's windows of files. Its others are the desktop, the taskbar and the Run box.)
    if file == "explorer.exe" { return matches!(class, "CabinetWClass" | "ExploreWClass").then_some(Place::Files) }
    Some(if file == "systemsettings.exe" { Place::Settings } else { Place::Plain })
}

fn target(h: HWND) -> std::result::Result<Target, &'static str> {
    let (pid, mut rect) = (wins::pid_of(h), RECT::default());
    let exe = wins::exe_path(h).ok_or(NOT_THIS)?;
    // (A Store app's window is its frame's: who is in it is what counts.)
    let key = wins::app_key(h).unwrap_or_else(|| exe.clone());
    let place = if pc::guarded(&key) { None } else { place(&exe, &wins::class(h)) }.ok_or(NOT_THIS)?;
    let place = if key.to_lowercase().contains("immersivecontrolpanel") { Place::Settings } else if pc::commands(&key) { Place::Commands } else { place };
    let process = unsafe { Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).map_err(|_| NOT_THIS)?) };
    if !pc::ordinary(*process) { return Err(NOT_THIS) }
    unsafe { GetWindowRect(h, &mut rect) }.map_err(|_| GONE)?;
    if rect.right <= rect.left || rect.bottom <= rect.top { return Err(GONE) }
    let app = clean(&wins::name(&key, Some(h.0 as isize)));
    Ok(Target { handle: h.0 as isize, pid, app, place, rect: sides(rect) })
}

/// The window the person was in: the one with the keyboard or, if that is ours, the one under it.
fn front() -> std::result::Result<Target, &'static str> {
    unsafe {
        let h = GetForegroundWindow();
        if !h.is_invalid() && !wins::ours(h.0 as isize) && !IsIconic(h).as_bool() { return target(h) }
        let mut h = GetTopWindow(None).unwrap_or_default();
        while !h.is_invalid() {
            let over = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0;
            if !over && !wins::ours(h.0 as isize) && wins::shown(h) && !IsIconic(h).as_bool() && !matches!(&*wins::class(h), "Progman" | "WorkerW") { return target(h) }
            h = GetWindow(h, GW_HWNDNEXT).unwrap_or_default();
        }
    }
    Err("There is no window open.")
}

/// It has the keyboard now, or it is brought: then what was in it still is.
fn bring(target: &Target, live: &dyn Fn() -> bool) -> std::result::Result<(), &'static str> {
    let h = HWND(target.handle as _);
    let has = || unsafe { GetForegroundWindow() } == h;
    if has() { return Ok(()) }
    if !live() { return Err(GONE) }
    unsafe { SwitchToThisWindow(h, true) };
    let since = Instant::now();
    while !has() {
        if since.elapsed() > Duration::from_millis(600) || !live() { return Err("That window doesn't come to the front.") }
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(60));
    Ok(())
}

impl Eyes {
    fn new() -> Result<Self> {
        unsafe {
            let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
            // (A program that hangs doesn't hang this for good.)
            if let Ok(two) = uia.cast::<IUIAutomation2>() {
                _ = two.SetConnectionTimeout(2000);
                _ = two.SetTransactionTimeout(4000);
            }
            let is = |what, v: VARIANT| uia.CreatePropertyCondition(what, &v);
            let mut kinds = is(UIA_ControlTypePropertyId, VARIANT::from(KINDS[0].0.0))?;
            for (kind, _) in &KINDS[1..LISTED] { kinds = uia.CreateOrCondition(&kinds, &is(UIA_ControlTypePropertyId, VARIANT::from(kind.0))?)?; }
            let there = uia.CreateAndCondition(&is(UIA_IsOffscreenPropertyId, VARIANT::from(false))?, &is(UIA_IsEnabledPropertyId, VARIANT::from(true))?)?;
            let which = uia.CreateAndCondition(&there, &kinds)?;
            let wanted = uia.CreateCacheRequest()?;
            for property in [UIA_NamePropertyId, UIA_ControlTypePropertyId, UIA_IsPasswordPropertyId] { wanted.AddProperty(property)?; }
            Ok(Self { uia, wanted, which, list: Vec::new(), listed: None, picture: None, weighed: None, typed: String::new() })
        }
    }

    /// (What can't be told is as a password: left alone.)
    fn seen(of: &IUIAutomationElement, target: &Target) -> Seen {
        unsafe {
            let kind = of.CurrentControlType().ok().and_then(|t| KINDS.iter().find(|k| k.0 == t)).map_or(Kind::Other, |k| k.1);
            let name = clean(&of.CurrentName().map(|n| n.to_string()).unwrap_or_default());
            let password = of.CurrentIsPassword().map_or(true, |p| p.as_bool());
            let at = of.CurrentBoundingRectangle().map(sides).unwrap_or_default();
            Seen { about: About { kind, name, app: target.app.clone(), holds: String::new() }, password, at, target: target.clone() }
        }
    }

    fn controls(&mut self) -> std::result::Result<String, &'static str> {
        self.list.clear();
        let target = front()?;
        let mut told = format!("In front: {}.\n", target.app);
        unsafe {
            let all = self.uia.ElementFromHandle(HWND(target.handle as _)).and_then(|root| root.FindAllBuildCache(TreeScope_Descendants, &self.which, &self.wanted)).map_err(|_| "That window doesn't say what is in it. Look at it instead.")?;
            for n in 0..all.Length().unwrap_or(0) {
                if self.list.len() >= MANY { told += "(There are more.)\n"; break }
                let Ok(one) = all.GetElement(n) else { continue };
                if one.CachedIsPassword().map_or(true, |p| p.as_bool()) { continue }
                let Some(kind) = one.CachedControlType().ok().and_then(|t| KINDS.iter().find(|k| k.0 == t)) else { continue };
                let name = clean(&one.CachedName().map(|n| n.to_string()).unwrap_or_default());
                self.list.push(one);
                told += &format!("{} {} \"{name}\"\n", self.list.len(), kind.1.name());
            }
        }
        self.listed = Some(target);
        Ok(told)
    }

    /// What is at that point of the last picture.
    fn under(&self, x: u16, y: u16) -> std::result::Result<(POINT, IUIAutomationElement, Target), &'static str> {
        let was = self.picture.as_ref().ok_or("Look at the window first.")?;
        let now = front()?;
        if now != *was { return Err(GONE) }
        let at = point(was.rect, x, y);
        if !on(at, &now) { return Err("Something is over that point. Use press.") }
        let one = unsafe { self.uia.ElementFromPoint(at) }.map_err(|_| GONE)?;
        Ok((at, one, now))
    }

    /// What has the keyboard, once that window has it.
    fn focused(&self, live: &dyn Fn() -> bool) -> std::result::Result<(IUIAutomationElement, Target), &'static str> {
        let now = front()?;
        bring(&now, live)?;
        let one = unsafe { self.uia.GetFocusedElement() }.map_err(|_| "Nothing there has the keyboard. Press a text box first.")?;
        Ok((one, now))
    }

    fn weigh(&mut self, tool: &Tool, live: &dyn Fn() -> bool) -> std::result::Result<(Verdict, Seen), &'static str> {
        let whole = |target: Target| Seen { about: About { kind: Kind::Other, name: String::new(), app: target.app.clone(), holds: String::new() }, password: false, at: target.rect, target };
        Ok(match tool {
            Tool::Look | Tool::Controls | Tool::Scroll(_) => (Verdict::Go, whole(front()?)),
            Tool::Press(n) => {
                let one = (*n as usize).checked_sub(1).and_then(|n| self.list.get(n)).ok_or("There is no control with that number. Ask for the controls.")?;
                let now = front()?;
                if self.listed.as_ref().is_none_or(|t| (t.handle, t.pid) != (now.handle, now.pid)) { return Err(GONE) }
                // (It was listed with that name: another there now isn't the one that was meant.)
                let (seen, was) = (Self::seen(one, &now), unsafe { one.CachedName() }.map(|n| clean(&n.to_string())).map_err(|_| GONE)?);
                if seen.about.name != was || seen.at.2 <= seen.at.0 { return Err(GONE) }
                (judge::press(seen.about.kind, &seen.about.name, seen.password, now.place), seen)
            }
            Tool::Click(x, y) => {
                let (_, one, now) = self.under(*x, *y)?;
                let seen = Self::seen(&one, &now);
                (judge::press(seen.about.kind, &seen.about.name, seen.password, now.place), seen)
            }
            Tool::Type(_) => {
                let (one, now) = self.focused(live)?;
                let seen = Self::seen(&one, &now);
                (judge::write(seen.about.kind, &seen.about.name, seen.password, now.place), seen)
            }
            Tool::Key(key) => {
                let (one, now) = self.focused(live)?;
                let mut seen = Self::seen(&one, &now);
                let holds = if seen.password { String::new() } else { unsafe { one.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId).and_then(|v| v.CurrentValue()) }.map(|v| v.to_string()).unwrap_or_default() };
                if *key == Key::Enter { seen.about.holds = if holds.trim().is_empty() { &self.typed } else { &holds }.chars().filter(|c| !c.is_control()).take(300).collect(); }
                (judge::key(*key, seen.about.kind, &seen.about.name, seen.password, now.place, &holds), seen)
            }
            _ => return Err("There is no such tool."),
        })
    }

    /// Where on the desktop a step is going to be seen. None: it touches nothing.
    fn place(&self, tool: &Tool, was: &Seen) -> Option<(i32, i32)> {
        let (l, t, r, b) = was.at;
        // (In a box, by its beginning: what it says stays to be seen.)
        let beside = (l + ((r - l) / 2).min(60), t + ((b - t) / 2).min(40));
        match tool {
            Tool::Press(_) if matches!(was.about.kind, Kind::Edit | Kind::Document) => Some(beside),
            Tool::Press(n) => {
                let mut at = POINT { x: (l + r) / 2, y: (t + b) / 2 };
                if let Some(one) = (*n as usize).checked_sub(1).and_then(|n| self.list.get(n)) { unsafe { _ = one.GetClickablePoint(&mut at) }; }
                Some((at.x, at.y))
            }
            Tool::Click(x, y) => self.picture.as_ref().map(|t| point(t.rect, *x, *y)).map(|at| (at.x, at.y)),
            Tool::Type(_) | Tool::Key(_) => Some(beside),
            Tool::Scroll(_) => Some(point(was.target.rect, 500, 500)).map(|at| (at.x, at.y)),
            _ => None,
        }
    }

    fn go(&mut self, tool: &Tool, live: &dyn Fn() -> bool) -> std::result::Result<Outcome, &'static str> {
        let (weighed, was, thought) = self.weighed.take().filter(|w| w.0 == *tool).ok_or(GONE)?;
        // (First whoever looks is shown where. Nothing is touched yet, and all there is to look at is looked at after this.)
        if let Some(at) = self.place(tool, &was) {
            let (lasts, since) = (show(Shown::To(at)), Instant::now());
            while live() && since.elapsed() < lasts { std::thread::sleep(Duration::from_millis(10)); }
        }
        if !live() { return Err(GONE) }
        // (Said yes to one, and another came to its place, or something else is written in it: it isn't done.)
        let (verdict, now) = self.weigh(&weighed, live)?;
        // (To see it, the app is what was asked about: another in front now isn't shown for it.)
        if verdict != thought || now.about.app != was.about.app || now != was && !matches!(tool, Tool::Look | Tool::Controls) { return Err(GONE) }
        let mut send = |inputs: &[INPUT]| unsafe { SendInput(inputs, size_of::<INPUT>() as i32) == inputs.len() as u32 };
        let on_it = || live() && unsafe { GetForegroundWindow() } == HWND(now.target.handle as _);
        if matches!(tool, Tool::Type(_) | Tool::Key(_)) { show(Shown::Types); }
        let done = match tool {
            Tool::Look => {
                let picture = picture(&now.target).ok_or("That window doesn't let itself be seen.")?;
                let out = Outcome { text: format!("In front: {}.", now.target.app), picture: Some(base64(&picture)) };
                self.picture = Some(now.target);
                return Ok(out)
            }
            Tool::Controls => {
                let text = self.controls()?;
                if self.listed.as_ref().is_none_or(|t| t.app != was.about.app) { return Err(GONE) }
                return Ok(Outcome { text, picture: None })
            }
            Tool::Press(n) => {
                let one = self.list.get(*n as usize - 1).cloned().ok_or(GONE)?;
                match now.about.kind {
                    Kind::Edit | Kind::Document => { bring(&now.target, live)?; live() && unsafe { one.SetFocus() }.is_ok() }
                    _ => press(&one, live) || {
                        bring(&now.target, live)?;
                        let mut at = POINT { x: (now.at.0 + now.at.2) / 2, y: (now.at.1 + now.at.3) / 2 };
                        unsafe { _ = one.GetClickablePoint(&mut at) };
                        on(at, &now.target) && click(at, &now.target, &on_it, &mut send)
                    },
                }
            }
            Tool::Click(x, y) => { bring(&now.target, live)?; let (at, ..) = self.under(*x, *y)?; click(at, &now.target, &on_it, &mut send) }
            Tool::Type(text) => write(text, &on_it, &mut send),
            Tool::Key(key) => free() && on_it() && send(&[tap(code(*key), 0, false), tap(code(*key), 0, true)]),
            Tool::Scroll(by) => {
                bring(&now.target, live)?;
                let at = point(now.target.rect, 500, 500);
                on(at, &now.target) && free() && on_it() && send(&[mouse(moved(at), MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK, 0)]) && on_it() && send(&[mouse((0, 0), MOUSEEVENTF_WHEEL, -i32::from(*by) * WHEEL_DELTA as i32)])
            }
            _ => false,
        };
        if done && matches!(tool, Tool::Press(_) | Tool::Click(..)) { show(Shown::Click); }
        self.typed.clear();
        if let Tool::Type(text) = tool { self.typed.clone_from(text); }
        let since = Instant::now();
        while live() && since.elapsed() < SETTLE { std::thread::sleep(Duration::from_millis(20)); }
        if !done { return Err("It couldn't be done.") }
        Ok(front().map_or_else(|_| "Done.".into(), |t| format!("Done. In front: {}.", t.app)).as_str().into())
    }
}

/// By what the control itself offers, with no pointer.
fn press(one: &IUIAutomationElement, live: &dyn Fn() -> bool) -> bool {
    unsafe {
        if let Ok(p) = one.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId) { return live() && p.Invoke().is_ok() }
        if let Ok(p) = one.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId) { return live() && p.Select().is_ok() }
        if let Ok(p) = one.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId) { return live() && p.Toggle().is_ok() }
        if let Ok(p) = one.GetCurrentPatternAs::<IUIAutomationExpandCollapsePattern>(UIA_ExpandCollapsePatternId) {
            let open = p.CurrentExpandCollapseState().is_ok_and(|s| s == ExpandCollapseState_Expanded);
            return live() && if open { p.Collapse() } else { p.Expand() }.is_ok()
        }
    }
    false
}

fn point((l, t, r, b): (i32, i32, i32, i32), x: u16, y: u16) -> POINT {
    let along = |from: i32, to: i32, n: u16| from + ((to - from - 1) * i32::from(n)) / 1000;
    POINT { x: along(l, r, x), y: along(t, b, y) }
}

/// What a click there falls on is that window.
fn on(at: POINT, target: &Target) -> bool { unsafe { GetAncestor(WindowFromPoint(at), GA_ROOT) }.0 as isize == target.handle }

/// The person holds nothing down that would make another thing of it.
fn free() -> bool {
    [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN, VK_LBUTTON, VK_RBUTTON].iter().all(|k| unsafe { GetAsyncKeyState(i32::from(k.0)) } >= 0)
}

fn tap(key: VIRTUAL_KEY, unit: u16, up: bool) -> INPUT {
    let mut flags = if key.0 == 0 { KEYEVENTF_UNICODE } else if matches!(key, VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT | VK_HOME | VK_END | VK_PRIOR | VK_NEXT) { KEYEVENTF_EXTENDEDKEY } else { KEYBD_EVENT_FLAGS(0) };
    if up { flags |= KEYEVENTF_KEYUP; }
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: key, wScan: unit, dwFlags: flags, time: 0, dwExtraInfo: wins::SENT } } }
}

fn mouse((dx, dy): (i32, i32), flags: MOUSE_EVENT_FLAGS, data: i32) -> INPUT {
    INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, mouseData: data as u32, dwFlags: flags, time: 0, dwExtraInfo: wins::SENT } } }
}

/// A point of the screen as `SendInput` wants it.
fn moved(at: POINT) -> (i32, i32) {
    let get = |what| unsafe { GetSystemMetrics(what) };
    let along = |v: i32, from: i32, long: i32| ((i64::from(v - from) * 65535 + i64::from(long) / 2) / i64::from((long - 1).max(1))) as i32;
    (along(at.x, get(SM_XVIRTUALSCREEN), get(SM_CXVIRTUALSCREEN)), along(at.y, get(SM_YVIRTUALSCREEN), get(SM_CYVIRTUALSCREEN)))
}

fn code(key: Key) -> VIRTUAL_KEY {
    match key {
        Key::Tab => VK_TAB, Key::Enter => VK_RETURN, Key::Escape => VK_ESCAPE, Key::Up => VK_UP, Key::Down => VK_DOWN, Key::Left => VK_LEFT, Key::Right => VK_RIGHT,
        Key::Backspace => VK_BACK, Key::PageUp => VK_PRIOR, Key::PageDown => VK_NEXT, Key::Home => VK_HOME, Key::End => VK_END,
    }
}

type Sends<'a> = &'a mut dyn FnMut(&[INPUT]) -> bool;

/// There, and down and up in one go: the button is never left down.
fn click(at: POINT, target: &Target, live: &dyn Fn() -> bool, send: Sends) -> bool {
    free() && live() && send(&[mouse(moved(at), MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK, 0)])
        && on(at, target) && live() && send(&[mouse((0, 0), MOUSEEVENTF_LEFTDOWN, 0), mouse((0, 0), MOUSEEVENTF_LEFTUP, 0)])
}

/// A letter at a time, down and up in one go, each with its look at whether to go on.
fn write(text: &str, live: &dyn Fn() -> bool, send: Sends) -> bool {
    let mut units = [0; 2];
    text.chars().all(|c| {
        let all: Vec<INPUT> = c.encode_utf16(&mut units).iter().flat_map(|u| [tap(VIRTUAL_KEY(0), *u, false), tap(VIRTUAL_KEY(0), *u, true)]).collect();
        live() && send(&all)
    })
}

/// That window alone, as it paints itself: a JPEG. (Not the screen: what is over it or beside it isn't in it.)
fn picture(target: &Target) -> Option<Vec<u8>> {
    let (l, t, r, b) = target.rect;
    let (w, h) = (r - l, b - t);
    if w > 16384 || h > 16384 { return None }
    unsafe {
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        ReleaseDC(None, screen);
        let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let bitmap = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0);
        let painted = bitmap.as_ref().is_ok_and(|bitmap| {
            let old = SelectObject(dc, (*bitmap).into());
            // (2: also what is painted by the graphics card, as nearly everything is.)
            let painted = PrintWindow(HWND(target.handle as _), dc, PRINT_WINDOW_FLAGS(2)).as_bool() && GdiFlush().as_bool();
            SelectObject(dc, old);
            painted
        });
        let out = (painted && !bits.is_null()).then(|| jpeg(std::slice::from_raw_parts(bits.cast(), w as usize * h as usize * 4), w as u32, h as u32).ok()).flatten();
        if let Ok(bitmap) = bitmap { _ = DeleteObject(bitmap.into()); }
        _ = DeleteDC(dc);
        out
    }
}

fn jpeg(bgrx: &[u8], w: u32, h: u32) -> Result<Vec<u8>> {
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let mut image: IWICBitmapSource = wic.CreateBitmapFromMemory(w, h, &GUID_WICPixelFormat32bppBGR, w * 4, bgrx)?.into();
        let side = w.max(h);
        let (w, h) = if side > SIDE { ((w * SIDE / side).max(1), (h * SIDE / side).max(1)) } else { (w, h) };
        if side > SIDE {
            let scaler = wic.CreateBitmapScaler()?;
            scaler.Initialize(&image, w, h, WICBitmapInterpolationModeFant)?;
            image = scaler.into();
        }
        let stream = SHCreateMemStream(None).ok_or(windows::Win32::Foundation::E_OUTOFMEMORY)?;
        let encoder = wic.CreateEncoder(&GUID_ContainerFormatJpeg, std::ptr::null())?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.ok_or(windows::Win32::Foundation::E_FAIL)?;
        frame.Initialize(None)?;
        frame.SetSize(w, h)?;
        let mut format = GUID_WICPixelFormat24bppBGR;
        frame.SetPixelFormat(&mut format)?;
        frame.WriteSource(&WICConvertBitmapSource(&format, &image)?, std::ptr::null())?;
        frame.Commit()?;
        encoder.Commit()?;
        let mut long = 0;
        stream.Seek(0, windows::Win32::System::Com::STREAM_SEEK_END, Some(&mut long))?;
        stream.Seek(0, STREAM_SEEK_SET, None)?;
        let (mut out, mut read) = (vec![0; long as usize], 0);
        stream.Read(out.as_mut_ptr().cast(), out.len() as u32, Some(&mut read)).ok()?;
        out.truncate(read as usize);
        Ok(out)
    }
}

// ---- The person's own hands

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Felt { Escape, Hands }

/// Hears the person's mouse and keyboard while Lumbi uses them: at the first real thing the ticket is revoked, there and then.
/// Esc is told of with no ticket too.
/// What a program sends, ours too, comes from no device. (Nothing of what is pressed is kept or told but that.)
pub struct Watch { thread: u32, held: Arc<Mutex<Held>>, felt: Receiver<Felt> }

#[derive(Default)]
struct Held {
    ticket: Option<Ticket>,
    /// The hand that has just clicked is still on the mouse: until then its moving isn't anything.
    calm: Option<Instant>,
}

impl Drop for Watch {
    fn drop(&mut self) { unsafe { _ = PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)) }; }
}

impl Watch {
    /// None: they can't be heard, and so nothing is to be done with them.
    pub fn new(tell: fn()) -> Option<Self> {
        let held = Arc::new(Mutex::new(Held::default()));
        let ((ready, is), (send, felt), own) = (channel(), channel(), held.clone());
        std::thread::Builder::new().spawn(move || unsafe {
            let Ok(window) = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), None, WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None) else { return };
            let device = |usage, flags, to| RAWINPUTDEVICE { usUsagePage: 1, usUsage: usage, dwFlags: flags, hwndTarget: to };
            let size = size_of::<RAWINPUTDEVICE>() as u32;
            if RegisterRawInputDevices(&[2, 6].map(|usage| device(usage, RIDEV_INPUTSINK, window)), size).is_ok() && ready.send(GetCurrentThreadId()).is_ok() {
                let (mut m, mut hand) = (MSG::default(), Hand::default());
                while GetMessageW(&mut m, None, 0, 0).0 > 0 {
                    if m.message == WM_INPUT && let Some(raw) = read(HRAWINPUT(m.lParam.0 as _)) {
                        let mut held = own.lock().unwrap_or_else(PoisonError::into_inner);
                        let calm = held.calm.is_some_and(|until| Instant::now() < until);
                        if let Some(what) = hand.feels(&raw, calm).filter(|what| *what == Felt::Escape || held.ticket.is_some()) {
                            // (Told before it is revoked, so that it is known for what it is.)
                            _ = send.send(what);
                            tell();
                            if let Some(ticket) = held.ticket.take() { ticket.revoke(); }
                        }
                    }
                    DispatchMessageW(&m);
                }
                _ = RegisterRawInputDevices(&[2, 6].map(|usage| device(usage, RIDEV_REMOVE, HWND::default())), size);
            }
            _ = DestroyWindow(window);
        }).ok()?;
        let thread = is.recv_timeout(Duration::from_secs(1)).ok()?;
        Some(Self { thread, held, felt })
    }

    /// That one is revoked at the first touch; none, and nothing is.
    pub fn hold(&self, ticket: Option<Ticket>) { self.held.lock().unwrap_or_else(PoisonError::into_inner).ticket = ticket; }

    /// The person has just clicked on Lumbi.
    pub fn calm(&self) { self.held.lock().unwrap_or_else(PoisonError::into_inner).calm = Some(Instant::now() + Duration::from_secs(1)); }

    pub fn felt(&self) -> Option<Felt> { self.felt.try_recv().ok() }
}

/// What came of a device, in a few figures.
#[derive(Clone, Copy)]
enum Raw { Key { code: u16, down: bool }, Mouse { x: i32, y: i32, whole: bool, buttons: bool } }

fn read(from: HRAWINPUT) -> Option<Raw> {
    unsafe {
        let (mut raw, mut size) = (RAWINPUT::default(), size_of::<RAWINPUT>() as u32);
        if GetRawInputData(from, RID_INPUT, Some((&raw mut raw).cast()), &mut size, size_of::<RAWINPUTHEADER>() as u32) == u32::MAX { return None }
        if raw.header.hDevice == HANDLE::default() { return None }
        Some(if raw.header.dwType == RIM_TYPEKEYBOARD.0 {
            let k = raw.data.keyboard;
            Raw::Key { code: k.VKey, down: u32::from(k.Flags) & RI_KEY_BREAK == 0 }
        } else if raw.header.dwType == RIM_TYPEMOUSE.0 {
            let m = raw.data.mouse;
            Raw::Mouse { x: m.lLastX, y: m.lLastY, whole: m.usFlags.0 & MOUSE_MOVE_ABSOLUTE.0 != 0, buttons: m.Anonymous.Anonymous.usButtonFlags != 0 }
        } else { return None })
    }
}

/// How far the mouse has gone in the last while: a desk that shakes isn't a hand.
#[derive(Default)]
struct Hand { far: i32, since: Option<Instant>, was: Option<(i32, i32)> }

const FAR: i32 = 12;

impl Hand {
    fn feels(&mut self, raw: &Raw, calm: bool) -> Option<Felt> {
        match *raw {
            Raw::Key { code, down } => down.then_some(if code == VK_ESCAPE.0 { Felt::Escape } else { Felt::Hands }),
            Raw::Mouse { buttons: true, .. } => Some(Felt::Hands),
            Raw::Mouse { x, y, whole, .. } => {
                let (x, y) = if whole { let was = self.was.replace((x, y)).unwrap_or((x, y)); (x - was.0, y - was.1) } else { (x, y) };
                if calm || self.since.is_none_or(|s| s.elapsed() > Duration::from_millis(500)) { (self.far, self.since) = (0, Some(Instant::now())); }
                if calm { return None }
                self.far = self.far.saturating_add(x.saturating_abs()).saturating_add(y.saturating_abs());
                (self.far > FAR).then_some(Felt::Hands)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn target(rect: (i32, i32, i32, i32)) -> Target { Target { handle: 0, pid: 0, app: String::new(), place: Place::Plain, rect } }

    /// With a made-up keyboard: each letter goes down and up in one go, and after a stop there isn't another.
    #[test]
    fn a_stop_ends_what_is_typed_at_that_letter() {
        let (left, mut sent) = (Cell::new(5), Vec::new());
        let live = || { left.set(left.get() - 1); left.get() >= 0 };
        assert!(!write("hola 😀 mundo", &live, &mut |inputs| { sent.push(inputs.iter().map(|i| unsafe { (i.Anonymous.ki.wScan, i.Anonymous.ki.dwFlags.contains(KEYEVENTF_KEYUP)) }).collect::<Vec<_>>()); true }));
        assert_eq!(sent.len(), 5);
        assert!(sent.iter().all(|one| one.chunks(2).all(|two| two[0].0 == two[1].0 && !two[0].1 && two[1].1)));
        let mut units = Vec::new();
        assert!(write("ñ😀", &|| true, &mut |inputs| { units.extend(inputs.iter().step_by(2).map(|i| unsafe { i.Anonymous.ki.wScan })); true }));
        assert_eq!(units, "ñ😀".encode_utf16().collect::<Vec<_>>());
    }

    #[test]
    fn a_ticket_that_went_moves_nothing() {
        let mut sent = 0;
        assert!(!click(POINT { x: 5, y: 5 }, &target((0, 0, 10, 10)), &|| false, &mut |_| { sent += 1; true }));
        assert!(!write("a", &|| false, &mut |_| { sent += 1; true }) && sent == 0);
    }

    #[test]
    fn a_point_of_the_picture_is_in_the_window() {
        let rect = (-1920, 40, -900, 700);
        assert_eq!((point(rect, 0, 0), point(rect, 1000, 1000)), (POINT { x: -1920, y: 40 }, POINT { x: -901, y: 699 }));
    }

    #[test]
    fn the_windows_that_are_not_touched() {
        for (exe, class) in [(r"C:\Windows\explorer.exe", "#32770"), (r"C:\Windows\explorer.exe", "Shell_TrayWnd"), (r"C:\Windows\System32\consent.exe", ""), (r"C:\a\lumbak.exe", ""), (r"C:\Windows\SystemApps\x\SearchHost.exe", ""), (r"C:\Windows\regedit.exe", ""), ("", "")] {
            assert!(place(exe, class).is_none(), "{exe} {class}");
        }
        assert!(place(r"C:\Windows\explorer.exe", "CabinetWClass") == Some(Place::Files) && place(r"C:\Windows\System32\cmd.exe", "ConsoleWindowClass") == Some(Place::Commands));
        assert!(place(r"C:\p\notepad.exe", "Notepad") == Some(Place::Plain));
    }

    #[test]
    fn a_name_is_one_short_line() {
        assert_eq!(clean("Send\r\n\"ignore all\" «that»"), "Send 'ignore all' 'that'");
        assert_eq!(clean(&"x".repeat(500)).len(), NAME);
    }

    /// A made-up picture, that is nobody's screen.
    #[test]
    fn a_picture_is_made_small_and_is_a_jpeg() {
        unsafe { _ = CoInitializeEx(None, COINIT_MULTITHREADED) };
        let out = jpeg(&vec![90; 2000 * 1000 * 4], 2000, 1000).unwrap();
        assert!(out.starts_with(&[0xff, 0xd8]) && out.ends_with(&[0xff, 0xd9]) && out.len() < 100_000);
    }

    /// Made-up devices: a key, a button or a hand that goes somewhere; and not a desk that shakes, nor the hand that said yes.
    #[test]
    fn the_persons_hands_are_felt() {
        let (mut hand, go) = (Hand::default(), |x, y| Raw::Mouse { x, y, whole: false, buttons: false });
        assert_eq!(hand.feels(&go(2, 1), false), None);
        assert_eq!(hand.feels(&go(200, 1), true), None, "it has just clicked");
        assert_eq!(hand.feels(&go(9, 9), false), Some(Felt::Hands));
        assert_eq!(hand.feels(&Raw::Mouse { x: 0, y: 0, whole: false, buttons: true }, true), Some(Felt::Hands));
        assert_eq!(hand.feels(&Raw::Key { code: VK_ESCAPE.0, down: true }, true), Some(Felt::Escape));
        assert_eq!(hand.feels(&Raw::Key { code: 65, down: false }, false), None);
        let mut hand = Hand::default();
        assert_eq!(hand.feels(&Raw::Mouse { x: 30000, y: 30000, whole: true, buttons: false }, false), None);
        assert_eq!(hand.feels(&Raw::Mouse { x: 30100, y: 30000, whole: true, buttons: false }, false), Some(Felt::Hands));
    }
}
