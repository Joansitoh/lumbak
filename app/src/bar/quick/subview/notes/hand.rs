//! What the pointer and the keys do in the notes.
use super::*;

/// Whether that key is down. (Not in the tests, where nobody presses any.)
pub(in crate::bar::quick::subview) fn held(key: i32) -> bool {
    !cfg!(test) && unsafe { GetKeyState(key) } < 0
}

impl Bar {
    /// That point, counted from where what is under the subview's head starts.
    pub(in crate::bar::quick::subview) fn notes_at(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let panel = self.panel_at(Panel::Quick);
        (x - panel.x, y - panel.y - self.px(EDGE) - self.px(HEAD) - self.px(AIR))
    }

    pub(super) fn note_under(&self, (x, y): (f32, f32)) -> Option<Does> {
        match self.hit(x, y) {
            Some(Hit::Quick(Spot::Desk(does), _)) if self.noting() => Some(does),
            _ => None,
        }
    }

    /// The pointer is there: over what is written it is a beam.
    pub fn notes_beam(&self, at: Option<(f32, f32)>) {
        let on = at.is_some_and(|at| self.on_box(at) || matches!(self.note_under(at), Some(Does::Text | Does::Search | Does::Name)));
        if BEAM.swap(on, Relaxed) != on {
            // (Now too: it may not go another step.)
            unsafe { SetCursor(LoadCursorW(None, if on { IDC_IBEAM } else { IDC_ARROW }).ok()) };
        }
    }

    /// The button went down there. True if that is on what the note says: until it comes up, what is on the pointer's way is selected.
    pub fn notes_press(&mut self, painter: &Painter, x: f32, y: f32) -> Result<bool> {
        if self.on_box((x, y)) {
            return self.box_pressed(painter, x).map(|_| false);
        }
        let Some(on) = self.note_under((x, y)) else { return Ok(false) };
        let ((ax, ay), scale, face) = (self.notes_at((x, y)), self.screen.scale, self.face.tinted(WHITE));
        let Some(board) = self.notes_board_of() else { return Ok(false) };
        let near = |(since, a, b): (Instant, f32, f32)| since.elapsed().as_millis() < unsafe { GetDoubleClickTime() }.into() && (x - a).abs() < 5.0 && (y - b).abs() < 5.0;
        let twice = board.down.take().is_some_and(near);
        if !twice {
            board.down = Some((Instant::now(), x, y));
        }
        // (Of a word, the letter that is under the pointer: not the nearest gap.)
        let ax = if twice { ax - 4.0 * scale } else { ax };
        let drags = match on {
            Does::Text => desk::with(|desk| {
                let (at, boxed) = board.under(&desk.page, ax, ay);
                if boxed {
                    return false;
                }
                desk.on = On::Page;
                if twice { desk.page.word(at) } else { desk.page.point(at, held(SHIFT)) };
                true
            }),
            Does::Search | Does::Name => {
                let line = if on == Does::Search { board.search.ground.to().x + board.px(38.0) } else { board.name.ground.to().x + board.px(14.0) };
                desk::with(|desk| {
                    let field = if on == Does::Search { desk.on = On::Search; &mut desk.search } else { &mut desk.name };
                    let at = letter(&face, field, ax - line).unwrap_or(0);
                    if twice { field.word(at) } else { field.point(at, held(SHIFT)) };
                });
                self.notes_again(painter)?;
                return Ok(false);
            }
            _ => return Ok(false),
        };
        board.drags = drags && !twice;
        self.notes_again(painter)?;
        Ok(drags)
    }

    /// The pointer went there with the button down. False if it isn't on what a note says that it went down.
    pub fn notes_drag(&mut self, painter: &Painter, x: f32, y: f32) -> Result<bool> {
        let (ax, ay) = self.notes_at((x, y));
        let Some(board) = self.notes_board_of().filter(|board| board.drags) else { return Ok(false) };
        if desk::with(|desk| { let (at, _) = board.under(&desk.page, ax, ay); desk.page.point(at, true) }) {
            self.notes_again(painter)?;
        }
        Ok(true)
    }

