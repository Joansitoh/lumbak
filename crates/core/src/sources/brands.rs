//! The battery of the peripherals that speak neither HID++ (Logitech's mice, keyboards and G
//! headsets), nor RK's protocol, nor a standard HID battery (sources::receiver has those): one
//! reader per maker, or per radio chip where many brands share it.
//!
//! What may be sent, and to whom:
//! - Only the request each maker's own software reads the battery with. Nothing is ever set on a
//!   device: one whose battery can only be read after switching its receiver to another mode
//!   (Razer BlackShark V2 Pro 2023 and Barracuda X 2022, Logitech G435, Plantronics) is listed
//!   without it.
//! - Only to that maker's USB ids, or (`ANY`) to a receiver whose collection has exactly the page,
//!   usage and report lengths of a chip several brands use, never to one of [`NEVER`].
//! - One that never answers is asked less and less often ([`Asked`]).
//!
//! The byte layouts are facts the makers' web drivers and these projects document: HeadsetControl,
//! OpenRazer, rivalcfg, ckb-next, BatteryHub (Wireless Device Battery Monitor), HaloBattery,
//! OpenMouse and Linux's hid-playstation.c. Bytes are counted from the report id where the
//! collection has them, else from the first byte after it.
use super::hid::{Coll, Io};
use super::receiver::{Bat, Dev, curve, volt_pct};
use crate::sources::bluetooth::BtKind::{self, Audio, Gamepad, Keyboard, Mouse, Other};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::thread::sleep;
use std::time::{Duration, Instant};

/// What a query got: None, no answer; Some(None), the receiver says its device is off (or asleep,
/// or gives no level now); else the battery.
type Got = Option<Option<Bat>>;
const OFF: Got = Some(None);

/// `p` %; over 100 it isn't an answer.
fn pct(p: u8, charging: bool) -> Got {
    (p <= 100).then_some(Some((p, charging, false)))
}

/// One of a gauge's few steps as a percentage.
fn steps(v: u8, charging: bool, lo: u8, hi: u8) -> Got {
    let p = (u32::from(v.clamp(lo, hi) - lo) * 100 / u32::from(hi - lo)) as u8;
    Some(Some((p, charging, false)))
}

fn ms(n: u64) {
    sleep(Duration::from_millis(n));
}

fn sum(b: &[u8]) -> u8 {
    b.iter().fold(0, |a, &x| a.wrapping_add(x))
}

fn xor(b: &[u8]) -> u8 {
    b.iter().fold(0, |a, &x| a ^ x)
}

/// One device behind a USB one.
pub(super) struct Hit {
    pub slot: u8,
    pub name: Option<String>,
    pub kind: Option<BtKind>,
    pub bat: Option<Bat>,
}

/// A USB device's readings.
pub(super) struct Read {
    pub hits: Vec<Hit>,
    /// It's a receiver for several devices: the ones missing from `hits` are off or asleep.
    pub shared: bool,
}

/// How a family of devices is recognised and asked.
struct Fam {
    /// Its USB vendor, [`ANY`] for a chip many brands use.
    vid: u16,
    /// Its products; empty: all of the vendor's.
    pids: &'static [u16],
    coll: fn(&Coll) -> bool,
    /// What they are (Other: as their collections say).
    kind: BtKind,
    /// Seconds between queries at least: a headset that drops its link when asked too often, a
    /// keyboard a query keeps awake.
    every: u64,
    ask: fn(&Io, &Dev) -> Got,
}

const ANY: u16 = 0;

const fn fam(vid: u16, pids: &'static [u16], coll: fn(&Coll) -> bool, kind: BtKind, ask: fn(&Io, &Dev) -> Got) -> Fam {
    Fam { vid, pids, coll, kind, every: 0, ask }
}

/// Never asked by an `ANY` family: makers with their own protocol on the same layouts, and
/// receivers known to misbehave with a foreign query.
fn never(vid: u16, pid: u16) -> bool {
    matches!(vid, 0x046D | 0x054C | 0x045E | 0x057E | 0x1532 | 0x1038 | 0x0B05 | 0x1B1C | 0x258A | 0x03F0 | 0x0951 | 0x413C | 0x372E)
        || matches!((vid, pid), (0x0ECB, 0x20D9) | (0x1915, 0xAC0B) | (0x040B, 0x0897) | (0x10D6, 0x4801 | 0x4802) | (0x1A2C, 0x7FFF))
}

/// A collection's page, usage, and input and output report lengths.
fn lay(c: &Coll, page: u16, usage: u16, i: u16, o: u16) -> bool {
    c.is(page, usage) && (c.in_len, c.out_len) == (i, o)
}

/// A maker's own collection with room for `n`-byte queries.
fn vendor(c: &Coll, n: u16) -> bool {
    c.page >= 0xFF00 && c.out_len >= n && c.in_len > 0
}

/// Compx's (Nordic mice's: ATK, VXE, VGN, Pulsar, Redragon, Attack Shark, Lamzu…) collection.
fn compx_c(c: &Coll) -> bool {
    c.is(0xFF02, 2) && c.in_len >= 17 && c.out_len >= 17
}

/// "DriverCore" (Lamzu, Glorious, Hitscan, G-Wolves, WLMouse…).
fn core_c(c: &Coll) -> bool {
    c.feat_len == 65 && c.page >= 0xFF00
}

