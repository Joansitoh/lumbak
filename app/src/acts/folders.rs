//! Folders on the bar, the loop's side: opening one, what a click on an app in it does, and one dragged out of it. What
//! they are is `lumbak_core::folders`, how they look `bar/apps/folders.rs`; an app put into one is a drag along the bar (`hand.rs`).
use crate::*;
use bar::Pulled;
use hand::Room;
use lumbak_compose::Shape;
use lumbak_core::{folders, state};
use std::path::Path;
use switch::Room as Tools;

pub use folders::is;

/// What a button of the bar is called: its app's name; or the folder's or, with none, those of the apps in it.
pub fn called(button: &wins::Button) -> String {
    if is(&button.app) { bar::own_icons::called(&button.app) } else { wins::name(&button.app, button.windows.first().map(|w| w.hwnd)) }
}

/// That folder's name is written in its head from now on, on bar `i`: if it isn't open there, it opens first.
pub fn rename(room: &mut Tools, i: usize, folder: &str, apps: &Apps, opened: &mut Option<(HWND, HWND)>) -> Result<()> {
    if room.bars[i].folded() != Some(folder) {
        let Some(n) = apps.on(i).iter().position(|b| b.app == folder) else { return Ok(()) };
        toggle(room, i, n, apps, opened)?;
    }
    room.bars[i].name_folder(room.painter)
}

/// It has been written: `kept`, or it is as it was. It is saved in `keep` (none: nowhere).
/// (One of the Start menu's, `start` is told.)
pub fn named(bar: &mut Bar, painter: &Painter, start: &mut bar::Start, pins: &mut State, keep: Option<&Path>, kept: bool) -> Result<()> {
    let on_start = bar.naming_start();
    let said = if on_start { bar.start_named(painter, start, kept)? } else { bar.name_done(painter, kept)? };
    let Some((folder, name)) = said else { return Ok(()) };
    if if on_start { state::on_start(pins, |own| folders::rename(own, &folder, &name)) } else { folders::rename(pins, &folder, &name) } {
        bar::own_icons::renamed(pins);
        if let Some(Err(e)) = keep.map(|dir| std::fs::create_dir_all(dir).and_then(|_| pins.save(dir))) {
            eprintln!("lumbak: the folder's name wasn't saved: {e}");
        }
    }
    if on_start {
        start.on_bar(pins);
        bar.start_pinned(painter, start, &pins.start_buttons())?;
    }
    Ok(())
}

/// The folder in place `n` of bar `i` opens, in place of whatever is out on any; or, open there already, goes.
/// (`WM_KEYBOARD` gives it the keyboard, to know when to go.)
pub fn toggle(room: &mut Tools, i: usize, n: usize, apps: &Apps, opened: &mut Option<(HWND, HWND)>) -> Result<()> {
    let bars = &mut *room.bars;
    let Some(folder) = apps.on(i).get(n) else { return Ok(()) };
    if bars[i].folded() == Some(&folder.app) {
        return start_away(bars, i, opened, true);
    }
    clear(bars, i, opened)?;
    if bars[i].peeked().is_some() {
        bars[i].peek(room.engine, room.painter, None, &[])?;
    }
    bars[i].folder_open(room.engine, room.painter, room.icons, n, &apps.all)?;
    room.icons.fetch(icons_came);
    Ok(())
}

/// Win and its number: the same, on the monitor the pointer is on. (The number is its place on bar `of`: on another it may have
/// another.)
pub fn toggle_there(room: &mut Tools, of: usize, n: usize, apps: &Apps, opened: &mut Option<(HWND, HWND)>) -> Result<()> {
    let mut at = POINT::default();
    _ = unsafe { GetCursorPos(&mut at) };
    let on = |r: RECT| at.x >= r.left && at.x < r.right && at.y >= r.top && at.y < r.bottom;
    let i = room.bars.iter().position(|b| b.folded().is_some()).unwrap_or_else(|| crate::bar::with_apps(room.bars, |b| on(b.screen.rect)));
    let n = apps.on(of).get(n).and_then(|folder| apps.on(i).iter().position(|b| b.app == folder.app)).unwrap_or(n);
    if room.bars.is_empty() { Ok(()) } else { toggle(room, i, n, apps, opened) }
}

