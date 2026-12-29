//! Lumbi's one task, whichever bar its panel is on. What takes time goes to a worker, which has a ticket and leaves word;
//! closing the panel, another order or a stop revokes the ticket and lets go of the worker. So stopping waits for nobody.
use crate::{Apps, Bar, Event, Hit, Kind, Painter, Panel, Result, Timer, Widget, say};
use lumbak_core::field::{Field, Way};
use lumbak_core::lumbi::job::Job;
use lumbak_core::lumbi::{Action, App, Level, Maker, Phase, Task, Ticket, Tool, parse};
use lumbak_core::settings::Settings;
use lumbak_platform::ear::{self, Ear, Heard};
use lumbak_core::lumbi::wire::Outcome;
use lumbak_platform::hands::Weighed;
use lumbak_platform::lumbi::{self as pc, Done};
use std::borrow::Cow;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetDoubleClickTime, GetKeyState, VK_CONTROL, VK_SHIFT};
use windows::Win32::UI::Input::{GetCurrentInputMessageSource, IMO_HARDWARE, INPUT_MESSAGE_SOURCE};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, MSG, SetTimer, WM_APP, WM_KEYUP, WM_LBUTTONUP, WM_TIMER};

mod alive;
pub mod chat;
mod ghost;
mod keys;
pub mod live;
mod mind;
mod telling;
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
/// And how long the bar says how it ended, with the panel shut.
const ENDS: Duration = Duration::from_millis(2500);
/// The longest answer the bar has room for, in letters: a longer one opens the panel.
/// How long the bar says how an answer begins, if the panel is kept shut on it. (All of it is in the chat.)
const UNREAD: Duration = Duration::from_secs(60);
const BRIEF: usize = 40;
/// How long after a stop the end of that sentence is waited for.
const TAIL: Duration = Duration::from_secs(3);
/// How long it says that something was copied.
const COPIED: Duration = Duration::from_millis(1500);
/// The most that is typed, in bytes.
const LONG: usize = 1000;
/// How long the trial lasts, in seconds.
pub const TRIAL: f32 = 25.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Button { Send, Speak, Stop, Approve, Continue, Field, /// Copies the answer.
    Copy, /// Has it listen for its name, or no longer.
    Wake, /// Closes the microphone in a conversation that goes on, or opens it again.
    Mute, /// What it did for the answer with that number, or no longer.
    Steps(u32), /// A new chat; the list of them, or no longer; and the one with that number.
    New, Chats, Chat(u32), /// The panel goes away, and what goes on goes on from the bar.
    Tuck, /// That chat goes, or all of them: the second time.
    Delete(Option<u32>) }

