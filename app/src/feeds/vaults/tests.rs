//! With a server, a Windows Hello and people that nobody has: nothing here reaches the network, Windows' vault or the user's folders.
use super::*;
use lumbak_core::lumbi::wire::base64;
use lumbak_core::vault::ciphers::{Ciphers, Hash};
use lumbak_core::vault::{Field, Server, bitwarden, door};
use lumbak_platform::cng::{Cng, random};
use lumbak_platform::vault_file;
use std::time::Duration;
use windows::Win32::Security::Cryptography::{BCRYPT_AES_CBC_ALG_HANDLE, BCRYPT_BLOCK_PADDING, BCRYPT_KEY_HANDLE, BCryptEncrypt, BCryptGenerateSymmetricKey};

pub(crate) mod company;
pub(crate) mod writes;

const EMAIL: &str = "octavia@example.com";
const PASSWORD: &str = "a made up password & ñ";
const NAME: &str = "Made-up Lighthouse";
const SECRET: &str = "hunter2, made up";
const SITE: &str = "https://lighthouse.example.com";
const CODE: &str = "123456";
const WAIT: Duration = Duration::from_secs(20);

fn some<const N: usize>() -> [u8; N] {
    let mut out = [0; N];
    assert!(random(&mut out));
    out
}

/// `2.`, as the server has it.
fn sealed(key: &[u8], plain: &[u8]) -> String {
    let iv = some::<16>();
    let (mut out, mut wrote, mut made) = (vec![0; plain.len() + 16], 0, BCRYPT_KEY_HANDLE::default());
    unsafe {
        BCryptGenerateSymmetricKey(BCRYPT_AES_CBC_ALG_HANDLE, &mut made, None, &key[..32], 0).ok().unwrap();
        BCryptEncrypt(made, Some(plain), None, Some(&mut iv.clone()), Some(&mut out), &mut wrote, BCRYPT_BLOCK_PADDING).ok().unwrap();
    }
    out.truncate(wrote as usize);
    let mac = Cng.hmac(Hash::Sha256, &key[32..], &[&iv[..], &out].concat()).unwrap();
    format!("2.{}|{}|{}", base64(&iv), base64(&out), base64(&mac))
}

/// Whose the vault is, as the server knows them.
#[derive(Clone)]
struct Account {
    password: &'static str,
    rounds: u32,
    key: [u8; 64],
    name: &'static str,
}

impl Account {
    fn new() -> Account {
        Account { password: PASSWORD, rounds: 6_000, key: some(), name: NAME }
    }
    fn hash(&self) -> String {
        let kdf = bitwarden::Kdf::new(0, self.rounds, 0, 0).unwrap();
        let password = Secret::new(self.password.into());
        let master = bitwarden::Master::new(&Cng, kdf, EMAIL, &password).unwrap_or_else(|_| panic!());
        master.login_hash(&Cng, &password).unwrap_or_else(|_| panic!()).text().to_owned()
    }
    fn sync(&self) -> String {
        let master = Cng.pbkdf2(self.password.as_bytes(), EMAIL.as_bytes(), self.rounds).unwrap();
        let stretched = [&Ciphers::expand(&Cng, &master, b"enc").unwrap()[..], &Ciphers::expand(&Cng, &master, b"mac").unwrap()[..]].concat();
        let mine = |text: &str| sealed(&self.key, text.as_bytes());
        format!(
            r#"{{"profile":{{"email":"{EMAIL}","premium":true,"privateKey":"{}","organizations":[{{"name":"Keepers Guild"}}]}},
            "ciphers":[{{"type":1,"name":"{}","login":{{"username":"{}","password":"{}","uris":[{{"uri":"{}"}}]}}}}],
            "userDecryption":{{"masterPasswordUnlock":{{"kdf":{{"kdfType":0,"iterations":{}}},"salt":"{EMAIL}","masterKeyEncryptedUserKey":"{}"}}}}}}"#,
            mine("not a key"), mine(self.name), mine("sam"), mine(SECRET), mine(SITE), self.rounds, sealed(&stretched, &self.key)
        )
    }
}

/// What it does in place of answering, given which request it is (from 1) and to where.
type Hook = Box<dyn Fn(usize, &str) -> Option<Result<(u32, String), Fail>> + Send + Sync>;

struct State {
    account: Account,
    /// The ways of the second step, as it writes them; and whether the code came by mail for a new device.
    ways: &'static str,
    new_device: bool,
    /// The one token that goes on, and how many there have been.
    token: usize,
    revision: u64,
    /// Where it was asked, and with what.
    asked: Vec<(String, String)>,
    hook: Option<Hook>,
    /// Windows Hello's keys, by vault; how it refuses; and what happens while it asks.
    keys: Vec<(u32, u8)>,
    refuses: Option<Refused>,
    prompt: Option<Box<dyn Fn() + Send + Sync>>,
    /// Windows doesn't tell of its lock.
    deaf: bool,
    /// Its users come in through a company.
    company: Option<company::Way>,
    /// What can be changed in the vault. None: it has only what [`Account::sync`] says.
    store: Option<writes::Store>,
}

struct Made(Mutex<State>);

fn body_has(body: &str, name: &str) -> Option<String> {
    body.split('&').find_map(|pair| pair.strip_prefix(name)?.strip_prefix('=')).map(str::to_owned)
}

impl Made {
    fn new() -> Arc<Made> {
        let state = State { account: Account::new(), ways: "", new_device: false, token: 1, revision: 1_000, asked: Vec::new(), hook: None, keys: Vec::new(), refuses: None, prompt: None, deaf: false, company: None, store: None };
        Arc::new(Made(Mutex::new(state)))
    }
    fn set(&self, change: impl FnOnce(&mut State)) {
        change(&mut held(&self.0));
    }
    fn paths(&self) -> Vec<String> {
        held(&self.0).asked.iter().map(|(url, _)| url.rsplit('/').next().unwrap().to_owned()).collect()
    }
}

const WRONG: &str = r#"{"error":"invalid_grant","error_description":"invalid_username_or_password"}"#;

impl State {
    fn sync(&self) -> String {
        let sync = self.account.sync();
        let Some([folders, items]) = self.store.as_ref().map(writes::Store::lists) else { return sync };
        let (from, to) = (sync.find("\"ciphers\"").unwrap(), sync.find("\"userDecryption\"").unwrap());
        format!("{}\"folders\":[{folders}],\"ciphers\":[{items}],{}", &sync[..from], &sync[to..])
    }

