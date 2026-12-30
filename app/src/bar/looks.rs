//! The looks other than the islands: what each has of its own.

pub mod aero;
pub mod base;
pub mod flat;
pub mod hud;
pub mod mac;
pub mod marks;
pub mod marks81;
pub mod rows;
pub mod skin;
pub mod titles;
pub mod words;

use windows::UI::Color;

const fn ink(a: u8, rgb: u32) -> Color {
    Color { A: a, R: (rgb >> 16) as u8, G: (rgb >> 8) as u8, B: rgb as u8 }
}

const CLEAR: Color = ink(0, 0);
