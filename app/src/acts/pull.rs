//! A window's live picture pulled out of the previews and let go somewhere on the screen: the window goes there. All
//! that has to do with it hears of the pointer in one place ([`Pull::point`]), before the rest of the loop does.
use crate::*;
use lumbak_compose::Shape;
use windows::Win32::UI::Input::KeyboardAndMouse::{MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey, VK_ESCAPE};

/// A press that moves less than this is a click: logical px.
const SLOP: f32 = 5.0;
/// Ours among the thread's keys (`RegisterHotKey`). The other is `cards::SPACE`.
const ESC: i32 = 1;

/// Esc is asked of Windows while something is in the hand, for our windows have no keyboard then: it comes as a `WM_HOTKEY`. It is
/// everybody's again when this is dropped, whatever became of what was in the hand.
pub struct Esc(());

impl Esc {
    /// None, if another program has asked for it before.
    pub fn take() -> Option<Self> {
        unsafe { RegisterHotKey(None, ESC, MOD_NOREPEAT, VK_ESCAPE.0 as u32) }.is_ok().then_some(Esc(()))
    }
}

impl Drop for Esc {
    fn drop(&mut self) {
        _ = unsafe { UnregisterHotKey(None, ESC) };
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    /// The button is down on it, and it may still be a click.
    Pressed,
    /// It is in the air.
    Out,
    /// It went back with the button still down: the button coming up will be no click.
    Over,
}

struct Held {
    /// The input window it came from, which has the pointer meanwhile.
    of: HWND,
    window: isize,
    /// Where the button went down, and where the picture was then: px of the desktop.
    down: (f32, f32),
    from: Shape,
    stage: Stage,
    /// How many moves it has followed, and the time they took us.
    moves: (u32, Duration),
    esc: Option<Esc>,
}

/// What is left for the loop to do about something that happened.
pub enum Left {
    /// All of it.
    All,
    /// Nothing: the picture is in the air.
    Nothing,
    /// This instead: the picture went back, and the pointer has just come to the bar, or left it.
    This(Event),
    /// The window went where its picture was dropped: the previews are done with.
    Done,
}

pub struct Pull {
    held: Option<Held>,
    trial: bool,
    timing: bool,
}

impl Pull {
    pub fn new(trial: bool, timing: bool) -> Self {
        Pull { held: None, trial, timing }
    }

    /// Something happened on bar `i`.
    pub fn point(&mut self, e: &Event, i: usize, bars: &mut [Bar], engine: &Engine) -> Result<Left> {
        let (h, corner) = (bars[i].screen.input(), bars[i].screen.rect);
        let desk = |x: f32, y: f32| (x + corner.left as f32, y + corner.top as f32);
        // Where the pointer is once it is anybody's again. (A trial's moves are all heard, and no leaving is.)
        let trial = self.trial;
        let pointer = |bars: &[Bar], x: f32, y: f32| Left::This(if trial || bars[i].beneath(x, y).is_some() { Event::Move(h, x, y) } else { Event::Out(h) });
        if let Event::Press(_, x, y) = *e {
            let taken = bars[i].pullable(x, y).and_then(|w| Some((w, bars[i].picture_of(w)?)));
            self.held = taken.map(|(window, from)| Held { of: h, window, down: desk(x, y), from, stage: Stage::Pressed, moves: Default::default(), esc: None });
            // The pointer is ours until the button comes up, wherever it goes. (A trial's is made up.)
            if taken.is_some() && !self.trial {
                unsafe { SetCapture(h) };
            }
            return Ok(Left::All);
        }
        let Some(held) = self.held.as_mut().filter(|held| held.of == h) else { return Ok(Left::All) };
        let stage = held.stage;
        match *e {
            // The button came up and nobody told us.
            Event::Move(_, x, y) if !self.trial && unsafe { GetKeyState(0x01 /* the left button */) } >= 0 => {
                self.end(bars)?;
                Ok(if stage == Stage::Out { pointer(bars, x, y) } else { Left::All })
            }
            Event::Move(_, x, y) if stage != Stage::Over => {
                let (at, started) = (desk(x, y), Instant::now());
                let by = (at.0 - held.down.0, at.1 - held.down.1);
                if stage == Stage::Pressed {
                    if by.0.hypot(by.1) < SLOP * bars[i].screen.scale {
                        return Ok(Left::All);
                    }
                    held.stage = Stage::Out;
                    bars[i].picture_out(held.window, true)?;
                    bars[i].point(None)?;
                    // (With no Esc there are still the right button and the bar.)
                    held.esc = if trial { None } else { Esc::take() };
                }
                let to = Shape { x: held.from.x + by.0, y: held.from.y + by.1, ..held.from };
                bars.iter_mut().try_for_each(|bar| bar.fly(engine, held.window, to))?;
                held.moves = (held.moves.0 + 1, held.moves.1 + started.elapsed());
                Ok(Left::Nothing)
            }
            Event::Click(_, x, y) => {
                if stage == Stage::Pressed {
                    self.held = None; // (the loop lets the pointer go, as at any click)
                    return Ok(Left::All);
                }
                let at = desk(x, y);
                if stage == Stage::Out && !bars.iter().any(|b| b.covers(at)) && self.drop_at(bars, at)? {
                    return Ok(Left::Done);
                }
                self.end(bars)?;
                Ok(pointer(bars, x, y))
            }
            Event::Key(_, 0x1B /* Esc */) | Event::Menu(..) if stage == Stage::Out => {
                self.back(bars)?;
                Ok(Left::Nothing)
            }
            // Something took the pointer from us: we won't hear the button come up.
            Event::Lost(_) if !self.trial => {
                self.end(bars)?;
                Ok(if stage == Stage::Out { Left::This(Event::Out(h)) } else { Left::All })
            }
            // (Off our windows, Windows says at every move that the pointer left.)
            Event::Out(_) | Event::Wheel(..) if stage == Stage::Out => Ok(Left::Nothing),
            _ => Ok(Left::All),
        }
    }

