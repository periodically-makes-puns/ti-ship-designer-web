#![warn(clippy::all, rust_2018_idioms)]

mod app;
pub use app::TIShipDesigner;
mod ship_parts;
mod scroll_else_centered;
pub use scroll_else_centered::*;

pub use ship_parts::*;