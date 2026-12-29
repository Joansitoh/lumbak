//! What is changed in a vault, with a server that nobody has: it does as the public description of the API says, and what is asked of it is written down.
use super::*;
use lumbak_core::json::Json;
use lumbak_core::vault::draft::{Draft, NAME as ITS_NAME, NOTES, PASSWORD as ITS_PASSWORD, USER};
use lumbak_core::vault::write::Write;
use lumbak_core::vault::{Fixed, Kind};

pub(crate) mod whole;

const ONE: &str = "0a1b2c3d-1111-4222-8333-444455556666";
const FOLDER: &str = "0a1b2c3d-aaaa-4222-8333-444455556666";
/// What is typed in these tests: nowhere but in the vault is it to be found.
const TYPED: &str = "typed by nobody, ñ";

type Parts = Vec<(String, String)>;
type Becomes = fn(String) -> Result<(u32, String), Fail>;

fn parts(json: &str) -> Parts {
    Json::of(json).unwrap().entries().map(|(name, value)| (name, value.raw().to_owned())).collect()
}
fn object(parts: &Parts) -> String {
    format!("{{{}}}", parts.iter().map(|(name, value)| format!("\"{name}\":{value}")).collect::<Vec<_>>().join(","))
}
fn part<'a>(parts: &'a Parts, name: &str) -> &'a str {
    parts.iter().find(|(n, _)| n == name).map_or("null", |(_, value)| value)
}
fn put(parts: &mut Parts, name: &str, value: &str) {
    parts.retain(|(n, _)| n != name);
    parts.push((name.into(), value.into()));
}

/// What the server has, and what was asked of it to change that.
#[derive(Default)]
pub(super) struct Store {
    items: Vec<Parts>,
    folders: Vec<Parts>,
    clock: u32,
    pub writes: Vec<String>,
    /// What becomes of the answer of one that changes something, once it is done.
    pub answers: Option<Becomes>,
}

/// What it takes of an item. **Of the rest it says nothing and keeps nothing.**
const TAKEN: [&str; 16] = ["type", "folderId", "favorite", "reprompt", "key", "name", "notes", "fields", "passwordHistory", "login", "card", "identity", "secureNote", "sshKey", "archivedDate", "organizationId"];

impl Store {
    pub fn lists(&self) -> [String; 2] {
        [&self.folders, &self.items].map(|all| all.iter().map(object).collect::<Vec<_>>().join(","))
    }

    fn now(&mut self) -> String {
        self.clock += 1;
        format!("\"2026-12-01T00:{:02}:{:02}.123Z\"", self.clock / 60, self.clock % 60)
    }

    fn item(&mut self, id: &str) -> Option<&mut Parts> {
        self.items.iter_mut().find(|item| part(item, "id") == format!("\"{id}\""))
    }

    /// (As [`TAKEN`] of what is sent, and what is only its own to say.)
    fn takes(&mut self, id: &str, body: &str) -> Parts {
        let sent = parts(body);
        assert!(sent.iter().all(|(name, _)| TAKEN.contains(&&name[..]) || ["lastKnownRevisionDate", "fromTheFuture"].contains(&&name[..])), "{sent:?}");
        let mut new: Parts = sent.into_iter().filter(|(name, _)| TAKEN.contains(&&name[..])).collect();
        let now = self.now();
        put(&mut new, "id", &format!("\"{id}\""));
        put(&mut new, "revisionDate", &now);
        put(&mut new, "edit", "true");
        if let Some(old) = self.item(id) {
            ["attachments", "creationDate", "deletedDate"].iter().for_each(|name| put(&mut new, name, part(old, name)));
        }
        new
    }

