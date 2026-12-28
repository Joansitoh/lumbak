//! What of the open vaults a search finds, and in which order; and which of an entry's addresses may be opened.
use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;

use super::{Entry, Kind, Place, Sort, wipe};
use crate::search::folded;

/// How many of those last used are told first.
const LATELY: usize = 5;
/// How many folders, organisations and collections are offered: each is painted, whatever is in view.
// ponytail: the first ones by name; what is in the others is in the list and is found. Paint only those in view if somebody misses one.
const SHELVES: usize = 200;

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
    /// Its user and its addresses.
    rest: Range<usize>,
    favourite: bool,
    kind: Kind,
    places: Vec<u64>,
}

impl Row {
    fn is(&self, only: Only) -> bool {
        match only {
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
}

/// Which entry that is, whatever its place in the vault: see [`At::tag`].
pub fn tag(vault: u32, entry: &Entry, seed: &RandomState) -> u64 {
    seed.hash_one((vault, &entry.name, &entry.user, entry.sites.first()))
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
    for row in &index.rows {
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
    places.sort_by(|a, b| {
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
        let long: usize = all().map(|(_, _, e, _)| e.name.len() + e.user.len() + 1 + e.sites.iter().map(|s| s.len() + 1).sum::<usize>()).sum();
        let mut text = String::with_capacity(long + long / 2);
        // (Each place's own number once, and not for every entry that is in it.)
        let known: HashMap<u32, Vec<Option<u64>>> = vaults.iter().map(|(vault, _, places)| (*vault, (0..places.len()).map(|at| place(*vault, places, at, seed)).collect())).collect();
        let mut rows: Vec<Row> = all()
            .map(|(vault, entry, e, _)| {
                let from = text.len();
                text.extend(folded(&e.name));
                let name = from..text.len();
                for part in std::iter::once(&e.user[..]).chain(e.sites.iter().map(|site| bare(site))) {
                    text.extend(folded(part));
                    text.push('\n');
                }
                let mut places: Vec<u64> = e.places.iter().filter_map(|at| *known.get(&vault)?.get(*at)?).collect();
                places.sort_unstable();
                places.dedup();
                Row { at: At { vault, entry, tag: tag(vault, e, seed) }, rest: name.end..text.len(), name, favourite: e.favourite, kind: e.kind, places }
            })
            .collect();
        rows.sort_unstable_by(|a, b| text[a.name.clone()].cmp(&text[b.name.clone()]).then_with(|| (a.at.vault, a.at.entry).cmp(&(b.at.vault, b.at.entry))));
        Index { text, rows }
    }

    pub fn len(&self) -> usize { self.rows.len() }

    pub fn is_empty(&self) -> bool { self.rows.is_empty() }

    /// The one with that tag, if it is still there.
    pub fn tagged(&self, tag: u64) -> Option<At> {
        self.rows.iter().map(|row| row.at).find(|at| at.tag == tag)
    }

    /// That entry, wherever it is by now: at its place if it hasn't moved, for two that are called the same have the same tag.
    pub fn still(&self, was: At) -> Option<At> {
        self.rows.iter().map(|row| row.at).find(|at| *at == was).or_else(|| self.tagged(was.tag))
    }

    /// What has every word of `query` in its name, its user or its addresses: first those whose name starts with it, then those with
    /// a word that does. With nothing searched for, all of them: those last used (`lately`, the last one first), the favourites and
    /// the rest, each only once. Of all that, only what is of `only`.
    pub fn find(&self, query: &str, lately: &[u64], only: Only) -> Vec<(Group, At)> {
        let query: String = folded(query.trim()).collect();
        if query.is_empty() && only != Only::All {
            return self.rows.iter().filter(|row| row.is(only)).map(|row| (Group::Found, row.at)).collect();
        }
        if query.is_empty() {
            let used: Vec<At> = lately.iter().filter_map(|tag| self.tagged(*tag)).take(LATELY).collect();
            let rest = |favourite| self.rows.iter().filter(move |row| row.favourite == favourite).map(|row| row.at);
            let [favourites, all] = [(Group::Favourite, true), (Group::All, false)].map(|(group, favourite)| rest(favourite).filter(|at| !used.contains(at)).map(move |at| (group, at)));
            return used.iter().map(|at| (Group::Lately, *at)).chain(favourites).chain(all).collect();
        }
        let words: Vec<&str> = query.split_whitespace().collect();
        let mut found: Vec<(u8, usize, usize)> = self.rows.iter().enumerate().filter(|(_, row)| row.is(only)).filter_map(|(n, row)| {
            let (name, rest) = (&self.text[row.name.clone()], &self.text[row.rest.clone()]);
            let rank = if name.starts_with(&query) {
                0
            } else if words.iter().all(|word| name.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(word))) {
                1
            } else if words.iter().all(|word| name.contains(word)) {
                2
            } else if words.iter().all(|word| name.contains(word) || rest.contains(word)) {
                3
            } else {
                return None;
            };
            Some((rank, lately.iter().position(|tag| *tag == row.at.tag).unwrap_or(usize::MAX), n))
        }).collect();
        // (Those that are alike stay by name, as the rows are.)
        found.sort_unstable();
        found.into_iter().map(|(.., n)| (Group::Found, self.rows[n].at)).collect()
    }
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
        Entry { kind: Kind::Login, name: name.into(), user: user.into(), sites: vec![site.into()], password: true, code: false, notes: false, extras: vec![], passkey: false, favourite: false, again: false, places: vec![] }
    }

    fn names<'a>(entries: &'a [Entry], found: &[(Group, At)]) -> Vec<&'a str> {
        found.iter().map(|(_, at)| &entries[at.entry].name[..]).collect()
    }

    #[test]
    fn a_name_that_starts_with_it_comes_first() {
        let all = [entry("My bank", "ana", "https://bank.example.com"), entry("Zen", "banker@example.com", ""), entry("Embankment", "", ""), entry("Bánk of Example", "", ""), entry("Films", "", "https://films.example.com")];
        let index = Index::new(&[(1, &all, &[])], &RandomState::new());
        assert_eq!(names(&all, &index.find(" BANK ", &[], Only::All)), ["Bánk of Example", "My bank", "Embankment", "Zen"]);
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
        let place = |sort, name: &str, of| Place { sort, name: name.into(), of };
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
        let places: Vec<Place> = (0..5_000).map(|n| Place { sort: Sort::Folder, name: format!("{n:05}"), of: None }).collect();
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

    /// What a key typed costs, with as many as a vault may have.
    #[test]
    fn two_thousand_are_searched_at_once() {
        let all: Vec<Entry> = (0..2000).map(|i| entry(&format!("Sitio número {i}"), &format!("persona{i}@example.com"), &format!("https://s{i}.example.com/entrar"))).collect();
        let began = Instant::now();
        let index = Index::new(&[(1, &all, &[])], &RandomState::new());
        let made = began.elapsed();
        let began = Instant::now();
        let (some, one) = (index.find("numero 19", &[], Only::All).len(), index.find("s1999.exa", &[], Only::All).len());
        println!("2000 entries: index {made:?}, two searches {:?}", began.elapsed());
        assert_eq!((some, one, index.text.capacity() >= index.text.len()), (139, 1, true));
        // (Far under a frame's 16 ms in a release build; one for tests is some 20 times slower.)
        assert!(began.elapsed().as_millis() < 400);
    }
}
