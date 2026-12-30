//! A click on something of the pill's panel, of a notification's card, of the big player or of a block: what `Hit::Home` has.
use crate::*;

impl App {
    pub fn clicked_home(&mut self, i: usize, h: HWND, spot: Spot, y: f32) -> Result<()> {
        let now = Instant::now();
        match spot {
            // The music opens the big player (a flat bar has none, nor has the Start menu: there its app comes, below).
            // (Free on the screen it is there already, and shows where.)
            Spot::Player if !self.bars[i].flat() && self.bars[i].opened() == Some(Panel::Home) && float::here(&self.mind.float)? => {}
            Spot::Player if !self.bars[i].flat() && self.bars[i].opened() == Some(Panel::Home) => {
                self.mind.home(|home| self.bars[i].play_big(&self.painter, home, self.mind.more(false), &mut self.icons))?;
                if !self.args.plays().fake {
                    self.playing.changed(); // (for its picture, bigger)
                }
                self.tuning.changed(); // (for where the sound can go, one click from there)
            }
            Spot::Source(n) => self.mind.goes_to(n, &mut self.bars, &self.painter, &mut self.icons)?,
            // What is done to the music itself, in the big player or in the panel.
            Spot::Lyrics | Spot::Verses | Spot::Hush(_) | Spot::Shuffle | Spot::Repeat | Spot::Player | Spot::Bring | Spot::Previous | Spot::Play | Spot::Next | Spot::Own => self.song_does(spot, i, y),
            Spot::Back if self.bars[i].sings() => self.song_does(spot, i, y),
            Spot::Pin => {
                float::off(i, &mut self.mind, &mut float_room!(self))?;
                return Ok(());
            }
            Spot::Back => {
                self.bars[i].shrink()?;
                self.home(i)?;
            }
            // Where the sound goes is a subview of the quick settings'.
            Spot::Outputs => {
                self.leaving = false;
                let i = hooks::quick(&mut self.bars, i, &mut self.opened)?;
                self.bars[i].quick_view(lumbak_core::quick::Tile::Sound);
                self.open_quick(i)?;
                self.tuning.changed();
            }
            Spot::Tile(lumbak_core::quick::Tile::Mail) => {
                self.leaving = false;
                let i = hooks::quick(&mut self.bars, i, &mut self.opened)?;
                self.bars[i].quick_view(lumbak_core::quick::Tile::Mail);
                self.open_quick(i)?;
            }
            Spot::Fold => self.fold_month(i),
            // What it shows is made up, or this is a trial: Windows must not hear of it.
            // From its card, or from its menu.
            Spot::Dismiss(_) | Spot::Forget(_) => silence::clear(spot, &self.mind.held, (self.args.plays().fake, self.args.trial)),
            Spot::Allow | Spot::Act(OURS, _) => {
                if self.mind.mail_off() {
                    self.chosen.mail_notices = true;
                    self.keep_mails()?;
                }
                self.mind.unhush();
            }
            Spot::Tile(lumbak_core::quick::Tile::Quiet) => self.mind.turn_quiet(&mut self.tuned),
            Spot::Clear if mail::clear(&self.mind.held) => {}
            Spot::Clear | Spot::Manage if self.args.trial => {
                eprintln!("would do: {spot:?}");
                if self.args.plays().fake {
                    pretend_away(spot);
                }
            }
            Spot::Manage => wins::launch("ms-settings:notifications"),
            Spot::Seek => {} // held, not clicked
            Spot::Timer(minutes, focus) => {
                self.mind.state.timer = Some(Timer::start(if focus { Kind::Focus } else { Kind::Timer }, Duration::from_secs(minutes * 60), now));
            }
            Spot::Pause => {
                if let Some(timer) = &mut self.mind.state.timer {
                    if timer.state(now) == Status::Paused { timer.resume(now) } else { timer.pause(now) }
                }
            }
            Spot::End => self.mind.state.timer = None,
            // (If its program comes forward, the panel goes as the keyboard does.)
            Spot::Note(id) if mail::is(id) => {
                self.mail_opens(i, id)?;
                self.leaving = false;
                self.tuning.changed();
            }
            Spot::Act(id, n) if mail::is(id) => self.mails.pressed(id, n),
            // (Told again below.)
            Spot::Note(id) if self.unboxed && self.bars[i].note_opens(id) => {}
            Spot::Note(id) => self.press(id, notes::Part::Body),
            Spot::Act(id, n) => self.press(id, notes::Part::Button(n)),
            Spot::Answer(id) => {
                self.bars[i].answer(&self.painter, id)?;
                // (On its card, which nobody asked for, the keyboard is another's until now.)
                if self.bars[i].noticed() && self.opened.is_none() {
                    self.opened = Some((h, in_front()));
                    self.replying = true;
                    self.take_keyboard();
                }
            }
            Spot::Send(id) => {
                if !send_answer(&mut self.bars[i], &self.painter, &mut self.mind, id, self.args.plays().fake)? {
                    self.bars[i].answer(&self.painter, id)?;
                }
            }
            Spot::Copy(id) => {
                if let Some(code) = self.bars[i].code(id) {
                    copy(id, code, self.args.trial);
                }
            }
            Spot::Group(id) => self.bars[i].unfold_app(id),
            Spot::Whole(id) => self.bars[i].turn_note(id),
            Spot::Settings => {
                self.open_sheet(self.bars[i].screen.rect, Sheet::NOTICES)?;
                // (The window may be there, on another page.)
                if let Some(open) = &mut self.sheet {
                    open.look(&self.painter, &self.chosen, Sheet::NOTICES)?;
                }
                return Ok(());
            }
            Spot::Resume(yes) if pill::behind(&self.mind.state, now) == Face::Resume(pill::Resume::Admin) => self.administrators.answer(yes, &mut self.pins, &mut self.mind.state),
            Spot::Resume(yes) if pill::behind(&self.mind.state, now) == Face::Resume(pill::Resume::Update) => {
                self.mind.state.update = None;
                if yes { update::press() }
            }
            Spot::Resume(yes) => self.again.answer(yes, &mut self.mind.state, &mut self.apps),
            Spot::Code => self.vault_seen.takes(&*self.vaults),
            // A day of any month opens the calendar, and there it does what it says.
            Spot::Plan(does) => if self.bars[i].plan_does(does) {
                self.leaving = false;
                let to = hooks::quick(&mut self.bars, i, &mut self.opened)?;
                if to != i {
                    self.bars[to].quick_view(if matches!(does, plan::Does::Note(_)) { lumbak_core::quick::Tile::Notes } else { lumbak_core::quick::Tile::Agenda });
                }
                self.open_quick(to)?;
                self.tuning.changed();
            }
            Spot::Did(id) => self.mind.do_this(|todo| todo.turn(id)),
            Spot::Undo(id) => self.mind.do_this(|todo| todo.drop(id)),
            Spot::Clear => {
                std::thread::spawn(|| {
                    notes::clear();
                    post(WM_NOTES);
                });
            }
            Spot::Cards => self.bars[i].choose_cards(),
            Spot::Card(card) => quick::card(card, &mut self.chosen, &mut self.bars, self.sheet.as_mut(), &self.painter, self.keep.as_deref())?,
            Spot::Earlier | Spot::Later => self.mind.turn_month(spot),
            Spot::Today => self.mind.month = None,
            Spot::Daily => self.bars[i].turn_day(),
            _ => {} // (the quick settings' own)
        }
        // From its card, a notification that was opened or put away gives its place to the next.
        if let (true, Spot::Note(id) | Spot::Act(id, _) | Spot::Dismiss(id)) = (self.bars[i].noticed(), spot) {
            self.mind.state.away(id, now);
        }
        self.speak()?;
        Ok(())
    }
}
