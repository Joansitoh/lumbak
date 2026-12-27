//! What programs send to the window of class `Shell_TrayWnd`, read from the bytes.
//!
//! Undocumented, and any program can send anything: nothing here trusts a length, every field is read through a
//! checked slice, and one that isn't all there counts as zero (as in the older, shorter structures).
//!
//! There is one layout, whoever sends: `Shell_NotifyIcon`, in 32-bit and 64-bit programs alike, writes handles as 32
//! bits. The structure a program *fills in* differs between the two; what arrives here doesn't.

use windows::core::GUID;

pub const NIM_ADD: u32 = 0;
pub const NIM_MODIFY: u32 = 1;
pub const NIM_DELETE: u32 = 2;
pub const NIM_SETVERSION: u32 = 4;
const NIF_MESSAGE: u32 = 0x1;
const NIF_ICON: u32 = 0x2;
const NIF_TIP: u32 = 0x4;
const NIF_STATE: u32 = 0x8;
const NIF_GUID: u32 = 0x20;
const NIF_SHOWTIP: u32 = 0x80;
const NIS_HIDDEN: u32 = 0x1;

/// A `Shell_NotifyIcon` request (WM_COPYDATA, `dwData` 1). None: the request leaves that alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notify {
    /// NIM_*: maybe one we know nothing about.
    pub message: u32,
    pub hwnd: isize,
    pub uid: u32,
    pub guid: Option<GUID>,
    pub callback: Option<u32>,
    /// An HICON of the sender's (0: none).
    pub hicon: Option<isize>,
    /// The tooltip, and whether it is ours to draw even for a version 4 icon.
    pub tip: Option<(String, bool)>,
    pub hidden: Option<bool>,
    /// Only means something with NIM_SETVERSION.
    pub version: u32,
}

/// A `Shell_NotifyIconGetRect` request (`dwData` 3): which icon, and what it wants back as the result's low and high
/// words: 1 its top left, 2 its width and height. shell32 asks 2 first (0 = no such icon) and adds it to 1 for the
/// rect's right and bottom (seen in its code).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AskRect {
    pub message: u32,
    pub hwnd: isize,
    pub uid: u32,
    pub guid: Option<GUID>,
}

