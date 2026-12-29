//! What an edit sends, looked at as the server would: what the user changed, sealed so that it opens, and all the rest as it came.
use super::made_up::{old, some};
use super::tests::{SHA1_KEY, hex};
use super::*;
use lumbak_core::json::Json;
use lumbak_core::vault::bitwarden::Key;
use lumbak_core::vault::door::Want;
use lumbak_core::vault::draft::{CODE, Draft, Match, NAME, NOTES, Own, PASSWORD, Site, Sort, USER};
use lumbak_core::vault::item::Opened;
use lumbak_core::vault::write::{Write, done};
use lumbak_core::vault::{Fail, Fixed, Held, Id, Kind, Secret, Server};
use std::time::Duration;

/// 2026-12-29T10:11:12.345Z.
const NOW: Duration = Duration::from_millis(1_798_539_072_345);
const ONE: &str = "0a1b2c3d-1111-4222-8333-444455556666";
const FOLDER: &str = "0a1b2c3d-aaaa-4222-8333-444455556666";
const NEW: &str = "99999999-1111-4222-8333-444455556666";

fn id(text: &str) -> Id {
    Id::of(text).unwrap()
}
fn secret(text: &str) -> Secret {
    Secret::new(text.into())
}

/// A vault with these items, its own key and what seals with it.
struct Vault {
    user: [u8; 64],
    sync: String,
}

impl Vault {
    fn new(items: impl FnOnce(&dyn Fn(&str) -> String) -> Vec<String>) -> Vault {
        let user = some::<64>();
        let seal = |text: &str| old(&user, text.as_bytes());
        let sync = format!(
            r#"{{"object":"sync","profile":{{"premium":true,"privateKey":"{}"}}, "folders" : [{{"id":"{FOLDER}","name":"{}"}}],"ciphers":[{}],"later":[1, 2]}}"#,
            old(&user, &hex(SHA1_KEY)), seal("Work"), items(&seal).join(" , ")
        );
        Vault { user, sync }
    }

    fn open(&self) -> Opened {
        Opened::new(&Cng, &self.sync, Key::back(&self.user).unwrap()).unwrap_or_else(|f| panic!("{f:?}"))
    }

    /// As the server gives it.
    fn item(&self, at: usize) -> &str {
        Json::of(&self.sync).unwrap().get("ciphers").unwrap().items().nth(at).unwrap().raw()
    }

    fn text(&self, sealed: Option<Json>) -> String {
        Key::back(&self.user).unwrap().text(&Cng, &sealed.unwrap().text().unwrap()).unwrap_or_else(|f| panic!("{f:?}")).text().to_owned()
    }

    /// The body that goes, if any does.
    fn sent(&self, write: &Write) -> Result<Option<String>, Fail> {
        self.sent_over(write, self.item(0))
    }

    fn sent_over(&self, write: &Write, fresh: &str) -> Result<Option<String>, Fail> {
        let Some(sent) = self.open().sent(write, fresh, NOW)? else { return Ok(None) };
        let request = Want::Write { access: &secret("t"), write, sent: &sent }.of(&Server::Com)?;
        Ok(request.body().map(str::to_owned))
    }

    fn draft(&self) -> Draft {
        self.open().draft(0).unwrap_or_else(|f| panic!("{f:?}"))
    }
}

