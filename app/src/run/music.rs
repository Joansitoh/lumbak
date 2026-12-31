//! What is done to what plays, from the pill's panel or from the big player.
use crate::*;

/// What a click on the music does, in the pill's panel or in the big player, on its bar or free. In a trial, or with a
/// made-up song, its player doesn't hear of it: that is only said.
pub fn song_does(spot: Spot, bar: &mut Bar, y: f32, mind: &mut Mind, apps: &mut Apps, (fake, trial): (bool, bool)) {
    let of = mind.source();
    match spot {
        // Its lyrics, and back to its cover; and from one of their lines.
        Spot::Lyrics | Spot::Back => {
            lyrics::again();
            let on = !bar.sings();
            bar.sing(on);
        }
        Spot::Verses => {
            if let Some(there) = bar.line_there(y) {
                seek(there, mind, fake, trial);
            }
        }
        Spot::Hush(id) => mixer::hush(id),
        // (Shown at once; a player that won't is asked how it is.)
        Spot::Shuffle => {
            let on = !mind.more.shuffle.unwrap_or_default();
            mind.more.shuffle = Some(on);
            really(spot, move || if !media::shuffle(of, on) { post(WM_MEDIA) });
        }
        Spot::Repeat => {
            let next = match mind.more.repeat {
                Some(media::Repeat::Off) => media::Repeat::All,
                Some(media::Repeat::All) => media::Repeat::One,
                _ => media::Repeat::Off,
            };
            mind.more.repeat = Some(next);
            really(spot, move || if !media::repeat(of, next) { post(WM_MEDIA) });
        }
        _ if fake || trial => eprintln!("would do: {spot:?}"),
        Spot::Player | Spot::Bring => {
            if let Some(player) = mind.state.media.as_ref().map(|track| track.app.clone()) {
                apps.bring(&player);
            }
        }
        Spot::Previous => _ = lumbak_core::aside::spawn(move || media::previous(of)),
        Spot::Play => _ = lumbak_core::aside::spawn(move || media::play_pause(of)),
        Spot::Next => _ = lumbak_core::aside::spawn(move || media::next(of)),
        // (What it shows is another once its app says so.)
        Spot::Own => mind.own.iter().for_each(|(window, own)| buttons::press(*window, own.id)),
        _ => {}
    }
}

/// What is playing goes on from there, in its player and in what we show of it.
pub fn seek(there: Played, mind: &mut Mind, fake: bool, trial: bool) {
    if fake || trial {
        eprintln!("would do: {:?} to {}", Spot::Seek, played::figures(there.at));
    } else {
        let of = mind.source();
        lumbak_core::aside::spawn(move || {
            if !media::seek(of, there.at) {
                post(WM_MEDIA);
            }
        });
    }
    // (In a trial over what really plays, it goes back to where that is.)
    if fake || !trial {
        mind.played = Some(there);
    }
}

impl App {
    /// See the function of that name.
    pub fn song_does(&mut self, spot: Spot, i: usize, y: f32) {
        song_does(spot, &mut self.bars[i], y, &mut self.mind, &mut self.apps, (self.args.plays().fake, self.args.trial))
    }

    /// The card of what is playing goes to another that has something to play.
    pub fn goes_to(&mut self, to: usize) -> Result<()> {
        self.mind.goes_to(to, &mut self.bars, &self.painter, &mut self.icons)
    }

    /// The button came up on bar `i`. If it held the line of what is playing, that goes on from there: it shows so before its
    /// player says it, and one that won't is asked where it is. True if it held any slider: then this was no click.
    pub fn let_go(&mut self, i: usize) -> Result<bool> {
        self.lets_go(i, self.args.plays().fake, self.args.trial)
    }

    /// (A made-up song is let go of so too, by the trial of it.)
    pub fn lets_go(&mut self, i: usize, fake: bool, trial: bool) -> Result<bool> {
        let Some(bar) = self.bars.get_mut(i) else { return Ok(false) };
        // (Its card was dragged: to another that has something to play, or back.)
        if let Some(by) = bar.card_let_go()? {
            let to = self.mind.sources.among.at.checked_add_signed(by);
            return to.map_or(Ok(()), |to| self.goes_to(to)).map(|_| true);
        }
        if let Some(there) = bar.sought() {
            seek(there, &mut self.mind, fake, trial);
            self.speak()?;
        }
        self.bars[i].drop_slider()
    }
}