const FAMS: &[Fam] = &[
    // --- Sony: the battery is in the controller's own stream; INZONE headsets.
    fam(0x054C, &[0x05C4, 0x09CC, 0x0BA0, 0x0CE6, 0x0DF2], |c| c.is(1, 5), Gamepad, sony_pad),
    fam(0x054C, &[0x0FA8, 0x0EBF, 0x0EC2], |c| c.page == 0xFF04 && c.out_len >= 64, Audio, inzone),
    // --- Logitech's that don't speak HID++ on the usual collections.
    fam(0x046D, &[0x0AF7, 0x0B18, 0x0B21, 0x0B35, 0x0B45], |c| c.is(0xFFA0, 1) && c.out_len >= 64, Audio, centurion),
    fam(0x046D, &[0x0AD8], |c| c.is(0xFF03, 1) && c.out_len > 64, Audio, g735),
    fam(0x046D, &[0x0B39], |c| c.is(0xFF00, 0x0212), Audio, g321),
    fam(0x046D, &[0x0B0B, 0x0B1C], |c| c.is(0xFF32, 0x74), Audio, |io, _| {
        io.ask(&[2, 0x0C, 3, 0, 6, 0x0C], 800, |r| (r[..2] == [2, 0x0C] && r[4] == 6 && r[5] == 0x0C).then(|| pct(r[6], r[8] != 0)))?
    }),
    fam(0x9886, &[], |c| matches!(c.page, 0xFF31 | 0xFF32) && c.usage == 0x74, Audio, astro),
    // --- Razer: mice and keyboards; headsets.
    Fam {
        vid: 0x1532,
        pids: &[0x0576, 0x0577, 0x0579, 0x057A, 0x0A4E, 0x0A55, 0x101B, 0x0565, 0x0574],
        coll: |c| matches!(c.page, 0xFF14 | 0xFF00) && vendor(c, 64),
        kind: Audio,
        every: 300,
        ask: razer_headset,
    },
    fam(0x1532, &[0x0528, 0x0536], |c| c.is(0xFF00, 1) && c.feat_len == 64, Audio, razer_avnera),
    fam(0x1532, &[], |c| c.feat_len == 91, Other, razer),
    // --- SteelSeries.
    fam(0x1038, &[0x12B3, 0x12B6, 0x12D7], |c| c.is(0xFF43, 0x202), Audio, |io, _| {
        io.ask(&[6, 0x12], 1000, |r| Some(if r[2] == 1 { OFF } else { pct(r[3], false) }))?
    }),
    fam(0x1038, &[0x1260, 0x12AD, 0x1252], |c| c.is(0xFF43, 0x202), Audio, |io, _| {
        io.ask(&[6, 0x18], 1000, |r| Some(if r[2] == 0 { OFF } else { pct(r[2], false) }))?
    }),
    fam(0x1038, &[0x12C2], |c| c.iface() == 0 && c.out_len > 0, Audio, |io, _| io.ask(&[0, 0x20], 1000, |r| Some(steps(r[3], r[4] == 1, 0x64, 0x9A)))?),
    fam(0x1038, &[0x1290], |c| c.iface() == 0 && c.out_len > 0, Audio, |io, _| {
        if io.ask(&[0, 0x41, 0xAA], 1000, |r| Some(r[0]))? == 2 {
            return OFF;
        }
        io.ask(&[0, 0x40, 0xAA], 1000, |r| (r[0] <= 4).then(|| steps(r[0], false, 0, 4)))?
    }),
    fam(0x1038, &[0x12E0, 0x12E5, 0x225D], |c| c.iface() == 4 && c.out_len > 0, Audio, |io, _| {
        io.ask(&[6, 0xB0], 1000, |r| (r[..2] == [6, 0xB0]).then(|| if r[15] == 1 { OFF } else { steps(r[6], r[15] == 2, 0, 8) }))?
    }),
    fam(0x1038, &[0x2290], |c| c.is(0xFFC0, 1), Audio, |io, _| {
        io.ask(&[1, 0xB0], 1000, |r| (r[..2] == [1, 0xB0]).then(|| if r[15] == 1 { OFF } else { pct(r[6], r[15] == 2) }))?
    }),
    fam(0x1038, &[], |c| c.is(0xFFC0, 1) && c.out_len > 0, Audio, nova),
    fam(0x1038, AEROX, |c| c.iface() == 3 && c.out_len > 0, Mouse, aerox),
    fam(0x1038, &[0x1830, 0x1872], |c| c.iface() == 3 && c.out_len > 0, Mouse, rival),
    fam(0x1038, &[0x172B, 0x1726], |c| c.iface() == 0 && c.out_len > 0, Mouse, rival),
    // --- Corsair's older headsets (the rest: `bragi`).
    fam(
        0x1B1C,
        &[0x1B1C, 0x1B27, 0x0A14, 0x0A16, 0x0A17, 0x0A1D, 0x0A1A, 0x1B2A, 0x1B23, 0x1B29, 0x0A55, 0x0A51, 0x0A52, 0x0A38, 0x0A4F, 0x0A2B, 0x0A75, 0x0A56],
        |c| matches!(c.page, 0xFFC5 | 0xFF00) && c.out_len > 0,
        Audio,
        |io, _| {
            // Bit 7 of the level: the microphone is up.
            io.ask(&[0xC9, 0x64], 1000, |r| (r[0] == 0x64).then(|| if r[4] == 0 { OFF } else { pct(r[2] & 0x7F, matches!(r[4], 4 | 5)) }))?
        },
    ),
    fam(0x1B1C, &[0x2B2A, 0x2B34], compx_c, Mouse, compx),
    // --- HyperX (HP, and Kingston before it).
    fam(0x03F0, &[0x0FCC, 0x05B7, 0x0C9D, 0x069F, 0x0995, 0x0795], |c| c.out_len >= 62 && c.in_len >= 62, Audio, |io, _| {
        let q = |cmd| io.ask(&[0x66, cmd], 800, |r| (r[..2] == [0x66, cmd]).then(|| [r[2], r[4]]));
        if q(0x82)?[0] == 0 {
            return OFF;
        }
        pct(q(0x89)?[1], q(0x8A).is_some_and(|r| r[0] == 1))
    }),
    fam(0x03F0, &[0x06BE, 0x02CC, 0x03C6], |c| lay(c, c.page, c.usage, 64, 64), Audio, |io, _| {
        let q = |cmd| io.ask(&[0x0C, 2, 3, 1, 0, cmd], 1000, |r| (r[0] == 0x0C && r[5] == cmd && r[6] != 0xFF).then(|| r[6]));
        if q(2)? != 2 {
            return OFF;
        }
        pct(q(6)?, matches!(q(0x48), Some(1 | 2)))
    }),
    fam(0x03F0, &[0x0696, 0x018B, 0x0C8C], |c| c.is(0xFF90, 0x0303), Audio, |io, _| {
        let q = |cmd| io.ask(&[6, 0xFF, 0xBB, cmd], 1000, |r| (r[..4] == [6, 0xFF, 0xBB, cmd]).then(|| [r[4], r[7]]));
        pct(q(2)?[1], q(3).is_some_and(|r| r[0] == 1))
    }),
    fam(0x0951, &[0x1718, 0x16EA, 0x16EB], |c| c.out_len == 62, Audio, |io, d| {
        if d.pid == 0x1718 {
            _ = io.input(6);
        }
        let q = |cmd| io.ask(&[6, 0, 2, 0, 0x9A, 0, 0, 0x68, 0x4A, 0x8E, 0x0A, 0, 0, 0, 0xBB, cmd], 1000, |r| (r[0] == 0x0B && r[2..4] == [0xBB, cmd]).then(|| [r[4], r[7]]));
        pct(q(2)?[1], d.pid != 0x1718 && q(3).is_some_and(|r| r[0] == 1))
    }),
    fam(0x03F0, &[0x098D], |c| vendor(c, 3), Audio, |io, _| {
        let q = |cmd| io.ask(&[0x21, 0xBB, cmd], 1000, |r| (r[0] == 0x21 && r[2] == cmd).then(|| r[3]));
        if q(3)? == 1 {
            return OFF;
        }
        pct(q(0x0B)?, q(0x0C) == Some(1))
    }),
    fam(0x03F0, &[0x08BE], |c| c.is(0xFF13, 0xFF00), Audio, hyperx2),
    fam(0x03F0, &[0x0AB5, 0x0D97, 0x0F98, 0x0DA0, 0x06BF], |c| vendor(c, 2), Mouse, hyperx2),
    fam(0x03F0, &[0x028E, 0x048E], |c| c.is(0xFF00, 1) && vendor(c, 65), Mouse, |io, _| {
        io.ask(&[0, 0x51], 800, |r| (r[0] == 0x51).then(|| if r[4] == 0 { OFF } else { pct(r[4], matches!(r[5], 1 | 2)) }))?
    }),
    fam(0x0951, &[0x16E1], |c| vendor(c, 2), Mouse, |io, _| {
        io.ask(&[0, 0x51], 1000, |r| (r[0] == 0x51).then(|| if r[1..4] == [0, 0, 3] { pct(r[4], r[5] == 1) } else { OFF }))?
    }),
    fam(0x0951, &[0x16C4, 0x1723, 0x1749], |c| vendor(c, 3), Audio, cloud_flight),
    fam(0x03F0, &[0x0E90], |c| vendor(c, 3), Audio, cloud_flight),
    // --- Jabra (not its DECT bases, which answer for themselves).
    fam(0x0B0E, &[], |c| c.page == 0xFF00 && matches!(c.usage, 1 | 5) && c.out_len >= 64, Audio, jabra),
    // --- Other headsets.
    fam(0x3329, &[], |c| c.is(0xFF13, 1) && c.out_len == 62, Audio, airoha),
    fam(0x1E7D, &[0x3A3F], |c| c.is(0xFF00, 1) && c.out_len >= 64, Audio, |io, _| {
        io.ask(&[0, 0x8A, 7, 6, 1], 1500, |r| (r[..4] == [0x8A, 0x83, 6, 2]).then(|| pct(volt_pct(u16::from_le_bytes([r[6], r[7]])), r[10] == 1)))?
    }),
    fam(0x36F9, &[], |c| matches!(c.page, 0xFF90 | 0xFF82 | 0xFF00) && lay(c, c.page, 1, 64, 64), Audio, |io, _| {
        if let Some(p) = io.ask(&[0x55, 0x65], 800, |r| (r[..2] == [0x55, 0x65] && (1..=100).contains(&r[3])).then(|| r[3])) {
            return pct(p, false);
        }
        io.ask(&[0x55, 0x10, 1], 800, |r| (r[..2] == [0x55, 0x10]).then(|| if r[4] == 1 { pct(r[7], false) } else { OFF }))?
    }),
    // --- Mice.
    fam(0x3554, &[], |c| compx_c(c) && c.in_len == 17, Mouse, compx),
    fam(0x373B, &[], compx_c, Mouse, compx),
    fam(0x33E4, &[], compx_c, Mouse, compx),
    fam(0x3710, &[], compx_c, Mouse, compx),
    fam(0x3770, &[], compx_c, Mouse, compx),
    fam(0x35BB, &[0xD3FA, 0xD3FB, 0xD3FC, 0xD3FD], compx_c, Mouse, compx),
    fam(0x379A, &[0x3328, 0x0CEC, 0x3319], compx_c, Mouse, compx),
    fam(0x3710, &[0x3402, 0x3406, 0x5402, 0x5403], |c| c.is(0xFFFF, 1) && c.feat_len == 65, Mouse, pulsar),
    fam(0x373E, &[], core_c, Mouse, core),
    fam(0x37B0, &[], core_c, Mouse, core),
    fam(0x3770, &[], core_c, Mouse, core),
    fam(0x33E4, &[], core_c, Mouse, core),
    fam(0x36A7, &[0xA874], core_c, Mouse, core),
    // 258A is also Royal Kludge's keyboards': only Glorious's mice.
    fam(0x258A, &[0x2011, 0x2012, 0x2013, 0x2014, 0x201A, 0x2022, 0x2023, 0x2024, 0x2025, 0x2033, 0x2034, 0x2036], core_c, Mouse, core),
    fam(0x25A7, &[0xFA07, 0xFA08, 0xFA09, 0xFA0A, 0xFA34, 0xFA48, 0xFA49, 0xFA4A, 0xFA55, 0xFA7B, 0xFA7C], areson_c, Mouse, areson),
    fam(0x260D, &[0x1074, 0x1090, 0x1125], areson_c, Mouse, areson),
    fam(0x14A5, &[0xC009], areson_c, Mouse, areson),
    fam(0x3367, &[0x1961], areson_c, Mouse, areson),
    fam(0x3367, &[0x1970], |c| c.is(0xFF01, 2) && c.feat_len >= 20, Mouse, |io, _| {
        io.set(&[0xA1, 0xB4])?;
        for _ in 0..3 {
            ms(150);
            let r = io.get(0xA1)?;
            match r[1] {
                1 => return pct(r[16], false),
                3 => {} // busy
                _ => return OFF,
            }
        }
        None
    }),
    // Attack Shark, Delux: the receiver says it by itself every 2 s.
    fam(0x1D57, &[], |c| c.in_len >= 5 && (c.page == 0x000A || c.is(0xFF00, 1)), Mouse, |io, _| {
        io.hear(2600, |r| (r[0] == 3 && matches!(r[2], 0x40 | 0x41) && r[3] <= 3 && r[4] <= 100).then(|| pct(r[4], r[3] >= 2)))?
    }),
    // Rapoo: by itself too, every 3 s.
    fam(0x24AE, &[], |c| c.is(0xFF00, 2) && c.in_len >= 7, Mouse, |io, d| {
        let old = matches!(d.pid, 0x1233 | 0x4433 | 0x1244);
        io.hear(4000, |r| match r[0] {
            0xBB if old && r[1] == 0xB0 && r[6] <= 100 => Some(pct(r[6], r[5] == 2)),
            7 if !old && (1..=100).contains(&r[8]) => Some(pct(r[8], r[7] == 2)),
            _ => None,
        })?
    }),
    fam(0x0DB0, &[0x9E22, 0x0D3C, 0x0D3B], |c| vendor(c, 65), Mouse, |io, _| {
        io.ask(&[0, 0x0F, 0x20], 800, |r| (r[..2] == [0x0F, 0x20]).then(|| if r[14] == 0 { OFF } else { pct(r[14] & 0x7F, r[14] & 0x80 != 0) }))?
    }),
    fam(0x04A5, &[0x8005, 0x8006], |c| c.out_len >= 64 && c.in_len >= 64 && (c.page >= 0xFF00 || c.page == 0xFF), Mouse, |io, _| {
        // mV first: 0 (dropped as a report id would be), the mouse isn't there.
        io.ask(&[0, 0xA5, 3], 800, |r| (2500..=4500).contains(&u16::from_le_bytes([r[0], r[1]])).then(|| pct(r[2], false)))?
    }),
    fam(0x1E71, &[0x2101, 0x2129], |c| c.is(0xFFCA, 1), Mouse, |io, _| {
        let (q, unnumbered) = ([0, 0x4E, 2, 0x81, 0, 0xB0], io.out_len() == 65);
        io.ask(&q[usize::from(!unnumbered)..], 800, |r| (r[..3] == [0x4E, 2, 0x97] && r[18] == 0).then(|| pct(r[17], r[22] & 1 != 0)))?
    }),
    fam(0x1915, &[0xAC11, 0xAC12, 0xAC13, 0xAC1C, 0xAD8C, 0xAE1C, 0xAE11], |c| c.page >= 0xFF00 && c.feat_len >= 32, Mouse, |io, d| {
        io.set(&[5, 0x15, 0, 0, 1])?;
        for _ in 0..3 {
            ms(60);
            let r = io.get(5)?;
            if r[..2] == [5, 0x15] {
                let wired = matches!(d.pid, 0xAC11..=0xAC13 | 0xAE11);
                return if r[12] == 0 && !wired { OFF } else { pct(if r[11] != 0 { 100 } else { r[9] }, r[10] != 0) };
            }
        }
        None
    }),
    fam(0x258A, &[0x002F], |c| c.iface() == 1 && c.is(0xFF00, 1) && c.feat_len == 8, Mouse, |io, _| {
        let q = |cmd| {
            io.set(&[5, cmd])?;
            ms(100);
            io.get(5).filter(|r| r[..2] == [5, cmd])
        };
        if q(0x80)?[2] != 1 {
            return OFF;
        }
        q(0x90).filter(|r| r[2] == 0x11).and_then(|r| pct(r[3], false))
    }),
    fam(0x3837, &[0x4245, 0x418C], |c| lay(c, 0xFF01, 0x10, 65, 65), Mouse, yjx),
    fam(0xA8A5, &[0x2255, 0x2266], |c| lay(c, 0xFF01, 0x10, 65, 65), Mouse, yjx),
    fam(0xA8A4, &[0x2255], |c| lay(c, 0xFF01, 0x10, 65, 65), Mouse, yjx),
    fam(0x0BDA, &[0xFFE0, 0xFFE1, 0xFFE5, 0xFFF2], |c| c.iface() == 4 && c.out_len >= 21, Mouse, |io, _| {
        io.ask(&[0xB5, 6], 1500, |r| (r[0] == 0xB4).then(|| pct(r[20] & 0x7F, r[20] & 0x80 != 0)))?
    }),
    fam(0x249A, &[], |c| c.iface() == 2 && (c.in_len, c.out_len) == (33, 33), Mouse, aj179),
    fam(0x248A, &[], |c| c.iface() == 2 && (c.in_len, c.out_len) == (33, 33), Mouse, aj179),
    fam(0x3434, &[], |c| c.page == 0x8C && c.feat_len >= 16, Mouse, |io, _| {
        io.set(&[0x51, 6])?;
        for _ in 0..5 {
            ms(40);
            let r = io.get(0x51)?;
            if r[..2] == [0x51, 6] {
                return if r[2] == 1 && r[4..6] == [0x34, 0x34] { pct(r[11], r[12] == 1) } else { OFF };
            }
        }
        None
    }),
    fam(0x3434, &[0xD028, 0xD029, 0xD048, 0xD05A, 0xD09D], |c| c.is(0xFFC1, 1) && c.out_len >= 21, Mouse, |io, _| {
        io.ask(&[0xB3, 6], 600, |r| (r[1] == 6).then(|| if r[20] & 0x7F == 0 { OFF } else { pct(r[20] & 0x7F, r[20] & 0x80 != 0) }))?
    }),
    // --- Keyboards.
    fam(0x3554, &[0xFA09], by_c, Keyboard, by),
    fam(0x41E4, &[0x2001, 0x2004], by_c, Keyboard, by),
    fam(0x05AC, &[0x024F], |c| c.iface() == 1 && lay(c, 0xFF02, 2, 20, 20), Keyboard, by),
    fam(0x05AC, &[0x024F], |c| c.iface() == 3 && sonix_c(c), Keyboard, sonix),
    fam(0x0C45, &[0xFEFE, 0xFDFD], |c| c.iface() == 3 && sonix_c(c), Keyboard, sonix),
    fam(0x342D, &[0xE479, 0xE411, 0xE489, 0xE485, 0xE4BC, 0xE4C2, 0xE407, 0xE51A, 0xE487, 0xE537, 0xE49F, 0xE4C5, 0xE471, 0xEA80], sonix_c, Keyboard, sonix),
    fam(0x36B0, &[0x30BD, 0x3122, 0x3035, 0x3005, 0x2003], sonix_c, Keyboard, sonix),
    fam(0x362D, &[0xD028, 0xD030, 0xD101, 0xD107], sonix_c, Keyboard, sonix),
    fam(0x373B, &[0x111F, 0x1053, 0x1151, 0x1193, 0x11FF], sonix_c, Keyboard, sonix),
    fam(0x19F5, &[0x3245, 0x32F5], sonix_c, Keyboard, sonix),
    fam(0x0DB0, &[0x0CA0, 0x8A8F], sonix_c, Keyboard, sonix),
    fam(0x1A2C, &[0x8FFF, 0xA034, 0xA036], |c| c.iface() == 0 && lay(c, 0xFF02, 2, 65, 65), Keyboard, |io, _| {
        io.ask(&[0, 0xAA, 0x55, 0xCC, 0x33, 0x0E], 800, |r| (r[..5] == [0xAA, 0x55, 0xCC, 0x33, 0x0E]).then(|| if r[6] == 0 { OFF } else { pct(r[5], false) }))?
    }),
    Fam { vid: 0x046A, pids: &[0x00EA, 0x00E3, 0x01B7, 0x01B2, 0x01E4], coll: evision_c, kind: Keyboard, every: 600, ask: |io, _| evision(io, &[3, 0, 0, 0x55]) },
    fam(0x19F5, &[0xA011], |c| lay(c, 1, 0, 65, 65), Keyboard, |io, _| {
        io.ask(&[0, 0x55, 5, 0, 0x21, 1, 0x20], 600, |r| (r[..2] == [0xAA, 5] && r[4..6] == [1, 0x20]).then(|| pct(r[8] & 0x7F, r[8] & 0x80 != 0)))?
    }),
    // --- Game controllers.
    fam(0x2DC8, &[], |c| c.is(1, 5) && c.in_len >= 15, Gamepad, |io, _| {
        io.hear(500, |r| (matches!(r[0], 1 | 4)).then(|| if r[14] & 0x7F == 0 { None } else { pct(r[14] & 0x7F, r[14] & 0x80 != 0) }))?
    }),
    fam(0x3537, &[0x1098, 0x1141, 0x10BD, 0x105A, 0x10BE], |c| c.page == 0xFF7A && c.out_len >= 64, Gamepad, |io, _| {
        // 0xFF: charging, which it gives no level for.
        io.ask(&[0, 1, 1], 800, |r| (r[0] == 1).then(|| if r[18] == 0xFF { OFF } else { pct(r[18], false) }))?
    }),
    fam(0x3537, &[0x100B], |c| c.is(0xFFF0, 0x40), Gamepad, |io, _| io.ask(&[0x0F, 3], 800, |r| (r[0] == 0x12).then(|| pct(r[36], r[35] != 0)))?),
    // --- Chips many brands use, known by their exact collection.
    fam(ANY, &[], |c| lay(c, 0xFF02, 2, 17, 17), Mouse, compx),
    fam(ANY, &[], |c| c.is(0xFF13, 1) && (c.in_len, c.out_len) == (62, 62), Audio, airoha),
    fam(ANY, &[], |c| c.is(0xFF90, 1) && c.in_len == c.out_len && matches!(c.in_len, 64 | 65) && c.feat_len == 0, Audio, |io, _| {
        // 2 in use, 3 charging, 4 full, 0x1A the headset is off (as 55 0A is). One dongle echoes
        // the query's 1 and then says its level.
        io.ask(&[0x55, 0x65, 1], 1500, |r| match r[..4] {
            [0x55, 0x0A, ..] | [0x55, 0x65, _, 0x1A] => Some(OFF),
            [0x55, 0x65, p, s @ (0 | 2..=4)] => Some(pct(p, s != 2)),
            [0x55, 0x65, 1, p @ 5..=100] => Some(pct(p, false)),
            _ => None,
        })?
    }),
    fam(ANY, &[], |c| lay(c, 0xFFB5, 1, 8, 8), Mouse, |io, _| {
        // Its status page, in 4-byte pieces (the one at 0x94), or the report it sends when it wakes.
        io.ask(&[0xB5, 5], 1200, |r| match r[..4] {
            [0xB5, 5, 0x94, 4] if r[6] <= 100 => Some(pct(r[6], false)),
            [0xB5, 0x67, ..] if r[7] <= 100 => Some(pct(r[7], false)),
            _ => None,
        })?
    }),
    Fam { vid: ANY, pids: &[], coll: evision_c, kind: Keyboard, every: 600, ask: |io, _| evision(io, &[]) },
];

