//! Bitwarden's door: **all that is ever asked of its servers**, and what each answer means. `docs/PASSWORDS.md` tells what is sent, and where.
//!
//! The list is [`Want`] and there is no other: a [`Request`] can only be made here, out of one of them and a [`Server`], so nothing in lumbak can
//! send anything of a vault to an address of its own. Only [`Want::Write`] changes anything in the vault, and **none deletes an item for good**.
use super::bitwarden::{Kdf, salt};
use super::ciphers::Raw;
use super::write::{Sent, Write};
use super::{Fail, Id, Secret, Server, Step, wipe};
use crate::json::Json;
use std::borrow::Cow;
use std::time::Duration;

/// What the server demands to be told of who asks: it knows its own programs only, and answers no other. Lumbak borrows the name of the one that is meant to be run by
/// others, and is honest in the rest (the device is called "lumbak", and so does its `User-Agent` say).
///
/// **If they get old**: the server refuses a version it thinks too old, and nobody signs in ([`Fail::Changed`]; what is on the PC goes on opening). An account of the
/// second format wants 2026.10.1 at least. A newer one may only be said once lumbak reads all that such a version is sent.
const CLIENT: &str = "cli";
const CLIENT_VERSION: &str = "2026.11.2";
/// "The command line, on Windows", in the server's own list.
const DEVICE_TYPE: &str = "23";
const DEVICE_NAME: &str = "lumbak";

/// What an answer may have, at most. (The copy on the PC has 64 MB for all of it.)
const SMALL: usize = 64 << 10;
const WHOLE: usize = 60 << 20;
/// One item. (Its notes and its fields come twice.)
const ITEM: usize = 4 << 20;
/// No token, code or key is longer.
const LONG: usize = 16 << 10;

/// The codes of the ways of the second step, as the server numbers them.
const AUTHENTICATOR: &str = "0";
const MAIL: &str = "1";
const YUBIKEY: &str = "3";

