//! What a few typed letters find among the apps and Windows' settings, and in which order. Built once
//! from a list, asked at every key.
//!
//! An app is found by its name; by other names people use for it ([`ALIASES`]: "vscode", "calc"); and,
//! a little less, by what it runs: its program ("cmd" for "Símbolo del sistema") and its package's name
//! ("WindowsCalculator" for "Calculadora"). A setting, by its name and the phrases Windows gives with it.
//!
//! Each typed word has to be found, in the best of these ways: the whole name, its start, a word's start,
//! the initials ("vsc"), the middle of a word, the letters in order each beginning a word or following
//! the one before ("vscode"), or a letter away ("visaul"). What was started before goes up ([`Started`]).
//!
//! The files, the folders and the settings inside a page are not kept here: whoever looks for them ranks them by the
//! same rules ([`best`]), and [`blend`] says what shows of it all.
//!
//! The rules are v1's; how they are kept isn't: here all the names are one run of bytes, folded once.
use crate::line_up::LineUp;
use crate::json;
use crate::offers::Can;
use crate::store::{self, Value};
use std::collections::HashSet;
use std::io;
use std::ops::Range;
use std::path::Path;

/// Lowercase and without accents: "Música" is found with "musica". Latin letters; the rest is only
/// lowercased.
pub fn fold(s: &str) -> String {
    folded(s).collect()
}

/// [`fold`], a letter at a time.
pub fn folded(s: &str) -> impl Iterator<Item = char> {
    s.chars().flat_map(char::to_lowercase).filter_map(plain)
}

/// A lowercase letter without its accent; none for an accent written on its own.
fn plain(c: char) -> Option<char> {
    Some(match c {
        '\u{300}'..='\u{36f}' => return None,
        'à'..='å' | 'ā' | 'ă' | 'ą' => 'a',
        'è'..='ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
        'ì'..='ï' | 'ī' | 'į' | 'ı' => 'i',
        'ò'..='ö' | 'ø' | 'ō' | 'ő' => 'o',
        'ù'..='ü' | 'ū' | 'ů' | 'ű' | 'ų' => 'u',
        'ý' | 'ÿ' => 'y',
        'ñ' | 'ń' | 'ň' => 'n',
        'ç' | 'ć' | 'č' => 'c',
        'ś' | 'š' | 'ş' => 's',
        'ź' | 'ż' | 'ž' => 'z',
        'ł' => 'l',
        'đ' | 'ď' => 'd',
        'ř' => 'r',
        'ť' => 't',
        'ğ' => 'g',
        c => c,
    })
}

/// What a thing found is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// An app, or something of Windows' settings: its key says which.
    #[default]
    Known,
    /// Of the user's: their key is the path.
    File,
    Folder,
}

/// Something that can be found, as whoever read it gives it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    /// What starts it: the bar's key of the app, or `page:<id>` for a page of Windows' settings.
    pub key: String,
    /// The program an app's shortcut points to; empty if there is none to tell.
    pub target: String,
    /// The phrases a setting is also found by, separated by `;`.
    pub phrases: String,
    /// A setting's own sign, in the icon font.
    pub sign: Option<char>,
    /// What the shell can do with it besides opening it.
    pub can: Can,
    /// The folder of the Start menu an app's shortcut is in, the outermost; empty if it is in none, or if nobody asked.
    /// Of a file or a folder, where it is, as it is told.
    pub folder: String,
    pub kind: Kind,
}

/// How a setting's key starts. What follows is a page's id, and maybe what is asked for in it ("&target=<id>").
pub const PAGE: &str = "page:";
/// How the key of one of Control Panel's starts, before its canonical name; and that of one that is a link.
pub const PANEL: &str = "page:panel:";
pub const LINK: &str = "page:link:";

/// One thing in the index: what is shown of it, and where what it is found by is.
pub struct Entry {
    pub name: Box<str>,
    pub key: Box<str>,
    pub sign: Option<char>,
    pub can: Can,
    pub folder: Box<str>,
    pub kind: Kind,
    /// Of `Index::fields`, the first its name.
    fields: Range<u32>,
    /// Of `Index::phrases`.
    phrases: Range<u32>,
}

impl Entry {
    /// A page of Windows' settings, not an app.
    pub fn page(&self) -> bool {
        self.key.starts_with(PAGE)
    }

    /// A file or a folder: its key is a path of the user's, which is nothing to write down.
    pub fn file(&self) -> bool {
        self.kind != Kind::Known
    }
}

impl From<Item> for Entry {
    /// One that no index has: it is shown, not looked for.
    fn from(item: Item) -> Entry {
        Entry { name: item.name.into(), key: item.key.into(), sign: item.sign, can: item.can, folder: item.folder.into(), kind: item.kind, fields: 0..0, phrases: 0..0 }
    }
}

