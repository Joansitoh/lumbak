use super::*;
use crate::vault::Kind;
use crate::vault::company::Trip;
use crate::vault::draft::Draft;

const EMAIL: &str = "octavia@example.com";

fn secret(text: &str) -> Secret {
    Secret::new(text.into())
}
fn raw(text: &str) -> Raw {
    Raw::new(text.into())
}

/// One of each there is. (Another doesn't compile here until somebody has looked at what it sends, and where.)
fn each(does: impl Fn(&str, Want)) {
    let (hash, code, token) = (secret("aGFzaA=="), secret(" 123 456"), secret("zz9"));
    let (id, key) = (secret("user.1"), secret("k&y=%"));
    let trip = Trip::new(8065, |out| { out.fill(0); true }).unwrap_or_else(|| panic!());
    let company = |second: Option<Step>| Want::Company { trip: &trip, code: &token, device: "d-1", second: second.map(|step| (step, &code)) };
    let second = |step| Want::Password { email: EMAIL, hash: &hash, device: "d-1", second: Some((step, &code)) };
    let all = [
        ("prelogin", Want::Prelogin { email: EMAIL, old: false }),
        ("prelogin, old", Want::Prelogin { email: EMAIL, old: true }),
        ("password", Want::Password { email: EMAIL, hash: &hash, device: "d-1", second: None }),
        ("authenticator", second(Step::Authenticator)),
        ("mail", second(Step::Mail)),
        ("yubikey", second(Step::YubiKey)),
        ("new device", second(Step::NewDevice)),
        ("domains", Want::Domains { email: EMAIL }),
        ("company", company(None)),
        ("company, authenticator", company(Some(Step::Authenticator))),
        ("company, yubikey", company(Some(Step::YubiKey))),
        ("api key", Want::ApiKey { id: &id, secret: &key, device: "d-1" }),
        ("refresh", Want::Refresh { token: &token }),
        ("revision", Want::Revision { access: &token }),
        ("sync", Want::Sync { access: &token }),
        ("item", Want::Item { access: &token, id: &one() }),
    ];
    for (name, want) in all {
        match want {
            Want::Prelogin { .. } | Want::Password { .. } | Want::Domains { .. } | Want::Company { .. } | Want::ApiKey { .. } | Want::Refresh { .. } | Want::Revision { .. } | Want::Sync { .. } | Want::Item { .. } => does(name, want),
            Want::Write { .. } => unreachable!(),
        }
    }
    let sent = Sent::nothing();
    for (name, write) in writes() {
        match write {
            Write::Save(_) | Write::Favourite { .. } | Write::Move { .. } | Write::Trash(_) | Write::Restore(_) | Write::NewFolder(_) | Write::NameFolder(..) | Write::DropFolder(_) => does(name, Want::Write { access: &token, write: &write, sent: &sent }),
        }
    }
}

const ONE: &str = "0a1b2c3d-1111-4222-8333-444455556666";
fn one() -> Id {
    Id::of(ONE).unwrap()
}

fn writes() -> Vec<(&'static str, Write)> {
    let draft = |id| Draft::new(Kind::Login, true).unwrap_or_else(|| panic!()).begun(id, String::new());
    vec![
        ("create", Write::Save(draft(None))),
        ("save", Write::Save(draft(Some(one())))),
        ("favourite", Write::Favourite { id: one(), yes: true }),
        ("move", Write::Move { id: one(), to: None }),
        ("trash", Write::Trash(one())),
        ("restore", Write::Restore(one())),
        ("new folder", Write::NewFolder(secret("a"))),
        ("name folder", Write::NameFolder(one(), secret("a"))),
        ("drop folder", Write::DropFolder(one())),
    ]
}

