//! What the pill says: one thing at a time, the most pressing. A pure function of the state and the
//! moment, so what was covered comes back by itself if it still has time. Only notifications wait for each other: the next
//! one has its time when the one that shows has gone ([`State::turn`]).
use crate::timer::{self, Kind, Status, Timer};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// How long the volume stays after each change.
const VOLUME: Duration = Duration::from_millis(1500);
/// How many notifications wait at most: of more, the oldest are only in the panel.
const WAITING: usize = 5;
/// How long one with a code shows, for there is something to do with it; and once it has been copied.
const TO_COPY: Duration = Duration::from_secs(30);
const COPIED: Duration = Duration::from_secs(3);
/// The same notification again this soon is the same one.
const REPEAT: Duration = Duration::from_secs(4);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Volume {
    /// 0 to 100, whether muted or not.
    pub level: u8,
    pub muted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    /// Windows' own.
    pub id: u32,
    pub title: String,
    pub text: String,
    /// The app it comes from.
    pub sender: String,
    /// Somebody is calling: it goes before the others, and stays until it is answered or gone.
    pub call: bool,
    /// The code to sign in with that it brings: it goes before those that only tell something, and stays long enough to be used.
    pub code: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    /// Who plays it: its icon stands in for a picture.
    pub app: String,
    pub playing: bool,
}

/// The apps that were open before Windows started again (`crate::resume`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resume {
    /// Whether to open them: the first ones, by their keys.
    Offer(Vec<String>),
    /// They are opening: this one's name, and which it is of how many.
    Opening(String, usize, usize),
    /// And in the same words and keys: whether lumbak may work with administrators' windows.
    Admin,
    /// Whether to put the newer version in place.
    Update,
}

/// The code that goes with the password that was just copied. (Which one, and not its digits: this can be printed.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Code {
    /// Which it is of all there have been: another one, another code.
    pub step: u64,
    /// How long each lasts, s.
    pub each: u64,
    pub until: Instant,
}

/// What the app knows. It fills this in as things happen, then asks `face` and `next_change`.
#[derive(Clone, Debug)]
pub struct State {
    /// The last change of a volume, and until when it shows: `volume_changed` and `app_changed` set both. And whose it is:
    /// an app's, by its key, or the PC's (empty).
    pub volume: Option<(Volume, Instant)>,
    of: String,
    /// The notification that shows, and until when (a call: until it goes); and those that wait for it.
    shown: Option<(Notification, Option<Instant>)>,
    waiting: VecDeque<Notification>,
    /// How long a notification shows, for those still to come.
    pub notification_time: Duration,
    /// The pointer is on it, or it is being answered: it stays.
    held: bool,
    /// Its code has been copied: it goes soon.
    copied: bool,
    /// An answer to it is being written: not even a call takes its place.
    pub answering: bool,
    /// Windows is in do not disturb.
    pub do_not_disturb: bool,
    /// And until when it is said.
    pub resume: Option<(Resume, Instant)>,
    /// Until when it is asked whether to work with administrators' windows.
    pub admin: Option<Instant>,
    /// And whether to update.
    pub update: Option<Instant>,
    /// And whether to copy a code.
    pub code: Option<Code>,
    pub timer: Option<Timer>,
    pub media: Option<Track>,
    /// The options: the pill doesn't tell of notifications, or of what plays.
    pub hide_notifications: bool,
    pub hide_media: bool,
    /// The hour on the clock, 0 to 23, for the greeting.
    pub hour: u8,
    /// Title, text and arrival of what came in the last `REPEAT`.
    recent: Vec<(String, String, Instant)>,
}

impl Default for State {
    fn default() -> Self {
        State {
            volume: None,
            of: String::new(),
            shown: None,
            waiting: VecDeque::new(),
            notification_time: Duration::from_secs(6),
            held: false,
            copied: false,
            answering: false,
            do_not_disturb: false,
            resume: None,
            admin: None,
            update: None,
            code: None,
            timer: None,
            media: None,
            hide_notifications: false,
            hide_media: false,
            hour: 0,
            recent: Vec::new(),
        }
    }
}

impl State {
    /// The volume changed: show it, from now.
    pub fn volume_changed(&mut self, volume: Volume, now: Instant) {
        self.app_changed("", volume, now);
    }

    /// That app's did. (Of the two, the last to change is the one that shows.)
    pub fn app_changed(&mut self, app: &str, volume: Volume, now: Instant) {
        self.volume = Some((volume, now + VOLUME));
        if self.of != app {
            self.of = app.into();
        }
    }

