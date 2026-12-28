//! The least of CBOR ([RFC 8949](https://www.rfc-editor.org/rfc/rfc8949)) and of COSE
//! ([RFC 9052](https://www.rfc-editor.org/rfc/rfc9052)) that Bitwarden's second format takes. It is read in place: nothing is copied.
//!
//! What comes is somebody else's: it has ceilings, and however wrong it is, it is only not read.

/// How far one may go inside another, and how many there may be in all.
const DEEP: usize = 16;
const MANY: usize = 20_000;

/// (With no `Debug`: it may be a password.)
pub enum Cbor<'a> {
    Int(i64),
    Bytes(&'a [u8]),
    Text(&'a str),
    List(Vec<Cbor<'a>>),
    Map(Vec<(Cbor<'a>, Cbor<'a>)>),
    Tag(u64, Box<Cbor<'a>>),
    Bool(bool),
    /// Null, a number with a point, or one that doesn't fit.
    Other,
}

/// What `bytes` starts with, and what follows it.
pub fn read(bytes: &[u8]) -> Option<(Cbor<'_>, &[u8])> {
    let mut reader = Reader { rest: bytes, left: MANY };
    let read = reader.one(DEEP)?;
    Some((read, reader.rest))
}

/// All of `bytes`.
pub fn whole(bytes: &[u8]) -> Option<Cbor<'_>> {
    read(bytes).filter(|(_, rest)| rest.is_empty()).map(|(read, _)| read)
}

struct Reader<'a> {
    rest: &'a [u8],
    left: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, many: u64) -> Option<&'a [u8]> {
        let (now, rest) = self.rest.split_at_checked(usize::try_from(many).ok()?)?;
        self.rest = rest;
        Some(now)
    }

    /// Whether a list or a map has ended: by its count, or by its mark if it said none.
    fn ends(&mut self, count: &mut Option<u64>) -> bool {
        match count {
            Some(0) => true,
            Some(count) => {
                *count -= 1;
                false
            }
            None => self.rest.first() == Some(&0xff) && self.take(1).is_some(),
        }
    }

    fn one(&mut self, deep: usize) -> Option<Cbor<'a>> {
        let deep = deep.checked_sub(1)?;
        self.left = self.left.checked_sub(1)?;
        let head = *self.take(1)?.first()?;
        let (major, small) = (head >> 5, head & 31);
        let count = match small {
            0..=23 => Some(u64::from(small)),
            24..=27 => Some(self.take(1 << (small - 24))?.iter().fold(0, |n, b| n << 8 | u64::from(*b))),
            // (With no length said. Of texts and bytes, which would come in pieces, nobody here writes it.)
            31 if matches!(major, 4 | 5) => None,
            _ => return None,
        };
        let int = |n: u64| i64::try_from(n).ok();
        Some(match (major, count) {
            (0, Some(n)) => int(n).map_or(Cbor::Other, Cbor::Int),
            (1, Some(n)) => int(n).map_or(Cbor::Other, |n| Cbor::Int(-1 - n)),
            (2, Some(n)) => Cbor::Bytes(self.take(n)?),
            (3, Some(n)) => Cbor::Text(std::str::from_utf8(self.take(n)?).ok()?),
            // (No room is made for as many as it says there are: it is only what it says.)
            (4, mut count) => {
                let mut all = Vec::new();
                while !self.ends(&mut count) {
                    all.push(self.one(deep)?);
                }
                Cbor::List(all)
            }
            (5, mut count) => {
                let mut all = Vec::new();
                while !self.ends(&mut count) {
                    all.push((self.one(deep)?, self.one(deep)?));
                }
                Cbor::Map(all)
            }
            (6, Some(n)) => Cbor::Tag(n, Box::new(self.one(deep)?)),
            (7, Some(n)) if small < 24 => match n {
                20 | 21 => Cbor::Bool(n == 21),
                _ => Cbor::Other,
            },
            (7, _) => Cbor::Other,
            _ => return None,
        })
    }
}

