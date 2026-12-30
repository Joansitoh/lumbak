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
mod tests;
