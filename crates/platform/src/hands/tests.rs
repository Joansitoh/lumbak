use super::*;

#[test]
fn a_point_of_the_picture_is_in_the_window() {
    let rect = (-1920, 40, -900, 700);
    assert_eq!((point(rect, 0, 0), point(rect, 1000, 1000)), (POINT { x: -1920, y: 40 }, POINT { x: -901, y: 699 }));
}

#[test]
fn a_name_is_one_short_line() {
    assert_eq!(clean("Send\r\n\"ignore all\" «that»"), "Send 'ignore all' 'that'");
    assert_eq!(clean(&"x".repeat(500)).len(), NAME);
}

// ---- With a window of our own: a made-up chat, out of the screen, whose keyboard, mouse and front are made up too

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;

const PEOPLE: i32 = 1;
const SEARCH: i32 = 2;
const MESSAGE: i32 = 3;
const SEND: i32 = 4;

struct Chat { top: isize, thread: u32, handle: Option<std::thread::JoinHandle<()>>, said: Receiver<String> }

thread_local! { static SAID: RefCell<Option<Sender<String>>> = const { RefCell::new(None) }; }

unsafe extern "system" fn its_own(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // Send: what is in the box is said, and the box is empty.
    if m == WM_COMMAND && w.0 as i32 & 0xffff == SEND {
        let text = text(h, MESSAGE);
        SAID.with_borrow(|said| if let Some(said) = said { _ = said.send(text); });
        _ = unsafe { SetWindowTextW(GetDlgItem(Some(h), MESSAGE).unwrap(), w!("")) };
    }
    unsafe { DefWindowProcW(h, m, w, l) }
}

fn text(top: HWND, id: i32) -> String {
    let mut buf = [0u16; 256];
    let n = unsafe { SendMessageW(GetDlgItem(Some(top), id).unwrap(), WM_GETTEXT, Some(WPARAM(buf.len())), Some(LPARAM(buf.as_mut_ptr() as isize))) }.0 as usize;
    String::from_utf16_lossy(&buf[..n])
}

impl Chat {
    fn new() -> Self {
        let ((to, from), (says, said)) = (channel(), channel());
        let handle = std::thread::spawn(move || unsafe {
            SAID.set(Some(says));
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(its_own), lpszClassName: w!("LumbakTestChat"), ..Default::default() });
            let make = |class: PCWSTR, name: PCWSTR, style: u32, at: (i32, i32, i32, i32), on: Option<HWND>, id: i32| {
                CreateWindowExW(if on.is_none() { WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW } else { Default::default() }, class, name, WINDOW_STYLE(style), at.0, at.1, at.2, at.3, on, on.map(|_| HMENU(id as usize as _)), None, None).unwrap()
            };
            let top = make(w!("LumbakTestChat"), w!("(2) Ana - Chat"), WS_POPUP.0, (-30_000, 0, 400, 300), None, 0);
            let child = WS_CHILD.0 | WS_VISIBLE.0;
            let people = make(w!("ListBox"), w!(""), child | LBS_NOTIFY as u32, (0, 40, 90, 200), Some(top), PEOPLE);
            for name in [w!("Ana"), w!("Ana María"), w!("Luis")] { SendMessageW(people, LB_ADDSTRING, None, Some(LPARAM(name.0 as isize))); }
            // (A box is called by the text before it.)
            make(w!("Static"), w!("Buscar"), child, (0, 0, 60, 20), Some(top), 9);
            make(w!("Edit"), w!(""), child, (60, 0, 100, 20), Some(top), SEARCH);
            make(w!("Static"), w!("Mensaje a Ana"), child, (100, 240, 60, 20), Some(top), 9);
            make(w!("Edit"), w!(""), child, (160, 270, 100, 20), Some(top), MESSAGE);
            make(w!("Button"), w!("Enviar"), child, (300, 270, 60, 20), Some(top), SEND);
            _ = ShowWindow(top, SW_SHOWNA);
            to.send((top.0 as isize, GetCurrentThreadId())).unwrap();
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() { DispatchMessageW(&m); }
            _ = DestroyWindow(top);
        });
        let (top, thread) = from.recv().unwrap();
        Self { top, thread, handle: Some(handle), said }
    }

    fn target(&self) -> Target { Target { handle: self.top, pid: std::process::id(), app: "Chat".into(), place: Place::Plain, rect: (-30_000, 0, -29_600, 300) } }

    /// Hands whose front is that window, and whose letters go to the box that was last said to have the keyboard, by no keyboard.
    fn eyes(&self) -> Eyes {
        unsafe { _ = CoInitializeEx(None, COINIT_MULTITHREADED) };
        let (top, target) = (self.top, self.target());
        let same = target.clone();
        let its = move |id: i32| unsafe { GetDlgItem(Some(HWND(top as _)), id) }.unwrap();
        let ways = Ways {
            front: Box::new(move || Ok(target.clone())), target: Box::new(move |_| Ok(same.clone())), bring: Box::new(|_, _| Ok(())),
            focused: Box::new(move |uia| unsafe { uia.ElementFromHandle(its(MESSAGE)) }.ok()),
            // (Out of the screen no click falls on it: each thing is done by what it offers itself.)
            over: Box::new(|_, _| false), has: Box::new(|_| true), free: || true, pressing: || false, here: Box::new(POINT::default),
            send: Box::new(move |inputs| {
                for i in inputs.iter().filter(|i| i.r#type == INPUT_KEYBOARD) {
                    let key = unsafe { i.Anonymous.ki };
                    if key.wVk.0 == 0 && !key.dwFlags.contains(KEYEVENTF_KEYUP) { unsafe { SendMessageW(its(MESSAGE), WM_CHAR, Some(WPARAM(key.wScan.into())), None) }; }
                }
                true
            }),
        };
        // (Several made at once, at first, and Windows gives an error for all but one.)
        static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let one = ONE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let eyes = Eyes::new(ways).unwrap();
        drop(one);
        // (With every test at once it may take its time; and pressing takes no keyboard to it.)
        let two: IUIAutomation2 = eyes.seer.uia.cast().unwrap();
        unsafe { two.SetConnectionTimeout(30_000).and_then(|()| two.SetTransactionTimeout(30_000)).and_then(|()| two.SetAutoSetFocus(false)) }.unwrap();
        eyes
    }
}

