//! The user's mailboxes, for whoever shows them: when each is read, what it last said, and adding and taking away one. They are
//! read one after another by a thread that ends with the last (`lumbak_platform::mail`): when the view opens and what is known
//! is old, when the user asks, and every five minutes, on the clock's own minute, but only while something shows how many are
//! unread. Else, and with no mailbox, there is nothing here: no thread, no connection, no timer.
//!
//! New ones tell of themselves too, by lines that are left open to their servers: that is [`news`]'s.
//!
//! What a message says is asked for only when the user opens it, one at a time ([`Mail::reads`]), and is kept while it is open and no longer.
//! What the user does to one ([`Mail::change`]) is seen at once and told to its server after, one at a time; if that fails the mailbox is read again.
//!
//! It can be locked with Windows Hello ([`Mail::turns`], `platform::mail::lock`): until the user opens it, which lasts until lumbak ends or they lock it again, nothing is
//! read nor listened to, and nothing that was is here.
//!
//! **What is read is the user's mail**, so a run that is tried (`--trial`, any `--fake-…`) never does: its people are made up,
//! and no password is looked at or kept. Nothing here says an address, a name, a subject or a text on stderr.
use lumbak_core::mail::body::{self, Body};
use lumbak_core::mail::imap::ear::{Mark, News};
use lumbak_core::mail::{Change, Fail, Inbox, Mailbox, Message, Secret, Which, oauth, together};
use lumbak_core::settings::Settings;
use lumbak_core::vault::lock::Real;
use lumbak_platform::hello::{Click, Refused};
use lumbak_platform::mail::lock;
use lumbak_platform::{awake, mail as asked};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

mod news;
#[cfg(test)]
pub use news::keys;
pub use news::{MANY, clear, is, put_away, senders, subject_of};

/// From one reading to the next by itself.
const EVERY: Duration = Duration::from_secs(5 * 60);
/// Older than this it is read again when the view opens; and than this, when the user asks.
const FRESH: Duration = Duration::from_secs(60);
const SOON: Duration = Duration::from_secs(10);
/// The clock's minute is never quite one.
const SLACK: Duration = Duration::from_secs(5);
/// How long reading takes where nobody is asked.
const PLAYED: Duration = Duration::from_millis(600);

/// Where the mail and the passwords are: the user's own, or nowhere.
#[derive(Clone, Copy)]
struct Source {
    key: fn(&Mailbox) -> Option<Secret>,
    keep: fn(&Mailbox, &Secret) -> bool,
    forget: fn(&Mailbox) -> bool,
    find: fn(&Mailbox) -> Result<Mailbox, Fail>,
    /// On Microsoft's page, until the user is back or nobody waits for it any more.
    sign: fn(&Mailbox, &AtomicBool) -> Result<Secret, Fail>,
    read: fn(&Mailbox, &Secret) -> Result<Inbox, Fail>,
    open: fn(&Mailbox, &Secret, Numbered) -> Result<Body, Fail>,
    change: fn(&Mailbox, &Secret, Numbered, Change) -> Result<(), Fail>,
    listen: fn(&Mailbox, &Secret, &asked::Asks) -> news::Came,
    locked: fn() -> bool,
    turn: fn(Turn, &[Mailbox], Option<Click>) -> Result<(), Refused>,
}

/// Whether the mail opens with Windows Hello, and if it is open now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lock {
    #[default]
    Off,
    Shut,
    Open,
}

/// What is done to that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// From now on it opens with Hello; or no more.
    On,
    Off,
    Open,
    Shut,
    /// Hello can't open it any more: without the lock, and with the mailboxes signed in to again.
    Lose,
}

impl Turn {
    /// Windows asks the user, so it is only for right after their click.
    fn asks(self) -> bool { matches!(self, Turn::On | Turn::Open) }
}

/// (A copy that is tried has no part in it.)
fn turned(turn: Turn, boxes: &[Mailbox], click: Option<Click>) -> Result<(), Refused> {
    let real = &Real::of(std::env::args()).ok_or(Refused::Unable)?;
    let did = |done: bool| if done { Ok(()) } else { Err(Refused::Unable) };
    match turn {
        Turn::On => lock::start(real, boxes, click.ok_or(Refused::Unable)?),
        Turn::Open => lock::open(real, boxes, click.ok_or(Refused::Unable)?),
        Turn::Off => did(lock::stop(real, boxes)),
        Turn::Lose => did(lock::lose(real, boxes)),
        Turn::Shut => {
            lock::shut();
            Ok(())
        }
    }
}

/// Which message: the numbering it is of, and its number.
type Numbered = (Option<u32>, u32);
/// A message's text as it comes, with the turn it was asked for in.
type Came = (u32, Result<Body, Fail>);

const REAL: Source = Source { key: asked::key, keep: asked::keep, forget: asked::forget, find: asked::find, sign: signs, read: asked::read, open: asked::open, change: asked::change, listen: asked::listen, locked: lock::is_on, turn: turned };

/// (With what the browser says at the end.)
fn signs(of: &Mailbox, left: &AtomicBool) -> Result<Secret, Fail> {
    let good = crate::say("Done. You can close this page and go back to lumbak.", "Listo. Puedes cerrar esta página y volver a lumbak.");
    let bad = crate::say("Microsoft didn't let lumbak in. Close this page and go back to lumbak to see why.", "Microsoft no ha dejado entrar a lumbak. Cierra esta página y vuelve a lumbak para ver por qué.");
    asked::sign(of, left, [good, bad])
}

const MADE_UP: Source = Source {
    key: |_| Some(Secret::new(String::new())),
    keep: |_, _| true,
    forget: |_| true,
    find: |of| Mailbox::of(of.address(), &of.usual()[0]),
    sign: |_, _| {
        std::thread::sleep(PLAYED);
        Ok(Secret::new(String::new()))
    },
    read: |of, password| {
        std::thread::sleep(PLAYED);
        made_up(of, password.text(), lumbak_platform::ai::now())
    },
    open: |_, _, (_, id)| {
        std::thread::sleep(PLAYED);
        made_up_text(id)
    },
    change: |_, _, _, _| {
        std::thread::sleep(PLAYED);
        Ok(())
    },
    // (What comes is told by the trial itself.)
    listen: |_, _, asks| Ok((None, asks.known.unwrap_or(Mark { valid: 1, last: 0 }), News::default())),
    locked: || false,
    turn: |turn, _, _| {
        if turn.asks() { std::thread::sleep(PLAYED) }
        Ok(())
    },
};

