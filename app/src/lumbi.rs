//! Lumbi's one task, whichever bar its panel is on. What takes time goes to a worker, which has a ticket and leaves word;
//! closing the panel, another order or a stop revokes the ticket and lets go of the worker. So stopping waits for nobody.
use crate::{Apps, Bar, Event, Hit, Kind, Painter, Panel, Result, Timer, Widget, say};
use lumbak_core::field::Field;
use lumbak_core::lumbi::{Action, App, Level, Phase, Task, Ticket, Tool, parse};
use lumbak_platform::lumbi::{self as pc, Done};
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::{GetCurrentInputMessageSource, IMO_HARDWARE, INPUT_MESSAGE_SOURCE};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, MSG, SetTimer, WM_APP, WM_KEYUP, WM_LBUTTONUP, WM_TIMER};

pub const PANEL: Panel = Panel::Widget(Widget::Lumbi);
/// A worker left word.
const CAME: u32 = WM_APP + 88;
/// The most that is typed, in bytes.
const LONG: usize = 1000;
/// How long the trial lasts, in seconds.
pub const TRIAL: f32 = 25.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Button { Send, Stop, Approve, Field }

enum Reply { Found(Option<pc::Window>), Ran(Done), Pasted(Option<String>) }

/// (With no `Debug`: it has what was typed and answered.)
pub struct Lumbi {
    pub task: Task,
    pub field: Field,
    /// What is told under the head: an answer, or what is asked.
    pub answer: String,
    /// What it is doing, if there is more to say of it than how it is.
    pub doing: Option<String>,
    /// What the panel says is of so many changes ago.
    pub revision: usize,
    pub demo: bool,
    /// It does things on this PC. Else (a trial) it only says so.
    real: bool,
    enabled: bool,
    /// The bar its panel is on.
    owner: Option<HWND>,
    ticket: Option<Ticket>,
    /// The question the button went down on.
    pressed: Option<Ticket>,
    action: Option<Action>,
    /// The window a question to close is about.
    window: Option<pc::Window>,
    waiting: Option<Receiver<Reply>>,
    timer: usize,
    second: usize,
}

impl Lumbi {
    pub fn new(real: bool, demo: bool) -> Self {
        Self {
            task: Task::default(), field: Field::long(LONG), answer: String::new(), doing: None, revision: 0, demo, real, enabled: false, owner: None, ticket: None, pressed: None, action: None,
            window: None, waiting: None, timer: 0, second: 0,
        }
    }

    /// Nothing of the last order is left but how it ended.
    fn clear(&mut self) {
        (self.waiting, self.pressed, self.ticket, self.action, self.window) = (None, None, None, None, None);
        self.answer.clear();
        self.doing = None;
        self.revision += 1;
    }

    /// Now, and before anything else is looked at: the ticket every worker has is worth nothing from here on.
    fn stop(&mut self) {
        self.task.stop();
        self.clear();
    }

    /// The panel is to open on that bar.
    pub fn open(&mut self, bar: &mut Bar, painter: &Painter) -> Result<()> {
        self.stop();
        self.field.clear();
        self.task = Task::default();
        self.owner = Some(bar.screen.input());
        if self.real {
            // (So that the first order to open one doesn't wait for the list.)
            _ = std::thread::Builder::new().spawn(|| _ = pc::apps());
        }
        bar.lumbi_panel(self, painter)
    }

    /// At the end of each turn of the loop: the bars show how it is.
    pub fn show(&mut self, bars: &mut [Bar], painter: &Painter, enabled: bool) -> Result<()> {
        if std::mem::replace(&mut self.enabled, enabled) && !enabled { pc::forget_apps(); } else if !enabled { return Ok(()) }
        if self.real && !lumbak_platform::awake::now() && self.task.phase().busy() { self.stop(); }
        if let Some(h) = self.owner && (!enabled || !bars.iter().any(|b| b.screen.input() == h && b.opened() == Some(PANEL))) {
            self.stop();
            self.field.clear();
            self.owner = None;
            self.task = Task::default();
        }
        // (Only while something goes on: a task has an end.)
        let clock = self.demo || self.task.phase().busy();
        if clock != (self.timer != 0) {
            if clock {
                self.timer = unsafe { SetTimer(None, 0, if self.demo { 1000 } else { 250 }, None) };
                if self.timer == 0 { self.stop(); }
            } else {
                unsafe { _ = KillTimer(None, self.timer) };
                self.timer = 0;
            }
        }
        bars.iter_mut().try_for_each(|bar| bar.lumbi(self, painter, enabled))
    }

