//! What has others in it.
use std::ffi::c_void;
use windows::UI::Composition::{ContainerVisual, LayerVisual, ShapeVisual, SpriteVisual, Visual};
use windows::Win32::Foundation::E_POINTER;
use windows::core::{IUnknown, Interface, Result};

/// A visual that has others in it.
pub trait Holds: Interface {
    /// It has that one too, over the rest of what is in it.
    fn hold(&self, what: &impl Interface) -> Result<()> {
        hold(&self.as_raw(), &what.as_raw())
    }
}

impl Holds for ContainerVisual {}
impl Holds for SpriteVisual {}
impl Holds for ShapeVisual {}
impl Holds for LayerVisual {}

/// (In the program once: written out at each of the 250 places that need it, it would be 20 KB of the same.)
fn hold(on: &*mut c_void, what: &*mut c_void) -> Result<()> {
    // (Both are borrowed from what the caller has.)
    let [Some(on), Some(what)] = [on, what].map(|one| unsafe { IUnknown::from_raw_borrowed(one) }) else { return Err(E_POINTER.into()) };
    on.cast::<ContainerVisual>()?.Children()?.InsertAtTop(&what.cast::<Visual>()?)
}
