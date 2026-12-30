//! Through the user's company, with servers of both kinds and a browser that are made up: it comes to a port of this PC, and nothing goes out of it.
use super::*;
use lumbak_core::vault::company::WAITS as LONG;
use lumbak_platform::cng::sha256;
use std::io::{Read, Write as _};
use std::net::{Ipv4Addr, TcpStream};

const HOST: &str = "home.example:8443";
const GIVEN: &str = "a-code/1";

/// What the made-up browser does once it has the page.
#[derive(Clone, Copy, PartialEq)]
pub enum Browser {
    SignsIn,
    Refused,
    /// It is closed, or somebody is still writing.
    Nothing,
}

/// How the company's way is on that server.
#[derive(Clone)]
pub struct Way {
    /// The server knows the domain; else it says the same to everybody, or nothing at all.
    pub sure: bool,
    /// As each of the two kinds says that a password isn't enough. None: it is.
    pub refuses: Option<&'static str>,
    pub browser: Browser,
    /// Who signs in there.
    pub who: &'static str,
    /// What opens what they have.
    pub options: &'static str,
    pub ports: bool,
    /// The pages that were opened, with the challenge of the last one.
    pub pages: Vec<String>,
}

pub const REFUSED: &str = r#"{"error":"invalid_grant","error_description":"Sso authentication is required.","SsoOrganizationIdentifier":"guild"}"#;
const REFUSED_TOO: &str = r#"{"error":"","error_description":"","ErrorModel":{"Message":"SSO sign-in is required","Object":"error"}}"#;

