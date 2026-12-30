//! How busy the PC is: processor, memory, graphics card, network, the space on its disks, and which programs
//! use it most. From v1's `sources/system.rs`, read by cheaper ways.
//!
//! Nothing here starts by itself: no thread, no timer. Whoever shows a number asks for it, and only while it
//! is on screen. Rates are what happened since the [`Reader`]'s last read (or its `new`), so drop the reader when
//! what shows it goes away: kept, its next read is the average of all the time nobody looked.
//!
//! What a read costs on the owner's PC is in [`Reader`]. Two obvious ways are not used because of their price there:
//! PDH, the usual door to Windows' counters, takes 1.3-1.7 s and 5-6 thousand Mcycles to open its first query
//! (what is under it, Perflib, gives the same counters without that); and `D3DKMTQueryStatistics` of a card's engine
//! asks the driver for its clocks on the way: 0.75 ms per engine, and a card has 15.

use lumbak_core::line_up::LineUp;
use lumbak_core::load::Heat;
use std::collections::HashMap;
use std::time::Instant;
use windows::Wdk::Graphics::Direct3D::{
    D3DKMT_ADAPTERINFO, D3DKMT_CLOSEADAPTER, D3DKMT_ENUMADAPTERS2, D3DKMT_QUERYADAPTERINFO, D3DKMT_QUERYSTATISTICS,
    D3DKMT_QUERYSTATISTICS_ADAPTER, D3DKMT_QUERYSTATISTICS_RESULT, D3DKMT_QUERYSTATISTICS_SEGMENT, D3DKMT_QUERYSTATISTICS_TYPE,
    D3DKMT_SEGMENTSIZEINFO, D3DKMTCloseAdapter, D3DKMTEnumAdapters2, D3DKMTQueryAdapterInfo, D3DKMTQueryStatistics,
    KMTQAITYPE_ADAPTERTYPE, KMTQAITYPE_GETSEGMENTSIZE, KMTQUERYADAPTERINFOTYPE,
};
use windows::Wdk::System::SystemInformation::{NtQuerySystemInformation, SYSTEM_INFORMATION_CLASS};
use windows::Win32::Foundation::{
    ERROR_NOT_ENOUGH_MEMORY, ERROR_SUCCESS, FILETIME, HANDLE, LUID, STATUS_INFO_LENGTH_MISMATCH, UNICODE_STRING,
};
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfEntry2, GetIfTable2, MIB_IF_ROW2};
use windows::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW, QueryDosDeviceW,
};
use windows::Win32::System::Performance::{
    PERF_COUNTER_HEADER, PERF_COUNTER_IDENTIFIER, PERF_DATA_HEADER, PERF_MULTIPLE_INSTANCES, PerfAddCounters,
    PerfCloseQueryHandle, PerfOpenQueryHandle, PerfQueryCounterData,
};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::System::WindowsProgramming::SYSTEM_PROCESS_INFORMATION;
use windows::core::{GUID, HSTRING, PWSTR};

/// One sample.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Load {
    /// 0 to 1, of all the processors together, since the read before.
    pub cpu: f32,
    /// Used and total bytes.
    pub memory: (u64, u64),
    /// 0 to 1, since the read before: the card's busiest engine, as Task Manager counts it. None: no card, a
    /// Windows without these counters, or the first read after the card or its driver changed.
    pub gpu: Option<f32>,
    /// Used and total bytes of the card's own memory. None: no card, or one that has none of its own.
    pub gpu_memory: Option<(u64, u64)>,
    /// Bytes per second since the read before, all the PC's network adapters together.
    pub down: u64,
    pub up: u64,
}

/// What a read needs from the one before. Can be made on one thread and used on another.
///
/// Release build on the owner's PC: the process's first `new` 20 ms and 75 Mcycles (later ones 1 ms and 4), so not
/// on the thread that draws; a `read` 0.3 ms, 1 ms at worst, and 0.9 Mcycles/s in all at one every 2 s (more than in
/// a row: the processor's caches are cold each time). Most of that is the card's engines, of which Windows lists
/// one for every process that draws.
pub struct Reader {
    cpu: Times,
    graphics: Graphics,
    network: Network,
}

impl Default for Reader {
    fn default() -> Self {
        Reader::new()
    }
}

impl Reader {
    /// Takes the first counts, so that the first `read` has something to compare with.
    pub fn new() -> Reader {
        Reader { cpu: times(), graphics: Graphics::new(true), network: Network::new() }
    }

