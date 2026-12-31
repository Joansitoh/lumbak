//! What comes of the controls on a window's card among the previews (`bar/apps/peek_controls.rs` shows them): closing the
//! window, how loud its app is, and its player. They hear of the pointer before the pictures that can be pulled out
//! do ([`Cards::point`]): a press on one is neither the start of a pull nor a click on the window. And the Space key,
//! while the pointer is on a card that sounds ([`Cards::space`]).
use crate::*;
use bar::{Control, Player, REACHES};
use lumbak_core::buttons::Button;
use lumbak_core::sounds::{Offers, Sound as Heard, Space, space};
use lumbak_platform::buttons;
use lumbak_platform::sessions::{Follow, Sounds};
use pull::Left;
use windows::Win32::UI::Input::KeyboardAndMouse::{MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey, VK_SPACE};

/// Ours among the thread's keys (`RegisterHotKey`). The other is `pull`'s Esc.
pub const SPACE: i32 = 2;
/// While Space is ours, how often it is asked whether it still should be: ms.
const SURE: u32 = 100;

/// The Space key: ours, or everybody's. Our windows have no keyboard, so it is asked of Windows, and while it is ours
/// nobody can type a space: only [`Key::be`] takes it, and it can't be dropped without giving it back.
struct Key {
    ours: bool,
    /// Turns the loop while the key is ours, so that [`Cards::look`] looks again even if nothing is heard. 0: none.
    timer: usize,
    trial: bool,
}

impl Key {
    fn be(&mut self, ours: bool) {
        if ours == self.ours {
            return;
        }
        if self.trial {
            eprintln!("would {} Windows the Space key", if ours { "ask of" } else { "give back to" });
            self.ours = ours;
            return;
        }
        unsafe {
            if ours {
                // (Another program may have asked for it before: then it stays that one's.)
                self.ours = RegisterHotKey(None, SPACE, MOD_NOREPEAT, VK_SPACE.0 as u32).is_ok();
                if self.ours {
                    self.timer = SetTimer(None, 0, SURE, None);
                }
            } else {
                _ = UnregisterHotKey(None, SPACE);
                _ = KillTimer(None, std::mem::take(&mut self.timer));
                self.ours = false;
            }
        }
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        self.be(false);
    }
}

/// The control the button is down on.
struct Held {
    /// The input window it is in, which has the pointer until the button comes up.
    of: HWND,
    window: isize,
    what: Control,
    since: Instant,
}

/// For the previews that are out, and nothing while there are none.
pub struct Cards {
    held: Option<Held>,
    /// The bar they are over, and their windows.
    out: Option<(HWND, Vec<isize>)>,
    /// Who tells of their sound, and it as it shows.
    follow: Option<Follow>,
    sounds: Sounds,
    player: Option<Player>,
    /// The buttons their app put on them, by window: those that can be drawn.
    own: Vec<(isize, Vec<Button>)>,
    key: Key,
    trial: bool,
    /// What plays is made up: its buttons reach nobody.
    fake: bool,
    /// So is the sound (`--fake-previews`): nobody is asked for it.
    made_up: bool,
    timing: bool,
    /// The wheel turned the sound of that window's app: for the main pill, which shows it too.
    pub turned: Option<(isize, Heard)>,
    /// Since the wheel last turned over the icon: the controls it brought go when it rings. And what it turns until then.
    quiet: usize,
    spun: turned::Spun,
    spins: isize,
}

/// How long those stay once it is still, ms.
const STILL: u32 = 1300;

impl Cards {
    pub fn new(trial: bool, fake: bool, made_up: bool, timing: bool) -> Self {
        Cards { held: None, out: None, follow: None, sounds: Vec::new(), player: None, own: Vec::new(), key: Key { ours: false, timer: 0, trial }, trial, fake, made_up, timing, turned: None, quiet: 0, spun: Default::default(), spins: 0 }
    }

    /// That timer is the wheel's: it has rung, and rings no more.
    pub fn rests(&mut self, timer: usize) -> bool {
        let ours = timer == self.quiet && timer != 0;
        if ours {
            _ = unsafe { KillTimer(None, std::mem::take(&mut self.quiet)) };
        }
        ours
    }

