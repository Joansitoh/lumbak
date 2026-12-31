//! What happens in the window: the pointer, the keys, and what a click does.
use super::*;

/// A place that can be clicked: a page's name, one of the two buttons at the top (minimise, close), or
/// something in the page, by its number.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Place {
    /// The search's box.
    Seek,
    Side(usize),
    Page(usize),
    Top(usize),
}

/// What the button went down on.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Held {
    /// The window, by a point of it where there is nothing to click.
    Window(f32, f32),
    Slider(Dial),
    /// The colour being picked.
    Colour(Track),
    Thing(Place),
    /// Something of a board, which hasn't been moved yet; and once it has.
    Grip,
    Cell,
}

/// Shift is held. (A test never asks the real keyboard: whoever is at the PC may be holding it.)
pub(super) fn shifted() -> bool {
    !cfg!(test) && unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0
}

/// Clicks are posted, in a trial and in the tests: Windows holds no pointer for them.
pub(super) fn posted() -> bool {
    cfg!(test) || TRIAL.load(Relaxed)
}

/// The button is down in window `h`: the pointer is its own wherever it goes, till it comes up.
pub(super) fn hold(h: HWND) {
    if !posted() {
        unsafe { SetCapture(h) };
    }
}

pub(super) fn release() {
    if !posted() {
        unsafe { _ = ReleaseCapture() };
    }
}

/// Somebody else took it meanwhile.
pub(super) fn lost(h: HWND) -> bool {
    !posted() && unsafe { GetCapture() } != h
}

pub(super) const ESC: usize = 0x1B;
/// No key: the window is told to close, whatever is over its page.
pub(super) const CLOSE: usize = usize::MAX;

/// All of it is its inside, and it only writes down what happened, as the bars' windows do.
pub(super) unsafe extern "system" fn heard(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_NCCALCSIZE if w.0 != 0 => {}
        WM_NCHITTEST => return LRESULT(HTCLIENT as isize),
        // (-1: without drawing the title it doesn't have.)
        WM_NCACTIVATE => return unsafe { DefWindowProcW(h, msg, w, LPARAM(-1)) },
        WM_MOUSEMOVE | WM_MOUSELEAVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEWHEEL | WM_KEYDOWN | WM_CHAR | WM_DPICHANGED => return unsafe { crate::input(h, msg, w, l) },
        // Alt+F4, the taskbar's cross, Alt+Tab's.
        WM_CLOSE => crate::EVENTS.with_borrow_mut(|q| q.push(Event::Key(h, CLOSE))),
        // Windows moves a window and shows its menu in a loop of its own, which throws away what is posted
        // to ours meanwhile. We move it ourselves, and it has no such menu.
        WM_SYSCOMMAND if matches!(w.0 as u32 & 0xFFF0, SC_MOVE | SC_SIZE | SC_KEYMENU | SC_MOUSEMENU) => {}
        _ => return unsafe { DefWindowProcW(h, msg, w, l) },
    }
    LRESULT(0)
}

impl Sheet {
    /// The light goes where it belongs now.
    pub(super) fn light(&mut self) -> Result<()> {
        let pressed = |place| self.held == Some(Held::Thing(place)) || matches!(self.held, Some(Held::Slider(_)));
        self.body.shine(self.hot.map(|place| (place, pressed(place))))
    }

    /// The pointer is there, or gone.
    pub(super) fn point(&mut self, at: Option<(f32, f32)>) -> Result<()> {
        self.pointer = at;
        // (Under the card a colour is picked on there is nothing to click.)
        self.hot = at.filter(|(x, y)| !self.picker.as_ref().is_some_and(|picker| picker.holds(*x, *y))).and_then(|(x, y)| self.body.at(x, y));
        self.light()
    }