    /// The window goes there, and what was in the air into it. False if it can't: it closed meanwhile.
    fn drop_at(&mut self, bars: &mut [Bar], at: (f32, f32)) -> Result<bool> {
        let Some(held) = &self.held else { return Ok(false) };
        let part = |v: f32, long: f32| (v / long.max(1.0)).clamp(0.0, 1.0);
        let grip = (part(held.down.0 - held.from.x, held.from.w), part(held.down.1 - held.from.y, held.from.h));
        let to = if self.trial && !wins::ours(held.window) {
            eprintln!("would move: window {:#x} to {at:?}, taken by {grip:?}", held.window);
            None
        } else {
            let Some(to) = wins::drop_at(held.window, grip, (at.0 as i32, at.1 as i32)) else { return Ok(false) };
            Some(Shape { x: to.left as f32, y: to.top as f32, w: (to.right - to.left) as f32, h: (to.bottom - to.top) as f32, r: held.from.r })
        };
        bars.iter_mut().try_for_each(|bar| bar.land(to))?;
        self.landed();
        self.let_go();
        Ok(true)
    }

    /// What is in the air goes back to its card, or fades where it is if the card is no more.
    fn back(&mut self, bars: &mut [Bar]) -> Result<()> {
        let Some(held) = self.held.as_mut().filter(|held| held.stage == Stage::Out) else { return Ok(()) };
        held.stage = Stage::Over;
        let window = held.window;
        let home = bars.iter().find_map(|b| b.picture_of(window));
        for bar in bars {
            bar.land(home)?;
            bar.picture_out(window, false)?;
        }
        self.landed();
        Ok(())
    }

    /// Nothing is held any more, whatever was: what was in the air goes back.
    pub fn end(&mut self, bars: &mut [Bar]) -> Result<()> {
        self.back(bars)?;
        self.let_go();
        Ok(())
    }

    fn let_go(&mut self) {
        if self.held.take().is_some() && !self.trial {
            _ = unsafe { ReleaseCapture() };
        }
    }

    /// The open windows are these now: a picture in the air whose window closed goes.
    pub fn look(&mut self, bars: &mut [Bar], apps: &[wins::Button]) -> Result<()> {
        let gone = self.held.as_ref().is_some_and(|held| !apps.iter().flat_map(|b| &b.windows).any(|w| w.hwnd == held.window));
        if gone { self.back(bars) } else { Ok(()) }
    }

    /// Esc, while there is something in the air: told as if the window that has the pointer had heard it.
    pub fn escape(&self) {
        if let Some(held) = &self.held {
            EVENTS.with_borrow_mut(|q| q.push(Event::Key(held.of, VK_ESCAPE.0 as usize)));
        }
    }

    /// Nothing is in the air any more: Esc is everybody's again.
    fn landed(&mut self) {
        if let Some(held) = &mut self.held {
            held.esc = None;
        }
        if let (true, Some(held)) = (self.timing, &self.held) {
            let (moves, took) = held.moves;
            eprintln!("pulled: {moves} moves, {:.3} ms each, {} paints so far", took.as_secs_f64() * 1e3 / moves.max(1) as f64, PAINTS.load(Relaxed));
        }
    }
}
