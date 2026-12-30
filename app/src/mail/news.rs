//! New mail tells of itself: when each mailbox is listened to, and the notifications of lumbak's own that come of it, which stay in the
//! list until they are put away or their message is read, here or anywhere else.
//!
//! **While nothing comes nothing runs.** Where the server tells by itself (IDLE) a line stays open to it and nobody waits on it: Windows
//! says when there is something (`platform::mail::Live`), and then a thread sees what and ends. All that is timed hangs from the clock's own minute
//! ([`Mail::attend`]): each line is renewed now and then, one that was lost is tried again, each time later, and a server that doesn't tell
//! by itself is asked. With no mailbox or with the option off there is no line, no thread and no notification.
//!
//! Up to where each was told is two numbers (`Mark`), which are kept with the rest of the state: nothing of a message is, and none is told twice.
use super::*;
use crate::say;
use lumbak_core::mail::imap::ear::{Mark, New, News};
use lumbak_core::mail::marks;
use lumbak_core::pill::Notification;
use lumbak_core::toast::{Button, Extra, Go, Tone};
use lumbak_platform::mail::{Asks, Live};
use lumbak_platform::notes::Note;
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

/// The first of the ids of ours. (Windows counts its own up from 1.) And that one, only on the pill, stands for several.
pub const MANY: u32 = 0xF000_0000;
const IDS: u32 = 1 << 24;
/// How many there are at most: of more, the oldest go.
const MOST: usize = 30;
/// How long a line is quiet before it is asked to go on: some hang up after half an hour, and some routers forget it before.
const RENEW: Duration = Duration::from_secs(10 * 60);
/// How often a server that doesn't tell by itself is asked.
const ASKED: Duration = Duration::from_secs(3 * 60);
/// More than this between two of the clock's minutes: the PC has been asleep.
const SLEPT: Duration = Duration::from_secs(90);

/// That one is of a message, or stands for several.
pub fn is(id: u32) -> bool { (MANY..MANY + IDS).contains(&id) }

/// The keys of whoever new mail comes from: the providers of the user's mailboxes, and the envelope of several at once. None, if none is told.
pub fn senders(chosen: &Settings) -> impl Iterator<Item = &'static str> {
    let boxes = if chosen.mail_notices { &chosen.mail_boxes[..] } else { &[] };
    boxes.iter().map(|of| marks::key(of.provider())).chain((!boxes.is_empty()).then_some(marks::ANY))
}

/// How long after so many failures in a row it is tried again: the first time at once, for lines are lost for nothing.
fn pause(fails: u32) -> Duration {
    let minutes = [0, 0, 1, 2, 4, 8].get(fails as usize).copied().unwrap_or(15);
    Duration::from_secs(minutes * 60)
}

/// The notifications that were put away, by their ids, for the next [`Mail::came`]: whoever hears of the click has no mailboxes at hand.
static AWAY: Mutex<Vec<u32>> = Mutex::new(Vec::new());

/// Of those notifications, the ones that are of a message go.
pub fn put_away(ids: &[u32]) {
    let ours: Vec<u32> = ids.iter().copied().filter(|id| is(*id)).collect();
    if !ours.is_empty() {
        AWAY.lock().unwrap_or_else(PoisonError::into_inner).extend(ours);
        crate::post(crate::WM_MAIL);
    }
}

/// All of new mail is put away. True: there was nothing else.
pub fn clear(held: &Option<Vec<Note>>) -> bool {
    let all: Vec<u32> = held.iter().flatten().map(|n| n.id).collect();
    put_away(&all);
    !all.is_empty() && all.iter().all(|id| is(*id))
}

/// How a mailbox is listened to.
#[derive(Default)]
pub(super) struct Ear {
    /// The line, while nobody is at it.
    live: Option<Live>,
    /// A thread is at it.
    busy: bool,
    /// How many times in a row it failed, and why the last.
    fails: u32,
    fail: Option<Fail>,
    /// When it is to be renewed, asked or tried again. None: now.
    next: Option<Instant>,
    /// Up to where it was told. None: never yet.
    pub mark: Option<Mark>,
}

