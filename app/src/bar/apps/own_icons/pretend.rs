//! The trial of the icons of one's own: made-up pictures, given and taken away by itself.
use super::*;

/// A made-up program: it has no icon but the one it is given.
pub(super) const NOBODY: &str = r"C:\made-up\Paint pot.exe";

/// What a trial does with a made-up pointer on the settings' page: roll it to the look of all or to the app chosen;
/// press the free colour of the look of all; take the square, the strip of hues or the glow of the app's own look so
/// much of the way (in hundredths), and let go; type; and Esc.
#[derive(Clone, Copy)]
pub enum Hand {
    All,
    App,
    Free,
    Shades(u8),
    Hues(u8),
    Glow(u8),
    Up,
    Type(u16),
    Esc,
}

/// The hand does that now.
pub(super) fn hand(what: Hand) {
    HANDS.lock().unwrap().push(what);
    post(WM_PLAY_ICONS);
}

/// In place of the dialog, a picture or a folder drawn for the occasion, chosen at once.
pub(super) fn made_up_answer(ask: Ask) {
    let Some(dir) = MADE_UP.get() else { return eprintln!("would ask for a picture, or a folder, for {ask:?}") };
    match draw(dir) {
        Ok((picture, pack)) => tell(answered(ask.clone(), if matches!(ask, Ask::Pack | Ask::Folder(_)) { pack } else { picture })),
        Err(e) => eprintln!("the made-up pictures weren't drawn: {e}"),
    }
}

/// A picture, and a pack named each of the ways a file can be: by an app's id, its package, its last word, its
/// program. The others of `made_up_pins` have none.
pub(super) fn draw(dir: &Path) -> io::Result<(String, String)> {
    let pack = dir.join("pack");
    std::fs::create_dir_all(&pack)?;
    let picture = dir.join("chosen.ico");
    std::fs::write(&picture, disc([240, 120, 30]))?;
    let files = [("MSEdge", [40, 170, 90]), ("Microsoft.WindowsCalculator", [170, 60, 200]), ("explorer", [230, 60, 70]), ("paint-pot", [30, 140, 230])];
    for (name, tint) in files {
        std::fs::write(pack.join(name).with_added_extension("ico"), disc(tint))?;
    }
    Ok((picture.to_string_lossy().into(), pack.to_string_lossy().into()))
}

/// An .ico with a disc of that colour, clear around it.
fn disc([r, g, b]: [u8; 3]) -> Vec<u8> {
    const SIDE: u32 = 96;
    let (pixels, mask) = (SIDE * SIDE * 4, SIDE * SIDE.div_ceil(32) * 4);
    let mut ico = vec![0, 0, 1, 0, 1, 0, SIDE as u8, SIDE as u8, 0, 0, 1, 0, 32, 0];
    // Where the picture is, and its header (its height counts the mask).
    for word in [40 + pixels + mask, 22, 40, SIDE, 2 * SIDE, 1 | 32 << 16, 0, pixels + mask, 0, 0, 0, 0] {
        ico.extend(word.to_le_bytes());
    }
    let middle = SIDE as f32 / 2.0;
    for i in 0..SIDE * SIDE {
        let (x, y) = ((i % SIDE) as f32 + 0.5 - middle, (i / SIDE) as f32 + 0.5 - middle);
        let seen = (middle - x.hypot(y)).clamp(0.0, 1.0);
        ico.extend([b, g, r, (255.0 * seen) as u8]);
    }
    ico.resize(ico.len() + mask as usize, 0);
    ico
}