/// A mailbox of the user's.
pub struct Kept {
    pub of: Mailbox,
    /// What it last said. None: nothing yet.
    pub inbox: Option<Inbox>,
    /// Why it couldn't be read the last time; what it said before is still there.
    pub fail: Option<Fail>,
    /// It is being read now.
    pub busy: bool,
    id: u32,
    when: Option<Instant>,
    ear: news::Ear,
}

impl Kept {
    /// How long ago it was last asked.
    pub fn ago(&self) -> Option<Duration> { self.when.map(|at| at.elapsed()) }

    /// (A password that isn't taken is not tried again by itself: some providers lock the account.)
    fn is_old(&self, than: Duration) -> bool {
        !self.fail.is_some_and(Fail::is_theirs) && self.when.is_none_or(|at| at.elapsed() >= than)
    }
}

/// The one that is being added.
struct Adding {
    id: u32,
    /// None: it is being tried.
    fail: Option<Fail>,
    /// Nobody waits for it any more: said as this goes, for whoever waits for the user on Microsoft's page.
    left: Arc<AtomicBool>,
}

impl Drop for Adding {
    fn drop(&mut self) { self.left.store(true, Relaxed); }
}

/// Something to read, and what came of it.
struct Job {
    id: u32,
    of: Mailbox,
    by: By,
}

/// What it is signed in with.
enum By {
    Kept,
    /// The one just given, of a mailbox that is being added.
    Given(Secret),
    /// The same, but the user is still to give it, on Microsoft's page; until that says that nobody waits for it.
    Page(Arc<AtomicBool>),
}

struct Answer {
    job: Job,
    came: Result<Inbox, Fail>,
}

/// The message that is open.
struct Opened {
    address: String,
    which: Numbered,
    /// Which asking for it was the last.
    turn: u32,
    /// What came of it. None: it hasn't yet.
    came: Option<Result<Body, Fail>>,
}

/// What the user did to a message.
struct Changed {
    address: String,
    which: Numbered,
    what: Change,
    /// When its server did it. None: it hasn't yet.
    done: Option<Instant>,
}

pub struct Mail {
    kept: Vec<Kept>,
    /// Those that a reading may not know of yet; the first that isn't done is being told, if any is.
    changes: Vec<Changed>,
    changing: bool,
    changed: (Sender<Result<(), Fail>>, Receiver<Result<(), Fail>>),
    /// The last one couldn't be done.
    refused: Option<Fail>,
    adding: Option<Adding>,
    opened: Option<Opened>,
    /// One is being asked for, though it may be another than the one that is open by now.
    opening: bool,
    texts: (Sender<Came>, Receiver<Came>),
    /// Something shows how many are unread, so they are read by themselves.
    shown: bool,
    last_id: u32,
    news: news::Listens,
    lock: Lock,
    /// That is being done to it; and why the last couldn't be.
    turning: Option<Turn>,
    stuck: Option<Refused>,
    turned: (Sender<Result<(), Refused>>, Receiver<Result<(), Refused>>),
    source: Source,
    answers: (Sender<Answer>, Receiver<Answer>),
    /// Note for the loop to call `came`, with the step of the trial or 0.
    tell: fn(usize),
}

/// The thread that reads: all of those, one after another.
// ponytail: one at a time, so one that takes its 30 s to fail holds the ones after it. A thread for each, if it is felt.
fn work(jobs: Vec<Job>, source: Source, answers: &Sender<Answer>, tell: fn(usize)) {
    for mut job in jobs {
        let came = read(&mut job, source);
        if answers.send(Answer { job, came }).is_err() {
            return;
        }
        tell(0);
    }
}

fn read(job: &mut Job, source: Source) -> Result<Inbox, Fail> {
    if job.of.server().is_none() {
        job.of = (source.find)(&job.of)?;
    }
    if let By::Page(left) = &job.by {
        job.by = By::Given((source.sign)(&job.of, left)?);
    }
    match &job.by {
        By::Given(password) => (source.read)(&job.of, password),
        _ => (source.read)(&job.of, &(source.key)(&job.of).ok_or(Fail::Rejected)?),
    }
}

impl Mail {
    /// `real`: the user's own mail; else made up. `fake`: a run of all there is here, with made-up mailboxes.
    pub fn watch(chosen: &mut Settings, real: bool, fake: bool, tell: fn(usize)) -> Self {
        if fake {
            chosen.mail_boxes = ["vera@example.com", "vera.montes@example.org"].iter().filter_map(|address| Mailbox::of(address, "imap.example.com").ok()).collect();
            lumbak_core::aside::spawn(move || pretend(tell));
        }
        let mut mail = Mail { kept: Vec::new(), changes: Vec::new(), changing: false, changed: channel(), refused: None, adding: None, opened: None, opening: false, texts: channel(), shown: false, last_id: 0, news: Default::default(), lock: Lock::Off, turning: None, stuck: None, turned: channel(), source: if real { REAL } else { MADE_UP }, answers: channel(), tell };
        for of in &chosen.mail_boxes {
            let id = mail.id();
            mail.kept.push(Kept { of: of.clone(), inbox: None, fail: None, busy: false, id, when: None, ear: Default::default() });
        }
        // (With no mailbox there is nothing to lock.)
        if !mail.kept.is_empty() && (mail.source.locked)() {
            mail.lock = Lock::Shut;
        }
        mail
    }

    fn id(&mut self) -> u32 {
        self.last_id += 1;
        self.last_id
    }

    /// Those are read again, but for the ones that are being read.
    fn ask(&mut self, wants: impl Fn(&Kept) -> bool) {
        if self.lock == Lock::Shut {
            return;
        }
        let mut jobs = Vec::new();
        for kept in self.kept.iter_mut().filter(|k| !k.busy && wants(k)) {
            (kept.busy, kept.when) = (true, Some(Instant::now()));
            jobs.push(Job { id: kept.id, of: kept.of.clone(), by: By::Kept });
        }
        self.start(jobs);
    }

    fn start(&self, jobs: Vec<Job>) {
        if !jobs.is_empty() {
            let (source, answers, tell) = (self.source, self.answers.0.clone(), self.tell);
            lumbak_core::aside::spawn(move || work(jobs, source, &answers, tell));
        }
    }

    /// Whether it is locked; and if that is being changed, which way.
    pub fn lock(&self) -> (Lock, Option<Turn>) { (self.lock, self.turning) }

