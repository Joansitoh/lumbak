//! The view while it is open: where all of it goes, what is chosen, and a window in the hand.
use super::*;

pub(super) struct Open {
    pub(super) list: List,
    pub(super) windows: Vec<Window>,
    pub(super) tables: Vec<Table>,
    /// The pointer's monitor when it came, by its table: it has the rest.
    pub(super) main: usize,
    pub(super) strip: Option<Strip>,
    pub(super) search: Option<Search>,
    pub(super) none: Option<Said>,
    /// Dialogs and the like, which have no place in it: they fade where they are.
    pub(super) loose: Vec<Flight>,
    pub(super) phase: Phase,
    /// Every picture is, and only the time they take to come is waited for.
    pub(super) fine: bool,
    /// When they were last told to go somewhere.
    sent: Instant,
    /// The window that was in front, if it is one of these.
    pub(super) front: Option<isize>,
    /// Ours that has the keyboard, and who had it.
    pub(super) keyboard: Option<(HWND, HWND)>,
    /// The desktops there were when it came. (Then the strip has them.)
    pub(super) desks: Desks,
    /// What is being done with them: what was typed last for it, and when. And whether one that is new is about to be gone to.
    pub(super) errand: Option<(Errand, Option<Step>, Instant)>,
    pub(super) lands: bool,
    /// It leaves to another desktop: it doesn't come back from there.
    pub(super) gone: bool,
    /// Where the pointer was when it came: it chooses nothing until it moves.
    pub(super) still: Option<(f32, f32)>,
    /// It is on a bar, which hears of it.
    pub(super) on_bar: bool,
    /// What the button went down on, and where on the desktop.
    pub(super) pressed: Option<(Spot, (f32, f32))>,
    pub(super) hand: Option<Hand>,
}

/// Where a window is on that bar's monitor.
pub(super) fn home(window: isize, bar: &Bar) -> Option<Shape> {
    let (at, screen) = (wins::place(window)?, bar.screen.rect);
    // (One that fills its monitor from side to side has no corners.)
    let r = if at.left <= screen.left && at.right >= screen.right { 0.0 } else { (OWN * bar.screen.scale).round() };
    Some(Shape { x: (at.left - screen.left) as f32, y: (at.top - screen.top) as f32, w: (at.right - at.left).max(1) as f32, h: (at.bottom - at.top).max(1) as f32, r })
}

