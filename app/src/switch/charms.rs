//! The charms (Win+C, `charms`): a bar that comes in from the right edge of the pointer's monitor with Search, Start, Devices and
//! Settings, as Windows 8 had. Win+C again, Esc or a click anywhere else puts it away.
//!
//! In our own looks it is a glass beside the edge. In the looks of an older Windows it is as it was there: a black strip as high as the
//! screen and, at the other end, the time and the day.
//!
//! It has the keyboard while it is there, as the task view has, and is made of the switcher's things. Put away, nothing of it is left.
use super::*;
use lumbak_core::edge::Edge;
use lumbak_platform::flyouts;

/// How it comes and goes.
const COMES: (f32, f32) = (0.95, 0.045);
const GOES: (f32, f32) = (1.0, 0.035);
/// ms it has to be gone.
const GONE: u32 = 240;
/// ms from one of its things to the next, as they come; and from how far.
const TURNS: u32 = 18;
const FROM: f32 = 22.0;
/// The strip, and how much of the light there is on what is under the pointer.
const STRIP: Color = Color { A: 255, R: 17, G: 17, B: 17 };
const LIT: u8 = 30;
/// From our glass to the edge.
const APART: f32 = 12.0;
/// The clock's box: from the corner to it, around its words, and between the time and the day.
const CLOCK: f32 = 50.0;
const AROUND: (f32, f32) = (28.0, 16.0);
const BESIDE: f32 = 24.0;

/// Its sizes, px at 100 %: how wide it is, how high each thing is, its sign, its name, from one to the other, and what is over the first and
/// under the last.
struct Sizes {
    wide: f32,
    high: f32,
    sign: f32,
    name: f32,
    between: f32,
    ends: f32,
}

const OURS: Sizes = Sizes { wide: 96.0, high: 88.0, sign: 24.0, name: 12.0, between: 10.0, ends: 8.0 };
const EIGHTS: Sizes = Sizes { wide: 86.0, high: 100.0, sign: 36.0, name: 12.0, between: 10.0, ends: 0.0 };

#[derive(Clone, Copy, Debug, PartialEq)]
enum Charm {
    Search,
    Start,
    Devices,
    Settings,
}

const ALL: [Charm; 4] = [Charm::Search, Charm::Start, Charm::Devices, Charm::Settings];

impl Charm {
    fn sign(self) -> &'static str {
        match self {
            Charm::Search => "\u{E721}",
            // (Drawn: Windows' font has no sign of it.)
            Charm::Start => "",
            Charm::Devices => "\u{E772}",
            Charm::Settings => "\u{E713}",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Charm::Search => crate::say("Search", "Buscar"),
            Charm::Start => crate::say("Start", "Inicio"),
            Charm::Devices => crate::say("Devices", "Dispositivos"),
            Charm::Settings => crate::say("Settings", "Configuración"),
        }
    }
}

struct Open {
    /// The bar whose monitor it is on, by its window.
    on: HWND,
    keyboard: Option<(HWND, HWND)>,
    glass: Glass,
    /// Where it stands, and where it comes from.
    at: Shape,
    away: Shape,
    /// Each thing's, in the glass; and how high the first one starts.
    items: Vec<Surface>,
    cell: Shape,
    mark: Plate,
    /// The time and the day, in the looks that have them.
    clock: Option<(Glass, Surface)>,
    chosen: Option<usize>,
    pressed: Option<usize>,
    /// Where the pointer was when it came: it chooses nothing until it moves.
    still: Option<(f32, f32)>,
    going: bool,
}

pub struct Charms {
    open: Option<Open>,
    /// It is gone when this rings; 0 with nothing to wait for.
    pub timer: usize,
    /// Nothing is opened and the keyboard is left alone: it is said on stderr.
    trial: bool,
    /// Start is lumbak's.
    own_start: bool,
}

fn within(s: Shape, x: f32, y: f32) -> bool {
    x >= s.x && x < s.x + s.w && y >= s.y && y < s.y + s.h
}