    /// On a worker, whose word is heard only while it is waited for.
    fn work(&mut self, job: impl FnOnce() -> Reply + Send + 'static) {
        let (send, receive) = mpsc::sync_channel(1);
        self.waiting = Some(receive);
        if std::thread::Builder::new().spawn(move || {
            if send.send(job()).is_ok() { crate::post(CAME); }
        }).is_err() { self.stop(); }
    }

    fn finish(&mut self, done: Done) {
        if let Some(ticket) = &self.ticket { self.task.finish(ticket, done == Done::Yes); }
        self.clear();
        self.answer = match done {
            Done::Yes => String::new(),
            Done::No => say("I couldn't do that.", "No he podido hacerlo.").into(),
            Done::NoApp => say("I can't find that app.", "No encuentro esa aplicación.").into(),
        };
    }

    fn propose(&mut self, action: Action) {
        let asks = Tool::asks(&action, false);
        let Some(t) = self.ticket.as_ref().and_then(|t| self.task.propose(t, Tool::Local(action.clone()), asks)) else { self.stop(); return };
        if let Action::App(App::Close, name) = &action {
            let name = self.window.as_ref().map_or(name, |w| &w.name);
            self.answer = say(format!("Close {name}? Anything unsaved there may be lost."), format!("¿Cerrar {name}? Lo que no hayas guardado ahí se puede perder."));
        }
        (self.action, self.ticket) = (Some(action), Some(t));
        self.revision += 1;
    }

    /// What was typed is the order from now on, in place of whatever was going on.
    fn submit(&mut self, apps: &Apps) {
        if self.field.text().trim().is_empty() { return }
        let order = parse(self.field.text());
        self.stop();
        self.field.clear();
        if matches!(order, Some(Action::Stop | Action::Listen)) { return }
        self.ticket = Some(self.task.start(false));
        let Some(action) = order else {
            self.finish(Done::No);
            self.answer = say("I don't know that one. Try “volume 40” or “open Paint”.", "Eso no lo sé hacer. Prueba «volumen 40» o «abre Paint».").into();
            return
        };
        if self.real && let Action::App(App::Close, name) = &action {
            let (name, windows) = (name.clone(), handles(apps));
            self.action = Some(action);
            self.work(move || Reply::Found(pc::closing(&name, &windows)));
            return
        }
        self.propose(action);
    }

    fn act(&mut self, apps: &Apps) -> Option<Timer> {
        if self.task.phase() != Phase::Acting || self.waiting.is_some() { return None }
        let (action, ticket, owner) = (self.action.take()?, self.ticket.clone()?, self.owner?);
        if !ticket.allows(&Tool::Local(action.clone())) { self.stop(); return None }
        if !self.real { self.finish(Done::Yes); return None }
        if let Action::Timer(length) = action {
            self.finish(Done::Yes);
            return Some(Timer::start(Kind::Timer, length, Instant::now()))
        }
        let (bar, closing) = (owner.0 as isize, self.window.take());
        let windows = if matches!(action, Action::App(..)) { handles(apps) } else { Vec::new() };
        self.work(move || Reply::Ran(pc::run(&action, &ticket, false, bar, &windows, closing.as_ref())));
        None
    }

