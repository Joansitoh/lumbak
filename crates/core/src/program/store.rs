//! What `settings.toml` and `state.toml` share: where they live, a reader and writer for the bit of
//! TOML they use, and a save that never leaves half a file.
//!
//! One `key = value` per line; a value is a string, `true`/`false`, a number or a list of strings.
//! Strings know the escapes `\\`, `\"` and `\uXXXX` (for control characters: nothing can break a line).
use std::borrow::Cow;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;
use std::{env, fs, process, thread};

const HEADER: &str = "# Written by lumbak. You can edit the values; comments and unknown keys are lost when lumbak saves.\n";

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Real(f64),
    Text(String),
    List(Vec<String>),
}

/// The lines of a file that could be read.
#[derive(Debug, Default, PartialEq)]
pub struct Table {
    values: Vec<(String, Value)>,
    /// Some line made no sense.
    damaged: bool,
}

impl Table {
    pub(crate) fn of(values: Vec<(String, Value)>) -> Table {
        Table { values, damaged: false }
    }
    /// A key written twice: the last one counts.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.values.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    pub fn flag(&self, key: &str) -> Option<bool> {
        if let Some(Value::Bool(b)) = self.get(key) { Some(*b) } else { None }
    }
    pub fn int(&self, key: &str) -> Option<i64> {
        if let Some(Value::Int(n)) = self.get(key) { Some(*n) } else { None }
    }
    /// A number, with decimals or without.
    pub fn real(&self, key: &str) -> Option<f64> {
        match self.get(key) {
            Some(Value::Real(n)) => Some(*n),
            Some(Value::Int(n)) => Some(*n as f64),
            _ => None,
        }
    }
    pub fn text(&self, key: &str) -> Option<&str> {
        if let Some(Value::Text(t)) = self.get(key) { Some(t) } else { None }
    }
    pub fn list(&self, key: &str) -> Option<&[String]> {
        if let Some(Value::List(l)) = self.get(key) { Some(l) } else { None }
    }
    /// All that could be read, as it comes.
    pub fn entries(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.values.iter().map(|(key, value)| (key.as_str(), value))
    }
    /// Whether some line made no sense.
    pub fn is_damaged(&self) -> bool {
        self.damaged
    }
    /// Every list whose key starts so, as they come.
    pub fn lists(&self, start: &str) -> impl Iterator<Item = &[String]> {
        self.values.iter().filter(move |(k, _)| k.starts_with(start)).filter_map(|(_, v)| if let Value::List(l) = v { Some(&l[..]) } else { None })
    }
}

/// `%LOCALAPPDATA%\lumbak`; v1 keeps its own in `%APPDATA%\lumbak`. In this crate's tests, a folder
/// of theirs. Another crate's tests don't get that one: they pass their own folder to `load` and `save`.
pub fn default_dir() -> PathBuf {
    if cfg!(test) {
        return env::temp_dir().join(format!("lumbak2-tests-{}", process::id()));
    }
    env::var_os("LOCALAPPDATA").map_or_else(env::temp_dir, PathBuf::from).join(crate::names::FOLDER)
}

// ---- Text

/// Never fails: a line that makes no sense is left out and noted.
pub fn parse(text: &str) -> Table {
    let mut table = Table::default();
    for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match parse_line(line) {
            Some(entry) => table.values.push(entry),
            None => table.damaged = true,
        }
    }
    table
}

fn parse_line(line: &str) -> Option<(String, Value)> {
    let (key, rest) = line.split_once('=')?;
    let key = key.trim_end();
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
        return None;
    }
    let (value, rest) = parse_value(rest.trim_start())?;
    let rest = rest.trim_start();
    (rest.is_empty() || rest.starts_with('#')).then(|| (key.to_string(), value))
}

