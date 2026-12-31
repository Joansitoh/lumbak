//! One question to a provider's API whose answer is read as it comes, and dropped at once when it isn't wanted any more.
//! WinHTTP by its asynchronous way: only so may a request be closed while it is waited for.
use crate::http::{self, Fail, address, lines};
use std::ffi::c_void;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::System::Threading::SetEvent;
use windows::core::{HSTRING, PCWSTR, h, w};

/// (`Wrote` and `Part`, of how many bytes and which kind, are a socket's.)
pub(crate) enum Came { Sent, Headers, More(usize), Read(usize), Wrote, Part(usize, WINHTTP_WEB_SOCKET_BUFFER_TYPE), Lost, Closed }

/// Whom Windows tells, and the event that has them look: none, for who waits for nothing else.
pub(crate) struct Tells { pub send: Sender<Came>, pub wakes: Option<HANDLE>, pub socket: bool }

struct Handle(*mut c_void);

impl Drop for Handle {
    fn drop(&mut self) { unsafe { _ = WinHttpCloseHandle(self.0) }; }
}

/// A request, what is heard of it, and what it is told by. It is over only once Windows says so: until then it may write in
/// what it was given.
pub(crate) struct Asked { pub request: *mut c_void, pub heard: Receiver<Came>, tells: *mut Tells }

impl Asked {
    pub fn new(request: *mut c_void, heard: Receiver<Came>, tells: *mut Tells) -> Self { Self { request, heard, tells } }

