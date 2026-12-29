//! What is said, written down on this PC while it is said: by TinyASR, which is in lumbak, and what it learned, which is brought
//! when the person asks for it, and no other than this, by its size and its hash. It is free, needs no account, and no sound
//! leaves the PC.
use super::live::line;
use std::path::{Path, PathBuf};

/// Something to be brought: where from (an address that leads nowhere else: no other is followed), how long it is and its SHA-256; and the file it is once it is out of its wrapping, and how long.
pub struct Brought { pub url: &'static str, pub size: u64, pub hash: &'static str, pub file: &'static str, pub long: u64 }

/// What it learned of English, Spanish, Italian and Portuguese (Apache 2.0); and Silero's, that tells a voice from a noise (MIT).
/// (The last one to be in its place: with it, all of it is there.)
pub static ALL: [Brought; 2] = [
    Brought {
        url: "https://raw.githubusercontent.com/dkaraush/tinyasr/ded454fb883c967cbb970a866170ada4b7f85fc9/models/silero_vad.onnx.gz",
        size: 1_936_861, hash: "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
        file: "voice.onnx", long: 2_204_103,
    },
    Brought {
        url: "https://raw.githubusercontent.com/dkaraush/tinyasr/ded454fb883c967cbb970a866170ada4b7f85fc9/models/en-es-it-pt.tzf.gz",
        size: 32_201_841, hash: "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20",
        file: "words.tzf", long: 36_923_569,
    },
];

/// How much it is to bring, in MB as they are told.
pub const MB: u64 = 35;

pub fn folder(data: &Path) -> PathBuf { data.join("hears") }

/// All that may be in there: what is there, and what was being written.
pub fn files() -> impl Iterator<Item = String> { ALL.iter().flat_map(|one| [one.file.into(), format!("{}.new", one.file)]) }

/// What was said, of the words it wrote; empty, if they are none.
pub fn read(words: &str) -> String {
    let said = line(words);
    if said.chars().any(char::is_alphanumeric) { said } else { String::new() }
}

/// What is in a gzip that should be of that length. None: it isn't one, or isn't whole.
// ponytail: its own check isn't looked at: what comes here was already known by its SHA-256.
pub fn unwrap(all: &[u8], long: usize) -> Option<Vec<u8>> {
    let (flags, mut at) = (*all.get(3)?, 10);
    if all[..3] != [0x1f, 0x8b, 8] || flags & 0b1110_0110 != 0 { return None }
    // (The name it had, and a comment: each ends with a zero.)
    for bit in [8, 16] { if flags & bit != 0 { at += all.get(at..)?.iter().position(|b| *b == 0)? + 1; } }
    let out = Bits { all: all.get(at..)?, at: 0, kept: 0, held: 0 }.inflate(long)?;
    (out.len() == long).then_some(out)
}

/// A deflate stream (RFC 1951), read by its bits.
struct Bits<'a> { all: &'a [u8], at: usize, kept: u32, held: u32 }

/// How many codes there are of each length, and what they are of, in order.
struct Codes { count: [u16; 16], of: Vec<u16> }

impl Codes {
    fn new(long: &[u8]) -> Self {
        let (mut count, mut of) = ([0; 16], Vec::with_capacity(long.len()));
        for l in long { count[usize::from(*l)] += 1; }
        for l in 1..16 { of.extend((0u16..).zip(long).filter(|(_, x)| **x == l).map(|(n, _)| n)); }
        count[0] = 0;
        Self { count, of }
    }
}