/// A value and what comes after it.
fn parse_value(s: &str) -> Option<(Value, &str)> {
    if let Some(s) = s.strip_prefix('"') {
        return parse_string(s).map(|(t, rest)| (Value::Text(t), rest));
    }
    if let Some(s) = s.strip_prefix('[') {
        let (mut list, mut s) = (Vec::new(), s.trim_start());
        while !s.starts_with(']') {
            let (item, rest) = parse_string(s.strip_prefix('"')?)?;
            list.push(item);
            s = rest.trim_start();
            match s.strip_prefix(',') {
                Some(rest) => s = rest.trim_start(),
                None if s.starts_with(']') => {}
                None => return None,
            }
        }
        return Some((Value::List(list), &s[1..]));
    }
    let (word, rest) = s.split_at(s.find([' ', '\t', '#']).unwrap_or(s.len()));
    let value = match word {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ if word.contains('.') => Value::Real(word.parse().ok().filter(|n: &f64| n.is_finite())?),
        _ => Value::Int(word.parse().ok()?),
    };
    Some((value, rest))
}

/// `s` starts after the opening quote.
fn parse_string(s: &str) -> Option<(String, &str)> {
    let (mut out, mut chars) = (String::new(), s.chars());
    loop {
        match chars.next()? {
            '"' => return Some((out, chars.as_str())),
            '\\' => match chars.next()? {
                c @ ('\\' | '"') => out.push(c),
                'u' => {
                    let hex = chars.as_str().get(..4)?;
                    out.push(char::from_u32(u32::from_str_radix(hex, 16).ok()?)?);
                    chars = chars.as_str()[4..].chars();
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
}

pub fn write<K: AsRef<str>>(values: &[(K, Value)]) -> String {
    let mut out = HEADER.to_string();
    for (key, value) in values {
        let value = match value {
            Value::Bool(b) => b.to_string(),
            Value::Int(i) => i.to_string(),
            Value::Real(n) => format!("{n:?}"), // (1 is "1.0")
            Value::Text(t) => quote(t),
            Value::List(l) => format!("[{}]", l.iter().map(|t| quote(t)).collect::<Vec<_>>().join(", ")),
        };
        out += &format!("{} = {value}\n", key.as_ref());
    }
    out
}

/// (Written as JSON writes it too.)
pub(crate) fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '\\' | '"' => out.extend(['\\', c]),
            c if c.is_control() => out += &format!("\\u{:04X}", c as u32),
            c => out.push(c),
        }
    }
    out + "\""
}

// ---- Files

/// Files that are there but couldn't be read, so what the program has is the defaults and not the
/// user's. Saving over one of them would lose the user's pins: `save` refuses until a `load` works.
static UNREAD: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

fn unread() -> MutexGuard<'static, Vec<PathBuf>> {
    UNREAD.lock().unwrap_or_else(|e| e.into_inner())
}

/// The file `name` in `dir`; empty if there is none.
pub fn load(dir: &Path, name: &str) -> Table {
    settle();
    let path = dir.join(name);
    let read = read(&path);
    let mut unread = unread();
    unread.retain(|p| *p != path);
    read.unwrap_or_else(|_| {
        unread.push(path);
        Table::default()
    })
}

/// A file that is busy (an antivirus, an editor half way through writing it) or makes no sense at all
/// is tried again for a moment. If it still makes no sense it is moved to `<name>.bad`. One with only
/// some lines wrong stays, the rest of it counts, and the `.bad` is a copy.
fn read(path: &Path) -> io::Result<Table> {
    let bad = path.with_added_extension("bad");
    for last in (0..10).map(|i| i == 9) {
        match fs::read(path) {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes);
                let table = parse(&text);
                if !table.values.is_empty() || !table.damaged {
                    if table.damaged || matches!(text, Cow::Owned(_)) {
                        fs::copy(path, &bad)?;
                    }
                    return Ok(table);
                }
                if last {
                    return fs::rename(path, &bad).map(|()| Table::default());
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Table::default()),
            Err(e) if last => return Err(e),
            Err(_) => {}
        }
        thread::sleep(Duration::from_millis(50));
    }
    unreachable!("the last try returns")
}

/// Written whole beside the real file, then renamed over it: a power cut leaves the old one or the
/// new one. The temporary file is this process' own, since Settings is another process.
pub fn save<K: AsRef<str>>(dir: &Path, name: &str, values: &[(K, Value)]) -> io::Result<()> {
    let path = dir.join(name);
    if unread().contains(&path) {
        return Err(io::Error::other(format!("{name} couldn't be read, so it is not written over: load it again first")));
    }
    replace(&path, write(values).as_bytes())
}

