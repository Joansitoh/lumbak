//! What is in a window: its controls as Windows' accessibility tells them, and a picture of it. Nothing here touches anything.
//! Some programs give their controls only some moments after they are first asked for: they are asked again until there are no more.
use super::*;
use lumbak_core::lumbi::seen::{Says, Thing, changed, has, listed};
use std::collections::hash_map::Entry as Known;
use windows::Win32::System::Ole::{SafeArrayAccessData, SafeArrayDestroy, SafeArrayGetUBound, SafeArrayUnaccessData};

/// The most controls that are told in a list; looked at in a window; and known in a task.
const MANY: usize = 150;
const GATHERED: usize = 1200;
const KNOWN: usize = 9000;
/// How long a window that says nothing yet is asked again; and one of those that take their time to.
const LATE: Duration = Duration::from_millis(1500);
const SLOW: Duration = Duration::from_secs(5);
/// What the frame alone of one of those has.
const FRAME: usize = 6;
/// The longer side of a picture.
const SIDE: u32 = 1280;

const KINDS: [(UIA_CONTROLTYPE_ID, Kind); 17] = [
    (UIA_ButtonControlTypeId, Kind::Button), (UIA_SplitButtonControlTypeId, Kind::Button), (UIA_CheckBoxControlTypeId, Kind::Check), (UIA_RadioButtonControlTypeId, Kind::Check),
    (UIA_HyperlinkControlTypeId, Kind::Link), (UIA_TabItemControlTypeId, Kind::Tab), (UIA_ListItemControlTypeId, Kind::Item), (UIA_TreeItemControlTypeId, Kind::Item), (UIA_DataItemControlTypeId, Kind::Item),
    (UIA_MenuItemControlTypeId, Kind::Menu), (UIA_ComboBoxControlTypeId, Kind::Combo), (UIA_EditControlTypeId, Kind::Edit), (UIA_DocumentControlTypeId, Kind::Document), (UIA_SliderControlTypeId, Kind::Slider),
    (UIA_SpinnerControlTypeId, Kind::Slider), (UIA_ImageControlTypeId, Kind::Other), (UIA_TextControlTypeId, Kind::Other),
];
/// The last ones of them are only to look for something, or for who presses by a point: a list of all that is drawn would have no end.
const LISTED: usize = 15;

/// Nothing came of it that it says.
pub(super) const SAME: &str = "Nothing else changed that it says.";

/// What is told of a control for as long as it is there with that name.
pub(super) struct Entry { pub home: isize, pub one: IUIAutomationElement, pub name: String, pub kind: Kind }

/// Asks Windows, and remembers what it was told.
pub(super) struct Seer {
    pub uia: IUIAutomation,
    wanted: IUIAutomationCacheRequest,
    which: IUIAutomationCondition,
    all: IUIAutomationCondition,
    /// Every control there was, by its number less one; and the number of each, by who it is and its name.
    pub entries: Vec<Entry>,
    numbers: HashMap<(Vec<i32>, String), u32>,
    /// What there was in each window the last time it was told.
    last: HashMap<isize, Vec<Thing>>,
    /// The one with the keyboard, the last time.
    focus: Option<Thing>,
}

/// Who a control is, for Windows. (With nothing to tell it by, where it is.)
pub(super) fn who(one: &IUIAutomationElement) -> Vec<i32> {
    unsafe {
        let mut out = Vec::new();
        if let Ok(array) = one.GetRuntimeId() && !array.is_null() {
            let mut data = std::ptr::null_mut();
            if let Ok(last) = SafeArrayGetUBound(array, 1) && last >= 0 && SafeArrayAccessData(array, &mut data).is_ok() {
                out = std::slice::from_raw_parts(data.cast::<i32>(), last as usize + 1).to_vec();
                _ = SafeArrayUnaccessData(array);
            }
            _ = SafeArrayDestroy(array);
        }
        if out.is_empty() && let Ok(r) = one.CurrentBoundingRectangle() { out = vec![i32::MIN, r.left, r.top, r.right, r.bottom]; }
        out
    }
}

pub(super) fn kind(of: UIA_CONTROLTYPE_ID) -> Kind { KINDS.iter().find(|k| k.0 == of).map_or(Kind::Other, |k| k.1) }