    /// The numbers now. Reads closer than ~100 ms are rough: Windows adds up processor time in steps of 16 ms.
    pub fn read(&mut self) -> Load {
        let cpu = times();
        let busy = busy(self.cpu, cpu);
        self.cpu = cpu;

        let memory = memory();
        let (gpu, gpu_memory) = self.graphics.read();
        let (down, up) = self.network.read().unwrap_or_default();
        Load { cpu: busy, memory, gpu, gpu_memory, down, up }
    }
}

/// Only the processor and the memory: two calls to Windows, a few microseconds. For numbers that are always on
/// screen. The card's and the network's go beside it, if shown: [`Graphics`], [`Network`].
pub struct Glance {
    cpu: Times,
}

impl Default for Glance {
    fn default() -> Self {
        Glance::new()
    }
}

impl Glance {
    pub fn new() -> Glance {
        Glance { cpu: times() }
    }

    /// The processor, 0 to 1, since the read before (or `new`); and the memory, used and total bytes.
    pub fn read(&mut self) -> (f32, (u64, u64)) {
        let now = times();
        let cpu = busy(self.cpu, now);
        self.cpu = now;
        (cpu, memory())
    }
}

/// Only the graphics card, for whoever shows it beside a [`Glance`]: see [`Load::gpu`] and [`Load::gpu_memory`].
pub struct Graphics {
    at: Instant,
    card: Option<Card>,
    /// None too if only its memory is wanted: that takes a few µs, and the engines are the dear part.
    engines: Option<Engines>,
}

impl Graphics {
    /// `busy`: how busy it is will be asked too. (Its first counts are taken now.)
    pub fn new(busy: bool) -> Graphics {
        let mut engines = busy.then(Engines::open).flatten();
        let card = card();
        if let (Some(e), Some(c)) = (&mut engines, &card) {
            e.busiest(c, 0.);
        }
        Graphics { at: Instant::now(), card, engines }
    }

    /// How busy it has been since the read before, and its memory.
    pub fn read(&mut self) -> (Option<f32>, Option<(u64, u64)>) {
        let secs = self.at.elapsed().as_secs_f64();
        self.at = Instant::now();
        // A driver that restarts or is updated comes back as another card: the old one stops answering.
        let mut used = self.card.as_ref().and_then(Card::used);
        if used.is_none() {
            self.card = card();
            used = self.card.as_ref().and_then(Card::used);
            self.engines.iter_mut().for_each(|e| e.before = None);
        }
        let card = self.card.as_ref();
        let busy = self.engines.as_mut().zip(card).and_then(|(e, c)| e.busiest(c, secs));
        (busy, used.zip(card.map(|c| c.total)).filter(|m| m.1 > 0))
    }

    /// How hot it is: the card the percentages are of, and no other.
    pub fn heat(&self) -> Option<Heat> {
        self.card.as_ref().and_then(|card| crate::heat::card(card.luid))
    }
}

/// Only the network, for whoever shows it beside a [`Glance`].
pub struct Network {
    at: Instant,
    nics: Vec<Nic>,
    /// Reads until the adapters are listed again.
    relist: u32,
}

/// Listing the network adapters costs more than all the rest of a [`Reader`]'s read, asking one for its bytes very little.
/// So a new adapter (a dock, a phone) is seen some reads late: 30 s at one every 2 s.
// ponytail: Windows tells when one arrives (`NotifyIpInterfaceChange`, on a thread of its pool); use it if 30 s is late.
const RELIST: u32 = 15;

impl Default for Network {
    fn default() -> Self {
        Network::new()
    }
}

impl Network {
    /// Takes the first counts.
    pub fn new() -> Network {
        Network { at: Instant::now(), nics: nics(), relist: RELIST }
    }

    /// Bytes per second down and up since the read before (or `new`), all the PC's adapters together. None: it has none.
    pub fn read(&mut self) -> Option<(u64, u64)> {
        let secs = self.at.elapsed().as_secs_f64();
        self.at = Instant::now();
        self.relist -= 1;
        let now = if self.relist == 0 { None } else { self.nics.iter().map(|n| nic(n.luid)).collect() };
        let now = now.unwrap_or_else(|| {
            self.relist = RELIST;
            nics()
        });
        let (down, up) = moved(&self.nics, &now);
        self.nics = now;
        (!self.nics.is_empty()).then(|| (rate(down, secs), rate(up, secs)))
    }
}

/// Used and total bytes.
fn memory() -> (u64, u64) {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    _ = unsafe { GlobalMemoryStatusEx(&mut m) };
    (m.ullTotalPhys.saturating_sub(m.ullAvailPhys), m.ullTotalPhys)
}

