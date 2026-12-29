//! (All made up: no test asks anybody.)
use super::*;
use crate::vault::door::Want;

const EMAIL: &str = "octavia@example.com";

/// Its state is 64 `A`s, and its verifier 64 `B`s.
fn trip() -> Trip {
    let mut n = 0;
    Trip::new(8067, |out| {
        out.fill(n);
        n += 1;
        true
    })
    .unwrap_or_else(|| panic!())
}

fn state() -> String {
    "A".repeat(64)
}

fn raw(text: &str) -> Raw {
    Raw::new(text.into())
}

#[test]
fn the_page_is_the_chosen_servers_own() {
    let page = |server: &Server, of| trip().page(server, " Octavia@Example.com", of, |of| (of == "B".repeat(64).as_bytes()).then_some([0xff; 32])).map(|page| page.text().to_owned());
    let rest = format!("/#/sso?clientId=cli&redirectUri=http%3A%2F%2Flocalhost%3A8067&state={}&codeChallenge={}8&email=octavia%40example.com", state(), "_".repeat(42));
    for (server, host) in [(Server::Com, "vault.bitwarden.com"), (Server::Eu, "vault.bitwarden.eu"), (Server::Own("home.example:8443".into()), "home.example:8443")] {
        assert_eq!(page(&server, None), Ok(format!("https://{host}{rest}")));
        assert_eq!(page(&server, Some("a&b c")), Ok(format!("https://{host}{rest}&identifier=a%26b%20c")));
    }
    // Nothing that isn't a server is ever opened.
    for bad in ["", "a/b", "u@a", "a#b", "http://a", "a b"] {
        assert_eq!(page(&Server::Own(bad.into()), None), Err(Fail::Address), "{bad}");
    }
}

#[test]
fn the_state_and_the_verifier_are_letters_nobody_can_guess() {
    let mut at = 0u32;
    let trip = Trip::new(8065, |out| {
        out.iter_mut().for_each(|b| (at, *b) = (at + 1, (at * 7 % 256) as u8));
        true
    })
    .unwrap_or_else(|| panic!());
    for made in [&trip.state, &trip.verifier] {
        assert!(made.text().len() == 64 && made.text().bytes().all(|b| b.is_ascii_alphanumeric()));
    }
    assert!(trip.state.text() != trip.verifier.text());
    // With nothing random there is none, nor with what is never a letter.
    assert!(Trip::new(8065, |_| false).is_none());
    assert!(Trip::new(8065, |out| { out.fill(255); true }).is_none());
}