/// What came of listening to one, and the line if it goes on.
pub(super) type Came = Result<(Option<Live>, Mark, News), Fail>;
/// Which mailbox, and that.
type Heard = (u32, Came);

/// A message that was told of.
struct Told {
    address: String,
    valid: u32,
    message: Message,
    note: Note,
    /// The code it brings, until the pill has it.
    code: Option<String>,
}

impl Told {
    fn is(&self, address: &str, id: u32) -> bool { self.message.id == id && self.address.eq_ignore_ascii_case(address) }
}

pub(super) struct Listens {
    on: bool,
    codes: bool,
    heard: (Sender<Heard>, Receiver<Heard>),
    /// The last first.
    told: Vec<Told>,
    last: u32,
    /// The clock's last minute; and the network there was then.
    minute: SystemTime,
    through: Option<String>,
    /// The notifications are others, or the marks.
    news: bool,
    marks: bool,
}

impl Default for Listens {
    fn default() -> Self { Listens { on: false, codes: false, heard: channel(), told: Vec::new(), last: 0, minute: SystemTime::now(), through: None, news: false, marks: false } }
}

impl Mail {
    /// Up to where each was told in another run, in the order of the settings.
    pub fn remembers(&mut self, marks: &[Option<Mark>]) { self.kept.iter_mut().zip(marks).for_each(|(kept, mark)| kept.ear.mark = *mark); }

    /// Whether new ones are to be told, and their codes: the options, at each turn of the loop. `undoable`: they were just turned off, and what
    /// there is stays until that can't be undone.
    pub fn listens(&mut self, on: bool, codes: bool, undoable: bool) {
        self.news.codes = codes;
        if !on && !undoable && !self.news.told.is_empty() {
            self.news.told.clear();
            self.news.news = true;
        }
        if on != std::mem::replace(&mut self.news.on, on) {
            if !on {
                // (On again some day, what came in between is old.)
                self.kept.iter_mut().for_each(|k| k.ear = Ear::default());
                self.news.marks = true;
            }
            self.attend();
        }
    }

    /// The clock's minute, for those that are listened to.
    pub(super) fn minute(&mut self) {
        let last = std::mem::replace(&mut self.news.minute, SystemTime::now());
        if last.elapsed().is_ok_and(|gone| gone > SLEPT) {
            self.kept.iter_mut().for_each(|k| k.ear.next = None);
        }
        self.attend();
    }

    /// The PC reaches the Internet through that network, or doesn't. With another one, the lines went through the one before, and one
    /// that couldn't be may be now.
    pub fn moved(&mut self, through: Option<String>) {
        if through.is_none() || self.news.through == through {
            self.news.through = through;
            return;
        }
        self.news.through = through;
        self.kept.iter_mut().for_each(|k| k.ear.next = None);
        self.attend();
    }

    /// Those with something to say, and those whose time has come, are seen to.
    pub(super) fn attend(&mut self) {
        if !self.news.on || self.lock == Lock::Shut {
            return;
        }
        let (now, seen) = (Instant::now(), awake::now());
        for kept in &mut self.kept {
            let ear = &mut kept.ear;
            let came = ear.live.as_mut().is_some_and(Live::has_come);
            let due = ear.next.is_none_or(|at| at <= now);
            // (A password that wasn't taken isn't tried again by itself; and with nobody there, only a line that is open goes on.)
            if ear.busy || ear.fail.is_some_and(Fail::is_theirs) || !(came || due && (seen || ear.live.is_some())) {
                continue;
            }
            ear.busy = true;
            let told = self.news.told.iter().filter(|t| kept.of.is(&t.address) && ear.mark.is_some_and(|mark| mark.valid == t.valid)).map(|t| t.message.id).collect();
            let asks = Asks { known: ear.mark, codes: self.news.codes, told };
            let (id, of, live, source, says, tell) = (kept.id, kept.of.clone(), ear.live.take(), self.source, self.news.heard.0.clone(), self.tell);
            std::thread::spawn(move || {
                let came = match live {
                    Some(mut live) => live.turn(&asks, !came).map(|(mark, news)| (Some(live), mark, news)),
                    None => (source.key)(&of).ok_or(Fail::Rejected).and_then(|password| (source.listen)(&of, &password, &asks)),
                };
                _ = says.send((id, came));
                tell(0);
            });
        }
    }

