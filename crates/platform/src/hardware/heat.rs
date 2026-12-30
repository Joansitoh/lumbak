//! How hot the graphics card and the disks are, as they say it themselves: no administrator's rights, no driver.
//!
//! Not the processor: Windows tells a normal program nothing of it. What it has are the board's "thermal zones"
//! (ACPI), which don't say what they are of, and on many PCs answer the same number for ever (17 °C on the owner's).
//!
//! Nothing here starts by itself. A disk may take its time to answer: ask it from a thread that can wait.

use lumbak_core::load::Heat;
use std::ffi::c_void;
use std::mem::offset_of;
use windows::Wdk::Graphics::Direct3D::{
    D3DKMT_ADAPTER_PERFDATA, D3DKMT_ADAPTER_PERFDATACAPS, D3DKMT_CLOSEADAPTER, D3DKMT_OPENADAPTERFROMLUID, D3DKMTCloseAdapter,
    D3DKMTOpenAdapterFromLuid, KMTQAITYPE_ADAPTERPERFDATA, KMTQAITYPE_ADAPTERPERFDATA_CAPS,
};
use windows::Win32::Foundation::{CloseHandle, HANDLE, LUID};
use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Ioctl::{
    DEVICE_SEEK_PENALTY_DESCRIPTOR, IOCTL_STORAGE_QUERY_PROPERTY, NVMeDataTypeIdentify, NVMeDataTypeLogPage, PropertyStandardQuery,
    ProtocolTypeNvme, STORAGE_PROPERTY_ID, STORAGE_PROPERTY_QUERY, STORAGE_PROTOCOL_NVME_DATA_TYPE, STORAGE_PROTOCOL_SPECIFIC_DATA,
    STORAGE_TEMPERATURE_DATA_DESCRIPTOR, STORAGE_TEMPERATURE_INFO, StorageAdapterProtocolSpecificProperty,
    StorageDeviceSeekPenaltyProperty, StorageDeviceTemperatureProperty,
};
use windows::Win32::System::Power::GetDevicePowerState;
use windows::core::{BOOL, HSTRING};

/// The card's main sensor, and from where on it slows itself down (or, if it doesn't say, the most it stands).
/// None: a driver that doesn't tell, or a Windows older than 1803.
pub(crate) fn card(luid: LUID) -> Option<Heat> {
    let mut open = D3DKMT_OPENADAPTERFROMLUID { AdapterLuid: luid, ..Default::default() };
    unsafe { D3DKMTOpenAdapterFromLuid(&mut open) }.ok().ok()?;
    let (mut now, mut most) = (D3DKMT_ADAPTER_PERFDATA::default(), D3DKMT_ADAPTER_PERFDATACAPS::default());
    let told = crate::load::ask(open.hAdapter, KMTQAITYPE_ADAPTERPERFDATA, &mut now);
    _ = crate::load::ask(open.hAdapter, KMTQAITYPE_ADAPTERPERFDATA_CAPS, &mut most);
    _ = unsafe { D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: open.hAdapter }) };
    // (Tenths of a degree, all three.)
    let degrees = |tenths: u32| (tenths as f32 / 10.0).round() as i32;
    if told { Heat::told(degrees(now.Temperature), [most.TemperatureWarning, most.TemperatureMax].map(degrees)) } else { None }
}

/// The disk that drive is on. None: it doesn't tell, it sleeps, or it spins.
///
/// A disk that spins is never asked. Windows says of one that it put to sleep, but not of one that stopped by
/// itself, and the question may start it again.
pub fn disk(letter: char) -> Option<Heat> {
    // With no rights to read nor write, anybody may: the question goes to the disk under the drive.
    let path = HSTRING::from(format!(r"\\.\{letter}:"));
    let share = FILE_SHARE_READ | FILE_SHARE_WRITE;
    let drive = Handle(unsafe { CreateFileW(&path, 0, share, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None) }.ok()?);
    let mut awake = BOOL(0);
    if !unsafe { GetDevicePowerState(drive.0, &mut awake) }.as_bool() || !awake.as_bool() {
        return None;
    }
    let mut spins = DEVICE_SEEK_PENALTY_DESCRIPTOR::default();
    let known = drive.ask(StorageDeviceSeekPenaltyProperty, &mut spins)? >= size_of_val(&spins);
    if !known || spins.IncursSeekPenalty {
        return None;
    }
    drive.nvme().or_else(|| drive.sensor())
}

struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        _ = unsafe { CloseHandle(self.0) };
    }
}

