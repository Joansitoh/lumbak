//! The radios as `lumbak-platform` reads them, once and then at each change. It only reads:
//! `cargo run -p lumbak-platform --example radios`, or `-- 30` (seconds; 5 if not said).

use lumbak_platform::radios;
use std::sync::mpsc::{Sender, channel};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

static CHANGES: OnceLock<Sender<()>> = OnceLock::new();

fn show() {
    let t = Instant::now();
    let now = radios::now();
    println!("{now:?}, read in {:.1?}", t.elapsed());
}

fn main() {
    let seconds = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(5);
    show();
    show();
    let t = Instant::now();
    let devices = radios::connected();
    println!("{} Bluetooth devices connected {devices:?}, read in {:.1?}", devices.len(), t.elapsed());

    let (tx, rx) = channel();
    _ = CHANGES.set(tx);
    let start = Instant::now();
    let ok = radios::watch(|| _ = CHANGES.get().map(|c| c.send(())));
    println!("watching: {ok}, set up in {:.1?}", start.elapsed());
    let end = start + Duration::from_secs(seconds);
    while rx.recv_timeout(end.saturating_duration_since(Instant::now())).is_ok() {
        print!("{:>5} ms  ", start.elapsed().as_millis());
        show();
    }
}
