//! What opens out of a bar takes the keyboard, to know when to go; and gives it back to who had it.
use crate::*;

/// The window that has a panel or a menu, and the one that had the keyboard before it.
pub type Opened = Option<(HWND, HWND)>;

/// The menu showing goes, on whatever bar it is, and the keyboard with it to the window that had it;
/// unless a panel was open under the menu, which keeps it.
pub fn dismiss(bars: &mut [Bar], opened: &mut Option<(HWND, HWND)>) -> Result<()> {
    let Some(bar) = bars.iter_mut().find(|b| b.menu_shown()) else { return Ok(()) };
    bar.menu_away()?;
    if let Some((_, before)) = opened.take_if(|_| bar.opened().is_none()) {
        // (Only if it is ours to give: another program may have taken it.)
        unsafe {
            if GetForegroundWindow() == bar.screen.input() {
                _ = SetForegroundWindow(before);
            }
        }
    }
    Ok(())
}

/// The keyboard is that window's.
pub fn keyboard(h: HWND) {
    unsafe {
        _ = SetForegroundWindow(h);
        _ = SetFocus(Some(h));
        if GetForegroundWindow() != h {
            keys::insist(h);
        }
    }
}

/// Whatever is out on any bar goes, for something of bar `i` that takes the keyboard, and whoever had it is remembered.
pub fn clear(bars: &mut [Bar], i: usize, opened: &mut Option<(HWND, HWND)>) -> Result<()> {
    let before = match opened.take() {
        Some((of, before)) => {
            if let Some(bar) = bars.iter_mut().find(|b| b.screen.input() == of) {
                bar.open(None)?;
            }
            before
        }
        None => unsafe { GetForegroundWindow() },
    };
    *opened = Some((bars[i].screen.input(), before));
    Ok(())
}

/// The Start menu goes, or the drawer, and the keyboard back to who had it if it is to be given back.
pub fn start_away(bars: &mut [Bar], i: usize, opened: &mut Option<(HWND, HWND)>, back: bool) -> Result<()> {
    bars[i].open(None)?;
    if let Some((of, before)) = opened.take().filter(|_| back) {
        // (Only if it is ours to give: another program may have taken it.)
        unsafe {
            if GetForegroundWindow() == of {
                _ = SetForegroundWindow(before);
            }
        }
    }
    Ok(())
}

impl App {
    /// The keyboard is for what has just opened: in a turn of its own, after the compositor has heard of it, as Windows may take 60 ms to
    /// give it. (In a trial it is somebody else's.)
    pub fn take_keyboard(&self) {
        if !self.args.trial {
            post(WM_KEYBOARD);
        }
    }

    /// The menu showing goes (see the function of that name).
    pub fn dismiss(&mut self) -> Result<()> {
        dismiss(&mut self.bars, &mut self.opened)
    }

    /// Whatever is out on any bar goes, for something of bar `i` that takes the keyboard, and whoever had it is remembered.
    pub fn clear(&mut self, i: usize) -> Result<()> {
        clear(&mut self.bars, i, &mut self.opened)
    }

    /// The Start menu goes, or the drawer, and the keyboard back to who had it if it is to be given back.
    pub fn start_away(&mut self, i: usize, back: bool) -> Result<()> {
        start_away(&mut self.bars, i, &mut self.opened, back)
    }

    /// The bar what is open is out of.
    pub fn open_on(&self) -> Option<usize> {
        self.opened.and_then(|(of, _)| self.bars.iter().position(|b| b.screen.input() == of))
    }

    /// Whatever is out of the bars goes back, and the keyboard to who had it, who will have it again after what comes over them all.
    pub fn all_away(&mut self) -> Result<()> {
        self.switcher.close(&mut room!(self))?;
        self.dismiss()?;
        for i in 0..self.bars.len() {
            self.ask(None, self.bars[i].screen.input(), None);
        }
        self.rest(None)?;
        if let Some(i) = self.open_on() {
            self.start_away(i, true)?;
        }
        Ok(())
    }

    /// The name and the pictures over an icon go, for what comes in their place.
    pub fn nothing_over(&mut self, i: usize) -> Result<()> {
        self.ask(None, self.bars[i].screen.input(), None);
        self.rest(None)
    }

    /// Win+N, and Win+A with `quick`: the panel with the notifications comes or goes, or the quick settings.
    pub fn notes_key(&mut self, w: usize) -> Result<()> {
        let mut at = POINT::default();
        unsafe { _ = GetCursorPos(&mut at) };
        let on = |r: RECT| at.x >= r.left && at.x < r.right && at.y >= r.top && at.y < r.bottom;
        self.dismiss()?;
        let flat = is_flat(&self.chosen);
        let i = self.bars.iter().position(|b| if flat { b.screen.rect.left == 0 && b.screen.rect.top == 0 } else { on(b.screen.rect) }).unwrap_or(0);
        if let Some(bar) = self.bars.get(i) {
            let panel = match (w, flat) {
                // (With none, their own pill isn't there: the main one's, as always.)
                (0, _) if bar.news_panel() == Panel::Widget(Widget::Notes) && self.mind.held.as_ref().is_none_or(Vec::is_empty) => Panel::Home,
                (0, _) => bar.news_panel(),
                // (Windows 7's and 8.1's signs open what those had in its place.)
                _ => (0..8).filter_map(|n| bar.flyout_of(Hit::Sign(n))).find(|p| *p != Panel::Volume).unwrap_or(Panel::Quick),
            };
            if let Some(open) = self.bars.iter().position(|b| b.opened() == Some(panel)) {
                self.start_away(open, true)?;
            } else {
                let i = hooks::of_panel(&self.bars, i, panel);
                self.clear(i)?;
                match panel {
                    Panel::Home => {
                        self.bars[i].plain = true; // (it was asked for to see them)
                        self.home(i)?;
                    }
                    Panel::Quick => {
                        self.leaving = false;
                        self.open_quick(i)?;
                        self.tuning.changed();
                    }
                    _ => {
                        self.mind.month = None;
                        self.mind.home(|home| self.bars[i].aside(&self.painter, panel, home, &mut self.icons))?;
                        self.bars[i].open(Some(panel))?;
                        self.speak()?;
                        self.tune_one(i)?;
                        self.tuning.changed();
                        // (Windows doesn't always say that one went: they are read again.)
                        post(WM_NOTES);
                    }
                }
                post(WM_KEYBOARD);
            }
        }
        Ok(())
    }

    /// The pill grows into its panel, and the Start menu comes in it if they are one thing.
    pub fn home(&mut self, i: usize) -> Result<()> {
        home(&mut self.bars[i], &self.engine, &self.painter, &mut self.start, &self.pins, &mut self.mind, &mut self.icons)
    }

    /// What was pressed of the passwords on bar `i`, or chosen in the menu of one.
    pub fn vault_does(&mut self, i: usize, act: vault_view::Act) -> Result<()> {
        match self.bars[i].vault_does(act, &mut *self.vaults) {
            vault_view::Asked::Nothing => {}
            vault_view::Asked::Page(page) => really(act, move || wins::launch(&page)),
            vault_view::Asked::Web(page) => {
                self.start_away(i, false)?;
                really(act, move || wins::launch(&page));
            }
        }
        self.bars[i].vaults(&*self.vaults);
        Ok(())
    }
}