    /// A key or a click in its panel. True if it was its own.
    pub fn event(&mut self, e: &Event, bar: &Bar, m: &MSG, apps: &Apps) -> bool {
        if self.owner != Some(bar.screen.input()) || bar.opened() != Some(PANEL) || bar.menu_shown() { return false }
        match *e {
            // Ctrl+V. (What the user has copied isn't read in a trial.)
            Event::Char(_, 0x16) if self.real && !self.task.phase().busy() => self.work(|| Reply::Pasted(lumbak_platform::clipboard::text(LONG))),
            Event::Char(_, unit) => {
                // (Typing isn't an order yet: what goes on goes on until Enter.)
                if self.field.typed(unit) { self.revision += 1; }
            }
            Event::Key(_, 0x1b) if self.task.phase().busy() => self.stop(),
            Event::Press(_, x, y) => {
                let on = bar.hit(x, y) == Some(Hit::Lumbi(Button::Approve)) && by_hand();
                self.pressed = self.ticket.clone().filter(|_| on);
                return false
            }
            Event::Click(_, x, y) => match bar.hit(x, y) {
                Some(Hit::Lumbi(Button::Stop)) => self.stop(),
                Some(Hit::Lumbi(Button::Send)) => self.submit(apps),
                Some(Hit::Lumbi(Button::Approve)) => {
                    // Yes is only a real click, that went down and came up on this very question.
                    if m.hwnd == bar.screen.input() && m.message == WM_LBUTTONUP && by_hand() && let Some(t) = self.pressed.take().and_then(|t| self.task.approve(&t)) {
                        self.ticket = Some(t);
                        self.answer.clear();
                        self.revision += 1;
                    }
                }
                Some(Hit::Lumbi(Button::Field)) => {}
                _ => return false,
            }
            _ => return false,
        }
        true
    }

    /// Before the rest of the loop sees that message.
    pub fn message(&mut self, m: &MSG, apps: &Apps) {
        if !self.enabled { return }
        // (On its way up: down, it would come again and again.)
        if self.owner == Some(m.hwnd) && m.message == WM_KEYUP && m.wParam.0 == 13 { self.submit(apps); }
        if !m.hwnd.is_invalid() { return }
        if m.message == WM_TIMER && self.timer == m.wParam.0 && self.timer != 0 {
            if self.demo { self.second += 1; self.play(self.second); }
            self.task.expire();
            if self.task.phase() == Phase::Stopped && self.ticket.is_some() { self.clear(); }
        }
        if m.message != CAME { return }
        let Some(reply) = self.waiting.as_ref().and_then(|r| r.try_recv().ok()) else { return };
        self.waiting = None;
        if let Reply::Pasted(text) = reply {
            if text.is_some_and(|text| self.field.paste(&text)) { self.revision += 1; }
            return
        }
        if !self.ticket.as_ref().is_some_and(|t| self.task.accepts(t)) { self.stop(); return }
        match reply {
            Reply::Found(Some(window)) => {
                self.window = Some(window);
                if let Some(order) = self.action.take() { self.propose(order); }
            }
            Reply::Found(None) => {
                self.finish(Done::NoApp);
                self.answer = say("I can't find one window of that app to close.", "No encuentro una única ventana de esa aplicación que cerrar.").into();
            }
            Reply::Ran(done) => self.finish(done),
            Reply::Pasted(_) => {}
        }
    }

    /// The step that is to be done now, if there is one. The timer it started, which is the pill's.
    pub fn run(&mut self, apps: &Apps) -> Option<Timer> {
        if self.demo || !self.enabled { None } else { self.act(apps) }
    }

    /// The trial, at that second of it: made-up orders, that reach nothing.
    pub fn play(&mut self, second: usize) {
        let think = |lumbi: &mut Self| {
            lumbi.stop();
            lumbi.ticket = Some(lumbi.task.start(false));
        };
        match second {
            1 => _ = self.field.paste("volume 40"),
            3 | 13 | 17 | 21 => {
                think(self);
                self.field.clear();
                self.propose(match second {
                    3 => Action::Volume(Level::Set(40)),
                    13 => Action::App(App::Close, "Paint".into()),
                    17 => Action::Next,
                    _ => Action::Play(false),
                });
            }
            5 | 23 => self.finish(Done::Yes),
            6 => { self.stop(); self.ticket = Some(self.task.start(true)); }
            8 => think(self),
            10 => self.propose(Action::Next),
            11 | 15 | 24 => self.stop(),
            18 => { self.task.interrupt(); self.clear(); }
            19 => { think(self); self.finish(Done::NoApp); }
            _ => return,
        }
        self.revision += 1;
    }
}

fn handles(apps: &Apps) -> Vec<isize> {
    apps.all.iter().flat_map(|b| b.windows.iter().map(|w| w.hwnd)).collect()
}

/// What is being handled now came from a device, and not from a program: not ours either.
fn by_hand() -> bool {
    let mut source = INPUT_MESSAGE_SOURCE::default();
    unsafe { GetCurrentInputMessageSource(&mut source) }.is_ok() && source.originId == IMO_HARDWARE
}
