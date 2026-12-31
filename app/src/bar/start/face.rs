//! The user's picture, which Windows 7's menu and Windows 8.1's have by their name.
use super::*;
use lumbak_compose::shaded;

/// The user's picture as it was last read, for the next time too; and whether that is news to the menu.
pub(super) static FACE_READ: Mutex<Read> = Mutex::new(Read { face: None, new: false });

pub(super) struct Read {
    pub face: Option<Icon>,
    pub new: bool,
}

/// It is read, that big, off this thread, and `tell` called if it is another than it was. (The user may have chosen
/// another since. Not in a test: it is theirs.)
pub(super) fn read_face(tell: fn(), side: u32) {
    if cfg!(test) {
        return;
    }
    lumbak_core::aside::spawn(move || {
        let face = programs::face(side);
        let mut read = FACE_READ.lock().unwrap_or_else(|e| e.into_inner());
        if face.is_some() && face.as_ref().map(|p| &p.bgra) != read.face.as_ref().map(|p| &p.bgra) {
            *read = Read { face, new: true };
            drop(read);
            tell();
        }
    });
}

/// Somebody, for who has chosen no picture, in the box of that side.
pub(super) fn somebody(dc: &Context, side: f32, of: [Color; 2]) -> Result<()> {
    shaded(dc, Shape { x: 0.0, y: 0.0, w: side, h: side, r: 0.0 }, &[(0.0, of[0]), (1.0, of[1])])?;
    logo(dc, "M12 4.5A4.2 4.2 0 0 1 12 12.9A4.2 4.2 0 0 1 12 4.5zM3.5 24C3.5 17.8 7.2 14.6 12 14.6C16.8 14.6 20.5 17.8 20.5 24z", (0.0, 0.0), side, Color { A: 235, ..WHITE })
}
