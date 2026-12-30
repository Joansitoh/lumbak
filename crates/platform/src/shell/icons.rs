//! An app's icon as pixels, read from the file it lives in.
//!
//! v1 asked the shell for the picture (`IShellItemImageFactory`), and the shell keeps every picture it made, at
//! 256 px, for the life of the process. Here the shell is only asked *where* an icon is
//! (`IExtractIconW::GetIconLocation`, which draws nothing); the bytes are read, decoded and scaled by us, and nothing
//! is kept.
//!
//! - **Program files** (.exe, .dll...): mapped as data, the best image of the icon group is picked by us.
//!   `PrivateExtractIconsW` is not used: when the size isn't there it hands back an image it has already stretched.
//! - **Every image** goes through WIC. One from an icon group is wrapped as an .ico of one image, so WIC does the old
//!   formats and their masks and there is no HICON or GDI object to leak.
//! - **Shortcuts, `shell:AppsFolder` entries, shell items, documents**: the shell's answer about where the icon is,
//!   else the target's icon, else the icon of its file type.
//! - **Packaged apps**: the logo named in `AppxManifest.xml`, and its variants read from the folder it is in, in the
//!   package and in its resource packages. That reaches every size, which asking `resources.pri` doesn't: it answers
//!   with one file, for the scale of the main screen and never the unplated one. `resources.pri` is the fallback
//!   (`SHLoadIndirectString`), for logos whose files are not named after them.

use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, FreeLibrary, HMODULE};
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, CLIP_DEFAULT_PRECIS, CreateCompatibleDC, CreateFontW, DEFAULT_CHARSET, DeleteDC, DeleteObject, FIXED, FW_NORMAL, GDI_ERROR,
    GGI_MARK_NONEXISTING_GLYPHS, GGO_GLYPH_INDEX, GGO_GRAY8_BITMAP, GLYPHMETRICS, GetGlyphIndicesW, GetGlyphOutlineW, GET_GLYPH_OUTLINE_FORMAT, GetTextFaceW, HDC, MAT2, OUT_TT_ONLY_PRECIS,
    SelectObject,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICBitmapSource, IWICImagingFactory, WICBitmapInterpolationModeFant,
    WICConvertBitmapSource, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::Storage::EnhancedStorage::PKEY_Link_TargetParsingPath;
