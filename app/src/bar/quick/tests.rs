use super::*;
use super::tiles::{hint, hollow};
use lumbak_compose::{Engine, Screen, Sound};
use super::subview::tests::{open, tell};
use crate::bar::seen::{Seen, looked_at};
use lumbak_core::settings::{Font, Look, Settings};
use lumbak_platform::sessions::App;

/// A laptop with all of it, and on it a bar on a monitor that isn't there.
pub fn told<T>(chosen: &Settings, with: impl FnOnce(&mut Bar, &mut dyn FnMut(&mut Bar) -> Result<()>) -> Result<T>) -> Result<T> {
    let engine = Engine::new()?;
    let painter = Painter::new(&engine)?;
    painter.write_with(chosen.font == Font::Inter);
    let mut bar = Bar::new(&engine, &painter, &Sound::new(&painter)?, Screen::unseen(&engine, 1920, 1080, 1.0)?, 10.0, chosen)?;
    bar.set(chosen)?;
    let network = Network { kind: NetworkKind::Wifi { bars: 4 }, internet: true, name: "Home".into() };
    let state = State { wifi: Some(true), bluetooth: Some(false), quiet: Some(false), dark: Some(true), awake: false, mode: Some(Mode::Balanced), sound: true, battery: true };
    let outputs = [("a", "Speakers", true), ("b", "Headphones", false)];
    let battery = Some(Battery { percent: 80, charging: false, plugged: true });
    let apps = made_up();
    let q = Quick { sound: Some(('\u{E767}', 30)), outputs: &outputs, apps: Some(&apps), screens: &[("0", "Screen", 70)], state, network: &network, devices: &[], battery, known: true, leaving: false };
    let mut tell = |bar: &mut Bar| bar.quick(&painter, &q);
    tell(&mut bar)?;
    bar.open(Some(Panel::Quick))?;
    with(&mut bar, &mut tell)
}

fn made_up() -> Vec<Playing> {
    let app = |id, app: &str, name: &str| Playing { id, app: Arc::new(App { app: app.into(), name: name.into(), icon: None }), sound: lumbak_core::sounds::Sound { level: 0.5, muted: false } };
    vec![app(4, "a", "A player"), app(1, "b", "A game"), app(2, "", "")]
}

#[test]
fn told_the_same_again_nothing_is_painted() -> Result<()> {
    told(&Settings::default(), |bar, tell| {
        let before = bar.quick.size;
        tell(bar)?;
        assert!(bar.quick.parts.iter().all(|p| !p.new) && bar.quick.size == before);
        Ok(())
    })
}

/// While a new version waits there is a row that says so and a dot on the way to the settings, and nothing else is painted for it;
/// once it is being put in place there is nothing more to press; and with none all is as it was.
#[test]
fn a_new_version_that_waits_has_a_row_and_a_dot() -> Result<()> {
    use crate::program::update::{Said, says};
    let own = |key: &Key| matches!(key, Key::Offer(..));
    told(&Settings::default(), |bar, tell| {
        let (high, had) = (bar.quick.size.1, bar.quick.spots.len());
        let dot = |bar: &Bar| bar.quick.parts.iter().find_map(|p| if let Inside::Dot(dot) = &p.inside { Some(dot.seen()) } else { None });
        let has = |bar: &Bar, spot: Spot| bar.quick.spots.iter().any(|(_, s)| *s == spot);
        assert_eq!(dot(bar), Some(0.0));
        says(Said::Ready);
        tell(bar)?;
        bar.quick_is_sound("with a new version");
        assert!(has(bar, Spot::Update) && has(bar, Spot::Updates) && dot(bar) == Some(1.0) && bar.quick.size.1 > high);
        assert!(bar.quick.parts.iter().all(|p| p.new == own(&p.key)));
        // The button is over the row, which leads elsewhere.
        let (x, y) = middle(bar, Spot::Update);
        assert!(matches!(bar.hit(x, y), Some(Hit::Quick(Spot::Update, _))) && !crate::acts::quick::closes(Spot::Update) && crate::acts::quick::closes(Spot::Updates));
        tell(bar)?;
        assert!(bar.quick.parts.iter().all(|p| !p.new));
        says(Said::Placing);
        tell(bar)?;
        assert!(!has(bar, Spot::Update) && bar.quick.size.1 > high);
        says(Said::Newest);
        tell(bar)?;
        assert_eq!((bar.quick.size.1, bar.quick.spots.len(), dot(bar)), (high, had, Some(0.0)));
        Ok(())
    })
}