/// A name in `Index::text`.
struct Field {
    at: Range<u32>,
    /// What the app runs, not a name of it: it counts a little less.
    program: bool,
}

/// The things that can be found: the apps by name, then the settings by name.
#[derive(Default)]
pub struct Index {
    entries: Vec<Entry>,
    fields: Vec<Field>,
    /// Every name, folded, one after another.
    text: Vec<u8>,
    /// For each byte of `text`, whether a word starts there.
    starts: Vec<bool>,
    /// The settings' phrases, folded, a line each.
    phrases: String,
    /// How many of `entries` are apps.
    apps: usize,
}

/// A word's start or better; from here down, letters that may be there by chance.
const STRONG: i32 = 700;
/// Below it: letters in order, or a typo.
const WEAK: i32 = 450;
/// How far a setting stays behind an app that is found as well: one whose name begins so comes after the
/// apps with a word that does, and before those with the letters only inside a word.
const BEHIND: i32 = 200;

impl Index {
    pub fn new(mut items: Vec<Item>) -> Index {
        items.line_up_by_cached_key(|i| (i.key.starts_with(PAGE), fold(&i.name)));
        Index::of(items)
    }

    /// The same, of things in the order they are to have when they are found as well.
    fn of(items: Vec<Item>) -> Index {
        let mut index = Index { apps: items.iter().filter(|i| !i.key.starts_with(PAGE)).count(), ..Default::default() };
        for item in items {
            let first = index.fields.len() as u32;
            index.field(&item.name, false);
            if item.kind == Kind::File {
                // ("notes" is all of "notes.txt")
                if let Some((stem, _)) = item.name.rsplit_once('.').filter(|n| !n.0.is_empty()) {
                    index.field(stem, false);
                }
            } else if item.kind == Kind::Known && !item.key.starts_with(PAGE) {
                let (programs, aliases) = other_names(&item);
                aliases.iter().for_each(|a| index.field(a, false));
                programs.iter().for_each(|p| index.field(p, true));
            }
            let from = index.phrases.len() as u32;
            for phrase in item.phrases.split(';').map(|p| fold(p.trim())).filter(|p| !p.is_empty()) {
                index.phrases.push_str(&phrase);
                index.phrases.push('\n');
            }
            let (fields, phrases) = (first..index.fields.len() as u32, from..index.phrases.len() as u32);
            index.entries.push(Entry { name: item.name.into(), key: item.key.into(), sign: item.sign, can: item.can, folder: item.folder.into(), kind: item.kind, fields, phrases });
        }
        index.entries.shrink_to_fit();
        index.fields.shrink_to_fit();
        index.text.shrink_to_fit();
        index.starts.shrink_to_fit();
        index.phrases.shrink_to_fit();
        index
    }

    /// Add a name to `text`: a word starts after a separator, at "visualStudio"'s S and "MSEdge"'s E,
    /// and between letters and digits.
    fn field(&mut self, name: &str, program: bool) {
        let from = self.text.len() as u32;
        let mut before: Option<char> = None;
        let mut chars = name.chars().peekable();
        while let Some(c) = chars.next() {
            let mut start = c.is_alphanumeric()
                && before.is_none_or(|b| {
                    !b.is_alphanumeric()
                        || b.is_lowercase() && c.is_uppercase()
                        || b.is_uppercase() && c.is_uppercase() && chars.peek().is_some_and(|n| n.is_lowercase())
                        || b.is_alphabetic() != c.is_alphabetic()
                });
            for l in c.to_lowercase().filter_map(plain) {
                for &b in l.encode_utf8(&mut [0; 4]).as_bytes() {
                    self.text.push(b);
                    self.starts.push(std::mem::take(&mut start));
                }
            }
            before = Some(c);
        }
        self.fields.push(Field { at: from..self.text.len() as u32, program });
    }