use windows::Win32::System::Registry::{HKEY_CLASSES_ROOT, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::Storage::Packaging::Appx::{
    FindPackagesByPackageFamily, GetPackagePathByFullName, PACKAGE_FILTER_DIRECT, PACKAGE_FILTER_HEAD, PACKAGE_FILTER_RESOURCE,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::LibraryLoader::{
    EnumResourceNamesW, FindResourceW, LOAD_LIBRARY_AS_DATAFILE, LOAD_LIBRARY_AS_IMAGE_RESOURCE, LoadLibraryExW, LoadResource, LockResource,
    SizeofResource,
};
use windows::Win32::UI::Shell::{
    ASSOCF_INIT_IGNOREUNKNOWN, ASSOCSTR_DEFAULTICON, AssocQueryStringW, BHID_SFUIObject, GIL_FORSHELL, GIL_NOTFILENAME, IExtractIconW,
    IShellItem2, PathCreateFromUrlW, SHCreateItemFromParsingName, SHLoadIndirectString,
};
use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR, w};

/// Premultiplied BGRA, top-down, no padding between rows.
#[derive(Clone)]
pub struct Icon {
    pub w: u32,
    pub h: u32,
    pub bgra: Vec<u8>,
}

const APPS: &str = r"shell:AppsFolder\";
/// How an .ico file starts.
const ICO: [u8; 4] = [0, 0, 1, 0];
const RT_ICON: PCWSTR = PCWSTR(3 as _);
const RT_GROUP_ICON: PCWSTR = PCWSTR(14 as _);

/// The icon of `app`, `px` pixels on its longer side; smaller only when the app has nothing that big (it is never
/// scaled up). `app` is a path (program, shortcut, .ico, picture, document, folder), `shell:AppsFolder\<id>`, a bare
/// AppUserModelID, a shell item's name (`::{...}`), or a kind of thing, of which nothing is looked at (`*.docx`, `*Folder`). None: the app has no icon of its own, or isn't there.
///
/// Blocks (files, COM, the shell): call it on a worker thread, with COM initialised on it as an apartment
/// (`CoInitializeEx(None, COINIT_APARTMENTTHREADED)`); the shell's objects are made for one.
pub fn icon(app: &str, px: u32) -> Option<Icon> {
    if px == 0 {
        return None;
    }
    if let Some(kind) = app.strip_prefix('*') {
        // (With none of its own, a blank page: Windows' first.)
        return kind_location(kind).and_then(|(file, index)| file_icon(&file, index, px)).or_else(|| file_icon(r"%SystemRoot%\System32\shell32.dll", 0, px));
    }
    let id = app.strip_prefix(APPS).unwrap_or(app);
    if let Some((family, name)) = id.split_once('!').filter(|(f, _)| f.contains('_') && !f.contains(['\\', '/', ':'])) {
        return package_icon(family, name, px);
    }
    if ["exe", "dll", "ico"].contains(&extension(app).as_str()) && Path::new(app).is_absolute() {
        return file_icon(app, 0, px);
    }
    // (The shell says the picture of an empty one, whatever it has.)
    if let Some(icon) = lumbak_core::offers::is_bin(app).then(crate::bin::picture).flatten().and_then(|(file, index)| file_icon(&file, index, px)) {
        return Some(icon);
    }
    // An id of its own (`MSEdge`): the Apps folder knows it.
    let bare = !app.contains(['\\', '/', ':']);
    shell_icon(&if bare { format!("{APPS}{app}") } else { app.to_string() }, px).or_else(|| said_icon(id, px))
}

/// The picture of a sender of notifications that is no app (`Windows.SystemToast...`, Windows' security): Windows keeps where it
/// is under `AppUserModelId\<id>`. What is said there is data: only a picture's file on a drive of this PC is read.
// ponytail: one inside a package (`ms-resource:`) or named by a library (`@...`) is left without: read them if they are missed.
fn said_icon(id: &str, px: u32) -> Option<Icon> {
    if id.is_empty() || id.contains(['\\', '/', ':']) {
        return None;
    }
    let (mut buf, mut bytes) = ([0u16; 520], 1040);
    unsafe { RegGetValueW(HKEY_CLASSES_ROOT, &HSTRING::from(format!(r"AppUserModelId\{id}")), w!("IconUri"), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut bytes)) }.ok().ok()?;
    let file = String::from_utf16_lossy(&buf[..(bytes as usize / 2).saturating_sub(1)]);
    let on_a_drive = matches!(file.as_bytes(), [drive, b':', b'\\', ..] if drive.is_ascii_alphabetic());
    if on_a_drive && ["png", "ico", "jpg", "jpeg", "bmp"].contains(&extension(&file).as_str()) { picture(&file, px) } else { None }
}

/// The picture in a file the user chose (or the first icon of a program), `px` pixels on its longer side at most.
/// None: it is gone, or no picture this PC can read. Blocks, as [`icon`].
pub fn picture(file: &str, px: u32) -> Option<Icon> {
    // A picture is read whole. One this big is no icon. (A program is only mapped.)
    const MOST: u64 = 64 << 20;
    let about = std::fs::metadata(file).ok()?;
    let program = ["exe", "dll"].contains(&extension(file).as_str());
    if about.is_file() && (program || about.len() <= MOST) { file_icon(file, 0, px) } else { None }
}