/// **Rule 1.** Each verb with its path, written out: with another verb some of these delete things for good. (`POST /ciphers/{id}/delete` and `DELETE /ciphers/{id}` do.)
#[test]
fn what_changes_the_vault_is_this_and_no_more() {
    each(|name, want| {
        let request = want.of(&Server::Com).unwrap_or_else(|_| panic!("{name}"));
        let is = match name {
            "create" => "POST /ciphers",
            "save" => "PUT /ciphers/{}",
            "favourite" | "move" => "PUT /ciphers/{}/partial",
            "trash" => "PUT /ciphers/{}/delete",
            "restore" => "PUT /ciphers/{}/restore",
            "new folder" => "POST /folders",
            "name folder" => "PUT /folders/{}",
            "drop folder" => "DELETE /folders/{}",
            // (It asks, though it has to say of whom.)
            "domains" => {
                assert!(request.verb() == Verb::Post && request.url() == "https://api.bitwarden.com/organizations/domain/sso/verified");
                return;
            }
            // All the rest changes nothing: it reads, or it signs in.
            _ => {
                assert!(request.verb() == if request.body().is_some() { Verb::Post } else { Verb::Get } && (request.verb() == Verb::Get || !request.url().contains("//api.")), "{name}");
                return;
            }
        };
        let path = request.url().strip_prefix("https://api.bitwarden.com").unwrap_or_default().replace(ONE, "{}");
        assert_eq!(format!("{} {path}", request.verb().name()), is);
        assert_eq!(request.body(), (name != "drop folder").then_some("{}"), "{name}");
        assert!(request.headers().contains(&("Authorization", "Bearer zz9")) && request.most <= 4 << 20, "{name}");
    });
}

/// (`/folders/all` is every folder, and `/ciphers/purge` the whole vault.)
#[test]
fn only_a_number_of_the_servers_goes_in_an_address() {
    for bad in ["", "all", "purge", "../..", "0a1b2c3d-1111-4222-8333-44445555666", "0a1b2c3d-1111-4222-8333-4444555566667", "0a1b2c3d11114222833344445555666 6", "0a1b2c3d-1111-4222-8333-44445555666/", "0a1b2c3d-1111-4222-8333-444455556666-", "0a1b2c3d-1111-4222-8333", "{0a1b2c3d-1111-4222-8333-444455556666}", "ña1b2c3-1111-4222-8333-444455556666"] {
        assert!(Id::of(bad).is_none(), "{bad}");
    }
    assert!(one().text() == ONE && Id::of(&ONE.to_uppercase()) == Some(one()));
}

