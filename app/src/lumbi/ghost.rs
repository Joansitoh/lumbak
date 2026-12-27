//! Lumbi's own pointer while it uses the screen: its head comes out of the bar, goes to where the next step is before the step
//! is done, and goes back in at the end, or as soon as it is stopped. It only shows: what does each step, and all that is
//! looked at before it, is in `hands`, which waits for it to be there.
use super::*;
use crate::accent;
use crate::bar::mascot::{self, Pose};
use lumbak_compose::{Pointer, scale_at};
use lumbak_core::gesture;
use lumbak_platform::hands::Shown;
use std::sync::Mutex;
use std::sync::PoisonError;
use std::sync::mpsc::{SyncSender, sync_channel};

/// The hands are about to do something somewhere.
const CALLS: u32 = WM_APP + 94;
/// How long the hands wait for us to say how long it takes to get there. With no answer they go on without it.
const ANSWER: Duration = Duration::from_millis(150);
/// The head is over the bar's for a moment before the bar's goes out of sight, and at the end after it is back: two windows
/// don't change in the same frame.
const BOTH: u32 = 50;

static ASKED: Mutex<Vec<(Shown, SyncSender<Duration>)>> = Mutex::new(Vec::new());

pub(super) fn ask(what: Shown) -> std::sync::mpsc::Receiver<Duration> {
    let (send, receive) = sync_channel(1);
    ASKED.lock().unwrap_or_else(PoisonError::into_inner).push((what, send));
    crate::post(CALLS);
    receive
}

/// On the hands' thread. How long to wait for it to be there.
pub(super) fn told(what: Shown) -> Duration {
    let goes = matches!(what, Shown::To(_));
    let answer = ask(what);
    if goes { answer.recv_timeout(ANSWER).unwrap_or_default() } else { Duration::ZERO }
}

pub(super) struct Ghost {
    pointer: Pointer,
    /// The bar it came out of.
    bar: HWND,
    pose: Pose,
    /// What it plays now has until then.
    busy: Instant,
    /// It is on its way back: when it is over, and what wakes us then.
    over: Option<(Instant, usize)>,
}

impl Drop for Ghost {
    fn drop(&mut self) {
        if let Some((_, timer)) = self.over {
            unsafe { _ = KillTimer(None, timer) };
        }
    }
}

impl Lumbi {
    /// At the end of each turn of the loop: what the hands asked for, and its way back once there is nothing more to do.
    pub(super) fn haunts(&mut self, bars: &[Bar], painter: &Painter) -> Result<()> {
        let asked = std::mem::take(&mut *ASKED.lock().unwrap_or_else(PoisonError::into_inner));
        let (phase, now) = (self.task.phase(), Instant::now());
        let stays = self.enabled && self.mind.is_some() && matches!(phase, Phase::Thinking | Phase::Acting | Phase::Asking);
        for (what, answer) in asked.into_iter().filter(|_| stays) {
            match what {
                Shown::To(at) => {
                    let to = (at.0 as f32, at.1 as f32);
                    let wait = self.rises(bars, painter, to)?;
                    let Some(ghost) = &mut self.ghost else { continue };
                    let lasts = ghost.pointer.go(to, scale_at(at), wait)?;
                    (ghost.busy, ghost.pose) = (now + lasts, Pose::Rests);
                    _ = answer.send(lasts);
                }
                Shown::Click | Shown::Types => if let Some(ghost) = &mut self.ghost {
                    let click = matches!(what, Shown::Click);
                    if click { ghost.pointer.press()?; } else { ghost.pointer.types()?; }
                    ghost.busy = now + Duration::from_millis(if click { 350 } else { 1000 });
                }
            }
        }
        let Some(ghost) = &mut self.ghost else { return Ok(()) };
        let home = bars.iter().find(|bar| bar.screen.input() == ghost.bar);
        match ghost.over {
            Some((over, _)) if now >= over => self.ghost = None,
            Some(_) => {}
            None if !stays => {
                let Some(bar) = home else { self.ghost = None; return Ok(()) };
                let lasts = ghost.pointer.home(bar.lumbi_home())?.as_millis() as u32;
                bar.lumbi_lent(false, lasts)?;
                let ends = lasts + 2 * BOTH;
                ghost.over = Some((now + Duration::from_millis(ends.into()), unsafe { SetTimer(None, 0, ends + 10, None) }));
            }
            // Between two steps it is seen to think, or to wait for a yes, there where it is.
            None => {
                let pose = match phase { Phase::Thinking => Pose::Thinks, Phase::Asking => Pose::Asks, _ => Pose::Rests };
                if now >= ghost.busy && std::mem::replace(&mut ghost.pose, pose) != pose {
                    ghost.pointer.play(mascot::motion(pose).as_ref())?;
                }
            }
        }
        Ok(())
    }

    /// It is out, for whatever comes: at once if it already was, and else over the head of the bar's, which is out of sight from
    /// then on. How long that takes, ms. (If Windows can't make it, the work is done with none.)
    fn rises(&mut self, bars: &[Bar], painter: &Painter, to: (f32, f32)) -> Result<u32> {
        if let Some(ghost) = &mut self.ghost {
            if let Some((_, timer)) = ghost.over.take() {
                unsafe { _ = KillTimer(None, timer) };
                if let Some(bar) = bars.iter().find(|bar| bar.screen.input() == ghost.bar) { bar.lumbi_lent(true, 0)?; }
            }
            return Ok(0);
        }
        let Some(bar) = bars.iter().find(|bar| Some(bar.screen.input()) == self.owner).or(bars.first()) else { return Ok(0) };
        let sleep = gesture::read(mascot::SLEEP).expect("our own drawing");
        // (Sharp on the monitor of most px it is known to be on.)
        let scale = bars.iter().map(|bar| bar.screen.scale).fold(scale_at((to.0 as i32, to.1 as i32)), f32::max);
        let Ok(pointer) = Pointer::new(painter, scale, accent::now(), mascot::EYES, &sleep) else { return Ok(0) };
        pointer.rise(bar.lumbi_home())?;
        bar.lumbi_lent(true, BOTH)?;
        self.ghost = Some(Ghost { pointer, bar: bar.screen.input(), pose: Pose::Rests, busy: Instant::now(), over: None });
        Ok(BOTH)
    }
}
