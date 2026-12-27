//! Lumbi's one task, whichever bar its panel is on. What takes time goes to a worker, which has a ticket and leaves word;
//! closing the panel, another order or a stop revokes the ticket and lets go of the worker. So stopping waits for nobody.
use crate::{Apps, Bar, Event, Hit, Kind, Painter, Panel, Result, Timer, Widget, say};
use lumbak_core::field::Field;
use lumbak_core::lumbi::{Action, App, Level, Maker, Phase, Task, Ticket, Tool, parse};
use lumbak_core::settings::Settings;
use lumbak_platform::ear::{self, Ear, Heard};
use lumbak_core::lumbi::wire::Outcome;
use lumbak_platform::hands::Weighed;
use lumbak_platform::lumbi::{self as pc, Done};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::{GetCurrentInputMessageSource, IMO_HARDWARE, INPUT_MESSAGE_SOURCE};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, MSG, SetTimer, WM_APP, WM_KEYUP, WM_LBUTTONUP, WM_TIMER};

mod alive;
mod ghost;
mod mind;
mod trial;
pub use mind::{MODELS, models};

pub use alive::Hearing;

pub const PANEL: Panel = Panel::Widget(Widget::Lumbi);
/// A worker left word.
const CAME: u32 = WM_APP + 88;
/// The ear heard something.
const HEARD: u32 = WM_APP + 89;
/// How long the panel that opened by the voice alone stays once there is nothing more to do.
const STAYS: Duration = Duration::from_secs(6);
/// How long after a stop the end of that sentence is waited for.
const TAIL: Duration = Duration::from_secs(3);
/// The most that is typed, in bytes.
const LONG: usize = 1000;
/// How long the trial lasts, in seconds.
pub const TRIAL: f32 = 25.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Button { Send, Speak, Stop, Approve, Continue, Field }

enum Reply { Found(Option<pc::Window>), Ran(Done), Pasted(Option<String>), Weighed(Weighed), Went(Outcome) }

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
    /// The microphone is open.
    pub hears: bool,
    /// There is a key to speak.
    pub speaks: bool,
    /// It answers to its name, as the settings have it.
    pub wakes: bool,
    /// What keeps it alive on the bar, while somebody can see it; its own pointer, while it uses the screen; and in a trial of
    /// all that, how it is made up to be.
    life: Option<alive::Life>,
    ghost: Option<ghost::Ghost>,
    pretends: Option<trial::Pretends>,
    /// There while the microphone is wanted, and the language it hears.
    ear: Option<(bool, Ear)>,
    /// Windows can't hear that language: for the wake phrase it isn't tried again.
    lacks: Option<bool>,
    /// What goes on began with the voice: it can stop it too.
    by_voice: bool,
    /// It was told to stop half a second ago: the rest of what was being said may be "something else".
    tail: Option<Instant>,
    /// The panel has to open, and nobody clicked: it doesn't take the keyboard.
    called: bool,
    /// It opened so, and there was still something to do then.
    alone: Option<Instant>,
    /// It does things on this PC. Else (a trial) it only says so.
    real: bool,
    enabled: bool,
    /// The bar its panel is on.
    owner: Option<HWND>,
    ticket: Option<Ticket>,
    /// The question the button went down on.
    pressed: Option<Ticket>,
    action: Option<Tool>,
    /// What was typed or said, for who thinks if we can't.
    said: String,
    /// Who thinks of what we don't know, and with which model; the thinking that goes on; and the last order it did, for a while.
    chosen: Option<(&'static Maker, String)>,
    /// It may see what is in front with no question first.
    sees: bool,
    mind: Option<mind::Mind>,
    last: Option<(String, String, Instant)>,
    /// The window a question to close is about.
    window: Option<pc::Window>,
    waiting: Option<Receiver<Reply>>,
    timer: usize,
    second: usize,
}

impl Lumbi {
    pub fn new(real: bool, demo: bool) -> Self {
        if real { lumbak_platform::hands::guide(ghost::told); }
        Self {
            task: Task::default(), field: Field::long(LONG), answer: String::new(), doing: None, revision: 0, demo, hears: false, speaks: true, wakes: false, life: None, ghost: None, pretends: None, ear: None, lacks: None, by_voice: false, tail: None, called: false, alone: None,
            real, enabled: false, owner: None, ticket: None, pressed: None, action: None, said: String::new(), chosen: None, sees: false, mind: None, last: None, window: None, waiting: None, timer: 0, second: 0,
        }
    }

