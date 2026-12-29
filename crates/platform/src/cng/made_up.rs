//! Vaults that nobody has, sealed by a small writer that is only here, and opened as a real one would be. **It is written by who
//! wrote the reader**: that both agree says that nothing is lost between them, not that Bitwarden writes the same.
use super::tests::{SHA1_KEY, hex};
use super::*;
use lumbak_core::json::Json;
use lumbak_core::lumbi::wire::base64;
use lumbak_core::vault::bitwarden::{Kdf, Key, Lock, Master};
use lumbak_core::vault::item::Opened;
use lumbak_core::vault::{Fail, Field, Held, Kind, Secret};
use std::sync::{Arc, LazyLock};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

// ---- The writer

pub(super) fn some<const N: usize>() -> [u8; N] {
    let mut out = [0; N];
    assert!(random(&mut out));
    out
}

fn run(key: &Owned<BCRYPT_KEY_HANDLE>, plain: &[u8], with: Option<*const c_void>, iv: Option<&mut [u8]>, room: usize, how: BCRYPT_FLAGS) -> Vec<u8> {
    let (mut out, mut wrote) = (vec![0; plain.len() + room], 0);
    unsafe { BCryptEncrypt(**key, Some(plain), with, iv, Some(&mut out), &mut wrote, how) }.ok().unwrap();
    out.truncate(wrote as usize);
    out
}

/// `2.`: the cipher's half of the key and the MAC's.
pub(super) fn old(key: &[u8], plain: &[u8]) -> String {
    let iv = some::<16>();
    let sealed = run(&aes(BCRYPT_AES_CBC_ALG_HANDLE, &key[..32]).unwrap(), plain, None, Some(&mut iv.clone()), 16, BCRYPT_BLOCK_PADDING);
    let mac = Cng.hmac(Hash::Sha256, &key[32..], &[&iv[..], &sealed].concat()).unwrap();
    format!("2.{}|{}|{}", base64(&iv), base64(&sealed), base64(&mac))
}

fn head(major: u8, n: u64) -> Vec<u8> {
    let major = major << 5;
    match n {
        0..=23 => vec![major | n as u8],
        24..=0xff => vec![major | 24, n as u8],
        0x100..=0xffff => [&[major | 25][..], &(n as u16).to_be_bytes()].concat(),
        _ => [&[major | 26][..], &(n as u32).to_be_bytes()].concat(),
    }
}
fn int(n: i64) -> Vec<u8> {
    if n < 0 { head(1, (-1 - n) as u64) } else { head(0, n as u64) }
}
fn bytes(b: &[u8]) -> Vec<u8> {
    [head(2, b.len() as u64), b.to_vec()].concat()
}
fn text(t: &str) -> Vec<u8> {
    [head(3, t.len() as u64), t.as_bytes().to_vec()].concat()
}
fn list(all: &[Vec<u8>]) -> Vec<u8> {
    [head(4, all.len() as u64), all.concat()].concat()
}
fn map(all: &[(Vec<u8>, Vec<u8>)]) -> Vec<u8> {
    [head(5, all.len() as u64), all.iter().flat_map(|(n, v)| [n.clone(), v.clone()]).flatten().collect()].concat()
}
fn named(all: &[(&str, Vec<u8>)]) -> Vec<u8> {
    map(&all.iter().map(|(n, v)| (text(n), v.clone())).collect::<Vec<_>>())
}

const GCM: i64 = 3;
const XAES: i64 = -70010;

struct New {
    id: [u8; 16],
    raw: [u8; 32],
    how: i64,
}

impl New {
    fn of(how: i64) -> New {
        New { id: some(), raw: some(), how }
    }

    /// Itself, as COSE writes a key.
    fn cose(&self) -> Vec<u8> {
        map(&[(int(1), int(4)), (int(2), bytes(&self.id)), (int(3), int(self.how)), (int(4), list(&[int(3), int(4), int(5), int(6)])), (int(-1), bytes(&self.raw))])
    }

    fn seal(&self, content: Vec<u8>, more: &[(i64, i64)], plain: &[u8]) -> Vec<u8> {
        let mut said = vec![(int(1), int(self.how)), (int(3), content), (int(4), bytes(&self.id))];
        said.extend(more.iter().map(|(n, v)| (int(*n), int(*v))));
        let said = map(&said);
        let aad = list(&[text("Encrypt0"), bytes(&said), bytes(b"")]);
        let nonce = some::<24>();
        let (nonce, key, last) = if self.how == XAES { (&nonce[..], extended(&self.raw, &nonce).unwrap(), &nonce[12..]) } else { (&nonce[..12], Raw::new(self.raw.to_vec()), &nonce[..12]) };
        let mut tag = [0; TAG];
        let with = sealed_with(last, &aad, tag.as_mut_ptr());
        let sealed = run(&aes(BCRYPT_AES_GCM_ALG_HANDLE, &key).unwrap(), plain, Some((&raw const with).cast()), None, 0, BCRYPT_FLAGS(0));
        [vec![0xd0], list(&[bytes(&said), map(&[(int(5), bytes(nonce))]), bytes(&[sealed, tag.to_vec()].concat())])].concat()
    }