impl Open {
    /// Over the windows as they are now, with their pictures on their way. None with no bar to be on.
    pub(super) fn new(windows: Vec<Win>, desks: Desks, trial: bool, room: &mut Room) -> Result<Option<Open>> {
        // (Not for what is hooked: its monitor has a whole bar.)
        // (Nor for the Dock of macOS' look, which stays as it is under the menu bar's: one for each monitor.)
        let hosts: Vec<usize> = (0..crate::acts::hooks::whole(room.bars)).filter(|n| !room.bars[*n].is_dock()).collect();
        let monitors: Vec<isize> = hosts.iter().map(|n| wins::monitor(room.bars[*n].screen.input().0 as isize)).collect();
        // (And its minimised windows are in the Dock.)
        let windows: Vec<Win> = windows.into_iter().filter(|w| !(w.minimized && room.bars.iter().any(Bar::is_menu))).collect();
        let pointed = wins::monitor_pointed();
        let first = monitors.iter().position(|m| *m == pointed).unwrap_or(0);
        let Some(on) = hosts.get(first).map(|n| room.bars[*n].screen.input()) else { return Ok(None) };
        let front = wins::front(|h| windows.iter().any(|w| w.hwnd == h));
        let before = match wins::start_in_front() {
            true => HWND(windows.first().map_or(0, |w| w.hwnd) as _),
            false => hook::front(),
        };
        // Those of a monitor with no bar stay out of it. In the order they are gone through: the pointer's monitor first.
        let on_monitor: Vec<isize> = windows.iter().map(|w| wins::monitor(w.hwnd)).collect();
        let (mut all, mut cards): (Vec<(usize, Shape, &Win)>, Vec<Card>) = Default::default();
        for n in std::iter::once(first).chain((0..monitors.len()).filter(|n| *n != first)) {
            for (w, _) in windows.iter().zip(&on_monitor).filter(|(_, on)| **on == monitors[n]) {
                if let Some(home) = home(w.hwnd, &room.bars[hosts[n]]) {
                    all.push((n, home, w));
                    cards.push(Card { window: w.hwnd, app: w.app.clone(), title: w.title.clone(), name: String::new() });
                }
            }
        }
        let mut tables = Vec::new();
        for (n, host) in hosts.into_iter().enumerate() {
            let free = free(room.bars, host);
            for bar in room.bars.iter_mut().enumerate().filter(|(k, bar)| *k == host || bar.is_dock()).map(|(_, bar)| bar) {
                bar.make_way(room.engine, room.painter)?;
            }
            let on = room.bars[host].screen.input();
            if let Some(kit) = room.on(on) {
                tables.push(Table::new(free, if n == first { edges(desks.all.len(), free, &kit) } else { (kit.px(plan::AIR), kit.px(plan::AIR)) }, &kit)?);
                // (Asked for now, they are here when the titles come.)
                let sizes = [ICON, BIG].map(|v| kit.px(v) as u32);
                for (.., w) in all.iter().filter(|w| w.0 == n) {
                    sizes.iter().take(1 + w.minimized as usize).for_each(|&size| _ = kit.icons.get(&w.app, size));
                }
            }
        }
        let mut made = Vec::with_capacity(all.len());
        for (n, home, w) in all {
            let Some(kit) = room.on(tables[n].on) else { continue };
            // (The front-most came first.)
            made.push(Window::new(w, n, home, &tables[n], false, &kit)?);
        }
        let mut loose = Vec::new();
        for (window, n) in if trial { Vec::new() } else { wins::loose() }.into_iter().filter_map(|w| Some((w, monitors.iter().position(|m| *m == wins::monitor(w))?))) {
            let Some(kit) = room.on(tables[n].on) else { continue };
            if let Some(face) = home(window, kit.bar).and_then(|at| live(window, at, &kit).ok()) {
                tables[n].faces.visual().Children()?.InsertAtTop(face.visual())?;
                face.show(Some(1.0), 0.0, 140)?;
                loose.push(face);
            }
        }
        let mut open = Open { list: List::open(Ask::Next, cards, None, false), windows: made, tables, main: first, strip: None, search: None, none: None, loose, phase: Phase::Coming, fine: false, sent: Instant::now(), front, keyboard: (!trial).then_some((on, before)), desks, errand: None, lands: false, gone: false, still: None, on_bar: false, pressed: None, hand: None };
        if let Some(front) = front {
            open.choose(front);
        }
        open.lend(true, room)?;
        open.lay(room)?;
        Ok(Some(open))
    }

    pub(super) fn lend(&self, on: bool, room: &mut Room) -> Result<()> {
        room.bars.iter_mut().filter(|b| self.tables.iter().any(|t| t.on == b.screen.input())).try_for_each(|bar| {
            bar.screen.hides(on);
            bar.lend(on, false)
        })
    }

    /// On its way out the pointer is everybody's again. (But over a bar that is out of the way, whose windows would be hidden with
    /// what is on them.)
    fn unlock(&self, room: &mut Room) -> Result<()> {
        room.bars.iter_mut().filter(|b| self.tables.iter().any(|t| t.on == b.screen.input())).try_for_each(|bar| bar.lend(bar.out(), false))
    }

    /// Ours has the keyboard from now on.
    pub(super) fn listen(&mut self) {
        if let Some(keyboard) = &mut self.keyboard {
            take_keyboard(keyboard);
        }
    }

    pub(super) fn has_keys(&self, h: HWND) -> bool {
        self.keyboard.is_some_and(|(ours, _)| ours == h)
    }

