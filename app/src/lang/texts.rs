//! Every text the program says, read from its source: what a translator's file is checked against. Only for the tests.
use std::path::{Path, PathBuf};

/// A text as its call has it, in English and in Spanish. (One made with `format!` has its holes: `{name} is ready`.)
pub struct Said {
    pub english: String,
    pub spanish: String,
    pub file: PathBuf,
}

/// All of them, in the order of the files. The same one may come more than once.
pub fn all() -> Vec<Said> {
    let mut found = Vec::new();
    let app = Path::new(env!("CARGO_MANIFEST_DIR"));
    walk(&app.join("src"), &mut found);
    let limits = app.join("../crates/core/src/ai/readers.rs");
    found.extend(names(&code(&limits)).into_iter().map(|(english, spanish)| Said { english, spanish, file: limits.clone() }));
    found
}

/// A source without its tests, which are at its end: what they say nobody reads.
fn code(path: &Path) -> String {
    let text = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    text.split("#[cfg(test)]\nmod tests").next().unwrap_or_default().to_string()
}

fn walk(dir: &Path, found: &mut Vec<Said>) {
    let mut inside: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    inside.sort();
    for path in inside {
        if path.is_dir() {
            walk(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.extend(calls(&code(&path)).into_iter().map(|(english, spanish)| Said { english, spanish, file: path.clone() }));
        }
    }
}

/// What each `say(english, spanish)` in `code` has written in it: a pair for each text, for the lists and the pairs of
/// them too. A call of another thing that is called the same has no text in one of its places, or has not two.
pub fn calls(code: &str) -> Vec<(String, String)> {
    let (mut pairs, mut from) = (Vec::new(), 0);
    while let Some(at) = code[from..].find("say") {
        let start = from + at;
        from = start + 3;
        let own = code[..start].chars().next_back().is_none_or(|c| !c.is_alphanumeric() && c != '_' && c != '.');
        let Some(open) = own.then(|| opens(&code[from..])).flatten() else { continue };
        let places = places(&code[from + open..]);
        if let [english, spanish] = &places[..] {
            assert!(english.is_empty() || spanish.is_empty() || english.len() == spanish.len(), "not as many in Spanish: {english:?}");
            pairs.extend(english.iter().cloned().zip(spanish.iter().cloned()));
        }
    }
    pairs
}

/// The names of the AI's limits (`lumbak_core::ai::Name`), which are pairs and are said later: those of words alone, with a
/// capital each. (What is asked with, a header and its value, has other signs or no capital.)
fn names(code: &str) -> Vec<(String, String)> {
    let word = |text: &str| text.starts_with(char::is_uppercase) && text.chars().all(|c| c.is_alphabetic() || c == ' ');
    let pairs = code.match_indices("(\"").filter_map(|(at, _)| match &places(&code[at + 1..])[..] {
        [english, spanish] => Some((english.first()?.clone(), spanish.first()?.clone())),
        _ => None,
    });
    pairs.filter(|(english, spanish)| word(english) && word(spanish)).collect()
}

/// Where what is in the call's brackets starts, after its name and its type.
fn opens(rest: &str) -> Option<usize> {
    let mut at = 0;
    if rest.starts_with("::<") {
        at = rest.find(">(")? + 1;
    }
    rest[at..].starts_with('(').then_some(at + 1)
}

/// The texts in each of a call's places, from after its bracket to the one that closes it.
fn places(code: &str) -> Vec<Vec<String>> {
    let (mut all, mut deep, mut chars) = (vec![Vec::new()], 0, code.chars().peekable());
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut text = String::new();
                while let Some(c) = chars.next().filter(|c| *c != '"') {
                    match c {
                        '\\' => match chars.next() {
                            Some('u') => {
                                let code: String = chars.by_ref().skip(1).take_while(|c| *c != '}').collect();
                                text.extend(u32::from_str_radix(&code, 16).ok().and_then(char::from_u32));
                            }
                            Some('n') => text.push('\n'),
                            Some(c) => text.push(c),
                            None => {}
                        },
                        c => text.push(c),
                    }
                }
                if let Some(place) = all.last_mut() {
                    place.push(text);
                }
            }
            '(' | '[' | '{' => deep += 1,
            ')' | ']' | '}' if deep == 0 => break,
            ')' | ']' | '}' => deep -= 1,
            // (A comma at the end of a list written down the page starts no other place.)
            ',' if deep == 0 => {
                while chars.peek().is_some_and(|c| c.is_whitespace()) {
                    chars.next();
                }
                if chars.peek() != Some(&')') {
                    all.push(Vec::new());
                }
            }
            _ => {}
        }
    }
    all
}
