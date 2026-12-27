//! The calls' widget, the loop's side: the call going on, as Windows tells it (`platform::talk`, on a thread of its own only
//! while the widget is on, or while an app is still to be given back what was muted of it), and the one that comes in, by its
//! toast among the notifications. Its pill is told once a second only while the time of a call can be seen; else there is no
//! timer. Discord mutes itself (`platform::discord`), and nothing is owed of that. What lumbak mutes is written down before it is done (`State::talk_muted`), and given back when the call ends, when
//! the widget goes, when lumbak does, or at the next start.
use crate::bar::talk::{Call, Key, Rings};
use crate::bar::Bar;
use crate::switch::Room;
use lumbak_compose::{PAINTS, Painter, Result};
use lumbak_core::settings::{Settings, Widget};
use lumbak_core::sounds::Sound;
use lumbak_core::state::State;
use lumbak_core::talk::{Keys, RINGS, Says, What, keys, mutes_itself};
use lumbak_core::toast::Tone;
use lumbak_core::wins::Click;
use lumbak_platform::notes::{self, Note};
use lumbak_platform::talk::Follow;
use lumbak_platform::{tray, wins};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, PostMessageW, PostThreadMessageW, SetTimer, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_QUIT};

/// The longest name of who calls, in characters.
const WHO: usize = 80;

/// A bar is seen.
static SEEN: AtomicBool = AtomicBool::new(true);

pub struct Talks {
    follow: Option<Follow>,
    /// Windows is asked: else it is all made up.
    real: bool,
    call: Option<Call>,
    /// That one is muted by its own app, not by Windows.
    own: bool,
    rings: Option<Rings>,
    /// When that toast came; and the one that was answered here, which may still be among the notifications.
    since: Option<Instant>,
    answered: Option<u32>,
    /// What Discord says in the tray: that it is in no call (nothing, inside), or in one with those two muted.
    told: Option<Option<[bool; 2]>>,
    /// How many times something was asked to be muted, or not. (What Windows says before it has done them all is old.)
    asked: u32,
    /// A timer of the thread, 0 if there is none: the next second of the call, or the ring that nobody answers.
    pub timer: usize,
    tell: fn(),
}

/// Whether anybody sees a bar. Asked at every turn of the loop.
pub fn seen(now: bool) {
    if SEEN.swap(now, Relaxed) != now {
        came();
    }
}

fn came() {
    crate::post(crate::WM_TALK);
}

impl Talks {
    /// `real`: the user's own calls; else made-up ones. `fake`: a run of all that the widget can show, instead.
    pub fn watch(chosen: &mut Settings, pins: &State, real: bool, fake: bool, play: fn(usize)) -> Self {
        if fake {
            chosen.widgets = vec![Widget::Talk];
            std::thread::spawn(move || pretend(play));
        }
        let mut talks = Talks { follow: None, real, call: (!real && !fake).then(|| made_up(0)), own: false, rings: None, since: None, answered: None, told: None, asked: 0, timer: 0, tell: came };
        talks.want(chosen, pins);
        talks
    }

    /// The settings are these now. (The bars hear of it with the next `show`, at once.)
    pub fn want(&mut self, chosen: &Settings, pins: &State) {
        if self.real {
            let on = chosen.has(Widget::Talk);
            match &self.follow {
                Some(follow) => follow.turn(on),
                None if on || !pins.talk_muted.is_empty() => {
                    self.asked = 0;
                    self.follow = Some(Follow::new(on, &pins.talk_muted, self.tell));
                }
                None => {}
            }
        }
        (self.tell)();
    }

    /// The loop was told: Windows has something to say of the call, a second has gone, or the settings are others. Every bar
    /// shows it.
    pub fn show(&mut self, chosen: &Settings, room: &mut Room, pins: &mut State, keep: Option<&Path>) -> Result<()> {
        if let Some(follow) = &self.follow {
            follow.seen(SEEN.load(Relaxed));
        }
        if let Some(heard) = self.follow.as_ref().map(Follow::take).filter(|heard| heard.done == self.asked) {
            self.own = heard.call.as_ref().is_some_and(|now| now.own);
            self.call = heard.call.map(|now| match self.call.take() {
                Some(call) if call.app == now.app => Call { began: now.began, microphone: now.microphone.or(call.microphone), sound: now.sound.or(call.sound), ..call },
                _ => Call { name: wins::name(&now.app, None), app: now.app, began: now.began, microphone: now.microphone, sound: now.sound, heard: false },
            });
            self.listen();
            write(pins, heard.owed, keep);
            if !chosen.has(Widget::Talk) {
                self.call = None;
                if pins.talk_muted.is_empty() {
                    self.follow = None;
                }
            }
        }
        if self.since.is_some_and(|since| since.elapsed() >= RINGS) {
            self.ring(None);
        }
        for bar in room.bars.iter_mut() {
            bar.talk(room.painter, room.icons, self.call.as_ref(), self.rings.as_ref())?;
        }
        room.icons.fetch(crate::icons_came);
        self.wind(chosen, room.bars.iter().any(Bar::times_call));
        Ok(())
    }

