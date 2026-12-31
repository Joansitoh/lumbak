use super::super::tests::{at, has, open, tell};
use super::*;
use crate::bar::quick::tiles::hint;
use crate::bar::seen::{Seen, looked_at};
use lumbak_core::settings::{Language, Look, Settings};

const M: u16 = 0x4D;
const E: u16 = 0x45;
const F9: u16 = 0x78;
const MAIL: Shortcut = Shortcut { held: CTRL | ALT, key: M };

/// A Windows where another program has F9, and AltGr+E types €.
fn made_up() -> Windows<'static> {
    Windows { free: &|keys| keys.key != F9, types: &|keys| (keys.held == CTRL | ALT && keys.key == E).then_some('€') }
}

/// Those keys go down one after another, and come up again: what the last one asked for.
fn press(mut to: impl FnMut(usize, u8) -> Option<Asked>, holding: u8, key: u16) -> Option<Asked> {
    let each: Vec<(u8, usize)> = [(CTRL, 0x11), (ALT, 0x12), (SHIFT, 0x10), (WIN, 0x5B)].into_iter().filter(|(one, _)| holding & one != 0).collect();
    let mut now = 0;
    for (one, key) in &each {
        now |= one;
        assert_eq!(to(*key, now), None);
    }
    let asked = to(key.into(), now);
    // (It stays down for a while.)
    assert_eq!((to(key.into(), now), to(usize::from(key) | UP, now)), (None, None));
    for (one, key) in &each {
        now &= !one;
        assert_eq!(to(key | UP, now), None);
    }
    asked
}

#[test]
fn the_first_that_can_be_one_is_kept_and_the_rest_say_why_not() {
    let mut desk = Desk::default();
    let mut own = None;
    for (held, key, asked, says) in [
        (0, M, None, Says::No(No::Bare)),
        (CTRL, M, None, Says::No(No::Common)),
        (WIN, 0x4C, None, Says::No(No::Windows)),
        (ALT, 0x73, None, Says::No(No::Windows)),
        (CTRL | ALT, E, None, Says::Types('€')),
        (0, F9, None, Says::Used),
        (CTRL | ALT, M, Some(MAIL), Says::How),
        // (The same again changes nothing.)
        (CTRL | ALT, M, None, Says::How),
    ] {
        let got = press(|key, held| desk.key(key, held, own, &made_up()), held, key);
        assert_eq!(got, asked.map(|keys| Asked::Give(Some(keys))), "{held} {key:#x}");
        // (Let go, what was wrong is still said; and the field has the tile's own again.)
        assert!(desk.says == says, "{held} {key:#x}");
        assert!(held == 0 || desk.shows == Shows::Kept, "{held} {key:#x}");
        own = own.or(asked);
    }
    // Alone, Backspace and Delete take them out, and Esc and the mouse's button go back.
    let mut of = |key: usize, own| desk.key(key, 0, own, &made_up());
    assert_eq!([of(0x08, own), of(0x2E, own), of(0x2E, None), of(0x1B, None), of(0xA6, own)], [Some(Asked::Give(None)), Some(Asked::Give(None)), None, Some(Asked::Back), Some(Asked::Back)]);
}

/// A program that has the keys takes them before they get here: only their coming up is seen. (And one that was down before, alone,
/// says nothing.)
#[test]
fn what_another_program_took_is_told_by_its_coming_up() {
    let mut desk = Desk::default();
    assert_eq!(desk.key(0x0D | UP, 0, None, &made_up()), None);
    assert!(desk.says == Says::How && desk.shows == Shows::Kept);
    assert_eq!([desk.key(0x11, CTRL, None, &made_up()), desk.key(0x12, CTRL | ALT, None, &made_up()), desk.key(usize::from(M) | UP, CTRL | ALT, None, &made_up())], [None; 3]);
    assert!(desk.says == Says::Used && desk.shows == Shows::Tried(MAIL));
}

