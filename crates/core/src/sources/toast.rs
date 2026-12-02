//! What a toast carries beyond its text, for lumbak's notifications panel: its picture and the
//! links of its click and its buttons. The notification listener only hands out the text, but
//! Windows keeps each toast's whole XML in its notification database
//! (%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db, SQLite, keyed by the same Id),
//! read here with Windows' own SQLite (System32\winsqlite3.dll, loaded at run time: no
//! dependency) and parsed with Windows' XML DOM.
//! Safe by construction: the database is opened read-only with a short busy timeout; anything
//! missing or unexpected (no DLL, a schema change, a malformed toast, an unreadable picture) just
//! leaves that part out, as before. Only `protocol` activations are kept (a link Windows itself
//! would open, through [`open`], which goes through the same `Launcher` Windows uses: no files or
//! programs run); a button the app handles itself (replies, background tasks) can't be invoked
//! from outside and stays in Windows' panel.
// ponytail: web pictures (http/https) and ms-appx ones are left out; local files and an app's
// ms-appdata folders are read. Download them if apps that use them show up.
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_void};
use std::sync::{Arc, Mutex, OnceLock};
use windows::Data::Xml::Dom::{XmlDocument, XmlElement, XmlNodeList};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{HSTRING, Interface, s, w};

/// The width a picture is decoded at, at most (physical px; the panel scales it down to its card).
pub const PIC_W: u32 = 680;

/// A toast's extras.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extra {
    /// The hero / inline picture, RGBA (width, height, pixels).
    pub pic: Option<Arc<(u32, u32, Vec<u8>)>>,
    /// Its click's link (protocol activation only).
    pub launch: Option<String>,
    /// Its buttons that are links: (label, link).
    pub buttons: Vec<(String, String)>,
}

/// The extras of toasts `ids` (of app `aumid` each): read once per toast, then kept while it lives.
pub fn extras(ids: &[(u32, String)]) -> HashMap<u32, Arc<Extra>> {
    static CACHE: Mutex<Option<HashMap<u32, Arc<Extra>>>> = Mutex::new(None);
    let mut cache = CACHE.lock().unwrap();
    let cache = cache.get_or_insert_with(HashMap::new);
    cache.retain(|id, _| ids.iter().any(|(i, _)| i == id)); // gone toasts
    let new: Vec<&(u32, String)> = ids.iter().filter(|(id, _)| !cache.contains_key(id)).collect();
    let mut out = HashMap::new();
    if !new.is_empty() {
        let xml = payloads(&new.iter().map(|(id, _)| *id).collect::<Vec<_>>());
        for (id, aumid) in new {
            let e = Arc::new(xml.get(id).and_then(|x| parse(x, aumid)).unwrap_or_default());
            // Not written to the database yet (read the moment it arrived): asked again next time.
            if xml.contains_key(id) {
                cache.insert(*id, e);
            } else {
                out.insert(*id, e);
            }
        }
    }
    out.extend(cache.iter().map(|(k, v)| (*k, v.clone())));
    out
}

/// Opens a toast's link as Windows does (`Launcher.LaunchUriAsync`). Blocks: a worker thread with COM.
pub fn open(link: &str) {
    use windows::Foundation::Uri;
    use windows::System::Launcher;
    if let Ok(u) = Uri::CreateUri(&HSTRING::from(link)) {
        _ = Launcher::LaunchUriAsync(&u).and_then(|op| op.join());
    }
}

/* ---------------- the database ---------------- */

type Open = unsafe extern "C" fn(*const c_char, *mut *mut c_void, c_int, *const c_char) -> c_int;
type Timeout = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type Prepare = unsafe extern "C" fn(*mut c_void, *const c_char, c_int, *mut *mut c_void, *mut *const c_char) -> c_int;
type BindInt = unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int;
type Step = unsafe extern "C" fn(*mut c_void) -> c_int;
type Reset = unsafe extern "C" fn(*mut c_void) -> c_int;
type Blob = unsafe extern "C" fn(*mut c_void, c_int) -> *const c_void;
type Bytes = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type Finalize = unsafe extern "C" fn(*mut c_void) -> c_int;
type Close = unsafe extern "C" fn(*mut c_void) -> c_int;