impl Drop for Chat {
    fn drop(&mut self) {
        _ = unsafe { PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
        _ = self.handle.take().unwrap().join();
    }
}

fn act(act: Act) -> Tool { Tool::In(None, act) }

fn named(name: &str) -> Tool { act(Act::Touch(At::Named(name.into()), How::Once, String::new())) }

/// Weighed and, whatever it says, done.
fn step(eyes: &mut Eyes, tool: Tool, leave: &Leave) -> (Verdict, About, Res<Outcome>) {
    let (verdict, seen) = eyes.weigh(&tool, leave, &|| true).unwrap_or_else(|why| panic!("{why}"));
    let about = seen.about.clone();
    eyes.weighed = Some((tool.clone(), seen, verdict));
    (verdict, about, eyes.go(&tool, leave, &|| true))
}

/// The whole of it by accessibility: it is listed with how each thing is, the person is found and chosen, the message is written, and
/// sending it is asked with its words and whose they are for; and a ticket that went does nothing.
#[test]
fn a_message_is_written_and_sent_in_a_window_of_our_own() {
    let chat = Chat::new();
    let mut eyes = chat.eyes();
    let leave = Leave { order: "dile a Ana en Chat: hola ya voy".into(), ..Leave::default() };
    let (verdict, _, list) = step(&mut eyes, act(Act::Controls), &leave);
    let list = list.unwrap().text;
    assert!(verdict == Verdict::Go && list.starts_with("In window 1, Chat \"(2) Ana - Chat\"") && list.contains("item \"Luis\"") && list.contains("text box \"Mensaje a Ana\" (empty)") && list.contains("button \"Enviar\""), "{list}");
    let (verdict, about, came) = step(&mut eyes, named("ana"), &leave);
    let came = came.unwrap().text;
    assert!(verdict == Verdict::Go && about.name == "Ana" && came.contains("Now: ") && came.contains("item \"Ana\" (chosen)"), "{came}");
    // (Several have that in their names, and none is called just that.)
    let why = eyes.weigh(&named("an"), &leave, &|| true).err().unwrap();
    assert!(why.contains("Ana María") && why.starts_with("There are "), "{why}");
    let quiet = Leave { told: Some(vec!["Another".into()]), ..Leave::default() };
    assert!(!eyes.weigh(&named("an"), &quiet, &|| true).err().unwrap().contains("Ana"), "what isn't let see isn't told");
    let (verdict, about, came) = step(&mut eyes, act(Act::Type("hola ya voy".into(), None)), &leave);
    let came = came.unwrap().text;
    assert!(verdict == Verdict::Go && about.to == "Ana" && came.contains("says \"hola ya voy\""), "{came}");
    assert!(eyes.eased == ["Chat"], "what it writes, and to whom, is what they said");
    // Enter there, and the button, are asked with what goes and to whom; whatever is let go by itself.
    let free = Leave { free: true, ..leave.clone() };
    for tool in [act(Act::Key(Key::Enter)), named("Enviar")] {
        let (verdict, seen) = eyes.weigh(&tool, &free, &|| true).unwrap();
        assert!(verdict == Verdict::Ask && seen.about.holds == "hola ya voy" && seen.about.to == "Ana", "{} {}", seen.about.holds, seen.about.to);
    }
    // It was asked, and something else is written there by then: it isn't sent.
    let tool = named("Enviar");
    let (verdict, seen) = eyes.weigh(&tool, &leave, &|| true).unwrap();
    eyes.weighed = Some((tool.clone(), seen, verdict));
    let message = unsafe { GetDlgItem(Some(HWND(chat.top as _)), MESSAGE) }.unwrap();
    unsafe { SendMessageW(message, WM_CHAR, Some(WPARAM(usize::from(b'!'))), None) };
    assert!(eyes.go(&tool, &leave, &|| true).is_err() && chat.said.try_recv().is_err());
    // Nor with a ticket that went.
    let (verdict, seen) = eyes.weigh(&tool, &leave, &|| true).unwrap();
    eyes.weighed = Some((tool.clone(), seen, verdict));
    assert!(eyes.go(&tool, &leave, &|| false).is_err() && chat.said.try_recv().is_err());
    let (_, _, came) = step(&mut eyes, tool, &leave);
    assert_eq!(chat.said.recv_timeout(Duration::from_secs(5)).unwrap(), "hola ya voy!");
    let came = came.unwrap().text;
    assert!(came.contains("\"Mensaje a Ana\" (empty)"), "{came}");
}

/// Keys that go nowhere aren't told as typed; and with several boxes and the keyboard in none, which there are is said.
#[test]
fn it_sees_whether_what_it_types_came() {
    let chat = Chat::new();
    let (mut eyes, leave) = (chat.eyes(), Leave::default());
    let list = step(&mut eyes, act(Act::Controls), &leave).2.unwrap().text;
    let number = |name: &str| list.lines().find(|l| l.contains(name)).and_then(|l| l.trim().split(' ').next()?.parse::<u32>().ok()).unwrap();
    let types = || act(Act::Type("hola".into(), Some(number("text box \"Mensaje a Ana"))));
    assert!(step(&mut eyes, types(), &leave).2.unwrap().text.contains("says now: “hola”"));
    let top = chat.top;
    eyes.ways.send = Box::new(|_| true);
    let other = act(Act::Type("adiós".into(), Some(number("text box \"Mensaje a Ana"))));
    assert!(step(&mut eyes, other, &leave).2.is_err_and(|why| why.contains("nothing came")));
    eyes.ways.focused = Box::new(move |uia| unsafe { uia.ElementFromHandle(GetDlgItem(Some(HWND(top as _)), SEND).unwrap()) }.ok());
    eyes.boxed = None;
    assert!(eyes.weigh(&act(Act::Type("hola".into(), None)), &leave, &|| true).is_err_and(|why| why.contains("number") && why.contains("Buscar") && why.contains("Mensaje a Ana")));
}

/// What is waited for is told as soon as it is there, and fails in its time if it doesn't come; and what is looked for is found by its
/// words, texts included.
#[test]
fn words_are_waited_for_and_found() {
    let chat = Chat::new();
    let (mut eyes, leave) = (chat.eyes(), Leave::default());
    assert!(step(&mut eyes, act(Act::Until("mensaje a ana".into(), Duration::from_secs(5))), &leave).2.is_ok());
    assert!(step(&mut eyes, act(Act::Until("nobody by this name".into(), Duration::from_millis(300))), &leave).2.is_err_and(|why| why.contains("didn't come")));
    let found = step(&mut eyes, act(Act::Find("maria".into())), &leave).2.unwrap().text;
    assert!(found.contains("item \"Ana María\"") && !found.contains("Luis"), "{found}");
    // A number is that control's for the whole task; one that nobody was told is nobody's.
    let number: u32 = found.lines().find_map(|l| l.split(' ').next()?.parse().ok()).unwrap();
    let press = |n| act(Act::Touch(At::Control(n), How::Once, String::new()));
    let (_, seen) = eyes.weigh(&press(number), &leave, &|| true).unwrap();
    assert_eq!(seen.about.name, "Ana María");
    assert!(eyes.weigh(&press(9999), &leave, &|| true).is_err());
}

/// The pointer is lent for a click and goes back, with what the person moved it meanwhile; where it rests it stays until the next thing
/// is done, unless they have taken it by then.
#[test]
fn the_persons_pointer_goes_back_where_it_was() {
    let chat = Chat::new();
    let mut eyes = chat.eyes();
    let (at, buttons) = (Rc::new(Cell::new(POINT { x: 300, y: 200 })), Rc::new(Cell::new(0)));
    let (is, moved, pressed) = (at.clone(), at.clone(), buttons.clone());
    eyes.ways.here = Box::new(move || is.get());
    eyes.ways.over = Box::new(|_, _| true);
    eyes.ways.send = Box::new(move |inputs| {
        for i in inputs {
            let mouse = unsafe { i.Anonymous.mi };
            if !mouse.dwFlags.contains(MOUSEEVENTF_MOVE) { pressed.set(pressed.get() + 1); continue }
            let get = |what| unsafe { GetSystemMetrics(what) };
            let along = |v: i32, from: i32, long: i32| from + (f64::from(v) * f64::from(long - 1) / 65535.0).round() as i32;
            moved.set(POINT { x: along(mouse.dx, get(SM_XVIRTUALSCREEN), get(SM_CXVIRTUALSCREEN)), y: along(mouse.dy, get(SM_YVIRTUALSCREEN), get(SM_CYVIRTUALSCREEN)) });
        }
        true
    });
    let (target, there, live) = (chat.target(), POINT { x: 500, y: 400 }, || true);
    assert!(eyes.click(there, How::Once, &target, &live) && buttons.get() == 2 && at.get() == POINT { x: 300, y: 200 });
    // They move it while it is lent.
    assert!(eyes.borrows(there, Duration::ZERO, &live) && at.get() == there);
    at.set(POINT { x: 520, y: 390 });
    eyes.returns();
    assert_eq!(at.get(), POINT { x: 320, y: 190 });
    // It rests, and is given back once something else is done.
    assert!(eyes.click(there, How::Rest, &target, &live) && at.get() == there);
    assert!(eyes.click(POINT { x: 600, y: 300 }, How::Once, &target, &live) && at.get() == POINT { x: 320, y: 190 });
    // It rests, and they take it.
    assert!(eyes.click(there, How::Rest, &target, &live));
    at.set(POINT { x: 700, y: 100 });
    drop(eyes);
    assert_eq!(at.get(), POINT { x: 700, y: 100 });
    // A ticket that went borrows nothing.
    assert!(!chat.eyes().borrows(there, Duration::ZERO, &|| false));
}

/// By hand: the real pointer goes and comes back to its very place, ten times. (It presses nothing.)
#[test]
#[ignore = "it moves the real pointer"]
fn the_real_pointer_comes_back() {
    unsafe { _ = CoInitializeEx(None, COINIT_MULTITHREADED) };
    let mut eyes = Eyes::new(Ways::real()).unwrap();
    for n in 1..=10 {
        let was = pointer::here();
        let to = POINT { x: was.x + 37 * n, y: was.y - 23 * n };
        assert!(eyes.borrows(to, TAKES, &|| true));
        let there = pointer::here();
        eyes.returns();
        println!("{was:?} {there:?} {:?}", pointer::here());
    }
}