/// All there is to ask.
pub enum Want<'a> {
    /// What the password goes through, before anything of it is sent. `old`: at the address the servers had for it before.
    Prelogin { email: &'a str, old: bool },
    /// To sign in: with the hash of the master password, never with it; and what its second step asked for.
    Password { email: &'a str, hash: &'a Secret, device: &'a str, second: Option<(Step, &'a Secret)> },
    /// The same with the account's own API key.
    ApiKey { id: &'a Secret, secret: &'a Secret, device: &'a str },
    /// To go on being signed in.
    Refresh { token: &'a Secret },
    /// When the vault last changed.
    Revision { access: &'a Secret },
    /// The vault, sealed as it is.
    Sync { access: &'a Secret },
    /// One item, sealed as it is.
    Item { access: &'a Secret, id: &'a Id },
    /// What the user asked to be changed, with what [`Opened::sent`](super::item::Opened::sent) made of it.
    Write { access: &'a Secret, write: &'a Write, sent: &'a Sent },
}

/// What is done at an address. **It is as much a part of it as the path**: a `Post` where a `Put` goes deletes for good what was to go to the trash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Get,
    Post,
    Put,
    Delete,
}

impl Verb {
    pub fn name(self) -> &'static str {
        match self {
            Verb::Get => "GET",
            Verb::Post => "POST",
            Verb::Put => "PUT",
            Verb::Delete => "DELETE",
        }
    }
}

/// One of them, ready to go. (With no way to make another nor to change it, and no `Debug`.)
pub struct Request {
    verb: Verb,
    url: String,
    bearer: Option<Secret>,
    body: Option<(&'static str, Secret)>,
    pub most: usize,
    pub within: Duration,
}

impl Want<'_> {
    /// [`Fail::Address`]: that isn't a server, or that isn't an email.
    pub fn of(&self, server: &Server) -> Result<Request, Fail> {
        const FORM: &str = "application/x-www-form-urlencoded; charset=utf-8";
        const JSON: &str = "application/json; charset=utf-8";
        const TOKEN: &str = "/connect/token";
        let at = |list: &str, id: &Id, what: &str| Cow::Owned([list, id.text(), what].concat());
        let device = |id| [("deviceType", DEVICE_TYPE), ("deviceIdentifier", id), ("deviceName", DEVICE_NAME)];
        let (path, body): (Cow<str>, _) = match *self {
            Want::Prelogin { email, old } => {
                let email = address(email)?;
                // (It has nothing in it that would end the text it goes in: it was looked at.)
                let body = Secret::new(["{\"email\":\"", email.text(), "\"}"].concat());
                (if old { "/accounts/prelogin" } else { "/accounts/prelogin/password" }.into(), Some((JSON, body)))
            }
            Want::Password { email, hash, device: id, second } => {
                let email = address(email)?;
                // (As an authenticator shows them, "123 456", and as they are pasted.)
                let code = Secret::new(second.map_or(Vec::new(), |(_, code)| code.text().split_whitespace().collect()).concat());
                let mut all = vec![("grant_type", "password"), ("username", email.text()), ("password", hash.text()), ("scope", "api offline_access"), ("client_id", CLIENT)];
                all.extend(device(id));
                if let Some((step, _)) = second {
                    let way = match step {
                        Step::NewDevice => None,
                        Step::Authenticator => Some(AUTHENTICATOR),
                        Step::Mail => Some(MAIL),
                        Step::YubiKey => Some(YUBIKEY),
                        Step::NotHere => return Err(Fail::Wrong),
                    };
                    match way {
                        // (Not to be remembered: it is this PC's number that is kept, and what signs in.)
                        Some(way) => all.extend([("twoFactorToken", code.text()), ("twoFactorProvider", way), ("twoFactorRemember", "0")]),
                        None => all.push(("NewDeviceOtp", code.text())),
                    }
                }
                (TOKEN.into(), Some((FORM, form(&all))))
            }
            Want::ApiKey { id, secret, device: this } => {
                // (An organisation has one too, that is for something else.)
                if !id.text().starts_with("user.") || ![id, secret].iter().all(|text| plain(text.text())) {
                    return Err(Fail::Wrong);
                }
                let mut all = vec![("grant_type", "client_credentials"), ("client_id", id.text()), ("client_secret", secret.text()), ("scope", "api")];
                all.extend(device(this));
                (TOKEN.into(), Some((FORM, form(&all))))
            }
            Want::Refresh { token } => (TOKEN.into(), Some((FORM, form(&[("grant_type", "refresh_token"), ("client_id", CLIENT), ("refresh_token", token.text())])))),
            Want::Revision { .. } => ("/accounts/revision-date".into(), None),
            Want::Sync { .. } => ("/sync?excludeDomains=true".into(), None),
            Want::Item { id, .. } => (at("/ciphers/", id, "/details"), None),
            Want::Write { write, sent, .. } => {
                let path = match write {
                    Write::Save(draft) => draft.id().map_or("/ciphers".into(), |id| at("/ciphers/", id, "")),
                    Write::Favourite { id, .. } | Write::Move { id, .. } => at("/ciphers/", id, "/partial"),
                    Write::Trash(id) => at("/ciphers/", id, "/delete"),
                    Write::Restore(id) => at("/ciphers/", id, "/restore"),
                    Write::NewFolder(_) => "/folders".into(),
                    Write::NameFolder(id, _) | Write::DropFolder(id) => at("/folders/", id, ""),
                };
                (path, (!matches!(write, Write::DropFolder(_))).then(|| (JSON, Secret::new(sent.text().to_owned()))))
            }
        };
        let verb = match self {
            Want::Write { write: Write::DropFolder(_), .. } => Verb::Delete,
            Want::Write { write, .. } if write.of().is_some() => Verb::Put,
            _ if body.is_some() => Verb::Post,
            _ => Verb::Get,
        };
        let bearer = match self {
            Want::Revision { access } | Want::Sync { access } | Want::Item { access, .. } | Want::Write { access, .. } => Some(Secret::new(["Bearer ", access.text()].concat())),
            _ => None,
        };
        let base = match (server, bearer.is_some()) {
            (Server::Com, false) => "https://identity.bitwarden.com".into(),
            (Server::Com, true) => "https://api.bitwarden.com".into(),
            (Server::Eu, false) => "https://identity.bitwarden.eu".into(),
            (Server::Eu, true) => "https://api.bitwarden.eu".into(),
            (Server::Own(host), api) => ["https://", own(host)?, if api { "/api" } else { "/identity" }].concat(),
        };
        let (most, within) = match self {
            Want::Sync { .. } => (WHOLE, 120),
            Want::Item { .. } | Want::Write { .. } => (ITEM, 30),
            _ => (SMALL, 20),
        };
        Ok(Request { verb, url: base + &path, bearer, body, most, within: Duration::from_secs(within) })
    }
}

impl Request {
    pub fn verb(&self) -> Verb {
        self.verb
    }
    pub fn url(&self) -> &str {
        &self.url
    }
    pub fn body(&self) -> Option<&str> {
        self.body.as_ref().map(|(_, body)| body.text())
    }
    pub fn headers(&self) -> Vec<(&str, &str)> {
        let mut all = vec![("Accept", "application/json"), ("Bitwarden-Client-Name", CLIENT), ("Bitwarden-Client-Version", CLIENT_VERSION), ("Device-Type", DEVICE_TYPE)];
        all.extend(self.body.as_ref().map(|(kind, _)| ("Content-Type", *kind)));
        all.extend(self.bearer.as_ref().map(|bearer| ("Authorization", bearer.text())));
        all
    }
}

/// A server of the user's own: its host, and a port if it has one. Nothing before it, nothing after it.
fn own(host: &str) -> Result<&str, Fail> {
    let (name, port) = host.split_once(':').map_or((host, None), |(name, port)| (name, Some(port)));
    let part = |part: &str| !part.is_empty() && !part.starts_with('-') && !part.ends_with('-') && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let port = port.is_none_or(|port| port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok_and(|port| port > 0));
    if name.len() <= 253 && name.split('.').all(part) && port { Ok(host) } else { Err(Fail::Address) }
}

/// The email as the server knows it.
pub fn address(email: &str) -> Result<Secret, Fail> {
    let email = Secret::new(salt(None, email));
    let text = email.text();
    let whole = text.split_once('@').is_some_and(|(name, at)| !name.is_empty() && !at.is_empty() && !at.contains('@'));
    if whole && text.len() <= 256 && !text.chars().any(|c| c.is_control() || c.is_whitespace() || "\"\\".contains(c)) { Ok(email) } else { Err(Fail::Address) }
}

/// What can go in a header or in a line of the copy, as all tokens and keys are.
fn plain(text: &str) -> bool {
    !text.is_empty() && text.len() <= LONG && text.bytes().all(|b| b.is_ascii_graphic())
}

/// (With room for all of it from the start: what grows leaves a copy behind.)
pub(crate) fn form(all: &[(&str, &str)]) -> Secret {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(all.iter().map(|(name, value)| name.len() + 2 + value.len() * 3).sum());
    for (name, value) in all {
        if !out.is_empty() {
            out.push('&');
        }
        out.push_str(name);
        out.push('=');
        for b in value.bytes() {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                out.push(b.into());
            } else {
                out.extend(['%', HEX[usize::from(b >> 4)].into(), HEX[usize::from(b & 15)].into()]);
            }
        }
    }
    Secret::new(out)
}

// ---- What each answer means

/// What a server that didn't say yes means, whatever was asked.
fn refused(status: u32) -> Fail {
    match status {
        429 => Fail::Wait,
        408 | 500.. => Fail::Offline,
        401 => Fail::Wrong,
        // (A redirect too: nobody goes after it.)
        _ => Fail::Changed,
    }
}

/// The whole answer, if it is one. One that was cut short is the network's fault; and one that is no such thing, not.
fn whole(answer: &str) -> Result<Json<'_>, Fail> {
    Json::of(answer).ok_or(if answer.trim_start().starts_with(['{', '[']) { Fail::Offline } else { Fail::Changed })
}

