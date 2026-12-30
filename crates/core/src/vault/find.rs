//! What of the open vaults a search finds, and in which order; and which of an entry's addresses may be opened.
use crate::line_up::LineUp;
use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;

use super::item::{CARD, IDENTITY, KEY};
use super::{Entry, Kind, Place, Sort, wipe};
use crate::search::folded;

/// How many of those last used are told first.
const LATELY: usize = 5;
/// How many folders, organisations and collections are offered: each is painted, whatever is in view.
// ponytail: the first ones by name; what is in the others is in the list and is found. Paint only those in view if somebody misses one.
const SHELVES: usize = 200;

/// From how many letters on a word may have one wrong.
const LONG: usize = 5;
/// The [rank](Index::ranks) of what hasn't the word.
const NOT: u8 = u8::MAX;

/// Which list a row is in. With something searched for there is only one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Lately,
    Favourite,
    All,
    Found,
}

/// Which of the entries are looked at. (A place by a number that says nothing of what it is called, as [`At::tag`].)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Only {
    #[default]
    All,
    Favourites,
    Of(Kind),
    In(u64),
    /// What is in the trash: it is in none of the others. (No [shelf](shelves) is made of it.)
    Trash,
}

/// One of the ways to look at only some of them, and how many those are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shelf {
    pub only: Only,
    /// Of a place: its vault, and which of its places it is.
    pub at: Option<(u32, usize)>,
    pub many: usize,
}

/// An entry among those of all the open vaults. (Three numbers, that say nothing of it: they may be printed.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct At {
    /// `Told::id`.
    pub vault: u32,
    /// Its place in `Held::entries`: only of the vault as it was when this was made.
    pub entry: usize,
    /// Which one it is, whatever its place is by now. It says nothing of what it is called: it is another one in each run of the program.
    pub tag: u64,
}

struct Row {
    at: At,
    name: Range<usize>,
    /// Up to where what it is found by goes: after its name its user, the hosts of its addresses, its folder and what its own fields are called, one a line.
    end: usize,
    trashed: bool,
    favourite: bool,
    kind: Kind,
    places: Vec<u64>,
}

impl Row {
    fn is(&self, only: Only) -> bool {
        if self.trashed {
            return only == Only::Trash;
        }
        match only {
            Only::Trash => false,
            Only::All => true,
            Only::Favourites => self.favourite,
            Only::Of(kind) => self.kind == kind,
            Only::In(place) => self.places.contains(&place),
        }
    }
}

/// An open vault: its number, what it has and where.
pub type Open<'a> = (u32, &'a [Entry], &'a [Place]);

/// All the entries of the open vaults, by name. Nothing of what they are called is left in memory when it is dropped.
#[derive(Default)]
pub struct Index {
    /// Everything that can be searched for, lowercase and without accents. (In one piece, so that it is wiped in one.)
    text: String,
    rows: Vec<Row>,
    /// The rows in the order they are written in `text`.
    written: Vec<usize>,
    /// Where each word of `text` begins.
    begins: Vec<u32>,
}

/// Which entry that is, whatever its place in the vault: see [`At::tag`].
pub fn tag(vault: u32, entry: &Entry, seed: &RandomState) -> u64 {
    match &entry.id {
        // (With another name it is still the same one.)
        Some(id) => seed.hash_one((vault, id)),
        None => seed.hash_one((vault, &entry.name, &entry.user, entry.sites.first())),
    }
}

/// All that an entry is found by, but for its name. **Never what is secret**: neither a password, nor its notes, nor what a field says.
fn rest<'a>(entry: &'a Entry, places: &'a [Place]) -> impl Iterator<Item = &'a str> {
    let folder = entry.places.iter().filter_map(|at| places.get(*at)).filter(|place| place.sort == Sort::Folder).map(|place| &place.name[..]);
    // (What every card has is no way to look for one. And of one that wants the master password, only what the list shows.)
    let common = move |name: &str| [CARD, IDENTITY, KEY].iter().any(|all| all.iter().any(|part| part.1 == name)) && !matches!(entry.kind, Kind::Login | Kind::Note);
    let fields = entry.extras.iter().map(|(name, _)| &name[..]).filter(move |name| !entry.again && !common(name));
    std::iter::once(&entry.user[..]).chain(entry.sites.iter().map(|site| host(site))).chain(folder).chain(fields)
}

