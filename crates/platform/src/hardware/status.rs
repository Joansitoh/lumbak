//! The three status icons Windows 11 draws inside its own taskbar, which a replacement must draw itself:
//! network, battery and sound. What they are now, their glyph and tooltip, and word when they change.
//!
//! [`network`], [`battery`] and [`sound`] read the value now. They may block (they ask Windows' services;
//! measured: 38 ms the first network, 9 ms the sound): call them from a worker thread. None needs COM
//! initialised by the caller, on any thread: `com` keeps it up for the process.

use crate::outputs;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Mutex, Once, OnceLock};
use windows::Networking::Connectivity::{
    ConnectionProfile, NetworkConnectivityLevel, NetworkInformation, NetworkStatusChangedEventHandler,
};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{HANDLE, PROPERTYKEY};
use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
};
use windows::Win32::Media::Audio::{
    AUDIO_VOLUME_NOTIFICATION_DATA, DEVICE_STATE, EDataFlow, ERole, IMMDeviceEnumerator, IMMNotificationClient,
    IMMNotificationClient_Impl, MMDeviceEnumerator, eCapture, eConsole, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoIncrementMTAUsage};
use windows::Win32::System::Power::{
    DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, GetSystemPowerStatus, PowerSettingRegisterNotification, SYSTEM_POWER_STATUS,
};
use windows::Win32::UI::WindowsAndMessaging::DEVICE_NOTIFY_CALLBACK;
use windows::core::{GUID, PCWSTR, Result, implement};

/// The connection the PC has. Offline: the default.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Network {
    pub kind: NetworkKind,
    /// It reaches the Internet, through this connection or a VPN over it.
    pub internet: bool,
    /// The Wi-Fi's name, or the connection's ("Ethernet"). Empty: offline.
    pub name: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum NetworkKind {
    #[default]
    None,
    Ethernet,
    /// The signal in 0 to 4 bars, as Windows draws it: the dot (0 and 1) and its three arcs.
    Wifi { bars: u8 },
    Cellular,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Battery {
    pub percent: u8,
    /// Plugged in and charging (plugged in and full is not).
    pub charging: bool,
    pub plugged: bool,
}

/// The default output device.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sound {
    /// 0 to 1.
    pub volume: f32,
    pub muted: bool,
}

/// Which of the three changed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Network,
    Battery,
    Sound,
}

static CHANGED: OnceLock<fn(What)> = OnceLock::new();
/// Moves on when another output becomes the default, for who has the last one open (`levels`).
pub(crate) static OUTPUT: AtomicU32 = AtomicU32::new(0);

fn tell(what: What) {
    if let Some(changed) = CHANGED.get() {
        changed(what);
    }
}

/// Call `changed` whenever one of the three may have changed: time to read it again. False if Windows
/// refused one of the notifications (the others work), or if it was called before.
///
/// `changed` runs on whatever thread Windows uses, some of them inside its audio or network services'
/// callbacks: it must only post a message. Windows says it once per step, so dragging a volume slider
/// makes a burst: read once for all that wait. The battery's is also told right away, by Windows.
///
/// Takes some ms, from any thread, which may end: nothing here belongs to it. No thread waits meanwhile.
// ponytail: the notifications stay for the life of the process; an `unwatch` when something needs one.
pub fn watch(changed: fn(What)) -> bool {
    if CHANGED.set(changed).is_err() {
        return false;
    }
    com();
    // Not `&&`: one that fails must not leave the next one out.
    watch_network() & watch_battery() & watch_sound().is_ok()
}

/// COM for the whole process (its multithreaded apartment), for good: whoever calls in needs no
/// `CoInitializeEx`, and what `watch` registered doesn't die with the thread that did it.
pub(crate) fn com() {
    static UP: Once = Once::new();
    UP.call_once(|| unsafe { _ = CoIncrementMTAUsage() });
}

// ---- Network

/// A connected network, as Windows lists it.
struct Seen {
    /// The adapter's kind, by its IANA number (`ifType`).
    adapter: u32,
    internet: bool,
    name: String,
    bars: u8,
}

const ETHERNET: u32 = 6;
const WIFI: u32 = 71;
const CELLULAR: [u32; 2] = [243, 244];