fn rate(moved: u64, secs: f64) -> u64 {
    if secs > 0. { (moved as f64 / secs) as u64 } else { 0 }
}

// ---- Processor

/// Time since the PC started, in 100 ns, all processors added up.
#[derive(Clone, Copy, Default)]
struct Times {
    idle: u64,
    total: u64,
}

// ponytail: past 64 processors Windows may count only the group this thread runs in.
fn times() -> Times {
    let (mut idle, mut kernel, mut user) = Default::default();
    _ = unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) };
    let ticks = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
    // Kernel time includes idle.
    Times { idle: ticks(idle), total: ticks(kernel) + ticks(user) }
}

fn busy(before: Times, now: Times) -> f32 {
    let total = now.total.saturating_sub(before.total);
    let idle = now.idle.saturating_sub(before.idle).min(total);
    if total == 0 { 0. } else { ((total - idle) as f64 / total as f64) as f32 }
}

// ---- Graphics card
//
// Everything here asks Windows' own graphics kernel (what Task Manager reads). No Direct3D device, no DXGI: a
// device would load the card's driver into this process, tens of MB and a dozen threads.

struct Card {
    luid: LUID,
    /// How the counters' names say it: `luid_0x00000000_0x0000F8BE_`, in UTF-16.
    name: Vec<u8>,
    /// The segments of memory that are its own (the others are the PC's, seen through it).
    own: Vec<u32>,
    total: u64,
}

/// The card with the most memory of its own (the big one on laptops with two).
fn card() -> Option<Card> {
    // ponytail: 32 adapters; with more, Windows refuses and there is no card.
    let mut list = [D3DKMT_ADAPTERINFO::default(); 32];
    let mut e = D3DKMT_ENUMADAPTERS2 { NumAdapters: list.len() as u32, pAdapters: list.as_mut_ptr() };
    if unsafe { D3DKMTEnumAdapters2(&mut e) }.is_err() {
        return None;
    }
    let look = |a: &D3DKMT_ADAPTERINFO| {
        let mut kind = 0u32;
        let mut size = D3DKMT_SEGMENTSIZEINFO::default();
        let known = ask(a.hAdapter, KMTQAITYPE_ADAPTERTYPE, &mut kind) && ask(a.hAdapter, KMTQAITYPE_GETSEGMENTSIZE, &mut size);
        _ = unsafe { D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: a.hAdapter }) };
        // Bit 0: it can draw (a virtual screen's cannot). Bit 2: it is software (Windows' "Basic Render").
        (known && kind & 0b101 == 1).then_some((a.AdapterLuid, size.DedicatedVideoMemorySize))
    };
    // All of them, before choosing: `look` also gives back the handle Windows opened.
    let cards: Vec<_> = list[..e.NumAdapters as usize].iter().filter_map(look).collect();
    let (luid, total) = cards.into_iter().max_by_key(|c| c.1)?;
    let segments = unsafe { statistics(luid, D3DKMT_QUERYSTATISTICS_ADAPTER, 0)?.AdapterInformation.NbSegments };
    let own = |&s: &u32| {
        statistics(luid, D3DKMT_QUERYSTATISTICS_SEGMENT, s).is_some_and(|r| unsafe { r.SegmentInformation.Aperture } == 0)
    };
    let name = utf16(&format!("luid_0x{:08x}_0x{:08x}_", luid.HighPart, luid.LowPart));
    Some(Card { luid, name, own: (0..segments).filter(own).collect(), total })
}

pub(crate) fn ask<T>(adapter: u32, what: KMTQUERYADAPTERINFOTYPE, answer: &mut T) -> bool {
    let mut q = D3DKMT_QUERYADAPTERINFO {
        hAdapter: adapter,
        Type: what,
        pPrivateDriverData: (&raw mut *answer).cast(),
        PrivateDriverDataSize: size_of::<T>() as u32,
    };
    unsafe { D3DKMTQueryAdapterInfo(&mut q) }.is_ok()
}

fn statistics(luid: LUID, what: D3DKMT_QUERYSTATISTICS_TYPE, id: u32) -> Option<D3DKMT_QUERYSTATISTICS_RESULT> {
    let mut q = D3DKMT_QUERYSTATISTICS { Type: what, AdapterLuid: luid, ..Default::default() };
    q.Anonymous.QuerySegment.SegmentId = id;
    // `const` in its signature, but the answer is written there.
    unsafe { D3DKMTQueryStatistics((&raw mut q).cast_const()) }.is_ok().then_some(q.QueryResult)
}