    /// Whether the user is heard now, by the picture Discord has in the tray: it says so there, and no other app does. Whether that is news.
    fn listen(&mut self) -> bool {
        let Some(call) = self.call.as_mut().filter(|call| self.real && mutes_itself(&call.app)) else { return false };
        let now = tray::talks(|app| wins::same_key(app, &call.app)) == Some(Says::Heard);
        std::mem::replace(&mut call.heard, now) != now
    }

    /// Something in the tray is another.
    pub fn tray(&mut self, bars: &[Bar]) -> Result<()> {
        // (All but that the user is heard is for who follows the calls.)
        if let Some(follow) = &self.follow
            && let told = tray::talks(mutes_itself).map(Says::muted)
            && std::mem::replace(&mut self.told, told) != told
        {
            follow.tray();
        }
        if self.listen() { bars.iter().try_for_each(|bar| bar.hears(self.call.as_ref())) } else { Ok(()) }
    }

    /// The timer for the next thing that changes by itself, if anybody would see it. `times`: how long the call lasts is out.
    fn wind(&mut self, chosen: &Settings, times: bool) {
        let on = chosen.has(Widget::Talk) && SEEN.load(Relaxed);
        let second = self.call.as_ref().filter(|_| times).map(|call| 1_000 - call.began.elapsed().subsec_millis());
        let rings = self.since.map(|since| RINGS.saturating_sub(since.elapsed()).as_millis() as u32);
        unsafe {
            if self.timer != 0 {
                _ = KillTimer(None, self.timer);
            }
            // (A timer may ring a moment early: then it would be the second before.)
            self.timer = second.into_iter().chain(rings).min().filter(|_| on).map_or(0, |wait| SetTimer(None, 0, wait + 15, None));
        }
    }

    fn ring(&mut self, rings: Option<Rings>) {
        if self.rings.as_ref().map(|r| r.id) != rings.as_ref().map(|r| r.id) {
            self.since = rings.as_ref().map(|_| Instant::now());
        }
        self.rings = rings;
    }

    /// These are the notifications there are, the newest first: one may be a call. Whether something changed.
    pub fn notes(&mut self, held: &[Note]) -> bool {
        if !self.real {
            return false;
        }
        let rings = |note: &&Note| note.extra.call && self.answered != Some(note.id) && note.when.elapsed().unwrap_or_default() < RINGS;
        let rings = held.iter().find(rings).map(rings_of);
        // (One that rang for too long is still the same one.)
        let same = self.rings == rings;
        if !same {
            self.ring(rings);
        }
        !same
    }

    /// There is a call for the panel to tell of. (Of one that only rings, its keys are all there is.)
    pub fn on(&self) -> bool {
        self.call.is_some()
    }

    /// The panel is to open on that bar.
    pub fn opens(&self, bar: &mut Bar, painter: &Painter) -> Result<()> {
        (self.tell)(); // (its time goes on from now on)
        self.call.as_ref().map_or(Ok(()), |call| bar.talk_lines(painter, call))
    }

    /// What that is called, for who rests on it.
    pub fn name(&self, key: Key) -> String {
        let say = crate::say::<&'static str>;
        let muted = |what| self.call.as_ref().is_some_and(|call| call.is_muted(what));
        match key {
            Key::App => self.call.as_ref().map(|call| call.name.clone()).unwrap_or_default(),
            Key::Open => say("Open", "Abrir").to_string(),
            Key::Microphone if muted(What::Microphone) => say("Unmute microphone", "Activar micrófono").to_string(),
            Key::Microphone => say("Mute microphone", "Silenciar micrófono").to_string(),
            Key::Sound if muted(What::Sound) => say("Unmute sound", "Activar sonido").to_string(),
            Key::Sound => say("Mute sound", "Silenciar sonido").to_string(),
            Key::Caller => self.rings.as_ref().map(|rings| rings.who.clone()).unwrap_or_default(),
            Key::Button(n) => self.rings.as_ref().and_then(|rings| rings.buttons.get(n)).map(|b| b.0.clone()).unwrap_or_default(),
        }
    }