fn text(answer: &Raw) -> Result<&str, Fail> {
    str::from_utf8(answer).map_err(|_| Fail::Changed)
}

/// (Some of its answers begin their names with a capital, and some servers don't.)
fn get<'a>(json: Json<'a>, name: &str) -> Option<Json<'a>> {
    json.entries().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, value)| value).filter(|value| !value.is_null())
}

/// What the password goes through, and with what. None: it isn't at that address ([`Want::Prelogin`]'s `old`).
pub fn prelogin(status: u32, answer: &Raw, email: &str) -> Result<Option<(Kdf, Secret)>, Fail> {
    match status {
        200 => {
            let said = whole(text(answer)?)?;
            let kdf = Kdf::read(get(said, "kdfSettings").unwrap_or(said))?;
            Ok(Some((kdf, Secret::new(salt(get(said, "salt").and_then(Json::text).as_deref(), email)))))
        }
        404 | 405 => Ok(None),
        _ => Err(refused(status)),
    }
}

/// What opens the server for a while, and what gets another once it is over (there is none with an API key).
pub struct Tokens {
    pub access: Secret,
    pub refresh: Option<Secret>,
}

pub enum Entry {
    In(Tokens),
    /// Not yet.
    Needs(Step),
}

/// Of the four that sign in. [`Fail::Wrong`]: the password isn't that, or the code; and of a [`Want::Refresh`], the session is over.
pub fn token(status: u32, answer: &Raw) -> Result<Entry, Fail> {
    if status == 200 {
        let said = whole(text(answer)?)?;
        let one = |name| get(said, name).and_then(Json::text).map(Secret::new);
        let access = one("access_token").filter(|token| plain(token.text())).ok_or(Fail::Changed)?;
        return Ok(Entry::In(Tokens { access, refresh: one("refresh_token").filter(|token| plain(token.text())) }));
    }
    if status != 400 {
        return Err(refused(status));
    }
    let said = whole(text(answer)?)?;
    let ways: Vec<String> = match get(said, "TwoFactorProviders2") {
        Some(ways) => ways.entries().map(|(way, _)| way).collect(),
        None => get(said, "TwoFactorProviders").into_iter().flat_map(Json::items).map(|way| way.text().unwrap_or_else(|| way.raw().to_owned())).collect(),
    };
    if !ways.is_empty() {
        let has = |way: &str| ways.iter().any(|w| w == way);
        return Ok(Entry::Needs(match () {
            () if has(AUTHENTICATOR) => Step::Authenticator,
            () if has(YUBIKEY) => Step::YubiKey,
            // (The server sends it by itself only when there is no other way. Asking for it is one request more than those there are.)
            () if has(MAIL) && ways.len() == 1 => Step::Mail,
            () => Step::NotHere,
        }));
    }
    let word = |json: Json, name| get(json, name).and_then(Json::text).unwrap_or_default().to_lowercase();
    let error = word(said, "error");
    let why = [word(said, "error_description"), get(said, "ErrorModel").map(|model| word(model, "Message")).unwrap_or_default()].join(" ");
    if why.contains("new device verification required") {
        return Ok(Entry::Needs(Step::NewDevice));
    }
    // An organisation that wants its own page. (An API key is let through.)
    if why.contains("sso authentication") {
        return Ok(Entry::Needs(Step::NotHere));
    }
    // (Some servers that aren't Bitwarden's own leave it empty.)
    Err(if ["", "invalid_grant", "invalid_client", "device_error"].contains(&&*error) { Fail::Wrong } else { Fail::Changed })
}

