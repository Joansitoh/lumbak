//! A WebSocket to a provider: text goes, messages come, and it is let go of at once. By WinHTTP and in its asynchronous way,
//! as `stream`: whoever has one waits for an event of its own, that is set when there is something to look at.
use crate::http::Fail;
use crate::stream::{Asked, Came, Tells, begin};
use lumbak_core::lumbi::live::MOST;
use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Networking::WinHttp::*;

/// How long it may take to be there.
const COMES: Duration = Duration::from_secs(20);
/// The most that waits to be sent, in bytes: more than that and it doesn't get through.
const WAITS: usize = 8 << 20;

/// (With no `Debug`: it has what is said.)
pub struct Socket {
    /// First: what Windows writes in and reads from is there until this is gone.
    asked: Asked,
    part: Vec<u8>,
    /// What came of a message that isn't whole.
    message: Vec<u8>,
    /// What is being sent, and what waits for it.
    sends: Option<Vec<u8>>,
    waits: VecDeque<String>,
    waiting: usize,
    /// Why it was closed, in its own words, in small letters: never shown.
    pub why: String,
}

// (Its handle and what Windows tells of it are of the whole process.)
unsafe impl Send for Socket {}

impl Socket {
    /// It takes a while. `wakes` is set, from then on, whenever something came or went; it has to be there for longer than this.
    pub fn open(url: &str, header: (&str, &str), wakes: HANDLE, live: &dyn Fn() -> bool) -> Result<Self, Fail> {
        let (begun, status) = begin(url, &[header], None, true, live, Instant::now() + COMES)?;
        if status != 101 { return Err(Fail::Answer(status)); }
        let (send, heard) = channel();
        let tells = Box::into_raw(Box::new(Tells { send, wakes: Some(wakes), socket: true }));
        let socket = unsafe { WinHttpWebSocketCompleteUpgrade(begun.asked.request, Some(tells as usize)) };
        if socket.is_null() {
            drop(unsafe { Box::from_raw(tells) });
            return Err(Fail::Unreachable);
        }
        // (It has its own of what the request had.)
        let mut it = Self { asked: Asked::new(socket, heard, tells), part: vec![0; 64 << 10], message: Vec::new(), sends: None, waits: VecDeque::new(), waiting: 0, why: String::new() };
        it.reads()?;
        Ok(it)
    }

    fn reads(&mut self) -> Result<(), Fail> {
        // (By its asynchronous way how much came is told, and not given back.)
        let (mut read, mut kind) = (0, WINHTTP_WEB_SOCKET_BUFFER_TYPE(0));
        done(unsafe { WinHttpWebSocketReceive(self.asked.request, self.part.as_mut_ptr().cast::<c_void>(), self.part.len() as u32, &mut read, &mut kind) })
    }

    pub fn send(&mut self, text: String) -> Result<(), Fail> {
        self.waiting += text.len();
        if self.waiting > WAITS { return Err(Fail::TooBig); }
        self.waits.push_back(text);
        self.sends()
    }

    /// One at a time.
    fn sends(&mut self) -> Result<(), Fail> {
        if self.sends.is_some() { return Ok(()) }
        let Some(next) = self.waits.pop_front() else { return Ok(()) };
        self.waiting -= next.len();
        let next = self.sends.insert(next.into_bytes());
        done(unsafe { WinHttpWebSocketSend(self.asked.request, WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE, Some(next)) })
    }

    /// The next message, if one is whole. An error: it is over.
    pub fn heard(&mut self) -> Result<Option<String>, Fail> {
        while let Ok(came) = self.asked.heard.try_recv() {
            match came {
                Came::Wrote => { self.sends = None; self.sends()?; }
                Came::Part(n, kind) => {
                    if kind == WINHTTP_WEB_SOCKET_CLOSE_BUFFER_TYPE {
                        let (mut status, mut why, mut long) = (0, [0u8; 123], 0);
                        _ = unsafe { WinHttpWebSocketQueryCloseStatus(self.asked.request, &mut status, Some(why.as_mut_ptr().cast()), why.len() as u32, &mut long) };
                        self.why = String::from_utf8_lossy(&why[..(long as usize).min(why.len())]).to_lowercase();
                        return Err(Fail::Unreachable);
                    }
                    if self.message.len() + n > MOST { return Err(Fail::TooBig); }
                    self.message.extend_from_slice(&self.part[..n.min(self.part.len())]);
                    self.reads()?;
                    if kind == WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE || kind == WINHTTP_WEB_SOCKET_BINARY_MESSAGE_BUFFER_TYPE {
                        // (Some send their JSON as if it were none.)
                        return Ok(Some(String::from_utf8_lossy(&std::mem::take(&mut self.message)).into_owned()));
                    }
                }
                Came::Lost | Came::Closed => return Err(Fail::Unreachable),
                _ => {}
            }
        }
        Ok(None)
    }
}

