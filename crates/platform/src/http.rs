//! One question to a server, over HTTPS, and all of its answer. For the updater, the AI widget and the vaults of passwords.
//!
//! WinHTTP and not `Windows.Web.Http`: it can simply be waited for, on a thread with no COM; it says itself how redirects
//! go and gives the bytes as they come, to stop at the ceiling. Everything here blocks: on a thread of its own.
use lumbak_core::vault::ciphers::Raw;
use lumbak_core::vault::wipe_units;
use std::ffi::c_void;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{ERROR_INVALID_PARAMETER, GetLastError, GlobalFree, HGLOBAL};
use windows::Win32::Networking::WinHttp::{
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ACCESS_TYPE_NAMED_PROXY, WINHTTP_CURRENT_USER_IE_PROXY_CONFIG, WINHTTP_DISABLE_AUTHENTICATION, WINHTTP_DISABLE_COOKIES, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_DISABLE_FEATURE,
    WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP, WINHTTP_OPTION_REDIRECT_POLICY_NEVER, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect, WinHttpGetIEProxyConfigForCurrentUser, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts,
};
use windows::core::{HSTRING, PCWSTR, PWSTR};

/// Why there is no answer. (It says nothing of what was asked: that may have a key in it.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fail {
    /// The address, or a header, isn't one of ours.
    Wrong,
    /// No network, no such server, no answer in time, a certificate that is not good.
    Unreachable,
    /// The server said something else than 200.
    Answer(u32),
    TooBig,
}

/// `https://host[:port]/path` in its three parts. Anything else is no address of ours: no other scheme, no user
/// and password before the host, nothing that is not plain letters.
pub(crate) fn address(url: &str) -> Option<(&str, u16, &str)> {
    let rest = url.strip_prefix("https://")?;
    let (host, path) = rest.split_at(rest.find('/')?);
    let (host, port) = match host.split_once(':') {
        Some((host, port)) => (host, port.parse().ok()?),
        None => (host, 443),
    };
    let plain = !host.is_empty() && host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-');
    (plain && path.bytes().all(|b| b.is_ascii_graphic() && b != b'#')).then_some((host, port, path))
}

/// The header that WinHTTP writes itself, from what it was opened with.
const AGENT: &str = "User-Agent";

/// The headers as they are sent. None: one has in it what would end it and begin another. (One may be a key: it is made with room for all of it,
/// for no piece to be left behind.)
pub(crate) fn lines(headers: &[(&str, &str)]) -> Option<String> {
    let plain = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_graphic() || b == b' ');
    headers.iter().all(|(name, value)| plain(name) && plain(value)).then(|| {
        let sent: Vec<&str> = headers.iter().filter(|(name, _)| *name != AGENT).flat_map(|(name, value)| [*name, ": ", *value, "\r\n"]).collect();
        sent.concat()
    })
}

/// Text as Windows has it, cleared once done with.
struct Units(Vec<u16>);

impl Drop for Units {
    fn drop(&mut self) {
        wipe_units(&mut self.0);
    }
}

/// WinHTTP's handles, closed when dropped.
struct Handle(*mut c_void);

impl Handle {
    fn new(handle: *mut c_void) -> Result<Handle, Fail> {
        if handle.is_null() { Err(Fail::Unreachable) } else { Ok(Handle(handle)) }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { _ = WinHttpCloseHandle(self.0) };
    }
}

/// By the proxy that the user has, if they have one, and with `flags`. Null: it can't be.
///
/// Of a list of what doesn't go by the proxy with something in it that it can't read, as the "::1" that some programs write there, WinHTTP takes nothing at all, and
/// nothing of ours would ever go out: it is given the list without that.
pub(crate) unsafe fn session(agent: &HSTRING, flags: u32) -> *mut c_void {
    let auto = unsafe { WinHttpOpen(agent, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), flags) };
    if !auto.is_null() || unsafe { GetLastError() } != ERROR_INVALID_PARAMETER { return auto }
    let mut set = WINHTTP_CURRENT_USER_IE_PROXY_CONFIG::default();
    if unsafe { WinHttpGetIEProxyConfigForCurrentUser(&mut set) }.is_err() { return auto }
    // (They are ours to let go of.)
    let [_, proxy, but] = [set.lpszAutoConfigUrl, set.lpszProxy, set.lpszProxyBypass].map(|text: PWSTR| {
        if text.is_null() { return String::new() }
        let said = unsafe { text.to_string() }.unwrap_or_default();
        _ = unsafe { GlobalFree(Some(HGLOBAL(text.0.cast()))) };
        said
    });
    if proxy.is_empty() { return auto }
    let but = HSTRING::from(readable(&but));
    unsafe { WinHttpOpen(agent, WINHTTP_ACCESS_TYPE_NAMED_PROXY, &HSTRING::from(proxy), if but.is_empty() { PCWSTR::null() } else { PCWSTR(but.as_ptr()) }, flags) }
}