/// A made-up run of it all over `pins`, the bar's apps (each step is said on stderr, with where the icon of each app
/// would come from after it): one app's icon is changed, and changed again; one's that has none; a picture that is
/// gone; a pack, under the icons chosen, and alone; the pack taken away; and a change on top of another. Then the look of
/// them all: one colour, half of another, a plate behind, its border, its glow, smaller, a colour that isn't offered; an
/// app left out of it, and with a look of its own; and nothing again. With the settings' page open, a made-up hand picks
/// a colour on it and drags a slider.
pub fn pretend(pins: Vec<String>) {
    // (The steps at which the settings' page is rolled, or taken by hand.)
    const WHITE: &str = "all in white";
    const FREE: &str = "a colour that isn't offered";
    const PLAIN: &str = "the first app without any of it";
    const OWN: &str = "and with a look of its own";
    let Some(dir) = MADE_UP.get() else { return eprintln!("--fake-icons draws its pictures in the folder of --data: there is none") };
    lumbak_core::aside::spawn(move || {
        unsafe { _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let wait = |ms| std::thread::sleep(Duration::from_millis(ms));
        let (picture, pack) = match draw(dir) {
            Ok(drawn) => drawn,
            Err(e) => return eprintln!("the made-up pictures weren't drawn: {e}"),
        };
        let Some(first) = pins.first() else { return };
        let app = |app: &str, file: Option<&str>| Change::App(app.into(), file.map(String::from));
        let other = Path::new(&pack).join("MSEdge.ico").to_string_lossy().into_owned();
        let green = IconLook { tint: Tint::Fixed([95, 214, 168]), strength: 50, ..IconLook::NONE };
        let plated = IconLook { plate: Tint::Fixed(DARK), ..green };
        let lined = IconLook { border: Tint::Accent, thick: 8, ..plated };
        let lit = IconLook { glow: 90, ..lined };
        let small = IconLook { scale: 75, ..lit };
        let own = IconLook { tint: Tint::Fixed([255, 92, 138]), plate: Tint::Fixed(LIGHT), round: 100, border: Tint::Fixed([255, 92, 138]), glow: 100, ..IconLook::NONE };
        let steps = [
            ("the first app has a picture", vec![app(first, Some(&picture))]),
            ("and another", vec![app(first, Some(&other))]),
            ("the made-up app, which had a letter, has one", vec![app(NOBODY, Some(&picture))]),
            ("a picture that is gone: the app's own", vec![app(first, Some(r"C:\made-up\gone.png"))]),
            ("the first app has a picture again", vec![app(first, Some(&picture))]),
            ("a pack: what was chosen wins over it", vec![Change::Pack(Some(pack.clone()))]),
            ("the first app's is put back: the pack's", vec![app(first, None)]),
            ("all are put back: the pack alone", vec![Change::AllBack]),
            ("the pack is taken away: their own", vec![Change::Pack(None)]),
            ("two at once", vec![Change::Pack(Some(pack.clone())), app(first, Some(&picture))]),
            ("and nothing left", vec![Change::Pack(None), Change::AllBack]),
            (WHITE, vec![Change::Look(IconLook { tint: Tint::Fixed([255; 3]), ..IconLook::NONE })]),
            ("half of a green", vec![Change::Look(green)]),
            ("on a dark plate", vec![Change::Look(plated)]),
            ("with a border", vec![Change::Look(lined)]),
            ("that glows", vec![Change::Look(lit)]),
            ("smaller", vec![Change::Look(small)]),
            (FREE, vec![Change::Look(IconLook { tint: Tint::Fixed([240, 110, 30]), ..small })]),
            (PLAIN, vec![Change::Plain(first.clone(), true)]),
            (OWN, vec![Change::Given(first.clone(), own, true)]),
            ("and all as they were", vec![Change::Look(IconLook::NONE), Change::AllBack]),
        ];
        // From one place to another in so many steps, as a hand goes; and it lets go.
        let drag = |to: fn(u8) -> Hand, from: u8, end: u8| {
            for n in 0..=12 {
                hand(to((from as i32 + (end as i32 - from as i32) * n / 12) as u8));
                wait(40);
            }
            hand(Hand::Up);
            wait(300);
        };
        wait(3000);
        for (what, changes) in steps {
            eprintln!("step {what}");
            match what {
                WHITE => hand(Hand::All),
                PLAIN => hand(Hand::App),
                _ => {}
            }
            changes.into_iter().for_each(tell);
            wait(1300);
            if what == FREE {
                eprintln!("step on the page, a colour by hand: another hue, another shade, and typed");
                hand(Hand::Free);
                wait(500);
                drag(Hand::Hues, 10, 80);
                drag(Hand::Shades, 95, 40);
                for unit in "7c5cff".encode_utf16() {
                    hand(Hand::Type(unit));
                    wait(70);
                }
                wait(400);
                hand(Hand::Esc);
                wait(400);
            } else if what == OWN {
                eprintln!("step on the page, its own glow by hand");
                drag(Hand::Glow, 95, 10);
                drag(Hand::Glow, 10, 95);
            }
            for app in &pins {
                if let Some(file) = files(app).iter().find(|file| file.is_file()) {
                    eprintln!("  {}: {}", wins::name(app, None), file.display());
                }
            }
        }
        eprintln!("step the end");
    });
}
