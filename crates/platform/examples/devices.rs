//! The sound outputs and how bright each monitor is, only read: `cargo run -p lumbak-platform --example devices`.

use lumbak_platform::{brightness, outputs};
use std::time::Instant;

fn main() {
    let t = Instant::now();
    let all = outputs::list();
    println!("{} sound outputs, read in {:.1?}", all.len(), t.elapsed());
    all.iter().for_each(|o| println!("  {} {}\n    {}", if o.is_default { '*' } else { ' ' }, o.name, o.id));
    let t = Instant::now();
    let all = brightness::list();
    println!("{} monitors, read in {:.1?}", all.len(), t.elapsed());
    for s in all {
        let percent = s.percent.map_or("no brightness".into(), |p| format!("{p} %"));
        println!("  {} {:?}{}: {percent}", s.id, s.name, if s.internal { " (built in)" } else { "" });
    }
}