/// A sign of Windows' icon font, white on nothing, for a square of `px`: only as wide and as high as what is drawn of it.
/// None: neither of its fonts is on this PC, or it isn't in them.
pub fn sign(sign: char, px: u32) -> Option<Icon> {
    unsafe {
        let dc = CreateCompatibleDC(None);
        let icon = [w!("Segoe Fluent Icons"), w!("Segoe MDL2 Assets")].into_iter().find_map(|name| {
            let font = CreateFontW(-(px as i32), 0, 0, 0, FW_NORMAL.0 as i32, 0, 0, 0, DEFAULT_CHARSET, OUT_TT_ONLY_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, 0, name);
            let was = SelectObject(dc, font.into());
            let icon = drawn(dc, name, sign);
            SelectObject(dc, was);
            _ = DeleteObject(font.into());
            icon
        });
        _ = DeleteDC(dc);
        icon
    }
}

/// That sign in the font that is in `dc`, if it is the one of that `name`: with none so called, GDI gives another.
unsafe fn drawn(dc: HDC, name: PCWSTR, sign: char) -> Option<Icon> {
    const SHADES: u32 = 64;
    let mut called = [0u16; 32];
    unsafe {
        GetTextFaceW(dc, Some(&mut called));
        if until_nul(&called) != name.to_string().ok()? {
            return None;
        }
        let (mut unit, mut index) = ([0u16; 2], 0u16);
        if GetGlyphIndicesW(dc, PCWSTR(sign.encode_utf16(&mut unit).as_ptr()), 1, &mut index, GGI_MARK_NONEXISTING_GLYPHS) != 1 || index == u16::MAX {
            return None;
        }
        let (mut size, whole) = (GLYPHMETRICS::default(), FIXED { value: 1, fract: 0 });
        let as_is = MAT2 { eM11: whole, eM22: whole, ..Default::default() };
        let mut outline = |to: Option<&mut [u8]>| {
            let (long, at) = to.map_or((0, None), |to| (to.len() as u32, Some(to.as_mut_ptr().cast())));
            GetGlyphOutlineW(dc, index.into(), GET_GLYPH_OUTLINE_FORMAT(GGO_GRAY8_BITMAP.0 | GGO_GLYPH_INDEX.0), &mut size, long, at, &as_is)
        };
        let long = outline(None);
        if long == 0 || long == GDI_ERROR as u32 {
            return None;
        }
        let mut shades = vec![0; long as usize];
        if outline(Some(&mut shades)) != long {
            return None;
        }
        // (Its rows end on whole words.)
        let (w, h, row) = (size.gmBlackBoxX, size.gmBlackBoxY, size.gmBlackBoxX.next_multiple_of(4));
        if (row * h) as usize > shades.len() {
            return None;
        }
        let bgra = (0..h).flat_map(|y| (0..w).map(move |x| (y * row + x) as usize)).flat_map(|i| [(shades[i] as u32 * 255 / SHADES).min(255) as u8; 4]).collect();
        Some(Icon { w, h, bgra })
    }
}

fn extension(path: &str)
 -> String {
    Path::new(path).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

fn until_nul(b: &[u16]) -> String {
    String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())])
}

/* ---------------- what the shell knows ---------------- */

/// Whatever the shell can name: where it says the icon is, else its target's, else its file type's.
fn shell_icon(name: &str, px: u32) -> Option<Icon> {
    let item: IShellItem2 = unsafe { SHCreateItemFromParsingName(&HSTRING::from(name), None) }.ok()?;
    if let Some(i) = location(&item).and_then(|(file, index)| file_icon(&file, index, px)) {
        return Some(i);
    }
    let target = unsafe {
        item.GetString(&PKEY_Link_TargetParsingPath).ok().and_then(|p| {
            let s = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as _));
            s.filter(|s| !s.is_empty())
        })
    };
    // A shortcut to a packaged app.
    if let Some((family, app)) = target.as_deref().and_then(|t| t.strip_prefix(APPS).unwrap_or(t).split_once('!')) {
        return package_icon(family, app, px);
    }
    let file = target.as_deref().unwrap_or(name);
    file_icon(file, 0, px).or_else(|| {
        let (file, index) = type_location(file)?;
        file_icon(&file, index, px)
    })
}

