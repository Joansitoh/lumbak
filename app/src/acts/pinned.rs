//! The passwords free on the screen, the loop's side (`bar/quick/subview/vault/loose.rs` has what goes with them, `bar/main_pill/afloat.rs` how the card looks
//! and goes): when they leave their bar and go back, where they are dragged, what is clicked and typed in them, and where they were left. How
//! it is dragged and found again is the free player's (`float.rs`).
//!
//! Only what the user does in the card counts as use of a vault: with nobody there it locks as always, and the card stays, asking for the
//! password. What is remembered of it is a place on the screen. It doesn't come by itself when lumbak starts.
use crate::bar::vault_view::{self, Act, Holds};
use crate::bar::{Act as Item, Bar, Hit, Spot};
use crate::acts::float::{FADES, GLIDES, Hand, RESTS, Ring, Then, below, led, place, spot_of, within};
use crate::{BACK, Event, Mind, Tuned, WM_KEYBOARD, clear, keys, open_quick, post, really, start_away, status, tune_one, wins};
use lumbak_compose::{Engine, Painter, Result, Shape, Sound, Swing};
use lumbak_core::state::{self, State};
use std::path::Path;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, ReleaseCapture, SetCapture, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, MSG, SetForegroundWindow};

#[derive(Default)]
pub struct Pinned {
    bar: Option<Box<Bar>>,
    /// Where the user left it, as the state file has it.
    kept: state::Float,
    /// It is on its way out of sight, and what comes then.
    way: Option<Then>,
    goes: Ring,
    hand: Option<Hand>,
    /// What the pointer rests on, for its words.
    over: Option<Spot>,
    tip: Ring,
    /// Who had the keyboard before it.
    before: Option<HWND>,
}

/// What the loop has that this needs.
pub struct Room<'a> {
    pub engine: &'a Engine,
    pub painter: &'a Painter,
    pub sound: &'a Sound,
    pub bars: &'a mut [Bar],
    pub mind: &'a mut Mind,
    pub vaults: &'a mut dyn Holds,
    pub opened: &'a mut Option<(HWND, HWND)>,
    pub heard: Option<status::Sound>,
    pub tuned: &'a Tuned,
    pub trial: bool,
}

impl Pinned {
    pub fn new(kept: state::Float) -> Pinned {
        Pinned { kept, ..Pinned::default() }
    }

    /// The bar they are on, for what is done to every bar.
    pub fn bar(&self) -> Option<&Bar> {
        self.bar.as_deref()
    }

    pub fn bar_mut(&mut self) -> Option<&mut Bar> {
        self.bar.as_deref_mut()
    }

    /// Where they were left is written down, if it is another place.
    pub fn keep(&self, pins: &mut State, keep: Option<&Path>) {
        if pins.vault != self.kept {
            pins.vault = self.kept.clone();
            crate::keep_seen(pins, keep);
        }
    }

    fn still(&mut self) {
        (self.way, self.hand, self.over) = (None, None, None);
        self.goes.set(None);
        self.tip.set(None);
    }

    /// The keyboard is the card's, and whoever had it is remembered. (A trial takes nobody's.)
    fn takes_keys(&mut self, trial: bool) {
        let Some(h) = self.bar.as_ref().filter(|_| !trial).map(|bar| bar.screen.input()) else { return };
        unsafe {
            let had = GetForegroundWindow();
            if had == h {
                return;
            }
            self.before = Some(had);
            _ = SetForegroundWindow(h);
            _ = SetFocus(Some(h));
            if GetForegroundWindow() != h {
                keys::insist(h);
            }
        }
    }

    /// And back to them, if it is still ours to give.
    fn gives_keys(&mut self) {
        let (Some(bar), Some(before)) = (&self.bar, self.before.take()) else { return };
        unsafe {
            if GetForegroundWindow() == bar.screen.input() {
                _ = SetForegroundWindow(before);
            }
        }
    }
}

/// The card, just made on its bar, has what there is; and only once no capture has its window is it seen.
fn told(free: &mut Bar, room: &mut Room) -> Result<()> {
    free.vaults(&*room.vaults);
    tune_one(free, room.painter, room.heard, room.tuned, false)?;
    free.opens_view()?;
    free.rise()
}

