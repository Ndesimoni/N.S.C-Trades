//! The simulator's own settings, out of `config/backtest.toml`. Risk,
//! reward and stop placement are NOT here — they are `config/trading.toml`,
//! the same file the live bot reads.

use std::path::Path;

use rust_decimal::Decimal;
use serde::Deserialize;

use crate::guards::BacktestError;

#[derive(Debug, Clone, Deserialize)]
pub struct Rules {
    /// What a round trip costs, in normal candles: spread and slippage.
    pub cost: Decimal,

    /// Candles skipped at the start, so the normal-candle size and the first
    /// swings have something to stand on.
    pub warmup: usize,

    /// How many candles back `look` is handed — the live bot fetches 400.
    pub window: usize,

    /// Which timeframes to look for setups on.
    pub timeframes: Vec<String>,

    /// **Candles from this date on are not read.** `YYYY-MM-DD`. The most
    /// recent months are kept back, unseen, so a change tuned on the rest can
    /// be tested once on candles it never saw. Looked at even once, they are
    /// spent. Leave it out to use everything.
    #[serde(default)]
    pub hold_back_from: Option<String>,
}

pub fn load(path: &Path) -> Result<Rules, BacktestError> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| BacktestError::Settings(format!("{}: {e}", path.display())))?;
    toml::from_str(&text).map_err(|e| BacktestError::Settings(format!("{}: {e}", path.display())))
}
