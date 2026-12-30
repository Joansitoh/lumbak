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
mod tests {
    use super::*;

    fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    fn vol(level: u8) -> Volume {
        Volume { level, muted: false }
    }

    fn notification(id: u32) -> Notification {
        Notification { id, title: format!("title {id}"), text: "text".into(), sender: "Mail".into(), call: false, code: None }
    }

    fn track(title: &str, playing: bool) -> Track {
        Track { title: title.into(), artist: "artist".into(), app: String::new(), playing }
    }

    /// The code is offered for its time, under a notification and over what plays, and not in do not disturb.
    #[test]
    fn a_code_is_offered_for_a_while() {
        let now = Instant::now();
        let code = Code { step: 7, each: 30, until: now + ms(60_000) };
        let mut state = State { code: Some(code), media: Some(track("a", true)), ..State::default() };
        assert_eq!((face(&state, now), next_change(&state, now)), (Face::Code(code), Some(ms(60_000))));
        assert!(matches!(face(&state, now + ms(60_000)), Face::Media(_)));
        state.note(notification(1), now);
        assert!(matches!(face(&state, now), Face::Notification(_)));
        let quiet = State { do_not_disturb: true, ..state };
        assert!(matches!(face(&quiet, now), Face::Media(_)));
    }

    /// An app's volume takes the place of the PC's and the other way round, each for its time from the last change.
    #[test]
    fn the_last_volume_to_change_shows() {
        let now = Instant::now();
        let mut s = State { hour: 9, ..State::default() };
        s.volume_changed(vol(40), now);
        s.app_changed("player", vol(70), now + ms(500));
        let of = |s: &State, at| face(s, now + ms(at));
        assert_eq!(of(&s, 600), Face::App("player".into(), vol(70)));
        assert_eq!((of(&s, 1999), of(&s, 2000)), (Face::App("player".into(), vol(70)), Face::Idle(Greeting::Morning)));
        assert_eq!(next_change(&s, now + ms(600)), Some(ms(1400)));
        s.volume_changed(vol(42), now + ms(700));
        assert_eq!(of(&s, 800), Face::Volume(vol(42)));
        // A notch more is the same thing; muted, or another app's, it is another.
        let app = |app: &str, level, muted| Face::App(app.into(), Volume { level, muted });
        assert_eq!(identity(&app("a", 1, false)), identity(&app("a", 90, false)));
        assert_ne!(identity(&app("a", 1, false)), identity(&app("a", 1, true)));
        assert_ne!(identity(&app("a", 1, false)), identity(&app("b", 1, false)));
        assert_ne!(identity(&app("a", 1, false)), identity(&Face::Volume(vol(1))));
    }

    /// The wheel over the pill is of who plays what it says, also while it says how loud that is; and of nobody over a timer.
    #[test]
    fn who_plays_is_known_under_the_volume() {
        let (mut s, now) = (State { media: Some(track("song", true)), ..State::default() }, Instant::now());
        let app = s.media.as_ref().map(|t| t.app.clone());
        s.app_changed("player", vol(40), now);
        assert_eq!((face(&s, now), plays(&s, now)), (Face::App("player".into(), vol(40)), app));
        s.hide_media = true;
        assert_eq!(plays(&s, now), None);
    }

    /// Everything at once, at `now`: a minute's timer, music, a notification and the volume.
    fn busy(kind: Kind, now: Instant) -> State {
        let mut s = State { timer: Some(Timer::start(kind, ms(60_000), now)), media: Some(track("song", true)), hour: 9, ..State::default() };
        assert!(s.note(notification(1), now));
        s.volume_changed(vol(40), now);
        s
    }

    /// The faces from `now` on, each with when it began (ms), waking only when `next_change` says.
    fn play(state: &State, now: Instant, most: usize) -> Vec<(u128, Face)> {
        let mut state = state.clone();
        state.turn(now);
        let (mut at, mut out) = (now, vec![(0, face(&state, now))]);
        while out.len() < most
            && let Some(wait) = next_change(&state, at)
        {
            assert!(wait > Duration::ZERO);
            assert_eq!(face(&state, at + wait - Duration::from_nanos(1)), out.last().unwrap().1, "nothing changes sooner");
            at += wait;
            state.turn(at);
            // (Under a notification it may be only what is behind it that changes.)
            if face(&state, at) != out.last().unwrap().1 {
                out.push(((at - now).as_millis(), face(&state, at)));
            }
        }
        out
    }

