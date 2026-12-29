//! The way back from a page that the user signs in on in their own browser: a port of this PC that the browser comes to with the answer. **It is there only while somebody
//! signs in**, it takes lines from this PC and no other, and it goes with whoever holds it.
//!
//! Anybody in this PC can say something to it, so of what comes only so much is read, for so long, and it is nobody's until who asked knows it for the answer
//! (`lumbak_core::back`). There is one answer, and after it the port isn't listened to any more.
use lumbak_core::mail::Secret;
use lumbak_core::vault::ciphers::Raw;
use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

/// How often it is seen whether they are back or have left.
const LOOKS: Duration = Duration::from_millis(100);
/// What whoever comes to the port may take: to say each thing, in all, and in bytes. (Browsers open lines that they say nothing on.)
const QUIET: Duration = Duration::from_millis(300);
const SAYS: Duration = Duration::from_secs(2);
const SAID: usize = 32 << 10;

pub struct Port {
    lines: Vec<TcpListener>,
    pub number: u16,
}

impl Port {
    /// Whichever is free, for a page that may come back to any.
    pub fn any() -> Option<Port> {
        let line = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).ok()?;
        Some(Port { number: line.local_addr().ok()?.port(), lines: vec![line] })
    }

    /// The first of these that is free, for a page that may only come back to one of them. `localhost` is two addresses, and a browser may begin with either: with
    /// another program in one of the two, it isn't free. None: none is.
    pub fn among(numbers: impl IntoIterator<Item = u16>) -> Option<Port> {
        numbers.into_iter().find_map(|number| {
            let four = TcpListener::bind((Ipv4Addr::LOCALHOST, number)).ok()?;
            let lines = match TcpListener::bind((Ipv6Addr::LOCALHOST, number)) {
                Ok(six) => vec![four, six],
                Err(taken) if matches!(taken.kind(), ErrorKind::AddrInUse | ErrorKind::PermissionDenied) => return None,
                // (A PC without the second.)
                Err(_) => vec![four],
            };
            Some(Port { lines, number })
        })
    }

    /// Until the browser is back with the answer, one line at a time. None: too long went by, or nobody waits for it any more (`goes_on`). `hears`: what a request is,
    /// if it is the answer. `tells`: what the browser says at the end, if it went well and if it didn't. Blocks: on a worker thread.
    pub fn waits<F>(&self, hears: impl Fn(&[u8]) -> Option<Result<Secret, F>>, goes_on: impl Fn() -> bool, within: Duration, tells: [&str; 2]) -> Option<Result<Secret, F>> {
        let end = Instant::now() + within;
        self.lines.iter().try_for_each(|line| line.set_nonblocking(true)).ok()?;
        while goes_on() && Instant::now() < end {
            let mut came = self.lines.iter().filter_map(|line| line.accept().ok()).peekable();
            if came.peek().is_none() {
                thread::sleep(LOOKS);
            }
            if let Some(answer) = came.find_map(|(line, _)| heard(line, &hears, tells)) {
                return Some(answer);
            }
        }
        None
    }
}

/// What one line says, answered. None: it isn't what is waited for, and the wait goes on.
fn heard<F>(mut line: TcpStream, hears: impl Fn(&[u8]) -> Option<Result<Secret, F>>, tells: [&str; 2]) -> Option<Result<Secret, F>> {
    // (It is born as the port is, without waiting.)
    line.set_nonblocking(false).ok()?;
    line.set_read_timeout(Some(QUIET)).ok()?;
    line.set_write_timeout(Some(QUIET)).ok()?;
    let (mut said, mut long, end) = (Raw::new(vec![0; SAID]), 0, Instant::now() + SAYS);
    while long < SAID && !said[..long].ends_with(b"\r\n\r\n") && Instant::now() < end {
        match line.read(&mut said.whole()[long..]) {
            Ok(more @ 1..) => long += more,
            _ => break,
        }
    }
    let came = hears(&said[..long]);
    let (status, text) = match &came {
        Some(Ok(_)) => ("200 OK", tells[0]),
        Some(Err(_)) => ("200 OK", tells[1]),
        None => ("404 Not Found", ""),
    };
    _ = line.write_all(page(status, text).as_bytes());
    came
}

