//! The loop's part of the trials: what each step of theirs, a message of its own, does to the bars.
use super::{full, joined, messages, pill, player, stacks};
use crate::*;

impl App {
    /// Whether that message was a trial's: then it is done.
    pub fn trial_hears(&mut self, message: u32, w: usize, l: isize) -> Result<bool> {
        match message {
            WM_OVERFLOW => {
                if overflow::step(w, &mut self.chosen, &self.bars) {
                    self.give()?;
                    self.tell_sheet()?;
                }
            }
            // A step of the trial of the Start menu's options: the settings are these, and the menu may go or come.
            WM_START if w > 0 => {
                if let (Some(step), false) = (bar::start_steps(self.chosen.start_menu).get(w - 1), self.bars.is_empty()) {
                    if w == 1 {
                        self.start.pretend_used();
                    }
                    (step.change)(&mut self.chosen);
                    self.give()?;
                    self.speak()?;
                    let i = bar::with_apps(&self.bars, |_| true);
                    if step.turns && self.start_asked(i)? {
                        self.start_menu(i)?;
                    }
                    eprintln!("  the Windows key would be {}", if wants(&self.chosen).start { "ours" } else { "Windows'" });
                    self.tell_sheet()?;
                }
            }
            WM_START_RAISE => {
                if let (true, Some(i)) = (self.args.trial, self.bars.iter().position(Bar::starting))
                    && let Some(ask) = self.bars[i].start_raise(&self.painter, &mut self.start)?
                {
                    self.start_does(i, ask)?;
                }
            }
            WM_SONGS => match w {
                songs::OPEN => self.first_home()?,
                songs::DROP => _ = self.lets_go(0, true, true)?,
                _ => if let Some(bar) = self.bars.first_mut() {
                    if w == songs::SHUT { bar.open(None)? } else { bar.song_hold(w as f32 / 100.0)? }
                },
            },
            blocks::WM_BLOCKS => self.bars.first().into_iter().for_each(blocks::tell),
            WM_PLAYER => match w {
                player::OPEN => self.first_home()?,
                player::DROP => _ = self.lets_go(0, true, true)?,
                _ => if let Some(bar) = self.bars.first_mut() {
                    match w {
                        player::SHUT => bar.open(None)?,
                        player::CARD.. => bar.card_hold(player::CARD as f32 / 100.0 + 1.0 - w as f32 / 100.0)?,
                        player::HOLD.. => bar.song_hold((w - player::HOLD) as f32 / 100.0)?,
                        _ => if let Some((x, y)) = bar.middle_of(player::SPOTS[w - player::CLICKS]) {
                            EVENTS.with_borrow_mut(|events| events.push(Event::Click(bar.screen.input(), x, y)));
                        },
                    }
                },
            },
            WM_PLACES => {
                self.bars.first().into_iter().for_each(|bar| {
                    hand::tell(bar);
                    folders::tell(bar);
                    bar::flat::tell(bar);
                });
                if let (true, Some(bar)) = (self.args.plays().start, self.bars.first_mut()) {
                    bar::start_tell(bar);
                }
            }
            WM_FAKE_WINDOWS => {
                if trial::windows::answer(w, &self.bars, &self.apps, &mut self.chosen, &mut self.pins) {
                    self.bars.iter_mut().try_for_each(|bar| bar.set(&self.chosen))?;
                    wins_changed();
                }
            }
            WM_PLAY_STYLE => {
                let style = w.checked_sub(1).and_then(|n| lumbak_core::blocks::Style::ALL.get(n));
                self.chosen.start_blocks = style.map(|style| style.menu()).unwrap_or_default();
                self.give()?;
                self.speak()?;
            }
            WM_PLAY_ICONS => if let Some(open) = &mut self.sheet { open.play()? },
            WM_PLAY_LANGUAGES => if let Some(open) = &mut self.sheet { open.play_languages() },
            WM_PLAY_WELCOME => {
                if self.args.fake("--fake-welcome") && w == usize::MAX {
                    leave();
                } else if let Some(open) = &self.welcome {
                    open.play(w, &self.chosen);
                }
            }
            WM_PLAY_MOVED => {
                match (bar::moved::hand(w), &self.scene, main_screen(&self.bars)) {
                    (bar::moved::Hand::End, ..) => leave(),
                    (bar::moved::Hand::Shut, ..) => self.welcome.iter().for_each(Welcome::shut),
                    (bar::moved::Hand::See, None, Some(on)) => Scene::open(&mut self.scene, &self.engine, &self.painter, Old::default(), None, on)?,
                    (hand, Some(open), _) => open.play(hand),
                    _ => eprintln!("  there is nothing to do that in"),
                }
            }
            WM_PLAY_ACCENT => {
                match (accent::asked(w, l), self.bars.first_mut()) {
                    (accent::Ask::Panel(true), Some(bar)) => {
                        quick::play(0, quick::Stage { bar, tuned: &mut self.tuned, leaving: &mut self.leaving, chosen: &mut self.chosen })?;
                        tune_one(bar, &self.painter, self.heard, &self.tuned, self.leaving)?;
                        bar.open(Some(Panel::Quick))?;
                        self.opened = Some((bar.screen.input(), in_front()));
                    }
                    (accent::Ask::Panel(false), Some(bar)) => bar.open(None)?,
                    // (Let go, all goes the way it does when Windows' colours change.)
                    (accent::Ask::Is(to, last), Some(bar)) => {
                        self.chosen.accent = to;
                        if last {
                            EVENTS.with_borrow_mut(|q| q.push(Event::Colours(bar.screen.input())));
                        } else {
                            accent::tell(&self.painter, &self.chosen, false)?;
                            self.tell_sheet()?;
                        }
                    }
                    _ => {}
                }
            }
            WM_PLAY_ADMIN => if let Some(bar) = self.bars.first_mut() {
                self.administrators.play(w, bar, &mut self.pins, &mut self.mind.state)?;
                post(WM_ADMIN);
            },
            _ => return self.pill_hears(message, w),
        }
        Ok(true)
    }

    /// Those after which the pill says what is most pressing.
    fn pill_hears(&mut self, message: u32, w: usize) -> Result<bool> {
        match message {
            WM_FAKE_PILL | WM_PLAY_RESUME => {
                let Some(bar) = self.bars.first_mut() else { return Ok(true) };
                if message == WM_FAKE_PILL { pill::play(w, bar, &self.painter, &mut self.mind)? } else { self.again.play(w, bar, &mut self.mind.state, &mut self.apps)? }
            }
            WM_FAKE_MESSAGES => messages::play(w, &mut self.chosen, &mut self.bars, &self.painter, &mut self.start, &mut self.mind, &mut self.icons)?,
            WM_FAKE_STACKS => stacks::play(w, &mut self.chosen, &mut self.bars, &self.painter, &mut self.start, &mut self.mind, &mut self.icons)?,
            WM_FAKE_FULL => full::play(w, &mut self.bars, &mut self.mind)?,
            WM_FAKE_JOINED => {
                if w == 0 {
                    self.play_quick(0)?; // (a made-up laptop)
                }
                joined::play(w, &mut self.chosen, &mut self.bars, &self.painter, &mut self.start, &mut self.mind, (self.heard, &self.tuned))?;
            }
            _ => return Ok(false),
        }
        self.speak()?;
        Ok(true)
    }

    fn first_home(&mut self) -> Result<()> {
        if self.bars.is_empty() { Ok(()) } else { self.home(0) }
    }
}
