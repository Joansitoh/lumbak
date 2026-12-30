//! What Lumbi sees of the windows, and what it does in them. All of it goes on a thread of its own that is there only while a task
//! needs it; the ticket is looked at right before each single thing that is done, and nothing is ever left held down. **The windows
//! it won't touch**: ours, Windows' own (its shell, its security, what asks for a password), those of administrators, and for typing
//! those where what is typed runs. A picture is only in memory, and goes with who asked.
//!
//! `desk` has the monitors and the windows, `see` what is in one, `pointer` the mouse and the keyboard, and `watch` the person's.
use crate::{awake, lumbi as pc, wins};
use lumbak_core::lumbi::judge::{self, Kind, Place, Verdict};
use lumbak_core::lumbi::seen::{called, has};
use lumbak_core::lumbi::wire::{Outcome, base64};
use lumbak_core::lumbi::{Act, At, Chord, How, Key, Spot, Ticket, Tool};
use lumbak_core::route;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, STREAM_SEEK_SET};
use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{SHCreateMemStream, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Interface, Owned, PCWSTR, Result, w};

mod desk;
mod pointer;
mod see;
mod watch;
use desk::Target;
use see::Seer;
pub use watch::{Felt, Watch};

/// The longest name that is told.
const NAME: usize = 80;
/// The most of what is written in a box that is shown to the person.
const HOLDS: usize = 800;
/// What is waited after a step, for the window to show what came of it.
const SETTLE: Duration = Duration::from_millis(350);
/// How long a control that is asked for by its name is looked for: what was done before may be what brings it.
const COMES: Duration = Duration::from_secs(3);

/// What a step is about, for the person to be asked.
#[derive(Clone, PartialEq, Default)]
pub struct About {
    pub kind: Kind, pub name: String, pub app: String,
    /// What is written in the box Enter is for, or the button that sends it; and who gets it, if the window says.
    pub holds: String, pub to: String,
}

pub enum Weighed { Go(About), Ask(About), Never(String) }

/// What the person lets it do, and has asked for.
#[derive(Clone, Default)]
pub struct Leave {
    /// What isn't known is done with no question.
    pub free: bool,
    /// All they asked for in this task, in their words.
    pub order: String,
    /// Whose windows' words may be told, besides that of an app they named. None: anybody's.
    pub told: Option<Vec<String>>,
    /// Another step comes right after it: what changed is told with that one.
    pub more: bool,
}

impl Leave {
    fn tells(&self, app: &str) -> bool { self.shows(app) || judge::named(&self.order, app) }
    /// A picture of it may be sent.
    fn shows(&self, app: &str) -> bool { self.told.as_ref().is_none_or(|t| t.iter().any(|a| a == app)) }
}

/// What the pointer comes over has that long to show it.
const HOVERS: Duration = Duration::from_millis(150);
/// What a click or a turn of the wheel needs the pointer there for, before and after.
const TAKES: Duration = Duration::from_millis(30);
const GONE: &str = "The window isn't as it was. Look at it again.";
const NOT_THIS: &str = "That window isn't to be touched.";

type Res<T> = std::result::Result<T, String>;
type Sides = (i32, i32, i32, i32);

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
            let Ok(mut eyes) = Eyes::new(Ways::real()) else { return };
            for job in jobs { job(&mut eyes); }
        }).ok()?;
        Some(Self(send))
    }

    /// Whether that step can be done, and if it is to be asked about. Nothing is pressed yet.
    pub fn weigh(&self, tool: Tool, ticket: Ticket, leave: Leave, tell: impl FnOnce(Weighed) + Send + 'static) {
        _ = self.0.send(Box::new(move |eyes| {
            if matches!(&tool, Tool::In(_, Act::Touch(..) | Act::Look | Act::Controls | Act::Find(_))) { eyes.wakes(&|| ticket.live()); }
            let came = if ticket.live() && awake::now() { eyes.weigh(&tool, &leave, &|| ticket.live()) } else { Err(GONE.into()) };
            let (weighed, kept) = match came {
                Err(why) => (Weighed::Never(why), None),
                Ok((Verdict::Never, _)) => (Weighed::Never("Lumbi doesn't do that there.".into()), None),
                Ok((Verdict::Ask, seen)) => (Weighed::Ask(seen.about.clone()), Some((tool, seen, Verdict::Ask))),
                Ok((Verdict::Go, seen)) => (Weighed::Go(seen.about.clone()), Some((tool, seen, Verdict::Go))),
            };
            eyes.weighed = kept;
            tell(weighed);
        }));
    }

    /// The step that was weighed, done if it is still the same one. Err: it wasn't, and why.
    pub fn go(&self, tool: Tool, ticket: Ticket, leave: Leave, tell: impl FnOnce(Res<Outcome>) + Send + 'static) {
        _ = self.0.send(Box::new(move |eyes| tell(eyes.go(&tool, &leave, &|| awake::now() && ticket.allows(&tool)))));
    }

    /// What was seen isn't worth any more: the person was on the PC.
    pub fn forget(&self) {
        _ = self.0.send(Box::new(|eyes| {
            eyes.seer.forget();
            eyes.typed.clear();
            (eyes.picture, eyes.weighed, eyes.looking) = (None, None, None);
            eyes.returns();
        }));
    }
}

/// One control, as it was when it was looked at.
#[derive(Clone, PartialEq)]
struct Seen { about: About, password: bool, at: Sides, target: Option<Target> }

impl Seen {
    /// Another look finds the same thing: it may have been moved, if it is known by more than where it was.
    fn same(&self, now: &Seen, still: bool) -> bool {
        let whose = |s: &Seen| s.target.as_ref().map(|t| (t.handle, t.pid, t.place));
        (&self.about, self.password) == (&now.about, now.password) && whose(self) == whose(now) && (!still || self.at == now.at && self.target == now.target)
    }
}