    /// It was clicked. What is left for the loop to do.
    pub fn click(&mut self, key: Key, pins: &mut State, keep: Option<&Path>) -> Does {
        let does = match key {
            Key::App | Key::Open => self.call.as_ref().map_or(Does::Nothing, |call| Does::Bring(call.app.clone())),
            Key::Microphone | Key::Sound => {
                self.mute(if key == Key::Sound { What::Sound } else { What::Microphone }, pins, keep);
                Does::Nothing
            }
            Key::Caller | Key::Button(_) => {
                let Some(rings) = self.rings.take() else { return Does::Nothing };
                (self.since, self.answered) = (None, Some(rings.id));
                match key {
                    Key::Button(n) => Does::Press(rings.id, notes::Part::Button(n)),
                    _ => Does::Press(rings.id, notes::Part::Body),
                }
            }
        };
        (self.tell)();
        match does {
            Does::Nothing => Does::Nothing,
            does if self.real => does,
            does => {
                eprintln!("would do, of a call: {}", if matches!(does, Does::Bring(_)) { "bring its app" } else { "press its toast" });
                Does::Nothing
            }
        }
    }

    /// That of the call is muted, or not any more. It shows at once; Windows does it on the follower's thread.
    fn mute(&mut self, what: What, pins: &mut State, keep: Option<&Path>) {
        let Some(call) = &mut self.call else { return };
        let muted = !call.is_muted(what);
        let sound = match what {
            What::Microphone => &mut call.microphone,
            What::Sound => &mut call.sound,
        };
        *sound = Some(Sound { level: sound.map_or(1.0, |s| s.level), muted });
        if let Some(follow) = &self.follow {
            let mut owed = lumbak_core::talk::Owed::from_lines(&pins.talk_muted);
            owed.set(what, &call.app, muted);
            // (Only what is to be muted is written before it is: what is given back, once it has been. What its app mutes itself
            // isn't owed; if its keys are gone at this very click, Windows mutes, and it is written when that is told.)
            if muted && !self.own {
                write(pins, owed.lines(), keep);
            }
            self.asked += 1;
            follow.mute(what, &call.app, muted);
        }
    }

    /// lumbak goes: everything is given back, and what couldn't be is left written for the next time.
    pub fn end(self, pins: &mut State, keep: Option<&Path>) {
        if let Some(follow) = self.follow {
            write(pins, follow.end(), keep);
        }
    }
}

/// What a click leaves for the loop.
pub enum Does {
    Nothing,
    /// The window of that app comes, or the app starts.
    Bring(String),
    Press(u32, notes::Part),
}

impl Does {
    pub fn done(self, apps: &mut crate::Apps, held: &Option<Vec<Note>>) {
        match self {
            Does::Nothing => {}
            Does::Press(id, part) => crate::press(held, id, part, false),
            Does::Bring(app) => {
                // (Whose sound it is goes by its program, and its windows may go by an id of their own.)
                let of = |window: isize| wins::exe_path(HWND(window as _)).is_some_and(|exe| wins::same_key(&wins::canonical_app(&exe), &app));
                let window = apps.all.iter().find_map(|b| match b.windows.is_empty() {
                    true => None,
                    false if wins::same_key(&b.app, &app) => Some(b.recent),
                    false => b.windows.iter().map(|w| w.hwnd).find(|window| of(*window)),
                });
                apps.go(&app, window.map_or(Click::Start, Click::Bring));
            }
        }
    }
}

fn write(pins: &mut State, owed: Vec<String>, keep: Option<&Path>) {
    if pins.talk_muted == owed {
        return;
    }
    pins.talk_muted = owed;
    if let Some(Err(e)) = keep.map(|dir| std::fs::create_dir_all(dir).and_then(|_| pins.save(dir))) {
        eprintln!("lumbak: what is muted of a call wasn't written down: {e}");
    }
}

fn rings_of(note: &Note) -> Rings {
    let who = if note.title.trim().is_empty() { &note.app_name } else { &note.title };
    let buttons: Vec<(String, Tone)> = note.extra.buttons.iter().map(|b| (crate::bar::label(b).to_string(), b.tone)).collect();
    Rings { id: note.id, app: note.app.clone(), who: who.chars().take(WHO).map(|c| if c.is_control() { ' ' } else { c }).collect(), keys: keys(&note.extra.buttons), buttons }
}