    /// Why the last change of the lock couldn't be. (That the user closed Hello needs no telling.)
    pub fn stuck(&self) -> Option<Refused> { self.stuck.filter(|why| *why != Refused::Closed) }

    /// The user locks the mail, opens it, or has it be so or not. `click`: theirs, there and then, for what Hello is asked for.
    pub fn turns(&mut self, turn: Turn, click: Click) {
        if self.turning.is_some() {
            return;
        }
        (self.turning, self.stuck) = (Some(turn), None);
        if turn == Turn::Shut {
            self.lets_go();
        }
        let (boxes, act, says, tell) = (self.kept.iter().map(|k| k.of.clone()).collect::<Vec<_>>(), self.source.turn, self.turned.0.clone(), self.tell);
        lumbak_core::aside::spawn(move || {
            _ = says.send(act(turn, &boxes, turn.asks().then_some(click)));
            tell(0);
        });
    }

    /// Locked: nothing of what was read is here any more, nor any line to a server. (What was on its way is dropped as it comes.)
    fn lets_go(&mut self) {
        (self.lock, self.opened, self.adding) = (Lock::Shut, None, None);
        self.changes.clear();
        for kept in &mut self.kept {
            (kept.inbox, kept.fail, kept.when, kept.busy, kept.id) = (None, None, None, false, 0);
            let mark = kept.ear.mark;
            kept.ear = Default::default();
            kept.ear.mark = mark;
        }
        // (With others numbers: an answer for one of before isn't for it.)
        for n in 0..self.kept.len() {
            self.kept[n].id = self.id();
        }
        self.untell_all();
    }

    fn has_turned(&mut self, did: Result<(), Refused>) {
        let Some(turn) = self.turning.take() else { return };
        match did {
            Err(why) => self.stuck = Some(why),
            Ok(()) => {
                self.lock = match turn {
                    Turn::On | Turn::Open => Lock::Open,
                    Turn::Off | Turn::Lose => Lock::Off,
                    Turn::Shut => Lock::Shut,
                };
                if matches!(turn, Turn::Open | Turn::Lose) {
                    self.opens();
                    self.attend();
                }
            }
        }
    }

    /// The user does that to a message.
    pub fn change(&mut self, address: &str, id: u32, what: Change) {
        self.refused = None;
        let valid = self.numbering(address);
        let Some(kept) = self.kept.iter_mut().find(|k| k.of.is(address)) else { return };
        kept.inbox.iter_mut().for_each(|inbox| inbox.change(id, what));
        self.changes.push(Changed { address: kept.of.address().into(), which: (valid, id), what, done: None });
        if what != Change::Seen(false) {
            self.untell(address, id);
        }
        self.tell_change();
    }

    /// Why what was last done to a message couldn't be. None: it could.
    pub fn refused(&self) -> Option<Fail> { self.refused }

    /// (One at a time, in the order they were done: read and then not isn't the same as the other way round.)
    fn tell_change(&mut self) {
        let (kept, mut next) = (&self.kept, None);
        if !self.changing {
            // (Of a mailbox that was taken away there is nobody to tell.)
            self.changes.retain(|c| kept.iter().any(|k| k.of.is(&c.address)));
            next = self.changes.iter().find(|c| c.done.is_none());
        }
        let Some((c, k)) = next.and_then(|c| Some((c, kept.iter().find(|k| k.of.is(&c.address))?))) else { return };
        let (of, which, what, source, says, tell) = (k.of.clone(), c.which, c.what, self.source, self.changed.0.clone(), self.tell);
        self.changing = true;
        lumbak_core::aside::spawn(move || {
            let came = (source.key)(&of).ok_or(Fail::Rejected).and_then(|password| (source.change)(&of, &password, which, what));
            _ = says.send(came);
            tell(0);
        });
    }

    fn told_change(&mut self, came: Result<(), Fail>) {
        self.changing = false;
        if let Some(at) = self.changes.iter().position(|c| c.done.is_none()) {
            // (One that isn't there any more is as good as gone.)
            match came {
                Err(fail) if fail != Fail::Gone || matches!(self.changes[at].what, Change::Seen(_)) => {
                    let of = self.changes.remove(at).address;
                    self.refused = Some(fail);
                    self.ask(|k| k.of.is(&of));
                }
                _ => self.changes[at].done = Some(Instant::now()),
            }
        }
        self.tell_change();
    }

    /// The message the user has open, by its mailbox and its number, or none: what it says is asked for, and what another said is gone.
    pub fn reads(&mut self, wanted: Option<(&str, u32)>) {
        let Some((address, id)) = wanted else {
            self.opened = None;
            return;
        };
        if self.opened.as_ref().is_none_or(|o| (&*o.address, o.which.1) != (address, id)) {
            let valid = self.numbering(address);
            self.untell(address, id);
            self.opened = Some(Opened { address: address.into(), which: (valid, id), turn: self.id(), came: None });
            self.open();
        }
    }

    /// The same one again: it couldn't be read.
    pub fn reads_again(&mut self) {
        if let Some(opened) = self.opened.as_mut().filter(|o| matches!(o.came, Some(Err(_)))) {
            opened.came = None;
            self.open();
        }
    }

    /// (One at a time, however fast the user goes from one to the next: the last is asked for once the one before has come.)
    fn open(&mut self) {
        let Some(opened) = self.opened.as_mut().filter(|o| !self.opening && o.came.is_none()) else { return };
        let Some(kept) = self.kept.iter().find(|k| k.of.is(&opened.address)) else {
            opened.came = Some(Err(Fail::Gone));
            return;
        };
        self.opening = true;
        let (of, which, turn, source, texts, tell) = (kept.of.clone(), opened.which, opened.turn, self.source, self.texts.0.clone(), self.tell);
        lumbak_core::aside::spawn(move || {
            let came = (source.key)(&of).ok_or(Fail::Rejected).and_then(|password| (source.open)(&of, &password, which));
            _ = texts.send((turn, came));
            tell(0);
        });
    }

    /// What the open one says, or why it can't be read. None: it is on its way, or another is open.
    pub fn text(&self, address: &str, id: u32) -> Option<&Result<Body, Fail>> {
        self.opened.as_ref().filter(|o| (&*o.address, o.which.1) == (address, id))?.came.as_ref()
    }

    /// (Of one that was shut meanwhile, it is dropped here.)
    fn heard(&mut self, (turn, came): Came) {
        self.opening = false;
        if let Some(opened) = self.opened.as_mut().filter(|o| o.turn == turn) {
            opened.came = Some(came);
        }
        self.open();
    }

