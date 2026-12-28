use super::*;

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
    let second = |step| Want::Password { email: EMAIL, hash: &hash, device: "d-1", second: Some((step, &code)) };
    let all = [
        ("prelogin", Want::Prelogin { email: EMAIL, old: false }),
        ("prelogin, old", Want::Prelogin { email: EMAIL, old: true }),
        ("password", Want::Password { email: EMAIL, hash: &hash, device: "d-1", second: None }),
        ("authenticator", second(Step::Authenticator)),
        ("mail", second(Step::Mail)),
        ("yubikey", second(Step::YubiKey)),
        ("new device", second(Step::NewDevice)),
        ("api key", Want::ApiKey { id: &id, secret: &key, device: "d-1" }),
        ("refresh", Want::Refresh { token: &token }),
        ("revision", Want::Revision { access: &token }),
        ("sync", Want::Sync { access: &token }),
    ];
    for (name, want) in all {
        match want {
            Want::Prelogin { .. } | Want::Password { .. } | Want::ApiKey { .. } | Want::Refresh { .. } | Want::Revision { .. } | Want::Sync { .. } => does(name, want),
        }
    }
}

/// Rules 1 and 2: these addresses, and no others.
#[test]
fn it_goes_to_the_vaults_own_server_and_to_a_fixed_list_of_places() {
    each(|name, want| {
        let path = match name {
            "prelogin" => "/accounts/prelogin/password",
            "prelogin, old" => "/accounts/prelogin",
            "revision" => "/accounts/revision-date",
            "sync" => "/sync?excludeDomains=true",
            _ => "/connect/token",
        };
        let api = ["revision", "sync"].contains(&name);
        let bases = if api { ["https://api.bitwarden.com", "https://api.bitwarden.eu", "https://home.example:8443/api"] } else { ["https://identity.bitwarden.com", "https://identity.bitwarden.eu", "https://home.example:8443/identity"] };
        for (server, base) in [Server::Com, Server::Eu, Server::Own("home.example:8443".into())].iter().zip(bases) {
            assert!(want.of(server).is_ok_and(|r| r.url() == format!("{base}{path}") && r.body().is_some() != api && r.most <= 60 << 20 && r.within.as_secs() <= 120), "{name}");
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
    each(|name, want| {
        let request = want.of(&Server::Com).unwrap_or_else(|_| panic!("{name}"));
        let body = match name {
            "prelogin" | "prelogin, old" => Some(r#"{"email":"octavia@example.com"}"#.into()),
            "password" => Some(password.clone()),
            "authenticator" => Some(format!("{password}&twoFactorToken=123456&twoFactorProvider=0&twoFactorRemember=0")),
            "mail" => Some(format!("{password}&twoFactorToken=123456&twoFactorProvider=1&twoFactorRemember=0")),
            "yubikey" => Some(format!("{password}&twoFactorToken=123456&twoFactorProvider=3&twoFactorRemember=0")),
            "new device" => Some(format!("{password}&NewDeviceOtp=123456")),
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
    assert_eq!(said(400, r#"{"error":"invalid_grant","error_description":"SSO authentication is required."}"#), Ok(Step::NotHere));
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
    let good = r#"{"error":"invalid_grant","TwoFactorProviders2":{"0":null,"1":{"Email":"ñ"}},"ErrorModel":{"Message":"\u00f1 x"},"kdf":0,"kdfIterations":600000,"access_token":"a"}"#.as_bytes();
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
    let back = |way, revision| Session::read(Session { device: "d-1".into(), revision, way }.write().text()).unwrap_or_else(|| panic!());
    let kept = back(Way::Refresh(secret("r-1")), Some(7));
    assert!(kept.device == "d-1" && kept.revision == Some(7) && matches!(kept.way, Way::Refresh(token) if token.text() == "r-1"));
    assert!(matches!(back(Way::ApiKey { id: secret("user.1"), secret: secret("k") }, None).way, Way::ApiKey { id, secret } if id.text() == "user.1" && secret.text() == "k"));
    let over = back(Way::Over, None);
    assert!(over.device == "d-1" && over.revision.is_none() && matches!(over.way, Way::Over), "this PC stays the same one");
    for bad in ["", "d", "d\n1", "d\n1\nrefresh", "d\n1\nrefresh\n\n", "d\n1\nkey\nuser.1", "d d\n1\nover"] {
        assert!(Session::read(bad).is_none(), "{bad:?}");
    }
}

#[test]
fn this_pcs_number_is_written_as_such_numbers_are() {
    assert_eq!(device([0xff; 16]), "ffffffff-ffff-4fff-bfff-ffffffffffff");
    assert_eq!(device([0; 16]), "00000000-0000-4000-8000-000000000000");
}
