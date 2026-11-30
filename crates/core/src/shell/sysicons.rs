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

/// 3x5 digits, a row per 3 bits.
const DIGITS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 1, 1, 1],
    [7, 5, 7, 1, 7],
    [7, 5, 7, 1, 7],
];

/// Whether (x, y) is on one of `text`'s digits, drawn with its top left at (ox, oy), `k` px a dot.
fn digits(text: &str, x: f32, y: f32, ox: f32, oy: f32, k: f32) -> bool {
    let (dx, dy) = ((x - ox) / k, (y - oy) / k);
    if dy < 0.0 || dy >= 5.0 || dx < 0.0 {
        return false;
    }
    let (i, cx) = ((dx / 4.0) as usize, dx % 4.0);
    if cx >= 3.0 {
        return false;
    }
    let Some(d) = text.chars().nth(i).and_then(|c| c.to_digit(10)) else { return false };
    DIGITS[d as usize][dy as usize] >> (2 - cx as usize) & 1 == 1
}

/// `mode`: 0 the battery alone, 1 the percentage inside it, 2 beside it.
pub fn battery_icon(pct: u8, plugged: bool, mode: u8) -> Rgba {
    crop(battery_full(pct, plugged, mode), 5, 27)
}

/// Rows `t..b` of `i`: the battery is 14 rows in a 32 tall canvas, so it shows tiny at the tray's icon height.
fn crop(i: Rgba, t: usize, b: usize) -> Rgba {
    let w = i.w as usize;
    Rgba { w: i.w, h: (b - t) as u32, px: Arc::new(i.px[t * w * 4..b * w * 4].to_vec()) }
}

fn battery_full(pct: u8, plugged: bool, mode: u8) -> Rgba {
    let fill = if plugged { [111, 224, 127] } else if pct <= 20 { [255, 90, 90] } else { WHITE };
    let text = if mode == 0 { String::new() } else { pct.min(99).to_string() };
    let bw = 18.0 * pct.max(4) as f32 / 100.0;
    if mode == 2 {
        // The digits at 2 px a dot, 8 px per digit, after the battery; "100" in full.
        let text = pct.to_string();
        let w = N + 3 + text.len() * 8 - 2;
        return paint(w, move |x, y| {
            if x < N as f32 {
                return battery_shape(x, y, bw, fill, false);
            }
            digits(&text, x, y, N as f32 + 3.0, 11.0, 2.0).then_some((WHITE, 0.95))
        });
    }
    paint(N, move |x, y| {
        if mode == 1 {
            // Digits over a dimmed level (two digits of 6 px, 2 apart, centred in the body).
            let w = text.len() as f32 * 8.0 - 2.0;
            if digits(&text, x, y, 15.0 - w / 2.0 + 0.5, 11.0, 2.0) {
                return Some((WHITE, 1.0));
            }
        }
        battery_shape(x, y, bw, fill, mode == 1)
    })
}

fn battery_shape(x: f32, y: f32, bw: f32, fill: [u8; 3], dim: bool) -> Option<([u8; 3], f32)> {
    let body = rrect(x, y, (2.5, 9.0, 27.0, 23.0), 3.0);
    let hole = rrect(x, y, (4.5, 11.0, 25.0, 21.0), 1.5);
    if (body && !hole) || (x >= 27.5 && x <= 29.5 && y >= 13.5 && y <= 18.5) {
        return Some((WHITE, 0.95));
    }
    (x >= 5.0 && x <= 5.0 + bw && y >= 12.0 && y <= 20.0).then_some((fill, if dim { 0.35 } else { 1.0 }))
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
    fn battery_widths() {
        assert_eq!(battery_icon(80, false, 0).w, 32);
        assert_eq!(battery_icon(80, false, 1).w, 32);
        assert_eq!(battery_icon(80, false, 2).w, 32 + 3 + 14);
        assert_eq!(battery_icon(100, false, 2).w, 32 + 3 + 22);
        // The percentage inside is drawn: more lit pixels than the battery alone.
        let lit = |i: Rgba| i.px.chunks(4).filter(|p| p[3] > 128 && p[1] == 255 && p[0] == 255).count();
        assert!(lit(battery_icon(50, false, 1)) > lit(battery_icon(50, false, 0)) - 40);
    }

    #[test]
    #[ignore]
    fn ascii() {
        for mode in [1u8, 2] {
            let i = battery_icon(87, false, mode);
            for y in 0..32usize {
                println!("{}", (0..i.w as usize).map(|x| if i.px[(y * i.w as usize + x) * 4 + 3] > 100 { '#' } else { '.' }).collect::<String>());
            }
        }
    }
}