/// The menus and the like that belong to that window, which are windows too.
pub(super) fn popups(target: &Target) -> Vec<isize> {
    let its = |h: HWND| {
        let class = wins::class(h);
        h.0 as isize != target.handle && wins::pid_of(h) == target.pid && unsafe { IsWindowVisible(h) }.as_bool() && !wins::is_app_window(h)
            && (class == "#32768" || unsafe { GetAncestor(h, GA_ROOTOWNER) }.0 as isize == target.handle || target.place == Place::Plain && class.starts_with("Chrome_WidgetWin"))
    };
    let mut all = desk::each(its);
    all.truncate(4);
    all
}

impl Seer {
    pub fn new() -> Result<Self> {
        unsafe {
            let uia: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
            // (A program that hangs doesn't hang this for good. The one with no 8 knows of no such limits.)
            if let Ok(two) = uia.cast::<IUIAutomation2>() {
                _ = two.SetConnectionTimeout(2000);
                _ = two.SetTransactionTimeout(4000);
            }
            let is = |what, v: VARIANT| uia.CreatePropertyCondition(what, &v);
            let any = |kinds: &[(UIA_CONTROLTYPE_ID, Kind)]| uia.CreateOrConditionFromNativeArray(&kinds.iter().map(|k| is(UIA_ControlTypePropertyId, VARIANT::from(k.0.0)).map(Some)).collect::<Result<Vec<_>>>()?);
            let there = uia.CreateAndCondition(&is(UIA_IsOffscreenPropertyId, VARIANT::from(false))?, &is(UIA_IsEnabledPropertyId, VARIANT::from(true))?)?;
            let (which, all) = (uia.CreateAndCondition(&there, &any(&KINDS[..LISTED])?)?, uia.CreateAndCondition(&there, &any(&KINDS)?)?);
            let wanted = uia.CreateCacheRequest()?;
            for property in [UIA_NamePropertyId, UIA_ControlTypePropertyId, UIA_IsPasswordPropertyId, UIA_BoundingRectanglePropertyId, UIA_HasKeyboardFocusPropertyId, UIA_ToggleToggleStatePropertyId, UIA_SelectionItemIsSelectedPropertyId, UIA_ExpandCollapseExpandCollapseStatePropertyId, UIA_ValueValuePropertyId] { wanted.AddProperty(property)?; }
            Ok(Self { uia, wanted, which, all, entries: Vec::new(), numbers: HashMap::new(), last: HashMap::new(), focus: None })
        }
    }

    /// Nothing it was told counts any more; but the numbers stay whose they were.
    pub fn forget(&mut self) { (self.last, self.focus) = (HashMap::new(), None); }

    pub fn knows(&self, window: isize) -> bool { self.last.contains_key(&window) }

    /// What there is now in that window; with `texts`, what is only written there too.
    pub fn gather(&mut self, target: &Target, texts: bool) -> Res<Vec<Thing>> {
        let (which, mut things, mut some) = (if texts { self.all.clone() } else { self.which.clone() }, Vec::new(), false);
        self.focus = None;
        for root in std::iter::once(target.handle).chain(popups(target)) {
            let Ok(all) = (unsafe { self.uia.ElementFromHandle(HWND(root as _)).and_then(|root| root.FindAllBuildCache(TreeScope_Descendants, &which, &self.wanted)) }) else { continue };
            some = true;
            for n in 0..unsafe { all.Length() }.unwrap_or(0) {
                if things.len() >= GATHERED { break }
                if let Some(thing) = unsafe { all.GetElement(n) }.ok().and_then(|one| self.thing(one, target.handle)) { things.push(thing); }
            }
        }
        if some { Ok(things) } else { Err("That window doesn't say what is in it. Look at it instead.".into()) }
    }