impl Card {
    /// Bytes of its own memory in use. None: this card is no more.
    fn used(&self) -> Option<u64> {
        let resident = |r: D3DKMT_QUERYSTATISTICS_RESULT| unsafe { r.SegmentInformation.BytesResident };
        if self.own.is_empty() {
            // Nothing to add up, but still ask: is it there?
            return statistics(self.luid, D3DKMT_QUERYSTATISTICS_ADAPTER, 0).map(|_| 0);
        }
        self.own.iter().map(|&s| statistics(self.luid, D3DKMT_QUERYSTATISTICS_SEGMENT, s).map(resident)).sum()
    }
}

/// Windows' "GPU Engine" counters: how long each engine of each card has run for each process. (All of them are
/// asked for, though most are thrown away: a filter by name, only this card's or only its first engine, costs
/// Windows a third more. And one engine's own clock, asked of the card, costs twice what all of these do.)
struct Engines {
    query: HANDLE,
    data: Vec<u64>,
    /// Each counter's running time (100 ns) at the read before; those at 0 left out.
    before: Option<HashMap<u32, u64>>,
}

/// It is a kernel object's handle, which belongs to no thread.
unsafe impl Send for Engines {}

impl Drop for Engines {
    fn drop(&mut self) {
        unsafe { PerfCloseQueryHandle(self.query) };
    }
}

impl Engines {
    fn open() -> Option<Engines> {
        #[repr(C)]
        struct Ask {
            id: PERF_COUNTER_IDENTIFIER,
            instance: [u16; 4],
        }
        let mut ask = Ask {
            id: PERF_COUNTER_IDENTIFIER {
                CounterSetGuid: GUID::from_u128(0x978c167d_4764_4d9c_9824_14747351dc81), // "GPU Engine"
                Size: size_of::<Ask>() as u32,
                CounterId: 1, // "Running Time"
                InstanceId: u32::MAX,
                ..Default::default()
            },
            instance: [b'*' as u16, 0, 0, 0],
        };
        let mut query = HANDLE::default();
        if unsafe { PerfOpenQueryHandle(None, &mut query) } != ERROR_SUCCESS.0 {
            return None;
        }
        let engines = Engines { query, data: vec![0; 16 << 10], before: None };
        let added = unsafe { PerfAddCounters(query, (&raw mut ask).cast(), size_of::<Ask>() as u32) };
        // `Status` is the answer for this counter: a Windows without it says so there.
        (added == ERROR_SUCCESS.0 && ask.id.Status == ERROR_SUCCESS.0).then_some(engines)
    }

    /// How busy (0 to 1) the card's busiest engine has been for the `secs` since the call before.
    fn busiest(&mut self, card: &Card, secs: f64) -> Option<f32> {
        loop {
            let (size, mut needed) = (size_of_val(&self.data[..]) as u32, 0);
            match unsafe { PerfQueryCounterData(self.query, Some(self.data.as_mut_ptr().cast()), size, &mut needed) } {
                0 => break,
                e if e == ERROR_NOT_ENOUGH_MEMORY.0 && needed > size => self.data.resize(needed as usize / 8 + 512, 0),
                _ => {
                    self.before = None;
                    return None;
                }
            }
        }
        let (now, most) = add_up(bytes(&self.data), &card.name, self.before.as_ref());
        let had = self.before.replace(now).is_some();
        (had && secs > 0.).then(|| (most as f64 / 1e7 / secs).min(1.) as f32)
    }
}

/// Task Manager's way: per engine, add up every process; the busiest engine wins. Gives the running times to
/// compare with next time, and the most any engine ran since `before`.
fn add_up(data: &[u8], card: &[u8], before: Option<&HashMap<u32, u64>>) -> (HashMap<u32, u64>, u64) {
    let mut now = HashMap::new();
    let mut engines: Vec<(&[u8], u64)> = vec![];
    each_counter(data, |id, name, ran| {
        // Most are at 0 (every process has one per engine): out before looking at their names, the dear part.
        if ran == 0 {
            return;
        }
        let Some(engine) = engine(name, card) else { return };
        now.insert(id, ran);
        // One not there before was at 0 or is new since: all of its time is recent.
        let since = ran.saturating_sub(before.and_then(|b| b.get(&id)).copied().unwrap_or(0));
        match engines.iter_mut().find(|e| e.0 == engine) {
            Some(e) => e.1 += since,
            None => engines.push((engine, since)),
        }
    });
    (now, engines.iter().map(|e| e.1).max().unwrap_or(0))
}