    /// The keyboard goes back to who had it, if it is still ours.
    pub(super) fn give_back(&self) {
        if let Some(keyboard) = self.keyboard {
            give_keyboard(keyboard);
        }
    }

    pub(super) fn choose(&mut self, window: isize) {
        let n = self.list.cards().position(|card| card.window == window);
        if let Some(n) = n {
            self.list.choose(n);
        }
    }

    pub(super) fn of(&self, window: isize) -> Option<&Window> {
        self.windows.iter().find(|w| w.window == window)
    }

    /// The cells of those that show, in the list's order, on the desktop.
    pub(super) fn cells(&self) -> Vec<Cell> {
        let on_desktop = |w: &Window| {
            let ((x, y), cell) = (self.tables[w.on].corner, w.place.unwrap_or_default().cell);
            Cell { x: cell.x + x, y: cell.y + y, ..cell }
        };
        self.list.cards().map(|card| self.of(card.window).map(on_desktop).unwrap_or_default()).collect()
    }

    /// Each of those that show goes to its place, and the others fade.
    fn lay(&mut self, room: &mut Room) -> Result<()> {
        self.sent = Instant::now();
        for (n, table) in self.tables.iter().enumerate() {
            let Some(mut kit) = room.on(table.on) else { continue };
            let shown: Vec<isize> = self.list.cards().map(|card| card.window).filter(|w| self.windows.iter().any(|x| x.window == *w && x.on == n)).collect();
            let sizes: Vec<(f32, f32)> = shown.iter().filter_map(|w| self.windows.iter().find(|x| x.window == *w)).map(|w| (if w.face.is_some() { w.home.w } else { w.home.w.min((w.home.h * BLANK).round()) }, w.home.h)).collect();
            let scale = kit.bar.screen.scale;
            let places = plan::lay(&sizes, table.room(scale), scale);
            for w in self.windows.iter_mut().filter(|w| w.on == n) {
                let place = shown.iter().position(|x| *x == w.window).map(|k| places[k]);
                w.send(self.list.card(w.window), place, &mut kit)?;
            }
        }
        Ok(())
    }

    /// The titles, icons and everything else.
    pub(super) fn dress(&mut self, room: &mut Room) -> Result<()> {
        if self.phase != Phase::Coming {
            return Ok(());
        }
        self.phase = Phase::Dressed;
        self.names(room)?;
        if !self.list.typed().is_empty() || self.list.cards().len() == 0 {
            self.find(room)?;
        }
        self.mark(STEP, room)
    }

    /// Each that shows and has none yet has its name, and its shadow.
    pub(super) fn names(&mut self, room: &mut Room) -> Result<()> {
        for w in self.windows.iter_mut().filter(|w| w.label.is_none()) {
            let (table, Some(place), Some(card)) = (&self.tables[w.on], w.place, self.list.card(w.window)) else { continue };
            let Some(mut kit) = room.on(table.on) else { continue };
            let label = w.label(card, place, &mut kit)?;
            table.words.visual().Children()?.InsertAtTop(label.way.visual())?;
            w.label = Some(label);
            if let Some(face) = &w.face {
                face.shade(&table.shadow, 200)?;
            }
        }
        Ok(())
    }

    /// ms until that long has gone by since the pictures were last sent somewhere.
    pub(super) fn left(&self, long: Duration) -> Option<u32> {
        long.checked_sub(self.sent.elapsed()).filter(|left| !left.is_zero()).map(|left| left.as_millis() as u32 + 1)
    }