    fn text(&self, plain: &str) -> String {
        format!("7.{}", base64(&self.seal(text("application/x.bitwarden.utf8-padded"), &[], &filled_up(plain.as_bytes(), 32))))
    }

    fn key(&self, key: &New) -> String {
        format!("7.{}", base64(&self.seal(int(101), &[], &key.cose())))
    }
}

/// Up to a whole number of blocks, with as many as each of them says; at least one.
fn filled_up(of: &[u8], block: usize) -> Vec<u8> {
    let more = block - of.len() % block;
    [of, &vec![more as u8; more]].concat()
}

/// For the key of [`SHA1_KEY`], whose public half is in it.
fn shared(plain: &[u8]) -> String {
    let outer = decoded(PKCS_PRIVATE_KEY_INFO, &hex(SHA1_KEY)).unwrap();
    let info = unsafe { outer.as_ptr().cast::<CRYPT_PRIVATE_KEY_INFO>().read_unaligned() };
    let inner = decoded(CNG_RSA_PRIVATE_KEY_BLOB, unsafe { std::slice::from_raw_parts(info.PrivateKey.pbData, info.PrivateKey.cbData as usize) }).unwrap();
    let mut key = BCRYPT_KEY_HANDLE::default();
    unsafe { BCryptImportKeyPair(BCRYPT_RSA_ALG_HANDLE, None, BCRYPT_RSAPRIVATE_BLOB, &mut key, &inner, 0) }.ok().unwrap();
    let with = BCRYPT_OAEP_PADDING_INFO { pszAlgId: BCRYPT_SHA1_ALGORITHM, ..Default::default() };
    format!("4.{}", base64(&run(&unsafe { Owned::new(key) }, plain, Some((&raw const with).cast()), None, 256, BCRYPT_PAD_OAEP)))
}

// ---- The vaults

const PASSWORD: &str = "a made up password, ñ";

struct Made {
    sync: String,
    /// Of the user, and as the server has it.
    key: Vec<u8>,
    wrapped: String,
}

fn stretched(kdf: Kdf, salt: &str) -> Vec<u8> {
    // (`Master` gives nothing out: it is made here again.)
    let master = if kdf == Kdf::new(0, 5_000, 0, 0).unwrap() {
        Cng.pbkdf2(PASSWORD.as_bytes(), salt.as_bytes(), 5_000).unwrap()
    } else {
        let mut out = vec![0; 32];
        let cost = lumbak_core::vault::argon::Cost { memory: 16 * 1024, rounds: 2, lanes: 1 };
        assert!(lumbak_core::vault::argon::argon2id(&mut out, PASSWORD.as_bytes(), &sha256(salt.as_bytes()).unwrap(), cost));
        Raw::new(out)
    };
    [&expand(&master, b"enc", 32).unwrap()[..], &expand(&master, b"mac", 32).unwrap()[..]].concat()
}

fn sync(kdf: &str, wrapped: &str, private: &str, premium: bool, orgs: &str, items: &[String]) -> String {
    format!(
        r#"{{"object":"sync","profile":{{"email":"Sam@Example.com","premium":{premium},"key":"{wrapped}","accountKeys":{{"publicKeyEncryptionKeyPair":{{"wrappedPrivateKey":"{private}"}}}},"organizations":[{orgs}]}},
        "ciphers":[{}],"userDecryption":{{"masterPasswordUnlock":{{"kdf":{kdf},"masterKeyEncryptedUserKey":"{wrapped}","salt":"sam@example.com"}}}}}}"#,
        items.join(",")
    )
}

const LOGIN: &str = "GitHub, made up";
const CODE: &str = "otpauth://totp/x?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";