/// Two of a vault that are called alike are one.
fn place(vault: u32, places: &[Place], at: usize, seed: &RandomState) -> Option<u64> {
    let place = places.get(at)?;
    Some(seed.hash_one((vault, place.sort, &place.name, place.of.and_then(|of| places.get(of)).map(|of| &of.name))))
}

/// All that can be looked at by itself: everything, the favourites and each kind there is; the folders by name, with none in them too; and
/// each organisation followed by its collections.
pub fn shelves(vaults: &[Open], index: &Index, seed: &RandomState) -> Vec<Shelf> {
    let mut many: HashMap<Only, usize> = HashMap::new();
    for row in index.rows.iter().filter(|row| !row.trashed) {
        let favourite = row.favourite.then_some(Only::Favourites);
        for only in [Only::All, Only::Of(row.kind)].into_iter().chain(favourite).chain(row.places.iter().map(|place| Only::In(*place))) {
            *many.entry(only).or_default() += 1;
        }
    }
    let many = |only| many.get(&only).copied().unwrap_or(0);
    let kinds = [Kind::Login, Kind::Card, Kind::Identity, Kind::Note, Kind::Key].map(Only::Of);
    let fixed = [Only::All, Only::Favourites].into_iter().chain(kinds).filter(|only| *only == Only::All || many(*only) > 0).map(|only| Shelf { only, at: None, many: many(only) });
    let mut places: Vec<(u32, &[Place], usize)> = vaults.iter().flat_map(|(vault, _, places)| (0..places.len()).map(move |at| (*vault, *places, at))).collect();
    // (An organisation's name comes before its own among its collections.)
    fn by(all: &[Place], at: usize) -> (&Place, &Place) {
        (&all[at], all[at].of.and_then(|of| all.get(of)).unwrap_or(&all[at]))
    }
    places.line_up_by(|a, b| {
        let ((one, of), (two, with)) = (by(a.1, a.2), by(b.1, b.2));
        (one.sort != Sort::Folder).cmp(&(two.sort != Sort::Folder)).then_with(|| folded(&of.name).cmp(folded(&with.name))).then_with(|| (a.0, one.sort == Sort::Collection).cmp(&(b.0, two.sort == Sort::Collection))).then_with(|| folded(&one.name).cmp(folded(&two.name)))
    });
    let mut all: Vec<Shelf> = fixed.chain(places.into_iter().filter_map(|(vault, places, at)| {
        let only = Only::In(place(vault, places, at, seed)?);
        Some(Shelf { only, at: Some((vault, at)), many: many(only) })
    })).collect();
    all.dedup_by_key(|shelf| shelf.only);
    all.truncate(SHELVES);
    all
}

