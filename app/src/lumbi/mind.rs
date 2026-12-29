//! What Lumbi can't do by itself, thought of by the AI the person chose. What it says is told as it comes; each step it asks
//! for is checked, asked about if it matters, and done by the same hands as an order typed in the box. It is let go of with
//! the task: from then on nothing it says is heard.
use super::*;
use crate::thinks;
use lumbak_core::lumbi::job::Rounds;
use lumbak_core::lumbi::judge::{self, Kind};
use lumbak_core::lumbi::{Act, Asked, EXPECTS, Maker, Step, answer, asked, brief, chats, told};
use lumbak_platform::brain::{Brain, Trouble, Word};
use lumbak_platform::hands::{About, Felt, Hands, Leave, Watch};
use std::collections::VecDeque;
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
const WRONG: u8 = 6;
/// How many times it may say what it is going to do.
const PLANS: u8 = 5;
/// How long the panel says a step that is done, before it says that it thinks.
const LINGERS: Duration = Duration::from_millis(1500);
/// How long an answer is listened for, when the task began with the voice.
const ANSWERS: Duration = Duration::from_secs(12);

pub(super) struct Mind {
    /// (None in a trial, where what it says is made up.)
    brain: Option<Brain>,
    /// All the person asked for in it, in their words; and what they said that it hasn't been told yet.
    orders: String,
    added: Vec<String>,
    /// They called it in the middle of it: what they say next is more of that.
    called: Option<Instant>,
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
    /// The step that goes on, and which part of its plan it is of; those that come after it, that it asked for in one go; what came of
    /// those before, if there were several; and whether the rest is left, for the person was asked in the middle of them.
    tool: Option<Tool>,
    part: Option<u8>,
    rest: VecDeque<Step>,
    several: bool,
    report: Vec<String>,
    halts: bool,
    /// What the step is about, whether it is to be asked, and whether that is only for leave to see the window.
    about: Option<(About, bool, bool)>,
    wrong: u8,
    plans: u8,
    rounds: Rounds,
    /// When the last one was done.
    acted: Option<Instant>,
}

impl Mind {
    /// It has used the mouse or the keyboard.
    pub(super) fn uses(&self) -> bool { self.used }

    /// The person has pressed something since this was last asked.
    pub(super) fn touched(&self) -> bool { self.watch.as_ref().is_some_and(Watch::touched) }

    pub(super) fn hears(&mut self, said: &str) { self.orders = format!("{}\n{said}", self.orders); }

    /// What the person said meanwhile, for who thinks: once.
    fn news(&mut self) -> String { if self.added.is_empty() { String::new() } else { format!("\nThe person says this now, in the middle of the task: “{}”. Go by it: it adds to the task, corrects it, takes its place, or is for once it is finished.", std::mem::take(&mut self.added).join("\n")) } }

    /// Whoever thinks is told that, with what came of the steps before it if there were several, and what the person said.
    fn tells(&mut self, mut out: Outcome) {
        if self.several {
            self.report.push(format!("{}. {}", self.report.len() + 1, out.text));
            if !self.rest.is_empty() { self.report.push("The rest of the list wasn't done.".into()); }
            out.text = self.report.join("\n");
        }
        self.rest.clear();
        self.report.clear();
        // (With nobody waiting for it, what the person said waits for the next time.)
        let Some(reply) = self.reply.take() else { return };
        out.text += &self.news();
        _ = reply.send(out);
    }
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

impl Lumbi {
    /// The AI takes that order. False: there is none.
    pub(super) fn think(&mut self, order: &str) -> bool {
        let Some((maker, model, _)) = self.chosen.clone() else { return false };
        if !maker.program() && model.is_empty() {
            self.finish(Done::No);
            let name = maker.name();
            self.answer = say(format!("Choose which model of {name} thinks for me, in Settings › Lumbi."), format!("Elige qué modelo de {name} piensa por mí, en Ajustes › Lumbi."));
            return true
        }
        // (With the chat until now, so that "and now close it" is understood.)
        let mut text = self.chats.all.context(order);
        if self.live.is_some() { text = format!("(We are talking aloud.)\n{text}"); }
        let brain = self.brain(text);
        if self.real && brain.is_none() {
            self.lost(Trouble::Broken);
            return true
        }
        self.minds(order, brain);
        true
    }

