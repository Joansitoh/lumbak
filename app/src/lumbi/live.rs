//! A conversation with Lumbi by voice: begun with one press or by its name, it stays open until it is ended, or until nobody
//! has said anything for a while. With a provider that holds conversations what it asks for are steps like any brain's, with
//! their tickets and their questions. With any other brain each sentence is an order, and the answer is read aloud. Who hears
//! it is said the first time, and asked. Of the sound nothing is kept; the words are in the chat, as those that are typed.
use super::*;
use crate::thinks;
use lumbak_core::lumbi::live::{self as core, Hears};
use lumbak_core::lumbi::{answer, told};
use lumbak_core::lumbi::wire::Call;
use lumbak_platform::brain::Word as Thinks;
use lumbak_platform::live::{Talk, Word};
use std::collections::VecDeque;

/// Who hears it left word.
pub(super) const SPOKE: u32 = WM_APP + 113;
/// How many sentences and how many steps may wait for their turn.
const TURNS: usize = 8;
const CALLS: usize = 8;
/// How long a question is there before a click on its yes counts.
const READS: Duration = Duration::from_millis(700);
/// How long it is said to be thinking with nothing coming of it, and how long after its last step it may still say something.
const THINKS: Duration = Duration::from_secs(8);
const SAYS: Duration = Duration::from_secs(20);

/// By whom the person is heard now.
enum By {
    Talk(Talk),
    /// The old recogniser: orders it knows, and nothing is read aloud. (It would hear itself, and take that for one.)
    Old,
    /// Nobody, in a trial: who talks is made up.
    Nobody { talks: bool, sounds: bool },
}

/// (With no `Debug`: it has what was said.)
pub struct Live {
    by: By,
    /// Who hears it also thinks and answers; and has said that it is there.
    whole: bool,
    ready: bool,
    pub muted: bool,
    /// What the person is saying, or said last.
    pub you: String,
    /// What it is saying, and that the next word is of another answer.
    it: String,
    fresh: bool,
    /// There is an answer that wasn't seen in the panel.
    untold: bool,
    /// Since when it has something to think of, and is quiet.
    thinks: Option<Instant>,
    /// What it asked for and wasn't done yet; what is being done, and where what came of it comes; and when the last was.
    calls: VecDeque<Call>,
    doing: Option<(Call, Receiver<Outcome>)>,
    went: Option<Instant>,
    /// The step that is asked about, and since when. A yes has to come after it.
    asked: Option<(Ticket, Instant)>,
    /// Said while something else was being done.
    more: Vec<String>,
    /// What the person is saying is in the chat by now; else, since they began to, the answer that got there first.
    written: bool,
    late: Option<u32>,
    /// It was answering what was said before when they began: that goes before.
    over: bool,
}

impl Live {
    fn new(by: By, whole: bool) -> Self {
        Self { by, whole, ready: !whole, muted: false, you: String::new(), it: String::new(), fresh: true, untold: false, thinks: None, calls: VecDeque::new(), doing: None, went: None, asked: None, more: Vec::new(), written: true, late: None, over: false }
    }

    /// What it is saying is all there, as far as it said.
    pub(super) fn still(&self) -> bool { self.fresh }

    /// The question has been there for long enough to be clicked on.
    pub(super) fn read(&self) -> bool { self.asked.as_ref().is_some_and(|(_, since)| since.elapsed() > READS) }

    pub(super) fn untold(&self) -> bool { self.untold }

    /// The panel was shut on what it answered.
    pub(super) fn shown(&mut self) { self.untold = false; }

    fn talk(&self) -> Option<&Talk> { if let By::Talk(talk) = &self.by { Some(talk) } else { None } }

    /// The old recogniser is the one that hears.
    pub(super) fn old(&self) -> bool { matches!(self.by, By::Old) }

    fn talks(&self) -> bool { match &self.by { By::Talk(talk) => talk.talking(), By::Nobody { talks, .. } => *talks, By::Old => ear::talking() } }