    /// The apps, by name.
    pub fn apps(&self) -> &[Entry] {
        &self.entries[..self.apps]
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The place of the thing `key` starts.
    pub fn find(&self, key: &str) -> Option<usize> {
        self.entries.iter().position(|e| e.key.eq_ignore_ascii_case(key))
    }

    /// The memory it holds.
    pub fn bytes(&self) -> usize {
        size_of_val(&self.entries[..])
            + self.entries.iter().map(|e| e.name.len() + e.key.len() + e.folder.len()).sum::<usize>()
            + size_of_val(&self.fields[..])
            + self.text.len()
            + self.starts.len()
            + self.phrases.len()
    }

    /// The best `most` for what is typed, best first: places in `entries`. Nothing typed finds nothing.
    pub fn search(&self, typed: &str, started: &Started, most: usize) -> Vec<usize> {
        self.ranked(typed, started, most).into_iter().map(|f| f.at).collect()
    }

    /// The same, with how well each is found.
    pub fn ranked(&self, typed: &str, started: &Started, most: usize) -> Vec<Hit> {
        let typed = fold(typed);
        let words: Vec<&str> = typed.split_whitespace().collect();
        if words.is_empty() {
            return Vec::new();
        }
        let (together, apart) = (words.concat(), words.join(" "));
        let bonus = started.bonuses(&apart);
        let mut rows = Rows::default();
        // How well it is found, and that with what else counts.
        let mut found: Vec<Hit> = Vec::new();
        for (i, entry) in self.entries.iter().enumerate() {
            let score = self.score(entry, &words, &together, &apart, &mut rows);
            if score > 0 {
                let extra = bonus.of(&entry.key) - if entry.page() { BEHIND } else { 0 };
                found.push(Hit { found: score, counts: score + extra, at: i });
            }
        }
        // Next to a word that was really found, scattered letters and typos are noise: "code" doesn't
        // want "COpias DE seguridad".
        if found.iter().any(|f| f.found >= STRONG) {
            found.retain(|f| f.found >= WEAK);
        }
        found.line_up_by_key(|f| (-f.counts, f.at));
        found.truncate(most);
        found
    }

    /// Every word found, in any order: their average, and more if the name has them as they were typed.
    /// Or the words together, for one typed apart ("power shell").
    fn score(&self, entry: &Entry, words: &[&str], together: &str, apart: &str, rows: &mut Rows) -> i32 {
        let (mut sum, mut all) = (0, true);
        for w in words {
            let s = self.word(entry, w, rows);
            sum += s;
            if s == 0 {
                all = false;
                break;
            }
        }
        if words.len() == 1 {
            return sum;
        }
        let mut best = 0;
        if all {
            let name = self.name(entry);
            let as_typed = if name.starts_with(apart.as_bytes()) {
                100
            } else if name.windows(apart.len()).any(|w| w == apart.as_bytes()) {
                50
            } else if phrase(apart, self.phrases_of(entry)) > 0 {
                40
            } else {
                0
            };
            best = sum / words.len() as i32 + as_typed;
        }
        best.max(self.word(entry, together, rows))
    }

    fn word(&self, entry: &Entry, word: &str, rows: &mut Rows) -> i32 {
        let fields = &self.fields[entry.fields.start as usize..entry.fields.end as usize];
        let name = |f: &Field| {
            let at = f.at.start as usize..f.at.end as usize;
            let s = score(word.as_bytes(), Name { text: &self.text[at.clone()], starts: &self.starts[at] }, rows);
            if f.program { s * 9 / 10 } else { s }
        };
        fields.iter().map(name).max().unwrap_or(0).max(phrase(word, self.phrases_of(entry)))
    }

    fn name(&self, entry: &Entry) -> &[u8] {
        let at = &self.fields[entry.fields.start as usize].at;
        &self.text[at.start as usize..at.end as usize]
    }

    fn phrases_of(&self, entry: &Entry) -> &str {
        &self.phrases[entry.phrases.start as usize..entry.phrases.end as usize]
    }
}

/// How well something is found: `at` is its place in the list it is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    /// By its names alone.
    pub found: i32,
    /// And with what else counts: it was started before, it is a setting.
    pub counts: i32,
    pub at: usize,
}

/// Of those things, the best `most` for what is typed, best first; of two found as well, the first given.
/// `sure`: whoever gives them has found them already, so that one these rules don't find goes last, not away.
pub fn best(typed: &str, items: Vec<Item>, started: &Started, most: usize, sure: bool) -> Vec<(Hit, Item)> {
    let index = Index::of(items.clone());
    let mut hits = index.ranked(typed, started, usize::MAX);
    if sure {
        let missed: Vec<usize> = (0..items.len()).filter(|i| hits.iter().all(|h| h.at != *i)).collect();
        hits.extend(missed.into_iter().map(|at| Hit { found: 1, counts: 1, at }));
    }
    hits.truncate(most);
    let mut items: Vec<Option<Item>> = items.into_iter().map(Some).collect();
    hits.into_iter().filter_map(|h| Some((h, items[h.at].take()?))).collect()
}

/// How many settings show where apps are found too.
const SETTINGS: usize = 4;
/// How many of the files have their place whatever else is found.
const FILES: usize = 3;

