//! The colours the user has chosen in Windows, for a look that goes by them. Read when asked: Windows says that
//! they changed with `WM_SETTINGCHANGE`, and "ImmersiveColorSet".
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RRF_RT_REG_DWORD, RegGetValueW};
use windows::core::w;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Colours {
    /// The light shade of the accent that Windows 10 has under open apps: red, green, blue.
    pub light: [u8; 3],
    /// The accent itself.
    pub accent: [u8; 3],
    /// Transparency is off: what is glass has to be solid.
    pub solid: bool,
}

/// Windows 10's own blue, light and as it is, for a PC whose palette can't be read.
const BLUE: [[u8; 3]; 2] = [[0x76, 0xB9, 0xED], [0x00, 0x78, 0xD7]];

pub fn read() -> Colours {
    // Eight shades of the accent from light to dark, each red, green, blue and a 0.
    let mut palette = [0u8; 32];
    let mut size = size_of_val(&palette) as u32;
    let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent");
    let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, key, w!("AccentPalette"), RRF_RT_REG_BINARY, None, Some(palette.as_mut_ptr().cast()), Some(&mut size)) };
    let shade = |n: usize| [palette[4 * n], palette[4 * n + 1], palette[4 * n + 2]];
    let [light, accent] = if read.is_ok() && size as usize == palette.len() { [shade(1), shade(3)] } else { BLUE };

    let (mut clear, mut size) = (1u32, size_of::<u32>() as u32);
    let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, key, w!("EnableTransparency"), RRF_RT_REG_DWORD, None, Some((&raw mut clear).cast()), Some(&mut size)) };
    Colours { light, accent, solid: read.is_ok() && clear == 0 }
}
