//! A conversation with Lumbi by voice, on a worker of its own: the microphone, who hears what is said, and the voice that
//! answers. With a provider that holds conversations it is one session of theirs; with any other, what is said is cut by its
//! silences, written down, and what is to be answered is read aloud by Windows. **Nothing of it is kept or told to any log**,
//! and letting go of a [`Talk`] closes the microphone, the connection and what was sounding.
//!
//! What leaves this PC is only what is said: the silence, and what Lumbi's own voice sounds like in the microphone, don't go.
use crate::brain::Trouble;
use crate::dictate::{self, Dictation};
use crate::here::{self, Flow, Writer, Wrote};
use crate::http::Fail;
use crate::socket::Socket;
use crate::sound::{Microphone, Speaker};
use crate::{stream, vault};
use lumbak_core::lumbi::live::{self, Before, Chat, HEARS, Hears, Live, PIECE, SPEAKS, Said, Scribe, Voice};
use lumbak_core::lumbi::wire::{Call, Outcome};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Threading::{CreateEventW, SetEvent, WaitForMultipleObjects};

/// (With no `Debug`: it has what was said.)
pub enum Word {
    /// The microphone is open: the one chosen, or (`true`) Windows' default one because that one isn't there.
    Open(bool),
    /// There is no microphone, or it can't be used.
    Deaf,
    /// Who holds the conversation is there.
    Ready,
    /// Somebody began to talk or stopped, or Lumbi did: [`Talk::talking`] and [`Talk::sounds`] say which.
    Talking,
    /// What the person has said so far, and whether that is all of it. `clear`: since when, if nothing of Lumbi's was
    /// sounding meanwhile. (Else it may be Lumbi itself.)
    You { text: String, whole: bool, clear: Option<Instant> },
    /// What Lumbi is saying: this comes after what came before.
    It(String),
    Call(Call),
    /// It doesn't wait for those any more.
    Dropped(Vec<String>),
    /// The person talked over it.
    Interrupted,
    /// It said all it had to say.
    Turn,
    /// Something was said, and there is no telling what.
    Unclear,
    /// Windows doesn't let its newer recogniser be used; or (`true`) it doesn't work, and it is not for lumbak to mend.
    NoWindows(bool),
    /// What writes it down on this PC isn't there, or doesn't start.
    NotHere,
    Over(Trouble),
}

enum Do { Went(Call, Outcome), Text(String), Say(String), Hush }

struct Shared { over: AtomicBool, muted: AtomicBool, again: AtomicBool, talking: AtomicBool, sounds: AtomicBool, wakes: HANDLE }

// (An event is of the whole process.)
unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}

impl Drop for Shared {
    fn drop(&mut self) { _ = unsafe { CloseHandle(self.wakes) }; }
}

impl Shared {
    fn wake(&self) { _ = unsafe { SetEvent(self.wakes) }; }
    fn live(&self) -> bool { !self.over.load(SeqCst) }
}

/// The one there is, for who tells that the devices changed.
static NOW: Mutex<Weak<Shared>> = Mutex::new(Weak::new());

pub(crate) fn again() {
    let Some(shared) = NOW.lock().unwrap_or_else(PoisonError::into_inner).upgrade() else { return };
    shared.again.store(true, SeqCst);
    shared.wake();
}