/// The same, to look at (`LUMBAK_SHOTS`): in each theme, in both languages, and with a light accent. All its words have their room.
#[test]
fn the_row_of_a_new_version_can_be_seen() -> Result<()> {
    use crate::program::update::{Said, says};
    use lumbak_core::accent::Accent;
    for (language, ..) in crate::lang::measured() {
        crate::lang::choose(language);
        for theme in theme::all() {
            for light in [false, true] {
                let accent = if light { Accent::Fixed([255, 230, 0]) } else { Accent::Own };
                crate::accent::follow(accent, true);
                let chosen = Settings { quick_theme: theme.id, accent, ..Settings::default() };
                for said in [Said::Ready, Said::Nightly, Said::Placing] {
                    says(said);
                    let t = open(chosen.clone(), 1.0, (1400, 1100))?;
                    crate::accent::tell(&t.painter, &chosen, true)?;
                    t.bar.quick_is_sound("with a new version");
                    let (row, key) = (crate::program::update::row().unwrap(), t.bar.quick.spots.iter().find(|(_, spot)| *spot == Spot::Update));
                    let face = &t.bar.quick.style.name;
                    let room = WIDE - 2.0 * EDGE - 14.0 - 8.0 - key.map_or(0.0, |(at, _)| at.w + 7.0);
                    assert!(crate::lang::fits(&row.0, face.measure(&row.0)?.0, room), "{}: {} in {room}", theme.id, row.0);
                    // (Each theme once; and of ours, all.)
                    if theme.id == theme::own().id || matches!((said, light, language), (Said::Ready, false, lumbak_core::settings::Language::En)) {
                        looked_at(&t, &format!("offer-{language:?}-{}-{light}-{said:?}", theme.id))?;
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn another_order_moves_the_tiles_and_paints_none() -> Result<()> {
    let mut chosen = Settings::default();
    told(&chosen.clone(), |bar, tell| {
        chosen.quick_small.reverse();
        chosen.quick_sections.reverse();
        bar.set(&chosen)?;
        tell(bar)?;
        assert!(bar.quick.parts.iter().all(|p| !p.new));
        Ok(())
    })
}

/// That there is more to add is said, by the signs of it, also to who has looked into the edit mode.
#[test]
fn what_there_is_to_add_is_always_said() -> Result<()> {
    let more = |bar: &Bar| bar.quick.parts.iter().find_map(|p| if let Key::More(signs, says) = &p.key { Some((signs.chars().count(), *says, p.at)) } else { None });
    told(&Settings::default(), |bar, tell| {
        let (n, says, at) = more(bar).expect("said");
        let pencil = bar.quick.parts.iter().find(|p| p.key == Key::Pencil).expect("there").at;
        assert_eq!((n, says), (3, false), "beside the battery there is no room for the words");
        assert!(at.x + at.w <= pencil.x, "{at:?} over {pencil:?}");
        bar.quick_is_sound("with more to add");
        bar.quick_edit(true);
        tell(bar)?;
        bar.quick_edit(false);
        tell(bar)?;
        assert!(more(bar).is_some());
        Ok(())
    })?;
    for look in [Look::Islands, Look::Base, Look::Windows10] {
        let mut t = open(Settings { look, ..Settings::default() }, 1.0, (1400, 1100))?;
        looked_at(&t, &format!("quick-more-battery-{look:?}"))?;
        let network = Network { kind: NetworkKind::Ethernet, internet: true, name: "Ethernet".into() };
        let state = State { wifi: None, bluetooth: Some(true), quiet: Some(false), dark: Some(true), awake: false, mode: Some(Mode::Balanced), sound: true, battery: false };
        t.bar.quick(&t.painter, &Quick { sound: Some(('\u{E767}', 30)), outputs: &[("a", "Speakers", true)], apps: Some(&[]), screens: &[], state, network: &network, devices: &[], battery: None, known: true, leaving: false })?;
        assert_eq!(more(&t.bar).map(|(n, says, _)| (n, says)), Some((3, true)), "{look:?}");
        looked_at(&t, &format!("quick-more-{look:?}"))?;
    }
    Ok(())
}

/// Where the middle of that spot is on the screen's window.
fn middle(bar: &Bar, spot: Spot) -> (f32, f32) {
    let panel = bar.panel_at(Panel::Quick);
    bar.quick.spots.iter().find(|(_, s)| *s == spot).map(|(at, _)| (panel.x + at.x + at.w / 2.0, panel.y + at.y + at.h / 2.0)).unwrap()
}

#[test]
fn the_edit_mode_has_a_cross_on_each_tile_and_the_rest_to_add() -> Result<()> {
    told(&Settings::default(), |bar, tell| {
        let (before, had) = (bar.quick.size.1, bar.quick.spots.len());
        bar.quick_edit(true);
        tell(bar)?;
        bar.quick_is_sound("editing");
        let has = |bar: &Bar, spot: Spot| bar.quick.spots.iter().any(|(_, s)| *s == spot);
        for (tile, name) in Tile::ALL {
            let mine = Tile::WIDE.contains(&tile) || Tile::FIRST.contains(&tile);
            assert!(has(bar, Spot::Hold(tile)) == mine && has(bar, Spot::Away(tile)) == mine && !has(bar, Spot::Tile(tile)), "{name}");
            // The rest are in the row of those to add, each in one of its pages.
            let mut pages = 0;
            for n in 0..6 {
                bar.quick_shelf(n);
                tell(bar)?;
                pages += usize::from(bar.quick.shelf == n && has(bar, Spot::Add(tile)));
            }
            assert_eq!(pages, usize::from(!mine), "{name}");
        }
        // The wheel turns them, a touchpad's too: beside them, and bit by bit.
        bar.quick_shelf(0);
        tell(bar)?;
        let (x, y) = middle(bar, Spot::Shelf(0));
        assert!(bar.quick_turns((x - 60.0, y), -0.5) && bar.quick.shelf == 0);
        assert!(bar.quick_turns((x - 60.0, y), -0.5) && bar.quick.shelf == 1);
        tell(bar)?;
        // The user's own tiles are the ones there were: none is painted again.
        assert!(bar.quick.parts.iter().all(|p| !p.new || !matches!(p.key, Key::Tile(_, Form::Wide | Form::Small))));
        assert!([Spot::Edit(false), Spot::Volume, Spot::View(Tile::Theme)].iter().all(|spot| has(bar, *spot)));
        bar.quick_edit(false);
        tell(bar)?;
        assert_eq!((bar.quick.size.1, bar.quick.spots.len()), (before, had));
        // The panel's going ends it.
        bar.quick_edit(true);
        tell(bar)?;
        bar.open(None)?;
        tell(bar)?;
        assert!(!bar.editing() && bar.quick.size.1 == before);
        Ok(())
    })
}

#[test]
fn a_tile_dragged_changes_places_and_nothing_is_painted() -> Result<()> {
    told(&Settings::default(), |bar, tell| {
        bar.quick_edit(true);
        tell(bar)?;
        let ((x, y), to) = (middle(bar, Spot::Hold(Tile::Quiet)), middle(bar, Spot::Hold(Tile::Night)));
        // A press that hardly moves is no drag.
        bar.grab(x, y)?;
        bar.drag(x + 3.0, y)?;
        assert_eq!(bar.tile_dropped(), Some(Change::Put(Tile::Quiet, false, Tile::FIRST.into())));
        bar.grab(x, y)?;
        bar.drag(to.0, to.1)?;
        tell(bar)?;
        assert!(bar.quick.parts.iter().all(|p| !p.new));
        // It is in the hand, and the others have made room.
        let now = subview::tile(&bar.quick.parts, Some(Tile::Quiet)).unwrap().at;
        assert_eq!(now.x + now.w / 2.0, to.0 - bar.panel_at(Panel::Quick).x);
        let dropped = bar.tile_dropped();
        assert!(matches!(&dropped, Some(Change::Put(Tile::Quiet, false, order)) if order[..4] == [Tile::Dark, Tile::Night, Tile::Quiet, Tile::Awake]), "{dropped:?}");
        assert_eq!(bar.tile_dropped(), None);
        Ok(())
    })
}

/// The tile, its shape and where all of it is in the panel.
fn seen(bar: &Bar, tile: Tile) -> (Form, Shape) {
    let part = subview::tile(&bar.quick.parts, Some(tile)).unwrap();
    let (Key::Tile(_, form), Inside::Tile(dress)) = (&part.key, &part.inside) else { panic!("{tile:?}") };
    (*form, Shape { x: part.at.x + dress.own.x, y: part.at.y + dress.own.y, ..part.at })
}

/// Where that one of those there are to add is, with its page turned to.
fn shelved(t: &mut Seen, tile: Tile) -> Result<(f32, f32)> {
    for n in 0..6 {
        if t.bar.quick.spots.iter().any(|(_, spot)| *spot == Spot::Add(tile)) {
            break;
        }
        t.bar.quick_shelf(n);
        tell(t, 3)?;
    }
    Ok(middle(&t.bar, Spot::Add(tile)))
}

/// From one spot of the panel to another, in steps, with the button down. The pointer is on the tile all the way, and it is one
/// piece whatever shape it takes.
fn drags(t: &mut Seen, tile: Tile, from: Spot, to: (f32, f32)) -> Result<()> {
    let at = if from == Spot::Add(tile) { shelved(t, tile)? } else { middle(&t.bar, from) };
    t.bar.grab(at.0, at.1)?;
    for n in 1..=8 {
        let part = n as f32 / 8.0;
        let (x, y) = (at.0 + (to.0 - at.0) * part, at.1 + (to.1 - at.1) * part);
        t.bar.drag(x, y)?;
        tell(t, 3)?;
        let (panel, (_, is)) = (t.bar.panel_at(Panel::Quick), seen(&t.bar, tile));
        let (x, y) = (x - panel.x, y - panel.y);
        assert!(x >= is.x && x <= is.x + is.w && y >= is.y && y <= is.y + is.h, "{tile:?} {is:?} not under {x} {y}");
        // (With no pages no tile is painted anew. Those there are to add always are in several.)
        assert!(t.bar.quick.parts.iter().all(|p| !p.new || !matches!(p.key, Key::Tile(of, form) if of == tile || form != Form::More && t.bar.quick.low.is_none())), "{tile:?}");
        // Told again with the pointer still, it stays where it is: nothing trembles.
        let now = t.bar.quick.taken.as_ref().map(|taken| taken.lists());
        t.bar.drag(x + panel.x, y + panel.y)?;
        tell(t, 3)?;
        t.bar.drag(x + panel.x, y + panel.y)?;
        let after = t.bar.quick.taken.as_ref().map(|taken| taken.lists());
        tell(t, 3)?;
        assert!(now.map(|all| all.map(|one| one.contains(&tile))) == after.map(|all| all.map(|one| one.contains(&tile))), "{tile:?} trembles");
        t.bar.quick_is_sound("with a tile in the hand");
    }
    Ok(())
}

/// The button comes up: that is done to the settings, and the panel told again.
fn drops(t: &mut Seen, chosen: &mut Settings) -> Result<Change> {
    let change = t.bar.tile_dropped().unwrap();
    change.done(&mut chosen.quick_wide, &mut chosen.quick_small);
    t.bar.set(chosen)?;
    tell(t, 3)?;
    assert!(t.bar.quick.parts.iter().all(|p| !p.new || matches!(p.key, Key::Cross(_) | Key::Shelves(_) | Key::Tile(_, Form::More))));
    for (all, of) in [(&chosen.quick_wide, Form::Wide), (&chosen.quick_small, Form::Small)] {
        assert!(all.iter().all(|tile| seen(&t.bar, *tile).0 == of));
    }
    Ok(change)
}

#[test]
fn a_tile_is_wide_or_small_by_where_it_is_put() -> Result<()> {
    for edge in Edge::ALL {
        for (scale, look) in [(1.0, Look::Islands), (1.5, Look::Base)] {
            let mut chosen = Settings { look, position: edge, ..Settings::default() };
            let mut t = open(chosen.clone(), scale, (1400, 1500))?;
            let name = |what: &str| format!("resize-{edge:?}-{}-{what}", scale * 100.0);
            t.bar.quick_edit(true);
            tell(&mut t, 3)?;
            looked_at(&t, &name("editing"))?;
            // From small to wide,
            let to = middle(&t.bar, Spot::Hold(Tile::Sound));
            drags(&mut t, Tile::Quiet, Spot::Hold(Tile::Quiet), to)?;
            assert_eq!(seen(&t.bar, Tile::Quiet).0, Form::Wide);
            looked_at(&t, &name("in-hand"))?;
            let change = drops(&mut t, &mut chosen)?;
            assert!(matches!(&change, Change::Put(Tile::Quiet, true, all) if all.len() == 5), "{change:?}");
            assert!(chosen.quick_small == Tile::FIRST[1..] && chosen.quick_wide.contains(&Tile::Quiet));
            looked_at(&t, &name("wide"))?;
            // and back.
            let to = middle(&t.bar, Spot::Hold(Tile::Awake));
            drags(&mut t, Tile::Quiet, Spot::Hold(Tile::Quiet), to)?;
            drops(&mut t, &mut chosen)?;
            assert!(chosen.quick_wide == Tile::WIDE && chosen.quick_small.contains(&Tile::Quiet) && chosen.quick_small.len() == Tile::FIRST.len());
            // From those there are to add to each.
            for (tile, over, wide) in [(Tile::Devices, Tile::Network, true), (Tile::Mail, Tile::Dark, false)] {
                let to = middle(&t.bar, Spot::Hold(over));
                drags(&mut t, tile, Spot::Add(tile), to)?;
                let change = drops(&mut t, &mut chosen)?;
                assert!(matches!(change, Change::Put(of, is, _) if (of, is) == (tile, wide)), "{change:?}");
                looked_at(&t, &name(&format!("added-{tile:?}")))?;
            }
            assert!(chosen.quick_wide.contains(&Tile::Devices) && chosen.quick_small.contains(&Tile::Mail));
            // A sound that is small has its subview at a press, and so has the network, which would switch.
            for tile in [Tile::Sound, Tile::Network] {
                let to = middle(&t.bar, Spot::Hold(Tile::Dark));
                drags(&mut t, tile, Spot::Hold(tile), to)?;
                drops(&mut t, &mut chosen)?;
            }
            t.bar.quick_edit(false);
            tell(&mut t, 3)?;
            assert!(t.bar.quick.spots.iter().any(|(_, spot)| *spot == Spot::View(Tile::Network)) && !t.bar.quick.spots.iter().any(|(_, spot)| *spot == Spot::Tile(Tile::Network)));
            looked_at(&t, &name("done"))?;
            // The sign and the name go to the head of the subview from either.
            for tile in [Tile::Sound, Tile::Devices] {
                t.bar.quick_view(tile);
                tell(&mut t, 3)?;
                t.bar.quick_back();
                tell(&mut t, 3)?;
                t.bar.quick_is_sound("back from a subview");
            }
        }
    }
    Ok(())
}

#[test]
fn let_go_far_from_both_sections_a_tile_goes_back() -> Result<()> {
    let mut chosen = Settings::default();
    let mut t = open(chosen.clone(), 1.0, (1400, 1500))?;
    t.bar.quick_edit(true);
    tell(&mut t, 3)?;
    let was = chosen.clone();
    // (By way of the wide ones, and over what there is to add.)
    let (over, away) = (middle(&t.bar, Spot::Hold(Tile::Sound)), shelved(&mut t, Tile::Notes)?);
    for (tile, from) in [(Tile::Quiet, Spot::Hold(Tile::Quiet)), (Tile::Sound, Spot::Hold(Tile::Sound)), (Tile::Mail, Spot::Add(Tile::Mail))] {
        drags(&mut t, tile, from, over)?;
        t.bar.drag(away.0, away.1)?;
        tell(&mut t, 3)?;
        drops(&mut t, &mut chosen)?;
        assert!(chosen == was, "{tile:?}");
    }
    // Only pressed, one there is to add is added where it was at first.
    for (tile, wide) in [(Tile::Mail, false), (Tile::Mail, false)] {
        Change::Away(tile).done(&mut chosen.quick_wide, &mut chosen.quick_small);
        t.bar.set(&chosen)?;
        tell(&mut t, 3)?;
        let (x, y) = shelved(&mut t, tile)?;
        t.bar.grab(x, y)?;
        assert_eq!(drops(&mut t, &mut chosen)?, Change::Add(tile, wide));
    }
    Ok(())
}

#[test]
fn an_empty_section_takes_a_tile() -> Result<()> {
    for wide in [true, false] {
        let mut chosen = Settings::default();
        let all: Vec<Tile> = if wide { std::mem::take(&mut chosen.quick_wide) } else { std::mem::take(&mut chosen.quick_small) };
        let mut t = open(chosen.clone(), 1.0, (1400, 1500))?;
        t.bar.quick_edit(true);
        tell(&mut t, 3)?;
        looked_at(&t, &format!("resize-empty-{wide}"))?;
        let of = What::Empty(if wide { Section::Wide } else { Section::Small });
        let to = |t: &Seen| {
            let (panel, at) = (t.bar.panel_at(Panel::Quick), t.bar.quick.cells.iter().find(|(what, _)| *what == of)?.1);
            Some((panel.x + at.x + at.w / 2.0, panel.y + at.y + at.h / 2.0))
        };
        let there = to(&t).unwrap();
        drags(&mut t, all[0], Spot::Add(all[0]), there)?;
        // (The small ones, on its way, have made a row for it: the empty one is that much further.)
        if let Some(there) = to(&t) {
            t.bar.drag(there.0, there.1)?;
            tell(&mut t, 3)?;
        }
        assert_eq!(drops(&mut t, &mut chosen)?, Change::Put(all[0], wide, vec![all[0]]));
    }
    Ok(())
}

/// On a low screen, where the small ones and those to add go in pages, the one in the hand is there all the same.
#[test]
fn with_pages_the_one_in_the_hand_is_never_lost() -> Result<()> {
    let mut chosen = Settings::default();
    let mut t = open(chosen.clone(), 1.0, (1400, 1500))?;
    t.bar.quick_low(Some(480.0));
    t.bar.quick_edit(true);
    tell(&mut t, 3)?;
    for (tile, from, to) in [(Tile::Dark, Spot::Hold(Tile::Dark), Tile::Network), (Tile::Sound, Spot::Hold(Tile::Sound), Tile::Quiet)] {
        let to = middle(&t.bar, Spot::Hold(to));
        drags(&mut t, tile, from, to)?;
        let change = t.bar.tile_dropped().unwrap();
        change.done(&mut chosen.quick_wide, &mut chosen.quick_small);
        t.bar.set(&chosen)?;
        tell(&mut t, 3)?;
    }
    assert!(chosen.quick_wide.contains(&Tile::Dark) && chosen.quick_small.contains(&Tile::Sound));
    Ok(())
}

#[test]
fn out_of_the_panel_a_tile_stays_within_it() -> Result<()> {
    told(&Settings::default(), |bar, tell| {
        bar.quick_edit(true);
        tell(bar)?;
        let (x, y) = middle(bar, Spot::Hold(Tile::Network));
        for to in [(-900.0, -900.0), (9000.0, 9000.0)] {
            bar.grab(x, y)?;
            bar.drag(to.0, to.1)?;
            tell(bar)?;
            let at = subview::tile(&bar.quick.parts, Some(Tile::Network)).unwrap().at;
            assert!(at.x >= 0.0 && at.y >= 0.0 && at.x + at.w <= bar.quick.size.0 && at.y + at.h <= bar.quick.size.1, "{at:?}");
            assert!(bar.drop_slider()?);
            tell(bar)?;
        }
        Ok(())
    })
}

/// The wide tiles of the widgets say what those know, as soon as it is known, and nothing is told again for nothing.
#[test]
fn the_widgets_tiles_say_what_they_know() -> Result<()> {
    use lumbak_core::load::{History, VALUES};
    let mut t = open(Settings { quick_wide: vec![Tile::Load, Tile::Ai, Tile::Devices], ..Settings::default() }, 1.5, (1000, 1300))?;
    tell(&mut t, 1)?;
    assert!(!t.bar.brief_due() && t.bar.widgets_seen()[..3] == [true; 3]);
    let mut history = History::default();
    history.tell(Duration::ZERO, [Some(12); VALUES]);
    for again in [false, true] {
        t.bar.busy(&t.painter, &history, &[])?;
        t.bar.plans(&t.painter, &crate::feeds::ai::made_up_plans(), &[], None, 0)?;
        t.bar.devices(&t.painter, &crate::feeds::devices::made_up())?;
        assert_eq!(t.bar.brief_due(), !again);
    }
    tell(&mut t, 1)?;
    let q = [Tile::Load, Tile::Ai, Tile::Devices].map(|of| t.bar.quick.parts.iter().find_map(|p| match (&p.key, &p.inside) {
        (Key::Tile(one, Form::Wide), Inside::Tile(dress)) if *one == of => Some(dress.words[2].1.clone()),
        _ => None,
    }).unwrap_or_default());
    assert!(q[0].contains("CPU 12") && q.iter().all(|said| said.contains('%') || said.contains("CPU")), "{q:?}");
    looked_at(&t, "brief-widgets")
}

/// The buttons with only their sign say what they are for, over the button; and what has its name on it says nothing more.
#[test]
fn a_button_with_only_a_sign_says_what_it_is_for() -> Result<()> {
    let mut t = open(Settings::default(), 1.5, (1000, 1300))?;
    tell(&mut t, 3)?;
    for spot in [Spot::Edit(true), Spot::Settings, Spot::Lock, Spot::Leaving] {
        let on = Hit::Quick(spot, 0.0);
        let (says, button) = (t.bar.sign_says(on).unwrap(), t.bar.sign_at(on).unwrap());
        assert!(t.bar.tells(on) && t.bar.hit(button.x + 5.0, button.y + 5.0).map(Bar::tip_of) == Some(on));
        t.bar.peek(&t.engine, &t.painter, Some((on, says)), &[])?;
        let at = t.bar.peek.as_ref().unwrap().at;
        assert!(at.y + at.h <= button.y && at.x < button.x + button.w && at.x + at.w > button.x, "{spot:?}");
    }
    looked_at(&t, "tip-of-a-button")?;
    assert!([Hit::Quick(Spot::Tile(Tile::Network), 0.0), Hit::Quick(Spot::Volume, 0.0), Hit::Quick(Spot::Leave(1), 0.0)].iter().all(|on| !t.bar.tells(*on)));
    Ok(())
}

#[test]
fn with_neither_kind_of_tile_there_is_no_pencil() -> Result<()> {
    told(&Settings { quick_sections: vec![Section::Sliders, Section::Foot], ..Settings::default() }, |bar, tell| {
        assert!(!bar.quick.spots.iter().any(|(_, spot)| *spot == Spot::Edit(true)));
        bar.quick_edit(true);
        tell(bar)?;
        assert!(!bar.editing());
        Ok(())
    })
}

#[test]
fn a_press_finds_the_tile_and_the_way_into_its_subview() -> Result<()> {
    told(&Settings::default(), |bar, _| {
        let of = |x: f32, y: f32| super::super::main_pill::home::spot_at(&bar.quick.spots, x, y).map(|(spot, _)| spot);
        let at = |spot: Spot| bar.quick.spots.iter().find(|(_, s)| *s == spot).map(|(at, _)| *at).unwrap();
        let network = at(Spot::Tile(Tile::Network));
        assert_eq!([network.x + 10.0, network.x + network.w - 20.0].map(|x| of(x, network.y + 28.0)), [Some(Spot::Tile(Tile::Network)), Some(Spot::View(Tile::Network))]);
        // A small one answers on its box and on its name.
        let dark = at(Spot::Tile(Tile::Dark));
        assert_eq!([10.0, 64.0].map(|y| of(dark.x + 5.0, dark.y + y)), [Some(Spot::Tile(Tile::Dark)); 2]);
        Ok(())
    })
}

/// In every theme all of it is painted, can be clicked and edited, opens its subviews and slides; and so it is in the one of the file
/// `LUMBAK_THEME` names, for who writes one: docs/THEMES.md.
// (In parts, for them to run beside each other.)
#[test]
fn every_theme_has_all_there_is_1() -> Result<()> {
    themes(0)
}

#[test]
fn every_theme_has_all_there_is_2() -> Result<()> {
    themes(1)
}

#[test]
fn every_theme_has_all_there_is_3() -> Result<()> {
    themes(2)
}

#[test]
fn every_theme_has_all_there_is_4() -> Result<()> {
    themes(3)
}

fn themes(part: usize) -> Result<()> {
    // (One being made is tried by the first alone.)
    if part > 0 && std::env::var_os("LUMBAK_THEME").is_some() {
        return Ok(());
    }
    let tried = std::env::var("LUMBAK_THEME").ok().map(|path| {
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        theme::try_out(&text).unwrap_or_else(|wrong| panic!("{path}: {wrong}"));
        theme::named("tried")
    });
    let all: Vec<&'static theme::Theme> = tried.map_or_else(|| theme::all().iter().skip(part).step_by(4).collect(), |one| vec![one]);
    for (theme, look) in all.into_iter().flat_map(|theme| [(theme, Look::Islands), (theme, Look::Base)]) {
        let mut chosen = Settings { look, quick_theme: theme.id, ..Settings::default() };
        // (Something of each kind, and rows that aren't whole.)
        chosen.quick_small.push(Tile::Settings);
        let name = |what: &str| format!("theme-{}-{look:?}-{what}", theme.id);
        let mut t = open(chosen, 1.5, (1000, 1300))?;
        tell(&mut t, 3)?;
        t.bar.quick_is_sound(theme.id);
        for spot in [Spot::Volume, Spot::Mute, Spot::Bright(0), Spot::Edit(true), Spot::Settings, Spot::Lock, Spot::Leaving] {
            assert!(t.bar.quick.spots.iter().any(|(_, s)| *s == spot), "{}: {spot:?}", theme.id);
        }
        looked_at(&t, &name("open"))?;
        // Every name is whole, in each language.
        let laid = |of: fn(&Key) -> bool| t.bar.quick.parts.iter().filter(|p| of(&p.key)).map(|p| p.at.w).fold(f32::MAX, f32::min);
        let cells = [(Form::Wide, laid(|key| matches!(key, Key::Tile(_, Form::Wide)))), (Form::Small, laid(|key| matches!(key, Key::Tile(_, Form::Small))))];
        let mut cut = Vec::new();
        for language in crate::lang::measured().into_iter().rev().map(|l| l.0) {
            crate::lang::choose(language);
            let style = Style::new(&t.painter, style::Wants::new(&t.bar.chosen, false, 1.5), (10.0, 10.0))?;
            for (tile, (form, w)) in Tile::ALL.iter().flat_map(|(tile, _)| cells.map(|cell| (*tile, cell))) {
                let tiles = style.tiles(form);
                let [glyph, names, state, _] = style.pens(form, tile, false);
                let said = super::told(tile).1.to_string();
                // (What only opens a page says nothing under its name: that goes over the arrow.)
                let arrow = tiles.tells() && State { mode: Some(Mode::Balanced), ..State::default() }.views(tile);
                let (glyph, wide) = (glyph.measure("\u{E701}")?, names.measure(&said)?);
                let face = tiles.face((w, t.bar.px(tiles.high)), [glyph, wide, state.measure("On")?], arrow, 1.5);
                // (And big enough to be read.)
                if tiles.form != theme::Form::Icon && (!crate::lang::fits(&said, wide.0, face.name.w) || names.measure("x")?.1 < 9.0 * 1.5 * 1.2) {
                    cut.push(format!("{said} takes {:.0} px and has {:.0}", wide.0 / 1.5, face.name.w / 1.5));
                }
            }
        }
        crate::lang::choose(lumbak_core::settings::Language::En);
        assert!(cut.is_empty(), "{}: names that don't fit: {}", theme.id, cut.join("; "));
        // Told again, nothing is painted.
        tell(&mut t, 3)?;
        assert!(t.bar.quick.parts.iter().all(|p| !p.new), "{}", theme.id);
        // Where the pointer takes a slider, there it is.
        for spot in [Spot::Volume, Spot::Bright(0)] {
            let (bar, _) = t.bar.quick.bar_of(spot).unwrap();
            let panel = t.bar.panel_at(Panel::Quick);
            let to = |x: f32, y: f32| (panel.x + bar.x + bar.w * x, panel.y + bar.y + bar.h * y);
            let (half, whole) = if bar.h > bar.w { (to(0.5, 0.5), to(0.5, 0.0)) } else { (to(0.5, 0.5), to(1.0, 0.5)) };
            let part = t.bar.grab(half.0, half.1)?.map(|(_, part)| part);
            assert!(part.is_some_and(|part| (part - 0.5).abs() < 0.02), "{}: {spot:?} {part:?}", theme.id);
            assert!(t.bar.drag(whole.0, whole.1)?.is_some_and(|(of, part)| of == spot && part > 0.8), "{}: {spot:?}", theme.id);
            assert!(t.bar.drop_slider()?);
        }
        t.bar.quick_edit(true);
        tell(&mut t, 3)?;
        t.bar.quick_is_sound(theme.id);
        looked_at(&t, &name("edited"))?;
        t.bar.quick_edit(false);
        for tile in [Tile::Sound, Tile::Calc] {
            t.bar.quick_view(tile);
            tell(&mut t, 3)?;
            t.bar.quick_is_sound(theme.id);
            looked_at(&t, &name(&format!("{tile:?}").to_lowercase()))?;
            t.bar.quick_back();
            tell(&mut t, 3)?;
        }
    }
    Ok(())
}

/// Every name of a tile has the room it takes in both shapes, and what a wide one says too, in each language and typeface.
#[test]
fn no_name_is_cut() -> Result<()> {
    use lumbak_core::settings::Language;
    let mut cut = Vec::new();
    for (language, font) in crate::lang::measured().into_iter().map(|l| l.0).flat_map(|language| [Font::Inter, Font::Windows].map(|font| (language, font))) {
        crate::lang::choose(language);
        told(&Settings { font, ..Settings::default() }, |bar, _| {
            let inner = WIDE - 2.0 * EDGE;
            let mut fits = |text: &Text, what: &str, room: f32| -> Result<()> {
                let wide = text.measure(what)?.0;
                if !crate::lang::fits(what, wide, room) {
                    cut.push(format!("{language:?} {font:?}: {what}, {wide} of {room}"));
                }
                Ok(())
            };
            let state = State { wifi: Some(true), bluetooth: Some(true), quiet: Some(false), dark: Some(true), awake: false, mode: Some(Mode::Balanced), sound: true, battery: true };
            let offline = Network { kind: NetworkKind::None, internet: false, name: String::new() };
            let q = Quick { sound: Some((' ', 0)), outputs: &[], apps: None, screens: &[], state, network: &offline, devices: &[], battery: None, known: true, leaving: false };
            let cell = (inner + GAP) / 4.0 - GAP;
            let half = (inner - GAP) / 2.0 - 44.0;
            for (tile, _) in Tile::ALL {
                let room = half - if state.views(tile) { ENDS } else { 12.0 };
                for name in [super::told(tile).1, &says(tile, &q).1] {
                    fits(&bar.quick.style.little, name, cell)?;
                    fits(&bar.face, name, room)?;
                }
            }
            let room = half - ENDS;
            let days = [60, 26 * 3600, 100 * 24 * 3600].map(|on| crate::feeds::desk::now() + on).map(subview::notes::moment);
            for state in Mode::ALL.map(mode).into_iter().chain([crate::say("Off", "Desactivado"), crate::say("On", "Activado"), crate::say("Offline", "Sin conexión"), &crate::say("99+ unread".to_string(), "99+ sin leer".to_string())]).chain(days.iter().map(String::as_str)) {
                fits(&bar.dim, state, room)?;
            }
            // (The edit mode's foot, and an empty section.)
            let done = bar.face.measure(crate::say("Done", "Listo"))?.0 + 26.0 + GAP;
            fits(&bar.dim, hint(), inner - done)?;
            fits(&bar.dim, hollow(Section::Wide), inner - 2.0 * GAP)?;
            fits(&bar.dim, hollow(Section::Small), inner - 2.0 * GAP)
        })?;
    }
    crate::lang::choose(Language::En);
    assert!(cut.is_empty(), "{cut:#?}");
    Ok(())
}

#[test]
fn one_that_is_higher_than_wide_goes_up() {
    let bar = Shape { x: 20.0, y: 100.0, w: 12.0, h: 112.0, r: 0.0 };
    assert_eq!([0.0, 106.0, 156.0, 206.0, 900.0].map(|y| part(bar, true, 500.0, y)), [1.0, 1.0, 0.5, 0.0, 0.0]);
    assert_eq!([0.0, 100.0, 156.0, 212.0].map(|y| part(bar, false, 500.0, y)), [1.0, 1.0, 0.5, 0.0]);
}

/// The fill's round end is around the pointer all along the bar, and past its ends it stays full or empty.
#[test]
fn a_slider_fills_up_to_the_pointer() {
    let bar = Shape { x: 100.0, y: 7.0, w: 226.0, h: 26.0, r: 13.0 };
    for x in [113.0, 150.0, 213.0, 313.0] {
        let fill = filled(bar, along(bar, x));
        assert!((fill.x + fill.w - fill.h / 2.0 - x).abs() < 0.01, "at {x}: {fill:?}");
    }
    assert_eq!([along(bar, -500.0), along(bar, 100.0), along(bar, 326.0), along(bar, 2000.0)], [0.0, 0.0, 1.0, 1.0]);
}
