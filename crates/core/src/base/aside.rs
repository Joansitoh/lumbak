//! Threads. What starts one is the same code whatever it is to do: the job goes in a box. (`std` makes all of it again for each kind of
//! job, and there are two hundred here: 1 KB each in the program.)
use std::io::Result;
use std::thread::{Builder, JoinHandle};

/// That is done on a thread of its own. What it gives is nobody's.
pub fn spawn<T>(job: impl FnOnce() -> T + Send + 'static) -> JoinHandle<()> {
    start("", Box::new(|| _ = job())).expect("Windows gives a thread")
}

/// The same, where there may be none left; and it has that name, if any, for whoever looks at it from outside.
pub fn begin<T>(name: &str, job: impl FnOnce() -> T + Send + 'static) -> Result<JoinHandle<()>> {
    start(name, Box::new(|| _ = job()))
}

fn start(name: &str, job: Box<dyn FnOnce() + Send>) -> Result<JoinHandle<()>> {
    let thread = Builder::new();
    if name.is_empty() { thread } else { thread.name(name.into()) }.spawn(job)
}