fn location(item: &IShellItem2) -> Option<(String, i32)> {
    let (mut buf, mut index, mut flags) = ([0u16; 1024], 0, 0);
    unsafe {
        let x: IExtractIconW = item.BindToHandler(None, &BHID_SFUIObject).ok()?;
        x.GetIconLocation(GIL_FORSHELL, &mut buf, &mut index, &mut flags).ok()?;
    }
    let mut file = until_nul(&buf);
    if file.starts_with("file:") {
        // Links to the web and to Steam's games.
        let mut len = buf.len() as u32;
        let mut out = [0u16; 1024];
        unsafe { PathCreateFromUrlW(&HSTRING::from(&file), PWSTR(out.as_mut_ptr()), &mut len, 0) }.ok()?;
        file = until_nul(&out);
    }
    // "Not a file name" still names the program; its index is then the shell's own number, not one of the file's.
    Some((file, if flags & GIL_NOTFILENAME != 0 { 0 } else { index }))
}

/// Where the icon of `file`'s type is: by its extension, or by the scheme of a link.
fn type_location(file: &str) -> Option<(String, i32)> {
    match file.split_once("://") {
        Some((scheme, _)) => kind_location(scheme),
        None => kind_location(&format!(".{}", Path::new(file).extension()?.to_string_lossy())),
    }
}

fn kind_location(kind: &str) -> Option<(String, i32)> {
    let (mut buf, mut len) = ([0u16; 1024], 1024);
    unsafe {
        AssocQueryStringW(ASSOCF_INIT_IGNOREUNKNOWN, ASSOCSTR_DEFAULTICON, &HSTRING::from(kind), None, Some(PWSTR(buf.as_mut_ptr())), &mut len)
    }
    .ok()
    .ok()?;
    let s = until_nul(&buf);
    if s.starts_with('@') {
        return Some((indirect(&s)?, 0)); // a packaged app's picture
    }
    Some(match s.rsplit_once(',') {
        Some((f, i)) => (f.trim_matches('"').to_string(), i.trim().parse().unwrap_or(0)),
        None => (s.trim_matches('"').to_string(), 0),
    })
}

/// `@{package?ms-resource://...}` -> the file `resources.pri` has for this screen and language.
fn indirect(reference: &str) -> Option<String> {
    let mut buf = [0u16; 1024];
    unsafe { SHLoadIndirectString(&HSTRING::from(reference), &mut buf, None) }.ok()?;
    Some(until_nul(&buf))
}

/* ---------------- packaged apps ---------------- */

fn package_icon(family: &str, app: &str, px: u32) -> Option<Icon> {
    let all = packages(family);
    for (full, dir) in &all {
        // A resource package has a manifest too, with no applications in it.
        let Some(logo) = std::fs::read_to_string(dir.join("AppxManifest.xml")).ok().and_then(|x| manifest_logo(&x, app)) else { continue };
        let file = best_asset(all.iter().flat_map(|(_, d)| variants(&d.join(&logo))), px).or_else(|| {
            let name = full.split('_').next()?;
            indirect(&format!("@{{{full}?ms-resource://{name}/Files/{}}}", logo.replace('\\', "/"))).map(PathBuf::from)
        });
        return decode(&std::fs::read(file?).ok()?, px);
    }
    None
}

/// Full name and folder of the family's packages installed for this user, resource packages (other scales) included.
pub(crate) fn packages(family: &str) -> Vec<(String, PathBuf)> {
    let family = HSTRING::from(family);
    let filter = PACKAGE_FILTER_HEAD | PACKAGE_FILTER_DIRECT | PACKAGE_FILTER_RESOURCE;
    let (mut count, mut len) = (0, 0);
    unsafe {
        if FindPackagesByPackageFamily(&family, filter, &mut count, None, &mut len, None, None) != ERROR_INSUFFICIENT_BUFFER {
            return Vec::new();
        }
        let (mut names, mut buf) = (vec![PWSTR::null(); count as usize], vec![0u16; len as usize]);
        let r = FindPackagesByPackageFamily(&family, filter, &mut count, Some(names.as_mut_ptr()), &mut len, Some(PWSTR(buf.as_mut_ptr())), None);
        if r.is_err() {
            return Vec::new();
        }
        names.truncate(count as usize);
        names.iter().filter_map(|n| {
            let (mut path, mut len) = ([0u16; 1024], 1024);
            GetPackagePathByFullName(PCWSTR(n.0), &mut len, Some(PWSTR(path.as_mut_ptr()))).ok().ok()?;
            Some((n.to_string().ok()?, PathBuf::from(until_nul(&path))))
        }).collect()
    }
}

