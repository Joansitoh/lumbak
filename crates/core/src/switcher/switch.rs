//! The window switcher (Alt+Tab): what each key asks of it, in what order the windows go, and where
//! each one is in the panel. The hook that asks is `lumbak_platform::keys`; the panel is the app's; which windows
//! there are to choose is `crate::choose`.
//!
//! **A key's repeats and release go where its press went.** Alt itself is never taken: Windows sees it go
//! down and up. The keys that mean something to the switcher are taken whole while it is open, also
//! what is left of them once it has closed: a Tab still held when Alt goes up would type tabs in
//! the window just brought, and an Esc still held would be Windows' own Alt+Esc. Every other key
//! passes untouched. What means something is the options' to say ([`Takes`]): letters only with the search.
//!
//! **Alt's release may never come**: the lock screen, a UAC prompt and an administrator's window keep it, and
//! so does a hook that was late. So what is remembered is compared with what Windows has, at every
//! key here and now and then by whoever shows the panel ([`Ask::Lost`]).
//!
//! **Nor may the Tab**: then Windows tells of it as a hot key ([`Switch::hot`]), which it does whoever is in front.
use crate::line_up::LineUp;
use crate::keys::{Event, REPEAT_MS};
use crate::settings::{AltTab, AltTabSize, Settings};

/// What a key asks of the switcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Open it, or on to the next window; and the same backwards.
    Next,
    Back,
    Left,
    Up,
    Right,
    Down,
    /// Go to the window chosen.
    Pick,
    /// Put it away: nothing changes.
    Cancel,
    /// Alt is up and nobody heard it go: whoever shows the switcher knows whether that was a choice.
    Lost,
    /// A letter for the search, and the last one off.
    Type(char),
    Erase,
    /// Close the window chosen (Delete): the switcher stays.
    Close,
}

impl Ask {
    /// All but the letters, which go after them by their own number.
    const PLAIN: [Ask; 11] = [Ask::Next, Ask::Back, Ask::Left, Ask::Up, Ask::Right, Ask::Down, Ask::Pick, Ask::Cancel, Ask::Lost, Ask::Erase, Ask::Close];

    /// One travels in a message as a number.
    pub fn number(self) -> usize {
        match self {
            Ask::Type(c) => Self::PLAIN.len() + c as usize,
            _ => Self::PLAIN.iter().position(|&a| a == self).unwrap_or_default(),
        }
    }

    pub fn of(number: usize) -> Option<Ask> {
        match number.checked_sub(Self::PLAIN.len()) {
            Some(c) => char::from_u32(c as u32).map(Ask::Type),
            None => Some(Self::PLAIN[number]),
        }
    }
}

/// Which keys are the switcher's, as the options have it. None: Alt+Tab is Windows'.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Takes {
    pub on: bool,
    /// While it is open, those that type something.
    pub search: bool,
}

impl Takes {
    pub fn new(chosen: &Settings) -> Takes {
        let on = crate::mac::keyed(chosen).alt_tab != AltTab::Windows;
        Takes { on, search: on && chosen.alt_tab_search }
    }
}

/// What to do with a key.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Answer {
    /// Nobody else gets it.
    pub swallow: bool,
    pub ask: Option<Ask>,
    /// This press opened it. If another hook wants the key (a remote desktop in full screen), it is that
    /// one's: [`Switch::refused`].
    pub opened: bool,
    /// Type a key that means nothing ([`NOTHING`]) after it. Windows saw Alt (or Shift) and will never see the
    /// Tab: let go alone, Alt opens the menu of the app in front, and Alt+Shift changes the keyboard's
    /// language.
    pub cover: bool,
}

/// Assigned to nothing.
pub const NOTHING: u32 = 0xE8;

pub const ALT: u32 = 0x12;
const ALTS: [u32; 2] = [0xA4, 0xA5];
const SHIFT: u32 = 0x10;
const CTRL: u32 = 0x11;
const WINS: [u32; 2] = [0x5B, 0x5C];
pub const TAB: u32 = 0x09;
const SPACE: u32 = 0x20;
const BACKSPACE: u32 = 0x08;
/// The keys that mean something while it is open. (F4: Alt+F4 closes what one is looking at, which is the
/// switcher and not the window behind.)
const KEYS: [(u32, Ask); 10] = [
    (0x2E, Ask::Close),  // Delete
    (TAB, Ask::Next),
    (0x1B, Ask::Cancel), // Esc
    (0x73, Ask::Cancel), // F4
    (0x0D, Ask::Pick),   // Enter
    (SPACE, Ask::Pick),
    (0x25, Ask::Left),
    (0x26, Ask::Up),
    (0x27, Ask::Right),
    (0x28, Ask::Down),
];

/// The switcher as the keyboard knows it.
#[derive(Clone, Copy, Debug)]
pub struct Switch {
    pub open: bool,
    /// The keys taken going down and not up yet, by their number, with the time of their last press or repeat.
    taken: [Option<u32>; 256],
    /// How many letters the search has: with some, the space bar is one more.
    typed: u32,
}

impl Default for Switch {
    fn default() -> Self {
        Switch::NEW
    }
}

impl Switch {
    pub const NEW: Switch = Switch { open: false, taken: [None; 256], typed: 0 };