    /// The loop was told: what the threads heard, and the ones put away. And a line that has something to say is seen to.
    pub(super) fn hears(&mut self) {
        while let Ok((id, came)) = self.news.heard.1.try_recv() {
            self.hear(id, came);
        }
        let away = std::mem::take(&mut *AWAY.lock().unwrap_or_else(PoisonError::into_inner));
        self.drop_told(|t| away.contains(&t.note.id));
        self.attend();
    }

    /// (Of one that was taken away meanwhile, or with the option off, there is nobody to tell.)
    fn hear(&mut self, id: u32, came: Came) {
        let (on, tell, now) = (self.news.on, self.tell, Instant::now());
        let Some(kept) = self.kept.iter_mut().find(|k| k.id == id && on && k.ear.busy) else { return };
        let ear = &mut kept.ear;
        ear.busy = false;
        ear.fail = came.as_ref().err().copied();
        match came {
            Ok((live, mark, news)) => {
                ear.live = live.and_then(|mut live| live.waits(move || tell(0)).then_some(live));
                (ear.fails, ear.next) = (0, Some(now + if ear.live.is_some() { RENEW } else { ASKED }));
                self.news.marks |= ear.mark.replace(mark) != Some(mark);
                let of = kept.of.address().to_string();
                self.tells(&of, mark.valid, news);
                // (Something changed there: whoever shows how many are unread wants it as it is.)
                if self.shown {
                    self.ask(|k| k.id == id && k.is_old(SOON));
                }
            }
            Err(_) => {
                ear.fails += 1;
                ear.next = Some(now + pause(ear.fails));
            }
        }
    }

    /// What there is to say of that mailbox: a notification for each new message, and those read or gone lose theirs.
    pub(super) fn tells(&mut self, address: &str, valid: u32, news: News) {
        let several = self.kept.len() > 1;
        let Some(kept) = self.kept.iter_mut().find(|k| k.of.is(address)) else { return };
        // (What is known of it follows, without reading it again.)
        if let Some(inbox) = kept.inbox.as_mut().filter(|inbox| inbox.valid == Some(valid)) {
            news.gone.iter().filter(|id| inbox.messages.iter().any(|m| m.id == **id && m.unread)).copied().collect::<Vec<_>>().into_iter().for_each(|id| inbox.change(id, Change::Seen(true)));
            for new in news.new.iter().filter(|new| !inbox.messages.iter().any(|m| m.id == new.message.id)).map(|new| new.message.clone()).collect::<Vec<_>>() {
                inbox.messages.push(new);
                inbox.unread = inbox.unread.saturating_add(1);
            }
        }
        let sender = marks::key(kept.of.provider());
        self.drop_told(|t| t.address == address && news.gone.contains(&t.message.id));
        for New { message, code } in news.new {
            self.news.last = self.news.last % (IDS - 1) + 1;
            let mut text = subject_of(&message);
            if several {
                text = format!("{text} · {address}");
            }
            let button = |label: &str| Button { label: label.into(), go: Go::App(String::new()), tone: Tone::Plain };
            let buttons = keys().into_iter().map(button).collect();
            let when = SystemTime::UNIX_EPOCH + Duration::from_secs(message.at.unwrap_or(0).max(0) as u64);
            let note = Note { id: MANY + self.news.last, app: sender.into(), app_name: say("Mail", "Correo").into(), title: message.from.clone(), text, when, extra: Extra { buttons, ..Extra::default() }.into() };
            self.news.told.insert(0, Told { address: address.into(), valid, message, note, code });
            self.news.news = true;
        }
        self.news.told.truncate(MOST);
    }

    /// Nothing is left to tell of any.
    pub(super) fn untell_all(&mut self) { self.drop_told(|_| true); }

    fn drop_told(&mut self, goes: impl Fn(&Told) -> bool) {
        let had = self.news.told.len();
        self.news.told.retain(|t| !goes(t));
        self.news.news |= self.news.told.len() != had;
    }