fn heard(asks: &str) -> Option<Result<String, Fail>> {
    trip().hears(format!("GET {asks} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes()).map(|came| came.map(|code| code.text().to_owned()))
}

#[test]
fn the_code_comes_back_with_what_the_page_adds_to_the_state() {
    let state = state();
    for tail in ["", "_identifier=acme", "_identifier%3Dacme", "_identifier=Acme%20y%20C%C3%ADa", "_identifier=", "_identifier=a_identifier=b"] {
        assert_eq!(heard(&format!("/?code=c-1&state={state}{tail}")), Some(Ok("c-1".into())), "{tail}");
    }
    assert_eq!(heard(&format!("/?error=access_denied&error_description=x&state={state}_identifier=a")), Some(Err(Fail::Denied)));
}

#[test]
fn what_is_not_the_answer_is_nobodys() {
    let state = state();
    for bad in [
        "/".into(),
        "/?code=a".into(),
        "/?code=a&state=".into(),
        "/?code=a&state=_identifier=acme".into(),
        format!("/?code=a&state={}", &state[1..]),
        format!("/?code=a&state={state}A"),
        format!("/?code=a&state={state}_identifie=acme"),
        format!("/?code=a&state=x{state}_identifier=acme"),
        format!("/?code=a&state={state}&state={state}"),
        format!("/?code=a&code=b&state={state}"),
        format!("/?code=a%0D%0Ab&state={state}"),
        format!("/sso?code=a&state={state}"),
        format!("/?state={state}"),
    ] {
        assert!(heard(&bad).is_none(), "{bad}");
    }
}

#[test]
fn who_comes_in_through_their_company() {
    let says = |status, text: &str| company(status, &raw(text));
    let of = |sure, of: Option<&str>| Company { sure, of: of.map(str::to_owned) };
    let one = |of: &str| format!(r#"{{"organizationName":"Acme","organizationIdentifier":"{of}","domainName":"example.com","object":"x"}}"#);
    let list = |all: &str| format!(r#"{{"object":"list","data":[{all}],"continuationToken":null}}"#);
    assert_eq!(says(200, &list(&one("acme"))), of(true, Some("acme")));
    assert_eq!(says(200, &list(&one("acme")).replace("\"data\"", "\"Data\"").replace("organizationIdentifier", "OrganizationIdentifier")), of(true, Some("acme")));
    assert_eq!(says(200, &format!("[{}]", one("acme"))), of(true, Some("acme")));
    assert_eq!(says(200, &list(&[one("acme"), one("acme")].join(","))), of(true, Some("acme")));
    assert_eq!(says(200, &list(&[one("acme"), one("other")].join(","))), of(true, None), "the page asks which");
    // Said to everybody.
    assert_eq!(says(200, &list(&one("00000000-01DC-01DC-01DC-000000000000"))), of(false, Some("00000000-01DC-01DC-01DC-000000000000")));
    for (status, text) in [(200, list("")), (200, list(&one(""))), (200, list(&one("a\\nb"))), (200, list(&one(&"a".repeat(NAME + 1)))), (200, "<html>".into()), (200, String::new()), (200, "7".into()), (404, list(&one("acme"))), (302, String::new()), (400, "{}".into()), (429, String::new()), (500, String::new())] {
        assert_eq!(says(status, &text), Company::default(), "{status} {text}");
    }
}

#[test]
fn whatever_comes_cut_or_changed_there_is_an_answer() {
    let list = r#"{"data":[{"organizationIdentifier":"acm\u00e9","domainName":"ñ"}]}"#.as_bytes();
    let ask = format!("GET /?code=c%20d&error_uri=x&state={}_identifier=a%C3%B1 HTTP/1.1\r\n\r\n", state());
    let token = "e30.eyJlbWFpbCI6Im9jdGF2aWFAZXhhbXBsZS5jb20ifQ.x";
    for good in [list, ask.as_bytes(), token.as_bytes()] {
        for at in 0..good.len() {
            for with in [0, b'"', b'%', b'&', b'.', 0xff, good[at] ^ 1] {
                let mut other = good.to_vec();
                other[at] = with;
                for bytes in [&good[..at], &other] {
                    _ = company(200, &Raw::new(bytes.to_vec()));
                    _ = trip().hears(bytes);
                    _ = str::from_utf8(bytes).map(|text| whose(&Secret::new(text.into())));
                }
            }
        }
    }
}

#[test]
fn who_came_back_is_told_by_their_token() {
    let whose = |claims: &str| super::whose(&Secret::new(["e30", &url64(claims.as_bytes()), "sig"].join("."))).map(|who| who.text().to_owned());
    assert_eq!(whose(r#"{"sub":"1","email":"Octavia@Example.com","name":"ñ"}"#).as_deref(), Some(EMAIL));
    for none in ["{}", r#"{"email":7}"#, r#"{"email":""}"#, r#"{"email":["a@b"]}"#, "", "<"] {
        assert_eq!(whose(none), None, "{none}");
    }
    assert!(super::whose(&Secret::new("opaque".into())).is_none());
    assert!(is(EMAIL, " OCTAVIA@example.COM") && !is(EMAIL, "octavia@example.org") && !is("", ""));
}

/// The code goes with the verifier to the server that was chosen, and the page has neither.
#[test]
fn the_verifier_goes_only_with_the_code() {
    let trip = trip();
    let page = trip.page(&Server::Com, EMAIL, None, |_| Some([0; 32])).unwrap_or_else(|_| panic!());
    assert!(!page.text().contains(&"B".repeat(64)));
    let code = Secret::new("c/1".into());
    let asks = Want::Company { trip: &trip, code: &code, device: "d-1", second: None }.of(&Server::Own("home.example".into())).unwrap_or_else(|_| panic!());
    assert!(asks.url() == "https://home.example/identity/connect/token" && asks.body().is_some_and(|body| body.contains(&"B".repeat(64)) && !body.contains(&state())));
}
