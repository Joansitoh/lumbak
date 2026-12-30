//! What is in both shapes of a change goes from one to the other, seen frame by frame.
use super::*;
use crate::trial::vault::{Kept, entries};
use lumbak_core::mail::told::hue;
use std::sync::Arc;

/// One vault, open, with these.
struct Open(Arc<Kept>);

impl Holds for Open {
    fn told(&self) -> Vec<Vault> {
        vec![Vault { id: 1, name: "Bitwarden".into(), stage: Stage::Open { as_of: 1, sign_in: false }, company: false, fail: None, checked: false, wrote: Default::default(), hello: None, held: Some(self.0.clone()) }]
    }
    fn asks(&mut self, _: u32, _: Ask, _: Option<Click>) {}
    fn came(&mut self) {}
}

/// The entry that is followed: no other has a circle of its colour.
const OF: usize = 22;

fn trial(look: Look, edge: Edge, sized: (f32, (i32, i32))) -> Result<(Trial, String, [u8; 3])> {
    let mut all = entries(40);
    let of = |name: &str| hue("", name, HUES.len());
    let own = of(&all[OF].name);
    for entry in all.iter_mut().enumerate().filter(|(n, _)| *n != OF).map(|(_, entry)| entry) {
        while of(&entry.name) == own {
            entry.name.push('.');
        }
    }
    let name = all[OF].name.clone();
    Ok((Trial::new(look, edge, sized, Box::new(Open(Arc::new(Kept(all)))), "moves")?, name, HUES[own]))
}

/// The middle of its circle in that picture, and how wide it is, px; none if it isn't there whole. (Another that comes in may be of about that
/// colour for a moment: it is the biggest.)
fn circle(shot: &Frame, [r, g, b]: [u8; 3]) -> Option<(f32, f32, f32)> {
    let like = |px: &[u8; 4]| [(px[0], b), (px[1], g), (px[2], r)].iter().all(|(a, b)| a.abs_diff(*b) < 6);
    let line = |y: i32| (0..shot.w).filter(|x| like(&shot.px[(y * shot.w + x) as usize])).collect::<Vec<_>>();
    let lines: Vec<(i32, Vec<i32>)> = (0..shot.h).map(|y| (y, line(y))).filter(|(_, line)| !line.is_empty()).collect();
    let whole = lines.chunk_by(|a, b| b.0 == a.0 + 1).max_by_key(|part| part.iter().map(|(_, line)| line.len()).sum::<usize>())?;
    let (from, to) = (whole.iter().filter_map(|(_, line)| line.first()).min()?, whole.iter().filter_map(|(_, line)| line.last()).max()?);
    (whole.len() > 24).then(|| ((from + to) as f32 / 2.0, (whole[0].0 + whole[whole.len() - 1].0) as f32 / 2.0, (to - from + 1) as f32))
}

/// Its row's place in the list; opened and left again, its circle begins and ends exactly there, and is never anywhere but on its way.
fn goes_and_comes(p: &mut Trial, colour: [u8; 3], when: &str) -> Result<()> {
    let row = p.desk().found.iter().position(|found| found.1.entry == OF).unwrap();
    let film = |p: &Trial, times: &[u64]| shots(&p.t.painter, &[&p.t.bar.screen], times);
    let at = |shot: &Frame| circle(shot, colour);
    let off = |a: (f32, f32, f32), b: (f32, f32, f32), by: f32| (a.0 - b.0).abs() > by || (a.1 - b.1).abs() > by || (a.2 - b.2).abs() > by;
    let rests = at(&film(p, &[700])?[0]).unwrap_or_else(|| panic!("{when}: its row isn't seen"));
    let times: Vec<u64> = (0..18).map(|n| n * 25).chain([500, 700]).collect();
    p.does(Act::Row(row))?;
    let into = film(p, &times)?;
    let page = at(&into[into.len() - 1]).unwrap();
    assert!(off(rests, page, 20.0), "{when}");
    // (Taken from the first frame there is, which may be late, but it is never past its row on the other side.)
    let first = at(&into[0]).unwrap();
    let within = |v: f32, a: f32, b: f32| v >= a.min(b) - 2.0 && v <= a.max(b) + 2.0;
    assert!(within(first.0, rests.0, page.0) && first.1 >= page.1 - 6.0 && first.1 <= rests.1.max(page.1) + 2.0, "{when}: from {first:?}, of {rests:?} to {page:?}");
    p.does(Act::Back)?;
    let back = film(p, &times)?;
    for (shot, ms) in back.iter().zip(&times) {
        // (One spring takes it: it is as good as there before its row's own is seen, and then there.)
        let now = at(shot).unwrap_or_else(|| panic!("{when}: at {ms} ms it isn't seen"));
        assert!(*ms < 325 || !off(now, rests, if *ms < 500 { 6.0 } else { 1.0 }), "{when}: at {ms} ms it is at {now:?}, and its row at {rests:?}");
    }
    if std::env::var_os("LUMBAK_SHOTS").is_some() {
        for (way, frames) in [("in", &into), ("back", &back)] {
            for n in [0, 2, 4, 7, 11, 13, 19] {
                frames[n].keep(&format!("vault-moves-{when}-{way}-{:03}", times[n])).unwrap();
            }
        }
    }
    Ok(())
}