/// Those of that list that WinHTTP can read: none of an address of the newer kind.
fn readable(but: &str) -> String {
    but.split(|c: char| c == ';' || c.is_whitespace()).filter(|one| !one.is_empty() && one.matches(':').count() < 2).collect::<Vec<_>>().join(";")
}

/// What is at `url`, all of it: `most` bytes at most, and no longer than `within` (each wait for the server ends
/// after ten seconds by itself). Https only; no cookies, no signing in. With `headers` it goes to that server and to no
/// other: WinHTTP would take them along, and there may be a key among them. With none, also where the server sends us on to.
pub fn get(url: &str, headers: &[(&str, &str)], most: usize, within: Duration) -> Result<Vec<u8>, Fail> {
    ask(url, headers, None, most, within)
}

/// The same, with something to say: a `body` makes it a POST, which goes nowhere else either.
pub fn ask(url: &str, headers: &[(&str, &str)], body: Option<&str>, most: usize, within: Duration) -> Result<Vec<u8>, Fail> {
    match said(if body.is_some() { "POST" } else { "GET" }, url, headers, body, most, within)? {
        (200, answer) => Ok(answer.bare()),
        (status, _) => Err(Fail::Answer(status)),
    }
}

/// What a server says with something else than 200 is short.
const REFUSAL: usize = 64 << 10;

/// The same, with whatever the server says: its status and its answer, which for some is in the body of a 400. **All that is ours of it is wiped**: what is sent and
/// what comes. (What Windows keeps of it while it goes is Windows'.)
pub fn said(verb: &str, url: &str, headers: &[(&str, &str)], body: Option<&str>, most: usize, within: Duration) -> Result<(u32, Raw), Fail> {
    told(verb, url, headers, body, (most, within), &|_, _| {})
}

/// The same, and `came` hears as it comes: how many bytes there are, and of how many, if the server said.
pub fn told(verb: &str, url: &str, headers: &[(&str, &str)], body: Option<&str>, (most, within): (usize, Duration), came: &dyn Fn(usize, Option<usize>)) -> Result<(u32, Raw), Fail> {
    let mut all = Raw::default();
    let status = flow(verb, url, headers, body, within, &mut |status, piece, whole| {
        let most = if status == 200 { most } else { most.min(REFUSAL) };
        if all.len() + piece.len() > most { return Err(Fail::TooBig); }
        all.grow(piece);
        came(all.len(), whole);
        Ok(())
    })?;
    Ok((status, all))
}

/// That part of what is at `url`, from one byte to before another, as it comes and kept nowhere: `sink` says whether to go on.
pub fn part(url: &str, of: std::ops::Range<u64>, within: Duration, sink: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), Fail> {
    let of = format!("bytes={}-{}", of.start, of.end.saturating_sub(1));
    flow("GET", url, &[("Range", &of)], None, within, &mut |status, piece, _| if status != 206 { Err(Fail::Answer(status)) } else if sink(piece) { Ok(()) } else { Err(Fail::TooBig) }).map(|_| ())
}

/// A piece of an answer: with which status, and of how many bytes in all, if the server said.
type Piece<'a> = &'a mut dyn FnMut(u32, &[u8], Option<usize>) -> Result<(), Fail>;

