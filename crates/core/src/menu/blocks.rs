//! The Start menu's blocks: which there are, and where each is on a grid of so many columns by as many rows as they need. None
//! hangs in the air and no two share a cell: whatever is done to one, the rest make room ([`settle`]). A list with none of them is
//! the Start menu as it comes, which has no grid.
//!
//! How wide the menu is, is how many columns it has ([`Menu`]): the blocks are as big in any. What was arranged by hand in some
//! is never changed by a look at it in more or in fewer: that is worked out of it ([`Laid::flow`]), and kept once a hand is put to it.
use std::ops::Deref;

/// How many columns it has to begin with.
pub const COLUMNS: i32 = 12;
/// The fewest: under that the foot has no room for its words. And the most that are read, whatever a monitor holds.
pub const LEAST: i32 = 7;
pub const MOST: i32 = 60;
/// The most rows they take in all, in [`COLUMNS`] or more; in fewer, as many more as they are narrower. What would take more isn't done.
pub const ROWS: i32 = 42;
/// The most that are read: those of a wide menu take more in a narrow one, and none is left out for that.
const FLOWN: i32 = ROWS * 8;
/// Of how many widths what was arranged by hand is kept.
const KEPT: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Pins,
    Apps,
    /// The most used.
    Used,
    /// The user's own folders.
    Places,
    /// The last files they opened.
    Files,
    /// The day and the time, and who it greets.
    Date,
    Calendar,
    /// What is playing.
    Playing,
    Timer,
    Notes,
    /// This week, its days in a line.
    Week,
    /// What the user wrote that there is to do.
    Todo,
    /// How full the memory and the disk are.
    Space,
    /// How loud each app is.
    Mixer,
    /// How busy the PC is, and has been.
    Load,
    Ai,
    Devices,
}

impl Kind {
    /// All of them, by the names they have in the settings and in the order they are offered.
    pub const ALL: [(Kind, &'static str); 17] = [
        (Kind::Pins, "pins"),
        (Kind::Apps, "apps"),
        (Kind::Used, "used"),
        (Kind::Places, "places"),
        (Kind::Files, "files"),
        (Kind::Date, "date"),
        (Kind::Calendar, "calendar"),
        (Kind::Week, "week"),
        (Kind::Playing, "playing"),
        (Kind::Mixer, "mixer"),
        (Kind::Load, "load"),
        (Kind::Space, "space"),
        (Kind::Ai, "ai"),
        (Kind::Devices, "devices"),
        (Kind::Timer, "timer"),
        (Kind::Todo, "todo"),
        (Kind::Notes, "notes"),
    ];

    /// The least it can be, in columns and rows: under that what it says has no room.
    pub fn least(self) -> (i32, i32) {
        match self {
            Kind::Pins | Kind::Apps | Kind::Used | Kind::Places => (3, 3),
            Kind::Date => (3, 2),
            Kind::Timer => (3, 1),
            Kind::Calendar => (4, 5),
            Kind::Playing | Kind::Load | Kind::Ai | Kind::Files => (4, 3),
            Kind::Notes | Kind::Mixer | Kind::Devices | Kind::Space => (4, 2),
            Kind::Week => (5, 2),
            Kind::Todo => (4, 3),
        }
    }

    /// It lists things to start: with more room, more of them in a line.
    fn lists(self) -> bool {
        matches!(self, Kind::Pins | Kind::Apps | Kind::Used | Kind::Places | Kind::Files)
    }

    /// And how big it comes.
    pub fn size(self) -> (i32, i32) {
        match self {
            Kind::Pins => (8, 3),
            Kind::Apps => (8, 6),
            Kind::Used => (6, 3),
            Kind::Places => (7, 5),
            Kind::Date => (5, 2),
            Kind::Calendar => (4, 6),
            Kind::Playing => (6, 3),
            Kind::Timer | Kind::Todo => (5, 4),
            Kind::Notes => (4, 4),
            Kind::Week => (8, 2),
            Kind::Devices | Kind::Space => (6, 2),
            Kind::Mixer => (4, 5),
            Kind::Load => (5, 5),
            Kind::Ai | Kind::Files => (5, 6),
        }
    }
}

/// A block and its cells: its column and row, and how many of each it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    pub kind: Kind,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Block {
    const fn new(kind: Kind, x: i32, y: i32, w: i32, h: i32) -> Block {
        Block { kind, x, y, w, h }
    }