/// A login with all that one can have, each thing sealed by `seal`; `more` is written in it too.
fn login(seal: &dyn Fn(&str) -> String, more: &str) -> String {
    format!(
        r#"{{"type":1,"name":"{}","notes":"{}","favorite":true,"reprompt":1,{more}"login":{{"username":"{}","password":"{}","totp":"{}","uris":[{{"uri":"{}","match":null}},{{"uri":"{}"}}],"fido2Credentials":[{{"credentialId":"{}"}}]}},
        "fields":[{{"type":0,"name":"{}","value":"{}"}},{{"type":3,"name":"{}","value":null,"linkedId":100}},{{"type":1,"name":"{}","value":"{}"}},{{"type":2,"name":"{}","value":"{}"}}]}}"#,
        seal(LOGIN), seal("some notes"), seal("octo@example.com"), seal("hunter2, made up"), seal(CODE), seal("https://github.com/login"), seal("https://example.com"), seal("x"),
        seal("Plan"), seal("free"), seal("Linked"), seal("PIN"), seal("0000"), seal("Paid"), seal("false"),
    )
}

/// The first format. In an organisation with codes and in one without, one that can't be seen, one deleted, one of a kind that
/// doesn't exist yet, and one that somebody changed.
static FIRST: LazyLock<Made> = LazyLock::new(|| {
    let (user, own, org, poor) = (some::<64>(), some::<64>(), some::<64>(), some::<64>());
    let kdf = Kdf::new(0, 5_000, 0, 0).unwrap();
    let wrapped = old(&stretched(kdf, "sam@example.com"), &user);
    let by = |key: [u8; 64]| move |plain: &str| old(&key, plain.as_bytes());
    let mine = by(user);
    let card = format!(
        r#"{{"type":3,"name":"{}","notes":null,"card":{{"cardholderName":"{}","number":"{}","expMonth":"{}","expYear":"{}","code":"{}","brand":null}}}}"#,
        mine("A card"), mine("Sam Made Up"), mine("4111111111111111"), mine("4"), mine("2031"), mine("123")
    );
    let changed = {
        let mut name = mine("Changed");
        let at = name.len() - 5;
        name.replace_range(at..=at, if name.as_bytes()[at] == b'A' { "B" } else { "A" });
        format!(r#"{{"type":1,"name":"{name}","login":{{}}}}"#)
    };
    let items = [
        login(&mine, r#""viewPassword":true,"deletedDate":null,"folderId":"work","organizationId":null,"collectionIds":[],"#),
        login(&by(own), &format!(r#""key":"{}","#, old(&user, &own))),
        login(&by(org), r#""organizationId":"rich","folderId":"changed","collectionIds":["printers","theirs","none"],"#),
        login(&by(poor), r#""organizationId":"poor","#),
        login(&by(org), r#""organizationId":"rich","viewPassword":false,"#),
        login(&by(org), r#""organizationId":"nobody's","#),
        login(&mine, r#""deletedDate":"2026-12-01T00:00:00Z","#),
        card,
        format!(r#"{{"type":2,"name":"{}","notes":"{}","secureNote":{{"type":0}}}}"#, mine("A note"), mine("what it says")),
        format!(r#"{{"type":5,"name":"{}","sshKey":{{"privateKey":"{}","publicKey":"{}","keyFingerprint":"{}"}}}}"#, mine("A key"), mine("not one"), mine("nor this"), mine("SHA256:x")),
        format!(r#"{{"type":4,"name":"{}","identity":{{"firstName":"{}","ssn":"{}","username":"{}"}}}}"#, mine("Me"), mine("Sam"), mine("000"), mine("sam")),
        format!(r#"{{"type":99,"name":"{}"}}"#, mine("From the future")),
        changed,
    ];
    let orgs = format!(r#"{{"id":"rich","name":"The office","key":"{}","useTotp":true}},{{"id":"poor","key":"{}","useTotp":false}},{{"id":"none","key":null}}"#, shared(&org), shared(&poor));
    let sync = sync(r#"{"kdfType":0,"iterations":5000,"memory":null,"parallelism":null}"#, &wrapped, &old(&user, &hex(SHA1_KEY)), false, &orgs, &items);
    let places = format!(
        r#""folders":[{{"id":"work","name":"{}"}},{{"id":"changed","name":"{}"}},{{"id":"empty","name":null}}],
        "collections":[{{"id":"printers","organizationId":"rich","name":"{}"}},{{"id":"theirs","organizationId":"nobody's","name":"{}"}},{{"id":"mine","organizationId":"rich","name":"{}"}}],"ciphers""#,
        mine("Work"), mine("Changed").replace('=', "A"), by(org)("Printers"), by(org)("Theirs"), mine("With the user's key")
    );
    Made { sync: sync.replacen(r#""ciphers""#, &places, 1), key: user.to_vec(), wrapped }
});

fn whole_login(plain: Vec<u8>, own: &New) -> String {
    let once = New::of(GCM);
    let envelope = once.seal(text("application/x.bitwarden.cbor-padded"), &[(-80002, 2), (-80001, 1)], &filled_up(&plain, 64));
    format!(r#"{{\"format_version\":1,\"wrapped_cek\":\"{}\",\"envelope\":\"{}\"}}"#, own.key(&once), base64(&envelope))
}

/// What is in an item that comes whole, with its names in the two ways they may go.
fn inside(version: &str, tagged: bool) -> Vec<u8> {
    inside_as(version, tagged, "Login")
}

fn inside_as(version: &str, tagged: bool, kind: &str) -> Vec<u8> {
    let site = named(&[("uri", text("https://github.com/login")), ("match", vec![0xf6])]);
    let login = [("username", text("octo@example.com")), ("password", text("hunter2, made up")), ("totp", text(CODE)), ("uris", list(&[site])), (if tagged { "fido2_credentials" } else { "fido2Credentials" }, list(&[]))];
    let data = if tagged { named(&[(kind, named(&login))]) } else { named(&[&[("type", text("login"))][..], &login].concat()) };
    let field = named(&[("name", text("PIN")), ("value", text("0000")), ("type", int(1)), ("linked_id", vec![0xf6])]);
    let content = named(&[("name", text(LOGIN)), ("notes", vec![0xf6]), (if tagged { "type_data" } else { "typeData" }, data), ("fields", list(&[field])), ("password_history", list(&[]))]);
    named(&[("version", text(version)), ("content", content)])
}

/// The second format: items in pieces and whole, and one of an organisation, whose key is of the first.
static SECOND: LazyLock<Made> = LazyLock::new(|| {
    let (user, own, org) = (New::of(XAES), New::of(XAES), some::<64>());
    let wrapped = {
        // (At least 65 bytes, for it not to be taken for one of the first.)
        let key = user.cose();
        let more = 65usize.saturating_sub(key.len()).max(1);
        old(&stretched(Kdf::new(1, 2, 16, 1).unwrap(), "sam@example.com"), &[key, vec![more as u8; more]].concat())
    };
    let private = format!("7.{}", base64(&user.seal(int(284), &[], &hex(SHA1_KEY))));
    let whole = |version: &str, tagged| format!(r#"{{"type":1,"name":null,"key":"{}","data":"{}"}}"#, user.key(&own), whole_login(inside(version, tagged), &own));
    let items = [
        login(&|plain| user.text(plain), ""),
        login(&|plain| own.text(plain), &format!(r#""key":"{}","#, user.key(&own))),
        whole("1", true),
        whole("1", false),
        whole("2", true),
        // (Its parts under a name that isn't known.)
        format!(r#"{{"type":1,"name":null,"key":"{}","data":"{}"}}"#, user.key(&own), whole_login(inside_as("1", true, "Something"), &own)),
        login(&|plain| old(&org, plain.as_bytes()), r#""organizationId":"org","#),
        // One of the first format, that somebody put among these.
        login(&|plain| old(&org, plain.as_bytes()), ""),
    ];
    let orgs = format!(r#"{{"id":"org","key":"{}","useTotp":true}}"#, shared(&org));
    let sync = sync(r#"{"kdfType":1,"iterations":2,"memory":16,"parallelism":1}"#, &wrapped, &private, true, &orgs, &items);
    Made { sync, key: [&user.id[..], &user.raw].concat(), wrapped }
});

fn password() -> Secret {
    Secret::new(PASSWORD.into())
}

fn says(opened: &dyn Held, entry: usize, field: Field, what: &str) -> bool {
    opened.open(entry, field).is_some_and(|secret| secret.text() == what)
}

/// A login with all of it, but for what `codes` and `seen` say.
fn is_login(opened: &Opened, at: usize) -> bool {
    opened.entries()[at].name == LOGIN && says(opened, at, Field::Password, "hunter2, made up")
}

fn is_whole(opened: &Opened, at: usize, codes: bool, seen: bool) {
    let entry = &opened.entries()[at];
    assert!(entry.kind == Kind::Login && entry.name == LOGIN && entry.user == "octo@example.com" && entry.sites[0] == "https://github.com/login", "{at}");
    assert_eq!((entry.password, entry.code), (seen, codes && seen), "{at}");
    assert!(says(opened, at, Field::User, "octo@example.com"));
    assert_eq!(says(opened, at, Field::Password, "hunter2, made up"), seen);
    assert_eq!(says(opened, at, Field::Code, CODE), codes && seen);
    assert_eq!(opened.open(at, Field::Code).is_some(), codes && seen);
}

#[test]
fn a_vault_of_the_first_format_opens() {
    let lock = Lock::read(Json::of(&FIRST.sync).unwrap()).unwrap_or_else(|f| panic!("{f:?}"));
    let key = lock.open(&Cng, &password()).unwrap_or_else(|f| panic!("{f:?}"));
    assert!(key.out()[..] == FIRST.key[..]);
    let opened = Opened::new(&Cng, &FIRST.sync, key).unwrap_or_else(|f| panic!("{f:?}"));
    // (The deleted one is the last. Of the organisation whose key there isn't, and what is wrong or not known, only that it is there.)
    assert_eq!(opened.entries().iter().map(|e| e.kind).collect::<Vec<_>>(), {
        use Kind::*;
        [Login, Login, Login, Login, Login, Unread, Card, Note, Key, Identity, Unread, Unread, Login]
    });
    assert!(opened.entries().iter().position(|e| e.trashed) == Some(12) && is_login(&opened, 12));
    for at in 0..2 {
        // Codes are paid for, and this one doesn't: only what is of an organisation that does has them.
        is_whole(&opened, at, false, true);
        let entry = &opened.entries()[at];
        assert!(entry.favourite && entry.again && entry.passkey && entry.notes && entry.sites.len() == 2 && says(&opened, at, Field::Notes, "some notes"));
        assert_eq!(entry.extras, [("Plan".to_owned(), false), ("PIN".into(), true), ("Paid".into(), false)]);
        assert!(says(&opened, at, Field::Extra(0), "free") && says(&opened, at, Field::Extra(1), "0000") && says(&opened, at, Field::Extra(2), "false") && opened.open(at, Field::Extra(3)).is_none());
    }
    is_whole(&opened, 2, true, true);
    is_whole(&opened, 3, false, true);
    // Lent, and not to be seen: neither is its hidden field.
    is_whole(&opened, 4, true, false);
    assert!(opened.entries()[4].extras.iter().all(|e| !e.1) && says(&opened, 4, Field::Extra(1), "false"));
    assert!(opened.entries()[6].user == "Sam Made Up" && opened.entries()[6].extras.iter().map(|e| (&*e.0, e.1)).eq([("Number", true), ("Expiry month", false), ("Expiry year", false), ("Security code", true)]));
    assert!(says(&opened, 6, Field::Extra(0), "4111111111111111") && says(&opened, 6, Field::Extra(3), "123") && says(&opened, 7, Field::Notes, "what it says"));
    assert!(says(&opened, 8, Field::Extra(0), "not one") && says(&opened, 8, Field::Extra(2), "SHA256:x") && opened.entries()[9].user == "sam" && says(&opened, 9, Field::Extra(1), "000"));
    assert!(opened.entries()[10].name == "From the future" && opened.entries()[11].name.is_empty());
}

/// A folder with the user's key, a collection with its organisation's; and what doesn't open, or is of nobody, isn't there.
#[test]
fn the_places_of_a_vault_open_with_whose_they_are() {
    use lumbak_core::vault::Sort;
    let opened = Opened::new(&Cng, &FIRST.sync, Key::back(&FIRST.key).unwrap()).unwrap_or_else(|f| panic!("{f:?}"));
    let told: Vec<(Sort, &str, Option<usize>)> = opened.places().iter().map(|place| (place.sort, &place.name[..], place.of)).collect();
    assert_eq!(told, [(Sort::Organisation, "The office", None), (Sort::Folder, "Work", None), (Sort::Collection, "Printers", Some(0))]);
    let within = |at: usize| &opened.entries()[at].places[..];
    assert_eq!([within(0), within(1), within(2), within(3), within(4)], [&[1][..], &[], &[0, 2], &[], &[0]]);
}

#[test]
fn a_vault_of_the_second_format_opens() {
    let lock = Lock::read(Json::of(&SECOND.sync).unwrap()).unwrap_or_else(|f| panic!("{f:?}"));
    let key = lock.open(&Cng, &password()).unwrap_or_else(|f| panic!("{f:?}"));
    assert!(key.out()[..] == SECOND.key[..]);
    let opened = Opened::new(&Cng, &SECOND.sync, key).unwrap_or_else(|f| panic!("{f:?}"));
    assert_eq!(opened.entries().iter().map(|e| e.kind).collect::<Vec<_>>(), {
        use Kind::*;
        [Login, Login, Login, Login, Unread, Unread, Login, Unread]
    });
    [0, 1, 2, 3, 6].into_iter().for_each(|at| is_whole(&opened, at, true, true));
    for at in [2, 3] {
        let entry = &opened.entries()[at];
        assert!(!entry.notes && !entry.passkey && entry.extras == [("PIN".to_owned(), true)] && says(&opened, at, Field::Extra(0), "0000") && opened.open(at, Field::Notes).is_none());
    }
}

/// Rule 18, with the one who pays.
#[test]
fn codes_are_for_whoever_pays_for_them() {
    let paid = FIRST.sync.replace(r#""premium":false"#, r#""premium":true"#);
    let opened = Opened::new(&Cng, &paid, Key::back(&FIRST.key).unwrap()).unwrap_or_else(|f| panic!("{f:?}"));
    // (As the page is given it.)
    let opened: Arc<dyn Held + Send + Sync> = Arc::new(opened);
    assert!((0..4).all(|at| opened.entries()[at].code && says(&*opened, at, Field::Code, CODE)));
}

#[test]
fn another_password_is_wrong_and_so_said() {
    for made in [&FIRST, &SECOND] {
        let lock = Lock::read(Json::of(&made.sync).unwrap()).unwrap_or_else(|f| panic!("{f:?}"));
        assert_eq!(lock.open(&Cng, &Secret::new("a made up password".into())).err(), Some(Fail::Wrong));
        // (Nor with the key of another account.)
        assert!(Opened::new(&Cng, &made.sync, Key::back(&some::<64>()).unwrap()).is_ok_and(|o| o.entries().iter().all(|e| e.kind == Kind::Unread && e.name.is_empty())));
    }
}

/// From what it is made of: PBKDF2 over the master key, once, with the password for salt.
#[test]
fn the_login_hash_is_one_more_round() {
    let master = Master::new(&Cng, Kdf::new(0, 5_000, 0, 0).unwrap(), "sam@example.com", &password()).unwrap_or_else(|f| panic!("{f:?}"));
    let by_hand = Cng.pbkdf2(&Cng.pbkdf2(PASSWORD.as_bytes(), b"sam@example.com", 5_000).unwrap(), PASSWORD.as_bytes(), 1).unwrap();
    assert!(master.login_hash(&Cng, &password()).is_ok_and(|hash| hash.text() == base64(&by_hand) && hash.text().len() == 44));
}

/// What somebody else wrote down of a real account, with its password: the hash it signed in with, and two of its strings. (Rubywarden's
/// [notes on the protocol](https://github.com/jcs/rubywarden/blob/master/API.md). Its key came in a `0.`, which isn't read here: opened by hand.)
#[test]
fn what_others_wrote_down_of_the_first_format_opens() {
    let password = Secret::new("p4ssw0rd".into());
    let master = Master::new(&Cng, Kdf::new(0, 5_000, 0, 0).unwrap(), "nobody@example.com", &password).unwrap_or_else(|f| panic!("{f:?}"));
    assert!(master.login_hash(&Cng, &password).is_ok_and(|hash| hash.text() == "r5CFRR+n9NQI8a525FY+0BPR0HGOjVJX0cR1KEMnIOo="));
    let key = Key::back(&hex("bacd13652afe9a53bf25b5456e3bdb5dab448c7143d505316a86294cb3575ea8621ed9bf44cb90f5b344d4177a1e7c258e2043bb98cf44ef1182fd7df7cc5e35")).unwrap();
    for (sealed, plain) in [
        ("2.6DmdNKlm3a+9k/5DFg+pTg==|7q1Arwz/ZfKEx+fksV3yo0HMQdypHJvyiix6hzgF3gY=|7lSXqjfq5rD3/3ofNZVpgv1ags696B2XXJryiGjDZvk=", "https://example.com/login"),
        ("2.NLkXMHtgR8u9azASR4XPOQ==|6/9QPcnoeQJDKBZTjcBAjVYJ7U/ArTch0hUSHZns6v8=|p55cl9FQK/Hef+7yzM7Cfe0w07q5hZI9tTbxupZepyM=", "A secret note here..."),
    ] {
        assert!(key.text(&Cng, sealed).is_ok_and(|text| text.text() == plain));
    }
}

/// Windows', counting how many times something is opened.
struct Counted;
static OPENED: AtomicUsize = AtomicUsize::new(0);

impl Ciphers for Counted {
    fn sha256(&self, of: &[u8]) -> Option<[u8; 32]> { Cng.sha256(of) }
    fn hmac(&self, hash: Hash, key: &[u8], of: &[u8]) -> Option<Raw> { Cng.hmac(hash, key, of) }
    fn pbkdf2(&self, password: &[u8], salt: &[u8], rounds: u32) -> Option<Raw> { Cng.pbkdf2(password, salt, rounds) }
    fn expand(&self, key: &[u8], info: &[u8]) -> Option<Raw> { Ciphers::expand(&Cng, key, info) }
    fn cbc(&self, key: &[u8], iv: &[u8], sealed: &[u8]) -> Option<Raw> {
        OPENED.fetch_add(1, Relaxed);
        Cng.cbc(key, iv, sealed)
    }
    fn gcm(&self, key: &[u8], nonce: &[u8], aad: &[u8], sealed: &[u8]) -> Option<Raw> { Cng.gcm(key, nonce, aad, sealed) }
    fn xaes(&self, key: &[u8], nonce: &[u8], aad: &[u8], sealed: &[u8]) -> Option<Raw> { Cng.xaes(key, nonce, aad, sealed) }
    fn oaep(&self, hash: Hash, private: &[u8], sealed: &[u8]) -> Option<Raw> { Cng.oaep(hash, private, sealed) }
}

/// Rule 5: every byte of a message, changed. With no MAC, or with a wrong one, the cipher isn't even called.
#[test]
fn what_was_changed_is_never_deciphered() {
    let raw = some::<64>();
    let key = Key::back(&raw).unwrap();
    let sealed = old(&raw, b"a made up password");
    let decoded = |part: &str| {
        let hexed: Vec<u32> = part.bytes().filter(|b| *b != b'=').map(|b| b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".iter().position(|a| *a == b).unwrap() as u32).collect();
        hexed.chunks(4).flat_map(|four| { let n = four.iter().fold(0, |n, b| n << 6 | b) << (6 * (4 - four.len())); (0..four.len() - 1).map(move |k| (n >> (16 - 8 * k)) as u8).collect::<Vec<_>>() }).collect::<Vec<u8>>()
    };
    let parts: Vec<Vec<u8>> = sealed[2..].split('|').map(decoded).collect();
    let write = |parts: &[Vec<u8>]| format!("2.{}", parts.iter().map(|p| base64(p)).collect::<Vec<_>>().join("|"));
    assert!(write(&parts) == sealed && key.text(&Counted, &sealed).is_ok_and(|t| t.text() == "a made up password"));
    let before = OPENED.load(Relaxed);
    for (part, long) in parts.iter().map(Vec::len).enumerate() {
        for at in 0..long {
            let mut changed = parts.clone();
            changed[part][at] ^= 1;
            assert_eq!(key.text(&Counted, &write(&changed)).err(), Some(Fail::Wrong));
            changed[part].truncate(at);
            assert!(key.text(&Counted, &write(&changed)).is_err());
        }
    }
    assert!(key.text(&Counted, &write(&parts[..2])).is_err() && key.text(&Counted, &format!("0.{}|{}", base64(&parts[0]), base64(&parts[1]))).is_err());
    assert_eq!(OPENED.load(Relaxed), before);
}

#[test]
fn what_was_changed_of_the_second_format_does_not_open() {
    let user = New::of(XAES);
    let key = Key::back(&[&user.id[..], &user.raw].concat()).unwrap();
    let plain = filled_up(b"a made up password", 32);
    let sealed = user.seal(text("application/x.bitwarden.utf8-padded"), &[], &plain);
    let opens = |bytes: &[u8]| key.text(&Cng, &format!("7.{}", base64(bytes))).ok();
    assert!(opens(&sealed).is_some_and(|t| t.text() == "a made up password"));
    // (Only its first byte may be another: it says it is a COSE message, which it needn't.)
    for at in 1..sealed.len() {
        for bit in 0..8 {
            let mut changed = sealed.clone();
            changed[at] ^= 1 << bit;
            assert!(opens(&changed).is_none(), "{at}");
        }
        assert!(opens(&sealed[..at]).is_none(), "{at}");
    }
}

/// What is well sealed, and is another thing than what is asked for.
#[test]
fn one_thing_is_not_taken_for_another() {
    let user = New::of(XAES);
    let key = Key::back(&[&user.id[..], &user.raw].concat()).unwrap();
    let write = |content, more: &[(i64, i64)], plain: &[u8]| format!("7.{}", base64(&user.seal(content, more, plain)));
    let utf8 = || text("application/x.bitwarden.utf8-padded");
    // A key where there should be a text, a text where a key, an envelope where a string, one with no filling, and one that is no text.
    assert_eq!(key.text(&Cng, &user.key(&New::of(XAES))).err(), Some(Fail::Changed));
    assert_eq!(key.key(&Cng, &user.text("text")).err(), Some(Fail::Changed));
    assert_eq!(key.text(&Cng, &write(utf8(), &[(-80002, 2)], &filled_up(b"x", 32))).err(), Some(Fail::Changed));
    assert_eq!(key.text(&Cng, &write(utf8(), &[], b"abc\0")).err(), Some(Fail::Broken));
    assert_eq!(key.text(&Cng, &write(utf8(), &[], b"\xff\x01")).err(), Some(Fail::Broken));
    // Of another key, by its name; of a key of the first, though the string says it is; and what isn't read here.
    let other = New { id: some(), ..New::of(XAES) };
    assert_eq!(key.text(&Cng, &other.text("x")).err(), Some(Fail::Wrong));
    assert_eq!(key.text(&Cng, &old(&some::<64>(), b"x")).err(), Some(Fail::Wrong));
    for text in ["", "x", "0.AA==|AA==", "1.AA==|AA==|AA==", "8.AA==", "AA==|AA==|AA==", "0oRB"] {
        assert_eq!(key.text(&Cng, text).err(), Some(Fail::Changed), "{text}");
    }
    // An item sealed for something else than being one.
    let once = New::of(GCM);
    for (more, good) in [(&[(-80002, 2), (-80001, 1)][..], true), (&[], true), (&[(-80002, 3), (-80001, 1)], false), (&[(-80002, 2), (-80001, 2)], false)] {
        let envelope = once.seal(text("application/x.bitwarden.cbor-padded"), more, &filled_up(&inside("1", true), 64));
        assert_eq!(key.item(&Cng, &user.key(&once), &base64(&envelope)).is_ok(), good, "{more:?}");
    }
}

/// However it is cut or changed, a sync does no more than not be read, or say less.
#[test]
fn no_cut_nor_change_of_a_sync_does_more_than_fail() {
    for made in [&FIRST, &SECOND] {
        let sync = &made.sync;
        for at in (1..sync.len()).step_by(sync.len() / 60) {
            assert_eq!(Opened::new(&Cng, &sync[..at], Key::back(&made.key).unwrap()).err(), Some(Fail::Broken));
            for with in ["\"", "{", "0", "é"] {
                let mut changed = sync.clone();
                changed.replace_range(at..=at, with);
                _ = Json::of(&changed).map(Lock::read);
                if let Ok(opened) = Opened::new(&Cng, &changed, Key::back(&made.key).unwrap()) {
                    (0..opened.entries().len()).for_each(|at| _ = opened.open(at, Field::Password));
                }
            }
        }
    }
}

#[test]
fn an_unlock_needs_the_whole_wrapped_key() {
    for made in [&FIRST, &SECOND] {
        let lock = Lock::read(Json::of(&made.sync).unwrap()).unwrap_or_else(|f| panic!("{f:?}"));
        assert!(lock.wrapped == made.wrapped && lock.salt == "sam@example.com");
        let master = Master::new(&Cng, lock.kdf, &lock.salt, &password()).unwrap_or_else(|f| panic!("{f:?}"));
        for long in 0..made.wrapped.len() - 2 {
            assert!(master.unlock(&Cng, &made.wrapped[..long]).is_err(), "{long}");
        }
    }
}

/// `cargo test --release -p lumbak-platform made_up::what -- --nocapture` says what each thing takes.
#[test]
fn what_a_thousand_take() {
    let user = some::<64>();
    let new = New::of(XAES);
    let olds: Vec<String> = (0..1000).map(|n| login(&|plain| old(&user, plain.as_bytes()), &format!(r#""id":"0a1b2c3d-1111-4222-8333-{n:012}","#))).collect();
    let news: Vec<String> = (0..1000).map(|_| format!(r#"{{"type":1,"key":"{}","data":"{}"}}"#, new.key(&new), whole_login(inside("1", true), &new))).collect();
    for (name, items, key) in [("in pieces", olds, user.to_vec()), ("whole", news, [&new.id[..], &new.raw].concat())] {
        let sync = sync("{}", "", "", true, "", &items);
        let since = std::time::Instant::now();
        let opened = Opened::new(&Cng, &sync, Key::back(&key).unwrap()).unwrap_or_else(|f| panic!("{f:?}"));
        let (all, since) = (since.elapsed(), std::time::Instant::now());
        assert!(says(&opened, 999, Field::Password, "hunter2, made up"));
        let one = since.elapsed();
        let since = std::time::Instant::now();
        let again = Opened::after(&Cng, &sync, Key::back(&key).unwrap(), Some(&opened)).unwrap_or_else(|f| panic!("{f:?}"));
        assert!(again.entries().iter().zip(opened.entries()).all(|(a, b)| a.name == b.name && a.user == b.user) && says(&again, 999, Field::Password, "hunter2, made up"));
        println!("1000 items {name} ({} KB): {all:?}, and again {:?}; one password: {one:?}", sync.len() / 1024, since.elapsed());
    }
}
