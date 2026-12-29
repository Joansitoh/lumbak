//! Signing in on Microsoft's page, the only way into its mailboxes (Outlook.com, Hotmail, Live and Microsoft 365): what page the user is sent to, what
//! comes back from it, and the tokens that it is changed for. OAuth 2.0's code with PKCE (RFC 7636), as a program of a PC does it (RFC 8252): in the user's own
//! browser, which comes back to a port of this PC. The password is never lumbak's to see.
//! <https://learn.microsoft.com/entra/identity-platform/v2-oauth2-auth-code-flow>
//!
//! All that comes, from the browser's side or from Microsoft's, is somebody else's until it is looked at. The port, the browser and Windows' vault are
//! `lumbak_platform::mail`'s.
use super::{Fail, Secret, wipe};
use crate::json::Json;
use crate::lumbi::wire::base64;
use crate::vault::ciphers::{Raw, same};
use crate::vault::door::form;
use std::time::Duration;

/// lumbak's own number at Microsoft's: "Application (client) ID" of its registration in Microsoft Entra (App registrations, any tenant + personal accounts, platform
/// "Mobile and desktop applications" with `http://localhost`, and `IMAP.AccessAsUser.All` + `offline_access`). It is public, not a secret, and there is no secret:
/// a program that anybody can open couldn't keep one. **Never another program's.** While it is empty Microsoft's mailboxes are refused.
const CLIENT: &str = "";

/// None: lumbak isn't registered yet.
pub fn client() -> Option<&'static str> {
    Some(CLIENT).filter(|id| !id.is_empty())
}

/// Where all of its mailboxes are, personal ones too, and the two addresses that anything is asked of: no others.
pub const SERVER: &str = "outlook.office365.com";
const PAGE: &str = "https://login.microsoftonline.com/common/oauth2/v2.0/authorize";
pub const TOKEN: &str = "https://login.microsoftonline.com/common/oauth2/v2.0/token";
const SCOPE: &str = "https://outlook.office.com/IMAP.AccessAsUser.All offline_access";

/// The longest code or token that is taken.
pub(super) const LONG: usize = 16 << 10;
const DAY: f64 = 86400.0;

/// One going to Microsoft's page and back.
pub struct Trip {
    port: u16,
    /// What only the answer to this one has.
    state: Secret,
    /// What only whoever asked can show for the code.
    verifier: Secret,
}

impl Trip {
    /// To come back to that port. None: there is nothing random.
    pub fn new(port: u16, mut random: impl FnMut(&mut [u8]) -> bool) -> Option<Trip> {
        let mut made = || {
            let mut some = [0; 32];
            let text = random(&mut some).then(|| Secret::new(url64(&some)));
            wipe(&mut some);
            text
        };
        Some(Trip { port, state: made()?, verifier: made()? })
    }

    /// (Microsoft takes any port of what is registered as `http://localhost`.)
    fn back(&self) -> String {
        format!("http://localhost:{}", self.port)
    }

    /// The page the user signs in on.
    pub fn page(&self, client: &str, address: &str, sha256: impl Fn(&[u8]) -> Option<[u8; 32]>) -> Option<String> {
        let (back, challenge) = (self.back(), url64(&sha256(self.verifier.text().as_bytes())?));
        let asks = form(&[
            ("client_id", client),
            ("response_type", "code"),
            ("redirect_uri", &back),
            ("response_mode", "query"),
            ("scope", SCOPE),
            ("state", self.state.text()),
            ("code_challenge", &challenge),
            ("code_challenge_method", "S256"),
            ("login_hint", address),
        ]);
        Some(format!("{PAGE}?{}", asks.text()))
    }

    /// What was asked of the port: the code, or why there is none. None: it isn't the answer that is waited for, whoever sent it.
    pub fn hears(&self, request: &[u8]) -> Option<Result<Secret, Fail>> {
        let end = request.windows(2).position(|two| two == b"\r\n")?;
        let line = std::str::from_utf8(&request[..end]).ok()?;
        let asked = line.strip_prefix("GET /?")?.strip_suffix(" HTTP/1.1")?;
        let one = |name: &str| {
            let mut all = asked.split('&').filter_map(|part| part.split_once('=')).filter(|(n, _)| *n == name);
            let (_, value) = all.next()?;
            // (Said twice, nobody knows which is the good one.)
            if all.next().is_some() { None } else { decoded(value) }
        };
        if !same(one("state")?.text().as_bytes(), self.state.text().as_bytes()) {
            return None;
        }
        match (one("error"), one("code")) {
            (Some(error), _) => Some(Err(refused(error.text()))),
            (None, code) => code.map(Ok),
        }
    }

