//! What Lumbi can't do by itself, thought of by the AI the person chose. What it says is told as it comes; each step it asks
//! for is checked, asked about if it matters, and done by the same hands as an order typed in the box. It is let go of with
//! the task: from then on nothing it says is heard.
use super::*;
use crate::thinks;
use lumbak_core::lumbi::wire::Outcome;
use lumbak_core::lumbi::{Asked, Maker, Switch, asked, brief, told};
use lumbak_platform::brain::{Brain, Trouble, Word};
use std::sync::mpsc::SyncSender;

/// It left word.
pub(super) const THOUGHT: u32 = WM_APP + 90;
/// It told which models it has, which the settings show.
pub const MODELS: u32 = WM_APP + 91;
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
}

/// Its models, for the settings.
pub fn models(chosen: &Settings) {
    if let Some(maker) = Maker::of(&chosen.lumbi_ai) { thinks::look(maker, || crate::post(MODELS)); }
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
        let Some((maker, model)) = self.chosen.clone() else { return false };
        if !maker.program() && model.is_empty() {
            self.finish(Done::No);
            let name = maker.name();
            self.answer = say(format!("Choose which model of {name} thinks for me, in Settings › Widgets › Lumbi."), format!("Elige qué modelo de {name} piensa por mí, en Ajustes › Widgets › Lumbi."));
            return true
        }
        let before = self.last.take_if(|_| true).filter(|l| l.2.elapsed() < RECENT);
        let text = before.map_or_else(|| order.into(), |(said, answer, _)| format!("(A moment ago I asked: {said}\nAnd you answered: {answer})\n\n{order}"));
        let brain = if self.real { Brain::new(maker, &model, brief(false, crate::lang::spanish()), false, Some(text), || crate::post(THOUGHT)) } else { None };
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
        self.mind = Some(Mind { brain, order: order.into(), said: String::new(), reply: None, since: None });
        self.revision += 1;
    }

    pub(super) fn thought(&mut self, apps: &Apps) {
        while let Some(word) = self.mind.as_ref().and_then(|m| m.brain.as_ref()).and_then(Brain::heard) { self.word(word, apps); }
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
            Word::Tool(name, args, reply) => match asked(&name, &args, false) {
                _ if self.task.phase() != Phase::Thinking => _ = reply.send("One step at a time.".into()),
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
            Word::Models(_) => {}
        }
    }

    /// The step is over and that came of it: what comes next is thought of.
    pub(super) fn went(&mut self, out: Outcome) {
        let Some(t) = self.ticket.as_ref().and_then(|t| self.task.again(t)) else { self.stop(); return };
        (self.ticket, self.action, self.window) = (Some(t), None, None);
        self.answer.clear();
        let step = self.task.step();
        self.doing = Some(say(format!("Step {step} done. Thinking…"), format!("Paso {step} hecho. Pensando…")));
        if let Some(reply) = self.mind.as_mut().and_then(|m| m.reply.take()) { _ = reply.send(out); }
        self.revision += 1;
    }

    /// It couldn't even begin: it goes on thinking.
    pub(super) fn refused(&mut self, why: &str) {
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
            _ => {}
        }
    }

    /// It asked something, and what is typed or said next is the answer.
    pub fn question(&self) -> bool { self.task.phase() == Phase::Asking && matches!(self.action, Some(Tool::Ask(_))) }

    /// And it is said, not typed: for a while.
    pub(super) fn hears_answer(&self) -> bool {
        self.by_voice && self.question() && self.mind.as_ref().and_then(|m| m.since).is_some_and(|since| since.elapsed() < ANSWERS)
    }
}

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
        15 | 19 => l.step_went(Done::Yes),
        16 => step(l, "ask", format!(r#"{{"question":"{}"}}"#, say("For which day?", "¿Para qué día?"))),
        17 => _ = l.field.paste(say("Friday", "El viernes")),
        18 => {
            l.field.clear();
            l.went("Friday".into());
            step(l, "wait", r#"{"ms":1000}"#.into());
        }
        _ => return,
    }
    l.revision += 1;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{Receiver, sync_channel};

    fn thinking() -> Lumbi {
        let mut l = Lumbi::new(false, false);
        (l.enabled, l.chosen, l.owner) = (true, Some((Maker::of("claude_cli").unwrap(), String::new())), Some(HWND(1 as _)));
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
        l.chosen = Some((Maker::of("openai").unwrap(), String::new()));
        l.order("cuéntame un chiste", &Apps::default());
        assert!(l.task.phase() == Phase::Failed && l.mind.is_none() && l.answer.contains("OpenAI"));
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