/// Windows' newer recogniser can be used: it knows the language, and the person lets it go online. Else the first is missing.
pub fn windows(spanish: bool) -> Result<(), Missing> {
    if BROKEN.load(SeqCst) { return Err(Missing::Works) }
    if !dictate::knows(spanish) { Err(Missing::Language) } else if !dictate::allowed() { Err(Missing::Leave) } else { Ok(()) }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Missing { Language, Leave, /** It is there and lets itself be used, and fell over while it listened. */ Works }

/// Windows' newer recogniser was seen not to work. (Its own process ends with an error on some PCs, and nobody is told.)
static BROKEN: AtomicBool = AtomicBool::new(false);

/// It is to be tried again.
pub fn again_windows() { BROKEN.store(false, SeqCst); }

pub struct Talk { shared: Arc<Shared>, words: Receiver<Word>, does: Sender<Do> }

impl Drop for Talk {
    fn drop(&mut self) {
        self.shared.over.store(true, SeqCst);
        self.shared.wake();
    }
}

impl Talk {
    /// `chosen`: the microphone's id, or none for Windows' default one. `tell` is called on another thread as something is
    /// left word of, and only has to post it.
    pub fn new(hears: Hears, spanish: bool, chosen: String, tell: fn()) -> Option<Self> {
        let wakes = unsafe { CreateEventW(None, false, false, None) }.ok()?;
        let shared = Arc::new(Shared { over: AtomicBool::new(false), muted: AtomicBool::new(false), again: AtomicBool::new(false), talking: AtomicBool::new(false), sounds: AtomicBool::new(false), wakes });
        *NOW.lock().unwrap_or_else(PoisonError::into_inner) = Arc::downgrade(&shared);
        let ((send, words), (does, asked), of) = (channel(), channel(), shared.clone());
        std::thread::Builder::new().name("live".into()).spawn(move || {
            let say = |word| if send.send(word).is_ok() { tell() };
            run(hears, spanish, &chosen, &of, &asked, &say);
            of.talking.store(false, SeqCst);
            of.sounds.store(false, SeqCst);
        }).ok()?;
        Some(Self { shared, words, does })
    }

    pub fn heard(&self) -> Option<Word> { self.words.try_recv().ok() }

    /// Somebody is talking right now.
    pub fn talking(&self) -> bool { self.shared.talking.load(SeqCst) }

    /// Lumbi is.
    pub fn sounds(&self) -> bool { self.shared.sounds.load(SeqCst) }

    /// The microphone closes, and the conversation goes on; or it opens again.
    pub fn mute(&self, muted: bool) {
        self.shared.muted.store(muted, SeqCst);
        self.shared.wake();
    }

    fn ask(&self, what: Do) { if self.does.send(what).is_ok() { self.shared.wake(); } }

    /// What came of something it asked for.
    pub fn went(&self, call: Call, out: Outcome) { self.ask(Do::Went(call, out)); }

    /// Something typed, for who holds the conversation.
    pub fn text(&self, words: String) { self.ask(Do::Text(words)); }

    /// That, read aloud by Windows, in place of what it was saying.
    pub fn say(&self, words: String) { self.ask(Do::Say(words)); }

    /// Lumbi says no more of what it was saying.
    pub fn hush(&self) { self.ask(Do::Hush); }
}

/// What a helper left, for what takes a while.
enum Came {
    Socket(Result<Socket, Fail>),
    Written(Option<Instant>, Result<Option<String>, Trouble>),
    Aloud(u32, Option<(u32, Vec<i16>)>),
    Dictation(Option<Dictation>),
    Here(Wrote),
    Dictated(dictate::Said),
}

type Job = Box<dyn FnOnce(&Shared, &Sender<Came>) + Send>;

/// How long the last moments are that go with what is said: it is known that somebody speaks only once they do.
const FIRST: usize = 300;
/// How long a silence ends what is said, ms: for who decides by itself when it was all, a little more than it takes to.
const PAUSE: u32 = 700;
const PAUSE_LIVE: u32 = 1100;
/// The longest thing written down in one go, and what is no word, in seconds and ms.
const LONGEST: usize = 29;
/// The longest thing in one go for this PC, that writes it as it comes, in seconds.
const LONGEST_HERE: usize = 60;
const NO_WORD: usize = 240;
/// How many of those may wait for their turn.
const IN_LINE: usize = 4;
/// With nothing sent for so long it is told that somebody is there: some end by themselves after a couple of minutes.
const STILL: Duration = Duration::from_secs(30);
/// How long after the last word of a turn it is taken as whole.
const SETTLES: Duration = Duration::from_millis(500);
/// How long Windows may take to notice that somebody spoke, for so long at least: later than that it doesn't work.
const NOTICES: Duration = Duration::from_secs(5);
const SPOKEN: Duration = Duration::from_millis(500);
/// How long it may take to be ready.
const READY: Duration = Duration::from_secs(25);

/// All of a conversation but its devices and its connection.
struct Session<'a> {
    chat: Option<Chat>,
    /// What is said is to be cut and written down.
    writes: bool,
    rate: usize,
    voice: Voice,
    /// What came of the microphone and is less than a piece.
    rest: Vec<i16>,
    before: Before,
    /// Since when who speaks does, and whether nothing of Lumbi's sounded meanwhile.
    begun: Option<(Instant, bool)>,
    /// What is said and wasn't sent; or, to be written down, all of it.
    said: Vec<i16>,
    lines: VecDeque<(Vec<i16>, Option<Instant>)>,
    /// Or it goes to this PC as it comes: what is to go, and how much of this went.
    flows: Option<Vec<Flow>>,
    flowed: usize,
    ready: bool,
    out: Vec<String>,
    sent: Instant,
    speaker: Speaker,
    /// It was talked over: what still comes of that answer isn't for anybody.
    drops: bool,
    /// Its next sound is of another answer.
    fresh: bool,
    /// The last word of a turn that isn't told to be whole.
    last: Option<Instant>,
    leaves: bool,
    shared: &'a Shared,
    say: &'a dyn Fn(Word),
}