    /// The end of each turn of the loop, as `settle`: whatever brings the previews, changes them or puts them away has
    /// nobody to tell. Whose Space is comes from how things are now, each time: nothing has to remember to give it back.
    /// (`app`: whose they are.)
    pub fn look(&mut self, bars: &mut [Bar], painter: &Painter, app: Option<&wins::Button>) -> Result<()> {
        self.listen(bars, painter, app)?;
        self.key.be(self.spaced(bars).is_some());
        Ok(())
    }

    /// Their sound is followed while they are out, and no longer.
    fn listen(&mut self, bars: &mut [Bar], painter: &Painter, app: Option<&wins::Button>) -> Result<()> {
        let Some((bar, windows)) = bars.iter().find_map(|b| b.peeked().filter(|p| !p.1.is_empty()).map(|p| (b.screen.input(), p.1))) else {
            if self.out.take().is_some() {
                self.let_go();
                (self.follow, self.sounds, self.player, self.own) = (None, Vec::new(), None, Vec::new());
            }
            return Ok(());
        };
        let player = app.and_then(|app| player(&app.app));
        let others = !self.out.as_ref().is_some_and(|(of, shown)| *of == bar && shown == windows);
        let drawn = |w: &isize| {
            let mut own: Vec<_> = buttons::of(*w).into_iter().filter(|b| b.picture.is_some()).collect();
            if let Some(like) = app.and_then(|app| lumbak_core::buttons::beside(&app.app, &own)) {
                own[0] = like;
            }
            (*w, own)
        };
        let own: Vec<_> = windows.iter().map(drawn).filter(|o| !o.1.is_empty()).collect();
        if !others && player == self.player && own == self.own {
            return Ok(());
        }
        (self.player, self.own) = (player, own);
        if others {
            // (What is known of those that stay is good until the new answer.)
            self.sounds.retain(|s| windows.contains(&s.0));
            if !self.made_up {
                self.follow = Some(Follow::new(windows.to_vec(), || post(WM_SOUNDS)));
            } else if let Some(w) = windows.iter().find(|w| crate::trial::windows::sounds(**w) && !self.sounds.iter().any(|s| s.0 == **w)) {
                self.sounds.push((*w, Heard { level: 0.6, muted: false }));
            }
            self.out = Some((bar, windows.to_vec()));
        }
        self.show(bars, painter, false)
    }

    /// `WM_SOUNDS`: there is something new to know of their sound.
    pub fn came(&mut self, bars: &mut [Bar], painter: &Painter) -> Result<()> {
        // (One that was posted before they went, or changed, is late.)
        let Some((mut sounds, took)) = self.follow.as_ref().and_then(Follow::take) else { return Ok(()) };
        if self.timing {
            eprintln!("previews: {} of {} windows have a sound, looked for in {:.2} ms", sounds.len(), self.out.as_ref().map_or(0, |o| o.1.len()), took.as_secs_f64() * 1e3);
        }
        // While the slider is held the pointer says how loud: what was heard is a moment old.
        if let Some(held) = self.held.as_ref().filter(|held| held.what == Control::Level)
            && let (Some(new), Some(shown)) = (sounds.iter_mut().find(|s| s.0 == held.window), self.heard(held.window))
        {
            new.1 = shown;
        }
        if sounds == self.sounds {
            return Ok(());
        }
        self.sounds = sounds;
        self.show(bars, painter, false)
    }

    fn show(&self, bars: &mut [Bar], painter: &Painter, at_once: bool) -> Result<()> {
        let of = self.out.as_ref().map(|o| o.0);
        bars.iter_mut().find(|b| Some(b.screen.input()) == of).map_or(Ok(()), |bar| bar.controls(painter, self.player, &self.sounds, &self.own, at_once))
    }

    /// What Space would do now, and to which window. None: it isn't ours.
    fn spaced(&self, bars: &[Bar]) -> Option<(isize, Control)> {
        let of = self.out.as_ref()?.0;
        let bar = bars.iter().find(|b| b.screen.input() == of)?;
        // (The pointer may have gone and nobody told us: Windows is asked where it is too. A trial's is made up.)
        let window = bar.card_pointed().filter(|_| self.trial || really_on_a_card(bar))?;
        let card = Offers { player: self.player.is_some(), volume: self.heard(window).is_some() };
        let what = match space(Some(card), self.held.is_some())? {
            Space::PlayPause => Control::Play,
            Space::Mute => Control::Mute,
        };
        Some((window, what))
    }