/// When the vault last changed, as the server counts it.
pub fn revision(status: u32, answer: &Raw) -> Result<i64, Fail> {
    match status {
        200 => whole(text(answer)?)?.number().map(|n| n as i64).ok_or(Fail::Changed),
        _ => Err(refused(status)),
    }
}

/// The vault, as it came. (What is in it is looked at by who opens it.)
pub fn sync(status: u32, answer: Raw) -> Result<Secret, Fail> {
    if status != 200 {
        return Err(refused(status));
    }
    whole(text(&answer)?)?;
    answer.text().ok_or(Fail::Changed)
}

/// One item, as it came. [`Fail::Gone`]: there is none, or it isn't the user's any more.
pub fn item(status: u32, answer: &Raw) -> Result<&str, Fail> {
    match status {
        200 => {
            let said = text(answer)?;
            get(whole(said)?, "id").map(|_| said).ok_or(Fail::Changed)
        }
        404 => Err(Fail::Gone),
        _ => Err(over(status)),
    }
}

/// What the server says of a [`Want::Write`]: the item or the folder as it is now, or nothing where it says nothing. **[`Fail::Offline`]: it isn't known whether it is
/// done**; with any other, it isn't.
pub fn written<'a>(status: u32, answer: &'a Raw, write: &Write) -> Result<&'a str, Fail> {
    match status {
        200..300 if matches!(write, Write::Trash(_) | Write::DropFolder(_)) => Ok(""),
        // (It said yes and not what to: that has to be looked at.)
        200..300 => text(answer).ok().filter(|said| Json::of(said).is_some_and(|said| get(said, "id").is_some())).ok_or(Fail::Offline),
        // (What it was to do away with isn't there.)
        404 if matches!(write, Write::DropFolder(_)) => Ok(""),
        404 => Err(Fail::Gone),
        400 if text(answer).is_ok_and(|said| said.to_lowercase().contains("out of date")) => Err(Fail::Conflict),
        400 | 403 => Err(Fail::Refused),
        _ => Err(over(status)),
    }
}