    fn sounds(&self) -> bool { match &self.by { By::Talk(talk) => talk.sounds(), By::Nobody { sounds, .. } => *sounds, By::Old => false } }

    fn thinking(&self) -> bool { self.thinks.is_some_and(|since| since.elapsed() < THINKS) && !self.sounds() }

    /// What it says goes before what they are saying.
    pub fn over(&self) -> bool { self.over }

    /// What the person is saying, as far as it is understood, until all of it is in the chat.
    pub fn hearing(&self) -> Option<&str> { Some(&*self.you).filter(|you| !self.written && !you.is_empty()) }

    /// It is there from now on: before the answer that got there first, if one did.
    pub(super) fn written(&mut self) -> Option<u32> {
        self.written = true;
        self.late.take()
    }

    pub(super) fn late(&mut self, answer: Option<u32>) { if !std::mem::take(&mut self.over) && !self.written { self.late = self.late.or(answer); } }

    /// They talked over what it was saying, and that is as far as it got.
    pub(super) fn cut(&mut self) -> bool { std::mem::take(&mut self.over) && { self.fresh = true; true } }

    /// What was said meanwhile, for who is in the middle of something.
    pub(super) fn added(&mut self) -> String {
        if self.more.is_empty() { return String::new() }
        format!("\n(Meanwhile the person said: {})", std::mem::take(&mut self.more).join(". "))
    }
}

/// What is asked before any sound goes to a provider, the first time.
fn leave(maker: &Maker) -> String {
    let name = maker.name();
    let mut text = crate::say(
        format!("To hear you, I send what you say to {name}, which may charge your key for it. Only while the conversation is open, and I keep none of it. Is that all right?"),
        format!("Para oírte, envío lo que digas a {name}, que puede cobrarlo a tu clave. Solo mientras la conversación está abierta, y yo no guardo nada. ¿Te parece bien?"),
    );
    if maker.id == "google" {
        text += " ";
        text += say("On its free plan, Google may use it to improve its products.", "En su plan gratuito, Google puede usarlo para mejorar sus productos.");
    }
    text
}

/// The settings have that one among those the person let hear them.
fn lent(all: &str, maker: &Maker) -> bool { all.split(' ').any(|id| id == maker.id) }

impl Lumbi {
    /// One press on the microphone, or its name: from here on it hears, until it is ended. `first`: what was said already.
    pub(super) fn converse(&mut self, first: Option<String>) {
        self.quit();
        self.chats.reads();
        self.by_voice = true;
        let hears = self.hearer();
        if let Some(maker) = hears.to().filter(|m| !lent(&self.lent, m)) {
            self.ticket = Some(self.task.start(false));
            // (Asked as a step is: with the same key, by hand, and nothing done until then.)
            let question = leave(maker);
            self.ticket = self.ticket.take().and_then(|t| self.task.propose(&t, Tool::Ask(question.clone()), true));
            (self.leave, self.answer) = (Some((maker, first)), question);
            return
        }
        let talk = if self.real { Talk::new(hears, crate::lang::spanish(), self.microphone.clone(), || crate::post(SPOKE)) } else { None };
        let by = match talk { Some(talk) => By::Talk(talk), None if self.real => By::Old, None => By::Nobody { talks: false, sounds: false } };
        let mut live = Live::new(by, matches!(hears, Hears::Live(_)));
        // (Who holds it by itself knows of the chat from the start.)
        let before = self.chats.all.before(first.as_deref().unwrap_or_default());
        if let Some(talk) = live.talk().filter(|_| live.whole && !before.is_empty()) { talk.text(format!("{}{before}", core::BEFORE)); }
        live.more.extend(first);
        self.live = Some(live);
        self.awaits();
    }

    /// By whom the person is heard, as things are now.
    fn hearer(&self) -> Hears { thinks::hears(&self.hears_by, self.chosen.as_ref().map(|c| c.0)) }

    /// The person said yes to that, by hand.
    pub(super) fn lends(&mut self) -> bool {
        let Some((maker, first)) = self.leave.take() else { return false };
        if !lent(&self.lent, maker) { self.lent = format!("{} {}", self.lent, maker.id).trim().into(); }
        self.keeps = true;
        self.converse(first);
        true
    }

