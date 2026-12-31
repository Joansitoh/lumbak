//! The big player free on the screen, the loop's side (`bar/main_pill/afloat.rs` has how it looks and how it goes): when it leaves its
//! bar and goes back, where it is dragged, what is clicked in it, and what is remembered of it.
//!
//! It is told as the bars are, by `Mind::speak`, and no more often. With nothing playing it has the last song for a while
//! and then goes back; the user having left it free, it comes again where it was once something plays, also after lumbak
//! starts again. Only the user puts it back for good.
use crate::bar::{Bar, Hit, Icons, Spot, moves};
use crate::{Apps, Event, Mind, WM_FAKE_FLOAT, WM_FLOAT, WM_KEYBOARD, WM_MEDIA, bar, clear, hooks, mixer, player, post, seek, song_does, start_away};
use lumbak_compose::{Engine, Painter, Result, Shape, Sound, Swing};
use lumbak_core::pill::Track;
use lumbak_core::played::Played;
use lumbak_core::resume::{self, Place};
use lumbak_core::settings::Part;
use lumbak_core::state::{self, State};
use lumbak_core::wins::{Area, Monitor};
use lumbak_platform::icons::Icon;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, MSG, SetTimer, WM_TIMER};

/// With nothing playing it has the last song this long, in ms.
const LASTS: u32 = 30_000;
/// How long the pointer rests on a button before it says what it is.
pub const RESTS: u32 = 450;
/// A press that moves this much is no click, px at 100 %.
const GRIP: f32 = 4.0;
/// It is put back in sight this slowly (`Swing::slow`), when the bar or the monitor under it is another.
pub const GLIDES: f32 = 0.055;
/// A fade, in ms.
pub const FADES: u32 = 150;

/// A timer of the thread, 0 when it doesn't run.
#[derive(Default)]
pub struct Ring(usize);

impl Ring {
    pub fn runs(&self) -> bool {
        self.0 != 0
    }

    pub fn set(&mut self, ms: Option<u32>) {
        unsafe {
            if self.0 != 0 {
                _ = KillTimer(None, self.0);
            }
            self.0 = ms.map_or(0, |ms| SetTimer(None, 0, ms, None));
        }
    }

    /// It is this one that rang: it is over.
    pub fn rang(&mut self, m: &MSG) -> bool {
        let rang = self.0 != 0 && m.hwnd.is_invalid() && m.message == WM_TIMER && m.wParam.0 == self.0;
        if rang {
            self.set(None);
        }
        rang
    }
}

/// What comes once it is out of sight.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Then {
    /// Off its bar: where the user left it the last time.
    Free,
    /// Back on it: as its panel, open.
    Land,
}

/// The button is down on it.
pub struct Hand {
    /// Where on the desktop, and where the player was then, in its screen.
    from: (f32, f32),
    at: Shape,
    pub moved: bool,
}

impl Hand {
    pub fn new(from: (f32, f32), at: Shape) -> Hand {
        Hand { from, at, moved: false }
    }
}

/// The last song, for when nothing plays.
struct Last {
    track: Track,
    cover: Option<Arc<Icon>>,
    played: Option<Played>,
    now: player::Now,
}

#[derive(Default)]
pub struct Float {
    bar: Option<Box<Bar>>,
    /// Whether the user left it free, and where: as the state file has it.
    kept: state::Float,
    way: Option<Then>,
    goes: Ring,
    hand: Option<Hand>,
    /// What the pointer rests on, for its words.
    over: Option<Spot>,
    tip: Ring,
    last: Option<Last>,
    ends: Ring,
    /// Word was left for it to come.
    called: bool,
}

/// What the loop has that this needs.
pub struct Room<'a> {
    pub engine: &'a Engine,
    pub painter: &'a Painter,
    pub sound: &'a Sound,
    pub bars: &'a mut [Bar],
    pub icons: &'a mut Icons,
    pub apps: &'a mut Apps,
    pub opened: &'a mut Option<(HWND, HWND)>,
    pub fake: bool,
    pub trial: bool,
}

