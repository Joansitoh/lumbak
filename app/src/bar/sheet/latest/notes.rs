//! What there is to tell of each version, out of the notes it comes with; and whether it is time to.
use super::*;

thread_local! {
    /// The marks of what had been told of before this nightly.
    pub(super) static KNOWN: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    #[cfg(test)]
    pub(super) static TRIED: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
}

pub(super) const NOTES: &str = include_str!(concat!(env!("OUT_DIR"), "/latest.md"));

/// What is to come in the next version, in a nightly; nothing in any other.
#[cfg(not(test))]
pub(super) const COMING: &str = include_str!(concat!(env!("OUT_DIR"), "/coming.md"));

pub(super) fn coming() -> &'static str {
    #[cfg(test)]
    return TRIED.get();
    #[cfg(not(test))]
    COMING
}

pub(super) fn nightly() -> bool {
    !coming().trim().is_empty()
}

/// A line by a number of its own, for what was told to be known without keeping it all. (An issue's number may be put at its end later.)
pub(super) fn mark(line: &str) -> String {
    let line = line.split(" (#").next().unwrap_or(line);
    format!("{:08x}", line.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193)))
}

pub(super) fn marks() -> Vec<String> {
    changes(coming()).iter().flat_map(|(_, lines)| lines).map(|line| mark(line)).collect()
}

/// The version it is about: the name of the newest section. Seen once, it doesn't come by itself again.
pub fn edition() -> &'static str {
    NOTES.lines().find_map(|line| line.strip_prefix("## ")).unwrap_or_default().trim()
}

/// Whether who saw what is new in `version` has seen this too: what is told is the same in 2.1.0 and in 2.1.4.
pub fn seen(version: &str) -> bool {
    let of = |version: &str| version.rsplit_once('.').map(|v| v.0.to_string());
    of(version).is_some_and(|it| of(edition()) == Some(it))
}

/// Whether what is new is to come by itself, to who has that `State`.
pub fn due(state: &State) -> bool {
    if nightly() { marks().iter().any(|mark| !state.news_lines.contains(mark)) } else { !seen(&state.news_seen) }
}

/// It has come, or there is no need to; and what it tells first is what is new since the nightly before. Whether `state` is another now.
pub fn told(state: &mut State) -> bool {
    let due = due(state);
    if due && nightly() {
        state.news_known = std::mem::replace(&mut state.news_lines, marks());
    } else if due {
        state.news_seen = edition().into();
    }
    KNOWN.with_borrow_mut(|known| known.clone_from(&state.news_known));
    due
}

/// The changes in those notes, of that version and of those before it with the same two first numbers, under each heading. (What is bold
/// there is only said.)
pub(super) fn changes(notes: &str) -> Vec<(&'static str, Vec<String>)> {
    let (mut all, mut on) = (["New", "Improved", "Fixed"].map(|name| (name, Vec::new())), None);
    for line in notes.lines() {
        if let Some(name) = line.strip_prefix("### ") {
            on = all.iter().position(|(one, _)| *one == name.trim());
        } else if let (Some(what), Some(on)) = (line.strip_prefix("- "), on) {
            all[on].1.push(what.trim().replace("**", ""));
        }
    }
    all.into_iter().filter(|(_, some)| !some.is_empty()).collect()
}

/// What the list says, from its top: headings, with how many there are under each, a word on it all, and the changes.
pub(super) fn lines() -> Vec<(Kind, String)> {
    let name = |name: &str| match name {
        "New" => crate::say("New", "Nuevo"),
        "Improved" => crate::say("Improved", "Mejorado"),
        _ => crate::say("Fixed", "Corregido"),
    };
    let under = |name: &str, some: Vec<String>| {
        let head = (Kind::Head, format!("{name}  ·  {}", some.len()));
        (!some.is_empty()).then_some(head).into_iter().chain(some.into_iter().map(|line| (Kind::Change, line))).collect::<Vec<_>>()
    };
    if !nightly() {
        return changes(NOTES).into_iter().flat_map(|(one, some)| under(name(one), some)).collect();
    }
    let mut all = vec![(Kind::Word, crate::say("This is a nightly: what is new in it is in beta, and may be unfinished or change.", "Esto es una nightly: lo nuevo está en beta, y puede estar sin acabar o cambiar.").to_string())];
    let mut before = Vec::new();
    for (one, some) in changes(coming()) {
        let (old, new): (Vec<_>, Vec<_>) = KNOWN.with_borrow(|known| some.into_iter().partition(|line| known.contains(&mark(line))));
        all.extend(under(if one == "New" { crate::say("New, in beta", "Nuevo, en beta") } else { name(one) }, new));
        before.extend(old);
    }
    all.extend(under(crate::say("From the nightlies before", "De las nightlys anteriores"), before));
    all
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Kind {
    Head,
    Word,
    Change,
}