impl Index {
    pub fn new(vaults: &[Open], seed: &RandomState) -> Index {
        let all = || vaults.iter().flat_map(|(vault, entries, places)| entries.iter().enumerate().map(|(i, entry)| (*vault, i, entry, *places)));
        // (With room for all of it from the start: a text that grows leaves its old copies behind. No letter grows by more than a half.)
        let long: usize = all().map(|(_, _, e, places)| e.name.len() + 1 + rest(e, places).map(|part| part.len() + 1).sum::<usize>()).sum();
        let mut text = String::with_capacity(long + long / 2);
        // (Each place's own number once, and not for every entry that is in it.)
        let known: HashMap<u32, Vec<Option<u64>>> = vaults.iter().map(|(vault, _, places)| (*vault, (0..places.len()).map(|at| place(*vault, places, at, seed)).collect())).collect();
        let mut rows: Vec<Row> = all()
            .map(|(vault, entry, e, within)| {
                let from = text.len();
                text.extend(folded(&e.name));
                let name = from..text.len();
                text.push('\n');
                for part in rest(e, within) {
                    text.extend(folded(part));
                    text.push('\n');
                }
                let mut places: Vec<u64> = e.places.iter().filter_map(|at| *known.get(&vault)?.get(*at)?).collect();
                places.line_up();
                places.dedup();
                Row { at: At { vault, entry, tag: tag(vault, e, seed) }, end: text.len(), name, trashed: e.trashed, favourite: e.favourite, kind: e.kind, places }
            })
            .collect();
        rows.line_up_by(|a, b| text[a.name.clone()].cmp(&text[b.name.clone()]).then_with(|| (a.at.vault, a.at.entry).cmp(&(b.at.vault, b.at.entry))));
        let mut written: Vec<usize> = (0..rows.len()).collect();
        written.line_up_by_key(|n| rows[*n].name.start);
        let mut inside = false;
        let begins = text.char_indices().filter(|(_, c)| !std::mem::replace(&mut inside, c.is_alphanumeric()) && inside).map(|(at, _)| at as u32).collect();
        Index { text, rows, written, begins }
    }

    /// (Those in the trash aren't counted.)
    pub fn len(&self) -> usize { self.rows.iter().filter(|row| !row.trashed).count() }

    pub fn is_empty(&self) -> bool { self.len() == 0 }

    /// The one with that tag, if it is still there.
    pub fn tagged(&self, tag: u64) -> Option<At> {
        self.rows.iter().map(|row| row.at).find(|at| at.tag == tag)
    }

    /// That entry, wherever it is by now: at its place if it hasn't moved, for two that are called the same have the same tag.
    pub fn still(&self, was: At) -> Option<At> {
        self.rows.iter().map(|row| row.at).find(|at| *at == was).or_else(|| self.tagged(was.tag))
    }

    /// What has every word of `query`, in any order, in its name, its user, its addresses, its folder or the names of its fields: first those whose name starts with it,
    /// then as each word is found (see [`Index::ranks`]), and among equals those last used and the favourites. If there is none, those that would have it but for one
    /// wrong letter in a long word. With nothing searched for, all of them: those last used (`lately`, the last one first), the favourites and
    /// the rest, each only once. Of all that, only what is of `only`.
    pub fn find(&self, query: &str, lately: &[u64], only: Only) -> Vec<(Group, At)> {
        let query: String = folded(query.trim()).collect();
        if query.is_empty() && only != Only::All {
            return self.rows.iter().filter(|row| row.is(only)).map(|row| (Group::Found, row.at)).collect();
        }
        if query.is_empty() {
            let used: Vec<At> = lately.iter().filter_map(|tag| self.rows.iter().find(|row| !row.trashed && row.at.tag == *tag)).map(|row| row.at).take(LATELY).collect();
            let rest = |favourite| self.rows.iter().filter(move |row| !row.trashed && row.favourite == favourite).map(|row| row.at);
            let [favourites, all] = [(Group::Favourite, true), (Group::All, false)].map(|(group, favourite)| rest(favourite).filter(|at| !used.contains(at)).map(move |at| (group, at)));
            return used.iter().map(|at| (Group::Lately, *at)).chain(favourites).chain(all).collect();
        }
        let mut words: Vec<(&str, Vec<u8>)> = query.split_whitespace().map(|word| (word, self.ranks(word))).collect();
        let found = |words: &[(&str, Vec<u8>)]| {
            let mut found: Vec<_> = self.rows.iter().enumerate().filter(|(_, row)| row.is(only)).filter_map(|(n, row)| {
                let rank = words.iter().try_fold(0, |sum, word| (word.1[n] < NOT).then(|| sum + u32::from(word.1[n])))?;
                let late = lately.iter().position(|tag| *tag == row.at.tag).unwrap_or(usize::MAX);
                Some((!self.text[row.name.clone()].starts_with(&query), rank, late, !row.favourite, n))
            }).collect();
            // (Those that are alike stay by name, as the rows are.)
            found.line_up();
            found.into_iter().map(|(.., n)| (Group::Found, self.rows[n].at)).collect::<Vec<_>>()
        };
        let exact = found(&words);
        if !exact.is_empty() || !words.iter().any(|(word, _)| word.chars().count() >= LONG) {
            return exact;
        }
        words.iter_mut().filter(|(word, _)| word.chars().count() >= LONG).for_each(|(word, ranks)| self.near(word, ranks));
        found(&words)
    }