/// How the hands reach Windows. (In the tests, all but asking what is in a window of our own is made up.)
#[expect(clippy::type_complexity, reason = "each is said once, here")]
struct Ways {
    front: Box<dyn Fn() -> Res<Target>>,
    target: Box<dyn Fn(HWND) -> Res<Target>>,
    bring: Box<dyn Fn(&Target, &dyn Fn() -> bool) -> Res<()>>,
    /// What has the keyboard.
    focused: Box<dyn Fn(&IUIAutomation) -> Option<IUIAutomationElement>>,
    /// A click there falls on that window.
    over: Box<dyn Fn(POINT, &Target) -> bool>,
    /// That window has the keyboard, and the person holds nothing.
    has: Box<dyn Fn(&Target) -> bool>,
    free: fn() -> bool,
    /// A button of theirs is down.
    pressing: fn() -> bool,
    /// Where the real pointer is.
    here: Box<dyn Fn() -> POINT>,
    send: Box<dyn FnMut(&[INPUT]) -> bool>,
}

impl Ways {
    fn real() -> Self {
        Self {
            front: Box::new(desk::front), target: Box::new(desk::target), bring: Box::new(desk::bring),
            focused: Box::new(|uia| unsafe { uia.GetFocusedElement() }.ok()),
            over: Box::new(|at, target| {
                let root = unsafe { GetAncestor(WindowFromPoint(at), GA_ROOT) }.0 as isize;
                root == target.handle || see::popups(target).contains(&root)
            }),
            has: Box::new(|target| unsafe { GetForegroundWindow() }.0 as isize == target.handle),
            free: pointer::free, pressing: pointer::pressing, here: Box::new(pointer::here),
            send: Box::new(|inputs| unsafe { SendInput(inputs, size_of::<INPUT>() as i32) == inputs.len() as u32 }),
        }
    }
}

struct Eyes {
    ways: Ways,
    seer: Seer,
    /// The windows it knows of, each with its process, by their numbers less one; and the one it is on.
    windows: Vec<(isize, u32)>,
    current: Option<(isize, u32)>,
    picture: Option<Target>,
    weighed: Option<(Tool, Seen, Verdict)>,
    /// What was typed last, for as long as nothing else was done: some boxes don't say what they hold.
    typed: String,
    /// The box it was typed in, for the button that sends it.
    written: Option<IUIAutomationElement>,
    /// The last box it pressed or typed in, and in which window.
    boxed: Option<(isize, IUIAutomationElement)>,
    /// The box that the app's own shortcut to look for something opened.
    looking: Option<Vec<i32>>,
    /// The clipboard as its own copy left it.
    copied: Option<u32>,
    /// Where what it writes, and to whom, is what the person said.
    eased: Vec<String>,
    lent: Option<Lent>,
}

/// The person's pointer, while ours needs it: where they had it, and where it was put. Since when, if it stays there for what shows under it.
#[derive(Clone, Copy)]
struct Lent { home: POINT, at: POINT, rests: Option<Instant> }

fn near(a: POINT, b: POINT) -> bool { (a.x - b.x).abs() < 3 && (a.y - b.y).abs() < 3 }

impl Drop for Eyes {
    fn drop(&mut self) { self.returns(); }
}

fn sides(r: RECT) -> Sides { (r.left, r.top, r.right, r.bottom) }

