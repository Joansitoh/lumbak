//! What Lumbi can't do by itself, thought of by the AI the person chose. What it says is told as it comes; each step it asks
//! for is checked, asked about if it matters, and done by the same hands as an order typed in the box. It is let go of with
//! the task: from then on nothing it says is heard.
use super::*;
use crate::thinks;
use lumbak_core::lumbi::judge::Kind;
use lumbak_core::lumbi::{Asked, Key, Maker, Switch, asked, brief, told};
use lumbak_platform::brain::{Brain, Trouble, Word};
use lumbak_platform::hands::{About, Felt, Hands, Watch};
use std::sync::mpsc::SyncSender;

/// It left word.
pub(super) const THOUGHT: u32 = WM_APP + 90;
/// It told which models it has, which the settings show.
pub const MODELS: u32 = WM_APP + 91;
/// The person took the mouse or the keyboard.
pub(super) const FELT: u32 = WM_APP + 92;
/// How long it waits, paused, for the person to have it go on.
const PATIENCE: Duration = Duration::from_secs(120);
/// How many steps in a row may find another thing than was expected.
const WRONG: u8 = 4;
/// How long what was said before still counts, so that "and now close it" is understood.
const RECENT: Duration = Duration::from_secs(300);
/// How long an answer is listened for, when the task began with the voice.
const ANSWERS: Duration = Duration::from_secs(12);

pub(super) struct Mind {
    /// (None in a trial, where what it says is made up.)
    brain: Option<Brain>,
    order: String,
    /// What it said since the last step, whole.
    said: String,
    /// Where what comes of the step that goes on is waited for.
    reply: Option<SyncSender<Outcome>>,
    since: Option<Instant>,
    /// What sees and uses the window in front, once a step is about it.
    hands: Option<Hands>,
    /// What tells when the person takes over, once a step has `used` the window; and of Esc, once the keyboard is elsewhere.
    watch: Option<Watch>,
    used: bool,
    /// Whose windows it was let see, in this task: a yes is for that app's alone.
    seen: Vec<String>,
    /// It may see any: the person said so in the settings.
    sees: bool,
    /// What the step is about, and whether it is to be asked.
    about: Option<(About, bool)>,
    wrong: u8,
}

/// Its models, for the settings.
pub fn models(chosen: &Settings) {
    if let Some(maker) = Maker::of(&chosen.lumbi_ai) { thinks::look(maker, &chosen.lumbi_model, || crate::post(MODELS)); }
    thinks::listen_for_microphones(false, || crate::post(MODELS));
}

/// What it can do, with a few things to try: with whoever thinks for it, if somebody does.
pub(super) fn abilities(thinks: Option<&str>) -> String {
    let own = say("On my own I open apps, set the volume and start timers: “open Paint”, “volume 40”, “timer 5 min”.", "Por mi cuenta abro aplicaciones, ajusto el volumen y pongo temporizadores: «abre Paint», «volumen 40», «temporizador 5 min».");
    let more = match thinks {
        Some(name) => say(format!("With {name} I also answer, write for you and use your windows, if you let me see them: “what's on my screen?”, “write a thank-you message”."), format!("Con {name} también respondo, escribo por ti y uso tus ventanas, si me dejas verlas: «¿qué hay en mi pantalla?», «escribe un mensaje de agradecimiento».")),
        None => say("To answer, write for you or see your screen I need an AI: choose one in Settings › Lumbi.".into(), "Para responder, escribir por ti o ver tu pantalla necesito una IA: elígela en Ajustes › Lumbi.".into()),
    };
    format!("{own} {more}")
}

