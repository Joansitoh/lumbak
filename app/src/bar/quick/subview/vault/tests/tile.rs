//! What the view's own tile says, and what its keys with only a sign are called.
use super::*;
use crate::bar::Hit;
use crate::bar::quick::subview::vault::Locked;

/// The padlock of its tile, small and wide, on a panel that is at its first view.
#[test]
fn its_tile_says_whether_it_is_locked() -> Result<()> {
    for (look, edge, scale) in [(Look::Islands, Edge::Bottom, 1.0), (Look::Base, Edge::Bottom, 1.5)] {
        for wide in [false, true] {
            let (small, wides) = if wide { (vec![Tile::Quiet], vec![Tile::Vault, Tile::Network]) } else { (vec![Tile::Quiet, Tile::Vault], vec![Tile::Network, Tile::Bluetooth]) };
            let chosen = Settings { look, position: edge, quick_small: small, quick_wide: wides, ..Settings::default() };
            let mut t = open(chosen.clone(), scale, (1000, 1000)).and_then(|t| crate::accent::tell(&t.painter, &chosen, true).map(|()| t))?;
            assert_eq!(t.bar.quick.vault.lock, None);
            // (With the page shut: nothing of what is in them is kept for that.)
            let mut seen = super::super::Seen::default();
            for (how, is) in [("nothing", Locked::None), ("locked", Locked::All), ("many", Locked::No)] {
                let mut vaults = Fake::new(how, 5);
                t.bar.quick.vault.lock = None;
                assert!(seen.look(std::slice::from_mut(&mut t.bar), &mut vaults).tell);
                t.bar.vaults(&vaults);
                assert!(!seen.look(std::slice::from_mut(&mut t.bar), &mut vaults).tell);
                let desk = &t.bar.quick.vault;
                assert!(desk.lock == Some(is) && desk.told.is_empty() && desk.index.is_empty());
                tell(&mut t, 3)?;
                t.bar.quick_is_sound(how);
                if how == "many" {
                    for (n, shot) in shots(&t.painter, &[&t.bar.screen], &[0, 40, 90, 160])?.iter().enumerate() {
                        shot.keep(&format!("vault-tile-{}-{}-opens-{n}", scale, if wide { "wide" } else { "small" }))?;
                    }
                }
                looked_at(&t, &format!("vault-tile-{}-{}-{how}", scale, if wide { "wide" } else { "small" }))?;
            }
        }
    }
    Ok(())
}

/// Each key with only its sign says what it is for, over it; and the words go with what they were of.
#[test]
fn a_key_with_only_a_sign_says_what_it_is_for() -> Result<()> {
    let mut p = Trial::new(Look::Islands, Edge::Bottom, TALL, Box::new(Fake::new("open", 40)), "tips")?;
    let says = |p: &mut Trial, act: Act| -> Result<()> {
        let on = Hit::Quick(Spot::Vault(act), 0.0);
        let words = p.t.bar.said_of(Spot::Vault(act)).unwrap_or_else(|| panic!("{act:?} has only a sign"));
        assert!(p.t.bar.tells(on) && p.has(act), "{act:?}");
        p.t.bar.peek(&p.t.engine, &p.t.painter, Some((on, words)), &[])?;
        let (key, over) = (p.t.bar.sign_at(Hit::Quick(Spot::Vault(act), 0.0)).unwrap(), p.t.bar.peek.as_ref().unwrap().at);
        assert!(over.y + over.h <= key.y && (over.x..over.x + over.w).contains(&(key.x + key.w / 2.0)), "{act:?}: {over:?} over {key:?}");
        Ok(())
    };
    for act in [Act::Lock, Act::Sync, Act::Make, Act::Vaults] {
        says(&mut p, act)?;
        p.keep(&format!("{act:?}"))?;
    }
    p.does(Act::Vaults)?;
    p.does(Act::Back)?;
    p.opens("Aurora")?;
    for act in [Act::Copy(Field::User), Act::Eye(Field::Password), Act::Copy(Field::Password), Act::Copy(Field::Code), Act::Site(0)] {
        says(&mut p, act)?;
    }
    p.keep("site")?;
    // What is written needs no other words; and neither a page nor a panel that goes leaves them behind.
    assert!(!p.t.bar.tells(Hit::Quick(Spot::Back, 0.0)) && !p.t.bar.tells(Hit::Quick(Spot::Vault(Act::Row(0)), 0.0)));
    p.does(Act::Back)?;
    assert!(p.t.bar.peek.is_none());
    says(&mut p, Act::Lock)?;
    p.t.bar.open(None)?;
    assert!(p.t.bar.peek.is_none());
    Ok(())
}