    fn thing(&mut self, one: IUIAutomationElement, home: isize) -> Option<Thing> {
        unsafe {
            // (What can't be told is as a password: left alone.)
            if one.CachedIsPassword().map_or(true, |p| p.as_bool()) { return None }
            let kind = KINDS.iter().find(|k| one.CachedControlType().is_ok_and(|t| t == k.0))?.1;
            let name = clean(&one.CachedName().map(|n| n.to_string()).unwrap_or_default());
            let at = one.CachedBoundingRectangle().map(sides).unwrap_or_default();
            if at.2 <= at.0 || at.3 <= at.1 || kind == Kind::Other && name.is_empty() { return None }
            let says = |what| one.GetCachedPropertyValueEx(what, true).ok();
            let holds = matches!(kind, Kind::Edit | Kind::Combo | Kind::Slider) && !judge::secret(&name);
            let state = Says {
                on: says(UIA_ToggleToggleStatePropertyId).and_then(|v| i32::try_from(&v).ok()).map(|s| s == ToggleState_On.0),
                chosen: says(UIA_SelectionItemIsSelectedPropertyId).and_then(|v| bool::try_from(&v).ok()),
                open: says(UIA_ExpandCollapseExpandCollapseStatePropertyId).and_then(|v| i32::try_from(&v).ok()).filter(|s| *s != ExpandCollapseState_LeafNode.0).map(|s| s != ExpandCollapseState_Collapsed.0),
                holds: says(UIA_ValueValuePropertyId).filter(|_| holds).and_then(|v| windows::core::BSTR::try_from(&v).ok()).map(|s| s.to_string()),
            }.told();
            let focus = one.CachedHasKeyboardFocus().is_ok_and(|f| f.as_bool());
            let number = match self.numbers.entry((who(&one), name.clone())) {
                Known::Occupied(known) => { let n = *known.get(); self.entries[n as usize - 1].one = one; n }
                // (No task gets to so many: what is past them isn't told of.)
                Known::Vacant(_) if self.entries.len() >= KNOWN => return None,
                Known::Vacant(new) => { self.entries.push(Entry { home, one, name: name.clone(), kind }); *new.insert(self.entries.len() as u32) }
            };
            let thing = Thing { number, kind, name, state, at };
            if focus && matches!(kind, Kind::Edit | Kind::Document | Kind::Combo | Kind::Item | Kind::Button) { self.focus = Some(thing.clone()); }
            Some(thing)
        }
    }

    /// The same, once the window has had the time to say it, if it is the first time that it is asked.
    pub fn ready(&mut self, target: &Target, texts: bool, live: &dyn Fn() -> bool) -> Res<Vec<Thing>> {
        let mut things = self.gather(target, texts)?;
        if self.knows(target.handle) { return Ok(things) }
        let slow = wins::class(HWND(target.handle as _)).starts_with("Chrome_WidgetWin");
        let (since, mut still) = (Instant::now(), 0);
        while live() && since.elapsed() < if slow { SLOW } else { LATE } && if slow { still < 2 || things.len() <= FRAME } else { things.is_empty() } {
            std::thread::sleep(Duration::from_millis(300));
            let now = self.gather(target, texts)?;
            still = if now.len() == things.len() { still + 1 } else { 0 };
            things = now;
        }
        Ok(things)
    }

    pub fn list(&mut self, target: &Target, live: &dyn Fn() -> bool) -> Res<String> {
        let things = self.ready(target, false, live)?;
        if things.is_empty() { return Err("That window doesn't say what is in it. Look at it instead.".into()) }
        let before = self.last.insert(target.handle, things.clone());
        Ok(listed(&things, target.rect, &|n| before.as_ref().is_none_or(|b| b.iter().any(|t| t.number == n)), MANY))
    }

