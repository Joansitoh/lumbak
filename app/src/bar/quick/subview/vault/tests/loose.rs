//! The passwords off their bar: the same view, and all that keeps it safe with it.
use super::*;
use lumbak_compose::Sound;

const ROOMY: (f32, (i32, i32)) = (1.0, (1500, 900));

/// The vaults of another, counting how many times they were said to be used.
struct Counts(Fake, usize);

impl Holds for Counts {
    fn told(&self) -> Vec<Vault> { self.0.told() }
    fn asks(&mut self, id: u32, what: Ask, click: Option<Click>) { self.0.asks(id, what, click) }
    fn came(&mut self) { self.0.came() }
    fn used(&mut self) { self.1 += 1 }
}

/// What the loop does as the pin is pressed: from now on the trial's bar is the free one, still where the panel was, and the bar they left comes back.
fn leaves(p: &mut Trial) -> Result<Bar> {
    let (sound, was) = (Sound::new(&p.t.painter)?, p.t.bar.panel_at(Panel::Quick));
    let mut free = Bar::free_view(&p.t.engine, &p.t.painter, &sound, &p.t.bar, p.t.bar.loose())?;
    free.docks();
    free.take_vault(&mut p.t.bar);
    p.t.bar.emptied()?;
    let docked = std::mem::replace(&mut p.t.bar, free);
    // Its pill is a pill at once: nothing of the panel is seen to go under the card, which is seen through. (On one bar that is a glass of its own.)
    let (pill, left) = (docked.shapes()[crate::bar::Part::Status as usize], docked.glass_of(Panel::Quick));
    assert!(std::ptr::eq(left, &docked.status) && left.to() == pill && (docked.apart() || left.now() == pill) && docked.quick.parts.is_empty(), "{:?} for {pill:?}", left.now());
    p.t.bar.vaults(&*p.vaults);
    tell(&mut p.t, 3)?;
    assert!(!p.desk().veiled);
    p.t.bar.opens_view()?;
    assert!(p.desk().veiled, "no capture has it before it is seen");
    p.t.bar.rise()?;
    p.t.bar.fade_player(false)?;
    p.t.bar.quick_is_sound("free");
    let (glass, laid) = (&p.t.bar.status, p.t.bar.quick_size());
    assert!(glass.now() == was && glass.to() == was && laid == (was.w, was.h), "it takes the panel's place: {was:?}, {:?}, {laid:?}", glass.now());
    Ok(docked)
}

/// And once it has faded out there, off the bar.
fn off(p: &mut Trial) -> Result<Bar> {
    let docked = leaves(p)?;
    comes(p, &docked)?;
    Ok(docked)
}

fn comes(p: &mut Trial, docked: &Bar) -> Result<()> {
    let at = crate::acts::float::within(docked, p.t.bar.small_at());
    p.t.bar.unmoors(docked.sea(), at)?;
    p.t.bar.vaults(&*p.vaults);
    tell(&mut p.t, 3)?;
    p.t.bar.opens_view()?;
    p.t.bar.comes_at(at)
}

/// With both bars, the end of a turn of the loop.
fn turns(p: &mut Trial, docked: &mut Bar) -> Result<Due> {
    let due = p.seen.look(&mut [docked, &mut p.t.bar], &mut *p.vaults);
    if due.tell {
        docked.vaults(&*p.vaults);
        p.tell()?;
    }
    Ok(due)
}

fn on_screen(p: &Trial) {
    let (at, (w, h)) = (p.t.bar.at(), p.t.bar.screen.size());
    assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= w && at.y + at.h <= h, "{at:?} in {w} x {h}");
}