#[test]
fn what_the_server_says_of_a_change() {
    let says = |name: &str, status, answer: &str| {
        let write = writes().into_iter().find(|(n, _)| *n == name).unwrap().1;
        written(status, &raw(answer), &write).map(str::to_owned)
    };
    let item = format!(r#"{{"id":"{ONE}"}}"#);
    assert_eq!(says("save", 200, &item).as_deref(), Ok(&item[..]));
    assert_eq!([says("trash", 200, ""), says("drop folder", 204, ""), says("drop folder", 404, "")], [const { Ok(String::new()) }; 3]);
    // It was changed elsewhere, as each of the servers says it.
    for old in ["The cipher you are updating is out of date. Please save your work, sync your vault, and try again.", "The client copy of this cipher is Out Of Date. Resync the client and try again."] {
        assert_eq!(says("save", 400, &format!(r#"{{"message":"{old}"}}"#)), Err(Fail::Conflict));
    }
    assert_eq!([says("save", 400, "{}"), says("create", 403, ""), says("save", 404, ""), says("save", 401, ""), says("save", 429, ""), says("save", 302, "")], [Fail::Refused, Fail::Refused, Fail::Gone, Fail::SignIn, Fail::Wait, Fail::Changed].map(Err));
    // Nobody knows: cut short, something else, or a server that fell over.
    for (status, answer) in [(200, r#"{"id":"0a1b"#), (200, "<html>"), (200, "{}"), (200, ""), (500, ""), (502, "<html>"), (408, "")] {
        assert_eq!(says("save", status, answer), Err(Fail::Offline), "{status} {answer}");
    }
    let read = |status, answer: &str| super::item(status, &raw(answer)).map(str::to_owned);
    assert_eq!([read(200, &item), read(200, "{}"), read(200, r#"{"id":"#), read(404, ""), read(401, ""), read(503, "")], [Ok(item.clone()), Err(Fail::Changed), Err(Fail::Offline), Err(Fail::Gone), Err(Fail::SignIn), Err(Fail::Offline)]);
}

/// Rules 1 and 2: these addresses, and no others.
#[test]
fn it_goes_to_the_vaults_own_server_and_to_a_fixed_list_of_places() {
    each(|name, want| {
        let path = match name {
            "create" | "new folder" | "save" | "favourite" | "move" | "trash" | "restore" | "name folder" | "drop folder" => return,
            "item" => "/ciphers/0a1b2c3d-1111-4222-8333-444455556666/details",
            "prelogin" => "/accounts/prelogin/password",
            "prelogin, old" => "/accounts/prelogin",
            "domains" => "/organizations/domain/sso/verified",
            "revision" => "/accounts/revision-date",
            "sync" => "/sync?excludeDomains=true",
            _ => "/connect/token",
        };
        let reads = ["revision", "sync", "item"].contains(&name);
        let api = reads || name == "domains";
        let bases = if api { ["https://api.bitwarden.com", "https://api.bitwarden.eu", "https://home.example:8443/api"] } else { ["https://identity.bitwarden.com", "https://identity.bitwarden.eu", "https://home.example:8443/identity"] };
        for (server, base) in [Server::Com, Server::Eu, Server::Own("home.example:8443".into())].iter().zip(bases) {
            assert!(want.of(server).is_ok_and(|r| r.url() == format!("{base}{path}") && r.body().is_some() != reads && r.most <= 60 << 20 && r.within.as_secs() <= 120), "{name}");
        }
    });
}

#[test]
fn nothing_but_a_host_and_a_port_is_a_server() {
    let good = |host: &str| Want::Refresh { token: &secret("t") }.of(&Server::Own(host.into())).is_ok();
    for host in ["vault.example.com", "home", "10.0.0.7", "a-b.example:1", "home:65535"] {
        assert!(good(host), "{host}");
    }
    for host in [
        "", ".", "a..b", "a.", ".a", "-a", "a-", "http://a", "https://a", "a/b", "a/", "/a", "u@a", "u:p@a", "a:", "a:0", "a:65536", "a:+1", "a:8:9", "a:b", "a?b", "a#b", "a\\b", "a b", " a", "a\r\nX: y", "a\n", "a\0", "ñ.es", "[::1]", "a%2fb",
    ] {
        assert!(!good(host), "{host:?}");
    }
    assert!(!good(&"a".repeat(254)));
}

#[test]
fn what_is_no_email_is_not_sent() {
    for bad in ["", "a", "@", "a@", "@b", "a@b@c", "a b@c", "a\"@b", "a\\@b", "a@b\n.c", &format!("{}@b", "a".repeat(256))] {
        assert!(matches!(Want::Prelogin { email: bad, old: false }.of(&Server::Com), Err(Fail::Address)), "{bad:?}");
    }
    assert!(Want::Prelogin { email: " Octavia@Example.COM ", old: false }.of(&Server::Com).is_ok_and(|r| r.body() == Some(r#"{"email":"octavia@example.com"}"#)));
}

/// (Written out whole: it is what the documentation tells the user.)
#[test]
fn what_is_sent_is_this_and_no_more() {
    const DEVICE: &str = "&deviceType=23&deviceIdentifier=d-1&deviceName=lumbak";
    let password = format!("grant_type=password&username=octavia%40example.com&password=aGFzaA%3D%3D&scope=api%20offline_access&client_id=cli{DEVICE}");
    let company = format!("grant_type=authorization_code&code=zz9&code_verifier={}&redirect_uri=http%3A%2F%2Flocalhost%3A8065&scope=api%20offline_access&client_id=cli{DEVICE}", "A".repeat(64));
    each(|name, want| {
        if matches!(want, Want::Write { .. }) {
            return;
        }
        let request = want.of(&Server::Com).unwrap_or_else(|_| panic!("{name}"));
        let body = match name {
            "prelogin" | "prelogin, old" | "domains" => Some(r#"{"email":"octavia@example.com"}"#.into()),
            "password" => Some(password.clone()),
            "authenticator" => Some(format!("{password}&twoFactorToken=123456&twoFactorProvider=0&twoFactorRemember=0")),
            "mail" => Some(format!("{password}&twoFactorToken=123456&twoFactorProvider=1&twoFactorRemember=0")),
            "yubikey" => Some(format!("{password}&twoFactorToken=123456&twoFactorProvider=3&twoFactorRemember=0")),
            "new device" => Some(format!("{password}&NewDeviceOtp=123456")),
            "company" => Some(company.clone()),
            "company, authenticator" => Some(format!("{company}&twoFactorToken=123456&twoFactorProvider=0&twoFactorRemember=0")),
            "company, yubikey" => Some(format!("{company}&twoFactorToken=123456&twoFactorProvider=3&twoFactorRemember=0")),
            "api key" => Some(format!("grant_type=client_credentials&client_id=user.1&client_secret=k%26y%3D%25&scope=api{DEVICE}")),
            "refresh" => Some("grant_type=refresh_token&client_id=cli&refresh_token=zz9".into()),
            _ => None,
        };
        assert!(request.body() == body.as_deref(), "{name}");
        let headers = request.headers();
        assert_eq!(headers.contains(&("Authorization", "Bearer zz9")), body.is_none(), "{name}");
        assert!(headers.contains(&("Bitwarden-Client-Version", CLIENT_VERSION)) && headers.len() == 5, "{name}");
        // (The address goes to more places than the rest: it says nothing.)
        assert!(!request.url().contains("octavia") && !request.url().contains("zz9"), "{name}");
    });
}

#[test]
fn an_api_key_that_is_not_a_persons_is_not_sent() {
    let good = secret("k");
    for (id, key) in [("organization.1", "k"), ("", "k"), ("user.1\n", "k"), ("user.1", ""), ("user.1", "a b")] {
        assert!(matches!(Want::ApiKey { id: &secret(id), secret: &secret(key), device: "d" }.of(&Server::Com), Err(Fail::Wrong)));
    }
    assert!(Want::ApiKey { id: &secret("user.1"), secret: &good, device: "d" }.of(&Server::Com).is_ok());
}

/// It never moves, so there is only one of it to be wiped.
#[test]
fn a_form_has_its_room_from_the_start() {
    let (name, value) = ("name", "ñ&= ".repeat(50));
    let made = form(&[(name, &value), (name, "")]);
    assert!(made.text().len() <= name.len() * 2 + 4 + value.len() * 3 && made.text().starts_with("name=%C3%B1%26%3D%20") && made.text().ends_with("&name="));
}

fn said(status: u32, answer: &str) -> Result<Step, Fail> {
    match token(status, &raw(answer))? {
        Entry::In(_) => panic!("in"),
        Entry::Needs(step) => Ok(step),
    }
}

#[test]
fn who_is_let_in_has_tokens() {
    let Ok(Entry::In(tokens)) = token(200, &raw(r#"{"access_token":"a.b.c","expires_in":3600,"token_type":"Bearer","refresh_token":"r-1","Key":"2."}"#)) else { panic!() };
    assert!(tokens.access.text() == "a.b.c" && tokens.refresh.is_some_and(|r| r.text() == "r-1"));
    let Ok(Entry::In(tokens)) = token(200, &raw(r#"{"access_token":"a"}"#)) else { panic!() };
    assert!(tokens.refresh.is_none());
    // One that would end the header it goes in, and none.
    for bad in [r#"{"access_token":"a\r\nX: y"}"#, "{}", r#"{"access_token":""}"#, r#"{"access_token":7}"#, "[]"] {
        assert!(matches!(token(200, &raw(bad)), Err(Fail::Changed)), "{bad}");
    }
}

#[test]
fn each_second_step_is_known() {
    let ways = |all: &str| said(400, &format!(r#"{{"error":"invalid_grant","error_description":"Two factor required.","TwoFactorProviders2":{{{all}}}}}"#));
    assert_eq!(ways(r#""0":null"#), Ok(Step::Authenticator));
    assert_eq!(ways(r#""7":{"challenge":"x"},"1":{"Email":"o***@example.com"},"0":null"#), Ok(Step::Authenticator));
    assert_eq!(ways(r#""1":{"Email":"o***@example.com"}"#), Ok(Step::Mail));
    assert_eq!(ways(r#""3":{"Nfc":true},"7":{}"#), Ok(Step::YubiKey));
    for not in [r#""2":{"Host":"x"}"#, r#""7":{}"#, r#""6":{}"#, r#""9":null"#, r#""1":{},"2":{}"#] {
        assert_eq!(ways(not), Ok(Step::NotHere), "{not}");
    }
    // As others write it.
    assert_eq!(said(400, r#"{"error":"invalid_grant","TwoFactorProviders":[0,1]}"#), Ok(Step::Authenticator));
    assert_eq!(said(400, r#"{"error":"invalid_grant","twoFactorProviders":["1"]}"#), Ok(Step::Mail));
    assert_eq!(said(400, r#"{"error":"device_error","error_description":"x","ErrorModel":{"Message":"New device verification required","Object":"error"}}"#), Ok(Step::NewDevice));
    assert_eq!(said(400, r#"{"error":"invalid_grant","error_description":"SSO authentication is required."}"#), Err(Fail::Company));
}

/// The company lets them in and nobody else does, as each of the servers says it; and why there is no master password after it.
#[test]
fn an_account_of_a_company_says_so() {
    for text in [r#"{"error":"invalid_grant","error_description":"Sso authentication is required.","SsoOrganizationIdentifier":"acme"}"#, r#"{"error":"","error_description":"","ErrorModel":{"Message":"SSO sign-in is required","Object":"error"}}"#, r#"{"message":"SSO sign-in is required"}"#] {
        assert_eq!(said(400, text), Err(Fail::Company), "{text}");
    }
    // This one is of an attempt that came through the page.
    assert_eq!(said(400, r#"{"error":"invalid_grant","ErrorModel":{"Message":"SSO sign-in is not available"}}"#), Err(Fail::Wrong));
    // Too long went by with the second step: it isn't that its code is wrong.
    assert!(spent(400, &raw(r#"{"error":"invalid_grant"}"#)) && !spent(400, &raw(r#"{"error":"invalid_grant","ErrorModel":{"Message":"Two-step token is invalid. Try again."}}"#)) && !spent(500, &raw("")) && !spent(400, &raw("<")));
    let without = |ways: &str| match token(200, &raw(&format!(r#"{{"access_token":"a","UserDecryptionOptions":{ways}}}"#))) {
        Ok(Entry::In(tokens)) => tokens.without,
        _ => panic!("{ways}"),
    };
    assert_eq!(without(r#"{"HasMasterPassword":false,"KeyConnectorOption":{"KeyConnectorUrl":"x"},"TrustedDeviceOption":null}"#), Some(Fail::Connector));
    assert_eq!(without(r#"{"hasMasterPassword":false,"trustedDeviceOption":{"HasAdminApproval":true}}"#), Some(Fail::Devices));
    assert_eq!(without(r#"{"HasMasterPassword":false,"TrustedDeviceOption":null}"#), Some(Fail::NoPassword));
    for some in [r#"{"HasMasterPassword":true,"TrustedDeviceOption":{},"KeyConnectorOption":{}}"#, "null", "{}", "7"] {
        assert_eq!(without(some), None, "{some}");
    }
}

#[test]
fn what_is_refused_says_why() {
    let table = [
        (400, r#"{"error":"invalid_grant","error_description":"invalid_username_or_password","ErrorModel":{"Message":"Username or password is incorrect. Try again."}}"#, Fail::Wrong),
        (400, r#"{"error":"invalid_grant","ErrorModel":{"Message":"Two-step token is invalid. Try again."}}"#, Fail::Wrong),
        (400, r#"{"error":"device_error","ErrorModel":{"Message":"invalid new device otp"}}"#, Fail::Wrong),
        (400, r#"{"error":"","error_description":"","ErrorModel":{"Message":"Username or password is incorrect. Try again"}}"#, Fail::Wrong),
        (400, r#"{"error":"invalid_client"}"#, Fail::Wrong),
        (400, r#"{"error":"invalid_client_version","error_description":"Please update your app"}"#, Fail::Changed),
        (400, r#"{"error":"unsupported_grant_type"}"#, Fail::Changed),
        (400, "Bad Request", Fail::Changed),
        (400, r#"{"error":"inv"#, Fail::Offline),
        (401, "", Fail::Wrong),
        (429, "slow down", Fail::Wait),
        (301, "", Fail::Changed),
        (307, "", Fail::Changed),
        (403, "<html>", Fail::Changed),
        (404, "", Fail::Changed),
        (500, "", Fail::Offline),
        (503, "<html>", Fail::Offline),
        (200, "<html>", Fail::Changed),
        (200, r#"{"access_token":"a","refr"#, Fail::Offline),
        (200, "", Fail::Changed),
    ];
    for (status, answer, fail) in table {
        assert_eq!(said(status, answer), Err(fail), "{status} {answer}");
    }
    assert!(matches!(token(200, &Raw::new(vec![0xff, 0xfe])), Err(Fail::Changed)));
}

#[test]
fn before_signing_in_the_numbers_and_the_salt() {
    let read = |status, answer: &str| prelogin(status, &raw(answer), " Octavia@Example.com ").map(|said| said.map(|(kdf, salt)| (kdf.numbers(), salt.text().to_owned())));
    let mine = || EMAIL.to_owned();
    assert_eq!(read(200, r#"{"kdf":0,"kdfIterations":600000,"kdfMemory":null,"kdfParallelism":null}"#), Ok(Some(([0, 600_000, 0, 0], mine()))));
    assert_eq!(read(200, r#"{"kdf":0,"kdfIterations":1,"kdfSettings":{"kdfType":1,"iterations":6,"memory":32,"parallelism":4},"salt":"Said"}"#), Ok(Some(([1, 6, 32, 4], "Said".into()))));
    assert_eq!(read(404, ""), Ok(None));
    // Rule 7: a server that wants a hash it can break gets none.
    assert_eq!(read(200, r#"{"kdf":0,"kdfIterations":1000}"#), Err(Fail::Changed));
    assert_eq!([read(429, "").err(), read(302, "").err(), read(200, "{").err(), read(200, "hi").err()], [Some(Fail::Wait), Some(Fail::Changed), Some(Fail::Offline), Some(Fail::Changed)]);
}

#[test]
fn the_vault_and_when_it_changed() {
    assert_eq!([revision(200, &raw("1798400000123")), revision(200, &raw("\"x\"")), revision(401, &raw("")), revision(200, &raw("<"))], [Ok(1_798_400_000_123), Err(Fail::Changed), Err(Fail::Wrong), Err(Fail::Changed)]);
    assert!(sync(200, raw(r#"{"a":1}"#)).is_ok_and(|s| s.text() == r#"{"a":1}"#));
    for (status, answer, fail) in [(200, r#"{"a":"#, Fail::Offline), (200, "<html>", Fail::Changed), (302, "{}", Fail::Changed), (401, "{}", Fail::Wrong), (429, "", Fail::Wait)] {
        assert!(sync(status, raw(answer)).is_err_and(|why| why == fail), "{status} {answer}");
    }
}

/// Rule 6: whatever is cut or changed, there is an answer and never a panic.
#[test]
fn any_byte_changed_or_missing_is_survived() {
    let good = r#"{"UserDecryptionOptions":{"HasMasterPassword":false,"KeyConnectorOption":{}},"error":"invalid_grant","TwoFactorProviders2":{"0":null,"1":{"Email":"ñ"}},"ErrorModel":{"Message":"\u00f1 x"},"kdf":0,"kdfIterations":600000,"access_token":"a"}"#.as_bytes();
    for at in 0..good.len() {
        for with in [0, b'"', b'{', b'\\', 0xff, good[at] ^ 1] {
            let mut other = good.to_vec();
            other[at] = with;
            for bytes in [&good[..at], &other] {
                for status in [200, 400] {
                    _ = token(status, &Raw::new(bytes.to_vec()));
                    _ = prelogin(status, &Raw::new(bytes.to_vec()), EMAIL);
                    _ = revision(status, &Raw::new(bytes.to_vec()));
                }
            }
        }
    }
}

#[test]
fn a_session_is_read_back() {
    let back = |way, revision| Session::read(Session { device: "d-1".into(), revision, company: false, way }.write().text()).unwrap_or_else(|| panic!());
    let kept = back(Way::Refresh(secret("r-1")), Some(7));
    assert!(kept.device == "d-1" && kept.revision == Some(7) && matches!(kept.way, Way::Refresh(token) if token.text() == "r-1"));
    assert!(matches!(back(Way::ApiKey { id: secret("user.1"), secret: secret("k") }, None).way, Way::ApiKey { id, secret } if id.text() == "user.1" && secret.text() == "k"));
    let over = back(Way::Over, None);
    assert!(over.device == "d-1" && over.revision.is_none() && matches!(over.way, Way::Over), "this PC stays the same one");
    // Which of them are a company's; and those of before are written as they were.
    for company in [true, false] {
        for way in [Way::Over, Way::Refresh(secret("r")), Way::ApiKey { id: secret("user.1"), secret: secret("k") }] {
            let kept = Session { device: "d".into(), revision: None, company, way }.write();
            assert!(kept.text().split('\n').count() == 5 + usize::from(company) && Session::read(kept.text()).is_some_and(|back| back.company == company));
        }
    }
    for bad in ["", "d", "d\n1", "d\n1\nrefresh", "d\n1\nrefresh\n\n", "d\n1\nkey\nuser.1", "d d\n1\nover"] {
        assert!(Session::read(bad).is_none(), "{bad:?}");
    }
}

#[test]
fn this_pcs_number_is_written_as_such_numbers_are() {
    assert_eq!(device([0xff; 16]), "ffffffff-ffff-4fff-bfff-ffffffffffff");
    assert_eq!(device([0; 16]), "00000000-0000-4000-8000-000000000000");
}