// ---- Behind

/// What waits to be written, in the order it was said; and whether one is being written now.
static BEHIND: Mutex<Behind> = Mutex::new(Behind { on: false, busy: false, waits: Vec::new() });
static TOLD: Condvar = Condvar::new();

struct Behind {
    on: bool,
    busy: bool,
    waits: Vec<(PathBuf, String)>,
}

fn behind() -> MutexGuard<'static, Behind> {
    BEHIND.lock().unwrap_or_else(|e| e.into_inner())
}

/// From now on what [`save_behind`] is told is written by a thread of its own: the disk may take its time, and nothing of what is on
/// the screen waits for it. Who ends the program has to [`settle`].
pub fn write_behind() {
    if !std::mem::replace(&mut behind().on, true) {
        crate::aside::spawn(|| loop {
            let mut all = TOLD.wait_while(behind(), |all| all.waits.is_empty()).unwrap_or_else(|e| e.into_inner());
            let (path, text) = all.waits.remove(0);
            all.busy = true;
            drop(all);
            if let Err(e) = replace(&path, text.as_bytes()) {
                eprintln!("lumbak: {} wasn't written: {e}", path.file_name().unwrap_or_default().to_string_lossy());
            }
            behind().busy = false;
            TOLD.notify_all();
        });
    }
}

/// As [`save`], but it only says what is to be written. A file that still waited is written once, as it is now.
pub fn save_behind<K: AsRef<str>>(dir: &Path, name: &str, values: &[(K, Value)]) -> io::Result<()> {
    let mut all = behind();
    if !all.on {
        drop(all);
        return save(dir, name, values);
    }
    let path = dir.join(name);
    if unread().contains(&path) {
        return save(dir, name, values); // (which says why not)
    }
    all.waits.retain(|one| one.0 != path);
    all.waits.push((path, write(values)));
    drop(all);
    TOLD.notify_all();
    Ok(())
}

/// Until all that waited is written, or a while has gone: the disk of a PC that shuts down may never answer.
pub fn settle() {
    _ = TOLD.wait_timeout_while(behind(), Duration::from_secs(3), |all| all.on && (all.busy || !all.waits.is_empty()));
}

