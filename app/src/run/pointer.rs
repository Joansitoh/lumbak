//! The pointer on a bar: it moves, drags, leaves, and its button goes down. (When that comes up it is a click: `click.rs`.)
use crate::*;

impl App {
    pub fn moved(&mut self, i: usize, h: HWND, (x, y): (f32, f32)) -> Result<()> {
        self.bars[i].screen.light(self.chosen.pointer_light.then_some((x, y)));
        // (In a trial the clicks are posted: Windows knows of no button down.)
        if !is_down(0x01 /* the left button */) && !self.args.trial {
            if self.bars[i].drop_slider()? {
                self.tune()?; // (a tile goes back)
            }
            self.start_ordered(i)?;
            self.bars[i].tray_lost();
        } else if self.bars[i].drag_pin(&self.painter, &mut self.start, (x, y))? {
            return Ok(());
        } else if let Some((spot, part)) = self.bars[i].drag(x, y)? {
            // A slider held follows the pointer wherever it goes.
            self.slide(spot, part);
            if spot == Spot::Black {
                self.dress(spot, part, false)?;
            }
            self.tune()?;
            return Ok(());
        } else if self.bars[i].notes_drag(&self.painter, x, y)? {
            return Ok(());
        }
        self.bars[i].notes_beam(Some((x, y)));
        // A tray icon in the hand. Taken with the drawer closed, that opens by itself.
        let moved = self.bars[i].tray_move(&self.painter, x, y)?;
        if moved == Moved::Taken {
            self.near(i, None);
            self.ask(None, h, None);
            self.unpeek(i)?;
            if self.bars[i].is_menu() {
                if !self.bars[i].tray_spread() {
                    self.bars[i].spread_tray(&self.painter)?;
                }
            } else if !self.bars[i].drags_sign() && self.bars[i].opened() != Some(Panel::Drawer) {
                signs::open(&mut self.bars, i, &self.engine, &self.painter, &mut self.opened)?;
            }
        }
        // (Nor does what came under the pointer that opened it light up, till that goes somewhere.)
        if moved != Moved::Not || self.opener.rests(h, (x, y), self.bars[i].screen.scale, self.bars[i].opened()) {
            return Ok(());
        }
        self.bars[i].point(Some((x, y)))?;
        // Resting on an app shows its name, then its windows; on those, keeps them.
        // On the rest (no panel out): what it is, in words.
        let hit = self.bars[i].hit(x, y);
        self.near(i, hit);
        devices::near(hit == Some(Hit::Widget(Widget::Devices)));
        let on = match hit.map(|hit| self.bars[i].tip_there(Bar::tip_of(hit), (x, y))) {
            Some(at @ (Hit::Quick(..) | Hit::Found(_) | Hit::Home(Spot::Plan(_) | Spot::Daily))) => self.bars[i].tells(at).then_some((at, false)),
            // (The Start menu is where they would be; or an open folder, whose own apps have them.)
            _ if self.bars[i].opened() == Some(Panel::Start) => None,
            Some(Hit::Peek(_)) => self.bars[i].peeked().map(|p| (p.0, true)),
            _ if self.bars[i].opened() == Some(Panel::Folder) && !matches!(hit, Some(Hit::Inside(_))) => None,
            Some(at @ (Hit::App(_) | Hit::Inside(_))) => self.apps.under(&self.bars[i], i, at).map(|b| (at, !b.windows.is_empty() && !folders::is(&b.app))),
            Some(at @ (Hit::Tray(_) | Hit::Choice(_) | Hit::Choose(_) | Hit::Arrow | Hit::System | Hit::Seek | Hit::Clock | Hit::Start | Hit::Sign(_) | Hit::Notes | Hit::Desktop | Hit::Tasks | Hit::Again | Hit::Bluetooth | Hit::Talk(_) | Hit::Home(_))) if self.bars[i].tells(at) => Some((at, false)),
            _ => None,
        };
        self.ask(shown(&self.bars), h, on);
        let card = match hit {
            // (Not from its cross: the dark would cover what the app asks before it closes.)
            Some(Hit::Peek(_)) if self.bars[i].control_at(x, y).is_some_and(|c| c.1 == bar::Control::Close) => None,
            Some(Hit::Peek(n)) => self.bars[i].peeked().and_then(|p| p.1.get(n).copied()),
            _ => None,
        };
        self.rest(card)?;
        Ok(())
    }

    pub fn left(&mut self, i: usize, h: HWND) -> Result<()> {
        self.bars[i].screen.light(None);
        if !is_down(0x01) {
            self.bars[i].tray_lost(); // the button came up where we do not hear of it
        }
        self.bars[i].press(None)?;
        self.bars[i].point(None)?;
        self.bars[i].notes_beam(None);
        devices::near(false);
        self.near(i, None);
        self.ask(shown(&self.bars), h, None);
        self.rest(None)?;
        Ok(())
    }

    /// A flyout of Windows' that is open closes, and its own button won't open it again.
    pub fn pressed(&mut self, i: usize, h: HWND, (x, y): (f32, f32)) -> Result<()> {
        flyouts::press();
        self.peeks.near.leave(signs::tell);
        // A menu goes as soon as the button is down anywhere else.
        self.shut = self.bars[i].menu_shown() && match self.bars[i].beneath(x, y) {
            Some(Hit::Found(_)) => true,
            Some(on) if self.bars[i].writes(on) => true,
            Some(Hit::App(n)) => self.bars[i].together(n) && self.apps.on(i).get(n).zip(self.about.as_ref()).is_some_and(|(a, b)| a.app == b.app),
            _ => false,
        };
        if !self.bars[i].on_menu(x, y) {
            self.dismiss()?;
        }
        // (The panel stayed while the user was on a mail provider's page: the keyboard comes back to it.)
        if (self.bars[i].mail_waits() || self.bars[i].vault_waits()) && matches!(self.bars[i].hit(x, y), Some(Hit::Quick(..))) {
            post(WM_KEYBOARD);
        }
        // (So does the keyboard from a notification's box.)
        self.unboxed = self.bars[i].answering() && !matches!(self.bars[i].hit(x, y), Some(Hit::Home(Spot::Answer(_) | Spot::Send(_))));
        if self.unboxed {
            self.bars[i].answer_left(&self.painter)?;
        }
        self.bars[i].press(Some((x, y)))?;
        // And a tray icon, which may be on its way elsewhere. (A trial's button isn't down.)
        if self.bars[i].tray_down(x, y) && !self.args.trial {
            unsafe { SetCapture(h) };
        }
        // So is a slider, which goes to the pointer.
        if let Some((spot, part)) = self.bars[i].grab(x, y)? {
            unsafe { SetCapture(h) };
            self.slide(spot, part);
            if spot == Spot::Black {
                self.dress(spot, part, false)?;
            }
            self.tune()?;
        } else if self.bars[i].take_pin(&self.start, x, y) || self.bars[i].notes_press(&self.painter, x, y)? {
            unsafe { SetCapture(h) };
        }
        Ok(())
    }
}
