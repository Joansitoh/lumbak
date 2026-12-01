//! The sound widget: output volume, microphone mute, output device and per-app volumes (WASAPI).
//! Volume and mutes are pushed ("sound") by one COM thread on Windows' notifications; devices and
//! per-app sessions are only read on request, while the popover is up.
use serde::Serialize;
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{Sender, channel};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{CloseHandle, PROPERTYKEY, S_OK};
use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
};
use windows::Win32::Media::Audio::*;
use windows::Win32::Storage::EnhancedStorage::PKEY_FileDescription;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Shell::{IShellItem2, SHCreateItemFromParsingName};
use windows::core::{GUID, HRESULT, HSTRING, IUnknown, Interface, PCWSTR, PWSTR, Result, implement};

#[derive(Serialize, Clone, PartialEq)]
pub struct Sound {
    pub volume: f32,
    pub muted: bool,
    /// None = no microphone.
    pub mic_muted: Option<bool>,
    /// Only filled when asked for the details (the popover is open).
    pub devices: Vec<Device>,
    pub apps: Vec<App>,
}

#[derive(Serialize, Clone, PartialEq)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub active: bool,
}

#[derive(Serialize, Clone, PartialEq)]
pub struct App {
    /// Exe name without ".exe" (what `sound_set` matches); "" = Windows' system sounds.
    pub name: String,
    /// What the mixer shows: the exe's description ("Contoso Player"), else its name capitalized.
    /// "" for the system sounds: each UI names them in its own language.
    pub label: String,
    /// Exe path, for its icon.
    pub path: String,
    pub volume: f32,
    pub muted: bool,
}

unsafe fn enumerator() -> Result<IMMDeviceEnumerator> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
    }
}

unsafe fn endpoint(flow: EDataFlow) -> Result<IAudioEndpointVolume> {
    unsafe { enumerator()?.GetDefaultAudioEndpoint(flow, eConsole)?.Activate(CLSCTX_ALL, None) }
}

fn exe(pid: u32) -> Option<String> {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let r = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        _ = CloseHandle(p);
        r.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

fn stem(path: &str) -> String {
    std::path::Path::new(path).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

static LABELS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

/// An exe's name for people: its file description ("msedgewebview2" is "Microsoft Edge WebView2"),
/// else its file name capitalized. Cached: the popover asks on every hover. Needs COM (the callers
/// have it from `enumerator`).
fn label(path: &str) -> String {
    if path.is_empty() {
        return String::new();
    }
    if let Some(l) = LABELS.lock().unwrap().get_or_insert_with(HashMap::new).get(path) {
        return l.clone();
    }
    let l = description(path).unwrap_or_else(|| {
        let s = stem(path);
        let mut c = s.chars();
        c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
    });
    LABELS.lock().unwrap().get_or_insert_with(HashMap::new).insert(path.to_owned(), l.clone());
    l
}

/// The exe's System.FileDescription (its version info's FileDescription).
fn description(path: &str) -> Option<String> {
    unsafe {
        let item: IShellItem2 = SHCreateItemFromParsingName(&HSTRING::from(path), None).ok()?;
        let p = item.GetString(&PKEY_FileDescription).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
    }
}

/// Every live audio session of the default output, with the exe it belongs to ("" = system).
unsafe fn sessions() -> Result<Vec<(String, ISimpleAudioVolume)>> {
    unsafe {
        let manager: IAudioSessionManager2 =
            enumerator()?.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)?;
        let list = manager.GetSessionEnumerator()?;
        let mut out = Vec::new();
        for i in 0..list.GetCount()? {
            let control: IAudioSessionControl2 = list.GetSession(i)?.cast()?;
            if control.GetState()? == AudioSessionStateExpired {
                continue;
            }
            let path = if control.IsSystemSoundsSession() == S_OK {
                String::new()
            } else {
                let Some(path) = control.GetProcessId().ok().and_then(exe) else { continue };
                path
            };
            out.push((path, control.cast()?));
        }
        Ok(out)
    }
}

unsafe fn devices() -> Result<Vec<Device>> {
    unsafe {
        let en = enumerator()?;
        let default = en.GetDefaultAudioEndpoint(eRender, eConsole)?.GetId()?.to_string()?;
        let list = en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        (0..list.GetCount()?)
            .map(|i| {
                let d = list.Item(i)?;
                let id = d.GetId()?.to_string()?;
                let name = d.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName)?.to_string();
                Ok(Device { active: id == default, id, name })
            })
            .collect()
    }
}

