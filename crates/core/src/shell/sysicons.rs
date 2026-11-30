//! Network and battery tray icons. Windows 11 draws those two itself (inside its own taskbar), so
//! with lumbak as the shell nothing registers them with `Shell_TrayWnd`: the dock makes them from
//! here, state + a small white glyph, like the volume icon Explorer does register.
use crate::shell::tray::Rgba;
use std::sync::Arc;
use windows::Win32::NetworkManagement::IpHelper::{GAA_FLAG_INCLUDE_GATEWAYS, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST, GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Net {
    Off,
    Wifi,
    Wired,
}

/// The connection the PC has: an adapter that is up and has a gateway (virtual switches and VPN
/// stubs have none). ponytail: no Wi-Fi signal strength (needs wlanapi); always the full glyph.
pub fn net() -> Net {
    let mut size = 16 * 1024u32;
    let mut buf = vec![0u8; size as usize];
    let flags = GAA_FLAG_INCLUDE_GATEWAYS | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
    let mut r = unsafe { GetAdaptersAddresses(0, flags, None, Some(buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH), &mut size) };
    if r == 111 {
        // ERROR_BUFFER_OVERFLOW: `size` is what it needs.
        buf = vec![0u8; size as usize];
        r = unsafe { GetAdaptersAddresses(0, flags, None, Some(buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH), &mut size) };
    }
    if r != 0 {
        return Net::Off;
    }
    let (mut wifi, mut wired) = (false, false);
    let mut p = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
    while !p.is_null() {
        let a = unsafe { &*p };
        if a.OperStatus.0 == 1 && !a.FirstGatewayAddress.is_null() {
            match a.IfType {
                71 => wifi = true,
                6 => wired = true,
                _ => {}
            }
        }
        p = a.Next;
    }
    if wifi {
        Net::Wifi
    } else if wired {
        Net::Wired
    } else {
        Net::Off
    }
}

/// (percent, plugged in), None on a PC without a battery.
pub fn battery() -> Option<(u8, bool)> {
    let mut b = SYSTEM_POWER_STATUS::default();
    let ok = unsafe { GetSystemPowerStatus(&mut b) }.is_ok() && b.BatteryFlag != 128 && b.BatteryFlag != 255 && b.BatteryLifePercent <= 100;
    ok.then_some((b.BatteryLifePercent, b.ACLineStatus == 1))
}

const N: usize = 32;
const SS: usize = 4;

/// A `w` x 32 glyph: `shape(x, y)` gives the colour (r, g, b, alpha 0..1) of that point.
fn paint(w: usize, shape: impl Fn(f32, f32) -> Option<([u8; 3], f32)>) -> Rgba {
    let mut px = vec![0u8; w * N * 4];
    for y in 0..N {
        for x in 0..w {
            let (mut a, mut c) = (0.0f32, [0.0f32; 3]);
            for sy in 0..SS {
                for sx in 0..SS {
                    let (fx, fy) = (x as f32 + (sx as f32 + 0.5) / SS as f32, y as f32 + (sy as f32 + 0.5) / SS as f32);
                    if let Some((col, al)) = shape(fx, fy) {
                        a += al;
                        for k in 0..3 {
                            c[k] += col[k] as f32 * al;
                        }
                    }
                }
            }
            let i = (y * w + x) * 4;
            if a > 0.0 {
                for k in 0..3 {
                    px[i + k] = (c[k] / a).round() as u8;
                }
                px[i + 3] = (a / (SS * SS) as f32 * 255.0).round() as u8;
            }
        }
    }
    Rgba { w: w as u32, h: N as u32, px: Arc::new(px) }
}

const WHITE: [u8; 3] = [255, 255, 255];

/// Inside a rounded rectangle.
fn rrect(x: f32, y: f32, (l, t, r, b): (f32, f32, f32, f32), rad: f32) -> bool {
    let (cx, cy) = (x.clamp(l + rad, r - rad), y.clamp(t + rad, b - rad));
    x >= l && x <= r && y >= t && y <= b && (x - cx).hypot(y - cy) <= rad
}

/// The level's colour. `color`: 0 status (green charging, red at 20 % or less, else white),
/// 1 by level (green, amber under 50 %, red at 20 % or less), 2 always white.
fn level_color(pct: u8, plugged: bool, color: u8) -> [u8; 3] {
    const GREEN: [u8; 3] = [111, 224, 127];
    const AMBER: [u8; 3] = [255, 196, 64];
    const RED: [u8; 3] = [255, 90, 90];
    match color {
        2 => WHITE,
        1 if plugged || pct >= 50 => GREEN,
        1 if pct > 20 => AMBER,
        _ if plugged => GREEN,
        _ if pct <= 20 => RED,
        _ => WHITE,
    }
}

/// The battery. `inside`: a solid body (the level bright, the rest dim) for the dock to write the
/// percentage on in dark text (tray.slint), [`INSIDE_TEXT`] gives where; else an outline with the
/// level in it. The percentage itself is text the dock draws, not pixels: legible at any size.
/// `color` as [`level_color`].
pub fn battery_icon(pct: u8, plugged: bool, inside: bool, color: u8) -> Rgba {
    let fill = level_color(pct, plugged, color);
    if inside {
        // 30 wide: no transparent column for the dock to trim, so INSIDE_TEXT stays true.
        let lvl = 0.5 + 26.0 * pct.max(6) as f32 / 100.0;
        return crop(
            paint(30, move |x, y| {
                if rrect(x, y, (0.5, 7.0, 26.5, 25.0), 4.0) {
                    return Some(if x <= lvl { (fill, 1.0) } else { (WHITE, 0.4) });
                }
                (x >= 27.5 && x <= 29.5 && y >= 12.5 && y <= 19.5).then_some((WHITE, if pct >= 99 { 0.95 } else { 0.4 }))
            }),
            5,
            27,
        );
    }
    let bw = 18.0 * pct.max(4) as f32 / 100.0;
    crop(paint(N, move |x, y| battery_shape(x, y, bw, fill)), 5, 27)
}

/// Where the inside battery's body is, as fractions of its icon (left, top, width, height): the
/// box the dock centres the percentage in.
pub const INSIDE_TEXT: (f32, f32, f32, f32) = (0.5 / 30.0, 2.0 / 22.0, 26.0 / 30.0, 18.0 / 22.0);

/// Rows `t..b` of `i`: the battery is 14 rows in a 32 tall canvas, so it shows tiny at the tray's icon height.
fn crop(i: Rgba, t: usize, b: usize) -> Rgba {
    let w = i.w as usize;
    Rgba { w: i.w, h: (b - t) as u32, px: Arc::new(i.px[t * w * 4..b * w * 4].to_vec()) }
}

fn battery_shape(x: f32, y: f32, bw: f32, fill: [u8; 3]) -> Option<([u8; 3], f32)> {
    let body = rrect(x, y, (2.5, 9.0, 27.0, 23.0), 3.0);
    let hole = rrect(x, y, (4.5, 11.0, 25.0, 21.0), 1.5);
    if (body && !hole) || (x >= 27.5 && x <= 29.5 && y >= 13.5 && y <= 18.5) {
        return Some((WHITE, 0.95));
    }
    (x >= 5.0 && x <= 5.0 + bw && y >= 12.0 && y <= 20.0).then_some((fill, 1.0))
}

pub fn net_icon(n: Net) -> Rgba {
    match n {
        Net::Wired => paint(N, |x, y| {
            let screen = rrect(x, y, (4.5, 6.5, 27.5, 21.5), 2.0) && !rrect(x, y, (6.5, 8.5, 25.5, 19.5), 0.5);
            let foot = (x >= 11.0 && x <= 21.0 && y >= 24.0 && y <= 26.0) || (x >= 14.5 && x <= 17.5 && y >= 21.0 && y <= 24.0);
            (screen || foot).then_some((WHITE, 0.95))
        }),
        _ => {
            let off = n == Net::Off;
            paint(N, move |x, y| {
                // Arcs round (16, 26): three bands 6 apart, a quarter turn up; the dot at the centre.
                let (dx, dy) = (x - 16.0, 26.0 - y);
                let r = dx.hypot(dy);
                let up = dy > 0.0 && dx.abs() <= dy * 1.05;
                let band = [8.0, 14.0, 20.0].iter().any(|c| (r - c).abs() <= 1.5);
                let dot = r <= 2.4;
                if off && (x - y - 3.0).abs() < 1.3 && x > 5.0 && x < 27.0 {
                    return Some((WHITE, 0.95)); // the slash
                }
                ((up && band) || dot).then_some((WHITE, if off { 0.4 } else { 0.95 }))
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_sizes() {
        let (o, i) = (battery_icon(80, false, false, 0), battery_icon(80, false, true, 0));
        assert_eq!((o.w, o.h), (32, 22));
        assert_eq!((i.w, i.h), (30, 22));
        // The inside body has no transparent column at either side (the dock trims those).
        let lit = |x: usize| (0..22).any(|y| i.px[(y * 30 + x) * 4 + 3] > 12);
        assert!(lit(0) && lit(29));
    }

    #[test]
    fn colors() {
        assert_eq!(level_color(80, false, 0), WHITE);
        assert_eq!(level_color(15, false, 0), [255, 90, 90]);
        assert_eq!(level_color(15, true, 0), [111, 224, 127]);
        assert_eq!(level_color(35, false, 1), [255, 196, 64]);
        assert_eq!(level_color(60, false, 1), [111, 224, 127]);
        assert_eq!(level_color(10, true, 2), WHITE);
    }

    #[test]
    #[ignore]
    fn ascii() {
        for inside in [false, true] {
            let i = battery_icon(87, false, inside, 0);
            for y in 0..i.h as usize {
                println!("{}", (0..i.w as usize).map(|x| if i.px[(y * i.w as usize + x) * 4 + 3] > 100 { '#' } else { '.' }).collect::<String>());
            }
        }
    }
}