    /// That message has been seen, or something was done to it: nothing is left to tell of it.
    pub(super) fn untell(&mut self, address: &str, id: u32) { self.drop_told(|t| t.is(address, id)); }

    /// A mailbox was read: those told that it says are read already have nothing left to tell.
    pub(super) fn untell_read(&mut self, at: usize) {
        let Some(Kept { of, inbox: Some(inbox), .. }) = self.kept.get(at) else { return };
        let read: Vec<u32> = inbox.messages.iter().filter(|m| !m.unread).map(|m| m.id).collect();
        let (address, valid) = (of.address().to_string(), inbox.valid);
        self.drop_told(|t| t.address == address && Some(t.valid) == valid && read.contains(&t.message.id));
    }

    /// Which numbering that mailbox's messages have, as far as is known.
    pub(super) fn numbering(&self, address: &str) -> Option<u32> {
        let kept = self.kept.iter().find(|k| k.of.is(address))?;
        kept.inbox.as_ref().and_then(|inbox| inbox.valid).or(kept.ear.mark.map(|mark| mark.valid))
    }

    /// The notifications there are, the last first.
    pub fn notes(&self) -> impl Iterator<Item = &Note> { self.news.told.iter().map(|t| &t.note) }

    /// The message that notification is of, and its mailbox.
    pub fn told(&self, id: u32) -> Option<(&Mailbox, &Message)> {
        let told = self.news.told.iter().find(|t| t.note.id == id)?;
        Some((&self.kept.iter().find(|k| k.of.is(&told.address))?.of, &told.message))
    }

    /// The button of one of them is pressed.
    pub fn pressed(&mut self, id: u32, button: usize) {
        let Some((told, does)) = self.news.told.iter().find(|t| t.note.id == id).zip(DOES.get(button)) else { return };
        let (address, message) = (told.address.clone(), told.message.id);
        self.change(&address, message, *does);
    }

    /// What the pill says of `new` ones that have come together, or as others still show there: one says itself, and several are told as one.
    pub fn on_pill(&self, new: &[u32]) -> Option<Notification> {
        let new: Vec<&Told> = self.news.told.iter().filter(|t| new.contains(&t.note.id)).collect();
        if let [one] = new[..] {
            return Some(notification(&one.note, None));
        }
        let mut who: Vec<&str> = Vec::new();
        new.iter().for_each(|t| if !who.contains(&&*t.message.from) { who.push(&t.message.from) });
        let sender = marks::one_for(new.iter().map(|t| &*t.note.app)).into();
        let (title, text) = (say(format!("{} new messages", new.len()), format!("{} mensajes nuevos", new.len())), who.join(", "));
        (!new.is_empty()).then_some(Notification { id: MANY, title, text, sender, call: false, code: None })
    }

    /// What the pill says of those that bring a code, the oldest first: once, and nothing of the codes is left here.
    pub fn codes(&mut self) -> Vec<Notification> { self.news.told.iter_mut().rev().filter_map(|t| Some(notification(&t.note, Some(t.code.take()?)))).collect() }

    /// Whether the notifications are others since it was last asked.
    pub fn has_news(&mut self) -> bool { std::mem::take(&mut self.news.news) }

    /// Up to where each mailbox was told, in the order of the settings, if that is another since it was last asked.
    pub fn marks(&mut self) -> Option<Vec<Option<Mark>>> { std::mem::take(&mut self.news.marks).then(|| self.kept.iter().map(|k| k.ear.mark).collect()) }

    /// The trial: so many made-up ones come to that mailbox, or the last that did is read somewhere else.
    pub(super) fn pretend_new(&mut self, address: &str, many: usize, code: Option<&str>) {
        const PEOPLE: [(&str, &str); 3] = [("Noa Prieto", "¿Comemos el viernes?"), ("Banco Alameda", "Tu extracto está listo"), ("Bruno Salas", "Re: fotos del sábado")];
        let (now, first) = (lumbak_platform::ai::now(), self.news.last + 900);
        let who = |n: usize| if code.is_some() { ("Banco Alameda", "Tu código para entrar") } else { PEOPLE[n % PEOPLE.len()] };
        let new = (0..many).map(|n| (first + n as u32, who(n)));
        let new = new.map(|(id, (from, subject))| New { message: Message { id, from: from.into(), address: "hola@example.com".into(), subject: subject.into(), at: Some(now), unread: true, older: false }, code: code.map(String::from).filter(|_| self.news.codes) });
        let new = new.collect();
        self.tells(address, 1, News { new, gone: Vec::new() });
    }