/// They go with all they had, once: the page, the entry, what was looked for and where the list was; and the bar has nothing of them. The pin
/// that took them off is by where it was (no lower: the card keeps off the bar), and puts them back.
#[test]
fn they_go_and_come_back_whole() -> Result<()> {
    for (look, edge, sized) in [(Look::Islands, Edge::Bottom, ROOMY), (Look::Base, Edge::Left, (1.5, (1900, 1200))), (Look::Islands, Edge::Top, (2.0, (1920, 1080)))] {
        let mut p = Trial::new(look, edge, sized, Box::new(Fake::new("open", 40)), "")?;
        assert!(p.has(Act::Free(true)) && !p.has(Act::Free(false)) && !p.has(Act::Shut));
        p.types("a")?;
        let found = p.desk().found.len();
        assert!(p.t.bar.quick_rolls(&p.t.painter, { let at = p.t.bar.panel_at(Panel::Quick); (at.x + at.w / 2.0, at.y + at.h / 2.0) }, -1.0)?);
        let rolled = p.t.bar.quick.body.as_ref().unwrap().roll.to();
        p.does(Act::Row(3))?;
        let (tag, pin) = (p.desk().open.unwrap().at.tag, p.t.bar.quick_spot(Spot::Vault(Act::Free(true))).unwrap());

        let mut docked = off(&mut p)?;
        let left = &docked.quick.vault;
        assert!(left.told.is_empty() && left.found.is_empty() && left.open.is_none() && left.query.text().is_empty() && !docked.vaulting() && docked.quick.parts.is_empty() && docked.quick.body.is_none());
        assert!(docked.quick.vault.lock == Some(Locked::No), "its tile still says how they are");
        turns(&mut p, &mut docked)?;
        on_screen(&p);
        assert!(p.t.bar.vaulting() && p.t.bar.floats() && p.page() == Page::Item && p.desk().open.unwrap().at.tag == tag && p.desk().found.len() == found && p.desk().query.text() == "a");
        assert!(p.has(Act::Free(false)) && !p.has(Act::Free(true)) && !p.has(Act::Shut) && has(&p.t.bar, Spot::Back));
        let now = p.t.bar.quick_spot(Spot::Vault(Act::Free(false))).unwrap();
        let bar = docked.thickness() as f32 + p.t.bar.px(8.0);
        assert!((now.x - pin.x).abs() <= bar && (now.y - pin.y).abs() <= bar, "{look:?} {edge:?} {pin:?} {now:?}");
        // A click is where it is seen.
        assert!(p.t.bar.hit(now.x + 4.0, now.y + 4.0) == Some(Hit::Quick(Spot::Vault(Act::Free(false)), 0.0)) || matches!(p.t.bar.hit(now.x + 4.0, now.y + 4.0), Some(Hit::Quick(Spot::Vault(Act::Free(false)), _))));
        // To the list, where it was; and there what puts it away is in the place of going back.
        assert!(p.t.bar.vault_back());
        p.tell()?;
        assert!(p.page() == Page::List && p.t.bar.quick.body.as_ref().unwrap().roll.to() == rolled);
        assert!(!p.t.bar.vault_back() && p.has(Act::Shut) && !has(&p.t.bar, Spot::Back) && p.t.bar.vaulting());

        p.does(Act::Row(1))?;
        let mut free = std::mem::replace(&mut p.t.bar, docked);
        p.t.bar.take_vault(&mut free);
        p.tell()?;
        p.t.bar.open(Some(Panel::Quick))?;
        p.tell()?;
        assert!(p.t.bar.vaulting() && p.page() == Page::Item && p.has(Act::Free(true)) && p.desk().query.text() == "a" && free.quick.vault.told.is_empty());
    }
    Ok(())
}

/// It is there and nobody does anything: the vaults aren't used. They lock, and it stays, with nothing of them and the way to open them again.
#[test]
fn being_there_is_no_use_and_a_lock_leaves_nothing() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, ROOMY, Box::new(Fake::new("open", 40)), "loose-lock")?;
    p.does(Act::Row(2))?;
    let mut docked = off(&mut p)?;
    let mut counts = Counts(Fake::new("open", 40), 0);
    // (It was in view already as it left.)
    for _ in 0..20 {
        let due = p.seen.look(&mut [&mut docked, &mut p.t.bar], &mut counts);
        assert!(!due.tell || counts.1 == 0);
        p.t.bar.point(Some((p.t.bar.at().x + 40.0, p.t.bar.at().y + 200.0)))?;
        p.t.bar.settle(Instant::now())?;
    }
    assert_eq!(counts.1, 0, "that it is there, and the pointer over it, is no use");
    p.t.bar.vault_does(Act::Back, &mut counts);
    assert_eq!(counts.1, 1);

    p.does(Act::Wide)?;
    p.does(Act::Row(0))?;
    p.vaults.asks(1, Ask::Lock, None);
    p.vaults.came();
    turns(&mut p, &mut docked)?;
    p.t.bar.vaults(&*p.vaults);
    p.tell()?;
    let desk = p.desk();
    assert!(matches!(desk.page, Page::Unlock(_)) && desk.found.is_empty() && desk.open.is_none() && desk.shown.is_none() && desk.told.iter().all(|one| one.held.is_none()));
    assert!(p.t.bar.floats() && p.t.bar.vaulting() && p.t.bar.quick.sides.iter().all(Option::is_none) && p.t.bar.at().w == p.t.bar.px(WIDE));
    assert!(p.has(Act::Free(false)) && p.has(Act::Shut) && p.desk().veiled);
    p.keep("locked")?;
    p.types("demo")?;
    p.does(Act::Go)?;
    p.comes()?;
    assert!(p.page() == Page::List && p.t.bar.floats());
    Ok(())
}

