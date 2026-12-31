//! What is typed while a bar has the keyboard: it is for whatever is open on it.
use crate::*;

impl App {
    pub fn key(&mut self, i: usize, h: HWND, key: usize) -> Result<()> {
        let back = matches!(key, 0x1B | BACK);
        const CTRL: i32 = 0x11;
        const SHIFT: i32 = 0x10;
        match key {
            // The keys of a tile are being chosen: every one is for that.
            _ if self.bars[i].keys_of().is_some() => {
                self.shortcuts.key((key, i), &mut self.chosen, &mut self.bars, self.sheet.as_mut(), &self.painter, self.keep.as_deref())?;
                self.tune()
            }
            // A notification's box to answer in, open, comes before anything else.
            _ if self.bars[i].answers(key) => {
                let Some(id) = self.bars[i].answer_key(&self.painter, key)? else { return Ok(()) };
                self.send_answer(i, id)?;
                self.speak()
            }
            // The open folder's name, while it is written: Enter keeps it, and Esc doesn't.
            0x0D | 0x1B if self.bars[i].naming() => folders::named(&mut self.bars[i], &self.painter, &mut self.start, &mut self.pins, self.keep.as_deref(), key == 0x0D),
            _ if self.bars[i].naming() => Ok(()),
            // A mailbox that is being added. (Esc and the mouse's back button leave it, as any other page.)
            _ if !back && self.bars[i].mail_writes() => {
                if let Some(act) = self.bars[i].mail_key(key, is_down(CTRL), is_down(SHIFT)) {
                    _ = self.bars[i].mail_does(act, &mut self.mails, &mut self.chosen);
                }
                self.bars[i].mail(&self.mails);
                self.tune()
            }
            // The passwords have the keyboard while their subview is open: the search, or what is to be written.
            _ if !back && self.bars[i].vaulting() => {
                self.vaults.used();
                if let Some(act) = self.bars[i].vault_key(key, is_down(CTRL), is_down(SHIFT)) {
                    _ = self.bars[i].vault_does(act, &mut *self.vaults);
                    self.bars[i].vaults(&*self.vaults);
                }
                self.tune()
            }
            // The calculator has what is typed: only Esc and the mouse's back button leave it. (Delete is its C.)
            0x2E if self.bars[i].calculating() => self.bars[i].calc_press(&self.painter, lumbak_core::calc::Key::Clear),
            _ if !back && self.bars[i].calculating() => Ok(()),
            // And so have the notes. (Esc and that button leave one thing at a time: a box, the note, and then the subview.)
            _ if back && self.bars[i].notes_back(&self.painter)? => Ok(()),
            _ if !back && self.bars[i].noting() => self.bars[i].notes_key(&self.painter, key),
            // The arrows go from one theme to another.
            0x25 | 0x27 if self.bars[i].choosing() => {
                self.dress(Spot::Theme(self.bars[i].next_theme(key == 0x27)), 0.0, true)?;
                self.tune()
            }
            // Esc, Backspace and the mouse's back button leave a subview of the status panel for the first one.
            0x1B | 0x08 | BACK if self.bars[i].viewing() => {
                self.bars[i].quick_back();
                self.tune()
            }
            // And the one of the tray's drawer.
            0x1B if self.bars[i].sorting() => self.bars[i].sort_icons(&self.painter, false),
            // Esc ends the edit mode of the status panel's tiles, and the next one the panel.
            0x1B if self.bars[i].editing() => {
                self.bars[i].quick_edit(false);
                self.tune()
            }
            // The Start menu's keys. (Shift+Enter, and Windows' own Ctrl+Shift+Enter: as administrator.)
            _ if self.bars[i].starting() => {
                let raised = key == 0x0D && is_down(SHIFT);
                let ask = if raised { self.bars[i].start_raise(&self.painter, &mut self.start)? } else { self.bars[i].start_key(&self.painter, &mut self.start, key)? };
                ask.map_or(Ok(()), |ask| self.start_took(i, ask))
            }
            0x1B => self.panel_goes(i, h, true),
            _ => Ok(()),
        }
    }

    pub fn typed(&mut self, i: usize, unit: u16) -> Result<()> {
        const PASTE: u16 = 0x16; // Ctrl+V
        // (What the user has copied isn't read in a trial.)
        let trial = self.args.trial;
        match unit {
            _ if self.bars[i].answering() || self.bars[i].answer_ready(unit) => {
                if unit != PASTE {
                    return self.bars[i].answer_typed(&self.painter, [unit].into_iter());
                }
                self.bars[i].answer_begins();
                self.paste(reply::LONG, "and this was pasted, from two lines\r\nthat nobody had copied");
                Ok(())
            }
            PASTE if self.bars[i].naming() => {
                self.paste(folding::NAME, "a name nobody had copied");
                Ok(())
            }
            _ if self.bars[i].naming() => self.bars[i].name_typed([unit].into_iter()),
            _ if self.bars[i].mail_writes() => {
                if unit == PASTE { self.bars[i].mail_paste(trial) } else { self.bars[i].mail_typed(unit) }
                self.tune()
            }
            _ if self.bars[i].vaulting() => {
                self.vaults.used();
                if unit == PASTE {
                    self.bars[i].vault_paste(trial);
                } else if let Some(act) = self.bars[i].vault_typed(unit) {
                    _ = self.bars[i].vault_does(act, &mut *self.vaults);
                    self.bars[i].vaults(&*self.vaults);
                }
                self.tune()
            }
            _ if self.bars[i].calculating() => self.bars[i].calc_typed(&self.painter, unit),
            _ if self.bars[i].noting() => self.bars[i].notes_typed(&self.painter, unit),
            // In the Start menu. (With our menu over it, that one's.)
            _ if self.bars[i].menu_shown() => Ok(()),
            _ => {
                self.start.has_ours(&self.painter, &self.chosen)?;
                self.bars[i].start_typed(&self.painter, &mut self.start, unit)
            }
        }
    }

    /// The keyboard went elsewhere, with a click there.
    pub fn away(&mut self, i: usize, h: HWND) -> Result<()> {
        // (Not from under a second click on an icon in the drawer, nor its program's menu. Nor while the user is on the page where the
        // password of a mailbox is made.)
        if self.clicks.waits != 0 || self.bars[i].mail_waits() || self.bars[i].vault_waits() {
            return Ok(());
        }
        self.panel_goes(i, h, false)
    }

    /// A panel goes when the keyboard does, and at Esc, which gives the keyboard `back` to whoever had it.
    fn panel_goes(&mut self, i: usize, h: HWND, back: bool) -> Result<()> {
        if self.opened.is_some_and(|(of, _)| of == h) {
            self.bars[i].answer_left(&self.painter)?;
            self.bars[i].open(None)?;
            if let Some((_, before)) = self.opened.take().filter(|_| back) {
                to_front(before);
            }
        }
        Ok(())
    }

    /// What the user has copied, for what is being written: `long` at most. (It isn't read in a trial.)
    fn paste(&self, long: usize, made_up: &str) {
        if self.args.trial {
            return reply::tell(reply::Word::Pasted(made_up.into()));
        }
        lumbak_core::aside::spawn(move || {
            if let Some(text) = clipboard::text(long) {
                reply::tell(reply::Word::Pasted(text));
            }
        });
    }
}
