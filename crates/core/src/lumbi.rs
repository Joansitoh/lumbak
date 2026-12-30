//! What Lumbi may do, and until when. A task owns one ticket, which stopping revokes. Nothing a worker, a model or a page
//! sends back can start a task or approve a step.
pub mod alive;
pub mod gesture;
pub mod route;
pub mod chats;
pub mod guest;
pub mod here;
pub mod job;
pub mod judge;
pub mod live;
mod makers;
mod orders;
pub mod seen;
pub mod spoken;
mod tools;
pub mod wire;
pub use makers::{Form, MAKERS, Maker, SOON, Speaks, Way};
pub use tools::{Asked, EXPECTS, Step, asked, answer, brief, skills, told};
pub use orders::{Action, App, Level, Page, Switch, parse};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant};

/// How many steps a task may take, and how long: one order of the person's, or what a model does for them.
pub const STEPS: u8 = 80;
const LIMIT: Duration = Duration::from_secs(60);
/// How long the person has to say an order once it listens: the microphone doesn't stay open for longer.
const SAYING: Duration = Duration::from_secs(12);
const LONG: Duration = Duration::from_secs(900);
/// How long a conversation by voice stays open with nobody saying anything: who hears it may charge for that.
const QUIET: Duration = Duration::from_secs(90);

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Phase {
    #[default]
    Idle, Listening, Thinking, Acting, Asking, Paused, Done, Failed, Stopped,
}

impl Phase {
    pub fn busy(self) -> bool {
        matches!(self, Self::Listening | Self::Thinking | Self::Acting | Self::Asking)
    }
}

/// Clones go to the workers, who look at it after each wait and right before each thing they do to the PC. It is one flag
/// and a clock: whoever stops waits for nobody.
#[derive(Clone)]
pub struct Ticket {
    revoked: Arc<AtomicBool>,
    until: Instant,
    /// What it is for. None: it is to think with, and allows nothing.
    tool: Option<Arc<Tool>>,
    acting: bool,
}

impl Ticket {
    /// That very thing may be done now.
    pub fn allows(&self, tool: &Tool) -> bool { self.acting && self.tool.as_deref() == Some(tool) && self.live() }

    pub fn live(&self) -> bool {
        !self.revoked.load(Ordering::Acquire) && Instant::now() < self.until
    }

    /// From any thread: nothing more is done with it, and the task hears of it by `Task::expire`.
    pub fn revoke(&self) { self.revoked.store(true, Ordering::Release); }
}

#[derive(Default)]
pub struct Task {
    phase: Phase,
    step: u8,
    ticket: Option<Ticket>,
}

impl Drop for Task {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Task {
    pub fn phase(&self) -> Phase { self.phase }
    pub fn step(&self) -> u8 { self.step }

    /// Another task, in place of the one there was.
    pub fn start(&mut self, listen: bool) -> Ticket {
        self.stop();
        self.step = 0;
        self.phase = if listen { Phase::Listening } else { Phase::Thinking };
        self.issue(Instant::now() + if listen { SAYING } else { LIMIT }, None)
    }

    /// In a conversation by voice, the turn of whoever wants to say something: the same as listening, for longer.
    pub fn converse(&mut self) -> Ticket {
        self.stop();
        self.step = 0;
        self.phase = Phase::Listening;
        self.issue(Instant::now() + QUIET, None)
    }

    /// The model takes it from here, which takes longer.
    pub fn lengthen(&mut self, t: &Ticket) -> Option<Ticket> {
        if !self.accepts(t) || self.phase != Phase::Thinking { return None }
        self.end(Phase::Thinking);
        Some(self.issue(Instant::now() + LONG, None))
    }

    /// One that was paused goes on, only by the person's word: with the steps it had left.
    pub fn resume(&mut self) -> Option<Ticket> {
        if self.phase != Phase::Paused { return None }
        self.phase = Phase::Thinking;
        Some(self.issue(Instant::now() + LONG, None))
    }

    fn issue(&mut self, until: Instant, tool: Option<Arc<Tool>>) -> Ticket {
        let ticket = Ticket { revoked: Arc::new(AtomicBool::new(false)), until, tool, acting: self.phase == Phase::Acting };
        self.ticket = Some(ticket.clone());
        ticket
    }

    fn end(&mut self, phase: Phase) {
        if let Some(t) = self.ticket.take() {
            t.revoke();
        }
        self.phase = phase;
    }

    pub fn stop(&mut self) { self.end(Phase::Stopped); }

    /// The person took the mouse or the keyboard: what was being done isn't any more.
    pub fn interrupt(&mut self) {
        if matches!(self.phase, Phase::Thinking | Phase::Acting) { self.end(Phase::Paused); }
    }

    pub fn accepts(&self, t: &Ticket) -> bool {
        self.ticket.as_ref().is_some_and(|own| Arc::ptr_eq(&own.revoked, &t.revoked)) && t.live()
    }

    /// Its time ended, or another thread revoked it.
    pub fn expire(&mut self) {
        if self.ticket.as_ref().is_some_and(|t| !t.live()) { self.stop(); }
    }

    /// What comes next. The ticket it was thought with ends here, also if the person is to be asked first.
    pub fn propose(&mut self, t: &Ticket, tool: Tool, asks: bool) -> Option<Ticket> {
        if !self.accepts(t) || self.phase != Phase::Thinking { return None }
        if self.step >= STEPS || !tool.allowed() {
            self.stop();
            return None;
        }
        self.step += 1;
        self.end(if asks { Phase::Asking } else { Phase::Acting });
        Some(self.issue(t.until, Some(Arc::new(tool))))
    }

