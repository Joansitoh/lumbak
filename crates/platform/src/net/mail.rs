//! The user's mailboxes, read: the connection and the password. What is asked and what the answers mean is
//! `lumbak_core::mail`'s: nothing changes a mailbox but what the user does to a message, and what one says is asked for only as they open it.
//!
//! **The password goes to its server and nowhere else**, inside TLS from the first byte (port 993): there is no other way in,
//! so none to fall back to. Windows' own sockets look at the certificate and its name, and with anything wrong in it there is
//! no connection. What fails is said by its kind, with nothing of what was read. Microsoft's mailboxes have no password but tokens, which are [`microsoft`]'s.
//!
//! Everything here blocks, for [`WITHIN`] at most (and [`sign`] for as long as the user takes): on a thread of its own. But for [`Live`], a line that is left open to hear of what
//! comes: while it is quiet nobody waits on it, it is Windows that tells ([`Live::waits`]).
use crate::vault;
use lumbak_core::mail::body::Body;
use lumbak_core::mail::imap::ear::{self, Ear, Mark, News, Wants};
use lumbak_core::mail::imap::{self, Key, Wire};
use lumbak_core::mail::oauth::{self, Sign};
use lumbak_core::mail::{Change, Fail, Inbox, Mailbox, PORT, Secret};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};
use windows::Networking::HostName;
use windows::Networking::Sockets::{SocketError, SocketErrorStatus, SocketProtectionLevel, SocketSslErrorSeverity, StreamSocket};
use windows::Storage::Streams::{DataReader, DataWriter, InputStreamOptions};
use windows::Win32::Globalization::{MULTI_BYTE_TO_WIDE_CHAR_FLAGS, MultiByteToWideChar};
use windows::core::{Error, HSTRING, Result as Got};

pub mod lock;
mod microsoft;
pub use microsoft::sign;

/// For all of a mailbox, and for each answer.
const WITHIN: Duration = Duration::from_secs(30);
const EACH: Duration = Duration::from_secs(12);
/// Only whether somebody is there.
const KNOCK: Duration = Duration::from_secs(8);
/// How much is taken at a time.
const PART: u32 = 16 << 10;

fn name(of: &Mailbox) -> String { format!("mail:{}", of.address()) }

/// The password kept for that mailbox; of Microsoft's, only that its tokens are looked for as they are needed.
pub fn key(of: &Mailbox) -> Option<Secret> { if of.is_microsoft() { Some(oauth::kept()) } else { vault::key(&name(of)).map(Secret::new).and_then(|kept| lock::opens(&name(of), kept)) } }

/// Keep it, or what Microsoft's page gave, in place of the one there was. False: Windows' vault wouldn't.
pub fn keep(of: &Mailbox, password: &Secret) -> bool {
    match (Sign::of(password), of.is_microsoft()) {
        (Sign::Password(password), false) => lock::seals(&name(of), password).is_some_and(|sealed| vault::keep(&name(of), sealed.text()).is_ok()),
        (Sign::Given { refresh, .. }, true) => microsoft::keep(of, refresh),
        _ => false,
    }
}

/// It is gone, also if there was none. False: it is still there.
pub fn forget(of: &Mailbox) -> bool { if of.is_microsoft() { microsoft::forget(of) } else { vault::forget(&name(of)).is_ok() } }

/// `does` that with what signs in to it. **A password never goes to Microsoft's, nor a token anywhere else.** With a token of before that isn't taken any more it is
/// done again, once, with a new one: only signing in is refused so, so nothing had been done yet.
fn signed<T>(of: &Mailbox, password: &Secret, mut does: impl FnMut(Key) -> Result<T, Fail>) -> Result<T, Fail> {
    // (Microsoft has just said that it is good: it is the mailbox that doesn't open.)
    let shut = |fail: Fail| if fail == Fail::Rejected { Fail::Shut } else { fail };
    match (Sign::of(password), of.is_microsoft()) {
        (Sign::Password(password), false) => does(Key::Password(password)),
        (Sign::Given { access, .. }, true) => does(Key::Token(access)).map_err(shut),
        (Sign::Kept, true) => {
            let (token, new) = microsoft::token(of, None)?;
            match does(Key::Token(token.text())) {
                Err(Fail::Rejected) if !new => does(Key::Token(microsoft::token(of, Some(&token))?.0.text())).map_err(shut),
                done => done.map_err(shut),
            }
        }
        _ => Err(Fail::SignIn),
    }
}

