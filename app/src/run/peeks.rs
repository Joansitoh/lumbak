//! What the pointer rests on: its name first and then its windows, live; and one of those, whole.
use crate::*;

#[derive(Default)]
pub struct Peeks {
    /// What the pointer asked for (see [`App::ask`]), and the timer that waits to show it.
    pub wanted: Option<(HWND, Option<Hit>)>,
    pub waiting: usize,
    /// The window among the live pictures the pointer is on, the timer before it is shown whole, and whether what was over an
    /// icon has just gone.
    pub gazed: Option<isize>,
    pub gazing: usize,
    pub gone: bool,
    /// The previews that are out are pictured again when this timer ends.
    pub posing: usize,
    pub near: signs::Near,
}

/// What the pointer asks to have over what it rests on: something of a bar (and whether it has
/// windows to show, as an open app does), or nothing. `shown` is what is there: the bar, the thing,
/// and whether windows are out or only words. Starts the wait before it is done (a moment for the name, longer for the
/// windows after it, short from one app to the next, and a moment to put them away so the pointer
/// can cross to them), or stops it if all there is to show of that is shown already.
pub fn ask(wanted: &mut Option<(HWND, Option<Hit>)>, waiting: &mut usize, shown: Option<(HWND, Hit, bool)>, bar: HWND, app: Option<(Hit, bool)>) {
    let stop = |waiting: &mut usize| unsafe {
        if *waiting != 0 {
            _ = KillTimer(None, *waiting);
        }
        *waiting = 0;
    };
    let same = |n: Hit| shown.is_some_and(|(b, m, _)| b == bar && m == n);
    let done = match (app, shown) {
        (Some((n, windows)), Some((.., out))) => same(n) && (out || !windows),
        (None, None) => true,
        _ => false,
    };
    if done {
        return stop(waiting);
    }
    let app = app.map(|a| a.0);
    if *wanted == Some((bar, app)) && *waiting != 0 {
        return;
    }
    stop(waiting);
    *wanted = Some((bar, app));
    let wait = match (app, shown) {
        (None, _) => 260,
        (Some(n), Some(_)) if same(n) => 330, // its name is up
        // (On the way to the pictures of an app of a folder one crosses others: only a rest on one is for that one.)
        (Some(Hit::Inside(_)), Some((.., true))) => 180,
        (Some(_), Some(_)) => 60,
        (Some(_), None) => 120,
    };
    *waiting = unsafe { SetTimer(None, 0, wait, None) };
}

/// What is over something on any bar: the bar, the thing, and whether windows are out.
pub fn shown(bars: &[Bar]) -> Option<(HWND, Hit, bool)> {
    bars.iter().find_map(|b| b.peeked().map(|p| (b.screen.input(), p.0, !p.1.is_empty())))
}

/// `window` is shown whole by the bar of the monitor it is on (its middle), and by no other.
// ponytail: on a monitor with no bar of ours it isn't shown. A bare screen for it if that is missed.
pub fn gaze(bars: &mut [Bar], engine: &Engine, painter: &Painter, window: Option<isize>) -> Result<()> {
    let place = window.and_then(|w| Some((w, wins::place(w)?)));
    for bar in bars {
        let r = bar.screen.rect;
        let here = place.filter(|(_, at)| {
            let (x, y) = ((at.left + at.right) / 2, (at.top + at.bottom) / 2);
            x >= r.left && x < r.right && y >= r.top && y < r.bottom
        });
        bar.gaze(engine, painter, here)?;
    }
    Ok(())
}

impl App {
    /// See the function of that name.
    pub fn ask(&mut self, shown: Option<(HWND, Hit, bool)>, bar: HWND, app: Option<(Hit, bool)>) {
        ask(&mut self.peeks.wanted, &mut self.peeks.waiting, shown, bar, app)
    }

    /// The window among the live pictures the pointer is on, or none. After a rest on one it is shown
    /// whole; from that one to another at once; with none that ends.
    pub fn rest(&mut self, card: Option<isize>) -> Result<()> {
        if self.peeks.gazed == card {
            return Ok(());
        }
        self.peeks.gazed = card;
        if self.peeks.gazing != 0 {
            stop_timer(self.peeks.gazing);
            self.peeks.gazing = 0;
        }
        if card.is_some() && !self.bars.iter().any(Bar::gazing) {
            self.peeks.gazing = ring_in(400);
            return Ok(());
        }
        gaze(&mut self.bars, &self.engine, &self.painter, card)
    }