    /// `down`: whether Windows has a key down, not counting this event yet. `types`: what a key types by itself;
    /// it is asked only while the switcher is open and searches.
    pub fn key(&mut self, e: Event, takes: Takes, down: impl Fn(u32) -> bool, types: impl Fn(u32) -> Option<char>) -> Answer {
        if e.ours {
            return Answer::default();
        }
        let n = e.vk as usize & 0xFF;
        if e.up {
            // (Of two Alts down, the last one up is the choice.)
            if (e.vk == ALT || ALTS.contains(&e.vk)) && self.open && !ALTS.iter().any(|&a| a != e.vk && e.vk != ALT && down(a)) {
                self.open = false;
                return Answer { ask: Some(Ask::Pick), ..Default::default() };
            }
        }
        let mut answer = Answer::default();
        if self.open && !down(ALT) {
            (self.open, answer.ask) = (false, Some(Ask::Lost));
        }
        if e.up {
            // (One that Windows has down, pressed unheard since it was taken, must reach it.)
            answer.swallow = self.taken[n].take().is_some() && !down(e.vk);
            return answer;
        }
        // Another command begins: Start, or one of Windows' shortcuts.
        if self.open && WINS.contains(&e.vk) {
            (self.open, answer.ask) = (false, Some(Ask::Cancel));
        }
        let last = self.taken[n].take();
        // Windows has it down: that press went to it, and the rest follows.
        if down(e.vk) {
            return answer;
        }
        // Older than a repeat can be, its release never came and this is a new press.
        let repeat = last.is_some_and(|t| e.time.wrapping_sub(t) < REPEAT_MS);
        // Ctrl+Alt+Tab (which AltGr+Tab is too) and Win+Alt+Tab stay Windows'.
        let opens = !self.open && !repeat && takes.on && e.vk == TAB && down(ALT) && ![CTRL, WINS[0], WINS[1]].into_iter().any(&down);
        let shift = down(SHIFT);
        let ask = if self.open || opens { self.means(e.vk, shift, takes.search && !down(CTRL), types) } else { None };
        // (Held down, Delete closes one window and no more.)
        let ask = ask.filter(|ask| !(repeat && *ask == Ask::Close));
        if ask.is_none() && !repeat {
            return answer;
        }
        self.taken[n] = Some(e.time);
        answer.swallow = true;
        if let Some(ask) = ask {
            answer = Answer { swallow: true, ask: Some(ask), opened: opens, cover: opens || shift };
            self.typed = match ask {
                _ if opens => 0,
                Ask::Type(_) => self.typed + 1,
                Ask::Erase => self.typed.saturating_sub(1),
                _ => self.typed,
            };
            self.open = !matches!(ask, Ask::Pick | Ask::Cancel);
        }
        answer
    }

    /// Alt and `vk` came as a hot key of Windows', which means that the hook never took that press: an administrator's
    /// window is in front, or the hook is gone. It asks for `ask`, and opens the switcher if it wasn't.
    pub fn hot(&mut self, vk: u32, ask: Ask, takes: Takes) -> Answer {
        // (Asked for just before the option went off.)
        if !takes.on {
            return Answer::default();
        }
        // This press is Windows', and so is the rest of it, whatever was taken before.
        self.taken[vk as usize & 0xFF] = None;
        let opened = !std::mem::replace(&mut self.open, true);
        if opened {
            self.typed = 0;
        }
        Answer { swallow: true, ask: Some(ask), opened, cover: true }
    }

    /// What a key asks while it is open, if anything.
    fn means(&self, vk: u32, shift: bool, search: bool, types: impl Fn(u32) -> Option<char>) -> Option<Ask> {
        match vk {
            TAB if shift => Some(Ask::Back),
            SPACE if search && self.typed > 0 => Some(Ask::Type(' ')),
            _ => KEYS.iter().find(|k| k.0 == vk).map(|k| k.1).or_else(|| match vk {
                _ if !search => None,
                BACKSPACE => Some(Ask::Erase),
                _ => types(vk).map(Ask::Type),
            }),
        }
    }

    /// The press that opened it is another hook's: nothing was opened, and its release is that one's too.
    pub fn refused(&mut self) {
        *self = Switch::NEW;
    }
}

/// The windows as they were last in front, the last first. Windows' own order isn't that: a window always on top
/// is first in it whatever is used, and a minimised one last.
#[derive(Debug, Default)]
pub struct Used(Vec<isize>);

impl Used {
    /// `front` came to the front; only those that are `there` are remembered (Windows gives a closed
    /// window's number to another one).
    pub fn front(&mut self, front: Option<isize>, there: impl Fn(isize) -> bool) {
        self.0.retain(|&w| there(w) && Some(w) != front);
        if let Some(front) = front {
            self.0.insert(0, front);
        }
    }

    /// Put `windows` in the order the switcher goes: the one in front, then as they were used, then as they came.
    pub fn sort<T>(&self, windows: &mut [T], front: Option<isize>, id: impl Fn(&T) -> isize) {
        windows.line_up_by_key(|w| if Some(id(w)) == front { 0 } else { self.0.iter().position(|&u| u == id(w)).map_or(usize::MAX, |n| n + 1) });
    }
}

/// `by` further along `n` windows, round the ends.
pub fn step(at: usize, by: i32, n: usize) -> usize {
    (at as i32 + by).rem_euclid(n.max(1) as i32) as usize
}

// ---- Where each window is in the panel

/// A box in the panel, px from its top left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cell {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lay {
    pub w: f32,
    pub h: f32,
    /// One per window. Fewer than there are windows if they don't all fit: the ones used longest ago
    /// are left out.
    pub cells: Vec<Cell>,
    /// Icons: where the name of the one chosen goes. List: where its picture goes, with one column.
    pub told: Option<Cell>,
}

// Logical px.
/// Around the cells, and between them.
pub const EDGE: f32 = 10.0;
/// The side of the box of a window's X.
pub const CLOSE: f32 = 24.0;
const GAP: f32 = 4.0;
/// In a picture's cell: its icon and title on top, and what is around the picture.
pub const NAME: f32 = 36.0;
pub const INSET: f32 = 8.0;
/// The name under the icons.
const CAPTION: f32 = 36.0;
/// Around an icon in its cell.
pub const AIR: f32 = 12.0;
/// How high a picture is, how big an icon, how high a line, small, medium and large: as many windows as fit so,
/// and smaller for more, down to what still reads.
const PICTURE: ([f32; 3], f32) = ([120.0, 170.0, 220.0], 76.0);
/// How high a picture is where all have the same room, and how wide of that.
const ALIKE: ([f32; 3], f32) = ([92.0, 124.0, 160.0], 60.0);
const ACROSS: f32 = 1.4;
const ICON: ([f32; 3], f32) = ([48.0, 64.0, 88.0], 40.0);
/// In macOS' look.
const MAC: ([f32; 3], f32) = ([72.0, 96.0, 128.0], 32.0);
/// Its pictures: how big the icon on each is, and what is under the picture, the lower half of that and the title.
const BADGE: f32 = 44.0;
pub const FOOT: f32 = 46.0;
const LINE: ([f32; 3], f32) = ([36.0, 44.0, 54.0], 34.0);
/// The narrowest a picture's cell is (its title has to say something), a line of the list, and the widest.
const NARROW: f32 = 156.0;
const LINES: (f32, f32) = (260.0, 400.0);
/// The picture beside the list.
const BESIDE: f32 = 460.0;
/// What is typed, over the windows, and what the keys do, under them: each with the air to them.
pub const FIND: f32 = 42.0;
pub const KEYS_LINE: f32 = 36.0;
/// The narrowest it is with either, or with icons; and the room of the words that say that nothing was found.
const LEAST: f32 = 320.0;
pub const NONE: f32 = 56.0;