/// Of what is found, the best `most` to show, best first. `things`: the apps and the settings, each with whether it is a
/// setting; `files`: the files and the folders. Each comes best first, and the answer is the `at`s.
///
/// The files go after the things, and have room for a few at least; but before them when what was typed is in a file's
/// name and in the things only by chance.
pub fn blend(things: &[(Hit, bool)], files: &[Hit], most: usize) -> Vec<usize> {
    let apps = things.iter().any(|t| !t.1);
    let mut settings = 0;
    let mut shown: Vec<usize> = Vec::new();
    for (hit, setting) in things {
        settings += usize::from(*setting);
        if !setting || !apps || settings <= SETTINGS {
            shown.push(hit.at);
        }
    }
    shown.truncate(most - files.len().min(FILES.min(most / 2)));
    let rest = files.iter().map(|f| f.at).take(most - shown.len());
    let by_chance = things.iter().all(|t| t.0.found < WEAK) && files.first().is_some_and(|f| f.found >= STRONG);
    if by_chance {
        return rest.chain(shown.iter().copied()).collect();
    }
    shown.iter().copied().chain(rest).collect()
}

// ---- One word in one name

#[derive(Clone, Copy)]
struct Name<'a> {
    text: &'a [u8],
    starts: &'a [bool],
}

impl Name<'_> {
    /// Where each word starts.
    fn words(self) -> impl Iterator<Item = usize> {
        self.starts.iter().enumerate().filter(|s| *s.1).map(|s| s.0)
    }
}

/// A letter's byte or a digit's (all of a letter beyond ASCII).
fn lettered(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b >= 0x80
}

/// How well `word` is found in `name`; 0: it isn't.
fn score(word: &[u8], name: Name, rows: &mut Rows) -> i32 {
    let (text, m, n) = (name.text, word.len(), name.text.len());
    if m == 0 || m > n + 1 {
        return 0;
    }
    if text == word {
        return 1000;
    }
    if text.starts_with(word) {
        return 900 + (60 * m / n) as i32;
    }
    let mut best = 0;
    for (i, at) in name.words().enumerate() {
        let further = 6 * i.min(6) as i32;
        if text[at..].starts_with(word) {
            let whole = name.starts.get(at + m).is_none_or(|start| *start || !lettered(text[at + m]));
            best = best.max(800 - further + if whole { 40 } else { 0 });
        } else if glued(word, &text[at..]) {
            best = best.max(790 - further);
        }
    }
    if m >= 2 {
        let mut initials = name.words().map(|at| text[at]);
        if word.iter().all(|w| initials.next() == Some(*w)) {
            best = best.max(if initials.next().is_none() { 790 } else { 740 });
        }
    }
    if best > 0 {
        return best;
    }
    // One or two letters in the middle of a word find too much ("mo": most names).
    if m >= 3 && text.windows(m).any(|w| w == word) {
        return 500;
    }
    let scattered = if m >= 2 { in_order(word, name, rows) } else { 0 };
    if scattered == 0 && m >= 5 && typo(word, name) { 190 } else { scattered }
}

/// `text` starts with `word` once what separates its words is left out: "wifi", "Wi-Fi".
fn glued(word: &[u8], text: &[u8]) -> bool {
    let mut left = word;
    for &b in text {
        match left {
            [] => break,
            [first, rest @ ..] if *first == b => left = rest,
            _ if lettered(b) => return false,
            _ => {}
        }
    }
    left.is_empty()
}

/// Memory `in_order` works in, kept from one name to the next.
#[derive(Default)]
struct Rows {
    before: Vec<i32>,
    now: Vec<i32>,
}

/// The letters of `word` in order in `name`, each one starting a word or right after the one before:
/// "vscode" in "Visual Studio Code". Never a lone letter inside a word, which finds anything. The best
/// of the ways to place them: more words' starts, longer runs, less skipped. From 200 to 450.
fn in_order(word: &[u8], name: Name, rows: &mut Rows) -> i32 {
    const NONE: i32 = i32::MIN / 4;
    const WORD: i32 = 30;
    const RUN: i32 = 18;
    let (text, starts, n) = (name.text, name.starts, name.text.len());
    // For each place in the name, the best with the letters so far and the last of them there.
    let Rows { before, now } = rows;
    before.clear();
    before.extend((0..n).map(|j| if text[j] == word[0] && starts[j] { WORD } else { NONE }));
    for &letter in &word[1..] {
        now.clear();
        // The best to jump from: what it had, less a point for each letter skipped since.
        let mut far = NONE;
        for j in 0..n {
            if j >= 2 && before[j - 2] > NONE {
                far = far.max(before[j - 2] + (j - 2) as i32);
            }
            let mut v = NONE;
            if text[j] == letter {
                let first = if starts[j] { WORD } else { 0 };
                if j >= 1 && before[j - 1] > NONE {
                    v = before[j - 1] + RUN + first;
                }
                if starts[j] && far > NONE {
                    v = v.max(far - (j as i32 - 1) + WORD - 3);
                }
            }
            now.push(v);
        }
        std::mem::swap(before, now);
    }
    let best = before.iter().copied().max().unwrap_or(NONE);
    let top = WORD * word.len() as i32 + RUN * (word.len() as i32 - 1);
    if best <= 0 { 0 } else { 200 + 250 * best.min(top) / top }
}

