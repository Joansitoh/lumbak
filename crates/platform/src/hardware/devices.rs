//! The devices connected to this PC and the battery each has left: Bluetooth's (`bluetooth`), and the ones on USB, wired or on
//! their receiver (`receiver`, with a file per maker in `brands`). From v1's `sources/`, which found each of these ways out.
//!
//! - **Devices are only read.** A device is only asked what its own maker's software asks to know its battery (`brands`
//!   says who is sent what); what v1 did for a few headsets, putting their receiver in another mode, is not here.
//! - **What it costs**: [`read`] blocks, up to some seconds where a device doesn't answer, so it goes on a worker thread.
//!   Nothing here starts by itself. Windows sends no event when a battery changes, so whoever shows one reads again now and
//!   then; [`watch`] tells when a device is plugged in or out.
//! - Names go on the screen and nowhere else: no log, no stderr.

mod bluetooth;
mod brands;
mod ghub;
mod hid;
mod receiver;

use lumbak_core::devices::{Device, ordered};
pub use receiver::{Watch, watch};

/// What is remembered of some devices, each by its own key: a handful, so a list.
struct Kept<T>(Vec<(String, T)>);

impl<T> Kept<T> {
    fn get(&self, key: &str) -> Option<&T> {
        self.0.iter().find(|kept| kept.0 == key).map(|kept| &kept.1)
    }

    fn put(&mut self, key: &str, what: T) {
        match self.0.iter_mut().find(|kept| kept.0 == key) {
            Some(kept) => kept.1 = what,
            None => self.0.push((key.to_string(), what)),
        }
    }
}

/// All there are now, the one with least battery first. Blocks: see above. One thread at a time.
pub fn read() -> Vec<Device> {
    crate::status::com();
    let mut found = bluetooth::devices();
    found.extend(receiver::devices());
    receiver::pads(&mut found);
    ordered(found)
}

#[cfg(test)]
mod tests {
    /// What this PC has, by kind and with no names: `cargo test -p lumbak-platform devices_here -- --ignored --nocapture`.
    #[test]
    #[ignore = "asks this PC's real devices for their battery"]
    fn devices_here() {
        for turn in ["first", "second"] {
            let start = std::time::Instant::now();
            let found = super::read();
            println!("{turn}: {} in {:?}", found.len(), start.elapsed());
            for d in found {
                let battery = d.battery.map_or("no battery told", |b| if b <= 20 { "a low battery" } else { "a battery" });
                println!("  {:?}: {battery}{}{}", d.kind, if d.charging { ", charging" } else { "" }, if d.approx { ", in steps" } else { "" });
            }
        }
        assert!(super::watch(|| ()).is_some());
    }
}
