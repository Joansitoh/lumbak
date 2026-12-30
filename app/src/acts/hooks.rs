//! The widgets that are hooked to an edge of the screen: one bar more for each edge, after all the whole ones, on every monitor that has
//! one of those. What there is to be is in the settings (`Settings::hooks`), and it is looked at at the end of each turn of the loop:
//! so whoever changes them, takes one in the hand, or makes the bars again has nobody to tell. What one is, is `bar/row/hooked.rs`.
use crate::*;
use lumbak_compose::Shape;
use lumbak_core::hook::Hook;
use lumbak_core::settings::Part;

/// How many whole bars there are: the first of the list.
pub fn whole(bars: &[Bar]) -> usize {
    bars.iter().position(Bar::is_tab).unwrap_or(bars.len())
}

/// The bar that has that part of the monitor bar `i` is on: the one it is hooked on, or the whole bar. So what opens a panel that somebody asked
/// for with a key, or from another panel, opens it where that part is.
pub fn of(bars: &[Bar], i: usize, part: Part) -> usize {
    let there = |bar: &Bar| bars.get(i).is_some_and(|one| one.beside_bar(bar));
    let tab = bars.iter().position(|bar| there(bar) && bar.tab_holds(part));
    tab.or_else(|| bars.iter().position(|bar| !bar.is_tab() && there(bar))).unwrap_or(i)
}

/// The same, of that panel.
pub fn of_panel(bars: &[Bar], i: usize, panel: bar::Panel) -> usize {
    let joined = bars.first().is_some_and(Bar::joined);
    of(bars, i, match panel {
        bar::Panel::Quick => Part::Status,
        bar::Panel::Month if joined => Part::Status,
        bar::Panel::Month => Part::Clock,
        bar::Panel::Widget(widget) => widget.part(),
        _ => Part::Pill,
    })
}

/// The quick settings were asked for from bar `i`: the one that opens them, with whatever is out on any other away first.
pub fn quick(bars: &mut [Bar], i: usize, opened: &mut Option<(HWND, HWND)>) -> Result<usize> {
    let to = of(bars, i, Part::Status);
    if to != i {
        clear(bars, to, opened)?;
        if !TRIAL.load(Relaxed) {
            post(WM_KEYBOARD);
        }
    }
    Ok(to)
}

/// Those there are are those there have to be, each with what it has to have. Whether anything is new on one: it is to be told what it says, and
/// then to [come](come).
pub fn settle(bars: &mut Vec<Bar>, (engine, painter, sound): (&Engine, &Painter, &Sound)) -> Result<bool> {
    let all = whole(bars);
    let wanted: Vec<Vec<Hook>> = bars[..all].iter().map(Bar::hooks_wanted).collect();
    if bars.len() == all && wanted.iter().all(Vec::is_empty) {
        return Ok(false);
    }
    // (What goes from one to another comes from where it is now.)
    let places: Vec<(usize, (Part, Shape))> = bars[all..].iter().flat_map(|tab| {
        let on = bars[..all].iter().position(|bar| bar.beside_bar(tab)).unwrap_or(all);
        tab.tab_places().into_iter().map(move |place| (on, place))
    }).collect();
    let was = |i: usize| -> Vec<(Part, Shape)> { places.iter().filter(|place| place.0 == i).map(|place| place.1).collect() };
    let at = |i: usize, edge: Edge| -> Vec<Hook> { wanted[i].iter().copied().filter(|hook| hook.edge == edge).collect() };
    let mut n = all;
    while n < bars.len() {
        let on = bars[..all].iter().position(|bar| bar.beside_bar(&bars[n]));
        let parts = on.zip(bars[n].tab_edge()).map(|(i, (edge, _))| at(i, edge)).unwrap_or_default();
        let (whole, tabs) = bars.split_at_mut(all);
        match on.map(|i| &whole[i]).filter(|on| !parts.is_empty() && tabs[n - all].suits(on.chosen())) {
            Some(on) => {
                tabs[n - all].tab_has(painter, on, parts, &was(whole.iter().position(|bar| bar.beside_bar(on)).unwrap_or(0)))?;
                n += 1;
            }
            None => {
                let mut gone = bars.remove(n);
                gone.tab_leaves()?;
                if let Some(i) = on {
                    bars[i].bin(gone);
                }
            }
        }
    }
    for i in 0..all {
        for edge in Edge::ALL {
            let parts = at(i, edge);
            if !parts.is_empty() && !bars[all..].iter().any(|tab| tab.beside_bar(&bars[i]) && tab.tab_edge().is_some_and(|tab| tab.0 == edge)) {
                let mut tab = Bar::hook(engine, painter, sound, &bars[i], edge)?;
                tab.tab_has(painter, &bars[i], parts, &was(i))?;
                bars.push(tab);
            }
        }
        if bars[i].held_part().is_some() {
            let near = bars[all..].iter().filter(|tab| tab.beside_bar(&bars[i])).flat_map(Bar::spots_of).collect();
            bars[i].told_near(near);
        }
    }
    Ok(bars[all..].iter().any(Bar::is_fresh))
}

/// What is new, told what it says, comes from where the bar had it.
pub fn come(bars: &mut [Bar]) -> Result<()> {
    let all = whole(bars);
    let (whole, tabs) = bars.split_at_mut(all);
    for tab in tabs.iter_mut().filter(|tab| tab.is_fresh()) {
        let mut on = whole.iter_mut().find(|bar| bar.beside_bar(tab));
        tab.comes(|part, to| on.as_mut().map_or(Ok(None), |bar| bar.gives(part, to)))?;
    }
    Ok(())
}