    /// `WM_HOTKEY`, Space: as a click on that control. (One pressed just as the pointer left is late, and does nothing.)
    pub fn space(&mut self, bars: &mut [Bar], painter: &Painter) -> Result<()> {
        let Some((window, what)) = self.spaced(bars) else { return Ok(()) };
        self.act(window, what);
        self.show(bars, painter, false)
    }

    fn heard(&self, window: isize) -> Option<Heard> {
        self.sounds.iter().find(|s| s.0 == window).map(|s| s.1)
    }

    /// Something happened on bar `i`.
    pub fn point(&mut self, e: &Event, i: usize, bars: &mut [Bar], painter: &Painter) -> Result<Left> {
        let (h, trial) = (bars[i].screen.input(), self.trial);
        // Where the pointer is once it is anybody's again. (A trial's moves are all heard, and no leaving is.)
        let pointer = |bars: &[Bar], x: f32, y: f32| Left::This(if trial || bars[i].beneath(x, y).is_some() { Event::Move(h, x, y) } else { Event::Out(h) });
        match *e {
            Event::Press(_, x, y) => {
                self.held = None;
                let Some((window, what)) = bars[i].control_at(x, y) else { return Ok(Left::All) };
                self.held = Some(Held { of: h, window, what, since: Instant::now() });
                // The pointer is ours until the button comes up, wherever it goes. (A trial's is made up.)
                if !trial {
                    unsafe { SetCapture(h) };
                }
                self.slide(i, bars, painter, x)?;
                return Ok(Left::Nothing);
            }
            // Anywhere on a card, or on the icon the cards are of: its app's volume, 2 % a notch. (Told where on the desktop.)
            Event::Wheel(_, x, y, notches) => {
                let corner = bars[i].screen.rect;
                let over = bars[i].hit(x - corner.left as f32, y - corner.top as f32);
                let goes_on = self.spun.goes_on((x, y), self.quiet != 0);
                let window = bars[i].peeked().and_then(|(of, windows)| match over {
                    _ if goes_on && windows.contains(&self.spins) => Some(self.spins),
                    Some(Hit::Peek(n)) => windows.get(n).copied(),
                    Some(on) if on == of => windows.iter().copied().find(|w| self.heard(*w).is_some()),
                    _ => None,
                });
                let Some((window, heard)) = window.and_then(|w| Some((w, self.heard(w)?))) else { return Ok(Left::All) };
                self.loud(window, heard.level + notches * 0.02);
                self.show(bars, painter, false)?;
                self.spins = window;
                // (Over the icon the main pill tells it, and that is enough: a bar without one has only the card to.)
                if bars[i].flat() {
                    bars[i].turned(window)?;
                }
                self.turned = self.heard(window).map(|heard| (window, heard));
                self.quiet = unsafe { SetTimer(None, self.quiet, STILL, None) };
                return Ok(Left::Nothing);
            }
            _ => {}
        }
        let Some(held) = self.held.as_ref().filter(|held| held.of == h) else { return Ok(Left::All) };
        let (window, what) = (held.window, held.what);
        match *e {
            // The button came up and nobody told us.
            Event::Move(_, x, y) if !trial && unsafe { GetKeyState(0x01 /* the left button */) } >= 0 => {
                self.let_go();
                Ok(pointer(bars, x, y))
            }
            Event::Move(_, x, _) => {
                self.slide(i, bars, painter, x)?;
                Ok(Left::Nothing)
            }
            Event::Click(_, x, y) => {
                self.slide(i, bars, painter, x)?;
                self.let_go();
                // Let go off it, a button does nothing.
                if bars[i].control_at(x, y) == Some((window, what)) {
                    self.act(window, what);
                    self.show(bars, painter, false)?;
                    if self.dismisses(window, what) {
                        return Ok(Left::Done);
                    }
                }
                Ok(pointer(bars, x, y))
            }
            // Something took the pointer from us: we won't hear the button come up.
            Event::Lost(_) if !trial => {
                self.held = None;
                Ok(Left::This(Event::Out(h)))
            }
            // (Off our windows, Windows says at every move that the pointer left.)
            Event::Out(_) => Ok(Left::Nothing),
            _ => Ok(Left::All),
        }
    }