/// Where the card is said to be on `bar`'s monitor for its top right corner to be that of `at`.
fn card(bar: &Bar, at: Shape) -> Shape {
    let (w, h) = bar.card_size();
    within(bar, Shape { x: at.x + at.w - w, y: at.y, w, h, r: bar.round_player() })
}

/// The user pressed the pin in bar `i`'s panel: they leave it, as the big player does. The card takes the panel's very place, over a pill that is
/// a pill again, and fades out there; then it comes where it is to be.
pub fn off(i: usize, room: &mut Room) -> Result<()> {
    if room.mind.pinned.bar.is_some() || !room.bars[i].vaulting() {
        return Ok(());
    }
    let at = room.bars[i].loose();
    let mut free = Box::new(Bar::free_view(room.engine, room.painter, room.sound, &room.bars[i], at)?);
    free.docks();
    free.take_vault(&mut room.bars[i]);
    room.bars[i].emptied()?;
    start_away(room.bars, i, room.opened, true)?;
    told(&mut free, room)?;
    free.fade_player(false)?;
    vault_view::pinned(true);
    let pinned = &mut room.mind.pinned;
    pinned.still();
    (pinned.bar, pinned.before, pinned.way) = (Some(free), None, Some(Then::Free));
    pinned.goes.set(Some(FADES));
    Ok(())
}

/// The card has faded out where the panel was: it comes where the user left it the last time, if that is on this monitor, or right over the panel's
/// place, off the bar.
fn comes(room: &mut Room) -> Result<()> {
    let Some(free) = &mut room.mind.pinned.bar else { return Ok(()) };
    let (i, here) = (below(room.bars, free).unwrap_or(0), free.small_at());
    let Some(bar) = room.bars.get(i) else { return Ok(()) };
    let at = place(room.bars, &room.mind.pinned.kept, Bar::card_size).filter(|(on, _)| *on == i).map_or_else(|| card(bar, here), |(_, at)| at);
    // (There may be less room for it than for a panel; and seen bigger by a side of the screen its arrow is at another place.)
    free.unmoors(bar.sea(), at)?;
    free.vaults(&*room.vaults);
    tune_one(free, room.painter, room.heard, room.tuned, false)?;
    free.opens_view()?;
    free.comes_at(at)?;
    room.mind.pinned.kept.at = Some(spot_of(free));
    Ok(())
}

/// They go: back to the bar of their monitor, if it is to have them; or away, as a panel that shuts.
fn back(lands: bool, room: &mut Room) -> Result<()> {
    let pinned = &mut room.mind.pinned;
    let Some(free) = &mut pinned.bar else { return Ok(()) };
    if free.peeked().is_some() {
        free.peek(room.engine, room.painter, None, &[])?;
    }
    free.menu_away()?;
    let on = below(room.bars, free).map(|i| &room.bars[i]);
    free.packs(on)?;
    // (The looks of Windows have no such views.)
    let lands = lands && on.is_some_and(|bar| !bar.flat());
    pinned.still();
    if lands {
        pinned.way = Some(Then::Land);
        pinned.goes.set(Some(lumbak_compose::PACKS));
        return Ok(());
    }
    pinned.gives_keys();
    vault_view::pinned(false);
    if let Some(mut free) = pinned.bar.take() {
        free.vault_shuts();
        free.screen.listen(false);
        if let Some(bar) = room.bars.first_mut() {
            bar.bin(free);
        }
    }
    Ok(())
}

/// They are out of sight: they are the bar's panel again, open.
fn landed(room: &mut Room) -> Result<()> {
    let Some(mut free) = room.mind.pinned.bar.take() else { return Ok(()) };
    vault_view::pinned(false);
    let i = crate::acts::hooks::of(room.bars, below(room.bars, &free).unwrap_or(0), lumbak_core::settings::Part::Status);
    let had = room.mind.pinned.before.take();
    clear(room.bars, i, room.opened)?;
    // (Whoever had the keyboard before the card, and not the card, which goes.)
    if let (Some((_, before)), Some(had)) = (room.opened.as_mut(), had)
        && *before == free.screen.input()
    {
        *before = had;
    }
    let bar = &mut room.bars[i];
    bar.take_vault(&mut free);
    bar.vaults(&*room.vaults);
    open_quick(bar, room.painter, room.mind, room.heard, room.tuned)?;
    free.vanish()?;
    room.bars[i].bin(free);
    if !room.trial {
        post(WM_KEYBOARD);
    }
    Ok(())
}