    #[test]
    fn the_most_pressing_first() {
        let now = Instant::now();
        let mut s = busy(Kind::Timer, now);
        assert_eq!((face(&s, now), behind(&s, now)), (Face::Notification(notification(1)), Face::Volume(vol(40))));
        s.away(1, now);
        assert_eq!(face(&s, now), Face::Volume(vol(40)));
        s.volume = None;
        assert_eq!(face(&s, now), Face::Timer { kind: Kind::Timer, left: ms(60_000), fraction: 1.0, paused: false });
        s.timer.as_mut().unwrap().pause(now + ms(15_000));
        let paused = Face::Timer { kind: Kind::Timer, left: ms(45_000), fraction: 0.75, paused: true };
        assert_eq!(face(&s, now + ms(99_000)), paused, "a paused timer stays, over the music");
        s.timer.as_mut().unwrap().end();
        assert_eq!(face(&s, now), Face::Media(track("song", true)));
        s.media = Some(track("song", false));
        assert_eq!(face(&s, now), Face::Media(track("song", false)));
        s.media = None;
        assert_eq!(face(&s, now), Face::Idle(Greeting::Morning));
    }

    /// The question gives way to a notification and to the volume, comes back after, and goes when its time is over.
    #[test]
    fn the_question_waits_behind_what_is_more_pressing() {
        let now = Instant::now();
        let mut s = busy(Kind::Timer, now);
        s.timer = None;
        let offer = Resume::Offer(vec!["a".into()]);
        s.resume = Some((offer.clone(), now + ms(120_000)));
        let seen = [(0, Face::Notification(notification(1))), (6000, Face::Resume(offer)), (120_000, Face::Media(track("song", true)))];
        assert_eq!(play(&s, now, 9), seen);
        assert_eq!(behind(&s, now + ms(1500)), seen[1].1);
        let opening = |name: &str, n| Face::Resume(Resume::Opening(name.into(), n, 3));
        assert_ne!(identity(&seen[1].1), identity(&opening("A", 1)));
        assert_ne!(identity(&opening("A", 1)), identity(&opening("B", 2)));
    }

    /// The other question waits for that one, and goes by itself too.
    #[test]
    fn the_two_questions_come_one_after_the_other() {
        let now = Instant::now();
        let offer = Resume::Offer(vec!["a".into()]);
        let s = State { resume: Some((offer.clone(), now + ms(5000))), admin: Some(now + ms(20_000)), update: Some(now + ms(30_000)), hour: 9, ..State::default() };
        assert_eq!(play(&s, now, 9), [(0, Face::Resume(offer)), (5000, Face::Resume(Resume::Admin)), (20_000, Face::Resume(Resume::Update)), (30_000, Face::Idle(Greeting::Morning))]);
    }

    #[test]
    fn the_greeting_follows_the_hour() {
        for hour in 0..24 {
            let want = if (5..12).contains(&hour) { Greeting::Morning } else if (12..20).contains(&hour) { Greeting::Afternoon } else { Greeting::Evening };
            assert_eq!(face(&State { hour, ..State::default() }, Instant::now()), Face::Idle(want), "at {hour}");
        }
    }

    #[test]
    fn each_volume_change_starts_again() {
        let now = Instant::now();
        let mut s = State::default();
        s.volume_changed(vol(40), now);
        s.volume_changed(vol(42), now + ms(1000));
        assert_eq!(face(&s, now + ms(2499)), Face::Volume(vol(42)));
        assert_eq!(face(&s, now + ms(2500)), Face::Idle(Greeting::Evening));
        assert_eq!(next_change(&s, now + ms(1000)), Some(ms(1500)));
        assert_eq!(next_change(&s, now + ms(2500)), None);
    }

    /// Whoever is reading it has it for as long as the pointer is on it; and then all of its time again.
    #[test]
    fn a_notification_under_the_pointer_stays() {
        let now = Instant::now();
        let mut s = State { media: Some(track("song", true)), ..State::default() };
        s.note(notification(1), now);
        let (note, song) = (Face::Notification(notification(1)), Face::Media(track("song", true)));
        assert!(s.point(true, now + ms(3000)) && !s.point(true, now + ms(3001)));
        assert_eq!(s.until(), None);
        assert_eq!(play(&s, now + ms(3500), 9), [(0, note.clone())]);
        s.point(false, now + ms(20_000));
        assert_eq!(play(&s, now + ms(20_000), 9), [(0, note), (6000, song.clone())]);
        // One that has gone doesn't come back with the pointer.
        s.turn(now + ms(30_000));
        s.point(true, now + ms(30_000));
        assert_eq!(face(&s, now + ms(30_000)), song);
    }

