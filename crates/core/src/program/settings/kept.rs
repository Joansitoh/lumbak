//! How each option is kept in the file. Most say it all by their type ([`Kept`]); those with a way of their own name it in the table
//! ([`super::Settings`], after `as`): a module here, with what reads it and what writes it down.
use super::*;

/// What is written down as one of a few words, each with its own.
pub(super) trait Words: Copy + PartialEq + 'static {
    const WORDS: &'static [(Self, &'static str)];

    fn word(self) -> &'static str {
        Self::WORDS.iter().find(|(what, _)| *what == self).map_or("", |(_, word)| word)
    }

    fn called(word: &str) -> Option<Self> {
        Self::WORDS.iter().find(|(_, one)| *one == word).map(|(what, _)| *what)
    }
}

/// Things to choose one of, each with its word in the file. (`ALL` has them in the order of the enum.)
macro_rules! words {
    ($($(#[$about:meta])* pub enum $name:ident { $($(#[$one:meta])* $what:ident = $word:literal,)* })*) => {$(
        $(#[$about])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($(#[$one])* $what,)* }

        impl $name {
            pub const ALL: [($name, &'static str); [$($word),*].len()] = [$(($name::$what, $word)),*];
        }

        impl Words for $name {
            const WORDS: &'static [(Self, &'static str)] = &$name::ALL;
        }
    )*};
}

/// Those that have their words elsewhere.
macro_rules! worded {
    ($($name:ty = $words:expr;)*) => {$(
        impl Words for $name {
            const WORDS: &'static [(Self, &'static str)] = &$words;
        }
    )*};
}

worded! {
    Edge = hook::EDGES;
    Section = Section::ALL;
    Tile = Tile::ALL;
    Card = Card::ALL;
    Kind = Kind::ALL;
}