/// A product of vendor `f.vid` the family doesn't speak for: another of its maker's protocols.
fn other(f: &Fam, d: &Dev) -> bool {
    match f.vid {
        ANY => never(d.vid, d.pid) || matches!(d.vid, 0x36F9 | 0x046A | 0x38EE | 0x10F5) || (d.vid, d.pid) == (0x320F, 0x22A0),
        // Keyboards.
        0x3710 => matches!(d.pid >> 8, 0x24 | 0x25 | 0x86 | 0xF0),
        0x3554 => f.pids.is_empty() && matches!(d.pid, 0xFA08 | 0xFA09 | 0xFB40),
        0x0B0E => matches!(d.pid, 0x1000..=0x115F | 0xA700..=0xA7FF | 0xAE00..=0xAEFF),
        _ => false,
    }
}

/// The families `d` belongs to, with its collections to ask.
fn fams(d: &Dev) -> impl Iterator<Item = (&'static Fam, &Coll)> {
    let boot = ["boot", "dfu", "firmware", "upgrade", " isp", " ota"].iter().any(|w| d.name.to_lowercase().contains(w));
    // A maker's own families go first: one of them, and no shared chip's is tried.
    let own = FAMS.iter().any(|f| f.vid == d.vid && (f.pids.is_empty() || f.pids.contains(&d.pid)) && !other(f, d) && d.colls.iter().any(|c| (f.coll)(c)));
    let vid = if own { d.vid } else { ANY };
    FAMS.iter()
        .filter(move |f| !boot && f.vid == vid && (f.pids.is_empty() || f.pids.contains(&d.pid)) && !other(f, d))
        // The last interface first: where two have the same collection, the first one refuses.
        .flat_map(move |f| d.colls.iter().rev().filter(move |c| (f.coll)(c)).map(move |c| (f, c)))
}