    /// What is sent to [`TOKEN`] for the tokens.
    pub fn asks(&self, client: &str, code: &Secret) -> Secret {
        form(&[("client_id", client), ("scope", SCOPE), ("grant_type", "authorization_code"), ("code", code.text()), ("redirect_uri", &self.back()), ("code_verifier", self.verifier.text())])
    }
}

/// What is sent to [`TOKEN`] for another once the one there was is over.
pub fn renews(client: &str, refresh: &Secret) -> Secret {
    form(&[("client_id", client), ("scope", SCOPE), ("grant_type", "refresh_token"), ("refresh_token", refresh.text())])
}

pub struct Tokens {
    /// What opens the mailbox, for so long.
    pub access: Secret,
    pub lasts: Duration,
    /// What gets another.
    pub refresh: Option<Secret>,
}

/// What [`TOKEN`] answered.
pub fn answer(status: u32, said: &[u8]) -> Result<Tokens, Fail> {
    if status == 408 || status == 429 || status >= 500 {
        return Err(Fail::Busy);
    }
    let said = std::str::from_utf8(said).ok().and_then(Json::of).ok_or(Fail::Unexpected)?;
    let text = |name| said.get(name).and_then(Json::text);
    if status != 200 {
        return Err(text("error").map_or(Fail::Unexpected, |error| refused(&error)));
    }
    let token = |name| text(name).map(Secret::new).filter(|token| plain(token.text()));
    let lasts = said.get("expires_in").and_then(Json::number).unwrap_or(0.0).clamp(0.0, DAY);
    Ok(Tokens { access: token("access_token").ok_or(Fail::Unexpected)?, lasts: Duration::from_secs(lasts as u64), refresh: token("refresh_token") })
}

/// (By its name, which is all that is looked at: what it says of it may have the user's address.)
fn refused(error: &str) -> Fail {
    match error {
        "invalid_grant" | "interaction_required" | "login_required" | "consent_required" => Fail::SignIn,
        "access_denied" | "unauthorized_client" | "invalid_client" => Fail::Denied,
        "server_error" | "temporarily_unavailable" => Fail::Busy,
        _ => Fail::Unexpected,
    }
}

// ---- Where a password would be

/// How what isn't a password starts. (No password has a line's end: none could be sent.)
const MARK: &str = "\nmicrosoft\n";

/// What a mailbox is signed in with.
pub enum Sign<'a> {
    Password(&'a str),
    /// With what Windows' vault has of it.
    Kept,
    /// With what the page has just given, which nobody has kept yet.
    Given { access: &'a str, refresh: &'a str },
}