    /// A notification arrived. False if it only repeats one of a moment ago, and is ignored.
    pub fn note(&mut self, new: Notification, now: Instant) -> bool {
        self.recent.retain(|(.., at)| now.saturating_duration_since(*at) < REPEAT);
        if self.recent.iter().any(|(title, text, _)| (title, text) == (&new.title, &new.text)) {
            return false;
        }
        self.recent.push((new.title.clone(), new.text.clone(), now));
        self.turn(now);
        // (While they stay off the pill only the newest has its time: they don't come one after another when that ends.)
        // (And the same one again, as our own are, is in the place of the last.)
        // (Asked for again, the code before is good for nothing.)
        let old = |n: &Notification| n.id == new.id || new.code.is_some() && n.code.is_some() && n.sender == new.sender && n.title == new.title;
        self.waiting.retain(|n| !old(n));
        if self.shown.as_ref().is_none_or(|(n, _)| old(n)) || self.silent(now) {
            self.show(new, now);
        } else if !new.call && new.code.is_none() {
            if self.waiting.len() == WAITING {
                self.waiting.pop_front();
            }
            self.waiting.push_back(new);
        } else {
            self.first(new, now);
        }
        true
    }

    /// A call takes the place of the one that shows, which waits for it; or, while that is being answered, comes next. And one with a
    /// code, but not the place of a call, nor of one with the pointer on it.
    fn first(&mut self, new: Notification, now: Instant) {
        match self.shown.take_if(|(n, _)| !self.answering && (new.call || !n.call && !self.held)) {
            Some((before, _)) => {
                self.waiting.push_front(before);
                self.show(new, now);
            }
            None => self.waiting.push_front(new),
        }
    }

    /// Whoever sent the one that shows, which is being answered, goes on: this is told of in its place, for as long as that. False if
    /// that one doesn't show.
    pub fn goes_on(&mut self, id: u32, new: Notification, now: Instant) -> bool {
        let Some((shown, _)) = self.shown.as_mut().filter(|(n, _)| n.id == id) else { return false };
        self.recent.push((new.title.clone(), new.text.clone(), now));
        self.waiting.retain(|n| n.id != new.id);
        *shown = new;
        self.copied = false;
        true
    }

    /// It is known now that this one is a call: what a notification carries may come after its words.
    pub fn rings(&mut self, id: u32, now: Instant) {
        match &mut self.shown {
            Some((n, until)) if n.id == id => (n.call, *until) = (true, None),
            _ => {
                if let Some(i) = self.waiting.iter().position(|n| n.id == id && !n.call)
                    && let Some(new) = self.waiting.remove(i)
                {
                    self.first(Notification { call: true, ..new }, now);
                }
            }
        }
    }

    fn show(&mut self, new: Notification, now: Instant) {
        self.copied = false;
        let until = (!new.call).then(|| now + self.lasts(&new));
        self.shown = Some((new, until));
    }

    /// How long that one shows, from when it comes or the pointer leaves it.
    fn lasts(&self, n: &Notification) -> Duration {
        match n.code {
            Some(_) if self.copied => COPIED,
            Some(_) => TO_COPY.max(self.notification_time),
            None => self.notification_time,
        }
    }

    /// The code of that one is in the clipboard.
    pub fn copied(&mut self, id: u32, now: Instant) {
        if let Some((n, Some(until))) = &mut self.shown
            && n.id == id
            && n.code.is_some()
        {
            (self.copied, *until) = (true, now + COPIED);
        }
    }

    fn next(&mut self, now: Instant) {
        self.shown = None;
        if let Some(next) = self.waiting.pop_front() {
            self.show(next, now);
        }
    }

    /// The one that shows gives its place to the next, if its time is over. To be called before asking what the pill says.
    pub fn turn(&mut self, now: Instant) {
        if self.silent(now) {
            self.waiting.clear();
        }
        if !self.held && matches!(self.shown, Some((_, Some(until))) if until <= now) {
            self.next(now);
        }
    }

    /// That notification has been seen, or put away.
    pub fn away(&mut self, id: u32, now: Instant) {
        self.keep(|n| n != id, now);
    }

    /// Of those there are, only the ones `there` says, by their ids.
    pub fn keep(&mut self, there: impl Fn(u32) -> bool, now: Instant) {
        self.waiting.retain(|n| there(n.id));
        if self.shown.as_ref().is_some_and(|(n, _)| !there(n.id)) {
            self.next(now);
        }
    }