    #[test]
    fn the_volume_is_behind_a_notification() {
        let now = Instant::now();
        let mut s = State::default();
        s.note(notification(1), now);
        let (note, idle) = (Face::Notification(notification(1)), Face::Idle(Greeting::Evening));
        s.volume_changed(vol(40), now + ms(2000));
        assert_eq!(next_change(&s, now + ms(2000)), Some(ms(1500)), "what is behind it changes");
        assert_eq!(play(&s, now + ms(2000), 9), [(0, note.clone()), (4000, idle.clone())]);
        s.volume_changed(vol(41), now + ms(5000));
        assert_eq!(play(&s, now + ms(5000), 9), [(0, note), (1000, Face::Volume(vol(41))), (1500, idle)]);
    }

    /// Each has its own time, from when it shows.
    #[test]
    fn notifications_wait_for_each_other() {
        let now = Instant::now();
        let mut s = State { notification_time: ms(10_000), ..State::default() };
        (1..=3).for_each(|id| assert!(s.note(notification(id), now + ms(id as u64 * 1000))));
        assert_eq!(s.more(), 2);
        let note = |id| Face::Notification(notification(id));
        let from = now + ms(3000);
        assert_eq!(play(&s, from, 9), [(0, note(1)), (8000, note(2)), (18_000, note(3)), (28_000, Face::Idle(Greeting::Evening))]);
        // One put away gives its place at once, and one that waited is no longer there.
        s.away(2, from);
        s.away(1, from);
        assert_eq!((face(&s, from), s.more(), next_change(&s, from)), (note(3), 0, Some(ms(10_000))));
        s.keep(|_| false, from);
        assert_eq!(face(&s, from), Face::Idle(Greeting::Evening));
    }

    #[test]
    fn only_so_many_wait_and_the_oldest_give_way() {
        let now = Instant::now();
        let mut s = State::default();
        (1..=40).for_each(|id| assert!(s.note(notification(id), now)));
        assert_eq!(s.more(), WAITING);
        let shown: Vec<_> = play(&s, now, 40).into_iter().filter_map(|(_, f)| if let Face::Notification(n) = f { Some(n.id) } else { None }).collect();
        assert_eq!(shown, [1, 36, 37, 38, 39, 40]);
    }

    #[test]
    fn one_with_a_code_goes_before_the_rest_and_stays_to_be_used() {
        let now = Instant::now();
        let code = |id| Notification { code: Some("482913".into()), ..notification(id) };
        let mut s = State::default();
        (1..=2).for_each(|id| assert!(s.note(notification(id), now)));
        s.note(code(3), now + ms(1000));
        assert_eq!((s.notified(now + ms(1000)).unwrap().id, s.more(), s.until()), (3, 2, Some(now + ms(1000) + TO_COPY)));
        assert!(s.brings_code(3) && !s.brings_code(1));
        // Copied, it goes when the pointer has, or soon.
        s.point(true, now + ms(5000));
        s.copied(2, now + ms(6000));
        assert!(!s.copied);
        s.copied(3, now + ms(6000));
        s.point(false, now + ms(7000));
        assert_eq!(s.until(), Some(now + ms(7000) + COPIED));
        s.turn(now + ms(10_000));
        assert_eq!((s.notified(now + ms(10_000)).unwrap().id, s.until()), (1, Some(now + ms(16_000))));
        // Another for the same is the one that is good; and none takes the place of a call or of what the pointer is on.
        let again = |id| Notification { title: "The bank".into(), ..code(id) };
        s.note(again(4), now + ms(11_000));
        s.note(again(5), now + ms(16_000));
        assert!(s.tells(5) && !s.tells(4) && s.more() == 2);
        s.note(Notification { call: true, ..notification(6) }, now + ms(17_000));
        s.note(code(7), now + ms(18_000));
        assert_eq!(s.notified(now + ms(18_000)).unwrap().id, 6);
        s.away(6, now + ms(19_000));
        assert_eq!(s.notified(now + ms(19_000)).unwrap().id, 7);
        s.point(true, now + ms(20_000));
        s.note(again(8), now + ms(21_000));
        assert!(s.notified(now + ms(21_000)).unwrap().id == 7 && s.tells(8) && !s.tells(5));
    }