    /// What is still to come, one thing at a time: the desktops and their wallpapers, each picture made for the size it has now, and what the desktops have in
    /// small. How many ms from now the next is to be asked for; none, that was all.
    pub(super) fn finer(&mut self, door: &Door, room: &mut Room) -> Result<Option<u32>> {
        if self.strip.is_none() {
            if let Some(left) = self.left(LANDED) {
                return Ok(Some(left));
            }
            self.find(room)?;
            let on = &self.tables[self.main];
            let monitor = wins::monitor(on.on.0 as isize);
            if let Some(mut kit) = room.on(on.on) {
                let found = (door.look)(&self.desks, monitor, kit.px(plan::PICTURED) as u32);
                self.strip = Some(Strip::new(self.desks.clone(), found, on.free, &mut kit)?);
                self.little(&mut kit)?;
                kit.icons.fetch(crate::icons_came);
            }
            return Ok(Some(NEXT));
        }
        if self.strip.as_ref().is_some_and(Strip::bare) {
            return self.more(room);
        }
        if let Some(left) = self.left(FLIES) {
            return Ok(Some(left));
        }
        if let Some(w) = self.windows.iter_mut().find(|w| !w.fine && w.face.is_some() && w.place.is_some()) {
            w.fine = true;
            if let (Some(face), Some(place), Some(kit)) = (&w.face, w.place, room.on(self.tables[w.on].on)) {
                _ = face.print((place.picture.w, place.picture.h), kit.bar.round(PICTURE), 120); // (its window may have closed this very moment)
            }
            return Ok(Some(NEXT));
        }
        let wait = self.more(room)?;
        self.fine = wait.is_none();
        Ok(wait)
    }

    /// What is still to come into the desktops' cards.
    pub(super) fn more(&mut self, room: &mut Room) -> Result<Option<u32>> {
        let on = &self.tables[self.main];
        match (&mut self.strip, room.on(on.on)) {
            (Some(strip), Some(mut kit)) => strip.more(on.corner, &mut kit),
            _ => Ok(None),
        }
    }

    /// The card of the desktop in use has the windows there are.
    pub(super) fn little(&mut self, kit: &mut Kit) -> Result<()> {
        let Some(strip) = &mut self.strip else { return Ok(()) };
        let here = self.windows.iter().filter(|w| w.on == self.main && !w.minimized);
        let all = here.filter_map(|w| Some(Little { window: w.window, app: self.list.card(w.window)?.app.clone(), at: strip.small(w.home) })).collect();
        strip.fill(strip.desks().all[strip.desks().now].id, all, kit)
    }

    /// The desktops are these now.
    pub(super) fn turn(&mut self, desks: Desks, door: &Door, room: &mut Room) -> Result<()> {
        let on = &mut self.tables[self.main];
        let (Some(strip), Some(mut kit)) = (&mut self.strip, room.on(on.on)) else { return Ok(()) };
        (on.head, on.foot) = edges(desks.all.len(), on.free, &kit);
        // (One more changes nothing in the others.)
        let new = desks.all.len() > strip.desks().all.len();
        let found = if new { None } else { (door.look)(&desks, wins::monitor(on.on.0 as isize), kit.px(plan::PICTURED) as u32) };
        strip.turn(desks, found, on.free, &mut kit)
    }

    /// Those are the windows there are. Whether there were others.
    pub(super) fn has(&mut self, all: Vec<Win>, room: &mut Room) -> Result<bool> {
        let there = |w: isize| all.iter().any(|x| x.hwnd == w);
        let mut other = self.list.keep(there);
        let (stay, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut self.windows).into_iter().partition(|w| there(w.window));
        self.windows = stay;
        for w in gone {
            w.fade(0.0)?;
            if let Some(bar) = room.bars.first_mut() {
                bar.bin(w);
            }
        }
        for w in all.iter().filter(|w| self.of(w.hwnd).is_none()).collect::<Vec<_>>() {
            let monitor = wins::monitor(w.hwnd);
            let Some(n) = self.tables.iter().position(|t| wins::monitor(t.on.0 as isize) == monitor) else { continue };
            let Some(kit) = room.on(self.tables[n].on) else { continue };
            let Some(home) = home(w.hwnd, kit.bar) else { continue };
            self.windows.push(Window::new(w, n, home, &self.tables[n], true, &kit)?);
            self.list.add([Card { window: w.hwnd, app: w.app.clone(), title: w.title.clone(), name: String::new() }]);
            other = true;
        }
        if other {
            if let Some(mut kit) = room.on(self.tables[self.main].on) {
                self.little(&mut kit)?;
            }
            room.icons.fetch(crate::icons_came);
        }
        Ok(other)
    }