    /// The pointer is on that of bar `i`: the program of a tray's icon hears of it, but in a trial.
    pub fn near(&mut self, i: usize, on: Option<Hit>) {
        let icon = match on {
            Some(Hit::Tray(n)) if !self.args.trial => self.tray_keys.get(n).map(|icon| (&icon.key[..], self.bars[i].tray_box(n))),
            _ => None,
        };
        self.peeks.near.over(icon, signs::tell);
    }

    /// Nothing is over bar `i` any more, for what is to be there.
    pub fn unpeek(&mut self, i: usize) -> Result<()> {
        if self.bars[i].peeked().is_some() { self.bars[i].peek(&self.engine, &self.painter, None, &[]) } else { Ok(()) }
    }

    /// The pointer has stayed: what it asked for, in place of what is over any icon.
    pub fn stayed(&mut self) -> Result<()> {
        stop_timer(self.peeks.waiting);
        self.peeks.waiting = 0;
        let to = self.peeks.wanted.take().and_then(|(h, n)| Some((h, n?)));
        // Windows that are out stay out for the next app; else its name comes first.
        let out = self.bars.iter().any(|b| b.peeked().is_some_and(|p| !p.1.is_empty()));
        for (i, bar) in self.bars.iter_mut().enumerate() {
            let h = bar.screen.input();
            // An app: its name, and its windows. The rest: what it is, in words.
            let (words, app) = match to.filter(|to| to.0 == h).map(|to| to.1) {
                Some(at @ (Hit::App(_) | Hit::Inside(_))) => match self.apps.under(bar, i, at) {
                    // (A folder: only its name.)
                    Some(app) => (folders::called(app), Some(app).filter(|app| !folders::is(&app.app))),
                    None => (String::new(), None),
                },
                // (Nothing, if its program shows something of its own there.)
                Some(Hit::Tray(_)) if self.peeks.near.rest(signs::tell) => (String::new(), None),
                Some(Hit::Tray(n) | Hit::Choice(n)) => (self.tray_keys.get(n).map(|t| t.tip.clone()).unwrap_or_default(), None),
                Some(Hit::Arrow) => (say("More icons", "Más iconos").to_string(), None),
                Some(on @ (Hit::System | Hit::Sign(_))) => (system_says(on).unwrap_or_default(), None),
                Some(Hit::Notes) => (say("Notifications", "Notificaciones").to_string(), None),
                Some(Hit::Desktop) => (say("Show desktop", "Mostrar escritorio").to_string(), None),
                Some(Hit::Switch) => (say("Switch between windows", "Cambiar de ventana").to_string(), None),
                Some(Hit::Clock) => (today(), None),
                // (Its panel may have gone meanwhile.)
                Some(on @ (Hit::Tasks | Hit::Again | Hit::Bluetooth)) if bar.tells(on) => (Bar::panel_button_says(on).unwrap_or_default().to_string(), None),
                Some(on) if Bar::day_of(on).is_some() => (Bar::day_of(on).and_then(plan::says).unwrap_or_default(), None),
                Some(on) if let Some(address) = bar.mailbox_said(on) => (address, None),
                Some(on @ (Hit::Quick(..) | Hit::Found(_) | Hit::Choose(_) | Hit::Home(Spot::Plan(_) | Spot::Daily))) => (bar.sign_says(on).unwrap_or_default().to_string(), None),
                Some(on @ Hit::Talk(key)) if bar.tells(on) => (self.talks.name(key), None),
                Some(on @ Hit::Home(Spot::Own)) if bar.tells(on) => (self.mind.own.as_ref().map(|own| own.1.tip.clone()).unwrap_or_default(), None),
                Some(on @ Hit::Home(spot)) if bar.tells(on) => (bar.said_of(spot).unwrap_or_default().to_string(), None),
                Some(Hit::Start) => (say("Start", "Inicio").to_string(), None),
                Some(Hit::Seek) => (say("Search", "Buscar").to_string(), None),
                _ => (String::new(), None),
            };
            let Some((_, on)) = to.filter(|_| !words.is_empty()) else {
                if bar.peeked().is_some() {
                    bar.peek(&self.engine, &self.painter, None, &[])?;
                }
                continue;
            };
            let named = bar.peeked().is_some_and(|p| p.0 == on);
            let open = app.map_or(&[][..], |a| &a.windows[..]);
            let windows: Vec<(isize, &str)> = open.iter().filter(|_| out || named).map(|w| (w.hwnd, &w.title[..])).collect();
            bar.peek(&self.engine, &self.painter, Some((on, &words)), &windows)?;
            // Its name is up: its windows when the pointer has stayed some more.
            ask(&mut self.peeks.wanted, &mut self.peeks.waiting, Some((h, on, !windows.is_empty())), h, Some((on, !open.is_empty())));
        }
        self.icons.fetch(icons_came);
        Ok(())
    }
}
