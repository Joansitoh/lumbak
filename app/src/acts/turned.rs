//! The wheel over an app of the bar while its previews are closed: how loud the app is, which the main pill shows; and a click with Ctrl,
//! which mutes it or has it heard again. (With them
//! open it is `cards`', which has their sliders to move too.) Until it has been still for a moment, or the pointer goes elsewhere, the
//! wheel is that app's though the row moved and another is there now ([`Spun`]).
//!
//! Windows is asked for the app's sound by a `sessions::Follow` that begins with the first notch and ends a moment after the
//! last: at rest there is nothing. What is turned before it answers is done when it does; an app without a sound of its own
//! answers with none, and nothing shows.
use crate::*;
use lumbak_core::pill::Volume;
use lumbak_core::sounds::Sound as Heard;
use lumbak_platform::sessions::{Follow, Sounds};

/// Where the pointer was when the wheel began to turn, on the desktop: as long as it is about there the wheel is of what it was then.
#[derive(Default)]
pub struct Spun(Option<(f32, f32)>);

impl Spun {
    /// It turned there; `on`: something is being turned already. Whether it goes on with that.
    pub fn goes_on(&mut self, (x, y): (f32, f32), on: bool) -> bool {
        // (A hand on a wheel is never quite still; an icon is some 40 px.)
        let on = on && self.0.is_some_and(|(was_x, was_y)| (x - was_x).abs().max((y - was_y).abs()) <= 12.0);
        if !on {
            self.0 = Some((x, y));
        }
        on
    }
}

/// A notch of the wheel, as of every other volume.
const NOTCH: f32 = 0.02;
/// How long after the last notch it goes on, ms.
const STILL: u32 = 1500;
/// What Windows says this soon after a notch may be from before it.
const ECHO: Duration = Duration::from_millis(300);

pub struct Turned {
    /// Whose wheel it is, and its sound: once heard, with the window it is of.
    app: String,
    heard: Option<(isize, Heard)>,
    follow: Option<Follow>,
    /// The last that had no sound of its own.
    silent: String,
    /// Turned before that was known; and asked to be muted, or heard again.
    notches: f32,
    flip: bool,
    last: Instant,
    timer: usize,
    spun: Spun,
    trial: bool,
}

/// That sound after so many notches: as on a window's card, it is muted no more.
fn turn(was: Heard, notches: f32) -> Heard {
    Heard { level: (was.level + notches * NOTCH).clamp(0.0, 1.0), muted: false }
}

fn shown(heard: Heard) -> Volume {
    Volume { level: (heard.level * 100.0).round() as u8, muted: heard.muted }
}

impl Turned {
    pub fn new(trial: bool) -> Self {
        Turned { app: String::new(), heard: None, follow: None, silent: String::new(), notches: 0.0, flip: false, last: Instant::now(), timer: 0, spun: Spun::default(), trial }
    }

    /// The app the wheel goes on with, now that it turned there.
    pub fn goes_on(&mut self, at: (f32, f32)) -> Option<&str> {
        let on = self.spun.goes_on(at, self.follow.is_some());
        on.then_some(&self.app[..])
    }

    /// It is known that the app has no sound of its own.
    pub fn is_silent(&self, app: &str) -> bool {
        self.silent == app
    }

    /// The wheel turned over that app. How loud it is now, if that is known already.
    pub fn wheel(&mut self, app: &wins::Button, notches: f32) -> Option<Volume> {
        self.begin(app);
        self.notches += notches;
        self.done()
    }

    /// That app is muted, or heard again if it was. How loud it is now, if that is known already.
    pub fn mute(&mut self, app: &wins::Button) -> Option<Volume> {
        self.begin(app);
        self.flip = !self.flip;
        self.done()
    }

    fn begin(&mut self, app: &wins::Button) {
        if self.follow.is_none() || self.app != app.app {
            (self.app, self.heard, self.notches, self.flip) = (app.app.clone(), None, 0.0, false);
            self.follow = Some(Follow::new(app.windows.iter().map(|w| w.hwnd).collect(), || post(WM_SOUNDS)));
        }
        self.last = Instant::now();
        self.timer = unsafe { SetTimer(None, self.timer, STILL, None) };
    }