/// [`refused`], of one that goes with the session.
fn over(status: u32) -> Fail {
    if status == 401 { Fail::SignIn } else { refused(status) }
}

// ---- What is kept to go on being signed in

/// What a vault keeps to ask its server again, in its sealed copy.
pub struct Session {
    /// This PC's number, made once: with another, it would be a new device each time.
    pub device: String,
    /// When what is here had last changed ([`revision`]).
    pub revision: Option<i64>,
    pub way: Way,
}

pub enum Way {
    /// The user has to sign in again.
    Over,
    Refresh(Secret),
    ApiKey { id: Secret, secret: Secret },
}

impl Session {
    /// One thing a line.
    pub fn write(&self) -> Secret {
        let revision = self.revision.map_or(String::new(), |at| at.to_string());
        let (way, a, b) = match &self.way {
            Way::Over => ("over", "", ""),
            Way::Refresh(token) => ("refresh", token.text(), ""),
            Way::ApiKey { id, secret } => ("key", id.text(), secret.text()),
        };
        Secret::new([&self.device, &revision, way, a, b].join("\n"))
    }

    /// Back from [`Session::write`].
    pub fn read(kept: &str) -> Option<Session> {
        let mut lines = kept.split('\n');
        let device = lines.next().filter(|device| plain(device))?.to_owned();
        let revision = lines.next()?.parse().ok();
        let mut one = || lines.next().filter(|text| plain(text)).map(|text| Secret::new(text.to_owned()));
        let way = match one()?.text() {
            "refresh" => Way::Refresh(one()?),
            "key" => Way::ApiKey { id: one()?, secret: one()? },
            _ => Way::Over,
        };
        Some(Session { device, revision, way })
    }
}

/// A number for this PC, out of 16 bytes that nobody can guess, written as such numbers are.
pub fn device(mut random: [u8; 16]) -> String {
    random[6] = random[6] & 0x0f | 0x40;
    random[8] = random[8] & 0x3f | 0x80;
    let hex = random.map(|b| format!("{b:02x}")).concat();
    wipe(&mut random);
    [&hex[..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..]].join("-")
}

#[cfg(test)]
mod tests;