/// What it is doing, in a few words.
pub(super) fn doing(tool: &Tool) -> Option<String> {
    Some(match tool {
        Tool::Local(Action::App(App::Open, name)) => say(format!("Opening {name}…"), format!("Abriendo {name}…")),
        Tool::Local(Action::App(App::Switch, name)) => say(format!("Going to {name}…"), format!("Yendo a {name}…")),
        Tool::Local(Action::App(App::Close, name)) => say(format!("Closing {name}…"), format!("Cerrando {name}…")),
        Tool::Local(Action::Web(words)) => say(format!("Searching for “{words}”…"), format!("Buscando «{words}»…")),
        Tool::Wait(_) => say("Waiting a moment…", "Esperando un momento…").into(),
        _ => return None,
    })
}

/// What is asked before a step of its own, naming it.
fn question(action: &Action) -> String {
    match action {
        Action::Web(words) => say(format!("Search the web for “{words}”? Google will see it."), format!("¿Buscar «{words}» en la web? Google lo verá.")),
        Action::Lock => say("Lock this PC?", "¿Bloquear este PC?").into(),
        Action::Switch(kind, on) => {
            let what = if *kind == Switch::Wifi { "Wi-Fi" } else { "Bluetooth" };
            if *on { say(format!("Turn {what} on?"), format!("¿Encender el {what}?")) } else { say(format!("Turn {what} off?"), format!("¿Apagar el {what}?")) }
        }
        _ => String::new(),
    }
}

impl Lumbi {
    /// The AI takes that order. False: there is none.
    pub(super) fn think(&mut self, order: &str) -> bool {
        let Some((maker, model, effort)) = self.chosen.clone() else { return false };
        if !maker.program() && model.is_empty() {
            self.finish(Done::No);
            let name = maker.name();
            self.answer = say(format!("Choose which model of {name} thinks for me, in Settings › Lumbi."), format!("Elige qué modelo de {name} piensa por mí, en Ajustes › Lumbi."));
            return true
        }
        let before = self.last.take_if(|_| true).filter(|l| l.2.elapsed() < RECENT);
        let text = before.map_or_else(|| order.into(), |(said, answer, _)| format!("(A moment ago I asked: {said}\nAnd you answered: {answer})\n\n{order}"));
        let text = self.live.as_ref().map_or(text, |live| live.asks(order));
        let brain = if self.real { Brain::new(maker, &model, &effort, brief(true, crate::lang::spanish()), true, Some(text), || crate::post(THOUGHT)) } else { None };
        if self.real && brain.is_none() {
            self.lost(Trouble::Broken);
            return true
        }
        self.minds(order, brain);
        true
    }

    pub(super) fn minds(&mut self, order: &str, brain: Option<Brain>) {
        let Some(t) = self.ticket.as_ref().and_then(|t| self.task.lengthen(t)) else { self.stop(); return };
        self.ticket = Some(t);
        self.mind = Some(Mind { brain, order: order.into(), said: String::new(), reply: None, since: None, hands: None, watch: None, used: false, seen: Vec::new(), sees: self.sees, about: None, wrong: 0 });
        self.revision += 1;
    }

    pub(super) fn thought(&mut self, apps: &Apps) {
        // (Paused, what it says waits there.)
        while self.task.phase() != Phase::Paused
            && let Some(word) = self.mind.as_ref().and_then(|m| m.brain.as_ref()).and_then(Brain::heard)
        {
            self.word(word, apps);
        }
    }

    /// It ends, and that is what the person can do about it.
    fn lost(&mut self, why: Trouble) {
        let maker = self.chosen.as_ref().map(|c| c.0);
        self.finish(Done::No);
        if let Some(maker) = maker { self.answer = thinks::trouble(why, maker); }
    }

    fn ends(&mut self, answer: String) {
        let order = self.mind.as_mut().map(|m| std::mem::take(&mut m.order)).unwrap_or_default();
        self.finish(Done::Yes);
        self.last = Some((order, answer.clone(), Instant::now()));
        self.answer = answer;
    }

