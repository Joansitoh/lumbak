//! For the page: a vault that is open and has something of each kind, with more in it than anybody here knows of; what becomes of the network; and what of it is
//! another after each thing that is done there.
use super::*;

pub(crate) const LOGIN: &str = ONE;
pub(crate) const CARD: &str = "0a1b2c3d-2222-4222-8333-444455556666";
pub(crate) const PERSON: &str = "0a1b2c3d-3333-4222-8333-444455556666";
pub(crate) const PAPER: &str = "0a1b2c3d-4444-4222-8333-444455556666";
pub(crate) const FAMILY: &str = "0a1b2c3d-5555-4222-8333-444455556666";

/// What becomes of what is asked.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Net {
    Good,
    Off,
    /// The server says to wait, to an item being saved.
    Busy,
    /// It does it, and its answer comes cut, or doesn't come.
    Cut,
    Lost,
    /// It does it, and from then on there is no network.
    Dies,
}

fn differ(was: Json, is: Json, at: &str, into: &mut Vec<String>) {
    let (both, count) = ([was, is].map(|one| one.entries().map(|(name, _)| name).collect::<Vec<_>>()), |one: Json| one.items().count());
    if !both[0].is_empty() && !both[1].is_empty() {
        let mut names = both.concat();
        names.sort();
        names.dedup();
        let null = Json::of("null").unwrap();
        names.iter().for_each(|name| differ(was.get(name).unwrap_or(null), is.get(name).unwrap_or(null), &format!("{at}{}{name}", if at.is_empty() { "" } else { "." }), into));
    } else if count(was) > 0 && count(was) == count(is) {
        was.items().zip(is.items()).enumerate().for_each(|(n, (was, is))| differ(was, is, &format!("{at}[{n}]"), into));
    } else if was.raw() != is.raw() {
        into.push(at.to_owned());
    }
}