impl Float {
    pub fn new(kept: state::Float) -> Float {
        Float { kept, ..Float::default() }
    }

    /// The bar the free player is on, for what is done to every bar.
    pub fn bar(&self) -> Option<&Bar> {
        self.bar.as_deref()
    }

    pub fn bar_mut(&mut self) -> Option<&mut Bar> {
        self.bar.as_deref_mut()
    }

    fn is(&self, h: HWND) -> bool {
        self.bar.as_ref().is_some_and(|bar| bar.screen.input() == h)
    }

    /// What is remembered of it is written down, if it is another.
    pub fn keep(&self, pins: &mut State, keep: Option<&Path>) {
        if pins.float != self.kept {
            pins.float = self.kept.clone();
            crate::keep_seen(pins, keep);
        }
    }

    /// Where it is now is where it is left.
    fn left_here(&mut self) {
        let Some(bar) = &self.bar else { return };
        self.kept.at = Some(spot_of(bar));
    }

    /// Nothing of it is on its way any more.
    fn still(&mut self) {
        (self.way, self.hand, self.over) = (None, None, None);
        self.goes.set(None);
        self.tip.set(None);
    }

    /// It goes away, and what it had with it.
    fn gone(&mut self, bars: &mut [Bar]) -> Result<()> {
        self.still();
        self.ends.set(None);
        if let Some(mut free) = self.bar.take() {
            player::SHOWS.store(false, std::sync::atomic::Ordering::Relaxed);
            free.packs(home(bars, &free).map(|i| &bars[i]))?;
            if let Some(bar) = bars.first_mut() {
                bar.bin(free);
            }
        }
        Ok(())
    }
}

/// Where what is free on that bar is, to be found again.
pub fn spot_of(bar: &Bar) -> Place {
    let (at, on) = (bar.small_at(), bar.screen.rect);
    let area = Area { left: on.left + at.x as i32, top: on.top + at.y as i32, right: on.left + (at.x + at.w) as i32, bottom: on.top + (at.y + at.h) as i32 };
    Place { area, monitor: all(bar), dpi: dpi(bar), ..Place::default() }
}

fn all(bar: &Bar) -> Area {
    let r = bar.screen.rect;
    Area { left: r.left, top: r.top, right: r.right, bottom: r.bottom }
}

fn dpi(bar: &Bar) -> u32 {
    (bar.screen.scale * 96.0).round() as u32
}

/// The bar of the monitor the free player is on.
pub fn below(bars: &[Bar], free: &Bar) -> Option<usize> {
    bars.iter().position(|bar| bar.screen.rect == free.screen.rect && bar.screen.scale == free.screen.scale)
}

/// And the one its pill is on, which may be hooked to another edge.
fn home(bars: &[Bar], free: &Bar) -> Option<usize> {
    below(bars, free).map(|i| hooks::of(bars, i, Part::Pill))
}

/// `at`, all of it in what `bar`'s monitor has for it.
pub fn within(bar: &Bar, at: Shape) -> Shape {
    let sea = bar.sea();
    let on = |v: f32, long: f32, from: f32, room: f32| v.round().clamp(from, (from + room - long).max(from));
    Shape { x: on(at.x, at.w, sea.x, sea.w), y: on(at.y, at.h, sea.y, sea.h), ..at }
}

/// Where the user left it, on the monitors there are: on which, and there, as big as it is on that one.
pub fn place(bars: &[Bar], kept: &state::Float, size: impl Fn(&Bar) -> (f32, f32)) -> Option<(usize, Shape)> {
    let monitors: Vec<Monitor> = bars
        .iter()
        .map(|bar| {
            let (sea, on) = (bar.sea(), all(bar));
            Monitor { all: on, work: Area { left: on.left + sea.x as i32, top: on.top + sea.y as i32, right: on.left + (sea.x + sea.w) as i32, bottom: on.top + (sea.y + sea.h) as i32 }, dpi: dpi(bar) }
        })
        .collect();
    let to = resume::put(kept.at.as_ref()?, &monitors)?;
    let middle = ((to.left + to.right) / 2, (to.top + to.bottom) / 2);
    let on = bars.iter().position(|bar| {
        let on = all(bar);
        (on.left..on.right).contains(&middle.0) && (on.top..on.bottom).contains(&middle.1)
    })?;
    let bar = &bars[on];
    let (w, h) = size(bar);
    Some((on, within(bar, Shape { x: (to.left - bar.screen.rect.left) as f32, y: (to.top - bar.screen.rect.top) as f32, w, h, r: bar.round_player() })))
}