/// A login with all there is and more than there is: things that nobody has heard of yet, at every depth, and odd ways of writing them.
fn full(seal: &dyn Fn(&str) -> String) -> String {
    let s = |text: &str| format!("\"{}\"", seal(text));
    format!(
        r#"{{"id":"{ONE}","object":"cipherDetails","organizationId":null,"folderId":"{FOLDER}","type":1,"name":{},"notes":{},"favorite":true,"reprompt":0,"key":null,"edit":true,"viewPassword":true,"permissions":{{"delete":true,"restore":true}},"collectionIds":[],
        "revisionDate":"2026-12-01T10:00:00.1234567Z","creationDate":"2026-01-01T00:00:00Z","deletedDate":null,"archivedDate":"2026-11-01T00:00:00Z","fromTheFuture":{{ "a" : [1.50, "\u00f1\/", null] }},
        "login":{{"uri":{},"uris":[{{"uri":{},"uriChecksum":{},"match":3,"later":{{"x":1e2}}}},{{"uri":{},"uriChecksum":null,"match":null}}],"username":{},"password":{},"passwordRevisionDate":null,"totp":{},"autofillOnPageLoad":true,"laterStill":"\u0041",
        "fido2Credentials":[{{"credentialId":{},"keyValue":{},"counter":{},"creationDate":"2026-02-02T02:02:02.2Z","new" : 7}}]}},
        "card":null,"identity":null,"secureNote":null,"sshKey":null,
        "fields":[{{"type":1,"name":{},"value":{},"linkedId":null,"more":0}},{{"type":3,"name":{},"value":null,"linkedId":100}},{{"type":0,"name":{},"value":{},"linkedId":null}},{{"type":77,"name":{},"value":{}}}],
        "passwordHistory":[{{"password":{},"lastUsedDate":"2026-03-03T03:03:03Z"}}],
        "attachments":[{{"id":"abc","url":"https://files.example.com/abc","fileName":{},"key":{},"size":"1024"}}]}}"#,
        s("Example"), s("some notes"), s("https://example.com"), s("https://example.com"), s("sum"), s("https://two.example.com"), s("sam"), s("the first password"), s("GEZDGNBVGY3TQOJQ"),
        s("cred"), s("passkey"), s("0"), s("PIN"), s("1234"), s("Linked"), s("Plan"), s("free"), s("Of another sort"), s("what"), s("the one before"), s("file.pdf"), s("file key"),
    )
}

fn one() -> Vault {
    Vault::new(|seal| vec![full(seal)])
}

fn names(json: Json) -> Vec<String> {
    json.entries().map(|(name, _)| name).collect()
}

/// Of the two, what isn't written the same. (What only one of them has, too.)
fn differ(was: Json, is: Json) -> Vec<String> {
    let mut all = names(was);
    all.extend(names(is));
    all.sort();
    all.dedup();
    all.retain(|name| was.get(name).map(Json::raw) != is.get(name).map(Json::raw));
    all
}