    /// What has those words, texts included.
    pub fn find(&mut self, target: &Target, words: &str, live: &dyn Fn() -> bool) -> Res<String> {
        self.ready(target, true, live)?;
        let since = Instant::now();
        loop {
            let found: Vec<Thing> = self.gather(target, true)?.into_iter().filter(|t| has(&t.name, words)).collect();
            if !found.is_empty() { return Ok(listed(&found, target.rect, &|_| true, 40)) }
            if !live() || since.elapsed() > LATE { return Err("Nothing there has those words.".into()) }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    /// What is another than the last time it was told, and where the keyboard is. (Only of a window that was looked at.)
    pub fn news(&mut self, target: &Target) -> String {
        let Some(before) = self.last.remove(&target.handle) else { return String::new() };
        let Ok(now) = self.gather(target, false) else { return String::new() };
        let mut told = changed(&before, &now);
        if told.is_empty() { told = format!("{SAME}\n"); }
        if let Some(on) = &self.focus { told += &format!("The keyboard is on: {}.\n", on.told()); }
        self.last.insert(target.handle, now);
        told
    }
}

/// That window alone, as it paints itself: a JPEG. (Not the screen: what is over it or beside it isn't in it.) `marks`: with the thousandths
/// of its sides on it, thin, for who has only it to go by.
pub(super) fn picture(target: &Target, marks: bool) -> Option<Vec<u8>> {
    let (l, t, r, b) = target.rect;
    let (w, h) = (r - l, b - t);
    if w > 16384 || h > 16384 { return None }
    unsafe {
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        ReleaseDC(None, screen);
        let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let bitmap = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0);
        let painted = bitmap.as_ref().is_ok_and(|bitmap| {
            let old = SelectObject(dc, (*bitmap).into());
            // (2: also what is painted by the graphics card, as nearly everything is.)
            let painted = PrintWindow(HWND(target.handle as _), dc, PRINT_WINDOW_FLAGS(2)).as_bool();
            if painted && marks { mark(dc, w, h); }
            let painted = painted && GdiFlush().as_bool();
            SelectObject(dc, old);
            painted
        });
        let out = (painted && !bits.is_null()).then(|| jpeg(std::slice::from_raw_parts(bits.cast(), w as usize * h as usize * 4), w as u32, h as u32).ok()).flatten();
        if let Ok(bitmap) = bitmap { _ = DeleteObject(bitmap.into()); }
        _ = DeleteDC(dc);
        out
    }
}

/// A thin dotted line at each hundred thousandths, with its number at the edge.
unsafe fn mark(dc: HDC, w: i32, h: i32) {
    unsafe {
        // (Read once it is made small.)
        let tall = 13 * (w.max(h) as u32).max(SIDE) as i32 / SIDE as i32;
        let pen = CreatePen(PS_DOT, 1, COLORREF(0x00c8_00ff));
        let font = CreateFontW(-tall, 0, 0, 0, 600, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, DEFAULT_QUALITY, 0, w!("Segoe UI"));
        let (old_pen, old_font) = (SelectObject(dc, pen.into()), SelectObject(dc, font.into()));
        SetTextColor(dc, COLORREF(0x00ff_ffff));
        SetBkColor(dc, COLORREF(0x0080_0060));
        for n in 1..10 {
            let (x, y) = ((w - 1) * n / 10, (h - 1) * n / 10);
            // (Between the dots, what is under it is seen.)
            SetBkMode(dc, TRANSPARENT);
            _ = MoveToEx(dc, x, 0, None);
            _ = LineTo(dc, x, h);
            _ = MoveToEx(dc, 0, y, None);
            _ = LineTo(dc, w, y);
            SetBkMode(dc, OPAQUE);
            let words: Vec<u16> = format!("{}", n * 100).encode_utf16().collect();
            _ = TextOutW(dc, x + 2, 0, &words);
            _ = TextOutW(dc, 0, y + 1, &words);
        }
        SelectObject(dc, old_pen);
        SelectObject(dc, old_font);
        _ = DeleteObject(pen.into());
        _ = DeleteObject(font.into());
    }
}

fn jpeg(bgrx: &[u8], w: u32, h: u32) -> Result<Vec<u8>> {
    unsafe {
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let mut image: IWICBitmapSource = wic.CreateBitmapFromMemory(w, h, &GUID_WICPixelFormat32bppBGR, w * 4, bgrx)?.into();
        let side = w.max(h);
        let (w, h) = if side > SIDE { ((w * SIDE / side).max(1), (h * SIDE / side).max(1)) } else { (w, h) };
        if side > SIDE {
            let scaler = wic.CreateBitmapScaler()?;
            scaler.Initialize(&image, w, h, WICBitmapInterpolationModeFant)?;
            image = scaler.into();
        }
        let stream = SHCreateMemStream(None).ok_or(windows::Win32::Foundation::E_OUTOFMEMORY)?;
        let encoder = wic.CreateEncoder(&GUID_ContainerFormatJpeg, std::ptr::null())?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.ok_or(windows::Win32::Foundation::E_FAIL)?;
        frame.Initialize(None)?;
        frame.SetSize(w, h)?;
        let mut format = GUID_WICPixelFormat24bppBGR;
        frame.SetPixelFormat(&mut format)?;
        frame.WriteSource(&WICConvertBitmapSource(&format, &image)?, std::ptr::null())?;
        frame.Commit()?;
        encoder.Commit()?;
        let mut long = 0;
        stream.Seek(0, windows::Win32::System::Com::STREAM_SEEK_END, Some(&mut long))?;
        stream.Seek(0, STREAM_SEEK_SET, None)?;
        let (mut out, mut read) = (vec![0; long as usize], 0);
        stream.Read(out.as_mut_ptr().cast(), out.len() as u32, Some(&mut read)).ok()?;
        out.truncate(read as usize);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up picture, that is nobody's screen.
    #[test]
    fn a_picture_is_made_small_and_is_a_jpeg() {
        unsafe { _ = CoInitializeEx(None, COINIT_MULTITHREADED) };
        let out = jpeg(&vec![90; 2000 * 1000 * 4], 2000, 1000).unwrap();
        assert!(out.starts_with(&[0xff, 0xd8]) && out.ends_with(&[0xff, 0xd9]) && out.len() < 100_000);
    }
}