    /// The end of it, now: nothing hears from here on, and what goes on stops.
    pub(super) fn quit(&mut self) {
        // (What was half said is said.)
        if let Some(half) = self.live.as_ref().and_then(Live::hearing).map(String::from) { self.says(&half); }
        if self.live.take().is_some() { (self.hears, self.instead) = (false, false); }
        self.stop();
    }

    /// It is the person's turn: what it answered stays there meanwhile.
    pub(super) fn awaits(&mut self) {
        self.ticket = Some(self.task.converse());
        self.revision += 1;
    }

    pub(super) fn mutes(&mut self) {
        let Some(live) = &mut self.live else { return };
        live.muted = !live.muted;
        if let Some(talk) = live.talk() { talk.mute(live.muted); }
        (live.thinks, self.hears) = (None, !live.muted && !live.old() && self.hears);
        self.revision += 1;
    }

    /// How it is to be seen: a task's own phase says nothing of who thinks elsewhere.
    pub fn phase(&self) -> Phase {
        match self.task.phase() {
            Phase::Listening if self.live.as_ref().is_some_and(Live::thinking) => Phase::Thinking,
            phase => phase,
        }
    }

    /// How a conversation hears. None: there is none.
    pub(super) fn hears_live(&self) -> Option<Hearing> {
        let live = self.live.as_ref()?;
        Some(if live.muted || !self.hears { Hearing::Off }
            else if live.talks() { Hearing::Talking }
            else if live.sounds() { Hearing::Speaks }
            else if self.phase() == Phase::Listening { Hearing::Awake }
            else { Hearing::Waiting })
    }

    /// It ends as it was asked to.
    fn farewell(&mut self) { self.rest(say("Until next time.", "Hasta luego.")); }

    /// Something typed in the middle of it. True: it is for who holds the conversation.
    pub(super) fn writes(&mut self, typed: &str) -> bool {
        let Some(live) = self.live.as_mut().filter(|l| l.whole && l.ready) else { return false };
        if matches!(parse(typed), Some(Action::Stop | Action::Listen)) { return false }
        live.you = typed.into();
        (live.written, live.fresh, live.thinks) = (true, true, Some(Instant::now()));
        if let Some(talk) = live.talk() { talk.hush(); talk.text(typed.into()); }
        true
    }

    /// All that was left word of.
    pub(super) fn spoke(&mut self, apps: &Apps) {
        while let Some(word) = self.live.as_ref().and_then(Live::talk).and_then(Talk::heard) { self.said(word, apps); }
    }