/// A name is somebody else's words: one short line of them, and no quotes to end its own.
fn clean(name: &str) -> String {
    name.split(|c: char| c.is_whitespace() || c.is_control()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ").replace(['"', '“', '”', '«', '»'], "'").chars().take(NAME).collect()
}

fn whole(target: Target) -> Seen { Seen { about: About { kind: Kind::Other, app: target.app.clone(), ..About::default() }, password: false, at: target.rect, target: Some(target) } }

/// (In a box, by its beginning: what it says stays to be seen.)
fn middle((l, t, r, b): Sides, kind: Kind) -> POINT {
    if matches!(kind, Kind::Edit | Kind::Document) { POINT { x: l + ((r - l) / 2).min(60), y: t + ((b - t) / 2).min(40) } } else { POINT { x: (l + r) / 2, y: (t + b) / 2 } }
}

impl Eyes {
    fn new(ways: Ways) -> Result<Self> {
        Ok(Self { ways, seer: Seer::new()?, windows: Vec::new(), current: None, picture: None, weighed: None, typed: String::new(), written: None, boxed: None, looking: None, copied: None, eased: Vec::new(), lent: None })
    }

    /// (What can't be told is as a password: left alone.)
    fn seen(of: &IUIAutomationElement, target: &Target) -> Seen {
        unsafe {
            // (Some pages' boxes say so only as the page itself does.)
            let kind = match of.CurrentControlType().map_or(Kind::Other, see::kind) {
                Kind::Other if of.CurrentAriaRole().is_ok_and(|role| ["textbox", "searchbox"].iter().any(|r| role.to_string().eq_ignore_ascii_case(r))) => Kind::Edit,
                kind => kind,
            };
            let name = clean(&of.CurrentName().map(|n| n.to_string()).unwrap_or_default());
            let password = of.CurrentIsPassword().map_or(true, |p| p.as_bool());
            let at = of.CurrentBoundingRectangle().map(sides).unwrap_or_default();
            Seen { about: About { kind, name, app: target.app.clone(), ..About::default() }, password, at, target: Some(target.clone()) }
        }
    }

    /// The window with that number or, with none, the one it is on: or what came up of the same program over it.
    fn on(&mut self, window: Option<u32>, live: &dyn Fn() -> bool) -> Res<Target> {
        let there = |(h, pid): (isize, u32)| wins::pid_of(HWND(h as _)) == pid;
        let mut target = match window {
            Some(n) => {
                let of = *(n as usize).checked_sub(1).and_then(|n| self.windows.get(n)).ok_or("There is no window with that number. Ask for the windows.")?;
                if !there(of) { return Err("That window is no longer there. Ask for the windows.".into()) }
                (self.ways.target)(HWND(of.0 as _))?
            }
            None => match self.current.filter(|c| there(*c)) {
                Some((h, pid)) => match (self.ways.front)() { Ok(front) if front.pid == pid => front, _ => (self.ways.target)(HWND(h as _))? },
                None => (self.ways.front)()?,
            },
        };
        let h = HWND(target.handle as _);
        if unsafe { IsIconic(h) }.as_bool() {
            (self.ways.bring)(&target, live)?;
            target = (self.ways.target)(h)?;
        }
        // (It waits for a dialog of its own: that is where anything can be done.)
        if !unsafe { IsWindowEnabled(h) }.as_bool() && let up = unsafe { GetLastActivePopup(h) } && up != h && wins::pid_of(up) == target.pid && let Ok(dialog) = (self.ways.target)(up) { target = dialog; }
        self.current = Some((target.handle, target.pid));
        Ok(target)
    }

    fn number(&mut self, target: &Target) -> u32 { desk::number(&mut self.windows, target.handle, target.pid) }

    /// What is told of a window: its number, its app and, if it may be said, its title.
    fn names(&mut self, target: &Target, leave: &Leave) -> String {
        let title = if leave.tells(&target.app) { format!(" \"{}\"", desk::title(target.handle)) } else { String::new() };
        format!("window {}, {}{title}", self.number(target), target.app)
    }

    /// The control with that number or name, or what is at that point of the last picture; and the window it is in.
    fn at(&mut self, at: &At, window: Option<u32>, leave: &Leave, live: &dyn Fn() -> bool) -> Res<(IUIAutomationElement, Seen)> {
        match at {
            At::Control(n) => {
                let entry = (*n as usize).checked_sub(1).and_then(|n| self.seer.entries.get(n)).ok_or("There is no control with that number. Ask for the controls.")?;
                let (one, name, home) = (entry.one.clone(), entry.name.clone(), entry.home);
                // (With no window said it is its own.)
                let own = self.windows.iter().position(|w| w.0 == home).map(|n| n as u32 + 1);
                let now = self.on(window.or(own), live)?;
                if now.handle != home { return Err(GONE.into()) }
                let mut seen = Self::seen(&one, &now);
                if seen.at.2 <= seen.at.0 && let Ok(p) = unsafe { one.GetCurrentPatternAs::<IUIAutomationScrollItemPattern>(UIA_ScrollItemPatternId) } && live() {
                    _ = unsafe { p.ScrollIntoView() };
                    std::thread::sleep(Duration::from_millis(150));
                    seen = Self::seen(&one, &now);
                }
                // (It was listed with that name: another there now isn't the one that was meant.)
                if seen.about.name != name || seen.at.2 <= seen.at.0 { return self.again(*n as usize - 1, &now).ok_or_else(|| "That control isn't there as it was. Ask for the controls, or find it, again.".into()) }
                Ok((one, seen))
            }
            At::Named(name) => {
                let (now, since) = (self.on(window, live)?, Instant::now());
                self.seer.ready(&now, true, live)?;
                loop {
                    let things = self.seer.gather(&now, true)?;
                    match called(&things, name) {
                        Ok(thing) => {
                            let one = self.seer.entries[thing.number as usize - 1].one.clone();
                            let seen = Self::seen(&one, &now);
                            return Ok((one, seen))
                        }
                        Err(0) if live() && since.elapsed() < COMES => std::thread::sleep(Duration::from_millis(250)),
                        Err(0) => return Err("Nothing there is called so. Use find or controls.".into()),
                        Err(n) if leave.tells(&now.app) => {
                            let some: Vec<String> = things.iter().filter(|t| has(&t.name, name)).take(12).map(|t| t.told()).collect();
                            return Err(format!("There are {n} called so: {}. Press one by its number.", some.join("; ")))
                        }
                        Err(n) => return Err(format!("There are {n} called so. Ask for the controls, and press one by its number.")),
                    }
                }
            }
            At::Point(x, y) => {
                let was = self.picture.clone().ok_or("Look at the window first.")?;
                let own = self.number(&was);
                let now = self.on(window.or(Some(own)), live)?;
                if now != was { return Err(GONE.into()) }
                // (What is behind another window has something over it.)
                (self.ways.bring)(&now, live)?;
                let at = point(was.rect, *x, *y);
                if !(self.ways.over)(at, &now) { return Err("Something is over that point. Use press.".into()) }
                let one = unsafe { self.seer.uia.ElementFromPoint(at) }.map_err(|_| GONE)?;
                let seen = Self::seen(&one, &now);
                Ok((one, seen))
            }
        }
    }

    /// The person's pointer is there, for that long and what is done next: they have it back by [`Eyes::returns`]. What goes about the screen
    /// meanwhile is our own arrow.
    fn borrows(&mut self, at: POINT, long: Duration, live: &dyn Fn() -> bool) -> bool {
        if !(live() && (self.ways.free)()) { return false }
        let here = (self.ways.here)();
        // (One that rested there and that they have moved since is theirs again.)
        let home = self.lent.filter(|l| l.rests.is_none() || near(here, l.at)).map_or(here, |l| l.home);
        let sent = (self.ways.send)(&[pointer::to(at)]);
        self.lent = Some(Lent { home, at: (self.ways.here)(), rests: None });
        // (It was already there: what is below has to feel it move.)
        if sent && near(here, at) { pointer::nudge(at, live, &mut self.ways.send); }
        std::thread::sleep(long);
        sent
    }

    /// It is again where the person had it, and as much further as they have moved it since.
    fn returns(&mut self) {
        let Some(Lent { home, at, rests }) = self.lent.take() else { return };
        if rests.is_none() { std::thread::sleep(TAKES); }
        let here = (self.ways.here)();
        // (With a button of theirs down it would drag; and one that rested and was moved is already in their hand.)
        if (self.ways.pressing)() || rests.is_some() && !near(here, at) { return }
        (self.ways.send)(&[pointer::to(POINT { x: home.x + here.x - at.x, y: home.y + here.y - at.y })]);
    }

    /// A player's controls hide while the next step is thought of: with the pointer still resting where it was asked to, they come back.
    fn wakes(&mut self, live: &dyn Fn() -> bool) {
        let here = (self.ways.here)();
        if self.lent.is_some_and(|l| near(here, l.at) && l.rests.is_some_and(|since| since.elapsed() > Duration::from_secs(1))) && (self.ways.free)() {
            pointer::nudge(here, live, &mut self.ways.send);
            std::thread::sleep(HOVERS);
        }
    }

    /// Another with the same name and kind, the only one there, in place of one that went: what is drawn anew is the same for who looks.
    fn again(&mut self, n: usize, target: &Target) -> Option<(IUIAutomationElement, Seen)> {
        let (name, kind) = self.seer.entries.get(n).map(|e| (e.name.clone(), e.kind)).filter(|e| !e.0.is_empty())?;
        let things = self.seer.gather(target, false).ok()?;
        let mut same = things.iter().filter(|t| t.kind == kind && t.name == name);
        let (one, None) = (same.next()?, same.next()) else { return None };
        let one = self.seer.entries[one.number as usize - 1].one.clone();
        self.seer.entries[n].one = one.clone();
        let seen = Self::seen(&one, target);
        (seen.about.name == name && seen.at.2 > seen.at.0).then_some((one, seen))
    }

    /// What has the keyboard, once that window has it.
    fn focused(&mut self, window: Option<u32>, live: &dyn Fn() -> bool) -> Res<(IUIAutomationElement, Target)> {
        let now = self.on(window, live)?;
        (self.ways.bring)(&now, live)?;
        let one = (self.ways.focused)(&self.seer.uia).ok_or("Nothing there has the keyboard. Press a text box first.")?;
        Ok((one, now))
    }

    /// The box to write in: the one with that `number`. Or, with none, what has the keyboard if that is one, or the last one that was used
    /// in that window, or the only one there. (It may not have the keyboard yet: see `reach`.)
    fn box_there(&mut self, number: Option<u32>, window: Option<u32>, leave: &Leave, live: &dyn Fn() -> bool) -> Res<(IUIAutomationElement, Target)> {
        if let Some(n) = number {
            let (one, seen) = self.at(&At::Control(n), window, leave, live)?;
            return Ok((one, seen.target.ok_or(GONE)?))
        }
        let (one, now) = match self.focused(window, live) {
            Ok(it) => it,
            Err(why) => {
                let now = self.on(window, live)?;
                return self.last_box(&now).map(|own| (own, now)).ok_or(why)
            }
        };
        let seen = Self::seen(&one, &now);
        if seen.password || now.place != Place::Plain || matches!(seen.about.kind, Kind::Edit | Kind::Combo) { return Ok((one, now)) }
        if let Some(own) = self.last_box(&now) { return Ok((own, now)) }
        // (A page is a document that nobody writes in; an editor's takes it.)
        let page = seen.about.kind == Kind::Document && unsafe { one.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId).and_then(|v| v.CurrentIsReadOnly()) }.is_ok_and(|only| only.as_bool());
        if seen.about.kind == Kind::Document && !page { return Ok((one, now)) }
        let boxes: Vec<_> = self.seer.gather(&now, false)?.into_iter().filter(|t| t.kind == Kind::Edit).collect();
        if let [it] = &boxes[..] { return Ok((self.seer.entries[it.number as usize - 1].one.clone(), now)) }
        let on = format!("The keyboard isn't in a text box, but on: {} “{}”.", seen.about.kind.name(), seen.about.name);
        let some: Vec<String> = boxes.iter().filter(|_| leave.tells(&now.app)).take(12).map(|t| t.told()).collect();
        Err(if some.is_empty() { on + " Press the text box first." } else { format!("{on} Say with `number` which one to type in: {}.", some.join("; ")) })
    }

    /// The last one that was used in that window, if it is still seen there.
    fn last_box(&self, now: &Target) -> Option<IUIAutomationElement> {
        self.boxed.clone().filter(|(home, _)| *home == now.handle).map(|b| b.1).filter(|b| { let s = Self::seen(b, now); s.about.kind == Kind::Edit && s.at.2 > s.at.0 })
    }

    /// What a key goes to: what has the keyboard, or the box it has just typed in if the window came back with the keyboard on nothing.
    fn keyed(&mut self, window: Option<u32>, live: &dyn Fn() -> bool) -> Res<(IUIAutomationElement, Target)> {
        let (one, now) = self.focused(window, live)?;
        let on = Self::seen(&one, &now);
        if self.typed.is_empty() || on.password || !matches!(on.about.kind, Kind::Other | Kind::Document) { return Ok((one, now)) }
        let own = self.last_box(&now);
        Ok((own.unwrap_or(one), now))
    }

    /// The keyboard is in it.
    fn has_it(&self, one: &IUIAutomationElement) -> bool { (self.ways.focused)(&self.seer.uia).is_some_and(|there| self.within(there, one)) }

    /// It has the keyboard, as a person gives it: its window in front, and a click on it. (By asking alone, some windows say that it has it
    /// and the keys go nowhere.)
    fn reach(&mut self, one: &IUIAutomationElement, target: &Target, live: &dyn Fn() -> bool) -> Res<()> {
        (self.ways.bring)(target, live)?;
        if self.has_it(one) { return Ok(()) }
        let pressed = self.presses(one, target, live);
        // (What is typed goes after what there is, and not where it was pressed.)
        if pressed && says(one).is_some_and(|holds| !holds.trim().is_empty()) { pointer::held(&[VK_CONTROL], VK_END, live, &mut self.ways.send); }
        if !pressed && !(live() && unsafe { one.SetFocus() }.is_ok()) { return Err("That text box can't be reached: something is over it, or it can't be seen.".into()) }
        std::thread::sleep(HOVERS);
        if self.has_it(one) || unsafe { one.CurrentHasKeyboardFocus() }.is_ok_and(|has| has.as_bool()) { return Ok(()) }
        // (Some hosts of pages say that it is themselves that have it: but never into another box.)
        let on = (self.ways.focused)(&self.seer.uia).map(|there| Self::seen(&there, target));
        if pressed && on.as_ref().is_none_or(|on| !on.password && !matches!(on.about.kind, Kind::Edit | Kind::Combo)) { return Ok(()) }
        Err(on.map_or("The text box didn't take the keyboard.".into(), |on| format!("The text box didn't take the keyboard: it is on {} “{}”.", on.about.kind.name(), on.about.name)))
    }

    /// That box is pressed.
    fn presses(&mut self, one: &IUIAutomationElement, target: &Target, live: &dyn Fn() -> bool) -> bool {
        let Ok(at) = unsafe { one.CurrentBoundingRectangle() }.map(sides) else { return false };
        let to = middle(at, Kind::Edit);
        at.2 > at.0 && at.3 > at.1 && (self.ways.over)(to, target) && self.is_at(one, to) && self.click(to, How::Once, target, live)
    }

    /// All of it in that box. If another window takes the keyboard in the middle, it goes on from the letter it was at.
    fn types(&mut self, text: &str, one: &IUIAutomationElement, target: &Target, live: &dyn Fn() -> bool) -> Res<bool> {
        let mut left = text;
        for _ in 0..3 {
            self.reach(one, target, live)?;
            let Ways { send, has, .. } = &mut self.ways;
            left = pointer::write(left, &|| live() && has(target), send);
            if left.is_empty() || !live() { break }
        }
        Ok(left.is_empty())
    }

    /// The same, and seen that it came: if the box says that it holds what it did, it is pressed and typed in once more.
    fn writes(&mut self, text: &str, one: &IUIAutomationElement, target: &Target, live: &dyn Fn() -> bool) -> Res<bool> {
        let had = says(one);
        if !self.types(text, one, target, live)? { return Ok(false) }
        // (What it had may be what is typed over it; and some don't say what they hold.)
        let Some(had) = had.filter(|had| !had.contains(text)) else { return Ok(true) };
        let came = || {
            let since = Instant::now();
            while live() && since.elapsed() < COMES / 3 {
                if says(one).is_none_or(|now| now != had) { return true }
                std::thread::sleep(Duration::from_millis(40));
            }
            false
        };
        if came() { return Ok(true) }
        if self.presses(one, target, live) && !came() && self.types(text, one, target, live)? && came() { return Ok(true) }
        Err("It was typed, but the text box says that nothing came into it. Look at the window, and try another way.".into())
    }

    /// What is written in that box: as it says itself or, if it doesn't, what was typed.
    fn holds(&self, one: &IUIAutomationElement, seen: &Seen) -> String {
        if seen.password || judge::secret(&seen.about.name) { return String::new() }
        let says = unsafe { one.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId).and_then(|v| v.CurrentValue()) }.map(|v| v.to_string()).unwrap_or_default();
        let says = if says.trim().is_empty() && matches!(seen.about.kind, Kind::Edit | Kind::Document) {
            unsafe { one.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId).and_then(|t| t.DocumentRange()).and_then(|r| r.GetText(4 * HOLDS as i32)) }.map(|v| v.to_string()).unwrap_or_default()
        } else { says };
        if says.trim().is_empty() { self.typed.clone() } else { says }
    }

    /// Whoever is to say yes to it is told what is sent, whole, and to whom. (What can't be shown whole isn't sent.)
    fn sends(&self, seen: &mut Seen, one: &IUIAutomationElement) -> Res<()> {
        let Some(target) = seen.target.clone() else { return Ok(()) };
        let of = Self::seen(one, &target);
        let holds: String = self.holds(one, &of).chars().map(|c| if c.is_control() { ' ' } else { c }).take(2 * HOLDS).collect();
        if holds.trim().chars().count() > HOLDS { return Err("What is written there is too long for the person to be shown it before it is sent. Send it in parts of 800 letters.".into()) }
        seen.about.holds = holds.trim().into();
        seen.about.to = judge::whom(&of.about.name, &desk::title(target.handle));
        Ok(())
    }

    /// What isn't known may be done there with no question.
    fn eased(&self, leave: &Leave, app: &String) -> bool { leave.free || self.eased.contains(app) }

    fn weigh(&mut self, tool: &Tool, leave: &Leave, live: &dyn Fn() -> bool) -> Res<(Verdict, Seen)> {
        let none = |app: &str| Seen { about: About { app: app.into(), ..About::default() }, password: false, at: Sides::default(), target: None };
        let (window, act) = match tool {
            Tool::Windows => return Ok((Verdict::Go, none(""))),
            Tool::Open(name, monitor) => { desk::screen(*monitor)?; return Ok((Verdict::Go, none(name))) }
            Tool::Place(n, spot, monitor) => {
                desk::screen(*monitor)?;
                let (h, pid) = *(*n as usize).checked_sub(1).and_then(|n| self.windows.get(n)).ok_or("There is no window with that number. Ask for the windows.")?;
                if wins::pid_of(HWND(h as _)) != pid { return Err("That window is no longer there. Ask for the windows.".into()) }
                let target = (self.ways.target)(HWND(h as _))?;
                if *spot != Spot::Minimise { self.current = Some((h, pid)); }
                // (Where it is is no part of what is asked: it is being moved.)
                return Ok((Verdict::Go, whole(target)))
            }
            Tool::In(window, act) => (*window, act),
            _ => return Err("There is no such tool.".into()),
        };
        Ok(match act {
            // (Words may be waited for with no window yet.)
            Act::Until(..) if window.is_none() => (Verdict::Go, self.on(None, live).map_or_else(|_| none(""), whole)),
            Act::Look | Act::Controls | Act::Find(_) | Act::Until(..) => (Verdict::Go, whole(self.on(window, live)?)),
            Act::Touch(at, how, what) => {
                let (_, mut seen) = self.at(at, window, leave, live)?;
                let About { kind, name, app, .. } = &seen.about;
                let place = seen.target.as_ref().map_or(Place::Commands, |t| t.place);
                let verdict = judge::touch(*how, *kind, name, what, seen.password, place, self.eased(leave, app));
                if verdict == Verdict::Ask && (judge::sends(name) || judge::sends(what)) && let Some(one) = self.written.clone() { self.sends(&mut seen, &one)?; }
                (verdict, seen)
            }
            Act::Drag(from, to, what) => {
                let (_, one) = self.at(from, window, leave, live)?;
                let (_, two) = self.at(to, window, leave, live)?;
                let place = one.target.as_ref().map_or(Place::Commands, |t| t.place);
                let verdict = judge::drag((one.about.kind, &one.about.name, one.password), (two.about.kind, &two.about.name, two.password), what, place, self.eased(leave, &one.about.app));
                let mut seen = one;
                seen.about.to = two.about.name;
                (verdict, seen)
            }
            Act::Type(text, number) => {
                if number.is_none() && pointer::letter(text).is_some() {
                    let (one, now) = self.focused(window, live)?;
                    let seen = Self::seen(&one, &now);
                    if seen.about.kind == Kind::Document && now.place == Place::Plain && !seen.password || judge::letter(seen.about.kind, &seen.about.name, seen.password, now.place) { return Ok((Verdict::Go, seen)) }
                }
                let (one, now) = self.box_there(*number, window, leave, live)?;
                let mut seen = Self::seen(&one, &now);
                let lines = text.contains('\n') && !unsafe { one.CurrentAriaProperties() }.is_ok_and(|p| p.to_string().contains("multiline=true"));
                let verdict = judge::write(seen.about.kind, &seen.about.name, seen.password, now.place, lines);
                if verdict != Verdict::Never { seen.about.to = judge::whom(&seen.about.name, &desk::title(now.handle)); }
                // (That very text, and to them: what comes before the question of sending it needs none of its own.)
                if verdict == Verdict::Go && judge::said(&leave.order, text) && judge::said(&leave.order, &seen.about.to) && !self.eased.contains(&now.app) { self.eased.push(now.app); }
                (verdict, seen)
            }
            Act::Key(key) => {
                let (one, now) = self.keyed(window, live)?;
                let mut seen = Self::seen(&one, &now);
                let holds = self.holds(&one, &seen);
                let looking = self.looking.as_ref().is_some_and(|l| *l == see::who(&one));
                let verdict = judge::key(*key, seen.about.kind, &seen.about.name, seen.password, now.place, &holds, looking, self.eased(leave, &now.app));
                if *key == Key::Enter && verdict == Verdict::Ask { self.sends(&mut seen, &one)?; }
                (verdict, seen)
            }
            Act::Chord(chord) => {
                let (one, now) = self.focused(window, live)?;
                let seen = Self::seen(&one, &now);
                let own = self.copied.is_some_and(|c| c == unsafe { GetClipboardSequenceNumber() });
                (judge::chord(*chord, seen.about.kind, &seen.about.name, seen.password, now.place, own), seen)
            }
            Act::Scroll(_, control) => match control {
                Some(n) => {
                    let (_, seen) = self.at(&At::Control(*n), window, leave, live)?;
                    (judge::scroll(seen.about.kind, &seen.about.name, seen.password, self.eased(leave, &seen.about.app)), seen)
                }
                None => (Verdict::Go, whole(self.on(window, live)?)),
            },
        })
    }

    /// Where on the desktop a step is going to be seen. None: it touches nothing.
    fn place(&self, act: &Act, was: &Seen) -> Option<POINT> {
        let (kind, target) = (was.about.kind, was.target.as_ref()?);
        match act {
            Act::Touch(At::Point(x, y), ..) | Act::Drag(At::Point(x, y), ..) => Some(point(target.rect, *x, *y)),
            Act::Touch(at, ..) | Act::Drag(at, ..) => {
                let (l, t, r, b) = was.at;
                if r <= l || b <= t { return None }
                let to = middle(was.at, kind);
                if !matches!(kind, Kind::Edit | Kind::Document) && let At::Control(n) = at && let Some(entry) = self.seer.entries.get(*n as usize - 1) {
                    // (One that has none says so, and leaves the corner of the screen in it.)
                    let mut own = POINT::default();
                    if unsafe { entry.one.GetClickablePoint(&mut own) }.is_ok_and(|has| has.as_bool()) && (l..r).contains(&own.x) && (t..b).contains(&own.y) { return Some(own) }
                }
                Some(to)
            }
            Act::Type(..) | Act::Key(_) | Act::Chord(_) => Some(was.at).filter(|(l, t, r, b)| r > l && b > t).map(|at| middle(at, Kind::Edit)),
            Act::Scroll(_, control) => Some(middle(if control.is_some() { was.at } else { target.rect }, Kind::Other)),
            _ => None,
        }
    }

    fn go(&mut self, tool: &Tool, leave: &Leave, live: &dyn Fn() -> bool) -> Res<Outcome> {
        let came = self.steps(tool, leave, live);
        // (Cut short with the pointer lent: they have it back all the same.)
        if came.is_err() && !matches!(tool, Tool::In(_, act) if act.sees()) { self.returns(); }
        came
    }

    fn steps(&mut self, tool: &Tool, leave: &Leave, live: &dyn Fn() -> bool) -> Res<Outcome> {
        let (weighed, was, thought) = self.weighed.take().filter(|w| w.0 == *tool).ok_or(GONE)?;
        if !live() { return Err(GONE.into()) }
        let act = match tool {
            Tool::Windows => return Ok(desk::told(&mut self.windows, leave).as_str().into()),
            Tool::Open(name, monitor) => {
                let mut target = desk::open(name, live)?;
                if let Some(n) = monitor && desk::monitor(target.handle) != usize::from(*n) {
                    desk::put(&target, Spot::Move, Some(*n), live)?;
                    target = (self.ways.target)(HWND(target.handle as _))?;
                }
                self.current = Some((target.handle, target.pid));
                self.typed.clear();
                return Ok(format!("It is there: {}, on monitor {}, in front.", self.names(&target, leave), desk::monitor(target.handle)).as_str().into())
            }
            Tool::Place(_, spot, monitor) => {
                let target = was.target.ok_or(GONE)?;
                desk::put(&target, *spot, *monitor, live)?;
                self.picture = None;
                return Ok(format!("Done: {}, on monitor {}.", self.names(&target, leave), desk::monitor(target.handle)).as_str().into())
            }
            Tool::In(_, act) => act,
            _ => return Err(GONE.into()),
        };
        if act.sees() { return self.see(act, &weighed, &was, leave, live) }
        // First our own arrow goes there, for whoever looks. Nothing is touched yet, and all there is to look at is looked at after this.
        if let Some(at) = self.place(act, &was) {
            let mouse = matches!(act, Act::Touch(..) | Act::Drag(..) | Act::Scroll(..));
            let (since, mut lasts, from) = (Instant::now(), show(Shown::To((at.x, at.y))), (self.ways.here)());
            if mouse && lasts.is_zero() { lasts = route::lasts((from.x as f32, from.y as f32), (at.x as f32, at.y as f32)); }
            if mouse && let Some(target) = &was.target { (self.ways.bring)(target, live)?; }
            while live() && since.elapsed() < lasts { std::thread::sleep(Duration::from_millis(10)); }
            if mouse && !(self.ways.free)() { return Err(GONE.into()) }
            // (At a point, what shows under the pointer has a moment to before it is judged.)
            if matches!(act, Act::Touch(At::Point(..), ..) | Act::Drag(..)) && !self.borrows(at, HOVERS, live) { return Err(GONE.into()) }
        }
        if !live() { return Err(GONE.into()) }
        // (Said yes to one, and another came to its place, or something else is written in it: it isn't done.)
        let (verdict, now) = self.weigh(&weighed, leave, live)?;
        let still = matches!(act, Act::Touch(At::Point(..), ..) | Act::Drag(At::Point(..), ..));
        // (A point that needs no yes may have another thing on it once the pointer is there, as a player's controls: it is that one
        // that has just been judged.)
        let shown = still && (verdict, thought) == (Verdict::Go, Verdict::Go) && was.target == now.target;
        if !shown && (verdict != thought || !was.same(&now, still)) {
            let name = &now.about.name;
            return Err(if still && was.target == now.target && leave.tells(&now.about.app) && !name.is_empty() { format!("With the pointer there, what is there is “{name}”. Nothing was pressed: press that by its name if it is what you want.") } else { GONE.into() })
        }
        let target = now.target.clone().ok_or(GONE)?;
        if matches!(act, Act::Type(..) | Act::Key(_) | Act::Chord(_)) { show(Shown::Types); }
        let did = self.does(act, &now, &target, leave, live);
        if !matches!(act, Act::Touch(_, How::Rest, _)) || self.lent.is_some_and(|l| l.rests.is_none()) { self.returns(); }
        let (done, typed) = did?;
        if done && matches!(act, Act::Touch(_, How::Once | How::Twice | How::Right, _)) { show(Shown::Click); }
        self.typed = typed;
        let since = Instant::now();
        while live() && since.elapsed() < SETTLE { std::thread::sleep(Duration::from_millis(20)); }
        self.after(act);
        if !done { return Err("It couldn't be done.".into()) }
        Ok(self.came(act, &target, leave, live))
    }

    /// The step itself, and what is typed so far where it writes.
    fn does(&mut self, act: &Act, now: &Seen, target: &Target, leave: &Leave, live: &dyn Fn() -> bool) -> Res<(bool, String)> {
        let window = Some(self.number(target));
        let on_it = |ways: &Ways| live() && (ways.has)(target);
        Ok((match act {
            Act::Touch(at, how, _) => {
                let (one, _) = self.at(at, window, leave, live)?;
                let point = self.place(act, now).ok_or(GONE)?;
                let (known, kind) = (!matches!(at, At::Point(..)), now.about.kind);
                // (As a hand would, where the pointer falls on that very control; else by what the control itself offers.)
                let mut hits = (self.ways.over)(point, target);
                if hits && known && !self.is_at(&one, point) {
                    // (It may come only with the pointer there.)
                    hits = self.borrows(point, HOVERS, live) && self.is_at(&one, point);
                }
                if *how == How::Once && kind == Kind::Edit { self.boxed = Some((target.handle, one.clone())); }
                match how {
                    How::Once if known && matches!(kind, Kind::Edit | Kind::Document) => {
                        if hits { self.click(point, *how, target, live) } else { live() && unsafe { one.SetFocus() }.is_ok() }
                    }
                    How::Once if known => hits && self.click(point, *how, target, live) || press(&one, kind, live),
                    _ if hits => self.click(point, *how, target, live),
                    How::Rest => true,
                    _ => return Err("Something is over it.".into()),
                }
            }
            Act::Drag(from, to, _) => {
                let ((_, one), (_, two)) = (self.at(from, window, leave, live)?, self.at(to, window, leave, live)?);
                let of = |at: &At, seen: &Seen| if let At::Point(x, y) = at { point(target.rect, *x, *y) } else { middle(seen.at, Kind::Other) };
                let (from, to) = (of(from, &one), of(to, &two));
                show(Shown::To((to.x, to.y)));
                let Ways { send, over, free, has, .. } = &mut self.ways;
                let done = free() && over(to, target) && pointer::drag(from, to, &|at| over(at, target), &|| live() && has(target), send);
                if let Some(lent) = &mut self.lent { lent.at = (self.ways.here)(); }
                done
            }
            Act::Type(text, number) => {
                let Ways { send, has, .. } = &mut self.ways;
                if number.is_none() && !matches!(now.about.kind, Kind::Edit | Kind::Combo) && (now.about.kind != Kind::Document || *text == text.to_lowercase()) && let Some(key) = pointer::letter(text) { return Ok((pointer::held(&[], key, &|| live() && has(target), send), String::new())) }
                let (one, _) = self.box_there(*number, window, leave, live)?;
                (self.written, self.boxed) = (Some(one.clone()), Some((target.handle, one.clone())));
                let done = self.writes(text, &one, target, live)?;
                return Ok((done, format!("{}{text}", self.typed)))
            }
            Act::Key(key) => {
                let (one, _) = self.keyed(window, live)?;
                if Self::seen(&one, target).about.kind == Kind::Edit { self.reach(&one, target, live)?; }
                (self.ways.free)() && on_it(&self.ways) && (self.ways.send)(&[pointer::tap(pointer::code(*key), 0, false), pointer::tap(pointer::code(*key), 0, true)])
            }
            Act::Chord(chord) => {
                let (mods, key) = pointer::shortcut(*chord);
                self.looking = (self.ways.focused)(&self.seer.uia).map(|one| see::who(&one));
                self.copied = self.copied.filter(|_| *chord != Chord::Copy && *chord != Chord::Cut);
                let before = unsafe { GetClipboardSequenceNumber() };
                let Ways { send, has, free, .. } = &mut self.ways;
                let done = free() && pointer::held(mods, key, &|| live() && has(target), send);
                if done && matches!(chord, Chord::Copy | Chord::Cut) {
                    let since = Instant::now();
                    while live() && since.elapsed() < SETTLE && unsafe { GetClipboardSequenceNumber() } == before { std::thread::sleep(Duration::from_millis(20)); }
                    // (Some write it in several goes.)
                    std::thread::sleep(Duration::from_millis(60));
                    self.copied = Some(unsafe { GetClipboardSequenceNumber() }).filter(|now| *now != before);
                }
                done
            }
            Act::Scroll(by, _) => {
                let at = self.place(act, now).ok_or(GONE)?;
                (self.ways.over)(at, target) && on_it(&self.ways) && self.borrows(at, TAKES, live) && pointer::wheel(*by, live, &mut self.ways.send)
            }
            _ => false,
        }, String::new()))
    }

    fn click(&mut self, at: POINT, how: How, target: &Target, live: &dyn Fn() -> bool) -> bool {
        if !self.borrows(at, TAKES, live) { return false }
        let Ways { send, over, has, .. } = &mut self.ways;
        let done = pointer::click(at, how, &|at| over(at, target), &|| live() && has(target), send);
        // (Where it was asked to rest it stays, until the next thing is done.)
        if let Some(lent) = &mut self.lent && done && how == How::Rest { lent.rests = Some(Instant::now()); } else { self.returns(); }
        done
    }

    /// What is at that point is that control, or something in it.
    fn is_at(&self, one: &IUIAutomationElement, at: POINT) -> bool { unsafe { self.seer.uia.ElementFromPoint(at) }.is_ok_and(|there| self.within(there, one)) }

    /// It is that control, or something in it.
    fn within(&self, mut there: IUIAutomationElement, one: &IUIAutomationElement) -> bool {
        let who = see::who(one);
        let Ok(walks) = (unsafe { self.seer.uia.RawViewWalker() }) else { return false };
        for _ in 0..12 {
            if see::who(&there) == who { return true }
            let Ok(up) = (unsafe { walks.GetParentElement(&there) }) else { return false };
            there = up;
        }
        false
    }

    /// Once what came of a shortcut is there: the box it opened is one to look for something.
    fn after(&mut self, act: &Act) {
        let before = self.looking.take();
        if !matches!(act, Act::Chord(Chord::Search | Chord::Find | Chord::Address)) {
            if matches!(act, Act::Type(..) | Act::Key(_)) { self.looking = before; }
            return
        }
        self.looking = (self.ways.focused)(&self.seer.uia).map(|one| see::who(&one)).filter(|now| before.as_ref() != Some(now));
    }

    /// What is told of a step that was done: what is in front if it is another, what changed where it was, and what the box it typed in
    /// holds. If nothing changed that it says, a picture has it, if it may be seen.
    fn came(&mut self, act: &Act, target: &Target, leave: &Leave, live: &dyn Fn() -> bool) -> Outcome {
        if leave.more { return "Done.".into() }
        let mut told = String::from("Done.");
        let Ok(now) = self.on(None, live) else { return format!("{told} Its window is no longer there.").as_str().into() };
        if now.handle != target.handle { told += &format!(" Now in front: {}.", self.names(&now, leave)); }
        if !leave.tells(&now.app) { return told.as_str().into() }
        let news = self.seer.news(&now);
        if !news.is_empty() { told += &format!("\n{news}"); }
        if matches!(act, Act::Type(..)) && let Some(one) = self.written.clone() {
            let holds: String = clean(&self.holds(&one, &Self::seen(&one, &now)));
            if !holds.is_empty() { told += &format!("\nThe text box says now: “{holds}”."); }
        }
        let mut out: Outcome = told.as_str().into();
        if (news.is_empty() || news.starts_with(see::SAME)) && !matches!(act, Act::Type(..)) && leave.shows(&now.app) && let Some(picture) = see::picture(&now, false) {
            out.text += "\nThis is how it looks now.";
            out.picture = Some(base64(&picture));
            self.picture = Some(now);
        }
        out
    }

    /// What only looks. (To see it, the app is what was asked about: another in front now isn't shown for it.)
    fn see(&mut self, act: &Act, tool: &Tool, was: &Seen, leave: &Leave, live: &dyn Fn() -> bool) -> Res<Outcome> {
        if let Act::Until(words, long) = act {
            let (since, Tool::In(window, _)) = (Instant::now(), tool) else { return Err(GONE.into()) };
            loop {
                let target = self.on(*window, live);
                let there = target.as_ref().is_ok_and(|t| has(&desk::title(t.handle), words) || self.seer.gather(t, true).is_ok_and(|all| all.iter().any(|t| has(&t.name, words))));
                if there {
                    let news = target.ok().filter(|t| !leave.more && leave.tells(&t.app)).map(|t| self.seer.news(&t)).unwrap_or_default();
                    return Ok(format!("It is there.\n{news}").trim_end().into())
                }
                if window.is_none() && desk::each(|h| wins::is_app_window(h) && has(&desk::title(h.0 as isize), words)).into_iter().any(|h| (self.ways.target)(HWND(h as _)).is_ok()) { return Ok("It is there, in the title of a window.".into()) }
                if !live() { return Err(GONE.into()) }
                if since.elapsed() >= *long { return Err(format!("“{words}” didn't come in {} seconds.", long.as_secs())) }
                std::thread::sleep(Duration::from_millis(200));
            }
        }
        let (_, now) = self.weigh(tool, leave, live)?;
        let target = now.target.ok_or(GONE)?;
        if now.about.app != was.about.app { return Err(GONE.into()) }
        let names = self.names(&target, leave);
        Ok(match act {
            Act::Look => {
                // (With what can be pressed in a list, that is what to go by.)
                let marks = !self.seer.knows(target.handle) && self.seer.ready(&target, false, live).map_or(true, |all| all.len() <= 4);
                let picture = see::picture(&target, marks).ok_or("That window doesn't let itself be seen.")?;
                let out = Outcome { text: format!("A picture of {names}.{}", if marks { " Its marks are thousandths, for click." } else { "" }), picture: Some(base64(&picture)) };
                self.picture = Some(target);
                out
            }
            Act::Find(words) => format!("In {names}:\n{}", self.seer.find(&target, words, live)?).as_str().into(),
            _ => format!("In {names}:\n{}", self.seer.list(&target, live)?).as_str().into(),
        })
    }
}

