//! Where a launch got to.
//!
//! A copy that stops without a word leaves nothing to go on. Everything before the first frame is
//! noted here, so a build made to be looked at (`steps`) or any build run with `RUST_GLASS_STEPS=1`
//! says out loud which part of the start it reached last.

use std::fmt::Display;
use std::sync::OnceLock;

/// Whether the steps are said: by a build made to be looked at, or by any build run with
/// `RUST_GLASS_STEPS=1`.
pub fn said() -> bool {
    static SAID: OnceLock<bool> = OnceLock::new();
    *SAID.get_or_init(|| {
        cfg!(feature = "steps") || std::env::var_os("RUST_GLASS_STEPS").is_some_and(|on| on != "0")
    })
}

/// Says one step, where anyone is listening.
pub fn note(step: impl Display) {
    if said() {
        eprintln!("Rustify: {step}");
    }
}