    /// Whoever was chosen, asked that. None: it can't be, or this is a trial.
    fn brain(&self, text: String) -> Option<Brain> {
        let (maker, model, effort) = self.chosen.as_ref().filter(|_| self.real)?;
        Brain::new(maker, model, effort, brief(true, crate::lang::spanish()), true, Some(text), || crate::post(THOUGHT))
    }

    pub(super) fn minds(&mut self, order: &str, brain: Option<Brain>) {
        let Some(t) = self.ticket.as_ref().and_then(|t| self.task.lengthen(t)) else { self.stop(); return };
        self.ticket = Some(t);
        if let Some(job) = &mut self.job { job.led = true; }
        self.mind = Some(Mind {
            brain, orders: order.into(), added: Vec::new(), called: None, said: String::new(), reply: None, since: None, hands: None, watch: None, used: false, seen: Vec::new(), sees: self.sees,
            tool: None, part: None, rest: VecDeque::new(), several: false, report: Vec::new(), halts: false, about: None, wrong: 0, plans: 0, rounds: Rounds::default(), acted: None,
        });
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
        self.finish(Done::Yes);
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
                if self.task.phase() == Phase::Thinking { self.answer = answer(&mind.said); }
            },
            Word::Tool(name, args, reply) => match asked(&name, &args, true) {
                // (Also while the last one is still being looked at.)
                _ if mind.reply.is_some() || self.task.phase() != Phase::Thinking => _ = reply.send("One step at a time.".into()),
                Err(why) => _ = reply.send(why.into()),
                // (The person said something since it was thought of: that comes first.)
                Ok(Asked::Do(_) | Asked::Done(_)) if !mind.added.is_empty() => _ = reply.send(format!("That wasn't done.{}", mind.news()).as_str().into()),
                Ok(Asked::Done(text)) => self.ends(text),
                Ok(Asked::Plan(_)) if mind.plans >= PLANS => _ = reply.send("There are enough plans. Do the steps.".into()),
                Ok(Asked::Plan(parts)) => {
                    mind.plans += 1;
                    if let Some(job) = &mut self.job { job.plans(parts); }
                    _ = reply.send("The person sees it. Go on with its first part.".into());
                }
                Ok(Asked::Do(steps)) => {
                    mind.said.clear();
                    mind.reply = Some(reply);
                    (mind.several, mind.rest, mind.halts) = (steps.len() > 1, steps.into(), false);
                    self.answer.clear();
                    self.next(apps);
                }
            },
            Word::Over(Ok(())) if !mind.added.is_empty() => self.goes_on(),
            Word::Over(Ok(())) => {
                let text = answer(&mind.said);
                self.ends(text);
            }
            Word::Over(Err(why)) => self.lost(why),
            Word::Models(..) => {}
        }
    }

    /// It had ended, and the person said something more by then: it goes on from there, by whoever was chosen.
    fn goes_on(&mut self) {
        let Some(mind) = &mut self.mind else { return };
        let (said, added) = (answer(&std::mem::take(&mut mind.said)), std::mem::take(&mut mind.added));
        self.answer.clear();
        self.answers_before(said, added.len());
        let mut text = self.chats.all.context(&added.join("\n"));
        // (Its steps aren't in the chat until it ends.)
        if let Some(job) = self.job.as_ref().filter(|job| !job.steps.is_empty()) { text = format!("(You are in the middle of this task: “{}”. You did until now: {})\n{text}", job.order, chats::did(&job.steps)); }
        let brain = self.brain(text);
        if self.real && brain.is_none() { self.lost(Trouble::Broken); return }
        if let Some(mind) = &mut self.mind { mind.brain = brain; }
    }

    /// The next of the steps it asked for.
    fn next(&mut self, apps: &Apps) {
        let Some(step) = self.mind.as_mut().and_then(|m| m.rest.pop_front()) else { return };
        if let Some(mind) = &mut self.mind { (mind.tool, mind.part, mind.about) = (Some(step.tool.clone()), step.part, None); }
        self.begin(step.tool, apps);
    }

    /// The step is over and that came of it, or it wasn't done: then what comes next, if there is more in its list, or it is thought of.
    pub(super) fn went(&mut self, came: std::result::Result<Outcome, String>, apps: &Apps) {
        let said = self.live.as_mut().map_or(String::new(), live::Live::added);
        let Some(t) = self.ticket.as_ref().and_then(|t| self.task.again(t)) else { self.stop(); return };
        (self.ticket, self.action, self.window) = (Some(t), None, None);
        self.answer.clear();
        self.revision += 1;
        let Some(mind) = &mut self.mind else { return };
        let (failed, tool) = (came.is_err(), mind.tool.take());
        let mut out = came.unwrap_or_else(|why| why.as_str().into());
        if let Some(job) = &mut self.job { job.went(if failed { Some(tool.as_ref().map_or("", telling::why)) } else { None }); }
        mind.acted = Some(Instant::now());
        if tool.is_some_and(|tool| mind.rounds.went(tool, &out.text)) {
            self.finish(Done::No);
            self.answer = say("I was doing the same thing over and over, so I've stopped. Tell me another way to do it.", "Estaba haciendo lo mismo una y otra vez, así que lo he dejado. Dime otra forma de hacerlo.").into();
            return
        }
        out.text += &said;
        // (Asked in the middle of a list, only what was expected of that step is still looked at.)
        let expected = matches!(mind.rest.front(), Some(Step { tool: Tool::In(_, Act::Until(_, long)), .. }) if *long == EXPECTS);
        if !failed && mind.added.is_empty() && !mind.rest.is_empty() && (!mind.halts || expected) {
            mind.report.push(format!("{}. {}", mind.report.len() + 1, out.text));
            self.next(apps);
        } else { mind.tells(out); }
    }

    /// It couldn't even begin: it goes on thinking.
    pub(super) fn refused(&mut self, why: &str) {
        if self.mind.as_mut().is_some_and(|m| { m.wrong += 1; m.wrong >= WRONG }) {
            self.finish(Done::No);
            self.answer = say("What I found there wasn't what I expected, so I've stopped. Bring that window to the front and try again.", "Lo que he encontrado no era lo que esperaba, así que lo he dejado. Trae esa ventana al frente y vuelve a probar.").into();
            return
        }
        if let Some(mind) = &mut self.mind { mind.tells(why.into()); }
    }

    pub(super) fn step_went(&mut self, done: Done, apps: &Apps) {
        self.went(match done {
            Done::Yes => Ok("Done.".into()),
            Done::No => Err("It couldn't be done.".into()),
            Done::NoApp => Err("There is no such app, or it has no window.".into()),
        }, apps);
    }

    /// It is doing something that who thinks leads: what the person says is more of that.
    pub fn led(&self) -> bool { self.mind.is_some() && (self.task.phase().busy() || self.task.phase() == Phase::Paused) }

    /// The person says something more, or something else, in the middle of it. (Said to a question of a yes, it is no yes.)
    pub(super) fn adds(&mut self, said: &str, apps: &Apps) {
        let Some(mind) = &mut self.mind else { return };
        mind.added.push(said.into());
        mind.hears(said);
        (mind.called, mind.acted) = (None, Some(Instant::now()));
        let words = told(said);
        if let Some(job) = &mut self.job {
            if self.task.phase() == Phase::Asking { job.went(Some(say("you said something else", "has dicho otra cosa"))); }
            job.adds(say(format!("You add: “{words}”"), format!("Añades: «{words}»")));
        }
        self.revision += 1;
        match self.task.phase() {
            Phase::Asking => self.went(Err("The person didn't say yes to that step: it wasn't done.".into()), apps),
            Phase::Paused => self.resume(apps),
            Phase::Thinking => self.doing = Some(say(format!("You add: “{words}”"), format!("Añades: «{words}»"))),
            _ => {}
        }
    }

    /// Between two steps: a while after the last one it says that it thinks.
    pub(super) fn lingers(&mut self) {
        if self.task.phase() != Phase::Thinking || self.mind.as_mut().and_then(|m| m.acted.take_if(|since| since.elapsed() > LINGERS)).is_none() { return }
        self.doing = None;
        self.revision += 1;
    }

    /// The person said yes to what it asked: only that step is done, and the rest of its list is thought of again.
    pub(super) fn approved(&mut self, t: Ticket) {
        self.ticket = Some(t);
        if self.rose { self.tucks = Some(false); }
        self.answer.clear();
        self.doing = Some(self.words.clone() + "…").filter(|w| w.len() > 3);
        if let Some(job) = &mut self.job { job.goes(); }
        if let Some(mind) = &mut self.mind { mind.halts = true; }
        self.revision += 1;
    }

    /// What is told while that waits for a yes, or for an answer.
    pub(super) fn asks(&mut self, tool: &Tool) {
        match tool {
            Tool::Ask(words) => {
                self.answer.clone_from(words);
                if let Some(mind) = &mut self.mind { mind.since = Some(Instant::now()); }
            }
            Tool::Local(action) => self.answer = telling::of_the_pc(action),
            _ => if let Some((about, _, consents)) = self.mind.as_ref().and_then(|m| m.about.as_ref()) {
                let to = self.chosen.as_ref().map_or_else(|| say("your AI", "tu IA"), |c| c.0.name());
                self.answer = telling::question(tool, about, *consents, to);
            },
        }
    }

    pub(super) fn calls(&mut self) { if let Some(mind) = &mut self.mind { mind.called = Some(Instant::now()); } }

    /// It asked something, and what is typed or said next is the answer.
    pub fn question(&self) -> bool { self.task.phase() == Phase::Asking && matches!(self.action, Some(Tool::Ask(_))) }

    /// And it is said, not typed: for a while. (Or it was called in the middle of something, for something more.)
    pub(super) fn hears_answer(&self) -> bool {
        self.led() && self.mind.as_ref().and_then(|m| m.called).is_some_and(|since| since.elapsed() < ANSWERS) || self.by_voice && self.question() && self.mind.as_ref().and_then(|m| m.since).is_some_and(|since| since.elapsed() < ANSWERS)
    }
}