/// `Square44x44Logo` of the `<Application>` whose `Id` is `app`.
fn manifest_logo(xml: &str, app: &str) -> Option<String> {
    let attr = |s: &str, k: &str| {
        // Attributes may be on lines of their own, and in either quotes.
        let (at, _) = s.match_indices(k).find(|(i, _)| s[..*i].ends_with(char::is_whitespace) && s[i + k.len()..].trim_start().starts_with('='))?;
        let v = s[at + k.len()..].trim_start()[1..].trim_start();
        let quote = v.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        v[1..].split(quote).next().map(|v| v.replace("&amp;", "&"))
    };
    xml.split("<Application")
        .skip(1)
        .filter(|s| s.starts_with(char::is_whitespace)) // not <Applications>
        .find(|s| attr(s.split('>').next().unwrap_or(""), "Id").is_some_and(|id| id.eq_ignore_ascii_case(app)))
        .and_then(|s| attr(s.split("</Application>").next()?, "Square44x44Logo"))
}

/// The files that are `logo` (`Assets\Logo.png`) with qualifiers or without: `Logo.scale-200.png`, and
/// `scale-200\Logo.png`, which packages may use too. With the qualifiers, lowercase.
fn variants(logo: &Path) -> Vec<(PathBuf, String)> {
    let (Some(dir), Some(stem), Some(ext)) = (logo.parent(), logo.file_stem(), logo.extension()) else { return Vec::new() };
    let (stem, ext) = (stem.to_string_lossy().to_lowercase(), format!(".{}", ext.to_string_lossy().to_lowercase()));
    let list = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let named = |p: &Path| {
        let name = p.file_name()?.to_string_lossy().to_lowercase();
        let q = name.strip_suffix(&ext)?.strip_prefix(&stem)?;
        (q.is_empty() || q.starts_with('.')).then(|| q.trim_start_matches('.').to_string())
    };
    let mut out = Vec::new();
    for p in list(dir) {
        if let Some(q) = named(&p) {
            out.push((p, q));
        } else if let Some(d) = p.file_name().map(|d| d.to_string_lossy().to_lowercase()).filter(|d| {
            ["scale-", "targetsize-", "contrast-", "altform-", "theme-"].iter().any(|k| d.starts_with(k))
        }) {
            out.extend(list(&p).into_iter().filter_map(|f| named(&f).map(|q| (f, format!("{d}_{q}")))));
        }
    }
    out
}

/// The file to show at `px`: big enough before too small, then unplated before plated, then the closest size.
// ponytail: `altform-unplated` is the one for dark bars. A light bar would want `lightunplated` first (black-on-clear
// marks such as ChatGPT's): a parameter, when there is a light bar.
fn best_asset(files: impl Iterator<Item = (PathBuf, String)>, px: u32) -> Option<PathBuf> {
    files
        .filter_map(|(p, q)| {
            let parts: Vec<&str> = q.split(['_', '.']).collect();
            // High contrast, and Windows' coloured and light-theme alternatives, are for others.
            if parts.iter().any(|t| t.starts_with("contrast-") && *t != "contrast-standard" || t.starts_with("theme-") || *t == "altform-colorful") {
                return None;
            }
            let plate = if parts.contains(&"altform-unplated") {
                0
            } else if parts.contains(&"altform-lightunplated") {
                1
            } else {
                2
            };
            let size = parts.iter().find_map(|t| t.strip_prefix("targetsize-")?.parse().ok()).or_else(|| png_width(&p))?;
            Some((asset_rank(size, plate, px), p))
        })
        .min_by_key(|(r, _)| *r)
        .map(|(_, p)| p)
}

