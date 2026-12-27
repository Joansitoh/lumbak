//! What the pill says: one thing at a time, the most pressing. A pure function of the state and the
//! moment: nothing is queued, so what was covered comes back by itself if it still has time.
use crate::timer::{self, Kind, Status, Timer};
use std::time::{Duration, Instant};

/// How long the volume stays after each change.
const VOLUME: Duration = Duration::from_millis(1500);
/// How long a notification that the pointer was on stays once that leaves, at least.
const AFTER: Duration = Duration::from_millis(1500);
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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    /// Who plays it: its icon stands in for a picture.
    pub app: String,
    pub playing: bool,
}

/// What the app knows. It fills this in as things happen, then asks `face` and `next_change`.
#[derive(Clone, Debug)]
pub struct State {
    /// The last change of the volume, and until when it shows: `volume_changed` sets both.
    pub volume: Option<(Volume, Instant)>,
    /// The newest notification, and until when it shows: `note` sets both. `None` dismisses it.
    pub notification: Option<(Notification, Instant)>,
    /// How long a notification shows, for those still to come.
    pub notification_time: Duration,
    /// The pointer is on the pill, and on a notification there: that one stays while it is, before anything else.
    over: bool,
    held: bool,
    /// Windows is in do not disturb.
    pub do_not_disturb: bool,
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
            notification: None,
            notification_time: Duration::from_secs(6),
            over: false,
            held: false,
            do_not_disturb: false,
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
        self.volume = Some((volume, now + VOLUME));
    }

    /// A notification arrived. False if it only repeats one of a moment ago, and is ignored.
    pub fn note(&mut self, new: Notification, now: Instant) -> bool {
        self.recent.retain(|(.., at)| now.saturating_duration_since(*at) < REPEAT);
        if self.recent.iter().any(|(title, text, _)| (title, text) == (&new.title, &new.text)) {
            return false;
        }
        self.recent.push((new.title.clone(), new.text.clone(), now));
        self.notification = Some((new, now + self.notification_time));
        self.held = self.over;
        true
    }

    /// The pointer is on the pill now, or not. False if it was already so.
    pub fn point(&mut self, over: bool, now: Instant) -> bool {
        if over == self.over {
            return false;
        }
        if let Some((_, until)) = self.notification.as_mut().filter(|_| self.held) {
            *until = (*until).max(now + AFTER);
        }
        self.held = over && matches!(face(self, now), Face::Notification(_));
        self.over = over;
        true
    }

    /// Notifications stay off the pill.
    fn silent(&self, now: Instant) -> bool {
        self.hide_notifications || self.do_not_disturb || self.timer.is_some_and(|t| t.kind() == Kind::Focus && t.state(now) == Status::Running)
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
    Notification(Notification),
    /// `left` in whole seconds, as `timer::label` shows it, and `fraction` the part of the ring that
    /// goes with it.
    Timer { kind: Kind, left: Duration, fraction: f32, paused: bool },
    Media(Track),
    Idle(Greeting),
}

