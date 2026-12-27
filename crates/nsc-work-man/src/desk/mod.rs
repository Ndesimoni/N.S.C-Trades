//! **The trading desk: the auto switch, and placing the trade.**
//!
//! Added 27 December 2026. When `/auto on` is set and a setup prints, the
//! desk turns the signal into a bracket at IBKR — entry, stop past the last
//! swing, target at 2R, sized so a loss costs `/risk` percent.
//!
//! ```text
//!   state.rs     the switch, the risk, and today's opening balance
//!   act.rs       one signal → one trade, or the reason not
//!   commands.rs  /auto, /risk, /trading, /stop
//! ```
//!
//! **Auto starts OFF on every start**, whatever the file says. A crash, a
//! reboot or TWS dropping out brings the bot back watching, not trading.

mod act;
mod commands;
mod state;

#[cfg(test)]
mod tests;

pub use act::on_signal;
pub use commands::heard;
pub use state::{open, start};