impl Handle {
    /// An NVMe disk's own health log, and the limits it was made with. First, for some of them fail at the question that
    /// is for all (the owner's, after 13 ms); the others refuse this one at once.
    fn nvme(&self) -> Option<Heat> {
        // Kelvin, two bytes: where the log and the description of the disk have them. (0: it doesn't say.)
        let degrees = |bytes: &[u8], at: usize| i32::from(u16::from_le_bytes([bytes[at], bytes[at + 1]])) - 273;
        let log = self.page::<512>(NVMeDataTypeLogPage, 2)?;
        let limits = self.page::<4096>(NVMeDataTypeIdentify, 1).map_or([0; 2], |disk| [266, 268].map(|at| degrees(&disk, at)));
        Heat::told(degrees(&log, 1), limits)
    }

    fn page<const N: usize>(&self, kind: STORAGE_PROTOCOL_NVME_DATA_TYPE, page: u32) -> Option<[u8; N]> {
        // The question, and in its place the answer: there the first two are its version and its size.
        #[repr(C)]
        struct Page<const N: usize> {
            what: i32,
            how: i32,
            of: STORAGE_PROTOCOL_SPECIFIC_DATA,
            data: [u8; N],
        }
        let after = size_of::<STORAGE_PROTOCOL_SPECIFIC_DATA>() as u32;
        let of = STORAGE_PROTOCOL_SPECIFIC_DATA {
            ProtocolType: ProtocolTypeNvme,
            DataType: kind.0 as u32,
            ProtocolDataRequestValue: page,
            ProtocolDataOffset: after,
            ProtocolDataLength: N as u32,
            ..Default::default()
        };
        let mut page = Page { what: StorageAdapterProtocolSpecificProperty.0, how: PropertyStandardQuery.0, of, data: [0; N] };
        let (size, at) = (size_of_val(&page), &raw mut page);
        let wrote = self.control(at.cast_const().cast(), size, at.cast(), size)?;
        (wrote >= size && page.of.ProtocolDataOffset == after && page.of.ProtocolDataLength as usize >= N).then_some(page.data)
    }

    /// What Windows asks of any disk.
    fn sensor(&self) -> Option<Heat> {
        // (One with several sensors tells them all: the first is the whole disk's.)
        #[repr(C)]
        #[derive(Default)]
        struct Told {
            head: STORAGE_TEMPERATURE_DATA_DESCRIPTOR,
            more: [STORAGE_TEMPERATURE_INFO; 15],
        }
        let mut told = Told::default();
        let size = self.ask(StorageDeviceTemperatureProperty, &mut told)?;
        let first = offset_of!(STORAGE_TEMPERATURE_DATA_DESCRIPTOR, TemperatureInfo) + size_of::<STORAGE_TEMPERATURE_INFO>();
        if size < first || told.head.InfoCount == 0 {
            return None;
        }
        Heat::told(told.head.TemperatureInfo[0].Temperature.into(), [told.head.WarningTemperature, told.head.CriticalTemperature].map(i32::from))
    }

    /// How many bytes of `answer` were written.
    fn ask<T>(&self, what: STORAGE_PROPERTY_ID, answer: &mut T) -> Option<usize> {
        let query = STORAGE_PROPERTY_QUERY { PropertyId: what, QueryType: PropertyStandardQuery, ..Default::default() };
        self.control((&raw const query).cast(), size_of_val(&query), (&raw mut *answer).cast(), size_of::<T>())
    }

    /// Each is as many bytes long as is said, and both may be the same ones.
    fn control(&self, query: *const c_void, size: usize, answer: *mut c_void, room: usize) -> Option<usize> {
        let mut wrote = 0;
        unsafe { DeviceIoControl(self.0, IOCTL_STORAGE_QUERY_PROPERTY, Some(query), size as u32, Some(answer), room as u32, Some(&mut wrote), None) }.ok()?;
        Some(wrote as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    use windows::Win32::System::Threading::GetCurrentThread;
    use windows::Win32::System::WindowsProgramming::QueryThreadCycleTime;

    /// What this PC's sensors say and what asking costs: `cargo test -p lumbak-platform heat -- --ignored --nocapture`.
    #[test]
    #[ignore = "reads the hardware"]
    fn what_this_pc_says() {
        let cost = |ask: &dyn Fn() -> Option<Heat>| {
            let cycles = || {
                let mut now = 0;
                _ = unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut now) };
                now
            };
            let mut took: Vec<_> = (0..10).map(|_| {
                std::thread::sleep(Duration::from_millis(500)); // (in a row a card answers what it said before)
                let (at, spent) = (Instant::now(), cycles());
                ask();
                (at.elapsed(), cycles() - spent)
            }).collect();
            took.sort();
            println!("{:?}: {:.0?} at worst, {:.0?} and {} kcycles in the middle", ask(), took[9].0, took[5].0, took[5].1 / 1000);
        };
        let graphics = crate::load::Graphics::new(false);
        cost(&|| graphics.heat());
        crate::load::fixed_drives().for_each(|letter| cost(&|| disk(letter)));
    }
}