/// A password just made, or one half typed, is no longer there once they are locked: nor when it was Windows, with each one locked already.
#[test]
fn a_lock_takes_what_was_made_and_typed() -> Result<()> {
    let clean = |p: &mut Trial| {
        let desk = p.desk();
        desk.made.is_none() && desk.page != Page::Make && [&desk.query, &desk.address, &desk.domain, &desk.form.master, &desk.form.key].iter().all(|line| line.text().is_empty())
    };
    let mut p = Trial::new(Look::Islands, Edge::Bottom, ROOMY, Box::new(Fake::new("open", 40)), "made-lock")?;
    p.types("a")?;
    p.does(Act::Make)?;
    let mut docked = off(&mut p)?;
    assert!(p.desk().made.is_some() && !clean(&mut p));
    p.vaults.asks(1, Ask::Lock, None);
    p.vaults.came();
    p.t.bar.vaults(&*p.vaults);
    turns(&mut p, &mut docked)?;
    p.tell()?;
    assert!(clean(&mut p) && matches!(p.page(), Page::Unlock(_)));
    p.keep("locked")?;
    p.types("half a pass")?;
    assert!(!clean(&mut p));
    p.t.bar.quick.vault.locks += 1;
    p.t.bar.vaults(&*p.vaults);
    p.tell()?;
    assert!(clean(&mut p) && matches!(p.page(), Page::Unlock(_)));
    // Left by another way than back, it is gone too.
    p.types("demo")?;
    p.does(Act::Go)?;
    p.comes()?;
    p.does(Act::Make)?;
    p.does(Act::Vaults)?;
    assert!(p.desk().made.is_none());
    Ok(())
}

/// The window they are on is in no capture for as long as they are there; and that of the bar they left is in all again once it has nothing.
#[test]
fn no_capture_has_them() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, ROOMY, Box::new(Fake::new("open", 40)), "")?;
    assert!(p.desk().veiled);
    let mut docked = off(&mut p)?;
    turns(&mut p, &mut docked)?;
    assert!(docked.quick.vault.veiled && p.desk().veiled, "what fades on the bar isn't either");
    std::thread::sleep(FADES + Duration::from_millis(40));
    turns(&mut p, &mut docked)?;
    assert!(!docked.quick.vault.veiled && p.desk().veiled);
    // And as they come back the card's stays so while it goes.
    p.t.bar.packs(Some(&docked))?;
    docked.take_vault(&mut p.t.bar);
    assert!(p.desk().veiled && !docked.quick.vault.veiled);
    docked.vaults(&*p.vaults);
    docked.open(Some(Panel::Quick))?;
    p.seen.look(&mut [&mut docked], &mut *p.vaults);
    assert!(docked.quick.vault.veiled && p.desk().veiled);
    Ok(())
}

/// Seen bigger it is all on the screen wherever it is, its arrow under the pointer; and dragged it is where it is put.
#[test]
fn it_grows_wherever_it_is() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, ROOMY, Box::new(Fake::new("open", 40)), "")?;
    let _docked = off(&mut p)?;
    let sea = p.t.bar.moored().unwrap();
    let small = p.t.bar.at();
    for x in [sea.x, sea.x + 300.0, sea.x + sea.w - small.w] {
        p.t.bar.float_to(Shape { x, y: sea.y, ..small }, None)?;
        p.tell()?;
        let arrow = p.t.bar.quick_spot(Spot::Vault(Act::Wide)).unwrap();
        p.does(Act::Wide)?;
        on_screen(&p);
        assert!(p.desk().cols == Cols::Three && p.t.bar.at().h == small.h && p.t.bar.quick_spot(Spot::Vault(Act::Wide)).unwrap() == arrow, "{x}");
        assert!(p.has(Act::Free(false)));
        p.does(Act::Wide)?;
        assert_eq!(p.t.bar.at(), Shape { x, y: sea.y, ..small });
    }
    // Dragged while it is big.
    p.does(Act::Wide)?;
    let big = p.t.bar.at();
    let to = Shape { x: sea.x + 100.0, y: sea.y + 40.0, ..big };
    p.t.bar.float_to(to, None)?;
    p.tell()?;
    assert_eq!(p.t.bar.at(), to);
    // An entry's menu is there too, and takes the pointer.
    p.does(Act::Row(0))?;
    let row = p.t.bar.quick_spot(Spot::Vault(Act::Row(0))).unwrap();
    let on = (row.x + 20.0, row.y + 10.0);
    let beneath = p.t.bar.beneath(on.0, on.1);
    assert!(p.t.bar.vault_menu(&p.t.engine, &p.t.painter, beneath, Some(on))? && p.t.bar.menu_shown());
    p.t.bar.menu_away()
}