fn done(error: u32) -> Result<(), Fail> { if error == 0 { Ok(()) } else { Err(Fail::Unreachable) } }

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use windows::Win32::Security::Cryptography::{BCRYPT_SHA1_ALG_HANDLE, BCryptHash};
    use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

    /// What a server says to one that wants a WebSocket, as the standard has it.
    fn shakes(to: &mut TcpStream) -> String {
        let (mut all, mut one) = (Vec::new(), [0]);
        while !all.ends_with(b"\r\n\r\n") { to.read_exact(&mut one).unwrap(); all.push(one[0]); }
        let all = String::from_utf8(all).unwrap();
        let key = all.lines().find_map(|l| l.strip_prefix("Sec-WebSocket-Key: ")).unwrap();
        let mut hash = [0; 20];
        unsafe { BCryptHash(BCRYPT_SHA1_ALG_HANDLE, None, format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11").as_bytes(), &mut hash) }.ok().unwrap();
        write!(to, "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n", lumbak_core::lumbi::wire::base64(&hash)).unwrap();
        all
    }

    /// One frame of theirs, without its mask.
    fn frame(from: &mut TcpStream) -> Vec<u8> {
        let mut head = [0; 2];
        from.read_exact(&mut head).unwrap();
        let mut long = u64::from(head[1] & 127);
        if long >= 126 {
            let mut more = vec![0; if long == 126 { 2 } else { 8 }];
            from.read_exact(&mut more).unwrap();
            long = more.iter().fold(0, |n, b| n << 8 | u64::from(*b));
        }
        let (mut mask, mut data) = ([0; 4], vec![0; long as usize]);
        from.read_exact(&mut mask).unwrap();
        from.read_exact(&mut data).unwrap();
        data.iter_mut().enumerate().for_each(|(n, b)| *b ^= mask[n % 4]);
        data
    }

    /// With a server of our own on this PC: the key goes in its header, several things wait their turn to be sent, a message
    /// in pieces is one, and it is let go of at once.
    #[test]
    fn it_talks_and_is_dropped_at_once() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://localhost:{}/v1/live", server.local_addr().unwrap().port());
        let theirs = std::thread::spawn(move || {
            let mut to = server.accept().unwrap().0;
            assert!(shakes(&mut to).contains("X-Key: made-up"));
            let came: Vec<usize> = (0..3).map(|_| frame(&mut to).len()).collect();
            to.write_all(b"\x82\x02{}").unwrap();
            to.write_all(b"\x01\x03one\x80\x03two").unwrap();
            // (Until the other side goes.)
            _ = to.read(&mut [0; 64]);
            came
        });
        let wakes = unsafe { CreateEventW(None, false, false, None) }.unwrap();
        let mut socket = Socket::open(&url, ("X-Key", "made-up"), wakes, &|| true).unwrap();
        for long in [3, 300, 100_000] { socket.send("x".repeat(long)).unwrap(); }
        let mut came = Vec::new();
        while came.len() < 2 {
            assert_eq!(unsafe { WaitForSingleObject(wakes, 5000) }.0, 0, "{came:?}");
            while let Some(message) = socket.heard().unwrap() { came.push(message); }
        }
        assert_eq!(came, ["{}", "onetwo"]);
        let since = Instant::now();
        drop(socket);
        assert!(since.elapsed() < Duration::from_millis(200), "{:?}", since.elapsed());
        assert_eq!(theirs.join().unwrap(), [3, 300, 100_000]);
    }

    #[test]
    fn who_says_no_is_told_from_who_is_not_there() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://localhost:{}/v1/live", server.local_addr().unwrap().port());
        lumbak_core::aside::spawn(move || {
            let mut to = server.accept().unwrap().0;
            _ = to.read(&mut [0; 2000]);
            to.write_all(b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n").unwrap();
        });
        assert!(Socket::open(&url, ("X-Key", "made-up"), HANDLE::default(), &|| true).is_err_and(|e| e == Fail::Answer(401)));
        assert!(Socket::open("http://localhost:1/x", ("X-Key", "made-up"), HANDLE::default(), &|| false).is_err_and(|e| e == Fail::Unreachable));
    }
}
