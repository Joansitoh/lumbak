//! The clipboard for what is typed in a subview of the quick settings, off the loop: the program that has what was copied may take its
//! time. What was copied is the user's: it is never said, and in a trial it isn't read.
use crate::{WM_PAD, only_said, post};
use lumbak_platform::clipboard;
use std::sync::{Mutex, PoisonError};

/// What a worker has to say; `WM_PAD` says that there is something. (With no `Debug`: it is the user's.)
pub enum Said {
    Pasted(String),
    /// What was asked to be copied is in the clipboard.
    Copied,
}

static SAID: Mutex<Vec<Said>> = Mutex::new(Vec::new());

fn tell(said: Said) {
    SAID.lock().unwrap_or_else(PoisonError::into_inner).push(said);
    post(WM_PAD);
}

/// What there is since the last time.
pub fn said() -> Vec<Said> {
    std::mem::take(&mut *SAID.lock().unwrap_or_else(PoisonError::into_inner))
}

pub fn copy(text: String) {
    if only_said() {
        return tell(Said::Copied);
    }
    std::thread::spawn(move || {
        if clipboard::copy(&text).is_ok() {
            tell(Said::Copied);
        }
    });
}

/// The first `most` letters of what was copied; or `instead`, in a trial.
pub fn paste(most: usize, instead: &str) {
    if only_said() {
        return tell(Said::Pasted(instead.into()));
    }
    std::thread::spawn(move || clipboard::text(most).into_iter().for_each(|text| tell(Said::Pasted(text))));
}