/// Longer than this nobody mistypes a word of a name.
const LONG: usize = 24;

/// A letter wrong, missing, extra or swapped away from how a word starts (two from 8 letters on), the
/// first letter being right.
fn typo(word: &[u8], name: Name) -> bool {
    let slack = if word.len() >= 8 { 2 } else { 1 };
    word.len() <= LONG && name.words().any(|at| name.text[at] == word[0] && away(word, &name.text[at..], slack))
}

/// `word` is at most `slack` changes away from a start of `text` (about as long as itself).
fn away(word: &[u8], text: &[u8], slack: usize) -> bool {
    let text = &text[..text.len().min(word.len() + slack)];
    let mut d = [[0usize; LONG + 3]; LONG + 1];
    d[0] = std::array::from_fn(|j| j);
    for i in 1..=word.len() {
        d[i][0] = i;
        for j in 1..=text.len() {
            let mut v = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + usize::from(word[i - 1] != text[j - 1]));
            if i > 1 && j > 1 && word[i - 1] == text[j - 2] && word[i - 2] == text[j - 1] {
                v = v.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = v;
        }
    }
    d[word.len()][..=text.len()].iter().any(|v| *v <= slack)
}

/// A word (or several, as typed) in a setting's phrases: a whole phrase, a phrase's start or a word's.
/// Nothing looser: a setting has dozens of them. All behind a word's start in a name, which is seen.
fn phrase(typed: &str, phrases: &str) -> i32 {
    if typed.len() < 2 {
        return 0;
    }
    let all = phrases.as_bytes();
    let place = |(i, _): (usize, &str)| {
        let whole = all[i + typed.len()] == b'\n';
        match i.checked_sub(1).map_or(b'\n', |b| all[b]) {
            b'\n' if whole => 730,
            b'\n' => 720,
            b if lettered(b) => 0,
            _ => 710,
        }
    };
    phrases.match_indices(typed).map(place).max().unwrap_or(0)
}

// ---- An app's other names

/// Other names people have for well-known apps, in English and Spanish, by what the app runs (`code` of
/// `Code.exe`) or a part of its id (`WindowsCalculator`).
const ALIASES: &[(&str, &str)] = &[
    ("code", "vscode vs code"),
    ("visualstudiocode", "vscode vs code"),
    ("devenv", "vs visual studio"),
    ("immersivecontrolpanel", "settings ajustes configuracion"),
    ("windowscalculator", "calc calculator calculadora"),
    ("windowsterminal", "wt terminal console consola"),
    ("wt", "wt terminal console consola"),
    ("screensketch", "snipping tool snip screenshot captura recortes"),
    ("snippingtool", "snipping tool snip screenshot captura recortes"),
    ("msedge", "edge browser navegador"),
    ("chrome", "google chrome browser navegador"),
    ("firefox", "mozilla browser navegador"),
    ("cmd", "command prompt cmd terminal consola"),
    ("powershell", "ps pwsh terminal"),
    ("pwsh", "ps powershell terminal"),
    ("taskmgr", "task manager administrador de tareas"),
    ("controlpanel", "control panel panel de control"),
    ("windowsstore", "store tienda microsoft store"),
    ("mspaint", "paint"),
    ("notepad", "notepad bloc de notas"),
    ("windowsnotepad", "notepad bloc de notas"),
    ("explorer", "file explorer explorador de archivos files"),
    ("regedit", "registry registro"),
    ("winword", "word"),
    ("powerpnt", "powerpoint"),
    ("mstsc", "remote desktop rdp escritorio remoto"),
    ("devmgmt", "device manager administrador de dispositivos"),
    ("compmgmt", "computer management"),
    ("msconfig", "system configuration"),
    ("magnify", "magnifier lupa"),
    ("osk", "on screen keyboard teclado en pantalla"),
    ("msinfo32", "system information informacion del sistema"),
    ("windowscamera", "camera camara"),
    ("photos", "photos fotos"),
    ("zunevideo", "movies tv peliculas"),
    ("zunemusic", "music media player musica"),
];

