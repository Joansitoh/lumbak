//! The things to do that the user writes in the Start menu's block: kept in a file of their own, one line each, and nowhere else.
use crate::store::{self, Value};
use std::io;
use std::path::Path;

const FILE: &str = "todo.toml";
/// The most there can be, and how long each, in letters.
const MOST: usize = 50;
const LONG: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thing {
    /// Its own while the program runs.
    pub id: u32,
    pub done: bool,
    pub text: String,
}

#[derive(Default)]
pub struct Todo {
    pub things: Vec<Thing>,
    next: u32,
}

impl Todo {
    pub fn load(dir: &Path) -> Todo {
        let mut todo = Todo::default();
        for line in store::load(dir, FILE).list("things").unwrap_or_default() {
            let (done, text) = line.strip_prefix("x ").map_or((false, line.strip_prefix("- ").unwrap_or(line)), |text| (true, text));
            if todo.add(text) {
                todo.things[0].done = done;
            }
        }
        todo.things.reverse();
        todo
    }

    pub fn save(&self, dir: &Path) -> io::Result<()> {
        let lines = self.things.iter().map(|t| format!("{} {}", if t.done { 'x' } else { '-' }, t.text)).collect();
        store::save(dir, FILE, &[("things", Value::List(lines))])
    }

    /// The newest is the first. False: it says nothing, or there are too many.
    pub fn add(&mut self, text: &str) -> bool {
        let text: String = text.trim().chars().take(LONG).collect();
        if text.is_empty() || self.things.len() >= MOST {
            return false;
        }
        self.next += 1;
        self.things.insert(0, Thing { id: self.next, done: false, text });
        true
    }

    /// Done, or not yet after all.
    pub fn turn(&mut self, id: u32) {
        self.things.iter_mut().filter(|t| t.id == id).for_each(|t| t.done = !t.done);
    }

    pub fn drop(&mut self, id: u32) {
        self.things.retain(|t| t.id != id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_there_the_next_time() {
        let dir = store::default_dir().join("todo");
        _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(Todo::load(&dir).things.is_empty());
        let mut todo = Todo::default();
        assert!(todo.add("  one ") && todo.add("x two") && todo.add("- three") && !todo.add(" \t"));
        todo.turn(todo.things[1].id);
        todo.drop(todo.things[2].id);
        todo.save(&dir).unwrap();
        let read = |todo: &Todo| todo.things.iter().map(|t| (t.done, t.text.clone())).collect::<Vec<_>>();
        assert_eq!(read(&todo), [(false, "- three".to_string()), (true, "x two".to_string())]);
        assert_eq!(read(&Todo::load(&dir)), read(&todo));
        (0..99).for_each(|_| _ = todo.add(&"ñ".repeat(999)));
        assert!(todo.things.len() == MOST && todo.things[0].text.chars().count() == LONG);
    }
}