fn flow(verb: &str, url: &str, headers: &[(&str, &str)], body: Option<&str>, within: Duration, sink: Piece) -> Result<u32, Fail> {
    let (host, port, path) = address(url).ok_or(Fail::Wrong)?;
    // (Some servers only answer a program of their own.)
    let agent = headers.iter().find(|(name, _)| *name == AGENT).map_or("lumbak", |h| h.1);
    let lines = Raw::new(lines(headers).ok_or(Fail::Wrong)?.into_bytes());
    // (Plain letters, one unit each: it doesn't grow either.)
    let headers = Units(lines.iter().map(|b| u16::from(*b)).collect());
    let stays = !headers.0.is_empty() || body.is_some();
    let lost = |_| Fail::Unreachable;
    let end = Instant::now() + within;
    unsafe {
        // (It says "lumbak" and nothing of the PC nor of who uses it.)
        let session = Handle::new(self::session(&HSTRING::from(agent), 0))?;
        WinHttpSetTimeouts(session.0, 10_000, 10_000, 10_000, 10_000).map_err(lost)?;
        let server = Handle::new(WinHttpConnect(session.0, &HSTRING::from(host), port, 0))?;
        let request = Handle::new(WinHttpOpenRequest(server.0, &HSTRING::from(verb), &HSTRING::from(path), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE))?;
        let set = |option: u32, to: u32| WinHttpSetOption(Some(request.0), option, Some(&to.to_ne_bytes())).map_err(lost);
        set(WINHTTP_OPTION_REDIRECT_POLICY, if stays { WINHTTP_OPTION_REDIRECT_POLICY_NEVER } else { WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP })?;
        set(WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION)?;
        let long = body.map_or(0, str::len) as u32;
        WinHttpSendRequest(request.0, Some(&headers.0[..]).filter(|h| !h.is_empty()), body.map(|b| b.as_ptr().cast()), long, long, 0).map_err(lost)?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(lost)?;
        let (mut status, mut size) = (0u32, 4u32);
        let what = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
        WinHttpQueryHeaders(request.0, what, PCWSTR::null(), Some((&raw mut status).cast()), &mut size, std::ptr::null_mut()).map_err(lost)?;
        // (Only to say how far it is: what is taken goes by who takes it.)
        let (mut whole, mut size) = (0u32, 4u32);
        let of = WinHttpQueryHeaders(request.0, WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some((&raw mut whole).cast()), &mut size, std::ptr::null_mut());
        let whole = of.is_ok().then_some(whole as usize);
        // (One cut short needs no word of its own: whoever asked looks at what came.)
        let mut part = Raw::new(vec![0u8; 64 << 10]);
        loop {
            let mut read = 0;
            WinHttpReadData(request.0, part.whole().as_mut_ptr().cast(), part.len() as u32, &mut read).map_err(lost)?;
            if read == 0 {
                return Ok(status);
            }
            sink(status, &part[..read as usize], whole)?;
            if Instant::now() > end {
                return Err(Fail::Unreachable);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_https_addresses() {
        assert_eq!(address("https://a.example/b/c.exe?d=1"), Some(("a.example", 443, "/b/c.exe?d=1")));
        assert_eq!(address("https://a-b:8443/"), Some(("a-b", 8443, "/")));
        for bad in ["", "http://a/b", "HTTPS://a/b", "ftp://a/b", "file:///c:/a", "https://", "https:///b", "https://a", "https://u:p@a/b", "https://a:x/b", "https://a:99999/b", "https://a/b c", "https://a/b\r\nX: y", "https://ñ/b", "https://a\\b/c"] {
            assert_eq!(address(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_proxys_list_goes_without_what_windows_cant_read() {
        assert_eq!(readable("<local>;localhost;127.0.0.1;::1;[::1]; *.a.example  b.example:80;"), "<local>;localhost;127.0.0.1;*.a.example;b.example:80");
        assert_eq!(readable("::1"), "");
        // (Windows takes it so, and not as it was. Nothing is asked of anybody.)
        let opens = |but: &str| unsafe { Handle::new(WinHttpOpen(&HSTRING::from("lumbak"), WINHTTP_ACCESS_TYPE_NAMED_PROXY, &HSTRING::from("127.0.0.1:9"), &HSTRING::from(but), 0)) }.is_ok();
        assert!(opens(&readable("<local>;127.0.0.1;::1")) && !opens("<local>;127.0.0.1;::1"));
        // Whatever this PC has.
        assert!(!unsafe { session(&HSTRING::from("lumbak"), 0) }.is_null());
    }

    #[test]
    fn a_header_can_not_bring_another() {
        assert_eq!(lines(&[("A", "b c"), (AGENT, "f"), ("D", "e")]).as_deref(), Some("A: b c\r\nD: e\r\n"));
        for bad in ["", "a\r\nX: y", "a\n", "ñ"] {
            assert_eq!(lines(&[("A", bad)]), None, "{bad:?}");
        }
    }

    #[test]
    fn what_is_wrong_is_not_sent() {
        assert_eq!(get("http://nowhere.invalid/", &[], 1, Duration::ZERO), Err(Fail::Wrong));
        assert_eq!(get("https://nowhere.invalid/", &[("A", "\n")], 1, Duration::ZERO), Err(Fail::Wrong));
    }
}
