//! The options are others: all that goes by them follows.
use crate::*;

impl App {
    /// They are these from now on, and stay (`last`), or are only being tried by a hand that is still on them.
    pub fn options_chosen(&mut self, now: Settings, last: bool) -> Result<()> {
        let was = std::mem::replace(&mut self.chosen, now);
        if was != self.chosen {
            self.proof.of(&was);
        }
        if self.args.placed && was.start_with_windows != self.chosen.start_with_windows {
            with_windows(self.chosen.start_with_windows);
        } else if self.args.trial && was.start_with_windows != self.chosen.start_with_windows {
            eprintln!("would {} with Windows", if self.chosen.start_with_windows { "start" } else { "no longer start" });
        }
        if was.islands_glass != self.chosen.islands_glass {
            for bar in &mut self.bars {
                bar.look(look(&self.chosen))?;
            }
        }
        let tabs = switch::wants(self.args.real, &self.chosen);
        if switch::wants(self.args.real, &was) != tabs {
            keys::switcher(tabs.0, switch_asked);
            self.switcher.prepare(&self.chosen, &self.apps.all, &self.bars, &mut self.icons);
            self.icons.fetch(icons_came);
        }
        // The strip is given back, or taken: windows reach the edge or stop at the bar.
        if (was.hide_automatically, was.hide_only_covered) != (self.chosen.hide_automatically, self.chosen.hide_only_covered) {
            self.bars.iter_mut().for_each(|b| b.hides(self.chosen.hide_automatically, self.chosen.hide_only_covered));
            if self.args.take && was.hide_automatically != self.chosen.hide_automatically {
                let strips = strips(&self.bars);
                self.explorer.ask(move || reserve(strips));
            }
        }
        if !self.chosen.start_windows {
            self.pins.windows.clear();
            self.start.windows_forgotten();
        }
        if was.vault_lock != self.chosen.vault_lock {
            self.vaults.choose(self.chosen.vault_lock);
        }
        if was.update_channel != self.chosen.update_channel {
            self.updater.turned(&self.chosen, &mut self.pins);
        }
        // Other bars: as when a monitor comes or goes.
        if was.screens != self.chosen.screens && self.settling == 0 {
            self.settling = ring_in(10);
        }
        // And a bar is of one look, one language, one size of buttons and at one edge for life: these go, and others come in their place.
        let reworded = was.language != self.chosen.language && lang::choose(self.chosen.language);
        lang::count(self.chosen.hours); // (the clock is told below, and the rest as it opens)
        if reworded {
            self.system.changed(); // (what the signs say is kept in `SYSTEM`)
        }
        // (So is what is written with another typeface: all of it again.)
        let reworded = self.painter.write_with(self.chosen.font == settings::Font::Inter) || reworded;
        if reworded || was.look != self.chosen.look || was.edge() != self.chosen.edge() || was.buttons() != self.chosen.buttons() {
            self.bars.iter_mut().filter(|b| reworded || !b.suits(&self.chosen)).try_for_each(Bar::sink)?;
            if self.settling != 0 {
                stop_timer(self.settling);
            }
            self.settling = ring_in(260);
        }
        if last {
            write_down(self.keep.as_deref(), "the settings weren't saved", |dir| self.chosen.save(dir));
            self.again.want(&self.chosen, &mut self.mind.state);
        }
        accent::tell(&self.painter, &self.chosen, last)?;
        if last {
            self.bars.iter_mut().try_for_each(Bar::recolour)?;
        }
        if let Some(all) = bar::own_icons::follow(&self.chosen, last, &mut self.icons) && (all || self.chosen.icons_in_start) {
            self.start.icons_again(None);
        }
        if was.language_sign != self.chosen.language_sign {
            self.sign()?;
        }
        lumbak_compose::move_lightly(self.chosen.light_motion);
        self.give()?;
        // The pill and the clock say what the options have them say now.
        self.speak()?;
        if (was.quiet_banners, was.pill_notifications, was.look) != (self.chosen.quiet_banners, self.chosen.pill_notifications, self.chosen.look) {
            self.hush();
        }
        let (time, next) = bar_clock(&self.chosen);
        stop_timer(self.minute);
        self.minute = ring_in(next);
        for bar in &mut self.bars {
            bar.tell(&time)?;
        }
        wins_changed(); // the marks under the apps follow an option
        if self.args.real && self.wanting != wants(&self.chosen) {
            self.wanting = wants(&self.chosen);
            take_keys(self.wanting);
        }
        self.loads.want(&self.chosen);
        self.ais.want(&self.chosen);
        self.devices.want(&self.chosen);
        self.talks.want(&self.chosen, &self.pins);
        if let Some(open) = &mut self.sheet {
            if reworded { open.reword(&self.painter, &self.chosen)? } else { open.tell(&self.painter, &self.chosen)? }
        }
        if let Some(open) = &mut self.welcome {
            if reworded { open.renew(&self.painter, &self.chosen)? } else { open.tell(&self.painter, &self.chosen)? }
        }
        if let (true, Some(open)) = (reworded, &mut self.scene) {
            open.renew(&self.painter)?;
        }
        if let (true, Some(open)) = (reworded, &mut self.latest) {
            open.renew(&self.painter)?;
        }
        Ok(())
    }
}