/// Volume and mutes only.
unsafe fn levels(out: &IAudioEndpointVolume, mic: Option<&IAudioEndpointVolume>) -> Option<Sound> {
    unsafe {
        Some(Sound {
            volume: out.GetMasterVolumeLevelScalar().ok()?,
            muted: out.GetMute().ok()?.as_bool(),
            mic_muted: mic.and_then(|m| m.GetMute().ok()).map(|m| m.as_bool()),
            devices: Vec::new(),
            apps: Vec::new(),
        })
    }
}

fn state(details: bool) -> Option<Sound> {
    unsafe {
        let out = endpoint(eRender).ok()?;
        let mut s = levels(&out, endpoint(eCapture).ok().as_ref())?;
        if details {
            let mut apps: Vec<App> = Vec::new();
            // An app may own several sessions: one row each.
            for (path, v) in sessions().unwrap_or_default() {
                let name = stem(&path);
                if apps.iter().all(|a| a.name != name) {
                    let volume = v.GetMasterVolume().unwrap_or(1.);
                    apps.push(App { label: label(&path), name, path, volume, muted: v.GetMute().is_ok_and(|m| m.as_bool()) });
                }
            }
            // By what they show; the system sounds ("") first.
            apps.sort_by_key(|a| a.label.to_lowercase());
            s.apps = apps;
            s.devices = devices().unwrap_or_default();
        }
        Some(s)
    }
}

/// Windows' callbacks only wake the sound thread (they must not block or re-register):
/// false = a volume or mute changed, true = the devices did (re-hook the defaults).
#[implement(IAudioEndpointVolumeCallback)]
struct OnVolume(Sender<bool>);
impl IAudioEndpointVolumeCallback_Impl for OnVolume_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        _ = self.0.send(false);
        Ok(())
    }
}

/// Also levels.rs's: its capture re-checks the default output when this fires.
#[implement(IMMNotificationClient)]
pub(crate) struct OnDevice(pub(crate) Sender<bool>);
impl IMMNotificationClient_Impl for OnDevice_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        _ = self.0.send(true);
        Ok(())
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        _ = self.0.send(true);
        Ok(())
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        _ = self.0.send(true);
        Ok(())
    }
    fn OnDefaultDeviceChanged(&self, _: EDataFlow, _: ERole, _: &PCWSTR) -> Result<()> {
        _ = self.0.send(true);
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}

/// The long-lived COM thread: emits `Event::Sound` (volume, mutes; no devices/apps) on every change.
/// Runs for good once started; a failure lets the next sound_state retry.
pub fn watch() {
    static ON: AtomicBool = AtomicBool::new(false);
    if ON.swap(true, Relaxed) {
        return;
    }
    std::thread::spawn(move || unsafe {
        let run = || -> Result<()> {
            let en = enumerator()?;
            let (tx, rx) = channel();
            let devices: IMMNotificationClient = OnDevice(tx.clone()).into();
            en.RegisterEndpointNotificationCallback(&devices)?;
            let volume: IAudioEndpointVolumeCallback = OnVolume(tx).into();
            let mut last = None;
            loop {
                let hook = |flow: EDataFlow| -> Option<IAudioEndpointVolume> {
                    let e: IAudioEndpointVolume = en.GetDefaultAudioEndpoint(flow, eConsole).ok()?.Activate(CLSCTX_ALL, None).ok()?;
                    e.RegisterControlChangeNotify(&volume).ok()?;
                    Some(e)
                };
                let (out, mic) = (hook(eRender), hook(eCapture));
                loop {
                    if let Some(s) = out.as_ref().and_then(|o| levels(o, mic.as_ref()))
                        && last.as_ref() != Some(&s)
                    {
                        crate::bus::emit(crate::bus::Event::Sound(s.clone()));
                        last = Some(s);
                    }
                    // Asleep until Windows reports something; a slider drag sends a burst: coalesced.
                    let Ok(mut rehook) = rx.recv() else { return Ok(()) };
                    std::thread::sleep(std::time::Duration::from_millis(30));
                    while let Ok(r) = rx.try_recv() {
                        rehook |= r;
                    }
                    if rehook {
                        break;
                    }
                }
                for e in out.iter().chain(&mic) {
                    _ = e.UnregisterControlChangeNotify(&volume);
                }
            }
        };
        if run().is_err() {
            ON.store(false, Relaxed);
        }
    });
}