    /// That slider goes to the pointer, a whole number at a time.
    pub(super) fn slide(&self, dial: Dial, x: f32, chosen: &Settings) -> Said {
        let Some((at, _)) = self.body.page.leaf.spots.iter().find(|(_, act)| *act == Act::Slide(dial)) else { return Said::Nothing };
        let side = self.body.px(KNOB);
        let part = ((x - self.body.px(SIDE) - at.x - side / 2.0) / (at.w - side)).clamp(0.0, 1.0);
        let (least, most, _) = dial.range();
        let value = least + (part * (most - least) as f32).round() as u8;
        self.done(dial.whose(), dial.to(value, &self.seen(dial.whose(), chosen), false))
    }

    /// A click on that place, or Enter.
    pub(super) fn press(&mut self, painter: &Painter, chosen: &Settings, place: Place) -> Result<Said> {
        match place {
            Place::Seek => self.seeking(true)?,
            Place::Side(tab) => {
                // (Come to by its name, the widgets' page has every card folded.)
                if tab != self.tab {
                    self.doing.unfold(None);
                }
                self.turn(painter, chosen, tab)?;
            }
            Place::Top(0) => {
                self.point(None)?;
                unsafe { _ = ShowWindow(self.window.hwnd(), SW_MINIMIZE) };
            }
            Place::Top(_) => return Ok(Said::Close),
            Place::Page(n) => {
                let Some((at, act)) = self.body.page.leaf.spots.get(n).cloned() else { return Ok(Said::Nothing) };
                match act {
                    Act::Icons(ask) => own_icons::ask(ask, self.window.hwnd()),
                    Act::Free(of) => return self.pick_colour(painter, chosen, of, at),
                    Act::Languages => self.ask_language(painter, chosen, at)?,
                    Act::Go(to) => self.go(painter, chosen, to)?,
                    Act::Pick(app) => self.pick(painter, chosen, &app)?,
                    Act::Fold(of) => self.fold(painter, chosen, of)?,
                    Act::Carry(ask) => return Ok(Said::Carry(ask)),
                    Act::Ai(ask) => return self.ai(painter, chosen, ask),
                    Act::Update => crate::program::update::press(),
                    Act::Notes => crate::program::update::read_notes(),
                    Act::Restart => crate::program::update::restart(),
                    Act::Themes => return Ok(Said::Themes),
                    Act::Put(board, key, to) => return Ok(self.put(chosen, board, &key, to, true)),
                    Act::Latest(latest::Ask::Open) => return Ok(Said::Latest),
                    Act::Admin => crate::program::admin::press(),
                    Act::Become(to) if to != *chosen => return Ok(Said::Chosen(to, true)),
                    // (A slider goes to the pointer by itself, and the rest is of other windows than this.)
                    Act::Become(_) | Act::Slide(_) | Act::Latest(_) | Act::Tour(_) | Act::Scene(_) => {}
                }
            }
        }
        Ok(Said::Nothing)
    }

    /// The button came up, or the pointer is somebody else's.
    pub(super) fn let_go(&mut self, painter: &Painter, chosen: &Settings) -> Result<Said> {
        let held = self.held.take();
        self.light()?;
        if held == Some(Held::Cell) { return self.lay_down(painter, chosen, false) }
        self.grip = None;
        match held {
            // (Carried to a monitor of another scale, it takes its size there only now: under the hand it would
            // jump back and forth between the two.)
            Some(Held::Window(..)) if self.window.scale() != self.body.scale => self.renew(painter, chosen)?,
            Some(Held::Slider(dial)) => return Ok(self.done(dial.whose(), Said::Chosen(self.seen(dial.whose(), chosen), true))),
            Some(Held::Colour(_)) => {
                let whose = self.picker.as_ref().map_or(Whose::All, |picker| picker.of.whose());
                return Ok(self.done(whose, Said::Chosen(self.seen(whose, chosen), true)));
            }
            _ => {}
        }
        Ok(Said::Nothing)
    }

    /// Something happened in the window. What the loop has to do about it.
    pub fn hear(&mut self, e: &Event, painter: &Painter, chosen: &Settings) -> Result<Said> {
        let said = self.heard(e, painter, chosen)?;
        self.hint(painter)?;
        Ok(said)
    }