    /// The notification the pill tells of.
    pub fn notified(&self, now: Instant) -> Option<&Notification> {
        let (notification, until) = self.shown.as_ref().filter(|_| !self.silent(now))?;
        (self.held || until.is_none_or(|until| now < until)).then_some(notification)
    }

    /// Whether that one shows, or waits to.
    pub fn tells(&self, id: u32) -> bool {
        self.shown.iter().map(|shown| &shown.0).chain(&self.waiting).any(|n| n.id == id)
    }

    /// The same, and it brings a code.
    pub fn brings_code(&self, id: u32) -> bool {
        self.shown.iter().map(|shown| &shown.0).chain(&self.waiting).any(|n| n.id == id && n.code.is_some())
    }

    /// How many wait for it.
    pub fn more(&self) -> usize {
        self.waiting.len()
    }

    /// When it goes by itself, if it does.
    pub fn until(&self) -> Option<Instant> {
        self.shown.as_ref().filter(|_| !self.held)?.1
    }

    /// The pointer is on the notification now (or it is being answered), or not: then all its time starts again. False if it was already so.
    pub fn point(&mut self, over: bool, now: Instant) -> bool {
        if over == std::mem::replace(&mut self.held, over) {
            return false;
        }
        if let (false, Some((n, Some(_)))) = (over, &self.shown) {
            let until = now + self.lasts(n);
            self.shown.as_mut().unwrap().1 = Some(until);
        }
        true
    }

    /// Notifications stay off the pill.
    fn silent(&self, now: Instant) -> bool {
        self.hide_notifications || self.do_not_disturb || self.timer.is_some_and(|t| t.kind() == Kind::Focus && t.state(now) == Status::Running)
    }
}

/// Whether Windows turned do not disturb on because of a full-screen app, which is no wish of the user's.
#[derive(Default)]
pub struct Rule {
    /// Since when it is on, by itself; and since when an app has a monitor.
    quiet: Option<Instant>,
    full: Option<Instant>,
}