    fn let_go(&mut self) {
        if self.held.take().is_some() && !self.trial {
            _ = unsafe { ReleaseCapture() };
        }
    }

    /// The pointer is at `x`: the slider, if that is what is held, goes along.
    fn slide(&mut self, i: usize, bars: &mut [Bar], painter: &Painter, x: f32) -> Result<()> {
        let Some(held) = self.held.as_ref().filter(|held| held.what == Control::Level) else { return Ok(()) };
        // Where the button went down it springs to the pointer; only then can it be put under it without a jump.
        let (window, there) = (held.window, held.since.elapsed() > REACHES);
        let Some(level) = bars[i].level_at(window, x) else { return Ok(()) };
        self.loud(window, level);
        self.show(bars, painter, there)
    }

    /// The app of `window` is that loud from now on, and no longer muted.
    fn loud(&mut self, window: isize, level: f32) {
        let Some(shown) = self.sounds.iter_mut().find(|s| s.0 == window).map(|s| &mut s.1) else { return };
        let (new, was) = (Heard { level: level.clamp(0.0, 1.0), muted: false }, *shown);
        if new != was {
            *shown = new;
            self.set(window, Some(new.level), was.muted.then_some(false));
        }
    }

    fn set(&self, window: isize, level: Option<f32>, muted: Option<bool>) {
        if self.trial {
            eprintln!("would set the sound of the app of window {window:#x}: volume {level:?}, muted {muted:?}");
        } else if let Some(follow) = &self.follow {
            follow.set(window, level, muted);
        }
    }

    /// Whether its app wants the previews away after a click on that one.
    fn dismisses(&self, window: isize, what: Control) -> bool {
        self.own.iter().filter(|o| o.0 == window).flat_map(|o| &o.1).any(|b| what == Control::Own(b.id) && b.answers && b.dismisses)
    }

    /// A click on that one.
    fn act(&mut self, window: isize, what: Control) {
        match what {
            // Asked, as by its own cross: it may have something to save. Its card goes when it has gone.
            Control::Close if self.trial && !wins::ours(window) => eprintln!("would close: window {window:#x}"),
            Control::Close => wins::close_window(window),
            Control::Mute => {
                if let Some(shown) = self.sounds.iter_mut().find(|s| s.0 == window).map(|s| &mut s.1) {
                    shown.muted = !shown.muted;
                    let muted = shown.muted;
                    self.set(window, None, Some(muted));
                }
            }
            Control::Level => {}
            Control::Own(_) if self.trial && !wins::ours(window) => eprintln!("would do: {what:?} of window {window:#x}"),
            Control::Own(id) => buttons::press(window, id),
            Control::Previous if !self.player.is_some_and(|p| p.previous) => {}
            Control::Next if !self.player.is_some_and(|p| p.next) => {}
            Control::Previous | Control::Play | Control::Next if self.trial || self.fake => {
                eprintln!("would do: {what:?}");
                if self.made_up && what == Control::Play {
                    crate::trial::windows::plays();
                }
            }
            Control::Previous => _ = lumbak_core::aside::spawn(|| media::previous(media::SHOWN)),
            Control::Play => _ = lumbak_core::aside::spawn(|| media::play_pause(media::SHOWN)),
            Control::Next => _ = lumbak_core::aside::spawn(|| media::next(media::SHOWN)),
        }
    }
}

/// Whether the PC's pointer is on a card of that bar's, whatever was heard of it.
fn really_on_a_card(bar: &Bar) -> bool {
    let (mut at, corner) = (POINT::default(), bar.screen.rect);
    // (Windows doesn't say on the lock screen: then it isn't.)
    unsafe { GetCursorPos(&mut at) }.is_ok() && matches!(bar.hit((at.x - corner.left) as f32, (at.y - corner.top) as f32), Some(Hit::Peek(_)))
}

/// The player of that app, if what plays on the PC (or would) is its. Windows says which app that is, not which of
/// its windows: all of them have it.
fn player(app: &str) -> Option<Player> {
    let media = MEDIA.lock().unwrap();
    media.0.as_ref().filter(|t| wins::same_key(&t.app, app)).map(|t| Player { playing: t.playing, previous: t.can_previous, next: t.can_next })
}