impl Bits<'_> {
    fn bits(&mut self, n: u32) -> Option<usize> {
        while self.held < n {
            self.kept |= u32::from(*self.all.get(self.at)?) << self.held;
            (self.at, self.held) = (self.at + 1, self.held + 8);
        }
        let got = self.kept & ((1 << n) - 1);
        (self.kept, self.held) = (self.kept >> n, self.held - n);
        Some(got as usize)
    }

    fn code(&mut self, codes: &Codes) -> Option<usize> {
        let (mut code, mut first, mut at) = (0i32, 0i32, 0i32);
        for count in &codes.count[1..] {
            let count = i32::from(*count);
            code |= self.bits(1)? as i32;
            if code - count < first { return codes.of.get(usize::try_from(at + code - first).ok()?).map(|n| usize::from(*n)) }
            (at, first, code) = (at + count, (first + count) << 1, code << 1);
        }
        None
    }

    fn inflate(mut self, most: usize) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(most);
        loop {
            let last = self.bits(1)? == 1;
            match self.bits(2)? {
                0 => {
                    (self.kept, self.held) = (0, 0);
                    let n = usize::from(u16::from_le_bytes([*self.all.get(self.at)?, *self.all.get(self.at + 1)?]));
                    out.extend(self.all.get(self.at + 4..self.at + 4 + n)?);
                    self.at += 4 + n;
                }
                1 => {
                    let mut long = [8u8; 288];
                    long[144..256].fill(9);
                    long[256..280].fill(7);
                    self.block(&mut out, most, &Codes::new(&long), &Codes::new(&[5; 30]))?;
                }
                2 => {
                    let (words, backs, given) = (self.bits(5)? + 257, self.bits(5)? + 1, self.bits(4)? + 4);
                    let mut long = [0u8; 19];
                    for at in &[16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15][..given] { long[*at] = self.bits(3)? as u8; }
                    let (codes, mut long) = (Codes::new(&long), Vec::new());
                    while long.len() < words + backs {
                        let (what, times) = match self.code(&codes)? {
                            16 => (*long.last()?, 3 + self.bits(2)?),
                            17 => (0, 3 + self.bits(3)?),
                            18 => (0, 11 + self.bits(7)?),
                            one => (one as u8, 1),
                        };
                        long.resize(long.len() + times, what);
                    }
                    if long.len() > words + backs { return None }
                    self.block(&mut out, most, &Codes::new(&long[..words]), &Codes::new(&long[words..]))?;
                }
                _ => return None,
            }
            if out.len() > most { return None }
            if last { return Some(out) }
        }
    }

    fn block(&mut self, out: &mut Vec<u8>, most: usize, words: &Codes, backs: &Codes) -> Option<()> {
        const LONG: [(u16, u8); 29] = [
            (3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 1), (13, 1), (15, 1), (17, 1), (19, 2), (23, 2), (27, 2), (31, 2), (35, 3), (43, 3), (51, 3), (59, 3),
            (67, 4), (83, 4), (99, 4), (115, 4), (131, 5), (163, 5), (195, 5), (227, 5), (258, 0),
        ];
        loop {
            match self.code(words)? {
                byte @ 0..256 => out.push(byte as u8),
                256 => return Some(()),
                n => {
                    let (from, more) = *LONG.get(n - 257)?;
                    let long = usize::from(from) + self.bits(more.into())?;
                    // (Each two reach twice as far as the two before.)
                    let back = match self.code(backs)? {
                        n @ 0..4 => n + 1,
                        n @ 4..30 => { let more = n / 2 - 1; ((2 + n % 2) << more) + 1 + self.bits(more as u32)? }
                        _ => return None,
                    };
                    let from = out.len().checked_sub(back)?;
                    for at in from..from + long { out.push(out[at]); }
                }
            }
            if out.len() > most { return None }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_no_word_is_nothing() {
        for (text, said) in [(" ¿Qué hora es? ", "¿Qué hora es?"), ("...", ""), ("", ""), ("a\r\nb", "a b")] { assert_eq!(read(text), said); }
    }

    #[test]
    fn what_is_brought_is_known_whole() {
        for one in &ALL { assert!(one.url.starts_with("https://") && one.hash.len() == 64 && one.long > one.size); }
        assert_eq!((MB, files().count()), (ALL.iter().map(|one| one.size).sum::<u64>().div_ceil(1_000_000), 4));
    }

    #[test]
    fn a_gzip_is_unwrapped_and_nothing_else_is() {
        let fixed = [0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 2, 3, 0x4b, 0x4c, 0x4a, 0x4e, 0x84, 0x21, 0x85, 0x9c, 0xd2, 0xdc, 0xa4, 0xc4, 0x6c, 0x28, 5, 0, 0x48, 0x25, 0xbd, 0x79, 0x1a, 0, 0, 0];
        assert_eq!(unwrap(&fixed, 26).as_deref(), Some(&b"abcabcabcabc lumbak lumbak"[..]));
        // (As it is, with the name it had.)
        let stored = [&[0x1f, 0x8b, 8, 8, 0, 0, 0, 0, 2, 3, b'x', 0, 1, 3, 0, 0xfc, 0xff][..], b"abc"].concat();
        assert_eq!(unwrap(&stored, 3).as_deref(), Some(&b"abc"[..]));
        // (With codes of its own, that no short text has.)
        let mut n = 7u32;
        let long: Vec<u8> = (0..2000).map(|_| { n = (n * 75 + 74) % 65537; b"aaaaabbbcdefghij lumbak"[n as usize % 23] }).collect();
        assert_eq!(unwrap(include_bytes!("here.gz"), 2000), Some(long));
        for cut in 0..fixed.len() - 9 { assert!(unwrap(&fixed[..cut], 26).is_none(), "{cut}"); }
        assert!(unwrap(&fixed, 25).is_none() && unwrap(&fixed, 27).is_none());
        // (Whatever comes, it ends, and in a word.)
        for n in 0..fixed.len() { for bit in 0..8 { let mut bad = fixed; bad[n] ^= 1 << bit; _ = unwrap(&bad, 26); } }
    }
}