    /// The button came up. True if something was being selected: it is no click.
    pub fn notes_drop(&mut self) -> bool {
        self.notes_board_of().is_some_and(|board| std::mem::take(&mut board.drags))
    }

    /// A click on something of them, there.
    pub fn notes_does(&mut self, painter: &Painter, does: Does, at: (f32, f32)) -> Result<()> {
        let (x, y) = self.notes_at(at);
        let Some(board) = self.notes_board_of() else { return Ok(()) };
        desk::with(|desk| match (does, board.under(&desk.page, x, y)) {
            (Does::Text, (at, true)) => {
                let turned = desk.page.turn(at);
                desk.wrote(turned);
            }
            _ => desk.does(does),
        });
        self.notes_again(painter)
    }

    /// What is on the way back, with the arrow, Esc or the mouse's button. False: only the subview is left.
    pub fn notes_back(&mut self, painter: &Painter) -> Result<bool> {
        if self.day_back() {
            return Ok(true);
        }
        if !self.noting() || self.planning() {
            return Ok(false);
        }
        let narrow = self.notes_board_of().is_some_and(|board| !board.places.wide);
        let back = desk::with(|desk| desk.back(narrow));
        if back {
            self.notes_again(painter)?;
        }
        Ok(back)
    }

    /// A key that brings no letter.
    pub fn notes_key(&mut self, painter: &Painter, key: usize) -> Result<()> {
        let (words, keeps) = (held(CONTROL), held(SHIFT));
        if self.planned() { self.plan_pressed(painter, key, words, keeps) } else { self.notes_pressed(painter, key, words, keeps) }
    }

    pub(super) fn notes_pressed(&mut self, painter: &Painter, key: usize, words: bool, keeps: bool) -> Result<()> {
        let Some(board) = self.notes_board_of() else { return Ok(()) };
        let way = match key {
            0x23 => Some(Way::End),
            0x24 => Some(Way::Home),
            0x25 => Some(Way::Left),
            0x27 => Some(Way::Right),
            _ => None,
        };
        let some = (board.text.at.h / board.px(LINE)) as isize - 1;
        let by = match key {
            0x21 => -some,
            0x22 => some,
            0x26 => -1,
            0x28 => 1,
            _ => 0,
        };
        let changed = desk::with(|desk| {
            let (writes, here) = (desk.on, board.places.wide || desk.reading);
            let field = match writes {
                On::Search => Some(&mut desk.search),
                On::Name => Some(&mut desk.name),
                On::Page => None,
            };
            match (field, way) {
                (Some(field), Some(way)) => field.go(way, words, keeps),
                (Some(field), None) if key == 0x2E => field.delete(words),
                // From the search, up and down are the list's.
                (Some(_), None) if by != 0 && writes == On::Search => { desk.step(by.signum()); true }
                (None, Some(way)) if here => desk.page.go(way, words, keeps, &board.rows.all),
                (None, None) if by != 0 && here => desk.page.rise(by, keeps, &board.rows.all, &mut board.measures()),
                (None, None) if key == 0x2E && here => { let gone = desk.page.delete(words); desk.wrote(gone) }
                _ => false,
            }
        });
        if changed { self.notes_again(painter) } else { Ok(()) }
    }

