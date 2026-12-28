//! The codes of six digits, made of what an entry keeps for them ([RFC 6238](https://www.rfc-editor.org/rfc/rfc6238)):
//! `otpauth://totp/…`, `steam://…`, or the bare secret in base 32.
use super::ciphers::{Ciphers, Hash, Raw};
use super::Secret;

const STEAM: &[u8; 26] = b"23456789BCDFGHJKMNPQRTVWXY";
/// No secret is longer, nor a period (a day).
const LONG: usize = 4096;
const DAY: u32 = 86_400;

/// What makes an entry's codes. (With no `Debug`.)
pub struct Codes {
    key: Raw,
    hash: Hash,
    digits: u32,
    /// Each one lasts this long, s.
    pub period: u32,
    steam: bool,
}

pub struct Now {
    pub code: Secret,
    /// The one after it, for when there is no time left to use this one.
    pub next: Secret,
    /// How long it is still good, s: from 1 to the period.
    pub left: u32,
}

impl Codes {
    /// None: it isn't one, or it asks for what makes no sense.
    pub fn read(text: &str) -> Option<Codes> {
        let text = text.trim();
        if text.len() > LONG {
            return None;
        }
        let after = |start: &str| text.get(..start.len()).filter(|s| s.eq_ignore_ascii_case(start)).map(|_| &text[start.len()..]);
        let mut codes = Codes { key: Raw::default(), hash: Hash::Sha1, digits: 6, period: 30, steam: false };
        if let Some(secret) = after("steam://") {
            (codes.key, codes.digits, codes.steam) = (base32(secret.bytes()), 5, true);
        } else if let Some(rest) = after("otpauth://") {
            let (path, asked) = rest.split_once('?')?;
            // (`hotp` goes by a count that would have to be written back.)
            if !path.split('/').next()?.eq_ignore_ascii_case("totp") {
                return None;
            }
            for (name, value) in asked.split('#').next()?.split('&').filter_map(|one| one.split_once('=')) {
                match name.to_ascii_lowercase().as_str() {
                    "secret" => codes.key = base32(plain(value)),
                    "digits" => codes.digits = value.parse().ok()?,
                    "period" => codes.period = value.parse().ok()?,
                    "algorithm" => {
                        codes.hash = match value.to_ascii_lowercase().as_str() {
                            "sha1" => Hash::Sha1,
                            "sha256" => Hash::Sha256,
                            "sha512" => Hash::Sha512,
                            _ => return None,
                        }
                    }
                    _ => {}
                }
            }
        } else if text.contains("://") {
            return None;
        } else {
            codes.key = base32(text.bytes());
        }
        (!codes.key.is_empty() && (1..=10).contains(&codes.digits) && (1..=DAY).contains(&codes.period)).then_some(codes)
    }

    /// `now`: s since 1970.
    pub fn at(&self, with: &dyn Ciphers, now: u64) -> Option<Now> {
        let period = u64::from(self.period);
        let turn = now / period;
        Some(Now { code: self.code(with, turn)?, next: self.code(with, turn.wrapping_add(1))?, left: (period - now % period) as u32 })
    }

    fn code(&self, with: &dyn Ciphers, turn: u64) -> Option<Secret> {
        let hash = with.hmac(self.hash, &self.key, &turn.to_be_bytes())?;
        // (Which four bytes are taken is said by the last one: RFC 4226, 5.3.)
        let at = usize::from(hash.last()? & 15);
        let four = hash.get(at..at + 4)?.first_chunk::<4>()?;
        let mut number = u32::from_be_bytes(*four) & 0x7fff_ffff;
        let mut code = vec![b'0'; self.digits as usize];
        if self.steam {
            for c in &mut code {
                *c = STEAM[number as usize % STEAM.len()];
                number /= STEAM.len() as u32;
            }
        } else {
            for c in code.iter_mut().rev() {
                *c = b'0' + (number % 10) as u8;
                number /= 10;
            }
        }
        Raw::new(code).text()
    }
}