impl Charms {
    pub fn new(trial: bool) -> Self {
        Charms { open: None, timer: 0, trial, own_start: false }
    }

    /// It is there, and not on its way out.
    pub fn shows(&self) -> bool {
        self.open.as_ref().is_some_and(|o| !o.going)
    }

    fn wait(&mut self, ms: u32) {
        unsafe {
            if self.timer != 0 {
                _ = KillTimer(None, self.timer);
            }
            self.timer = if ms == 0 { 0 } else { SetTimer(None, 0, ms, None) };
        }
    }

    /// Win+C: it comes, or it goes; and one that is going comes back from where it is, if it is on the monitor the pointer is on.
    pub fn turn(&mut self, own_start: bool, room: &mut Room) -> Result<()> {
        if self.shows() {
            return self.close(room);
        }
        self.own_start = own_start;
        let pointed = wins::monitor_pointed();
        let Some(on) = room.bars.iter().find(|b| wins::monitor(b.screen.input().0 as isize) == pointed).or(room.bars.first()).map(|b| b.screen.input()) else { return Ok(()) };
        if self.open.as_ref().is_some_and(|open| open.on != on) {
            self.end(room)?;
        }
        self.wait(0);
        let Some(mut kit) = room.on(on) else { return Ok(()) };
        let mut open = match self.open.take() {
            Some(open) => open,
            None => {
                kit.bar.make_way(kit.engine, kit.painter)?;
                Open::new(on, self.trial, &mut kit)?
            }
        };
        open.come(true)?;
        if !self.trial {
            open.keyboard.get_or_insert_with(|| (on, hook::front()));
        }
        kit.bar.lend(true, false)?;
        if let Some(keyboard) = &mut open.keyboard {
            take_keyboard(keyboard);
        }
        self.open = Some(open);
        Ok(())
    }

    /// Its timer rang: nothing is seen of it any more.
    pub fn end(&mut self, room: &mut Room) -> Result<()> {
        self.wait(0);
        let Some(open) = self.open.take() else { return Ok(()) };
        // (What was opened didn't take it.)
        if let Some(keyboard) = open.keyboard {
            give_keyboard(keyboard);
        }
        if let Some(kit) = room.on(open.on) {
            if !open.going || kit.bar.out() {
                kit.bar.lend(false, false)?;
            }
            kit.bar.bin(open);
        }
        Ok(())
    }

    /// It goes; whoever is opened now will have the keyboard, or who had it when it is gone.
    fn leave(&mut self, room: &mut Room) -> Result<()> {
        let Some(open) = self.open.as_mut().filter(|o| !o.going) else { return Ok(()) };
        open.come(false)?;
        // On its way out the pointer is everybody's again. (But over a bar that is out of the way, whose windows would be hidden with it.)
        if let Some(kit) = room.on(open.on) {
            kit.bar.lend(kit.bar.out(), false)?;
        }
        self.wait(GONE);
        Ok(())
    }

    /// Put it away: whoever had the keyboard has it.
    pub fn close(&mut self, room: &mut Room) -> Result<()> {
        // (Once: when it is gone, the same window may have it for the Start menu it opened.)
        if let Some(keyboard) = self.open.as_mut().filter(|o| !o.going).and_then(|o| o.keyboard.take()) {
            give_keyboard(keyboard);
        }
        self.leave(room)
    }

    /// The same at once: the monitors are others.
    pub fn cut(&mut self, room: &mut Room) -> Result<()> {
        self.close(room)?;
        self.end(room)
    }

    fn pick(&mut self, n: usize, room: &mut Room) -> Result<()> {
        let charm = ALL[n];
        if self.trial {
            eprintln!("would open: {charm:?}");
            return self.close(room);
        }
        match charm {
            // (Typed in lumbak's Start, or as Start comes: it searches.)
            Charm::Search | Charm::Start => {
                self.close(room)?;
                match (self.own_start, charm) {
                    (true, _) => crate::post(crate::WM_START),
                    (_, Charm::Search) => flyouts::search(),
                    _ => flyouts::start(),
                }
                Ok(())
            }
            Charm::Devices | Charm::Settings => {
                wins::launch(if charm == Charm::Devices { "ms-settings:connecteddevices" } else { "ms-settings:" });
                self.leave(room)
            }
        }
    }