fn asset_rank(size: u32, plate: u32, px: u32) -> (bool, u32, u32) {
    if size >= px { (false, plate, size) } else { (true, u32::MAX - size, plate) }
}

/// From the file's first bytes: `scale-200` doesn't say how big the picture was at 100.
fn png_width(file: &Path) -> Option<u32> {
    use std::io::Read;
    let mut head = [0u8; 24];
    std::fs::File::open(file).ok()?.read_exact(&mut head).ok()?;
    head.starts_with(b"\x89PNG").then(|| u32::from_be_bytes(head[16..20].try_into().unwrap()))
}

/* ---------------- files with icons in them ---------------- */

/// Icon `index` of `file`: the nth, or the one with id `-index`. A picture has one.
fn file_icon(file: &str, index: i32, px: u32) -> Option<Icon> {
    use std::io::Read;
    let file = expand(file);
    let mut head = [0u8; 4];
    std::fs::File::open(&file).ok()?.read_exact(&mut head).ok()?;
    if !head.starts_with(b"MZ") {
        // By content: Windows Installer keeps its shortcuts' icons as .ico files named .exe.
        return if head == ICO || ["png", "jpg", "jpeg", "bmp", "gif", "webp"].contains(&extension(&file).as_str()) {
            decode(&std::fs::read(&file).ok()?, px)
        } else {
            None
        };
    }
    // The icons of Windows' own files are in a .mun apart since Windows 10 1903; the loader goes there by itself.
    group_icon(&file, index, px)
}

/// `%windir%\x` -> `C:\Windows\x`.
fn expand(path: &str) -> String {
    let mut parts = path.split('%');
    let mut out = parts.next().unwrap_or_default().to_string();
    while let Some(name) = parts.next() {
        match (std::env::var(name), parts.next()) {
            (Ok(v), Some(rest)) => out.extend([v.as_str(), rest]),
            _ => return path.to_string(), // a % that is part of a name
        }
    }
    out
}

/// A file mapped to read its resources, for as long as this lives.
struct Module(HMODULE);

impl Drop for Module {
    fn drop(&mut self) {
        _ = unsafe { FreeLibrary(self.0) };
    }
}

impl Module {
    fn resource(&self, name: PCWSTR, kind: PCWSTR) -> Option<&[u8]> {
        unsafe {
            let r = FindResourceW(Some(self.0), name, kind);
            if r.is_invalid() {
                return None;
            }
            let (data, len) = (LockResource(LoadResource(Some(self.0), r).ok()?), SizeofResource(Some(self.0), r));
            (!data.is_null()).then(|| std::slice::from_raw_parts(data as *const u8, len as usize))
        }
    }

    /// The name of the nth icon group; `Err` holds a name that is text.
    fn nth_group(&self, n: usize) -> Option<Result<u16, Vec<u16>>> {
        type Find = (usize, Option<Result<u16, Vec<u16>>>);
        unsafe extern "system" fn each(_: HMODULE, _: PCWSTR, name: PCWSTR, find: isize) -> BOOL {
            let (left, found) = unsafe { &mut *(find as *mut Find) };
            if *left == 0 {
                let id = name.0 as usize;
                *found = Some(if id >> 16 == 0 { Ok(id as u16) } else { Err(unsafe { name.as_wide() }.iter().copied().chain([0]).collect()) });
                return false.into();
            }
            *left -= 1;
            true.into()
        }
        let mut find: Find = (n, None);
        _ = unsafe { EnumResourceNamesW(Some(self.0), RT_GROUP_ICON, Some(each), &raw mut find as isize) };
        find.1
    }
}

