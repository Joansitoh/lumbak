//! Logitech G HUB's own battery readings, from the local API its agent (lghub_agent.exe) serves
//! G HUB's window on, a JSON WebSocket at 127.0.0.1:9010: `GET /devices/list`, then
//! `GET /battery/<id>/state` per device (percentage, charging). G HUB models a battery from the
//! device's voltage, its power use and what it read before (it remembers the charge while a
//! headset is off), so where it runs, its number is the one to show. Without G HUB (the port
//! closed: refused at once) there is nothing: receiver.rs reads the devices itself.
use lumbak_core::json::Json;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

/// Each device G HUB knows that reports a battery: (USB product id, %, charging).
pub(super) fn batteries() -> Vec<(u16, u8, bool)> {
    let Some(mut ws) = Ws::connect() else { return Vec::new() };
    let Some(list) = ws.get("/devices/list") else { return Vec::new() };
    ids(&list)
        .into_iter()
        .filter_map(|(pid, id)| {
            let (percent, charging) = level(&ws.get(&format!("/battery/{id}/state"))?)?;
            Some((pid, percent, charging))
        })
        .collect()
}

/// The devices in its list: product id and its own id of each.
fn ids(list: &str) -> Vec<(u16, String)> {
    let Some(all) = Json::of(list).and_then(|l| l.at(&["payload", "deviceInfos"])) else { return Vec::new() };
    let one = |d: Json| {
        let id = d.get("id")?.text()?;
        // It goes into a question: as it is, so nothing but what an id has.
        let plain = id.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c));
        Some((d.get("pid")?.number()? as u16, id)).filter(|_| plain)
    };
    all.items().filter_map(one).collect()
}

/// The percentage and whether it charges, in the answer to a battery's state.
fn level(answer: &str) -> Option<(u8, bool)> {
    let payload = Json::of(answer)?.get("payload")?;
    let percent = payload.get("percentage")?.number()?;
    Some((percent.round().clamp(0.0, 100.0) as u8, payload.get("charging").and_then(Json::flag).unwrap_or(false)))
}

struct Ws(TcpStream);

impl Ws {
    fn connect() -> Option<Self> {
        let addr = SocketAddr::from(([127, 0, 0, 1], 9010));
        let mut s = TcpStream::connect_timeout(&addr, Duration::from_millis(200)).ok()?;
        s.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
        // The key is fixed: the server only echoes it hashed, and this end doesn't check that.
        let req = "GET / HTTP/1.1\r\nHost: localhost:9010\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
                   Sec-WebSocket-Key: bHVtYmFrLWdodWItYXBpIQ==\r\nSec-WebSocket-Version: 13\r\n\
                   Sec-WebSocket-Protocol: json\r\nOrigin: file://\r\n\r\n";
        s.write_all(req.as_bytes()).ok()?;
        let mut head = Vec::new();
        let mut b = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            s.read_exact(&mut b).ok()?;
            head.push(b[0]);
            if head.len() > 4096 {
                return None;
            }
        }
        head.starts_with(b"HTTP/1.1 101").then_some(Ws(s))
    }

    /// `path`'s answer (the first message for it with a SUCCESS result).
    fn get(&mut self, path: &str) -> Option<String> {
        self.send(format!(r#"{{"msgId":"","verb":"GET","path":"{path}"}}"#).as_bytes())?;
        for _ in 0..16 {
            let text = String::from_utf8(self.recv()?).ok()?;
            let answer = Json::of(&text)?;
            let is = |at: &[&str], what: &str| answer.at(at).and_then(Json::text).as_deref() == Some(what);
            if is(&["path"], path) && is(&["verb"], "GET") {
                return is(&["result", "code"], "SUCCESS").then_some(text);
            }
        }
        None
    }

    /// One text frame, masked (a client's must be; the mask needn't be secret on loopback).
    fn send(&mut self, data: &[u8]) -> Option<()> {
        let mask = [0x6C, 0x75, 0x6D, 0x62];
        let mut f = vec![0x81];
        // (No question of ours comes near 64 KB.)
        match data.len() {
            n @ 0..=125 => f.push(0x80 | n as u8),
            n => {
                f.push(0x80 | 126);
                f.extend_from_slice(&u16::try_from(n).ok()?.to_be_bytes());
            }
        }
        f.extend_from_slice(&mask);
        f.extend(data.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
        self.0.write_all(&f).ok()
    }

    /// The next whole message (its fragments joined; control frames skipped).
    fn recv(&mut self) -> Option<Vec<u8>> {
        let mut msg = Vec::new();
        loop {
            let mut h = [0u8; 2];
            self.0.read_exact(&mut h).ok()?;
            let len = match h[1] & 0x7F {
                126 => {
                    let mut l = [0u8; 2];
                    self.0.read_exact(&mut l).ok()?;
                    u64::from(u16::from_be_bytes(l))
                }
                127 => {
                    let mut l = [0u8; 8];
                    self.0.read_exact(&mut l).ok()?;
                    u64::from_be_bytes(l)
                }
                n => u64::from(n),
            };
            if len + msg.len() as u64 > 1 << 20 {
                return None;
            }
            let mut mask = [0u8; 4];
            if h[1] & 0x80 != 0 {
                self.0.read_exact(&mut mask).ok()?;
            }
            let mut p = vec![0u8; len as usize];
            self.0.read_exact(&mut p).ok()?;
            p.iter_mut().enumerate().for_each(|(i, b)| *b ^= mask[i % 4]);
            match h[0] & 0x0F {
                0x8 => return None, // closed
                0x9 | 0xA => continue,
                _ => msg.extend_from_slice(&p),
            }
            if h[0] & 0x80 != 0 {
                return Some(msg);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers() {
        let list = r#"{"payload":{"deviceInfos":[{"id":"dev00000001","pid":2741},{"id":"a\"/b","pid":1},{"pid":2}]}}"#;
        assert_eq!(ids(list), [(2741, "dev00000001".to_string())]);
        assert_eq!(level(r#"{"payload":{"percentage":67.6,"charging":true}}"#), Some((68, true)));
        assert_eq!((level(r#"{"payload":{"percentage":1e9}}"#), level("{}"), ids("no").len()), (Some((100, false)), None, 0));
    }
}