/// What `d` is, when its family says it better than its collections (a mouse receiver that starts
/// with a keyboard).
pub(super) fn kind(d: &Dev) -> Option<BtKind> {
    fams(d).map(|(f, _)| f.kind).find(|&k| k != Other)
}

/// When a USB device was last asked, how many times in a row it didn't answer, and whether it
/// ever has.
struct Asked {
    at: Instant,
    silent: u32,
    ever: bool,
}
static ASKED: Mutex<BTreeMap<String, Asked>> = Mutex::new(BTreeMap::new());

/// Whether it's too soon to ask again: `every` seconds, and one that has never answered (a wired
/// mouse, a model with another protocol, one asleep since lumbak started) after as many minutes as
/// times it was silent, 15 at most.
fn wait(a: &Asked, every: u64, now: Instant) -> bool {
    let back = if a.ever { 0 } else { u64::from(a.silent.min(15)) * 60 };
    now.saturating_duration_since(a.at) < Duration::from_secs(every.max(back))
}

/// Forgets the devices unplugged: plugged in again, they are asked at once.
pub(super) fn keep(present: &[String]) {
    ASKED.lock().unwrap().retain(|k, _| present.contains(k));
}

/// The battery of `d`, or of the devices behind it. None: nothing of its (no family of these, no
/// answer, or not asked now).
pub(super) fn read(d: &Dev) -> Option<Read> {
    let shared: Option<fn(&Dev) -> Option<Vec<Hit>>> = match (d.vid, d.pid) {
        (0x0B05, _) => Some(rog),
        (0x1B1C, _) if d.colls.iter().any(bragi_c) => Some(bragi),
        (v, p) if RONGYUAN.contains(&(u32::from(v) << 16 | u32::from(p))) => Some(rongyuan),
        _ => None,
    };
    let every = fams(d).map(|(f, _)| f.every).max();
    if shared.is_none() && every.is_none() {
        return None;
    }
    let now = Instant::now();
    if ASKED.lock().unwrap().get(&d.usb).is_some_and(|a| wait(a, every.unwrap_or(0), now)) {
        return None;
    }
    let r = match shared {
        Some(f) => f(d).map(|hits| Read { hits, shared: true }),
        None => fams(d).find_map(|(f, c)| (f.ask)(&Io::open(c)?, d)).map(|bat| Read { hits: vec![Hit { slot: 0, name: None, kind: None, bat }], shared: false }),
    };
    let mut asked = ASKED.lock().unwrap();
    let a = asked.entry(d.usb.clone()).or_insert(Asked { at: now, silent: 0, ever: false });
    a.at = now;
    match r {
        Some(_) => (a.silent, a.ever) = (0, true),
        None => a.silent += 1,
    }
    r
}

/// Makers whose devices' USB names don't say it ("2.4G Wireless Receiver").
const MAKERS: &[(u16, &str)] = &[
    (0x03F0, "HyperX"),
    (0x04A5, "ZOWIE"),
    (0x0951, "HyperX"),
    (0x0B05, "ASUS ROG"),
    (0x0B0E, "Jabra"),
    (0x0DB0, "MSI"),
    (0x1038, "SteelSeries"),
    (0x10F5, "Turtle Beach"),
    (0x1532, "Razer"),
    (0x1B1C, "Corsair"),
    (0x1D57, "Attack Shark"),
    (0x1E71, "NZXT"),
    (0x1E7D, "ROCCAT"),
    (0x249A, "Ajazz"),
    (0x24AE, "Rapoo"),
    (0x25A7, "Redragon"),
    (0x2DC8, "8BitDo"),
    (0x3329, "Audeze"),
    (0x3367, "Endgame Gear"),
    (0x33E4, "G-Wolves"),
    (0x3434, "Keychron"),
    (0x3537, "GameSir"),
    (0x36F9, "XIBERIA"),
    (0x3710, "Pulsar"),
    (0x373B, "ATK"),
    (0x373E, "LAMZU"),
    (0x3770, "Hitscan"),
    (0x37B0, "LAMZU"),
    (0x3837, "MCHOSE"),
    (0x38A6, "AULA"),
    (0x41E4, "MCHOSE"),
    (0x9886, "ASTRO"),
];

/// A device's USB name as its user knows it: without what its receiver adds ("DeathAdder V2 Pro
/// Dongle"), and its maker's where it only says that it is a receiver.
pub(super) fn nice(name: &str, vid: u16) -> String {
    if (vid, name) == (0x054C, "Wireless Controller") {
        return "PlayStation Controller".into();
    }
    const RADIO: &[&str] = &["dongle", "receiver", "transmitter", "2.4g", "2.4ghz", "(wired)", "(wireless)"];
    const GENERIC: &[&str] = &[
        "usb", "wireless", "wired", "gaming", "mouse", "keyboard", "headset", "headphone", "device", "composite", "hid", "nano", "adapter", "audio", "1k", "2k", "4k", "8k", "2.4", "ghz", "rf",
    ];
    let is = |set: &[&str], w: &str| set.contains(&w.to_lowercase().as_str());
    let mut words: Vec<&str> = name.split_whitespace().collect();
    while words.len() > 1 && words.last().is_some_and(|w| is(RADIO, w)) {
        words.pop();
    }
    if name.starts_with("USB ") && name.contains(':') || words.iter().all(|w| is(RADIO, w) || is(GENERIC, w)) {
        return MAKERS.iter().find(|m| m.0 == vid).map_or(name, |m| m.1).into();
    }
    words.join(" ")
}

// ---------------------------------------------------------------------------------- Readers

/// The controller's own report: a DualShock 4's byte 30, a DualSense's 53 (hid-playstation.c).
fn sony_pad(io: &Io, d: &Dev) -> Got {
    let ds4 = !matches!(d.pid, 0x0CE6 | 0x0DF2);
    io.hear(500, |r| (r[0] == 1).then(|| sony_bat(ds4, d.pid == 0x0BA0, r[if ds4 { 30 } else { 53 }])))?
}

/// `b`'s low half: the level, 0 to 10; the high one: the cable (a DualShock 4's bit 4, always
/// set on USB: a pad that only imitates one leaves it all at 0), or a DualSense's state (1
/// charging, 2 full). `adapter`: Sony's wireless adapter, 0 without a controller.
fn sony_bat(ds4: bool, adapter: bool, b: u8) -> Got {
    let (level, high) = (b & 0x0F, b >> 4);
    if !ds4 {
        return if high == 2 { pct(100, true) } else { pct((level * 10 + 5).min(100), high == 1) };
    }
    match high & 1 != 0 {
        true => pct((level * 10).min(100), level < 11),
        false if adapter && b != 0 => pct((level * 10 + 5).min(100), false),
        false => OFF,
    }
}

/// Sony INZONE H9 II, H5 and Buds: an HCI vendor command, its event back.
fn inzone(io: &Io, d: &Dev) -> Got {
    const TID: u8 = 0x5A;
    let mut q = [2, 12, 1, 0, 0xFC, 8, 0x96, 0xC3, 0x41, 4, 1, TID, 0, 0];
    q[13] = sum(&q[6..13]);
    let r = io.ask(&q, 1500, |r| {
        let ok = r[2..4] == [4, 0xFF] && r[5..8] == [0, 0x96, 0xC3] && r[9] == 4 && matches!(r[10], 0x10 | 0xA0) && r[11..13] == [TID, 0];
        ok.then(|| [r[13], r[14], r[16]])
    })?;
    if d.pid == 0x0EC2 {
        // The buds: the lower of the two (0xFF: in the case).
        return r[1..].iter().filter(|&&p| p <= 100).min().map_or(OFF, |&p| pct(p, false));
    }
    if r[1] == 0xFF { OFF } else { pct(r[1], r[0] != 0) }
}

/// Logitech's Centurion (G PRO X 2 and X 3, G522, G325, ASTRO A20 X): the receiver's root feature
/// gives the bridge to the headset, the headset's root gives its battery feature.
fn centurion(io: &Io, d: &Dev) -> Got {
    let pre: &[u8] = if d.pid == 0x0AF7 { &[0x51] } else { &[0x50, 0x23] };
    let h = pre.len();
    let frame = |p: &[u8]| [pre, &[p.len() as u8 + 1, 0], p].concat();
    // A frame's payload.
    let body = |r: &[u8]| -> Option<Vec<u8>> {
        let n = usize::from(r[h]);
        (r.starts_with(pre) && n > 1).then(|| r.get(h + 2..h + 1 + n).map(<[u8]>::to_vec))?
    };
    let bridge = io.ask(&frame(&[0, 1, 0, 3]), 1000, |r| body(r).filter(|p| p.len() > 2 && p[0] == 0).map(|p| p[2]))?;
    if bridge == 0 {
        return None;
    }
    // Some(None): the headset is off.
    let ask = |feat: u8, params: &[u8]| -> Option<Option<Vec<u8>>> {
        let q = [&[bridge, 0x11, 0, 3 + params.len() as u8, 0, feat, 1][..], params].concat();
        let mut acked = false;
        let got = io.ask(&frame(&q), 1500, |r| {
            let p = body(r)?;
            match p[..] {
                [0xFF, b, 0x11, _, ..] if b == bridge => Some(None),
                [b, 0, _, 0, ..] if b == bridge => Some(None),
                [b, 0x11, ..] if b == bridge => {
                    acked = true;
                    None
                }
                [b, 0x10, _, _, 0, f, _, ref data @ ..] if b == bridge && f == feat => Some(Some(data.to_vec())),
                [b, 0x10, _, _, 0, 0xFF, f, ..] if b == bridge && f == feat => Some(None),
                _ => None,
            }
        });
        got.or(acked.then_some(None))
    };
    let Some(root) = ask(0, &[1, 4])? else { return OFF };
    let feat = root.first().copied().filter(|&f| f != 0)?;
    let Some(b) = ask(feat, &[])? else { return OFF };
    pct(*b.first()?, matches!(b.get(2), Some(1..=3)))
}