    pub(super) fn word(&mut self, word: Word, apps: &Apps) {
        if !self.ticket.as_ref().is_some_and(|t| self.task.accepts(t)) { self.stop(); return }
        let Some(mind) = &mut self.mind else { return };
        self.revision += 1;
        match word {
            // (While a step is asked about, what is told is the question.)
            Word::Text(text) => if mind.said.len() < 1 << 16 {
                mind.said += &text;
                if self.task.phase() == Phase::Thinking { self.answer = told(&mind.said); }
            },
            Word::Tool(name, args, reply) => match asked(&name, &args, true) {
                // (Also while the last one is still being looked at.)
                _ if mind.reply.is_some() || self.task.phase() != Phase::Thinking => _ = reply.send("One step at a time.".into()),
                Err(why) => _ = reply.send(why.into()),
                Ok(Asked::Done(text)) => self.ends(text),
                Ok(Asked::Do(tool)) => {
                    mind.said.clear();
                    mind.reply = Some(reply);
                    self.answer.clear();
                    self.begin(tool, apps);
                }
            },
            Word::Over(Ok(())) => {
                let text = told(&mind.said);
                self.ends(text);
            }
            Word::Over(Err(why)) => self.lost(why),
            Word::Models(..) => {}
        }
    }

    /// The step is over and that came of it: what comes next is thought of.
    pub(super) fn went(&mut self, mut out: Outcome) {
        let Some(t) = self.ticket.as_ref().and_then(|t| self.task.again(t)) else { self.stop(); return };
        (self.ticket, self.action, self.window) = (Some(t), None, None);
        self.answer.clear();
        let step = self.task.step();
        self.doing = Some(say(format!("Step {step} done. Thinking…"), format!("Paso {step} hecho. Pensando…")));
        if let Some(live) = &mut self.live { out.text += &live.added(); }
        if let Some(reply) = self.mind.as_mut().and_then(|m| m.reply.take()) { _ = reply.send(out); }
        self.revision += 1;
    }

    /// It couldn't even begin: it goes on thinking.
    pub(super) fn refused(&mut self, why: &str) {
        if self.mind.as_mut().is_some_and(|m| { m.wrong += 1; m.wrong >= WRONG }) {
            self.finish(Done::No);
            self.answer = say("What I found there wasn't what I expected, so I've stopped. Bring that window to the front and try again.", "Lo que he encontrado no era lo que esperaba, así que lo he dejado. Trae esa ventana al frente y vuelve a probar.").into();
            return
        }
        if let Some(reply) = self.mind.as_mut().and_then(|m| m.reply.take()) { _ = reply.send(why.into()); }
    }

    pub(super) fn step_went(&mut self, done: Done) {
        self.went(match done {
            Done::Yes => "Done.",
            Done::No => "It couldn't be done.",
            Done::NoApp => "There is no such app, or it has no window.",
        }.into());
    }

    /// What is told while that waits for a yes, or for an answer.
    pub(super) fn asks(&mut self, tool: &Tool) {
        match tool {
            Tool::Ask(words) => {
                self.answer.clone_from(words);
                if let Some(mind) = &mut self.mind { mind.since = Some(Instant::now()); }
            }
            Tool::Local(action) => self.answer = question(action),
            _ => if let Some((about, _)) = self.mind.as_ref().and_then(|m| m.about.as_ref()) {
                let to = self.chosen.as_ref().map_or_else(|| say("your AI", "tu IA"), |c| c.0.name());
                self.answer = step_question(tool, about, to);
            },
        }
    }

    /// It asked something, and what is typed or said next is the answer.
    pub fn question(&self) -> bool { self.task.phase() == Phase::Asking && matches!(self.action, Some(Tool::Ask(_))) }

    /// And it is said, not typed: for a while.
    pub(super) fn hears_answer(&self) -> bool {
        self.by_voice && self.question() && self.mind.as_ref().and_then(|m| m.since).is_some_and(|since| since.elapsed() < ANSWERS)
    }
}

fn about(kind: Kind, name: &str) -> About { About { kind, name: name.into(), app: "Edge".into(), holds: String::new() } }