    /// They have a column in common.
    fn over(&self, other: &Block) -> bool {
        self.x < other.x + other.w && other.x < self.x + self.w
    }
}

/// Blocks in so many columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Laid {
    pub columns: i32,
    pub blocks: Vec<Block>,
}

impl Deref for Laid {
    type Target = [Block];

    fn deref(&self) -> &[Block] {
        &self.blocks
    }
}

impl Laid {
    /// The same in so many columns. With more, each stays where it is or rises into the new ones, and one that lists things to start
    /// and ended at the edge goes on up to it. With fewer, those that no longer fit where they are go, one after another, to the first
    /// place that has room for them. None is of another size but for those lists, and for one wider than all the columns.
    pub fn flow(&self, columns: i32) -> Laid {
        if columns == self.columns {
            return self.clone();
        }
        let mut all: Vec<Block> = Vec::with_capacity(self.len());
        for b in self.iter() {
            let b = Block { w: b.w.min(columns), ..*b };
            let fits = |x: i32, y: i32| all.iter().all(|o| !o.over(&Block { x, ..b }) || y + b.h <= o.y || o.y + o.h <= y);
            let first = |x: i32| all.iter().map(|o| o.y + o.h).chain([0]).filter(|&y| fits(x, y)).min().unwrap_or(0);
            let own = (b.x + b.w <= columns).then(|| (under(&all, &b), false, b.x));
            // (Over the old ones too it would leave a hole where it was, for little.)
            let new = if own.is_some() { self.columns } else { 0 };
            let to = own.into_iter().chain((new..=columns - b.w).map(|x| (first(x), true, x))).min();
            all.extend(to.map(|(y, _, x)| Block { x, y, ..b }));
        }
        for i in 0..all.len() {
            let (b, was) = (all[i], self.blocks[i]);
            if b.kind.lists() && columns > self.columns && was.x + was.w == self.columns {
                let beside = all.iter().filter(|o| o.x >= b.x + b.w && o.y < b.y + b.h && b.y < o.y + o.h);
                all[i].w = beside.map(|o| o.x).min().unwrap_or(columns) - b.x;
            }
        }
        settle(&mut all, None);
        Laid { columns, blocks: all }
    }

    /// Those there are in the other, each where it is here; what isn't here, where there is room.
    fn follow(&self, other: &Laid) -> Laid {
        let mut all = self.clone();
        all.blocks.retain(|b| other.iter().any(|o| o.kind == b.kind));
        settle(&mut all.blocks, None);
        for o in other.iter() {
            if all.iter().all(|b| b.kind != o.kind) {
                all = all.added(o.kind, (o.w.min(all.columns), o.h));
            }
        }
        all
    }

    fn added(&self, kind: Kind, (w, h): (i32, i32)) -> Laid {
        let at = |x: i32| Block::new(kind, x, under(&self.blocks, &Block::new(kind, x, 0, w, h)), w, h);
        let mut all = self.clone();
        all.blocks.extend((0..=self.columns - w).map(at).min_by_key(|b| (b.y, b.x)));
        settle(&mut all.blocks, None);
        all
    }
}

/// How far down that one is, over whatever row, under all of those.
fn under(all: &[Block], b: &Block) -> i32 {
    all.iter().filter(|o| o.over(b)).map(|o| o.y + o.h).max().unwrap_or(0)
}

/// The menu as the user has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Menu {
    /// How many columns it has. (A monitor with no room for them shows fewer: [`Menu::at`].)
    pub columns: i32,
    /// What was arranged by hand in some width or other, each once, the last one first: that says which blocks there are.
    made: Vec<Laid>,
}

/// As it comes: with no blocks.
impl Default for Menu {
    fn default() -> Self {
        Menu { columns: COLUMNS, made: Vec::new() }
    }
}

impl Menu {
    /// Made of that arrangement alone, and with so many columns.
    pub fn of(laid: Laid, columns: i32) -> Menu {
        Menu { columns, made: vec![laid] }
    }

    pub fn is_empty(&self) -> bool {
        self.made.is_empty()
    }

    /// What it shows in so many columns: what was arranged in them, or what comes of the last arrangement.
    pub fn at(&self, columns: i32) -> Laid {
        let Some(last) = self.made.first() else { return Laid { columns, blocks: Vec::new() } };
        self.made.iter().find(|m| m.columns == columns).map_or_else(|| last.flow(columns), |own| own.follow(last))
    }