/// The connection now. Blocks (a call to Windows' network list service).
// ponytail: there is no event for a Wi-Fi's signal without asking the user for their location (wlanapi's,
// since Windows 11 24H2), so `watch` tells none and `bars` is as fresh as the last read: read it again
// when the pointer comes to the icon, or on a slow timer only while on Wi-Fi if that proves too stale.
pub fn network() -> Network {
    com();
    let seen = || -> Result<Vec<Seen>> {
        let all = NetworkInformation::GetConnectionProfiles()?;
        Ok((0..all.Size()?).filter_map(|i| all.GetAt(i).and_then(|p| look(&p)).ok().flatten()).collect())
    };
    pick(seen().unwrap_or_default())
}

/// None: a network the PC knows but isn't connected to.
fn look(p: &ConnectionProfile) -> Result<Option<Seen>> {
    let level = p.GetNetworkConnectivityLevel()?;
    if level == NetworkConnectivityLevel::None {
        return Ok(None);
    }
    let adapter = p.NetworkAdapter()?.IanaInterfaceType()?;
    let ssid = || p.WlanConnectionProfileDetails()?.GetConnectedSsid();
    let name = if adapter == WIFI { ssid().ok().filter(|s| !s.is_empty()) } else { None };
    Ok(Some(Seen {
        adapter,
        internet: level == NetworkConnectivityLevel::InternetAccess,
        name: name.or_else(|| p.ProfileName().ok()).unwrap_or_default().to_string(),
        // Unknown: drawn full.
        bars: if adapter == WIFI { p.GetSignalBars().and_then(|b| b.Value()).map_or(4, bars) } else { 0 },
    }))
}

/// The one the icon shows: a real adapter before a VPN's, then one with Internet, then Wi-Fi before cable
/// (with Wi-Fi on, a "cable" is most often a virtual one).
fn pick(seen: Vec<Seen>) -> Network {
    let internet = seen.iter().any(|s| s.internet);
    let rank = |s: &Seen| {
        let kind = match s.adapter {
            WIFI => 3,
            ETHERNET => 2,
            a if CELLULAR.contains(&a) => 1,
            _ => 0,
        };
        (kind > 0, s.internet, kind)
    };
    seen.into_iter().max_by_key(rank).map_or_else(Network::default, |s| Network {
        kind: match s.adapter {
            WIFI => NetworkKind::Wifi { bars: s.bars },
            a if CELLULAR.contains(&a) => NetworkKind::Cellular,
            _ => NetworkKind::Ethernet,
        },
        internet,
        name: s.name,
    })
}

/// Windows' 0 to 5 signal bars as the icon's 0 to 4.
fn bars(b: u8) -> u8 {
    ((b.min(5) as u32 * 4 + 2) / 5) as u8
}

fn watch_network() -> bool {
    NetworkInformation::NetworkStatusChanged(&NetworkStatusChangedEventHandler::new(|_| {
        tell(What::Network);
        Ok(())
    }))
    .is_ok()
}

/// Not connected, or connected to something without Internet: the crossed globe, as Windows 11.
pub fn network_glyph(n: &Network) -> char {
    match n.kind {
        NetworkKind::None => '\u{F384}',
        _ if !n.internet => '\u{F384}',
        NetworkKind::Ethernet => '\u{E839}',
        NetworkKind::Cellular => '\u{E870}',
        NetworkKind::Wifi { bars } => match bars {
            0 | 1 => '\u{E872}', // the dot alone
            2 => '\u{E873}',
            3 => '\u{E874}',
            _ => '\u{E701}',
        },
    }
}

pub fn network_tooltip(n: &Network) -> String {
    let line = match n.kind {
        NetworkKind::None => return "Not connected".into(),
        NetworkKind::Ethernet => "Connected by cable",
        NetworkKind::Cellular => "Connected over mobile data",
        NetworkKind::Wifi { bars } => match bars {
            0 | 1 => "Wi-Fi, weak signal",
            2 => "Wi-Fi, fair signal",
            3 => "Wi-Fi, good signal",
            _ => "Wi-Fi, excellent signal",
        },
    };
    let name = if n.name.is_empty() { String::new() } else { format!("{}\n", n.name) };
    format!("{name}{line}{}", if n.internet { "" } else { "\nNo Internet access" })
}

// ---- Battery

/// The battery now; None on a PC without one. Quick, and no COM in it.
pub fn battery() -> Option<Battery> {
    let mut b = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut b) }.ok()?;
    battery_of(&b)
}