    /// The view opens: with what is known, and what is old is read again.
    pub fn opens(&mut self) { self.ask(|k| k.is_old(FRESH)); }

    /// The user asks for it: all are read again, also one whose password wasn't taken, but not one of a moment ago.
    pub fn again(&mut self) { self.ask(|k| k.when.is_none_or(|at| at.elapsed() >= SOON)); }

    /// Something shows how many are unread, or nothing does any more.
    pub fn show(&mut self, shown: bool) {
        self.shown = shown;
        self.tick();
    }

    /// The clock's minute.
    pub fn tick(&mut self) {
        if self.shown && !self.kept.is_empty() && awake::now() {
            self.ask(|k| k.is_old(EVERY - SLACK));
        }
        self.minute();
    }

    /// Try that mailbox, and keep it if its server takes the password (`came` says so; meanwhile `adding` tells how it goes).
    /// Of one there is already, it is its new password. With no `server`, its provider's, or the usual one of its domain.
    pub fn add(&mut self, address: &str, password: &str, server: &str) -> Result<(), Fail> {
        let of = Mailbox::of(address, server)?;
        // (No password is good there, so none is taken.)
        if of.is_microsoft() {
            return Err(Fail::SignIn);
        }
        let given = By::Given(of.pasted(password));
        self.tries(of, given, Arc::default());
        Ok(())
    }

    /// The same of one of Microsoft's, whatever its domain: the user signs in on its page, which opens in their browser.
    pub fn sign(&mut self, address: &str) -> Result<(), Fail> {
        let (of, left) = (Mailbox::of(address, oauth::SERVER)?, Arc::<AtomicBool>::default());
        self.tries(of, By::Page(left.clone()), left);
        Ok(())
    }

    fn tries(&mut self, of: Mailbox, by: By, left: Arc<AtomicBool>) {
        let id = self.id();
        self.adding = Some(Adding { id, fail: None, left });
        self.start(vec![Job { id, of, by }]);
    }

    /// How adding one goes: None, nothing is being added (or it was, and it is there); then, why it can't be, if it can't.
    pub fn adding(&self) -> Option<Option<Fail>> { self.adding.as_ref().map(|a| a.fail) }

    /// It isn't wanted any more: whatever its server says, nothing is kept.
    pub fn cancel(&mut self) { self.adding = None; }

    /// That mailbox is taken away, and its password with it. (The settings are to be saved.) False: Windows' vault kept it.
    pub fn remove(&mut self, address: &str, chosen: &mut Settings) -> bool {
        let gone = self.kept.iter().find(|k| k.of.is(address)).is_none_or(|k| (self.source.forget)(&k.of));
        self.kept.retain(|k| !k.of.is(address));
        self.forgets(address);
        chosen.mail_boxes.retain(|of| !of.is(address));
        // (The lock is of the mailboxes: with none, the next one doesn't find it.)
        if self.kept.is_empty() && self.lock != Lock::Off && (self.source.turn)(Turn::Off, &[], None).is_ok() {
            self.lock = Lock::Off;
        }
        gone
    }

    /// The mailboxes, in the order they were added.
    pub fn boxes(&self) -> &[Kept] { &self.kept }

    /// The messages of all of them, the last first, and whose each is.
    pub fn list(&self, which: Which) -> Vec<(&Mailbox, &Message)> {
        together(self.kept.iter().filter_map(|k| Some((&k.of, k.inbox.as_ref()?))), which)
    }

    /// How many are unread in all of them, also those that the list has no room for.
    pub fn unread(&self) -> u32 {
        self.kept.iter().filter_map(|k| k.inbox.as_ref()).fold(0, |all, inbox| all.saturating_add(inbox.unread))
    }

    /// The loop was told: something was read, or it is a step of the trial. True: the mailboxes in the settings are others, which
    /// are to be saved (and told to whoever has a copy of them).
    pub fn came(&mut self, step: usize, chosen: &mut Settings) -> bool {
        let mut others = false;
        while let Ok(answer) = self.answers.1.try_recv() {
            others |= self.take(answer, chosen);
        }
        while let Ok(text) = self.texts.1.try_recv() {
            self.heard(text);
        }
        while let Ok(went) = self.changed.1.try_recv() {
            self.told_change(went);
        }
        while let Ok(did) = self.turned.1.try_recv() {
            self.has_turned(did);
        }
        self.hears();
        if let Some((does, _)) = step.checked_sub(1).and_then(|n| RUN.get(n)) {
            others |= self.play(does, chosen);
            let failed = self.boxes().iter().filter(|k| k.fail.is_some()).count();
            let busy = self.boxes().iter().filter(|k| k.busy).count();
            let lists = [Which::All, Which::Unread].map(|which| self.list(which).len());
            eprintln!("mail {step}: {} mailboxes, {busy} being read, {failed} failed; {} messages, {} of them unread, of {}; adding: {:?}", self.boxes().len(), lists[0], lists[1], self.unread(), self.adding());
        }
        others
    }

    /// (Of one that was taken away or given up meanwhile there is nobody to tell.)
    fn take(&mut self, Answer { job, came }: Answer, chosen: &mut Settings) -> bool {
        let given = match job.by {
            By::Kept => None,
            By::Given(password) => Some(Some(password)),
            // (It never got to give one, and what came says why.)
            By::Page(_) => Some(None),
        };
        let Some(password) = given else {
            if let Some(at) = self.kept.iter().position(|k| k.id == job.id) {
                let kept = &mut self.kept[at];
                kept.busy = false;
                kept.fail = came.as_ref().err().copied();
                if let Ok(mut inbox) = came {
                    // (What was done since it was asked for, it may not say.)
                    let (begun, valid) = (kept.when, inbox.valid);
                    self.changes.retain(|c| !kept.of.is(&c.address) || c.done.is_none() || c.done > begun);
                    self.changes.iter().filter(|c| kept.of.is(&c.address) && c.which.0 == valid).for_each(|c| inbox.change(c.which.1, c.what));
                    kept.inbox = Some(inbox);
                    self.untell_read(at);
                }
            }
            return false;
        };
        let Some(adding) = self.adding.as_mut().filter(|a| a.id == job.id) else { return false };
        let kept = came.and_then(|inbox| if password.is_some_and(|password| (self.source.keep)(&job.of, &password)) { Ok(inbox) } else { Err(Fail::NotKept) });
        let inbox = match kept {
            Ok(inbox) => inbox,
            Err(fail) => {
                adding.fail = Some(fail);
                return false;
            }
        };
        self.adding = None;
        let mut new = Kept { of: job.of, inbox: Some(inbox), fail: None, busy: false, id: job.id, when: Some(Instant::now()), ear: Default::default() };
        match self.kept.iter_mut().find(|k| k.of.is(new.of.address())) {
            Some(was) => {
                new.ear.mark = was.ear.mark;
                *was = new;
            }
            None => self.kept.push(new),
        }
        // (And from now on what comes to it is told.)
        self.attend();
        chosen.mail_boxes = self.kept.iter().map(|k| k.of.clone()).collect();
        true
    }