    /// While it shows, what happens on its monitor is for it, but on the bar. False: not its business.
    pub fn point(&mut self, e: &Event, room: &mut Room) -> Result<bool> {
        let Some(open) = self.open.as_mut().filter(|o| !o.going) else { return Ok(false) };
        let has_keys = |h: HWND| open.keyboard.is_some_and(|(ours, _)| ours == h);
        let (h, x, y) = match *e {
            Event::Key(h, vk) if has_keys(h) => {
                let last = ALL.len() - 1;
                match vk {
                    0x1B => self.close(room)?,
                    0x26 => open.choose(Some(open.chosen.map_or(last, |n| n.checked_sub(1).unwrap_or(last))))?,
                    0x28 | 0x09 => open.choose(Some(open.chosen.map_or(0, |n| if n == last { 0 } else { n + 1 })))?,
                    0x0D | 0x20 => {
                        if let Some(n) = open.chosen {
                            self.pick(n, room)?;
                        }
                    }
                    _ => {}
                }
                return Ok(true);
            }
            Event::Char(h, _) if has_keys(h) => return Ok(true),
            // Somebody else has it: another window, the lock screen, a UAC prompt. It is theirs.
            Event::Away(h) if has_keys(h) => return self.leave(room).map(|_| true),
            Event::Out(h) if h == open.on => return open.choose(None).map(|_| false),
            Event::Wheel(h, ..) | Event::Sideways(h, ..) => return Ok(h == open.on),
            Event::Move(h, x, y) | Event::Press(h, x, y) | Event::Click(h, x, y) | Event::Middle(h, x, y) | Event::Menu(h, x, y) => (h, x, y),
            _ => return Ok(false),
        };
        let presses = matches!(e, Event::Press(..) | Event::Middle(..) | Event::Menu(..));
        if h != open.on {
            if presses {
                self.close(room)?;
            }
            return Ok(false);
        }
        if !within(open.at, x, y) {
            open.choose(None)?;
            // (A click on the bar is the bar's too.)
            let on_bar = room.on(h).is_some_and(|kit| !within(kit.bar.leaves(), x, y));
            if presses {
                self.close(room)?;
            }
            return Ok(!on_bar);
        }
        let on = open.item(x, y);
        match e {
            Event::Move(..) if *open.still.get_or_insert((x, y)) != (x, y) => open.choose(on)?,
            Event::Press(..) => open.pressed = on,
            Event::Click(..) => {
                if let Some(n) = open.pressed.take().filter(|n| on == Some(*n)) {
                    self.pick(n, room)?;
                }
            }
            _ => {}
        }
        Ok(true)
    }
}