    /// It goes before the rest, for as long as it rings; but not over what is being written.
    #[test]
    fn a_call_goes_first_and_stays() {
        let now = Instant::now();
        let call = |id| Notification { call: true, ..notification(id) };
        let mut s = State::default();
        (1..=2).for_each(|id| assert!(s.note(notification(id), now)));
        s.note(call(3), now + ms(2000));
        assert_eq!((s.until(), s.more()), (None, 2));
        assert_eq!(play(&s, now + ms(60_000), 9), [(0, Face::Notification(call(3)))]);
        s.point(true, now + ms(60_000));
        s.point(false, now + ms(60_001));
        assert_eq!(s.until(), None);
        s.away(3, now + ms(61_000));
        let seen: Vec<_> = play(&s, now + ms(61_000), 9).into_iter().map(|(at, _)| at).collect();
        assert_eq!(seen, [0, 6000, 12_000]);
        s.answering = true;
        s.note(call(4), now + ms(62_000));
        assert_eq!(face(&s, now + ms(62_000)), Face::Notification(notification(1)));
        s.away(1, now + ms(63_000));
        assert_eq!(face(&s, now + ms(63_000)), Face::Notification(call(4)));
    }

    #[test]
    fn a_call_may_be_known_to_be_one_later() {
        let now = Instant::now();
        let mut s = State::default();
        (1..=2).for_each(|id| assert!(s.note(notification(id), now)));
        s.rings(2, now);
        s.rings(9, now);
        assert_eq!((s.notified(now).map(|n| (n.id, n.call)), s.until(), s.more()), (Some((2, true)), None, 1));
        s.away(2, now);
        s.rings(1, now);
        assert_eq!((s.notified(now).map(|n| (n.id, n.call)), s.until()), (Some((1, true)), None));
    }

    #[test]
    fn a_notification_shows_six_seconds_unless_told_otherwise() {
        let now = Instant::now();
        let mut s = State::default();
        s.note(notification(1), now);
        assert_eq!(next_change(&s, now), Some(ms(6000)));
    }

    #[test]
    fn a_repeat_within_four_seconds_is_ignored() {
        let now = Instant::now();
        let mut s = State::default();
        let same = |id| Notification { id, sender: "Other".into(), ..notification(1) };
        assert!(s.note(notification(1), now));
        assert!(!s.note(same(2), now + ms(1000)), "another id is no difference");
        assert!(s.note(notification(3), now + ms(2000)));
        assert!(!s.note(same(4), now + ms(3999)), "nor is one in between");
        assert_eq!(s.more(), 1);
        assert!(s.note(same(5), now + ms(4000)), "ignored repeats don't lengthen the wait");
        let other_text = Notification { text: "more".into(), ..same(6) };
        assert!(s.note(other_text, now + ms(4001)));
    }

    #[test]
    fn who_is_being_answered_goes_on_in_the_same_place() {
        let now = Instant::now();
        let mut s = State::default();
        s.note(notification(1), now);
        s.note(notification(2), now);
        s.point(true, now);
        assert!(s.goes_on(1, notification(3), now) && !s.goes_on(1, notification(4), now));
        s.keep(|id| id != 1, now);
        assert_eq!((s.notified(now).map(|n| n.id), s.more()), (Some(3), 1));
        s.point(false, now);
        assert_eq!(s.until(), Some(now + ms(6000)));
    }

    #[test]
    fn a_rule_for_full_screen_is_told_from_the_users_hours() {
        let (from, s) = (Instant::now(), Duration::from_secs);
        let mut rule = Rule::default();
        assert!(!rule.is(false, true, from) && rule.is(true, true, from + s(2)) && rule.is(true, true, from + s(900)));
        assert!(!rule.is(true, false, from + s(901)) && !rule.is(false, false, from + s(902)));
        // Heard of a moment before the app, it is that too; long before, it isn't.
        assert!(!rule.is(true, false, from + s(1000)) && rule.is(true, true, from + s(1001)));
        assert!(!rule.is(true, false, from + s(1100)) && !rule.is(true, true, from + s(1101)));
    }