/// The engine's part of a counter's name (`phys_0_eng_3_engtype_VideoDecode`), if it is one of `card`'s:
/// they are called `pid_1234_luid_0x00000000_0x0000F8BE_phys_0_eng_3_engtype_VideoDecode`.
fn engine<'a>(name: &'a [u8], card: &[u8]) -> Option<&'a [u8]> {
    let at = name.windows(card.len()).position(|w| w.eq_ignore_ascii_case(card))? + card.len();
    // The name ends in a 0, and what follows it is anything.
    let end = (at..name.len() - 1).step_by(2).find(|&i| name[i..i + 2] == [0, 0]).unwrap_or(name.len());
    Some(&name[at..end])
}

/// Goes over the answer to a query for one 8-byte counter of every instance: `(id, name in UTF-16 and what
/// follows it, value)`. The block is a header, the counter's header, how many there are, and for each: its size, id, name, size and value.
/// Stops at the first thing that doesn't fit.
fn each_counter<'a>(data: &'a [u8], mut f: impl FnMut(u32, &'a [u8], u64)) {
    let u32_at = |at: usize| Some(u32::from_ne_bytes(data.get(at..at + 4)?.try_into().ok()?));
    let mut go = || {
        let mut at = size_of::<PERF_DATA_HEADER>();
        if u32_at(4)? == 0 || u32_at(at)? != 0 || u32_at(at + 4)? != PERF_MULTIPLE_INSTANCES.0 as u32 {
            return None; // no answer, or a refusal
        }
        at += size_of::<PERF_COUNTER_HEADER>();
        let count = u32_at(at + 4)?;
        at += 8;
        for _ in 0..count {
            let (size, id) = (u32_at(at)? as usize, u32_at(at + 4)?);
            let name = data.get(at + 8..at + size)?;
            at += size;
            let value = data.get(at + 8..at + 16)?;
            f(id, name, u64::from_ne_bytes(value.try_into().ok()?));
            at += u32_at(at + 4)?.max(8) as usize;
        }
        Some(())
    };
    go();
}

fn utf16(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(u16::to_ne_bytes).collect()
}

fn bytes(data: &[u64]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(data.as_ptr().cast(), size_of_val(data)) }
}

// ---- Network

/// A network adapter and the bytes it has moved since it came up.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Nic {
    luid: u64,
    down: u64,
    up: u64,
}

impl Nic {
    fn of(row: &MIB_IF_ROW2) -> Nic {
        Nic { luid: unsafe { row.InterfaceLuid.Value }, down: row.InOctets, up: row.OutOctets }
    }
}

/// The PC's real adapters. Not all Windows lists: a VPN's, a virtual machine's and each filter over an adapter are
/// there too, with the same bytes counted again.
fn nics() -> Vec<Nic> {
    let mut table = std::ptr::null_mut();
    unsafe {
        if GetIfTable2(&mut table).is_err() {
            return vec![];
        }
        let rows = std::slice::from_raw_parts((&raw const (*table).Table).cast::<MIB_IF_ROW2>(), (*table).NumEntries as usize);
        // Bit 0: hardware. Those with no cable too: it may be plugged in before the next listing.
        let real = rows.iter().filter(|r| r.InterfaceAndOperStatusFlags._bitfield & 1 == 1).map(Nic::of).collect();
        FreeMibTable(table.cast());
        real
    }
}

/// None: it is gone.
fn nic(luid: u64) -> Option<Nic> {
    let mut row = MIB_IF_ROW2::default();
    row.InterfaceLuid.Value = luid;
    unsafe { GetIfEntry2(&mut row) }.is_ok().then(|| Nic::of(&row))
}

/// Bytes down and up between two readings, adapter by adapter: one that just arrived brings a count of its own,
/// which is no traffic of now, and one that restarts goes back to 0.
fn moved(before: &[Nic], now: &[Nic]) -> (u64, u64) {
    now.iter().filter_map(|n| Some((n, before.iter().find(|b| b.luid == n.luid)?))).fold((0, 0), |sum, (n, b)| {
        (sum.0 + n.down.saturating_sub(b.down), sum.1 + n.up.saturating_sub(b.up))
    })
}

// ---- Disks

#[derive(Clone, PartialEq, Debug)]
pub struct Disk {
    /// "C:".
    pub name: String,
    /// What the user called it. Often empty: Explorer then says "Local Disk".
    pub label: String,
    pub free: u64,
    pub total: u64,
}

/// The space on every fixed drive (not CDs, network drives or card readers). A disk that sleeps may be woken, which
/// takes seconds: call it from a worker thread.
pub fn disks() -> Vec<Disk> {
    let disk = |letter: char| {
        let (free, total) = space(letter)?;
        let mut label = [0u16; 261];
        _ = unsafe { GetVolumeInformationW(&root(letter), Some(&mut label), None, None, None, None) };
        Some(Disk { name: format!("{letter}:"), label: until_nul(&label), free, total })
    };
    fixed_drives().filter_map(disk).collect()
}