impl<'a> Session<'a> {
    fn new(hears: Hears, shared: &'a Shared, say: &'a dyn Fn(Word)) -> Self {
        let (chat, rate, pause) = match hears { Hears::Live(live) => (Some(Chat::new(live)), live.hears, PAUSE_LIVE), _ => (None, HEARS, PAUSE) };
        Self {
            chat, writes: matches!(hears, Hears::Scribe(_)), flows: matches!(hears, Hears::Here).then(Vec::new), flowed: 0, rate: rate as usize, voice: Voice::new(pause), rest: Vec::new(), before: Before::new(rate as usize * FIRST / 1000), begun: None, said: Vec::new(),
            lines: VecDeque::new(), ready: false, out: Vec::new(), sent: Instant::now(), speaker: Speaker::new(SPEAKS), drops: false, fresh: true, last: None, leaves: false, shared, say,
        }
    }

    fn clear(&self) -> Option<Instant> { self.begun.filter(|b| b.1).map(|b| b.0) }

    fn hears(&mut self, samples: &[i16], now: Instant) {
        self.rest.extend_from_slice(samples);
        let piece = self.rate * PIECE as usize / 1000;
        let all = std::mem::take(&mut self.rest);
        let mut pieces = all.chunks_exact(piece);
        for one in &mut pieces { self.piece(one, now); }
        self.rest = pieces.remainder().to_vec();
    }

    fn piece(&mut self, piece: &[i16], now: Instant) {
        let plays = self.speaker.queue.sounds(now);
        let turned = self.voice.hears(live::loud(piece), plays);
        let on = self.voice.on();
        if turned && on {
            self.begun = Some((now, plays.is_none()));
            if plays.is_some() { self.talked_over(); }
            self.said.extend(self.before.take());
        }
        if plays.is_some() && let Some(begun) = &mut self.begun { begun.1 = false; }
        if turned || on {
            // (What Lumbi says while the person is quiet isn't the person's.)
            if plays.is_some() && !self.voice.now() { self.said.resize(self.said.len() + piece.len(), 0); } else { self.said.extend_from_slice(piece); }
        } else { self.before.add(piece); }
        if self.chat.is_some() { self.sends(turned && !on, now); }
        else if self.writes {
            if turned && !on || self.said.len() >= self.rate * LONGEST {
                let all = std::mem::take(&mut self.said);
                let words = all.len().saturating_sub(self.rate * (PAUSE as usize + FIRST) / 1000);
                if words > self.rate * NO_WORD / 1000 && self.lines.len() < IN_LINE { self.lines.push_back((all, self.clear())); }
            }
        } else if let Some(flows) = &mut self.flows {
            self.flowed += self.said.len();
            if !self.said.is_empty() { flows.push(Flow::Sound(std::mem::take(&mut self.said))); }
            if turned && !on || self.flowed >= self.rate * LONGEST_HERE { flows.push(Flow::Over); self.flowed = 0; }
        } else { self.said.clear(); }
        if turned { self.tells(on); }
    }

