//! What a vault of passwords needs of its server. Only the user's own lumbak asks it ([`Real`]).
//!
//! What may be asked, and of whom, isn't decided here: a [`Request`] is only made by `lumbak_core::vault::door`, out of its list.
use crate::{cng, http};
use lumbak_core::vault::ciphers::Raw;
use lumbak_core::vault::door::{Request, device};
use lumbak_core::vault::lock::Real;
use lumbak_core::vault::{Fail, wipe};

/// Asked of its server over HTTPS, with its certificate looked at and no redirect followed: the status and what it says. Blocks: on a worker thread.
pub fn carry(_: &Real, what: &Request) -> Result<(u32, Raw), Fail> {
    http::said(what.verb().name(), what.url(), &what.headers(), what.body(), what.most, what.within).map_err(|why| match why {
        http::Fail::Unreachable => Fail::Offline,
        http::Fail::Wrong => Fail::Address,
        http::Fail::TooBig | http::Fail::Answer(_) => Fail::Changed,
    })
}

/// A number for this PC, for a vault that hasn't one yet.
pub fn new_device() -> Option<String> {
    let mut some = [0; 16];
    let made = cng::random(&mut some).then(|| device(some));
    wipe(&mut some);
    made
}