fn group_icon(file: &str, index: i32, px: u32) -> Option<Icon> {
    let m = Module(unsafe { LoadLibraryExW(&HSTRING::from(file), None, LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE) }.ok()?);
    let name = if index < 0 { Ok(index.unsigned_abs() as u16) } else { m.nth_group(index as usize)? };
    let name = match &name {
        Ok(id) => PCWSTR(*id as usize as _),
        Err(text) => PCWSTR(text.as_ptr()),
    };
    // GRPICONDIR: 6 bytes, then entries of 14: an .ico's, with the image's id where that one has its offset.
    let dir = m.resource(name, RT_GROUP_ICON)?;
    let e = best_entry(dir, 14, px)?;
    let image = m.resource(PCWSTR(u16::from_le_bytes([e[12], e[13]]) as usize as _), RT_ICON)?;
    decode_image(e, image, px)
}

/// The entry of an icon directory to show at `px`: of those big enough the one with most colours, then the smallest;
/// else the biggest.
fn best_entry(dir: &[u8], size: usize, px: u32) -> Option<&[u8]> {
    let count = u16::from_le_bytes([*dir.get(4)?, *dir.get(5)?]) as usize;
    dir[6..].chunks_exact(size).take(count).min_by_key(|e| {
        let w = if e[0] == 0 { 256 } else { e[0] as u32 };
        // Some editors leave the depth at 0: with no palette either, it is a full colour one.
        let bits = match u16::from_le_bytes([e[6], e[7]]) {
            0 if e[2] == 0 => 32,
            b => b as u32,
        };
        if w >= px { (false, u32::MAX - bits, w) } else { (true, u32::MAX - w, u32::MAX - bits) }
    })
}

/// One image of an icon group or an .ico, as an .ico with only that one.
fn decode_image(entry: &[u8], image: &[u8], px: u32) -> Option<Icon> {
    if image.starts_with(b"\x89PNG") {
        return pixels(image, px);
    }
    let mut ico = vec![0, 0, 1, 0, 1, 0];
    ico.extend(&entry[..8]);
    ico.extend((image.len() as u32).to_le_bytes());
    ico.extend(22u32.to_le_bytes());
    ico.extend(image);
    pixels(&ico, px)
}

/// A whole picture file. Of an .ico, the best image in it.
fn decode(file: &[u8], px: u32) -> Option<Icon> {
    if !file.starts_with(&ICO) {
        return pixels(file, px);
    }
    let e = best_entry(file, 16, px)?;
    let at = |i: usize| u32::from_le_bytes(e[i..i + 4].try_into().unwrap()) as usize;
    decode_image(e, file.get(at(12)..at(12).checked_add(at(8))?)?, px)
}

/// Decoded by WIC, premultiplied, and scaled down to fit `px` if it is bigger.
pub(crate) fn pixels(file: &[u8], px: u32) -> Option<Icon> {
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let stream = wic.CreateStream().ok()?;
        stream.InitializeFromMemory(file).ok()?;
        let decoder = wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
        // Premultiplied before scaling: the colour of clear pixels must not leak into the edges.
        let mut image: IWICBitmapSource = WICConvertBitmapSource(&GUID_WICPixelFormat32bppPBGRA, &decoder.GetFrame(0).ok()?).ok()?;
        let (mut w, mut h) = (0, 0);
        image.GetSize(&mut w, &mut h).ok()?;
        let to = fit(w, h, px)?;
        if to != (w, h) {
            (w, h) = to;
            let scaler = wic.CreateBitmapScaler().ok()?;
            scaler.Initialize(&image, w, h, WICBitmapInterpolationModeFant).ok()?;
            image = scaler.into();
        }
        let mut bgra = vec![0; w as usize * h as usize * 4];
        image.CopyPixels(std::ptr::null(), w * 4, &mut bgra).ok()?;
        Some(Icon { w, h, bgra })
    }
}