    fn tells(&self, talking: bool) {
        self.shared.talking.store(talking, SeqCst);
        (self.say)(Word::Talking);
    }

    /// A tenth of a second at a time, once it is there to hear it.
    fn sends(&mut self, over: bool, now: Instant) {
        let Some(chat) = &self.chat else { return };
        // (Until then what is said waits; not for ever.)
        if !self.ready { self.said.truncate(self.rate * LONGEST); return }
        if self.said.len() >= self.rate / 10 || over && !self.said.is_empty() {
            for part in self.said.chunks(self.rate) { self.out.push(chat.sound(part)); }
            self.said.clear();
            self.sent = now;
        }
        if over { self.out.extend(chat.hushes().map(String::from)); }
    }

    fn talked_over(&mut self) {
        self.drops = self.chat.is_some();
        self.hush();
        (self.say)(Word::Interrupted);
    }

    fn hush(&mut self) {
        let heard = self.speaker.hush();
        self.fresh = true;
        if let Some(cut) = self.chat.as_mut().and_then(|c| c.cut(heard)) { self.out.push(cut); }
    }

    /// The microphone closed: whoever was speaking is no more.
    fn deaf(&mut self) {
        self.rest.clear();
        let on = self.voice.on();
        self.voice = Voice::new(if self.chat.is_some() { PAUSE_LIVE } else { PAUSE });
        self.sends(true, Instant::now());
        self.said.clear();
        if let Some(flows) = self.flows.as_mut().filter(|_| on) { flows.push(Flow::Lost); self.flowed = 0; }
        self.before.take();
        if on { self.tells(false); }
    }

    /// A message of who holds the conversation. An error: it goes no further.
    fn message(&mut self, message: &str, now: Instant) -> Result<(), Trouble> {
        let Some(chat) = &mut self.chat else { return Ok(()) };
        let all = chat.heard(message);
        for said in all {
            match said {
                Said::Ready => {
                    self.ready = true;
                    (self.say)(Word::Ready);
                    self.sends(!self.voice.on(), now);
                }
                Said::Sound(_) if self.drops => {}
                Said::Sound(bytes) => {
                    if std::mem::take(&mut self.fresh) { self.speaker.queue.anew(); }
                    self.speaker.queue.add(bytes.as_chunks().0.iter().map(|b| i16::from_le_bytes(*b)));
                }
                Said::You(text, whole) => self.you(text, whole, now),
                Said::It(text) => if !self.drops { (self.say)(Word::It(text)); },
                Said::Call(call) => (self.say)(Word::Call(call)),
                Said::Dropped(ids) => (self.say)(Word::Dropped(ids)),
                Said::Interrupted => {
                    self.hush();
                    self.drops = false;
                    (self.say)(Word::Interrupted);
                }
                Said::Turn => {
                    (self.drops, self.fresh) = (false, true);
                    (self.say)(Word::Turn);
                }
                Said::Leaves => self.leaves = true,
                Said::Wrong { credit } => return Err(if credit { Trouble::NoCredit } else { Trouble::Broken }),
            }
        }
        if let Some(more) = self.chat.as_mut().and_then(Chat::owes) { self.out.push(more); }
        Ok(())
    }

    fn you(&mut self, text: String, whole: bool, now: Instant) {
        self.last = (!whole && !text.is_empty()).then_some(now);
        if !text.is_empty() { (self.say)(Word::You { text, whole, clear: self.clear() }); }
    }