    /// Nothing of the last order is left but how it ended.
    fn clear(&mut self) {
        (self.waiting, self.pressed, self.ticket, self.action, self.window, self.mind) = (None, None, None, None, None, None);
        self.said.clear();
        self.answer.clear();
        self.doing = None;
        self.revision += 1;
    }

    /// Now, and before anything else is looked at: the ticket every worker has is worth nothing from here on.
    fn stop(&mut self) {
        self.task.stop();
        self.clear();
    }

    /// As when nothing was asked of it yet, with that to tell.
    fn rest(&mut self, answer: &str) {
        self.stop();
        self.task = Task::default();
        self.answer = answer.into();
    }

    /// From here on what is said is the order, in place of whatever was going on.
    fn listen(&mut self) {
        self.stop();
        self.field.clear();
        self.ticket = Some(self.task.start(true));
        self.by_voice = true;
    }

    /// The microphone is open for as long as something is listened for, and no longer.
    fn ears(&mut self, wake: bool) {
        let (phase, spanish) = (self.task.phase(), crate::lang::spanish());
        let wants = if !self.real || !self.enabled || !lumbak_platform::awake::now() { 0 }
            else if phase == Phase::Listening || self.hears_answer() { ear::ORDER }
            else { (if wake { ear::WAKE } else { 0 }) | if phase.busy() && (wake || self.by_voice) || self.tail.is_some() { ear::STOP } else { 0 } };
        if self.ear.as_ref().is_some_and(|(of, _)| wants == 0 || *of != spanish) { self.ear = None; }
        if !wake && wants == 0 { self.lacks = None; }
        match &self.ear {
            Some((_, ear)) => ear.listen(wants),
            None if wants != 0 && (phase == Phase::Listening || self.lacks != Some(spanish)) => {
                self.ear = Ear::new(spanish, wants, || pc::apps().map_or(Vec::new(), |apps| apps.0.iter().map(|app| app.name.clone()).collect()), || crate::post(HEARD)).map(|ear| (spanish, ear));
                if self.ear.is_none() {
                    self.lacks = Some(spanish);
                    if phase == Phase::Listening { self.rest(no_speech()); }
                }
            }
            None => {}
        }
        if self.ear.is_none() && !self.demo && std::mem::take(&mut self.hears) { self.revision += 1; }
    }