/// The size of a `w` x `h` picture with `px` on its longer side, or as it is when that would enlarge it.
pub(crate) fn fit(w: u32, h: u32, px: u32) -> Option<(u32, u32)> {
    let side = w.max(h);
    if w == 0 || h == 0 {
        return None;
    }
    let scale = |n: u32| (n as u64 * px as u64 / side as u64).max(1) as u32;
    Some(if side > px { (scale(w), scale(h)) } else { (w, h) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

    #[test]
    fn the_signs_of_the_folders_are_all_in_the_font() {
        for one in lumbak_core::folders::SIGNS {
            let icon = sign(one, 32).unwrap_or_else(|| panic!("{:x}", one as u32));
            assert!(icon.w.max(icon.h) >= 20 && icon.w.max(icon.h) <= 34, "{:x}: {} x {}", one as u32, icon.w, icon.h);
            assert!(icon.bgra.len() as u32 == icon.w * icon.h * 4 && icon.bgra.contains(&255));
        }
        assert!(sign('a', 32).is_none_or(|icon| !icon.bgra.is_empty()) && sign('\u{F8FE}', 32).is_none());
    }

    #[test]
    fn logo_of_the_right_application() {
        let xml = r#"<Applications>
  <Application Id="Tool" Executable="t.exe"><uap:VisualElements Square44x44Logo="Assets\T.png"/></Application>
  <Application Executable="a.exe"
      Id="App"><uap:VisualElements DisplayName="x"
      Square44x44Logo='Assets\A&amp;B.png' /></Application>
  <Application Id="Bare" Executable="b.exe"></Application>
</Applications>"#;
        assert_eq!(manifest_logo(xml, "App").as_deref(), Some(r"Assets\A&B.png"));
        assert_eq!(manifest_logo(xml, "tool").as_deref(), Some(r"Assets\T.png"));
        assert_eq!(manifest_logo(xml, "Bare"), None);
        assert_eq!(manifest_logo(xml, "Gone"), None);
    }

    #[test]
    fn asset_for_a_size() {
        let pick = |names: &[&str], px| {
            best_asset(names.iter().map(|q| (PathBuf::from(q), q.to_string())), px).map(|p| p.to_string_lossy().into_owned())
        };
        let all = ["targetsize-32", "targetsize-32_altform-unplated", "targetsize-48_altform-unplated_contrast-black", "targetsize-256"];
        assert_eq!(pick(&all, 32).as_deref(), Some("targetsize-32_altform-unplated"));
        assert_eq!(pick(&all, 48).as_deref(), Some("targetsize-256")); // plated, but not scaled up
        assert_eq!(pick(&all[..2], 48).as_deref(), Some("targetsize-32_altform-unplated"));
        assert_eq!(pick(&["targetsize-48_altform-lightunplated", "altform-unplated_targetsize-64"], 48).as_deref(), Some("altform-unplated_targetsize-64"));
        assert_eq!(pick(&all[2..3], 48), None);
    }

    /// 2x1 icons of the old kinds: a red pixel, and one the mask hides.
    #[test]
    fn old_icons_keep_their_mask() {
        _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let ico = |bits: u16, body: &[u8]| {
            let mut dib = Vec::new();
            for v in [40u32, 2, 2, 1 | (bits as u32) << 16, 0, 0, 0, 0, 0, 0] {
                dib.extend(v.to_le_bytes()); // BITMAPINFOHEADER; its height counts the mask
            }
            dib.extend(body);
            dib.extend([0b0100_0000, 0, 0, 0]); // the mask's one row
            let entry = [2, 1, 0, 0, 1, 0, bits as u8, 0];
            decode_image(&entry, &dib, 32).expect("decodes").bgra
        };
        let want = [0, 0, 255, 255, 0, 0, 0, 0];
        assert_eq!(ico(24, &[0, 0, 255, 0, 0, 0, 0, 0]), want);
        // 32 bits with nothing in its alpha: the mask counts.
        assert_eq!(ico(32, &[0, 0, 255, 0, 0, 0, 0, 0]), want);
        // 32 bits with alpha: premultiplied.
        assert_eq!(ico(32, &[0, 0, 255, 128, 0, 0, 0, 0]), [0, 0, 128, 128, 0, 0, 0, 0]);
    }
}