    /// Something is being done with the desktops: until it is done nothing else is.
    pub(super) fn busy(&self) -> bool {
        self.errand.is_some() || self.lands || self.hand.as_ref().is_some_and(|hand| !matches!(hand.goes, Goes::Held))
    }

    // ---- A window in the hand

    /// The user takes that window, by that point of the desktop: over all there is, with no name. False if it is on its way somewhere.
    pub(super) fn lift(&mut self, window: isize, from: (f32, f32), room: &mut Room) -> Result<bool> {
        self.dress(room)?;
        self.pressed = None;
        let Some(w) = self.of(window) else { return Ok(false) };
        let (table, Some(place), Some(flight)) = (&self.tables[w.on], w.place, w.flight()) else { return Ok(false) };
        let Some(kit) = room.on(table.on) else { return Ok(false) };
        let (p, at) = (place.picture, (from.0 - table.corner.0, from.1 - table.corner.1));
        let grip = (((at.0 - p.x) / p.w).clamp(0.0, 1.0), ((at.1 - p.y) / p.h).clamp(0.0, 1.0));
        flight.visual().Parent()?.Children()?.Remove(flight.visual())?;
        kit.bar.screen.over(flight.visual())?;
        if let (Some(_), Some(label)) = (&w.face, &w.label) {
            label.way.show(None, 0.0, 120)?;
        }
        table.mark.show(0.0, 100)?;
        table.cross.fade(0.0)?;
        self.hand = Some(Hand { window, grip, goes: Goes::Held });
        Ok(true)
    }

    /// What is in the hand is under the pointer: small, and over a desktop's card as small as it would be there.
    pub(super) fn haul(&mut self, (x, y): (f32, f32), room: &mut Room) -> Result<()> {
        let chip = self.aimed(self.card_at((x, y), room));
        if let (Some(strip), Some(kit)) = (&mut self.strip, room.on(self.tables[self.main].on)) {
            strip.aim(chip, &kit)?;
        }
        let Some((w, grip)) = self.hand.as_ref().and_then(|hand| Some((self.of(hand.window)?, hand.grip))) else { return Ok(()) };
        let (table, Some(place), Some(strip)) = (&self.tables[w.on], w.place, &self.strip) else { return Ok(()) };
        let Some(kit) = room.on(table.on) else { return Ok(()) };
        let p = place.picture;
        let wide = match chip {
            Some(chip) => strip.inside(chip, w.home).w,
            None => (strip.picture().w * IN_HAND).min(p.w),
        };
        let (wide, high) = (wide, p.h * wide / p.w);
        w.fly(Shape { x: x - table.corner.0 - grip.0 * wide, y: y - table.corner.1 - grip.1 * high, w: wide, h: high, r: 0.0 }, &kit, HELD)
    }

    /// The card at that point of the desktop.
    pub(super) fn card_at(&self, (x, y): (f32, f32), room: &mut Room) -> Option<Chip> {
        let table = &self.tables[self.main];
        let kit = room.on(table.on)?;
        self.strip.as_ref()?.spot(x - table.corner.0, y - table.corner.1, &kit)?
    }

    /// The same if a window can go there: not to the desktop it is on.
    pub(super) fn aimed(&self, chip: Option<Chip>) -> Option<Chip> {
        let now = self.strip.as_ref()?.desks().now;
        match chip? {
            Chip::Desk(n) | Chip::Close(n) => (n != now).then_some(Chip::Desk(n)),
            Chip::New => Some(Chip::New),
        }
    }

