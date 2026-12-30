//! The icons on disk (`tray.bin`), between a lumbak that closes or falls and the next (an update, a restart): some programs
//! (NVIDIA's) add theirs once and never again, whatever `TaskbarCreated` says.

use super::picture::MAX_SIDE;
use super::{Entry, app_of, pid_of};
use crate::icons::Icon;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use windows::core::GUID;

/// Longer than this without lumbak, a program may well have taken its icon out meanwhile.
const KEPT_FOR: Duration = Duration::from_secs(120);
const MAGIC: &[u8] = b"lumbak tray 1\n";

fn file(dir: &Path) -> PathBuf {
    dir.join("tray.bin")
}

pub fn write(dir: &Path, icons: &[Entry]) {
    let mut out = MAGIC.to_vec();
    icons.iter().filter(|i| i.gone.is_none()).for_each(|i| format(&mut out, pid_of(i.hwnd), i));
    _ = std::fs::create_dir_all(dir);
    _ = std::fs::write(file(dir), out);
}

/// The icons the last lumbak had, of the programs still there. The file goes: they are only good once. `fell`: it ended just now,
/// and the file is from when an icon last came or went.
pub fn read(dir: &Path, fell: bool) -> Vec<Entry> {
    let f = file(dir);
    let fresh = fell || std::fs::metadata(&f).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e < KEPT_FOR));
    let bytes = if fresh { std::fs::read(&f).unwrap_or_default() } else { Vec::new() };
    _ = std::fs::remove_file(&f);
    // The number of a window can be another's by now.
    parse(&bytes).into_iter().filter(|(pid, i)| *pid != 0 && pid_of(i.hwnd) == *pid && app_of(i.hwnd) == i.app).map(|(_, i)| i).collect()
}

fn format(out: &mut Vec<u8>, pid: u32, i: &Entry) {
    let Some(icon) = &i.icon else { return };
    out.extend((i.hwnd as i64).to_le_bytes());
    for v in [pid, i.uid, i.callback, i.version, i.showtip as u32, i.hidden as u32] {
        out.extend(v.to_le_bytes());
    }
    out.extend(i.guid.map_or(0, |g| g.to_u128()).to_le_bytes());
    for s in [&i.app, &i.tip] {
        out.extend((s.len() as u32).to_le_bytes());
        out.extend(s.as_bytes());
    }
    out.extend(icon.w.to_le_bytes());
    out.extend(icon.h.to_le_bytes());
    out.extend(&icon.bgra);
}

/// Each icon with its process then. Stops at the first that isn't right.
fn parse(bytes: &[u8]) -> Vec<(u32, Entry)> {
    let mut rest = bytes.strip_prefix(MAGIC).unwrap_or_default();
    std::iter::from_fn(|| one(&mut rest)).collect()
}

fn one(b: &mut &[u8]) -> Option<(u32, Entry)> {
    fn long(b: &mut &[u8]) -> Option<u32> {
        b.split_off(..4).map(|v| u32::from_le_bytes(v.try_into().unwrap()))
    }
    fn text(b: &mut &[u8]) -> Option<String> {
        let n = long(b)? as usize;
        String::from_utf8(b.split_off(..n)?.to_vec()).ok()
    }
    let hwnd = i64::from_le_bytes(b.split_off(..8)?.try_into().unwrap()) as isize;
    let pid = long(b)?;
    let (uid, callback, version, showtip, hidden) = (long(b)?, long(b)?, long(b)?, long(b)? != 0, long(b)? != 0);
    let guid = Some(u128::from_le_bytes(b.split_off(..16)?.try_into().unwrap())).filter(|g| *g != 0).map(GUID::from_u128);
    let (app, tip) = (text(b)?, text(b)?);
    let (w, h) = (long(b)?, long(b)?);
    if !(1..=MAX_SIDE).contains(&w) || !(1..=MAX_SIDE).contains(&h) {
        return None;
    }
    let bgra = b.split_off(..(w * h * 4) as usize)?.to_vec();
    let icon = Some(Arc::new(Icon { w, h, bgra }));
    Some((pid, Entry { hwnd, uid, guid, app, callback, version, tip, showtip, hidden, restored: true, icon, ..Default::default() }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::GetDesktopWindow;

    fn entry(uid: u32) -> Entry {
        let hwnd = unsafe { GetDesktopWindow() }.0 as isize;
        let icon = Some(Arc::new(Icon { w: 1, h: 2, bgra: vec![1, 2, 3, 4, 5, 6, 7, 8] }));
        Entry { hwnd, uid, app: app_of(hwnd), tip: "Música".into(), callback: 0x401, version: 4, hidden: true, icon, ..Default::default() }
    }

    #[test]
    fn icons_outlive_a_restart() {
        let dir = std::env::temp_dir().join(format!("lumbak2-test-tray-{}", std::process::id()));
        let mut other = entry(3);
        other.hwnd = 1; // no such window
        let mut gone = entry(4);
        gone.gone = Some(std::time::Instant::now());
        write(&dir, &[entry(1), Entry { guid: Some(GUID::from_u128(9)), ..entry(2) }, other, gone]);
        let back = read(&dir, false);
        assert_eq!(back.iter().map(|i| i.uid).collect::<Vec<_>>(), [1, 2]);
        let i = &back[1];
        assert_eq!((i.tip.as_str(), i.callback, i.version, i.hidden, i.showtip, i.restored), ("Música", 0x401, 4, true, false, true));
        assert_eq!((i.guid, &i.icon.as_ref().unwrap().bgra), (Some(GUID::from_u128(9)), &vec![1, 2, 3, 4, 5, 6, 7, 8]));
        assert!(read(&dir, true).is_empty()); // only once
        // An old one is good only after a fall.
        for fell in [false, true] {
            write(&dir, &[entry(1)]);
            let old = std::time::SystemTime::now() - 2 * KEPT_FOR;
            std::fs::File::options().write(true).open(file(&dir)).unwrap().set_modified(old).unwrap();
            assert_eq!(read(&dir, fell).len(), fell as usize);
        }
        _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn a_broken_file() {
        let mut b = MAGIC.to_vec();
        format(&mut b, 1, &entry(1));
        let one = b.len();
        format(&mut b, 1, &entry(2));
        for n in 0..b.len() {
            assert_eq!(parse(&b[..n]).len(), (n >= one) as usize);
        }
        assert_eq!(parse(&b).len(), 2);
        b[MAGIC.len()..].fill(0xFF);
        assert!(parse(&b).is_empty());
    }
}