/// The first that applies, from the most pressing to the least.
pub fn face(state: &State, now: Instant) -> Face {
    if let Some((notification, _)) = state.notification.as_ref().filter(|_| state.held && !state.silent(now)) {
        return Face::Notification(notification.clone());
    }
    if let Some((volume, until)) = state.volume
        && now < until
    {
        return Face::Volume(volume);
    }
    if let Some((notification, until)) = &state.notification
        && now < *until
        && !state.silent(now)
    {
        return Face::Notification(notification.clone());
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
    Notification(u32),
    /// (And whether it is paused: it says so in words.)
    Timer(Kind, bool),
    Media(&'a str),
    Idle,
}

/// Two faces with the same identity are one thing, painted again in place (the volume a notch
/// higher, a second less); another identity is a new thing, which comes in with a movement.
pub fn identity(face: &Face) -> Identity<'_> {
    match face {
        Face::Volume(_) => Identity::Volume,
        Face::Notification(n) => Identity::Notification(n.id),
        Face::Timer { kind, paused, .. } => Identity::Timer(*kind, *paused),
        Face::Media(track) => Identity::Media(&track.title),
        Face::Idle(_) => Identity::Idle,
    }
}

/// How long until the face changes by itself; `None` if it won't. Round it up to what the system's
/// timer can count, and ask again after it rings or anything in the state changes. The hour is part of
/// the state: the greeting's changes come with the app's clock, not from here.
pub fn next_change(state: &State, now: Instant) -> Option<Duration> {
    // Between one of these moments and the next the face stays the same, so the first one that shows
    // another face is the answer. The timer's next second is also how a timer ends.
    let volume = state.volume.as_ref().map(|(_, until)| *until);
    let notification = state.notification.as_ref().map(|(_, until)| *until);
    let second = state.timer.filter(|t| t.state(now) == Status::Running).map(|t| {
        let left = t.left(now);
        now + (left - Duration::from_secs(timer::seconds(left) - 1))
    });
    let shown = face(state, now);
    let moments = [volume, notification, second].into_iter().flatten();
    moments.filter(|&at| at > now && face(state, at) != shown).min().map(|at| at - now)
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
        Notification { id, title: format!("title {id}"), text: "text".into(), sender: "Mail".into() }
    }

    fn track(title: &str, playing: bool) -> Track {
        Track { title: title.into(), artist: "artist".into(), app: String::new(), playing }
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
        let (mut at, mut out) = (now, vec![(0, face(state, now))]);
        while out.len() < most
            && let Some(wait) = next_change(state, at)
        {
            assert!(wait > Duration::ZERO);
            assert_eq!(face(state, at + wait - Duration::from_nanos(1)), out.last().unwrap().1, "nothing changes sooner");
            at += wait;
            assert_ne!(face(state, at), out.last().unwrap().1, "woken for nothing");
            out.push(((at - now).as_millis(), face(state, at)));
        }
        out
    }

    #[test]
    fn the_most_pressing_first() {
        let now = Instant::now();
        let mut s = busy(Kind::Timer, now);
        assert_eq!(face(&s, now), Face::Volume(vol(40)));
        s.volume = None;
        assert_eq!(face(&s, now), Face::Notification(notification(1)));
        s.notification = None;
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

    /// Whoever is reading it has it for as long as the pointer is on it, whatever sounds; and a moment more.
    #[test]
    fn a_notification_under_the_pointer_stays() {
        let now = Instant::now();
        let mut s = State { media: Some(track("song", true)), ..State::default() };
        s.note(notification(1), now);
        let (note, song) = (Face::Notification(notification(1)), Face::Media(track("song", true)));
        assert!(s.point(true, now + ms(3000)) && !s.point(true, now + ms(3001)));
        s.volume_changed(vol(40), now + ms(3500));
        assert_eq!(play(&s, now + ms(3500), 9), [(0, note.clone())]);
        s.point(false, now + ms(20_000));
        assert_eq!(play(&s, now + ms(20_000), 9), [(0, note.clone()), (1500, song.clone())]);
        // One that has gone doesn't come back with the pointer; and one that comes under it stays.
        s.point(true, now + ms(30_000));
        assert_eq!(face(&s, now + ms(30_000)), song);
        s.note(notification(2), now + ms(31_000));
        assert_eq!(play(&s, now + ms(31_000), 9), [(0, Face::Notification(notification(2)))]);
        s.notification = None;
        assert_eq!(face(&s, now + ms(32_000)), song);
    }

    #[test]
    fn the_volume_covers_a_notification_which_returns_if_it_has_time() {
        let now = Instant::now();
        let mut s = State::default();
        s.note(notification(1), now);
        let (note, idle) = (Face::Notification(notification(1)), Face::Idle(Greeting::Evening));

        s.volume_changed(vol(40), now + ms(2000));
        let from = now + ms(2000);
        assert_eq!(play(&s, from, 9), [(0, Face::Volume(vol(40))), (1500, note), (4000, idle.clone())]);

        s.volume_changed(vol(41), now + ms(5000));
        assert_eq!(play(&s, now + ms(5000), 9), [(0, Face::Volume(vol(41))), (1500, idle)], "its time ran out meanwhile");
    }

    #[test]
    fn a_newer_notification_takes_the_place() {
        let now = Instant::now();
        let mut s = State { notification_time: ms(10_000), ..State::default() };
        s.note(notification(1), now);
        s.note(notification(2), now + ms(3000));
        assert_eq!(face(&s, now + ms(12_999)), Face::Notification(notification(2)));
        assert_eq!(next_change(&s, now + ms(3000)), Some(ms(10_000)));
        assert_eq!(face(&s, now + ms(13_000)), Face::Idle(Greeting::Evening));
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
        assert_eq!(face(&s, now + ms(3999)), Face::Notification(notification(3)));
        assert!(s.note(same(5), now + ms(4000)), "ignored repeats don't lengthen the wait");
        let other_text = Notification { text: "more".into(), ..same(6) };
        assert!(s.note(other_text, now + ms(4001)));
    }

    #[test]
    fn do_not_disturb_hides_notifications() {
        let now = Instant::now();
        let mut s = State { do_not_disturb: true, ..State::default() };
        s.note(notification(1), now);
        assert_eq!((face(&s, now), next_change(&s, now)), (Face::Idle(Greeting::Evening), None));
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
        assert_eq!(when, [0, 1500, 6000, 7000, 8000]);
        assert!(matches!(seen[2].1, Face::Timer { left, .. } if left == ms(54_000)));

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
        s.note(Notification { id: 1, title: "hi".into(), text: String::new(), sender: String::new() }, now);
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
