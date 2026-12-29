//! What a browser brings back to a port of this PC, once the user signed in on somebody's page: OAuth 2.0's code with PKCE (RFC 7636), as a program of a PC does it
//! (RFC 8252). Who listens there is `lumbak_platform::back`.
//!
//! **Anybody in this PC can say something to that port**, so all of it is somebody else's until it has the state that only the answer has.
use crate::lumbi::wire::base64;
use crate::mail::Secret;
use crate::vault::ciphers::Raw;

/// The longest code or token that is taken.
pub(crate) const LONG: usize = 16 << 10;

/// What was asked of the port: the code, or what the page says went wrong. None: it isn't the answer that is waited for, whoever sent it. `mine`: whether that state is.
pub(crate) fn heard(request: &[u8], mine: impl Fn(&[u8]) -> bool) -> Option<Result<Secret, Secret>> {
    let end = request.windows(2).position(|two| two == b"\r\n")?;
    let line = std::str::from_utf8(&request[..end]).ok()?;
    let asked = line.strip_prefix("GET /?")?.strip_suffix(" HTTP/1.1")?;
    let one = |name: &str| {
        let mut all = asked.split('&').filter_map(|part| part.split_once('=')).filter(|(n, _)| *n == name);
        let (_, value) = all.next()?;
        // (Said twice, nobody knows which is the good one.)
        if all.next().is_some() { None } else { decoded(value) }
    };
    let word = |name| one(name)?.text().filter(|text| plain(text.text()));
    if !mine(&one("state")?) {
        return None;
    }
    match (word("error"), word("code")) {
        (Some(error), _) => Some(Err(error)),
        (None, code) => code.map(Ok),
    }
}

/// What a code or a token is made of.
pub(crate) fn plain(text: &str) -> bool {
    !text.is_empty() && text.len() <= LONG && text.bytes().all(|b| b.is_ascii_graphic())
}

/// Base 64 as it goes in an address, with nothing at its end.
pub(crate) fn url64(bytes: &[u8]) -> String {
    base64(bytes).trim_end_matches('=').replace('+', "-").replace('/', "_")
}

/// (With room for all of it from the start.)
fn decoded(value: &str) -> Option<Raw> {
    let hex = |b: u8| char::from(b).to_digit(16).map(|d| d as u8);
    let (mut out, mut bytes) = (Raw::new(Vec::with_capacity(value.len())), value.bytes());
    while let Some(b) = bytes.next() {
        out.add(&[if b == b'%' { hex(bytes.next()?)? << 4 | hex(bytes.next()?)? } else { b }]);
    }
    Some(out)
}
