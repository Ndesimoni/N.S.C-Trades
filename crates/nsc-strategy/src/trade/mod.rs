//! **Turning a signal into a trade: where in, where out, and how big.**
//!
//! Added 27 December 2026 at his word, with the project rule against trading
//! code lifted the same day.
//!
//! ```text
//!   signal (buy at 2,412)
//!     ↓  plan.rs    stop past the last swing, target at 2× the risk
//!     ↓  size.rs    how many units so a loss at the stop costs 1%
//!     ↓  guard.rs   the daily limit, one trade per pair
//!   an order the driver can send
//! ```
//!
//! **Still pure.** No broker, no clock, no balance lookup in here. The live
//! bot hands in the account balance and the exchange rate; the simulator
//! hands in its own. Both get the same plan from the same numbers — that is
//! the only way the simulation means anything.
//!
//! ```text
//!   plan.rs      Side, Plan, and where the stop and target go
//!   size.rs      the position size from the money at risk
//!   guard.rs     whether a new trade may open at all
//!   no_trade.rs  every reason the answer was no
//!   rules.rs     the settings, out of config/trading.toml
//! ```

mod guard;
mod no_trade;
mod plan;
mod rules;
mod size;

#[cfg(test)]
mod tests;

pub use guard::{Book, may_open};
pub use no_trade::NoTrade;
pub use plan::{Plan, Side, plan};
pub use rules::{Rules, RulesError, load};
pub use size::size;