/// With what isn't of its alphabet left out, as Bitwarden does: spaces, dashes, what fills it at the end.
fn base32(text: impl Iterator<Item = u8>) -> Raw {
    let (mut out, mut bits, mut many) = (Vec::with_capacity(LONG * 5 / 8 + 1), 0u32, 0);
    for b in text {
        let five = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a',
            b'2'..=b'7' => b - b'2' + 26,
            _ => continue,
        };
        bits = bits << 5 | u32::from(five);
        many += 5;
        if many >= 8 {
            many -= 8;
            out.push((bits >> many) as u8);
        }
    }
    Raw::new(out)
}

/// `%3D` as it is meant. (Left as it is, base 32 would take the 3 and the D for its own.)
fn plain(text: &str) -> impl Iterator<Item = u8> + '_ {
    let mut rest = text.as_bytes();
    std::iter::from_fn(move || {
        let (first, after) = rest.split_first()?;
        let two = after.get(..2).and_then(|two| Some((char::from(two[0]).to_digit(16)? * 16 + char::from(two[1]).to_digit(16)?) as u8));
        match two.filter(|_| *first == b'%') {
            Some(byte) => {
                rest = &after[2..];
                Some(byte)
            }
            None => {
                rest = after;
                Some(*first)
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Option<(Vec<u8>, Hash, u32, u32, bool)> {
        Codes::read(text).map(|c| (c.key.to_vec(), c.hash, c.digits, c.period, c.steam))
    }

    #[test]
    fn a_bare_secret_is_read_however_it_was_pasted() {
        // (RFC 4648, 10: "foobar".)
        for text in ["MZXW6YTBOI======", " mzxw 6ytb oi ", "MZXW-6YTB-OI"] {
            assert_eq!(read(text), Some((b"foobar".to_vec(), Hash::Sha1, 6, 30, false)), "{text}");
        }
    }

    #[test]
    fn an_address_says_how_its_codes_are() {
        let of = "otpauth://totp/Made%20up:sam@example.com?issuer=x&secret=MZXW6YTBOI%3D%3D&algorithm=SHA256&digits=8&period=60";
        assert_eq!(read(of), Some((b"foobar".to_vec(), Hash::Sha256, 8, 60, false)));
        assert_eq!(read("OTPAUTH://TOTP/x?Secret=mzxw6ytboi"), Some((b"foobar".to_vec(), Hash::Sha1, 6, 30, false)));
        assert_eq!(read("steam://MZXW6YTBOI"), Some((b"foobar".to_vec(), Hash::Sha1, 5, 30, true)));
    }

    #[test]
    fn what_makes_no_sense_is_none() {
        let long = "A".repeat(LONG + 1);
        for text in ["", "  ", "1", "ñ", "otpauth://totp/x", "otpauth://totp/x?secret=", "otpauth://hotp/x?secret=MZXW6YTBOI&counter=1", "https://example.com/?secret=MZXW6YTBOI",
            "otpauth://totp/x?secret=MZXW6YTBOI&digits=0", "otpauth://totp/x?secret=MZXW6YTBOI&digits=11", "otpauth://totp/x?secret=MZXW6YTBOI&period=0",
            "otpauth://totp/x?secret=MZXW6YTBOI&period=86401", "otpauth://totp/x?secret=MZXW6YTBOI&period=-1", "otpauth://totp/x?secret=MZXW6YTBOI&algorithm=MD5", &long]
        {
            assert!(read(text).is_none(), "{text}");
        }
    }

    #[test]
    fn no_cut_of_an_address_does_more_than_fail() {
        let of = "otpauth://totp/ñ:x?secret=MZXW6YTBOI%3D%3D&algorithm=SHA256&digits=8&period=60";
        for at in (0..of.len()).filter(|at| of.is_char_boundary(*at)) {
            _ = (read(&of[..at]), read(&of[at..]));
        }
    }
}