impl<'a> Sign<'a> {
    pub fn of(secret: &'a Secret) -> Sign<'a> {
        match secret.text().strip_prefix(MARK) {
            None => Sign::Password(secret.text()),
            Some(tokens) => tokens.split_once('\n').map_or(Sign::Kept, |(access, refresh)| Sign::Given { access, refresh }),
        }
    }
}

pub fn kept() -> Secret {
    Secret::new(MARK.into())
}

pub fn given(access: &Secret, refresh: &Secret) -> Secret {
    Secret::new([MARK, access.text(), "\n", refresh.text()].concat())
}

/// As it is written in Windows' vault, and back. None: that is no token of Microsoft's.
pub fn to_vault(refresh: &str) -> Secret {
    Secret::new([MARK, refresh].concat())
}

pub fn from_vault(text: &str) -> Option<Secret> {
    text.strip_prefix(MARK).filter(|token| plain(token)).map(|token| Secret::new(token.into()))
}

// ---- Letters

/// What a code or a token is made of.
fn plain(text: &str) -> bool {
    !text.is_empty() && text.len() <= LONG && text.bytes().all(|b| b.is_ascii_graphic())
}

/// Base 64 as it goes in an address, with nothing at its end.
fn url64(bytes: &[u8]) -> String {
    base64(bytes).trim_end_matches('=').replace('+', "-").replace('/', "_")
}

/// (With room for all of it from the start.)
fn decoded(value: &str) -> Option<Secret> {
    let hex = |b: u8| char::from(b).to_digit(16).map(|d| d as u8);
    let (mut out, mut bytes) = (Raw::new(Vec::with_capacity(value.len())), value.bytes());
    while let Some(b) = bytes.next() {
        out.add(&[if b == b'%' { hex(bytes.next()?)? << 4 | hex(bytes.next()?)? } else { b }]);
    }
    out.text().filter(|text| plain(text.text()))
}

/// (All made up: no test asks anybody.)
#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 7636, appendix B: 32 bytes, the verifier that they make, and its SHA-256.
    const BYTES: [u8; 32] = [116, 24, 223, 180, 151, 153, 224, 37, 79, 250, 96, 125, 216, 173, 187, 186, 22, 212, 37, 77, 105, 214, 191, 240, 91, 88, 5, 88, 83, 132, 141, 121];
    const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
    const HASH: [u8; 32] = [19, 211, 30, 150, 26, 26, 216, 236, 47, 22, 177, 12, 76, 152, 46, 8, 118, 168, 120, 173, 109, 241, 68, 86, 110, 225, 137, 74, 203, 112, 249, 195];

    /// Its state and its verifier are both [`VERIFIER`].
    fn trip() -> Trip {
        let random = |out: &mut [u8]| {
            out.copy_from_slice(&BYTES);
            true
        };
        Trip::new(50123, random).unwrap()
    }

    fn heard(request: &str) -> Option<Result<String, Fail>> {
        trip().hears(request.as_bytes()).map(|came| came.map(|code| code.text().to_string()))
    }

    #[test]
    fn the_number_is_none_or_one_of_microsofts() {
        let one = |id: &str| id.len() == 36 && id.split('-').map(str::len).eq([8, 4, 4, 4, 12]) && id.bytes().all(|b| b == b'-' || b.is_ascii_hexdigit());
        assert!(client().is_none_or(one));
    }

    #[test]
    fn the_page_asks_as_the_rfc_says() {
        let page = trip().page("made-up", "ana+b@example.com", |of| (of == VERIFIER.as_bytes()).then_some(HASH)).unwrap();
        let (at, asks) = page.split_once('?').unwrap();
        assert_eq!(at, "https://login.microsoftonline.com/common/oauth2/v2.0/authorize");
        let asks: Vec<&str> = asks.split('&').collect();
        for one in [
            "client_id=made-up",
            "response_type=code",
            "redirect_uri=http%3A%2F%2Flocalhost%3A50123",
            "scope=https%3A%2F%2Foutlook.office.com%2FIMAP.AccessAsUser.All%20offline_access",
            "code_challenge=E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM",
            "code_challenge_method=S256",
            "login_hint=ana%2Bb%40example.com",
        ] {
            assert!(asks.contains(&one), "{one}");
        }
        assert!(Trip::new(1, |_| false).is_none());
    }

    #[test]
    fn the_verifier_goes_only_with_the_code() {
        let trip = trip();
        assert!(!trip.page("made-up", "a@example.com", |_| Some(HASH)).unwrap().contains("code_verifier"));
        let asks = trip.asks("made-up", &Secret::new("a/b".into()));
        assert!(asks.text().contains("&code=a%2Fb&") && asks.text().ends_with(&format!("&code_verifier={VERIFIER}")) && !asks.text().contains("client_secret"));
        assert!(renews("made-up", &Secret::new("r&x".into())).text().ends_with("grant_type=refresh_token&refresh_token=r%26x"));
    }

    #[test]
    fn the_code_comes_back() {
        assert_eq!(heard(&format!("GET /?code=M.C1%21x*y&state={VERIFIER}&session_state=z HTTP/1.1\r\nHost: localhost\r\n\r\n")), Some(Ok("M.C1!x*y".into())));
        let no = |error: &str| heard(&format!("GET /?error={error}&error_description=a+b&state={VERIFIER} HTTP/1.1\r\n\r\n"));
        assert_eq!([no("access_denied"), no("server_error"), no("other")], [Some(Err(Fail::Denied)), Some(Err(Fail::Busy)), Some(Err(Fail::Unexpected))]);
    }

