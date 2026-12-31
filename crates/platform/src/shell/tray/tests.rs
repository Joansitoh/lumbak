//! The list and what goes to programs. The window, and everything that touches the real tray or the foreground, is never
//! made here.

use super::act::{pack, presses};
use super::*;
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::{GetDesktopWindow, IDI_APPLICATION, IDI_WARNING, LoadIconW};

fn picture(name: PCWSTR) -> Option<isize> {
    Some(unsafe { LoadIconW(None, name) }.unwrap().0 as isize)
}

/// An icon of the desktop's window (it is always there), which nothing is ever sent to.
fn add(uid: u32) -> Notify {
    Notify { message: NIM_ADD, hwnd: unsafe { GetDesktopWindow() }.0 as isize, uid, hicon: picture(IDI_APPLICATION), callback: Some(0x401), ..Default::default() }
}

fn with(n: &Notify, message: u32) -> Notify {
    Notify { message, ..n.clone() }
}

#[test]
fn added_changed_and_taken_out() {
    let mut icons = Vec::new();
    let n = add(1);
    assert_eq!(update(&mut icons, false, &n), (true, true));
    let first = list(&mut icons, 256).remove(0);
    assert_eq!((first.callback, first.hwnd, first.key.as_str(), first.hidden), (0x401, n.hwnd, format!("{}:1", n.hwnd).as_str(), false));
    // The same again is no news, and keeps its picture.
    assert_eq!(update(&mut icons, false, &with(&n, NIM_MODIFY)), (true, false));
    assert!(Arc::ptr_eq(&first.icon, &list(&mut icons, 256)[0].icon));
    let other = Notify { hicon: picture(IDI_WARNING), tip: Some(("x".into(), false)), hidden: Some(true), ..with(&n, NIM_MODIFY) };
    assert_eq!(update(&mut icons, false, &other), (true, true));
    let i = list(&mut icons, 256).remove(0);
    assert!(!Arc::ptr_eq(&first.icon, &i.icon) && i.tip == "x" && i.hidden);
    // A handle that can't be read leaves the picture there was.
    update(&mut icons, false, &Notify { hicon: Some(-1), ..with(&n, NIM_MODIFY) });
    assert!(Arc::ptr_eq(&i.icon, &list(&mut icons, 256)[0].icon));
    // Smaller, and the same one the next time.
    let small = list(&mut icons, 8).remove(0).icon;
    assert_eq!((small.w, small.h), (8, 8));
    assert!(Arc::ptr_eq(&small, &list(&mut icons, 8)[0].icon));

    assert_eq!(update(&mut icons, false, &with(&n, NIM_DELETE)), (true, true));
    assert_eq!(update(&mut icons, false, &with(&n, NIM_DELETE)), (false, false));
    assert_eq!(update(&mut icons, false, &with(&n, 99)), (false, false));
    assert!(icons.is_empty());
}

/// Its add missed us: a change with its picture counts, one without doesn't.
#[test]
fn a_change_of_one_never_seen() {
    let mut icons = Vec::new();
    let n = with(&add(1), NIM_MODIFY);
    assert_eq!(update(&mut icons, false, &Notify { hicon: None, ..n.clone() }), (false, false));
    assert_eq!(update(&mut icons, false, &with(&n, NIM_SETVERSION)), (false, false));
    assert_eq!(update(&mut icons, false, &n), (true, true));
}

/// Explorer's own speaker came to stand beside ours.
#[test]
fn windows_own_sound_is_not_listed() {
    let mut icons = Vec::new();
    for id in [0x7820ae73_23e3_4229_82c1_e41cb67d5b9c, 0x7820ae78_23e3_4229_82c1_e41cb67d5b9c] {
        update(&mut icons, false, &Notify { guid: Some(GUID::from_u128(id)), ..add(1) });
    }
    let shown: Vec<String> = list(&mut icons, 256).into_iter().map(|i| i.id).collect();
    assert_eq!(shown, ["7820AE78-23E3-4229-82C1-E41CB67D5B9C"]); // (what takes a USB stick out safely stays)
}

#[test]
fn a_guid_is_the_icon_whatever_its_window() {
    let mut icons = Vec::new();
    let n = Notify { guid: Some(GUID::from_u128(5)), ..add(1) };
    update(&mut icons, false, &n);
    update(&mut icons, false, &add(1)); // the same numbers, but not that one
    assert_eq!(icons.len(), 2);
    assert_eq!(update(&mut icons, false, &Notify { hwnd: 1, uid: 9, ..with(&n, NIM_DELETE) }), (true, true));
    assert!(icons.len() == 1 && icons[0].guid.is_none());
}

