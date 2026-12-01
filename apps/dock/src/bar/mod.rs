//! The bar: one dock window per monitor (geometry, appbar strip, pointer), the magnifier and
//! the glass behind the bubbles.
pub mod arrange; // arranging the bar on the bar: what a drop saves, the mode's Esc / outside clicks
pub mod dock;
pub mod glass;
mod layout;
pub mod magnify;
mod monitors;