/// The user pressed the pin of the big player in bar `i`: it leaves it, and its pill is a pill again.
pub fn off(i: usize, mind: &mut Mind, room: &mut Room) -> Result<()> {
    if mind.float.bar.is_some() || !room.bars[i].playing() || room.bars[i].floats() {
        return Ok(());
    }
    let bar = &mut room.bars[i];
    let (w, h) = bar.player_size();
    let mut free = Box::new(Bar::free(room.engine, room.painter, room.sound, bar, Shape { w, h, ..bar.big_at() })?);
    free.rise()?;
    free.take_player(bar)?;
    room.bars[i].emptied()?;
    start_away(room.bars, i, room.opened, true)?;
    mind.float.kept.on = true;
    free.fade_player(false)?;
    mind.float.goes.set(Some(FADES));
    (mind.float.way, mind.float.bar) = (Some(Then::Free), Some(free));
    mind.speak(room.painter, room.bars, room.icons)
}

/// It goes: back to the bar of its monitor, as that one's panel, if it `stays` open; and else for good.
fn back(stays: bool, mind: &mut Mind, room: &mut Room) -> Result<()> {
    let float = &mut mind.float;
    let Some(free) = float.bar.as_mut().filter(|_| float.way.is_none()) else { return Ok(()) };
    (float.hand, float.over) = (None, None);
    float.tip.set(None);
    let Some(i) = home(room.bars, free).filter(|_| stays) else { return float.gone(room.bars) };
    if free.peeked().is_some() {
        free.peek(room.engine, room.painter, None, &[])?;
    }
    free.packs(Some(&room.bars[i]))?;
    float.goes.set(Some(lumbak_compose::PACKS));
    float.way = Some(Then::Land);
    Ok(())
}

/// It is out of sight.
fn arrived(mind: &mut Mind, room: &mut Room) -> Result<()> {
    let float = &mut mind.float;
    let (Some(way), Some(free)) = (float.way.take(), float.bar.as_mut()) else { return Ok(()) };
    let Some(i) = home(room.bars, free) else { return float.gone(room.bars) };
    match way {
        Then::Free => {
            // The bars' panels open over it.
            room.bars.iter().for_each(|bar| bar.screen.place());
            let there = place(room.bars, &float.kept, Bar::player_size).filter(|(on, _)| room.bars[*on].beside_bar(&room.bars[i])).map(|(_, at)| at);
            let bar = &mut room.bars[i];
            free.comes_at(there.unwrap_or_else(|| bar.rests_at(bar.player_size())))?;
            float.left_here();
            mind.speak(room.painter, room.bars, room.icons) // (what is playing may have ended meanwhile)
        }
        Then::Land => {
            let Some(mut free) = float.bar.take() else { return Ok(()) };
            float.still();
            float.ends.set(None);
            clear(room.bars, i, room.opened)?;
            room.bars[i].takes_in(&mut free)?;
            // (Its windows would go at once, and what takes its place comes with the next frame.)
            free.vanish()?;
            room.bars[i].bin(free);
            if !room.trial {
                post(WM_KEYBOARD);
            }
            mind.speak(room.painter, room.bars, room.icons)
        }
    }
}

