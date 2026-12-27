//! **The strategies: each one says BUY or SELL, and on which candle.**
//!
//! ```text
//!   strategy.rs  the six, by name
//!   find.rs      Context, Setup, and asking one strategy about one candle
//!   rules.rs     config/setups.toml
//! ```
//!
//! **Only the direction and the candle.** The stop, the 2R target and the
//! size come from `trade/`, the same for all six — so when one strategy beats
//! another in the simulator, it is the ENTRY that won, not a different stop.
//!
//! Added 27 December 2026. `zone` is the strategy the live bot trades; the
//! other five run in the simulator only until their numbers are read.

mod find;
mod rules;
mod strategy;

#[cfg(test)]
mod tests;

pub use find::{Context, Setup, find};
pub use rules::{Rules, RulesError, load};
pub use strategy::Strategy;