enum Reply { Found(Option<pc::Window>), Ran(Done), Pasted(Option<String>), Weighed(Weighed), Went(std::result::Result<Outcome, String>) }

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
    /// What keeps it alive on the bar, while somebody can see it; its own pointer, while it uses the screen; and in a trial of
    /// all that, how it is made up to be.
    life: Option<alive::Life>,
    ghost: Option<ghost::Ghost>,
    pretends: Option<trial::Pretends>,
    /// The conversation by voice there is; by whom the settings want the person heard, whom they let hear them (by their ids),
    /// and whether an answer is read aloud.
    pub live: Option<live::Live>,
    hears_by: String,
    lent: String,
    aloud: bool,
    /// Whom the person is asked to let hear them, and what they had said; and that they did, for the settings.
    leave: Option<(&'static Maker, Option<String>)>,
    keeps: bool,
    /// It answers when it is called: the microphone stays open for that. And somebody said that it is to be the other way.
    pub wake: bool,
    turns: bool,
    /// The microphone it is to hear by, and that it hears by another because that one isn't there.
    microphone: String,
    instead: bool,
    /// The answer was copied that long ago.
    pub copied: Option<Instant>,
    /// The button went down on the box, and what it goes over is selected; and when and where, for a second click there.
    drags: bool,
    down: Option<(Instant, f32, f32)>,
    /// There while the microphone is wanted, the language it hears and by which.
    ear: Option<((bool, String), Ear)>,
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
    /// It goes on with its panel shut, and the bar says how it is.
    tucked: bool,
    /// The person shut it on something that went on: it isn't opened again until they do. It is to be shut now, and whether by them. And it
    /// came up only for something that is asked: once that is answered it goes back.
    kept: bool,
    tucks: Option<bool>,
    rose: bool,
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
    /// Who thinks of what we don't know, with which model and how much; the thinking that goes on.
    chosen: Option<(&'static Maker, String, String)>,
    /// It may see what is in front with no question first; and do what it doesn't know.
    sees: bool,
    free: bool,
    /// The job that goes on; and what was said, with those that ended.
    pub job: Option<Job>,
    pub chats: chat::Kept,
    /// What was last told that is in the chat by now.
    told: String,
    /// The list of chats is what is looked at; which is asked to be deleted, if one is; and the answers whose steps are seen.
    pub looks: bool,
    pub sure: Option<Option<u32>>,
    pub unfolded: Vec<u32>,
    /// What is in the box was heard, and nobody is sure of it.
    maybe: bool,
    /// Another window has the keyboard, and nobody went to it; how many times it was taken back; and when it last ended something.
    taken: bool,
    tries: u8,
    ended: Option<Instant>,
    numbered: usize,
    /// The trial is of a whole job.
    pub works: bool,
    /// What the step that goes on is called.
    words: String,
    mind: Option<mind::Mind>,
    /// The window a question to close is about.
    window: Option<pc::Window>,
    waiting: Option<Receiver<Reply>>,
    timer: usize,
    second: usize,
    /// The trial is that of a conversation.
    talks: bool,
}

impl Lumbi {
    pub fn new(real: bool, demo: bool) -> Self {
        if real { lumbak_platform::hands::guide(ghost::told); }
        Self {
            task: Task::default(), field: Field::long(LONG), answer: String::new(), doing: None, revision: 0, demo, hears: false, speaks: true, live: None, hears_by: String::new(), lent: String::new(), aloud: true, leave: None, keeps: false, wake: false, turns: false, microphone: String::new(), instead: false, copied: None, life: None, ghost: None, pretends: None, drags: false, down: None, ear: None, lacks: None, by_voice: false, tail: None, called: false, tucked: false, kept: false, tucks: None, rose: false, alone: None,
            real, enabled: false, owner: None, ticket: None, pressed: None, action: None, said: String::new(), chosen: None, sees: false, free: false, job: None, chats: chat::Kept::default(), told: String::new(), looks: false, sure: None, unfolded: Vec::new(), maybe: false, taken: false, tries: 0, ended: None, numbered: 0, works: false, words: String::new(), mind: None, window: None, waiting: None, timer: 0, second: 0, talks: false,
        }
    }

    /// Nothing of the last order is left but how it ended.
    fn clear(&mut self) {
        if let Some(job) = self.job.as_mut().filter(|job| job.end.is_none()) { job.ends(self.task.phase()); }
        self.strays();
        (self.waiting, self.pressed, self.ticket, self.action, self.window, self.mind) = (None, None, None, None, None, None);
        self.said.clear();
        self.answer.clear();
        self.told.clear();
        (self.doing, self.copied, self.leave) = (None, None, None);
        self.revision += 1;
    }

    /// It is to listen for its name, if it doesn't, or no longer: whoever keeps the settings does it, with `settles`.
    pub fn turn(&mut self) { self.turns = true; }

    /// What was changed from here, and not in the settings. True: something was, and they are to be kept.
    pub fn settles(&mut self, chosen: &mut Settings) -> bool {
        let (turns, keeps) = (std::mem::take(&mut self.turns), std::mem::take(&mut self.keeps));
        chosen.lumbi_wake ^= turns;
        if keeps { chosen.lumbi_lent.clone_from(&self.lent); }
        turns || keeps
    }

    /// It is asked whether what is said may go to a provider.
    pub fn asks_leave(&self) -> bool { self.leave.is_some() }

    /// Told while an order is listened for, if it isn't the microphone the person chose.
    fn says_instead(&mut self) {
        if self.instead && self.task.phase() == Phase::Listening && self.answer.is_empty() {
            self.answer = say("The microphone you chose isn't connected: I hear you by Windows' default one.", "El micrófono que elegiste no está conectado: te oigo por el predeterminado de Windows.").into();
        }
    }

    /// Now, and before anything else is looked at: the ticket every worker has is worth nothing from here on. (A conversation
    /// goes on: what ends that too is `quit`.)
    fn stop(&mut self) {
        // (Of an answer that is cut, as much as was said stays in the chat.)
        let half = if self.task.phase() == Phase::Thinking { std::mem::take(&mut self.answer) } else { String::new() };
        self.tells();
        self.task.stop();
        self.clear();
        self.answer = half;
        self.tells();
        self.answer.clear();
    }

    /// As when nothing was asked of it yet, with that to tell.
    fn rest(&mut self, answer: &str) {
        self.quit();
        self.task = Task::default();
        self.answer = answer.into();
    }

    /// It was called, or its key was pressed: a conversation begins. (In a trial, and in the tests, one order is listened for.)
    fn called(&mut self, first: Option<String>) { if self.real { self.converse(first); } else { self.listen(); } }

    /// From here on what is said is the order, in place of whatever was going on.
    fn listen(&mut self) {
        self.chats.reads();
        self.stop();
        self.ticket = Some(self.task.start(true));
        self.by_voice = true;
        self.says_instead();
    }

    /// The microphone is open for as long as something is listened for, and no longer.
    fn ears(&mut self, wake: bool) {
        let (phase, spanish) = (self.task.phase(), crate::lang::spanish());
        // (A conversation has a microphone of its own, or this one if there is no better.)
        let live = self.live.as_ref();
        let wants = if !self.real || !self.enabled || !lumbak_platform::awake::now() || live.is_some_and(|l| !l.old() || l.muted) { 0 }
            else if phase == Phase::Listening || self.hears_answer() { ear::ORDER }
            else { (if wake { ear::WAKE } else { 0 }) | if phase.busy() && (wake || self.by_voice) || self.tail.is_some() { ear::STOP } else { 0 } };
        if self.ear.as_ref().is_some_and(|((of, by), _)| wants == 0 || *of != spanish || *by != self.microphone) { self.ear = None; }
        if !wake && wants == 0 { self.lacks = None; }
        match &self.ear {
            Some((_, ear)) => ear.listen(wants),
            None if wants != 0 && (phase == Phase::Listening || self.lacks != Some(spanish)) => {
                self.ear = Ear::new(spanish, wants, self.microphone.clone(), || pc::apps().map_or(Vec::new(), |apps| apps.0.iter().map(|app| app.name.clone()).collect()), || crate::post(HEARD)).map(|ear| ((spanish, self.microphone.clone()), ear));
                if self.ear.is_none() {
                    self.lacks = Some(spanish);
                    if phase == Phase::Listening { self.rest(no_speech()); }
                }
            }
            None => {}
        }
        if self.ear.is_none() {
            self.instead = false;
            if !self.demo && self.live.as_ref().is_none_or(live::Live::old) && std::mem::take(&mut self.hears) { self.revision += 1; }
        }
    }

    fn heard(&mut self, heard: Heard, apps: &Apps) {
        let listening = self.task.phase() == Phase::Listening;
        match heard {
            // (For who shows it: nothing of the panel's says it.)
            Heard::Talking => return,
            Heard::Open(instead) => {
                (self.hears, self.instead) = (true, instead);
                self.says_instead();
            }
            Heard::Deaf => {
                self.hears = false;
                if listening { self.rest(say("I can't hear you: there is no microphone, or Windows doesn't let apps use it.", "No te oigo: no hay micrófono, o Windows no deja que las aplicaciones lo usen.")); }
            }
            Heard::Stop => if self.task.phase().busy() && !listening {
                self.stop();
                self.tail = Some(Instant::now());
            },
            // (In the middle of a job, what comes next is more of it.)
            Heard::Wake if self.led() => self.calls(),
            Heard::Wake => {
                self.called |= self.owner.is_none();
                self.called(None);
            }
            Heard::Order(said) => {
                self.tail = None;
                self.called |= self.owner.is_none();
                self.by_voice = true;
                if self.live.is_some() { self.sentence(&said, None, apps); return }
                // (Its name, and what is wanted, in one go.)
                if self.real && !listening && !self.question() && !self.led() && !matches!(parse(&said), Some(Action::Listen | Action::Stop)) { self.says(&said); self.converse(Some(said)); return }
                self.says(&said);
                match parse(&said) {
                    Some(Action::Listen) => self.listen(),
                    Some(Action::Stop) => {
                        self.stop();
                        self.tail = Some(Instant::now());
                    }
                    _ => self.orders(&said, apps),
                }
            }
            Heard::Maybe(said) if self.live.is_some() => {
                if listening { self.answer = say("Did you say this? Press Enter if so.", "¿Has dicho esto? Pulsa Intro si es así.").into(); }
                self.unsure_of(&said);
            }
            Heard::Maybe(said) if listening => {
                self.rest(say("Did you say this? Press Enter if so.", "¿Has dicho esto? Pulsa Intro si es así."));
                self.unsure_of(&said);
            }
            Heard::Maybe(said) if self.question() => self.unsure_of(&said),
            Heard::Unclear if listening => self.answer = say("I didn't get that. Say it again.", "No te he entendido. Dilo otra vez.").into(),
            _ => {}
        }
        self.revision += 1;
    }

    /// It may have been that: it is in the box, for them to say. (In place of what they were typing it would be lost.)
    fn unsure_of(&mut self, said: &str) {
        if !self.maybe && !self.field.text().is_empty() { return }
        self.field.clear();
        self.maybe = self.field.paste(said);
    }

    /// What the bar says beside it while its panel is shut and something goes on: how it is, or an answer of a few words.
    pub fn brief(&self) -> Option<Cow<'_, str>> {
        if !self.tucked { return None }
        if !self.answer.is_empty() && self.answer.chars().count() <= BRIEF { return Some((&*self.answer).into()) }
        // (With the panel kept shut, how a long one begins.)
        if self.kept && !self.answer.is_empty() && self.waits() {
            let line = lumbak_core::lumbi::told(&self.answer);
            let some: String = line.chars().take(BRIEF).collect();
            return Some(format!("{}…", some.rsplit_once(' ').map_or(&*some, |s| s.0)).into())
        }
        self.doing.as_deref().map(Into::into)
    }

    /// There is something for the person: a question, a pause to go on from, something typed to look at, or more to
    /// read than the bar has room for.
    fn waits(&self) -> bool {
        let phase = self.task.phase();
        // (In a conversation, for each long answer: one that was shut on isn't opened for again.)
        let talks = phase == Phase::Listening && self.live.as_ref().is_some_and(live::Live::untold);
        phase == Phase::Asking || self.can_go_on() || (!phase.busy() || talks) && (self.maybe || self.answer.chars().count() > BRIEF)
    }

    fn needs_panel(&self) -> bool { !self.kept && self.waits() }

    pub fn tucked(&self) -> bool { self.tucked }

    /// The panel is to open on that bar. (On what goes on with it shut, if something does.)
    pub fn open(&mut self, bar: &mut Bar, painter: &Painter) -> Result<()> {
        self.chats.reads();
        if std::mem::take(&mut self.tucked) {
            self.rose = self.kept;
            (self.owner, self.alone) = (Some(bar.screen.input()), None);
            self.revision += 1;
            return bar.lumbi_panel(self, painter);
        }
        self.quit();
        self.task = Task::default();
        (self.owner, self.kept, self.rose) = (Some(bar.screen.input()), false, false);
        if self.real {
            // (So that the first order to open one doesn't wait for the list.)
            _ = std::thread::Builder::new().spawn(|| _ = pc::apps());
        }
        bar.lumbi_panel(self, painter)
    }

    /// At the end of each turn of the loop: the bars show how it is.
    pub fn show(&mut self, bars: &mut [Bar], painter: &Painter, chosen: &Settings) -> Result<()> {
        let enabled = chosen.has(Widget::Lumbi);
        if std::mem::replace(&mut self.enabled, enabled) && !enabled {
            pc::forget_apps();
            self.quit();
            self.field.clear();
            self.chats.drops();
        } else if !enabled { return Ok(()) }
        if self.speaks != chosen.lumbi_mic {
            self.speaks = chosen.lumbi_mic;
            self.revision += 1;
            if !self.speaks && (self.live.is_some() || self.task.phase() == Phase::Listening) { self.quit(); }
        }
        let called = !self.wake && chosen.lumbi_wake;
        if self.wake != chosen.lumbi_wake {
            self.wake = chosen.lumbi_wake;
            self.revision += 1;
            // (Off, the microphone closes now, whatever it was open for.)
            if !self.wake {
                (self.by_voice, self.tail) = (false, None);
                if self.task.phase() == Phase::Listening && self.live.is_none() { self.rest(""); }
            }
        }
        self.sees = chosen.lumbi_sees || self.pretends.is_some();
        self.free = chosen.lumbi_free;
        if self.microphone != chosen.lumbi_microphone { self.microphone.clone_from(&chosen.lumbi_microphone); }
        (self.aloud, self.lent) = (chosen.lumbi_aloud, if self.keeps { std::mem::take(&mut self.lent) } else { chosen.lumbi_lent.clone() });
        // (Heard by another from the next one on: this one ends.)
        if self.hears_by != chosen.lumbi_hears {
            self.hears_by.clone_from(&chosen.lumbi_hears);
            if self.live.is_some() && !self.demo { self.quit(); }
        }
        let mind = Maker::of(&chosen.lumbi_ai);
        if self.chosen.as_ref().map(|c| (c.0.id, &*c.1, &*c.2)) != mind.map(|m| (m.id, &*chosen.lumbi_model, &*chosen.lumbi_effort)) {
            if self.mind.is_some() || self.live.is_some() && !self.demo { self.quit(); }
            self.chosen = mind.map(|m| (m, chosen.lumbi_model.clone(), chosen.lumbi_effort.clone()));
            if let Some(maker) = mind { crate::thinks::follow(maker, &chosen.lumbi_model, || crate::post(MODELS)); }
        }
        if self.copied.take_if(|since| since.elapsed() > COPIED).is_some() { self.revision += 1; }
        if self.real && !lumbak_platform::awake::now() && (self.live.is_some() || self.task.phase().busy()) { self.quit(); }
        self.lives();
        self.tells();
        if std::mem::take(&mut self.called) && let Some(bar) = first(bars) {
            // (The bar says that it hears: the panel comes when there is something for the person in it.)
            (self.owner, self.alone, self.tucked) = (Some(bar.screen.input()), Some(Instant::now()), bar.opened() != Some(PANEL));
        }
        if let Some(h) = self.owner {
            let mut bar = bars.iter_mut().find(|b| b.screen.input() == h);
            let tucks = self.tucks.take();
            if tucks.is_some() && let Some(bar) = bar.as_deref_mut().filter(|b| b.opened() == Some(PANEL)) { bar.open(None)?; }
            let shut = bar.as_ref().is_none_or(|b| b.opened() != Some(PANEL));
            // Shut in the middle of something it goes on; a question waits, and the bar says so.
            if shut && !self.tucked && (self.task.phase().busy() || self.can_go_on()) {
                self.tucked = true;
                self.kept |= tucks != Some(false);
                if let Some(live) = &mut self.live { live.shown(); }
                self.maybe = false;
                self.left();
            }
            let over = self.tucked && !self.task.phase().busy() && self.alone.is_some_and(|since| since.elapsed() > if self.waits() { UNREAD } else { ENDS }) && !self.needs_panel();
            if let Some(bar) = bar.filter(|_| enabled && self.tucked && !over) {
                if self.needs_panel() {
                    (self.tucked, self.rose, self.alone) = (false, true, Some(Instant::now()));
                    self.revision += 1;
                    bar.lumbi_panel(self, painter)?;
                    bar.open(Some(PANEL))?;
                }
            } else if !enabled || shut {
                self.quit();
                (self.owner, self.alone, self.tucked, self.looks, self.sure, self.maybe, self.taken) = (None, None, false, false, None, false, false);
                self.task = Task::default();
            }
        }
        // One that nobody opened by hand goes by itself, unless the pointer is on it.
        if let (Some(since), Some(bar)) = (&mut self.alone, bars.iter_mut().find(|b| Some(b.screen.input()) == self.owner)) {
            // (Long enough to read it.)
            let stays = STAYS + Duration::from_millis(50) * self.answer.chars().count() as u32;
            if self.task.phase().busy() || self.task.phase() == Phase::Paused && self.mind.is_some() || bar.lumbi_pointed() { *since = Instant::now(); }
            else if !self.tucked && since.elapsed() > stays {
                bar.open(None)?;
                (self.owner, self.alone) = (None, None);
                self.rest("");
            }
        }
        if !self.task.phase().busy() { self.by_voice = false; }
        self.tail.take_if(|since| since.elapsed() > TAIL);
        self.ears(chosen.lumbi_wake);
        // (Just turned on where Windows can't hear: said there, or it would seem to listen.)
        if called && self.lacks.is_some() && self.owner.is_some() && !self.task.phase().busy() { self.rest(no_speech()); }
        // (Only while something goes on: a task has an end.)
        let clock = self.demo || self.copied.is_some() || self.alone.is_some() || self.tail.is_some() || self.mind.is_some() || self.task.phase().busy();
        self.hold();
        if clock != (self.timer != 0) {
            if clock {
                self.timer = unsafe { SetTimer(None, 0, if self.demo { 1000 } else { 250 }, None) };
                if self.timer == 0 { self.quit(); }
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
        matches!(*e, Event::Press(_, x, y) if self.owner == Some(bar.screen.input()) && matches!(bar.hit(x, y), Some(Hit::Lumbi(_)))) && { self.taken = false; self.alone.take().is_some() }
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
        if self.mind.is_some() { self.ended = Some(Instant::now()); }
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
        let asks = match &tool { Tool::Local(action) => Tool::asks(action, self.mind.is_some()), Tool::Ask(_) => true, Tool::Wait(_) => false, _ => self.unsure() };
        let Some(t) = self.ticket.as_ref().and_then(|t| self.task.propose(t, tool.clone(), asks)) else {
            let long = self.mind.is_some();
            self.stop();
            if long { self.answer = say("That was taking too many steps, and I've stopped. Ask me for it in parts.", "Eran demasiados pasos y lo he dejado. Pídemelo por partes.").into(); }
            return
        };
        if let Tool::Local(Action::App(App::Close, name)) = &tool {
            let name = self.window.as_ref().map_or(name, |w| &w.name);
            self.answer = say(format!("Close {name}? Anything unsaved there may be lost."), format!("¿Cerrar {name}? Lo que no hayas guardado ahí se puede perder."));
        } else if asks { self.asks(&tool); }
        let (words, part) = self.called_so(&tool);
        if let Some(job) = &mut self.job { job.begins(&words, part, asks); }
        self.doing = if asks { None } else { Some(format!("{words}…")) };
        self.words = words;
        (self.action, self.ticket) = (Some(tool), Some(t));
        self.revision += 1;
    }

    fn submit(&mut self, apps: &Apps) {
        // (Paused by the person's hands, only they have it go on.)
        if self.field.text().trim().is_empty() || self.can_go_on() && !by_hand() { return }
        let typed = self.field.text().to_string();
        self.by_voice = self.live.is_some();
        self.field.clear();
        self.maybe = false;
        self.at_hand();
        self.says(&typed);
        if self.writes(&typed) { self.revision += 1; return }
        self.orders(&typed, apps);
    }

    #[cfg(test)]
    fn order(&mut self, said: &str, apps: &Apps) {
        self.says(said);
        self.orders(said, apps);
    }

    /// That, which the person has said, is the order from now on, in place of whatever was going on.
    fn orders(&mut self, said: &str, apps: &Apps) {
        // (What was last done was in a window of theirs: "unmute" may be of that. Who did it knows.)
        let order = parse(said).filter(|order| !(order.vague() && self.chosen.is_some() && self.chats.all.lately(crate::desk::now())));
        // (Whatever it is, but a stop: it asked, and that is the answer.)
        if self.question() && !matches!(order, Some(Action::Stop | Action::Listen)) {
            if let Some(mind) = &mut self.mind { mind.hears(said); }
            self.went(Ok(format!("The person answered: {said}").as_str().into()), apps);
            return
        }
        // (Said in the middle of a job, it is more of it, or a change.)
        if self.led() && !matches!(order, Some(Action::Stop | Action::Listen)) { self.adds(said, apps); return }
        self.stop();
        if matches!(order, Some(Action::Stop | Action::Listen)) { return }
        if order == Some(Action::Help) {
            let thinks = self.chosen.as_ref().map(|c| c.0.name());
            let says = mind::abilities(thinks);
            // (In a conversation it is told, and it goes on.)
            if self.live.is_some() { self.ticket = Some(self.task.start(false)); self.finish(Done::Yes); self.answer = says; } else { self.rest(&says); }
            return
        }
        self.takes(said);
        match order {
            Some(action) => self.begin(Tool::Local(action), apps),
            None => if !self.think(said) {
                self.finish(Done::No);
                self.answer = say("I don't know that one. Try “volume 40” or “open Paint”; or choose an AI for the rest in Settings › Lumbi.", "Eso no lo sé hacer. Prueba «volumen 40» o «abre Paint»; o elige una IA para lo demás en Ajustes › Lumbi.").into();
            },
        }
    }

    fn takes(&mut self, said: &str) {
        self.ticket = Some(self.task.start(false));
        (self.looks, self.tries) = (false, 0);
        self.numbered += 1;
        self.job = Some(Job::new(self.numbered, said));
        self.said = said.into();
    }

    fn act(&mut self, apps: &Apps) -> Option<Timer> {
        if self.task.phase() != Phase::Acting || self.waiting.is_some() { return None }
        let (tool, ticket, owner) = (self.action.take()?, self.ticket.clone()?, self.owner?);
        if !ticket.allows(&tool) { self.stop(); return None }
        if matches!(&tool, Tool::In(_, act) if act.sees()) { self.may_see(); }
        if !self.real { self.did(Done::Yes, apps); return None }
        let action = match tool {
            Tool::Local(Action::Timer(length)) => {
                self.did(Done::Yes, apps);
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
    fn did(&mut self, done: Done, apps: &Apps) {
        if self.mind.is_some() { self.step_went(done, apps); return }
        // (An app nobody has here may be something else said in a way we don't get.)
        if done == Done::NoApp && self.chosen.is_some() && let Some(t) = self.ticket.as_ref().and_then(|t| self.task.again(t)) {
            (self.ticket, self.doing) = (Some(t), None);
            if let Some(job) = &mut self.job { job.went(Some(say("there is none", "no la hay"))); }
            let said = std::mem::take(&mut self.said);
            self.think(&said);
            return
        }
        self.finish(done);
    }

    /// What was typed and is selected, or the last answer: on a worker, as Windows may have others wait for it. (In a trial
    /// nothing of the user's is touched.)
    fn copies(&mut self, answer: bool) {
        let text = if answer { self.answered().unwrap_or_default() } else { self.field.picked() }.to_string();
        if text.is_empty() { return }
        if self.real { _ = std::thread::Builder::new().spawn(move || _ = lumbak_platform::clipboard::copy(&text)); }
        if answer {
            self.copied = Some(Instant::now());
            self.revision += 1;
        }
    }

    /// The pointer goes down on what is written: the caret goes there, or as far as there is selected, or that word.
    fn grasps(&mut self, bar: &Bar, x: f32, y: f32, keeps: bool) {
        let near = |(since, a, b): (Instant, f32, f32)| since.elapsed().as_millis() < unsafe { GetDoubleClickTime() }.into() && (x - a).abs() < 5.0 && (y - b).abs() < 5.0;
        let twice = self.down.take().is_some_and(near);
        // (Of a word, the letter that is under the pointer: not the nearest gap.)
        let at = bar.lumbi_letter(&self.field, if twice { x - 4.0 * bar.screen.scale } else { x });
        self.drags = !twice;
        if !twice { self.down = Some((Instant::now(), x, y)); }
        if if twice { self.field.word(at) } else { self.field.point(at, keeps) } { self.revision += 1; }
    }

    /// A key or a click in its panel. True if it was its own.
    pub fn event(&mut self, e: &Event, bar: &Bar, m: &MSG, apps: &Apps) -> bool {
        if self.owner != Some(bar.screen.input()) || bar.opened() != Some(PANEL) || bar.menu_shown() { return false }
        let held = |key: u16| !cfg!(test) && unsafe { GetKeyState(key.into()) } < 0;
        match *e {
            // Ctrl+C and Ctrl+X.
            Event::Char(_, 0x03) => self.copies(self.field.picked().is_empty()),
            Event::Char(_, 0x18) => {
                self.copies(false);
                if self.field.cut().is_some() { self.revision += 1; }
            }
            // Ctrl+V. (What the user has copied isn't read in a trial.)
            Event::Char(_, 0x16) if self.real && (!self.task.phase().busy() || self.question()) => self.work(|| Reply::Pasted(lumbak_platform::clipboard::text(LONG))),
            Event::Char(_, unit) => {
                // (Typing isn't an order yet: what goes on goes on until Enter.)
                if self.field.typed(unit) { self.revision += 1; }
            }
            Event::Key(_, key @ (0x23..=0x25 | 0x27 | 0x2e)) => {
                let (words, keeps) = (held(VK_CONTROL.0), held(VK_SHIFT.0));
                let changed = match key {
                    0x2e => self.field.delete(words),
                    0x23 => self.field.go(Way::End, words, keeps),
                    0x24 => self.field.go(Way::Home, words, keeps),
                    0x25 => self.field.go(Way::Left, words, keeps),
                    _ => self.field.go(Way::Right, words, keeps),
                };
                if changed { self.revision += 1; }
            }
            Event::Key(_, 0x1b) if self.task.phase().busy() || self.mind.is_some() || self.live.is_some() => self.quit(),
            // (What it opens or uses takes the keyboard from here: that isn't somebody who left.)
            Event::Away(_) => return self.away(),
            Event::Press(_, x, y) => {
                self.at_hand();
                let on = matches!(bar.hit(x, y), Some(Hit::Lumbi(Button::Approve))) && by_hand();
                // (In a conversation another key was there until the question came: that click isn't for it.)
                self.pressed = self.ticket.clone().filter(|_| on && self.live.as_ref().is_none_or(live::Live::read));
                self.drags = false;
                if bar.hit(x, y) == Some(Hit::Lumbi(Button::Field)) { self.grasps(bar, x, y, held(VK_SHIFT.0)); } else { self.down = None; }
                return false
            }
            Event::Move(_, x, _) if self.drags => {
                if self.field.point(bar.lumbi_letter(&self.field, x), true) { self.revision += 1; }
                return false
            }
            Event::Lost(_) => {
                self.drags = false;
                return false
            }
            // (One that began on what is written ends there, wherever it comes up.)
            Event::Click(..) if std::mem::take(&mut self.drags) => {}
            Event::Click(_, x, y) => match bar.hit(x, y) {
                Some(Hit::Lumbi(Button::Stop)) => self.quit(),
                Some(Hit::Lumbi(Button::Mute)) => self.mutes(),
                Some(Hit::Lumbi(Button::Send)) => self.submit(apps),
                Some(Hit::Lumbi(Button::Speak)) => if self.live.is_some() || self.task.phase() == Phase::Listening { self.rest(""); } else { self.called(None); },
                Some(Hit::Lumbi(Button::Approve)) => {
                    // Yes is only a real click, that went down and came up on this very question.
                    if m.hwnd == bar.screen.input() && m.message == WM_LBUTTONUP && by_hand() && !self.question() && let Some(t) = self.pressed.take().and_then(|t| self.task.approve(&t)) {
                        self.ticket = Some(t.clone());
                        if self.lends() { return true }
                        self.approved(t);
                    }
                }
                Some(Hit::Lumbi(Button::Tuck)) => self.tucks = Some(true),
                Some(Hit::Lumbi(Button::Continue)) => if by_hand() { self.resume(apps); },
                Some(Hit::Lumbi(Button::Copy)) => self.copies(true),
                Some(Hit::Lumbi(Button::Wake)) => self.turn(),
                Some(Hit::Lumbi(key @ (Button::Steps(_) | Button::New | Button::Chats | Button::Chat(_) | Button::Delete(_)))) => self.turns_chats(key),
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
        // (Windows' sound devices are others: also the microphones the settings show.)
        if m.message == crate::WM_QUICK { crate::thinks::listen_for_microphones(true, || crate::post(MODELS)); }
        if m.message == WM_TIMER && self.timer == m.wParam.0 && self.timer != 0 {
            if self.demo { self.second += 1; if self.pretends.is_some() { self.act_alive(self.second); } else if self.works { self.act_job(self.second); } else if self.talks { self.act_live(self.second); } else { self.play(self.second); } }
            self.lingers();
            let listening = self.task.phase() == Phase::Listening;
            self.task.expire();
            if self.task.phase() == Phase::Stopped && self.ticket.is_some() {
                let thought = self.mind.is_some();
                let live = self.live.is_some();
                if listening && live { self.rest(say("Nobody has said anything for a while, so I've closed the microphone.", "Hace un rato que nadie dice nada, así que he cerrado el micrófono.")); }
                else if listening { self.rest(say("I didn't hear anything.", "No he oído nada.")); } else { self.clear(); }
                if thought { self.answer = say("That was taking too long, and I've stopped. Try again, or ask me for it in parts.", "Tardaba demasiado y lo he dejado. Vuelve a probar, o pídemelo por partes.").into(); }
            }
        }
        if m.message == HEARD {
            while let Some(heard) = self.ear.as_ref().and_then(|(_, ear)| ear.heard()) { self.heard(heard, apps); }
        }
        if m.message == live::SPOKE { self.spoke(apps); }
        self.pumps(apps);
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
            Reply::Ran(done) => self.did(done, apps),
            Reply::Weighed(how) => self.weighed(how),
            Reply::Went(out) => self.went(out, apps),
            Reply::Pasted(_) => {}
        }
    }

    /// The step that is to be done now, if there is one. The timer it started, which is the pill's.
    pub fn run(&mut self, apps: &Apps) -> Option<Timer> {
        if self.demo || !self.enabled { return None }
        let timer = self.act(apps);
        self.pumps(apps);
        timer
    }

    /// Its trial is of a conversation: `live`.
    pub fn talked(&mut self) { self.talks = true; }

    /// The trial, at that second of it: made-up orders, and a made-up model, that reach nothing.
    pub fn play(&mut self, second: usize) {
        use mind::played;
        match second {
            1 => _ = self.field.paste("volume 40"),
            2 => { self.fresh("volume 40"); self.field.clear(); self.propose(Tool::Local(Action::Volume(Level::Set(40)))); }
            3 => self.finish(Done::Yes),
            4 => { self.listen(); self.hears = true; }
            5 => { self.fresh(say("next song", "siguiente canción")); self.hears = false; }
            6 => self.propose(Tool::Local(Action::Next)),
            7 | 24 => self.stop(),
            8 => { self.fresh(say("close Paint", "cierra Paint")); self.propose(Tool::Local(Action::App(App::Close, "Paint".into()))); }
            // Another order in place of the one it asked about, for the model.
            10 => { self.fresh(say("look for flights to Rome", "busca vuelos a Roma")); self.minds("", None); }
            _ => played(self, second),
        }
        self.tells();
        self.revision += 1;
    }

    /// Somebody made up asks for that.
    fn fresh(&mut self, said: &str) {
        self.says(said);
        self.stop();
        self.takes(said);
    }
}

/// The bar of the main monitor, whose corner is the desktop's.
fn first(bars: &mut [Bar]) -> Option<&mut Bar> {
    let n = bars.iter().position(|b| b.screen.rect.left == 0 && b.screen.rect.top == 0).unwrap_or(0);
    bars.get_mut(n)
}

/// The option to have it answer when it is called, wherever it is.
pub fn wakes() -> &'static str { say("Listen for “Hey Lumbi”", "Escuchar «Oye Lumbi»") }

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
        l.heard(Heard::Open(false), &apps);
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
        l.maybe = false;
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

    /// Shut, it comes up for a question; shut by the person, only the bar says it.
    #[test]
    fn it_does_not_come_up_for_who_shut_it() {
        let mut l = Lumbi::new(false, false);
        l.order("cierra paint", &Apps::default());
        l.tucked = true;
        assert!(l.task.phase() == Phase::Asking && l.needs_panel());
        l.kept = true;
        assert!(!l.needs_panel() && l.brief().is_some_and(|b| b.ends_with('…') && b.chars().count() <= BRIEF + 1));
    }

    /// By another microphone than the one chosen, it says so to who speaks; and turned off, whatever was listened for ends.
    #[test]
    fn it_says_by_which_it_hears_and_closes_at_once() {
        let (mut l, apps) = (Lumbi::new(false, false), Apps::default());
        l.heard(Heard::Open(true), &apps);
        assert!(l.answer.is_empty(), "nobody is speaking to it");
        l.heard(Heard::Wake, &apps);
        assert!(l.task.phase() == Phase::Listening && !l.answer.is_empty());
        let revision = l.revision;
        l.heard(Heard::Talking, &apps);
        assert_eq!(l.revision, revision, "the panel isn't told again for that");
        (l.enabled, l.wake, l.by_voice) = (true, true, true);
        l.turn();
        let mut d = Settings::default();
        assert!(l.settles(&mut d) && d.lumbi_wake && !l.settles(&mut d) && d.lumbi_wake);
    }

    /// What can be copied is an answer: never a question, nor one that isn't whole.
    #[test]
    fn an_answer_is_copied_and_a_question_is_not() {
        let mut l = Lumbi::new(false, false);
        l.copies(true);
        assert!(l.copied.is_none());
        l.rest("Ya");
        l.copies(true);
        assert!(l.answered() == Some("Ya") && l.copied.is_some());
        l.order("cierra paint", &Apps::default());
        assert!(!l.answer.is_empty() && l.answered().is_none() && l.copied.is_none());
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
