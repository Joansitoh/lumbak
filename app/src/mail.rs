//! The user's mailboxes, for whoever shows them: when each is read, what it last said, and adding and taking away one. They are
//! read one after another by a thread that ends with the last (`lumbak_platform::mail`): when the view opens and what is known
//! is old, when the user asks, and every five minutes, on the clock's own minute, but only while something shows how many are
//! unread. Else, and with no mailbox, there is nothing here: no thread, no connection, no timer.
//!
//! **What is read is the user's mail**, so a run that is tried (`--trial`, any `--fake-…`) never does: its people are made up,
//! and no password is looked at or kept. Nothing here says an address, a name or a subject on stderr.
use lumbak_core::mail::{Fail, Inbox, Mailbox, Message, Secret, Which, together};
use lumbak_core::settings::Settings;
use lumbak_platform::{awake, mail as asked};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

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
    read: fn(&Mailbox, &Secret) -> Result<Inbox, Fail>,
}

const REAL: Source = Source { key: asked::key, keep: asked::keep, forget: asked::forget, find: asked::find, read: asked::read };
const MADE_UP: Source = Source {
    key: |_| Some(Secret::new(String::new())),
    keep: |_, _| true,
    forget: |_| true,
    find: |of| Mailbox::of(of.address(), &of.usual()[0]),
    read: |of, password| {
        std::thread::sleep(PLAYED);
        made_up(of, password.text(), lumbak_platform::ai::now())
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
}

impl Kept {
    /// How long ago it was last asked.
    pub fn ago(&self) -> Option<Duration> { self.when.map(|at| at.elapsed()) }

    /// (A password that isn't taken is not tried again by itself: some providers lock the account.)
    fn is_old(&self, than: Duration) -> bool {
        self.fail != Some(Fail::Rejected) && self.when.is_none_or(|at| at.elapsed() >= than)
    }
}

/// The one that is being added.
struct Adding {
    id: u32,
    /// None: it is being tried.
    fail: Option<Fail>,
}

/// Something to read, and what came of it.
struct Job {
    id: u32,
    of: Mailbox,
    /// The one just given, of a mailbox that is being added. None: the one that is kept.
    given: Option<Secret>,
}

struct Answer {
    job: Job,
    came: Result<Inbox, Fail>,
}

pub struct Mail {
    kept: Vec<Kept>,
    adding: Option<Adding>,
    /// Something shows how many are unread, so they are read by themselves.
    shown: bool,
    last_id: u32,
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
    match &job.given {
        Some(password) => (source.read)(&job.of, password),
        None => (source.read)(&job.of, &(source.key)(&job.of).ok_or(Fail::Rejected)?),
    }
}

impl Mail {
    /// `real`: the user's own mail; else made up. `fake`: a run of all there is here, with made-up mailboxes.
    pub fn watch(chosen: &mut Settings, real: bool, fake: bool, tell: fn(usize)) -> Self {
        if fake {
            chosen.mail_boxes = ["vera@example.com", "vera.montes@example.org"].iter().filter_map(|address| Mailbox::of(address, "imap.example.com").ok()).collect();
            std::thread::spawn(move || pretend(tell));
        }
        let mut mail = Mail { kept: Vec::new(), adding: None, shown: false, last_id: 0, source: if real { REAL } else { MADE_UP }, answers: channel(), tell };
        for of in &chosen.mail_boxes {
            let id = mail.id();
            mail.kept.push(Kept { of: of.clone(), inbox: None, fail: None, busy: false, id, when: None });
        }
        mail
    }

    fn id(&mut self) -> u32 {
        self.last_id += 1;
        self.last_id
    }

    /// Those are read again, but for the ones that are being read.
    fn ask(&mut self, wants: impl Fn(&Kept) -> bool) {
        let mut jobs = Vec::new();
        for kept in self.kept.iter_mut().filter(|k| !k.busy && wants(k)) {
            (kept.busy, kept.when) = (true, Some(Instant::now()));
            jobs.push(Job { id: kept.id, of: kept.of.clone(), given: None });
        }
        self.start(jobs);
    }

    fn start(&self, jobs: Vec<Job>) {
        if !jobs.is_empty() {
            let (source, answers, tell) = (self.source, self.answers.0.clone(), self.tell);
            std::thread::spawn(move || work(jobs, source, &answers, tell));
        }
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
    }

    /// Try that mailbox, and keep it if its server takes the password (`came` says so; meanwhile `adding` tells how it goes).
    /// Of one there is already, it is its new password. With no `server`, its provider's, or the usual one of its domain.
    pub fn add(&mut self, address: &str, password: &str, server: &str) -> Result<(), Fail> {
        let of = Mailbox::of(address, server)?;
        let id = self.id();
        self.adding = Some(Adding { id, fail: None });
        let given = Some(of.pasted(password));
        self.start(vec![Job { id, of, given }]);
        Ok(())
    }

    /// How adding one goes: None, nothing is being added (or it was, and it is there); then, why it can't be, if it can't.
    pub fn adding(&self) -> Option<Option<Fail>> { self.adding.as_ref().map(|a| a.fail) }

    /// It isn't wanted any more: whatever its server says, nothing is kept.
    pub fn cancel(&mut self) { self.adding = None; }

    /// That mailbox is taken away, and its password with it. (The settings are to be saved.) False: Windows' vault kept it.
    pub fn remove(&mut self, address: &str, chosen: &mut Settings) -> bool {
        let gone = self.kept.iter().find(|k| k.of.is(address)).is_none_or(|k| (self.source.forget)(&k.of));
        self.kept.retain(|k| !k.of.is(address));
        chosen.mail_boxes.retain(|of| !of.is(address));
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
        let Some(password) = job.given else {
            if let Some(kept) = self.kept.iter_mut().find(|k| k.id == job.id) {
                kept.busy = false;
                kept.fail = came.as_ref().err().copied();
                kept.inbox = came.ok().or(kept.inbox.take());
            }
            return false;
        };
        let Some(adding) = self.adding.as_mut().filter(|a| a.id == job.id) else { return false };
        let kept = came.and_then(|inbox| if (self.source.keep)(&job.of, &password) { Ok(inbox) } else { Err(Fail::NotKept) });
        let inbox = match kept {
            Ok(inbox) => inbox,
            Err(fail) => {
                adding.fail = Some(fail);
                return false;
            }
        };
        self.adding = None;
        let new = Kept { of: job.of, inbox: Some(inbox), fail: None, busy: false, id: job.id, when: Some(Instant::now()) };
        match self.kept.iter_mut().find(|k| k.of.is(new.of.address())) {
            Some(was) => *was = new,
            None => self.kept.push(new),
        }
        chosen.mail_boxes = self.kept.iter().map(|k| k.of.clone()).collect();
        true
    }

    /// What a step of the trial does.
    fn play(&mut self, does: &Does, chosen: &mut Settings) -> bool {
        match *does {
            Does::Nothing => {}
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
}

/// The password that no made-up server takes.
const WRONG: &str = "wrong";

/// The trial: what is done, and ms to the next. (30 s in all.)
const RUN: [(Does, u64); 12] = {
    use Does::*;
    [
        (Open, 3000), // the two there are come, one after another
        (Show(true), 2000),
        (Add("vera@outlook.com", "p"), 2000), // it can't be, yet
        (Add("vera@example.net", WRONG), 3000),
        (Add("vera@example.net", "right"), 3000), // a third, whose server is found
        (Add("offline@example.net", "p"), 2000),
        (Cancel, 1000),
        (Nothing, 5000),
        (Again, 4000), // one more has come to each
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
    Ok(Inbox { unread: messages.iter().filter(|m| m.unread).count() as u32, messages })
}

/// (All with made-up mail: no test looks at the vault or opens a connection.)
#[cfg(test)]
mod tests {
    use super::*;

    /// Made up, and at once; a password is only good if it is "good", and the vault has that one for all.
    const QUICK: Source = Source {
        key: |_| Some(Secret::new("good".into())),
        read: |of, password| made_up(of, if password.text() == "good" { "" } else { WRONG }, 1_797_868_500),
        ..MADE_UP
    };

    fn chosen(addresses: &[&str]) -> Settings {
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

    #[test]
    fn outlooks_are_refused_before_anything_is_asked() {
        let mut chosen = chosen(&[]);
        let mut mail = mail(&mut chosen, QUICK);
        assert_eq!(mail.add("a@outlook.com", "p", ""), Err(Fail::Microsoft));
        assert!(mail.adding().is_none());
    }

    #[test]
    fn a_run_that_is_tried_reads_nobodys_mail() {
        let mail = Mail::watch(&mut chosen(&["a@example.com"]), false, false, |_| {});
        // (By their addresses: these aren't functions of the platform's.)
        assert!(!std::ptr::fn_addr_eq(mail.source.read, REAL.read) && !std::ptr::fn_addr_eq(mail.source.key, REAL.key));
    }

    #[test]
    fn the_trial_ends_when_it_says() {
        assert_eq!(RUN.iter().map(|step| step.1).sum::<u64>() / 1000, 30);
    }
}