/// A click on app `n` of the folder open on bar `i`: what it does on the bar. The folder goes, in a trial too, which only says it.
pub fn pick(bars: &mut [Bar], i: usize, n: usize, apps: &mut Apps, opened: &mut Option<(HWND, HWND)>, trial: bool) -> Result<()> {
    let Some(app) = apps.under(&bars[i], i, Hit::Inside(n)).cloned() else { return Ok(()) };
    if trial {
        eprintln!("would {}: {}", if app.windows.is_empty() { "start" } else { "go to a window of" }, app.app);
        return start_away(bars, i, opened, true);
    }
    // The folder has had the keyboard: the window in front, for what a click means, is the one that had it before.
    if let Some((_, before)) = *opened {
        apps.fronted(before.0 as isize);
    }
    let click = apps.click(&app);
    // (What comes to the front does so by itself, which Windows allows it while we are there: see `start_does`.)
    start_away(bars, i, opened, matches!(click, Click::Away(_)))?;
    apps.go(&app.app, click);
    Ok(())
}

/// The apps are others: an open folder shows which are open, and one that holds others now, or is none, goes.
// ponytail: it goes and is opened again, also when one app of many was unpinned in it.
pub fn check(bars: &mut [Bar], apps: &Apps, opened: &mut Option<(HWND, HWND)>) -> Result<()> {
    for i in 0..bars.len() {
        let Some(folder) = bars[i].folded() else { continue };
        if apps.list.iter().any(|b| b.app == folder) { bars[i].folder_marks(&apps.all)? } else { start_away(bars, i, opened, true)? }
    }
    Ok(())
}

/// An app dragged out of a folder has been let go: that had closed on the way, and only now does the keyboard go back
/// (with it went the pointer).
pub fn done(e: &Event, bars: &mut [Bar], i: usize, opened: &mut Option<(HWND, HWND)>) -> Result<()> {
    let ours = opened.is_some_and(|(of, _)| of == bars[i].screen.input());
    if matches!(e, Event::Click(..)) && ours && bars[i].opened().is_none() { start_away(bars, i, opened, true) } else { Ok(()) }
}

/// Something happened on bar `i`: an app of its open folder may be on its way out. True: nobody else is to hear of it.
pub fn point(e: &Event, i: usize, room: &mut Room) -> Result<bool> {
    match *e {
        Event::Press(h, x, y) => {
            if room.bars[i].folder_down(x, y) && !room.trial {
                unsafe { _ = SetCapture(h) };
            }
        }
        // (In a trial the clicks are posted: Windows knows of no button down.)
        Event::Move(..) if unsafe { GetKeyState(0x01 /* the left button */) } >= 0 && !room.trial => _ = room.bars[i].folder_up()?,
        Event::Move(_, x, y) => match room.bars[i].folder_move(room.painter, room.icons, x, y)? {
            Pulled::Not => {}
            Pulled::Goes => return Ok(true),
            // From here on it is an app in the hand on the bar, and this move is already that one's.
            Pulled::Out(app) => {
                folders::take_out(room.pins, &app);
                room.bars[i].open(None)?;
                room.refold()?;
                let along = room.bars[i].along_at(x, y);
                room.bars[i].take(app, along);
            }
        },
        Event::Click(..) => {
            if room.bars[i].folder_up()? {
                unsafe { _ = ReleaseCapture() };
                room.bars[i].press(None)?;
                return Ok(true);
            }
        }
        Event::Out(_) | Event::Menu(..) => return Ok(room.bars[i].folder_pulls()),
        _ => {}
    }
    Ok(false)
}

// ---- `--fake-folders`

type Point = (f32, f32);

/// What is on the first bar, for `pretend`: the middle of its buttons, of the apps of the open folder and of its name, of
/// the menu's items; and what is over an app of the folder: that app, and the middle of each picture (none: its name).
#[derive(Clone, Default)]
struct Places {
    buttons: Vec<(String, Point)>,
    inside: Vec<(String, Point)>,
    acts: Vec<(Act, Point)>,
    over: Option<(String, Vec<Point>)>,
}