    #[test]
    fn what_is_not_the_answer_is_nobodys() {
        let short = &VERIFIER[1..];
        for bad in [
            String::new(),
            "GET / HTTP/1.1\r\n".into(),
            "GET /?code=a HTTP/1.1\r\n".into(),
            "GET /?code=a&state= HTTP/1.1\r\n".into(),
            "GET /?code=a&state=other HTTP/1.1\r\n".into(),
            "GET /?error=access_denied&state=other HTTP/1.1\r\n".into(),
            format!("GET /?code=a&state={short} HTTP/1.1\r\n"),
            format!("GET /?code=a&state={VERIFIER}x HTTP/1.1\r\n"),
            format!("GET /?code=a&state={VERIFIER}&state={VERIFIER} HTTP/1.1\r\n"),
            format!("GET /?code=a&code=b&state={VERIFIER} HTTP/1.1\r\n"),
            format!("GET /?state={VERIFIER} HTTP/1.1\r\n"),
            format!("GET /?code=&state={VERIFIER} HTTP/1.1\r\n"),
            format!("GET /?code=a%0D%0Ab&state={VERIFIER} HTTP/1.1\r\n"),
            format!("GET /?code=a%2&state={VERIFIER} HTTP/1.1\r\n"),
            format!("GET /?code=a%zz&state={VERIFIER} HTTP/1.1\r\n"),
            format!("GET /other?code=a&state={VERIFIER} HTTP/1.1\r\n"),
            format!("POST /?code=a&state={VERIFIER} HTTP/1.1\r\n"),
            format!("GET /?code=a&state={VERIFIER} HTTP/1.1"),
            format!("GET /?code={}&state={VERIFIER} HTTP/1.1\r\n", "a".repeat(LONG + 1)),
        ] {
            assert!(heard(&bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn the_tokens_are_read() {
        let came = answer(200, br#"{"token_type":"Bearer","scope":"x","expires_in":3599,"access_token":"EwB/a+b==","refresh_token":"M.C5"}"#).ok().unwrap();
        assert_eq!((came.access.text(), came.lasts.as_secs(), came.refresh.unwrap().text()), ("EwB/a+b==", 3599, "M.C5"));
        let came = answer(200, br#"{"access_token":"a","expires_in":-1}"#).ok().unwrap();
        assert!(came.lasts.is_zero() && came.refresh.is_none());
    }

    #[test]
    fn what_is_no_token_is_refused_by_its_kind() {
        let no = |status, said: &str| answer(status, said.as_bytes()).err();
        assert_eq!(no(400, r#"{"error":"invalid_grant","error_description":"AADSTS700082"}"#), Some(Fail::SignIn));
        assert_eq!(no(400, r#"{"error":"unauthorized_client"}"#), Some(Fail::Denied));
        assert_eq!([no(429, ""), no(503, "<html>")], [Some(Fail::Busy); 2]);
        let long = format!(r#"{{"access_token":"{}"}}"#, "a".repeat(LONG + 1));
        for bad in ["", "<html>", "{}", "[]", r#"{"access_token":""}"#, r#"{"access_token":"a\r\nb LOGOUT"}"#, r#"{"access_token":"ñ"}"#, r#"{"access_token":7}"#, &long] {
            assert_eq!(no(200, bad), Some(Fail::Unexpected));
        }
        assert_eq!([no(400, "{}"), no(302, ""), no(400, r#"{"error":7}"#)], [Some(Fail::Unexpected); 3]);
        assert_eq!(answer(200, b"\xFF").err(), Some(Fail::Unexpected));
    }

    #[test]
    fn a_token_is_told_from_a_password() {
        let secret = |text: &str| Secret::new(text.into());
        assert!(matches!(Sign::of(&secret("microsoft")), Sign::Password("microsoft")));
        assert!(matches!(Sign::of(&kept()), Sign::Kept));
        assert!(matches!(Sign::of(&given(&secret("a"), &secret("r"))), Sign::Given { access: "a", refresh: "r" }));
        assert_eq!(from_vault(to_vault("r").text()).unwrap().text(), "r");
        assert!(["r", "", kept().text(), "\nmicrosoft\na\nb"].iter().all(|text| from_vault(text).is_none()));
    }
}