    /// How well each row has that word: 0 where it begins a word of the name, 1 of the rest, 2 inside one of the name, 3 of the rest; and [`NOT`].
    fn ranks(&self, word: &str) -> Vec<u8> {
        let mut ranks = vec![NOT; self.rows.len()];
        // (All the text at once, and not row by row: it is some ten times faster.)
        self.told(&mut ranks, self.text.match_indices(word).map(|(at, _)| (at, if self.text[..at].ends_with(char::is_alphanumeric) { 2 } else { 0 })));
        ranks
    }

    /// And 4 where one of the name begins with it but for a letter, 5 of the rest.
    fn near(&self, word: &str, ranks: &mut [u8]) {
        let (text, first) = (self.text.as_bytes(), word.as_bytes());
        // (With only one wrong, either its first two are there, or the two after them are, at most one out of their place, or the second and the third are the other way round. This is what most are told by; where some
        // letter takes more than a byte, nothing is.)
        let may = |at: &usize| match (text.get(*at..at + 5), first) {
            (Some(&[p, q, r, s, t]), &[a, b, c, d, ..]) => (p, q) == (a, b) || (r, s) == (c, d) || (q, r) == (c, d) || (s, t) == (c, d) || (p, r) == (a, b) || (p | q | r | s | t | a | b | c | d) >= 0x80,
            _ => true,
        };
        self.told(ranks, self.begins.iter().map(|at| *at as usize).filter(may).filter(|at| one_off(word, &self.text[*at..])).map(|at| (at, 4)));
    }

    /// `found`: where in the text, in order, and what that is worth in a name. (In the rest, one less.)
    fn told(&self, ranks: &mut [u8], found: impl Iterator<Item = (usize, u8)>) {
        let mut rows = self.written.iter().map(|n| (*n, &self.rows[*n])).peekable();
        for (at, worth) in found {
            while rows.next_if(|(_, row)| row.end <= at).is_some() {}
            let Some((n, row)) = rows.peek() else { return };
            ranks[*n] = ranks[*n].min(worth + u8::from(at >= row.name.end));
        }
    }
}

/// Whether `text` begins with that word but for one letter: another, one too many, one missing, or two the other way round.
fn one_off(word: &str, text: &str) -> bool {
    let after = |text: &str| -> (Option<char>, usize) { text.chars().next().map_or((None, 0), |c| (Some(c), c.len_utf8())) };
    let mut at = word.bytes().zip(text.bytes()).position(|(a, b)| a != b).unwrap_or(word.len().min(text.len()));
    while !word.is_char_boundary(at) {
        at -= 1;
    }
    let (word, text) = (&word[at..], &text[at..]);
    let ((a, long), (x, wide)) = (after(word), after(text));
    let (word_, text_) = (&word[long..], &text[wide..]);
    // (No line goes on in the next: that is another thing.)
    let letter = x.is_some_and(|x| x != '\n');
    let (b, y) = (after(word_), after(text_));
    let swapped = a.is_some() && a == y.0 && x == b.0;
    a.is_none() || text.starts_with(word_) || letter && (text_.starts_with(word_) || text_.starts_with(word)) || swapped && text_[y.1..].starts_with(&word_[b.1..])
}