    #[test]
    fn do_not_disturb_hides_notifications() {
        let now = Instant::now();
        let mut s = State { do_not_disturb: true, ..State::default() };
        s.note(notification(1), now);
        s.note(notification(2), now);
        assert_eq!((face(&s, now), next_change(&s, now), s.more()), (Face::Idle(Greeting::Evening), None, 0));
        s.volume_changed(vol(40), now);
        assert_eq!(face(&s, now), Face::Volume(vol(40)), "the volume is not a notification");
    }

    #[test]
    fn focus_hides_notifications_while_it_runs() {
        let now = Instant::now();
        let mut s = State { timer: Some(Timer::start(Kind::Focus, ms(2000), now)), ..State::default() };
        s.note(notification(1), now);
        let focus = |left, fraction| Face::Timer { kind: Kind::Focus, left: ms(left), fraction, paused: false };
        let note = Face::Notification(notification(1));
        let idle = Face::Idle(Greeting::Evening);
        assert_eq!(play(&s, now, 9), [(0, focus(2000, 1.0)), (1000, focus(1000, 0.5)), (2000, note.clone()), (6000, idle)]);
        s.timer.as_mut().unwrap().pause(now + ms(500));
        assert_eq!(face(&s, now + ms(500)), note, "paused, it silences nothing");
    }

    #[test]
    fn a_countdown_wakes_every_second_only_while_it_shows() {
        let now = Instant::now();
        let s = busy(Kind::Timer, now);
        let seen = play(&s, now, 5);
        let when: Vec<_> = seen.iter().map(|(at, _)| *at).collect();
        assert_eq!(when, [0, 6000, 7000, 8000, 9000]);
        assert!(matches!(seen[1].1, Face::Timer { left, .. } if left == ms(54_000)));

        // Started mid-second, it changes when its own seconds do.
        assert_eq!(next_change(&s, now + ms(7300)), Some(ms(700)));
        // Paused: nothing to wake for.
        let mut s = s;
        s.timer.as_mut().unwrap().pause(now + ms(7300));
        assert_eq!(next_change(&s, now + ms(7300)), None);
    }

    #[test]
    fn a_timer_leaves_when_it_ends() {
        let now = Instant::now();
        let s = State { timer: Some(Timer::start(Kind::Timer, ms(1500), now)), media: Some(track("song", true)), ..State::default() };
        let seen = play(&s, now, 9);
        assert_eq!(seen.iter().map(|(at, _)| *at).collect::<Vec<_>>(), [0, 500, 1500]);
        assert!(matches!(seen[0].1, Face::Timer { fraction: 1.0, .. }), "never more than the whole ring");
        assert_eq!(seen[2].1, Face::Media(track("song", true)));
    }

    #[test]
    fn at_rest_nothing_wakes_the_app() {
        let now = Instant::now();
        assert_eq!(next_change(&State::default(), now), None);
        assert_eq!(next_change(&State { media: Some(track("song", true)), ..State::default() }, now), None);
    }

    #[test]
    fn the_same_thing_is_painted_in_place() {
        let timer = |kind, left| Face::Timer { kind, left: ms(left), fraction: 0.5, paused: false };
        let same = [
            (Face::Volume(vol(40)), Face::Volume(Volume { level: 42, muted: true })),
            (Face::Notification(notification(1)), Face::Notification(Notification { text: "edited".into(), ..notification(1) })),
            (timer(Kind::Focus, 5000), timer(Kind::Focus, 4000)),
            (Face::Media(track("song", true)), Face::Media(track("song", false))),
            (Face::Idle(Greeting::Morning), Face::Idle(Greeting::Afternoon)),
        ];
        for (i, (a, b)) in same.iter().enumerate() {
            assert_eq!(identity(a), identity(b));
            for (other, _) in &same[i + 1..] {
                assert_ne!(identity(a), identity(other));
            }
        }
        assert_ne!(identity(&Face::Notification(notification(1))), identity(&Face::Notification(notification(2))));
        assert_ne!(identity(&Face::Media(track("one", true))), identity(&Face::Media(track("two", true))));
        assert_ne!(identity(&timer(Kind::Timer, 5000)), identity(&timer(Kind::Focus, 5000)));
        assert_ne!(identity(&timer(Kind::Focus, 5000)), identity(&Face::Timer { kind: Kind::Focus, left: ms(5000), fraction: 0.5, paused: true }));
    }
}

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
