//! Where the sound goes: the outputs that are active now, and making another one the default. From v1's
//! `media/volume.rs`. The volume of the default one is `status`'s.
//!
//! - **What blocks**: [`list`] and [`set_default`] ask Windows' audio service: call them on a worker thread. Any
//!   thread will do, with COM initialised on it or not.
//! - **At rest** there is no thread of ours and no polling: Windows calls back.
//! - **Changing the default** has no documented call. [`set_default`] uses `IPolicyConfig`, the interface behind
//!   Windows' own sound settings, declared by hand below.
//!
//! **Which Windows the declaration is right for**: checked on Windows 11 build 26300, by setting each default to the
//! device it already was; moving to another device was not tried. Public declarations of the same interface have the
//! same order and say "Windows 7 and later"; the builds in between were not checked by us. If a Windows drops the
//! interface or gives it another id, asking for it fails and [`set_default`] is false. If one keeps the id and moves
//! the functions, another function would be called with these parameters: it may refuse, or read them as something
//! else and crash the program. Nothing can tell that beforehand.

use crate::status;
use std::sync::OnceLock;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    DEVICE_STATE_ACTIVE, EDataFlow, ERole, IMMDevice, IMMDeviceEnumerator, eCapture, eCommunications, eConsole, eMultimedia, eRender,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree, STGM_READ};
use windows::core::{GUID, HRESULT, HSTRING, IUnknown, IUnknown_Vtbl, PCWSTR, Result, interface};

/// One sound output.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Output {
    /// Windows' own name for it, for [`set_default`]. The same after a restart.
    pub id: String,
    /// As Windows shows it: "Speakers (Contoso Audio)".
    pub name: String,
    /// The one programs play on unless they were told otherwise. None has it when Windows has no default.
    pub is_default: bool,
}

/// The outputs that are active now (plugged in and not disabled), in Windows' order. Empty: there are none, or
/// Windows' audio service doesn't answer. Blocks: 7 to 9 ms with six.
pub fn list() -> Vec<Output> {
    status::enumerator().and_then(|en| read(&en, eRender)).unwrap_or_default()
}

/// The microphones there are, told in the same way. None is opened.
pub fn microphones() -> Vec<Output> {
    status::enumerator().and_then(|en| read(&en, eCapture)).unwrap_or_default()
}

fn read(en: &IMMDeviceEnumerator, way: EDataFlow) -> Result<Vec<Output>> {
    unsafe {
        // No default is no error: the list still counts.
        let default = en.GetDefaultAudioEndpoint(way, eConsole).and_then(|d| id(&d)).unwrap_or_default();
        let all = en.EnumAudioEndpoints(way, DEVICE_STATE_ACTIVE)?;
        let one = |i| -> Result<Output> {
            let d = all.Item(i)?;
            let name = d.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName)?.to_string();
            let id = id(&d)?;
            Ok(Output { is_default: id == default, id, name })
        };
        // One unplugged while it is read is left out.
        Ok((0..all.GetCount()?).filter_map(|i| one(i).ok()).collect())
    }
}

fn id(d: &IMMDevice) -> Result<String> {
    unsafe {
        let p = d.GetId()?;
        let id = p.to_string();
        CoTaskMemFree(Some(p.0 as _));
        Ok(id?)
    }
}

/// Send the sound to output `id` (of [`list`]), for every use Windows tells apart: programs, media and calls. What
/// is playing moves there by itself, unless its program chose an output of its own. False: Windows refused, for all
/// uses or for some; read [`list`] to know where it is. Blocks: some 60 ms (up to
/// 20 for each of the three uses). [`watch`] tells it.
pub fn set_default(id: &str) -> bool {
    status::com();
    let id = HSTRING::from(id);
    unsafe {
        let policy: Result<IPolicyConfig> = CoCreateInstance(&POLICY_CONFIG, None, CLSCTX_INPROC_SERVER);
        let Ok(policy) = policy else { return false };
        let set = |role| policy.set_default_endpoint(PCWSTR(id.as_ptr()), role).is_ok();
        // Not `all`: one that fails must not leave the next ones out.
        [eConsole, eMultimedia, eCommunications].into_iter().fold(true, |ok, role| set(role) && ok)
    }
}

const POLICY_CONFIG: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

/// Only the last one is called. The others hold their places in the table, without their parameters: never
/// call them.
#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    fn get_mix_format(&self) -> HRESULT;
    fn get_device_format(&self) -> HRESULT;
    fn reset_device_format(&self) -> HRESULT;
    fn set_device_format(&self) -> HRESULT;
    fn get_processing_period(&self) -> HRESULT;
    fn set_processing_period(&self) -> HRESULT;
    fn get_share_mode(&self) -> HRESULT;
    fn set_share_mode(&self) -> HRESULT;
    fn get_property_value(&self) -> HRESULT;
    fn set_property_value(&self) -> HRESULT;
    fn set_default_endpoint(&self, id: PCWSTR, role: ERole) -> HRESULT;
}

static CHANGED: OnceLock<fn()> = OnceLock::new();

/// Call `changed` when an output comes, goes or is renamed, and when another one becomes the default: time to read
/// [`list`] again. False if Windows refused, or if it was called before.
///
/// `changed` runs on one of Windows' threads, inside its audio service's callback, or on one of ours that ends right
/// after: it must only post a message. One device plugged in calls it several times, and microphones call it too, so
/// an answer equal to the one before is normal. Takes 11 ms. Any thread may call this, and may end after.
// ponytail: it stays for the life of the process, as `status::watch`; an `unwatch` when something needs one.
pub fn watch(changed: fn()) -> bool {
    CHANGED.set(changed).is_ok() && status::watch_sound().is_ok()
}

/// `status` hears Windows' audio devices for both.
pub(crate) fn tell() {
    crate::talk::again();
    crate::ear::again();
    crate::live::again();
    if let Some(changed) = CHANGED.get() {
        changed();
    }
}
