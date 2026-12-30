//! The widgets that are hooked to an edge of the screen: one bar more for each, after all the whole ones, on every monitor that has
//! one of those. What there is to be is in the settings (`Settings::hooks`), and it is looked at at the end of each turn of the loop:
//! so whoever changes them, takes one in the hand, or makes the bars again has nobody to tell. What one is, is `bar/hooked.rs`.
use super::*;

/// How many whole bars there are: the first of the list.
pub fn whole(bars: &[Bar]) -> usize {
    bars.iter().position(Bar::is_tab).unwrap_or(bars.len())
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
