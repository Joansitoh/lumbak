//! The font goes packed inside the program.
mod pack;

fn main() {
    const FONT: &str = "../../assets/inter/Inter.ttf";
    println!("cargo:rerun-if-changed=pack.rs");
    println!("cargo:rerun-if-changed={FONT}");
    let font = std::fs::read(FONT).expect("the font is in the repo");
    let out = format!("{}/inter.lzms", std::env::var("OUT_DIR").unwrap_or_default());
    std::fs::write(out, pack::pack(&font)).expect("the build's own folder can be written");
}
