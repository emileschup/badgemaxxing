//! The badgemaxxing gallery and badge builder, compiled to WebAssembly.
//!
//! * [`state`]: what the page shows, as plain Rust (unit-tested natively)
//! * [`achievements`]: what a visitor has unlocked, and the signed save (tested too)
//! * [`readme`]: finding the badges in a GitHub README (unit-tested natively too)
//! * `app`: the DOM wiring and the network
//!
//! Build it with `cargo xtask web`.

pub mod achievements;
mod app;
mod emoji;
pub mod readme;
pub mod state;

use wasm_bindgen::prelude::*;

/// Runs when the browser loads the module.
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    app::start()
}