    fn answer(&mut self, verb: &str, url: &str, body: &str, access: Option<&str>) -> (u32, String) {
        let ok = |text: String| (200, text);
        if let Some(said) = self.through(url, body) {
            return said;
        }
        if url.ends_with("/accounts/prelogin/password") {
            return ok(format!(r#"{{"kdf":0,"kdfIterations":{},"salt":"{EMAIL}"}}"#, self.account.rounds));
        }
        if url.ends_with("/connect/token") {
            let has = |name| body_has(body, name);
            let mine = self.account.hash().replace('+', "%2B").replace('/', "%2F").replace('=', "%3D");
            let (id, secret, token) = (has("client_id"), has("client_secret"), has("refresh_token"));
            return match &*has("grant_type").unwrap() {
                "refresh_token" if token == Some(format!("refresh-{}", self.token)) => {
                    self.token += 1;
                    ok(format!(r#"{{"access_token":"access-token","refresh_token":"refresh-{}"}}"#, self.token))
                }
                "client_credentials" if id.as_deref() == Some("user.made-up") && secret.as_deref() == Some("api-key") => ok(r#"{"access_token":"access-token"}"#.into()),
                "password" if has("password") == Some(mine) => {
                    let code = has("twoFactorToken").or(has("NewDeviceOtp"));
                    if (self.ways.is_empty() && !self.new_device) || code.as_deref() == Some(CODE) {
                        return ok(format!(r#"{{"access_token":"access-token","refresh_token":"refresh-{}"}}"#, self.token));
                    }
                    if code.is_some() {
                        return (400, WRONG.into());
                    }
                    (400, if self.new_device { r#"{"error":"device_error","error_description":"New device verification required"}"#.into() } else { format!(r#"{{"error":"invalid_grant","TwoFactorProviders2":{{{}}}}}"#, self.ways) })
                }
                _ => (400, WRONG.into()),
            };
        }
        assert!(access == Some("Bearer access-token") || access.is_some() && access == self.company.as_ref().map(|of| format!("Bearer {}", of.access())).as_deref());
        if let (Some(store), Some(path)) = (&mut self.store, url.strip_prefix("https://api.bitwarden.com").filter(|path| path.starts_with("/ciphers") || path.starts_with("/folders"))) {
            self.revision += u64::from(verb != "GET");
            return store.answer(verb, path, body);
        }
        ok(if url.ends_with("/revision-date") { self.revision.to_string() } else { self.sync() })
    }
}

impl Outside for Made {
    fn carry(&self, what: &Request) -> Result<(u32, Raw), Fail> {
        let (url, body) = (what.url().to_owned(), what.body().unwrap_or_default().to_owned());
        let mut state = held(&self.0);
        state.asked.push((url.clone(), body.clone()));
        let (count, hook) = (state.asked.len(), state.hook.take());
        // (Not held meanwhile: it may wait for the test.)
        drop(state);
        let other = hook.as_ref().and_then(|hook| hook(count, &url));
        let mut state = held(&self.0);
        if state.hook.is_none() {
            state.hook = hook;
        }
        let headers = what.headers();
        let access = headers.iter().find(|(name, _)| *name == "Authorization").map(|(_, value)| *value);
        let (status, text) = match other {
            Some(other) => other?,
            None => {
                let said = state.answer(what.verb().name(), &url, &body, access);
                match state.store.as_ref().and_then(|store| store.answers).filter(|_| said.0 == 200 && what.verb().name() != "GET" && url.contains("//api.")) {
                    Some(becomes) => becomes(said.1)?,
                    None => said,
                }
            }
        };
        Ok((status, Raw::new(text.into_bytes())))
    }

    /// (What is sealed says which key of Hello's did it.)
    fn seal(&self, vault: u32, key: &dyn Fn() -> Option<Raw>, _: Click) -> Result<Vec<u8>, Refused> {
        let mut state = held(&self.0);
        state.prompt.iter().for_each(|prompt| prompt());
        if let Some(why) = state.refuses {
            return Err(why);
        }
        state.keys.push((vault, 7));
        Ok([&[7], &key().ok_or(Refused::Unable)?[..]].concat().iter().map(|b| b ^ 0x55).collect())
    }

    fn unseal(&self, vault: u32, sealed: &[u8], _: Click) -> Result<Raw, Refused> {
        let state = held(&self.0);
        state.prompt.iter().for_each(|prompt| prompt());
        if let Some(why) = state.refuses {
            return Err(why);
        }
        let plain: Vec<u8> = sealed.iter().map(|b| b ^ 0x55).collect();
        if state.keys.contains(&(vault, plain[0])) { Ok(Raw::new(plain[1..].to_vec())) } else { Err(Refused::Gone) }
    }

    /// (Any that is free: the ones the browser comes back to are the user's.)
    fn port(&self) -> Option<Port> {
        Port::any().filter(|_| held(&self.0).company.as_ref().is_none_or(|of| of.ports))
    }

    fn opens(&self, page: &Secret) {
        self.browser(page.text());
    }

    fn unname(&self, vault: u32) -> bool {
        held(&self.0).keys.retain(|(of, _)| *of != vault);
        true
    }

    fn able(&self) -> bool {
        true
    }

    fn hears(&self) -> bool {
        !held(&self.0).deaf
    }
}

/// One of the vaults' holder, with a folder and a server of its own.
struct Try {
    vaults: Vaults,
    server: Arc<Made>,
    data: PathBuf,
}

impl Drop for Try {
    fn drop(&mut self) {
        _ = std::fs::remove_dir_all(&self.data);
    }
}

fn holder(server: &Arc<Made>, data: &Path) -> Vaults {
    let real = Real::of([""; 0]).unwrap();
    Vaults::with(Some((real, server.clone() as _)), data, After::Hour, || {}, Box::leak(Box::new(Watch::new())))
}

impl Try {
    fn new(name: &str) -> Try {
        let data = std::env::temp_dir().join(format!("lumbak-vaults-tests-{}-{name}", std::process::id()));
        _ = std::fs::remove_dir_all(&data);
        let server = Made::new();
        Try { vaults: holder(&server, &data), server, data }
    }

    /// lumbak ends, and starts again.
    fn again(&mut self) {
        self.vaults = holder(&self.server, &self.data);
        self.settles();
    }

    fn now(&self) -> Told {
        self.vaults.told().remove(0)
    }

    fn ask(&mut self, what: Ask) -> Told {
        let id = self.now().id;
        self.ask_of(id, what)
    }

    fn ask_of(&mut self, id: u32, what: Ask) -> Told {
        let click = matches!(what, Ask::Hello | Ask::UseHello(_)).then(|| Click::now(0));
        self.vaults.ask(id, what, click, Instant::now());
        self.settles();
        self.now()
    }

    /// Until nothing is being asked: each thread has one end of the turn it works in.
    fn settles(&mut self) {
        let end = Instant::now() + WAIT;
        loop {
            self.vaults.came(Instant::now());
            if self.vaults.all.iter().all(|v| Arc::strong_count(&v.turn) == 1) && self.vaults.answers.1.try_recv().is_err() {
                self.vaults.came(Instant::now());
                if self.vaults.all.iter().all(|v| Arc::strong_count(&v.turn) == 1) {
                    return;
                }
            }
            assert!(Instant::now() < end, "it never ends");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn connect(&mut self) -> Told {
        self.ask(connect(PASSWORD))
    }

    fn opened(name: &str) -> Try {
        let mut one = Try::new(name);
        assert!(is_open(&one.connect()));
        one
    }

    fn copy(&self) -> Option<vault_file::Kept> {
        vault_file::read(&self.data.join("vault").join("1")).unwrap_or(None)
    }

    /// The copy with something else in it.
    fn rewrite(&self, change: impl FnOnce(vault_file::Kept) -> vault_file::Kept) {
        vault_file::write(&self.data.join("vault").join("1"), &change(self.copy().unwrap())).unwrap();
    }

    fn files(&self) -> Vec<PathBuf> {
        fn all(dir: &Path, into: &mut Vec<PathBuf>) {
            for one in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                into.push(one.path());
                all(&one.path(), into);
            }
        }
        let mut files = Vec::new();
        all(&self.data, &mut files);
        files
    }

    fn forgets_requests(&self) {
        self.server.set(|s| s.asked.clear());
    }
}

/// For their page: a holder with nothing yet, of a server that also wants a code; who signs in there; and how that server ends the sessions, or wants less of a
/// password.
pub(crate) const WHO: (&str, &str, &str) = (EMAIL, PASSWORD, CODE);
pub(crate) struct Played(Try);

impl Played {
    pub fn new(name: &str) -> Played {
        let one = Try::new(name);
        one.server.set(|s| s.ways = r#""0":null"#);
        Played(one)
    }
    pub fn settles(&mut self) {
        self.0.settles();
    }
    pub fn ends_sessions(&self) {
        self.0.server.set(|s| s.token += 1);
    }
    pub fn wants_less(&self) {
        self.0.server.set(|s| s.account.rounds -= 1);
    }
    pub fn locks(&self) {
        self.0.vaults.watch.hears(Sign::WindowsLocked);
        self.0.vaults.watch.hears(Sign::WindowsUnlocked);
    }
}

impl Holds for Played {
    fn told(&self) -> Vec<Told> {
        Holds::told(&self.0.vaults)
    }
    fn asks(&mut self, id: u32, what: Ask, click: Option<Click>) {
        Holds::asks(&mut self.0.vaults, id, what, click);
    }
    fn came(&mut self) {
        self.settles();
    }
    fn used(&mut self) {
        Holds::used(&mut self.0.vaults);
    }
}

fn secret(text: &str) -> Secret {
    Secret::new(text.into())
}
fn connect(password: &str) -> Ask {
    Ask::Connect { server: Server::Com, email: " Octavia@Example.com".into(), password: secret(password) }
}
fn is_open(told: &Told) -> bool {
    matches!(told.stage, Stage::Open { .. }) && told.held.is_some()
}
fn wants_sign_in(told: &Told) -> bool {
    matches!(told.stage, Stage::Open { sign_in: true, .. })
}
fn is(told: &Told, stage: Stage, fail: Option<Fail>) {
    assert_eq!((told.stage, told.fail), (stage, fail));
    assert!(told.held.is_none());
}
fn names(told: &Told) -> Vec<String> {
    told.held.as_ref().unwrap().entries().iter().map(|e| e.name.clone()).collect()
}
const LOCKED: Stage = Stage::Locked { hello: false };

/// How many things that open something there are, whoever has them.
fn left(watch: &Watch) -> usize {
    held(&watch.turns).iter().filter_map(Weak::upgrade).map(|turn| held(&turn.has).iter().filter(|one| one.strong_count() > 0).count()).sum()
}

#[test]
fn a_good_sign_in_opens_it_and_keeps_a_copy() {
    let mut one = Try::new("good");
    is(&one.now(), Stage::Nothing, None);
    let told = one.connect();
    assert!(is_open(&told) && !wants_sign_in(&told) && told.fail.is_none() && told.id == 1);
    let held = told.held.unwrap();
    assert!(held.entries()[0].name == NAME && held.entries()[0].user == "sam" && held.open(0, Field::Password).is_some_and(|s| s.text() == SECRET));
    assert_eq!(one.server.paths(), ["password", "token", "revision-date", "sync?excludeDomains=true"]);
    // It opens afterwards with no network, and with no other password.
    one.server.set(|s| s.hook = Some(Box::new(|_, _| Some(Err(Fail::Offline)))));
    one.again();
    is(&one.now(), LOCKED, None);
    is(&one.ask(Ask::Unlock(secret("another"))), LOCKED, Some(Fail::Wrong));
    let told = one.ask(Ask::Unlock(secret(PASSWORD)));
    assert!(names(&told) == [NAME] && told.fail.is_none());
}

/// Rules 2 and 12: what is sent of the password is its hash, to its own server.
#[test]
fn the_master_password_is_never_sent_nor_kept() {
    let one = Try::opened("sent");
    let state = held(&one.server.0);
    let hash = state.account.hash();
    for (url, body) in &state.asked {
        assert!(url.starts_with("https://identity.bitwarden.com/") || url.starts_with("https://api.bitwarden.com/"), "{url}");
        for said in [PASSWORD, "a%20made", "a made", &base64(PASSWORD.as_bytes())] {
            assert!(!body.contains(said) && !url.contains(said));
        }
    }
    assert_eq!(state.asked.iter().filter(|(_, body)| body.contains(&hash[..20].replace('+', "%2B").replace('/', "%2F"))).count(), 1);
    drop(state);
    let kept = one.copy().unwrap();
    let all = [kept.email.text(), kept.sync.text(), kept.session.as_ref().unwrap().text()].concat();
    assert!(!all.contains(PASSWORD) && !all.contains(&hash) && kept.hello.is_none());
}

/// Rule 3, with all of it: connected, synced, with Windows Hello, locked and opened again.
#[test]
fn nothing_of_a_vault_can_be_read_in_the_data_folder() {
    let mut one = Try::opened("bytes");
    one.ask(Ask::UseHello(true));
    one.server.set(|s| s.revision += 1);
    one.ask(Ask::Sync);
    one.ask(Ask::Lock);
    assert!(is_open(&one.ask(Ask::Hello)));
    let files = one.files();
    assert!(files.iter().any(|f| f.is_file()));
    let key = held(&one.server.0).account.key;
    let hash = held(&one.server.0).account.hash();
    for file in files.iter().filter(|f| f.is_file()) {
        let bytes = std::fs::read(file).unwrap();
        for said in [NAME, "Lighthouse", SECRET, "hunter2", "sam\"", SITE, "lighthouse.example", EMAIL, "octavia", PASSWORD, "Keepers", "refresh-", "access-token", "ciphers", &hash] {
            let wide: Vec<u8> = said.encode_utf16().flat_map(u16::to_le_bytes).collect();
            assert!(![said.as_bytes(), &wide].iter().any(|said| bytes.windows(said.len()).any(|some| some == *said)), "{said}");
        }
        assert!(!bytes.windows(16).any(|some| some == &key[..16]));
        assert!(!file.to_string_lossy().contains("octavia"));
    }
}

#[test]
fn a_wrong_password_leaves_nothing() {
    let mut one = Try::new("wrong");
    is(&one.ask(connect("another")), Stage::Nothing, Some(Fail::Wrong));
    assert!(one.files().is_empty());
    assert!(is_open(&one.connect()), "and it can be tried again");
}

#[test]
fn each_second_step_is_asked_for_and_a_wrong_code_too() {
    for (ways, step) in [(r#""0":null"#, Step::Authenticator), (r#""1":{"Email":"o***"}"#, Step::Mail), (r#""3":{}"#, Step::YubiKey), ("", Step::NewDevice)] {
        let mut one = Try::new(&format!("step-{step:?}"));
        one.server.set(|s| (s.ways, s.new_device) = (ways, step == Step::NewDevice));
        is(&one.connect(), Stage::Needs(step), None);
        assert!(one.files().is_empty());
        is(&one.ask(Ask::Step(secret("000000"))), Stage::Needs(step), Some(Fail::Wrong));
        assert!(is_open(&one.ask(Ask::Step(secret(" 123456 ")))));
        // (With another number it would be another new device each time.)
        let state = held(&one.server.0);
        let mut devices: Vec<_> = state.asked.iter().filter_map(|(_, body)| body_has(body, "deviceIdentifier")).collect();
        devices.dedup();
        assert_eq!(devices.len(), 1);
        assert!(one.copy().unwrap().session.unwrap().text().starts_with(&devices[0]));
    }
}

#[test]
fn offline_at_the_second_step_it_can_be_given_again() {
    let mut one = Try::new("step-offline");
    one.server.set(|s| {
        s.ways = r#""0":null"#;
        s.hook = Some(Box::new(|n, _| (n == 3).then_some(Err(Fail::Offline))));
    });
    is(&one.connect(), Stage::Needs(Step::Authenticator), None);
    is(&one.ask(Ask::Step(secret(CODE))), Stage::Needs(Step::Authenticator), Some(Fail::Offline));
    assert!(is_open(&one.ask(Ask::Step(secret(CODE)))));
}

#[test]
fn an_api_key_does_in_place_of_a_step_that_is_not_here() {
    let mut one = Try::new("api");
    let key = |id: &str, key: &str| Ask::ApiKey { id: id.into(), secret: secret(key) };
    one.server.set(|s| s.ways = r#""7":{},"2":{}"#);
    is(&one.connect(), Stage::Needs(Step::NotHere), None);
    is(&one.ask(Ask::Step(secret(CODE))), Stage::Needs(Step::NotHere), Some(Fail::Wrong));
    is(&one.ask(key("organization.x", "api-key")), Stage::Needs(Step::NotHere), Some(Fail::Wrong));
    is(&one.ask(key("user.made-up", "another")), Stage::Needs(Step::NotHere), Some(Fail::Wrong));
    let told = one.ask(key(" user.made-up", "api-key\n"));
    assert!(is_open(&told) && !wants_sign_in(&told));
    // And it is what signs in from then on.
    one.server.set(|s| (s.revision, s.account.name) = (2, "Another"));
    assert_eq!(names(&one.ask(Ask::Sync)), ["Another"]);
    assert!(one.copy().unwrap().session.unwrap().text().ends_with("key\nuser.made-up\napi-key"));
}

/// Rules 2 and 6: whatever comes at each of the four, it is told, nothing is opened and nothing is kept.
#[test]
fn whatever_a_server_says_is_told_by_its_kind() {
    let said = |status, text: &str| Ok((status, text.to_owned()));
    let table = [
        (said(429, "slow"), Fail::Wait),
        (said(301, ""), Fail::Changed),
        (said(307, "{}"), Fail::Changed),
        (said(500, ""), Fail::Offline),
        (said(200, "<html>"), Fail::Changed),
        (said(200, r#"{"a":"#), Fail::Offline),
        (Err(Fail::Offline), Fail::Offline),
        // (One too big, as `platform::vaults` says it.)
        (Err(Fail::Changed), Fail::Changed),
    ];
    for at in 1..=4 {
        for (n, (answer, fail)) in table.iter().enumerate() {
            let mut one = Try::new(&format!("said-{at}-{n}"));
            let answer = answer.clone();
            one.server.set(|s| s.hook = Some(Box::new(move |n, _| (n == at).then(|| answer.clone()))));
            is(&one.connect(), Stage::Nothing, Some(*fail));
            assert!(one.files().is_empty() && one.server.paths().len() == at, "request {at}: {fail:?}");
        }
    }
    let mut old = Try::new("said-old");
    old.server.set(|s| s.hook = Some(Box::new(move |n, _| (n == 2).then(|| Ok((400, r#"{"error":"invalid_client_version"}"#.into()))))));
    is(&old.connect(), Stage::Nothing, Some(Fail::Changed));
}

#[test]
fn a_server_without_the_new_address_is_asked_at_the_old_one() {
    let mut one = Try::new("prelogin");
    one.server.set(|s| {
        s.hook = Some(Box::new(|_, url| match url {
            _ if url.ends_with("/prelogin/password") => Some(Ok((404, String::new()))),
            _ if url.ends_with("/prelogin") => Some(Ok((200, r#"{"kdf":0,"kdfIterations":6000}"#.into()))),
            _ => None,
        }));
    });
    assert!(is_open(&one.connect()));
    let mut none = Try::new("prelogin-none");
    none.server.set(|s| s.hook = Some(Box::new(|_, _| Some(Ok((404, String::new()))))));
    let own = |host: &str| Ask::Connect { server: Server::Own(host.into()), email: EMAIL.into(), password: secret(PASSWORD) };
    is(&none.ask(own("home.example")), Stage::Nothing, Some(Fail::Address));
    none.forgets_requests();
    is(&none.ask(own("home.example/x")), Stage::Nothing, Some(Fail::Address));
    assert!(none.server.paths().is_empty(), "nobody is asked at what isn't an address");
}

/// Rule 7: neither before nor after connecting.
#[test]
fn a_password_goes_through_less_only_if_the_user_says_so() {
    let mut cheap = Try::new("cheap");
    cheap.server.set(|s| s.hook = Some(Box::new(|n, _| (n == 1).then(|| Ok((200, r#"{"kdf":0,"kdfIterations":100}"#.into()))))));
    is(&cheap.connect(), Stage::Nothing, Some(Fail::Changed));
    assert_eq!(cheap.server.paths().len(), 1);

    // And one that says one thing before the hash is sent, and another once it has it.
    let mut two = Try::new("two-things");
    two.server.set(|s| s.hook = Some(Box::new(|n, _| match n {
        1 => Some(Ok((200, r#"{"kdf":0,"kdfIterations":5000}"#.into()))),
        2 => Some(Ok((200, r#"{"access_token":"access-token","refresh_token":"refresh-1"}"#.into()))),
        _ => None,
    })));
    is(&two.connect(), Stage::Nothing, Some(Fail::Changed));
    assert!(two.files().is_empty());

    let mut one = Try::opened("weaker");
    one.server.set(|s| (s.token, s.account.rounds) = (99, 5_000));
    assert!(wants_sign_in(&one.ask(Ask::Sync)));
    one.forgets_requests();
    let told = one.ask(Ask::Unlock(secret(PASSWORD)));
    assert!(is_open(&told) && told.fail == Some(Fail::Weaker));
    assert_eq!(one.server.paths(), ["password"], "nothing of the password was sent");
    assert_eq!(one.copy().unwrap().kdf, [0, 6_000, 0, 0]);
    let told = one.ask(Ask::Weaker(secret(PASSWORD)));
    assert!(is_open(&told) && !wants_sign_in(&told) && told.fail.is_none());
    assert_eq!(one.copy().unwrap().kdf, [0, 5_000, 0, 0]);

    // As many times, with another salt.
    let mut salt = Try::opened("salt");
    salt.server.set(|s| s.token = 99);
    assert!(wants_sign_in(&salt.ask(Ask::Sync)));
    salt.forgets_requests();
    salt.server.set(|s| s.hook = Some(Box::new(|n, _| (n == 1).then(|| Ok((200, r#"{"kdf":0,"kdfIterations":6000,"salt":"another"}"#.into()))))));
    assert_eq!(salt.ask(Ask::Unlock(secret(PASSWORD))).fail, Some(Fail::Weaker));
    assert_eq!(salt.server.paths().len(), 1, "nothing of the password was sent");
}

#[test]
fn numbers_that_a_sync_makes_worse_are_still_asked_about() {
    let mut one = Try::opened("weaker-sync");
    one.server.set(|s| (s.revision, s.account.rounds) = (2, 5_000));
    assert!(one.ask(Ask::Sync).fail.is_none());
    assert_eq!(one.copy().unwrap().kdf, [0, 6_000, 0, 0]);
}

// ---- Bringing it again

#[test]
fn nothing_is_brought_in_vain() {
    let mut one = Try::opened("vain");
    one.forgets_requests();
    one.ask(Ask::Sync);
    assert_eq!(one.server.paths(), ["token", "revision-date"]);
    one.server.set(|s| (s.revision, s.account.name) = (2, "Another"));
    one.forgets_requests();
    assert_eq!(names(&one.ask(Ask::Sync)), ["Another"]);
    assert_eq!(one.server.paths(), ["token", "revision-date", "sync?excludeDomains=true"]);
    // (Each time with the token that came the last: the server takes no other.)
    assert!(!wants_sign_in(&one.ask(Ask::Sync)));
    one.again();
    assert_eq!(names(&one.ask(Ask::Unlock(secret(PASSWORD)))), ["Another"], "and it is what is kept");
}

#[test]
fn it_is_brought_as_it_opens_or_is_used_only_if_it_is_old() {
    let mut one = Try::opened("old");
    one.forgets_requests();
    one.vaults.used(1, Instant::now());
    one.settles();
    one.ask(Ask::Lock);
    one.ask(Ask::Unlock(secret(PASSWORD)));
    assert!(one.server.paths().is_empty());
    one.ask(Ask::Lock);
    one.rewrite(|kept| vault_file::Kept { as_of: 1_000, ..kept });
    let told = one.ask(Ask::Unlock(secret(PASSWORD)));
    assert!(matches!(told.stage, Stage::Open { as_of, .. } if as_of > 1_000));
    assert_eq!(one.server.paths(), ["token", "revision-date"]);
}

#[test]
fn offline_all_works_and_only_who_asked_is_told() {
    let mut one = Try::opened("offline");
    one.ask(Ask::Lock);
    one.rewrite(|kept| vault_file::Kept { as_of: 1_000, ..kept });
    one.server.set(|s| s.hook = Some(Box::new(|_, _| Some(Err(Fail::Offline)))));
    one.forgets_requests();
    let told = one.ask(Ask::Unlock(secret(PASSWORD)));
    assert!(names(&told) == [NAME] && told.fail.is_none() && told.stage == Stage::Open { as_of: 1_000, sign_in: false });
    one.vaults.used(1, Instant::now());
    one.settles();
    assert_eq!(one.server.paths().len(), 1, "it isn't tried again with each use");
    let told = one.ask(Ask::Sync);
    assert!(is_open(&told) && told.fail == Some(Fail::Offline));
}

#[test]
fn a_sync_that_goes_wrong_takes_nothing_away() {
    let answers = [(429, ""), (302, ""), (500, ""), (200, "<html>"), (200, r#"{"profile":"#), (200, "{}"), (200, r#"{"profile":{},"ciphers":[],"userDecryption":{"masterPasswordUnlock":null}}"#)];
    for (n, (status, answer)) in answers.into_iter().enumerate() {
        let mut one = Try::opened(&format!("sync-wrong-{n}"));
        one.server.set(|s| {
            s.revision = 2;
            s.hook = Some(Box::new(move |_, url| url.contains("/sync").then(|| Ok((status, answer.into())))));
        });
        let told = one.ask(Ask::Sync);
        assert!(names(&told) == [NAME] && told.fail.is_some() && !wants_sign_in(&told), "{status} {answer}");
        one.again();
        assert!(names(&one.ask(Ask::Unlock(secret(PASSWORD)))) == [NAME], "{status} {answer}");
    }
}

#[test]
fn a_session_that_ended_keeps_the_copy_opening() {
    let mut one = Try::opened("ended");
    let device = one.copy().unwrap().session.unwrap().text().lines().next().unwrap().to_owned();
    one.server.set(|s| s.token = 99);
    let told = one.ask(Ask::Sync);
    assert!(wants_sign_in(&told) && names(&told) == [NAME] && told.fail.is_none());
    one.again();
    assert!(wants_sign_in(&one.ask(Ask::Unlock(secret(PASSWORD)))));
    one.forgets_requests();
    one.ask(Ask::Sync);
    assert!(one.server.paths().is_empty(), "nobody is asked with what doesn't go");
    // With the password again, and the second step if there is one. The PC is the same.
    one.server.set(|s| s.ways = r#""0":null"#);
    // (Meanwhile it is as open as it was; and left half way, it is so still.)
    let told = one.ask(Ask::Unlock(secret(PASSWORD)));
    assert!(told.stage == Stage::Needs(Step::Authenticator) && told.fail.is_none() && names(&told) == [NAME]);
    let told = one.ask(Ask::Leave);
    assert!(wants_sign_in(&told) && names(&told) == [NAME]);
    one.ask(Ask::Unlock(secret(PASSWORD)));
    let told = one.ask(Ask::Step(secret(CODE)));
    assert!(is_open(&told) && !wants_sign_in(&told));
    assert!(held(&one.server.0).asked.iter().filter_map(|(_, body)| body_has(body, "deviceIdentifier")).all(|d| d == device));
}

#[test]
fn signing_in_again_that_fails_leaves_it_open_as_it_was() {
    let mut one = Try::opened("again-wrong");
    one.server.set(|s| s.token = 99);
    one.ask(Ask::Sync);
    let told = one.ask(Ask::Unlock(secret("another")));
    assert!(wants_sign_in(&told) && names(&told) == [NAME] && told.fail == Some(Fail::Wrong));
    // (Nor does another account take its place.)
    one.vaults.ask(1, Ask::Connect { server: Server::Eu, email: EMAIL.into(), password: secret(PASSWORD) }, None, Instant::now());
    one.settles();
    assert!(is_open(&one.now()) && one.now().fail == Some(Fail::Address));
}

/// With the same key under it, and the server ends the session: the old password opens the copy, and the new one signs in.
#[test]
fn a_password_changed_elsewhere() {
    let mut one = Try::opened("changed");
    one.server.set(|s| (s.revision, s.account.password, s.token) = (2, "a new one", 99));
    assert!(wants_sign_in(&one.ask(Ask::Sync)));
    one.ask(Ask::Lock);
    assert!(wants_sign_in(&one.ask(Ask::Unlock(secret(PASSWORD)))));
    one.ask(Ask::Lock);
    let told = one.ask(Ask::Unlock(secret("a new one")));
    assert!(is_open(&told) && !wants_sign_in(&told));
    one.ask(Ask::Lock);
    is(&one.ask(Ask::Unlock(secret("a third"))), LOCKED, Some(Fail::Wrong));
    one.forgets_requests();
    is(&one.ask(Ask::Unlock(secret(PASSWORD))), LOCKED, Some(Fail::Wrong));
    assert!(one.server.paths().is_empty(), "while it is signed in, what is wrong isn't sent");
}

/// With another key: what is open is of before, and the new password is asked for.
#[test]
fn another_key_locks_it() {
    let mut one = Try::opened("rotated");
    one.ask(Ask::UseHello(true));
    one.server.set(|s| (s.revision, s.account) = (2, Account { password: "a new one", name: "Another", ..Account::new() }));
    is(&one.ask(Ask::Sync), LOCKED, None);
    assert!(held(&one.server.0).keys.is_empty() && one.copy().unwrap().hello.is_none());
    is(&one.ask(Ask::Unlock(secret(PASSWORD))), LOCKED, Some(Fail::Wrong));
    assert_eq!(names(&one.ask(Ask::Unlock(secret("a new one")))), ["Another"]);
}

// ---- Locking

const LOCKS: [Sign; 4] = [Sign::WindowsLocked, Sign::Sleep, Sign::SessionEnds, Sign::ProgramEnds];

/// Rule 9: at each request, whatever locks it. Nothing more is asked, nothing opens, nothing is written.
#[test]
fn locked_in_the_middle_of_connecting_nothing_opens() {
    for at in 1..=4 {
        for sign in LOCKS {
            let mut one = Try::new(&format!("middle-{at}-{sign:?}"));
            let watch = one.vaults.watch;
            one.server.set(|s| {
                s.hook = Some(Box::new(move |n, _| {
                    if n == at {
                        watch.hears(sign);
                    }
                    None
                }));
            });
            is(&one.connect(), Stage::Nothing, None);
            assert!(one.server.paths().len() == at && one.files().is_empty() && left(watch) == 0, "{sign:?} at {at}");
        }
    }
}

#[test]
fn locked_in_the_middle_of_a_second_step_or_a_sync_nothing_opens() {
    for at in 3..=5 {
        let mut one = Try::new(&format!("middle-step-{at}"));
        let watch = one.vaults.watch;
        one.server.set(|s| {
            s.ways = r#""0":null"#;
            s.hook = Some(Box::new(move |n, _| (n == at).then(|| watch.hears(Sign::Sleep)).and(None)));
        });
        one.connect();
        is(&one.ask(Ask::Step(secret(CODE))), Stage::Nothing, None);
        assert!(one.files().is_empty() && one.server.paths().len() == at);
    }
    for at in 1..=3 {
        let mut one = Try::opened(&format!("middle-sync-{at}"));
        let watch = one.vaults.watch;
        one.forgets_requests();
        one.server.set(|s| {
            s.revision = 2;
            s.hook = Some(Box::new(move |n, _| (n == at).then(|| watch.hears(Sign::Sleep)).and(None)));
        });
        is(&one.ask(Ask::Sync), LOCKED, None);
        assert_eq!(one.server.paths().len(), at);
        one.server.set(|s| s.hook = None);
        assert!(is_open(&one.ask(Ask::Unlock(secret(PASSWORD)))));
    }
}

/// Rule 8, wherever the worker is: it is still waiting for the server, or for Windows Hello, and has nothing left of the vault.
#[test]
fn a_worker_that_waits_keeps_nothing_of_what_was_locked() {
    // Asking what the password goes through, with the password; signing in, which has made the keys; and in a sync, with the vault open.
    for (name, at) in [("asking", 1), ("signing", 2), ("syncing", 7)] {
        for by_hand in [true, false] {
            let mut one = if at < 7 { Try::new(&format!("{name}-{by_hand}")) } else { Try::opened(&format!("{name}-{by_hand}")) };
            let names = one.now().held.map(|held| Arc::downgrade(&held));
            let (go, wait) = channel::<()>();
            let wait = Mutex::new(wait);
            one.server.set(|s| {
                s.revision = 2;
                s.hook = Some(Box::new(move |n, _| (n == at).then(|| held(&wait).recv_timeout(WAIT)).and(None)));
            });
            one.vaults.ask(1, if at < 7 { connect(PASSWORD) } else { Ask::Sync }, None, Instant::now());
            let end = Instant::now() + WAIT;
            while one.server.paths().len() < at {
                assert!(Instant::now() < end);
                std::thread::sleep(Duration::from_millis(1));
            }
            let turn = one.vaults.all[0].turn.clone();
            let has = || held(&turn.has).iter().filter(|one| one.strong_count() > 0).count();
            assert_eq!(has(), 1, "{name}");
            // (One more beside the worker's own, to look into.)
            let key = turn.key(7).unwrap();
            if by_hand {
                one.vaults.ask(1, Ask::Lock, None, Instant::now());
            } else {
                one.vaults.watch.hears(Sign::WindowsLocked);
                one.vaults.came(Instant::now());
            }
            assert!(turn.over() && has() == 0 && key.with(|_| ()).is_none() && names.is_none_or(|names| names.upgrade().is_none()), "{name}: the server hasn't answered yet");
            go.send(()).unwrap();
            drop(turn);
            one.settles();
            assert!(!is_open(&one.now()));
        }
    }
}

#[test]
fn locked_while_hello_is_being_set_up_it_is_not() {
    let mut one = Try::opened("hello-set-up");
    let watch = one.vaults.watch;
    one.server.set(|s| s.prompt = Some(Box::new(move || watch.hears(Sign::WindowsLocked))));
    is(&one.ask(Ask::UseHello(true)), LOCKED, None);
    assert!(one.copy().unwrap().hello.is_none());
}

/// The worker had finished, and the loop hadn't heard.
#[test]
fn an_answer_that_comes_after_the_lock_opens_nothing() {
    let mut one = Try::opened("late");
    one.ask(Ask::Lock);
    let waits = |one: &Try| {
        let end = Instant::now() + WAIT;
        while Arc::strong_count(&one.vaults.all[0].turn) > 2 || left(one.vaults.watch) == 0 {
            assert!(Instant::now() < end);
            std::thread::sleep(Duration::from_millis(1));
        }
    };
    one.vaults.ask(1, Ask::Unlock(secret(PASSWORD)), None, Instant::now());
    waits(&one);
    one.vaults.ask(1, Ask::Lock, None, Instant::now());
    is(&one.now(), LOCKED, None);
    one.settles();
    is(&one.now(), LOCKED, None);
    assert_eq!(left(one.vaults.watch), 0, "nor is it anywhere");

    one.vaults.ask(1, Ask::Unlock(secret(PASSWORD)), None, Instant::now());
    waits(&one);
    one.vaults.watch.hears(Sign::WindowsLocked);
    one.settles();
    is(&one.now(), LOCKED, None);
    // And with Windows locked, the right password opens nothing.
    is(&one.ask(Ask::Unlock(secret(PASSWORD))), LOCKED, None);
    one.vaults.watch.hears(Sign::WindowsUnlocked);
    assert!(is_open(&one.ask(Ask::Unlock(secret(PASSWORD)))));
}

/// Its copy was written, and the loop hadn't heard: it is there, and locked.
#[test]
fn locked_right_after_connecting_it_is_not_lost() {
    for by_hand in [true, false] {
        let mut one = Try::new(&format!("just-{by_hand}"));
        one.vaults.ask(1, connect(PASSWORD), None, Instant::now());
        let end = Instant::now() + WAIT;
        while Arc::strong_count(&one.vaults.all[0].turn) > 2 || one.copy().is_none() {
            assert!(Instant::now() < end);
            std::thread::sleep(Duration::from_millis(1));
        }
        if by_hand {
            one.vaults.ask(1, Ask::Lock, None, Instant::now());
        } else {
            one.vaults.watch.hears(Sign::Sleep);
        }
        one.settles();
        is(&one.now(), LOCKED, None);
        assert!(is_open(&one.ask(Ask::Unlock(secret(PASSWORD)))));
    }
}

/// Rule 8. Whoever shows it may still have it in the middle of a call of Windows': its keys are gone all the same.
#[test]
fn once_locked_there_is_nothing_of_it() {
    for sign in LOCKS {
        let mut one = Try::opened(&format!("nothing-{sign:?}"));
        let shown = one.now().held.unwrap();
        assert!(shown.open(0, Field::Password).is_some());
        one.vaults.watch.hears(sign);
        assert!(shown.open(0, Field::Password).is_none(), "before the loop turns");
        assert!(one.vaults.came(Instant::now()), "whoever shows it is told");
        is(&one.now(), LOCKED, None);
        let left = Arc::downgrade(&shown);
        drop(shown);
        assert!(left.upgrade().is_none());
        let vault = &one.vaults.all[0];
        assert!(vault.open.is_none() && vault.pending.is_none() && !vault.lock.is_open() && vault.lock.due().is_none());
    }
}

/// Rule 9, with its time; and at rest there is no timer.
#[test]
fn it_locks_after_its_time_with_one_timer() {
    let mut one = Try::new("time");
    assert!(one.vaults.timer == 0 && one.vaults.due().is_none());
    one.connect();
    let (timer, due) = (one.vaults.timer, one.vaults.due().unwrap());
    assert!(timer != 0 && !one.vaults.rings(timer + 1));
    // A use puts it off, with the same timer: it finds nothing to lock, and is set again.
    let later = due - Duration::from_secs(60);
    one.vaults.used(1, later);
    assert!(one.vaults.timer == timer && one.vaults.rings(timer));
    one.vaults.came(due);
    assert!(is_open(&one.now()) && one.vaults.timer != 0);
    assert!(one.vaults.came(later + Duration::from_secs(60 * 60)));
    is(&one.now(), LOCKED, None);
    assert!(one.vaults.timer == 0 && one.vaults.due().is_none());
    // Another time, of one that is open: from its last use.
    one.ask(Ask::Unlock(secret(PASSWORD)));
    one.vaults.choose(After::Minutes5, Instant::now() + Duration::from_secs(6 * 60));
    is(&one.now(), LOCKED, None);
}

// ---- Windows Hello

#[test]
fn windows_hello_opens_it_once_the_user_wants() {
    let mut one = Try::opened("hello");
    one.ask(Ask::UseHello(true));
    is(&one.ask(Ask::Lock), Stage::Locked { hello: true }, None);
    one.again();
    is(&one.now(), Stage::Locked { hello: true }, None);
    assert_eq!(names(&one.ask(Ask::Hello)), [NAME]);
    // Without a click nobody is asked.
    one.ask(Ask::Lock);
    one.vaults.ask(1, Ask::Hello, None, Instant::now());
    is(&one.now(), Stage::Locked { hello: true }, Some(Fail::Hello));
    // And no more.
    one.ask(Ask::Unlock(secret(PASSWORD)));
    one.ask(Ask::UseHello(false));
    assert!(held(&one.server.0).keys.is_empty() && one.copy().unwrap().hello.is_none());
    is(&one.ask(Ask::Lock), LOCKED, None);
    is(&one.ask(Ask::Hello), LOCKED, None);
}

#[test]
fn hello_is_offered_only_after_the_master_password() {
    let mut one = Try::opened("hello-known");
    one.ask(Ask::UseHello(true));
    one.ask(Ask::Lock);
    one.ask(Ask::Hello);
    one.ask(Ask::UseHello(false));
    assert_eq!(one.ask(Ask::UseHello(true)).fail, Some(Fail::Hello));
    assert!(one.ask(Ask::Check(secret(PASSWORD))).checked);
    let told = one.ask(Ask::UseHello(true));
    assert!(told.fail.is_none() && !told.checked && one.copy().unwrap().hello.is_some());
}

#[test]
fn hello_that_says_no() {
    let mut one = Try::opened("hello-no");
    one.server.set(|s| s.refuses = Some(Refused::Closed));
    let told = one.ask(Ask::UseHello(true));
    assert!(is_open(&told) && told.fail == Some(Fail::Hello) && one.copy().unwrap().hello.is_none());
    one.server.set(|s| s.refuses = None);
    one.ask(Ask::UseHello(true));
    one.ask(Ask::Lock);
    one.server.set(|s| s.refuses = Some(Refused::Closed));
    is(&one.ask(Ask::Hello), Stage::Locked { hello: true }, Some(Fail::Hello));
    // Its PIN was reset: it won't open ever again, and the password does.
    one.server.set(|s| s.refuses = Some(Refused::Gone));
    is(&one.ask(Ask::Hello), LOCKED, Some(Fail::Hello));
    assert!(one.copy().unwrap().hello.is_none());
    assert!(is_open(&one.ask(Ask::Unlock(secret(PASSWORD)))));
}

#[test]
fn locked_with_hellos_prompt_up_it_does_not_open() {
    let mut one = Try::opened("hello-away");
    one.ask(Ask::UseHello(true));
    one.ask(Ask::Lock);
    let watch = one.vaults.watch;
    one.server.set(|s| s.prompt = Some(Box::new(move || watch.hears(Sign::WindowsLocked))));
    is(&one.ask(Ask::Hello), Stage::Locked { hello: true }, None);
    assert_eq!(left(watch), 0);
}

// ---- The rest

#[test]
fn the_password_is_asked_once_more() {
    let mut one = Try::opened("check");
    assert!(one.ask(Ask::Check(secret(PASSWORD))).checked);
    let told = one.ask(Ask::Check(secret("another")));
    assert!(!told.checked && told.fail == Some(Fail::Wrong) && is_open(&told));
}

/// One entry's was still being looked at when another's was given: only the last one counts, whichever ends first.
#[test]
fn of_two_checks_the_last_one_counts() {
    let mut one = Try::opened("checks");
    for _ in 0..5 {
        let alone = held(&one.vaults.watch.disk);
        for password in [PASSWORD, "another"] {
            one.vaults.ask(1, Ask::Check(secret(password)), None, Instant::now());
        }
        drop(alone);
        let end = Instant::now() + WAIT;
        while one.vaults.all[0].checks {
            assert!(Instant::now() < end);
            one.vaults.came(Instant::now());
            assert!(!one.now().checked);
        }
        assert!(!one.now().checked && one.now().fail == Some(Fail::Wrong));
        one.settles();
        assert!(!one.now().checked);
    }
}

#[test]
fn two_at_once() {
    let mut one = Try::opened("two");
    // The first is slow in being brought, and the other opens meanwhile.
    let (go, wait) = channel::<()>();
    let wait = Mutex::new(wait);
    one.server.set(|s| s.hook = Some(Box::new(move |n, _| (n == 5).then(|| held(&wait).recv_timeout(WAIT)).and(None))));
    one.vaults.ask(1, Ask::Sync, None, Instant::now());
    let end = Instant::now() + WAIT;
    while one.server.paths().len() < 5 {
        assert!(Instant::now() < end);
        std::thread::sleep(Duration::from_millis(1));
    }
    let other = Ask::Connect { server: Server::Eu, email: EMAIL.into(), password: secret(PASSWORD) };
    one.vaults.ask(77, other, None, Instant::now());
    while !one.vaults.told().get(1).is_some_and(is_open) {
        assert!(Instant::now() < end);
        one.vaults.came(Instant::now());
        std::thread::sleep(Duration::from_millis(1));
    }
    go.send(()).unwrap();
    one.settles();
    let told = one.vaults.told();
    assert!(told.iter().all(is_open) && told.iter().map(|t| (t.id, &*t.name)).eq([(1, "Bitwarden"), (2, "Bitwarden 2")]));
    // Each locks by itself, and all with Windows.
    one.ask_of(2, Ask::Lock);
    assert!(is_open(&one.vaults.told()[0]) && one.vaults.told()[1].stage == LOCKED);
    one.ask_of(2, Ask::Unlock(secret(PASSWORD)));
    one.vaults.watch.hears(Sign::WindowsLocked);
    one.settles();
    assert!(one.vaults.told().iter().all(|t| t.stage == LOCKED && t.held.is_none()));
}

/// It would have no numbers to compare with (rule 7).
#[test]
fn an_account_that_is_here_is_not_connected_again() {
    let mut one = Try::opened("twice");
    one.forgets_requests();
    one.ask_of(77, connect(PASSWORD));
    let told = one.vaults.told();
    assert!(is_open(&told[0]) && told[1].fail == Some(Fail::Here));
    assert!(one.server.paths().is_empty(), "nobody is asked anything");
    one.ask_of(1, Ask::Forget);
    assert!(is_open(&one.connect()), "forgotten, it can be");
}

/// Rule 9: while Windows doesn't say when it locks, nothing opens in any way; and once it does, all do.
#[test]
fn nothing_opens_that_would_not_be_locked() {
    let mut one = Try::new("deaf");
    one.server.set(|s| s.deaf = true);
    is(&one.connect(), Stage::Nothing, Some(Fail::Unheard));
    assert!(one.server.paths().is_empty() && one.files().is_empty());
    one.server.set(|s| s.deaf = false);
    assert!(is_open(&one.connect()));
    one.ask(Ask::UseHello(true));
    one.ask(Ask::Lock);
    one.server.set(|s| s.deaf = true);
    is(&one.ask(Ask::Unlock(secret(PASSWORD))), Stage::Locked { hello: true }, Some(Fail::Unheard));
    is(&one.ask(Ask::Hello), Stage::Locked { hello: true }, Some(Fail::Unheard));
    one.server.set(|s| s.deaf = false);
    assert!(is_open(&one.ask(Ask::Hello)));
}

#[test]
fn forgotten_nothing_is_left() {
    let mut one = Try::opened("forget");
    one.ask(Ask::UseHello(true));
    is(&one.ask(Ask::Forget), Stage::Nothing, None);
    assert!(one.files().is_empty() && held(&one.server.0).keys.is_empty() && one.vaults.all.is_empty());
    one.again();
    is(&one.now(), Stage::Nothing, None);
}

/// While it was being brought: who is late doesn't write it again.
#[test]
fn forgotten_in_the_middle_of_a_sync_nothing_is_left() {
    let mut one = Try::opened("forget-middle");
    let (go, wait) = channel::<()>();
    let wait = Mutex::new(wait);
    one.forgets_requests();
    one.server.set(|s| {
        s.revision = 2;
        s.hook = Some(Box::new(move |n, _| (n == 3).then(|| held(&wait).recv_timeout(WAIT)).and(None)));
    });
    one.vaults.ask(1, Ask::Sync, None, Instant::now());
    let end = Instant::now() + WAIT;
    while one.server.paths().len() < 3 {
        assert!(Instant::now() < end);
        std::thread::sleep(Duration::from_millis(1));
    }
    let late = Arc::downgrade(&one.vaults.all[0].turn);
    one.vaults.ask(1, Ask::Forget, None, Instant::now());
    one.settles();
    go.send(()).unwrap();
    while late.strong_count() > 0 {
        assert!(Instant::now() < end);
        one.vaults.came(Instant::now());
        std::thread::sleep(Duration::from_millis(1));
    }
    is(&one.now(), Stage::Nothing, None);
    assert!(one.files().is_empty());
}

#[test]
fn a_copy_that_does_not_open_is_set_aside_and_told() {
    let mut one = Try::opened("broken");
    std::fs::write(one.data.join("vault").join("1").join("vault"), b"nonsense").unwrap();
    one.again();
    is(&one.now(), Stage::Nothing, Some(Fail::Broken));
    assert!(is_open(&one.connect()) && one.data.join("vault").join("1").join("vault.1.bad").exists());
}

/// Rule 17.
#[test]
fn a_trial_has_none_and_asks_nobody() {
    let one = Try::opened("trial");
    for flag in ["--trial", "--fake-vault"] {
        let mut trial = Vaults::watch(Real::of([flag]), &one.data, After::Hour, || {});
        assert!(trial.told().len() == 1 && trial.told()[0].stage == Stage::Nothing, "the one there is isn't seen");
        for ask in [connect(PASSWORD), Ask::Unlock(secret(PASSWORD)), Ask::Hello, Ask::Forget] {
            trial.ask(1, ask, Some(Click::now(0)), Instant::now());
        }
        assert!(trial.told()[0].fail == Some(Fail::Offline) && Arc::strong_count(&trial.all[0].turn) == 1);
    }
    assert!(one.copy().is_some());
}

/// Rules 4 and 16: there is nothing here that prints, and what holds a secret couldn't be.
#[test]
fn nothing_here_is_ever_printed() {
    for (name, text) in [("vaults", include_str!("../vaults.rs")), ("work", include_str!("work.rs")), ("door", include_str!("../../../../crates/core/src/vault/door.rs")), ("draft", include_str!("../../../../crates/core/src/vault/draft.rs").split("#[cfg(test)]").next().unwrap()), ("write", include_str!("../../../../crates/core/src/vault/write.rs")), ("item", include_str!("../../../../crates/core/src/vault/item.rs").split("#[cfg(test)]").next().unwrap()), ("bitwarden", include_str!("../../../../crates/core/src/vault/bitwarden.rs").split("#[cfg(test)]").next().unwrap()), ("carrier", include_str!("../../../../crates/platform/src/net/vaults.rs"))] {
        for word in ["print!", "println!", "eprint", "dbg!", "panic!", ".unwrap()", ".expect(", "unreachable!"] {
            assert!(!text.contains(word), "{word} in {name}");
        }
    }
    trait Printed<How> {
        fn f() {}
    }
    struct Debugs;
    impl<T> Printed<()> for T {}
    impl<T: std::fmt::Debug> Printed<Debugs> for T {}
    macro_rules! none { ($($what:ty),*) => { $(<$what as Printed<_>>::f();)* } }
    none!(Said, Pending, Open, Vault, Told, Ask, Request, door::Session, door::Tokens, door::Entry, door::Want<'static>, vault_file::Kept);
}