/// From its menu it goes among the tray's icons, a click there is for it and not for a program, and with what it opens open
/// the same point puts that away.
#[test]
fn a_tile_is_pinned_to_the_tray() -> Result<()> {
    use lumbak_core::state::State;
    for look in [Look::Islands, Look::Base, Look::Windows10] {
        let chosen = Settings { look, quick_small: vec![Tile::Mail, Tile::Vault, Tile::Ai, Tile::Notes], ..Settings::default() };
        let mut t = if look.flat() { Seen::on(chosen, 1.5, (1400, 1200))? } else { open(chosen, 1.5, (1400, 1200))? };
        let mut state = State::default();
        if !look.flat() {
            let (x, y) = at(&t.bar, Spot::Tile(Tile::Mail)).or_else(|| at(&t.bar, Spot::View(Tile::Mail))).unwrap();
            assert_eq!(t.bar.tile_beneath(x, y), Some(Tile::Mail));
            let on = t.bar.hit(x, y);
            assert!(t.bar.tile_menu(&t.engine, &t.painter, on, Some(Tile::Mail), false, (x, y))?);
            assert_eq!(t.bar.acts().iter().map(|(act, _)| *act).collect::<Vec<_>>(), [menu::Act::Tray(Tile::Mail, true), menu::Act::Keys(Tile::Mail)]);
            looked_at(&t, &format!("tray-{look:?}-menu"))?;
            t.bar.menu_away()?;
            t.bar.open(None)?;
        }
        let all = [Tile::Mail, Tile::Vault, Tile::Ai, Tile::Devices, Tile::Notes, Tile::Calc, Tile::Dark];
        all.iter().for_each(|tile| crate::acts::signs::pin(&mut state, *tile, true, None));
        let sign = |t: &mut Seen, state: &mut State| crate::acts::signs::sign(std::slice::from_mut(&mut t.bar), &t.painter, "\u{E839}\u{E767}", state);
        let known = sign(&mut t, &mut state)?;
        // (What only our own panel has is on no bar of Windows' looks.)
        let there: Vec<Tile> = (0..known.len()).filter_map(|n| crate::acts::signs::tile(&known, n)).collect();
        assert_eq!(there, if look.flat() { vec![Tile::Dark] } else { all.to_vec() });
        looked_at(&t, &format!("tray-{look:?}-pinned"))?;
        if look.flat() {
            continue;
        }
        let icon = t.bar.tray_box(1);
        let (x, y) = ((icon.left + icon.right) as f32 / 2.0 - t.bar.screen.rect.left as f32, (icon.top + icon.bottom) as f32 / 2.0 - t.bar.screen.rect.top as f32);
        assert_eq!(t.bar.hit(x, y), Some(Hit::Tray(1)));
        t.bar.quick_view(Tile::Notes);
        t.bar.open(Some(Panel::Quick))?;
        tell(&mut t, 3)?;
        looked_at(&t, &format!("tray-{look:?}-open"))?;
        // (The panel may stand on the pill's own place: a click there puts it away.)
        assert!(matches!(t.bar.hit(x, y), Some(Hit::Tray(1))) || t.bar.hit(x, y) == Some(Hit::System) && t.bar.on_row((x, y)), "{look:?}");
        crate::acts::signs::pin(&mut state, Tile::Vault, false, None);
        let known = sign(&mut t, &mut state)?;
        // (With the two signs of the system.)
        assert!(known.len() == 8 && !crate::acts::signs::has(&state, Tile::Vault));
    }
    Ok(())
}

/// The panel on what the user has, told again after each thing.
struct Page {
    t: Seen,
    chosen: Settings,
    name: String,
}

impl Page {
    fn told(&mut self, what: &str) -> Result<()> {
        tell(&mut self.t, 3)?;
        self.t.bar.quick_is_sound(what);
        looked_at(&self.t, &format!("keys-{}-{what}", self.name))
    }