/// (The key, the IV and the string that [Rubywarden's description](https://github.com/jcs/rubywarden/blob/master/API.md) has.)
#[test]
fn it_seals_just_as_others_wrote_down() {
    struct Told;
    impl Ciphers for Told {
        fn random(&self, out: &mut [u8]) -> bool {
            // "6DmdNKlm3a+9k/5DFg+pTg==", its 16 bytes.
            out.copy_from_slice(&hex("e8399d34a966ddafbd93fe43160fa94e"));
            true
        }
        fn cbc_seals(&self, key: &[u8], iv: &[u8], plain: &[u8]) -> Option<Vec<u8>> { Cng.cbc_seals(key, iv, plain) }
        fn cbc(&self, key: &[u8], iv: &[u8], sealed: &[u8]) -> Option<Raw> { Cng.cbc(key, iv, sealed) }
        fn hmac(&self, hash: Hash, key: &[u8], of: &[u8]) -> Option<Raw> { Cng.hmac(hash, key, of) }
        fn sha256(&self, _: &[u8]) -> Option<[u8; 32]> { None }
        fn pbkdf2(&self, _: &[u8], _: &[u8], _: u32) -> Option<Raw> { None }
        fn expand(&self, _: &[u8], _: &[u8]) -> Option<Raw> { None }
        fn gcm(&self, _: &[u8], _: &[u8], _: &[u8], _: &[u8]) -> Option<Raw> { None }
        fn xaes(&self, _: &[u8], _: &[u8], _: &[u8], _: &[u8]) -> Option<Raw> { None }
        fn oaep(&self, _: Hash, _: &[u8], _: &[u8]) -> Option<Raw> { None }
    }
    let key = Key::back(&hex("bacd13652afe9a53bf25b5456e3bdb5dab448c7143d505316a86294cb3575ea8621ed9bf44cb90f5b344d4177a1e7c258e2043bb98cf44ef1182fd7df7cc5e35")).unwrap();
    let is = "2.6DmdNKlm3a+9k/5DFg+pTg==|7q1Arwz/ZfKEx+fksV3yo0HMQdypHJvyiix6hzgF3gY=|7lSXqjfq5rD3/3ofNZVpgv1ags696B2XXJryiGjDZvk=";
    assert_eq!(key.seal(&Told, "https://example.com/login").as_deref(), Ok(is));
    // With Windows' own it is another each time, whatever its length; and with none, nothing is sealed.
    for text in ["", "a", "fifteen letters", "sixteen letters!", "ñ, and a good deal more than one block of them"] {
        let (one, two) = (key.seal(&Cng, text).unwrap(), key.seal(&Cng, text).unwrap());
        assert!(one != two && [one, two].iter().all(|sealed| key.text(&Cng, sealed).is_ok_and(|back| back.text() == text)));
    }
    struct Without;
    impl Ciphers for Without {
        fn random(&self, _: &mut [u8]) -> bool { false }
        fn cbc_seals(&self, key: &[u8], iv: &[u8], plain: &[u8]) -> Option<Vec<u8>> { Cng.cbc_seals(key, iv, plain) }
        fn cbc(&self, key: &[u8], iv: &[u8], sealed: &[u8]) -> Option<Raw> { Cng.cbc(key, iv, sealed) }
        fn hmac(&self, hash: Hash, key: &[u8], of: &[u8]) -> Option<Raw> { Cng.hmac(hash, key, of) }
        fn sha256(&self, _: &[u8]) -> Option<[u8; 32]> { None }
        fn pbkdf2(&self, _: &[u8], _: &[u8], _: u32) -> Option<Raw> { None }
        fn expand(&self, _: &[u8], _: &[u8]) -> Option<Raw> { None }
        fn gcm(&self, _: &[u8], _: &[u8], _: &[u8], _: &[u8]) -> Option<Raw> { None }
        fn xaes(&self, _: &[u8], _: &[u8], _: &[u8], _: &[u8]) -> Option<Raw> { None }
        fn oaep(&self, _: Hash, _: &[u8], _: &[u8]) -> Option<Raw> { None }
    }
    assert_eq!(key.seal(&Without, "a").err(), Some(Fail::Broken));
}

/// The great danger. What the user didn't touch goes back letter by letter: the passkey, the linked field, and what nobody has heard of.
#[test]
fn an_edit_changes_what_was_changed_and_nothing_else() {
    let vault = one();
    let mut draft = vault.draft();
    draft.set(USER, secret("samantha"));
    let body = vault.sent(&Write::Save(draft)).unwrap().unwrap();
    let (was, is) = (Json::of(vault.item(0)).unwrap(), Json::of(&body).unwrap());
    // What is only the server's to say isn't sent. (And without the files it leaves them as they are.)
    let kept = ["attachments", "collectionIds", "creationDate", "deletedDate", "edit", "id", "lastKnownRevisionDate", "login", "object", "permissions", "revisionDate", "viewPassword"];
    assert_eq!(differ(was, is), kept);
    assert_eq!(is.get("lastKnownRevisionDate").unwrap().raw(), was.get("revisionDate").unwrap().raw());
    assert_eq!(names(is).iter().filter(|name| kept.contains(&&name[..])).collect::<Vec<_>>(), ["login", "lastKnownRevisionDate"]);
    let (was, is) = (was.get("login").unwrap(), is.get("login").unwrap());
    assert_eq!(differ(was, is), ["uri", "username"]);
    assert!(is.get("uri").is_none() && vault.text(is.get("username")) == "samantha");
}