/// How the panel is, as the options have it and with what is on it now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct How {
    pub style: AltTab,
    pub size: AltTabSize,
    /// The line of what each key does.
    pub keys: bool,
    /// Something is typed.
    pub typed: bool,
    /// The pictures as Windows Vista has them: all with the same room, nothing over each, and the title of the one chosen over them all.
    pub band: bool,
    /// As macOS has them. The icons: bigger, in one row, with the name of the one chosen under it. The pictures: each with its app's icon
    /// over the middle of its foot, and its title under that.
    pub mac: bool,
}

impl How {
    /// The one chosen has an X.
    pub fn crosses(&self) -> bool {
        !self.band && !self.mac
    }
}

/// How big an icon is painted for that style (in macOS' look, `mac`), logical px.
pub fn icon(style: AltTab, size: AltTabSize, mac: bool) -> f32 {
    match style {
        AltTab::Icons if mac => MAC.0[size as usize],
        AltTab::Icons => ICON.0[size as usize],
        AltTab::List => (LINE.0[size as usize] * 0.55).round(),
        _ if mac => BADGE,
        _ => 20.0,
    }
}

/// A row of boxes: the first, the one after its last, and its width.
pub(crate) type Row = (usize, usize, f32);

/// Rows of boxes `widths` wide with `gap` between them, none past `room`.
pub(crate) fn rows(widths: &[f32], room: f32, gap: f32) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    for (i, &w) in widths.iter().enumerate() {
        match out.last_mut() {
            Some(row) if row.2 + gap + w <= room => (row.1, row.2) = (i + 1, row.2 + gap + w),
            _ => out.push((i, i + 1, w)),
        }
    }
    out
}

/// The same number of rows as even as they go, not a full one over a lone cell.
pub(crate) fn even(widths: &[f32], room: f32, gap: f32) -> Vec<Row> {
    let (mut lines, mut narrower) = (rows(widths, room, gap), room);
    while lines.len() > 1 && narrower > NARROW {
        narrower -= 8.0;
        let next = rows(widths, narrower, gap);
        if next.len() > lines.len() {
            break;
        }
        lines = next;
    }
    lines
}

/// The panel for windows of these proportions (width over height), the last used first, at most `room` in
/// size (px, as all it answers; `scale` px to a logical one).
///
/// An even number of px wide, always: what stands in the middle of it is on whole px whatever width it had before.
pub fn lay(how: How, proportions: &[f32], room: (f32, f32), scale: f32) -> Lay {
    if proportions.is_empty() && !how.typed {
        return Lay::default();
    }
    let (head, foot) = (if how.typed { FIND } else { 0.0 }, if how.keys { KEYS_LINE } else { 0.0 });
    let room = (room.0 / scale - 2.0 * EDGE, room.1 / scale - 2.0 * EDGE - head - foot);
    let least = if how.keys || how.typed || how.style == AltTab::Icons && !how.mac || how.band { LEAST.min(room.0) } else { 0.0 };
    let mut lay = match how.style {
        _ if proportions.is_empty() => Lay { w: least + 2.0 * EDGE, h: NONE + 2.0 * EDGE, ..Lay::default() },
        AltTab::List => list(proportions.len(), room, LINE.0[how.size as usize]),
        _ => grid(how, proportions, room, least),
    };
    lay.h += head + foot;
    lay.cells.iter_mut().chain(&mut lay.told).for_each(|c| c.y += head);
    // Whole px, each edge by itself: neighbours never overlap.
    let cell = |c: Cell| {
        let (x, y) = ((c.x * scale).round(), (c.y * scale).round());
        Cell { x, y, w: ((c.x + c.w) * scale).round() - x, h: ((c.y + c.h) * scale).round() - y }
    };
    Lay { w: (lay.w * scale / 2.0).round() * 2.0, h: (lay.h * scale).round(), cells: lay.cells.into_iter().map(cell).collect(), told: lay.told.map(cell) }
}

/// Pictures or icons: rows of cells, each row in the middle. At least `narrow` wide.
fn grid(how: How, proportions: &[f32], room: (f32, f32), narrow: f32) -> Lay {
    let (icons, mac) = (how.style == AltTab::Icons, how.mac && how.style == AltTab::Icons);
    let ((sizes, least), said) = if mac { (MAC, CAPTION) } else if icons { (ICON, CAPTION) } else if how.band { (ALIKE, CAPTION) } else { (PICTURE, 0.0) };
    let high = room.1 - said;
    let cell = |size: f32, proportion: f32| match icons {
        true => (size + 2.0 * AIR, size + 2.0 * AIR),
        false if how.band => ((size * ACROSS).round() + 2.0 * INSET, size + 2.0 * INSET),
        false => ((proportion * size).clamp(size * 0.6, size * 2.2).max(NARROW - 2.0 * INSET).min(room.0 - 2.0 * INSET) + 2.0 * INSET, size + INSET + if how.mac { FOOT } else { NAME }),
    };
    let mut size = sizes[how.size as usize];
    let (widths, tall, count) = loop {
        let mut widths: Vec<f32> = proportions.iter().map(|&p| cell(size, p).0).collect();
        let tall = cell(size, 1.0).1;
        let mut lines = rows(&widths, room.0, GAP);
        let fit = if mac { 1 } else { (((high + GAP) / (tall + GAP)).floor() as usize).max(1) };
        if lines.len() <= fit || size <= least {
            lines.truncate(fit);
            widths.truncate(lines.last().map_or(0, |row| row.1));
            break (widths, tall, lines.len());
        }
        size = (size * 0.94).max(least);
    };
    let lines = even(&widths, room.0, GAP);
    let wide = lines.iter().map(|row| row.2).fold(narrow, f32::max);
    let (over, under) = if how.band { (said, 0.0) } else { (0.0, said) };
    let mut cells = Vec::with_capacity(widths.len());
    for (k, &(from, to, w)) in lines.iter().enumerate() {
        let mut x = EDGE + (wide - w) / 2.0;
        for &w in &widths[from..to] {
            cells.push(Cell { x, y: EDGE + over + k as f32 * (tall + GAP), w, h: tall });
            x += w + GAP;
        }
    }
    let foot = EDGE + over + count as f32 * (tall + GAP) - GAP;
    let told = (said > 0.0).then_some(Cell { x: EDGE, y: if how.band { EDGE } else { foot }, w: wide, h: CAPTION });
    Lay { w: wide + 2.0 * EDGE, h: foot + under + EDGE, cells, told }
}