/// What the browser shows: a line of ours, with no script and nothing of what was asked.
fn page(status: &str, text: &str) -> String {
    let body = format!("<!doctype html><meta charset=utf-8><title>lumbak</title><style>body{{font:18px 'Segoe UI',sans-serif;margin:20vh auto;max-width:30em;text-align:center;color-scheme:light dark}}</style><p>{text}");
    let head = "Content-Type: text/html; charset=utf-8\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'\r\nReferrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\nConnection: close";
    format!("HTTP/1.1 {status}\r\n{head}\r\nContent-Length: {}\r\n\r\n{body}", body.len())
}

/// (No browser opens: what comes to the port comes from the test, inside this PC.)
#[cfg(test)]
mod tests {
    use super::*;
    use lumbak_core::mail::Fail;
    use lumbak_core::mail::oauth::Trip;

    const TELLS: [&str; 2] = ["It went well", "It didn't"];
    const STATE: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

    /// A trip whose state and verifier are of 32 zeros.
    fn trip(port: &Port) -> Trip {
        Trip::new(port.number, |_| true).unwrap()
    }

    /// What the browser gets for that.
    fn goes(to: impl std::net::ToSocketAddrs, asks: &str) -> String {
        let mut line = TcpStream::connect(to).unwrap();
        line.write_all(format!("GET {asks} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes()).unwrap();
        let mut said = String::new();
        line.read_to_string(&mut said).unwrap();
        said
    }

    #[test]
    fn only_the_answer_that_is_waited_for_is_taken() {
        let port = Port::any().unwrap();
        let (trip, at) = (trip(&port), port.number);
        let browser = thread::spawn(move || [format!("/favicon.ico?state={STATE}&code=a"), "/?state=other&code=<b>".into(), format!("/?code=good&state={STATE}")].map(|asks| goes((Ipv4Addr::LOCALHOST, at), &asks)));
        let code = port.waits(|said| trip.hears(said), || true, Duration::from_secs(20), TELLS).unwrap().unwrap();
        assert_eq!(code.text(), "good");
        let [first, second, last] = browser.join().unwrap();
        assert!([&first, &second].iter().all(|said| said.starts_with("HTTP/1.1 404 ") && !said.contains("<b>")));
        assert!(last.starts_with("HTTP/1.1 200 ") && last.ends_with(TELLS[0]) && !last.contains("good") && !last.contains("<script"));
    }

    #[test]
    fn a_no_ends_it_and_so_does_leaving_or_taking_too_long() {
        let port = Port::any().unwrap();
        let (trip, at) = (trip(&port), port.number);
        let browser = thread::spawn(move || goes((Ipv4Addr::LOCALHOST, at), &format!("/?error=access_denied&state={STATE}")));
        let wait = |goes_on, within| port.waits(|said| trip.hears(said), || goes_on, Duration::from_secs(within), TELLS).map(Result::err);
        assert_eq!(wait(true, 20), Some(Some(Fail::Denied)));
        assert!(browser.join().unwrap().ends_with(TELLS[1]));
        assert_eq!([wait(false, 20), wait(true, 0)], [None; 2]);
    }

    /// (With ports that Windows gave a moment ago, and not the ones the browser comes back to: another program may have those.)
    #[test]
    fn one_that_is_taken_isnt_used_and_both_of_its_addresses_answer() {
        let taken = Port::any().unwrap();
        let free = Port::any().unwrap().number;
        let port = Port::among([taken.number, free]).unwrap();
        assert!(port.number == free && Port::among([taken.number, free]).is_none());
        let trip = trip(&port);
        if port.lines.len() == 2 {
            let browser = thread::spawn(move || goes((Ipv6Addr::LOCALHOST, free), &format!("/?code=six&state={STATE}")));
            assert!(port.waits(|said| trip.hears(said), || true, Duration::from_secs(20), TELLS).unwrap().is_ok_and(|code| code.text() == "six"));
            browser.join().unwrap();
        }
        // Gone with whoever had it.
        drop(port);
        assert!(TcpStream::connect((Ipv4Addr::LOCALHOST, free)).is_err());
    }
}