    /// What was asked is done, once there is what to turn.
    fn done(&mut self) -> Option<Volume> {
        let (window, was) = self.heard?;
        let mut now = turn(was, std::mem::take(&mut self.notches));
        if std::mem::take(&mut self.flip) {
            now.muted = !was.muted;
        }
        if now != was {
            self.heard = Some((window, now));
            if self.trial {
                eprintln!("would set the sound of the app of window {window:#x}: {now:?}");
            } else if let Some(follow) = &self.follow {
                follow.set(window, Some(now.level), (now.muted != was.muted).then_some(now.muted));
            }
        }
        Some(shown(now))
    }

    /// `WM_SOUNDS`: how loud that app is, if there is something to show.
    pub fn came(&mut self) -> Option<(&str, Volume)> {
        let (sounds, _) = self.follow.as_ref()?.take()?;
        let now = self.hears(sounds)?;
        Some((&self.app, now))
    }

    fn hears(&mut self, sounds: Sounds) -> Option<Volume> {
        let first = self.heard.is_none();
        match sounds.into_iter().next() {
            // It has none, or no more: nothing is followed until the wheel turns again.
            None => {
                self.silent = self.app.clone();
                self.end();
                None
            }
            Some(now) if first => {
                self.heard = Some(now);
                self.done()
            }
            Some(now) if self.last.elapsed() > ECHO && self.heard != Some(now) => {
                self.heard = Some(now);
                Some(shown(now.1))
            }
            _ => None,
        }
    }

    /// That timer is this one's: the wheel has been still for long enough.
    pub fn rests(&mut self, timer: usize) -> bool {
        let ours = timer == self.timer && timer != 0;
        if ours {
            self.end();
        }
        ours
    }

    fn end(&mut self) {
        (self.follow, self.heard, self.notches, self.flip) = (None, None, 0.0, false);
        if self.timer != 0 {
            _ = unsafe { KillTimer(None, std::mem::take(&mut self.timer)) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notch_is_two_hundredths_and_never_out_of_the_line() {
        let heard = |level, muted| Heard { level, muted };
        assert_eq!(shown(turn(heard(0.5, false), 1.0)), Volume { level: 52, muted: false });
        assert_eq!(shown(turn(heard(0.5, true), -3.0)), Volume { level: 44, muted: false });
        assert_eq!((turn(heard(0.99, false), 5.0).level, turn(heard(0.01, false), -5.0).level), (1.0, 0.0));
    }

    #[test]
    fn the_wheel_is_of_what_it_began_on_until_the_pointer_goes() {
        let mut spun = Spun::default();
        assert!(!spun.goes_on((100.0, 20.0), false) && spun.goes_on((106.0, 15.0), true) && spun.goes_on((112.0, 20.0), true));
        assert!(!spun.goes_on((113.0, 20.0), true) && spun.goes_on((120.0, 20.0), true) && !spun.goes_on((120.0, 20.0), false));
    }

    /// (As a trial: nobody's sound is changed.)
    #[test]
    fn it_is_muted_and_heard_again_as_loud_as_it_was() {
        let mut t = Turned { flip: true, ..Turned::new(true) };
        assert_eq!(t.done(), None);
        assert_eq!(t.hears(vec![(7, Heard { level: 0.5, muted: false })]), Some(Volume { level: 50, muted: true }));
        t.flip = true;
        assert_eq!(t.done(), Some(Volume { level: 50, muted: false }));
        // Without a sound there is nothing to mute, nor is it left for when there is.
        t.flip = true;
        assert_eq!(t.hears(Vec::new()), None);
        assert!(!t.flip);
    }

    /// (As a trial: nobody's sound is changed.)
    #[test]
    fn what_is_turned_before_it_is_heard_is_done_then() {
        let mut t = Turned { notches: 3.0, ..Turned::new(true) };
        assert_eq!(t.done(), None);
        assert_eq!(t.hears(vec![(7, Heard { level: 0.5, muted: false })]), Some(Volume { level: 56, muted: false }));
        // An echo from before the notch isn't gone back to; what is said later is another's doing.
        assert_eq!(t.hears(vec![(7, Heard { level: 0.52, muted: false })]), None);
        t.last -= Duration::from_secs(1);
        assert_eq!(t.hears(vec![(7, Heard { level: 0.2, muted: true })]), Some(Volume { level: 20, muted: true }));
        // Without a sound there is nothing to show, nor what was turned meanwhile.
        t.notches = 4.0;
        assert_eq!(t.hears(Vec::new()), None);
        assert!(t.heard.is_none() && t.notches == 0.0);
    }
}