impl Played {
    /// Open, with `many` items: a login and a card with a key of their own, an identity, a note, one that is an organisation's and can only be looked at, and plain logins.
    pub fn full(name: &str, many: usize) -> Played {
        let mut one = Try::new(name);
        one.server.set(|s| {
            let (user, own) = (s.account.key, some::<64>());
            let with = |key: &[u8; 64], text: &str| format!("\"{}\"", sealed(key, text.as_bytes()));
            let (o, u, wrapped) = (|text: &str| with(&own, text), |text: &str| with(&user, text), format!("\"{}\"", sealed(&user, &own)));
            let item = |id: &str, kind: u8, key: &str, name: String, rest: String| {
                parts(&format!(r#"{{"id":"{id}","type":{kind},"name":{name},"favorite":false,"reprompt":0,"key":{key},"folderId":"{FOLDER}","organizationId":null,"edit":true,"revisionDate":"2026-12-01T00:00:00.1234567Z","creationDate":"2026-01-01T00:00:00Z","deletedDate":null,"archivedDate":null,{rest}}}"#))
            };
            let login = format!(
                r#""notes":{},"login":{{"uris":[{{"uri":{},"match":1,"uriChecksum":null,"later":{{"x":1e2}}}},{{"uri":{},"match":null,"uriChecksum":null}}],"username":{},"password":{},"passwordRevisionDate":null,"totp":{},"laterStill":"\u0041","fido2Credentials":[{{"credentialId":{},"new" : 2}}]}},
                "fields":[{{"type":0,"name":{},"value":{},"linkedId":null}},{{"type":1,"name":{},"value":{},"linkedId":null,"more":0}},{{"type":2,"name":{},"value":{},"linkedId":null}},{{"type":3,"name":{},"value":null,"linkedId":100}}],
                "passwordHistory":[{{"password":{},"lastUsedDate":"2026-03-03T03:03:03Z"}}],"attachments":[{{"id":"abc","fileName":{},"key":{}}}]"#,
                o("a note\nof two lines"), o(SITE), o("https://two.example.com"), o("sam"), o(SECRET), o("GEZDGNBVGY3TQOJQ"), o("passkey"),
                o("Plan"), o("free"), o("PIN"), o("1234"), o("Paper"), o("false"), o("Linked"), o("the one before"), o("file.pdf"), o("its key")
            );
            let card = format!(r#""notes":null,"card":{{"cardholderName":{},"brand":{},"number":{},"expMonth":{},"expYear":{},"code":{},"later":3}},"fields":null,"passwordHistory":null"#, o("Sam Keeper"), o("Visa"), o("4111111111111111"), o("4"), o("2030"), o("321"));
            let person = format!(r#""notes":null,"identity":{{"title":{},"firstName":{},"lastName":{},"email":{},"city":{},"passportNumber":{},"later":3}},"fields":null,"passwordHistory":null"#, u("Mx"), u("Sam"), u("Keeper"), u("sam@example.com"), u("Port"), u("X1234"));
            let paper = format!(r#""notes":{},"secureNote":{{"type":0,"later":1}},"fields":null,"passwordHistory":null"#, u("what it says"));
            let mut items = vec![item(ONE, 1, &wrapped, o(NAME), login), item(CARD, 3, &wrapped, o("Travel card"), card), item(PERSON, 4, "null", u("Sam at home"), person), item(PAPER, 2, "null", u("Wi-fi of the port"), paper)];
            // (Lent without leave to change it.)
            let mut lent = item(FAMILY, 1, "null", u("Lent by nobody"), format!(r#""notes":null,"login":{{"uris":null,"username":{},"password":{},"totp":null}},"fields":null,"passwordHistory":null"#, u("all"), u("lent")));
            put(&mut lent, "edit", "false");
            items.push(lent);
            items.extend((items.len()..many).map(|n| item(&format!("0a1b2c3d-9999-4222-8333-{n:012}"), 1, "null", u(&format!("Filler {n}")), format!(r#""notes":null,"login":{{"uris":[{{"uri":{},"match":null}}],"username":{},"password":{},"totp":null}},"fields":null,"passwordHistory":null"#, u("https://filler.example.com"), u("sam"), u("filler")))));
            s.store = Some(Store { items, folders: vec![parts(&format!(r#"{{"id":"{FOLDER}","name":{}}}"#, u("Work")))], ..Store::default() });
        });
        assert!(is_open(&one.connect()));
        Played(one)
    }

    pub fn net(&self, is: Net) {
        self.0.store(|s| {
            s.answers = match is {
                Net::Cut => Some(|said| Ok((200, said[..said.len() / 2].to_owned()))),
                Net::Lost | Net::Dies => Some(|_| Err(Fail::Offline)),
                _ => None,
            }
        });
        let dead = AtomicBool::new(false);
        self.0.server.set(|s| {
            s.hook = Some(Box::new(move |_, url| match is {
                Net::Off => Some(Err(Fail::Offline)),
                Net::Busy if url.contains("/ciphers/") && !url.ends_with("/details") => Some(Ok((429, String::new()))),
                // (The first that writes goes; what comes after it doesn't.)
                Net::Dies => {
                    let writes = url.contains("//api.") && !url.ends_with("/details") && !url.contains("/sync") && !url.ends_with("/revision-date");
                    dead.swap(dead.load(SeqCst) || writes, SeqCst).then_some(Err(Fail::Offline))
                }
                _ => None,
            }));
        });
    }

    /// Of what the server has: what is written, and where, in all of it that isn't written as it was in `was`.
    pub fn differs(&self, was: &[String]) -> Vec<String> {
        let (mut all, is) = (Vec::new(), self.items());
        for (n, one) in is.iter().enumerate() {
            match was.get(n) {
                Some(was) => differ(Json::of(was).unwrap(), Json::of(one).unwrap(), &format!("{n}"), &mut all),
                None => all.push(format!("{n} is new")),
            }
        }
        all
    }

    pub fn items(&self) -> Vec<String> {
        held(&self.0.server.0).store.as_ref().unwrap().items.iter().map(object).collect()
    }

    /// The item as a PC that has just come opens it.
    pub fn there(&self, id: &str) -> Draft {
        let all = self.0.there();
        let at = all.entries().iter().position(|entry| entry.id.as_ref().is_some_and(|one| one.text() == id)).unwrap();
        all.draft(at).unwrap_or_else(|why| panic!("{why:?}"))
    }

    /// Somebody else writes that in its notes.
    pub fn elsewhere(&self, id: &str, text: &str) {
        self.0.server.set(|s| {
            s.revision += 1;
            let user = s.account.key;
            let store = s.store.as_mut().unwrap();
            let now = store.now();
            let item = store.item(id).unwrap();
            assert_eq!(part(item, "key"), "null", "it has a key of its own");
            put(item, "notes", &format!("\"{}\"", sealed(&user, text.as_bytes())));
            put(item, "revisionDate", &now);
        });
    }

    /// What was asked of the server to be changed since the last time.
    pub fn wrote(&self) -> Vec<String> {
        let mut all = Vec::new();
        self.0.store(|s| all = std::mem::take(&mut s.writes));
        all
    }

    pub fn agrees(&mut self) {
        self.0.agrees();
    }
}
