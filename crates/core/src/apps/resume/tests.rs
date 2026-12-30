use super::*;

const FULL: Area = Area { left: 0, top: 0, right: 1920, bottom: 1080 };
const PLACE: Place = Place { area: Area { left: 100, top: 50, right: 900, bottom: 650 }, maximised: false, minimised: false, monitor: FULL, dpi: 96 };

fn monitor(left: i32, w: i32, h: i32, dpi: u32) -> Monitor {
    Monitor { all: Area { left, top: 0, right: left + w, bottom: h }, work: Area { left, top: 0, right: left + w, bottom: h - 48 }, dpi }
}

fn at(left: i32, top: i32, right: i32, bottom: i32) -> Place {
    Place { area: Area { left, top, right, bottom }, ..PLACE }
}

fn some(n: usize) -> App {
    App { id: format!("C:\\Apps\\app {n}.exe"), places: vec![PLACE] }
}

fn folder(name: &str) -> std::path::PathBuf {
    let dir = store::default_dir().join(name);
    _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn ids(apps: &[App]) -> Vec<&str> {
    apps.iter().map(|a| &*a.id).collect()
}

#[test]
fn what_was_kept_is_read_once_and_only_in_another_session() {
    let dir = folder("resume");
    let apps = [some(1), App { id: "shell:AppsFolder\\Some.App_x!Main | é".into(), places: vec![Place { maximised: true, minimised: true, dpi: 144, ..at(-1920, -7, -20, 900) }, PLACE] }];
    save(&dir, 10, &apps).unwrap();
    assert_eq!(take(&dir, Some(11)), apps);
    assert_eq!(take(&dir, Some(11)), [], "once");
    for session in [Some(10), None] {
        save(&dir, 10, &apps).unwrap();
        assert_eq!(take(&dir, session), []);
        assert!(!dir.join(FILE).exists());
    }
    // With nothing open, not even the file of another day stays.
    save(&dir, 10, &apps).unwrap();
    save(&dir, 11, &[]).unwrap();
    assert!(!dir.join(FILE).exists());
    forget(&dir).unwrap();
}

#[test]
fn a_file_that_makes_no_sense_is_none() {
    let dir = folder("resume-bad");
    let long = vec![b'#'; LONGEST as usize + 1];
    for bad in [&b"\xff\xfe\0"[..], b"", b"session = 1", b"apps = [\"\"]", b"session = \"x\"\napps = []", b"[[[[", &long] {
        fs::write(dir.join(FILE), bad).unwrap();
        assert_eq!(take(&dir, Some(2)), []);
        assert!(!dir.join(FILE).exists());
    }
}

#[test]
fn only_the_lines_that_hold_are_believed() {
    let good = "0|0|0|9|9|0|0|1920|1080|96|C:\\a.exe";
    assert!(window(good).is_some());
    let max = i32::MAX;
    for bad in [
        "", "|", "0|0|0|9|9", "x|0|0|9|9|0|0|9|9|96|C:\\a.exe",
        &format!("0|0|0|{max}|9|0|0|9|9|96|C:\\a.exe"),
        "0|9|0|0|9|0|0|9|9|96|C:\\a.exe",
        "0|0|0|9|9|0|0|0|9|96|C:\\a.exe",
        "0|0|0|9|9|0|0|9|9|0|C:\\a.exe",
        "0|0|0|9|9|0|0|9|9|96|",
    ] {
        assert_eq!(window(bad), None, "{bad}");
    }
}

#[test]
fn only_what_a_taskbar_starts() {
    for good in ["C:\\Program Files\\A\\a.EXE", "shell:AppsFolder\\A.B_c!D"] {
        assert!(starts(good), "{good}");
    }
    let long = format!("C:\\{}.exe", "a".repeat(ID));
    for bad in ["", "é", "a.exe", "proc:a.exe", "hwnd:12", "\\\\other\\share\\a.exe", "C:\\a.bat", "C:\\a.exe /x", "http://a/b.exe", "shell:startup", "C:\\a\n.exe", &long] {
        assert!(!starts(bad), "{bad}");
    }
}

#[test]
fn no_more_than_so_many_and_each_once() {
    let line = |n: usize| format!("\"0|0|0|9|9|0|0|9|9|96|{}\"", store_path(n));
    fn store_path(n: usize) -> String {
        format!("C:\\\\{n}.exe")
    }
    let file = |of: Vec<String>| format!("session = 1\napps = [{}]", of.join(", "));
    assert_eq!(parse(&file((0..200).map(line).collect()), 2).unwrap().len(), MOST);
    assert_eq!(parse(&file(vec![line(1), line(1).to_uppercase(), line(2)]), 2).unwrap().len(), 2);
}

#[test]
fn a_window_goes_back_where_it_was() {
    let there = [monitor(0, 1920, 1080, 96), monitor(1920, 2560, 1440, 144)];
    assert_eq!(put(&PLACE, &there), Some(PLACE.area));
    // Partly out of its monitor, or over two, as the user left it.
    for place in [at(-7, 0, 960, 1040), at(1500, 100, 2700, 900)] {
        assert_eq!(put(&place, &there), Some(place.area));
    }
    assert_eq!(put(&PLACE, &[]), None);
}

#[test]
fn with_its_monitor_gone_it_goes_to_the_nearest_the_same_to_the_eye() {
    let second = Place { monitor: Area { left: 1920, top: 0, right: 4480, bottom: 1440 }, dpi: 144, ..at(2070, 150, 3270, 1050) };
    assert_eq!(put(&second, &[monitor(0, 1920, 1080, 96)]), Some(Area { left: 100, top: 100, right: 900, bottom: 700 }));
    // Moved, it goes with it; and with fewer px, it is no bigger than what is free.
    let moved = Monitor { all: Area { left: -2560, top: 0, right: 0, bottom: 1440 }, work: Area { left: -2560, top: 0, right: 0, bottom: 1392 }, dpi: 144 };
    assert_eq!(put(&second, &[monitor(0, 1920, 1080, 96), moved]).unwrap().left, 100, "the nearest");
    assert_eq!(put(&second, &[moved]), Some(Area { left: -2410, top: 150, right: -1210, bottom: 1050 }));
    assert_eq!(put(&at(0, 0, 1900, 1000), &[monitor(0, 1280, 720, 96)]), Some(Area { left: 0, top: 0, right: 1280, bottom: 672 }));
}

/// Whatever the file says, and whatever monitors there are, all of it or its title is in sight.
#[test]
fn a_window_is_never_out_of_sight() {
    let monitors = [monitor(0, 1920, 1080, 96), monitor(-1280, 1280, 1024, 240)];
    let ends = [-FAR, -3000, -1, 0, 500, 5000, FAR - 1];
    for (left, top) in ends.into_iter().flat_map(|x| ends.map(|y| (x, y))) {
        for (w, h) in [(1, 1), (800, 600), (FAR, FAR)] {
            for (old, dpi) in [(FULL, 96), (Area { left: -FAR, top: -FAR, right: FAR, bottom: FAR }, 48), (Area { left: 9000, top: 9000, right: 9001, bottom: 9001 }, 960)] {
                for maximised in [false, true] {
                    let place = Place { maximised, monitor: old, dpi, ..at(left, top, (left + w).min(FAR), (top + h).min(FAR)) };
                    let to = put(&place, &monitors).unwrap();
                    let title = ((to.left + to.right) / 2, to.top + 16);
                    let inside = |m: &Monitor| to.left >= m.work.left && to.right <= m.work.right && to.top >= m.work.top && to.bottom <= m.work.bottom;
                    assert!(monitors.iter().any(|m| m.work.has(title) || inside(m)), "{place:?}: {to:?}");
                }
            }
        }
    }
}

#[test]
fn what_closed_as_the_session_ended_counts_and_what_the_user_closed_does_not() {
    let (now, mut m) = (Instant::now(), Memory::default());
    let after = |s| now + Duration::from_secs(s);
    m.saw(vec![some(1), some(2), some(3)], false, now);
    m.saw(vec![some(2), some(3)], false, after(10));
    assert_eq!(ids(&m.last(after(20))), ids(&[some(2), some(3)]));
    m.saw(vec![some(3)], false, after(30));
    // The end is heard two seconds later, and is long in coming.
    m.saw(vec![some(3)], true, after(32));
    m.saw(vec![], true, after(60));
    assert_eq!(ids(&m.last(after(90))), ids(&[some(2), some(3)]));
    // It is called off: they were closed, whoever did it.
    m.saw(vec![some(3)], false, after(100));
    assert_eq!(ids(&m.last(after(110))), ids(&[some(3)]));
}

#[test]
fn the_last_place_of_a_window_is_the_one_kept() {
    let (now, mut m) = (Instant::now(), Memory::default());
    m.saw(vec![some(1)], false, now);
    let moved = App { places: vec![at(0, 0, 10, 10)], ..some(1) };
    m.saw(vec![moved.clone()], true, now);
    assert_eq!(m.last(now), [moved]);
}

#[test]
fn a_window_that_closed_as_the_session_ended_keeps_its_place() {
    let (now, mut m) = (Instant::now(), Memory::default());
    let two = App { places: vec![PLACE, at(0, 0, 10, 10)], ..some(1) };
    m.saw(vec![two.clone()], false, now);
    m.saw(vec![some(1)], true, now);
    assert_eq!(m.last(now), [two.clone()]);
    // Before that, it was the user.
    let mut m = Memory::default();
    m.saw(vec![two], false, now);
    m.saw(vec![some(1)], false, now);
    assert_eq!(m.last(now), [some(1)]);
}

/// The windows that are open, each of the app with the number of its tens.
fn open(those: &[isize]) -> impl Fn(&str) -> Vec<isize> {
    let those = those.to_vec();
    move |id| those.iter().copied().filter(|n| some(*n as usize / 10).id == id).collect()
}

#[test]
fn a_few_at_a_time_and_each_window_to_its_place() {
    let now = Instant::now();
    let opens = |n: usize| Do::Open(some(n).id);
    let mut b = Back::new((1..=7).map(some).collect(), WAIT, now);
    // One opened by itself: it isn't asked for, and with a Yes it goes to its place.
    assert_eq!(b.look(open(&[20]), now), []);
    assert_eq!(b.asks(open(&[20])).len(), 6);
    assert_eq!(b.yes(open(&[20]), now), [opens(1), opens(3), opens(4), opens(5), Do::Put(20, PLACE)]);
    assert_eq!(b.yes(open(&[20]), now), [], "a second click is nothing");
    assert_eq!(b.opening(), Some((&*some(1).id, 1, 6)));
    assert_eq!(b.look(open(&[20]), now), []);
    assert_eq!(b.look(open(&[20, 30]), now), [opens(6), Do::Put(30, PLACE)]);
    assert_eq!(b.opening(), Some((&*some(1).id, 2, 6)));
    // Those that bring nothing leave their turn to the rest, and have their place if they come later.
    let late = now + WAIT;
    assert_eq!(b.look(open(&[20, 30]), late), [opens(7), Do::Put(20, PLACE), Do::Put(30, PLACE)]);
    assert_eq!(b.look(open(&[20, 30, 10, 70]), late), [Do::Put(10, PLACE), Do::Put(70, PLACE)]);
    assert!(b.opening().is_none() && !b.over());
    b.look(open(&[]), late + WATCHED);
    assert!(b.over());
}

#[test]
fn each_window_has_a_place_and_the_one_that_only_loads_leaves_it() {
    let now = Instant::now();
    let other = at(0, 0, 10, 10);
    let mut b = Back::new(vec![App { places: vec![PLACE, other], ..some(1) }], WAIT, now);
    assert_eq!(b.yes(open(&[]), now), [Do::Open(some(1).id)]);
    assert_eq!(b.look(open(&[11]), now), [Do::Put(11, PLACE)]);
    assert_eq!(b.look(open(&[12]), now), [Do::Put(12, PLACE)]);
    assert_eq!(b.look(open(&[12, 13, 14]), now), [Do::Put(13, other)]);
    // Once more each, and then they are the user's.
    assert_eq!(b.until(), now + AGAIN);
    assert_eq!(b.look(open(&[12, 13, 14]), now + AGAIN), [Do::Put(12, PLACE), Do::Put(13, other)]);
    assert_eq!(b.look(open(&[12, 13, 14]), now + 2 * AGAIN), []);
}

#[test]
fn the_question_goes_by_itself() {
    let now = Instant::now();
    let mut b = Back::new(vec![some(1)], WAIT, now);
    b.look(open(&[]), now + ASKED - Duration::from_millis(1));
    assert!(!b.over());
    b.look(open(&[]), now + ASKED);
    assert!(b.over());
    // With nothing left to open there is no question: it goes to its place.
    let mut b = Back::new(vec![some(1)], WAIT, now);
    assert_eq!(b.look(open(&[10]), now), [Do::Put(10, PLACE)]);
    assert!(b.asks(open(&[10])).is_empty() && b.opening().is_none());
}