/// Programs that run other things: they say nothing of the app whose shortcut points to them.
const HOSTS: &[&str] = &[
    "cmd", "powershell", "pwsh", "mmc", "rundll32", "wscript", "cscript", "java", "javaw", "python", "pythonw", "py", "pyw", "msiexec",
    "conhost", "wsl", "bash", "node", "explorer", "update", "control",
];

/// Folders that say nothing of the program in them.
const FOLDERS: &[&str] = &[
    "system32", "syswow64", "application", "bin", "app", "root", "programs", "program files", "program files (x86)", "windows",
    "windowsapps", "x64", "x86", "current", "cmd", "scripts", "tools", "lib", "frontend",
];

/// Parts of an id that say nothing of the app.
const PARTS: &[&str] = &["com", "org", "net", "exe", "app", "autogenerated"];

/// What an app runs, by its id and its shortcut's target, and the other names people have for it.
fn other_names(item: &Item) -> (Vec<String>, Vec<&'static str>) {
    let last = |path: &str| path.rsplit(['\\', '/']).next().unwrap_or(path).to_string();
    let program = |path: &str| {
        let file = last(path);
        file.rsplit_once('.').map_or(file.clone(), |(stem, _)| stem.to_string())
    };
    let mut names: Vec<String> = Vec::new();
    // What the aliases are looked up by.
    let mut parts: Vec<String> = Vec::new();
    let id = item.key.strip_prefix(r"shell:AppsFolder\").unwrap_or(&item.key);
    if id.contains(['\\', '/']) {
        names.push(program(id));
        parts.push(fold(&program(id)));
    } else {
        // `Name_publisher!App`, `Microsoft.VisualStudioCode`, `MSEdge`
        let name = id.split(['!', '_']).next().unwrap_or(id);
        let says = |p: &&str| !p.is_empty() && !p.starts_with('{') && !p.bytes().all(|b| b.is_ascii_digit()) && !PARTS.contains(&fold(p).as_str());
        let words: Vec<&str> = name.split('.').filter(says).collect();
        names.push(words.join(" "));
        parts.extend(words.into_iter().map(fold));
    }
    let target = item.target.trim();
    let runs = fold(&program(target));
    if !target.starts_with("::") && !HOSTS.contains(&runs.as_str()) {
        names.push(program(target));
        parts.push(runs);
        if let Some((folder, _)) = target.rsplit_once(['\\', '/']) {
            let folder = last(folder);
            if !folder.contains(':') && !FOLDERS.contains(&fold(&folder).as_str()) {
                names.push(folder);
            }
        }
    }
    let mut kept: Vec<String> = Vec::new();
    for n in names {
        if !n.is_empty() && !n.eq_ignore_ascii_case(&item.name) && !kept.iter().any(|k| k.eq_ignore_ascii_case(&n)) {
            kept.push(n);
        }
    }
    let mut aliases: Vec<&str> = ALIASES.iter().filter(|(p, _)| parts.iter().any(|x| x == p)).map(|a| a.1).collect();
    aliases.dedup();
    (kept, aliases)
}

// ---- What was started before

const FILE: &str = "started.toml";

/// What was started from the menu, how often, and what had been typed for it: it comes first next time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Started {
    /// The last started, last.
    times: Vec<Times>,
    /// The apps the user doesn't want among the most used, however often they are started.
    unlisted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Times {
    /// Folded; empty if nothing had been typed.
    typed: String,
    key: String,
    count: u32,
}

impl Started {
    /// How many are kept. Past it goes the one started least, the oldest of those.
    const KEEP: usize = 400;

    /// `started.toml` in `dir`; a line that makes no sense is left out.
    pub fn load(dir: &Path) -> Started {
        let table = store::load(dir, FILE);
        let read = |line: &String| {
            let mut parts = line.splitn(3, '|');
            let (count, typed, key) = (parts.next()?.parse().ok()?, parts.next()?, parts.next()?);
            Some(Times { typed: typed.into(), key: key.into(), count })
        };
        Started { times: table.list("started").unwrap_or_default().iter().filter_map(read).collect(), unlisted: table.list("unlisted").unwrap_or_default().to_vec() }
    }

    pub fn save(&self, dir: &Path) -> io::Result<()> {
        let lines = self.times.iter().map(|t| format!("{}|{}|{}", t.count, t.typed, t.key)).collect();
        store::save(dir, FILE, &[("started", Value::List(lines)), ("unlisted", Value::List(self.unlisted.clone()))])
    }

    /// `key` is never again among the most used. It is found as before.
    pub fn unlist(&mut self, key: &str) {
        if !self.hides(key) {
            self.unlisted.push(key.to_string());
        }
    }

    fn hides(&self, key: &str) -> bool {
        self.unlisted.iter().any(|k| k.eq_ignore_ascii_case(key))
    }

    /// `key` was started after typing `typed`.
    pub fn add(&mut self, typed: &str, key: &str) {
        let typed = asked(typed);
        let known = self.times.iter().position(|t| t.typed == typed && t.key.eq_ignore_ascii_case(key));
        let mut times = known.map_or_else(|| Times { typed, key: key.to_string(), count: 0 }, |at| self.times.remove(at));
        times.count = times.count.saturating_add(1);
        if self.times.len() >= Self::KEEP
            && let Some(least) = (0..self.times.len()).min_by_key(|i| self.times[*i].count)
        {
            self.times.remove(least);
        }
        self.times.push(times);
    }

    /// The `most` apps started most often, whatever was typed for them, among those `wanted` says; of two as often,
    /// the one started last.
    pub fn often(&self, most: usize, wanted: impl Fn(&str) -> bool) -> Vec<&str> {
        let mut all: Vec<(&str, u32)> = Vec::new();
        for t in self.times.iter().rev().filter(|t| !t.key.starts_with(PAGE) && !self.hides(&t.key) && wanted(&t.key)) {
            match all.iter_mut().find(|a| a.0.eq_ignore_ascii_case(&t.key)) {
                Some(a) => a.1 = a.1.saturating_add(t.count),
                None => all.push((&t.key, t.count)),
            }
        }
        all.line_up_by_key(|a| std::cmp::Reverse(a.1)); // (keeps the order of those that tie)
        all.into_iter().take(most).map(|a| a.0).collect()
    }

    /// What each thing started before gets when `typed` (folded) is searched: up to 300 if it was started
    /// after typing just this, up to 150 if after something that begins so (one is on the way to typing
    /// it), and up to 100 for being started often.
    fn bonuses(&self, typed: &str) -> Bonuses<'_> {
        let mut all: Vec<Bonus> = Vec::new();
        for t in &self.times {
            let asked = match t.typed.strip_prefix(typed) {
                Some("") => (120 + 60 * t.count.min(3) as i32).min(300),
                Some(_) => (60 + 30 * t.count.min(3) as i32).min(150),
                None => 0,
            };
            match all.iter_mut().find(|b| b.key.eq_ignore_ascii_case(&t.key)) {
                Some(b) => (b.asked, b.count) = (b.asked.max(asked), b.count.saturating_add(t.count)),
                None => all.push(Bonus { key: &t.key, asked, count: t.count }),
            }
        }
        Bonuses(all)
    }
}

