//! **Fibonacci retracement, drawn the way BabyPips draws it.**
//!
//! ```text
//!   uptrend:   from the swing LOW to the most recent swing HIGH
//!   downtrend: from the swing HIGH to the most recent swing LOW
//!
//!   level = high − (high − low) × ratio      (uptrend)
//!   level = low  + (high − low) × ratio      (downtrend)
//! ```
//!
//! Off the wicks, not the bodies — a swing's price already is the wick.
//!
//! **Only swings known at the moment.** The leg is drawn from swings whose
//! `known_at` has passed, so a pullback is never measured against a high that
//! had not been confirmed yet.

mod leg;

#[cfg(test)]
mod tests;

pub use leg::{Leg, leg};
