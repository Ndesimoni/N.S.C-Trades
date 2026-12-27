//! **The hammer family: one long-wick candle, read against the trend.**
//!
//! A hammer and a hanging man are the SAME candle. Only the trend before it
//! tells them apart — which is why these were left out until swings and
//! trend came back. BabyPips:
//!
//! ```text
//!   long LOWER wick after a DOWNtrend   hammer           bullish
//!   long LOWER wick after an UPtrend    hanging man      bearish
//!   long UPPER wick after an UPtrend    shooting star    bearish
//!   long UPPER wick after a DOWNtrend   inverted hammer  bullish
//! ```
//!
//! "Long wick" is `candle::Named::LongLowerWick` / `LongUpperWick`, out of
//! `config/candles.toml` — the same test the bot already uses, not a second
//! one. **The trend is the one BEFORE the candle**, handed in by the caller:
//! the candle itself must not get a say in the trend it is read against.

mod finding;

#[cfg(test)]
mod tests;

pub use finding::{Turn, turning};