fn battery_of(b: &SYSTEM_POWER_STATUS) -> Option<Battery> {
    // 128: no battery. 255: unknown, in the flag and in the percentage.
    if b.BatteryFlag == 128 || b.BatteryFlag == 255 || b.BatteryLifePercent > 100 {
        return None;
    }
    let plugged = b.ACLineStatus == 1;
    Some(Battery { percent: b.BatteryLifePercent, plugged, charging: plugged && b.BatteryFlag & 8 != 0 })
}

/// The charge moves a percent, the PC is plugged in or out. The older broadcast
/// (PBT_APMPOWERSTATUSCHANGE) no longer comes for the charge: v1 kept 100 % for hours after unplugging.
/// By callback, so no window is needed.
// ponytail: charging that starts or stops while plugged in is told with the next percent. Only the tooltip
// says it (the glyph's bolt is `plugged`); WinRT's PowerManager has an event for it if it matters.
fn watch_battery() -> bool {
    unsafe extern "system" fn on_power(_: *const core::ffi::c_void, _: u32, _: *const core::ffi::c_void) -> u32 {
        tell(What::Battery);
        0
    }
    const SETTINGS: [GUID; 2] = [
        GUID::from_u128(0xa7ad8041_b45a_4cae_87a3_eecbb468a9e1), // GUID_BATTERY_PERCENTAGE_REMAINING
        GUID::from_u128(0x5d3e9a59_e9d5_4b00_a6bd_ff34ff516548), // GUID_ACDC_POWER_SOURCE
    ];
    let to = Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS { Callback: Some(on_power), Context: std::ptr::null_mut() }));
    let to = HANDLE(to as *mut _ as _);
    SETTINGS.iter().fold(true, |ok, g| {
        let mut registration = std::ptr::null_mut();
        ok & unsafe { PowerSettingRegisterNotification(g, DEVICE_NOTIFY_CALLBACK, to, &mut registration) }.is_ok()
    })
}

/// Filled by tens, with a bolt while plugged in (charging or full: the tooltip says which).
pub fn battery_glyph(b: &Battery) -> char {
    let tens = (b.percent.min(100) as u32 + 5) / 10;
    // Two runs of eleven glyphs: EBA0 (empty) to EBAA (full), and EBAB to EBB5 with the bolt.
    let first = if b.plugged { 0xEBAB } else { 0xEBA0 };
    char::from_u32(first + tens).unwrap_or('\u{EC02}')
}

pub fn battery_tooltip(b: &Battery) -> String {
    let state = match (b.charging, b.plugged) {
        (true, _) => " (charging)",
        (false, true) if b.percent >= 99 => " (fully charged)",
        (false, true) => " (plugged in, not charging)",
        (false, false) => "",
    };
    format!("Battery: {}%{state}", b.percent)
}

// ---- Sound

pub(crate) fn enumerator() -> Result<IMMDeviceEnumerator> {
    com();
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

pub(crate) fn output(en: &IMMDeviceEnumerator) -> Result<IAudioEndpointVolume> {
    unsafe { en.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None) }
}

/// The default output now; None when there is none. Blocks (COM, Windows' audio service).
pub fn sound() -> Option<Sound> {
    let out = output(&enumerator().ok()?).ok()?;
    unsafe { Some(Sound { volume: out.GetMasterVolumeLevelScalar().ok()?, muted: out.GetMute().ok()?.as_bool() }) }
}

/// The default output's volume, 0 to 1. It doesn't unmute. Blocks, as [`sound`]; `watch` tells it.
pub fn set_volume(volume: f32) {
    if let Ok(out) = enumerator().and_then(|en| output(&en)) {
        unsafe { _ = out.SetMasterVolumeLevelScalar(volume.clamp(0.0, 1.0), std::ptr::null()) };
    }
}

/// Mute the default output, or let it sound again. Blocks, as [`sound`]; `watch` tells it.
pub fn toggle_mute() {
    if let Ok(out) = enumerator().and_then(|en| output(&en)) {
        unsafe {
            if let Ok(muted) = out.GetMute() {
                _ = out.SetMute(!muted.as_bool(), std::ptr::null());
            }
        }
    }
}