impl Way {
    pub fn new() -> Way {
        Way { sure: true, refuses: Some(REFUSED), browser: Browser::SignsIn, who: "Octavia@Example.com", options: r#"{"HasMasterPassword":true,"TrustedDeviceOption":{}}"#, ports: true, pages: Vec::new() }
    }

    pub fn access(&self) -> String {
        let claims = base64(format!(r#"{{"sub":"1","email":"{}"}}"#, self.who).as_bytes());
        format!("e30.{}.signed", claims.trim_end_matches('=').replace('+', "-").replace('/', "_"))
    }
}

/// What an address, or a form, says of that.
fn says(of: &str, name: &str) -> Option<String> {
    let value = of.split(['&', '?']).find_map(|pair| pair.strip_prefix(name)?.strip_prefix('='))?;
    Some(value.replace("%3A", ":").replace("%2F", "/").replace("%40", "@"))
}

impl State {
    /// What is of the company's way, answered.
    pub(super) fn through(&mut self, url: &str, body: &str) -> Option<(u32, String)> {
        if url.ends_with("/organizations/domain/sso/verified") {
            assert_eq!(body, format!(r#"{{"email":"{EMAIL}"}}"#));
            let one = |of: &str| format!(r#"{{"object":"list","data":[{{"organizationName":"Keepers Guild","organizationIdentifier":"{of}","domainName":"example.com"}}]}}"#);
            return Some(match &self.company {
                Some(of) if of.sure => (200, one("guild")),
                Some(_) => (200, one("00000000-01DC-01DC-01DC-000000000000")),
                None => (404, String::new()),
            });
        }
        let of = self.company.as_ref().filter(|_| url.ends_with("/connect/token"))?;
        match &*says(body, "grant_type")? {
            "password" => of.refuses.map(|said| (400, said.into())),
            "refresh_token" if says(body, "refresh_token") == Some(format!("refresh-{}", self.token)) => {
                self.token += 1;
                Some((200, format!(r#"{{"access_token":"{}","refresh_token":"refresh-{}"}}"#, of.access(), self.token)))
            }
            "client_credentials" => Some((200, format!(r#"{{"access_token":"{}"}}"#, of.access()))),
            "authorization_code" => {
                let page = of.pages.last().unwrap();
                let hash = base64(&sha256(says(body, "code_verifier").unwrap().as_bytes()).unwrap()).trim_end_matches('=').replace('+', "-").replace('/', "_");
                assert!(says(page, "codeChallenge").unwrap() == hash && says(body, "redirect_uri") == says(page, "redirectUri") && says(body, "code").as_deref() == Some(GIVEN));
                let code = says(body, "twoFactorToken");
                Some(match code.as_deref() {
                    None if !self.ways.is_empty() => (400, format!(r#"{{"error":"invalid_grant","error_description":"Two factor required.","TwoFactorProviders2":{{{}}}}}"#, self.ways)),
                    Some(code) if code != CODE => (400, r#"{"error":"invalid_grant","ErrorModel":{"Message":"Two-step token is invalid. Try again."}}"#.into()),
                    _ => (200, format!(r#"{{"access_token":"{}","refresh_token":"refresh-{}","UserDecryptionOptions":{}}}"#, of.access(), self.token, of.options)),
                })
            }
            _ => None,
        }
    }
}

impl Made {
    pub(super) fn browser(&self, page: &str) {
        let mut state = held(&self.0);
        let of = state.company.as_mut().unwrap();
        of.pages.push(page.into());
        let port = says(page, "redirectUri").unwrap().strip_prefix("http://localhost:").unwrap().parse().unwrap();
        let state = says(page, "state").unwrap();
        let asks = match of.browser {
            Browser::SignsIn => format!("/?code={GIVEN}&state={state}_identifier=guild"),
            Browser::Refused => format!("/?error=access_denied&state={state}"),
            Browser::Nothing => return,
        };
        std::thread::spawn(move || _ = goes(port, &asks));
    }
}

/// None: nobody is there.
fn goes(port: u16, asks: &str) -> Option<String> {
    let mut line = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).ok()?;
    line.write_all(format!("GET {asks} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes()).ok()?;
    let mut said = String::new();
    line.read_to_string(&mut said).ok()?;
    Some(said)
}

impl Try {
    fn with(name: &str, way: Way) -> Try {
        let one = Try::new(name);
        one.server.set(|s| s.company = Some(way));
        one
    }

    fn way(&self, change: impl FnOnce(&mut Way)) {
        self.server.set(|s| change(s.company.as_mut().unwrap()));
    }

    /// Asked, and up to there: whoever is in the browser isn't waited for.
    fn until(&mut self, what: Ask, stage: Stage) {
        let (id, end) = (self.now().id, Instant::now() + WAIT);
        self.vaults.ask(id, what, None, Instant::now());
        while self.now().stage != stage {
            assert!(Instant::now() < end, "it is at {:?}", self.now().stage);
            self.vaults.came(Instant::now());
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn port(&self) -> u16 {
        let page = held(&self.server.0).company.as_ref().unwrap().pages.last().unwrap().clone();
        says(&page, "redirectUri").unwrap().rsplit(':').next().unwrap().parse().unwrap()
    }

    /// Nobody listens there any more, a moment after.
    fn is_shut(&self, port: u16) {
        let end = Instant::now() + WAIT;
        while goes(port, "/").is_some() {
            assert!(Instant::now() < end, "it still listens");
        }
    }
}

fn look(server: Server) -> Ask {
    Ask::Look { server, email: EMAIL.into() }
}
fn company(server: Server) -> Ask {
    Ask::Company(Some((server, EMAIL.into())))
}
const MASTER: Stage = Stage::Needs(Step::Master);

/// The whole of it on both kinds of server: one says by the address that its people come in so, and of the other the user says it.
#[test]
fn it_goes_through_the_company_and_then_the_master_password_opens_it() {
    for (name, server, sure, refuses, base, page) in [
        ("company-one", Server::Com, true, REFUSED, "https://{}.bitwarden.com/", "https://vault.bitwarden.com/#/sso?clientId=cli&"),
        ("company-two", Server::Own(HOST.into()), false, REFUSED_TOO, "https://home.example:8443/", "https://home.example:8443/#/sso?clientId=cli&"),
    ] {
        let mut one = Try::with(name, Way { sure, refuses: Some(refuses), ..Way::new() });
        let told = one.ask(look(server.clone()));
        if !sure {
            is(&told, Stage::Nothing, None);
            // A password is refused, and it says what does.
            let told = one.ask(Ask::Connect { server: server.clone(), email: EMAIL.into(), password: secret(PASSWORD) });
            is(&told, Stage::Nothing, Some(Fail::Company));
            one.ask(company(server.clone()));
        }
        let told = one.now();
        is(&told, MASTER, None);
        assert!(told.company && Holds::told(&one.vaults)[0].id == 0);
        let pages = held(&one.server.0).company.as_ref().unwrap().pages.clone();
        assert!(pages.len() == 1 && pages[0].starts_with(page) && says(&pages[0], "email").as_deref() == Some(EMAIL) && says(&pages[0], "identifier").is_some());
        // It only opens what is here already: nothing is asked, whether it is that one or not.
        one.forgets_requests();
        is(&one.ask(Ask::Step(secret("another"))), MASTER, Some(Fail::Wrong));
        let told = one.ask(Ask::Step(secret(PASSWORD)));
        assert!(is_open(&told) && !wants_sign_in(&told) && told.fail.is_none() && told.company && names(&told) == [NAME]);
        assert!(one.server.paths().is_empty());
        // It goes on being signed in, with another token each time.
        one.server.set(|s| s.revision += 1);
        assert!(!wants_sign_in(&one.ask(Ask::Sync)) && !wants_sign_in(&one.ask(Ask::Sync)));
        // The session is over: what is here goes on opening, and it is through the page that it is signed in to again. No password is needed for what is open.
        one.server.set(|s| s.token += 1);
        assert!(wants_sign_in(&one.ask(Ask::Sync)));
        one.again();
        assert!(one.now().company);
        assert!(wants_sign_in(&one.ask(Ask::Unlock(secret(PASSWORD)))));
        let told = one.ask(Ask::Company(None));
        assert!(is_open(&told) && !wants_sign_in(&told) && told.fail.is_none());
        one.again();
        assert!(!wants_sign_in(&one.ask(Ask::Unlock(secret(PASSWORD)))) && one.now().company);
        // All of it was with its own server, and nothing of the password but what that one refused.
        let hash = held(&one.server.0).account.hash();
        for (url, body) in &held(&one.server.0).asked {
            assert!(url.starts_with(&base.replace("{}", "api")) || url.starts_with(&base.replace("{}", "identity")), "{url}");
            assert!(!body.contains(&hash[..20].replace('+', "%2B").replace('/', "%2F")) && !body.contains("a%20made"));
        }
    }
}

#[test]
fn a_password_that_is_refused_says_which_way_it_is() {
    for refuses in [REFUSED, REFUSED_TOO] {
        let mut one = Try::with("company-refused", Way { refuses: Some(refuses), ..Way::new() });
        is(&one.connect(), Stage::Nothing, Some(Fail::Company));
        one.ask(company(Server::Com));
        assert!(is_open(&one.ask(Ask::Step(secret(PASSWORD)))));
    }
    // One of before, whose server only takes that now. Locked, its password still opens what is here; and changed elsewhere, it is through the company too.
    let mut one = Try::opened("company-since");
    one.server.set(|s| (s.company, s.token) = (Some(Way::new()), 5));
    assert!(wants_sign_in(&one.ask(Ask::Sync)));
    let told = one.ask(Ask::Unlock(secret(PASSWORD)));
    assert!(is_open(&told) && told.fail == Some(Fail::Company));
    assert!(!wants_sign_in(&one.ask(Ask::Company(None))) && one.now().company);
    one.server.set(|s| (s.account.password, s.token) = ("a new one", 9));
    one.ask(Ask::Sync);
    one.ask(Ask::Lock);
    one.forgets_requests();
    is(&one.ask(Ask::Unlock(secret("a new one"))), LOCKED, Some(Fail::Wrong));
    assert!(one.server.paths().is_empty(), "a password of theirs goes nowhere");
    is(&one.ask(Ask::Company(None)), MASTER, None);
    assert!(is_open(&one.ask(Ask::Step(secret("a new one")))));
}

#[test]
fn a_second_step_comes_after_the_browser() {
    let mut one = Try::with("company-step", Way::new());
    one.server.set(|s| s.ways = r#""0":null"#);
    is(&one.ask(look(Server::Com)), Stage::Needs(Step::Authenticator), None);
    is(&one.ask(Ask::Step(secret("000000"))), Stage::Needs(Step::Authenticator), Some(Fail::Wrong));
    is(&one.ask(Ask::Step(secret(CODE))), MASTER, None);
    assert!(is_open(&one.ask(Ask::Step(secret(PASSWORD)))));
    // Too long went by for what the browser gave: it isn't that the code is wrong.
    let mut one = Try::with("company-spent", Way::new());
    one.server.set(|s| s.ways = r#""0":null"#);
    one.ask(look(Server::Com));
    one.server.set(|s| s.hook = Some(Box::new(|_, url| url.ends_with("/token").then(|| Ok((400, r#"{"error":"invalid_grant"}"#.into()))))));
    is(&one.ask(Ask::Step(secret(CODE))), Stage::Nothing, Some(Fail::Denied));
    // Of a mail nobody knows who asks for it: the API key does in its place, and the master password after it.
    let mut one = Try::with("company-mail", Way::new());
    one.server.set(|s| s.ways = r#""1":{"Email":"o***"}"#);
    is(&one.ask(look(Server::Com)), Stage::Needs(Step::NotHere), None);
    is(&one.ask(Ask::ApiKey { id: "user.made-up".into(), secret: secret("api-key") }), MASTER, None);
    assert!(is_open(&one.ask(Ask::Step(secret(PASSWORD)))));
}

#[test]
fn what_does_not_go_says_why_and_leaves_nothing() {
    let none = r#"{"HasMasterPassword":false,"#;
    let options = |rest: &str| -> &'static str { Box::leak(format!("{none}{rest}}}").into_boxed_str()) };
    for (n, (way, fail)) in [
        (Way { who: "sam@example.com", ..Way::new() }, Fail::Other),
        (Way { browser: Browser::Refused, ..Way::new() }, Fail::Denied),
        (Way { options: options(r#""TrustedDeviceOption":{"HasAdminApproval":true}"#), ..Way::new() }, Fail::Devices),
        (Way { options: options(r#""KeyConnectorOption":{"KeyConnectorUrl":"https://x"}"#), ..Way::new() }, Fail::Connector),
        (Way { options: options(r#""TrustedDeviceOption":null"#), ..Way::new() }, Fail::NoPassword),
        (Way { ports: false, ..Way::new() }, Fail::Ports),
    ].into_iter().enumerate() {
        let mut one = Try::with(&format!("company-no-{n}"), way);
        is(&one.ask(look(Server::Com)), Stage::Nothing, Some(fail));
        assert!(one.copy().is_none() && one.vaults.all[0].pending.is_none() && left(one.vaults.watch) == 0);
        // And it goes at the next try.
        one.way(|way| *way = Way::new());
        is(&one.ask(look(Server::Com)), MASTER, None);
    }
    // The vault turns out to be somebody else's.
    let mut one = Try::with("company-no-vault", Way::new());
    one.server.set(|s| s.hook = Some(Box::new(|_, url| url.contains("/sync").then(|| Ok((200, r#"{"profile":{"email":"sam@example.com"}}"#.into()))))));
    is(&one.ask(look(Server::Com)), Stage::Nothing, Some(Fail::Other));
    // With no network there is nothing to say of how they come in.
    let mut one = Try::with("company-no-net", Way::new());
    one.server.set(|s| s.hook = Some(Box::new(|_, _| Some(Err(Fail::Offline)))));
    is(&one.ask(look(Server::Com)), Stage::Nothing, Some(Fail::Offline));
}

/// Its server went away right after letting them in: it is brought when the password is written.
#[test]
fn what_could_not_be_brought_is_brought_later() {
    let mut one = Try::with("company-later", Way::new());
    one.server.set(|s| s.hook = Some(Box::new(|_, url| (!url.contains("identity") && !url.contains("verified")).then_some(Err(Fail::Offline)))));
    is(&one.ask(look(Server::Com)), MASTER, None);
    is(&one.ask(Ask::Step(secret(PASSWORD))), MASTER, Some(Fail::Offline));
    one.server.set(|s| s.hook = Some(Box::new(|_, _| None)));
    assert!(is_open(&one.ask(Ask::Step(secret(PASSWORD)))));
}

/// Rule 7 holds: numbers that got worse are for the user to say.
#[test]
fn an_account_that_got_weaker_is_asked_about_here_too() {
    let mut one = Try::with("company-weaker", Way::new());
    one.ask(look(Server::Com));
    assert!(is_open(&one.ask(Ask::Step(secret(PASSWORD)))));
    one.server.set(|s| (s.account.rounds, s.token) = (5_500, 5));
    one.ask(Ask::Sync);
    one.ask(Ask::Lock);
    is(&one.ask(Ask::Company(None)), MASTER, None);
    is(&one.ask(Ask::Step(secret(PASSWORD))), MASTER, Some(Fail::Weaker));
    assert!(is_open(&one.ask(Ask::Weaker(secret(PASSWORD)))));
}

#[test]
fn nobody_waits_for_the_browser_once_it_is_left() {
    let mut one = Try::with("company-left", Way { browser: Browser::Nothing, ..Way::new() });
    one.until(look(Server::Com), Stage::Browser);
    // The page once more is the same one.
    one.vaults.ask(1, Ask::Page, None, Instant::now());
    let pages = held(&one.server.0).company.as_ref().unwrap().pages.clone();
    assert!(pages.len() == 2 && pages[0] == pages[1] && one.now().stage == Stage::Browser && one.vaults.due().is_some());
    let port = one.port();
    assert!(goes(port, "/?code=a&state=other").is_some_and(|said| said.starts_with("HTTP/1.1 404")));
    // Cancelled: the port is shut, and nothing is left.
    one.ask(Ask::Lock);
    assert!(one.vaults.all.is_empty() && one.vaults.due().is_none());
    one.is_shut(port);
    // Windows locks.
    one.until(look(Server::Com), Stage::Browser);
    let port = one.port();
    one.vaults.watch.hears(Sign::WindowsLocked);
    one.settles();
    assert!(one.vaults.all.is_empty());
    one.is_shut(port);
    one.vaults.watch.hears(Sign::WindowsUnlocked);
    // Its time goes by.
    one.until(look(Server::Com), Stage::Browser);
    let port = one.port();
    assert!(!one.vaults.came(Instant::now() + Duration::from_secs(LONG - 5)));
    assert!(one.vaults.came(Instant::now() + Duration::from_secs(LONG + 1)));
    is(&one.now(), Stage::Nothing, Some(Fail::Late));
    one.is_shut(port);
}

/// The steps after the browser have their time too, and so has a second step after a password.
#[test]
fn a_step_is_waited_for_so_long_and_no_longer() {
    let mut one = Try::with("company-step-late", Way::new());
    is(&one.ask(look(Server::Com)), MASTER, None);
    assert!(left(one.vaults.watch) > 0 && one.vaults.came(Instant::now() + Duration::from_secs(LONG + 1)));
    is(&one.now(), Stage::Nothing, Some(Fail::Late));
    assert_eq!(left(one.vaults.watch), 0);
    let mut one = Try::new("step-late");
    one.server.set(|s| s.ways = r#""0":null"#);
    one.connect();
    assert!(one.vaults.came(Instant::now() + Duration::from_secs(LONG + 1)) && one.now().fail == Some(Fail::Late));
    // And locked meanwhile, nothing of who was signing in is left.
    let mut one = Try::with("company-step-locks", Way::new());
    one.ask(look(Server::Com));
    one.vaults.watch.hears(Sign::Sleep);
    assert_eq!(left(one.vaults.watch), 0);
    one.settles();
    assert!(one.vaults.all.is_empty() && one.copy().is_none());
}

/// One that is open goes on being so while its user is in the browser, and if they leave it.
#[test]
fn what_is_open_stays_so_while_it_is_signed_in_to_again() {
    let mut one = Try::with("company-open", Way::new());
    one.ask(look(Server::Com));
    one.ask(Ask::Step(secret(PASSWORD)));
    one.server.set(|s| s.token += 1);
    one.ask(Ask::Sync);
    one.way(|way| way.browser = Browser::Nothing);
    one.until(Ask::Company(None), Stage::Browser);
    let port = one.port();
    assert!(names(&one.now()) == [NAME]);
    let told = one.ask(Ask::Leave);
    assert!(wants_sign_in(&told) && names(&told) == [NAME] && told.fail.is_none());
    one.is_shut(port);
    // Another account isn't brought into it.
    one.way(|way| (way.browser, way.who) = (Browser::SignsIn, "sam@example.com"));
    let told = one.ask(Ask::Company(None));
    assert!(wants_sign_in(&told) && names(&told) == [NAME] && told.fail == Some(Fail::Other));
}