impl Open {
    fn new(on: HWND, trial: bool, kit: &mut Kit) -> Result<Open> {
        let (painter, flat) = (kit.painter, kit.bar.flat());
        let sizes = if flat { EIGHTS } else { OURS };
        let name = Text::new(painter, sizes.name * kit.bar.screen.scale, 400, WHITE)?;
        let sign = Text::glyphs(painter, sizes.sign * kit.bar.screen.scale, WHITE)?;
        let mut wide = kit.px(sizes.wide);
        for charm in ALL {
            wide = wide.max(name.measure(charm.name())?.0 + kit.px(20.0));
        }
        let (high, all) = (kit.px(sizes.high), kit.bar.screen.size());
        let whole = high * ALL.len() as f32 + 2.0 * kit.px(sizes.ends);
        let free = kit.bar.leaves();
        let at = if flat {
            Shape { x: all.0 - wide, y: 0.0, w: wide, h: all.1, r: 0.0 }
        } else {
            Shape { x: free.x + free.w - wide - kit.px(APART), y: free.y + ((free.h - whole) / 2.0).round(), w: wide, h: whole, r: kit.bar.curved(24.0) }
        };
        // (From out of the screen; but with a bar at that edge, only from a little nearer to it.)
        let away = Shape { x: if free.x + free.w < all.0 { at.x + kit.px(APART) } else { all.0 + kit.px(APART) }, ..at };
        let glass = Self::pane(away, if flat { None } else { Some(PANE) }, kit)?;
        let mark = Plate::new(painter, Shape { x: 0.0, y: 0.0, w: 1.0, h: 1.0, r: 0.0 }, Color { A: LIT, ..WHITE })?.hidden()?;
        glass.hold(mark.visual())?;
        let cell = Shape { x: 0.0, y: ((at.h - high * ALL.len() as f32) / 2.0).round(), w: wide, h: high, r: 0.0 };
        let sh = sign.measure(Charm::Settings.sign())?.1;
        let mut items = Vec::with_capacity(ALL.len());
        for (n, charm) in ALL.into_iter().enumerate() {
            let item = Surface::new(painter, wide as u32, high as u32)?;
            let ((sw, _), (nw, nh)) = (sign.measure(charm.sign())?, name.measure(charm.name())?);
            let top = ((high - sh - kit.px(sizes.between) - nh) / 2.0).round();
            let (side, gap) = (((sizes.sign * 0.9 - 2.0) / 2.0 * kit.bar.screen.scale).round(), kit.px(2.0));
            let (left, tint) = (((wide - 2.0 * side - gap) / 2.0).round(), kit.bar.accent(true));
            item.paint(|dc| {
                if charm == Charm::Start {
                    for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                        fill(dc, Shape { x: left + x * (side + gap), y: top + ((sh - 2.0 * side - gap) / 2.0).round() + y * (side + gap), w: side, h: side, r: kit.bar.curved(2.0) }, tint)?;
                    }
                } else {
                    sign.draw(dc, charm.sign(), ((wide - sw) / 2.0).round(), top, f32::MAX)?;
                }
                name.draw(dc, charm.name(), ((wide - nw) / 2.0).round(), top + sh + kit.px(sizes.between), f32::MAX)
            })?;
            item.place(0.0, cell.y + n as f32 * high)?;
            glass.hold(item.visual())?;
            items.push(item);
        }
        let clock = if flat { Some(Self::clock(free, kit)?) } else { None };
        let keyboard = (!trial).then(|| (on, hook::front()));
        Ok(Open { on, keyboard, glass, at, away, items, cell, mark, clock, chosen: None, pressed: None, still: None, going: true })
    }

    /// One of its two grounds: a glass of ours, or black with nothing seen through.
    fn pane(at: Shape, tint: Option<Color>, kit: &Kit) -> Result<Glass> {
        let screen = &kit.bar.screen;
        let mut glass = match tint {
            Some(tint) => Glass::new(kit.engine, screen, at, tint)?,
            None => Glass::clear(kit.engine, screen, at, STRIP)?,
        };
        glass.edge = Edge::Bottom;
        if tint.is_some() {
            glass.look(screen, kit.bar.look)?;
        }
        Ok(glass)
    }

    /// The time, and the day beside it.
    // ponytail: as it was when it came. It is there for some seconds; painted again by the minute if it ever stays.
    fn clock(free: Shape, kit: &Kit) -> Result<(Glass, Surface)> {
        let light = |size: f32| Text::named(kit.painter, "Segoe UI Light", size * kit.bar.screen.scale, 300, WHITE);
        let (big, small, time, day) = (light(64.0)?, light(24.0)?, crate::lang::time(None, false), crate::today());
        let ((tw, th), (dw, dh), around) = (big.measure(&time)?, small.measure(&day)?, (kit.px(AROUND.0), kit.px(AROUND.1)));
        let (w, h) = (tw + kit.px(BESIDE) + dw + 2.0 * around.0, th + 2.0 * around.1);
        let glass = Self::pane(Shape { x: free.x + kit.px(CLOCK), y: free.y + free.h - kit.px(CLOCK) - h, w, h, r: 0.0 }, None, kit)?;
        let words = Surface::new(kit.painter, w as u32, h as u32)?;
        words.paint(|dc| {
            big.draw(dc, &time, around.0, around.1, f32::MAX)?;
            small.draw(dc, &day, around.0 + tw + kit.px(BESIDE), ((h - dh) / 2.0).round(), f32::MAX)
        })?;
        glass.hold(words.visual())?;
        glass.appear()?;
        Ok((glass, words))
    }

    /// It comes, from wherever it is, or it goes.
    fn come(&mut self, on: bool) -> Result<()> {
        self.going = !on;
        (self.pressed, self.still) = (None, None);
        self.choose(None)?;
        if on {
            for (n, item) in self.items.iter().enumerate() {
                item.enter_after(TURNS * n as u32, FROM, 0.0)?;
            }
        }
        // (With a bar at that edge it doesn't go out of what is seen.)
        self.glass.fade(if on { 1.0 } else { 0.0 })?;
        self.glass.go_as(if on { self.at } else { self.away }, Swing::like(if on { COMES } else { GOES }))?;
        self.clock.as_ref().map_or(Ok(()), |(glass, _)| glass.fade(if on { 1.0 } else { 0.0 }))
    }

    fn item(&self, x: f32, y: f32) -> Option<usize> {
        let (x, y) = (x - self.at.x, y - self.at.y);
        (0..ALL.len()).find(|n| within(Shape { y: self.cell.y + *n as f32 * self.cell.h, ..self.cell }, x, y))
    }

    /// The light goes to that one, or away.
    fn choose(&mut self, to: Option<usize>) -> Result<()> {
        let was = std::mem::replace(&mut self.chosen, to);
        if was == to {
            return Ok(());
        }
        let Some(n) = to else { return self.mark.fade(0.0) };
        // (In from the glass's sides where its corners are round.)
        let by = if self.at.r > 0.0 { (self.cell.h * 0.07).round() } else { 0.0 };
        let at = Shape { x: by, y: self.cell.y + n as f32 * self.cell.h + (by / 2.0).round(), w: self.cell.w - 2.0 * by, h: self.cell.h - by, r: (self.at.r - by).max(0.0) };
        if was.is_none() {
            self.mark.put(at)?;
            return self.mark.fade(1.0);
        }
        self.mark.go_as(at, Swing::like(super::STEP))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_compose::{Screen, Sound};

    struct Desk {
        engine: Engine,
        painter: Painter,
        bars: Vec<Bar>,
        icons: Icons,
        charms: Charms,
    }

    impl Desk {
        fn new(look: Look, bar_at: Edge) -> Result<Desk> {
            let engine = Engine::new()?;
            let painter = Painter::new(&engine)?;
            painter.recolour(crate::accent::all().map(crate::accent::colour))?;
            let mut screen = Screen::unseen(&engine, 1920, 1080, 1.0)?;
            screen.edge = bar_at;
            let bars = vec![Bar::new(&engine, &painter, &Sound::new(&painter)?, screen, 10.0, &Settings { look, position: bar_at, ..Settings::default() })?];
            Ok(Desk { engine, painter, bars, icons: Icons::new(), charms: Charms::new(true) })
        }

        fn with<T>(&mut self, act: impl FnOnce(&mut Charms, &mut Room) -> Result<T>) -> Result<T> {
            act(&mut self.charms, &mut Room { engine: &self.engine, painter: &self.painter, bars: &mut self.bars, icons: &mut self.icons })
        }

        fn turn(&mut self) -> Result<()> {
            self.with(|charms, room| charms.turn(true, room))
        }

        fn event(&mut self, e: impl Fn(HWND) -> Event) -> Result<bool> {
            let on = self.bars[0].screen.input();
            self.with(|charms, room| charms.point(&e(on), room))
        }

        fn now(&self) -> &Open {
            self.charms.open.as_ref().expect("open")
        }
    }

    /// In our looks beside the edge and clear of the bar; in Windows' as high as the screen, with its clock.
    #[test]
    fn it_stands_at_the_right_edge() -> Result<()> {
        for (look, bar_at) in [(Look::Islands, Edge::Bottom), (Look::Islands, Edge::Right), (Look::Base, Edge::Top), (Look::Windows81, Edge::Bottom), (Look::WindowsVista, Edge::Bottom)] {
            let mut desk = Desk::new(look, bar_at)?;
            desk.turn()?;
            let (at, free) = (desk.now().at, desk.bars[0].leaves());
            if look.flat() {
                assert_eq!((at.x + at.w, at.y, at.h, at.r), (1920.0, 0.0, 1080.0, 0.0), "{look:?}");
            } else {
                assert!(at.x + at.w < free.x + free.w && at.y > free.y && at.y + at.h < free.y + free.h && at.x > 1700.0, "{look:?} {bar_at:?}: {at:?} in {free:?}");
            }
            assert_eq!(desk.now().clock.is_some(), look.flat());
        }
        Ok(())
    }

    #[test]
    fn the_same_key_brings_it_and_takes_it_away() -> Result<()> {
        let mut desk = Desk::new(Look::Islands, Edge::Bottom)?;
        desk.turn()?;
        assert!(desk.charms.shows() && desk.charms.timer == 0);
        desk.turn()?;
        assert!(!desk.charms.shows() && desk.charms.timer != 0);
        // Halfway out it is the same one that comes back.
        desk.turn()?;
        assert!(desk.charms.shows() && desk.charms.timer == 0);
        desk.turn()?;
        desk.with(|charms, room| charms.end(room))?;
        assert!(desk.charms.open.is_none() && desk.charms.timer == 0);
        // Put away it hears of nothing.
        assert!(!desk.event(|on| Event::Press(on, 5.0, 5.0))?);
        Ok(())
    }

    #[test]
    fn a_click_takes_what_it_went_down_on_and_one_beside_it_puts_it_away() -> Result<()> {
        let mut desk = Desk::new(Look::Islands, Edge::Bottom)?;
        desk.turn()?;
        let (at, cell) = (desk.now().at, desk.now().cell);
        let middle = |n: usize| (at.x + at.w / 2.0, at.y + cell.y + (n as f32 + 0.5) * cell.h);
        let ((x, y), (ox, oy)) = (middle(2), middle(3));
        // Where the pointer was when it came it chooses nothing.
        desk.event(|on| Event::Move(on, x, y))?;
        assert_eq!(desk.now().chosen, None);
        desk.event(|on| Event::Move(on, x + 1.0, y))?;
        assert_eq!(desk.now().chosen, Some(2));
        desk.event(|on| Event::Press(on, x, y))?;
        desk.event(|on| Event::Click(on, ox, oy))?;
        assert!(desk.charms.shows(), "let go over another");
        desk.event(|on| Event::Press(on, x, y))?;
        desk.event(|on| Event::Click(on, x, y))?;
        assert!(!desk.charms.shows());
        desk.turn()?;
        assert!(desk.event(|on| Event::Press(on, 300.0, 300.0))?, "nobody else has that click");
        assert!(!desk.charms.shows());
        Ok(())
    }

    #[test]
    fn the_keys_go_round_it() -> Result<()> {
        let mut desk = Desk::new(Look::Windows81, Edge::Bottom)?;
        desk.turn()?;
        let on = desk.bars[0].screen.input();
        // (In a trial it has no keyboard.)
        desk.charms.open.as_mut().expect("open").keyboard = Some((on, HWND::default()));
        for (key, chosen) in [(0x28, 0), (0x28, 1), (0x26, 0), (0x26, 3), (0x09, 0)] {
            assert!(desk.event(|on| Event::Key(on, key))?);
            assert_eq!(desk.now().chosen, Some(chosen));
        }
        desk.event(|on| Event::Key(on, 0x1B))?;
        assert!(!desk.charms.shows());
        Ok(())
    }
}