/// `details`: also the output devices and per-app volumes. Starts the `Event::Sound` pushes.
pub fn sound_state(details: bool) -> Option<Sound> {
    watch();
    state(details)
}

/// The default device `sound_set` changes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    Output,
    Mic,
}

/// Change the volume and/or mute of `target`, or (with `app`) of every session of an app.
pub fn sound_set(target: Target, app: Option<String>, volume: Option<f32>, muted: Option<bool>) {
    let volume = volume.map(|v| v.clamp(0., 1.));
    unsafe {
        if let Some(app) = app {
            for (_, s) in sessions().unwrap_or_default().into_iter().filter(|(p, _)| stem(p) == app) {
                if let Some(v) = volume {
                    _ = s.SetMasterVolume(v, std::ptr::null());
                }
                if let Some(m) = muted {
                    _ = s.SetMute(m, std::ptr::null());
                }
            }
        } else if let Ok(e) = endpoint(if target == Target::Mic { eCapture } else { eRender }) {
            if let Some(v) = volume {
                _ = e.SetMasterVolumeLevelScalar(v, std::ptr::null());
            }
            if let Some(m) = muted {
                _ = e.SetMute(m, std::ptr::null());
            }
        }
    }
}

/// Make a device the default output. Windows has no public API for this; IPolicyConfig is the
/// undocumented interface its own sound panel (and every audio switcher) uses.
pub fn sound_output(id: String) -> std::result::Result<(), String> {
    const CLSID: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    const IID: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
    // IUnknown's 3 methods, then 10 we don't use, then SetDefaultEndpoint.
    const SET_DEFAULT_ENDPOINT: usize = 13;
    type SetDefault = unsafe extern "system" fn(*mut c_void, PCWSTR, ERole) -> HRESULT;
    unsafe {
        let run = || -> Result<()> {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let unknown: IUnknown = CoCreateInstance(&CLSID, None, CLSCTX_ALL)?;
            let mut ptr = std::ptr::null_mut();
            unknown.query(&IID, &mut ptr).ok()?;
            let policy = IUnknown::from_raw(ptr); // releases it when dropped
            let vtable = *(ptr as *const *const usize);
            let set: SetDefault = std::mem::transmute(*vtable.add(SET_DEFAULT_ENDPOINT));
            let id = HSTRING::from(id);
            for role in [eConsole, eMultimedia, eCommunications] {
                set(policy.as_raw(), PCWSTR(id.as_ptr()), role).ok()?;
            }
            Ok(())
        };
        run().map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Read-only against the real audio stack: `cargo test sound -- --nocapture`.
    #[test]
    fn reads_the_default_output() {
        let Some(s) = state(true) else { return }; // no sound card
        assert!((0. ..=1.).contains(&s.volume));
        assert_eq!(s.devices.iter().filter(|d| d.active).count(), 1);
        assert!(s.devices.iter().all(|d| !d.name.is_empty()));
        assert!(s.apps.iter().all(|a| a.name.is_empty() == a.label.is_empty()));
        println!("{} devices, apps: {:?}", s.devices.len(), s.apps.iter().map(|a| &a.label).collect::<Vec<_>>());
    }
}