/// It is made again on bar `i`, where it is seen at `at`: on another monitor, or because all that was painted is lost, or is to be written otherwise.
fn again(i: usize, at: Shape, room: &mut Room) -> Result<()> {
    let Some(was) = room.mind.pinned.bar.take() else { return Ok(()) };
    let done = remade(*was, i, at, room);
    if room.mind.pinned.bar.is_none() {
        // (There is no card any more: they open on the bar.)
        vault_view::pinned(false);
    }
    done
}

fn remade(mut was: Bar, i: usize, at: Shape, room: &mut Room) -> Result<()> {
    let (bar, had) = (&room.bars[i], unsafe { GetForegroundWindow() } == was.screen.input());
    let mut free = Box::new(Bar::free_view(room.engine, room.painter, room.sound, bar, card(bar, at))?);
    was.menu_away()?;
    free.take_vault(&mut was);
    told(&mut free, room)?;
    if !free.out() {
        free.fade_player(true)?;
    }
    was.fade_player(false)?;
    was.screen.listen(false);
    room.bars[i].bin(was);
    let pinned = &mut room.mind.pinned;
    pinned.bar = Some(free);
    if had {
        let before = pinned.before;
        pinned.takes_keys(room.trial);
        pinned.before = before;
    }
    Ok(())
}

/// The monitors are others, or the bars are made again; and what was painted may be `lost`. It stays where it is if its monitor does, and
/// else it comes on what there is.
pub fn moved(lost: bool, room: &mut Room) -> Result<()> {
    let pinned = &mut room.mind.pinned;
    let there = pinned.bar.as_ref().and_then(|free| below(room.bars, free));
    let went = pinned.way.is_some();
    pinned.still();
    let Some(free) = &mut pinned.bar else { return Ok(()) };
    if let Some(i) = there.filter(|_| !lost) {
        free.screen.place();
        free.check();
        free.moors(room.bars[i].sea());
        let at = within(&room.bars[i], free.small_at());
        // (It may have been on its way out, to go back.)
        if went && !free.out() {
            free.fade_player(true)?;
        }
        free.float_to(at, Some(Swing::slow(GLIDES)))?;
        return tell(room);
    }
    let Some(first) = room.bars.first() else { return Ok(()) };
    let (i, at) = place(room.bars, &pinned.kept, Bar::card_size).unwrap_or_else(|| (0, first.sea()));
    again(i, at, room)
}

/// The card says how things are now.
pub fn tell(room: &mut Room) -> Result<()> {
    let Some(free) = &mut room.mind.pinned.bar else { return Ok(()) };
    free.vaults(&*room.vaults);
    tune_one(free, room.painter, room.heard, room.tuned, false)
}

/// At the end of each turn of the loop: it is as the options say, and shows where it is if it was asked for.
pub fn settle(room: &mut Room) -> Result<()> {
    let called = vault_view::called();
    let (Some(free), Some(on)) = (&mut room.mind.pinned.bar, room.bars.first()) else { return Ok(()) };
    if free.chosen().font != on.chosen().font {
        if let Some(i) = below(room.bars, free) {
            let at = free.small_at();
            return again(i, at, room);
        }
    } else if free.follows(on)? {
        tell(room)?;
    }
    let pinned = &mut room.mind.pinned;
    if let Some(free) = pinned.bar.as_ref().filter(|free| called && !free.out()) {
        free.nudge(!crate::bar::moves())?;
        pinned.takes_keys(room.trial);
    }
    Ok(())
}

/// The pointer is on that of it now: what was said of something else goes, and what this is is said in a moment.
fn rests(on: Option<Spot>, room: &mut Room) -> Result<()> {
    let pinned = &mut room.mind.pinned;
    if on == pinned.over {
        return Ok(());
    }
    pinned.over = on;
    let Some(free) = &mut pinned.bar else { return Ok(()) };
    if free.peeked().is_some() {
        free.peek(room.engine, room.painter, None, &[])?;
    }
    pinned.tip.set(on.map(|_| RESTS));
    Ok(())
}