static PLACES: Mutex<Option<Places>> = Mutex::new(None);

/// The made-up windows, each with the pinned app it is said to be of.
static LENT: Mutex<Vec<(isize, String)>> = Mutex::new(Vec::new());

/// The made-up windows are of the apps they were lent to, and these have no others while it plays.
pub fn lend(open: &mut Vec<wins::Button>) {
    let lent = LENT.lock().unwrap_or_else(|e| e.into_inner());
    if lent.is_empty() {
        return;
    }
    let mut taken = |(window, app): &(isize, String)| {
        let window = open.iter_mut().find_map(|b| b.windows.iter().position(|w| w.hwnd == *window).map(|n| b.windows.remove(n)))?;
        Some(wins::Win { app: app.clone(), ..window })
    };
    let ours: Vec<wins::Win> = lent.iter().filter_map(&mut taken).collect();
    open.retain(|b| !b.windows.is_empty() && !lent.iter().any(|l| wins::same_key(&l.1, &b.app)));
    for window in ours {
        match open.iter_mut().find(|b| b.app == window.app) {
            Some(b) => b.windows.push(window),
            None => open.push(wins::Button { app: window.app.clone(), recent: window.hwnd, windows: vec![window] }),
        }
    }
}

/// `pretend` asked where things are.
pub fn tell(bar: &Bar) {
    let [buttons, inside] = bar.folder_places();
    let middle = |s: Shape| (s.x + s.w / 2.0, s.y + s.h / 2.0);
    let corner = bar.screen.rect;
    let over = bar.peeked().and_then(|(on, windows)| {
        let Hit::Inside(n) = on else { return None };
        let pictures = windows.iter().filter_map(|w| bar.picture_of(*w)).map(middle).map(|(x, y)| (x - corner.left as f32, y - corner.top as f32));
        Some((inside.get(n)?.0.clone(), pictures.collect()))
    });
    let acts = bar.acts().into_iter().map(|(act, s)| (act, middle(s))).collect();
    *PLACES.lock().unwrap_or_else(|e| e.into_inner()) = Some(Places { buttons, inside, acts, over });
}