/// Free and total bytes of a drive, one call. None: it is gone, or locked. May take seconds too, as [`disks`].
pub fn space(letter: char) -> Option<(u64, u64)> {
    let (mut free, mut total) = (0, 0);
    unsafe { GetDiskFreeSpaceExW(&root(letter), None, Some(&mut total), Some(&mut free)) }.ok()?;
    Some((free, total))
}

/// The letter of the drive Windows is on.
pub fn system_drive() -> char {
    std::env::var("SystemDrive").ok().and_then(|d| d.chars().next()).unwrap_or('C')
}

/// The letters of the fixed drives, in order.
pub fn fixed_drives() -> impl Iterator<Item = char> {
    fixed(unsafe { GetLogicalDrives() }, |letter| unsafe { GetDriveTypeW(&root(letter)) })
}

/// Of the drives in `mask`, those whose `kind` is fixed.
fn fixed(mask: u32, kind: impl Fn(char) -> u32) -> impl Iterator<Item = char> {
    const DRIVE_FIXED: u32 = 3;
    letters(mask).filter(move |letter| kind(*letter) == DRIVE_FIXED)
}

fn root(letter: char) -> HSTRING {
    format!("{letter}:\\").into()
}

/// 'A' to 'Z', those in `mask` (Windows' own: a bit for each).
fn letters(mask: u32) -> impl Iterator<Item = char> {
    ('A'..='Z').enumerate().filter(move |(i, _)| mask & (1 << i) != 0).map(|(_, letter)| letter)
}

fn until_nul(s: &[u16]) -> String {
    String::from_utf16_lossy(s.split(|&c| c == 0).next().unwrap_or_default())
}

// ---- Programs

/// A program and all its processes together (a browser has dozens).
#[derive(Clone, PartialEq, Debug)]
pub struct Busy {
    /// Its file's name, without ".exe".
    pub name: String,
    /// Its exe's path, for its icon. Empty for Windows' own that have no file ("System").
    pub app: String,
    /// 0 to 1, of all the processors together, since the call before.
    pub cpu: f32,
    /// Bytes only it uses: Task Manager's "Memory".
    pub memory: u64,
}

/// What [`busiest`] needs from the call before. `default()` when its panel opens; dropped when it closes (it
/// holds about 1 MB).
#[derive(Default)]
pub struct Since {
    times: Times,
    /// Processor time of each process, by its id and when it started: Windows uses ids again.
    ran: HashMap<(usize, i64), u64>,
    data: Vec<u64>,
}

/// The `n` programs that use the most memory, or processor since the call before with the same `since`. The first
/// call has nothing to compare with: every `cpu` is 0 and the order is by memory.
///
/// Far dearer than a [`Reader::read`]: only while its panel is open.
pub fn busiest(by_memory: bool, n: usize, since: &mut Since) -> Vec<Busy> {
    let now = times();
    let first = since.ran.is_empty();
    let all = now.total.saturating_sub(since.times.total);
    let mut ran = HashMap::new();
    let mut programs: HashMap<String, Program> = HashMap::new();
    for p in processes(&mut since.data) {
        // Windows keeps other programs' memory squeezed in this one: gigabytes, and not a program.
        if p.name == "Memory Compression" {
            continue;
        }
        let key = (p.pid, p.started);
        let recent = if first { 0 } else { p.ran.saturating_sub(since.ran.get(&key).copied().unwrap_or(0)) };
        ran.insert(key, p.ran);
        let g = programs.entry(p.name.to_lowercase()).or_default();
        g.ran += recent;
        g.memory += p.memory;
        if g.name.is_empty() || p.memory > g.biggest.1 {
            (g.name, g.biggest) = (p.name, (p.pid, p.memory));
        }
    }
    (since.times, since.ran) = (now, ran);

    let mut list: Vec<Program> = programs.into_values().collect();
    list.line_up_by_key(|p| std::cmp::Reverse(if by_memory { (p.memory, p.ran) } else { (p.ran, p.memory) }));
    list.truncate(n);
    let drives = if list.is_empty() { vec![] } else { drives() };
    let show = |p: Program| Busy {
        cpu: if all == 0 { 0. } else { (p.ran as f64 / all as f64).min(1.) as f32 },
        memory: p.memory,
        app: exe(p.biggest.0, &drives).unwrap_or_default(),
        name: if p.name.to_ascii_lowercase().ends_with(".exe") { p.name[..p.name.len() - 4].into() } else { p.name },
    };
    list.into_iter().map(show).collect()
}