    pub(super) fn pretend_read(&mut self, address: &str) {
        let last = self.news.told.iter().find(|t| t.address == address).map(|t| t.message.id);
        self.tells(address, 1, News { new: Vec::new(), gone: last.into_iter().collect() });
    }

    /// One was taken away.
    pub(super) fn forgets(&mut self, address: &str) {
        self.drop_told(|t| t.address.eq_ignore_ascii_case(address));
        self.news.marks = true;
    }
}

fn notification(note: &Note, code: Option<String>) -> Notification {
    Notification { id: note.id, title: note.title.clone(), text: note.text.clone(), sender: note.app.clone(), call: false, code }
}

/// What the buttons of one do, in their order.
const DOES: [Change; 3] = [Change::Seen(true), Change::Archive, Change::Bin];

/// And what they say: a word each, for the three share a row of a card.
pub fn keys() -> [&'static str; 3] { [say("Mark read", "Leído"), say("Archive", "Archivar"), say("Delete", "Eliminar")] }

/// What a message is about, for whoever shows it.
pub fn subject_of(m: &Message) -> String { if m.subject.is_empty() { say("(No subject)", "(Sin asunto)").into() } else { m.subject.clone() } }

/// (Nobody's mail, and no server: what listening hears is made up.)
#[cfg(test)]
mod tests {
    use super::super::tests::{QUICK, chosen};
    use super::*;

    const MARK: Mark = Mark { valid: 1, last: 7 };

    fn message(id: u32, from: &str) -> Message { Message { id, from: from.into(), address: "a@example.com".into(), subject: format!("About {id}"), at: Some(1_797_868_000), unread: true, older: false } }

    fn news(new: &[(u32, &str)], gone: &[u32]) -> News { News { new: new.iter().map(|(id, from)| New { message: message(*id, from), code: None }).collect(), gone: gone.to_vec() } }

    fn mail(boxes: &[&str], source: Source) -> Mail { Mail { source, ..Mail::watch(&mut chosen(boxes), false, false, |_| {}) } }

    /// The next thing heard.
    fn hears(mail: &mut Mail) {
        let (id, came) = mail.news.heard.1.recv_timeout(Duration::from_secs(20)).unwrap();
        mail.hear(id, came);
    }

    fn ids(mail: &Mail) -> Vec<u32> { mail.news.told.iter().map(|t| t.message.id).collect() }

    fn busy(mail: &Mail) -> usize { mail.kept.iter().filter(|k| k.ear.busy).count() }

    /// As if its time had come.
    fn due(mail: &mut Mail) { mail.kept.iter_mut().for_each(|k| k.ear.next = None); }

    const ONE: Source = Source { listen: |_, _, asks| Ok((None, Mark { last: 8, ..MARK }, if asks.known.is_none() { news(&[], &[]) } else { news(&[(8, "Ana")], &[]) })), ..QUICK };

    #[test]
    fn with_the_option_off_or_no_mailbox_nothing_runs() {
        let mut one = mail(&["a@example.com"], ONE);
        one.minute();
        assert_eq!(busy(&one), 0);
        let mut none = mail(&[], ONE);
        none.listens(true, false, false);
        none.minute();
        assert!(busy(&none) == 0 && none.marks().is_none());
        // Off again, what there was goes: unless it can still be undone.
        one.tells("a@example.com", 1, news(&[(8, "Ana")], &[]));
        one.listens(false, false, true);
        assert_eq!(ids(&one), [8]);
        one.listens(false, false, false);
        assert!(ids(&one).is_empty() && one.has_news());
    }

    #[test]
    fn one_that_does_not_tell_by_itself_is_asked_now_and_then() {
        let mut mail = mail(&["a@example.com"], ONE);
        mail.listens(true, false, false);
        assert_eq!(busy(&mail), 1);
        hears(&mut mail);
        assert!(ids(&mail).is_empty() && mail.marks() == Some(vec![Some(Mark { last: 8, ..MARK })]) && mail.marks().is_none());
        mail.minute();
        assert_eq!(busy(&mail), 0);
        assert!(mail.kept[0].ear.next.unwrap() > Instant::now() + ASKED - Duration::from_secs(20));
        due(&mut mail);
        mail.minute();
        hears(&mut mail);
        assert_eq!(ids(&mail), [8]);
    }

    #[test]
    fn it_is_tried_again_each_time_later_and_a_password_not_at_all() {
        assert!((1..20).all(|n| pause(n) <= pause(n + 1)) && pause(1).is_zero() && pause(99) == Duration::from_secs(15 * 60));
        let mut mail = mail(&["a@example.com"], Source { listen: |_, _, _| Err(Fail::Offline), ..QUICK });
        mail.listens(true, false, false);
        hears(&mut mail);
        mail.minute();
        hears(&mut mail);
        mail.minute();
        assert_eq!((busy(&mail), mail.kept[0].ear.fails), (0, 2));
        // Another network, and it is tried at once: but not for none, nor for the same one.
        mail.moved(None);
        assert_eq!(busy(&mail), 0);
        mail.moved(Some("Made-up".into()));
        assert_eq!(busy(&mail), 1);
        mail.source.listen = |_, _, _| Err(Fail::Rejected);
        hears(&mut mail);
        due(&mut mail);
        mail.minute();
        hears(&mut mail);
        due(&mut mail);
        mail.moved(Some("Another".into()));
        assert_eq!((busy(&mail), mail.kept[0].ear.fail), (0, Some(Fail::Rejected)));
    }

    #[test]
    fn a_message_has_its_notification_until_it_is_read_or_put_away() {
        let mut mail = mail(&["a@example.com", "b@example.com"], QUICK);
        mail.kept[0].inbox = Some(Inbox { messages: Vec::new(), unread: 3, valid: Some(1) });
        mail.tells("a@example.com", 1, news(&[(8, "Ana"), (9, "Bruno"), (10, "Ana"), (11, "Ana")], &[]));
        mail.tells("b@example.com", 5, news(&[(8, "Carla")], &[]));
        assert_eq!((ids(&mail), mail.kept[0].inbox.as_ref().unwrap().unread), (vec![8, 11, 10, 9, 8], 7));
        let notes: Vec<Note> = mail.notes().cloned().collect();
        assert!(notes.iter().all(|n| is(n.id) && n.id != MANY && n.extra.buttons.len() == 3 && n.sender() == notes[0].sender()));
        assert_eq!((&*notes[0].title, &*notes[0].text), ("Carla", "About 8 · b@example.com"));
        // Read in another place; opened here; marked from its button; and put away.
        mail.tells("a@example.com", 1, news(&[], &[8]));
        assert_eq!((ids(&mail), mail.kept[0].inbox.as_ref().unwrap().unread), (vec![8, 11, 10, 9], 6));
        mail.reads(Some(("a@example.com", 9)));
        assert!(ids(&mail) == [8, 11, 10] && mail.opened.as_ref().unwrap().which == (Some(1), 9));
        mail.pressed(notes[2].id, 0);
        assert_eq!((ids(&mail), mail.kept[0].inbox.as_ref().unwrap().unread), (vec![8, 11], 5));
        mail.drop_told(|t| t.note.id == notes[0].id);
        assert!(ids(&mail) == [11] && mail.has_news() && !mail.has_news());
        assert_eq!(mail.told(notes[1].id).map(|(of, m)| (of.address(), m.id)), Some(("a@example.com", 11)));
        // And with its mailbox, all.
        mail.remove("a@example.com", &mut chosen(&["a@example.com", "b@example.com"]));
        assert!(ids(&mail).is_empty() && mail.marks() == Some(vec![None]));
    }

    #[test]
    fn a_button_does_what_it_says_though_the_mailbox_was_never_read() {
        let mut mail = mail(&["a@example.com"], QUICK);
        mail.kept[0].ear.mark = Some(MARK);
        mail.tells("a@example.com", 1, news(&[(8, "Ana"), (9, "Ana")], &[]));
        let id = mail.notes().next().unwrap().id;
        mail.pressed(id, 2);
        assert!(ids(&mail) == [8] && mail.changes.len() == 1 && mail.changes[0].which == (Some(1), 9) && mail.changes[0].what == Change::Bin);
    }

    #[test]
    fn several_at_once_are_told_as_one() {
        let mut mail = mail(&["a@example.com"], QUICK);
        mail.tells("a@example.com", 1, news(&[(8, "Ana"), (9, "Bruno"), (10, "Ana")], &[]));
        let new: Vec<u32> = mail.notes().map(|n| n.id).collect();
        let one = mail.on_pill(&new[..1]).unwrap();
        assert_eq!((one.id, &*one.title, &*one.text), (new[0], "Ana", "About 10"));
        let all = mail.on_pill(&new).unwrap();
        assert_eq!((all.id, &*all.title, &*all.text), (MANY, "3 new messages", "Ana, Bruno"));
        assert!(mail.on_pill(&[]).is_none());
    }

    #[test]
    fn each_has_the_mark_of_its_provider() {
        let mut mail = mail(&["vera@gmail.com", "ana@example.com"], QUICK);
        mail.tells("vera@gmail.com", 1, news(&[(8, "Ana"), (9, "Bruno")], &[]));
        let gmail: Vec<u32> = mail.notes().map(|n| n.id).collect();
        assert_eq!((&*mail.on_pill(&gmail[..1]).unwrap().sender, &*mail.on_pill(&gmail).unwrap().sender), ("mail:Gmail", "mail:Gmail"));
        mail.tells("ana@example.com", 1, news(&[(8, "Carla")], &[]));
        let all: Vec<u32> = mail.notes().map(|n| n.id).collect();
        assert_eq!((&*mail.on_pill(&all[..1]).unwrap().sender, &*mail.on_pill(&all).unwrap().sender), (marks::ANY, marks::ANY));
    }

    #[test]
    fn a_code_goes_to_the_pill_and_is_not_kept() {
        let mut mail = mail(&["a@example.com"], QUICK);
        let mut some = news(&[(8, "Ana"), (9, "Banco Alameda")], &[]);
        some.new[1].code = Some("482913".into());
        mail.tells("a@example.com", 1, some);
        let all = mail.codes();
        assert!(all.len() == 1 && all[0].id == mail.news.told[0].note.id && all[0].code.as_deref() == Some("482913") && all[0].title == "Banco Alameda");
        assert!(mail.codes().is_empty() && mail.news.told.iter().all(|t| t.code.is_none()));
    }

    #[test]
    fn there_are_never_too_many_nor_two_with_one_id() {
        let mut mail = mail(&["a@example.com"], QUICK);
        mail.news.last = IDS - 3;
        for n in 0..3 {
            let new: Vec<_> = (0..25).map(|id| (n * 100 + id, "Ana")).collect();
            mail.tells("a@example.com", 1, news(&new, &[]));
        }
        let mut all: Vec<u32> = mail.notes().map(|n| n.id).collect();
        all.sort_unstable();
        all.dedup();
        assert!(all.len() == MOST && all.iter().all(|id| is(*id) && *id != MANY) && !is(u32::MAX));
    }

    #[test]
    fn a_new_password_goes_on_from_where_it_was() {
        let mut chosen = chosen(&["a@example.com"]);
        let mut mail = mail(&["a@example.com"], QUICK);
        mail.kept[0].ear = Ear { mark: Some(MARK), fail: Some(Fail::Rejected), ..Ear::default() };
        mail.add("a@example.com", "good", "imap.example.com").unwrap();
        let answer = mail.answers.1.recv_timeout(Duration::from_secs(20)).unwrap();
        mail.take(answer, &mut chosen);
        assert_eq!((mail.kept[0].ear.mark, mail.kept[0].ear.fail), (Some(MARK), None));
    }
}