/// With them on the screen no other opens: they are asked to show where they are. (And no other tile's is stopped.)
#[test]
fn there_is_only_one() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, ROOMY, Box::new(Fake::new("open", 40)), "")?;
    let mut docked = off(&mut p)?;
    pinned(true);
    docked.quick_view(Tile::Vault);
    assert!(docked.quick.view.is_none() && called() && !called());
    docked.quick_view(Tile::Sound);
    assert!(docked.quick.view == Some(Tile::Sound) && !called());
    pinned(false);
    docked.quick_view(Tile::Vault);
    assert!(docked.quick.view == Some(Tile::Vault) && !called());
    Ok(())
}

/// For somebody to look at.
#[test]
fn they_are_seen_free() -> Result<()> {
    for (sized, named) in [(ROOMY, "loose"), ((1.5, (1900, 1200)), "loose-150")] {
        let mut p = Trial::new(Look::Islands, Edge::Bottom, sized, Box::new(Fake::new("open", 40)), named)?;
        p.keep("0-docked")?;
        let docked = off(&mut p)?;
        p.keep("1-list")?;
        p.does(Act::Row(1))?;
        p.keep("2-entry")?;
        p.does(Act::Wide)?;
        p.keep("3-bigger")?;
        drop(docked);
    }
    Ok(())
}

/// The master password is asked for in a card as small as the panel that asks for it; it grows with what it shows and goes back, also when it locks
/// by itself. What stays is its top right corner, where the pin is, or, with no room under it, all of it goes up: and it is found again where it was.
#[test]
fn it_is_as_high_as_what_it_shows() -> Result<()> {
    for (look, edge, sized) in [(Look::Islands, Edge::Bottom, ROOMY), (Look::Base, Edge::Bottom, (1.5, (1900, 1200))), (Look::Islands, Edge::Top, ROOMY)] {
        let mut asks = Trial::new(look, edge, sized, Box::new(Fake::new("locked", 40)), "")?;
        let panel = asks.t.bar.panel_at(Panel::Quick);
        let _bar = off(&mut asks)?;
        assert_eq!(((asks.t.bar.at().w, asks.t.bar.at().h), asks.t.bar.status.to()), ((panel.w, panel.h), asks.t.bar.at()), "{look:?} {edge:?}");
    }
    let mut p = Trial::new(Look::Islands, Edge::Bottom, ROOMY, Box::new(Fake::new("open", 40)), "")?;
    let mut docked = off(&mut p)?;
    let sea = docked.sea();
    for (low, wide) in [(false, false), (false, true), (true, false), (true, true)] {
        let y = if low { sea.y + sea.h - 300.0 } else { sea.y + 20.0 };
        if wide {
            p.does(Act::Wide)?;
        }
        p.t.bar.float_to(Shape { x: 900.0, y, ..p.t.bar.small_at() }, None)?;
        p.tell()?;
        let (big, kept) = (p.t.bar.at(), p.t.bar.small_at());
        p.vaults.asks(1, Ask::Lock, None);
        p.vaults.came();
        turns(&mut p, &mut docked)?;
        p.t.bar.vaults(&*p.vaults);
        p.tell()?;
        let small = p.t.bar.at();
        assert!(small.h < big.h * 0.7 && small.w == p.t.bar.px(WIDE) && (small.x + small.w, small.y) == (kept.x + kept.w, y), "{small:?} {big:?}");
        assert_eq!((p.t.bar.status.to(), p.t.bar.small_at()), (small, kept));
        // (What it says at its top is there from the start, and doesn't come up with the foot.)
        let title = p.t.bar.quick.parts.iter().find(|part| matches!(part.key, Key::Title(..))).unwrap();
        assert!((title.piece.is_up() - (big.h - title.at.y)).abs() < (big.h - small.h) * 0.2, "{} {}", title.piece.is_up(), title.piece.goes_up());
        on_screen(&p);
        p.types("demo")?;
        p.does(Act::Go)?;
        p.comes()?;
        assert_eq!((p.t.bar.at(), p.t.bar.small_at()), (big, kept), "{low} {wide}");
        on_screen(&p);
        if wide {
            p.does(Act::Wide)?;
        }
    }
    Ok(())
}