fn word(b: &[u8], at: usize) -> u16 {
    b.get(at..at + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
}

fn long(b: &[u8], at: usize) -> u32 {
    b.get(at..at + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// A 32-bit handle, sign-extended as Windows does.
fn handle(b: &[u8], at: usize) -> isize {
    long(b, at) as i32 as isize
}

/// None for the empty one.
fn guid(b: &[u8], at: usize) -> Option<GUID> {
    let tail: [u8; 8] = b.get(at + 8..at + 16)?.try_into().ok()?;
    Some(GUID::from_values(long(b, at), word(b, at + 4), word(b, at + 6), tail)).filter(|g| *g != GUID::zeroed())
}

impl Notify {
    /// Offsets: signature 0, message 4, then the structure: size 8, window 12, id 16, flags 20, callback 24, icon 28,
    /// tip 32 (128 units), state 288, its mask 292, balloon text 296, version 808, balloon title 812, balloon flags
    /// 940, guid 944, balloon icon 960.
    pub fn parse(b: &[u8]) -> Option<Self> {
        // Up to the icon: less says nothing.
        if b.len() < 32 {
            return None;
        }
        let flags = long(b, 20);
        let has = |f: u32| flags & f != 0;
        let tip = || {
            let units: Vec<u16> = (0..128).map(|i| word(b, 32 + i * 2)).take_while(|c| *c != 0).collect();
            (String::from_utf16_lossy(&units), has(NIF_SHOWTIP))
        };
        Some(Self {
            message: long(b, 4),
            hwnd: handle(b, 12),
            uid: long(b, 16),
            guid: if has(NIF_GUID) { guid(b, 944) } else { None },
            callback: has(NIF_MESSAGE).then(|| long(b, 24)),
            hicon: has(NIF_ICON).then(|| handle(b, 28)),
            tip: has(NIF_TIP).then(tip),
            hidden: (has(NIF_STATE) && long(b, 292) & NIS_HIDDEN != 0).then(|| long(b, 288) & NIS_HIDDEN != 0),
            version: long(b, 808),
        })
    }
}

impl AskRect {
    /// Offsets: signature 0, message 4, size 8, padding 12, window 16, id 20, guid 24.
    pub fn parse(b: &[u8]) -> Option<Self> {
        (b.len() >= 40).then(|| Self { message: long(b, 4), hwnd: handle(b, 16), uid: long(b, 20), guid: guid(b, 24) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: GUID = GUID::from_u128(0x7820ae73_23e3_4229_82c1_e41cb67d5b9c);

    /// The bytes of a request whose structure is `size` long.
    fn request(message: u32, flags: u32, size: usize) -> Vec<u8> {
        let mut b = vec![0u8; 8 + size];
        let mut put = |at: usize, v: &[u8]| {
            if let Some(to) = b.get_mut(at..at + v.len()) {
                to.copy_from_slice(v);
            }
        };
        put(0, &0x3475_3423u32.to_le_bytes());
        put(4, &message.to_le_bytes());
        put(8, &(size as u32).to_le_bytes());
        put(12, &0x0003_04A2u32.to_le_bytes());
        put(16, &7u32.to_le_bytes());
        put(20, &flags.to_le_bytes());
        put(24, &0x0401u32.to_le_bytes());
        put(28, &0xFFFF_FFF0u32.to_le_bytes()); // a handle with its high bit set
        for (i, c) in "Música".encode_utf16().enumerate() {
            put(32 + i * 2, &c.to_le_bytes());
        }
        put(288, &NIS_HIDDEN.to_le_bytes());
        put(292, &NIS_HIDDEN.to_le_bytes());
        put(808, &4u32.to_le_bytes());
        put(944, &ID.data1.to_le_bytes());
        put(948, &ID.data2.to_le_bytes());
        put(950, &ID.data3.to_le_bytes());
        put(952, &ID.data4);
        b
    }

    const ALL: u32 = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_STATE | NIF_GUID | NIF_SHOWTIP;

    #[test]
    fn a_whole_request() {
        let want = Notify {
            message: NIM_ADD,
            hwnd: 0x0003_04A2,
            uid: 7,
            guid: Some(ID),
            callback: Some(0x0401),
            hicon: Some(-16),
            tip: Some(("Música".into(), true)),
            hidden: Some(true),
            version: 4,
        };
        assert_eq!(Notify::parse(&request(NIM_ADD, ALL, 956)), Some(want));
        // Only what the flags say, whatever else is written there.
        let n = Notify::parse(&request(NIM_MODIFY, NIF_TIP, 956)).unwrap();
        assert_eq!((n.message, n.tip, n.callback, n.hicon, n.hidden, n.guid), (NIM_MODIFY, Some(("Música".into(), false)), None, None, None, None));
        let n = Notify::parse(&request(NIM_DELETE, 0, 956)).unwrap();
        assert_eq!((n.message, n.hwnd, n.uid), (NIM_DELETE, 0x0003_04A2, 7));
    }

    /// The structures of Windows 95 (152 bytes, a tooltip of 64) and 2000 (936, no guid).
    #[test]
    fn older_and_shorter_structures() {
        for message in [NIM_ADD, NIM_MODIFY, NIM_DELETE] {
            let n = Notify::parse(&request(message, ALL, 152)).unwrap();
            assert_eq!((n.message, n.uid, n.hicon, n.tip), (message, 7, Some(-16), Some(("Música".into(), true))));
            assert_eq!((n.hidden, n.guid, n.version), (None, None, 0));
            let n = Notify::parse(&request(message, ALL, 936)).unwrap();
            assert_eq!((n.message, n.hidden, n.guid, n.version), (message, Some(true), None, 4));
        }
    }

    #[test]
    fn a_tooltip_with_no_end() {
        let mut b = request(NIM_ADD, NIF_TIP, 956);
        b[32..288].fill(b'a');
        assert_eq!(Notify::parse(&b).unwrap().tip.unwrap().0.chars().count(), 128);
        for half in b[32..288].chunks_mut(2) {
            half.copy_from_slice(&0xD800u16.to_le_bytes()); // halves of characters
        }
        assert_eq!(Notify::parse(&b).unwrap().tip.unwrap().0, "\u{FFFD}".repeat(128));
    }

    /// Every length, from nothing to more than there should be, and rubbish of every length.
    #[test]
    fn any_bytes_at_all() {
        let whole = request(NIM_ADD, ALL, 1100);
        let mut seed = 0x9E37_79B9u32;
        let mut noise = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as u8
        };
        for len in 0..=whole.len() {
            assert_eq!(Notify::parse(&whole[..len]).is_some(), len >= 32);
            assert_eq!(AskRect::parse(&whole[..len]).is_some(), len >= 40);
            let mut b: Vec<u8> = (0..len).map(|_| noise()).collect();
            for _ in 0..4 {
                _ = (Notify::parse(&b), AskRect::parse(&b));
                b.iter_mut().for_each(|x| *x = noise());
            }
            b.fill(0xFF);
            _ = (Notify::parse(&b), AskRect::parse(&b));
        }
    }

    #[test]
    fn where_is_my_icon() {
        let mut b = vec![0u8; 40];
        b[4] = 2;
        b[8] = 40;
        b[16..20].copy_from_slice(&0x0003_04A2u32.to_le_bytes());
        b[20] = 7;
        assert_eq!(AskRect::parse(&b), Some(AskRect { message: 2, hwnd: 0x0003_04A2, uid: 7, guid: None }));
        b[24..28].copy_from_slice(&ID.data1.to_le_bytes());
        b[28..30].copy_from_slice(&ID.data2.to_le_bytes());
        b[30..32].copy_from_slice(&ID.data3.to_le_bytes());
        b[32..40].copy_from_slice(&ID.data4);
        assert_eq!(AskRect::parse(&b).unwrap().guid, Some(ID));
    }
}