/// It comes by itself where the user left it, for something plays; or anew, on the monitors there are now.
fn come(mind: &mut Mind, room: &mut Room) -> Result<()> {
    if mind.float.bar.is_some() || room.bars.first().is_none_or(Bar::flat) || room.bars.iter().any(Bar::playing) {
        return Ok(());
    }
    let (i, at) = place(room.bars, &mind.float.kept, Bar::player_size).unwrap_or_else(|| {
        let i = hooks::of(room.bars, 0, Part::Pill);
        let bar = &mut room.bars[i];
        (0, bar.rests_at(bar.player_size()))
    });
    let mut free = Box::new(Bar::free(room.engine, room.painter, room.sound, &room.bars[i], Shape { r: room.bars[i].round_player(), ..at })?);
    let now = mind.more(false);
    mind.home(|home| free.play_big(room.painter, home, now, room.icons))?;
    free.rise()?;
    if !free.out() {
        free.fade_player(true)?;
    }
    mind.float.bar = Some(free);
    if !room.fake {
        post(WM_MEDIA); // (for its picture, bigger)
    }
    mind.speak(room.painter, room.bars, room.icons)
}

/// The monitors are others, or the bars are made again; and what was painted may be `lost`. It stays as it is if its monitor
/// does, and else it comes on what there is.
pub fn moved(lost: bool, mind: &mut Mind, room: &mut Room) -> Result<()> {
    let float = &mut mind.float;
    let Some(free) = &float.bar else { return Ok(()) };
    let (there, went) = (below(room.bars, free), float.way == Some(Then::Land));
    let sings = free.sings();
    float.still();
    let stays = there.filter(|i| !lost && !went && !room.bars[*i].flat());
    if let (Some(i), Some(free)) = (stays, &mut float.bar) {
        free.screen.place();
        free.check();
        // (The bar may have gone to another edge.)
        let at = within(&room.bars[i], free.at());
        return free.float_to(at, Some(Swing::slow(GLIDES)));
    }
    float.gone(room.bars)?;
    if went {
        return Ok(());
    }
    come(mind, room)?;
    if let Some(free) = mind.float.bar.as_mut().filter(|_| sings) {
        free.sing(true);
        mind.speak(room.painter, room.bars, room.icons)?;
    }
    Ok(())
}

/// It is on another monitor now, bar `i`'s, where the pointer has taken it: with all it has as it is, if that one is of the
/// same scale; and else painted anew.
fn cross(i: usize, at: Shape, mind: &mut Mind, room: &mut Room) -> Result<()> {
    let Some(mut was) = mind.float.bar.take() else { return Ok(()) };
    let mut free = Box::new(Bar::free(room.engine, room.painter, room.sound, &room.bars[i], at)?);
    if was.screen.scale == free.screen.scale && (was.at().w, was.at().h) == (at.w, at.h) {
        free.take_player(&mut was)?;
    } else {
        let now = mind.more(was.sings());
        mind.home(|home| free.play_big(room.painter, home, now, room.icons))?;
        free.sing(was.sings());
    }
    free.rise()?;
    free.fade_player(true)?;
    was.fade_player(false)?;
    room.bars[i].bin(was);
    if !room.trial {
        unsafe { SetCapture(free.screen.input()) };
    }
    mind.float.bar = Some(free);
    mind.speak(room.painter, room.bars, room.icons)
}

/// The pointer has what is free, and is there in its screen's window: the bar of the monitor that takes it to, whether that is another, and
/// where on it. `size`: how big it is on each. None: it hasn't moved enough to be dragged.
pub fn led((x, y): (f32, f32), free: &Bar, hand: &mut Hand, bars: &[Bar], size: impl Fn(&Bar) -> (f32, f32)) -> Option<(usize, bool, Shape)> {
    let on = free.screen.rect;
    let at = (on.left as f32 + x, on.top as f32 + y);
    let gone = (at.0 - hand.from.0, at.1 - hand.from.1);
    if !hand.moved && gone.0.hypot(gone.1) < GRIP * free.screen.scale {
        return None;
    }
    hand.moved = true;
    let there = |bar: &Bar| {
        let r = bar.screen.rect;
        (r.left as f32..r.right as f32).contains(&at.0) && (r.top as f32..r.bottom as f32).contains(&at.1)
    };
    let to = Shape { x: hand.at.x + gone.0, y: hand.at.y + gone.1, ..hand.at };
    // (Between two monitors, where there is none, or where a full-screen app has it, it stays on the one it is on.)
    match bars.iter().position(there).filter(|i| bars[*i].screen.rect != on && !bars[*i].taken()) {
        Some(i) => {
            // By the same point of it.
            let (r, (w, h)) = (bars[i].screen.rect, size(&bars[i]));
            let part = ((at.0 - on.left as f32 - to.x) / to.w, (at.1 - on.top as f32 - to.y) / to.h);
            let hung = Shape { x: at.0 - r.left as f32 - part.0 * w, y: at.1 - r.top as f32 - part.1 * h, w, h, r: bars[i].round_player() };
            *hand = Hand { from: at, at: hung, moved: true };
            Some((i, true, hung))
        }
        None => below(bars, free).map(|i| (i, false, to)),
    }
}