    pub(super) fn said(&mut self, word: Word, apps: &Apps) {
        let telling = self.telling().is_some();
        let Some(live) = &mut self.live else { return };
        let now = Instant::now();
        self.revision += 1;
        // (Whatever is said or heard, there is somebody there.)
        let mut somebody = true;
        match word {
            Word::Open(instead) => {
                (self.hears, self.instead) = (!live.muted, instead);
                self.says_instead();
            }
            Word::Deaf => { self.rest(say("I can't hear you: there is no microphone, or Windows doesn't let apps use it.", "No te oigo: no hay micrófono, o Windows no deja que las aplicaciones lo usen.")); return }
            Word::Ready => {
                live.ready = true;
                let first = std::mem::take(&mut live.more).join(". ");
                if !first.is_empty() { self.writes(&first); }
            }
            Word::Talking => if live.talks() {
                    live.thinks = None;
                    // (What isn't whole yet goes on.)
                    if live.written || live.you.is_empty() { (live.you, live.written, live.late, live.over) = (String::new(), false, None, telling); }
                }
                else if !live.sounds() && self.task.phase() == Phase::Listening && !live.muted { live.thinks.get_or_insert(now); },
            Word::You { text, whole, clear } => {
                live.you.clone_from(&text);
                live.written = false;
                if whole { self.sentence(&text, clear, apps); return }
                // (Half a word is enough to stop what is being done.)
                if self.task.phase() != Phase::Listening && self.task.phase().busy() && matches!(parse(&text), Some(Action::Stop)) { self.halts(); }
            }
            Word::It(text) => {
                if std::mem::take(&mut live.fresh) { live.it.clear(); live.untold = true; self.told.clear(); }
                if live.it.len() < 1 << 14 { live.it += &text; }
                live.thinks = None;
                let says = answer(&live.it);
                // (While a step is asked about, what is told is the question.)
                if matches!(self.task.phase(), Phase::Listening | Phase::Thinking) { self.answer = says; }
            }
            Word::Call(call) => if live.calls.len() < CALLS { live.calls.push_back(call); },
            Word::Dropped(ids) => {
                live.calls.retain(|c| !ids.contains(&c.id));
                if live.doing.as_ref().is_some_and(|d| ids.contains(&d.0.id)) {
                    live.doing = None;
                    self.stop();
                }
            }
            Word::Interrupted => live.fresh = true,
            Word::Turn => {
                (live.fresh, live.thinks) = (true, None);
                if live.doing.is_none() && live.calls.is_empty() { self.over(); }
            }
            Word::Unclear => {
                live.thinks = None;
                somebody = false;
                // (What it did hear is seen all the same.)
                if let Some(half) = live.hearing().map(String::from) { self.says(&half); }
                if self.task.phase() == Phase::Listening { self.answer = say("I didn't get that. Say it again.", "No te he entendido. Dilo otra vez.").into(); }
            }
            Word::NotHere => {
                if lumbak_platform::here::state() == lumbak_platform::here::State::There {
                    self.rest(say("What writes down what you say didn't start. Try again.", "No ha arrancado lo que escribe lo que dices. Vuelve a probar."));
                    return
                }
                live.by = By::Old;
                self.hears = false;
                self.answer = say(
                    "I only get short orders this way, as “volume 40” or “open Paint”. To talk freely, see “How it hears you” in Settings › Lumbi.",
                    "Así solo entiendo órdenes cortas, como «volumen 40» o «abre Paint». Para hablar con libertad, mira «Cómo te oye» en Ajustes › Lumbi.",
                ).into();
            }
            Word::Over(why) => {
                let maker = self.hearer().to();
                self.rest(&maker.map_or_else(|| say("I can't hear you any more.", "He dejado de oírte.").into(), |maker| thinks::trouble(why, maker)));
                return
            }
        }
        if somebody && self.live.is_some() && self.task.phase() == Phase::Listening { self.awaits(); }
    }

    /// A whole sentence of the person's. `clear`: since when it was said, if nothing of Lumbi's sounded meanwhile.
    pub(super) fn sentence(&mut self, text: &str, clear: Option<Instant>, apps: &Apps) {
        let Some(live) = &mut self.live else { return };
        let (phase, whole) = (self.task.phase(), live.whole);
        if !whole { live.thinks = None; }
        self.revision += 1;
        self.says(text);
        if core::ends(text) { self.farewell(); return }
        let Some(live) = &mut self.live else { return };
        match parse(text) {
            // (Said over its voice, it is the voice that is told to stop, and it did.)
            Some(Action::Stop) if phase == Phase::Listening => { if clear.is_some() || live.old() { self.farewell(); } return }
            Some(Action::Stop | Action::Listen) => { self.halts(); return }
            _ => {}
        }
        if phase == Phase::Asking && !self.question() {
            match core::answer(text) {
                // (One that doesn't count leaves the question there.)
                Some(true) => { self.agrees(clear); return }
                Some(false) => { self.declines(apps); return }
                None => {}
            }
        }
        // (Who holds the conversation heard it too.)
        if whole {
            if let Some(mind) = &mut self.mind { mind.hears(text); }
            return
        }
        // (While a yes is waited for it is kept: what is said in the room isn't a no.)
        if phase == Phase::Asking && !self.question() && let Some(mind) = &mut self.mind {
            if let Some(live) = self.live.as_mut().filter(|l| l.more.len() < TURNS) {
                mind.hears(text);
                live.more.push(text.into());
            }
            return
        }
        self.orders(text, apps);
    }