/// What the made-up model does at that second of the trial.
pub(super) fn played(l: &mut Lumbi, second: usize) {
    let step = |l: &mut Lumbi, name: &str, args: String| l.word(Word::Tool(name.into(), args, std::sync::mpsc::sync_channel(1).0), &Apps::default());
    match second {
        11 => l.word(Word::Text(say("I'll look it up for you.", "Voy a buscarlo.").into()), &Apps::default()),
        12 => step(l, "order", r#"{"text":"search flights to rome"}"#.into()),
        // (The yes of a person who isn't there, to something that isn't done.)
        14 => {
            l.ticket = l.ticket.take().and_then(|t| l.task.approve(&t));
            l.answer.clear();
        }
        15 => {
            l.step_went(Done::Yes);
            step(l, "look", String::new());
            l.weighed(Weighed::Go(about(Kind::Other, "")));
        }
        17 => {
            l.ticket = l.ticket.take().and_then(|t| l.task.approve(&t));
            l.may_see();
            l.answer.clear();
            l.doing = l.does(&Tool::Look);
        }
        18 => {
            l.step_went(Done::Yes);
            step(l, "press", r#"{"number":3}"#.into());
            l.weighed(Weighed::Go(about(Kind::Link, say("Flights", "Vuelos"))));
        }
        19 => l.pause(),
        20 => l.resume(&Apps::default()),
        21 => step(l, "ask", format!(r#"{{"question":"{}"}}"#, say("For which day?", "¿Para qué día?"))),
        22 => {
            l.went("Friday".into());
            l.word(Word::Text(say("There are three on Friday: the first leaves at 9:15.", "El viernes hay tres: el primero sale a las 9:15.").into()), &Apps::default());
        }
        23 => l.word(Word::Over(Ok(())), &Apps::default()),
        _ => return,
    }
    l.revision += 1;
}

/// What is asked before a step in somebody's window: what it is on, and whose. (Its name is the window's word, and is in quotes.)
fn step_question(tool: &Tool, About { kind, name, app, holds }: &About, to: &str) -> String {
    match tool {
        Tool::Look | Tool::Controls => say(
            format!("May I see {app}? A picture of that window, or the names in it, go to {to} during this task. If so, press “Allow once”."),
            format!("¿Puedo ver {app}? Una imagen de esa ventana, o los nombres que hay en ella, irán a {to} durante esta tarea. Si te parece bien, pulsa «Permitir una vez»."),
        ),
        Tool::Key(Key::Enter) if !holds.is_empty() => say(format!("Press Enter in {app}, with this written: “{holds}”?"), format!("¿Pulsar Intro en {app}, con esto escrito: «{holds}»?")),
        Tool::Key(Key::Enter) => say(format!("Press Enter in {app}?"), format!("¿Pulsar Intro en {app}?")),
        Tool::Key(_) => say(format!("Press a key on “{name}” in {app}?"), format!("¿Pulsar una tecla en «{name}» de {app}?")),
        Tool::Type(text) => say(format!("Type this in {app}: “{text}”?"), format!("¿Escribir esto en {app}: «{text}»?")),
        _ if name.is_empty() || *kind == Kind::Other => say(format!("Click there in {app}? I can't tell what it does."), format!("¿Hacer clic ahí en {app}? No sé qué hace.")),
        _ => say(format!("Press “{name}” in {app}?"), format!("¿Pulsar «{name}» en {app}?")),
    }
}

/// The steps in the window in front.
impl Lumbi {
    /// It is found and judged first. (In a trial there is no window: what comes of it is made up.)
    pub(super) fn weigh(&mut self, tool: Tool) {
        let Some(mind) = &mut self.mind else { self.stop(); return };
        if !mind.sees && mind.seen.is_empty() && !matches!(tool, Tool::Look | Tool::Controls) { self.refused("Look at the window first."); return }
        self.action = Some(tool.clone());
        if !self.real { return }
        if mind.hands.is_none() { mind.hands = Hands::new(); }
        let (Some(hands), Some(ticket)) = (&mind.hands, &self.ticket) else { self.lost(Trouble::Broken); return };
        let (send, receive) = mpsc::sync_channel(1);
        self.waiting = Some(receive);
        hands.weigh(tool, ticket.clone(), move |how| if send.send(Reply::Weighed(how)).is_ok() { crate::post(CAME); });
    }

    pub(super) fn weighed(&mut self, how: Weighed) {
        let (Some(tool), Some(mind)) = (self.action.take(), &mut self.mind) else { self.stop(); return };
        mind.about = match how {
            Weighed::Never(why) => { self.refused(why); return }
            Weighed::Ask(about) => Some((about, true)),
            Weighed::Go(about) => {
                let asks = !mind.sees && !mind.seen.contains(&about.app);
                Some((about, asks))
            }
        };
        mind.wrong = 0;
        self.propose(tool);
    }

    /// It was said yes to, or needs none: for the rest of this task, in that app.
    pub(super) fn may_see(&mut self) {
        if let Some(mind) = &mut self.mind && let Some((about, _)) = &mind.about && !mind.seen.contains(&about.app) { mind.seen.push(about.app.clone()); }
    }

    pub(super) fn unsure(&self) -> bool { self.mind.as_ref().and_then(|m| m.about.as_ref()).is_none_or(|a| a.1) }

    /// What it is doing, with whose window it is on.
    pub(super) fn does(&self, tool: &Tool) -> Option<String> {
        let about = self.mind.as_ref().and_then(|m| m.about.as_ref()).map(|a| &a.0);
        Some(match (tool, about) {
            (Tool::Look | Tool::Controls, Some(About { app, .. })) => say(format!("Looking at {app}…"), format!("Mirando {app}…")),
            (Tool::Type(_), Some(About { app, .. })) => say(format!("Typing in {app}…"), format!("Escribiendo en {app}…")),
            (Tool::Press(_) | Tool::Click(..) | Tool::Key(_) | Tool::Scroll(_), Some(About { app, .. })) => say(format!("Using {app}…"), format!("Usando {app}…")),
            _ => return doing(tool),
        })
    }

    /// The step is done, by its own thread. What uses the mouse or the keyboard is done only while the person's are heard.
    pub(super) fn reach(&mut self, tool: Tool, ticket: Ticket) {
        let Some(mind) = &mut self.mind else { self.stop(); return };
        if !matches!(tool, Tool::Look | Tool::Controls) && !mind.used {
            if mind.watch.is_none() { mind.watch = Watch::new(|| crate::post(FELT)); }
            mind.used = true;
            let Some(watch) = &mind.watch else { self.lost(Trouble::Broken); return };
            // (Who has just said yes still has the hand there.)
            watch.calm();
        }
        if let Some(watch) = mind.watch.as_ref().filter(|_| mind.used) { watch.hold(Some(ticket.clone())); }
        let Some(hands) = &mind.hands else { self.lost(Trouble::Broken); return };
        let (send, receive) = mpsc::sync_channel(1);
        self.waiting = Some(receive);
        hands.go(tool, ticket, move |out| if send.send(Reply::Went(out)).is_ok() { crate::post(CAME); });
    }

    /// What the person's hands end: what is thought or done now, and not a question to them.
    pub(super) fn hold(&self) {
        let Some(watch) = self.mind.as_ref().filter(|m| m.used).and_then(|m| m.watch.as_ref()) else { return };
        watch.hold(self.ticket.clone().filter(|_| matches!(self.task.phase(), Phase::Thinking | Phase::Acting)));
    }

    /// The keyboard went to another window, and it goes on: Esc is heard there too.
    pub(super) fn left(&mut self) {
        self.alone = Some(Instant::now());
        if let Some(mind) = self.mind.as_mut().filter(|m| self.real && m.watch.is_none()) { mind.watch = Watch::new(|| crate::post(FELT)); }
    }

    pub(super) fn calm(&self) {
        if let Some(watch) = self.mind.as_ref().and_then(|m| m.watch.as_ref()) { watch.calm(); }
    }

    /// It uses the window: the place of a second key is kept beside the stop, so that this never moves.
    pub fn uses(&self) -> bool { self.mind.as_ref().is_some_and(|m| m.used) || self.can_go_on() }

    pub fn can_go_on(&self) -> bool { self.task.phase() == Phase::Paused && self.mind.is_some() }

    pub(super) fn felt(&mut self) {
        while let Some(what) = self.mind.as_ref().and_then(|m| m.watch.as_ref()).and_then(Watch::felt) {
            match what { Felt::Escape => self.quit(), Felt::Hands => self.pause() }
        }
    }

    pub(super) fn pause(&mut self) {
        self.task.interrupt();
        if !self.can_go_on() { return }
        (self.waiting, self.action, self.window, self.ticket, self.doing) = (None, None, None, None, None);
        self.answer = say("You took over, so I've paused.", "Has cogido tú el control y me he parado.").into();
        if let Some(mind) = &mut self.mind {
            mind.since = Some(Instant::now());
            if let Some(hands) = &mind.hands { hands.forget(); }
        }
        self.revision += 1;
    }

    /// By the person's own click. What it was on is looked at anew.
    pub(super) fn resume(&mut self, apps: &Apps) {
        if !self.can_go_on() { return }
        self.ticket = self.task.resume();
        self.answer.clear();
        self.calm();
        if let Some(reply) = self.mind.as_mut().and_then(|m| m.reply.take()) { _ = reply.send("The person used the PC in the middle of that step, and now lets you go on. Look at the window again first.".into()); }
        self.revision += 1;
        self.thought(apps);
    }

    /// Paused, it doesn't wait for ever.
    pub(super) fn tires(&mut self) {
        if self.can_go_on() && self.mind.as_ref().and_then(|m| m.since).is_some_and(|s| s.elapsed() > PATIENCE) { self.stop(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{Receiver, sync_channel};

    fn thinking() -> Lumbi {
        let mut l = Lumbi::new(false, false);
        (l.enabled, l.chosen, l.owner) = (true, Some((Maker::of("claude_cli").unwrap(), String::new(), String::new())), Some(HWND(1 as _)));
        l.order("cuéntame un chiste y sube el volumen", &Apps::default());
        assert!(l.task.phase() == Phase::Thinking && l.mind.is_some());
        l
    }

    fn step(l: &mut Lumbi, name: &str, args: &str) -> Receiver<Outcome> {
        let (send, came) = sync_channel(1);
        l.word(Word::Tool(name.into(), args.into(), send), &Apps::default());
        came
    }

    /// It says something, a step is done and told of, one that isn't ours is turned down, and it ends with its last words.
    #[test]
    fn it_is_heard_step_by_step() {
        let (mut l, apps) = (thinking(), Apps::default());
        l.word(Word::Text("Voy a ".into()), &Apps::default());
        l.word(Word::Text("**ello**".into()), &Apps::default());
        assert_eq!(l.answer, "Voy a ello");
        assert!(step(&mut l, "shell", r#"{"text":"dir"}"#).try_recv().is_ok() && l.task.phase() == Phase::Thinking);
        let came = step(&mut l, "order", r#"{"text":"volume up"}"#);
        assert!(l.task.phase() == Phase::Acting && came.try_recv().is_err());
        assert!(step(&mut l, "order", r#"{"text":"mute"}"#).try_recv().is_ok_and(|o| o.text.contains("One step")));
        l.run(&apps);
        assert!(l.task.phase() == Phase::Thinking && came.try_recv().is_ok_and(|o| o.text == "Done.") && l.doing.is_some());
        l.word(Word::Text("Hecho.".into()), &Apps::default());
        l.word(Word::Over(Ok(())), &Apps::default());
        assert!(l.task.phase() == Phase::Done && l.answer == "Hecho." && l.mind.is_none() && l.last.is_some());
    }

    /// What it asks for that matters waits for the person; an answer isn't a yes; and a stop, or another order, drops it.
    #[test]
    fn it_neither_says_yes_nor_goes_on_after_a_stop() {
        for order in ["search cats", "lock", "wifi off"] {
            let mut l = thinking();
            let came = step(&mut l, "order", &format!(r#"{{"text":"{order}"}}"#));
            assert!(l.task.phase() == Phase::Asking && !l.answer.is_empty() && !l.question() && came.try_recv().is_err());
            l.word(Word::Text("yes, go on".into()), &Apps::default());
            _ = l.run(&Apps::default());
            assert!(l.task.phase() == Phase::Asking && !l.answer.contains("yes"));
            let ticket = l.ticket.clone().unwrap();
            l.order("para", &Apps::default());
            assert!(l.task.phase() == Phase::Stopped && !ticket.live() && l.mind.is_none() && came.recv().is_err());
        }
        let mut l = thinking();
        let came = step(&mut l, "ask", r#"{"question":"¿Cuál?"}"#);
        assert!(l.question() && l.answer == "¿Cuál?");
        l.order("el segundo", &Apps::default());
        assert!(l.task.phase() == Phase::Thinking && came.recv().unwrap().text.contains("el segundo"));
        let came = step(&mut l, "ask", r#"{"question":"¿Seguro?"}"#);
        l.order("para", &Apps::default());
        assert!(l.task.phase() == Phase::Stopped && came.recv().is_err());
    }

    #[test]
    fn what_is_wrong_is_told_and_nobody_else_is_asked() {
        for why in [Trouble::NoKey, Trouble::BadKey, Trouble::NoCredit, Trouble::NoModel, Trouble::Busy, Trouble::Offline, Trouble::NoProgram, Trouble::SignedOut, Trouble::Itself, Trouble::Broken] {
            let mut l = thinking();
            l.word(Word::Over(Err(why)), &Apps::default());
            assert!(l.task.phase() == Phase::Failed && l.answer.contains("Claude") && l.mind.is_none());
        }
        let mut l = Lumbi::new(false, false);
        l.order("cuéntame un chiste", &Apps::default());
        assert!(l.task.phase() == Phase::Failed && l.mind.is_none(), "with nobody chosen nobody is asked");
        l.chosen = Some((Maker::of("openai").unwrap(), String::new(), String::new()));
        l.order("cuéntame un chiste", &Apps::default());
        assert!(l.task.phase() == Phase::Failed && l.mind.is_none() && l.answer.contains("OpenAI"));
    }

    /// What it can do is answered at once, by itself: nobody is asked; and it says what is missing for the rest.
    #[test]
    fn what_it_can_do_it_tells_itself() {
        let mut l = Lumbi::new(false, false);
        l.order("¿qué puedes hacer?", &Apps::default());
        assert!(l.task.phase() == Phase::Idle && l.answer.contains("Paint") && l.answer.contains("Lumbi") && l.mind.is_none());
        l.chosen = Some((Maker::of("antigravity").unwrap(), String::new(), String::new()));
        l.order("what can you do?", &Apps::default());
        assert!(l.task.phase() == Phase::Idle && l.answer.contains("Antigravity") && l.mind.is_none());
        // (While it asks something, that is an answer like any other.)
        let mut l = thinking();
        let came = step(&mut l, "ask", r#"{"question":"¿Cuál?"}"#);
        l.order("ayuda", &Apps::default());
        assert!(came.recv().unwrap().text.contains("ayuda"));
    }

    /// To see it needs a yes, once in the task; what it presses is asked by what it is; and before it has seen it does nothing.
    #[test]
    fn it_sees_only_with_a_yes() {
        let apps = Apps::default();
        let mut l = thinking();
        assert!(step(&mut l, "press", r#"{"number":1}"#).try_recv().is_ok_and(|o| o.text.contains("Look")));
        let came = step(&mut l, "controls", "");
        l.weighed(Weighed::Go(about(Kind::Other, "")));
        assert!(l.task.phase() == Phase::Asking && l.answer.contains("Edge") && l.answer.contains("Claude"));
        l.run(&apps);
        assert!(came.try_recv().is_err());
        l.ticket = l.task.approve(&l.ticket.clone().unwrap());
        l.run(&apps);
        assert!(came.try_recv().is_ok() && l.task.phase() == Phase::Thinking);
        // (From here on, only what matters.)
        let came = step(&mut l, "look", "");
        l.weighed(Weighed::Go(about(Kind::Other, "")));
        l.run(&apps);
        assert!(came.try_recv().is_ok());
        // (Another app's window is another question.)
        let mut other = thinking();
        other.mind.as_mut().unwrap().seen.push("Edge".into());
        let unseen = step(&mut other, "look", "");
        other.weighed(Weighed::Go(About { app: "Mail".into(), ..about(Kind::Other, "") }));
        assert!(other.task.phase() == Phase::Asking && other.answer.contains("Mail") && unseen.try_recv().is_err());
        let came = step(&mut l, "press", r#"{"number":2}"#);
        assert!(step(&mut l, "press", r#"{"number":3}"#).try_recv().is_ok_and(|o| o.text.contains("One step")) && came.try_recv().is_err());
        l.weighed(Weighed::Ask(about(Kind::Button, "Send")));
        assert!(l.task.phase() == Phase::Asking && l.answer.contains("Send") && came.try_recv().is_err());
        l.stop();
        assert!(came.recv().is_err());
    }

    /// The person's hands pause it: what it was doing isn't done, what it says waits, and only their click has it go on.
    #[test]
    fn the_persons_hands_pause_it() {
        let mut l = thinking();
        l.mind.as_mut().unwrap().sees = true;
        let came = step(&mut l, "type", r#"{"text":"hola"}"#);
        l.weighed(Weighed::Go(about(Kind::Edit, "")));
        let ticket = l.ticket.clone().unwrap();
        assert_eq!(l.task.phase(), Phase::Acting);
        l.pause();
        assert!(l.can_go_on() && !ticket.live() && came.try_recv().is_err() && l.act(&Apps::default()).is_none());
        l.resume(&Apps::default());
        assert!(l.task.phase() == Phase::Thinking && came.try_recv().is_ok_and(|o| o.text.contains("Look")));
        l.pause();
        l.order("volumen 40", &Apps::default());
        assert!(l.task.phase() == Phase::Acting && l.mind.is_none(), "another order is another task");
        // (A question isn't anything it does: the hand that goes to answer it doesn't pause it.)
        let mut l = thinking();
        _ = step(&mut l, "order", r#"{"text":"lock"}"#);
        l.pause();
        assert_eq!(l.task.phase(), Phase::Asking);
    }

    #[test]
    fn it_leaves_what_is_never_as_it_expected() {
        let mut l = thinking();
        l.mind.as_mut().unwrap().sees = true;
        for n in 1..=WRONG {
            assert_eq!(l.task.phase(), Phase::Thinking, "{n}");
            _ = step(&mut l, "press", r#"{"number":1}"#);
            l.weighed(Weighed::Never("no"));
        }
        assert!(l.task.phase() == Phase::Failed && l.mind.is_none());
    }

    /// It never comes to an end by itself: the task does.
    #[test]
    fn its_steps_have_an_end() {
        let mut l = thinking();
        for _ in 0..lumbak_core::lumbi::STEPS {
            _ = step(&mut l, "order", r#"{"text":"next"}"#);
            l.run(&Apps::default());
        }
        assert_eq!(l.task.phase(), Phase::Thinking);
        let came = step(&mut l, "order", r#"{"text":"next"}"#);
        assert!(l.task.phase() == Phase::Stopped && came.recv().is_err() && !l.answer.is_empty());
    }
}