/// The pointer has it, and is there, in its screen's window.
fn dragged(x: f32, y: f32, mind: &mut Mind, room: &mut Room) -> Result<()> {
    let float = &mut mind.float;
    let (Some(free), Some(hand)) = (&mut float.bar, &mut float.hand) else { return Ok(()) };
    match led((x, y), free, hand, room.bars, Bar::player_size) {
        Some((i, true, at)) => cross(i, within(&room.bars[i], at), mind, room),
        Some((i, false, at)) => free.float_to(within(&room.bars[i], at), None),
        None => Ok(()),
    }
}

/// The pointer is on that of it now: what was said of something else goes, and what this is is said in a moment.
fn rests(on: Option<Spot>, float: &mut Float, room: &Room) -> Result<()> {
    if on == float.over {
        return Ok(());
    }
    float.over = on;
    let Some(free) = &mut float.bar else { return Ok(()) };
    if free.peeked().is_some() {
        free.peek(room.engine, room.painter, None, &[])?;
    }
    float.tip.set(on.map(|_| RESTS));
    Ok(())
}

/// What happened to the free player, if it was to it. Where the sound goes is asked for: a list of its monitor's bar, which
/// is said. (None: it was something else.)
pub fn hear(e: &Event, mind: &mut Mind, room: &mut Room) -> Result<Option<Option<usize>>> {
    let (Event::Move(h, ..) | Event::Out(h) | Event::Press(h, ..) | Event::Click(h, ..) | Event::Wheel(h, ..) | Event::Lost(h)) = *e else { return Ok(None) };
    if !mind.float.is(h) {
        return Ok(None);
    }
    let still = mind.float.way.is_some();
    let Some(free) = &mut mind.float.bar else { return Ok(None) };
    let on = |free: &Bar, x, y| if let Some(Hit::Home(spot)) = free.hit(x, y) { Some(spot) } else { None };
    match *e {
        _ if still => {} // (on its way it is nobody's)
        Event::Move(_, x, y) => {
            // (In a trial the clicks are posted: Windows knows of no button down.)
            if unsafe { GetKeyState(0x01) } >= 0 && !room.trial {
                free.drop_slider()?;
                mind.float.hand = None;
            } else if let Some((spot, part)) = free.drag(x, y)? {
                loud(spot, part);
                return Ok(Some(None));
            } else if mind.float.hand.is_some() {
                rests(None, &mut mind.float, room)?;
                dragged(x, y, mind, room)?;
                return Ok(Some(None));
            }
            let Some(free) = &mut mind.float.bar else { return Ok(Some(None)) };
            free.point(Some((x, y)))?;
            let on = on(free, x, y).filter(|spot| *spot == Spot::Own || free.said_of(*spot).is_some());
            rests(on, &mut mind.float, room)?;
        }
        Event::Out(_) if room.trial => {}
        Event::Out(_) => {
            free.point(None)?;
            rests(None, &mut mind.float, room)?;
        }
        Event::Press(h, x, y) => {
            if !room.trial {
                unsafe { SetCapture(h) };
            }
            if let Some((spot, part)) = free.grab(x, y)? {
                loud(spot, part);
            } else if matches!(on(free, x, y), None | Some(Spot::Bring | Spot::Verses)) {
                let r = free.screen.rect;
                mind.float.hand = Some(Hand { from: (r.left as f32 + x, r.top as f32 + y), at: free.at(), moved: false });
            }
            rests(None, &mut mind.float, room)?;
        }
        Event::Lost(_) => {
            if mind.float.hand.take().is_some_and(|hand| hand.moved) {
                mind.float.left_here();
            }
        }
        Event::Click(_, x, y) => {
            let moved = mind.float.hand.take().is_some_and(|hand| hand.moved);
            unsafe { _ = ReleaseCapture() };
            if moved {
                mind.float.left_here();
                return Ok(Some(None));
            }
            if let Some(there) = free.sought() {
                free.drop_slider()?;
                seek(there, mind, room.fake, room.trial);
                mind.speak(room.painter, room.bars, room.icons)?;
                return Ok(Some(None));
            }
            if free.drop_slider()? {
                return Ok(Some(None));
            }
            match on(free, x, y) {
                None => {}
                Some(at @ (Spot::Pin | Spot::Shut)) => {
                    mind.float.kept.on = false; // (the user's own doing)
                    back(at == Spot::Pin, mind, room)?;
                }
                Some(Spot::Outputs) => return Ok(Some(below(room.bars, free))),
                Some(spot) => {
                    // (It is out of the mind while it is done to it.)
                    let Some(mut free) = mind.float.bar.take() else { return Ok(Some(None)) };
                    song_does(spot, &mut free, y, mind, room.apps, (room.fake, room.trial));
                    mind.float.bar = Some(free);
                    mind.speak(room.painter, room.bars, room.icons)?;
                }
            }
        }
        // (This one says where on the desktop.)
        Event::Wheel(_, x, y, notches) => {
            let (x, y) = (x - free.screen.rect.left as f32, y - free.screen.rect.top as f32);
            match on(free, x, y) {
                Some(Spot::Verses) => free.roll_lyrics(room.painter, notches)?,
                Some(Spot::App(id)) => {
                    if let Some(now) = mixer::level(id) {
                        mixer::loud(id, now + notches * 0.02);
                        mind.speak(room.painter, room.bars, room.icons)?;
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
    Ok(Some(None))
}

/// The slider in the hand: its app is so loud. (The song's line only says where it would be until it is let go.)
fn loud(spot: Spot, part: f32) {
    if let Spot::App(id) = spot {
        mixer::loud(id, part);
    }
}

/// The big player was asked for, and it is free: it shows where. False: it isn't.
pub fn here(float: &Float) -> Result<bool> {
    let Some(free) = &float.bar else { return Ok(false) };
    if float.way.is_none() && !free.out() {
        free.nudge(!moves())?;
    }
    Ok(true)
}

/// A message of its own, seen to. False: it isn't one.
pub fn turn(m: &MSG, mind: &mut Mind, room: &mut Room) -> Result<bool> {
    if m.hwnd.is_invalid() && m.message == WM_FLOAT {
        mind.float.called = false;
        if mind.float.kept.on && mind.state.media.is_some() {
            come(mind, room)?;
        }
    } else if m.hwnd.is_invalid() && m.message == WM_FAKE_FLOAT {
        let on = mind.float.bar.as_deref().or(room.bars.first());
        crate::EVENTS.with_borrow_mut(|events| events.extend(on.and_then(|bar| crate::trial::float::does(m.wParam.0, bar))));
    } else if mind.float.goes.rang(m) {
        arrived(mind, room)?;
    } else if mind.float.ends.rang(m) {
        back(false, mind, room)?;
    } else if mind.float.tip.rang(m) {
        if let (Some(spot), Some(free)) = (mind.float.over, &mut mind.float.bar) {
            let own = || mind.own.as_ref().map(|own| own.1.tip.clone()).unwrap_or_default();
            let words = free.said_of(spot).map_or_else(own, str::to_string);
            if !words.is_empty() {
                free.peek(room.engine, room.painter, Some((Hit::Home(spot), &words)), &[])?;
            }
        }
    } else {
        return Ok(false);
    }
    Ok(true)
}

/// The free player is told what is playing, as the bars are; or, with nothing, the last song, paused, for a while. And if it
/// is to be free and isn't there, word is left for it to come.
pub fn tell(mind: &mut Mind, painter: &Painter, chosen: Option<&lumbak_core::settings::Settings>, icons: &mut Icons) -> Result<()> {
    let playing = mind.state.media.clone();
    let Some(mut free) = mind.float.bar.take() else {
        if mind.float.kept.on && !mind.float.called && playing.is_some_and(|track| track.playing) {
            mind.float.called = true;
            post(WM_FLOAT);
        }
        return Ok(());
    };
    if let Some(chosen) = chosen {
        free.as_chosen(chosen)?;
    }
    if let Some(track) = playing {
        mind.float.ends.set(None);
        let now = mind.more(free.sings());
        mind.float.last = Some(Last { track, cover: mind.cover.clone(), played: mind.played, now: now.clone() });
        free.hear(now);
    } else if let Some(last) = &mut mind.float.last {
        last.track.playing = false;
        last.played = last.played.and_then(|p| Played::new(p.at(Instant::now()), Instant::now(), p.length, 0.0, false));
        last.now.sound = None;
        free.hear(last.now.clone());
        if mind.float.ends.0 == 0 && mind.float.way.is_none() {
            mind.float.ends.set(Some(LASTS));
        }
    }
    let last = mind.float.last.take();
    let told = mind.home(|home| match &last {
        Some(last) if home.track.is_none() => free.head(painter, &bar::Home { track: Some(&last.track), cover: last.cover.as_ref(), played: last.played, own: None, ..home.clone() }, icons),
        _ => free.head(painter, home, icons),
    });
    (mind.float.last, mind.float.bar) = (last, Some(free));
    told
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bar::seen::Seen;
    use lumbak_core::edge::Edge;
    use lumbak_core::settings::Settings;

    /// Wherever it was left, and whatever has become of the monitors since, it is all in sight and off the bar.
    #[test]
    fn it_is_never_lost() -> Result<()> {
        for position in Edge::ALL {
            let t = Seen::on(Settings { position, ..Settings::default() }, 1.0, (900, 760))?;
            let bars = std::slice::from_ref(&t.bar);
            let (sea, here) = (t.bar.sea(), all(&t.bar));
            let far = Area { left: 1920, top: -400, right: 4480, bottom: 1040 };
            let spots = [(100, 60), (-900, -900), (880, 740), (4000, 900), (60_000, -60_000)];
            for ((x, y), (monitor, dpi)) in spots.into_iter().flat_map(|at| [(here, 96), (far, 144), (Area::default(), 0)].map(|on| (at, on))) {
                let area = Area { left: x, top: y, right: x + 360, bottom: y + 580 };
                let kept = state::Float { on: true, at: Some(Place { area, monitor, dpi, ..Place::default() }) };
                // (None: it comes over its pill, as the first time.)
                let Some((n, at)) = place(bars, &kept, Bar::player_size) else { continue };
                assert!(n == 0 && at.x >= sea.x && at.y >= sea.y && at.x + at.w <= sea.x + sea.w && at.y + at.h <= sea.y + sea.h, "{at:?} in {sea:?}, {position:?}");
                assert_eq!((at.w, at.h), t.bar.player_size());
            }
            let kept = |x, y| state::Float { on: true, at: Some(Place { area: Area { left: x, top: y, right: x + 360, bottom: y + 580 }, monitor: here, dpi: 96, ..Place::default() }) };
            assert_eq!(place(bars, &kept(200, 90), Bar::player_size).map(|(_, at)| (at.x, at.y)), Some((200.0, 90.0)), "where it was, if there is all as it was");
            assert_eq!(place(bars, &state::Float { on: true, at: None }, Bar::player_size), None);
        }
        Ok(())
    }
}