/// Logitech G735: HID++ 2.0 inside its dongle's own report (0xF2).
fn g735(io: &Io, _: &Dev) -> Got {
    const SW: u8 = 0x0B;
    let ask = |feat: u8, params: &[u8]| {
        let q = [&[0xF2, 1, 5, 0x1E, 0xFA, 0x82, 0x40, 0xCE, 0, 0, 0, 0x20, 0, 0, 0, 0, feat, SW][..], params].concat();
        io.ask(&q, 800, |r| (r[0] == 0xF2 && r[16..18] == [feat, SW]).then(|| [r[18], r[20]]))
    };
    let [feat, _] = ask(0, &[1, 4])?;
    if feat == 0 {
        return None;
    }
    let [p, charging] = ask(feat, &[])?;
    pct(p, matches!(charging, 1 | 2))
}

fn g321(io: &Io, _: &Dev) -> Got {
    io.set(&[0x24, 0x2B, 0])?;
    io.hear(800, |r| (r[..4] == [0x27, 0x2B, 0, 0x0B]).then(|| pct(r[14], false)))?
}

/// ASTRO A50 (Gen 3, Gen 4) and A20: the headset's state, then its battery.
fn astro(io: &Io, _: &Dev) -> Got {
    let q = |cmd| io.ask(&[2, cmd], 800, |r| (r[0] == 2 && matches!(r[1], 1 | 2)).then(|| (r[1] == 2).then_some(r[3])))?;
    if q(0x54)? & 3 == 0 {
        return OFF;
    }
    let b = q(0x7C)?;
    pct(b & 0x7F, b & 0x80 != 0)
}

/// Razer's 90-byte command (OpenRazer): class 7, `id` 0x80 the level (0 to 255), 0x84 charging.
/// `tid`: the device's transaction id. Err(true): off; Err(false): it doesn't have it.
fn razer_cmd(io: &Io, tid: u8, id: u8) -> Option<Result<u8, bool>> {
    let q = razer_query(tid, id);
    let (mut off, mut busy) = (false, false);
    for i in 0..4 {
        if !busy {
            io.set(&q)?;
        }
        ms(if i == 0 { 15 } else { 40 });
        let Some(r) = io.get(0) else { continue };
        if r[2] != tid || r[7..9] != [7, id] {
            continue;
        }
        busy = r[1] == 1;
        match r[1] {
            1 => {}
            2 => return Some(Ok(r[10])),
            4 => off = true,
            _ => return Some(Err(false)),
        }
    }
    off.then_some(Err(true))
}

/// Report id 0, then the 90 bytes: [1] transaction, [5] size, [6] class, [7] command, [88] the xor
/// of 2 to 87.
fn razer_query(tid: u8, id: u8) -> [u8; 91] {
    let mut q = [0u8; 91];
    (q[2], q[6], q[7], q[8]) = (tid, 2, 7, id);
    q[89] = xor(&q[3..89]);
    q
}

fn razer(io: &Io, d: &Dev) -> Got {
    let tids: &[u8] = match d.pid {
        0x025C | 0x0271 | 0x0290 | 0x0296 | 0x02BA | 0x02C9 | 0x02D2 | 0x02D5 => &[0x9F],
        0x0258 | 0x0292 | 0x0298 | 0x02B9 | 0x02CD | 0x02D4 | 0x02D7 => &[0x1F],
        0x025A => &[0x3F],
        _ => &[0x1F, 0x3F, 0xFF, 8, 0x9F],
    };
    let mut off = false;
    for &t in tids {
        match razer_cmd(io, t, 0x80) {
            // 0: a wired one, it has no battery to speak of.
            Some(Ok(0)) => return None,
            Some(Ok(v)) => return pct(((u32::from(v) * 100 + 127) / 255) as u8, matches!(razer_cmd(io, t, 0x84), Some(Ok(1)))),
            Some(Err(o)) => off |= o,
            None => {}
        }
    }
    off.then_some(None)
}

/// BlackShark V3 family, BlackShark V2 HyperSpeed, Barracuda X Chroma: command 0x21 the level (and
/// charging, in one answer or with 0x2A).
/// OpenRazer saw a V3 drop its radio link when asked every few seconds: `every`.
fn razer_headset(io: &Io, _: &Dev) -> Got {
    let q = |cmd: u8| {
        let mut b = [0u8; 64];
        (b[0], b[2], b[6], b[9], b[10]) = (2, 0x60, 4, 0x80, cmd);
        b[62] = xor(&b[..62]);
        io.ask(&b, 650, |r| (r[0] == 2 && r[2] == 0x60 && r[10] == cmd && r[12] >= 1).then(|| [r[12], r[13], r[14]]))
    };
    let [n, p, c] = q(0x21)?;
    pct(p, if n >= 2 { c == 1 } else { q(0x2A).is_some_and(|r| r[1] == 1) })
}

/// BlackShark V2 Pro (2020), Barracuda X (2021).
fn razer_avnera(io: &Io, _: &Dev) -> Got {
    io.set(&[0xFF, 0x0A, 0, 0xFD, 4, 0x12, 0xF1, 2, 5])?;
    let mut stale = false;
    for _ in 0..5 {
        ms(100);
        let r = io.get(0xFF)?;
        stale = r[..3] == [0xFF, 1, 0];
        if r[..3] == [0xFF, 0x0F, 5] && r[3..9] == [0xFE, 0x12, 4, 0x1F, 8, 5] {
            // The voltage 0: off.
            return if r[12..14] == [0, 0] { OFF } else { pct(r[14], matches!(r[11], 9 | 6)) };
        }
    }
    stale.then_some(None)
}

/// SteelSeries' Arctis 7+, Nova 3P, 5 and 7, and GameBuds: one status request, a layout each.
fn nova(io: &Io, d: &Dev) -> Got {
    io.ask(&[0, 0xB0], 1000, |r| (r[0] == 0xB0).then(|| nova_bat(d.pid, r)))?
}

fn nova_bat(pid: u16, r: &[u8]) -> Got {
    match pid {
        0x220E | 0x2212 | 0x2216 | 0x2236 => {
            if r[1] == 1 {
                OFF
            } else {
                steps(r[2], r[3] == 1, 0, 4)
            }
        }
        0x2269 | 0x226D | 0x2232 | 0x2253 => {
            if r[1] == 2 {
                OFF
            } else {
                pct(r[3], r[4] == 1)
            }
        }
        0x230A | 0x2317 => [(r[3], r[5]), (r[4], r[6])].iter().filter(|b| b.0 == 3).map(|b| b.1).min().map_or(OFF, |p| pct(p, false)),
        0x2202 | 0x2206 | 0x220A | 0x223A | 0x227A | 0x22A4 if r[3] != 0 => steps(r[2], matches!(r[3], 1 | 2), 0, 4),
        0x22A1 | 0x227E | 0x2258 | 0x229E | 0x22AD | 0x22A9 | 0x22A5 | 0x22A7 if r[3] != 0 => pct(r[2], matches!(r[3], 1 | 2)),
        0x2202 | 0x2206 | 0x220A | 0x223A | 0x227A | 0x22A4 | 0x22A1 | 0x227E | 0x2258 | 0x229E | 0x22AD | 0x22A9 | 0x22A5 | 0x22A7 => OFF,
        _ => None,
    }
}

/// Aerox, Prime: the receiver's, and the mouse's on its cable.
const AEROX: &[u16] = &[
    0x1838, 0x183A, 0x1878, 0x187A, 0x1890, 0x1892, 0x1852, 0x1854, 0x185C, 0x185E, 0x1858, 0x185A, 0x1840, 0x1842, 0x1848, 0x184A, 0x1860,
];

fn aerox(io: &Io, d: &Dev) -> Got {
    let wired = matches!(d.pid, 0x183A | 0x187A | 0x1892 | 0x1854 | 0x185E | 0x185A | 0x1842 | 0x184A);
    let cmd = if wired { 0x92 } else { 0xD2 };
    // The mouse may be asleep: asked again while it wakes up.
    (0..4).find_map(|_| {
        io.ask(&[0, cmd], 250, |r| {
            (r[0] == cmd).then(|| {
                if matches!(d.pid, 0x1890 | 0x1892) {
                    return if r[1..3] == [0, 0] { OFF } else { pct(r[2], r[1] != 0) };
                }
                // Steps of 5 %, from 1; bit 7: charging.
                let n = r[1] & 0x7F;
                if n == 0 { OFF } else { pct(n.saturating_sub(1).saturating_mul(5), r[1] & 0x80 != 0) }
            })
        })
    })?
}

/// Rival 3 Wireless, Rival 650.
fn rival(io: &Io, _: &Dev) -> Got {
    io.ask(&[0, 0xAA, 1], 300, |r| Some(pct(r[0], r[2] != 0)))?
}