impl<'a> Cbor<'a> {
    /// What a map has by that number.
    fn label(&self, label: i64) -> Option<&Cbor<'a>> {
        let Cbor::Map(all) = self else { return None };
        all.iter().find(|(name, _)| matches!(name, Cbor::Int(n) if *n == label)).map(|(_, value)| value)
    }

    fn bytes(&self) -> Option<&'a [u8]> {
        if let Cbor::Bytes(bytes) = self { Some(bytes) } else { None }
    }

    pub fn int(&self) -> Option<i64> {
        if let Cbor::Int(n) = self { Some(*n) } else { None }
    }
}

/// What a message says it has inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Content {
    Text,
    /// A key as COSE writes it.
    Key,
    /// A key as it was written before: 64 bytes, or more if it is one of COSE's.
    OldKey,
    Bytes,
    Pkcs8,
    /// A whole item, in CBOR.
    Item,
    Other,
}

/// AES-256-GCM, as [RFC 9053](https://www.rfc-editor.org/rfc/rfc9053) numbers it, and XAES-256-GCM, as Bitwarden does.
pub const GCM: i64 = 3;
pub const XAES: i64 = -70010;

/// A COSE_Encrypt0, still closed.
pub struct Sealed<'a> {
    /// What says what it is, sealed with it: nobody can change it.
    head: &'a [u8],
    pub how: i64,
    /// Of the key it was sealed with.
    pub key: Option<&'a [u8]>,
    pub content: Content,
    /// Bitwarden's: which kind of thing it is, and what for.
    pub thing: Option<i64>,
    pub purpose: Option<i64>,
    pub nonce: &'a [u8],
    pub sealed: &'a [u8],
}

impl<'a> Sealed<'a> {
    pub fn read(bytes: &'a [u8]) -> Option<Sealed<'a>> {
        let mut all = whole(bytes)?;
        if let Cbor::Tag(16, inside) = all {
            all = *inside;
        }
        let Cbor::List(parts) = all else { return None };
        let [head, open, sealed] = &parts[..] else { return None };
        let head = head.bytes()?;
        let said = whole(head)?;
        Some(Sealed {
            head,
            how: said.label(1)?.int()?,
            key: said.label(4).and_then(Cbor::bytes),
            content: match said.label(3) {
                Some(Cbor::Text("application/x.bitwarden.utf8-padded")) => Content::Text,
                Some(Cbor::Text("application/x.bitwarden.cbor-padded")) => Content::Item,
                Some(Cbor::Text("application/x.bitwarden.legacy-key")) => Content::OldKey,
                Some(Cbor::Int(42)) => Content::Bytes,
                Some(Cbor::Int(101)) => Content::Key,
                Some(Cbor::Int(284)) => Content::Pkcs8,
                _ => Content::Other,
            },
            // (One that is there and isn't a number is none that we know: 0.)
            thing: said.label(-80002).map(|n| n.int().unwrap_or(0)),
            purpose: said.label(-80001).map(|n| n.int().unwrap_or(0)),
            nonce: open.label(5)?.bytes()?,
            sealed: sealed.bytes()?,
        })
    }

    /// What is authenticated with it: COSE's Enc_structure.
    pub fn aad(&self) -> Vec<u8> {
        let long = self.head.len();
        let mut out = Vec::with_capacity(long + 16);
        out.extend(b"\x83\x68Encrypt0");
        match long {
            0..=23 => out.push(0x40 | long as u8),
            24..=255 => out.extend([0x58, long as u8]),
            256..=0xffff => out.extend([0x59, (long >> 8) as u8, long as u8]),
            _ => out.extend([&[0x5a][..], &(long as u32).to_be_bytes()].concat()),
        }
        out.extend(self.head);
        out.push(0x40);
        out
    }
}

/// A symmetric COSE_Key.
pub struct Plain<'a> {
    pub how: i64,
    pub id: Option<&'a [u8]>,
    pub raw: &'a [u8],
}