    /// What is being done stops, and the conversation goes on.
    fn halts(&mut self) {
        self.stop();
        if let Some(live) = &mut self.live {
            live.calls.clear();
            live.more.clear();
            (live.thinks, live.it) = (None, String::new());
            if let Some(talk) = live.talk() { talk.hush(); }
        }
        self.awaits();
    }

    /// A yes by voice, to the step that is asked about: only one the person began to say once it was, with nothing of Lumbi's
    /// sounding. (What a model says or claims never comes this way.)
    fn agrees(&mut self, clear: Option<Instant>) {
        let Some((ticket, since)) = self.live.as_ref().and_then(|l| l.asked.clone()) else { return };
        if self.leave.is_some() || !clear.is_some_and(|began| began > since) || !self.task.accepts(&ticket) { return }
        let Some(t) = self.task.approve(&ticket) else { return };
        self.approved(t);
        self.calm();
    }

    fn declines(&mut self, apps: &Apps) {
        if self.mind.is_some() { self.went(Err("The person said no to that step.".into()), apps); } else { self.halts(); }
    }

    /// Who holds the conversation has nothing more to say nor to ask for.
    fn over(&mut self) {
        if self.task.phase() != Phase::Thinking || self.mind.is_none() { return }
        let before = std::mem::take(&mut self.told);
        self.finish(Done::Yes);
        self.awaits();
        // (With nothing said since, that is in the chat already.)
        if let Some(live) = &self.live { (self.answer, self.told) = (answer(&live.it), before); }
    }

    /// At the end of each turn of the loop: the question there is, and what ended is told and gives way to the person's turn.
    pub(super) fn lives(&mut self) {
        let reads = self.aloud;
        let Some(live) = &mut self.live else { return };
        let phase = self.task.phase();
        let anew = phase == Phase::Asking && !live.asked.as_ref().is_some_and(|(t, _)| self.task.accepts(t));
        if phase != Phase::Asking { live.asked = None; }
        if anew { live.asked = self.ticket.clone().map(|t| (t, Instant::now())); }
        let ended = !phase.busy() && phase != Phase::Paused;
        if ended && phase == Phase::Done && self.answer.is_empty() { self.answer = say("Done.", "Hecho.").into(); }
        live.untold |= ended;
        if reads && !live.whole && (anew || ended && phase != Phase::Stopped) && !self.answer.is_empty() && let Some(talk) = live.talk() { talk.say(told(&self.answer)); }
        if !ended { return }
        self.awaits();
    }

    /// What it asked for is done, one step at a time, and it is told what came of each.
    pub(super) fn pumps(&mut self, apps: &Apps) {
        loop {
            let Some(live) = &mut self.live else { return };
            if live.thinks.is_some_and(|since| since.elapsed() >= THINKS) {
                live.thinks = None;
                // (Never in silence: somebody spoke, and is waiting.)
                if live.old() && self.task.phase() == Phase::Listening { self.answer = say("I didn't get that. Say it again.", "No te he entendido. Dilo otra vez.").into(); }
                self.revision += 1;
            }
            // (It is talking, or somebody is: that is no silence.)
            if self.task.phase() == Phase::Listening && (live.sounds() || live.talks()) { self.ticket = Some(self.task.converse()); }
            if let Some((_, came)) = &live.doing {
                let out = match came.try_recv() {
                    Ok(out) => out,
                    Err(mpsc::TryRecvError::Empty) => return,
                    Err(mpsc::TryRecvError::Disconnected) => "It was stopped.".into(),
                };
                if let Some((call, _)) = live.doing.take() && let Some(talk) = live.talk() { talk.went(call, out); }
                live.went = Some(Instant::now());
            }
            if live.whole && live.calls.is_empty() {
                // (It may have nothing to say of it.)
                if live.went.is_some_and(|since| since.elapsed() > SAYS) && !live.sounds() { live.went = None; self.over(); }
                return
            }
            match self.task.phase() {
                Phase::Listening if !live.whole => {
                    if live.more.is_empty() { return }
                    let said = std::mem::take(&mut live.more).join(". ");
                    self.orders(&said, apps);
                    return
                }
                Phase::Listening | Phase::Thinking if live.whole => {}
                _ => return,
            }
            let Some(call) = live.calls.pop_front() else { return };
            // (Those it wasn't given: it asks aloud, and it is never done.)
            if matches!(&*call.name, "ask" | "done") {
                if let Some(talk) = live.talk() { talk.went(call, "Just say it aloud.".into()); }
                continue
            }
            let (send, came) = mpsc::sync_channel(1);
            let (name, args, asked) = (call.name.clone(), call.args.clone(), live.you.clone());
            (live.doing, live.thinks) = (Some((call, came)), None);
            if self.task.phase() == Phase::Listening || self.mind.is_none() {
                let (answer, told) = (self.answer.clone(), self.told.clone());
                self.stop();
                self.takes(&asked);
                self.minds(&asked, None);
                (self.answer, self.told) = (answer, told);
            }
            self.word(Thinks::Tool(name, args, send), apps);
        }
    }