    fn wait(&self, live: &dyn Fn() -> bool, end: Instant) -> Result<Came, Fail> {
        loop {
            if !live() || Instant::now() > end { return Err(Fail::Unreachable); }
            match self.heard.recv_timeout(LOOK) {
                Ok(Came::Lost | Came::Closed) | Err(RecvTimeoutError::Disconnected) => return Err(Fail::Unreachable),
                Ok(came) => return Ok(came),
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
    }
}

impl Drop for Asked {
    fn drop(&mut self) {
        unsafe { _ = WinHttpCloseHandle(self.request) };
        loop {
            match self.heard.recv_timeout(Duration::from_secs(5)) {
                Ok(Came::Closed) => return drop(unsafe { Box::from_raw(self.tells) }),
                Ok(_) => {}
                // (It never said so. Then what it tells by isn't taken from it.)
                Err(_) => return,
            }
        }
    }
}

unsafe extern "system" fn told(_: *mut c_void, context: usize, status: u32, what: *mut c_void, long: u32) {
    let Some(tells) = (unsafe { (context as *const Tells).as_ref() }) else { return };
    let of = || unsafe { what.cast::<WINHTTP_WEB_SOCKET_STATUS>().as_ref() }.map_or(Came::Lost, |s| Came::Part(s.dwBytesTransferred as usize, s.eBufferType));
    _ = tells.send.send(match status {
        WINHTTP_CALLBACK_STATUS_SENDREQUEST_COMPLETE => Came::Sent,
        WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE => Came::Headers,
        WINHTTP_CALLBACK_STATUS_DATA_AVAILABLE => Came::More(unsafe { what.cast::<u32>().as_ref() }.map_or(0, |n| *n as usize)),
        WINHTTP_CALLBACK_STATUS_READ_COMPLETE if tells.socket => of(),
        WINHTTP_CALLBACK_STATUS_READ_COMPLETE => Came::Read(long as usize),
        WINHTTP_CALLBACK_STATUS_WRITE_COMPLETE => Came::Wrote,
        WINHTTP_CALLBACK_STATUS_REQUEST_ERROR => Came::Lost,
        WINHTTP_CALLBACK_STATUS_HANDLE_CLOSING => Came::Closed,
        _ => return,
    });
    if let Some(wakes) = tells.wakes { _ = unsafe { SetEvent(wakes) }; }
}

/// How it goes: what is done, that the handle closes, and what fails. (`WINHTTP_CALLBACK_FLAG_ALL_COMPLETIONS` and `_HANDLES`,
/// which the bindings lack.)
const HEARD: u32 = 0x007e_0000 | 0x0000_0c00;

/// How often it is looked at whether the answer is still wanted.
const LOOK: Duration = Duration::from_millis(30);
/// How long a model may think before its first word, or between two.
const QUIET: Duration = Duration::from_secs(120);

/// The address in its parts, and whether it is on this PC: that alone may go without HTTPS.
fn place(url: &str) -> Option<(String, u16, String, bool)> {
    let here = url.strip_prefix("http://localhost:").map(|rest| format!("https://localhost:{rest}"));
    let (host, port, path) = address(here.as_deref().unwrap_or(url))?;
    Some((host.into(), port, path.into(), here.is_some()))
}

/// `body` makes it a POST. `live`: it is still wanted. `sink` is given what comes, and says whether there may be more. It goes
/// nowhere else: with a key in it no redirect is followed.
pub fn ask(url: &str, headers: &[(&str, &str)], body: Option<&str>, live: &dyn Fn() -> bool, sink: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), Fail> {
    ask_with(url, headers, body.map(str::as_bytes), live, sink)
}

/// The same, with something that is no text.
pub(crate) fn ask_with(url: &str, headers: &[(&str, &str)], body: Option<&[u8]>, live: &dyn Fn() -> bool, sink: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), Fail> {
    // (Before the request, for it to outlive it.)
    let mut part = vec![0u8; 16 << 10];
    let end = Instant::now() + QUIET + QUIET;
    let (begun, status) = begin(url, headers, body, false, live, end)?;
    if status != 200 { return Err(Fail::Answer(status)); }
    let (asked, lost) = (&begun.asked, |_| Fail::Unreachable);
    loop {
        // (Asked for more than there is, a read waits for all of it: a word would be seen when the answer ends.)
        unsafe { WinHttpQueryDataAvailable(asked.request, std::ptr::null_mut()) }.map_err(lost)?;
        let Came::More(more) = asked.wait(live, end)? else { return Err(Fail::Unreachable) };
        if more == 0 { return Ok(()); }
        unsafe { WinHttpReadData(asked.request, part.as_mut_ptr().cast(), more.min(part.len()) as u32, std::ptr::null_mut()) }.map_err(lost)?;
        let Came::Read(n) = asked.wait(live, end)? else { return Err(Fail::Unreachable) };
        if n == 0 || !sink(&part[..n.min(part.len())]) { return Ok(()); }
    }
}

/// A request that was answered, and what it goes by, which is closed after it.
pub(crate) struct Begun { pub asked: Asked, _server: Handle, _session: Handle }

/// It is sent, and its answer has come as far as its status. `turns`: it asks to be a WebSocket from then on.
pub(crate) fn begin(url: &str, headers: &[(&str, &str)], body: Option<&[u8]>, turns: bool, live: &dyn Fn() -> bool, end: Instant) -> Result<(Begun, u32), Fail> {
    let (host, port, path, here) = place(url).ok_or(Fail::Wrong)?;
    let headers: Vec<u16> = lines(headers).ok_or(Fail::Wrong)?.encode_utf16().collect();
    let lost = |_| Fail::Unreachable;
    let handle = |h: *mut c_void| if h.is_null() { Err(Fail::Unreachable) } else { Ok(Handle(h)) };
    unsafe {
        let session = handle(if here { WinHttpOpen(w!("lumbak"), WINHTTP_ACCESS_TYPE_NO_PROXY, PCWSTR::null(), PCWSTR::null(), WINHTTP_FLAG_ASYNC) } else { http::session(h!("lumbak"), WINHTTP_FLAG_ASYNC) })?;
        WinHttpSetTimeouts(session.0, 10_000, 10_000, 30_000, QUIET.as_millis() as i32).map_err(lost)?;
        let server = handle(WinHttpConnect(session.0, &HSTRING::from(host), port, 0))?;
        let request = handle(WinHttpOpenRequest(server.0, if body.is_some() { w!("POST") } else { w!("GET") }, &HSTRING::from(path), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), if here { WINHTTP_OPEN_REQUEST_FLAGS(0) } else { WINHTTP_FLAG_SECURE }))?;
        let set = |option: u32, to: &[u8]| WinHttpSetOption(Some(request.0), option, Some(to)).map_err(lost);
        set(WINHTTP_OPTION_REDIRECT_POLICY, &WINHTTP_OPTION_REDIRECT_POLICY_NEVER.to_ne_bytes())?;
        set(WINHTTP_OPTION_DISABLE_FEATURE, &(WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION).to_ne_bytes())?;
        if turns { WinHttpSetOption(Some(request.0), WINHTTP_OPTION_UPGRADE_TO_WEB_SOCKET, None).map_err(lost)?; }
        let (send, heard) = channel();
        let tells = Box::into_raw(Box::new(Tells { send, wakes: None, socket: false }));
        let ready = set(WINHTTP_OPTION_CONTEXT_VALUE, &(tells as usize).to_ne_bytes()).is_ok()
            && WinHttpSetStatusCallback(request.0, Some(told), HEARD, 0).is_none_or(|f| f as usize != usize::MAX);
        if !ready { drop(Box::from_raw(tells)); return Err(Fail::Unreachable); }
        let asked = Asked::new(request.0, heard, tells);
        std::mem::forget(request);
        let long = body.map_or(0, <[u8]>::len) as u32;
        if !live() { return Err(Fail::Unreachable); }
        WinHttpSendRequest(asked.request, Some(&headers[..]).filter(|h| !h.is_empty()), body.map(|b| b.as_ptr().cast()), long, long, tells as usize).map_err(lost)?;
        while !matches!(asked.wait(live, end)?, Came::Sent) {}
        WinHttpReceiveResponse(asked.request, std::ptr::null_mut()).map_err(lost)?;
        while !matches!(asked.wait(live, end)?, Came::Headers) {}
        let (mut status, mut size) = (0u32, 4u32);
        WinHttpQueryHeaders(asked.request, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some((&raw mut status).cast()), &mut size, std::ptr::null_mut()).map_err(lost)?;
        Ok((Begun { asked, _server: server, _session: session }, status))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn only_this_pc_goes_without_https() {
        assert_eq!(place("http://localhost:11434/v1/models"), Some(("localhost".into(), 11434, "/v1/models".into(), true)));
        assert!(place("https://a.example/b").is_some_and(|p| !p.3));
        for bad in ["http://a.example/b", "http://localhost.evil.example:80/", "http://localhost:80@evil.example/", "http://127.0.0.1:80/"] { assert!(place(bad).is_none(), "{bad}"); }
    }

    /// With a server of our own on this PC, that answers in two pieces and then never ends: what comes is given as it comes,
    /// and once it isn't wanted it is let go at once.
    #[test]
    fn it_comes_in_pieces_and_is_dropped_at_once() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://localhost:{}/v1/x", server.local_addr().unwrap().port());
        lumbak_core::aside::spawn(move || {
            let (mut to, mut kept) = (server.accept().unwrap().0, [0u8; 2000]);
            let mut all = Vec::new();
            while !all.ends_with(b"{}") { let n = to.read(&mut kept).unwrap(); all.extend_from_slice(&kept[..n]); }
            assert!(String::from_utf8_lossy(&all).contains("X-Key: made-up"));
            to.write_all(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\none\r\n").unwrap();
            to.flush().unwrap();
            _ = to.read(&mut kept);
        });
        let (wanted, mut since, mut came) = (AtomicBool::new(true), None, Vec::new());
        let got = ask(&url, &[("X-Key", "made-up")], Some("{}"), &|| wanted.load(Ordering::Acquire), &mut |piece| {
            came.extend_from_slice(piece);
            since = Some(Instant::now());
            wanted.store(false, Ordering::Release);
            true
        });
        assert!(got.is_err() && came == b"one", "{got:?} {came:?}");
        assert!(since.unwrap().elapsed() < Duration::from_millis(100), "{:?}", since.unwrap().elapsed());
    }
}
