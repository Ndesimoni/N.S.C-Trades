//! Every reason a signal did not become a trade.
//!
//! Each one is saved, not thrown away — "why did it not trade on Tuesday?"
//! has to have an answer.

use rust_decimal::Decimal;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum NoTrade {
    /// No confirmed swing on the right side of the entry to put a stop
    /// behind. Buying with nothing under you is guessing.
    #[error("no swing {side} the entry to put the stop behind")]
    NoSwing { side: &'static str },

    /// The stop would be further than `max_stop` normal candles.
    #[error("the stop would be {normal_candles} normal candles away — too far to justify")]
    StopTooFar { normal_candles: Decimal },

    /// The size at 1% rounds to nothing — the account is too small for this
    /// stop on this pair.
    #[error("the position rounds to zero at this risk")]
    TooSmall,

    /// Something needed for the arithmetic was zero or missing.
    #[error("cannot size the trade: {0}")]
    BadNumbers(&'static str),

    #[error("today's loss limit is reached — no more trades today")]
    DailyLimit,

    #[error("already in a trade on this pair")]
    AlreadyIn,
}
