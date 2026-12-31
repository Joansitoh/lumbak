//! What a press, a drag or the wheel on the bar does, on the loop's side: `bar` shows it, and here it is done.

pub mod bar_pins;
pub mod blocks;
pub mod cards;
pub mod drops;
pub mod float;
pub mod folders;
pub mod hand;
pub mod hooks;
pub mod opener;
pub mod pinned;
pub mod pull;
pub mod quick;
pub mod shortcuts;
pub mod signs;
pub mod silence;
pub mod turned;

/// `what` the user has is written down in that folder. (None: a trial with no folder of its own, which writes nothing.)
pub fn keep(dir: Option<&std::path::Path>, what: &str, save: impl FnOnce(&std::path::Path) -> std::io::Result<()>) {
    if let Some(Err(e)) = dir.map(|dir| std::fs::create_dir_all(dir).and_then(|_| save(dir))) {
        eprintln!("lumbak: not saved, {what}: {e}");
    }
}