/// Folders made, walked, named and undone on `bar`, by messages to its own window and nothing of the real pointer's. Each
/// step is said on stderr once it is done: when, what is on the bar after it, in the open folder and over its apps, and how
/// much was painted. An app taken past another makes no folder; one held over another does, and another is put in it; it
/// is opened, and closed by a second click; an app in it clicked; one let go nowhere, which goes back. Then the pointer
/// rests on its apps, two of which have windows made here: their previews come, slide, give way to a name, are gone
/// into, left and clicked; one of those windows asks for the user; the folder is named from its menu, loses an app, and has a
/// sign chosen; and it is undone from its menu. (Some 42 s.)
pub fn pretend(bar: HWND) {
    let bar = bar.0 as isize;
    let short = |key: &str| key.rsplit(['\\', '/']).next().unwrap_or(key).split(['_', '!']).next().unwrap_or_default().to_string();
    lumbak_core::aside::spawn(move || {
        let (started, wait) = (Instant::now(), crate::trial::windows::pause);
        let send = move |message, (x, y): Point| {
            let at = LPARAM((y as i32 as isize) << 16 | (x as i32 as isize & 0xFFFF));
            unsafe { _ = PostMessageW(Some(HWND(bar as _)), message, WPARAM(0), at) };
        };
        let key = move |message, code: usize| unsafe { _ = PostMessageW(Some(HWND(bar as _)), message, WPARAM(code), LPARAM(0)) };
        let places = || {
            post(WM_PLACES);
            wait(80);
            PLACES.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
        };
        let click = |at| {
            send(WM_MOUSEMOVE, at);
            send(WM_LBUTTONDOWN, at);
            wait(80);
            send(WM_LBUTTONUP, at);
            wait(700);
        };
        // As a hand does it: slow, fast, slow.
        let glide = |from: Point, to: Point| {
            for k in 1..=50 {
                let t = k as f32 / 50.0;
                let t = t * t * (3.0 - 2.0 * t);
                send(WM_MOUSEMOVE, (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t));
                wait(12);
            }
        };
        // Held where it ends for so many ms.
        let drag = |from: Point, to: Point, held| {
            send(WM_LBUTTONDOWN, from);
            wait(80);
            glide(from, to);
            wait(held);
            send(WM_LBUTTONUP, to);
            wait(700);
        };
        let of = |app: &str| places().buttons.iter().find(|p| p.0.contains(app) && !is(&p.0)).map(|p| p.1);
        let folder = || places().buttons.into_iter().find(|p| is(&p.0));
        let in_it = |app: &str| places().inside.iter().find(|p| p.0.contains(app)).map(|p| p.1);
        let menu = |item: Act| {
            send(WM_RBUTTONUP, folder()?.1);
            wait(500);
            places().acts.iter().find(|a| a.0 == item).map(|a| a.1)
        };
        let mut painted = PAINTS.load(Relaxed);
        let mut say = |what: &str| {
            let Places { buttons, inside, over, .. } = places();
            let called = |key: &str| Some(bar::own_icons::name_of(key)).filter(|name| !name.is_empty()).map_or(String::new(), |name| format!("“{name}”: "));
            let named: Vec<String> = buttons.iter().map(|(key, _)| if is(key) { format!("[{}{}]", called(key), folders::inside(key).map(short).collect::<Vec<_>>().join(" ")) } else { short(key) }).collect();
            let over = match over {
                Some((app, pictures)) if pictures.is_empty() => format!("the name of {}", short(&app)),
                Some((app, pictures)) => format!("{} pictures of {}", pictures.len(), short(&app)),
                None => "nothing".into(),
            };
            let all = PAINTS.load(Relaxed);
            eprintln!("step {what} [{:.1} s]: painted {}; the bar: {}; open: {}; over it: {over}", started.elapsed().as_secs_f32(), all - painted, named.join(" "), inside.iter().map(|p| short(&p.0)).collect::<Vec<_>>().join(" "));
            painted = all;
        };
        wait(3500); // the load's pill has come
        say("0, as it starts");
        if let (Some(from), Some(to)) = (of("MSEdge"), of("Notepad")) {
            drag(from, (to.0 + 18.0, to.1), 0);
            say("1, Edge taken past two others (no folder)");
        }
        if let (Some(from), Some(to)) = (of("Calculator"), of("Notepad")) {
            drag(from, to, 700);
            say("2, Calculator held over Notepad (a folder)");
        }
        if let (Some(from), Some((_, to))) = (of("Paint"), folder()) {
            drag(from, to, 700);
            say("3, Paint held over the folder (three in it)");
        }
        if let Some((_, at)) = folder() {
            click(at);
            say("4, a click on the folder (open)");
            click(at);
            say("5, a second click (closed)");
            click(at);
        }
        if let Some(at) = in_it("Calculator") {
            click(at);
            say("6, a click on Calculator in it (said over this line; closed)");
        }
        if let Some((_, at)) = folder() {
            click(at);
        }
        if let Some(at) = in_it("Paint") {
            drag(at, (at.0 + 60.0, at.1 - 200.0), 300);
            say("7, Paint let go nowhere (back in the folder, open)");
        }

        // Its apps, with windows of ours: two are Notepad's, one is Calculator's, and Paint has none.
        let app = |name: &str| places().inside.into_iter().find(|p| p.0.contains(name)).map(|p| p.0).unwrap_or_default();
        let (notepad, calculator) = (app("Notepad"), app("Calculator"));
        let made: Vec<HWND> = {
            // (The loop waits for them to be lent before it shows whose they are.)
            let mut lent = LENT.lock().unwrap_or_else(|e| e.into_inner());
            let made: Vec<HWND> = (1..=3).map(crate::trial::windows::window).collect();
            *lent = made.iter().zip([&notepad, &notepad, &calculator]).map(|(h, app)| (h.0 as isize, app.clone())).collect();
            made
        };
        post(WM_WINS);
        wait(700);
        say("8, windows of our own: two of Notepad, one of Calculator (their marks come)");
        // (Nothing of ours is there: neither the bar nor what comes out of it.)
        let mut size = RECT::default();
        _ = unsafe { GetClientRect(HWND(bar as _), &mut size) };
        let away = (size.right as f32 * 0.15, size.bottom as f32 * 0.3);
        if let (Some(first), Some(second), Some(third)) = (in_it("Notepad"), in_it("Calculator"), in_it("Paint")) {
            send(WM_MOUSEMOVE, first);
            wait(200);
            say("9, the pointer rests on Notepad (its name)");
            wait(700);
            say("10, it goes on resting (two pictures in its place)");
            glide(first, second);
            wait(700);
            say("11, it goes to Calculator (they slide, one picture)");
            glide(second, third);
            wait(700);
            say("12, it goes to Paint, which has no window (its name alone)");
            glide(third, second);
            wait(700);
            if let Some(at) = places().over.and_then(|(_, pictures)| pictures.first().copied()) {
                glide(second, at);
                wait(500);
                say("13, back to Calculator and into its picture (it stays, and so does the folder)");
                glide(at, away);
                wait(700);
                say("14, it leaves both (no pictures; the folder stays)");
            }
            glide(away, first);
            wait(700);
            if let Some(at) = places().over.and_then(|(_, pictures)| pictures.last().copied()) {
                glide(first, at);
                click(at);
                say("15, a click on Notepad's other picture (that window in front; both closed)");
            }
        }
        if let Some(h) = made.last() {
            _ = unsafe { FlashWindow(*h, true) };
            wait(700);
            say(&format!("16, Calculator's window asks for the user (the folder's mark is amber; asking: {})", wins::asking().iter().filter(|w| wins::ours(**w)).count()));
        }
        if let Some(at) = menu(Act::Rename) {
            click(at);
            say("17, Rename in the folder's menu (open, its head a field)");
            for unit in "Work".encode_utf16() {
                key(WM_CHAR, unit.into());
                wait(150);
            }
            wait(400);
            key(WM_KEYDOWN, 0x0D /* Enter */);
            wait(700);
            say("18, “Work” typed, and Enter (kept)");
        }
        if let (Some(from), Some(to)) = (in_it("Paint"), of("Store")) {
            drag(from, (to.0 + 18.0, to.1), 0);
            say("19, Paint dragged out past Store (two left in it, and its name)");
        }
        if let (Some(at), Some((key, _))) = (menu(Act::Icon), folder()) {
            click(at);
            say("20, Customize… in its menu (the settings, at Icons, with it chosen)");
            let sign = |sign| {
                let change = bar::own_icons::Change::Sign(folders::own(&key).into(), sign);
                bar::own_icons::ask(bar::own_icons::Ask::Do(change), HWND::default());
                wait(1000);
            };
            sign(Some(folders::SIGNS[1]));
            say("21, a star chosen (its face crosses to it)");
            sign(None);
            say("22, its apps' icons again");
        }
        if let Some(at) = menu(Act::Undo) {
            click(at);
            say("23, undone from its menu (no folder)");
        }
        made.into_iter().for_each(|h| _ = unsafe { DestroyWindow(h) });
        wait(300);
        eprintln!("done [{:.1} s]", started.elapsed().as_secs_f32());
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lent_windows_are_of_the_app_they_were_lent_to_and_it_has_no_others() {
        let window = |hwnd, app: &str| wins::Win { hwnd, title: String::new(), app: app.into(), minimized: false };
        let button = |app: &str, windows: &[isize]| wins::Button { app: app.into(), windows: windows.iter().map(|w| window(*w, app)).collect(), recent: windows[0] };
        *LENT.lock().unwrap() = vec![(1, "a".into()), (2, "a".into()), (3, "b".into())];
        let mut open = vec![button("us", &[3, 2, 1]), button("A", &[8]), button("c", &[9])];
        lend(&mut open);
        assert_eq!(open, [button("c", &[9]), button("a", &[1, 2]), button("b", &[3])]);
    }
}