/// Typed text as it is kept: folded, a space between words, and without what separates it in the file.
fn asked(typed: &str) -> String {
    fold(typed).replace('|', " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

struct Bonus<'a> {
    key: &'a str,
    asked: i32,
    count: u32,
}

struct Bonuses<'a>(Vec<Bonus<'a>>);

impl Bonuses<'_> {
    fn of(&self, key: &str) -> i32 {
        self.0.iter().find(|b| b.key.eq_ignore_ascii_case(key)).map_or(0, |b| b.asked + 20 * b.count.min(5) as i32)
    }
}

// ---- Windows' settings

/// Windows' settings, from the list Windows keeps for its own search: a JSON list of objects,
/// `"<property>": {"Type": 12, "Value": "<text>"}`, in Windows' language. Whole pages only; or, with `parts`, all but
/// those: the settings inside them, the old Control Panel's and Windows Security's, seven times as many. A name comes
/// once. `holds`: whether a condition Windows gives with one (`shcond://…`) is met on this PC.
pub fn settings(json: &str, parts: bool, holds: impl Fn(&str) -> bool) -> Vec<Item> {
    let mut found: Vec<Item> = Vec::new();
    let mut names = HashSet::new();
    let mut entry = Setting::default();
    let (mut depth, mut property, mut value) = (0, String::new(), false);
    let mut rest = json;
    while let Some(at) = rest.find(['{', '}', '"']) {
        let sign = rest.as_bytes()[at];
        rest = &rest[at + 1..];
        match sign {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                match depth {
                    0 => {
                        let whole = entry.at.setting.is_empty();
                        let item = std::mem::take(&mut entry).item(&holds).filter(|item| parts != (whole && !item.key.starts_with(PANEL) && !item.key.starts_with(LINK)));
                        found.extend(item.filter(|item| names.insert(fold(&item.name))));
                    }
                    1 => entry.placed(),
                    _ => {}
                }
            }
            _ => {
                let Some((text, after)) = json::string(rest) else { break };
                rest = after;
                if rest.trim_start().starts_with(':') {
                    value = text == "Value";
                    if !value && text != "Type" {
                        property = text;
                    }
                } else if value {
                    entry.set(&property, text.replace(['\n', '\r', '\t'], " "), depth > 2);
                }
            }
        }
    }
    found
}