/// Processes with the same file name.
// ponytail: two programs whose files are called the same count as one; asking each process for its path would tell
// them apart, 200 times a call.
#[derive(Default)]
struct Program {
    name: String,
    ran: u64,
    memory: u64,
    /// The process that uses the most memory, and how much: whose path is the program's.
    biggest: (usize, u64),
}

struct Process {
    pid: usize,
    name: String,
    started: i64,
    ran: u64,
    memory: u64,
}

/// All of them but "Idle", in one call and without opening any (Windows refuses for a third of them).
fn processes(data: &mut Vec<u64>) -> Vec<Process> {
    const PROCESSES: SYSTEM_INFORMATION_CLASS = SYSTEM_INFORMATION_CLASS(5);
    loop {
        let (size, mut needed) = (size_of_val(&data[..]) as u32, 0);
        match unsafe { NtQuerySystemInformation(PROCESSES, data.as_mut_ptr().cast(), size, &mut needed) } {
            // Some to spare: more may start before the next try.
            STATUS_INFO_LENGTH_MISMATCH => data.resize(needed.max(size) as usize / 8 + (8 << 10), 0),
            s if s.is_err() => return vec![],
            _ => break,
        }
    }
    let (mut list, mut at) = (vec![], 0);
    loop {
        // Windows wrote these one after another, aligned to 8, each saying where the next one is.
        let p = unsafe { &*data.as_ptr().byte_add(at).cast::<SYSTEM_PROCESS_INFORMATION>() };
        // What the header hides: private memory, faults, threads at most, cycles, started, user, kernel.
        let hidden = |i: usize| i64::from_ne_bytes(p.Reserved1[i * 8..][..8].try_into().unwrap());
        if !p.UniqueProcessId.is_invalid() {
            list.push(Process {
                pid: p.UniqueProcessId.0 as usize,
                name: text(&p.ImageName),
                started: hidden(3),
                ran: (hidden(4) + hidden(5)) as u64,
                memory: hidden(0) as u64,
            });
        }
        if p.NextEntryOffset == 0 {
            return list;
        }
        at += p.NextEntryOffset as usize;
    }
}

fn text(s: &UNICODE_STRING) -> String {
    if s.Buffer.is_null() {
        return String::new();
    }
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(s.Buffer.0, s.Length as usize / 2) })
}

/// A process's file, also of those that Windows doesn't let us open (dwm, the antivirus, services).
fn exe(pid: usize, drives: &[(String, String)]) -> Option<String> {
    const PROCESS_FILE: SYSTEM_INFORMATION_CLASS = SYSTEM_INFORMATION_CLASS(88);
    #[repr(C)]
    struct Ask {
        pid: usize,
        file: UNICODE_STRING,
    }
    let mut path = [0u16; 1024];
    let file = UNICODE_STRING { Length: 0, MaximumLength: size_of_val(&path) as u16, Buffer: PWSTR(path.as_mut_ptr()) };
    let mut ask = Ask { pid, file };
    unsafe { NtQuerySystemInformation(PROCESS_FILE, (&raw mut ask).cast(), size_of::<Ask>() as u32, &mut 0) }.ok().ok()?;
    with_letter(&text(&ask.file), drives)
}

/// `\Device\HarddiskVolume3\Windows\explorer.exe` as `C:\Windows\explorer.exe`.
fn with_letter(path: &str, drives: &[(String, String)]) -> Option<String> {
    drives.iter().find_map(|(letter, device)| {
        let rest = path.strip_prefix(device.as_str())?;
        rest.starts_with('\\').then(|| format!("{letter}{rest}"))
    })
}