    fn heard(&mut self, heard: Heard, apps: &Apps) {
        let listening = self.task.phase() == Phase::Listening;
        match heard {
            Heard::Open => self.hears = true,
            Heard::Deaf => {
                self.hears = false;
                if listening { self.rest(say("I can't hear you: there is no microphone, or Windows doesn't let apps use it.", "No te oigo: no hay micrófono, o Windows no deja que las aplicaciones lo usen.")); }
            }
            Heard::Stop => if self.task.phase().busy() && !listening {
                self.stop();
                self.tail = Some(Instant::now());
            },
            Heard::Wake => {
                self.called |= self.owner.is_none();
                self.listen();
            }
            Heard::Order(said) => {
                self.tail = None;
                self.called |= self.owner.is_none();
                self.by_voice = true;
                match parse(&said) {
                    Some(Action::Listen) => self.listen(),
                    Some(Action::Stop) => {
                        self.stop();
                        self.tail = Some(Instant::now());
                    }
                    _ => self.order(&said, apps),
                }
            }
            Heard::Maybe(said) if listening => {
                self.rest(say("Did you say this? Press Enter if so.", "¿Has dicho esto? Pulsa Intro si es así."));
                self.field.clear();
                self.field.paste(&said);
            }
            Heard::Maybe(said) if self.question() => {
                self.field.clear();
                self.field.paste(&said);
            }
            Heard::Unclear if listening => self.answer = say("I didn't get that. Say it again.", "No te he entendido. Dilo otra vez.").into(),
            _ => {}
        }
        self.revision += 1;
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
    pub fn show(&mut self, bars: &mut [Bar], painter: &Painter, chosen: &Settings) -> Result<()> {
        let enabled = chosen.has(Widget::Lumbi);
        if std::mem::replace(&mut self.enabled, enabled) && !enabled { pc::forget_apps(); } else if !enabled { return Ok(()) }
        if self.speaks != chosen.lumbi_mic {
            self.speaks = chosen.lumbi_mic;
            self.revision += 1;
            if !self.speaks && self.task.phase() == Phase::Listening { self.stop(); }
        }
        self.sees = chosen.lumbi_sees || self.pretends.is_some();
        self.wakes = chosen.lumbi_wake || self.pretends.is_some();
        let mind = Maker::of(&chosen.lumbi_ai);
        if self.chosen.as_ref().map(|c| (c.0.id, &*c.1)) != mind.map(|m| (m.id, &*chosen.lumbi_model)) {
            if self.mind.is_some() { self.stop(); }
            self.chosen = mind.map(|m| (m, chosen.lumbi_model.clone()));
        }
        if self.real && !lumbak_platform::awake::now() && self.task.phase().busy() { self.stop(); }
        if std::mem::take(&mut self.called) && let Some(bar) = first(bars) {
            (self.owner, self.alone) = (Some(bar.screen.input()), Some(Instant::now()));
            bar.lumbi_panel(self, painter)?;
            bar.open(Some(PANEL))?;
        }
        if let Some(h) = self.owner && (!enabled || !bars.iter().any(|b| b.screen.input() == h && b.opened() == Some(PANEL))) {
            self.stop();
            self.field.clear();
            (self.owner, self.alone, self.last) = (None, None, None);
            self.task = Task::default();
        }
        // One that nobody opened by hand goes by itself, unless the pointer is on it.
        if let (Some(since), Some(bar)) = (&mut self.alone, bars.iter_mut().find(|b| Some(b.screen.input()) == self.owner)) {
            // (Long enough to read it.)
            let stays = STAYS + Duration::from_millis(50) * self.answer.chars().count() as u32;
            if self.task.phase().busy() || self.task.phase() == Phase::Paused && self.mind.is_some() || bar.lumbi_pointed() { *since = Instant::now(); }
            else if since.elapsed() > stays {
                bar.open(None)?;
                (self.owner, self.alone) = (None, None);
                self.rest("");
            }
        }
        if !self.task.phase().busy() { self.by_voice = false; }
        self.tail.take_if(|since| since.elapsed() > TAIL);
        self.ears(chosen.lumbi_wake);
        // (Only while something goes on: a task has an end.)
        let clock = self.demo || self.alone.is_some() || self.tail.is_some() || self.mind.is_some() || self.task.phase().busy();
        self.hold();
        if clock != (self.timer != 0) {
            if clock {
                self.timer = unsafe { SetTimer(None, 0, if self.demo { 1000 } else { 250 }, None) };
                if self.timer == 0 { self.stop(); }
            } else {
                unsafe { _ = KillTimer(None, self.timer) };
                self.timer = 0;
            }
        }
        bars.iter_mut().try_for_each(|bar| bar.lumbi(self, painter, enabled))?;
        self.haunts(bars, painter)?;
        self.keep(bars);
        Ok(())
    }

    /// Its panel opened by itself, and that is a press on it: from here on it is like any other, and has the keyboard.
    pub fn takes_keys(&mut self, e: &Event, bar: &Bar) -> bool {
        matches!(*e, Event::Press(_, x, y) if self.owner == Some(bar.screen.input()) && matches!(bar.hit(x, y), Some(Hit::Lumbi(_)))) && self.alone.take().is_some()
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

    /// That is the next step. (To close an app its window is looked for first: the question is about that one.)
    fn begin(&mut self, tool: Tool, apps: &Apps) {
        if self.real && let Tool::Local(Action::App(App::Close, name)) = &tool {
            let (name, windows) = (name.clone(), handles(apps));
            self.action = Some(tool);
            self.work(move || Reply::Found(pc::closing(&name, &windows)));
            return
        }
        if !matches!(tool, Tool::Local(_) | Tool::Wait(_) | Tool::Ask(_)) { self.weigh(tool); return }
        self.propose(tool);
    }

    fn propose(&mut self, tool: Tool) {
        let asks = match &tool { Tool::Local(action) => Tool::asks(action, self.mind.is_some()), Tool::Ask(_) => true, _ => self.unsure() };
        let Some(t) = self.ticket.as_ref().and_then(|t| self.task.propose(t, tool.clone(), asks)) else {
            let long = self.mind.is_some();
            self.stop();
            if long { self.answer = say("That was taking too many steps, and I've stopped.", "Eran demasiados pasos y lo he dejado.").into(); }
            return
        };
        if let Tool::Local(Action::App(App::Close, name)) = &tool {
            let name = self.window.as_ref().map_or(name, |w| &w.name);
            self.answer = say(format!("Close {name}? Anything unsaved there may be lost."), format!("¿Cerrar {name}? Lo que no hayas guardado ahí se puede perder."));
        } else if asks { self.asks(&tool); }
        self.doing = if asks { None } else { self.does(&tool) };
        if self.mind.is_some() && !asks {
            let step = self.task.step();
            let what = self.doing.take().unwrap_or_else(|| say("Working…", "En ello…").into());
            self.doing = Some(say(format!("Step {step} · {what}"), format!("Paso {step} · {what}")));
        }
        (self.action, self.ticket) = (Some(tool), Some(t));
        self.revision += 1;
    }

    fn submit(&mut self, apps: &Apps) {
        if self.field.text().trim().is_empty() { return }
        let typed = self.field.text().to_string();
        self.by_voice = false;
        self.field.clear();
        self.order(&typed, apps);
    }

    /// That is the order from now on, in place of whatever was going on.
    fn order(&mut self, said: &str, apps: &Apps) {
        let order = parse(said);
        // (Whatever it is, but a stop: it asked, and that is the answer.)
        if self.question() && !matches!(order, Some(Action::Stop | Action::Listen)) {
            self.went(format!("The person answered: {said}").as_str().into());
            return
        }
        self.stop();
        if matches!(order, Some(Action::Stop | Action::Listen)) { return }
        self.ticket = Some(self.task.start(false));
        self.said = said.into();
        match order {
            Some(action) => self.begin(Tool::Local(action), apps),
            None => if !self.think(said) {
                self.finish(Done::No);
                self.answer = say("I don't know that one. Try “volume 40” or “open Paint”; or choose an AI for the rest in Settings › Widgets › Lumbi.", "Eso no lo sé hacer. Prueba «volumen 40» o «abre Paint»; o elige una IA para lo demás en Ajustes › Widgets › Lumbi.").into();
            },
        }
    }

    fn act(&mut self, apps: &Apps) -> Option<Timer> {
        if self.task.phase() != Phase::Acting || self.waiting.is_some() { return None }
        let (tool, ticket, owner) = (self.action.take()?, self.ticket.clone()?, self.owner?);
        if !ticket.allows(&tool) { self.stop(); return None }
        if matches!(tool, Tool::Look | Tool::Controls) { self.may_see(); }
        if !self.real { self.did(Done::Yes); return None }
        let action = match tool {
            Tool::Local(Action::Timer(length)) => {
                self.did(Done::Yes);
                return Some(Timer::start(Kind::Timer, length, Instant::now()))
            }
            Tool::Local(action) => action,
            Tool::Wait(long) => {
                self.work(move || { std::thread::sleep(long); Reply::Ran(Done::Yes) });
                return None
            }
            tool => { self.reach(tool, ticket); return None }
        };
        let (bar, closing, by_model) = (owner.0 as isize, self.window.take(), self.mind.is_some());
        let windows = if matches!(action, Action::App(..)) { handles(apps) } else { Vec::new() };
        self.work(move || Reply::Ran(pc::run(&action, &ticket, by_model, bar, &windows, closing.as_ref())));
        None
    }

    /// The step was done, or not: the end of an order of the person's; and of one of a model's, only that.
    fn did(&mut self, done: Done) {
        if self.mind.is_some() { self.step_went(done); return }
        // (An app nobody has here may be something else said in a way we don't get.)
        if done == Done::NoApp && self.chosen.is_some() && let Some(t) = self.ticket.as_ref().and_then(|t| self.task.again(t)) {
            (self.ticket, self.doing) = (Some(t), None);
            let said = std::mem::take(&mut self.said);
            self.think(&said);
            return
        }
        self.finish(done);
    }

    /// A key or a click in its panel. True if it was its own.
    pub fn event(&mut self, e: &Event, bar: &Bar, m: &MSG, apps: &Apps) -> bool {
        if self.owner != Some(bar.screen.input()) || bar.opened() != Some(PANEL) || bar.menu_shown() { return false }
        match *e {
            // Ctrl+V. (What the user has copied isn't read in a trial.)
            Event::Char(_, 0x16) if self.real && (!self.task.phase().busy() || self.question()) => self.work(|| Reply::Pasted(lumbak_platform::clipboard::text(LONG))),
            Event::Char(_, unit) => {
                // (Typing isn't an order yet: what goes on goes on until Enter.)
                if self.field.typed(unit) { self.revision += 1; }
            }
            Event::Key(_, 0x1b) if self.task.phase().busy() || self.mind.is_some() => self.stop(),
            // (What it opens or uses takes the keyboard from here: that isn't somebody who left.)
            Event::Away(_) if self.mind.is_some() => self.left(),
            Event::Press(_, x, y) => {
                let on = matches!(bar.hit(x, y), Some(Hit::Lumbi(Button::Approve))) && by_hand();
                self.pressed = self.ticket.clone().filter(|_| on);
                return false
            }
            Event::Click(_, x, y) => match bar.hit(x, y) {
                Some(Hit::Lumbi(Button::Stop)) => self.stop(),
                Some(Hit::Lumbi(Button::Send)) => self.submit(apps),
                Some(Hit::Lumbi(Button::Speak)) => if self.task.phase() == Phase::Listening { self.rest(""); } else { self.listen(); },
                Some(Hit::Lumbi(Button::Approve)) => {
                    // Yes is only a real click, that went down and came up on this very question.
                    if m.hwnd == bar.screen.input() && m.message == WM_LBUTTONUP && by_hand() && !self.question() && let Some(t) = self.pressed.take().and_then(|t| self.task.approve(&t)) {
                        self.ticket = Some(t);
                        self.answer.clear();
                        self.revision += 1;
                        self.calm();
                    }
                }
                Some(Hit::Lumbi(Button::Continue)) => if by_hand() { self.resume(apps); },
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
            if self.demo { self.second += 1; if self.pretends.is_some() { self.act_alive(self.second); } else { self.play(self.second); } }
            let listening = self.task.phase() == Phase::Listening;
            self.task.expire();
            if self.task.phase() == Phase::Stopped && self.ticket.is_some() {
                let thought = self.mind.is_some();
                if listening { self.rest(say("I didn't hear anything.", "No he oído nada.")); } else { self.clear(); }
                if thought { self.answer = say("That was taking too long, and I've stopped.", "Tardaba demasiado y lo he dejado.").into(); }
            }
        }
        if m.message == HEARD {
            while let Some(heard) = self.ear.as_ref().and_then(|(_, ear)| ear.heard()) { self.heard(heard, apps); }
        }
        if m.message == mind::THOUGHT { self.thought(apps); }
        if m.message == mind::FELT { self.felt(); }
        self.tires();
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
            Reply::Found(None) if self.mind.is_some() => {
                self.action = None;
                self.refused("There isn't exactly one window of that app to close.");
            }
            Reply::Found(None) => {
                self.finish(Done::NoApp);
                self.answer = say("I can't find one window of that app to close.", "No encuentro una única ventana de esa aplicación que cerrar.").into();
            }
            Reply::Ran(done) => self.did(done),
            Reply::Weighed(how) => self.weighed(how),
            Reply::Went(out) => self.went(out),
            Reply::Pasted(_) => {}
        }
    }

    /// The step that is to be done now, if there is one. The timer it started, which is the pill's.
    pub fn run(&mut self, apps: &Apps) -> Option<Timer> {
        if self.demo || !self.enabled { None } else { self.act(apps) }
    }

    /// The trial, at that second of it: made-up orders, and a made-up model, that reach nothing.
    pub fn play(&mut self, second: usize) {
        use mind::played;
        match second {
            1 => _ = self.field.paste("volume 40"),
            2 => { self.fresh(); self.field.clear(); self.propose(Tool::Local(Action::Volume(Level::Set(40)))); }
            3 => self.finish(Done::Yes),
            4 => { self.listen(); self.hears = true; }
            5 => { self.fresh(); self.hears = false; }
            6 => self.propose(Tool::Local(Action::Next)),
            7 | 24 => self.stop(),
            8 => { self.fresh(); self.propose(Tool::Local(Action::App(App::Close, "Paint".into()))); }
            // Another order in place of the one it asked about, for the model.
            10 => { self.fresh(); self.minds("", None); }
            _ => return played(self, second),
        }
        self.revision += 1;
    }

    fn fresh(&mut self) {
        self.stop();
        self.ticket = Some(self.task.start(false));
    }
}

/// The bar of the main monitor, whose corner is the desktop's.
fn first(bars: &mut [Bar]) -> Option<&mut Bar> {
    let n = bars.iter().position(|b| b.screen.rect.left == 0 && b.screen.rect.top == 0).unwrap_or(0);
    bars.get_mut(n)
}

pub fn no_speech() -> &'static str {
    say(
        "Windows can't hear English on this PC. Add its speech recognition in Windows' Settings › Time & language › Language.",
        "Windows no sabe oír español en este PC. Añade su reconocimiento de voz en Configuración de Windows › Hora e idioma › Idioma.",
    )
}

fn handles(apps: &Apps) -> Vec<isize> {
    apps.all.iter().flat_map(|b| b.windows.iter().map(|w| w.hwnd)).collect()
}

/// What is being handled now came from a device, and not from a program: not ours either.
fn by_hand() -> bool {
    let mut source = INPUT_MESSAGE_SOURCE::default();
    unsafe { GetCurrentInputMessageSource(&mut source) }.is_ok() && source.originId == IMO_HARDWARE
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is heard, as the ear leaves word of it: a stop wins at once, "something else" listens again, and a call in the
    /// middle of a task is another task.
    #[test]
    fn the_voice_calls_orders_and_stops() {
        let (mut l, apps) = (Lumbi::new(false, false), Apps::default());
        l.heard(Heard::Open, &apps);
        l.heard(Heard::Wake, &apps);
        assert!(l.hears && l.called && l.task.phase() == Phase::Listening);
        l.heard(Heard::Unclear, &apps);
        assert!(l.task.phase() == Phase::Listening && !l.answer.is_empty());
        l.heard(Heard::Order("abre paint".into()), &apps);
        assert_eq!(l.task.phase(), Phase::Acting);
        let ticket = l.ticket.clone().unwrap();
        l.heard(Heard::Stop, &apps);
        assert!(l.task.phase() == Phase::Stopped && !ticket.live() && l.tail.is_some());
        l.heard(Heard::Order("para".into()), &apps);
        l.heard(Heard::Order("vamos a hacer otra cosa".into()), &apps);
        assert!(l.task.phase() == Phase::Listening && l.tail.is_none());
        l.heard(Heard::Maybe("cierra paint".into()), &apps);
        assert!(l.task.phase() == Phase::Idle && l.field.text() == "cierra paint" && !l.answer.is_empty(), "it isn't done until Enter");
        // (With nobody listening, what isn't sure is nothing.)
        l.field.clear();
        l.heard(Heard::Maybe("cierra paint".into()), &apps);
        assert!(l.field.text().is_empty());
        l.heard(Heard::Order("cierra paint".into()), &apps);
        assert_eq!(l.task.phase(), Phase::Asking);
        let asked = l.ticket.clone().unwrap();
        l.heard(Heard::Wake, &apps);
        assert!(!asked.live() && l.task.approve(&asked).is_none());
        l.heard(Heard::Deaf, &apps);
        assert!(!l.hears && l.task.phase() == Phase::Idle);
    }

    /// Off, or in a trial, no ear is made; and nothing of the widget's is left when it is turned off.
    #[test]
    fn the_microphone_is_only_for_who_asked() {
        let mut l = Lumbi::new(false, false);
        l.enabled = true;
        l.listen();
        l.ears(true);
        assert!(l.ear.is_none());
        let d = Settings::default();
        assert!(!d.has(Widget::Lumbi) && !d.lumbi_wake && d.lumbi_mic);
    }
}