impl Rule {
    /// `ruled`: it is on and the user hasn't turned it on. One that was on before the app came is another rule: the user's hours.
    pub fn is(&mut self, ruled: bool, full: bool, now: Instant) -> bool {
        // (Which of the two is heard of first isn't sure.)
        const TOGETHER: Duration = Duration::from_secs(5);
        self.quiet = self.quiet.filter(|_| ruled).or(ruled.then_some(now));
        self.full = self.full.filter(|_| full).or(full.then_some(now));
        matches!((self.quiet, self.full), (Some(quiet), Some(full)) if quiet + TOGETHER > full)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Greeting {
    Morning,
    Afternoon,
    Evening,
}

/// What the pill says, with what is needed to draw it. Equal faces make equal pictures.
#[derive(Clone, Debug, PartialEq)]
pub enum Face {
    Volume(Volume),
    /// Of that app, by its key.
    App(String, Volume),
    Notification(Notification),
    Resume(Resume),
    /// `left` in whole seconds, as `timer::label` shows it, and `fraction` the part of the ring that
    /// goes with it.
    Timer { kind: Kind, left: Duration, fraction: f32, paused: bool },
    Media(Track),
    Code(Code),
    Idle(Greeting),
}

/// The first that applies, from the most pressing to the least.
pub fn face(state: &State, now: Instant) -> Face {
    state.notified(now).map_or_else(|| behind(state, now), |n| Face::Notification(n.clone()))
}

/// The app that plays what the pill tells of, while it does or once the volume that is over it goes.
pub fn plays(state: &State, now: Instant) -> Option<String> {
    if let Face::Media(track) = under(state, now) { Some(track.app) } else { None }
}

/// What it says besides a notification, which may be on a card of its own.
pub fn behind(state: &State, now: Instant) -> Face {
    if let Some((volume, until)) = state.volume
        && now < until
    {
        return if state.of.is_empty() { Face::Volume(volume) } else { Face::App(state.of.clone(), volume) };
    }
    under(state, now)
}

/// And besides a volume that is being turned.
fn under(state: &State, now: Instant) -> Face {
    // (Over a timer: it is asked once, and soon goes.)
    if let Some((resume, until)) = &state.resume
        && now < *until
    {
        return Face::Resume(resume.clone());
    }
    if state.admin.is_some_and(|until| now < until) {
        return Face::Resume(Resume::Admin);
    }
    if state.update.is_some_and(|until| now < until) {
        return Face::Resume(Resume::Update);
    }
    // (It is wanted at once: over a timer. In do not disturb it is copied from its page.)
    if let Some(code) = state.code.filter(|code| now < code.until && !state.do_not_disturb) {
        return Face::Code(code);
    }
    if let Some(timer) = state.timer
        && timer.state(now) != Status::Over
    {
        let left = Duration::from_secs(timer::seconds(timer.left(now)));
        let fraction = timer::part(left, timer.total());
        return Face::Timer { kind: timer.kind(), left, fraction, paused: timer.state(now) == Status::Paused };
    }
    // Playing or paused is the same place in the order: there is one track.
    if let Some(track) = state.media.as_ref().filter(|_| !state.hide_media) {
        return Face::Media(track.clone());
    }
    Face::Idle(match state.hour {
        5..=11 => Greeting::Morning,
        12..=19 => Greeting::Afternoon,
        _ => Greeting::Evening,
    })
}

/// What a face is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Identity<'a> {
    Volume,
    /// (And whether it is muted: something else is in the number's place.)
    App(&'a str, bool),
    Notification(u32),
    /// (By the app that opens; none, the question.)
    Resume(&'a str),
    Admin,
    Update,
    /// (And whether it is paused: it says so in words.)
    Timer(Kind, bool),
    Media(&'a str),
    /// (Another one takes its place as another face would.)
    Code(u64),
    Idle,
}

/// Two faces with the same identity are one thing, painted again in place (the volume a notch
/// higher, a second less); another identity is a new thing, which comes in with a movement.
pub fn identity(face: &Face) -> Identity<'_> {
    match face {
        Face::Volume(_) => Identity::Volume,
        Face::App(app, v) => Identity::App(app, v.muted),
        Face::Notification(n) => Identity::Notification(n.id),
        Face::Resume(Resume::Offer(_)) => Identity::Resume(""),
        Face::Resume(Resume::Opening(name, ..)) => Identity::Resume(name),
        Face::Resume(Resume::Admin) => Identity::Admin,
        Face::Resume(Resume::Update) => Identity::Update,
        Face::Timer { kind, paused, .. } => Identity::Timer(*kind, *paused),
        Face::Media(track) => Identity::Media(&track.title),
        Face::Code(code) => Identity::Code(code.step),
        Face::Idle(_) => Identity::Idle,
    }
}

/// How long until the face, or what is behind it, changes by itself; `None` if it won't. Round it up to what the system's
/// timer can count, and ask again after it rings or anything in the state changes. The hour is part of
/// the state: the greeting's changes come with the app's clock, not from here.
pub fn next_change(state: &State, now: Instant) -> Option<Duration> {
    // Between one of these moments and the next the face stays the same, so the first one that shows
    // another face is the answer. The timer's next second is also how a timer ends.
    let volume = state.volume.as_ref().map(|(_, until)| *until);
    let notification = state.until();
    let resume = state.resume.as_ref().map(|(_, until)| *until);
    let second = state.timer.filter(|t| t.state(now) == Status::Running).map(|t| {
        let left = t.left(now);
        now + (left - Duration::from_secs(timer::seconds(left) - 1))
    });
    let both = |at| (face(state, at), behind(state, at));
    let shown = both(now);
    let moments = [volume, notification, resume, state.admin, state.update, state.code.map(|code| code.until), second].into_iter().flatten();
    moments.filter(|&at| at > now && both(at) != shown).min().map(|at| at - now)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod options {
    use super::*;

    fn busy(now: Instant) -> State {
        let mut s = State { media: Some(Track { title: "song".into(), artist: String::new(), app: String::new(), playing: true }), ..State::default() };
        s.note(Notification { id: 1, title: "hi".into(), text: String::new(), sender: String::new(), call: false, code: None }, now);
        s
    }

    #[test]
    fn a_pill_that_tells_of_no_notifications_goes_on_with_the_song() {
        let now = Instant::now();
        let s = State { hide_notifications: true, ..busy(now) };
        assert!(matches!(face(&s, now), Face::Media(_)));
    }

    #[test]
    fn a_pill_that_tells_of_no_song_still_tells_of_a_notification_and_then_greets() {
        let now = Instant::now();
        let s = State { hide_media: true, ..busy(now) };
        assert!(matches!(face(&s, now), Face::Notification(_)));
        assert!(matches!(face(&s, now + Duration::from_secs(60)), Face::Idle(_)));
    }
}
