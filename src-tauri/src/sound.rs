//! The sound widget: output volume, microphone mute, output device and per-app volumes (WASAPI).
use serde::Serialize;
use std::ffi::c_void;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{CloseHandle, S_OK};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::{GUID, HRESULT, HSTRING, IUnknown, Interface, PCWSTR, PWSTR, Result};

#[derive(Serialize)]
pub struct Sound {
    volume: f32,
    muted: bool,
    /// None = no microphone.
    mic_muted: Option<bool>,
    /// Only filled when asked for the details (the popover is open).
    devices: Vec<Device>,
    apps: Vec<App>,
}

#[derive(Serialize)]
pub struct Device {
    id: String,
    name: String,
    active: bool,
}

#[derive(Serialize)]
pub struct App {
    /// Exe name without ".exe"; "" = Windows' system sounds.
    name: String,
    /// Exe path, for its icon.
    path: String,
    volume: f32,
    muted: bool,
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

#[tauri::command]
pub async fn sound_state(details: bool) -> Option<Sound> {
    unsafe {
        let out = endpoint(eRender).ok()?;
        let mut apps: Vec<App> = Vec::new();
        if details {
            // An app may own several sessions: one row each.
            for (path, v) in sessions().unwrap_or_default() {
                let name = stem(&path);
                if apps.iter().all(|a| a.name != name) {
                    let volume = v.GetMasterVolume().unwrap_or(1.);
                    apps.push(App { name, path, volume, muted: v.GetMute().is_ok_and(|m| m.as_bool()) });
                }
            }
            apps.sort_by_key(|a| a.name.to_lowercase());
        }
        Some(Sound {
            volume: out.GetMasterVolumeLevelScalar().ok()?,
            muted: out.GetMute().ok()?.as_bool(),
            mic_muted: endpoint(eCapture).and_then(|m| m.GetMute()).ok().map(|m| m.as_bool()),
            devices: if details { devices().unwrap_or_default() } else { Vec::new() },
            apps,
        })
    }
}

/// Change the volume and/or mute of "output", "mic", or (with `app`) every session of an app.
#[tauri::command]
pub async fn sound_set(target: String, app: Option<String>, volume: Option<f32>, muted: Option<bool>) {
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
        } else if let Ok(e) = endpoint(if target == "mic" { eCapture } else { eRender }) {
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
#[tauri::command]
pub async fn sound_output(id: String) -> std::result::Result<(), String> {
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
        let Some(s) = tauri::async_runtime::block_on(sound_state(true)) else { return }; // no sound card
        assert!((0. ..=1.).contains(&s.volume));
        assert_eq!(s.devices.iter().filter(|d| d.active).count(), 1);
        assert!(s.devices.iter().all(|d| !d.name.is_empty()));
        println!("{} devices, apps: {:?}", s.devices.len(), s.apps.iter().map(|a| &a.name).collect::<Vec<_>>());
    }
}