/// Where something is in the Settings app.
#[derive(Default)]
struct Spot {
    page: String,
    /// What is asked for in the page: `&target=<setting>`, or `&group=<group>`.
    setting: String,
    group: String,
    section: String,
}

/// An object of that list, as far as it has been read.
#[derive(Default)]
struct Setting {
    name: String,
    phrases: String,
    font: String,
    sign: String,
    condition: String,
    host: String,
    link: String,
    /// Of the places it is in, the one that is being read; and the first with a page, or else the first.
    reading: Spot,
    at: Spot,
}

/// Who opens a setting: the old Control Panel, by its canonical name; or the Settings app, Windows Security's pages by a link.
const BY_PANEL: &str = "{7E0522FC-1AC4-41CA-AFD0-3610417A9C41}";
const BY_SETTINGS: &str = "{6E6DDBCB-9C89-434B-A994-D5F22239523B}";
/// Those of its sections that are no page, and what opens them.
const SECTIONS: [(&str, &str); 2] = [("SettingsPageGroupNetwork", "ms-settings:network"), ("SettingsPageGroupPrivacy", "ms-settings:privacy")];

impl Setting {
    /// `placed`: of one of the places it is in, not of itself.
    fn set(&mut self, property: &str, text: String, placed: bool) {
        match property {
            "System.Comment" => self.name = text.trim().to_string(),
            "System.HighKeywords" => self.phrases = text,
            "System.Setting.FontFamily" => self.font = text,
            "System.Setting.Glyph" => self.sign = text,
            "System.Setting.Condition" => self.condition = text,
            "System.Setting.HostID" => self.host = text,
            "System.AppUserModel.ActivationContext" => self.link = text.trim().to_string(),
            "System.Setting.PageID" if placed => self.reading.page = text,
            // (Control Panel's own are GUIDs.)
            "System.Setting.PageID" if self.at.page.is_empty() && !text.starts_with('{') => self.at.page = text,
            "System.Setting.SettingID" => self.reading.setting = text,
            "System.Setting.GroupID" => self.reading.group = text,
            "System.Setting.PageGroupID" => self.reading.section = text,
            _ => {}
        }
    }

    /// One of its places was read whole.
    fn placed(&mut self) {
        let place = std::mem::take(&mut self.reading);
        if self.at.page.is_empty() && (!place.page.is_empty() || self.at.section.is_empty()) {
            self.at = place;
            if self.at.setting.is_empty() {
                if !self.at.group.is_empty() {
                    self.at.setting = format!("&group={}", self.at.group);
                }
            } else {
                self.at.setting = format!("&target={}", self.at.setting);
            }
        }
    }

    /// None for one with no name, one for another kind of PC, or one that only a command line opens.
    // ponytail: those are some sixty of Control Panel's ("Edit the system environment variables"), and nothing here runs a command
    // line. Windows has them as things of its own in `shell:::{ED7BA470-8E54-465E-825C-99712043E01C}`: list them there, if missed.
    fn item(self, holds: impl Fn(&str) -> bool) -> Option<Item> {
        if self.name.is_empty() || self.name.starts_with('@') || self.font.contains("HoloLens") {
            return None;
        }
        let link = &self.link;
        let key = if !self.at.page.is_empty() && !self.at.page.starts_with('{') {
            format!("{PAGE}{}{}", self.at.page, self.at.setting)
        } else if link.is_empty() {
            format!("{LINK}{}", SECTIONS.iter().find(|s| s.0 == self.at.section)?.1)
        } else if self.host.eq_ignore_ascii_case(BY_PANEL) {
            format!("{PANEL}{link}")
        } else if self.host.eq_ignore_ascii_case(BY_SETTINGS) {
            match link {
                l if l.contains(':') => format!("{LINK}{l}"),
                l if l.eq_ignore_ascii_case("none") => format!("{LINK}windowsdefender:"),
                l => format!("{LINK}windowsdefender://{l}"),
            }
        } else if link.starts_with("shell:") {
            format!("{LINK}{link}")
        } else {
            return None;
        };
        if !self.condition.is_empty() && !holds(&self.condition) {
            return None;
        }
        // Another font: Settings' own, a file inside the app.
        let sign = self.sign.chars().next().filter(|_| ["Segoe Fluent Icons", "Segoe MDL2 Assets"].contains(&self.font.as_str()));
        Some(Item { name: self.name, key, phrases: self.phrases, sign, ..Item::default() })
    }
}

#[cfg(test)]
mod tests;
