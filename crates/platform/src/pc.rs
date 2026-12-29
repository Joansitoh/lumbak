//! What there is to say of this PC when a fault is told of: which Windows, its graphics cards and its monitors. No name of the
//! PC nor of who uses it.
use crate::wins;
use windows::Win32::Graphics::Gdi::{DISPLAY_DEVICE_ATTACHED_TO_DESKTOP, DISPLAY_DEVICEW, EnumDisplayDevicesW};
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, REG_ROUTINE_FLAGS, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW};
use windows::core::{PCWSTR, w};

/// "10.0.26200.1742 (25H2)".
pub fn windows() -> String {
    let text = |name: PCWSTR| {
        let mut data = [0u16; 64];
        let size = value(name, RRF_RT_REG_SZ, &mut data)?;
        Some(String::from_utf16_lossy(&data[..size / 2]).trim_end_matches('\0').to_string())
    };
    let mut patch = [0u16; 2];
    let patch = value(w!("UBR"), RRF_RT_REG_DWORD, &mut patch).map_or(0, |_| u32::from(patch[0]) | u32::from(patch[1]) << 16);
    format!("10.0.{}.{patch} ({})", text(w!("CurrentBuild")).unwrap_or_default(), text(w!("DisplayVersion")).unwrap_or_default())
}

/// How many bytes of `data` it took.
fn value(name: PCWSTR, kind: REG_ROUTINE_FLAGS, data: &mut [u16]) -> Option<usize> {
    let mut size = size_of_val(data) as u32;
    let read = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, w!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"), name, kind, None, Some(data.as_mut_ptr().cast()), Some(&mut size)) };
    read.is_ok().then_some(size as usize)
}

/// The cards that some monitor is on, by name.
pub fn cards() -> String {
    let mut all: Vec<String> = Vec::new();
    for n in 0.. {
        let mut device = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        if !unsafe { EnumDisplayDevicesW(None, n, &mut device, 0) }.as_bool() {
            break;
        }
        let long = device.DeviceString.iter().position(|c| *c == 0).unwrap_or(device.DeviceString.len());
        let name = String::from_utf16_lossy(&device.DeviceString[..long]);
        if device.StateFlags.contains(DISPLAY_DEVICE_ATTACHED_TO_DESKTOP) && !all.contains(&name) {
            all.push(name);
        }
    }
    all.join(", ")
}

/// "2560 x 1440 at 100 %, 1920 x 1080 at 125 %".
pub fn monitors() -> String {
    let one = |m: &lumbak_core::wins::Monitor| format!("{} x {} at {} %", m.all.right - m.all.left, m.all.bottom - m.all.top, m.dpi * 100 / 96);
    wins::monitors().iter().map(one).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_is_told() {
        let windows = super::windows();
        assert!(windows.starts_with("10.0.") && windows.split('.').nth(2).is_some_and(|build| build.parse::<u32>().is_ok()), "{windows}");
        assert!(super::monitors().is_empty() || super::monitors().contains(" % ") || super::monitors().ends_with('%'));
        _ = super::cards();
    }
}