struct Sqlite {
    open: Open,
    timeout: Timeout,
    prepare: Prepare,
    bind_int: BindInt,
    step: Step,
    reset: Reset,
    blob: Blob,
    bytes: Bytes,
    finalize: Finalize,
    close: Close,
}

/// Windows' SQLite, from System32 only (None: this Windows hasn't it).
fn sqlite() -> Option<&'static Sqlite> {
    static S: OnceLock<Option<Sqlite>> = OnceLock::new();
    S.get_or_init(|| unsafe {
        let m = LoadLibraryExW(w!("winsqlite3.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        macro_rules! f {
            ($n:literal) => {
                std::mem::transmute(GetProcAddress(m, s!($n))?)
            };
        }
        Some(Sqlite {
            open: f!("sqlite3_open_v2"),
            timeout: f!("sqlite3_busy_timeout"),
            prepare: f!("sqlite3_prepare_v2"),
            bind_int: f!("sqlite3_bind_int"),
            step: f!("sqlite3_step"),
            reset: f!("sqlite3_reset"),
            blob: f!("sqlite3_column_blob"),
            bytes: f!("sqlite3_column_bytes"),
            finalize: f!("sqlite3_finalize"),
            close: f!("sqlite3_close"),
        })
    })
    .as_ref()
}

/// The XML payload of each toast in `ids` that the database has.
fn payloads(ids: &[u32]) -> HashMap<u32, String> {
    const READONLY: c_int = 1;
    const ROW: c_int = 100;
    let mut out = HashMap::new();
    let (Some(q), Some(dir)) = (sqlite(), std::env::var_os("LOCALAPPDATA")) else { return out };
    let path = std::path::Path::new(&dir).join(r"Microsoft\Windows\Notifications\wpndatabase.db");
    let Some(path) = path.to_str().and_then(|p| std::ffi::CString::new(p).ok()) else { return out };
    unsafe {
        let mut db = std::ptr::null_mut();
        if (q.open)(path.as_ptr(), &mut db, READONLY, std::ptr::null()) != 0 {
            if !db.is_null() {
                (q.close)(db);
            }
            return out;
        }
        (q.timeout)(db, 250); // Windows writing it: wait a moment, never long
        let sql = c"SELECT Payload FROM Notification WHERE Id = ? AND Type = 'toast'";
        let mut st = std::ptr::null_mut();
        if (q.prepare)(db, sql.as_ptr(), -1, &mut st, std::ptr::null_mut()) == 0 && !st.is_null() {
            for &id in ids {
                (q.bind_int)(st, 1, id as c_int);
                if (q.step)(st) == ROW {
                    let (p, n) = ((q.blob)(st, 0), (q.bytes)(st, 0));
                    if !p.is_null() && n > 0 {
                        let b = std::slice::from_raw_parts(p as *const u8, n as usize);
                        out.insert(id, String::from_utf8_lossy(b).into_owned());
                    }
                }
                (q.reset)(st);
            }
            (q.finalize)(st);
        }
        (q.close)(db);
    }
    out
}

/* ---------------- the toast ---------------- */

fn parse(xml: &str, aumid: &str) -> Option<Extra> {
    let doc = XmlDocument::new().ok()?;
    doc.LoadXml(&HSTRING::from(xml)).ok()?;
    let els = |tag: &str| elements(doc.GetElementsByTagName(&HSTRING::from(tag)));
    let mut e = Extra::default();
    if let Some(t) = els("toast").first() {
        let l = attr(t, "launch");
        if attr(t, "activationType") == "protocol" && !l.is_empty() {
            e.launch = Some(l);
        }
    }
    e.pic = pic_src(&doc).and_then(|s| local(&s, aumid)).and_then(|p| decode(&p)).map(Arc::new);
    // Buttons, not its context menu's items.
    for a in els("action") {
        let (label, link) = (attr(&a, "content"), attr(&a, "arguments"));
        if attr(&a, "activationType") == "protocol" && attr(&a, "placement").is_empty() && !label.is_empty() && !link.is_empty() {
            e.buttons.push((label, link));
        }
    }
    Some(e)
}