    /// The user arranged it so.
    pub fn arrange(&mut self, laid: Laid) {
        // (On a monitor with no room for all of it: in all its columns it stays as it was.)
        if laid.columns != self.columns && !self.is_empty() && self.made.iter().all(|m| m.columns != self.columns) {
            self.made.push(self.at(self.columns));
        }
        self.made.retain(|m| m.columns != laid.columns);
        self.made.insert(0, laid);
        self.made.truncate(KEPT);
    }

    /// Which ready-made one it is, in whatever columns. None: the user's own work.
    pub fn ready(&self) -> Option<Style> {
        let [only] = &self.made[..] else { return None };
        Style::ALL.into_iter().find(|style| style.laid() == *only)
    }

    /// What the settings say, whatever that is. A line is a block; `wide 16`, how many columns the menu has; and after `columns 16`
    /// come those arranged in so many. (A file of before there were widths has neither: all is of [`COLUMNS`].)
    pub fn read(lines: &[String]) -> Menu {
        let (mut columns, mut parts) = (COLUMNS, vec![(COLUMNS, Vec::new())]);
        for line in lines {
            let number = |name: &str| line.trim().strip_prefix(name)?.trim().parse::<i32>().ok().map(|n| n.clamp(LEAST, MOST));
            if let Some(n) = number("wide ") {
                columns = n;
            } else if let Some(n) = number("columns ") {
                parts.push((n, Vec::new()));
            } else if let Some(part) = parts.last_mut() {
                part.1.push(line.as_str());
            }
        }
        let mut made: Vec<Laid> = Vec::new();
        for laid in parts.into_iter().map(|(columns, lines)| read(&lines, columns)) {
            if !laid.is_empty() && made.iter().all(|m| m.columns != laid.columns) && made.len() < KEPT {
                made.push(laid);
            }
        }
        if made.is_empty() { Menu::default() } else { Menu { columns, made } }
    }

    /// And as it is written there.
    pub fn lines(&self) -> Vec<String> {
        let mut all = Vec::new();
        if self.columns != COLUMNS && !self.is_empty() {
            all.push(format!("wide {}", self.columns));
        }
        for (n, laid) in self.made.iter().enumerate() {
            if n > 0 || laid.columns != COLUMNS {
                all.push(format!("columns {}", laid.columns));
            }
            all.extend(lines(laid));
        }
        all
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Left,
    Right,
    Up,
    Down,
}

/// What of it is asked for with a ready-made one: their names are the app's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Balanced,
    Essential,
    Minimal,
    Compact,
    /// Narrow and high: a list.
    Column,
    Classic,
    /// All the apps, and little else.
    Launcher,
    Files,
    /// What there is today.
    Day,
    Planner,
    Work,
    Study,
    /// One thing at a time.
    Focus,
    Leisure,
    Music,
    Games,
    /// How the PC is.
    Control,
    Development,
    /// Some of everything.
    Dashboard,
    /// Low, and as wide as a monitor lets it.
    Panorama,
}

impl Style {
    #[rustfmt::skip]
    pub const ALL: [Style; 20] = [
        Style::Balanced, Style::Essential, Style::Minimal, Style::Compact, Style::Column, Style::Classic, Style::Launcher, Style::Files,
        Style::Day, Style::Planner, Style::Work, Style::Study, Style::Focus, Style::Leisure, Style::Music,
        Style::Games, Style::Control, Style::Development, Style::Dashboard, Style::Panorama,
    ];

    /// How many columns it is for: how wide the menu is, is part of it.
    pub fn columns(self) -> i32 {
        match self {
            Style::Minimal | Style::Column => LEAST,
            Style::Compact => 8,
            Style::Music => 10,
            Style::Files | Style::Study => 14,
            Style::Launcher | Style::Games => 16,
            Style::Planner => 17,
            Style::Dashboard => 18,
            Style::Panorama => 23,
            _ => COLUMNS,
        }
    }

    pub fn laid(self) -> Laid {
        let mut blocks = self.blocks();
        settle(&mut blocks, None);
        Laid { columns: self.columns(), blocks }
    }

    /// The menu that is that, and as wide.
    pub fn menu(self) -> Menu {
        Menu::of(self.laid(), self.columns())
    }