fn line(of: &Mailbox) -> Result<Line, Fail> { Line::to(of.server().ok_or(Fail::NoServer)?, WITHIN) }

/// The same mailbox with its server, looked for where a domain's usually is. The password has no part in it.
pub fn find(of: &Mailbox) -> Result<Mailbox, Fail> {
    let there = |server: &String| Line::to(server, KNOCK).and_then(|mut line| imap::greets(&mut line)).is_ok();
    let server = of.usual().into_iter().find(there).ok_or(Fail::NoServer)?;
    Mailbox::of(of.address(), &server)
}

/// Its last messages.
pub fn read(of: &Mailbox, password: &Secret) -> Result<Inbox, Fail> {
    signed(of, password, |key| imap::read(&mut line(of)?, &of.users(), key, crate::ai::now(), &text))
}

/// What one of its messages says: `which` is their numbering and its number.
pub fn open(of: &Mailbox, password: &Secret, which: (Option<u32>, u32)) -> Result<Body, Fail> {
    signed(of, password, |key| imap::open(&mut line(of)?, &of.users(), key, which, &text))
}

/// The user does that to one of its messages.
pub fn change(of: &Mailbox, password: &Secret, which: (Option<u32>, u32), what: Change) -> Result<(), Fail> {
    signed(of, password, |key| imap::change(&mut line(of)?, &of.users(), key, which, what))
}

/// What was asked of whoever listens.
#[derive(Clone)]
pub struct Asks {
    /// Up to where it was told. None: never.
    pub known: Option<Mark>,
    pub codes: bool,
    /// Those told that are still to be seen.
    pub told: Vec<u32>,
}

impl Asks {
    fn wants(&self) -> Wants<'_> { Wants { now: crate::ai::now(), decode: &text, codes: self.codes, told: &self.told } }
}

/// A mailbox that says by itself when something comes to it.
pub struct Live {
    line: Line,
    ear: Ear,
}

/// Listen to it: what has come since it was last told, up to where that is, and the line; none, if its server doesn't tell by itself.
pub fn listen(of: &Mailbox, password: &Secret, asks: &Asks) -> Result<(Option<Live>, Mark, News), Fail> {
    signed(of, password, |key| {
        let mut line = line(of)?;
        let (ear, news) = ear::begin(&mut line, &of.users(), key, asks.known, &asks.wants())?;
        let (idles, mark) = (ear.idles, ear.mark);
        Ok((idles.then_some(Live { line, ear }), mark, news))
    })
}

impl Live {
    /// Something has come of it ([`Live::has_come`]), or it is to be renewed. On a thread, as the rest.
    pub fn turn(&mut self, asks: &Asks, renew: bool) -> Result<(Mark, News), Fail> {
        self.line.end = Instant::now() + WITHIN;
        let news = self.ear.turn(&mut self.line, &asks.wants(), renew)?;
        Ok((self.ear.mark, news.unwrap_or_default()))
    }

    /// From now on nobody is at it: `tell` is called, from one of Windows' own threads, when something comes or the line ends.
    /// Returns at once. False: it can't be waited for.
    pub fn waits(&mut self, tell: impl FnOnce() + Send + 'static) -> bool {
        let (says, told) = channel();
        let asked = || self.line.reads.LoadAsync(PART)?.when(move |done| {
            _ = says.send(done);
            tell();
        });
        self.line.coming = asked().is_ok().then_some(told);
        self.line.coming.is_some()
    }

    /// Whether what it waited for is there. (Who tells may be late: it may have been seen to already.)
    pub fn has_come(&mut self) -> bool {
        if self.line.came.is_none() {
            self.line.came = self.line.coming.as_ref().and_then(|told| told.try_recv().ok());
        }
        self.line.came.is_some()
    }
}