fn attr(e: &XmlElement, n: &str) -> String {
    e.GetAttribute(&HSTRING::from(n)).map(|v| v.to_string()).unwrap_or_default()
}

/// A `GetElementsByTagName`'s elements.
fn elements(l: windows::core::Result<XmlNodeList>) -> Vec<XmlElement> {
    let Ok(l) = l else { return Vec::new() };
    (0..l.Length().unwrap_or(0)).filter_map(|i| l.Item(i).ok()?.cast::<XmlElement>().ok()).collect()
}

/// The source of the toast's picture: its hero, else its first inline one (not the app logo
/// override). Only a `ToastGeneric` binding has them: in the older templates
/// (`ToastImageAndText02`..., which Windows uses for tray icons' balloons) the image is the
/// toast's logo, drawn small at its side, never the card-wide picture.
fn pic_src(doc: &XmlDocument) -> Option<String> {
    let bindings = elements(doc.GetElementsByTagName(&HSTRING::from("binding")));
    let imgs: Vec<XmlElement> = bindings.iter().filter(|b| attr(b, "template") == "ToastGeneric").flat_map(|b| elements(b.GetElementsByTagName(&HSTRING::from("image")))).collect();
    let pic = imgs.iter().find(|i| attr(i, "placement") == "hero").or_else(|| imgs.iter().find(|i| attr(i, "placement").is_empty()))?;
    Some(attr(pic, "src")).filter(|s| !s.is_empty())
}

/// A picture's file on this PC: `file:` URLs and plain paths, an app's `ms-appdata:` folders.
fn local(src: &str, aumid: &str) -> Option<std::path::PathBuf> {
    let lower = src.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("file:///").map(|_| &src[8..]) {
        return Some(unescape(rest).into());
    }
    if let Some(rest) = lower.strip_prefix("ms-appdata:///").map(|_| &src[14..]) {
        // The package's folder: its family name is the AUMID up to "!".
        let family = aumid.split('!').next().filter(|f| f.contains('_'))?;
        let (kind, file) = rest.split_once('/')?;
        let folder = match kind.to_ascii_lowercase().as_str() {
            "local" => "LocalState",
            "roaming" => "RoamingState",
            "temp" => "TempState",
            _ => return None,
        };
        let base = std::env::var_os("LOCALAPPDATA")?;
        return Some(std::path::Path::new(&base).join("Packages").join(family).join(folder).join(unescape(file).replace('/', "\\")));
    }
    let p = std::path::Path::new(src);
    (p.is_absolute() && !lower.contains("://")).then(|| p.to_path_buf())
}