/// One line each, `high` px high at the most, in as few columns as they fit in.
fn list(n: usize, room: (f32, f32), high: f32) -> Lay {
    let per = |line: f32| ((room.1 / line).floor() as usize).max(1);
    let line = (room.1 / n as f32).floor().clamp(LINE.1, high);
    let most = (((room.0 + EDGE) / (LINES.0 + EDGE)).floor() as usize).max(1);
    let columns = n.div_ceil(per(line)).min(most);
    let n = n.min(columns * per(line));
    let deep = n.div_ceil(columns);
    let w = ((room.0 - (columns - 1) as f32 * EDGE) / columns as f32).min(LINES.1).floor();
    let cells = (0..n).map(|i| Cell { x: EDGE + (i / deep) as f32 * (w + EDGE), y: EDGE + (i % deep) as f32 * line, w, h: line }).collect();
    let (mut wide, mut high) = (columns as f32 * (w + EDGE) - EDGE, deep as f32 * line);
    // One column leaves room for a picture of the one chosen.
    let beside = BESIDE.min(room.0 - w - EDGE).floor();
    let told = (columns == 1 && beside >= LINES.0).then(|| {
        high = high.max((beside * 0.6).round()).min(room.1);
        wide += EDGE + beside;
        Cell { x: EDGE + w + EDGE, y: EDGE, w: beside, h: high }
    });
    Lay { w: wide + 2.0 * EDGE, h: high + 2.0 * EDGE, cells, told }
}

/// The cell an arrow goes to from cell `at`: the nearest one that way, if there is one.
pub fn toward(cells: &[Cell], at: usize, (dx, dy): (i32, i32)) -> Option<usize> {
    let middle = |c: &Cell| (c.x + c.w / 2.0, c.y + c.h / 2.0);
    let (x, y) = middle(cells.get(at)?);
    let far = |c: &Cell| {
        let (cx, cy) = middle(c);
        let (along, across) = if dy == 0 { ((cx - x) * dx as f32, (cy - y).abs()) } else { ((cy - y) * dy as f32, (cx - x).abs()) };
        // Sideways it stays on its row.
        (along > 1.0 && (dy != 0 || across < c.h / 2.0)).then_some((along.round() as i32, across.round() as i32))
    };
    cells.iter().enumerate().filter_map(|(n, c)| Some((far(c)?, n))).min().map(|(_, n)| n)
}

/// Where a window's X is in its cell: at the right of a strip of it `band` high, in the middle of that. Its left, its top and
/// its side.
pub fn close_box(wide: f32, band: f32, scale: f32) -> (f32, f32, f32) {
    let side = (CLOSE * scale).min(band).min(wide);
    let edge = (EDGE * scale / 2.0).min((wide - side).max(0.0));
    ((wide - edge - side).round(), ((band - side) / 2.0).round(), side)
}

/// What the line along the bottom tells of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hint {
    /// The arrows: those that lead somewhere.
    Move(Ways),
    /// Enter: to the window chosen.
    Go,
    /// The letters: they find one.
    Find,
    /// Esc.
    Cancel,
    /// Delete: the window chosen closes.
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ways {
    Across,
    Along,
    All,
}

