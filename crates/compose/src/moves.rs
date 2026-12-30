//! What goes from one place to another, on the compositor's own thread.

//! The compositor: the windows of each monitor and an app's own, glass, surfaces, text, icons, animations.
//! Knows nothing about taskbars.
//!
//! Nothing here runs per frame. A [`Glass`] is told where to be and Windows' compositor takes it
//! there, on its own thread, at the screen's refresh rate.
pub mod beat;
pub mod deck;
pub mod flight;
pub mod mote;
#[cfg(test)]
pub mod pace;
pub mod pointer;
pub mod puppet;
pub mod rail;
pub mod rise;
pub mod roll;
pub mod sash;
pub mod slide;
pub mod stand;
pub mod swell;