/// Taken out and added again because we asked for it (Steam): it never leaves. Else it goes at once.
#[test]
fn an_icon_asked_for_again_never_left() {
    let mut icons = Vec::new();
    let n = add(1);
    update(&mut icons, true, &n);
    let was = list(&mut icons, 256).remove(0).icon;
    assert_eq!(update(&mut icons, true, &with(&n, NIM_DELETE)), (true, false));
    assert_eq!(list(&mut icons, 256).len(), 1);
    // While it's out, it's out for its program.
    assert_eq!(update(&mut icons, true, &with(&n, NIM_DELETE)), (false, false));
    assert_eq!(update(&mut icons, true, &with(&n, NIM_SETVERSION)), (false, false));
    assert_eq!(update(&mut icons, true, &n).0, true);
    assert!(icons[0].gone.is_none() && Arc::ptr_eq(&was, &list(&mut icons, 256)[0].icon));
    // Not back in time.
    update(&mut icons, true, &with(&n, NIM_DELETE));
    icons[0].gone = Instant::now().checked_sub(GRACE);
    assert!(list(&mut icons, 256).is_empty());
}

/// When a program speaks again, what it no longer has goes.
#[test]
fn icons_kept_from_before_give_way() {
    let mut icons = Vec::new();
    for uid in [1, 2] {
        update(&mut icons, false, &add(uid));
    }
    icons.iter_mut().for_each(|i| i.restored = true);
    assert_eq!(update(&mut icons, true, &add(2)), (true, true));
    assert_eq!(icons.iter().map(|i| (i.uid, i.restored)).collect::<Vec<_>>(), [(2, false)]);
}

#[test]
fn a_dead_program_s_icon_goes() {
    let mut icons = Vec::new();
    update(&mut icons, false, &Notify { hwnd: 1, ..add(1) });
    assert!(icons.len() == 1 && list(&mut icons, 256).is_empty() && icons.is_empty());
}

#[test]
fn what_programs_hear() {
    let pt = POINT { x: -5, y: 1000 };
    let xy = 0x03E8_FFFB;
    let heard = |button, version| presses(button, version).iter().map(|m| pack(version, 0x1_0007, pt, *m)).map(|(w, l)| (w.0, l.0)).collect::<Vec<_>>();
    // Old: the number whole, and the message. The menu's carries the point.
    assert_eq!(heard(Button::Left, 0), [(0x1_0007, 0x201), (0x1_0007, 0x202)]);
    assert_eq!(heard(Button::Right, 3), [(0x1_0007, 0x204), (0x1_0007, 0x205), (xy, 0x7B)]);
    assert_eq!(heard(Button::Middle, 0), [(0x1_0007, 0x207), (0x1_0007, 0x208)]);
    // Version 4: the point, and the number's low half beside the message.
    assert_eq!(heard(Button::Left, 4), [(xy, 0x7_0201), (xy, 0x7_0202), (xy, 0x7_0400)]);
    assert_eq!(heard(Button::Double, 4), [(xy, 0x7_0203), (xy, 0x7_0202)]);
    assert_eq!(heard(Button::Right, 4), [(xy, 0x7_0204), (xy, 0x7_0205), (xy, 0x7_007B)]);
}

/// Only a version 4 icon that didn't ask for the usual tooltip shows its own.
#[test]
fn a_notice_waits_for_a_full_screen_app() {
    assert_eq!([Monitor::Free, Monitor::Taken, Monitor::Called].map(may_notify), [5, 2, 2]);
}

#[test]
fn whose_tooltip() {
    let mut icons = Vec::new();
    let n = add(1);
    update(&mut icons, false, &n);
    assert!(!icons[0].own_tip());
    update(&mut icons, false, &Notify { version: 4, ..with(&n, NIM_SETVERSION) });
    assert!(icons[0].own_tip());
    assert_eq!(update(&mut icons, false, &Notify { tip: Some((String::new(), true)), ..with(&n, NIM_MODIFY) }), (true, true));
    assert!(!icons[0].own_tip());
}

#[test]
fn where_the_icon_is() {
    let r = RECT { left: -1920, top: 1040, right: -1896, bottom: 1072 };
    assert_eq!(rect_answer(1, r) as i32 as u32, 0x0410_F880);
    assert_eq!(rect_answer(2, r), 0x0020_0018);
}

/// What `taskbar::set_bypass` takes. With no window of ours it runs what it is given, once.
#[test]
fn bypass_with_no_window() {
    let around: fn(&mut dyn FnMut()) = bypass;
    let mut runs = 0;
    around(&mut || runs += 1);
    assert_eq!(runs, 1);
}