    /// Only from the person's own click on the panel's key. The ticket that asked can't be used again.
    pub fn approve(&mut self, t: &Ticket) -> Option<Ticket> {
        if self.phase != Phase::Asking || !self.accepts(t) { return None }
        self.end(Phase::Acting);
        Some(self.issue(t.until, t.tool.clone()))
    }

    /// The step is done, or the person answered: the model thinks of the next one.
    pub fn again(&mut self, t: &Ticket) -> Option<Ticket> {
        if !self.accepts(t) || !matches!(self.phase, Phase::Acting | Phase::Asking) { return None }
        self.end(Phase::Thinking);
        Some(self.issue(t.until, None))
    }

    pub fn finish(&mut self, t: &Ticket, ok: bool) {
        if self.accepts(t) && matches!(self.phase, Phase::Acting | Phase::Thinking) {
            self.end(if ok { Phase::Done } else { Phase::Failed });
        }
    }
}

/// All there is that can be done. No command line, file nor address, and no way to approve: what isn't here can't be asked
/// for. (With no `Debug`: it has the person's words.)
#[derive(Clone, PartialEq)]
pub enum Tool {
    Local(Action),
    Wait(Duration), Ask(String),
    /// The monitors, and the windows there are.
    Windows,
    /// That app with its window there, in front: on that monitor, if one is said.
    Open(String, Option<u8>),
    /// The window with that number, on that monitor.
    Place(u32, Spot, Option<u8>),
    /// In the window with that number or, with none, in the one it is on.
    In(Option<u32>, Act),
}

/// What is done in a window, or seen of it.
#[derive(Clone, PartialEq)]
pub enum Act {
    /// A picture of it; what can be pressed in it; what has those words; and whether they come to it in that long.
    Look, Controls, Find(String), Until(String, Duration),
    /// With the pointer, there. The words are what it is for, as whoever thinks says it.
    Touch(At, How, String), Drag(At, At, String),
    Type(String, Option<u32>), Key(Key), Chord(Chord),
    /// So many turns of the wheel, over that control if one is said.
    Scroll(i8, Option<u32>),
}

impl Act {
    /// It only looks: nothing of the window changes by it.
    pub fn sees(&self) -> bool { matches!(self, Self::Look | Self::Controls | Self::Find(_) | Self::Until(..)) }
}

/// The control with that number in the last list, the one with that name, or a point in thousandths of the last picture.
#[derive(Clone, PartialEq)]
pub enum At { Control(u32), Named(String), Point(u16, u16) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How { Once, Twice, Right, /** The pointer is only left there. */ Rest }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key { Tab, Enter, Escape, Up, Down, Left, Right, Backspace, Delete, PageUp, PageDown, Home, End }

/// The shortcuts there are. No other can be asked for: none has the Windows key, nor closes, runs or leaves anything.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Chord { All, Copy, Cut, /** Only of what it copied itself. */ Paste, Undo, Find, /** The app's own, by Ctrl+K. */ Search, Address, NewTab, NextTab, PreviousTab, Back, Forward, ZoomIn, ZoomOut }

/// Where a window goes: the four halves are of a monitor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spot { Front, Move, Left, Right, Top, Bottom, Maximise, Restore, Minimise }

/// The longest thing typed in one go, and said.
pub const TYPED: usize = 1000;
pub const SAID: usize = 600;

impl Tool {
    pub fn allowed(&self) -> bool {
        // (No tab in what is typed: that is a key, which is weighed by itself. A line's end is a new line, and never Enter alone.)
        let plain = |s: &str, most| !s.trim().is_empty() && s.len() <= most && !s.chars().any(char::is_control);
        let at = |at: &At| match at { At::Control(n) => *n > 0, At::Named(name) => plain(name, 200), At::Point(x, y) => *x <= 1000 && *y <= 1000 };
        match self {
            Self::Local(action) => action.valid(),
            Self::Wait(d) => !d.is_zero() && *d <= Duration::from_secs(3),
            Self::Ask(s) => plain(s, SAID),
            Self::Windows => true,
            Self::Open(name, _) => Action::App(App::Open, name.clone()).valid(),
            Self::Place(n, ..) => *n > 0,
            Self::In(_, act) => match act {
                Act::Look | Act::Controls | Act::Key(_) | Act::Chord(_) => true,
                Act::Find(s) => plain(s, 200),
                Act::Until(s, d) => plain(s, SAID) && *d <= Duration::from_secs(20),
                Act::Touch(to, _, what) => at(to) && (what.is_empty() || plain(what, SAID)),
                Act::Drag(from, to, what) => at(from) && at(to) && plain(what, SAID),
                Act::Type(s, _) => s.len() <= TYPED && plain(&s.replace('\n', " "), TYPED),
                Act::Scroll(n, _) => (1..=10).contains(&n.unsigned_abs()),
            },
        }
    }

    /// Of an order done on the PC: the person is asked before it. Their own words are enough for all but closing an app, which
    /// may have something unsaved; a model's aren't for what leaves the PC, cuts it off or shuts it.
    pub fn asks(action: &Action, by_model: bool) -> bool {
        match action {
            Action::App(App::Close, _) => true,
            Action::Web(_) | Action::Lock | Action::Switch(Switch::Wifi | Switch::Bluetooth, _) => by_model,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests;