/// What a box says that it holds, to see whether it changes. (A password's isn't asked.)
fn says(one: &IUIAutomationElement) -> Option<String> {
    unsafe {
        if one.CurrentIsPassword().map_or(true, |p| p.as_bool()) { return None }
        let value = one.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId).and_then(|v| v.CurrentValue()).map(|v| v.to_string());
        let text = one.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId).and_then(|t| t.DocumentRange()).and_then(|r| r.GetText(8 * HOLDS as i32)).map(|v| v.to_string());
        if value.is_err() && text.is_err() { None } else { Some(format!("{}\n{}", value.unwrap_or_default(), text.unwrap_or_default())) }
    }
}

/// By what the control itself offers, with no pointer.
fn press(one: &IUIAutomationElement, kind: Kind, live: &dyn Fn() -> bool) -> bool {
    unsafe {
        // (One press on what is in a list chooses it: what it does by itself there is to open.)
        if kind == Kind::Item && let Ok(p) = one.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId) { return live() && p.Select().is_ok() }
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

fn point((l, t, r, b): Sides, x: u16, y: u16) -> POINT {
    let along = |from: i32, to: i32, n: u16| from + ((to - from - 1) * i32::from(n)) / 1000;
    POINT { x: along(l, r, x), y: along(t, b, y) }
}

#[cfg(test)]
mod tests;