/// The line to a server, closed when dropped.
struct Line {
    socket: StreamSocket,
    reads: DataReader,
    writes: DataWriter,
    end: Instant,
    /// What was asked for already, while nobody was at it (Windows takes one at a time); and what came of it.
    coming: Option<Receiver<Got<u32>>>,
    came: Option<Got<u32>>,
}

/// Wait for what Windows was asked: `asked` is given where to tell it. None: it took too long.
fn wait<T>(end: Instant, asked: impl FnOnce(Box<dyn FnOnce(Got<T>) + Send>) -> Got<()>) -> Option<Got<T>>
where
    T: Send + 'static,
{
    let (tell, told): (_, Receiver<Got<T>>) = channel();
    if let Err(e) = asked(Box::new(move |done| _ = tell.send(done))) {
        return Some(Err(e));
    }
    told.recv_timeout(EACH.min(end.saturating_duration_since(Instant::now()))).ok()
}

/// Why there is no line. A certificate that is wrong in any way is told apart from a server that isn't there.
fn failed(e: &Error) -> Fail {
    match SocketError::GetStatus(e.code().0) {
        Ok(SocketErrorStatus(status)) if (SocketErrorStatus::CertificateExpired.0..=SocketErrorStatus::CertificateIsInvalid.0).contains(&status) => Fail::Untrusted,
        _ => Fail::Offline,
    }
}

impl Line {
    fn to(server: &str, within: Duration) -> Result<Line, Fail> {
        let end = Instant::now() + within;
        let made = || -> Got<_> {
            let socket = StreamSocket::new()?;
            let (reads, writes) = (DataReader::CreateDataReader(&socket.InputStream()?)?, DataWriter::CreateDataWriter(&socket.OutputStream()?)?);
            // (What there is, without waiting for all the room to be full.)
            reads.SetInputStreamOptions(InputStreamOptions::Partial)?;
            Ok((Line { socket, reads, writes, end, coming: None, came: None }, HostName::CreateHostName(&HSTRING::from(server))?))
        };
        let (line, host) = made().map_err(|_| Fail::Offline)?;
        // With nothing told to be ignored, a certificate that isn't good is no connection.
        let connects = wait(end, |tell| line.socket.ConnectWithProtectionLevelAsync(&host, &HSTRING::from(PORT.to_string()), SocketProtectionLevel::Tls12)?.when(tell));
        connects.ok_or(Fail::Offline)?.map_err(|e| failed(&e))?;
        if line.is_safe().unwrap_or(false) { Ok(line) } else { Err(Fail::Untrusted) }
    }

    /// How long an answer may still take.
    fn left(&self) -> Duration { EACH.min(self.end.saturating_duration_since(Instant::now())) }

    /// Asked again of what came of it, before anything is said there: no complaint about the certificate, and none of the old
    /// ways, which Windows' `Tls12` lets in too.
    fn is_safe(&self) -> Got<bool> {
        type Level = SocketProtectionLevel;
        let is = self.socket.Information()?;
        let old = [Level::PlainSocket, Level::SslAllowNullEncryption, Level::Ssl3AllowWeakEncryption, Level::Tls10, Level::Tls11];
        Ok(is.ServerCertificateErrorSeverity()? == SocketSslErrorSeverity::None && !old.contains(&is.ProtectionLevel()?))
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        // (Also what it was still waiting for.)
        _ = self.socket.Close();
    }
}

impl Wire for Line {
    fn send(&mut self, bytes: &[u8]) -> Result<(), Fail> {
        self.writes.WriteBytes(bytes).map_err(|_| Fail::Offline)?;
        let sent = wait(self.end, |tell| self.writes.StoreAsync()?.when(tell));
        if matches!(sent, Some(Ok(many)) if many as usize == bytes.len()) { Ok(()) } else { Err(Fail::Offline) }
    }

    fn receive(&mut self, into: &mut Vec<u8>) -> Result<(), Fail> {
        let came = match (self.came.take(), self.coming.take()) {
            (Some(came), _) => Some(came),
            (None, Some(coming)) => coming.recv_timeout(self.left()).ok(),
            (None, None) => wait(self.end, |tell| self.reads.LoadAsync(PART)?.when(tell)),
        };
        let Some(Ok(many @ 1..=PART)) = came else { return Err(Fail::Offline) };
        let mut part = vec![0; many as usize];
        self.reads.ReadBytes(&mut part).map_err(|_| Fail::Offline)?;
        into.append(&mut part);
        Ok(())
    }
}