/// What that line says over windows laid out so, in the order it reads: what fits in `room`, each as wide as `wide`
/// says with `gap` between them. What is needed least goes first.
pub fn hints(cells: &[Cell], takes: Takes, room: f32, gap: f32, wide: impl Fn(Hint) -> f32) -> Vec<Hint> {
    let one = |of: fn(&Cell) -> f32| cells.iter().all(|c| of(c) == of(&cells[0]));
    let ways = if one(|c| c.y) { Ways::Across } else if one(|c| c.x) { Ways::Along } else { Ways::All };
    // Each with how soon it goes.
    let mut all = vec![(0, Hint::Move(ways)), (0, Hint::Go), (1, Hint::Find), (2, Hint::Cancel), (2, Hint::Close)];
    all.retain(|(_, hint)| match hint {
        Hint::Find => takes.search,
        _ => true,
    });
    while all.len() > 1 && all.iter().map(|(_, hint)| wide(*hint) + gap).sum::<f32>() - gap > room {
        let least = (0..all.len()).max_by_key(|&n| all[n].0).unwrap_or_default();
        all.remove(least);
    }
    all.into_iter().map(|(_, hint)| hint).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Alt+Tab alone, as it is with every option off; and with all of them.
    const PLAIN: Takes = Takes { on: true, search: false };
    const WHOLE: Takes = Takes { on: true, search: true };

    fn event(vk: u32, up: bool, time: u32) -> Event {
        Event { vk, up, ours: false, time }
    }

    fn types(vk: u32) -> Option<char> {
        char::from_u32(vk).filter(char::is_ascii_alphanumeric)
    }
    const LALT: u32 = 0xA4;
    const RALT: u32 = 0xA5;
    const ESC: u32 = 0x1B;
    const X: u32 = 0x58;
    const LWIN: u32 = 0x5B;

    /// The keyboard and Windows around the machine.
    #[derive(Clone, Default)]
    struct World {
        switch: Switch,
        takes: Takes,
        time: u32,
        /// Down under the fingers; down for Windows; went down taken.
        pressed: Vec<u32>,
        seen: Vec<u32>,
        hidden: Vec<u32>,
        /// Taken, and let go unheard: pressed again soon, it can't be told from a repeat, and is taken as one.
        /// The most that is ever lost: one press, for as long as a repeat can take.
        doubted: Vec<u32>,
        /// All it was asked, by the hook and by the hot keys.
        asked: Vec<Ask>,
    }

    impl World {
        /// One key event as the hook handles it, checked against what must always hold.
        fn event(&mut self, vk: u32, up: bool) -> Answer {
            self.time = self.time.wrapping_add(100);
            let (seen, fresh) = (self.seen.clone(), !self.pressed.contains(&vk));
            let down = |k: u32| seen.iter().any(|&s| s == k || (k == ALT && ALTS.contains(&s)));
            let a = self.switch.key(event(vk, up, self.time), self.takes, down, types);
            let found = self.takes.search && (vk == BACKSPACE || types(vk).is_some());
            assert!(!a.swallow || KEYS.iter().any(|k| k.0 == vk) || found, "only the switcher's keys are taken");
            assert!(!a.swallow || a.ask.is_some() || up || !fresh || self.doubted.contains(&vk), "a press taken and not acted on");
            self.doubted.retain(|&k| k != vk);
            if !up && fresh {
                self.pressed.push(vk);
                if a.swallow {
                    self.hidden.push(vk);
                }
            }
            assert_eq!(a.swallow, self.hidden.contains(&vk), "it goes where its press went");
            if up {
                self.pressed.retain(|&k| k != vk);
                self.hidden.retain(|&k| k != vk);
            }
            self.asked.extend(a.ask);
            if !a.swallow {
                self.windows_sees(vk, up);
            }
            assert!(!a.cover || a.swallow, "covered, but Windows got the key itself");
            // (One Alt's release unheard and the other's heard: known at the next key.)
            assert!(!self.switch.open || down(ALT), "open with Alt up");
            self.check();
            a
        }

        /// The same with a window in front that keeps the hook from hearing it.
        fn missed(&mut self, vk: u32) {
            let up = self.pressed.contains(&vk);
            if self.hidden.contains(&vk) {
                self.doubted.push(vk);
            }
            self.pressed.retain(|&k| k != vk);
            self.hidden.retain(|&k| k != vk);
            if !up {
                self.pressed.push(vk);
            }
            self.windows_sees(vk, up);
            self.check();
        }

        /// The lock screen: everything let go there.
        fn lock(&mut self) {
            (self.pressed, self.seen, self.hidden) = Default::default();
            self.time = self.time.wrapping_add(5_000);
        }

        /// The key gets to Windows: a hot key, if it is one, or the window in front's.
        fn windows_sees(&mut self, vk: u32, up: bool) {
            self.seen.retain(|&k| k != vk);
            if up {
                return;
            }
            self.seen.push(vk);
            let down = |keys: &[u32]| keys.iter().any(|k| self.seen.contains(k));
            if self.takes.on && vk == TAB && down(&ALTS) && !down(&[CTRL, LWIN]) {
                let ask = if down(&[SHIFT]) { Ask::Back } else { Ask::Next };
                self.asked.extend(self.switch.hot(vk, ask, self.takes).ask);
                assert!(self.switch.open, "Alt+Tab, and the switcher isn't there");
            }
        }

        fn check(&self) {
            for k in &self.pressed {
                assert_ne!(self.seen.contains(k), self.hidden.contains(k), "{k:#x} left up, or down, for Windows");
            }
            assert!(self.seen.iter().all(|k| self.pressed.contains(k)), "a key left down for Windows");
        }
    }

    /// Every sequence of `left` things that can happen to these keys.
    fn go(w: &World, keys: &[u32], left: u32) {
        if left == 0 {
            return;
        }
        for &vk in keys {
            let is = w.pressed.contains(&vk);
            let mut next = w.clone();
            next.event(vk, is);
            go(&next, keys, left - 1);
            let mut next = w.clone();
            next.missed(vk);
            go(&next, keys, left - 1);
            if is {
                let mut next = w.clone();
                next.event(vk, false);
                go(&next, keys, left - 1);
            }
        }
        let mut next = w.clone();
        next.lock();
        go(&next, keys, left - 1);
    }

    #[test]
    fn whatever_is_typed_no_key_is_left_down_nor_lost() {
        // (Its clock wraps on the way.)
        go(&World { time: u32::MAX - 300, takes: PLAIN, ..Default::default() }, &[LALT, TAB, SHIFT, ESC, X], 6);
    }

    /// With the letters too.
    #[test]
    fn nor_with_every_key_the_options_take() {
        go(&World { time: u32::MAX - 300, takes: WHOLE, ..Default::default() }, &[LALT, TAB, SHIFT, X], 5);
        go(&World { time: u32::MAX - 300, takes: WHOLE, ..Default::default() }, &[LALT, TAB, X, SPACE, BACKSPACE], 5);
    }

    enum Step {
        Down(u32),
        Up(u32),
        Missed(u32),
        Lock,
    }
    use Step::{Down, Lock, Missed, Up};

    /// What it is asked, and the keys Windows got.
    fn play(steps: &[Step]) -> (Vec<Ask>, Vec<(u32, bool)>) {
        play_with(PLAIN, steps)
    }

    fn play_with(takes: Takes, steps: &[Step]) -> (Vec<Ask>, Vec<(u32, bool)>) {
        let (mut w, mut got) = (World { takes, ..World::default() }, Vec::new());
        for step in steps {
            let (vk, up) = match *step {
                Down(vk) => (vk, false),
                Up(vk) => (vk, true),
                Missed(vk) => {
                    w.missed(vk);
                    continue;
                }
                Lock => {
                    w.lock();
                    continue;
                }
            };
            let a = w.event(vk, up);
            if !a.swallow {
                got.push((vk, up));
            }
        }
        (w.asked, got)
    }

    #[test]
    fn what_each_sequence_asks_for() {
        use Ask::{Back, Cancel, Lost, Next, Pick, Right};
        let table: &[(&str, &[Step], &[Ask])] = &[
            ("a quick one", &[Down(LALT), Down(TAB), Up(TAB), Up(LALT)], &[Next, Pick]),
            ("Alt up before Tab", &[Down(LALT), Down(TAB), Up(LALT), Up(TAB)], &[Next, Pick]),
            ("on and back", &[Down(LALT), Down(TAB), Up(TAB), Down(TAB), Up(TAB), Down(SHIFT), Down(TAB), Up(TAB), Up(SHIFT), Up(LALT)], &[Next, Next, Back, Pick]),
            ("backwards from the start", &[Down(LALT), Down(SHIFT), Down(TAB), Up(LALT)], &[Back, Pick]),
            ("Tab held goes on", &[Down(LALT), Down(TAB), Down(TAB), Down(TAB), Up(TAB), Up(LALT)], &[Next, Next, Next, Pick]),
            ("the arrows", &[Down(LALT), Down(TAB), Down(0x27), Up(0x27), Down(0x28), Up(LALT)], &[Next, Right, Ask::Down, Pick]),
            ("put away", &[Down(LALT), Down(TAB), Up(TAB), Down(ESC), Up(ESC), Up(LALT)], &[Next, Cancel]),
            ("put away and again", &[Down(LALT), Down(TAB), Up(TAB), Down(ESC), Up(ESC), Down(TAB), Up(LALT)], &[Next, Cancel, Next, Pick]),
            ("Alt+F4 closes the switcher", &[Down(LALT), Down(TAB), Down(0x73), Up(0x73), Up(LALT)], &[Next, Cancel]),
            ("Enter, then Alt up", &[Down(LALT), Down(TAB), Down(0x0D), Up(0x0D), Up(LALT)], &[Next, Pick]),
            ("the right Alt", &[Down(RALT), Down(TAB), Up(RALT)], &[Next, Pick]),
            ("two Alts: the last one up", &[Down(LALT), Down(RALT), Down(TAB), Up(LALT), Up(RALT)], &[Next, Pick]),
            ("Tab alone, and Alt alone", &[Down(TAB), Up(TAB), Down(LALT), Up(LALT)], &[]),
            ("Tab was down before Alt: the hook leaves it, the hot key has it", &[Down(TAB), Down(LALT), Down(TAB), Up(TAB), Up(LALT)], &[Next, Pick]),
            ("Ctrl+Alt+Tab is Windows'", &[Down(CTRL), Down(LALT), Down(TAB), Up(TAB), Up(LALT)], &[]),
            ("Win+Alt+Tab is Windows'", &[Down(LWIN), Down(LALT), Down(TAB), Up(TAB), Up(LALT)], &[]),
            ("the Windows key puts it away", &[Down(LALT), Down(TAB), Up(TAB), Down(LWIN), Up(LWIN), Up(LALT)], &[Next, Cancel]),
            ("Alt let go on the lock screen", &[Down(LALT), Down(TAB), Lock, Down(X)], &[Next, Lost]),
            ("and Alt+Tab after it", &[Down(LALT), Down(TAB), Lock, Down(LALT), Down(TAB), Up(TAB), Up(LALT)], &[Next, Lost, Next, Pick]),
            ("Alt's release unheard, then a key", &[Down(LALT), Down(TAB), Up(TAB), Missed(LALT), Down(X)], &[Next, Lost]),
            ("Alt's release unheard, then Tab", &[Down(LALT), Down(TAB), Up(TAB), Missed(LALT), Down(TAB), Up(TAB)], &[Next, Lost]),
            ("Alt's release unheard, then Tab's", &[Down(LALT), Down(TAB), Missed(LALT), Up(TAB)], &[Next, Lost]),
            ("Alt's press unheard", &[Missed(LALT), Down(TAB), Up(TAB), Up(LALT)], &[Next, Pick]),
        ];
        for (name, steps, asked) in table {
            assert_eq!(play(steps).0, *asked, "{name}");
        }
    }

    /// An administrator's window is in front as it begins, and the hook hears nothing until one of ours is.
    #[test]
    fn what_the_hot_key_opens_ends_as_any_other() {
        use Ask::{Back, Cancel, Lost, Next, Pick};
        let table: &[(&str, &[Step], &[Ask])] = &[
            ("Alt's release heard", &[Missed(LALT), Missed(TAB), Up(TAB), Up(LALT)], &[Next, Pick]),
            ("Alt's release late: other keys first", &[Missed(LALT), Missed(TAB), Up(TAB), Down(X), Up(X), Up(LALT)], &[Next, Pick]),
            ("Alt's release never heard", &[Missed(LALT), Missed(TAB), Missed(TAB), Missed(LALT), Down(X)], &[Next, Lost]),
            ("the next Tab heard", &[Missed(LALT), Missed(TAB), Up(TAB), Down(TAB), Up(TAB), Up(LALT)], &[Next, Next, Pick]),
            ("the next Tab a hot key too", &[Missed(LALT), Missed(TAB), Missed(TAB), Missed(TAB), Up(TAB), Up(LALT)], &[Next, Next, Pick]),
            ("Tab held", &[Missed(LALT), Missed(TAB), Down(TAB), Down(TAB), Up(TAB), Up(LALT)], &[Next, Next, Next, Pick]),
            ("backwards", &[Missed(LALT), Missed(SHIFT), Missed(TAB), Up(TAB), Up(LALT)], &[Back, Pick]),
            ("put away, and again", &[Missed(LALT), Missed(TAB), Up(TAB), Down(ESC), Up(ESC), Missed(TAB), Up(LALT)], &[Next, Cancel, Next, Pick]),
            ("after a Tab whose release was missed", &[Down(LALT), Down(TAB), Up(LALT), Missed(TAB), Missed(LALT), Missed(TAB), Up(LALT)], &[Next, Pick, Next, Pick]),
        ];
        for (name, steps, asked) in table {
            assert_eq!(play(steps).0, *asked, "{name}");
        }
    }

    #[test]
    fn a_hot_key_that_comes_after_the_option_went_off_does_nothing() {
        let mut s = Switch::default();
        assert_eq!((s.hot(TAB, Ask::Next, Takes::default()), s.open), (Answer::default(), false));
    }

    #[test]
    fn what_is_left_of_a_key_after_it_closes_is_nobodys() {
        // Tab still down when Alt goes up: it would type tabs in the window just brought.
        let (_, got) = play(&[Down(LALT), Down(TAB), Up(LALT), Down(TAB), Down(TAB), Up(TAB), Down(TAB)]);
        assert_eq!(got, [(LALT, false), (LALT, true), (TAB, false)], "but the next Tab is the window's");
        // Esc still down: with Alt it is Windows' own shortcut to another window.
        let (_, got) = play(&[Down(LALT), Down(TAB), Up(TAB), Down(ESC), Down(ESC), Up(ESC), Up(LALT)]);
        assert_eq!(got, [(LALT, false), (LALT, true)]);
    }

    #[test]
    fn a_key_that_means_nothing_here_goes_on() {
        let (asked, got) = play(&[Down(LALT), Down(TAB), Up(TAB), Down(X), Up(X), Up(LALT)]);
        assert_eq!((asked, got), (vec![Ask::Next, Ask::Pick], vec![(LALT, false), (X, false), (X, true), (LALT, true)]));
    }

    #[test]
    fn what_the_search_asks_for() {
        use Ask::{Cancel, Erase, Next, Pick, Type};
        let table: &[(&str, &[Step], &[Ask])] = &[
            ("letters, and Tab among what they find", &[Down(LALT), Down(TAB), Up(TAB), Down(X), Up(X), Down(TAB), Up(LALT)], &[Next, Type('X'), Next, Pick]),
            ("one held is typed again", &[Down(LALT), Down(TAB), Down(X), Down(X), Up(X), Down(BACKSPACE), Up(LALT)], &[Next, Type('X'), Type('X'), Erase, Pick]),
            ("the space bar goes to the window", &[Down(LALT), Down(TAB), Down(SPACE)], &[Next, Pick]),
            ("but is a space after a letter", &[Down(LALT), Down(TAB), Down(X), Down(SPACE), Up(SPACE), Up(LALT)], &[Next, Type('X'), Type(' '), Pick]),
            ("until the letter is taken off", &[Down(LALT), Down(TAB), Down(X), Down(BACKSPACE), Up(BACKSPACE), Down(SPACE)], &[Next, Type('X'), Erase, Pick]),
            ("each time from nothing", &[Down(LALT), Down(TAB), Up(TAB), Down(X), Down(ESC), Down(TAB), Up(TAB), Down(TAB), Down(SPACE)], &[Next, Type('X'), Cancel, Next, Next, Pick]),
            ("letters are nobody's without it", &[Down(LALT), Down(X), Up(X), Up(LALT)], &[]),
            ("with Ctrl they are somebody's shortcut", &[Down(LALT), Down(TAB), Up(TAB), Down(CTRL), Down(X), Up(X)], &[Next]),
        ];
        for (name, steps, asked) in table {
            assert_eq!(play_with(WHOLE, steps).0, *asked, "{name}");
        }
    }

    #[test]
    fn a_letter_let_go_after_it_closes_is_nobodys() {
        let (_, got) = play_with(WHOLE, &[Down(LALT), Down(TAB), Up(TAB), Down(X), Up(LALT), Down(X), Up(X), Down(X)]);
        assert_eq!(got, [(LALT, false), (LALT, true), (X, false)], "but the next one is the window's");
    }

    #[test]
    fn off_it_takes_nothing() {
        let mut s = Switch::default();
        let tab = event(TAB, false, 0);
        assert_eq!(s.key(tab, Takes::new(&Settings::default()), |k| k == ALT, types), Answer::default());
        assert_eq!(s.key(Event { ours: true, ..tab }, WHOLE, |k| k == ALT, types), Answer::default(), "nor what lumbak types");
    }

    /// A lone Alt opens the app's menu, and a lone Alt+Shift changes the keyboard's language.
    #[test]
    fn the_keys_windows_does_not_see_are_covered() {
        let mut w = World { takes: WHOLE, ..World::default() };
        w.event(LALT, false);
        assert!(w.event(TAB, false).cover);
        w.event(TAB, true);
        assert!(!w.event(TAB, false).cover, "covered already");
        w.event(TAB, true);
        w.event(SHIFT, false);
        assert!(w.event(TAB, false).cover);
        assert!(w.event(X, false).cover, "a capital letter for the search");
    }

    /// A remote desktop in full screen has the keyboard: Alt+Tab is the other machine's.
    #[test]
    fn a_press_another_hook_wants_is_not_ours() {
        let mut s = Switch::default();
        assert!(s.key(event(TAB, false, 0), PLAIN, |k| k == ALT, types).opened);
        s.refused();
        assert_eq!(s.key(event(TAB, true, 0), PLAIN, |k| k == ALT, types), Answer::default());
        assert_eq!(s.key(event(LALT, true, 0), PLAIN, |k| k == ALT || k == LALT, types), Answer::default());
    }

    #[test]
    fn an_ask_travels_as_a_number() {
        assert!(Ask::PLAIN.into_iter().chain(['a', 'Ñ', '界'].map(Ask::Type)).all(|a| Ask::of(a.number()) == Some(a)));
    }

    #[test]
    fn in_a_band_all_have_the_same_room_under_the_title() {
        let l = lay(How { band: true, ..bare(AltTab::Pictures) }, &[0.5, 1.6, 3.0], (1574.0, 864.0), 1.0);
        let told = l.told.unwrap();
        assert!(l.cells.iter().all(|c| (c.w, c.h, c.y) == (l.cells[0].w, l.cells[0].h, told.y + told.h)), "{l:?}");
        assert!(l.cells.last().unwrap().y + l.cells[0].h < l.h);
    }

    #[test]
    fn the_last_used_first_whatever_is_on_top() {
        let mut used = Used::default();
        for w in [3, 9, 2, 1] {
            used.front(Some(w), |w| w != 9); // (9 has closed)
        }
        // 7 is always on top and never used; 8 has just opened behind.
        let mut windows = [7, 1, 2, 3, 8];
        used.sort(&mut windows, Some(1), |w| *w);
        assert_eq!(windows, [1, 2, 3, 7, 8]);
        // The front as it is now counts before what was last heard.
        used.sort(&mut windows, Some(3), |w| *w);
        assert_eq!(windows, [3, 1, 2, 7, 8]);
        assert_eq!((step(0, -1, 5), step(4, 1, 5), step(0, 1, 1)), (4, 0, 0));
    }

    /// One of ours, medium, with nothing else on it.
    fn bare(style: AltTab) -> How {
        How { style, ..How::default() }
    }

    fn everything_fits(size: AltTabSize, more: bool) {
        for style in [AltTab::Pictures, AltTab::Icons, AltTab::List] {
            for (room, scale) in [((1574.0, 864.0), 1.0), ((1050.0, 600.0), 1.25), ((2100.0, 1152.0), 1.5), ((590.0, 1100.0), 1.0)] {
                for n in 1..160usize {
                    let proportions: Vec<f32> = (0..n).map(|i| [1.78, 0.5, 1.3, 4.0][i % 4]).collect();
                    let l = lay(How { style, size, keys: more, typed: more, ..How::default() }, &proportions, room, scale);
                    let name = format!("{style:?} {size:?} {room:?} {n}");
                    assert_eq!(l.w % 2.0, 0.0, "{name}: an odd width");
                    assert!(l.w <= room.0 + 1.0 && l.h <= room.1 + 1.0, "{name}: {} x {}", l.w, l.h);
                    assert!(l.cells.len() == n || l.cells.len() >= 12, "{name}: only {}", l.cells.len());
                    for (i, a) in l.cells.iter().chain(&l.told).enumerate() {
                        assert!(a.x >= EDGE && a.y >= EDGE && a.x + a.w <= l.w - EDGE + 1.0 && a.y + a.h <= l.h - EDGE + 1.0, "{name}: {a:?} out of {} x {}", l.w, l.h);
                        assert!(l.cells[..i.min(l.cells.len())].iter().all(|b| a.x >= b.x + b.w || b.x >= a.x + a.w || a.y >= b.y + b.h || b.y >= a.y + a.h), "{name}: {i} over another");
                    }
                }
            }
        }
    }

    /// Those of macOS are as wide as any, and only a little higher.
    #[test]
    fn a_picture_has_its_icon_and_title_under_it() {
        let [plain, mac] = [false, true].map(|mac| lay(How { mac, ..bare(AltTab::Pictures) }, &[1.6; 5], (1574.0, 864.0), 1.0));
        assert!(mac.w == plain.w && mac.told.is_none() && mac.cells.iter().zip(&plain.cells).all(|(a, b)| a.w == b.w && a.h == b.h + FOOT - NAME));
    }

    #[test]
    fn everything_fits_and_nothing_overlaps() {
        everything_fits(AltTabSize::Medium, false);
    }

    #[test]
    fn small_too() {
        everything_fits(AltTabSize::Small, true);
    }

    #[test]
    fn and_large() {
        everything_fits(AltTabSize::Large, true);
    }

    #[test]
    fn with_no_windows_there_is_only_what_is_typed() {
        let room = (1000.0, 800.0);
        assert_eq!(lay(bare(AltTab::Icons), &[], room, 1.0), Lay::default());
        let l = lay(How { typed: true, ..bare(AltTab::Icons) }, &[], room, 1.0);
        assert_eq!((l.w, l.h, l.cells.len()), (LEAST + 2.0 * EDGE, NONE + FIND + 2.0 * EDGE, 0));
    }

    /// What is typed goes over the windows and the keys under them; neither moves them about.
    #[test]
    fn the_two_lines_only_make_room() {
        let (plain, both) = (bare(AltTab::Pictures), How { keys: true, typed: true, ..bare(AltTab::Pictures) });
        let [a, b] = [plain, both].map(|how| lay(how, &[1.6; 3], (1574.0, 864.0), 1.0));
        assert_eq!((b.w, b.h), (a.w, a.h + FIND + KEYS_LINE));
        assert!(a.cells.iter().zip(&b.cells).all(|(a, b)| *b == Cell { y: a.y + FIND, ..*a }));
    }

    #[test]
    fn each_size_is_bigger_than_the_one_before() {
        for style in [AltTab::Pictures, AltTab::Icons, AltTab::List] {
            let high = |size| lay(How { size, ..bare(style) }, &[1.6; 3], (1574.0, 864.0), 1.0).cells[0].h;
            assert!(high(AltTabSize::Small) < high(AltTabSize::Medium) && high(AltTabSize::Medium) < high(AltTabSize::Large), "{style:?}");
        }
        assert_eq!([AltTabSize::Small, AltTabSize::Medium, AltTabSize::Large].map(|s| icon(AltTab::List, s, false)), [20.0, 24.0, 30.0]);
    }

    #[test]
    fn a_windows_x_is_inside_its_cell_at_the_right_of_its_strip() {
        for (wide, band, scale) in [(300.0, 36.0, 1.0), (300.0, 36.0, 1.5), (64.0, 24.0, 1.0), (20.0, 12.0, 2.0)] {
            let (x, y, side) = close_box(wide, band, scale);
            assert!(x >= 0.0 && y >= 0.0 && x + side <= wide && y + side <= band && side > 0.0, "{wide} {band} {scale}");
            assert!(x + side >= wide / 2.0, "at the right: {wide} {band} {scale}");
        }
        assert_eq!(close_box(300.0, 36.0, 1.0), (271.0, 6.0, 24.0));
    }

    #[test]
    fn the_keys_told_are_those_there_are_and_fit() {
        use Hint::{Cancel, Close, Find, Go, Move};
        let cells = |n: usize, style| lay(bare(style), &vec![1.6; n], (1574.0, 864.0), 1.0).cells;
        let row = cells(3, AltTab::Pictures);
        let told = |takes, room| hints(&row, takes, room, 10.0, |_| 90.0);
        assert_eq!(told(WHOLE, 1000.0), [Move(Ways::Across), Go, Find, Cancel, Close]);
        assert_eq!(told(PLAIN, 1000.0), [Move(Ways::Across), Go, Cancel, Close]);
        // Out they go (490 px take all five): Delete first, then Esc.
        assert_eq!(told(WHOLE, 489.0), [Move(Ways::Across), Go, Find, Cancel]);
        assert_eq!(told(WHOLE, 300.0), [Move(Ways::Across), Go, Find]);
        assert_eq!(told(WHOLE, 10.0).len(), 1);
        let first = |cells: &[Cell]| hints(cells, PLAIN, 1000.0, 0.0, |_| 1.0)[0];
        assert_eq!((first(&cells(8, AltTab::Pictures)), first(&cells(4, AltTab::List)), first(&[])), (Move(Ways::All), Move(Ways::Along), Move(Ways::Across)));
    }

    #[test]
    fn arrows_follow_the_rows() {
        // Eight pictures: two rows of four, not seven over one.
        let l = lay(bare(AltTab::Pictures), &[1.6; 8], (1574.0, 864.0), 1.0);
        let to = |at, way| toward(&l.cells, at, way);
        assert_eq!((to(1, (1, 0)), to(1, (0, 1)), to(5, (0, -1))), (Some(2), Some(5), Some(1)));
        assert_eq!((to(3, (1, 0)), to(1, (0, -1))), (None, None));
    }
}