    /// What was in the hand goes to its place in that card, and into it.
    pub(super) fn drop_into(&self, chip: Chip) -> Result<()> {
        let Some(w) = self.hand.as_ref().and_then(|hand| self.of(hand.window)) else { return Ok(()) };
        let (Some(strip), Some(flight)) = (&self.strip, w.flight()) else { return Ok(()) };
        let ((x, y), main) = (self.tables[w.on].corner, self.tables[self.main].corner);
        let at = strip.inside(chip, w.home);
        flight.show(None, 0.0, LANDS.into())?;
        if w.face.is_none() {
            return Ok(()); // (a minimised one has no place there)
        }
        flight.go(Shape { x: at.x + main.0 - x, y: at.y + main.1 - y, ..at }, Swing::like(TRAVEL))
    }

    /// That window is of another desktop now: nothing goes back to it here, or one would be taken there.
    pub(super) fn forget(&mut self, window: isize) {
        if let Some((_, before)) = self.keyboard.as_mut().filter(|(_, before)| before.0 as isize == window) {
            *before = unsafe { GetShellWindow() };
        }
        self.front = self.front.filter(|front| *front != window);
    }

    /// That window is in that desktop's card.
    pub(super) fn hands(&mut self, window: isize, to: Id, room: &mut Room) -> Result<()> {
        let app = self.list.card(window).map(|card| card.app.clone());
        let Some(w) = self.windows.iter().find(|w| w.window == window && w.on == self.main && !w.minimized) else { return Ok(()) };
        if let (Some(strip), Some(app), Some(mut kit)) = (&mut self.strip, app, room.on(self.tables[self.main].on)) {
            let at = strip.small(w.home);
            strip.take(to, Little { window, app, at }, &mut kit)?;
        }
        Ok(())
    }

    /// Nothing is in the hand: what was is among the others again, wherever it is now.
    pub(super) fn put_down(&mut self, room: &mut Room) -> Result<()> {
        let Some(hand) = self.hand.take() else { return Ok(()) };
        unsafe { _ = ReleaseCapture() };
        if let (Some(strip), Some(kit)) = (&mut self.strip, room.on(self.tables[self.main].on)) {
            strip.aim(None, &kit)?;
        }
        let Some(w) = self.of(hand.window) else { return Ok(()) };
        let (table, Some(flight)) = (&self.tables[w.on], w.flight()) else { return Ok(()) };
        flight.visual().Parent()?.Children()?.Remove(flight.visual())?;
        let layer = if w.face.is_some() { &table.faces } else { &table.words };
        layer.visual().Children()?.InsertAtTop(flight.visual())?;
        flight.show(None, 1.0, 160)?;
        w.label.as_ref().map_or(Ok(()), |label| label.way.show(None, 1.0, 160))
    }

    /// The light is under that desktop's card, or under none, if it is that monitor that has them.
    pub(super) fn light(&mut self, on: HWND, chip: Option<Chip>, room: &mut Room) -> Result<()> {
        match (&mut self.strip, room.on(on)) {
            (Some(strip), Some(kit)) if self.tables[self.main].on == on => strip.light(chip, &kit),
            _ => Ok(()),
        }
    }

    /// It fades where it is, for these windows are of a desktop that is left.
    pub(super) fn depart(&mut self, room: &mut Room) -> Result<()> {
        self.put_down(room)?;
        self.unlock(room)?;
        (self.phase, self.gone) = (Phase::Going, true);
        self.windows.iter_mut().try_for_each(|w| w.fade(0.0).map(|_| w.place = None))?;
        self.bare(room)?;
        self.tables.iter().try_for_each(|t| t.behind(CLEAR, 0.0))?;
        // (Nobody gets the keyboard back: a window of this desktop would bring us back to it.)
        if let Some((_, before)) = &mut self.keyboard {
            *before = unsafe { GetShellWindow() };
        }
        Ok(())
    }