    /// What `WM_CHAR` brings.
    pub fn notes_typed(&mut self, painter: &Painter, unit: u16) -> Result<()> {
        if self.planned() {
            return self.plan_typed(painter, unit);
        }
        let narrow = self.notes_board_of().is_some_and(|board| !board.places.wide);
        let changed = desk::with(|desk| {
            // (Where only the list is seen, what is typed is searched.)
            if narrow && !desk.reading && desk.on == On::Page {
                desk.on = On::Search;
            }
            let field = match desk.on {
                On::Search => Some(&mut desk.search),
                On::Name => Some(&mut desk.name),
                On::Page => None,
            };
            match (unit, field) {
                // Ctrl+V.
                (0x16, _) => { pad::paste(page::LONG, "Pasted\nfrom nobody's clipboard"); false }
                // Ctrl+C and Ctrl+X.
                (0x03 | 0x18, field) => {
                    let picked = field.as_ref().map_or_else(|| desk.page.picked(), |field| field.picked().to_string());
                    if picked.is_empty() { return false }
                    pad::copy(picked);
                    match field {
                        _ if unit == 0x03 => false,
                        Some(field) => field.cut().is_some(),
                        None => { let cut = desk.page.cut().is_some(); desk.wrote(cut) }
                    }
                }
                // Ctrl+N and Ctrl+F.
                (0x0E, _) => { desk.does(Does::Add); true }
                (0x06, _) => { (desk.on, desk.reading) = (On::Search, false); true }
                // Enter, in a box: the first that was found, or a notebook of that name. Tab goes from one to another.
                (0x0D, Some(_)) if desk.on == On::Name => { desk.named(); true }
                (0x0D, Some(_)) => {
                    let list: Vec<u32> = desk.notes.list(desk.book, desk.search.text()).iter().map(|n| n.id).collect();
                    let first = list.iter().find(|id| **id == desk.open).or(list.first()).copied();
                    first.into_iter().for_each(|id| desk.does(Does::Open(id)));
                    true
                }
                (0x09, _) if desk.on == On::Name => { desk.on = On::Page; true }
                (0x09, _) => { desk.on = if desk.on == On::Page { On::Search } else { On::Page }; !narrow }
                (_, Some(field)) => field.typed(unit),
                (_, None) => {
                    let text = desk.page.text().len();
                    let moved = desk.page.typed(unit);
                    // (Ctrl+A only selects.)
                    if unit == 0x01 && text == desk.page.text().len() { moved } else { desk.wrote(moved) }
                }
            }
        });
        if changed { self.notes_again(painter) } else { Ok(()) }
    }

    /// What the clipboard had, or that it has now what was copied.
    pub fn notes_said(&mut self, painter: &Painter, said: &pad::Said) -> Result<()> {
        if self.planned() {
            return self.plan_said(painter, said);
        }
        desk::with(|desk| match said {
            pad::Said::Pasted(text) => {
                match desk.on {
                    On::Search => _ = desk.search.paste(text),
                    On::Name => _ = desk.name.paste(text),
                    On::Page => { let pasted = desk.page.paste(text); desk.wrote(pasted); }
                }
            }
            pad::Said::Copied => desk.word = Word::Copied,
        });
        self.notes_again(painter)
    }

    /// The wheel turned there: the list or the note rolls. False if it isn't theirs.
    pub fn notes_rolls(&mut self, painter: &Painter, (x, y): (f32, f32), notches: f32) -> Result<bool> {
        if self.daily() {
            return self.day_rolls(painter, (x, y), notches);
        }
        let panel = self.panel_at(Panel::Quick);
        if !self.noting() || x < panel.x || x >= panel.x + panel.w || y < panel.y || y >= panel.y + panel.h {
            return Ok(false);
        }
        let ((ax, _), by) = (self.notes_at((x, y)), -notches * self.px(NOTCH));
        if self.planning() {
            return self.plan_rolls(painter, (x, y), notches);
        }
        let Some(board) = self.notes_board_of() else { return Ok(false) };
        let reads = if board.places.wide { ax >= board.places.paper.x } else { board.reads };
        let (gone, asks) = desk::with(|desk| (desk.gone, desk.asks));
        let cut = board.px(if !reads && gone { GONE } else if reads && asks { TIMES } else { 0.0 });
        let long = board.places.inner.h;
        let rolls = if reads { &board.text } else { &board.list };
        let room = if reads { rolls.at.h } else { long - rolls.at.y } - cut;
        rolls.roll.go(rolled(rolls.roll.to(), by, rolls.long, room))?;
        self.notes_again(painter)?;
        // (Another thing is under the pointer, which hasn't moved.)
        self.quick.point(None)?;
        self.point(Some((x, y)))?;
        Ok(true)
    }
}
