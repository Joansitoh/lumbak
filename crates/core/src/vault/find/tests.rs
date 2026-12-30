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