    pub(super) fn heard(&mut self, e: &Event, painter: &Painter, chosen: &Settings) -> Result<Said> {
        let h = self.window.hwnd();
        if let Some(said) = self.on_list(e, chosen)? {
            return Ok(said);
        }
        match *e {
            Event::Move(..) if self.held.is_some() && lost(h) => return self.let_go(painter, chosen),
            Event::Move(_, x, y) => match self.held {
                // At once: a spring would lag behind the hand.
                Some(Held::Window(from_x, from_y)) => self.window.drag(x - from_x, y - from_y),
                Some(Held::Slider(dial)) => return Ok(self.slide(dial, x, chosen)),
                Some(Held::Colour(track)) => return self.drag_colour(track, x, y, chosen),
                Some(_) if self.grip.is_some() => return self.carry(painter, chosen, (x, y)),
                _ => self.point(Some((x, y)))?,
            },
            // (Moves posted by a trial have no pointer behind them: Windows says at once that it left.)
            Event::Out(_) if !TRIAL.load(Relaxed) => self.point(None)?,
            // With that card out, the press is its own; and anywhere else, it puts it away and does no more.
            Event::Press(_, x, y) if let Some(picker) = &self.picker => {
                let (on, track) = (picker.holds(x, y), picker.hit(x, y));
                if !on {
                    self.put_away(painter, chosen)?;
                } else if let Some(track) = track {
                    self.held = Some(Held::Colour(track));
                    hold(h);
                    return self.drag_colour(track, x, y, chosen);
                }
            }
            Event::Char(_, unit) if let Some(picker) = &mut self.picker => {
                if let Some(is) = picker.typed(unit)? {
                    return Ok(self.paint(is, chosen, true));
                }
            }
            Event::Press(_, x, y) => {
                self.point(Some((x, y)))?;
                self.seeking(self.hot == Some(Place::Seek) || self.tab == Self::FOUND)?;
                let held = self.hot.map(|place| match place {
                    Place::Page(n) if let Act::Slide(dial) = self.body.page.leaf.spots[n].1 => Held::Slider(dial),
                    place => Held::Thing(place),
                });
                self.grip = self.grips((x, y));
                self.held = Some(held.unwrap_or(if self.grip.is_some() { Held::Grip } else { Held::Window(x, y) }));
                hold(h);
                self.light()?;
                if let Some(Held::Slider(dial)) = self.held {
                    return Ok(self.slide(dial, x, chosen));
                }
            }
            Event::Click(_, x, y) => {
                let held = self.held;
                release();
                let said = self.let_go(painter, chosen)?;
                self.point(Some((x, y)))?;
                return match (held, self.hot) {
                    (Some(Held::Thing(down)), Some(up)) if down == up => self.press(painter, chosen, up),
                    _ => Ok(said),
                };
            }
            Event::Wheel(.., notches) => {
                self.put_away(painter, chosen)?;
                let was = self.body.page.roll.to();
                self.body.roll(was - notches * self.body.px(ROW * 1.5))?;
                // (What is in the hand stays in it, over another part of the page.)
                if let (Some(Held::Cell), Some(at)) = (self.held, self.pointer) { return self.carry(painter, chosen, at) }
                // (The light would run after the pointer over all that goes by: it goes out, until the hand moves.)
                self.point(self.pointer.filter(|_| was == self.body.page.roll.to()))?;
            }
            Event::Key(_, CLOSE) => return Ok(Said::Close),
            Event::Key(_, key) if self.held == Some(Held::Cell) => if key == ESC {
                self.held = None;
                release();
                return self.lay_down(painter, chosen, true);
            },
            // (Enter and Tab are done with it as Esc is. The rest is typed.)
            Event::Key(_, key) if self.picker.is_some() => {
                if matches!(key, ESC | 0x0D | 0x09) {
                    self.put_away(painter, chosen)?;
                }
            }
            Event::Key(_, ESC) if self.tab == Self::FOUND => self.turn(painter, chosen, self.seek.before)?,
            Event::Key(_, ESC) if self.typing() && self.doing.undo() => self.tell(painter, chosen)?,
            Event::Key(_, ESC) => return Ok(Said::Close),
            Event::Char(_, seek::FIND) => self.seeking(true)?,
            Event::Char(_, unit) if self.seek.on || !self.typing() || self.doing.line(chosen).is_none() => self.look_for(painter, chosen, unit)?,
            Event::Char(_, unit) => self.typed(painter, chosen, unit)?,
            Event::Key(_, key) => return self.key(painter, chosen, key),
            Event::Display(_) if self.held.is_none() && self.window.scale() != self.body.scale => self.renew(painter, chosen)?,
            _ => {}
        }
        Ok(Said::Nothing)
    }