/// A call that has lasted so long.
fn made_up(seconds: u64) -> Call {
    let sound = Some(Sound { level: 0.7, muted: false });
    let began = Instant::now().checked_sub(Duration::from_secs(seconds)).unwrap_or_else(Instant::now);
    Call { app: r"C:\Made up\A chat.exe".into(), name: "A made-up chat".into(), began, microphone: Some(Sound { level: 1.0, muted: false }), sound, heard: false }
}

fn made_up_ring(id: u32, who: &str, buttons: &[(&str, Tone)]) -> Rings {
    let buttons: Vec<(String, Tone)> = buttons.iter().map(|(label, tone)| (label.to_string(), *tone)).collect();
    let told = match buttons[..] {
        [(_, Tone::Bad), (_, Tone::Good)] => Keys::Told { decline: 0, accept: 1 },
        _ => Keys::Words,
    };
    Rings { id, app: r"C:\Made up\Another chat.exe".into(), who: who.into(), buttons, keys: told }
}

/// What the trial posts to our own window at each step, once the call is that.
#[derive(Clone, Copy, Debug)]
enum Posts {
    Nothing,
    Click(Key),
    Panel,
    Esc,
    /// The pointer goes to the pill, or away.
    Over(bool),
}

type Step = (&'static str, fn(&mut Talks), Posts, u64);

const YES_NO: [(&str, Tone); 2] = [("Decline", Tone::Bad), ("Answer", Tone::Good)];

/// The trial: what happens, what is done, and ms to the next. (18 s in all.)
const RUN: [Step; 18] = [
    ("nothing", |_| {}, Posts::Nothing, 700),
    ("somebody calls", |t| t.ring(Some(made_up_ring(1, "Somebody made up", &YES_NO))), Posts::Nothing, 1500),
    ("it is answered", |_| {}, Posts::Click(Key::Button(1)), 150),
    ("the call begins", |t| t.call = Some(made_up(0)), Posts::Nothing, 1800),
    ("the pointer is on it", |_| {}, Posts::Over(true), 800),
    ("and leaves", |_| {}, Posts::Over(false), 600),
    ("the user speaks", |t| t.call.iter_mut().for_each(|c| c.heard = true), Posts::Nothing, 900),
    ("and is silent", |t| t.call.iter_mut().for_each(|c| c.heard = false), Posts::Nothing, 500),
    ("the microphone is muted", |_| {}, Posts::Click(Key::Microphone), 1000),
    ("and the sound", |_| {}, Posts::Click(Key::Sound), 1000),
    ("the mixer lets the microphone be heard", |t| t.call.iter_mut().for_each(|c| c.microphone = Some(Sound { level: 1.0, muted: false })), Posts::Nothing, 900),
    ("somebody else calls", |t| t.ring(Some(made_up_ring(2, "Somebody with quite a long made-up name for a pill", &YES_NO))), Posts::Nothing, 1500),
    ("that one is declined", |_| {}, Posts::Click(Key::Button(0)), 900),
    ("another, whose toast doesn't say which is which", |t| t.ring(Some(made_up_ring(3, "Another", &[("Answer", Tone::Plain), ("Not now", Tone::Plain)]))), Posts::Nothing, 1500),
    ("it hangs up", |t| t.ring(None), Posts::Nothing, 800),
    ("the panel", |t| t.call = Some(made_up(3_598)), Posts::Panel, 2200),
    ("it shuts", |_| {}, Posts::Esc, 500),
    ("the call ends", |t| t.call = None, Posts::Nothing, 900),
];

impl Talks {
    /// A step of the trial, by its number from 1.
    pub fn play(&mut self, step: usize, chosen: &Settings, room: &mut Room, pins: &mut State) -> Result<()> {
        let Some((_, does, posts, _)) = step.checked_sub(1).and_then(|n| RUN.get(n)) else { return Ok(()) };
        does(self);
        room.bars.iter_mut().try_for_each(|bar| bar.set(chosen))?;
        self.show(chosen, room, pins, None)?;
        let Some(bar) = room.bars.first() else { return Ok(()) };
        // By messages to our own window, on the pill and nowhere else.
        let h = bar.screen.input();
        let post = |message, w: usize, l: isize| unsafe { _ = PostMessageW(Some(h), message, WPARAM(w), LPARAM(l)) };
        let click = |(x, y): (f32, f32)| [WM_LBUTTONDOWN, WM_LBUTTONUP].into_iter().for_each(|m| post(m, 0, (y as isize) << 16 | x as isize));
        match *posts {
            Posts::Nothing => {}
            Posts::Click(key) => bar.talk_foot(key).into_iter().for_each(click),
            Posts::Panel => click(bar.talk_blank()),
            Posts::Over(on) => {
                let (x, y) = if on { bar.talk_foot(Key::App).unwrap_or_default() } else { (0.0, 0.0) };
                post(WM_MOUSEMOVE, 0, (y as isize) << 16 | x as isize);
            }
            Posts::Esc => post(WM_KEYDOWN, 0x1B, 0),
        }
        Ok(())
    }
}

/// The trial's thread: the steps of `RUN` one after another, each said on stderr with what was painted before it; and then
/// this copy ends.
fn pretend(play: fn(usize)) {
    let from = Instant::now();
    for (i, (what, _, posts, wait)) in RUN.iter().enumerate() {
        eprintln!("talk {i} at {:.1} s: {what}, {posts:?}; {} paints so far", from.elapsed().as_secs_f32(), PAINTS.load(Relaxed));
        play(i + 1);
        std::thread::sleep(Duration::from_millis(*wait));
    }
    unsafe { _ = PostThreadMessageW(crate::MAIN.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_core::toast::{Button, Extra, Go};
    use std::sync::Arc;
    use std::time::SystemTime;

    fn talks(real: bool) -> Talks {
        Talks { follow: None, real, call: None, own: false, rings: None, since: None, answered: None, told: None, asked: 0, timer: 0, tell: || {} }
    }

    fn note(id: u32, rings: bool, ago: Duration) -> Note {
        let button = |label: &str, tone| Button { label: label.into(), go: Go::App(label.into()), tone };
        let extra = Extra { call: rings, buttons: vec![button("Yes", Tone::Good), button("No", Tone::Bad)], ..Extra::default() };
        Note { id, app: "a".into(), app_name: "A chat".into(), title: "Some\nbody ".to_string() + &"x".repeat(5_000), text: String::new(), when: SystemTime::now() - ago, extra: Arc::new(extra) }
    }

    /// No call of the user's is looked at, nor any thread made, but for their own copy; and a click there reaches nothing.
    #[test]
    fn made_up_ones_ask_nobody() {
        let mut talks = talks(false);
        talks.call = Some(made_up(0));
        let mut pins = State { talk_muted: vec![r"microphone|C:\Made up\Discord.exe".into()], ..State::default() };
        talks.want(&Settings { widgets: vec![Widget::Talk], ..Settings::default() }, &pins);
        assert!(talks.follow.is_none());
        let does = talks.click(Key::Microphone, &mut pins, None);
        assert!(matches!(does, Does::Nothing) && talks.call.as_ref().unwrap().is_muted(What::Microphone) && pins.talk_muted.len() == 1);
        assert!(matches!(talks.click(Key::App, &mut pins, None), Does::Nothing));
        assert!(!talks.notes(&[note(1, true, Duration::ZERO)]) && talks.rings.is_none());
    }

    #[test]
    fn a_toast_of_a_call_rings_until_it_is_answered_or_goes() {
        let mut talks = talks(true);
        assert!(!talks.notes(&[note(1, false, Duration::ZERO)]));
        assert!(talks.notes(&[note(3, true, Duration::ZERO), note(1, false, Duration::ZERO)]));
        let rings = talks.rings.clone().unwrap();
        assert_eq!((rings.who.chars().count(), rings.keys), (WHO, Keys::Told { decline: 1, accept: 0 }));
        assert!(rings.who.starts_with("Some body"));
        // Answered here: it doesn't ring again while Windows still has it.
        assert!(matches!(talks.click(Key::Button(0), &mut State::default(), None), Does::Press(3, notes::Part::Button(0))));
        assert!(!talks.notes(&[note(3, true, Duration::ZERO)]) && talks.rings.is_none());
        // Another; and it hangs up. One of long ago doesn't ring.
        assert!(talks.notes(&[note(4, true, Duration::ZERO)]) && talks.notes(&[]) && talks.rings.is_none());
        assert!(!talks.notes(&[note(5, true, RINGS)]));
    }

    #[test]
    fn the_trial_ends_in_time() {
        assert!((13_000..18_500).contains(&RUN.iter().map(|step| step.3).sum::<u64>()));
    }
}