#[test]
fn an_entry_goes_back_to_its_row_as_it_came() -> Result<()> {
    for (look, edge, sized) in [(Look::Islands, Edge::Bottom, TALL), (Look::Base, Edge::Top, (1.5, (1200, 1000)))] {
        let (mut p, name, colour) = trial(look, edge, sized)?;
        // The list rolled down to it, and some more, for at the edge it fades; and with a search on.
        p.desk().chosen = p.desk().found.iter().position(|found| found.1.entry == OF).unwrap() + 2;
        p.desk().seeks = true;
        p.tell()?;
        goes_and_comes(&mut p, colour, if edge == Edge::Top { "rolled-150" } else { "rolled" })?;
        p.types(&name[..name.len() - 1])?;
        goes_and_comes(&mut p, colour, if edge == Edge::Top { "found-150" } else { "found" })?;
    }
    Ok(())
}

/// Opened again as soon as a search has brought its row up, it comes from there, not from where the row was when it went back to it.
#[test]
fn it_comes_from_where_a_search_has_put_its_row() -> Result<()> {
    let (mut p, name, _) = trial(Look::Islands, Edge::Bottom, TALL)?;
    let row = p.desk().found.iter().position(|found| found.1.entry == OF).unwrap();
    (p.desk().chosen, p.desk().seeks) = (row, true);
    p.tell()?;
    p.does(Act::Row(row))?;
    p.does(Act::Back)?;
    p.types(&name[..name.len() - 1])?;
    let part = |p: &Trial, what: fn(&Bit) -> bool| {
        let part = p.t.bar.quick.body.as_ref().unwrap().parts().iter().find(|part| matches!(&part.key, Key::Vault(bit) if what(bit))).unwrap();
        (part.at.y, -part.piece.now().1, part.at.h)
    };
    // (The strip is still rolling up: what is seen stays where it is seen, so it is told from the page's top.)
    std::thread::sleep(Duration::from_millis(700));
    let (at, _, high) = part(&p, |bit| matches!(bit, Bit::Row(..)));
    p.does(Act::Row(0))?;
    let (to, from, _) = part(&p, |bit| matches!(bit, Bit::Round(_)));
    assert!(from > to.min(at) - 2.0 && from < to.max(at) + high, "from {from}, of a row at {at} to {to}");
    Ok(())
}

/// Turned round half way, as many times as one likes, it goes on from where it is and as big as it is.
#[test]
fn turned_round_half_way_it_never_jumps() -> Result<()> {
    let (mut p, _, _) = trial(Look::Islands, Edge::Bottom, TALL)?;
    let row = p.desk().found.iter().position(|found| found.1.entry == OF).unwrap();
    (p.desk().chosen, p.desk().seeks) = (row, true);
    p.tell()?;
    // (The list has rolled down to it.)
    std::thread::sleep(Duration::from_millis(600));
    let roll = |p: &Trial| p.t.bar.quick.body.as_ref().unwrap().roll.now();
    // Its circle and its name, on the screen: those of the page, or those on their way back.
    let seen = |p: &Trial| {
        let body = p.t.bar.quick.body.as_ref().unwrap();
        let of = |what: fn(&Bit) -> bool| {
            let part = p.t.bar.quick.vault.homing.iter().chain(body.parts()).find(|part| matches!(&part.key, Key::Vault(bit) if what(bit))).unwrap();
            let (x, up) = part.piece.now();
            (x, -up - roll(p), part.piece.sized())
        };
        [of(|bit| matches!(bit, Bit::Round(_))), of(|bit| matches!(bit, Bit::Name(_)))]
    };
    // (Told again it goes on: what is told takes some ms, in which it goes at its own speed.)
    p.does(Act::Row(row))?;
    for act in [Act::Back, Act::Row(row), Act::Back, Act::Row(row)] {
        std::thread::sleep(Duration::from_millis(45));
        let (was, at) = (seen(&p), Instant::now());
        p.t.bar.vault_does(act, &mut *p.vaults);
        p.t.bar.vaults(&*p.vaults);
        tell(&mut p.t, 3)?;
        let (now, took) = (seen(&p), at.elapsed().as_secs_f32());
        for (was, now) in was.into_iter().zip(now) {
            // (Its spring never goes faster than some 0.45 of its way in 1/ω, 55 ms.)
            let most = |way: f32| 3.0 + way * (took / 0.055).min(1.0);
            assert!((was.0 - now.0).abs() < most(20.0) && (was.1 - now.1).abs() < most(500.0) && (was.2 - now.2).abs() < 0.02 + 0.2 * (took / 0.055).min(1.0), "{act:?}: {was:?}, {now:?}, {} ms", took * 1000.0);
        }
    }
    Ok(())
}