    /// What a step of the trial does.
    fn play(&mut self, does: &Does, chosen: &mut Settings) -> bool {
        match *does {
            Does::Nothing | Does::Sees(_) => {}
            Does::Open => self.opens(),
            Does::Again => self.again(),
            Does::Show(shown) => self.show(shown),
            Does::Add(address, password) => {
                if let Err(fail) = self.add(address, password, "") {
                    eprintln!("mail: it can't be added: {fail:?}");
                }
            }
            Does::Cancel => self.cancel(),
            Does::Remove(address) => return self.remove(address, chosen),
            Does::Comes(address, many) => self.pretend_new(address, many, None),
            Does::Code(address) => self.pretend_new(address, 1, Some("482913")),
            Does::Read(address) => self.pretend_read(address),
        }
        false
    }
}

/// What the trial does at each step.
enum Does {
    Nothing,
    Open,
    Again,
    Show(bool),
    Add(&'static str, &'static str),
    Cancel,
    Remove(&'static str),
    /// So many new ones come to that mailbox; and the last of them is read somewhere else.
    Comes(&'static str, usize),
    /// One with a code comes.
    Code(&'static str),
    Read(&'static str),
    Sees(Sees),
}

/// And what is done in the view (`mail::plays` there).
#[derive(Clone, Copy)]
pub enum Sees {
    Opens,
    /// The second message; the one after it; and the list again.
    Message,
    Next,
    Back,
    Shuts,
}

/// If the view has a part in that step.
pub fn sees(step: usize) -> Option<Sees> {
    if let Does::Sees(what) = RUN.get(step.checked_sub(1)?)?.0 { Some(what) } else { None }
}

/// The password that no made-up server takes.
const WRONG: &str = "wrong";

/// The trial: what is done, and ms to the next. (66 s in all.)
const RUN: [(Does, u64); 21] = {
    use Does::*;
    [
        (Open, 3000), // the two there are come, one after another
        (Show(true), 2000),
        (Add("vera@outlook.com", "p"), 2000), // it can't be, with a password
        (Add("vera@example.net", WRONG), 3000),
        (Add("vera@example.net", "right"), 3000), // a third, whose server is found
        (Add("offline@example.net", "p"), 2000),
        (Cancel, 1000),
        (Nothing, 5000),
        (Comes("vera@example.com", 1), 8000), // it tells of itself on the pill, and stays in the list
        (Comes("vera.montes@example.org", 3), 8000), // three at once: one card
        (Read("vera.montes@example.org"), 2000),
        (Code("vera@example.com"), 8000), // on its plates, to be copied, over the others
        (Again, 4000), // one more has come to each
        (Sees(self::Sees::Opens), 3000),
        (Sees(self::Sees::Message), 3000),
        (Sees(self::Sees::Next), 2000),
        (Sees(self::Sees::Back), 1500),
        (Sees(self::Sees::Shuts), 500),
        (Remove("vera@example.com"), 2000),
        (Show(false), 1000),
        (Nothing, 2000),
    ]
};

/// The trial's thread: the steps of `RUN` one after another.
fn pretend(tell: fn(usize)) {
    for (i, (_, wait)) in RUN.iter().enumerate() {
        tell(i + 1);
        std::thread::sleep(Duration::from_millis(*wait));
    }
}

/// A made-up mailbox at that time, with people nobody is: a new message each ten seconds, some unread, one with no name and
/// one that is long.
fn made_up(of: &Mailbox, password: &str, now: i64) -> Result<Inbox, Fail> {
    const PEOPLE: [(&str, &str); 7] = [
        ("Bruno Salas", "Fotos del sábado"),
        ("Tienda Farola", "Your order is on its way"),
        ("no-reply@boletin.example", "Las diez de la semana"),
        ("Irene Vidal", "Re: la reunión del jueves, y lo que falta por decidir antes de que venga todo el mundo a la oficina nueva"),
        ("Banco Alameda", "Tu extracto está listo"),
        ("Noa Prieto", "¿Comemos?"),
        ("Taller Lince", "Presupuesto nº 118"),
    ];
    if password == WRONG {
        return Err(Fail::Rejected);
    }
    if of.address().starts_with("offline") {
        return Err(Fail::Offline);
    }
    // (Each mailbox begins at another of them.)
    let first = of.address().len();
    let newest = now / 10;
    let messages: Vec<Message> = (0..12)
        .rev()
        .map(|back: i64| {
            let who = (first + back as usize) % PEOPLE.len();
            let (from, subject) = PEOPLE[who];
            let address = if from.contains('@') { from.to_string() } else { format!("hola{who}@example.com") };
            let at = newest * 10 - back * back * 5400 - first as i64;
            Message { id: (newest - back) as u32, from: from.to_string(), address, subject: subject.to_string(), at: Some(at), unread: back % 3 == 0, older: back > 9 }
        })
        .collect();
    Ok(Inbox { unread: messages.iter().filter(|m| m.unread).count() as u32, messages, valid: Some(1) })
}

/// What a made-up message says, by its number: a short one, a page with files, one with more than is shown, one with no text, and one
/// of each ten that can't be read. All as they would come.
fn made_up_text(id: u32) -> Result<Body, Fail> {
    let raw = match id % 5 {
        2 if id % 10 == 7 => return Err(Fail::Offline),
        0 | 2 => "Content-Type: text/plain; charset=utf-8\r\n\r\nHola, Vera:\r\n\r\nTe paso lo del sábado, que al final fuimos más de los que pensábamos. Si te\r\nviene bien, quedamos el jueves a las 7 y lo vemos con calma.\r\n\r\n- Traigo las fotos\r\n- Falta decidir el sitio\r\n\r\nUn abrazo,\r\nBruno".into(),
        1 => "Content-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<style>p { color: red }</style><h1>Tu pedido va de camino</h1><p>Hola, Vera. Llega <b>mañana</b> entre las 9 y las 14&nbsp;h.</p><ul><li>Una l&aacute;mpara</li><li>Dos bombillas</li></ul><p><a href=\"https://example.com/\">Seguir el envío</a></p>\r\n--b\r\nContent-Type: application/pdf\r\nContent-Disposition: attachment; filename=factura-118.pdf\r\n\r\n".to_string() + &"%".repeat(84_000) + "\r\n--b\r\nContent-Disposition: attachment; filename=\"Condiciones de la garantía y de las devoluciones de la tienda.txt\"\r\n\r\nAl abrir\r\n--b--",
        3 => "Content-Type: text/plain; charset=utf-8\r\n\r\n".to_string() + &"Las diez de la semana, contadas con calma y sin prisa ninguna, para leerlas con un café.\r\n\r\n".repeat(400),
        _ => "Content-Type: text/html\r\n\r\n<img src=\"https://example.com/a.png\">".into(),
    };
    Ok(body::read(raw.as_bytes(), &|_, bytes| String::from_utf8_lossy(bytes).into_owned()))
}

/// (All with made-up mail: no test looks at the vault or opens a connection.)
#[cfg(test)]
mod tests {
    use super::*;

    /// Made up, and at once; a password is only good if it is "good", and the vault has that one for all.
    pub(super) const QUICK: Source = Source {
        key: |_| Some(Secret::new("good".into())),
        sign: |_, _| Ok(Secret::new("good".into())),
        read: |of, password| made_up(of, if password.text() == "good" { "" } else { WRONG }, 1_797_868_500),
        open: |_, _, (_, id)| made_up_text(id),
        ..MADE_UP
    };

    pub(super) fn chosen(addresses: &[&str]) -> Settings {
        Settings { mail_boxes: addresses.iter().map(|a| Mailbox::of(a, "imap.example.com").unwrap()).collect(), ..Settings::default() }
    }

    fn mail(chosen: &mut Settings, source: Source) -> Mail {
        Mail { source, ..Mail::watch(chosen, false, false, |_| {}) }
    }

    /// The next answer, taken.
    fn hear(mail: &mut Mail, chosen: &mut Settings) -> bool {
        let answer = mail.answers.1.recv_timeout(Duration::from_secs(20)).unwrap();
        mail.take(answer, chosen)
    }

    fn busy(mail: &Mail) -> usize { mail.kept.iter().filter(|k| k.busy).count() }

    /// Read so long ago.
    fn aged(mail: &mut Mail, by: Duration) { mail.kept.iter_mut().for_each(|k| k.when = Instant::now().checked_sub(by)); }

    /// The lock is turned, and what came of it taken.
    fn turns(mail: &mut Mail, turn: Turn) {
        mail.turns(turn, Click::now(0));
        let did = mail.turned.1.recv_timeout(Duration::from_secs(20)).unwrap();
        mail.has_turned(did);
    }

    #[test]
    fn locked_nothing_is_read_nor_kept_and_what_was_on_its_way_is_dropped() {
        let mut chosen = chosen(&["a@example.com", "b@example.com"]);
        let mut mail = mail(&mut chosen, Source { turn: |_, _, _| Ok(()), ..QUICK });
        turns(&mut mail, Turn::On);
        assert_eq!(mail.lock(), (Lock::Open, None));
        mail.opens();
        turns(&mut mail, Turn::Shut);
        (0..2).for_each(|_| _ = hear(&mut mail, &mut chosen));
        assert!(mail.boxes().iter().all(|k| k.inbox.is_none() && k.fail.is_none()) && mail.unread() == 0);
        mail.opens();
        mail.again();
        mail.tick();
        assert_eq!(busy(&mail), 0);
        turns(&mut mail, Turn::Open);
        assert_eq!((mail.lock().0, busy(&mail)), (Lock::Open, 2));
        // With no mailbox there is no lock.
        mail.remove("a@example.com", &mut chosen);
        assert_eq!(mail.lock().0, Lock::Open);
        mail.remove("b@example.com", &mut chosen);
        assert_eq!(mail.lock().0, Lock::Off);
    }

    #[test]
    fn what_hello_does_not_open_stays_locked_and_says_why_unless_it_was_closed() {
        let mut chosen = chosen(&["a@example.com"]);
        let mut mail = mail(&mut chosen, Source { turn: |turn, _, _| if turn == Turn::Open { Err(Refused::Gone) } else { Err(Refused::Closed) }, ..QUICK });
        turns(&mut mail, Turn::On);
        assert_eq!((mail.lock(), mail.stuck()), ((Lock::Off, None), None));
        mail.lock = Lock::Shut;
        turns(&mut mail, Turn::Open);
        assert_eq!((mail.lock(), mail.stuck()), ((Lock::Shut, None), Some(Refused::Gone)));
    }

    #[test]
    fn nothing_is_read_until_somebody_looks() {
        let mut chosen = chosen(&["a@example.com"]);
        let mut mail = mail(&mut chosen, QUICK);
        mail.tick();
        assert_eq!(busy(&mail), 0);
        mail.opens();
        assert_eq!(busy(&mail), 1);
    }

    #[test]
    fn by_itself_it_is_read_only_while_its_number_shows() {
        let mut chosen = chosen(&["a@example.com", "b@example.com"]);
        let mut mail = mail(&mut chosen, QUICK);
        mail.show(true);
        assert_eq!(busy(&mail), 2);
        hear(&mut mail, &mut chosen);
        hear(&mut mail, &mut chosen);
        aged(&mut mail, FRESH);
        mail.tick();
        assert_eq!(busy(&mail), 0);
        aged(&mut mail, EVERY);
        mail.show(false);
        mail.tick();
        assert_eq!(busy(&mail), 0);
        mail.show(true);
        assert_eq!(busy(&mail), 2);
    }

    #[test]
    fn a_password_that_is_not_taken_is_tried_again_only_by_the_user() {
        let mut chosen = chosen(&["a@example.com"]);
        let mut mail = mail(&mut chosen, Source { key: |_| None, ..QUICK });
        mail.opens();
        hear(&mut mail, &mut chosen);
        assert_eq!(mail.kept[0].fail, Some(Fail::Rejected));
        aged(&mut mail, EVERY);
        mail.opens();
        mail.show(true);
        assert_eq!(busy(&mail), 0);
        mail.again();
        assert_eq!(busy(&mail), 1);
    }

    #[test]
    fn one_that_fails_keeps_what_it_said() {
        let mut chosen = chosen(&["a@example.com"]);
        let mut mail = mail(&mut chosen, QUICK);
        mail.opens();
        hear(&mut mail, &mut chosen);
        mail.source.read = |_, _| Err(Fail::Offline);
        aged(&mut mail, EVERY);
        mail.opens();
        hear(&mut mail, &mut chosen);
        assert_eq!((mail.kept[0].fail, mail.list(Which::All).len(), mail.unread()), (Some(Fail::Offline), 10, 4));
    }

    #[test]
    fn a_mailbox_is_kept_only_once_its_server_takes_the_password() {
        let mut chosen = chosen(&[]);
        let mut mail = mail(&mut chosen, QUICK);
        mail.add("a@example.net", "bad", "").unwrap();
        assert_eq!(mail.adding(), Some(None));
        assert!(!hear(&mut mail, &mut chosen));
        assert_eq!((mail.adding(), mail.kept.len(), chosen.mail_boxes.len()), (Some(Some(Fail::Rejected)), 0, 0));
        mail.add("a@example.net", "good", "").unwrap();
        assert!(hear(&mut mail, &mut chosen));
        assert_eq!((mail.adding(), mail.kept.len()), (None, 1));
        assert_eq!(chosen.mail_boxes[0].line(), "a@example.net imap.example.net");
    }

    #[test]
    fn what_the_vault_will_not_keep_is_not_added() {
        let mut chosen = chosen(&[]);
        let mut mail = mail(&mut chosen, Source { keep: |_, _| false, ..QUICK });
        mail.add("a@example.net", "good", "").unwrap();
        assert!(!hear(&mut mail, &mut chosen));
        assert_eq!((mail.adding(), mail.kept.len()), (Some(Some(Fail::NotKept)), 0));
    }

    #[test]
    fn one_given_up_is_never_kept() {
        let mut chosen = chosen(&[]);
        let mut mail = mail(&mut chosen, Source { keep: |_, _| panic!("nobody wants it"), ..QUICK });
        mail.add("a@example.net", "good", "").unwrap();
        mail.cancel();
        assert!(!hear(&mut mail, &mut chosen));
        assert!(mail.kept.is_empty() && mail.adding().is_none());
    }

    #[test]
    fn one_there_is_already_gets_its_new_password() {
        let mut chosen = chosen(&["a@example.com", "b@example.com"]);
        let mut mail = mail(&mut chosen, QUICK);
        mail.kept[0].fail = Some(Fail::Rejected);
        mail.add("A@example.com", "good", "imap.example.com").unwrap();
        hear(&mut mail, &mut chosen);
        assert_eq!((mail.kept.len(), mail.kept[0].fail, chosen.mail_boxes.len()), (2, None, 2));
    }

    #[test]
    fn one_taken_away_says_nothing_more() {
        let mut chosen = chosen(&["a@example.com"]);
        let mut mail = mail(&mut chosen, QUICK);
        mail.opens();
        assert!(mail.remove("a@example.com", &mut chosen));
        assert!(!hear(&mut mail, &mut chosen));
        assert!(mail.kept.is_empty() && chosen.mail_boxes.is_empty());
    }

    /// The next text, heard.
    fn listen(mail: &mut Mail) {
        let text = mail.texts.1.recv_timeout(Duration::from_secs(20)).unwrap();
        mail.heard(text);
    }

    #[test]
    fn what_a_message_says_is_asked_for_as_it_opens_and_is_gone_as_it_shuts() {
        let mut chosen = chosen(&["a@example.com"]);
        let mut mail = mail(&mut chosen, QUICK);
        mail.opens();
        hear(&mut mail, &mut chosen);
        assert!(mail.opened.is_none() && !mail.opening);
        mail.reads(Some(("a@example.com", 10)));
        assert!(mail.opening && mail.text("a@example.com", 10).is_none() && mail.opened.as_ref().unwrap().which == (Some(1), 10));
        listen(&mut mail);
        assert!(mail.text("a@example.com", 10).unwrap().as_ref().unwrap().text.starts_with("Hola") && mail.text("a@example.com", 11).is_none());
        // (Said again, nothing more is asked.)
        mail.reads(Some(("a@example.com", 10)));
        assert!(!mail.opening);
        mail.reads(None);
        assert!(mail.text("a@example.com", 10).is_none());
    }

    #[test]
    fn going_fast_from_one_to_another_only_the_last_is_asked_for() {
        let mut chosen = chosen(&["a@example.com"]);
        let mut mail = mail(&mut chosen, QUICK);
        for id in 10..20 {
            mail.reads(Some(("a@example.com", id)));
        }
        listen(&mut mail);
        assert!(mail.opening && mail.text("a@example.com", 19).is_none());
        listen(&mut mail);
        assert!(!mail.opening && mail.text("a@example.com", 19).is_some());
        // One that comes once it is shut is nobody's.
        mail.reads(Some(("a@example.com", 20)));
        mail.reads(None);
        listen(&mut mail);
        assert!(!mail.opening && mail.opened.is_none());
    }

    #[test]
    fn one_that_can_not_be_read_is_asked_for_again_by_the_user() {
        let mut chosen = chosen(&["a@example.com"]);
        let mut mail = mail(&mut chosen, QUICK);
        mail.reads(Some(("a@example.com", 7)));
        listen(&mut mail);
        assert!(matches!(mail.text("a@example.com", 7), Some(Err(Fail::Offline))));
        mail.reads_again();
        assert!(mail.opening && mail.text("a@example.com", 7).is_none());
        listen(&mut mail);
        mail.reads(Some(("nobody@example.com", 1)));
        assert!(matches!(mail.text("nobody@example.com", 1), Some(Err(Fail::Gone))) && !mail.opening);
    }

    /// The next change, told.
    fn tells(mail: &mut Mail) {
        let went = mail.changed.1.recv_timeout(Duration::from_secs(20)).unwrap();
        mail.told_change(went);
    }

    #[test]
    fn what_is_done_to_a_message_is_seen_at_once_and_a_reading_that_was_on_its_way_does_not_undo_it() {
        let mut chosen = chosen(&["a@example.com"]);
        let mut mail = mail(&mut chosen, Source { change: |_, _, _, _| Ok(()), ..QUICK });
        mail.opens();
        hear(&mut mail, &mut chosen);
        let (gone, read) = { let all = mail.list(Which::Unread); (all[0].1.id, all[1].1.id) };
        let (many, unread) = (mail.list(Which::All).len(), mail.unread());
        let is = |mail: &Mail| (mail.list(Which::All).len(), mail.unread());
        // It is being read as they are done.
        aged(&mut mail, EVERY);
        mail.opens();
        mail.change("a@example.com", gone, Change::Bin);
        mail.change("a@example.com", read, Change::Seen(true));
        assert!(is(&mail) == (many - 1, unread - 2) && mail.changing);
        hear(&mut mail, &mut chosen);
        assert_eq!(is(&mail), (many - 1, unread - 2));
        tells(&mut mail);
        tells(&mut mail);
        assert!(!mail.changing && mail.refused().is_none() && mail.changes.iter().all(|c| c.done.is_some()));
        // And what is read after that is believed.
        aged(&mut mail, Duration::ZERO);
        mail.kept[0].when = None;
        mail.opens();
        hear(&mut mail, &mut chosen);
        assert!(mail.changes.is_empty());
    }

    #[test]
    fn what_can_not_be_done_is_said_and_the_mailbox_is_read_again() {
        let mut chosen = chosen(&["a@example.com"]);
        let mut mail = mail(&mut chosen, Source { change: |_, _, _, _| Err(Fail::Offline), ..QUICK });
        mail.opens();
        hear(&mut mail, &mut chosen);
        let (many, id) = (mail.list(Which::All).len(), mail.list(Which::All)[0].1.id);
        mail.change("a@example.com", id, Change::Archive);
        tells(&mut mail);
        assert!(mail.refused() == Some(Fail::Offline) && busy(&mail) == 1);
        hear(&mut mail, &mut chosen);
        assert_eq!(mail.list(Which::All).len(), many);
    }

    #[test]
    fn an_outlook_takes_no_password_and_none_at_all_until_lumbak_is_registered() {
        let mut chosen = chosen(&[]);
        let mut mail = mail(&mut chosen, QUICK);
        let registered = oauth::client().is_some();
        for (address, server) in [("a@outlook.com", ""), ("a@example.com", "outlook.office365.com")] {
            assert_eq!(mail.add(address, "p", server), Err(if registered { Fail::SignIn } else { Fail::Microsoft }));
            assert!(mail.adding().is_none());
        }
        if !registered {
            assert!(["a@outlook.com", "a@example.com"].iter().all(|address| mail.sign(address) == Err(Fail::Microsoft)) && mail.adding().is_none());
        }
    }

    /// One that is signed in on a page. (As `sign` does it, but for its address: Microsoft's are refused until lumbak is registered.)
    fn signs(mail: &mut Mail) -> Arc<AtomicBool> {
        let left = Arc::<AtomicBool>::default();
        mail.tries(Mailbox::of("a@example.com", "imap.example.com").unwrap(), By::Page(left.clone()), left.clone());
        left
    }

    #[test]
    fn one_signed_in_on_a_page_is_kept_with_what_the_page_gave() {
        let mut chosen = chosen(&[]);
        let mut mail = mail(&mut chosen, Source { keep: |_, given| given.text() == "good", ..QUICK });
        signs(&mut mail);
        assert_eq!(mail.adding(), Some(None));
        assert!(hear(&mut mail, &mut chosen));
        assert_eq!((mail.adding(), mail.kept.len(), chosen.mail_boxes.len()), (None, 1, 1));
    }

    #[test]
    fn one_that_was_not_let_in_on_the_page_says_why() {
        let mut chosen = chosen(&[]);
        let mut mail = mail(&mut chosen, Source { sign: |_, _| Err(Fail::Denied), keep: |_, _| panic!("there is nothing to keep"), ..QUICK });
        signs(&mut mail);
        assert!(!hear(&mut mail, &mut chosen));
        assert_eq!((mail.adding(), mail.kept.len()), (Some(Some(Fail::Denied)), 0));
    }

    #[test]
    fn whoever_waits_for_the_page_hears_that_nobody_does() {
        let waits = |_: &Mailbox, left: &AtomicBool| {
            let end = Instant::now() + Duration::from_secs(20);
            while !left.load(Relaxed) && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(if left.load(Relaxed) { Fail::SignIn } else { Fail::Unexpected })
        };
        let mut chosen = chosen(&[]);
        let mut mail = mail(&mut chosen, Source { sign: waits, ..QUICK });
        // Given up, and in the place of another.
        let first = signs(&mut mail);
        let second = signs(&mut mail);
        assert!(first.load(Relaxed) && !second.load(Relaxed));
        mail.cancel();
        assert!(second.load(Relaxed));
        for _ in 0..2 {
            let answer = mail.answers.1.recv_timeout(Duration::from_secs(20)).unwrap();
            assert_eq!(answer.came.as_ref().err(), Some(&Fail::SignIn));
            assert!(!mail.take(answer, &mut chosen));
        }
        assert!(mail.kept.is_empty() && mail.adding().is_none());
    }

    #[test]
    fn one_whose_sign_in_is_over_waits_for_the_user() {
        let mut chosen = chosen(&["a@example.com"]);
        let mut mail = mail(&mut chosen, Source { read: |_, _| Err(Fail::SignIn), ..QUICK });
        mail.opens();
        hear(&mut mail, &mut chosen);
        aged(&mut mail, EVERY);
        mail.opens();
        mail.show(true);
        assert_eq!((busy(&mail), mail.kept[0].fail), (0, Some(Fail::SignIn)));
    }

    #[test]
    fn a_run_that_is_tried_reads_nobodys_mail() {
        let mail = Mail::watch(&mut chosen(&["a@example.com"]), false, false, |_| {});
        // (By their addresses: these aren't functions of the platform's.)
        assert!(!std::ptr::fn_addr_eq(mail.source.read, REAL.read) && !std::ptr::fn_addr_eq(mail.source.key, REAL.key) && !std::ptr::fn_addr_eq(mail.source.sign, REAL.sign) && !std::ptr::fn_addr_eq(mail.source.open, REAL.open) && !std::ptr::fn_addr_eq(mail.source.change, REAL.change) && !std::ptr::fn_addr_eq(mail.source.listen, REAL.listen));
    }

    #[test]
    fn the_trial_ends_when_it_says() {
        assert_eq!(RUN.iter().map(|step| step.1).sum::<u64>() / 1000, 66);
    }
}