/// HyperX Cloud Alpha 2, Pulsefire Haste 2: 0x52 the link, 0x50 the battery.
fn hyperx2(io: &Io, d: &Dev) -> Got {
    let q = |cmd: u8, sub: u8| io.ask(&[cmd, sub], 1000, |r| (r[0] == 0xFF || r[..2] == [cmd + 1, sub]).then(|| [r[0], r[2], r[3]]));
    if d.pid != 0x0D97 && q(0x52, 1).is_some_and(|r| r[0] != 0xFF && r[1] == 0) {
        return OFF;
    }
    // 0xFF: the mouse is waking up.
    let [_, p, c] = (0..4).find_map(|_| q(0x50, 2).filter(|r| r[0] != 0xFF))?;
    pct(p, matches!(c, 1 | 2))
}

/// HyperX Cloud Flight: its voltage (HeadsetControl's curve).
fn cloud_flight(io: &Io, _: &Dev) -> Got {
    let mv = io.ask(&[0x21, 0xFF, 5], 1000, |r| Some(u16::from_be_bytes([r[3], r[4]])))?;
    // Over 4.1 V it's the charger's: no level to tell.
    match mv {
        2500..=4107 => pct(curve(mv, &[(3975, 100), (3950, 93), (3900, 82), (3850, 71), (3800, 55), (3750, 36), (3700, 16), (3650, 5), (3400, 0)]), false),
        _ => None,
    }
}

/// Jabra's GNP: class 0x12, 2. The headset is 8 on its own cable, 4 behind a Link dongle.
fn jabra(io: &Io, d: &Dev) -> Got {
    let dongle = d.name.contains("Link");
    for to in if dongle { [4, 8] } else { [8, 4] } {
        let seq = 0x20 + to;
        let r = io.ask(&[5, to, 0, seq, 0x46, 0x12, 2], 700, |r| {
            let mine = r[..2] == [5, 0] && r[2] == to && r[3] == seq && r[4] & 0xC0 == 0xC0;
            (mine && (r[5] == 0xFE || r[5..7] == [0x12, 2])).then(|| [r[5], r[6], r[7], r[8]])
        });
        match r {
            // Refused by the dongle: its headset is off.
            Some([0xFE, why, ..]) if to == 4 && (dongle || why == 0xF3) => return OFF,
            Some([0x12, _, flags, p]) => return pct(p, flags & 1 != 0),
            _ => {}
        }
    }
    None
}

/// Airoha's headset chip (Audeze Maxwell, Skullcandy, Endorfy, Edifier…): RACE "get battery"
/// (0x0CD6) of the headset behind the dongle; the answer waits in input report 7.
fn airoha(io: &Io, _: &Dev) -> Got {
    io.write(&[6, 7, 0x80, 5, 0x5A, 3, 0, 0xD6, 0x0C, 0])?;
    let mut heard = false;
    for _ in 0..10 {
        ms(60);
        let Some(r) = io.input(7) else { continue };
        heard |= r[1] != 0;
        if let Some(p) = race(&r) {
            return pct(p, false);
        }
    }
    heard.then_some(None)
}

/// The level in a RACE battery indication: 05 5D, length, D6 0C, status 0, role, %.
fn race(r: &[u8]) -> Option<u8> {
    r.windows(9).find(|w| w[..2] == [5, 0x5D] && w[4..7] == [0xD6, 0x0C, 0] && w[8] <= 100).map(|w| w[8])
}

/// Compx's 17-byte frame: 8, the command, …, a checksum that makes it all add up to 0x55.
fn compx_frame(cmd: u8) -> [u8; 17] {
    let mut q = [0u8; 17];
    (q[0], q[1]) = (8, cmd);
    q[16] = 0x55u8.wrapping_sub(sum(&q[..16]));
    q
}

fn compx(io: &Io, _: &Dev) -> Got {
    let q = |cmd| io.ask(&compx_frame(cmd), 500, |r| (r[..2] == [8, cmd] && sum(&r[..17]) == 0x55).then(|| [r[6], r[7]]));
    let link = q(3);
    if link.is_some_and(|l| l[0] == 0) {
        return OFF;
    }
    match q(4) {
        Some([p, c]) => pct(p, c != 0),
        None => link.map(|_| None),
    }
}

fn areson_c(c: &Coll) -> bool {
    c.is(0xFF02, 2) && c.feat_len == 17
}

/// The same frame as a feature report, its answer on the sibling collection FF01/0 (Areson's
/// receivers: Redragon M913, Fantech, Dareu, Endgame Gear XM2we).
fn areson(io: &Io, d: &Dev) -> Got {
    let ears = Io::open(d.colls.iter().find(|c| c.is(0xFF01, 0) && c.in_len >= 17)?)?;
    let tenths = d.vid == 0x25A7 && !matches!(d.pid, 0xFA7B | 0xFA7C);
    for _ in 0..2 {
        io.set(&compx_frame(4))?;
        let r = ears.hear(900, |r| (r[0] == 9 && r[1] == 4).then(|| [r[6], r[7]]));
        if let Some([p, c]) = r {
            return match tenths {
                true if p > 10 => None,
                true => pct(p * 10, c != 0),
                false => pct(p, c != 0),
            };
        }
    }
    None
}

/// "DriverCore" (Lamzu, Glorious, Hitscan, G-Wolves): the answer comes with or without the report
/// id's byte. A1 on, A4 asleep, A0 waking up.
fn core(io: &Io, _: &Dev) -> Got {
    for wait in [100, 400] {
        io.set(&[0, 0, 0, 2, 2, 0, 0x83])?;
        ms(wait);
        let r = io.get(0)?;
        let r = if r[0] & 0xF0 == 0xA0 { &r[..] } else { &r[1..] };
        if r[5] != 0x83 || r[0] & 0xF0 != 0xA0 {
            return None;
        }
        match r[0] {
            0xA0 => {}
            0xA1 if r[7] > 0 => return pct(r[7], r[6] == 1),
            _ => return OFF,
        }
    }
    OFF
}

/// Pulsar X2 V3 and the like (Sonix's 64-byte frame).
fn pulsar(io: &Io, _: &Dev) -> Got {
    let mut q = [0u8; 65];
    (q[2], q[3], q[4], q[63]) = (8, 0x81, 1, 0x8A);
    io.set(&q)?;
    let mut off = false;
    for _ in 0..8 {
        ms(50);
        let r = io.get(0)?;
        if r[2..5] != [8, 0x81, 1] {
            continue;
        }
        off = r[1] == 5;
        if r[1] == 1 {
            return if r[7] == 0 { OFF } else { pct(r[7], false) };
        }
    }
    off.then_some(None)
}

/// MCHOSE G3 V2, Ajazz AJ139 (Yongjiaxin): two forms of the same request.
fn yjx(io: &Io, _: &Dev) -> Got {
    let qs: [&[u8]; 2] = [&[0, 0x55, 0x30, 0xA5, 0x0B, 0x2E, 1, 1, 1], &[0, 0x55, 0x30, 0xA5, 0x2E, 0x2E]];
    qs.iter().find_map(|q| io.ask(q, 500, |r| (r[..2] == [0xAA, 0x30] && r[8] > 0).then(|| pct(r[8], r[9] != 0))))?
}

/// Ajazz AJ179.
fn aj179(io: &Io, d: &Dev) -> Got {
    io.ask(&[0, 0x10], 1500, |r| (r[..2] == [0x10, 0] && sum(&r[4..31]) == r[31]).then(|| if d.vid == 0x249A && r[14] == 0 { OFF } else { pct(r[13], r[12] != 0) }))?
}

fn by_c(c: &Coll) -> bool {
    matches!(c.page, 0xFF02 | 0xFF04) && c.usage == 2 && c.out_len >= 20 && c.in_len >= 20
}

/// The "BY" keyboard receivers (AULA F75, F87 Pro, F99; MCHOSE; Redragon K618): report 0x13,
/// command 0x4A. A keyboard dozing misses the first one.
fn by(io: &Io, _: &Dev) -> Got {
    for packets in [0, 1] {
        let mut q = [0u8; 20];
        (q[0], q[1], q[2]) = (0x13, 0x4A, packets);
        q[19] = sum(&q[..19]);
        // The state's high half: charging.
        let r = io.ask(&q, 1300, |r| (r[0] == 0x13 && r[1] & 0x7F == 0x4A && (r[19] == sum(&r[..19]) || r[19] == 0) && (1..=100).contains(&r[5])).then(|| pct(r[5], r[6] & 0xF0 != 0)));
        if let Some(b) = r {
            return b;
        }
    }
    None
}

fn sonix_c(c: &Coll) -> bool {
    lay(c, 0xFF60, 0x61, 33, 33)
}

/// SONiX's 2.4 GHz keyboard dongles (Ajazz AK820, AULA F108, Epomaker…).
fn sonix(io: &Io, _: &Dev) -> Got {
    let mut q = [0u8; 33];
    (q[1], q[2], q[32]) = (0x20, 1, 0x21);
    io.ask(&q, 500, |r| (r[..3] == [0x20, 1, 0]).then(|| if r[3] == 0 { OFF } else { pct(r[3], false) }))?
}

fn evision_c(c: &Coll) -> bool {
    lay(c, 0xFF1C, 0x92, 64, 64)
}

/// EVision's keyboards (VGN, Redragon, Endorfy, CHERRY): type 0x1A, with `tail` CHERRY's; bytes 1
/// and 2 are its checksum, which the others echo as an id.
fn evision(io: &Io, tail: &[u8]) -> Got {
    let mut q = [0u8; 64];
    (q[0], q[3]) = (4, 0x1A);
    q[4..4 + tail.len()].copy_from_slice(tail);
    let ck = q[3..].iter().map(|&b| u16::from(b)).sum::<u16>().to_le_bytes();
    q[1..3].copy_from_slice(&ck);
    io.ask(&q, 600, |r| (r[0] == 4 && r[3] == 0x1A && r[9] <= 2 && r[8] > 0).then(|| pct(r[8], r[9] != 0)))?
}

// ------------------------------------------------------- Receivers with several devices on them

