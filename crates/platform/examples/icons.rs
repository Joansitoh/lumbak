//! Loads the icon of every app on this PC, to look at them and to measure: `icons <out folder> [px] [app...]`.
//! Without `px`, at 32 and 48. Without apps: every shortcut in both Start Menus and every entry of the Apps folder.
//! Writes a PNG per icon and `sheet-<px>.png`, all of them over dark and over light. Only reads, except for that
//! folder.

use lumbak_platform::icons::{Icon, icon};
use std::path::{Path, PathBuf};
use std::time::Instant;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::UI::Shell::*;
use windows::core::{HSTRING, Result};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(out) = args.first().map(PathBuf::from) else {
        println!("icons <out folder> [px] [app...]");
        return Ok(());
    };
    let px = args.get(1).and_then(|a| a.parse::<u32>().ok());
    let given = &args[(1 + px.is_some() as usize).min(args.len())..];
    std::fs::create_dir_all(&out).expect("the out folder");
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };

    let apps = if given.is_empty() { all_apps()? } else { given.to_vec() };
    println!("{} apps", apps.len());
    for px in px.map_or(vec![32, 48], |p| vec![p]) {
        // Twice: what stays after the second time is what adds up, not what Windows loads once.
        for round in 1..=2 {
            let (before, start) = (private_kb(), Instant::now());
            let mut slow = (0.0, "");
            let mut loaded = 0;
            for a in &apps {
                let t = Instant::now();
                loaded += icon(a, px).is_some() as usize;
                let ms = t.elapsed().as_secs_f64() * 1000.0;
                if ms > slow.0 {
                    slow = (ms, a);
                }
            }
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            println!(
                "{px} px, round {round}: {loaded} loaded, {} failed, {ms:.0} ms, {:.2} ms each (slowest {:.0}: {}), private {before} -> {} KB",
                apps.len() - loaded, ms / apps.len() as f64, slow.0, slow.1, private_kb()
            );
        }
        let icons: Vec<_> = apps.iter().map(|a| icon(a, px)).collect();
        for (n, (a, i)) in apps.iter().zip(&icons).enumerate() {
            match i {
                Some(i) => {
                    let name: String = a.rsplit('\\').next().unwrap_or(a).chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
                    save(&out.join(format!("{n:03}-{px}-{name}.png")), i)?;
                    if i.w.max(i.h) < px {
                        println!("  only {}x{}: {n} {a}", i.w, i.h);
                    }
                }
                None => println!("  failed: {n} {a}"),
            }
        }
        save(&out.join(format!("sheet-{px}.png")), &sheet(&icons, px))?;
    }
    Ok(())
}

fn all_apps() -> Result<Vec<String>> {
    let mut out = Vec::new();
    for root in ["APPDATA", "ProgramData"] {
        links(&Path::new(&std::env::var(root).unwrap()).join(r"Microsoft\Windows\Start Menu\Programs"), &mut out);
    }
    unsafe {
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut one = [None];
            _ = items.Next(&mut one, None);
            let Some(item) = one[0].take() else { break };
            let name = item.GetDisplayName(SIGDN_PARENTRELATIVEPARSING)?;
            out.push(format!(r"shell:AppsFolder\{}", name.to_string()?));
            CoTaskMemFree(Some(name.0 as _));
        }
    }
    Ok(out)
}

fn links(dir: &Path, out: &mut Vec<String>) {
    for p in std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) {
        if p.is_dir() {
            links(&p, out);
        } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) {
            out.push(p.to_string_lossy().into_owned());
        }
    }
}

fn private_kb() -> usize {
    let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
    let size = size_of_val(&m) as u32;
    _ = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &raw mut m as *mut PROCESS_MEMORY_COUNTERS, size) };
    m.PrivateUsage / 1024
}

/// Rows of 20, each over dark and then over light.
fn sheet(icons: &[Option<Icon>], px: u32) -> Icon {
    const COLUMNS: u32 = 20;
    let cell = px + 8;
    let (w, h) = (COLUMNS * cell, (icons.len() as u32).div_ceil(COLUMNS) * cell * 2);
    let mut bgra: Vec<u8> = (0..w * h).flat_map(|i| if i / w / cell % 2 == 0 { [32, 32, 32, 255] } else { [243, 243, 243, 255] }).collect();
    for (n, i) in icons.iter().enumerate().filter_map(|(n, i)| Some((n as u32, i.as_ref()?))) {
        for (row, y, x) in (0..2).flat_map(|r| (0..i.h).flat_map(move |y| (0..i.w).map(move |x| (r, y, x)))) {
            let to = (((n / COLUMNS * 2 + row) * cell + 4 + y) * w + n % COLUMNS * cell + 4 + x) as usize * 4;
            let s = &i.bgra[((y * i.w + x) * 4) as usize..][..4];
            for c in 0..3 {
                bgra[to + c] = (s[c] as u32 + bgra[to + c] as u32 * (255 - s[3] as u32) / 255).min(255) as u8;
            }
        }
    }
    Icon { w, h, bgra }
}

fn save(file: &Path, i: &Icon) -> Result<()> {
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = wic.CreateStream()?;
        stream.InitializeFromFilename(&HSTRING::from(file), 0x4000_0000)?; // GENERIC_WRITE
        let png = wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        png.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        png.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.unwrap();
        frame.Initialize(None)?;
        let image = wic.CreateBitmapFromMemory(i.w, i.h, &GUID_WICPixelFormat32bppPBGRA, i.w * 4, &i.bgra)?;
        frame.SetSize(i.w, i.h)?;
        frame.SetPixelFormat(&mut GUID_WICPixelFormat32bppBGRA.clone())?;
        frame.WriteSource(&image, std::ptr::null())?;
        frame.Commit()?;
        png.Commit()
    }
}
