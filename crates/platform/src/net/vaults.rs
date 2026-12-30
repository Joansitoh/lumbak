//! What a vault of passwords needs of its server. Only the user's own lumbak asks it ([`Real`]).
//!
//! What may be asked, and of whom, isn't decided here: a [`Request`] is only made by `lumbak_core::vault::door`, out of its list.
use crate::back::Port;
use crate::{cng, http, wins};
use lumbak_core::vault::ciphers::Raw;
use lumbak_core::vault::door::{Request, device};
use lumbak_core::vault::lock::Real;
use lumbak_core::vault::{Fail, Secret, company, wipe};

/// Asked of its server over HTTPS, with its certificate looked at and no redirect followed: the status and what it says. Blocks: on a worker thread.
pub fn carry(_: &Real, what: &Request) -> Result<(u32, Raw), Fail> {
    http::said(what.verb().name(), what.url(), &what.headers(), what.body(), what.most, what.within).map_err(|why| match why {
        http::Fail::Unreachable => Fail::Offline,
        http::Fail::Wrong => Fail::Address,
        http::Fail::TooBig | http::Fail::Answer(_) => Fail::Changed,
    })
}

/// Where the browser comes back to from the company's page. None: other programs have them all.
pub fn port(_: &Real) -> Option<Port> {
    Port::among(company::PORTS)
}

/// The company's page, in the user's browser. (Only one that [`company::Trip::page`] made: it is of the vault's own server.)
pub fn opens(_: &Real, page: &Secret) {
    wins::launch(page.text());
}

/// A number for this PC, for a vault that hasn't one yet.
pub fn new_device() -> Option<String> {
    let mut some = [0; 16];
    let made = cng::random(&mut some).then(|| device(some));
    wipe(&mut some);
    made
}