/// Each drive's letter and what Windows calls it inside.
fn drives() -> Vec<(String, String)> {
    let device = |letter: char| {
        let letter = format!("{letter}:");
        let mut name = [0u16; 512];
        let n = unsafe { QueryDosDeviceW(&HSTRING::from(&letter), Some(&mut name)) };
        (n > 0).then(|| (letter, until_nul(&name)))
    };
    letters(unsafe { GetLogicalDrives() }).filter_map(device).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processor() {
        let t = |idle, total| Times { idle, total };
        assert_eq!(busy(t(100, 200), t(175, 300)), 0.25);
        assert_eq!(busy(t(100, 200), t(100, 200)), 0.); // read twice in the same tick
        assert_eq!(busy(t(100, 200), t(210, 300)), 0.); // more idle than time, by rounding
        assert_eq!(busy(t(500, 900), t(5, 9)), 0.); // went back
    }

    #[test]
    fn network() {
        let n = |luid, down, up| Nic { luid, down, up };
        assert_eq!(moved(&[n(1, 100, 10), n(2, 5, 5)], &[n(1, 400, 30), n(2, 6, 5)]), (301, 20));
        assert_eq!(moved(&[n(1, 100, 10)], &[n(1, 100, 10), n(2, 9999, 9999)]), (0, 0)); // just arrived
        assert_eq!(moved(&[n(1, 100, 10), n(2, 7, 7)], &[n(1, 150, 10)]), (50, 0)); // one left
        assert_eq!(moved(&[n(1, u64::MAX, 10)], &[n(1, 3, 12)]), (0, 2)); // restarted from 0
        assert_eq!(rate(3000, 2.), 1500);
        assert_eq!(rate(3000, 0.), 0);
    }

    /// As Windows lays it out: see `each_counter`.
    fn block(counters: &[(u32, &str, u64)]) -> Vec<u8> {
        let mut b = vec![0u8; size_of::<PERF_DATA_HEADER>()];
        b[4] = 1;
        let mut put = |v: &[u32]| b.extend(v.iter().flat_map(|v| v.to_ne_bytes()));
        put(&[0, PERF_MULTIPLE_INSTANCES.0 as u32, 0, 0, 0, counters.len() as u32]);
        for (id, name, value) in counters {
            let mut name = utf16(name);
            name.extend([0, 0]);
            name.resize(name.len().next_multiple_of(8), 0xAA); // what follows the name's end is anything
            b.extend((name.len() as u32 + 8).to_ne_bytes());
            b.extend(id.to_ne_bytes());
            b.extend(name);
            b.extend([8u32, 16].iter().flat_map(|v| v.to_ne_bytes()));
            b.extend(value.to_ne_bytes());
        }
        b
    }

    #[test]
    fn busiest_engine() {
        let card = utf16("luid_0x00000000_0x0000d1f2_");
        let at = |a, b, c| {
            block(&[
                (1, "pid_1_luid_0x00000000_0x0000D1F2_phys_0_eng_0_engtype_3D", a),
                (2, "pid_22_luid_0x00000000_0x0000D1F2_phys_0_eng_0_engtype_3D", b),
                (3, "pid_22_luid_0x00000000_0x0000D1F2_phys_0_eng_3_engtype_VideoDecode", c),
                (4, "pid_3_luid_0x00000000_0x0000AAAA_phys_0_eng_0_engtype_3D", a * 99), // another card
            ])
        };
        let (before, _) = add_up(&at(100, 0, 1000), &card, None);
        assert_eq!(before, HashMap::from([(1, 100), (3, 1000)]));
        // Engine 0: 30 of one process and 25 of the other, at 0 before. Engine 3: 40.
        assert_eq!(add_up(&at(130, 25, 1040), &card, Some(&before)).1, 55);
        // A counter that goes back counts nothing.
        assert_eq!(add_up(&at(50, 0, 1007), &card, Some(&before)).1, 7);
    }

    #[test]
    fn a_cut_answer_is_read_up_to_the_cut() {
        let whole = block(&[(1, "one", 5), (2, "two", 6)]);
        let count = |b: &[u8]| {
            let mut n = 0;
            each_counter(b, |_, _, _| n += 1);
            n
        };
        assert_eq!(count(&whole), 2);
        assert_eq!(count(&whole[..whole.len() - 1]), 1);
        assert_eq!((0..whole.len()).map(|n| count(&whole[..n])).max(), Some(1));
    }

    #[test]
    fn only_fixed_drives_are_disks() {
        // A floppy, Windows', a card reader (2), a CD (5), one on the network (4) and another disk.
        let kind = |letter| match letter {
            'A' | 'D' => 2,
            'E' => 5,
            'N' => 4,
            _ => 3,
        };
        let mask = "ACDENZ".bytes().fold(0, |mask, letter| mask | 1 << (letter - b'A'));
        assert_eq!(fixed(mask, kind).collect::<String>(), "CZ");
    }

    #[test]
    fn device_paths() {
        let drives = [("D:".into(), r"\Device\HarddiskVolume1".into()), ("C:".into(), r"\Device\HarddiskVolume12".into())];
        assert_eq!(with_letter(r"\Device\HarddiskVolume12\a\b.exe", &drives).as_deref(), Some(r"C:\a\b.exe"));
        assert_eq!(with_letter(r"\Device\Mup\server\b.exe", &drives), None);
        assert_eq!(with_letter("Registry", &drives), None);
    }
}