impl Drop for Index {
    fn drop(&mut self) {
        wipe(&mut std::mem::take(&mut self.text).into_bytes());
    }
}

/// An address without what every one has.
fn bare(site: &str) -> &str {
    let site = site.split_once("://").map_or(site, |(_, rest)| rest);
    site.strip_prefix("www.").unwrap_or(site)
}

/// What is told of an address: its host.
pub fn host(site: &str) -> &str {
    let bare = bare(site);
    &bare[..bare.find(['/', '?', '#']).unwrap_or(bare.len())]
}

/// The address as it may be handed to Windows to be opened: only a web page's. One written without `https://` is taken to be so.
/// (Without it and with no dot it isn't a page's: it may be anything, and asking for it would tell it to whoever finds names.)
/// (An entry can have `file:`, `androidapp:` or a program's own, and Windows would run whatever that is.)
pub fn page(site: &str) -> Option<String> {
    let site = site.trim();
    let (scheme, rest) = site.split_once("://").unwrap_or(("https", site));
    let scheme = ["https", "http"].into_iter().find(|s| scheme.eq_ignore_ascii_case(s))?;
    let host = &rest[..rest.find(['/', '?', '#']).unwrap_or(rest.len())];
    let (name, port) = host.split_once(':').unwrap_or((host, "0"));
    let fine = (site.contains("://") || name.contains('.')) && name.contains(|c: char| c.is_alphanumeric()) && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '.' | '-')) && port.parse::<u16>().is_ok();
    // (With no quote, space nor bar that a browser could take for the end of it.)
    let plain = |c: char| !c.is_control() && !c.is_whitespace() && !matches!(c, '"' | '\'' | '\\' | '<' | '>' | '|' | '^' | '`');
    (fine && rest.chars().all(plain)).then(|| format!("{scheme}://{rest}"))
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    fn entry(name: &str, user: &str, site: &str) -> Entry {
        Entry { kind: Kind::Login, name: name.into(), user: user.into(), sites: vec![site.into()], password: true, ..Entry::default() }
    }

    fn names<'a>(entries: &'a [Entry], found: &[(Group, At)]) -> Vec<&'a str> {
        found.iter().map(|(_, at)| &entries[at.entry].name[..]).collect()
    }

    #[test]
    fn a_name_that_starts_with_it_comes_first() {
        let all = [entry("My bank", "ana", "https://bank.example.com"), entry("Zen", "banker@example.com", ""), entry("Embankment", "", ""), entry("Bánk of Example", "", ""), entry("Films", "", "https://films.example.com")];
        let index = Index::new(&[(1, &all, &[])], &RandomState::new());
        assert_eq!(names(&all, &index.find(" BANK ", &[], Only::All)), ["Bánk of Example", "My bank", "Zen", "Embankment"]);
        assert_eq!(names(&all, &index.find("example fil", &[], Only::All)), ["Films"]);
        assert!(index.find("nothing of the kind", &[], Only::All).is_empty());
        // (What every address has finds none by itself.)
        assert!(index.find("https", &[], Only::All).is_empty());
    }

    #[test]
    fn with_nothing_searched_for_each_one_is_there_once() {
        let mut all = [entry("a", "", ""), entry("b", "", ""), entry("c", "", ""), entry("d", "", "")];
        (all[1].favourite, all[3].favourite) = (true, true);
        let index = Index::new(&[(1, &all, &[])], &RandomState::new());
        let tag = |i: usize| index.rows.iter().find(|row| row.at.entry == i).unwrap().at.tag;
        let found = index.find("", &[tag(3), 7, tag(2)], Only::All);
        assert_eq!(names(&all, &found), ["d", "c", "b", "a"]);
        assert_eq!(found.iter().map(|f| f.0).collect::<Vec<_>>(), [Group::Lately, Group::Lately, Group::Favourite, Group::All]);
    }

    #[test]
    fn an_entry_is_the_same_one_after_the_vault_is_brought_again() {
        let seed = RandomState::new();
        let (before, after) = ([entry("b", "ana", "")], [entry("a", "", ""), entry("b", "ana", "")]);
        let was = Index::new(&[(1, &before, &[])], &seed).find("b", &[], Only::All)[0].1;
        let is = Index::new(&[(1, &after, &[])], &seed).tagged(was.tag).unwrap();
        assert_eq!((was.entry, is.entry), (0, 1));
        // (And another's of the same name isn't it.)
        assert!(Index::new(&[(2, &before, &[])], &seed).tagged(was.tag).is_none());
        // Of two alike, the one it was.
        let twins = [before[0].clone(), before[0].clone()];
        let index = Index::new(&[(1, &twins, &[])], &seed);
        let second = index.rows.iter().map(|row| row.at).find(|at| at.entry == 1).unwrap();
        assert_eq!(index.still(second).unwrap().entry, 1);
    }

    /// Each folder, organisation and collection has how many are in it, an empty one too, and what is looked at is that and nothing else.
    #[test]
    fn what_is_on_each_shelf_is_found_on_it() {
        let place = |sort, name: &str, of| Place { id: None, sort, name: name.into(), of };
        let places = [place(Sort::Folder, "Work", None), place(Sort::Folder, "Empty", None), place(Sort::Organisation, "The office", None), place(Sort::Collection, "Printers", Some(2)), place(Sort::Collection, "Accounts", Some(2)), place(Sort::Folder, "Work", None)];
        let mut all = [entry("a", "", ""), entry("b", "", ""), entry("c", "", ""), entry("d", "", "")];
        (all[0].places, all[1].places, all[2].places) = (vec![0], vec![2, 3, 3, 99], vec![5, 2, 3, 4]);
        (all[0].favourite, all[3].kind) = (true, Kind::Card);
        let (open, seed): (&[Open], _) = (&[(1, &all, &places)], RandomState::new());
        let index = Index::new(open, &seed);
        let shelves = shelves(open, &index, &seed);
        let told: Vec<(&str, usize)> = shelves.iter().map(|shelf| (shelf.at.map_or("", |at| &places[at.1].name[..]), shelf.many)).collect();
        assert_eq!(told, [("", 4), ("", 1), ("", 3), ("", 1), ("Empty", 0), ("Work", 2), ("The office", 2), ("Accounts", 1), ("Printers", 2)]);
        assert_eq!(shelves[..4].iter().map(|s| s.only).collect::<Vec<_>>(), [Only::All, Only::Favourites, Only::Of(Kind::Login), Only::Of(Kind::Card)]);
        for shelf in &shelves {
            assert_eq!(index.find("", &[], shelf.only).len(), shelf.many);
        }
        assert_eq!(names(&all, &index.find("c", &[], shelves[5].only)), ["c"]);
        assert!(index.find("b", &[], shelves[5].only).is_empty());
        // Another vault's of the same name is another.
        assert!(Index::new(&[(2, &all, &places)], &seed).find("", &[], shelves[5].only).is_empty());
    }

    /// A server may send thousands: so many aren't painted, and what is in the rest is in the list all the same.
    #[test]
    fn there_are_no_more_shelves_than_can_be_painted() {
        let places: Vec<Place> = (0..5_000).map(|n| Place { id: None, sort: Sort::Folder, name: format!("{n:05}"), of: None }).collect();
        let mut one = entry("a", "", "");
        one.places = vec![4_999];
        let (open, seed): (&[Open], _) = (&[(1, &[one], &places)], RandomState::new());
        let index = Index::new(open, &seed);
        let shelves = shelves(open, &index, &seed);
        assert_eq!(shelves.len(), SHELVES);
        assert!(shelves[0].only == Only::All && index.find("a", &[], Only::All).len() == 1);
    }

    #[test]
    fn only_a_web_page_is_opened() {
        assert_eq!(page("example.com/in?a=b").as_deref(), Some("https://example.com/in?a=b"));
        assert_eq!(page("HTTP://ñandú.example.com:8080").as_deref(), Some("http://ñandú.example.com:8080"));
        for no in ["", "file:///C:/x.exe", "file://host/share/x.exe", "smb://host/x", "androidapp://com.example", "javascript:alert(1)", "C:\\x.exe", "https://a b", "https://ana@example.com", "https://x\" --run", "ms-settings:about", "https:///x", "\\\\host\\x", "x:99999", "hunter2"] {
            assert!(page(no).is_none(), "{no}");
        }
        assert_eq!(page("http://nas:5000").as_deref(), Some("http://nas:5000"));
        assert_eq!(["https://www.example.com/a", "example.com"].map(host), ["example.com"; 2]);
    }

    #[test]
    fn it_is_found_by_all_that_may_be_told_of_it_and_by_nothing_else() {
        let places = [Place { id: None, sort: Sort::Folder, name: "Trabajo".into(), of: None }, Place { id: None, sort: Sort::Organisation, name: "The office".into(), of: None }];
        let mut all = [entry("Router", "Admin", "https://www.home.example/login?token=hunter2"), entry("Visa", "", "")];
        all[0].places = vec![0, 1];
        all[0].extras = vec![("Número de serie".into(), true)];
        (all[1].kind, all[1].extras) = (Kind::Card, vec![("Number".into(), true), ("Bank's telephone".into(), false)]);
        let index = Index::new(&[(1, &all, &places)], &RandomState::new());
        let find = |query: &str| names(&all, &index.find(query, &[], Only::All)).join(",");
        // Any words, in any order, wherever each one is.
        for query in ["ROUTER", "adm rou", "home.example", "trabajo router", "serie numero", "exam serie admin"] {
            assert_eq!(find(query), "Router", "{query}");
        }
        assert_eq!(find("telephone"), "Visa");
        for query in ["hunter2", "login", "token", "office", "number visa", "router visa"] {
            assert_eq!(find(query), "", "{query}");
        }
        // Of one that wants the master password first, its fields aren't told.
        all[0].again = true;
        assert!(Index::new(&[(1, &all, &places)], &RandomState::new()).find("serie", &[], Only::All).is_empty());
    }

    #[test]
    fn the_name_goes_before_the_rest_and_what_begins_a_word_before_what_is_in_it() {
        let mut all = [entry("Remailer", "", ""), entry("Zen", "", "https://mailbox.example.com"), entry("Work mail", "", ""), entry("Mail", "", ""), entry("Zen two", "", "https://webmail.example.com"), entry("My mail", "", ""), entry("Any mail", "", "")];
        let seed = RandomState::new();
        let find = |all: &[Entry], lately: &[u64]| names(all, &Index::new(&[(1, all, &[])], &seed).find("mail", lately, Only::All)).join(", ");
        assert_eq!(find(&all, &[]), "Mail, Any mail, My mail, Work mail, Zen, Remailer, Zen two");
        // Among equals, those last used and then the favourites.
        (all[2].favourite, all[0].favourite) = (true, true);
        assert_eq!(find(&all, &[tag(1, &all[5], &seed)]), "Mail, My mail, Work mail, Any mail, Zen, Remailer, Zen two");
    }

    #[test]
    fn a_wrong_letter_is_forgiven_only_when_nothing_else_is_found() {
        let all = [entry("Example bank", "ana", "https://bank.example.com"), entry("Exemple", "", ""), entry("Netflix", "ana", "")];
        let index = Index::new(&[(1, &all, &[])], &RandomState::new());
        let find = |query: &str| names(&all, &index.find(query, &[], Only::All)).join(", ");
        assert_eq!([find("example"), find("exomple")], ["Example bank", "Example bank, Exemple"]);
        // Another letter, one too many, one missing, two the other way round; at the ends too, and with other words.
        for query in ["ntflix", "entflix", "nxetflix", "nextflix", "neftlix", "xnetflix", "etflix", "nítflix", "netflux", "nettflix", "neflix", "netfilx", "metflix", "netfliz", "netflixx", "nteflix ana", "netflx"] {
            assert_eq!(find(query), "Netflix", "{query}");
        }
        // Two of them, a short word, or one that goes on in what is another thing.
        for query in ["natflux", "bamk", "ann", "netflix\u{61}n", "exampel bamk"] {
            assert_eq!(find(query), "", "{query}");
        }
        // (With letters of more than a byte, wherever they go.)
        let far = [entry("Почта России", "", "")];
        let index = Index::new(&[(1, &far, &[])], &RandomState::new());
        for query in ["почто", "пчта", "попчта", "опчта", "жпочта", "zочта", "России", "росси", "рассии"] {
            assert_eq!(index.find(query, &[], Only::All).len(), usize::from(query.chars().count() >= LONG), "{query}");
        }
        assert!(one_off("ñandu", "ñando") && !one_off("abcde", "ab") && !one_off("abcde", ""));
    }

    #[test]
    fn what_is_in_the_trash_is_only_found_there() {
        let mut all = [entry("Old bank", "", ""), entry("Bank", "", "")];
        (all[0].trashed, all[0].favourite) = (true, true);
        let (open, seed): (&[Open], _) = (&[(1, &all, &[])], RandomState::new());
        let index = Index::new(open, &seed);
        for query in ["", "bank"] {
            assert_eq!(names(&all, &index.find(query, &[tag(1, &all[0], &seed)], Only::All)), ["Bank"]);
            assert_eq!(names(&all, &index.find(query, &[], Only::Trash)), ["Old bank"]);
        }
        assert!(index.len() == 1 && index.find("", &[], Only::Favourites).is_empty() && shelves(open, &index, &seed).iter().map(|s| s.only).eq([Only::All, Only::Of(Kind::Login)]));
    }

    #[test]
    fn an_entry_with_another_name_is_the_same_one() {
        let id = || super::super::Id::of("11111111-2222-4333-8444-555555555555");
        let (seed, one) = (RandomState::new(), entry("a", "", ""));
        let (was, is) = (Entry { id: id(), ..one.clone() }, Entry { id: id(), name: "b".into(), ..one.clone() });
        assert!(tag(1, &was, &seed) == tag(1, &is, &seed) && tag(2, &was, &seed) != tag(1, &is, &seed) && tag(1, &one, &seed) != tag(1, &was, &seed));
    }

    /// What a key typed costs, with a big vault: in a release build it has to be under 2 ms, whatever is typed.
    #[test]
    fn five_thousand_are_searched_at_once() {
        let places = [Place { id: None, sort: Sort::Folder, name: "Trabajo".into(), of: None }];
        let all: Vec<Entry> = (0..5000).map(|i| Entry { places: vec![0], extras: vec![("Número de cliente".into(), false)], ..entry(&format!("Sitio número {i}"), &format!("persona{i}@example.com"), &format!("https://s{i}.example.com/entrar")) }).collect();
        let began = Instant::now();
        let index = Index::new(&[(1, &all, &places)], &RandomState::new());
        println!("5,000 entries: index in {:?}", began.elapsed());
        assert!(index.text.capacity() >= index.text.len());
        for (query, many) in [("e", 5000), ("example", 5000), ("numero 19", 199), ("s1999.exa", 1), ("trabajo cliente persona499", 11), ("nothing", 0), ("persoma4321", 1), ("sytio nimero clientw", 5000)] {
            let took = (0..5).map(|_| {
                let began = Instant::now();
                assert_eq!(index.find(query, &[], Only::All).len(), many, "{query}");
                began.elapsed()
            }).min().unwrap();
            println!("{query:?}: {took:?}");
            // (One for tests is slower, and other tests run at the same time.)
            assert!(took.as_micros() < if cfg!(debug_assertions) { 60_000 } else { 2_000 }, "{query}: {took:?}");
        }
    }
}
