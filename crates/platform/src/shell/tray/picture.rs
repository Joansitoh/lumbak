//! A program's HICON as pixels. (`icons.rs` reads files; here there is only the handle.)

use crate::icons::Icon;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDIBits, GetObjectW, HBITMAP,
    HGDIOBJ,
};
use windows::Win32::UI::WindowsAndMessaging::{GetIconInfo, HICON, ICONINFO};

/// Icons go up to 256. The handle is another program's: one far bigger is not worth its memory.
pub const MAX_SIDE: u32 = 1024;

/// At the size it has. None: the handle is gone, or it has no colour bitmap (the two-colour icons of Windows 3).
pub fn read(icon: isize) -> Option<Icon> {
    unsafe {
        let mut info = ICONINFO::default();
        GetIconInfo(HICON(icon as _), &mut info).ok()?;
        let color = bits(info.hbmColor);
        let mask = bits(info.hbmMask);
        _ = DeleteObject(HGDIOBJ(info.hbmColor.0));
        _ = DeleteObject(HGDIOBJ(info.hbmMask.0));
        let mut i = color?;
        premultiply(&mut i.bgra, mask.map(|m| m.bgra).as_deref());
        Some(i)
    }
}

fn bits(bmp: HBITMAP) -> Option<Icon> {
    unsafe {
        let mut b = BITMAP::default();
        GetObjectW(HGDIOBJ(bmp.0), size_of::<BITMAP>() as i32, Some(&raw mut b as _));
        let (w, h) = (b.bmWidth, b.bmHeight.checked_abs()?);
        if !(1..=MAX_SIDE as i32).contains(&w) || !(1..=MAX_SIDE as i32).contains(&h) {
            return None;
        }
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // top-down rows
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bgra = vec![0u8; w as usize * h as usize * 4];
        let dc = CreateCompatibleDC(None);
        let rows = GetDIBits(dc, bmp, 0, h as u32, Some(bgra.as_mut_ptr() as _), &mut info, DIB_RGB_COLORS);
        _ = DeleteDC(dc);
        (rows != 0).then_some(Icon { w: w as u32, h: h as u32, bgra })
    }
}

/// Old-style icons have no alpha: take transparency from the AND mask (white = see-through).
fn premultiply(bgra: &mut [u8], mask: Option<&[u8]>) {
    let has_alpha = bgra.chunks_exact(4).any(|p| p[3] != 0);
    for (i, p) in bgra.chunks_exact_mut(4).enumerate() {
        if !has_alpha {
            let clear = mask.and_then(|m| m.get(i * 4)).is_some_and(|v| *v != 0);
            p[3] = if clear { 0 } else { 255 };
        }
        let a = p[3] as u32;
        for c in &mut p[..3] {
            *c = ((*c as u32 * a + 127) / 255) as u8;
        }
    }
}

/// `px` on its longer side: each new pixel is the average of what it covers. Here and not by WIC because it is
/// called from any thread, with COM or without.
pub fn shrink(i: &Icon, px: u32) -> Icon {
    let side = i.w.max(i.h);
    let (from_w, from_h) = (i.w as u64, i.h as u64);
    let fit = |v: u32| (v as u64 * px as u64 / side as u64).max(1);
    let (w, h) = (fit(i.w), fit(i.h));
    // How much of old pixel `s` new pixel `d` covers, along one side: in 1/`to` of an old pixel.
    let overlap = |s: u64, d: u64, from: u64, to: u64| ((s + 1) * to).min((d + 1) * from) - (s * to).max(d * from);
    let covered = |d: u64, from: u64, to: u64| d * from / to..((d + 1) * from).div_ceil(to);
    let mut bgra = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0u64; 4];
            for sy in covered(y, from_h, h) {
                for sx in covered(x, from_w, w) {
                    let weight = overlap(sy, y, from_h, h) * overlap(sx, x, from_w, w);
                    let at = ((sy * from_w + sx) * 4) as usize;
                    for (s, c) in sum.iter_mut().zip(&i.bgra[at..at + 4]) {
                        *s += *c as u64 * weight;
                    }
                }
            }
            let all = from_w * from_h;
            bgra.extend(sum.map(|s| ((s + all / 2) / all) as u8));
        }
    }
    Icon { w: w as u32, h: h as u32, bgra }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{IDI_APPLICATION, LoadIconW};

    #[test]
    fn alpha_or_mask() {
        let mut p = [0, 0, 255, 128, 9, 9, 9, 0];
        premultiply(&mut p, None);
        assert_eq!(p, [0, 0, 128, 128, 0, 0, 0, 0]);
        let mut p = [0, 0, 255, 0, 9, 9, 9, 0];
        premultiply(&mut p, Some(&[0, 0, 0, 0, 255, 255, 255, 0]));
        assert_eq!(p, [0, 0, 255, 255, 0, 0, 0, 0]);
    }

    #[test]
    fn shrinking_averages() {
        let i = |w, h, v: &[u8]| Icon { w, h, bgra: v.iter().flat_map(|v| [*v; 4]).collect() };
        assert_eq!(shrink(&i(2, 2, &[0, 100, 100, 200]), 1).bgra, [100; 4]);
        // 3 to 2: the middle one is shared.
        let s = shrink(&i(3, 1, &[0, 90, 240]), 2);
        assert_eq!((s.w, s.h, s.bgra), (2, 1, vec![30, 30, 30, 30, 190, 190, 190, 190]));
        let flat = shrink(&i(32, 20, &[255; 640]), 21);
        assert_eq!((flat.w, flat.h), (21, 13));
        assert!(flat.bgra.iter().all(|v| *v == 255));
    }

    #[test]
    fn an_icon_of_windows() {
        let i = read(unsafe { LoadIconW(None, IDI_APPLICATION) }.unwrap().0 as isize).unwrap();
        assert_eq!(i.bgra.len(), (i.w * i.h * 4) as usize);
        assert!(i.bgra.chunks_exact(4).any(|p| p[3] != 0) && i.bgra.chunks_exact(4).all(|p| p[..3].iter().all(|c| *c <= p[3])));
        assert!(read(0).is_none() && read(-1).is_none());
    }
}