#[test]
fn an_address_and_a_field_keep_what_is_not_shown_of_them() {
    let vault = one();
    let mut draft = vault.draft();
    draft.sites[0].address = secret("https://new.example.com");
    draft.sites[1].how = Match::Never;
    draft.sites.push(Site::new(secret("https://three.example.com")));
    draft.sites.push(Site::new(secret("")));
    draft.fields[2].value = secret("paid");
    let mut flag = Own::new(Sort::Flag);
    (flag.name, flag.value) = (secret("Old"), secret("true"));
    draft.fields.insert(0, flag);
    // (One that isn't edited here isn't lost by taking it off the list.)
    draft.fields.retain(|field| field.name.text() != "Linked");
    let body = vault.sent(&Write::Save(draft)).unwrap().unwrap();
    let (was, is) = (Json::of(vault.item(0)).unwrap(), Json::of(&body).unwrap());
    let all = |json: Json<'_>, path: &[&str]| -> Vec<String> { json.at(path).unwrap().items().map(|one| one.raw().to_owned()).collect() };
    let (old, new) = (all(was, &["login", "uris"]), all(is, &["login", "uris"]));
    let json = |text: &str, name: &str| Json::of(text).unwrap().get(name).map(|v| v.raw().to_owned());
    assert_eq!((new.len(), json(&new[0], "later").as_deref(), json(&new[0], "match").as_deref(), json(&new[1], "match").as_deref()), (3, Some("{\"x\":1e2}"), Some("3"), Some("5")));
    assert_eq!((json(&new[1], "uri"), json(&new[2], "match").as_deref()), (json(&old[1], "uri"), Some("null")));
    // (What the clients look at an address by: its SHA-256, sealed as a text.)
    for (one, address) in [(&new[0], "https://new.example.com"), (&new[2], "https://three.example.com")] {
        let one = Json::of(one).unwrap();
        assert!(vault.text(one.get("uri")) == address && vault.text(one.get("uriChecksum")) == lumbak_core::lumbi::wire::base64(&sha256(address.as_bytes()).unwrap()));
    }
    let (old, new) = (all(was, &["fields"]), all(is, &["fields"]));
    assert_eq!((&new[1], &new[3], &new[4], new.len()), (&old[0], &old[3], &old[1], 5));
    assert!(json(&new[0], "type").as_deref() == Some("2") && vault.text(Json::of(&new[0]).unwrap().get("value")) == "true" && json(&new[2], "name") == json(&old[2], "name") && json(&new[2], "value") != json(&old[2], "value"));
}

