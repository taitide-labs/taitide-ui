//! Pure-Rust Domain Modeling Made Functional (DMMF) state machines and discrete geometry kernels.
//!
//! Zero dependencies on `nsh_core`, `nsh_base`, or wall-clock `Instant` so every state transition
//! and invariant can be formally verified with `cargo kani` and stress-tested with `proptest`.

pub mod accordion;
pub mod date_reel;
pub mod search;
pub mod slide_to_confirm;
pub mod slider;
pub mod toast;

#[cfg(kani)]
mod kani_proofs;