    fn give(&mut self, keys: Option<Shortcut>) -> Result<Option<Tile>> {
        let was = shortcut::give(&mut self.chosen.quick_keys, self.t.bar.keys_of().unwrap(), keys);
        self.t.bar.keys_were(was);
        self.t.bar.set(&self.chosen)?;
        Ok(was)
    }

    fn press(&mut self, held: u8, key: u16) -> Option<Asked> {
        press(|key, held| self.t.bar.keys_press(key, held, &made_up()), held, key)
    }

    /// What the field and the line under it say.
    fn says(&self) -> (Vec<String>, String) {
        let Some(Content::Keys(board)) = self.t.bar.quick.body.as_ref().map(|body| &body.content) else { panic!("it isn't open") };
        (board.caps.iter().map(|cap| cap.says.clone()).collect(), board.said.as_ref().map(|(_, says)| says.clone()).unwrap_or_default())
    }
}

fn walk(language: Language, scale: f32) -> Result<()> {
    let quick_keys = vec![(Tile::Sound, Shortcut { held: CTRL | SHIFT, key: 0x53 }), (Tile::Dark, MAIL), (Tile::Load, Shortcut { held: CTRL | ALT | SHIFT | WIN, key: 0x79 })];
    let chosen = Settings { look: Look::Islands, quick_small: vec![Tile::Mail, Tile::Dark, Tile::Load, Tile::Night], quick_keys, ..Settings::default() };
    let t = open(chosen.clone(), scale, ((560.0 * scale) as i32, (840.0 * scale) as i32))?;
    let mut page = Page { t, chosen, name: format!("{language:?}-{}", scale * 100.0) };

    // A press on one of the user's tiles that doesn't move it; one on what there is to add adds it, as always.
    page.t.bar.quick_edit(true);
    page.told("1-edited")?;
    let (x, y) = at(&page.t.bar, Spot::Hold(Tile::Mail)).unwrap();
    page.t.bar.grab(x, y)?;
    page.t.bar.drag(x + 1.0, y)?;
    assert_eq!(page.t.bar.tile_pressed(), Some(Tile::Mail));
    assert!(page.t.bar.tile_dropped().is_none());
    let new = page.t.bar.quick.spots.iter().find_map(|(_, spot)| if let Spot::Add(tile) = spot { Some(*tile) } else { None }).unwrap();
    let (x, y) = at(&page.t.bar, Spot::Add(new)).unwrap();
    page.t.bar.grab(x, y)?;
    assert_eq!((page.t.bar.tile_pressed(), page.t.bar.tile_dropped()), (None, Some(Change::Add(new, false))));

    page.t.bar.keys_open(Tile::Mail);
    page.told("2-none")?;
    assert!(page.t.bar.keys_of() == Some(Tile::Mail) && !page.t.bar.editing() && has(&page.t.bar, Spot::Back) && !has(&page.t.bar, Spot::Unkey));
    assert_eq!(page.says().0, [asks()]);

    // As they go down; what can't be; and another tile's, which are this one's now.
    assert_eq!((page.t.bar.keys_press(0x11, CTRL, &made_up()), page.t.bar.keys_press(0x10, CTRL | SHIFT, &made_up())), (None, None));
    page.told("3-held")?;
    assert_eq!(page.says().0, held(CTRL | SHIFT));
    assert_eq!(page.t.bar.keys_press(0x11 | UP, 0, &made_up()), None);
    assert_eq!((page.t.bar.keys_press(0x11, CTRL, &made_up()), page.t.bar.keys_press(M.into(), CTRL, &made_up())), (None, None));
    page.told("4-common")?;
    assert_eq!(page.says(), (vec!["Ctrl".to_string(), "M".into()], line(Says::No(No::Common), false).0));
    assert_eq!((page.t.bar.keys_press(usize::from(M) | UP, CTRL, &made_up()), page.t.bar.keys_press(0x11 | UP, 0, &made_up())), (None, None));
    assert_eq!(page.press(CTRL | ALT, M), Some(Asked::Give(Some(MAIL))));
    assert_eq!(page.give(Some(MAIL))?, Some(Tile::Dark));
    page.told("5-taken")?;
    assert_eq!(page.says(), (caps(MAIL), line(Says::Was(Tile::Dark), true).0));
    assert!(has(&page.t.bar, Spot::Unkey) && shortcut::of(&page.chosen.quick_keys, Tile::Dark).is_none());
    // Told again nothing is new.
    tell(&mut page.t, 3)?;
    assert!(page.t.bar.quick.parts.iter().all(|p| !p.new));

    // Back it is where it was, and the tile says them.
    page.t.bar.quick_back();
    page.told("6-back")?;
    assert!(page.t.bar.editing() && !page.t.bar.viewing() && page.t.bar.keys_of().is_none());

    // From outside the edit mode, back is the first view; and taken out there are none.
    page.t.bar.quick_edit(false);
    page.told("7-first")?;
    let (x, y) = at(&page.t.bar, Spot::Tile(Tile::Mail)).unwrap();
    assert_eq!(page.t.bar.tile_beneath(x, y), Some(Tile::Mail));
    page.t.bar.keys_open(Tile::Mail);
    page.told("8-has")?;
    assert_eq!(page.press(0, 0x08), Some(Asked::Give(None)));
    assert_eq!(page.give(None)?, None);
    page.told("9-out")?;
    assert!(!has(&page.t.bar, Spot::Unkey) && page.says().0 == [asks()] && page.t.bar.tile_beneath(x, y).is_none());
    page.t.bar.quick_back();
    page.told("10-first")?;
    assert!(!page.t.bar.editing() && !page.t.bar.viewing());
    Ok(())
}