/// The options, each said once: `name: Type = what it is until somebody chooses;`, with no `=` if that is the type's own. After `as`, the way
/// it is kept, if it isn't its type's; after `=>`, what is made of what was read. The name is its key in the file, where they are in this order.
macro_rules! options {
    (@first) => { Default::default() };
    (@first $first:expr) => { $first };
    (@way $do:ident) => { kept::plain::$do };
    (@way $do:ident $way:ident) => { kept::$way::$do };
    (@settle $read:expr) => { $read };
    (@settle $read:expr, $settle:expr) => { kept::settled($read, $settle) };
    ($(#[$all:meta])* pub struct $settings:ident { $($(#[$about:meta])* $name:ident: $type:ty $(as $way:ident)? $(= $first:expr)? $(=> $settle:expr)?;)* }) => {
        $(#[$all])*
        pub struct $settings { $($(#[$about])* pub $name: $type,)* }

        impl Default for $settings {
            fn default() -> Self {
                $settings { $($name: options!(@first $($first)?),)* }
            }
        }

        impl $settings {
            /// What the file says of each by itself. What is missing or wrong keeps its default.
            fn each(t: &Table) -> Self {
                let d = $settings::default();
                $settings { $($name: options!(@settle options!(@way read $($way)?)(t, stringify!($name), d.$name) $(, $settle)?),)* }
            }

            pub(crate) fn values(&self) -> Vec<(&'static str, Value)> {
                let mut all = Vec::new();
                $(options!(@way write $($way)?)(&self.$name, stringify!($name), &mut all);)*
                all
            }
        }
    };
}

pub(super) fn settled<T>(read: T, settle: impl FnOnce(T) -> T) -> T {
    settle(read)
}

type All = Vec<(&'static str, Value)>;

/// One value under its key, as its type has it. (None: it isn't one of these.)
pub(super) trait Kept: Sized {
    fn of(value: &Value) -> Option<Self>;
    fn value(&self) -> Value;
}

pub(super) mod plain {
    use super::*;

    pub fn read<T: Kept>(t: &Table, key: &str, first: T) -> T {
        t.get(key).and_then(T::of).unwrap_or(first)
    }

    pub fn write<T: Kept>(what: &T, key: &'static str, all: &mut All) {
        all.push((key, what.value()));
    }
}

/// A type that is in the file as a text, or as a list of them: how it is made of that, and that of it.
macro_rules! kept {
    ($($kind:ident $type:ty: $of:expr, $told:expr;)*) => {$(
        impl Kept for $type {
            fn of(value: &Value) -> Option<Self> {
                let of: fn(&kept!(@ $kind)) -> Option<Self> = $of;
                if let Value::$kind(is) = value { of(is) } else { None }
            }

            fn value(&self) -> Value {
                let told: fn(&Self) -> kept!(@ $kind) = $told;
                Value::$kind(told(self))
            }
        }
    )*};
    (@ Bool) => { bool };
    (@ Int) => { i64 };
    (@ Text) => { String };
    (@ List) => { Vec<String> };
}

kept! {
    Bool bool: |is| Some(*is), |is| *is;
    // (The nearest it can be; what is less than that, or more, each option says.)
    Int u8: |n| Some((*n).clamp(0, 255) as u8), |n| (*n).into();
    Text String: |text| Some(text.clone()), String::clone;
    List Vec<String>: |all| Some(all.clone()), Vec::clone;
    Text Tint: |text| Some(Tint::parse(text)), |tint| tint.text();
    Text Accent: |text| Some(Accent::parse(text)), |accent| accent.text();
    Text Language: |code| Language::ALL.iter().find(|l| l.1 == code).map(|l| l.0), |language| language.code().into();
    Text After: |name| After::ALL.into_iter().find(|after| after.name() == name), |after| after.name().into();
    List Menu: |lines| Some(Menu::read(lines)), Menu::lines;
    List Vec<Ai>: |ids| Some(each_once(ids.iter().filter_map(|id| Ai::of(id)))), |all| all.iter().map(|ai| ai.id()).collect();
    List Vec<Mailbox>: |lines| Some(each_once(lines.iter().filter_map(|line| Mailbox::read(line)))), |all| all.iter().map(Mailbox::line).collect();
    List Vec<(Tile, Shortcut)>: |lines| Some(shortcut::read(lines)), |keys| shortcut::lines(keys);
    // (Each account is there once, and so is each part.)
    List Vec<(Ai, String)>: |lines| Some(first_of(lines.iter().filter_map(|line| line.split_once('=')).filter_map(|(id, name)| Ai::of(id).zip(ai::called(name))), |a| a.0)), |all| all.iter().map(|(ai, name)| format!("{}={name}", ai.id())).collect();
    List Vec<Hook>: |lines| Some(first_of(lines.iter().filter_map(|line| Hook::read(line)), |hook| hook.part)), |all| all.iter().filter_map(Hook::told).collect();
}

impl<T: Words> Kept for T {
    fn of(value: &Value) -> Option<Self> {
        if let Value::Text(word) = value { T::called(word) } else { None }
    }

    fn value(&self) -> Value {
        Value::Text(self.word().into())
    }
}

/// Each once, and none that isn't known.
impl<T: Words> Kept for Vec<T> {
    fn of(value: &Value) -> Option<Self> {
        if let Value::List(words) = value { Some(known(words)) } else { None }
    }

    fn value(&self) -> Value {
        Value::List(self.iter().map(|what| what.word().into()).collect())
    }
}

fn known<T: Words>(words: &[String]) -> Vec<T> {
    each_once(words.iter().filter_map(|word| T::called(word)))
}

fn each_once<T: Clone + PartialEq>(all: impl Iterator<Item = T>) -> Vec<T> {
    first_of(all, T::clone)
}

/// Without those that are, by `by`, as one before them.
fn first_of<T, K: PartialEq>(all: impl Iterator<Item = T>, by: fn(&T) -> K) -> Vec<T> {
    let mut found: Vec<T> = Vec::new();
    for what in all {
        if found.iter().all(|one| by(one) != by(&what)) {
            found.push(what);
        }
    }
    found
}

// ---- Those with a way of their own

/// 0 to 100, in the file from 0.0 to 1.0.
pub(super) mod hundredths {
    use super::*;

    pub fn read(t: &Table, key: &str, first: u8) -> u8 {
        t.real(key).map_or(first, |v| (v * 100.0).round().clamp(0.0, 100.0) as u8)
    }

    pub fn write(what: &u8, key: &'static str, all: &mut All) {
        all.push((key, Value::Real(*what as f64 / 100.0)));
    }
}

/// The id of a theme there is (`crate::theme`).
pub(super) mod theme {
    use super::*;

    pub fn read(t: &Table, key: &str, first: &'static str) -> &'static str {
        t.text(key).map_or(first, |id| crate::theme::named(id).id)
    }

    pub fn write(what: &&str, key: &'static str, all: &mut All) {
        all.push((key, Value::Text(what.to_string())));
    }
}

/// It has another key than its name. (Once, a joined clock had the month whatever this said: those who had it so keep it.)
pub(super) mod month {
    use super::*;

    pub fn read(t: &Table, key: &str, _: bool) -> bool {
        t.flag("month_on_clock").unwrap_or_else(|| [key, "clock_in_status"].iter().any(|key| t.flag(key) == Some(true)))
    }

    pub fn write(what: &bool, _: &str, all: &mut All) {
        all.push(("month_on_clock", Value::Bool(*what)));
    }
}

/// Four keys.
pub(super) mod search {
    use super::*;

    pub fn read(t: &Table, _: &str, first: Search) -> Search {
        Search {
            folders: plain::read(t, "search_folders", first.folders),
            leave_out: plain::read(t, "search_leave_out", first.leave_out),
            hidden: plain::read(t, "search_hidden", first.hidden),
            windows: plain::read(t, "search_windows", first.windows),
        }
    }

    pub fn write(what: &Search, _: &str, all: &mut All) {
        plain::write(&what.folders, "search_folders", all);
        plain::write(&what.leave_out, "search_leave_out", all);
        plain::write(&what.hidden, "search_hidden", all);
        plain::write(&what.windows, "search_windows", all);
    }
}

/// Eight keys.
pub(super) mod icon_look {
    use super::*;

    pub fn read(t: &Table, _: &str, first: IconLook) -> IconLook {
        IconLook {
            tint: plain::read(t, "icon_tint", first.tint),
            strength: hundredths::read(t, "icon_tint_strength", first.strength),
            // (What it was before it could be of any colour is read too.)
            plate: t.text("icon_plate").map_or(first.plate, Tint::parse_plate),
            round: hundredths::read(t, "icon_plate_corners", first.round),
            border: plain::read(t, "icon_border", first.border),
            thick: hundredths::read(t, "icon_border_width", first.thick),
            glow: hundredths::read(t, "icon_glow", first.glow),
            scale: hundredths::read(t, "icon_scale", first.scale),
        }
        .within()
    }

    pub fn write(what: &IconLook, _: &str, all: &mut All) {
        plain::write(&what.tint, "icon_tint", all);
        hundredths::write(&what.strength, "icon_tint_strength", all);
        plain::write(&what.plate, "icon_plate", all);
        hundredths::write(&what.round, "icon_plate_corners", all);
        plain::write(&what.border, "icon_border", all);
        hundredths::write(&what.thick, "icon_border_width", all);
        hundredths::write(&what.glow, "icon_glow", all);
        hundredths::write(&what.scale, "icon_scale", all);
    }
}

/// The parts, by their words; and with them, how many are at each end.
pub(super) mod order {
    use super::*;

    pub fn read(t: &Table, _: &str, _: Order) -> Order {
        ordered(t).0
    }

    pub fn write(what: &Order, key: &'static str, all: &mut All) {
        plain::write(&what.to_vec(), key, all);
    }
}

/// Below zero: the look says.
pub(super) mod cuts {
    use super::*;

    pub fn read(t: &Table, _: &str, _: Option<Cuts>) -> Option<Cuts> {
        ordered(t).1
    }

    pub fn write(what: &Option<Cuts>, _: &str, all: &mut All) {
        all.push(("order_left", Value::Int(what.map_or(-1, |cuts| cuts.0 as i64))));
        all.push(("order_right", Value::Int(what.map_or(-1, |cuts| cuts.1 as i64))));
    }
}

/// It is never in the file.
pub(super) mod nowhere {
    use super::*;

    pub fn read<T>(_: &Table, _: &str, first: T) -> T {
        first
    }

    pub fn write<T>(_: &T, _: &str, _: &mut All) {}
}

/// The parts in the order of the file, and how many the user took to each end. A file of before there was one of these: it
/// comes after the other (or, with 0, before it), at the end where that one is, and the rest stays as the user put it.
fn ordered(t: &Table) -> (Order, Option<Cuts>) {
    let end = |key| t.int(key).and_then(|n| usize::try_from(n).ok());
    let mut cuts = end("order_left").zip(end("order_right"));
    // (One that was at that place, and is no longer in lumbak: whoever was beside it stays at its end.)
    if let (Some((left, right)), Some(list)) = (&mut cuts, t.list("order")) && let Some(at) = list.iter().position(|part| part == "lumbi") {
        if at < *left {
            *left -= 1;
        } else if list.len() - at <= *right {
            *right -= 1;
        }
    }
    let order = t.list("order").and_then(|list| {
        let mut parts = known(list);
        for (new, other, after) in [(Part::Ai, Part::Load, 1), (Part::Devices, Part::Ai, 1), (Part::Talk, Part::Devices, 1), (Part::Notes, Part::Status, 0)] {
            if !parts.contains(&new) {
                let at = parts.iter().position(|p| *p == other)?;
                match &mut cuts {
                    Some((left, _)) if at < *left => *left = left.saturating_add(1),
                    Some((_, right)) if parts.len() - at <= *right => *right = right.saturating_add(1),
                    _ => {}
                }
                parts.insert(at + after, new);
            }
        }
        parts.try_into().ok()
    });
    (order.unwrap_or(Part::FIRST), cuts.filter(|(left, right)| left.saturating_add(*right) <= Part::ALL.len()))
}