/// ASUS ROG's: product id, name, keyboard, its level's byte and what it's multiplied by (an older
/// gauge of 4 steps).
const ROG: &[(u16, &str, bool, u8, u8)] = &[
    (0x1A85, "ROG Azoth", true, 6, 1),
    (0x1A83, "ROG Azoth", true, 6, 1),
    (0x1C10, "ROG Azoth 96 HE", true, 6, 1),
    (0x1B42, "ROG Azoth Extreme", true, 6, 1),
    (0x1B3F, "ROG Azoth Extreme", true, 6, 1),
    (0x1CF1, "ROG Azoth Extreme SE", true, 6, 1),
    (0x1CEF, "ROG Azoth Extreme SE", true, 6, 1),
    (0x1C25, "ROG Azoth X", true, 6, 1),
    (0x1C24, "ROG Azoth X", true, 6, 1),
    (0x193E, "ROG Falchion", true, 11, 1),
    (0x193C, "ROG Falchion", true, 11, 1),
    (0x1B04, "ROG Falchion RX", true, 11, 1),
    (0x1B06, "ROG Falchion RX Low Profile", true, 11, 1),
    (0x1AB0, "ROG Strix Scope II 96", true, 6, 1),
    (0x1AAE, "ROG Strix Scope II 96", true, 6, 1),
    (0x1B7A, "ROG Strix Scope II 96 RX", true, 6, 1),
    (0x1B78, "ROG Strix Scope II 96 RX", true, 6, 1),
    (0x1A07, "ROG Strix Scope RX TKL", true, 6, 1),
    (0x18E5, "ROG Chakram", false, 5, 25),
    (0x18E3, "ROG Chakram", false, 5, 25),
    (0x1A1A, "ROG Chakram X", false, 5, 1),
    (0x1A18, "ROG Chakram X", false, 5, 1),
    (0x18A0, "ROG Gladius II Wireless", false, 5, 25),
    (0x197F, "ROG Gladius III Wireless", false, 5, 1),
    (0x197D, "ROG Gladius III Wireless", false, 5, 1),
    (0x1A72, "ROG Gladius III Aimpoint", false, 5, 1),
    (0x1A70, "ROG Gladius III Aimpoint", false, 5, 1),
    (0x1B0C, "ROG Gladius III Aimpoint EVA-02", false, 5, 1),
    (0x1B0A, "ROG Gladius III Aimpoint EVA-02", false, 5, 1),
    (0x1A94, "ROG Harpe Ace", false, 5, 1),
    (0x1A92, "ROG Harpe Ace", false, 5, 1),
    (0x1B68, "ROG Harpe Ace Extreme", false, 5, 1),
    (0x1B69, "ROG Harpe Ace Extreme", false, 5, 1),
    (0x1B67, "ROG Harpe Ace Extreme", false, 5, 1),
    (0x1B65, "ROG Harpe Ace Mini", false, 5, 1),
    (0x1B63, "ROG Harpe Ace Mini", false, 5, 1),
    (0x1AD0, "ROG Harpe II Ace", false, 5, 1),
    (0x1C69, "ROG Harpe II Ace", false, 5, 1),
    (0x1960, "ROG Keris Wireless", false, 5, 25),
    (0x195E, "ROG Keris Wireless", false, 5, 25),
    (0x1A59, "ROG Keris Wireless EVA", false, 5, 25),
    (0x1A57, "ROG Keris Wireless EVA", false, 5, 25),
    (0x1A68, "ROG Keris Wireless Aimpoint", false, 5, 1),
    (0x1A6A, "ROG Keris Wireless Aimpoint", false, 5, 1),
    (0x1A66, "ROG Keris Wireless Aimpoint", false, 5, 1),
    (0x1B1A, "ROG Keris II Ace", false, 5, 1),
    (0x1B18, "ROG Keris II Ace", false, 5, 1),
    (0x1B16, "ROG Keris II Ace", false, 5, 1),
    (0x1C0E, "ROG Keris II Origin", false, 5, 1),
    (0x1C0C, "ROG Keris II Origin", false, 5, 1),
    (0x1D4E, "ROG Keris II Origin KJP", false, 5, 1),
    (0x1D4C, "ROG Keris II Origin KJP", false, 5, 1),
    (0x1908, "ROG Pugio II", false, 5, 25),
    (0x1906, "ROG Pugio II", false, 5, 25),
    (0x1979, "ROG Spatha X", false, 5, 1),
    (0x1977, "ROG Spatha X", false, 5, 1),
    (0x18B4, "ROG Strix Carry", false, 7, 25),
    (0x1949, "ROG Strix Impact II Wireless", false, 5, 25),
    (0x1947, "ROG Strix Impact II Wireless", false, 5, 25),
    (0x1AD7, "ROG Strix Impact III Wireless", false, 5, 1),
    (0x19F4, "TUF Gaming M4 Wireless", false, 5, 1),
    (0x1A8D, "TX Gaming Mouse", false, 5, 1),
    (0x1AF5, "TX Gaming Mouse Mini", false, 5, 1),
    (0x1AF3, "TX Gaming Mouse Mini", false, 5, 1),
    (0x1C57, "TUF Gaming Mini", false, 5, 1),
    (0x1C56, "TUF Gaming Mini", false, 5, 1),
];

/// Its keyboards and mice on their own receiver or cable (one unnumbered collection), those on a
/// ROG Omni receiver (0x1ACE: it lists their product ids; keyboards answer on report 2, mice on
/// 3), and the Pelta and Delta II headsets.
fn rog(d: &Dev) -> Option<Vec<Hit>> {
    // 0x12, `sub`; FF AA: it's asleep.
    let ask = |c: &Coll, id: u8, sub: u8| {
        let io = Io::open(c)?;
        io.ask(&[id, 0x12, sub], 600, |r| {
            let r = if id == 0 { [&[0][..], r].concat() } else { r.to_vec() };
            let asleep = r[1..3] == [0xFF, 0xAA] || r[5..7] == [0xFF, 0xAA];
            (r[0] == id && (asleep || r[1..3] == [0x12, sub])).then(|| (!asleep).then_some(r))
        })
    };
    let read = |&(_, name, kb, at, times): &(u16, &str, bool, u8, u8), c: &Coll, id: u8, slot: u8| {
        let bat = ask(c, id, if kb { 1 } else { 7 })?.and_then(|r| rog_bat(&r, kb, at, times));
        Some(Hit { slot, name: Some(name.into()), kind: Some(if kb { Keyboard } else { Mouse }), bat })
    };
    match d.pid {
        0x1ACE => {
            let col = |n: &str| d.colls.iter().find(|c| c.iface() == 2 && c.out_len >= 12 && c.inst.to_ascii_uppercase().contains(n));
            let list = Io::open(col("&COL01")?)?.ask(&[1, 0xA0, 0], 600, |r| (r[..3] == [1, 0xA0, 0]).then(|| r.to_vec()))?;
            let pids = list[5..].chunks_exact(4).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&p| p != 0);
            Some(
                pids.zip(1..)
                    .filter_map(|(p, slot)| {
                        let m = ROG.iter().find(|m| m.0 == p)?;
                        let (c, id) = if m.2 { (col("&COL02")?, 2) } else { (col("&COL03")?, 3) };
                        read(m, c, id, slot)
                    })
                    .collect(),
            )
        }
        0x1B82 | 0x1B84 | 0x1AFA | 0x1E6B => {
            let c = d.colls.iter().find(|c| c.iface() == 3 && c.is(0xFF00, 1) && c.out_len >= 8)?;
            // 7: the level (0xFE: not known yet); 8: charging.
            let bat = match ask(c, 0xCC, 7)? {
                Some(r) => pct(r[6], matches!(ask(c, 0xCC, 8), Some(Some(r)) if r[5] == 1)).flatten(),
                None => None,
            };
            Some(bat.map(|b| Hit { slot: 0, name: None, kind: Some(Audio), bat: Some(b) }).into_iter().collect())
        }
        p => {
            let m = ROG.iter().find(|m| m.0 == p)?;
            d.colls.iter().filter(|c| vendor(c, 12)).find_map(|c| read(m, c, 0, 0)).map(|h| vec![h])
        }
    }
}

/// `r`, its report id included: a keyboard's charging is byte 9, a mouse's 10.
fn rog_bat(r: &[u8], kb: bool, at: u8, times: u8) -> Option<Bat> {
    let p = r[usize::from(at)].saturating_mul(times);
    (1..=100).contains(&p).then(|| (p, if kb { r[9] == 1 } else { r[10] != 0 }, false))
}

fn bragi_c(c: &Coll) -> bool {
    c.page == 0xFF42 && matches!(c.in_len, 64 | 65) && matches!(c.out_len, 64 | 65)
}

/// Corsair's current devices ("Bragi", as ckb-next has it): GET of a property (0x0F battery in
/// tenths, 0x10 charging, 0x12 product id, 0x36 which children are on) of the device itself (8) or
/// of one on its receiver (9 to 15).
fn bragi(d: &Dev) -> Option<Vec<Hit>> {
    d.colls.iter().filter(|c| bragi_c(c)).find_map(|c| {
        let io = Io::open(c)?;
        let numbered = c.out_len == 64;
        let get = |plain: bool, to: u8, prop: u8| {
            let q: &[u8] = match (plain, numbered) {
                (true, _) => &[0, to, 2, prop],
                (false, true) => &[2, to, 2, prop],
                (false, false) => &[0, 2, to, 2, prop],
            };
            let o = usize::from(!plain);
            // It answers as `to`'s number on its receiver; status 0: it has it.
            io.ask(q, 300, |r| (r[o] == to & 7 && r[o + 1] == 2).then(|| (r[o + 2] == 0).then(|| u32::from_le_bytes([r[o + 3], r[o + 4], r[o + 5], r[o + 6]]))))
        };
        // Whichever framing it answers in.
        let plain = [false, true].into_iter().find(|&p| get(p, 8, 0x36).is_some() || get(p, 8, 0x12).is_some())?;
        let val = |to, prop| get(plain, to, prop).flatten();
        let kids = val(8, 0x36).unwrap_or(0) as u8 & 0xFE;
        let mut hits: Vec<Hit> = Vec::new();
        for slot in (1..8u8).filter(|s| kids >> s & 1 != 0).chain([0]) {
            if slot == 0 && kids != 0 {
                break;
            }
            let Some(level @ 1..=1000) = val(8 | slot, 0x0F) else { continue };
            let headset = |p: u32| matches!(p >> 8, 0x0A | 0x2A);
            // Its own product id; the USB device's where it has none.
            let kind = headset(val(8 | slot, 0x12).filter(|&p| p != 0).unwrap_or(d.pid.into())).then_some(Audio);
            let charging = matches!(val(8 | slot, 0x10), Some(1 | 3));
            hits.push(Hit { slot, name: None, kind, bat: Some((((level + 5) / 10) as u8, charging, false)) });
        }
        Some(hits)
    })
}