    /// Tab and the arrows move the light over all there is to click, Enter and Space press it; on the slider
    /// left and right move it.
    pub(super) fn key(&mut self, painter: &Painter, chosen: &Settings, key: usize) -> Result<Said> {
        let spots = &self.body.page.leaf.spots;
        let hot = if let Some(Place::Page(n)) = self.hot { spots.get(n) } else { None };
        if let (Some((_, Act::Slide(dial))), 0x25 | 0x27 /* left, right */) = (hot, key) {
            let (dial, seen) = (*dial, self.seen(dial.whose(), chosen));
            let ((least, most, step), is) = (dial.range(), dial.of(&seen));
            return Ok(self.done(dial.whose(), dial.to(if key == 0x25 { is.saturating_sub(step).max(least) } else { (is + step).min(most) }, &seen, true)));
        }
        let back = match key {
            // (A space among other letters is one of them.)
            0x20 if self.seek.on => return Ok(Said::Nothing),
            0x20 if self.doing.line(chosen).is_some_and(|line| !line.text().is_empty()) => return Ok(Said::Nothing),
            // With a box open and nothing else lit by the keys, it is what the box is for.
            0x0D if self.typing() && self.doing.adding().is_some() && self.hot.is_none_or(|hot| self.pointer.is_some_and(|(x, y)| self.body.at(x, y) == Some(hot))) => return self.ai(painter, chosen, self.doing.enter(chosen)),
            // With two lines in the box, Tab goes from the first to the second, and back with Shift; after them, on to the buttons.
            0x09 if self.typing() && !self.keyed() && self.doing.next_line(shifted(), chosen) => return self.tell(painter, chosen).map(|_| Said::Nothing),
            // The first of what was found, if the keys lit no other.
            0x0D if self.tab == Self::FOUND && !self.keyed() => return self.press(painter, chosen, Place::Page(0)),
            0x0D | 0x20 => return self.hot.map_or(Ok(Said::Nothing), |place| self.press(painter, chosen, place)),
            0x09 => shifted(),
            0x25 | 0x26 => true,
            0x27 | 0x28 => false,
            _ => return Ok(Said::Nothing),
        };
        let names = (0..entries().len()).map(Place::Side).collect::<Vec<_>>();
        let all: Vec<Place> = std::iter::once(Place::Seek).chain(names).chain((0..spots.len()).map(Place::Page)).chain((0..2).map(Place::Top)).collect();
        // From nowhere, the page shown.
        let next = match self.hot.filter(|_| self.tab != Self::FOUND || self.keyed()).and_then(|hot| all.iter().position(|p| *p == hot)) {
            Some(n) => all[(n + if back { all.len() - 1 } else { 1 }) % all.len()],
            None if self.tab == Self::FOUND => if spots.is_empty() { Place::Seek } else { Place::Page(0) },
            None => Place::Side(self.tab),
        };
        // It has to be seen.
        if let Place::Page(n) = next {
            let (at, to, high) = (spots[n].0, self.body.page.roll.to(), self.body.size.1 - self.body.px(HEAD + EDGE));
            self.body.roll(to.clamp((at.y + at.h - high).max(0.0), at.y.max((at.y + at.h - high).max(0.0))))?;
        }
        self.hot = Some(next);
        self.light()?;
        Ok(Said::Nothing)
    }
}