#[test]
fn what_a_password_was_is_remembered_and_only_five_of_them() {
    let vault = one();
    let history = |vault: &Vault, change: &dyn Fn(&mut Draft)| {
        let mut draft = vault.draft();
        change(&mut draft);
        let body = vault.sent(&Write::Save(draft)).unwrap().unwrap();
        let body = Json::of(&body).unwrap();
        let old: Vec<String> = body.get("passwordHistory").unwrap().items().map(|one| format!("{} {}", vault.text(one.get("password")), one.get("lastUsedDate").unwrap().raw())).collect();
        (old, body.at(&["login", "passwordRevisionDate"]).unwrap().raw().to_owned())
    };
    let now = "\"2026-12-29T10:11:12.345Z\"";
    assert_eq!(history(&vault, &|draft| _ = draft.set(PASSWORD, secret("the second"))), (vec![format!("the first password {now}"), "the one before \"2026-03-03T03:03:03Z\"".into()], now.into()));
    // A hidden field too, by its name; changed or gone.
    for gone in [false, true] {
        let with = history(&vault, &|draft| if gone { _ = draft.fields.remove(0) } else { draft.fields[0].value = secret("0000") });
        assert_eq!(with, (vec![format!("PIN: 1234 {now}"), "the one before \"2026-03-03T03:03:03Z\"".into()], "null".into()));
    }
    let many = Vault::new(|seal| {
        let old: Vec<String> = (0..5).map(|n| format!(r#"{{"password":"{}","lastUsedDate":"{n}"}}"#, seal(&n.to_string()))).collect();
        vec![format!(r#"{{"id":"{ONE}","type":1,"name":"{}","revisionDate":"2026-12-01T00:00:00Z","passwordHistory":[{}],"login":{{"password":"{}"}}}}"#, seal("a"), old.join(","), seal("5"))]
    });
    let (old, _) = history(&many, &|draft| _ = draft.set(PASSWORD, secret("")));
    assert!(old.len() == 5 && old[0].starts_with("5 ") && old[1..].iter().enumerate().all(|(n, one)| *one == format!("{n} \"{n}\"")));
}

#[test]
fn nothing_is_written_over_what_was_changed_elsewhere() {
    let vault = one();
    let mut draft = vault.draft();
    draft.set(USER, secret("samantha"));
    let mine = Write::Save(draft.copy());
    let fresh = |from: &str, to: &str| vault.item(0).replacen(from, to, 1);
    let sealed = |text: &str| old(&vault.user, text.as_bytes());
    let had = |name: &str| Json::of(vault.item(0)).unwrap().at(&["login", name]).unwrap().text().unwrap();
    // Whatever it was, known here or not; and the trash.
    for changed in [fresh(&had("password"), &sealed("theirs")), fresh("\"later\":{\"x\":1e2}", "\"later\":{\"x\":2}"), fresh("\"archivedDate\":\"2026-11-01T00:00:00Z\"", "\"archivedDate\":null"), fresh("\"deletedDate\":null", "\"deletedDate\":\"2026-12-02T00:00:00Z\""), fresh("\"counter\"", "\"counted\"")] {
        assert_eq!(vault.sent_over(&mine, &changed), Err(Fail::Conflict));
    }
    // Only another date is no change; and one that says the same as this is this, already there.
    let Ok(Some(body)) = vault.sent_over(&mine, &fresh("2026-12-01T10:00:00.1234567Z", "2026-12-02T10:00:00Z")) else { panic!() };
    assert_eq!(Json::of(&body).unwrap().get("lastKnownRevisionDate").unwrap().text().unwrap(), "2026-12-02T10:00:00Z");
    assert_eq!(vault.sent_over(&mine, &fresh(&had("username"), &sealed("samantha"))), Ok(None));
    // With nothing changed there is nothing to send.
    assert_eq!(vault.sent(&Write::Save(vault.draft())), Ok(None));
    // With nothing to know by which one it is from, it isn't written over.
    assert_eq!(vault.sent_over(&mine, &fresh("\"revisionDate\":\"2026-12-01T10:00:00.1234567Z\",", "")), Err(Fail::Fixed));
}

#[test]
fn what_would_not_go_back_as_it_came_is_not_edited() {
    fn why(more: impl FnOnce(&dyn Fn(&str) -> String) -> String) -> Option<Fixed> {
        let vault = Vault::new(|seal| vec![more(seal)]);
        let opened = vault.open();
        assert_eq!(opened.entries()[0].fixed, opened.draft(0).err());
        opened.entries()[0].fixed
    }
    let login = |more: &str, inner: &str| {
        why(|seal| format!(r#"{{"id":"{ONE}","type":1,"name":"{}",{more}"login":{{{inner}}}}}"#, seal("a")))
    };
    assert_eq!(login("", ""), None);
    for (more, inner) in [
        // The server says that there is more of it, or that this is only a part.
        ("\"partialData\":{},", ""), (r#""data":"{\"Name\":\"x\",\"Secret\":\"y\"}","#, ""), (r#""data":"{\"Uris\":[{\"Uri\":\"a\",\"Hint\":1}]}","#, r#""uris":[{"uri":null}]"#), (r#""data":{"later":1},"#, ""), (r#""data":"what","#, ""),
        // Not as the description says.
        ("\"fields\":{},", ""), ("\"fields\":[7],", ""), ("\"passwordHistory\":\"x\",", ""), ("", "\"uris\":{}"), ("", "\"uri\":\"2.\""), ("\"fields\":[{\"type\":0,\"type\":1}],", ""), ("\"Name\":1,", ""), ("", "\"totp\":null,\"totp\":null"),
    ] {
        assert_eq!(login(more, inner), Some(Fixed::Odd), "{more} {inner}");
    }
    // (An empty text is as none.)
    assert_eq!(login(r#""notes":null,"data":"{\"Notes\":\"\"}","#, ""), None);
    // What is told twice is no reason, if it is all there: that is how the servers give it.
    assert_eq!(login(r#""notes":null,"fields":[],"data":"{\"Name\":\"x\",\"Notes\":null,\"Username\":\"u\",\"Uri\":\"a\",\"Uris\":[{\"Uri\":\"a\",\"Match\":null}],\"Fields\":[]}","#, r#""uri":null,"uris":[{"uri":null,"match":null}],"username":null"#), Some(Fixed::Odd));
    assert_eq!(why(|seal| {
        let (name, site) = (seal("x"), seal("a"));
        format!(r#"{{"id":"{ONE}","type":1,"name":"{name}","data":"{{\"Name\":\"{name}\",\"Notes\":null,\"Uri\":\"{site}\",\"Uris\":[{{\"Uri\":\"{site}\",\"Match\":null}}],\"Fields\":[]}}","login":{{"uri":"{site}","uris":[{{"uri":"{site}","match":null}}]}}}}"#)
    }), None);
    assert_eq!([login("\"edit\":false,", ""), login("\"viewPassword\":false,", ""), login("\"deletedDate\":\"2026-01-01T00:00:00Z\",", "")], [Some(Fixed::Lent), Some(Fixed::Lent), Some(Fixed::Trashed)]);
    assert_eq!(why(|seal| format!(r#"{{"id":"{ONE}","type":5,"name":"{}","sshKey":{{"privateKey":"{}"}}}}"#, seal("a"), seal("k"))), Some(Fixed::Kind));
    assert_eq!(why(|seal| format!(r#"{{"id":"all","type":2,"name":"{}","secureNote":{{"type":0}}}}"#, seal("a"))), Some(Fixed::Odd));
    // Neither is it if it is so by the time it is saved.
    let vault = one();
    let mut draft = vault.draft();
    draft.set(NAME, secret("x"));
    assert_eq!(vault.sent_over(&Write::Save(draft), &vault.item(0).replacen("\"edit\":true", "\"edit\":false", 1)), Err(Fail::Fixed));
}

/// Of an organisation's it has to be said that it can be edited; it is sealed with that one's key, or with the item's own.
#[test]
fn an_item_goes_on_with_the_key_it_had() {
    let own = some::<64>();
    let vault = Vault::new(|_| vec![]);
    let key = old(&vault.user, &own);
    let item = format!(r#"{{"id":"{ONE}","type":2,"key":"{key}","revisionDate":"2026-12-01T00:00:00Z","name":"{}","notes":null,"secureNote":{{"type":0}}}}"#, old(&own, b"a"));
    let vault = Vault { sync: vault.sync.replacen("\"ciphers\":[]", &format!("\"ciphers\":[{item}]"), 1), ..vault };
    let mut draft = vault.draft();
    draft.set(NOTES, secret("what it says"));
    let body = vault.sent(&Write::Save(draft)).unwrap().unwrap();
    let body = Json::of(&body).unwrap();
    assert_eq!(body.get("key").unwrap().text().unwrap(), key);
    let notes = body.get("notes").unwrap().text().unwrap();
    assert!(Key::back(&own).unwrap().text(&Cng, &notes).is_ok_and(|text| text.text() == "what it says") && Key::back(&vault.user).unwrap().text(&Cng, &notes).is_err());
}

/// Filled with one of each thing, sent, answered by the server with a number and read again.
#[test]
fn one_of_each_kind_is_made_and_read_back() {
    for kind in [Kind::Login, Kind::Note, Kind::Card, Kind::Identity] {
        let mut vault = one();
        let mut draft = vault.open().blank(kind).unwrap();
        for (n, part) in draft.lines().iter().map(|line| line.part).collect::<Vec<_>>().into_iter().enumerate() {
            draft.set(part, secret(&format!("ñ {n}, \"made\" up\n")));
        }
        for sort in [Sort::Text, Sort::Hidden, Sort::Flag] {
            let mut own = Own::new(sort);
            own.name = secret("one");
            draft.fields.push(own);
        }
        if kind == Kind::Login {
            draft.sites = Match::ALL.iter().map(|_| Site::new(secret("https://example.com/a?b=\"c\""))).collect();
            draft.sites.iter_mut().zip(Match::ALL).for_each(|(site, how)| site.how = how);
        }
        (draft.favourite, draft.again, draft.folder) = (true, true, Some(id(FOLDER)));
        let write = Write::Save(draft.copy());
        let body = vault.sent(&write).unwrap().unwrap();
        // (Nothing of what was typed can be read in it.)
        assert!(!body.contains('ñ') && !body.contains("made\\") && !body.contains("example.com"));
        let known = vault.open().ids();
        let answer = body.replacen('{', &format!(r#"{{"id":"{NEW}","revisionDate":"2026-12-29T10:11:13Z","edit":true,"#), 1);
        let (sync, made) = done(&vault.sync, &write, &answer, NOW).unwrap();
        assert!(made == id(NEW) && sync.ends_with("\"later\":[1, 2]}") && sync.contains(vault.item(0)));
        vault.sync = sync;
        let opened = vault.open();
        let at = opened.entries().iter().position(|entry| entry.id.as_ref() == Some(&made)).unwrap();
        let back = opened.draft(at).unwrap_or_else(|why| panic!("{why:?}"));
        assert!(back.same(&draft) && back.kind() == kind && opened.entries()[at].favourite && opened.entries()[at].again && opened.entries()[at].places == [0]);
        assert!(opened.there(&write, &known) == Some(made.clone()) && opened.there(&write, &opened.ids()).is_none());
    }
    // (There is no line for its codes in an account that has none, and none is made of the kinds that aren't edited.)
    let mut poor = one();
    poor.sync = poor.sync.replacen("\"premium\":true", "\"premium\":false", 1);
    assert!(poor.open().blank(Kind::Login).unwrap().lines().iter().all(|line| line.part != CODE) && poor.open().blank(Kind::Key).is_none());
    // And what isn't shown stays.
    let mut draft = poor.draft();
    draft.set(NAME, secret("b"));
    let body = poor.sent(&Write::Save(draft)).unwrap().unwrap();
    assert_eq!(Json::of(&body).unwrap().at(&["login", "totp"]).unwrap().raw(), Json::of(poor.item(0)).unwrap().at(&["login", "totp"]).unwrap().raw());
}

#[test]
fn what_is_missing_or_too_long_is_not_sent() {
    let vault = one();
    for (part, text) in [(NAME, " ".to_owned()), (NAME, "a".repeat(700)), (NOTES, "a".repeat(8_000)), (PASSWORD, "a".repeat(4_000))] {
        let mut draft = vault.draft();
        draft.set(part, secret(&text));
        assert_eq!(vault.sent(&Write::Save(draft)), Err(Fail::Refused));
    }
    for name in [" ".to_owned(), "a".repeat(700)] {
        assert_eq!(vault.sent(&Write::NewFolder(secret(&name))), Err(Fail::Refused));
    }
}

/// A favourite and its folder go in one request, so each goes with the other as the item has it by then.
#[test]
fn a_favourite_does_not_move_it_nor_the_other_way_round() {
    let vault = one();
    let sent = |write: Write, fresh: &str| vault.sent_over(&write, fresh).unwrap().unwrap();
    let elsewhere = vault.item(0).replacen(FOLDER, NEW, 1);
    assert_eq!(sent(Write::Favourite { id: id(ONE), yes: false }, &elsewhere), format!(r#"{{"folderId":"{NEW}","favorite":false}}"#));
    assert_eq!(sent(Write::Move { id: id(ONE), to: None }, &elsewhere), r#"{"folderId":null,"favorite":true}"#);
}

/// The copy after each of them: the answer is what counts, and nothing else of it moves.
#[test]
fn the_copy_has_what_the_server_said_and_the_rest_as_it_was() {
    let mut vault = one();
    let item = vault.item(0).to_owned();
    let mut does = |write: Write, answer: &str| {
        let known = vault.open().ids();
        assert!(vault.open().there(&write, &known).is_none());
        let (sync, of) = done(&vault.sync, &write, answer, NOW).unwrap();
        vault.sync = sync;
        let opened = vault.open();
        assert!(opened.there(&write, &known) == Some(of.clone()));
        (opened, of)
    };
    does(Write::Trash(id(ONE)), "");
    // (An answer that doesn't say all of it leaves the rest.)
    let (opened, _) = does(Write::Restore(id(ONE)), &format!(r#"{{"id":"{}","revisionDate":"2026-12-29T00:00:00Z"}}"#, ONE.to_uppercase()));
    assert!(opened.entries()[0].passkey && opened.entries()[0].fixed.is_none());
    does(Write::Favourite { id: id(ONE), yes: false }, &item.replacen("\"favorite\":true", "\"favorite\":false", 1));
    does(Write::Move { id: id(ONE), to: None }, &item.replacen(&format!("\"{FOLDER}\""), "null", 1));
    does(Write::Move { id: id(ONE), to: Some(id(FOLDER)) }, &item);
    let name = old(&vault_user(&opened), b"Home");
    let folder = format!(r#"{{"id":"{NEW}","name":"{name}","object":"folder"}}"#);
    let (opened, made) = does(Write::NewFolder(secret("Home")), &folder);
    assert!(made == id(NEW) && opened.places().len() == 2);
    does(Write::NameFolder(id(FOLDER), secret("Home")), &folder.replace(NEW, FOLDER));
    // The folder goes; what was in it doesn't.
    let (opened, _) = does(Write::DropFolder(id(FOLDER)), "");
    assert!(opened.places().len() == 1 && opened.entries().len() == 1 && opened.entries()[0].places.is_empty() && opened.entries()[0].passkey);
    // An answer that is of something else, or that is none, isn't written down.
    let write = Write::Favourite { id: id(ONE), yes: true };
    for bad in ["", "{}", "[]", r#"{"id":"all"}"#, &item.replacen(ONE, NEW, 1)] {
        assert!(done(&one().sync, &write, bad, NOW).is_none(), "{bad}");
    }
}

fn vault_user(opened: &Opened) -> Vec<u8> {
    opened.key().unwrap().to_vec()
}

/// (Shut: neither a draft nor anything to send comes out of it.)
#[test]
fn nothing_is_made_of_a_vault_that_is_shut() {
    let vault = one();
    let (opened, draft) = (vault.open(), vault.draft());
    opened.shut();
    assert!(opened.draft(0).is_err() && opened.blank(Kind::Login).is_none());
    for write in [Write::Save(draft), Write::NewFolder(secret("a")), Write::Trash(id(ONE)), Write::Favourite { id: id(ONE), yes: true }] {
        assert!(opened.sent(&write, vault.item(0), NOW).is_err());
    }
}