/// What was pressed in it, or chosen in the menu of an entry. Whatever it opens, it stays.
fn does(act: Act, room: &mut Room) -> Result<()> {
    if let Act::Free(_) | Act::Shut = act {
        return back(act != Act::Shut, room);
    }
    let Some(free) = &mut room.mind.pinned.bar else { return Ok(()) };
    match free.vault_does(act, room.vaults) {
        vault_view::Asked::Nothing => {}
        vault_view::Asked::Page(page) | vault_view::Asked::Web(page) => really(act, move || wins::launch(&page)),
    }
    tell(room)
}

/// What happened to the card, if it was to it. False: it was to something else.
pub fn hear(e: &Event, room: &mut Room) -> Result<bool> {
    let (Event::Move(h, ..) | Event::Out(h) | Event::Press(h, ..) | Event::Click(h, ..) | Event::Middle(h, ..) | Event::Wheel(h, ..) | Event::Sideways(h, ..) | Event::Key(h, _) | Event::Char(h, _) | Event::Away(h) | Event::Lost(h) | Event::Menu(h, ..) | Event::Asked(h)) = *e else { return Ok(false) };
    let (trial, fading) = (room.trial, room.mind.pinned.goes.runs());
    let Some(free) = room.mind.pinned.bar.as_mut().filter(|bar| bar.screen.input() == h) else { return Ok(false) };
    match *e {
        _ if fading => {} // (on its way it is nobody's)
        Event::Move(_, x, y) => {
            // (In a trial the clicks are posted: Windows knows of no button down.)
            if unsafe { GetKeyState(0x01) } >= 0 && !trial {
                free.drop_slider()?;
                room.mind.pinned.hand = None;
            } else if free.drag(x, y)?.is_some() {
                room.vaults.used();
                return tell(room).map(|()| true);
            } else if room.mind.pinned.hand.is_some() {
                rests(None, room)?;
                return dragged(x, y, room).map(|()| true);
            }
            let Some(free) = &mut room.mind.pinned.bar else { return Ok(true) };
            free.point(Some((x, y)))?;
            let on = match free.hit(x, y) {
                Some(Hit::Quick(spot, _)) if free.said_of(spot).is_some() => Some(spot),
                _ => None,
            };
            rests(on, room)?;
        }
        Event::Out(_) if trial => {}
        Event::Out(_) => {
            free.point(None)?;
            rests(None, room)?;
        }
        Event::Press(h, x, y) => {
            if free.on_menu(x, y) {
                return free.press(Some((x, y))).map(|()| true);
            }
            free.menu_away()?;
            // (Before the pointer is taken: another window coming to the front would have it back.)
            room.mind.pinned.takes_keys(trial);
            if !trial {
                unsafe { SetCapture(h) };
            }
            let Some(free) = &mut room.mind.pinned.bar else { return Ok(true) };
            if free.grab(x, y)?.is_some() {
                room.vaults.used();
                tell(room)?;
            } else if let Some(Hit::System) = free.hit(x, y) {
                let (r, at) = (free.screen.rect, free.at());
                room.mind.pinned.hand = Some(Hand::new((r.left as f32 + x, r.top as f32 + y), at));
            }
            rests(None, room)?;
        }
        Event::Lost(_) => dropped(room)?,
        Event::Click(_, x, y) => {
            unsafe { _ = ReleaseCapture() };
            if free.on_menu(x, y) {
                free.press(None)?;
                let Some(Item::Vault(act)) = free.act_at(x, y) else { return Ok(true) };
                free.menu_away()?;
                return does(act, room).map(|()| true);
            }
            if free.drop_slider()? {
                return tell(room).map(|()| true);
            }
            let hit = free.hit(x, y);
            if room.mind.pinned.hand.as_ref().is_some_and(|hand| hand.moved) {
                return dropped(room).map(|()| true);
            }
            room.mind.pinned.hand = None;
            match hit {
                Some(Hit::Quick(Spot::Vault(act), _)) => does(act, room)?,
                Some(Hit::Quick(Spot::Back, _)) => goes_back(room).map(drop)?,
                _ => {}
            }
        }
        // (This one says where on the desktop.)
        Event::Wheel(_, x, y, notches) => {
            let at = (x - free.screen.rect.left as f32, y - free.screen.rect.top as f32);
            if !free.menu_shown() {
                free.quick_rolls(room.painter, at, notches)?;
            }
        }
        Event::Menu(_, x, y) => {
            if !free.on_menu(x, y) {
                let beneath = free.beneath(x, y);
                if free.vault_menu(room.engine, room.painter, beneath, Some((x, y)))? { rests(None, room)? } else { free.menu_away()? }
                room.mind.pinned.takes_keys(trial);
            }
        }
        Event::Asked(_) => {
            if !free.menu_shown() {
                free.vault_menu(room.engine, room.painter, None, None)?;
            }
        }
        Event::Key(_, key) if free.menu_shown() => {
            let act = if key == 0x1B /* Esc */ { free.menu_away().map(|()| None)? } else { free.menu_key(key)? };
            if let Some(Item::Vault(act)) = act {
                free.menu_away()?;
                does(act, room)?;
            }
        }
        // (Esc goes back a page, and then gives the keyboard to whoever had it. It doesn't put away what the user has pinned.)
        Event::Key(_, key @ (0x1B | BACK)) => {
            if !goes_back(room)? && key != BACK {
                room.mind.pinned.gives_keys();
            }
        }
        Event::Key(_, key) => {
            room.vaults.used();
            let held = |key| unsafe { GetKeyState(key) } < 0;
            match free.vault_key(key, held(0x11 /* Ctrl */), held(0x10 /* Shift */)) {
                Some(act) => does(act, room)?,
                None => tell(room)?,
            }
        }
        Event::Char(_, unit) => {
            room.vaults.used();
            // (Ctrl+V. What the user has copied isn't read in a trial.)
            if unit == 0x16 {
                free.vault_paste(trial);
            } else if let Some(act) = free.vault_typed(unit) {
                return does(act, room).map(|()| true);
            }
            tell(room)?;
        }
        Event::Away(_) => free.menu_away()?,
        _ => {}
    }
    Ok(true)
}