/// (What follows it is its padding.)
pub fn key(bytes: &[u8]) -> Option<Plain<'_>> {
    let (key, _) = read(bytes)?;
    (key.label(1)?.int()? == 4).then_some(Plain { how: key.label(3)?.int()?, id: key.label(2).and_then(Cbor::bytes), raw: key.label(-1)?.bytes()? })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(text: &str) -> Vec<u8> {
        text.as_bytes().chunks(2).map(|two| u8::from_str_radix(std::str::from_utf8(two).unwrap(), 16).unwrap()).collect()
    }

    /// From the table of appendix A of RFC 8949.
    #[test]
    fn numbers_are_those_of_rfc_8949() {
        for (bytes, n) in [("00", 0), ("17", 23), ("1818", 24), ("1903e8", 1000), ("1a000f4240", 1_000_000), ("20", -1), ("3863", -100), ("3903e7", -1000)] {
            assert_eq!(whole(&hex(bytes)).and_then(|c| c.int()), Some(n), "{bytes}");
        }
        assert_eq!(whole(&hex("1b000000e8d4a51000")).and_then(|c| c.int()), Some(1_000_000_000_000));
        assert!(matches!(whole(&hex("1bffffffffffffffff")), Some(Cbor::Other)) && matches!(whole(&hex("f6")), Some(Cbor::Other)));
        assert!(matches!(whole(&hex("f5")), Some(Cbor::Bool(true))) && matches!(whole(&hex("fb3ff199999999999a")), Some(Cbor::Other)));
    }

    #[test]
    fn lists_and_maps_may_say_their_length_or_not() {
        for bytes in ["8301820203820405", "9f01820203820405ff", "9f0182020382049f05ffff"] {
            let bytes = hex(bytes);
            let Some(Cbor::List(all)) = whole(&bytes) else { panic!("not read") };
            assert_eq!(all.len(), 3);
        }
        for bytes in ["a201020304", "bf01020304ff"] {
            assert_eq!(whole(&hex(bytes)).unwrap().label(3).and_then(Cbor::int), Some(4));
        }
    }

    /// C.4.1 of RFC 9052: its message, and what is authenticated with it by section 5.3.
    #[test]
    fn a_message_of_rfc_9052_is_read() {
        let bytes = hex("d08343a1010aa1054d89f52f65a1c580933b5261a78c581c5974e1b99a3a4cc09a659aa2e9e7fff161d38ce71cb45ce460ffb569");
        let read = Sealed::read(&bytes).unwrap();
        assert_eq!((bytes.len(), read.how, read.nonce.len(), read.sealed.len(), read.key), (52, 10, 13, 28, None));
        assert_eq!(read.aad(), hex("8368456e63727970743043a1010a40"));
    }

    #[test]
    fn what_has_no_end_or_too_much_is_not_read() {
        let deep = |n: usize| [vec![0x81; n], vec![0]].concat();
        assert!(whole(&deep(DEEP - 1)).is_some() && whole(&deep(DEEP)).is_none() && whole(&vec![0x81; 1 << 20]).is_none());
        let many = |n: usize| [vec![0x9f], vec![0; n], vec![0xff]].concat();
        assert!(whole(&many(MANY - 1)).is_some() && whole(&many(MANY)).is_none());
        // (That it says there are so many has no memory set aside for them.)
        for bytes in ["9bffffffffffffffff", "bb7fffffffffffffff00", "5bffffffffffffffff", "7a7fffffff61", "1c", "ff", "5f4100ff", "", "61ff", "9f", "c1"] {
            assert!(whole(&hex(bytes)).is_none(), "{bytes}");
        }
    }

    #[test]
    fn no_cut_nor_change_does_more_than_not_be_read() {
        let bytes = hex("d08343a1010aa1054d89f52f65a1c580933b5261a78c581c5974e1b99a3a4cc09a659aa2e9e7fff161d38ce71cb45ce460ffb569");
        for at in 0..bytes.len() {
            assert!(Sealed::read(&bytes[..at]).is_none());
            for with in 0..=255 {
                let mut changed = bytes.clone();
                changed[at] = with;
                _ = Sealed::read(&changed).map(|s| s.aad());
                _ = key(&changed);
            }
        }
    }
}