    pub fn answer(&mut self, verb: &str, path: &str, body: &str) -> (u32, String) {
        let ways: Vec<&str> = path.trim_start_matches('/').split('/').collect();
        if verb != "GET" {
            self.writes.push(format!("{verb} {path}"));
        }
        let none = (404, r#"{"message":"Resource not found."}"#.to_owned());
        match (verb, &ways[..]) {
            ("GET", ["ciphers", id, "details"]) => self.item(id).map_or(none, |item| (200, object(item))),
            ("POST", ["ciphers"]) => {
                let id = format!("99999999-0000-4000-8000-{:012}", self.items.len());
                let new = self.takes(&id, body);
                self.items.push(new);
                (200, object(&self.items[self.items.len() - 1]))
            }
            ("PUT", ["ciphers", id]) => {
                let Some(old) = self.item(id) else { return none };
                if part(old, "revisionDate") != part(&parts(body), "lastKnownRevisionDate") {
                    return (400, r#"{"message":"The cipher you are updating is out of date. Please save your work, sync your vault, and try again."}"#.into());
                }
                let new = self.takes(id, body);
                *self.item(id).unwrap() = new.clone();
                (200, object(&new))
            }
            ("PUT", ["ciphers", id, what @ ("partial" | "delete" | "restore")]) => {
                let now = self.now();
                let Some(item) = self.item(id) else { return none };
                put(item, "revisionDate", &now);
                match *what {
                    "partial" => ["folderId", "favorite"].iter().for_each(|name| put(item, name, part(&parts(body), name))),
                    "delete" => put(item, "deletedDate", &now),
                    _ => put(item, "deletedDate", "null"),
                }
                (200, if *what == "delete" { String::new() } else { object(item) })
            }
            ("POST", ["folders"]) => {
                let new = vec![("id".into(), format!("\"99999999-0000-4000-9000-{:012}\"", self.folders.len())), parts(body).remove(0)];
                self.folders.push(new.clone());
                (200, object(&new))
            }
            ("PUT" | "DELETE", ["folders", id]) => {
                let Some(at) = self.folders.iter().position(|folder| part(folder, "id") == format!("\"{id}\"")) else { return none };
                if verb == "DELETE" {
                    self.folders.remove(at);
                    self.items.iter_mut().filter(|item| part(item, "folderId") == format!("\"{id}\"")).for_each(|item| put(item, "folderId", "null"));
                    return (200, String::new());
                }
                put(&mut self.folders[at], "name", part(&parts(body), "name"));
                (200, object(&self.folders[at]))
            }
            _ => (500, format!("{verb} {path} isn't in the description")),
        }
    }
}

/// A vault, open, with a login that has a passkey and a file, and a folder where it is.
fn kept(name: &str) -> Try {
    let mut one = Try::new(name);
    one.server.set(|s| {
        let key = s.account.key;
        let mine = |text: &str| format!("\"{}\"", sealed(&key, text.as_bytes()));
        let item = format!(
            r#"{{"id":"{ONE}","type":1,"name":{},"notes":null,"favorite":false,"reprompt":0,"key":null,"folderId":"{FOLDER}","organizationId":null,"edit":true,"revisionDate":"2026-12-01T00:00:00.1234567Z","creationDate":"2026-01-01T00:00:00Z","deletedDate":null,"archivedDate":null,"fromTheFuture":{{"a":[1.0]}},
            "login":{{"uris":[{{"uri":{},"match":1,"uriChecksum":null}}],"username":{},"password":{},"passwordRevisionDate":null,"totp":null,"later":1,"fido2Credentials":[{{"credentialId":{},"new":2}}]}},"fields":null,"passwordHistory":null,"attachments":[{{"id":"abc","fileName":{},"key":{}}}]}}"#,
            mine(NAME), mine(SITE), mine("sam"), mine(SECRET), mine("passkey"), mine("file.pdf"), mine("its key")
        );
        s.store = Some(Store { items: vec![parts(&item)], folders: vec![parts(&format!(r#"{{"id":"{FOLDER}","name":{}}}"#, mine("Work")))], ..Store::default() });
    });
    assert!(is_open(&one.connect()));
    one
}

fn id(text: &str) -> Id {
    Id::of(text).unwrap()
}

impl Try {
    fn draft(&self, at: usize) -> Draft {
        self.now().held.unwrap().draft(at).unwrap_or_else(|why| panic!("{why:?}"))
    }

    /// The first item with that user, to be saved.
    fn edited(&self, user: &str) -> Write {
        let mut draft = self.draft(0);
        draft.set(USER, secret(user));
        Write::Save(draft)
    }

    fn note(&self, name: &str) -> Write {
        let mut draft = self.now().held.unwrap().blank(Kind::Note).unwrap();
        draft.set(ITS_NAME, secret(name));
        draft.set(NOTES, secret(TYPED));
        Write::Save(draft)
    }

    fn writes(&self) -> Vec<String> {
        held(&self.server.0).store.as_ref().unwrap().writes.clone()
    }

    fn store(&self, change: impl FnOnce(&mut Store)) {
        self.server.set(|s| change(s.store.as_mut().unwrap()));
    }

    /// As somebody else with the same vault does.
    fn elsewhere(&self, name: &str, value: &str) {
        self.server.set(|s| {
            s.revision += 1;
            let store = s.store.as_mut().unwrap();
            let now = store.now();
            let item = store.item(ONE).unwrap();
            put(item, name, value);
            put(item, "revisionDate", &now);
        });
    }

    /// What the server has, opened as a new PC would.
    fn there(&self) -> Opened {
        let state = held(&self.server.0);
        Opened::new(&Cng, &state.sync(), bitwarden::Key::back(&state.account.key).unwrap()).unwrap_or_else(|_| panic!())
    }

    /// What is in memory, what the copy has and what the server has are the same.
    fn agrees(&mut self) {
        let users = |held: &dyn Held| held.entries().iter().map(|e| (e.name.clone(), e.user.clone(), e.favourite, e.trashed, e.places.clone())).collect::<Vec<_>>();
        let there = users(&self.there());
        assert!(users(&*self.now().held.unwrap()) == there, "in memory");
        let (state, copy) = (held(&self.server.0).account.key, self.copy().unwrap());
        let copy = Opened::new(&Cng, copy.sync.text(), bitwarden::Key::back(&state).unwrap()).unwrap_or_else(|_| panic!());
        assert!(users(&copy) == there, "in the copy");
    }
}

fn saved(told: &Told) -> Id {
    match &told.wrote {
        Wrote::Saved(Some(id)) => id.clone(),
        Wrote::Not(fail) => panic!("{fail:?}"),
        _ => panic!("nothing"),
    }
}
fn not(told: &Told) -> Option<Fail> {
    if let Wrote::Not(fail) = told.wrote { Some(fail) } else { None }
}

#[test]
fn an_edit_is_saved_with_all_that_was_in_it() {
    let mut one = kept("write-edit");
    let was = held(&one.server.0).store.as_ref().unwrap().items[0].clone();
    one.forgets_requests();
    let mut draft = one.draft(0);
    draft.set(USER, secret("samantha"));
    draft.set(ITS_PASSWORD, secret(TYPED));
    let told = one.ask(Ask::Write(Write::Save(draft)));
    assert!(saved(&told) == id(ONE) && is_open(&told) && told.fail.is_none());
    // Read again there and then, and written once.
    assert_eq!(one.server.paths(), ["token", "details", ONE]);
    assert_eq!(one.writes(), [format!("PUT /ciphers/{ONE}")]);
    let is = held(&one.server.0).store.as_ref().unwrap().items[0].clone();
    for name in ["name", "attachments", "folderId", "creationDate", "favorite"] {
        assert_eq!(part(&is, name), part(&was, name));
    }
    let login = |of: &Parts| parts(part(of, "login"));
    for name in ["uris", "fido2Credentials", "later"] {
        assert_eq!(part(&login(&is), name), part(&login(&was), name));
    }
    let draft = one.draft(0);
    assert!(draft.text(USER) == "samantha" && draft.text(ITS_PASSWORD) == TYPED && one.now().held.unwrap().entries()[0].passkey);
    assert!(Json::of(part(&is, "passwordHistory")).unwrap().items().count() == 1);
    one.agrees();
    // The next time it is brought whole, once.
    one.forgets_requests();
    one.ask(Ask::Sync);
    one.ask(Ask::Sync);
    assert_eq!(one.server.paths(), ["token", "revision-date", "sync?excludeDomains=true", "token", "revision-date"]);
    // Another edit goes on from there.
    assert!(saved(&one.ask(Ask::Write(one.edited("sam again")))) == id(ONE));
    one.agrees();
}

#[test]
fn all_that_can_be_asked_is_done_and_agreed_on() {
    let mut one = kept("write-all");
    let folder = saved(&one.ask(Ask::Write(Write::NewFolder(secret("New")))));
    let note = saved(&one.ask(Ask::Write(one.note("A note"))));
    for what in [
        Write::Move { id: note.clone(), to: Some(folder.clone()) }, Write::Favourite { id: note.clone(), yes: true }, Write::NameFolder(folder.clone(), secret("Newer")), Write::Trash(id(ONE)), Write::Restore(id(ONE)), Write::Move { id: id(ONE), to: None }, Write::Trash(note.clone()),
    ] {
        let of = what.of().cloned();
        assert!(Some(saved(&one.ask(Ask::Write(what)))) == of);
        one.agrees();
    }
    let held = one.now().held.unwrap();
    assert!(held.entries()[1].trashed && held.entries()[1].favourite && held.draft(1).err() == Some(Fixed::Trashed) && held.places()[1].name == "Newer");
    // The folder goes, and its items stay.
    saved(&one.ask(Ask::Write(Write::Restore(note.clone()))));
    saved(&one.ask(Ask::Write(Write::DropFolder(folder.clone()))));
    one.agrees();
    let held = one.now().held.unwrap();
    assert!(held.places().len() == 1 && held.entries().len() == 2 && held.entries()[1].places.is_empty() && !held.entries()[1].trashed);
    let (note, folder) = (note.text().to_owned(), folder.text().to_owned());
    assert_eq!(one.writes().iter().map(|one| one.replace(&note, "{note}").replace(&folder, "{folder}").replace(ONE, "{one}")).collect::<Vec<_>>(), [
        "POST /folders", "POST /ciphers", "PUT /ciphers/{note}/partial", "PUT /ciphers/{note}/partial", "PUT /folders/{folder}", "PUT /ciphers/{one}/delete", "PUT /ciphers/{one}/restore", "PUT /ciphers/{one}/partial", "PUT /ciphers/{note}/delete",
        "PUT /ciphers/{note}/restore", "DELETE /folders/{folder}",
    ]);
}

#[test]
fn what_was_changed_elsewhere_is_not_written_over() {
    let mut one = kept("write-conflict");
    let mine = one.edited("mine");
    let theirs = format!("\"{}\"", sealed(&held(&one.server.0).account.key, b"theirs"));
    one.elsewhere("notes", &theirs);
    let told = one.ask(Ask::Write(mine));
    assert!(not(&told) == Some(Fail::Conflict) && one.writes().is_empty() && told.fail.is_none());
    // What there is now is there to be seen, and from there on it goes.
    assert!(one.draft(0).text(NOTES) == "theirs" && one.draft(0).text(USER) == "sam");
    one.agrees();
    // Between its being read and its being written: the server says it.
    let mine = one.edited("mine");
    let server = Arc::downgrade(&one.server);
    let other = Mutex::new(Some(format!("\"{}\"", sealed(&held(&one.server.0).account.key, b"theirs again"))));
    one.server.set(|s| {
        s.hook = Some(Box::new(move |_, url| {
            if url.ends_with(ONE) && let (Some(server), Some(notes)) = (server.upgrade(), held(&other).take()) {
                server.set(|s| {
                    let store = s.store.as_mut().unwrap();
                    let now = store.now();
                    let item = store.item(ONE).unwrap();
                    put(item, "notes", &notes);
                    put(item, "revisionDate", &now);
                });
            }
            None
        }));
    });
    assert!(not(&one.ask(Ask::Write(mine))) == Some(Fail::Conflict) && one.writes().len() == 1);
    assert!(one.draft(0).text(NOTES) == "theirs again" && one.draft(0).text(USER) == "sam");
    one.agrees();
    // What somebody else took away isn't there any more.
    let mine = one.edited("mine");
    one.store(|s| s.items.clear());
    assert!(not(&one.ask(Ask::Write(mine))) == Some(Fail::Gone) && one.now().held.unwrap().entries().is_empty());
}

/// It got there and the answer didn't come back, or came back cut or being something else: it is looked for, and not sent again.
#[test]
fn an_answer_that_is_lost_is_not_a_second_write() {
    let answers: [Becomes; 7] = [
        |_| Err(Fail::Offline),
        |said| Ok((200, said[..said.len() / 2].to_owned())),
        |_| Ok((200, "<html>".into())),
        |_| Ok((200, "{}".into())),
        |said| Ok((200, said.replace("0a1b2c3d", "ffffffff").replace("99999999", "all"))),
        |_| Ok((504, String::new())),
        |_| Err(Fail::Changed),
    ];
    let mut one = kept("write-lost");
    for (n, answer) in answers.into_iter().enumerate() {
        one.store(|s| (s.writes.clear(), s.answers = Some(answer)).0);
        let told = one.ask(Ask::Write(one.edited(&format!("sam {n}"))));
        assert!(saved(&told) == id(ONE) && one.writes().len() == 1 && one.draft(0).text(USER) == format!("sam {n}"), "{n}");
        // (Two notes that are the same but for this one's being new.)
        let before = one.there().entries().len();
        let new = saved(&one.ask(Ask::Write(one.note("the same"))));
        assert!(one.writes().len() == 2 && one.there().entries().len() == before + 1 && one.there().entries().iter().any(|e| e.id.as_ref() == Some(&new)), "{n}");
        one.agrees();
    }
}

#[test]
fn what_did_not_get_there_is_said_and_waits_for_nobody() {
    let mut one = kept("write-offline");
    let off = |one: &Try, from: &'static str| one.server.set(|s| s.hook = Some(Box::new(move |_, url| url.contains(from).then_some(Err(Fail::Offline)))));
    // Only that one doesn't go: it was looked for, and it isn't there.
    off(&one, "/ciphers/0a1b2c3d-1111-4222-8333-444455556666");
    assert!(not(&one.ask(Ask::Write(one.edited("mine")))) == Some(Fail::Offline) && one.writes().is_empty());
    off(&one, "https://");
    let told = one.ask(Ask::Write(one.edited("mine")));
    assert!(not(&told) == Some(Fail::Offline) && is_open(&told) && one.draft(0).text(USER) == "sam");
    // With a network again nothing goes by itself.
    one.server.set(|s| s.hook = Some(Box::new(|_, _| None)));
    let told = one.ask(Ask::Sync);
    assert!(told.wrote == Wrote::Nothing && one.writes().is_empty());
    one.vaults.used(1, Instant::now());
    one.again();
    one.ask(Ask::Unlock(secret(PASSWORD)));
    assert!(one.writes().is_empty() && one.there().entries()[0].user == "sam");
}

/// Sent, and then nothing more of the network: nobody knows. Asked again, it is looked for before it is sent.
#[test]
fn what_nobody_knows_is_looked_for_the_next_time() {
    for got_there in [true, false] {
        let mut one = kept(if got_there { "write-unsure" } else { "write-unsure-not" });
        let cut = |one: &Try| {
            let dead = AtomicBool::new(false);
            one.server.set(|s| {
                s.hook = Some(Box::new(move |_, url| {
                    let was = dead.swap(dead.load(SeqCst) || url.ends_with("/ciphers"), SeqCst);
                    (was || dead.load(SeqCst) && !got_there).then_some(Err(Fail::Offline))
                }));
            });
            one.store(|s| s.answers = Some(|_| Err(Fail::Offline)));
        };
        cut(&one);
        let what = || one.note("a note");
        let (first, second) = (what(), what());
        assert_eq!(not(&one.ask(Ask::Write(first))), Some(Fail::Unsure));
        // (With no network still, it is as it was.)
        one.server.set(|s| s.hook = Some(Box::new(|_, _| Some(Err(Fail::Offline)))));
        let Write::Save(draft) = &second else { panic!() };
        assert_eq!(not(&one.ask(Ask::Write(Write::Save(draft.copy())))), Some(Fail::Offline));
        // (And brought meanwhile, it is not taken for one there was.)
        one.server.set(|s| {
            s.revision += 1;
            s.hook = Some(Box::new(|_, _| None));
        });
        one.store(|s| s.answers = None);
        one.ask(Ask::Sync);
        saved(&one.ask(Ask::Write(second)));
        assert_eq!((one.writes().len(), one.there().entries().len()), (1, 2), "{got_there}");
        one.agrees();
        // From then on another that is the same is another.
        saved(&one.ask(Ask::Write(one.note("a note"))));
        assert_eq!(one.there().entries().len(), 3);
    }
}

/// Locked while a new one was on its way, or right after nobody knew of it: written again, there is still one.
#[test]
fn a_lock_does_not_make_it_twice() {
    for (n, stops) in [true, false].into_iter().enumerate() {
        let mut one = kept(&format!("write-lock-unsure-{n}"));
        let dead = Arc::new(AtomicBool::new(false));
        let is_dead = dead.clone();
        one.store(|s| s.answers = Some(|_| Err(Fail::Offline)));
        one.server.set(|s| s.hook = Some(Box::new(move |_, url| {
            let was = is_dead.swap(is_dead.load(SeqCst) || url.ends_with("/ciphers"), SeqCst);
            was.then_some(Err(Fail::Offline))
        })));
        let again = one.note("a note");
        one.vaults.ask(1, Ask::Write(one.note("a note")), None, Instant::now());
        if stops {
            let end = Instant::now() + WAIT;
            while one.there().entries().len() < 2 {
                assert!(Instant::now() < end);
                std::thread::sleep(Duration::from_millis(1));
            }
        } else {
            one.settles();
            assert_eq!(not(&one.now()), Some(Fail::Unsure));
        }
        one.ask(Ask::Lock);
        one.store(|s| s.answers = None);
        one.server.set(|s| s.hook = None);
        one.server.set(|s| s.revision += 1);
        // (Open again it is brought by itself, and there it is.)
        one.ask(Ask::Unlock(secret(PASSWORD)));
        assert_eq!(one.now().held.unwrap().entries().len(), 2, "{n}");
        saved(&one.ask(Ask::Write(again)));
        assert_eq!((one.writes().len(), one.there().entries().len()), (1, 2), "{n}");
        one.agrees();
        saved(&one.ask(Ask::Write(one.note("a note"))));
        assert_eq!(one.there().entries().len(), 3);
    }
}

/// Two in a row, and one of somebody else's within the same second: what counts is what the item says when it is read again, and not when it says it was.
#[test]
fn two_changes_in_the_same_second_are_two() {
    let mut one = kept("write-same-second");
    for user in ["one", "two", "three"] {
        saved(&one.ask(Ask::Write(one.edited(user))));
    }
    let mine = one.edited("mine");
    let theirs = format!("\"{}\"", sealed(&held(&one.server.0).account.key, b"theirs"));
    one.store(|s| put(s.item(ONE).unwrap(), "notes", &theirs)); // (with the same date as it had)
    assert!(not(&one.ask(Ask::Write(mine))) == Some(Fail::Conflict) && one.writes().len() == 3);
    assert!(one.draft(0).text(USER) == "three" && one.draft(0).text(NOTES) == "theirs");
    one.agrees();
}

#[test]
fn whatever_the_server_says_no_with_is_told_by_its_kind() {
    let mut one = kept("write-no");
    for (status, answer, fail) in [(400, r#"{"message":"An organization doesn't let you."}"#, Fail::Refused), (403, "", Fail::Refused), (429, "", Fail::Wait), (302, "", Fail::Changed), (404, "", Fail::Gone)] {
        one.server.set(|s| s.hook = Some(Box::new(move |_, url| url.ends_with(ONE).then(|| Ok((status, answer.to_owned()))))));
        assert_eq!(not(&one.ask(Ask::Write(one.edited("mine")))), Some(fail), "{status}");
        assert!(one.draft(0).text(USER) == "sam");
    }
    // The session is over: the user signs in again, and what was typed is still theirs.
    one.server.set(|s| (s.token, s.hook) = (s.token + 1, None));
    let told = one.ask(Ask::Write(one.edited("mine")));
    assert!(not(&told) == Some(Fail::SignIn) && wants_sign_in(&told) && one.writes().is_empty());
    one.forgets_requests();
    assert!(not(&one.ask(Ask::Write(one.edited("mine")))) == Some(Fail::SignIn) && one.server.paths().is_empty());
    assert!(is_open(&one.ask(Ask::Unlock(secret(PASSWORD)))));
    assert!(saved(&one.ask(Ask::Write(one.edited("mine")))) == id(ONE));
}

/// Rule 9. Locked, nothing is written; and what a worker had of it is gone at once, while it waits.
#[test]
fn locked_in_the_middle_nothing_is_written() {
    for (n, stops) in ["/details", ONE].into_iter().enumerate() {
        let mut one = kept(&format!("write-locked-{n}"));
        let (go, wait) = channel::<()>();
        let (at, wait) = (Arc::new(AtomicBool::new(false)), Mutex::new(wait));
        let is_at = at.clone();
        one.server.set(|s| {
            s.hook = Some(Box::new(move |_, url| {
                if url.ends_with(stops) {
                    at.store(true, SeqCst);
                    _ = held(&wait).recv_timeout(WAIT);
                }
                None
            }));
        });
        one.vaults.ask(1, Ask::Write(one.edited(TYPED)), None, Instant::now());
        assert!(one.now().wrote == Wrote::Saving && is_open(&one.now()));
        // (With one on its way, another isn't taken.)
        one.vaults.ask(1, Ask::Write(Write::Trash(id(ONE))), None, Instant::now());
        let end = Instant::now() + WAIT;
        while !is_at.load(SeqCst) {
            assert!(Instant::now() < end);
            std::thread::sleep(Duration::from_millis(1));
        }
        let (late, watch) = (Arc::downgrade(&one.vaults.all[0].turn), one.vaults.watch);
        let has: Vec<_> = held(&late.upgrade().unwrap().has).iter().filter_map(Weak::upgrade).collect();
        watch.hears(Sign::WindowsLocked);
        assert!(left(watch) == 0 && !has.is_empty());
        drop(has);
        one.vaults.came(Instant::now());
        assert!(one.now().held.is_none() && one.now().wrote == Wrote::Nothing);
        go.send(()).unwrap();
        while late.strong_count() > 0 {
            assert!(Instant::now() < end);
            one.vaults.came(Instant::now());
            std::thread::sleep(Duration::from_millis(1));
        }
        // (What was on its way already may be there: it is seen when it is brought. Nothing goes after it.)
        assert!(one.now().held.is_none() && one.now().wrote == Wrote::Nothing && one.writes().len() == n);
        one.vaults.ask(1, Ask::Write(Write::Trash(id(ONE))), None, Instant::now());
        one.settles();
        assert!(one.writes().len() == n);
        watch.hears(Sign::WindowsUnlocked);
        one.ask(Ask::Unlock(secret(PASSWORD)));
        one.ask(Ask::Sync);
        one.agrees();
    }
}

#[test]
fn what_wants_the_master_password_again_wants_it_to_be_changed() {
    let mut one = kept("write-again");
    let mut draft = one.draft(0);
    draft.again = true;
    saved(&one.ask(Ask::Write(Write::Save(draft))));
    let asks = |one: &mut Try| [one.edited("mine"), Write::Trash(id(ONE))].map(|what| not(&one.ask(Ask::Write(what))));
    let writes = one.writes().len();
    assert_eq!(asks(&mut one), [Some(Fail::Again); 2]);
    one.ask(Ask::Check(secret("another")));
    assert_eq!(asks(&mut one), [Some(Fail::Again); 2]);
    assert!(one.writes().len() == writes && one.ask(Ask::Check(secret(PASSWORD))).checked);
    // (What says nothing of it wants nothing, nor spends it.)
    saved(&one.ask(Ask::Write(Write::Favourite { id: id(ONE), yes: true })));
    saved(&one.ask(Ask::Write(one.edited("mine"))));
    assert_eq!(asks(&mut one), [Some(Fail::Again); 2]);
}

/// One that was being brought as something was saved doesn't put back what there was.
#[test]
fn a_sync_and_a_save_go_one_after_the_other() {
    let mut one = kept("write-line");
    one.server.set(|s| {
        s.revision += 1;
        s.hook = Some(Box::new(|_, url| {
            if url.contains("/sync") {
                std::thread::sleep(Duration::from_millis(60));
            }
            None
        }));
    });
    one.forgets_requests();
    one.vaults.ask(1, Ask::Sync, None, Instant::now());
    one.vaults.ask(1, Ask::Write(one.edited("mine")), None, Instant::now());
    one.settles();
    let paths = one.server.paths();
    let at = |what: &str| paths.iter().position(|path| path.starts_with(what)).unwrap();
    assert!(at("sync") < at("details") || at("sync") > at(ONE), "{paths:?}");
    assert!(saved(&one.now()) == id(ONE) && one.draft(0).text(USER) == "mine");
    one.agrees();
}

/// Rules 3 and 4: neither in the folder nor in what is sent can what was typed be read.
#[test]
fn nothing_of_what_was_typed_is_left_in_clear() {
    let mut one = kept("write-clear");
    let words = [TYPED, "typed by", "a made-up folder", "samantha"];
    saved(&one.ask(Ask::Write(one.note(TYPED))));
    saved(&one.ask(Ask::Write(Write::NewFolder(secret("a made-up folder")))));
    saved(&one.ask(Ask::Write(one.edited("samantha"))));
    one.server.set(|s| s.hook = Some(Box::new(|_, _| Some(Err(Fail::Offline)))));
    assert!(not(&one.ask(Ask::Write(one.edited(TYPED)))).is_some());
    let asked = held(&one.server.0).asked.iter().map(|(url, body)| format!("{url} {body}")).collect::<String>();
    let copy = one.copy().unwrap();
    for word in words {
        assert!(!asked.contains(word) && !copy.sync.text().contains(word), "{word}");
        for file in one.files().iter().filter(|file| file.is_file()) {
            let bytes = std::fs::read(file).unwrap();
            let wide: Vec<u8> = word.encode_utf16().flat_map(u16::to_le_bytes).collect();
            assert!([word.as_bytes(), &wide].iter().all(|word| !bytes.windows(word.len()).any(|part| part == *word)), "{file:?}");
        }
    }
}

/// Rule 17.
#[test]
fn a_trial_changes_nothing() {
    let one = kept("write-trial");
    let mut trial = Vaults::watch(Real::of(["--trial"]), &one.data, After::Hour, || {});
    trial.ask(1, connect(PASSWORD), None, Instant::now());
    trial.ask(1, Ask::Write(one.edited("mine")), None, Instant::now());
    assert!(trial.told()[0].wrote == Wrote::Not(Fail::Offline) && one.writes().is_empty());
}
