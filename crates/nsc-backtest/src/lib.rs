//! **The simulator: his rules, over years of saved candles.**
//!
//! ```text
//!   history.rs   reading data/history/*.csv
//!   bands.rs     his zones, sized the way they were AT THAT MOMENT
//!   guards.rs    LookaheadDetected — the run stops dead if the future leaks in
//!   walk/        one pair, one timeframe: candle by candle, trade by trade
//!   book.rs      the money: $10,000, 1% a trade, the daily limit
//!   tally.rs     win rate, average R, drawdown, the worst losing run
//!   ran.rs       what each target WOULD have made; close calls on the stop
//!   rules.rs     config/backtest.toml
//! ```
//!
//! **The same code as the live bot, not a copy of it.** The setup is
//! `nsc_strategy::look`; the stop, target and size are
//! `nsc_strategy::trade`. There is no "if backtesting" anywhere. If the two
//! ever disagree, the simulation is measuring something the bot does not do —
//! and it will not look broken, it will look better.
//!
//! **One honest warning, printed on every report.** His levels were drawn
//! recently, by someone who could see the history they are being tested on.
//! A level drawn where price turned in 2024 will look good in 2024. Treat the
//! result on old candles as an upper bound; the real test is forward.

pub mod bands;
pub mod book;
pub mod guards;
pub mod history;
pub mod ran;
pub mod rules;
pub mod tally;
pub mod walk;

#[cfg(test)]
mod tests;
