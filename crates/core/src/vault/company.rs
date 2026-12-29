//! Signing in on the page of the user's company: a Bitwarden server that leaves it to somebody else to say who its people are ("SSO") lets nobody in with a password.
//! The user goes to **that server's own web page** in their browser, which sends them where they sign in at work and comes back to a port of this PC with a code. What the
//! code is changed for is a [`Want::Company`](super::door::Want::Company). It lets lumbak in and opens nothing: the master password is asked for after it.
//!
//! The page is made here and only here, out of a [`Server`] that was looked at: never an address that a server sent.
use super::ciphers::{Raw, same};
use super::door::{address, form, own};
use super::{Fail, Secret, Server, wipe};
use crate::back::{heard, url64};
use crate::json::Json;

/// The only ports that both kinds of server let the one lumbak goes as come back to, and as `localhost`: they look at the text.
pub const PORTS: std::ops::RangeInclusive<u16> = 8065..=8070;
/// How long the user has for all of it, s: with the browser, and with each of the steps after it.
pub const WAITS: u64 = 10 * 60;

/// What the page writes after the state, to say which organisation it was.
const OF: &[u8] = b"_identifier=";
/// Some servers say this one to everybody, whoever they are: it goes to the page, that asks nothing then, and it says nothing of whether there is a company.
const ANYBODY: &str = "00000000-01dc-01dc-01dc-000000000000";
/// No organisation's name for this is longer.
const NAME: usize = 256;

/// One going to the page and back.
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
        Some(Trip { port, state: letters(&mut random)?, verifier: letters(&mut random)? })
    }

    pub(super) fn back(&self) -> String {
        format!("http://localhost:{}", self.port)
    }

    pub(super) fn verifier(&self) -> &Secret {
        &self.verifier
    }

    /// The page the user signs in on. `of`: the organisation, if it is known; else the page finds it by the email, or asks for it.
    pub fn page(&self, server: &Server, email: &str, of: Option<&str>, sha256: impl Fn(&[u8]) -> Option<[u8; 32]>) -> Result<Secret, Fail> {
        let host = match server {
            Server::Com => "vault.bitwarden.com",
            Server::Eu => "vault.bitwarden.eu",
            Server::Own(host) => own(host)?,
        };
        let (email, back) = (address(email)?, self.back());
        let challenge = url64(&sha256(self.verifier.text().as_bytes()).ok_or(Fail::Changed)?);
        let mut all = vec![("clientId", "cli"), ("redirectUri", &back), ("state", self.state.text()), ("codeChallenge", &challenge), ("email", email.text())];
        all.extend(of.map(|of| ("identifier", of)));
        Ok(Secret::new(["https://", host, "/#/sso?", form(&all).text()].concat()))
    }

    /// What was asked of the port: the code, or [`Fail::Denied`]. None: it isn't the answer that is waited for, whoever sent it.
    pub fn hears(&self, request: &[u8]) -> Option<Result<Secret, Fail>> {
        let mine = |state: &[u8]| {
            let end = state.windows(OF.len()).position(|part| part == OF).unwrap_or(state.len());
            same(&state[..end], self.state.text().as_bytes())
        };
        heard(request, mine).map(|came| came.map_err(|_| Fail::Denied))
    }
}

/// 64 of them, all as likely.
fn letters(random: &mut impl FnMut(&mut [u8]) -> bool) -> Option<Secret> {
    const ALL: &[u8; 62] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    const MANY: usize = 64;
    let (mut out, mut some) = (String::with_capacity(MANY), [0; MANY]);
    // (One byte in 32 is none of them. It never takes more than a few turns.)
    for _ in 0..16 {
        if out.len() == MANY || !random(&mut some) {
            break;
        }
        let good = some.iter().filter(|b| **b < 248).map(|b| char::from(ALL[usize::from(b % 62)]));
        out.extend(good.take(MANY - out.len()));
    }
    wipe(&mut some);
    let out = Secret::new(out);
    (out.text().len() == MANY).then_some(out)
}

/// What the server tells of an email's domain ([`Want::Domains`](super::door::Want::Domains)).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Company {
    /// Its people come in through their company. Else nobody knows, and the user says it.
    pub sure: bool,
    /// Which one, for the page not to ask.
    pub of: Option<String>,
}

/// **Whatever comes, there is an answer**: a server that doesn't tell, or not in a way that is known, is one where the user says it.
pub fn company(status: u32, answer: &Raw) -> Company {
    let Some(said) = (status == 200).then(|| str::from_utf8(answer).ok().and_then(Json::of)).flatten() else { return Company::default() };
    let get = |json: Json, name: &str| json.entries().find(|(n, _)| n.eq_ignore_ascii_case(name)).and_then(|(_, value)| value.text());
    let list = said.entries().find(|(n, _)| n.eq_ignore_ascii_case("data")).map_or(said, |(_, list)| list);
    let good = |of: &String| !of.is_empty() && of.len() <= NAME && !of.chars().any(char::is_control);
    let mut all: Vec<String> = list.items().filter_map(|one| get(one, "organizationIdentifier")).filter(good).collect();
    all.dedup();
    let sure = all.iter().any(|of| !of.eq_ignore_ascii_case(ANYBODY));
    // (Of several, the page asks.)
    Company { sure, of: all.pop().filter(|_| all.is_empty()) }
}

/// Whose a session is, as its own token says: it came straight from the server, so it isn't verified. None: it doesn't say.
pub fn whose(access: &Secret) -> Option<Secret> {
    let claims = Secret::new(crate::ai::readers::claims(access.text())?);
    address(Secret::new(Json::of(claims.text())?.get("email")?.text()?).text()).ok()
}

/// Whether both are the same account's.
pub fn is(email: &str, other: &str) -> bool {
    matches!((address(email), address(other)), (Ok(a), Ok(b)) if a.text() == b.text())
}

#[cfg(test)]
mod tests;