#[test]
fn keys_are_given_from_the_edit_mode_taken_from_another_tile_and_taken_out() -> Result<()> {
    for (language, scale) in [(Language::En, 1.0), (Language::Es, 1.0), (Language::En, 1.5), (Language::Es, 1.5)] {
        crate::lang::choose(language);
        walk(language, scale)?;
    }
    crate::lang::choose(Language::En);
    Ok(())
}

/// Whatever is said has room, and so have the most keys there can be, in each language.
#[test]
fn all_of_it_fits() -> Result<()> {
    for language in crate::lang::measured().into_iter().map(|l| l.0) {
        crate::lang::choose(language);
        let t = open(Settings::default(), 1.0, (560, 840))?;
        let (inner, bar) = (WIDE - 2.0 * EDGE, &t.bar);
        let mut all: Vec<Says> = vec![Says::How, Says::No(No::Bare), Says::No(No::Common), Says::No(No::Windows), Says::Types('W'), Says::Used];
        all.extend(Tile::ALL.map(|(tile, _)| Says::Was(tile)));
        for (what, _) in all.into_iter().flat_map(|says| [line(says, true), line(says, false)]) {
            assert!(crate::lang::fits(&what, bar.dim.measure(&what)?.0, inner), "{what}");
        }
        for keys in (0x08..0xFF).filter_map(|key| Shortcut::new(15, key)) {
            let caps = caps(keys);
            let mut wide = NEXT * (caps.len() - 1) as f32;
            for cap in &caps {
                wide += (bar.face.measure(cap)?.0.ceil() + 2.0 * PAD).max(CAP);
            }
            assert!(wide <= inner - 8.0, "{caps:?}: {wide}");
        }
        let (name, chip) = (bar.title.measure(told(Tile::Keys).1)?.0, bar.face.measure(unkey())?.0 + 26.0);
        assert!(crate::lang::fits(told(Tile::Keys).1, SIGN + 20.0 + 2.0 * NEAR + name + chip, inner));
        let done = bar.face.measure(crate::say("Done", "Listo"))?.0 + 26.0;
        assert!(crate::lang::fits(hint(), bar.dim.measure(hint())?.0 + 8.0 + done, inner), "{}", hint());
    }
    crate::lang::choose(Language::En);
    Ok(())
}