    /// What time alone brings.
    fn goes(&mut self, now: Instant) {
        if self.last.is_some_and(|l| now.duration_since(l) > SETTLES) && !self.voice.on() && let Some(Said::You(text, _)) = self.chat.as_mut().and_then(Chat::settles) { self.you(text, true, now); }
        if self.ready && now.duration_since(self.sent) > STILL && let Some(chat) = &self.chat {
            self.out.push(chat.sound(&vec![0; self.rate / 10]));
            self.out.extend(chat.hushes().map(String::from));
            self.sent = now;
        }
        let sounds = self.speaker.queue.sounds(now).is_some();
        if self.shared.sounds.swap(sounds, SeqCst) != sounds { (self.say)(Word::Talking); }
    }

    /// Nobody is saying anything: another connection can take this one's place.
    fn quiet(&self) -> bool { !self.voice.on() && self.fresh && self.speaker.queue.is_empty() }
}

/// Why it closed, as far as it said.
fn closed(why: &str) -> Trouble {
    let has = |words: &[&str]| words.iter().any(|w| why.contains(w));
    if has(&["api key", "api_key", "unauth", "permission", "credential"]) { Trouble::BadKey }
    else if has(&["billing", "credit", "insufficient"]) { Trouble::NoCredit }
    else if has(&["quota", "exhausted", "limit", "overloaded"]) { Trouble::Busy }
    else if has(&["not found", "not supported"]) { Trouble::NoModel }
    else { Trouble::Offline }
}

fn write_down(scribe: &Scribe, samples: &[i16], spanish: bool, key: Option<String>, live: &dyn Fn() -> bool) -> Result<Option<String>, Trouble> {
    let (name, key) = live::key(scribe.id, &key.ok_or(Trouble::NoKey)?);
    let (what, body) = scribe.asks(samples, spanish);
    let mut all = Vec::new();
    stream::ask_with(scribe.url, &[("Content-Type", &what), (name, &key)], Some(&body), live, &mut |piece| { all.extend_from_slice(piece); all.len() < 1 << 20 })?;
    scribe.read(&String::from_utf8_lossy(&all)).map(Some).ok_or(Trouble::Broken)
}

