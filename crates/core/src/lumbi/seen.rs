//! How what is in a window is told to who thinks: each thing with its number, by where it is, with how it is; and after a step
//! only what is another than before. A thing keeps its number for as long as its window is the one looked at.
use super::judge::Kind;
use crate::search::fold;
use std::fmt::Write;

type Sides = (i32, i32, i32, i32);

/// (With no `Debug`: it is what somebody has on their screen.)
#[derive(Clone, PartialEq)]
pub struct Thing {
    pub number: u32,
    pub kind: Kind,
    pub name: String,
    /// How it is, in a few words; empty, if there is nothing to say.
    pub state: String,
    pub at: Sides,
}

/// What a control says of itself, as Windows' accessibility tells it. None: it isn't of those that say it.
#[derive(Default)]
pub struct Says { pub on: Option<bool>, pub chosen: Option<bool>, pub open: Option<bool>, pub holds: Option<String> }

/// The most that is told of what a box says, in letters; and of what is new after a step, in things.
const HOLDS: usize = 120;
const NEW: usize = 40;

impl Says {
    pub fn told(self) -> String {
        let mut all: Vec<String> = Vec::new();
        if let Some(on) = self.on { all.push(if on { "on" } else { "off" }.into()); }
        if self.chosen == Some(true) { all.push("chosen".into()); }
        if let Some(open) = self.open { all.push(if open { "open" } else { "shut" }.into()); }
        if let Some(holds) = self.holds {
            // (Somebody else's words, in one line, and with no quotes to end their own.)
            let line: String = holds.split(|c: char| c.is_whitespace() || c.is_control()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ").replace('"', "'");
            all.push(if line.is_empty() { "empty".into() } else { format!("says \"{}{}\"", line.chars().take(HOLDS).collect::<String>(), if line.chars().count() > HOLDS { "…" } else { "" }) });
        }
        all.join(", ")
    }
}

const PARTS: [&str; 5] = ["At the top", "On the left", "In the middle", "On the right", "At the bottom"];

/// Which part of the window that is in.
pub fn part((l, t, r, b): Sides, (wl, wt, wr, wb): Sides) -> usize {
    let of = |from: i32, to: i32, a: i32, z: i32| ((from as f32 + to as f32) / 2.0 - a as f32) / ((z - a).max(1) as f32);
    let (x, y) = (of(l, r, wl, wr), of(t, b, wt, wb));
    if y < 0.12 { 0 } else if y > 0.88 { 4 } else if x < 0.26 { 1 } else if x > 0.76 { 3 } else { 2 }
}

impl Thing {
    pub fn told(&self) -> String {
        let state = if self.state.is_empty() { String::new() } else { format!(" ({})", self.state) };
        format!("{} {} \"{}\"{state}", self.number, self.kind.name(), self.name)
    }
}

/// All of them, by where they are, with a `*` on those that weren't there `before`; so many at most.
pub fn listed(things: &[Thing], window: Sides, before: &dyn Fn(u32) -> bool, most: usize) -> String {
    let mut told = String::new();
    let mut left = most;
    for (n, name) in PARTS.iter().enumerate() {
        let here: Vec<&Thing> = things.iter().filter(|t| part(t.at, window) == n).collect();
        if here.is_empty() || left == 0 { continue }
        _ = writeln!(told, "{name}:");
        for thing in here.iter().take(left) { _ = writeln!(told, "{}{}", thing.told(), if before(thing.number) { "" } else { " *" }); }
        left -= here.len().min(left);
    }
    if things.len() > most { _ = writeln!(told, "(There are {} more: use find.)", things.len() - most); }
    told
}

/// What is another than it was, from one look to the next. Empty: nothing is.
pub fn changed(was: &[Thing], is: &[Thing]) -> String {
    let mut told = String::new();
    let new: Vec<&Thing> = is.iter().filter(|t| !was.iter().any(|w| w.number == t.number)).collect();
    let other = is.iter().filter(|t| was.iter().any(|w| w.number == t.number && (&w.state, &w.name) != (&t.state, &t.name)));
    let other: Vec<String> = other.take(NEW).map(Thing::told).collect();
    let gone = was.iter().filter(|w| !is.iter().any(|t| w.number == t.number)).count();
    if !other.is_empty() { _ = writeln!(told, "Now: {}.", other.join("; ")); }
    if !new.is_empty() {
        _ = writeln!(told, "New: {}{}.", new.iter().take(NEW).map(|t| t.told()).collect::<Vec<_>>().join("; "), if new.len() > NEW { format!("; and {} more", new.len() - NEW) } else { String::new() });
    }
    if gone > 0 { _ = writeln!(told, "No longer there: {gone}."); }
    told
}

/// The name has all those words, however they are written.
pub fn has(name: &str, words: &str) -> bool {
    let name = fold(name);
    let words = fold(words);
    let mut all = words.split_whitespace().peekable();
    all.peek().is_some() && all.all(|w| name.contains(w))
}

/// The one that is called so: by its whole name or, if there is only one, by some of its words. What is only a text gives way to
/// what can be pressed. Else, how many there are.
pub fn called<'a>(things: &'a [Thing], name: &str) -> Result<&'a Thing, usize> {
    let one = |all: Vec<&'a Thing>| -> Result<&'a Thing, usize> {
        let real: Vec<&Thing> = all.iter().copied().filter(|t| t.kind != Kind::Other).collect();
        match (&real[..], &all[..]) { ([one], _) | ([], [one]) => Ok(one), _ => Err(all.len()) }
    };
    let whole = fold(name);
    match one(things.iter().filter(|t| fold(&t.name) == whole).collect()) {
        Err(0) => one(things.iter().filter(|t| has(&t.name, name)).collect()),
        found => found,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thing(number: u32, kind: Kind, name: &str, state: &str, at: Sides) -> Thing { Thing { number, kind, name: name.into(), state: state.into(), at } }

    const WINDOW: Sides = (-1000, 0, 0, 800);

    #[test]
    fn it_is_told_by_where_it_is_with_what_is_new() {
        let all = [thing(1, Kind::Item, "Ana", "chosen", (-990, 300, -800, 330)), thing(2, Kind::Edit, "Message @Ana", "says \"hola\"", (-700, 750, -100, 790)), thing(3, Kind::Button, "Call", "", (-80, 5, -50, 30)), thing(4, Kind::Item, "Luis", "", (-990, 340, -800, 370))];
        let told = listed(&all, WINDOW, &|n| n != 4, 10);
        assert_eq!(told, "At the top:\n3 button \"Call\"\nOn the left:\n1 item \"Ana\" (chosen)\n4 item \"Luis\" *\nAt the bottom:\n2 text box \"Message @Ana\" (says \"hola\")\n");
        assert!(listed(&all, WINDOW, &|_| true, 2).ends_with("(There are 2 more: use find.)\n"));
    }

    #[test]
    fn after_a_step_only_what_changed_is_told() {
        let at = (0, 0, 1, 1);
        let was = [thing(1, Kind::Item, "Ana", "", at), thing(2, Kind::Edit, "Search", "empty", at), thing(3, Kind::Button, "X", "", at)];
        let is = [thing(1, Kind::Item, "Ana", "", at), thing(2, Kind::Edit, "Search", "says \"a\"", at), thing(4, Kind::Item, "Ana María", "", at)];
        assert_eq!(changed(&was, &is), "Now: 2 text box \"Search\" (says \"a\").\nNew: 4 item \"Ana María\".\nNo longer there: 1.\n");
        assert_eq!(changed(&is, &is), "");
    }

    #[test]
    fn a_control_is_found_by_its_words() {
        let at = (0, 0, 1, 1);
        let all = [thing(1, Kind::Other, "Buscar", "", at), thing(2, Kind::Edit, "Buscar", "", at), thing(3, Kind::Item, "Ana, en línea", "", at), thing(4, Kind::Item, "Ana María", "", at), thing(5, Kind::Other, "Hoy", "", at)];
        assert_eq!(["buscar", "en linea", "ana", "nadie", "hoy"].map(|w| called(&all, w).map(|t| t.number)), [Ok(2), Ok(3), Err(2), Err(0), Ok(5)]);
        assert!(has("Mensajes de Ana", "ana mensajes") && !has("Ana", " "));
    }

    #[test]
    fn how_a_thing_is_in_one_line() {
        assert_eq!(Says { on: Some(true), holds: Some("a \"b\"\r\nc".into()), ..Default::default() }.told(), "on, says \"a 'b' c\"");
        assert_eq!((Says { chosen: Some(false), ..Default::default() }.told(), Says { holds: Some(" ".into()), ..Default::default() }.told()), (String::new(), "empty".to_string()));
        assert!(Says { holds: Some("x".repeat(500)), ..Default::default() }.told().ends_with("…\""));
    }
}
