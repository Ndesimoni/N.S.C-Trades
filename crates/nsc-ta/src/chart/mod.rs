//! **Chart patterns, built from swings, signalled on the breakout.**
//!
//! ```text
//!   double.rs     double top and double bottom
//!   shoulders.rs  head and shoulders, and the inverse
//!   triangle.rs   ascending, descending and symmetrical
//!   found.rs      Chart, Breakout and Fit — what every one of them answers
//! ```
//!
//! BabyPips' entry for all of them: **a candle CLOSING through the line.**
//! Not touching it — closing beyond it. And only the FIRST close beyond, so a
//! pattern breaks once and is spoken of once.
//!
//! Every pattern is read from swings already known at the candle being
//! judged. A double top whose second top is only confirmed two candles from
//! now does not exist yet.

mod double;
mod found;
mod shoulders;
mod triangle;

#[cfg(test)]
mod tests;

pub use double::double;
pub use found::{Breakout, Chart, Fit};
pub use shoulders::shoulders;
pub use triangle::triangle;