    /// What is typed; and that there is nothing to choose.
    pub(super) fn find(&mut self, room: &mut Room) -> Result<()> {
        let (typed, any, on) = (self.list.typed(), self.list.cards().len() > 0, &self.tables[self.main]);
        let Some(kit) = room.on(on.on) else { return Ok(()) };
        if any && !on.mac || !typed.is_empty() {
            if self.search.is_none() {
                self.search = Some(Search::new(on.free, if on.mac { on.head - kit.px(plan::AIR - 8.0) } else { kit.px(ABOVE) }, &kit)?);
            }
            if let Some(search) = &mut self.search {
                search.field.write(typed, 0.0, &kit)?;
            }
        } else if let Some(gone) = self.search.take() {
            gone.glass.fade(0.0)?;
            kit.bar.bin(gone);
        }
        let says = match (any, typed.is_empty()) {
            (true, _) => None,
            (_, true) => Some(("\u{E7C4}", crate::say("No open windows", "No hay ventanas abiertas"), crate::say("What you open on this desktop will be here.", "Aquí estará lo que abras en este escritorio."))),
            _ => Some(("\u{E721}", crate::say("No window has that name", "Ninguna ventana se llama así"), crate::say("Titles and apps are looked through.", "Se busca en los títulos y en las aplicaciones."))),
        };
        // (What it says changes with whether something is typed: told anew.)
        if self.none.as_ref().map(|none| none.what) != says.map(|says| says.1) {
            if let Some(gone) = self.none.take() {
                gone.glass.fade(0.0)?;
                kit.bar.bin(gone);
            }
            if let Some((sign, what, besides)) = says {
                self.none = Some(Said::new(sign, what, besides, on.room(kit.bar.screen.scale), &kit)?);
            }
        }
        Ok(())
    }

    /// What shows is other than it was: all in its place, and marked.
    pub(super) fn settled(&mut self, room: &mut Room) -> Result<()> {
        self.dress(room)?;
        self.lay(room)?;
        self.names(room)?;
        self.find(room)?;
        (self.still, self.pressed) = (None, None); // (what came under the pointer now was not chosen with it)
        self.mark(TRAVEL, room)
    }

    /// The one chosen is marked, on whatever monitor it is. The mark goes to it on those springs: the windows' own, if these move too.
    pub(super) fn mark(&mut self, swing: (f32, f32), room: &mut Room) -> Result<()> {
        self.dress(room)?;
        let chosen = self.list.chosen().and_then(|card| self.of(card.window)).and_then(|w| Some((w.on, w.place?)));
        for (n, table) in self.tables.iter().enumerate() {
            let (Some(kit), here) = (room.on(table.on), chosen.filter(|c| c.0 == n)) else { continue };
            let Some((_, place)) = here else {
                table.mark.show(0.0, 100)?;
                table.cross.fade(0.0)?;
                continue;
            };
            let around = |p: Cell, by: f32| Shape { x: p.x - by, y: p.y - by, w: p.w + 2.0 * by, h: p.h + 2.0 * by, r: kit.bar.round(PICTURE) + by };
            let (at, cross) = (if table.mac { around(place.picture, kit.px(OUT)) } else { shape(place.cell, kit.bar.round(ROUND)) }, cross_at(place, &kit));
            if table.mark.seen() == 0.0 {
                table.mark.put(at)?;
                table.cross.put(cross.x, cross.y)?;
            } else {
                table.mark.go_as(at, Swing::like(swing))?;
                table.cross.slide_as(cross.x, cross.y, Swing::like(swing))?;
            }
            table.mark.show(1.0, 120)?;
            table.cross.fade(if table.mac { 0.0 } else { 1.0 })?;
        }
        let chosen = self.list.chosen().map(|card| card.window);
        self.windows.iter().filter(|w| self.tables[w.on].mac && w.place.is_some()).try_for_each(|w| w.told(chosen == Some(w.window)))
    }