fn about(kind: Kind, name: &str) -> About { About { kind, name: name.into(), app: "Edge".into(), ..About::default() } }

/// What the made-up model does at that second of the trial.
pub(super) fn played(l: &mut Lumbi, second: usize) {
    let step = |l: &mut Lumbi, name: &str, args: String| l.word(Word::Tool(name.into(), args, std::sync::mpsc::sync_channel(1).0), &Apps::default());
    match second {
        11 => l.word(Word::Text(say("I'll look it up for you.", "Voy a buscarlo.").into()), &Apps::default()),
        12 => step(l, "order", r#"{"text":"search flights to rome"}"#.into()),
        // (The yes of a person who isn't there, to something that isn't done.)
        14 => if let Some(t) = l.ticket.take().and_then(|t| l.task.approve(&t)) { l.approved(t); },
        15 => {
            l.step_went(Done::Yes, &Apps::default());
            step(l, "look", String::new());
            l.weighed(Weighed::Go(about(Kind::Other, "")));
        }
        17 => if let Some(t) = l.ticket.take().and_then(|t| l.task.approve(&t)) {
            l.may_see();
            l.approved(t);
        },
        18 => {
            l.step_went(Done::Yes, &Apps::default());
            step(l, "press", r#"{"number":3}"#.into());
            l.weighed(Weighed::Go(about(Kind::Link, say("Flights", "Vuelos"))));
        }
        19 => l.pause(),
        20 => l.resume(&Apps::default()),
        21 => step(l, "ask", format!(r#"{{"question":"{}"}}"#, say("For which day?", "¿Para qué día?"))),
        22 => {
            l.went(Ok("Friday".into()), &Apps::default());
            l.word(Word::Text(say("There are three on Friday: the first leaves at 9:15.", "El viernes hay tres: el primero sale a las 9:15.").into()), &Apps::default());
        }
        23 => l.word(Word::Over(Ok(())), &Apps::default()),
        _ => return,
    }
    l.revision += 1;
}

/// The steps in the window in front.
impl Lumbi {
    /// It is found and judged first. (In a trial there is no window: what comes of it is made up.)
    pub(super) fn weigh(&mut self, tool: Tool) {
        let Some(mind) = &mut self.mind else { self.stop(); return };
        self.action = Some(tool.clone());
        if !self.real { return }
        if mind.hands.is_none() { mind.hands = Hands::new(); }
        let leave = self.leave();
        let Some(mind) = &self.mind else { return };
        let (Some(hands), Some(ticket)) = (&mind.hands, &self.ticket) else { self.lost(Trouble::Broken); return };
        let (send, receive) = mpsc::sync_channel(1);
        self.waiting = Some(receive);
        hands.weigh(tool, ticket.clone(), leave, move |how| if send.send(Reply::Weighed(how)).is_ok() { crate::post(CAME); });
    }

    /// What the person lets it do, for the hands.
    fn leave(&self) -> Leave {
        let Some(mind) = &self.mind else { return Leave::default() };
        let more = !mind.halts && mind.rest.front().is_some_and(|next| !matches!(next.tool, Tool::In(_, Act::Until(..))));
        Leave { free: self.free, order: mind.orders.clone(), told: (!(mind.sees && self.sees)).then(|| mind.seen.clone()), more }
    }

    pub(super) fn weighed(&mut self, how: Weighed) {
        let sees = self.sees;
        let (Some(tool), Some(mind)) = (self.action.take(), &mut self.mind) else { self.stop(); return };
        if !mind.added.is_empty() { mind.tells("That wasn't done.".into()); return }
        mind.about = match how {
            Weighed::Never(why) => { self.refused(&why); return }
            Weighed::Ask(about) => Some((about, true, false)),
            Weighed::Go(about) => {
                let may = mind.sees && sees || mind.seen.contains(&about.app);
                let consents = match &tool {
                    // (Where they are and what they are called is what the job is about; and of what is waited for it is only said that it came.)
                    Tool::Windows | Tool::Open(..) | Tool::Place(..) | Tool::In(_, Act::Until(..)) => false,
                    // (A picture has all there is in it: that is always asked. Who asks for something in an app by its name has its names told.)
                    Tool::In(_, Act::Look) => !may,
                    _ => !may && !judge::named(&mind.orders, &about.app),
                };
                Some((about, consents, consents))
            }
        };
        mind.wrong = 0;
        self.propose(tool);
    }

    /// It was said yes to, or needs none: for the rest of this task, in that app.
    pub(super) fn may_see(&mut self) {
        if let Some(mind) = &mut self.mind && let Some((about, _, true)) = &mind.about && !mind.seen.contains(&about.app) { mind.seen.push(about.app.clone()); }
    }

    pub(super) fn unsure(&self) -> bool { self.mind.as_ref().and_then(|m| m.about.as_ref()).is_none_or(|a| a.1) }

    /// What that step is called, and which part of the plan it is of.
    pub(super) fn called_so(&self, tool: &Tool) -> (String, Option<u8>) {
        let mind = self.mind.as_ref();
        (telling::step(tool, mind.and_then(|m| m.about.as_ref()).map(|a| &a.0)), mind.and_then(|m| m.part))
    }

    /// The step is done, by its own thread. What uses the mouse or the keyboard is done only while the person's are heard.
    pub(super) fn reach(&mut self, tool: Tool, ticket: Ticket) {
        let leave = self.leave();
        let Some(mind) = &mut self.mind else { self.stop(); return };
        if matches!(&tool, Tool::In(_, act) if !act.sees()) && !mind.used {
            if mind.watch.is_none() { mind.watch = Watch::new(|| crate::post(FELT)); }
            mind.used = true;
            if mind.watch.is_none() { self.lost(Trouble::Broken); return }
            // (Its panel would be over what it works on.)
            self.tucks.get_or_insert(false);
        }
        if let Some(watch) = mind.watch.as_ref().filter(|_| mind.used) { watch.hold(Some(ticket.clone())); }
        let Some(hands) = &mind.hands else { self.lost(Trouble::Broken); return };
        let (send, receive) = mpsc::sync_channel(1);
        self.waiting = Some(receive);
        hands.go(tool, ticket, leave, move |out| if send.send(Reply::Went(out)).is_ok() { crate::post(CAME); });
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
        if let Some(job) = &mut self.job { job.went(Some(say("you took over", "has cogido el control"))); }
        if let Some(mind) = &mut self.mind {
            mind.since = Some(Instant::now());
            if let Some(hands) = &mind.hands { hands.forget(); }
        }
        self.taken = false;
        self.revision += 1;
    }

    /// By the person's own click. What it was on is looked at anew.
    pub(super) fn resume(&mut self, apps: &Apps) {
        if !self.can_go_on() { return }
        self.ticket = self.task.resume();
        self.answer.clear();
        if self.rose { self.tucks = Some(false); }
        if let Some(mind) = &mut self.mind { mind.tool = None; mind.tells("The person used the PC in the middle of that step, and now lets you go on. Look at the window again first.".into()); }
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
    use lumbak_core::lumbi::job::Sign;
    use std::sync::mpsc::{Receiver, sync_channel};

    fn thinking() -> Lumbi { thinking_of("cuéntame un chiste y sube el volumen") }

    fn thinking_of(order: &str) -> Lumbi {
        let mut l = Lumbi::new(false, false);
        (l.enabled, l.chosen, l.owner) = (true, Some((Maker::of("claude_cli").unwrap(), String::new(), String::new())), Some(HWND(1 as _)));
        l.order(order, &Apps::default());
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
        assert!(l.task.phase() == Phase::Done && l.answer == "Hecho." && l.mind.is_none());
    }

    /// After something done in a window, "unmute" is thought of; after nothing, or after an order of the PC's, it is the PC's.
    #[test]
    fn unmute_is_of_what_was_done_last() {
        let (mut l, apps) = (thinking_of("mutea la pestaña"), Apps::default());
        _ = step(&mut l, "order", r#"{"text":"open Paint"}"#);
        l.step_went(Done::Yes, &apps);
        l.word(Word::Text("Hecho.".into()), &apps);
        l.word(Word::Over(Ok(())), &apps);
        l.tells();
        l.order("quita el silencio", &apps);
        assert!(l.task.phase() == Phase::Thinking && l.mind.is_some());
        l.stop();
        l.order("volumen 40", &apps);
        assert_eq!(l.task.phase(), Phase::Acting);
        l.finish(Done::Yes);
        l.tells();
        l.order("quita el silencio", &apps);
        assert!(l.task.phase() == Phase::Acting && l.mind.is_none());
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

    /// To see it needs a yes, once in the task and for each app; and what it presses is asked by what it is.
    #[test]
    fn it_sees_only_with_a_yes() {
        let apps = Apps::default();
        let mut l = thinking();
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
        (l.sees, l.mind.as_mut().unwrap().sees) = (true, true);
        let came = step(&mut l, "type", r#"{"text":"hola"}"#);
        l.weighed(Weighed::Go(about(Kind::Edit, "")));
        let ticket = l.ticket.clone().unwrap();
        assert_eq!(l.task.phase(), Phase::Acting);
        l.pause();
        assert!(l.can_go_on() && !ticket.live() && came.try_recv().is_err() && l.act(&Apps::default()).is_none());
        l.resume(&Apps::default());
        assert!(l.task.phase() == Phase::Thinking && came.try_recv().is_ok_and(|o| o.text.contains("Look")));
        // (What they say then is more of the same job, and has it go on.)
        l.pause();
        l.order("mejor adiós", &Apps::default());
        assert!(l.task.phase() == Phase::Thinking && l.mind.is_some());
        assert!(step(&mut l, "type", r#"{"text":"hola"}"#).try_recv().is_ok_and(|o| o.text.contains("mejor adiós")));
        // (A question isn't anything it does: the hand that goes to answer it doesn't pause it.)
        let mut l = thinking();
        _ = step(&mut l, "order", r#"{"text":"lock"}"#);
        l.pause();
        assert_eq!(l.task.phase(), Phase::Asking);
    }

    #[test]
    fn it_leaves_what_is_never_as_it_expected() {
        let mut l = thinking();
        (l.sees, l.mind.as_mut().unwrap().sees) = (true, true);
        for n in 1..=WRONG {
            assert_eq!(l.task.phase(), Phase::Thinking, "{n}");
            _ = step(&mut l, "press", r#"{"number":1}"#);
            l.weighed(Weighed::Never("no".into()));
        }
        assert!(l.task.phase() == Phase::Failed && l.mind.is_none());
    }

    /// It never comes to an end by itself: the task does.
    #[test]
    fn its_steps_have_an_end() {
        let mut l = thinking();
        for n in 0..lumbak_core::lumbi::STEPS {
            _ = step(&mut l, "order", &format!(r#"{{"text":"volume {n}"}}"#));
            l.run(&Apps::default());
        }
        assert_eq!(l.task.phase(), Phase::Thinking);
        let came = step(&mut l, "order", r#"{"text":"next"}"#);
        assert!(l.task.phase() == Phase::Stopped && came.recv().is_err() && !l.answer.is_empty());
    }

    /// The same over and over goes nowhere: it is left long before that.
    #[test]
    fn it_stops_when_it_goes_round_in_circles() {
        let mut l = thinking();
        let done = (0..40).take_while(|_| {
            _ = step(&mut l, "order", r#"{"text":"next"}"#);
            l.run(&Apps::default());
            l.task.phase() == Phase::Thinking
        }).count();
        assert!(done < 20 && l.task.phase() == Phase::Failed && l.mind.is_none() && !l.answer.is_empty(), "{done}");
    }

    fn chat(kind: Kind, name: &str, holds: &str, to: &str) -> About { About { kind, name: name.into(), app: "Discord".into(), holds: holds.into(), to: to.into() } }

    /// The next of a list is found there and needs nobody: it is done.
    fn goes(l: &mut Lumbi) {
        l.weighed(Weighed::Go(chat(Kind::Edit, "", "", "")));
        assert_eq!(l.task.phase(), Phase::Acting);
        l.run(&Apps::default());
    }

    fn yes(l: &mut Lumbi) {
        let t = l.task.approve(&l.ticket.clone().unwrap()).unwrap();
        l.approved(t);
    }

    /// A whole job by a made-up model: it opens the app on the other monitor, finds who it is for, writes and, only then, asks: once,
    /// with the very words and to whom. It is all in its steps, its plan is filled in, and it is kept.
    #[test]
    fn a_whole_job_asks_once_before_it_sends() {
        let mut l = thinking_of("abre Discord en el monitor 2, busca a Ana y dile: llego en 5 minutos");
        assert!(step(&mut l, "plan", r#"{"parts":["Abrir Discord","Llevarlo al monitor 2","Buscar a Ana","Escribir el mensaje"]}"#).try_recv().is_ok());
        let came = step(&mut l, "steps", r#"{"list":[
            {"tool":"open","args":{"app":"Discord","part":1},"expect":"Amigos"},
            {"tool":"window","args":{"window":1,"to":"move","monitor":2,"part":2}},
            {"tool":"keys","args":{"do":"search","part":3}},
            {"tool":"type","args":{"text":"Ana","part":3}},
            {"tool":"press","args":{"name":"Ana","part":3},"expect":"Mensaje a Ana"},
            {"tool":"type","args":{"text":"llego en 5 minutos","part":4}},
            {"tool":"key","args":{"key":"enter","part":4}}]}"#);
        for _ in 0..8 { goes(&mut l); }
        assert!(came.try_recv().is_err(), "nothing is thought of between them");
        l.weighed(Weighed::Ask(chat(Kind::Edit, "Mensaje a Ana", "llego en 5 minutos", "Ana")));
        assert!(l.task.phase() == Phase::Asking && ["Discord", "Ana", "llego en 5 minutos"].iter().all(|w| l.answer.contains(w)), "{}", l.answer);
        let signs = |l: &Lumbi| l.job.as_ref().unwrap().plan.iter().map(|p| p.sign).collect::<Vec<_>>();
        assert_eq!(signs(&l), [Sign::Done, Sign::Done, Sign::Done, Sign::Asks]);
        _ = l.run(&Apps::default());
        assert!(came.try_recv().is_err() && l.task.phase() == Phase::Asking, "not before the yes");
        yes(&mut l);
        l.run(&Apps::default());
        assert!(came.try_recv().is_ok_and(|o| o.text.starts_with("1. ") && o.text.contains("\n9. ")));
        assert!(step(&mut l, "done", r#"{"text":"Ya se lo he dicho a Ana."}"#).try_recv().is_err());
        assert!(l.task.phase() == Phase::Done && l.answer == "Ya se lo he dicho a Ana." && signs(&l) == [Sign::Done; 4]);
        // (It is in the chat, with what it did for it; and the next order comes after.)
        l.order("volumen 40", &Apps::default());
        l.run(&Apps::default());
        l.tells();
        let turns = l.chats.all.turns();
        let words = turns[1].steps.iter().map(|s| s.words.clone()).collect::<Vec<_>>().join("\n");
        assert!(l.job.is_none() && turns.len() == 4 && ["Discord", "Ana", "llego en 5 minutos"].iter().all(|w| words.contains(w)), "{}", turns.len());
        assert!(turns.iter().map(|t| (t.end, &*t.text)).skip(1).eq([(Some(Phase::Done), "Ya se lo he dicho a Ana."), (None, "volumen 40"), (Some(Phase::Done), "")]));
    }

    /// A list stops at the first that goes wrong, and at the first that is asked about; and what is left of it isn't done.
    #[test]
    fn a_list_stops_where_it_must() {
        let list = r#"{"list":[{"tool":"press","args":{"number":3},"expect":"Hecho"},{"tool":"type","args":{"text":"hola"}}]}"#;
        let mut l = thinking_of("en Discord, saluda");
        let came = step(&mut l, "steps", list);
        l.weighed(Weighed::Go(chat(Kind::Button, "Ana", "", "")));
        l.went(Err("It isn't there any more.".into()), &Apps::default());
        assert!(came.try_recv().is_ok_and(|o| o.text.contains("any more") && o.text.contains("wasn't done")) && l.task.phase() == Phase::Thinking);
        assert!(l.job.as_ref().unwrap().steps.last().is_some_and(|s| s.sign == Sign::Failed && !s.why.is_empty()));
        // (One that couldn't even begin, the same.)
        let came = step(&mut l, "steps", list);
        l.weighed(Weighed::Never("no".into()));
        assert!(came.try_recv().is_ok() && l.task.phase() == Phase::Thinking);
        // Asked about, what was expected of it is still looked at, and no more.
        let came = step(&mut l, "steps", list);
        l.weighed(Weighed::Ask(chat(Kind::Button, "Borrar", "", "")));
        assert_eq!(l.task.phase(), Phase::Asking);
        yes(&mut l);
        l.run(&Apps::default());
        assert!(came.try_recv().is_err());
        goes(&mut l);
        assert!(came.try_recv().is_ok_and(|o| o.text.contains("wasn't done")) && l.task.phase() == Phase::Thinking);
    }

    /// What the person says in the middle is part of it: what was being thought of isn't done before that is known. It is never a yes.
    #[test]
    fn what_is_said_in_the_middle_is_added() {
        let mut l = thinking_of("en Discord, saluda");
        l.order("a Ana no, a Luis", &Apps::default());
        assert!(l.task.phase() == Phase::Thinking && l.job.as_ref().unwrap().steps.len() == 1);
        assert!(step(&mut l, "press", r#"{"number":3}"#).try_recv().is_ok_and(|o| o.text.contains("wasn't done") && o.text.contains("a Luis")));
        let came = step(&mut l, "press", r#"{"number":3}"#);
        l.weighed(Weighed::Ask(chat(Kind::Button, "Send", "hola", "Luis")));
        l.order("sí", &Apps::default());
        assert!(came.try_recv().is_ok_and(|o| o.text.contains("didn't say yes")) && l.task.phase() == Phase::Thinking);
        // (Said once it was over, it goes on from there.)
        l.word(Word::Text("Hecho".into()), &Apps::default());
        l.order("y a Eva", &Apps::default());
        l.word(Word::Over(Ok(())), &Apps::default());
        assert!(l.task.phase() == Phase::Thinking && l.mind.is_some());
        assert!(l.chats.all.turns().iter().rev().map(|t| &*t.text).take(2).eq(["y a Eva", "Hecho"]), "what it had said is before that");
        l.order("para", &Apps::default());
        assert!(l.task.phase() == Phase::Stopped && l.mind.is_none());
    }
}