    /// The trial of a conversation, at that second of it: all of it is made up, and nothing is heard, sounds or goes anywhere.
    pub fn act_live(&mut self, second: usize) {
        let apps = Apps::default();
        let you = |l: &mut Self, text: &str, whole| l.said(Word::You { text: text.into(), whole, clear: Some(Instant::now()) }, &apps);
        let voices = |l: &mut Self, talks: bool, sounds: bool| {
            if let Some(live) = &mut l.live { live.by = By::Nobody { talks, sounds }; }
            l.said(Word::Talking, &apps);
        };
        match second {
            1 => {
                self.quit();
                (self.live, self.hears) = (Some(Live::new(By::Nobody { talks: false, sounds: false }, true)), true);
                self.awaits();
                self.said(Word::Ready, &apps);
            }
            3 => { voices(self, true, false); you(self, say("What time", "¿A qué hora"), false); }
            4 => you(self, say("What time does the first train leave?", "¿A qué hora sale el primer tren?"), false),
            5 => { voices(self, false, false); you(self, say("What time does the first train leave?", "¿A qué hora sale el primer tren?"), true); }
            7 => { voices(self, false, true); self.said(Word::It(say("The first one leaves at 7:15,", "El primero sale a las 7:15,").into()), &apps); }
            8 => self.said(Word::It(say(" and there is another at 8.", " y hay otro a las 8.").into()), &apps),
            // It is talked over.
            9 => { self.said(Word::Interrupted, &apps); voices(self, true, false); you(self, say("Turn the volume down and close Paint", "Baja el volumen y cierra Paint"), false); }
            11 => { voices(self, false, false); you(self, say("Turn the volume down and close Paint", "Baja el volumen y cierra Paint"), true); }
            12 => self.said(Word::Call(Call { id: "1".into(), name: "order".into(), args: r#"{"text":"volume down"}"#.into() }), &apps),
            13 => self.step_went(Done::Yes, &apps),
            14 => self.said(Word::Call(Call { id: "2".into(), name: "order".into(), args: r#"{"text":"close paint"}"#.into() }), &apps),
            16 => { voices(self, true, false); }
            17 => { voices(self, false, false); you(self, say("Yes, go ahead", "Sí, adelante"), true); }
            18 => { self.step_went(Done::Yes, &apps); voices(self, false, true); self.said(Word::It(say("Done: it is closed.", "Hecho: ya está cerrado.").into()), &apps); }
            19 => { voices(self, false, false); self.said(Word::Turn, &apps); }
            20 | 22 => { self.mutes(); self.hears = second == 22; }
            23 => { voices(self, true, false); you(self, say("Goodbye", "Adiós"), false); }
            24 => { voices(self, false, false); you(self, say("Goodbye", "Adiós"), true); }
            _ => {}
        }
        self.pumps(&apps);
        self.lives();
        self.tells();
        self.revision += 1;
    }
}

#[cfg(test)]
mod tests;