/// Back to its bar, or away, it is pressed together into the pill it is of, and nothing that is told of it meanwhile brings it back; or with no
/// bar there into its own middle.
#[test]
fn it_goes_pressed_together() -> Result<()> {
    if !lumbak_compose::moves() { return Ok(()) } // (As where the tests are run for a release: it is the next one there.)
    for (look, edge) in [(Look::Islands, Edge::Bottom), (Look::Islands, Edge::Left), (Look::Base, Edge::Top)] {
        let mut p = Trial::new(look, edge, ROOMY, Box::new(Fake::new("open", 40)), "")?;
        let docked = off(&mut p)?;
        let (at, pill) = (p.t.bar.at(), docked.shapes()[crate::bar::Part::Status as usize]);
        p.t.bar.packs(Some(&docked))?;
        p.does(Act::Row(1))?;
        p.t.bar.lay()?;
        assert!(p.t.bar.status.to() == pill && pill.h < at.h / 4.0, "{look:?} {edge:?}");
        // The monitors changed meanwhile: it is there again.
        p.t.bar.float_to(p.t.bar.small_at(), None)?;
        assert_eq!(p.t.bar.status.to(), p.t.bar.at());
        p.t.bar.fade_player(true)?;
        p.t.bar.packs(None)?;
        let (at, to) = (p.t.bar.at(), p.t.bar.status.to());
        assert!(to.w < 30.0 && to.x > at.x && to.x + to.w < at.x + at.w && to.y > at.y && to.y + to.h < at.y + at.h, "{to:?} in {at:?}");
    }
    Ok(())
}

/// With Windows' animations off it isn't pressed: it is no longer there, where it was.
#[test]
fn with_no_animations_it_is_gone_at_once() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, ROOMY, Box::new(Fake::new("open", 40)), "")?;
    let docked = off(&mut p)?;
    let at = p.t.bar.at();
    lumbak_compose::STILL.set(true);
    let went = p.t.bar.packs(Some(&docked));
    lumbak_compose::STILL.set(false);
    went?;
    assert!(p.t.bar.status.to() == at && !p.t.bar.out());
    Ok(())
}

/// What is being written goes with them, and is saved from there.
#[test]
fn what_is_being_written_goes_with_them() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, ROOMY, Box::new(Fake::new("open", 40)), "loose")?;
    p.edits("Dentist")?;
    p.types("!")?;
    let mut docked = off(&mut p)?;
    turns(&mut p, &mut docked)?;
    on_screen(&p);
    assert!(p.desk().edits() && docked.quick.vault.edit.is_none() && p.has(Act::Save));
    p.types("!")?;
    looked_at(&p.t, "vault-loose-110-edit")?;
    p.does(Act::Save)?;
    p.comes()?;
    assert!(p.desk().edit.is_none() && p.page() == Page::Item);
    let desk = p.desk();
    assert!(desk.entry(desk.open.unwrap().at).unwrap().name == "Dentist!!");
    Ok(())
}

/// Seen bigger off the bar and back on it, their name is whole, as when the panel opens there.
#[test]
fn their_name_is_whole_wherever_they_go() -> Result<()> {
    for edge in [Edge::Bottom, Edge::Left] {
        let mut p = Trial::new(Look::Islands, edge, ROOMY, Box::new(Fake::new("open", 40)), "")?;
        let title = |bar: &Bar| {
            let all: Vec<_> = bar.quick.parts.iter().filter(|part| matches!(part.key, Key::Title(..))).collect();
            assert_eq!(all.len(), 1);
            let Key::Title(_, name, _) = &all[0].key else { unreachable!() };
            (name.clone(), all[0].at.w)
        };
        let first = title(&p.t.bar);
        assert!(first.1 >= p.t.bar.title.measure(&first.0)?.0);
        let docked = off(&mut p)?;
        p.does(Act::Wide)?;
        assert!(title(&p.t.bar) == first);
        let mut free = std::mem::replace(&mut p.t.bar, docked);
        p.t.bar.take_vault(&mut free);
        p.tell()?;
        p.t.bar.open(Some(Panel::Quick))?;
        p.tell()?;
        assert!(title(&p.t.bar) == first, "{edge:?}");
    }
    Ok(())
}