/// %XX escapes decoded (UTF-8).
fn unescape(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%' {
            if let (Some(h), Some(l)) = (b.get(i + 1).and_then(|&c| hex(c)), b.get(i + 2).and_then(|&c| hex(c))) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A picture file, RGBA, at most `PIC_W` wide (and never taller than wide), keeping its shape.
fn decode(path: &std::path::Path) -> Option<(u32, u32, Vec<u8>)> {
    use windows::Win32::Foundation::GENERIC_READ;
    use windows::Win32::Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_WICPixelFormat32bppBGRA, IWICImagingFactory, WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeCustom,
        WICDecodeMetadataCacheOnDemand,
    };
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
    // A picture over 64 MB isn't a toast's: skip it.
    if std::fs::metadata(path).ok()?.len() > 64 << 20 {
        return None;
    }
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let dec = f.CreateDecoderFromFilename(&HSTRING::from(path.as_os_str()), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand).ok()?;
        let frame = dec.GetFrame(0).ok()?;
        let (mut sw, mut sh) = (0, 0);
        frame.GetSize(&mut sw, &mut sh).ok()?;
        if sw == 0 || sh == 0 {
            return None;
        }
        let w = sw.min(PIC_W);
        let h = ((sh as u64 * w as u64 / sw as u64) as u32).clamp(1, w);
        let conv = f.CreateFormatConverter().ok()?;
        conv.Initialize(&frame, &GUID_WICPixelFormat32bppBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom).ok()?;
        let scaled = f.CreateBitmapScaler().ok()?;
        // Taller than wide: scaled to the width, its middle kept (cropped by the clipper below).
        let full_h = (sh as u64 * w as u64 / sw as u64).max(1) as u32;
        scaled.Initialize(&conv, w, full_h, WICBitmapInterpolationModeFant).ok()?;
        let mut px = vec![0u8; (w * h * 4) as usize];
        let rect = windows::Win32::Graphics::Imaging::WICRect { X: 0, Y: ((full_h - h) / 2) as i32, Width: w as i32, Height: h as i32 };
        scaled.CopyPixels(&rect, w * 4, &mut px).ok()?;
        // BGRA: WIC's scaler hands RGBA back with red and blue swapped, so it's asked for its own order.
        px.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
        Some((w, h, px))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources() {
        assert_eq!(unescape("C%3A%5CUsers%5CA%20b.png"), r"C:\Users\A b.png");
        assert_eq!(unescape("bad%zz%4"), "bad%zz%4");
        assert_eq!(local("file:///C%3A%5Cx.png", "").unwrap(), std::path::PathBuf::from(r"C:\x.png"));
        assert!(local("https://e.com/a.png", "").is_none());
        let p = local("ms-appdata:///local/img/a%20b.png", "Pkg.Name_8wekyb3d8bbwe!App").unwrap();
        assert!(p.ends_with(r"Packages\Pkg.Name_8wekyb3d8bbwe\LocalState\img\a b.png"));
        assert!(local("ms-appdata:///local/a.png", "NoFamily").is_none());
    }

    #[test]
    fn toast_xml() {
        let x = r#"<toast launch="ms-screensketch:edit?a=1&amp;b=2" activationType="protocol"><visual><binding template="ToastGeneric"><image placement="appLogoOverride" src="file:///C%3A%5Clogo.png"/><text>T</text></binding></visual><actions><action content="Mark" arguments="ms-screensketch:edit?x" activationType="protocol"/><action content="Reply" arguments="r" activationType="background"/><action content="Ctx" arguments="ms-x:y" activationType="protocol" placement="contextMenu"/></actions></toast>"#;
        let e = parse(x, "").unwrap();
        assert_eq!(e.launch.as_deref(), Some("ms-screensketch:edit?a=1&b=2"));
        assert_eq!(e.buttons, vec![("Mark".to_string(), "ms-screensketch:edit?x".to_string())]);
        assert!(e.pic.is_none()); // the logo override isn't the picture (and the file is missing)
        assert!(parse("<not xml", "").is_none());
    }

    #[test]
    fn picture() {
        let src = |x: &str| {
            let doc = XmlDocument::new().unwrap();
            doc.LoadXml(&HSTRING::from(x)).unwrap();
            pic_src(&doc)
        };
        // A tray icon's balloon, as Windows turns it into a toast: its image is the logo.
        let balloon = r#"<toast><visual><binding template="ToastImageAndText02"><image id="1" src="file:///C:/t/b.png"/><text id="1">VPN</text><text id="2">Connected</text></binding></visual></toast>"#;
        assert_eq!(src(balloon), None);
        let generic = |imgs: &str| format!(r#"<toast><visual><binding template="ToastGeneric">{imgs}<text>T</text></binding></visual></toast>"#);
        assert_eq!(src(generic(r#"<image placement="appLogoOverride" src="l.png"/><image src="i.png"/><image placement="hero" src="h.png"/>"#).as_str()).as_deref(), Some("h.png"));
        assert_eq!(src(generic(r#"<image placement="appLogoOverride" src="l.png"/><image src="i.png"/>"#).as_str()).as_deref(), Some("i.png"));
        assert_eq!(src(generic(r#"<image placement="appLogoOverride" src="l.png"/>"#).as_str()), None);
    }
}