    fn blocks(self) -> Vec<Block> {
        use Kind::*;
        let b = Block::new;
        match self {
            Style::Minimal => vec![b(Pins, 0, 0, 7, 5)],
            Style::Compact => vec![b(Pins, 0, 0, 8, 5), b(Date, 0, 5, 3, 2), b(Week, 3, 5, 5, 2)],
            Style::Column => vec![b(Date, 0, 0, 7, 2), b(Used, 0, 2, 7, 3), b(Apps, 0, 5, 7, 8)],
            Style::Launcher => vec![b(Used, 0, 0, 16, 3), b(Apps, 0, 3, 16, 8)],
            Style::Files => vec![b(Files, 0, 0, 8, 8), b(Places, 8, 0, 6, 5), b(Used, 8, 5, 6, 3), b(Pins, 0, 8, 14, 3)],
            Style::Planner => vec![b(Calendar, 0, 0, 6, 7), b(Todo, 6, 0, 5, 7), b(Notes, 11, 0, 6, 7), b(Pins, 0, 7, 11, 3), b(Date, 11, 7, 6, 3)],
            Style::Study => vec![b(Timer, 0, 0, 5, 4), b(Todo, 5, 0, 9, 4), b(Files, 0, 4, 8, 5), b(Places, 8, 4, 6, 5), b(Date, 0, 9, 5, 2), b(Week, 5, 9, 9, 2)],
            Style::Music => vec![b(Playing, 0, 0, 10, 4), b(Mixer, 0, 4, 5, 5), b(Pins, 5, 4, 5, 5)],
            Style::Games => vec![b(Pins, 0, 0, 10, 5), b(Load, 10, 0, 6, 5), b(Mixer, 0, 5, 5, 5), b(Playing, 5, 5, 6, 5), b(Devices, 11, 5, 5, 5)],
            Style::Dashboard => vec![
                b(Date, 0, 0, 5, 2), b(Week, 5, 0, 8, 2), b(Timer, 13, 0, 5, 2),
                b(Pins, 0, 2, 7, 5), b(Calendar, 7, 2, 6, 6), b(Todo, 13, 2, 5, 4),
                b(Notes, 13, 6, 5, 5), b(Files, 0, 7, 7, 4), b(Playing, 7, 8, 6, 3),
            ],
            Style::Panorama => vec![b(Pins, 0, 0, 8, 6), b(Calendar, 8, 0, 5, 6), b(Todo, 13, 0, 4, 6), b(Playing, 17, 0, 6, 4), b(Date, 17, 4, 6, 2)],
            Style::Balanced => vec![b(Pins, 0, 0, 8, 5), b(Calendar, 8, 0, 4, 6), b(Playing, 0, 5, 8, 3), b(Date, 8, 6, 4, 2)],
            Style::Essential => vec![b(Pins, 0, 0, 12, 5), b(Date, 0, 5, 5, 2), b(Week, 5, 5, 7, 2)],
            Style::Classic => vec![b(Apps, 0, 0, 4, 9), b(Pins, 4, 0, 8, 5), b(Files, 4, 5, 5, 4), b(Places, 9, 5, 3, 4)],
            Style::Day => vec![b(Date, 0, 0, 5, 2), b(Week, 5, 0, 7, 2), b(Calendar, 0, 2, 4, 6), b(Todo, 4, 2, 4, 6), b(Notes, 8, 2, 4, 6), b(Pins, 0, 8, 12, 3)],
            Style::Work => vec![b(Date, 0, 0, 5, 2), b(Week, 5, 0, 7, 2), b(Pins, 0, 2, 7, 5), b(Todo, 7, 2, 5, 5), b(Files, 0, 7, 7, 5), b(Places, 7, 7, 5, 5)],
            Style::Leisure => vec![b(Playing, 0, 0, 6, 4), b(Pins, 6, 0, 6, 5), b(Mixer, 0, 4, 6, 5), b(Load, 6, 5, 6, 4)],
            Style::Focus => vec![b(Timer, 0, 0, 5, 4), b(Date, 5, 0, 7, 2), b(Week, 5, 2, 7, 2), b(Todo, 0, 4, 6, 4), b(Playing, 6, 4, 6, 4), b(Pins, 0, 8, 12, 3)],
            Style::Control => vec![b(Load, 0, 0, 6, 5), b(Mixer, 6, 0, 6, 5), b(Space, 0, 5, 6, 2), b(Devices, 6, 5, 6, 2), b(Pins, 0, 7, 12, 3)],
            Style::Development => vec![b(Pins, 0, 0, 7, 5), b(Ai, 7, 0, 5, 6), b(Load, 0, 5, 7, 5), b(Files, 7, 6, 5, 4)],
        }
    }
}