/// What `watch` keeps registered: with every device change, and with the default output's volume.
struct Hooks {
    en: IMMDeviceEnumerator,
    _devices: IMMNotificationClient,
    volume: IAudioEndpointVolumeCallback,
    /// The output `volume` is registered with.
    out: Option<IAudioEndpointVolume>,
}
// Windows' audio objects may be called from any thread of the multithreaded apartment, which `com` keeps up.
unsafe impl Send for Hooks {}
static HOOKS: Mutex<Option<Hooks>> = Mutex::new(None);

/// Hear Windows' sound, for `watch` and for `outputs::watch`: the first of the two registers, the other finds it done.
pub(crate) fn watch_sound() -> Result<()> {
    let mut hooks = HOOKS.lock().unwrap();
    if hooks.is_some() {
        return Ok(());
    }
    let en = enumerator()?;
    let devices: IMMNotificationClient = OnDevice.into();
    unsafe { en.RegisterEndpointNotificationCallback(&devices)? };
    *hooks = Some(Hooks { en, _devices: devices, volume: OnVolume.into(), out: None });
    drop(hooks);
    follow_output();
    Ok(())
}

/// Listen to the volume of the output that is the default now, and no longer to the last one.
fn follow_output() {
    // The lock first, then the question: of two changes in a row, the last to enter sees the newest.
    let mut hooks = HOOKS.lock().unwrap();
    let Some(h) = hooks.as_mut() else { return };
    unsafe {
        if let Some(old) = h.out.take() {
            _ = old.UnregisterControlChangeNotify(&h.volume);
        }
        h.out = output(&h.en).ok().filter(|o| o.RegisterControlChangeNotify(&h.volume).is_ok());
    }
}

#[implement(IAudioEndpointVolumeCallback)]
struct OnVolume;
impl IAudioEndpointVolumeCallback_Impl for OnVolume_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        tell(What::Sound);
        Ok(())
    }
}

#[implement(IMMNotificationClient)]
struct OnDevice;
impl IMMNotificationClient_Impl for OnDevice_Impl {
    /// The only one the icon needs: it comes too when the default is unplugged (another takes its place, or none).
    /// The rest are for the list in `outputs`.
    fn OnDefaultDeviceChanged(&self, flow: EDataFlow, role: ERole, _: &PCWSTR) -> Result<()> {
        // It comes once per role: one is enough.
        if flow == eRender && role == eConsole {
            OUTPUT.fetch_add(1, Relaxed);
            // Nothing may be registered from inside this call (documented): a thread that does it and ends.
            lumbak_core::aside::spawn(|| {
                follow_output();
                tell(What::Sound);
                outputs::tell();
            });
        } else if flow == eCapture && role == eConsole {
            // (For who listens, and for the list of microphones.)
            outputs::tell();
        }
        Ok(())
    }
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        outputs::tell();
        Ok(())
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        outputs::tell();
        Ok(())
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        outputs::tell();
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, key: &PROPERTYKEY) -> Result<()> {
        // Its names, all in one family: other properties change often and don't show in the list.
        if key.fmtid == PKEY_Device_FriendlyName.fmtid {
            outputs::tell();
        }
        Ok(())
    }
}

/// The volume in whole percent, as Windows shows it.
fn percent(s: &Sound) -> u32 {
    (s.volume * 100.0).round().clamp(0.0, 100.0) as u32
}

/// The speaker with no wave at 0, one up to 33 %, two up to 66 %, three beyond; crossed when muted.
pub fn sound_glyph(s: &Sound) -> char {
    match percent(s) {
        _ if s.muted => '\u{E74F}',
        0 => '\u{E992}',
        1..=33 => '\u{E993}',
        34..=66 => '\u{E994}',
        _ => '\u{E995}',
    }
}