    /// What is at that point of table `t`.
    pub(super) fn spot(&self, t: usize, x: f32, y: f32, room: &mut Room) -> Spot {
        let Some(kit) = room.on(self.tables[t].on) else { return Spot::Nothing };
        if t == self.main {
            if let Some(chip) = self.strip.as_ref().and_then(|strip| strip.spot(x, y, &kit)) {
                return chip.map_or(Spot::Glass, Spot::Chip);
            }
            if [self.search.as_ref().map(|s| &s.glass), self.none.as_ref().map(|n| &n.glass)].into_iter().flatten().any(|glass| glass.to().has(x, y)) {
                return Spot::Glass;
            }
        }
        // (The X first: it may be over the edge of its cell.)
        let marked = self.list.chosen().and_then(|card| self.of(card.window)).filter(|w| w.on == t && !self.tables[t].mac);
        if let Some((w, place)) = marked.and_then(|w| Some((w, w.place?)))
            && cross_at(place, &kit).has(x, y)
        {
            return Spot::Cross(w.window);
        }
        let over = |w: &&Window| w.on == t && w.place.is_some_and(|p| shape(p.cell, 0.0).has(x, y));
        self.windows.iter().find(over).map_or(Spot::Nothing, |w| Spot::Window(w.window))
    }

    pub(super) fn behind(&self, on: bool) -> Result<()> {
        self.tables.iter().try_for_each(|t| t.behind(if on { 0 } else { CLEAR }, if on { 1.0 } else { 0.0 }))
    }

    /// What there is besides the windows goes, or is back.
    pub(super) fn besides(&self, on: bool, room: &mut Room) -> Result<()> {
        let Some(kit) = room.on(self.tables[self.main].on) else { return Ok(()) };
        self.strip.as_ref().map_or(Ok(()), |strip| strip.show(on, &kit))?;
        [self.search.as_ref().map(|s| &s.glass), self.none.as_ref().map(|n| &n.glass)].into_iter().flatten().try_for_each(|glass| show(glass, on, &kit))
    }

    /// Nothing but the pictures is left.
    pub(super) fn bare(&mut self, room: &mut Room) -> Result<()> {
        for table in &self.tables {
            table.mark.show(0.0, 90)?;
            table.cross.fade(0.0)?;
        }
        self.besides(false, room)?;
        self.windows.iter().filter_map(|w| w.label.as_ref()).try_for_each(|label| label.way.show(None, 0.0, 100))
    }

    /// Every picture goes back over its window, `to` on top, and then what hides these clears.
    pub(super) fn leave(&mut self, to: Option<isize>, room: &mut Room) -> Result<()> {
        self.put_down(room)?;
        (self.phase, self.errand, self.lands) = (Phase::Going, None, false);
        self.unlock(room)?;
        self.bare(room)?;
        for w in &mut self.windows {
            let was = w.place.take();
            let Some(face) = &w.face else {
                // One with no picture that is gone to grows a little on its way out; Windows brings it.
                if let Some((plate, place)) = w.label.as_ref().and_then(|l| Some((&l.plate.as_ref()?.0, was?))).filter(|_| to == Some(w.window)) {
                    let (at, by) = (plate.to(), (place.picture.w * 0.03).round());
                    plate.go_as(Shape { x: at.x - by, y: at.y - by, w: at.w + 2.0 * by, h: at.h + 2.0 * by, r: at.r }, Swing::like(TRAVEL))?;
                }
                continue;
            };
            // (It may have been moved meanwhile.)
            let table = &self.tables[w.on];
            if let Some(bar) = room.bars.iter().find(|b| b.screen.input() == table.on) {
                w.home = home(w.window, bar).filter(|_| !w.minimized).unwrap_or(w.home);
            }
            if to == Some(w.window) {
                let faces = table.faces.visual().Children()?;
                faces.Remove(face.visual())?;
                faces.InsertAtTop(face.visual())?;
            }
            face.whole(90)?;
            w.fine = false;
            face.go(w.home, Swing::like(TRAVEL))?;
            if was.is_none() {
                face.show(None, 1.0, 120)?;
            }
        }
        self.behind(false)
    }
}