/// The same with any file, whatever is in it. Its folder is made if there is none.
pub fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    path.parent().map_or(Ok(()), fs::create_dir_all)?;
    let tmp = path.with_added_extension(format!("{}.tmp", process::id()));
    let written = fs::File::create(&tmp).and_then(|mut f| {
        f.write_all(bytes)?;
        f.sync_all() // on the disk before the rename is
    });
    written.and_then(|()| fs::rename(&tmp, path)).inspect_err(|_| _ = fs::remove_file(&tmp))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An empty folder for one test.
    fn folder(name: &str) -> PathBuf {
        let dir = default_dir().join(name);
        _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn what_is_written_behind_is_there_once_it_settles_and_is_the_last_that_was_said() {
        let dir = folder("behind");
        write_behind();
        for n in 0..50 { save_behind(&dir, "a.toml", &[("n", Value::Int(n))]).unwrap() }
        save_behind(&dir, "b.toml", &[("n", Value::Int(7))]).unwrap();
        settle();
        assert_eq!((load(&dir, "a.toml").int("n"), load(&dir, "b.toml").int("n")), (Some(49), Some(7)));
        assert!(fs::read_dir(&dir).unwrap().count() == 2, "nothing half written stays");
    }

    #[test]
    fn what_is_written_is_read_back() {
        let nasty = "C:\\a \"b\"\\ñ # = ],[\r\n\t\0\u{7f}\u{2028}😀";
        let values = [
            ("yes", Value::Bool(true)),
            ("n", Value::Int(i64::MIN)),
            ("part", Value::Real(0.85)),
            ("whole", Value::Real(1.0)),
            ("text", Value::Text(nasty.into())),
            ("none", Value::List(vec![])),
            ("list", Value::List(vec![nasty.into(), String::new()])),
        ];
        let table = parse(&write(&values));
        assert!(!table.damaged);
        assert_eq!(table.values, values.map(|(k, v)| (k.to_string(), v)));
    }

    #[test]
    fn hand_edited_lines() {
        let t = parse("\u{feff}# mine\r\n\r\n  a=1# one\r\nb = [ \"x\" ,\"y\", ] # two\r\na = 2\r\n");
        assert!(!t.damaged);
        assert_eq!(t.get("a"), Some(&Value::Int(2)));
        assert_eq!(t.list("b").unwrap(), ["x", "y"]);
        assert_eq!((t.flag("a"), t.text("a"), t.list("a"), t.get("c")), (None, None, None, None));
    }

    #[test]
    fn wrong_lines_are_left_out() {
        for line in [
            "a", "a =", "= 1", "a b = 1", "[a]", "a = \"x", "a = \"x\\", "a = \"\\q\"", "a = \"\\u12\"", "a = \"\\u12ñ\"", "a = \"\\uD800\"",
            "a = [", "a = [\"x\"", "a = [\"x\",", "a = [,]", "a = [1]", "a = [\"x\" \"y\"]", "a = \"x\" y", "a = 1.5.2", "a = .", "a = inf", "a = 1e3", "a = 99999999999999999999", "\0\0\0",
        ] {
            let t = parse(&format!("{line}\nok = true"));
            assert!(t.damaged && t.values.len() == 1 && t.flag("ok") == Some(true), "{line:?}: {t:?}");
        }
    }

    #[test]
    fn any_bytes_are_survived() {
        // Every way of cutting a good file short, and a long run of noise made of what the parser looks for.
        let whole = write(&[("a", Value::List(vec!["ñ\\\"\n".into(), "b".into()])), ("c", Value::Bool(true))]).into_bytes();
        for n in 0..whole.len() {
            parse(&String::from_utf8_lossy(&whole[..n]));
        }
        let (mut seed, set) = (1u32, b"a=\"\\u0[], #\n\xff\xc3\xb11");
        let noise: Vec<u8> = (0..200_000).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            set[(seed >> 16) as usize % set.len()]
        }).collect();
        parse(&String::from_utf8_lossy(&noise));
        let long = "x".repeat(5_000_000);
        assert_eq!(parse(&format!("a = \"{long}\"")).text("a").unwrap().len(), long.len());
        assert!(parse(&format!("a = \"{long}")).damaged);
        assert!(parse(&format!("a = {}", "[".repeat(5_000_000))).damaged);
    }

    #[test]
    fn a_broken_file_is_moved_aside() {
        let dir = folder("broken");
        let (file, bad) = (dir.join("f.toml"), dir.join("f.toml.bad"));
        fs::write(&file, b"\0\0\xff\0").unwrap();
        assert_eq!(load(&dir, "f.toml"), Table::default());
        assert!(!file.exists());
        assert_eq!(fs::read(&bad).unwrap(), b"\0\0\xff\0");
        save(&dir, "f.toml", &[("a", Value::Int(1))]).unwrap();
        assert_eq!(load(&dir, "f.toml").get("a"), Some(&Value::Int(1)));
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2); // no temporary file left
        // Half of it good: it stays, and a copy is kept.
        fs::write(&file, "a = 1\nb = [\"x").unwrap();
        assert_eq!(load(&dir, "f.toml").get("a"), Some(&Value::Int(1)));
        assert_eq!(fs::read(&file).unwrap(), fs::read(&bad).unwrap());
    }

    #[test]
    fn a_file_that_cannot_be_read_is_not_written_over() {
        let dir = folder("unread");
        let file = dir.join("f.toml");
        fs::create_dir(&file).unwrap(); // a folder in its place: there, and can't be read
        assert_eq!(load(&dir, "f.toml"), Table::default());
        fs::remove_dir(&file).unwrap();
        fs::write(&file, "a = 1").unwrap();
        assert!(save::<&str>(&dir, "f.toml", &[]).is_err());
        assert_eq!(load(&dir, "f.toml").get("a"), Some(&Value::Int(1)));
        save::<&str>(&dir, "f.toml", &[]).unwrap();
    }
}