/// Text in one of Windows' code pages; what has no sense in it, as Windows writes that.
fn text(page: u32, bytes: &[u8]) -> String {
    let flags = MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0);
    let long = unsafe { MultiByteToWideChar(page, flags, bytes, None) };
    let mut wide = vec![0; long.max(0) as usize];
    let long = unsafe { MultiByteToWideChar(page, flags, bytes, Some(&mut wide)) };
    String::from_utf16_lossy(&wide[..long.clamp(0, wide.len() as i32) as usize])
}

/// (None of these opens a connection or looks at the vault.)
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_mail_is_written_in_is_one_windows_knows() {
        assert_eq!(text(1252, b"caf\xE9 \x80"), "café €");
        assert_eq!(text(28605, b"\xA4"), "€"); // iso-8859-15
        assert_eq!(text(1251, b"\xCF\xF0\xE8\xE2\xE5\xF2"), "Привет");
        assert_eq!(text(20866, b"\xF0\xD2\xC9\xD7\xC5\xD4"), "Привет");
        assert_eq!(text(932, b"\x93\xFA\x96\x7B"), "日本");
        assert_eq!(text(50220, b"\x1B$BF|K\\\x1B(B"), "日本");
        assert_eq!(text(20932, b"\xC6\xFC\xCB\xDC"), "日本");
        assert_eq!(text(54936, b"\xD6\xD0\xCE\xC4"), "中文");
        assert_eq!(text(950, b"\xA4\xA4\xA4\xE5"), "中文");
        assert_eq!(text(949, b"\xC7\xD1\xB1\xDB"), "한글");
    }

    #[test]
    fn what_can_not_be_read_is_nothing_worse() {
        assert_eq!((text(1252, b""), text(99999, b"abc")), (String::new(), String::new()));
        _ = text(932, b"\x93");
    }

    #[test]
    fn a_mailbox_with_no_server_is_not_asked() {
        assert_eq!(read(&Mailbox::of("a@example.com", "").unwrap(), &Secret::new("p".into())).err(), Some(Fail::NoServer));
    }

    #[test]
    fn a_token_goes_to_no_server_but_microsofts() {
        let own = Mailbox::of("a@example.com", "mail.example.com").unwrap();
        for token in [oauth::kept(), oauth::given(&Secret::new("a".into()), &Secret::new("r".into()))] {
            assert_eq!(signed(&own, &token, |_| -> Result<(), Fail> { panic!("it was sent") }), Err(Fail::SignIn));
            assert!(!keep(&own, &token));
        }
        assert_eq!(signed(&own, &Secret::new("p".into()), |key| Ok(matches!(key, Key::Password("p")))), Ok(true));
    }

    #[test]
    fn its_password_has_a_name_of_its_own() {
        assert_eq!(vault::ours(&name(&Mailbox::of("Ana@Example.com", "mail.example.com").unwrap())), "lumbak:mail:Ana@example.com");
    }

    #[test]
    fn what_is_waited_for_has_an_end() {
        let start = Instant::now();
        assert!(wait::<()>(start + Duration::from_millis(20), |_never| Ok(())).is_none());
        assert!(start.elapsed() < EACH);
    }

    #[test]
    fn a_wrong_certificate_is_told_apart() {
        const TRUST_E_CERT_UNTRUSTED_ROOT: i32 = 0x800B_0109_u32 as i32;
        const CERT_E_CN_NO_MATCH: i32 = 0x800B_010F_u32 as i32;
        const WSAECONNREFUSED: i32 = 0x8007_274D_u32 as i32;
        let kinds = [TRUST_E_CERT_UNTRUSTED_ROOT, CERT_E_CN_NO_MATCH, WSAECONNREFUSED].map(|code| failed(&Error::from_hresult(windows::core::HRESULT(code))));
        assert_eq!(kinds, [Fail::Untrusted, Fail::Untrusted, Fail::Offline]);
    }
}
