//! The widgets that are hooked to an edge of the screen: one bar more for each, after all the whole ones, on every monitor that has
//! one of those. What there is to be is in the settings (`Settings::hooks`), and it is looked at at the end of each turn of the loop:
//! so whoever changes them, takes one in the hand, or makes the bars again has nobody to tell. What one is, is `bar/hooked.rs`.
use super::*;
use lumbak_core::settings::Part;

/// How many whole bars there are: the first of the list.
pub fn whole(bars: &[Bar]) -> usize {
    bars.iter().position(Bar::is_tab).unwrap_or(bars.len())
}

/// The bar that has that part of the monitor bar `i` is on: what it is hooked on, or the whole bar. So what opens a panel that somebody asked
/// for with a key, or from another panel, opens it where that part is.
pub fn of(bars: &[Bar], i: usize, part: Part) -> usize {
    let there = |bar: &Bar| bars.get(i).is_some_and(|one| one.beside_bar(bar));
    let tab = bars.iter().position(|bar| there(bar) && bar.tab().is_some_and(|tab| tab.part == part));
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

/// Those there are are those there have to be. Whether any is new: it is to be told what it says, and then to [come](come).
pub fn settle(bars: &mut Vec<Bar>, (engine, painter, sound): (&Engine, &Painter, &Sound)) -> Result<bool> {
    let all = whole(bars);
    let mut n = all;
    while n < bars.len() {
        let on = bars[..all].iter().position(|bar| bar.beside_bar(&bars[n]));
        let wanted = on.map(|i| bars[i].hooks_wanted()).unwrap_or_default();
        match wanted.into_iter().find(|hook| !bars[n].is_over() && bars[n].tab().is_some_and(|tab| (tab.part, tab.edge) == (hook.part, hook.edge))) {
            Some(hook) => {
                bars[n].tab_moves(hook)?;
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
    let mut new = false;
    for i in 0..all {
        for hook in bars[i].hooks_wanted() {
            if !bars[all..].iter().any(|tab| tab.beside_bar(&bars[i]) && tab.tab() == Some(hook)) {
                let tab = Bar::hook(engine, painter, sound, &bars[i], hook)?;
                bars.push(tab);
                new = true;
            }
        }
    }
    Ok(new)
}

/// The new ones, told what they say, come from where the bar had them.
pub fn come(bars: &mut [Bar]) -> Result<()> {
    let all = whole(bars);
    let (whole, tabs) = bars.split_at_mut(all);
    for tab in tabs.iter_mut().filter(|tab| tab.is_fresh()) {
        let from = match (whole.iter_mut().find(|bar| bar.beside_bar(tab)), tab.tab()) {
            (Some(bar), Some(hook)) => bar.gives(hook.part, tab.tab_at())?,
            _ => None,
        };
        tab.comes(from)?;
    }
    Ok(())
}