/// What the Start menu has as it comes, in blocks: what one starts from the first time one is changed. In the main pill's panel
/// (`pill`) that is the day and all it tells; `lines` is how many lines of pins there are, and `used` whether the most used show.
pub fn first(pill: bool, lines: usize, used: bool) -> Laid {
    use Kind::*;
    let mut all = if pill {
        vec![(Pins, (12, 3)), (Date, (6, 2)), (Playing, (6, 3)), (Timer, (6, 1)), (Calendar, (6, 6)), (Notes, (6, 6))]
    } else {
        // (A line of pins is 88 px, the words over them 32, and a row 50.)
        vec![(Pins, (12, (lines as i32 * 88 + 32 + 16 + 8 + 49) / 50)), (Apps, (12, 6))]
    };
    if used {
        all.insert(1, (Used, (12, 3)));
    }
    let none = Laid { columns: COLUMNS, blocks: Vec::new() };
    all.into_iter().fold(none, |blocks, (kind, (w, h))| blocks.added(kind, (w, h.clamp(kind.least().1, 6))))
}

/// What the settings say, whatever that is: what isn't a block is none, each kind is once, and all of them are on the grid.
fn read(lines: &[&str], columns: i32) -> Laid {
    let mut all: Vec<Block> = Vec::new();
    for line in lines {
        let mut words = line.split_whitespace();
        let kind = words.next().and_then(|name| Kind::ALL.iter().find(|k| k.1 == name)).map(|k| k.0);
        let numbers: Vec<i32> = words.map_while(|n| n.parse().ok()).collect();
        let (Some(kind), &[x, y, w, h]) = (kind, &numbers[..]) else { continue };
        if all.iter().any(|b| b.kind == kind) {
            continue;
        }
        let (w, h) = (w.clamp(kind.least().0, columns), h.clamp(kind.least().1, ROWS));
        all.push(Block { kind, x: x.clamp(0, columns - w), y: y.clamp(0, FLOWN), w, h });
    }
    settle(&mut all, None);
    while rows(&all) > FLOWN {
        all.pop();
    }
    Laid { columns, blocks: all }
}

/// And as they are written there.
fn lines(blocks: &[Block]) -> Vec<String> {
    let name = |kind: Kind| Kind::ALL.iter().find(|k| k.0 == kind).map_or("", |k| k.1);
    blocks.iter().map(|b| format!("{} {} {} {} {}", name(b.kind), b.x, b.y, b.w, b.h)).collect()
}

/// How many rows they take.
pub fn rows(blocks: &[Block]) -> i32 {
    blocks.iter().map(|b| b.y + b.h).max().unwrap_or(0)
}

/// Each rises as far as those over it let it, from the first to the last; the one `held` goes before those whose middle is under
/// its top. They are in the order they are read from then on.
pub fn settle(blocks: &mut [Block], held: Option<Kind>) {
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    crate::order::few(&mut order, |&i| (blocks[i].y, blocks[i].x));
    if let Some(h) = blocks.iter().position(|b| Some(b.kind) == held) {
        order.retain(|&i| i != h);
        let hand = blocks[h];
        let at = order.iter().position(|&i| blocks[i].over(&hand) && 2 * blocks[i].y + blocks[i].h > 2 * hand.y).unwrap_or(order.len());
        order.insert(at, h);
    }
    let mut low = [0; MOST as usize];
    for i in order {
        let b = &mut blocks[i];
        let columns = b.x as usize..(b.x + b.w) as usize;
        b.y = low[columns.clone()].iter().copied().max().unwrap_or(0);
        low[columns].fill(b.y + b.h);
    }
    crate::order::few(blocks, |b| (b.y, b.x));
}

/// What was made of `was`, settled; if it doesn't take too many rows. (Those that already did may, but no more.)
fn done(mut new: Laid, was: &Laid, held: Option<Kind>) -> Option<Laid> {
    settle(&mut new.blocks, held);
    (rows(&new) <= (ROWS * COLUMNS / new.columns.min(COLUMNS)).max(rows(was))).then_some(new)
}

