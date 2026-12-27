//! **Placing trades at IBKR.**
//!
//! Added 27 December 2026, when the rule against trading code was lifted.
//!
//! ```text
//!   bracket.rs   the three orders that make one trade: in, stop, target
//!   tick.rs      prices onto the broker's grid, sizes onto its steps
//!   send.rs      sending, reading the balance and positions, closing all
//! ```
//!
//! **The stop goes in WITH the entry, never after it.** The three orders are
//! one bracket: IBKR holds the entry back until the stop and target have
//! arrived, and only then sends all three. If the bot died between "bought"
//! and "now place the stop", the trade would sit there with nothing under it.
//! A bracket makes that impossible.
//!
//! **Nothing here retries an order.** A timeout on a candle request is asked
//! again. A timeout on an order may mean it WAS placed — asking again could
//! open the trade twice.

mod bracket;
mod send;
mod tick;

#[cfg(test)]
mod tests;

pub use bracket::Bracket;
pub use send::Held;
pub use tick::step_for;