/// To the page before. False: there is none.
fn goes_back(room: &mut Room) -> Result<bool> {
    let Some(free) = &mut room.mind.pinned.bar else { return Ok(false) };
    if !free.vault_back() {
        return Ok(false);
    }
    room.vaults.used();
    tell(room).map(|()| true)
}

/// The pointer has it, and is there, in its screen's window.
fn dragged(x: f32, y: f32, room: &mut Room) -> Result<()> {
    let pinned = &mut room.mind.pinned;
    let (Some(free), Some(hand)) = (&mut pinned.bar, &mut pinned.hand) else { return Ok(()) };
    // (As wide as it is seen, at the other's scale.)
    let (part, high) = (free.at().w / free.card_size().0, free.at().h / free.screen.scale);
    let Some((i, crosses, at)) = led((x, y), free, hand, room.bars, |bar| (bar.card_size().0 * part, high * bar.screen.scale)) else { return Ok(()) };
    if !crosses {
        return free.float_to(within(&room.bars[i], at), None);
    }
    again(i, within(&room.bars[i], at), room)?;
    if let Some(free) = room.mind.pinned.bar.as_ref().filter(|_| !room.trial) {
        unsafe { SetCapture(free.screen.input()) };
    }
    Ok(())
}

/// The button is up: where it is now is where it is left.
fn dropped(room: &mut Room) -> Result<()> {
    let pinned = &mut room.mind.pinned;
    if let (Some(free), true) = (&pinned.bar, pinned.hand.take().is_some_and(|hand| hand.moved)) {
        pinned.kept.at = Some(spot_of(free));
        // (Seen bigger by a side of the screen, its arrow is told where it is now.)
        return tell(room);
    }
    Ok(())
}

/// A timer of its own, seen to. False: it isn't one.
pub fn turn(m: &MSG, room: &mut Room) -> Result<bool> {
    let pinned = &mut room.mind.pinned;
    if pinned.goes.rang(m) {
        if pinned.way.take() == Some(Then::Free) { comes(room)? } else { landed(room)? }
    } else if pinned.tip.rang(m) {
        if let (Some(spot), Some(free)) = (pinned.over, &mut pinned.bar)
            && let Some(words) = free.said_of(spot).filter(|_| !free.menu_shown())
        {
            free.peek(room.engine, room.painter, Some((Hit::Quick(spot, 0.0), words)), &[])?;
        }
    } else {
        return Ok(false);
    }
    Ok(true)
}