/// With that one at that column and row, as far as it can be there. None: there is no room.
pub fn moved(blocks: &Laid, kind: Kind, (x, y): (i32, i32)) -> Option<Laid> {
    let mut all = blocks.clone();
    let b = all.blocks.iter_mut().find(|b| b.kind == kind)?;
    (b.x, b.y) = (x.clamp(0, blocks.columns - b.w), y.clamp(0, FLOWN));
    done(all, blocks, Some(kind))
}

/// With that one of so many columns and rows, as far as it can be. Those beside it are narrower rather than under it, if they can.
pub fn sized(blocks: &Laid, kind: Kind, (w, h): (i32, i32)) -> Option<Laid> {
    let mut all = blocks.clone();
    let b = all.blocks.iter_mut().find(|b| b.kind == kind)?;
    let (right, (least_w, least_h)) = (b.x + b.w, kind.least());
    (b.w, b.h) = (w.clamp(least_w, blocks.columns - b.x), h.clamp(least_h, ROWS));
    let b = *b;
    for o in all.blocks.iter_mut().filter(|o| o.x >= right && o.x < b.x + b.w && o.y < b.y + b.h && b.y < o.y + o.h) {
        let cut = b.x + b.w - o.x;
        if o.w - cut >= o.kind.least().0 {
            (o.x, o.w) = (o.x + cut, o.w - cut);
        }
    }
    done(all, blocks, Some(kind))
}

/// With one more, as big as it comes, or the least it can be if there is no more room, and as high as it goes.
pub fn with(blocks: &Laid, kind: Kind) -> Option<Laid> {
    if blocks.iter().any(|b| b.kind == kind) {
        return None;
    }
    let (w, h) = kind.size();
    [(w.min(blocks.columns), h), kind.least()].into_iter().find_map(|size| done(blocks.added(kind, size), blocks, None))
}

/// Without that one. The last one stays: with none it would be the Start menu as it comes.
pub fn without(blocks: &Laid, kind: Kind) -> Option<Laid> {
    if blocks.len() < 2 || blocks.iter().all(|b| b.kind != kind) {
        return None;
    }
    let mut all = blocks.clone();
    all.blocks.retain(|b| b.kind != kind);
    done(all, blocks, None)
}

/// With that one a step that way: a column aside, or past the next one over or under it. None: it can't.
pub fn stepped(blocks: &Laid, kind: Kind, way: Way) -> Option<Laid> {
    let b = blocks.iter().find(|b| b.kind == kind)?;
    let beside = |under: bool| blocks.iter().filter(move |o| o.kind != kind && o.over(b) && (o.y > b.y) == under);
    let to = match way {
        Way::Left => (b.x - 1, b.y),
        Way::Right => (b.x + 1, b.y),
        Way::Up => (b.x, beside(false).map(|o| o.y).max()?),
        Way::Down => (b.x, beside(true).min_by_key(|o| o.y).map(|o| o.y + (o.h + 1) / 2)?),
    };
    moved(blocks, kind, to).filter(|new| new != blocks)
}

/// With that one a cell wider, narrower, higher or lower.
pub fn grown(blocks: &Laid, kind: Kind, way: Way) -> Option<Laid> {
    let b = blocks.iter().find(|b| b.kind == kind)?;
    let to = match way {
        Way::Left => (b.w - 1, b.h),
        Way::Right => (b.w + 1, b.h),
        Way::Up => (b.w, b.h - 1),
        Way::Down => (b.w, b.h + 1),
    };
    sized(blocks, kind, to).filter(|new| new != blocks)
}

/// The one an arrow goes to from that one: the nearest that way.
pub fn toward(blocks: &[Block], from: Kind, way: Way) -> Option<Kind> {
    let b = blocks.iter().find(|b| b.kind == from)?;
    let middle = |b: &Block| (2 * b.x + b.w, 2 * b.y + b.h);
    let (x, y) = middle(b);
    // How far that way, and how far aside, which counts for more.
    let far = |o: &Block| {
        let (dx, dy) = (middle(o).0 - x, middle(o).1 - y);
        let (on, aside) = match way {
            Way::Left => (-dx, dy),
            Way::Right => (dx, dy),
            Way::Up => (-dy, dx),
            Way::Down => (dy, dx),
        };
        (on > 0).then_some(on + 2 * aside.abs())
    };
    blocks.iter().filter(|o| o.kind != from).filter_map(|o| far(o).map(|far| (far, o.kind))).min_by_key(|(far, _)| *far).map(|(_, kind)| kind)
}

#[cfg(test)]
mod tests;