fn run(hears: Hears, spanish: bool, chosen: &str, shared: &Arc<Shared>, asked: &Receiver<Do>, say: &dyn Fn(Word)) {
    crate::status::com();
    // (Looked at before the microphone is opened.)
    if matches!(hears, Hears::Windows) && let Err(why) = windows(spanish) { say(Word::NoWindows(why == Missing::Works)); return }
    if matches!(hears, Hears::Here) && here::state() != here::State::There { say(Word::NotHere); return }
    let (send, came) = channel::<Came>();
    // (What takes a while: nothing waits for it, and it is dropped if nobody does.)
    let helper = |job: Job| {
        let (send, of) = (send.clone(), shared.clone());
        _ = std::thread::Builder::new().spawn(move || { job(&of, &send); of.wake(); });
    };
    let connect = |live: &'static Live| helper(Box::new(move |of, send| {
        let went = match vault::key(live.id) {
            Some(key) => { let (name, key) = live::key(live.id, &key); Socket::open(live.url, (name, &key), of.wakes, &|| of.live()) }
            // (As if it had said so itself.)
            None => Err(Fail::Answer(401)),
        };
        _ = send.send(Came::Socket(went));
    }));
    let mut session = Session::new(hears, shared, say);
    let (mut microphone, mut socket, mut dictation) = (None::<Microphone>, None::<Socket>, None::<Dictation>);
    let (mut heard, mut writing, mut aloud, mut asking, mut times) = (Vec::new(), false, 0u32, Some(Instant::now()), 0u32);
    // (And since when each of those things was said that it hasn't written whole.)
    let (mut writer, mut clears) = (None::<Writer>, VecDeque::new());
    // (Since when somebody speaks, when Windows last noticed anything, and since when it hasn't noticed that they did.)
    let (mut speaks, mut noticed, mut unnoticed) = (None::<Instant>, None::<Instant>, None::<Instant>);
    if let Hears::Live(live) = hears { connect(live); }
    if matches!(hears, Hears::Here) {
        let (to, of) = (send.clone(), shared.clone());
        writer = Writer::new(spanish, move |wrote| if to.send(Came::Here(wrote)).is_ok() { of.wake() });
        if writer.is_none() { say(Word::NotHere); return }
    }
    while shared.live() {
        let now = Instant::now();
        // The microphone, for as long as it is wanted.
        let muted = shared.muted.load(SeqCst);
        if muted && microphone.take().is_some() { dictation = None; session.deaf(); }
        if shared.again.swap(false, SeqCst) {
            session.speaker.again();
            if microphone.as_ref().is_some_and(|m| m.another(chosen)) { microphone = None; }
        }
        if !muted && microphone.is_none() {
            match Microphone::open(chosen, session.rate as u32) {
                Ok(open) => {
                    say(Word::Open(open.instead));
                    microphone = Some(open);
                    if matches!(hears, Hears::Windows) && dictation.is_none() {
                        helper(Box::new(move |of, send| {
                            let (to, wakes) = (send.clone(), HANDLE(of.wakes.0));
                            let wakes = wakes.0 as isize;
                            let new = Dictation::new(spanish, move |said| if to.send(Came::Dictated(said)).is_ok() { _ = unsafe { SetEvent(HANDLE(wakes as _)) }; });
                            _ = send.send(Came::Dictation(new.ok()));
                        }));
                    }
                }
                Err(_) => { say(Word::Deaf); return }
            }
        }
        if let Some(open) = &microphone {
            heard.clear();
            let ok = open.hears(&mut heard).is_ok();
            session.hears(&heard, now);
            // (It was unplugged: with another one, if there is.)
            if !ok { microphone = None; continue }
        }
        // What was asked for.
        while let Ok(what) = asked.try_recv() {
            match what {
                Do::Went(call, out) => if let Some(chat) = &mut session.chat { let all = chat.went(&call, &out); session.out.extend(all); session.sent = now; },
                Do::Text(words) => if let Some(chat) = &mut session.chat { let all = chat.text(&words); session.out.extend(all); session.sent = now; },
                Do::Say(words) => {
                    session.hush();
                    aloud += 1;
                    let which = aloud;
                    helper(Box::new(move |_, send| _ = send.send(Came::Aloud(which, dictate::aloud(&words, spanish)))));
                }
                Do::Hush => { aloud += 1; session.hush(); }
            }
        }
        // What was left by who takes a while.
        while let Ok(what) = came.try_recv() {
            match what {
                Came::Socket(Ok(mut open)) => {
                    session.ready = false;
                    (session.leaves, session.last) = (false, None);
                    let opens = session.chat.as_mut().map(|c| c.opens(spanish)).unwrap_or_default();
                    // (It goes before anything else; and what waits for it, after.)
                    if open.send(opens).is_ok() { socket = Some(open); }
                }
                Came::Socket(Err(why)) => { say(Word::Over(why.into())); return }
                Came::Written(clear, Ok(text)) => {
                    writing = false;
                    match text.filter(|t| !t.is_empty()) { Some(text) => say(Word::You { text, whole: true, clear }), None => say(Word::Unclear) }
                }
                Came::Written(_, Err(why)) => { say(Word::Over(why)); return }
                Came::Aloud(which, Some((rate, samples))) if which == aloud => {
                    if rate != session.speaker.rate() { session.speaker = Speaker::new(rate); }
                    session.speaker.queue.add(samples.into_iter());
                }
                Came::Aloud(..) => {}
                Came::Dictation(Some(new)) => if microphone.is_some() { dictation = Some(new); },
                Came::Here(Wrote::Ready) => {}
                Came::Here(Wrote::So(text)) => if !text.is_empty() { say(Word::You { text, whole: false, clear: clears.front().copied().unwrap_or_else(|| session.clear()) }) },
                Came::Here(Wrote::Whole(text)) => {
                    let clear = clears.pop_front().flatten();
                    if text.is_empty() { say(Word::Unclear) } else { say(Word::You { text, whole: true, clear }) }
                }
                Came::Here(Wrote::Gone) => { say(Word::NotHere); return }
                Came::Dictation(None) => { say(Word::NoWindows(false)); return }
                // (It hears Lumbi too, and has no way to be told not to: only what goes with a voice of somebody's counts.)
                Came::Dictated(dictate::Said::Over) => if dictation.take().is_some() { BROKEN.store(true, SeqCst); say(Word::NoWindows(true)); return },
                Came::Dictated(dictate::Said::Sound) => (noticed, unnoticed) = (Some(now), None),
                Came::Dictated(said) => if session.begun.is_some() {
                    let clear = session.clear();
                    match said {
                        dictate::Said::So(text) => say(Word::You { text, whole: false, clear }),
                        dictate::Said::Whole(text) => { say(Word::You { text, whole: true, clear }); if !session.voice.on() { session.begun = None; } }
                        _ => say(Word::Unclear),
                    }
                },
            }
        }
        // What Windows doesn't notice: it fell over, and never says so.
        if dictation.is_some() {
            match (session.voice.on(), speaks) {
                (true, None) => speaks = Some(now),
                (false, Some(since)) => { if now - since > SPOKEN + Duration::from_millis(PAUSE.into()) && noticed.is_none_or(|at| at + Duration::from_secs(1) < since) { unnoticed.get_or_insert(since); } speaks = None; }
                _ => {}
            }
            if unnoticed.is_some_and(|since| now - since > NOTICES) && !session.voice.on() { BROKEN.store(true, SeqCst); say(Word::NoWindows(true)); return }
        }
        // What is said goes to who writes it down, one at a time and in its order.
        if !writing && let Hears::Scribe(scribe) = hears && let Some((samples, clear)) = session.lines.pop_front() {
            writing = true;
            helper(Box::new(move |of, send| {
                let until = Instant::now() + READY;
                _ = send.send(Came::Written(clear, write_down(scribe, &samples, spanish, vault::key(scribe.id), &|| of.live() && Instant::now() < until)));
            }));
        }
        if let Some(with) = &writer {
            for flow in session.flows.iter_mut().flat_map(std::mem::take) {
                if matches!(flow, Flow::Over) { clears.push_back(session.begun.filter(|b| b.1).map(|b| b.0)); }
                with.takes(flow);
            }
        }
        // The connection.
        if let Hears::Live(live) = hears {
            let mut lost = None;
            if let Some(open) = &mut socket {
                loop {
                    match open.heard() {
                        Ok(Some(message)) => if let Err(why) = session.message(&message, now) { say(Word::Over(why)); return },
                        Ok(None) => break,
                        Err(_) => { lost = Some(closed(&open.why)); break }
                    }
                }
                // (Before it is ready nothing but who it is may be said.)
                if session.ready && lost.is_none() && session.out.drain(..).any(|text| open.send(text).is_err()) { lost = Some(Trouble::Offline); }
                if session.ready { asking = None; }
                if session.leaves && session.quiet() && asking.is_none() { asking = Some(now); connect(live); }
            }
            if let Some(why) = lost {
                socket = None;
                times += 1;
                // (Where they offer it, another goes on with it, and nobody notices.)
                if times > 5 || !session.chat.as_ref().is_some_and(Chat::resumes) || !matches!(why, Trouble::Offline) { say(Word::Over(why)); return }
                (session.ready, session.fresh) = (false, true);
                if asking.is_none() { asking = Some(now); connect(live); }
            }
            if asking.is_some_and(|since| now.duration_since(since) > READY) { say(Word::Over(Trouble::Offline)); return }
        }
        session.speaker.plays(now);
        session.goes(now);
        let events: Vec<HANDLE> = [Some(shared.wakes), microphone.as_ref().map(Microphone::ready), session.speaker.ready()].into_iter().flatten().collect();
        unsafe { WaitForMultipleObjects(&events, false, 200) };
    }
}

#[cfg(test)]
mod tests;
