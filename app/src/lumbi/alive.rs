//! What keeps Lumbi alive on the bar with nothing to do: one timer, there only while somebody can see it, that asks where the
//! pointer is and lets the eyes follow it (`lumbak_core::alive` says how often, and what else it does by itself). And how the
//! microphone is, for the mascot to show.
use super::*;
use lumbak_compose::moves;
use lumbak_core::alive::Alive;
use lumbak_platform::awake;
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

/// How Lumbi hears.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hearing {
    Off,
    /// The microphone is open, and it waits for its name, or for a "stop".
    Waiting,
    /// It heard its name, or its key was pressed: what is said is for it.
    Awake,
    /// And somebody is saying it now.
    Talking,
    /// It is Lumbi that talks, and it can be talked over.
    Speaks,
}

pub(super) struct Life {
    timer: usize,
    every: u32,
    since: Instant,
    alive: Alive,
}

impl Drop for Life {
    fn drop(&mut self) {
        unsafe { _ = KillTimer(None, self.timer) };
    }
}

impl Lumbi {
    pub fn hearing(&self) -> Hearing {
        if let Some(pretends) = &self.pretends {
            return pretends.hearing;
        }
        if let Some(hearing) = self.hears_live() {
            return hearing;
        }
        // (`Heard::Talking` turns the loop as somebody begins to talk, and as they stop.)
        // Waiting for its name too: it pricks up its ears before it knows whether it is for it.
        match self.task.phase() == Phase::Listening || self.hears_answer() {
            _ if !self.hears => Hearing::Off,
            _ if ear::talking() => Hearing::Talking,
            true => Hearing::Awake,
            false => Hearing::Waiting,
        }
    }

    /// The timer is there while the mascot can be seen on some bar and Windows lets things move; else there is none.
    pub(super) fn keep(&mut self, bars: &[Bar]) {
        let lives = self.enabled && !cfg!(test) && awake::now() && bars.iter().any(|bar| !bar.out()) && moves();
        if lives == self.life.is_some() {
            return;
        }
        self.life = None;
        if lives {
            const FIRST: u32 = 200;
            let timer = unsafe { SetTimer(None, 0, FIRST, None) };
            self.life = (timer != 0).then(|| Life { timer, every: FIRST, since: Instant::now(), alive: Alive::new(0) });
        }
    }

    /// That message is its timer's, and nothing else has to look at it: what is asked, and what is told to the compositor only
    /// if the eyes go somewhere else.
    pub fn beat(&mut self, m: &MSG, bars: &mut [Bar]) -> Result<bool> {
        if !m.hwnd.is_invalid() || m.message != WM_TIMER || self.life.as_ref().is_none_or(|life| life.timer != m.wParam.0) {
            return Ok(false);
        }
        self.keep(bars);
        let hearing = self.hearing();
        let free = matches!(self.task.phase(), Phase::Idle | Phase::Done | Phase::Stopped | Phase::Failed) && matches!(hearing, Hearing::Off | Hearing::Waiting);
        let (mut at, mut last) = (POINT::default(), LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 });
        // (Neither is known while the lock screen or a question of Windows' has the desktop.)
        if unsafe { GetCursorPos(&mut at).is_err() || !GetLastInputInfo(&mut last).as_bool() } {
            return Ok(true);
        }
        let made_up = self.pretends.as_ref().and_then(|pretends| pretends.pointer(bars));
        let at = made_up.unwrap_or((at.x, at.y));
        let Some(life) = &mut self.life else { return Ok(true) };
        let mut beat = life.alive.beat(life.since.elapsed().as_millis() as u64, at, last.dwTime, free);
        beat.asleep |= self.pretends.as_ref().is_some_and(|pretends| pretends.dozes);
        if beat.next != life.every {
            // (The same timer, another wait.)
            let timer = unsafe { SetTimer(None, life.timer, beat.next, None) };
            if timer != 0 {
                (life.timer, life.every) = (timer, beat.next);
            }
        }
        bars.iter_mut().filter(|bar| !bar.out()).try_for_each(|bar| bar.lumbi_lives(beat, at))?;
        Ok(true)
    }
}