/// Rongyuan's receivers (Attack Shark R3, Ajazz AJ159, Akko, MonsGeek, Havit…), vendor and product.
const RONGYUAN: &[u32] = &[
    0x046A012F, 0x0DB0197E, 0x0DB08E9A, 0x145F0376, 0x145F038D, 0x14A5C045, 0x25AA2008, 0x25AA4008, 0x25AA4018, 0x31514011, 0x31514014, 0x31514017, 0x31514021, 0x31514027, 0x3151402D, 0x31514038, 0x31515006,
    0x31515007, 0x31515008, 0x31515020, 0x31515026, 0x3151502B, 0x31515031, 0x31515037, 0x31515038, 0x3151503D, 0x3151503F, 0x31515040, 0x31515042, 0x31515045, 0x3151504B, 0x3151504E, 0x31515050, 0x31515052,
    0x31515055, 0x3151505A, 0x342DE3E0, 0x342DE3E1, 0x342DE3E2, 0x342DE3E6, 0x342DE3E7, 0x342DE3E8, 0x342DE3F5, 0x342DE3F6, 0x342DE3F7, 0x342DE3FB, 0x342DE3FC, 0x342DE3FD, 0x347AA302, 0x347AA305, 0x374AA205,
    0x374AA217, 0x374AA220, 0x374AA223, 0x374AA226, 0x374AA229, 0x374AA234, 0x374AA237, 0x374AA251, 0x374AA263, 0x374AA268, 0x374AA272, 0x374AA311, 0x374AA314, 0x374AA319, 0x374AA322, 0x374AA329, 0x374AA340,
    0x374AA355, 0x379A1804, 0x379A1806, 0x379A1807, 0x38A90002, 0x38EE0000, 0x38EE0002, 0x38EE0004, 0x38EE0039, 0x391D1A04, 0x391D1A08, 0x391D1A0E, 0x391D1A13, 0x391D1A25, 0x391D1A2B, 0x391D1A34, 0x391D2017,
    0x391D2A05,
];

/// One status (0xF7) for its keyboard and its mouse: their levels, then whether each is off.
fn rongyuan(d: &Dev) -> Option<Vec<Hit>> {
    d.colls.iter().filter(|c| c.is(0xFFFF, 2) && c.feat_len >= 7).find_map(|c| {
        let io = Io::open(c)?;
        for i in 0..3 {
            ms(if i == 0 { 0 } else { 100 });
            io.set(&[0, 0xF7])?;
            ms(20);
            let r = io.get(0)?;
            if r[2..7].iter().any(|&b| b != 0) {
                return Some(rongyuan_hits(&r));
            }
        }
        None
    })
}

fn rongyuan_hits(r: &[u8]) -> Vec<Hit> {
    [(0, Keyboard, r[2], r[4]), (1, Mouse, r[3], r[5])]
        .into_iter()
        .filter(|s| s.3 == 0 && (1..=100).contains(&s.2))
        .map(|(slot, kind, p, _)| Hit { slot, name: None, kind: Some(kind), bat: Some((p, false, false)) })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(vid: u16, pid: u16, name: &str, colls: &[(u16, u16, u16, u16, u16)]) -> Dev {
        let colls = colls.iter().map(|&(page, usage, in_len, out_len, feat_len)| Coll { page, usage, in_len, out_len, feat_len, ..Default::default() }).collect();
        Dev { usb: String::new(), vid, pid, name: name.into(), colls }
    }

    /// Who is asked what: a maker's own protocol before a shared chip's, and nothing foreign.
    #[test]
    fn who_is_asked() {
        let kind_of = |vid, pid, name: &str, c: &[_]| kind(&dev(vid, pid, name, c));
        let (compx, airoha) = ((0xFF02, 2, 17, 17, 0), (0xFF13, 1, 62, 62, 0));
        // A mouse receiver that starts with a keyboard, of a brand lumbak doesn't know.
        assert_eq!(kind_of(0x1234, 1, "2.4G Receiver", &[(1, 6, 9, 0, 0), compx]), Some(Mouse));
        assert_eq!(kind_of(0x1234, 1, "Headset", &[airoha]), Some(Audio));
        // The same collections on makers with their own protocol, on a bootloader, on a near miss.
        assert_eq!(kind_of(0x03F0, 1, "Headset", &[airoha]), None);
        assert_eq!(kind_of(0x1234, 1, "Compx DFU", &[compx]), None);
        assert_eq!(kind_of(0x1234, 1, "Mouse", &[(0xFF02, 2, 18, 17, 0)]), None);
        // Royal Kludge's keyboards share Glorious's vendor id and feature length: never asked.
        assert_eq!(fams(&dev(0x258A, 0x0150, "Gaming KB", &[(0xFF00, 1, 0, 0, 65), (0xFFFF, 0, 0, 0, 65), compx])).count(), 0);
        assert_eq!(kind_of(0x258A, 0x2022, "Model O Wireless", &[(0xFF00, 1, 0, 0, 65)]), Some(Mouse));
        // A BY keyboard's receiver isn't a Compx mouse's.
        assert_eq!(kind_of(0x3554, 0xFA09, "2.4G Wireless Receiver", &[(0xFF02, 2, 20, 20, 0)]), Some(Keyboard));
        // XIBERIA's chip answers the same request as others with the level elsewhere: only its own.
        assert_eq!(fams(&dev(0x36F9, 1, "Headset", &[(0xFF90, 1, 64, 64, 0)])).count(), 1);
    }

    #[test]
    fn names() {
        assert_eq!(nice("DeathAdder V2 Pro Dongle", 0x1532), "DeathAdder V2 Pro");
        assert_eq!(nice("2.4G Wireless Receiver", 0x1D57), "Attack Shark");
        assert_eq!(nice("2.4G Wireless Receiver", 0x1234), "2.4G Wireless Receiver");
        assert_eq!(nice("USB 3710:5406", 0x3710), "Pulsar");
        assert_eq!(nice("G733 Gaming Headset", 0x046D), "G733 Gaming Headset");
        assert_eq!(nice("Gaming KB", 0x258A), "Gaming KB");
        assert_eq!(nice("", 0x1532), "Razer");
    }

    #[test]
    fn frames() {
        // Compx's battery request and its checksum.
        assert_eq!((compx_frame(4)[..2].to_vec(), compx_frame(4)[16]), (vec![8, 4], 0x49));
        // OpenRazer's battery request: its checksum is the xor of size, class and command.
        let q = razer_query(0x1F, 0x80);
        assert_eq!((q[2], q[6], q[7], q[8], q[89]), (0x1F, 2, 7, 0x80, 2 ^ 7 ^ 0x80));
        // An Airoha dongle's acknowledgement, then the level (77 %).
        let mut r = vec![7, 20, 0x80, 5, 0x5B, 3, 0, 0xD6, 0x0C, 0, 5, 0x5D, 5, 0, 0xD6, 0x0C, 0, 0, 77];
        assert_eq!(race(&r), Some(77));
        r.truncate(10);
        assert_eq!(race(&r), None);
    }

    #[test]
    fn levels() {
        let b = |p, c| Some(Some((p, c, false)));
        // A DualShock 4 on its cable at 8 and full, one only imitated, a DualSense at 5 and full.
        assert_eq!([0x18, 0x1B, 0x00].map(|x| sony_bat(true, false, x)), [b(80, true), b(100, false), OFF]);
        assert_eq!([0x05, 0x15, 0x2A].map(|x| sony_bat(false, false, x)), [b(55, false), b(55, true), b(100, true)]);
        // SteelSeries: Nova 7 (4 steps), its later firmware (%), off, and one lumbak doesn't know.
        let nova = |pid, r: [u8; 8]| nova_bat(pid, &r);
        assert_eq!(nova(0x2202, [0xB0, 0, 3, 3, 0, 0, 0, 0]), b(75, false));
        assert_eq!(nova(0x22A1, [0xB0, 0, 64, 1, 0, 0, 0, 0]), b(64, true));
        assert_eq!((nova(0x22A1, [0xB0, 0, 64, 0, 0, 0, 0, 0]), nova(0x2999, [0xB0, 0, 64, 1, 0, 0, 0, 0])), (OFF, None));
        assert_eq!(steps(0x64, false, 0x64, 0x9A), b(0, false));
        // ROG: a mouse with 4 steps, a keyboard charging, one that says 0 (asleep).
        let mut r = [0u8; 12];
        (r[5], r[6], r[9]) = (3, 88, 1);
        assert_eq!((rog_bat(&r, false, 5, 25), rog_bat(&r, true, 6, 1), rog_bat(&[0; 12], false, 5, 1)), (Some((75, false, false)), Some((88, true, false)), None));
        // Rongyuan: the keyboard is off, the mouse at 42 %.
        let h = rongyuan_hits(&[0, 0, 90, 42, 1, 0, 0]);
        assert_eq!((h.len(), h[0].slot, h[0].bat), (1, 1, Some((42, false, false))));
        assert_eq!(pct(101, false), None);
    }

    /// One that never answered is asked less and less often; one that has, always.
    #[test]
    fn backs_off() {
        let now = Instant::now() + Duration::from_secs(10_000);
        let a = |mins: u64, silent, ever| Asked { at: now - Duration::from_secs(mins * 60), silent, ever };
        assert!(!wait(&a(2, 1, false), 0, now) && wait(&a(2, 5, false), 0, now) && !wait(&a(15, 99, false), 0, now));
        assert!(!wait(&a(2, 99, true), 0, now) && wait(&a(2, 0, true), 600, now));
    }
}