pub fn sound_tooltip(s: &Sound) -> String {
    if s.muted { "Volume: muted".into() } else { format!("Volume: {}%", percent(s)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(adapter: u32, internet: bool, name: &str) -> Seen {
        Seen { adapter, internet, name: name.into(), bars: 3 }
    }

    #[test]
    fn which_network() {
        let name = |s: Vec<Seen>| pick(s).name;
        assert_eq!(pick(vec![]), Network::default());
        // The one with Internet; Wi-Fi when both have it.
        assert_eq!(name(vec![seen(WIFI, false, "wifi"), seen(ETHERNET, true, "cable")]), "cable");
        assert_eq!(name(vec![seen(WIFI, true, "wifi"), seen(ETHERNET, true, "cable")]), "wifi");
        // A VPN that takes all the traffic: the Wi-Fi under it, with Internet.
        let vpn = pick(vec![seen(WIFI, false, "wifi"), seen(131, true, "vpn")]);
        assert_eq!(vpn, Network { kind: NetworkKind::Wifi { bars: 3 }, internet: true, name: "wifi".into() });
        // An adapter of some other kind alone (PPPoE) is still a connection.
        assert_eq!(pick(vec![seen(23, true, "isp")]).kind, NetworkKind::Ethernet);
        assert_eq!(pick(vec![seen(243, true, "sim")]).kind, NetworkKind::Cellular);
    }

    #[test]
    fn network_looks() {
        assert_eq!([0, 1, 2, 3, 4, 5, 9].map(bars), [0, 1, 2, 2, 3, 4, 4]);
        let n = |kind, internet| Network { kind, internet, name: "Home".into() };
        let wifi = |bars| network_glyph(&n(NetworkKind::Wifi { bars }, true));
        assert_eq!([0, 1, 2, 3, 4].map(wifi), ['\u{E872}', '\u{E872}', '\u{E873}', '\u{E874}', '\u{E701}']);
        assert_eq!(network_glyph(&n(NetworkKind::Ethernet, true)), '\u{E839}');
        assert_eq!(network_glyph(&n(NetworkKind::Ethernet, false)), '\u{F384}');
        assert_eq!(network_glyph(&Network::default()), '\u{F384}');
        assert_eq!(network_tooltip(&Network::default()), "Not connected");
        assert_eq!(network_tooltip(&n(NetworkKind::Wifi { bars: 4 }, true)), "Home\nWi-Fi, excellent signal");
        assert_eq!(network_tooltip(&n(NetworkKind::Ethernet, false)), "Home\nConnected by cable\nNo Internet access");
    }

    #[test]
    fn battery_read() {
        let raw = |ac, flag, percent| SYSTEM_POWER_STATUS {
            ACLineStatus: ac,
            BatteryFlag: flag,
            BatteryLifePercent: percent,
            ..Default::default()
        };
        assert_eq!(battery_of(&raw(1, 128, 255)), None); // a desktop
        assert_eq!(battery_of(&raw(255, 255, 255)), None);
        assert_eq!(battery_of(&raw(1, 8 | 1, 80)), Some(Battery { percent: 80, charging: true, plugged: true }));
        assert_eq!(battery_of(&raw(0, 1, 80)), Some(Battery { percent: 80, charging: false, plugged: false }));
    }

    #[test]
    fn battery_looks() {
        let b = |percent, plugged, charging| Battery { percent, plugged, charging };
        let glyph = |p| battery_glyph(&b(p, false, false));
        assert_eq!([0, 4, 5, 50, 94, 95, 100].map(glyph), ['\u{EBA0}', '\u{EBA0}', '\u{EBA1}', '\u{EBA5}', '\u{EBA9}', '\u{EBAA}', '\u{EBAA}']);
        assert_eq!(battery_glyph(&b(0, true, true)), '\u{EBAB}');
        assert_eq!(battery_glyph(&b(100, true, false)), '\u{EBB5}');
        assert_eq!(battery_tooltip(&b(87, true, true)), "Battery: 87% (charging)");
        assert_eq!(battery_tooltip(&b(100, true, false)), "Battery: 100% (fully charged)");
        assert_eq!(battery_tooltip(&b(80, true, false)), "Battery: 80% (plugged in, not charging)");
        assert_eq!(battery_tooltip(&b(42, false, false)), "Battery: 42%");
    }

    #[test]
    fn sound_looks() {
        let glyph = |volume| sound_glyph(&Sound { volume, muted: false });
        assert_eq!([0.0, 0.004, 0.01, 0.33, 0.34, 0.66, 0.67, 1.0].map(glyph), [
            '\u{E992}', '\u{E992}', '\u{E993}', '\u{E993}', '\u{E994}', '\u{E994}', '\u{E995}', '\u{E995}'
        ]);
        assert_eq!(sound_glyph(&Sound { volume: 0.5, muted: true }), '\u{E74F}');
        assert_eq!(sound_tooltip(&Sound { volume: 0.454, muted: false }), "Volume: 45%");
        assert_eq!(sound_tooltip(&Sound { volume: 0.454, muted: true }), "Volume: muted");
    }
}
