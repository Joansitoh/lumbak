//! The Start menu's blocks: which there are, and where each is on a grid of [`COLUMNS`] by as many rows as they need. None hangs
//! in the air and no two share a cell: whatever is done to one, the rest make room ([`settle`]). A list with none of them is the
//! Start menu as it comes, which has no grid.

pub const COLUMNS: i32 = 12;
/// The most rows they take in all. What would take more isn't done.
pub const ROWS: i32 = 42;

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
    Classic,
    /// What there is today.
    Day,
    Work,
    /// One thing at a time.
    Focus,
    Leisure,
    /// How the PC is.
    Control,
    Development,
}

impl Style {
    pub const ALL: [Style; 9] = [Style::Balanced, Style::Essential, Style::Classic, Style::Day, Style::Work, Style::Focus, Style::Leisure, Style::Control, Style::Development];

    pub fn blocks(self) -> Vec<Block> {
        use Kind::*;
        let b = Block::new;
        match self {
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

/// Which ready-made one those are. None: the user's own work.
pub fn ready(blocks: &[Block]) -> Option<Style> {
    Style::ALL.into_iter().find(|style| {
        let mut all = style.blocks();
        settle(&mut all, None);
        all == blocks
    })
}

/// What the Start menu has as it comes, in blocks: what one starts from the first time one is changed. In the main pill's panel
/// (`pill`) that is the day and all it tells; `lines` is how many lines of pins there are, and `used` whether the most used show.
pub fn first(pill: bool, lines: usize, used: bool) -> Vec<Block> {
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
    let mut blocks = Vec::new();
    for (kind, (w, h)) in all {
        blocks = put(&blocks, kind, (w, h.clamp(kind.least().1, 6))).unwrap_or(blocks);
    }
    settle(&mut blocks, None);
    blocks
}

/// What the settings say, whatever that is: what isn't a block is none, each kind is once, and all of them are on the grid.
pub fn read(lines: &[String]) -> Vec<Block> {
    let mut all: Vec<Block> = Vec::new();
    for line in lines {
        let mut words = line.split_whitespace();
        let kind = words.next().and_then(|name| Kind::ALL.iter().find(|k| k.1 == name)).map(|k| k.0);
        let numbers: Vec<i32> = words.map_while(|n| n.parse().ok()).collect();
        let (Some(kind), &[x, y, w, h]) = (kind, &numbers[..]) else { continue };
        if all.iter().any(|b| b.kind == kind) {
            continue;
        }
        let (w, h) = (w.clamp(kind.least().0, COLUMNS), h.clamp(kind.least().1, ROWS));
        all.push(Block { kind, x: x.clamp(0, COLUMNS - w), y: y.clamp(0, ROWS), w, h });
    }
    settle(&mut all, None);
    while rows(&all) > ROWS {
        all.pop();
    }
    all
}

/// And as they are written there.
pub fn lines(blocks: &[Block]) -> Vec<String> {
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
    order.sort_by_key(|&i| (blocks[i].y, blocks[i].x));
    if let Some(h) = blocks.iter().position(|b| Some(b.kind) == held) {
        order.retain(|&i| i != h);
        let hand = blocks[h];
        let at = order.iter().position(|&i| blocks[i].over(&hand) && 2 * blocks[i].y + blocks[i].h > 2 * hand.y).unwrap_or(order.len());
        order.insert(at, h);
    }
    let mut low = [0; COLUMNS as usize];
    for i in order {
        let b = &mut blocks[i];
        let columns = b.x as usize..(b.x + b.w) as usize;
        b.y = low[columns.clone()].iter().copied().max().unwrap_or(0);
        low[columns].fill(b.y + b.h);
    }
    blocks.sort_by_key(|b| (b.y, b.x));
}

fn done(mut blocks: Vec<Block>, held: Option<Kind>) -> Option<Vec<Block>> {
    settle(&mut blocks, held);
    (rows(&blocks) <= ROWS).then_some(blocks)
}

/// With that one at that column and row, as far as it can be there. None: there is no room.
pub fn moved(blocks: &[Block], kind: Kind, (x, y): (i32, i32)) -> Option<Vec<Block>> {
    let mut all = blocks.to_vec();
    let b = all.iter_mut().find(|b| b.kind == kind)?;
    (b.x, b.y) = (x.clamp(0, COLUMNS - b.w), y.clamp(0, ROWS));
    done(all, Some(kind))
}

/// With that one of so many columns and rows, as far as it can be. Those beside it are narrower rather than under it, if they can.
pub fn sized(blocks: &[Block], kind: Kind, (w, h): (i32, i32)) -> Option<Vec<Block>> {
    let mut all = blocks.to_vec();
    let b = all.iter_mut().find(|b| b.kind == kind)?;
    let (right, (least_w, least_h)) = (b.x + b.w, kind.least());
    (b.w, b.h) = (w.clamp(least_w, COLUMNS - b.x), h.clamp(least_h, ROWS));
    let b = *b;
    for o in all.iter_mut().filter(|o| o.x >= right && o.x < b.x + b.w && o.y < b.y + b.h && b.y < o.y + o.h) {
        let cut = b.x + b.w - o.x;
        if o.w - cut >= o.kind.least().0 {
            (o.x, o.w) = (o.x + cut, o.w - cut);
        }
    }
    done(all, Some(kind))
}

/// With one more, as big as it comes, or the least it can be if there is no more room, and as high as it goes.
pub fn with(blocks: &[Block], kind: Kind) -> Option<Vec<Block>> {
    put(blocks, kind, kind.size()).or_else(|| put(blocks, kind, kind.least()))
}

fn put(blocks: &[Block], kind: Kind, (w, h): (i32, i32)) -> Option<Vec<Block>> {
    if blocks.iter().any(|b| b.kind == kind) {
        return None;
    }
    let under = |x: i32| blocks.iter().filter(|b| b.over(&Block::new(kind, x, 0, w, h))).map(|b| b.y + b.h).max().unwrap_or(0);
    let x = (0..=COLUMNS - w).min_by_key(|&x| (under(x), x))?;
    done(blocks.iter().copied().chain([Block::new(kind, x, under(x), w, h)]).collect(), None)
}

/// Without that one. The last one stays: with none it would be the Start menu as it comes.
pub fn without(blocks: &[Block], kind: Kind) -> Option<Vec<Block>> {
    if blocks.len() < 2 || blocks.iter().all(|b| b.kind != kind) {
        return None;
    }
    done(blocks.iter().copied().filter(|b| b.kind != kind).collect(), None)
}

/// With that one a step that way: a column aside, or past the next one over or under it. None: it can't.
pub fn stepped(blocks: &[Block], kind: Kind, way: Way) -> Option<Vec<Block>> {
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
pub fn grown(blocks: &[Block], kind: Kind, way: Way) -> Option<Vec<Block>> {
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
mod tests {
    use super::Kind::*;
    use super::*;

    /// Inside the grid, none on another, none hanging, none less than it can be, in the order they are read.
    fn sound(blocks: &[Block]) {
        for (n, b) in blocks.iter().enumerate() {
            assert!(b.x >= 0 && b.y >= 0 && b.x + b.w <= COLUMNS && b.y + b.h <= ROWS && b.w >= b.kind.least().0 && b.h >= b.kind.least().1, "{b:?}");
            for o in &blocks[n + 1..] {
                assert!(!b.over(o) || b.y + b.h <= o.y || o.y + o.h <= b.y, "{b:?} {o:?}");
                assert!(b.kind != o.kind && (b.y, b.x) < (o.y, o.x), "{b:?} {o:?}");
            }
            assert!(b.y == 0 || blocks.iter().any(|o| o.over(b) && o.y + o.h == b.y), "{b:?} hangs");
        }
    }

    fn at(blocks: &[Block], kind: Kind) -> (i32, i32, i32, i32) {
        blocks.iter().find(|b| b.kind == kind).map(|b| (b.x, b.y, b.w, b.h)).unwrap()
    }

    /// As it is written: no hole that settling would close.
    #[test]
    fn the_ready_made_ones_are_whole_and_no_two_are_alike() {
        let all: Vec<Vec<Block>> = Style::ALL.map(Style::blocks).into_iter().chain([first(true, 1, false), first(true, 2, true), first(false, 0, false), first(false, 2, true), first(false, 9, false)]).collect();
        for (n, blocks) in all.iter().enumerate() {
            let mut settled = blocks.clone();
            settled.sort_by_key(|b| (b.y, b.x));
            sound(&settled);
            let was = settled.clone();
            settle(&mut settled, None);
            assert_eq!(settled, was);
            assert!(!all[..n].contains(blocks), "{n}");
            // (Not one cell empty, in those made by hand.)
            if n < Style::ALL.len() {
                assert_eq!(blocks.iter().map(|b| b.w * b.h).sum::<i32>(), COLUMNS * rows(blocks), "{n}");
            }
        }
        assert_eq!(at(&first(false, 2, false), Pins), (0, 0, 12, 5));
    }

    #[test]
    fn they_are_written_and_read_the_same() {
        for blocks in Style::ALL.map(Style::blocks) {
            let mut settled = blocks;
            settle(&mut settled, None);
            assert_eq!(read(&lines(&settled)), settled);
        }
        assert_eq!(read(&[]), []);
    }

    #[test]
    fn whatever_the_file_says_what_is_read_is_sound() {
        let of = |text: &[&str]| read(&text.iter().map(|t| t.to_string()).collect::<Vec<_>>());
        assert_eq!(of(&["", "weather 0 0 4 4", "pins", "pins 1 2 3", "apps a b c d", "date 1 1 4 4 4"]), []);
        // Out of the grid, too big, too small, twice, one over another, in the air.
        let odd = of(&["pins -5 90 400 1", "apps 11 0 2 999", "date 3 3 3 2", "pins 0 0 4 4", "load 3 3 5 5", "calendar 2147483647 -2147483648 0 0"]);
        sound(&odd);
        assert!(!odd.is_empty() && odd.iter().filter(|b| b.kind == Pins).count() <= 1);
        // (All of them, each as high as can be: those with no room are left out.)
        let high: Vec<String> = Kind::ALL.iter().map(|k| format!("{} 0 0 12 22", k.1)).collect();
        sound(&read(&high));
        assert_eq!(read(&high).len(), 1);
    }

    #[test]
    fn one_that_is_moved_takes_its_place_and_the_rest_make_room() {
        let blocks = Style::Balanced.blocks();
        // The music over the pins, when its top is over their middle.
        assert_eq!(at(&moved(&blocks, Playing, (0, 3)).unwrap(), Playing).1, 5);
        let up = moved(&blocks, Playing, (0, 2)).unwrap();
        assert_eq!((at(&up, Playing), at(&up, Pins)), ((0, 0, 8, 3), (0, 3, 8, 5)));
        for kind in [Pins, Calendar, Playing, Date] {
            for (x, y) in (-3..15).flat_map(|x| (-3..30).map(move |y| (x, y))) {
                if let Some(new) = moved(&blocks, kind, (x, y)) {
                    sound(&new);
                    assert_eq!(new.len(), blocks.len());
                }
            }
        }
    }

    #[test]
    fn one_that_grows_makes_the_one_beside_it_narrower_or_sends_it_under() {
        let blocks = vec![Block::new(Pins, 0, 0, 6, 3), Block::new(Apps, 6, 0, 6, 3)];
        let wider = sized(&blocks, Pins, (8, 3)).unwrap();
        assert_eq!((at(&wider, Pins), at(&wider, Apps)), ((0, 0, 8, 3), (8, 0, 4, 3)));
        let widest = sized(&blocks, Pins, (11, 3)).unwrap();
        assert_eq!((at(&widest, Pins), at(&widest, Apps)), ((0, 0, 11, 3), (6, 3, 6, 3)));
        assert_eq!(at(&sized(&blocks, Apps, (99, 0)).unwrap(), Apps), (6, 0, 6, 3));
        for kind in Style::Work.blocks().iter().map(|b| b.kind) {
            for (w, h) in (0..14).flat_map(|w| (0..26).map(move |h| (w, h))) {
                if let Some(new) = sized(&Style::Work.blocks(), kind, (w, h)) {
                    sound(&new);
                }
            }
        }
    }

    #[test]
    fn each_kind_is_added_once_and_the_last_stays() {
        let mut all = Vec::new();
        for (kind, _) in Kind::ALL {
            let new = with(&all, kind).unwrap_or_else(|| panic!("{kind:?} has no room"));
            sound(&new);
            assert!(with(&new, kind).is_none());
            all = new;
        }
        for (kind, _) in &Kind::ALL[1..] {
            all = without(&all, *kind).unwrap();
            sound(&all);
        }
        assert!(without(&all, Pins).is_none() && without(&all, Apps).is_none() && all.len() == 1);
    }

    #[test]
    fn the_keys_move_and_size_one_a_step_at_a_time() {
        let blocks = Style::Balanced.blocks();
        let up = stepped(&blocks, Playing, Way::Up).unwrap();
        assert_eq!((at(&up, Playing).1, at(&up, Pins).1), (0, 3));
        let down = stepped(&up, Playing, Way::Down).unwrap();
        assert_eq!((at(&down, Playing).1, at(&down, Pins).1), (5, 0));
        assert!(stepped(&blocks, Pins, Way::Left).is_none() && stepped(&blocks, Pins, Way::Up).is_none());
        assert_eq!(at(&grown(&blocks, Pins, Way::Down).unwrap(), Pins), (0, 0, 8, 6));
        assert_eq!(at(&grown(&blocks, Pins, Way::Left).unwrap(), Pins), (0, 0, 7, 5));
        assert!(grown(&blocks, Calendar, Way::Left).is_none() && grown(&blocks, Calendar, Way::Right).is_none());
    }

    #[test]
    fn the_arrows_go_from_one_to_the_nearest() {
        let blocks = Style::Balanced.blocks();
        let to = |from, way| toward(&blocks, from, way);
        assert_eq!([to(Pins, Way::Right), to(Pins, Way::Down), to(Calendar, Way::Down), to(Date, Way::Left), to(Pins, Way::Up)], [Some(Calendar), Some(Playing), Some(Date), Some(Playing), None]);
    }
}
