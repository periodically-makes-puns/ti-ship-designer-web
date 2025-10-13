#![warn(clippy::all, rust_2018_idioms)]

mod app;
pub use app::TIShipDesigner;
mod ship_parts;
pub use ship_parts::*;