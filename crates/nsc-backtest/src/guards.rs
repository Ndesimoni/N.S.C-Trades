//! **`LookaheadDetected` — the run stops, completely.**
//!
//! Using price the market had not printed yet raises no error on its own. It
//! makes results look BETTER. So every place the simulator could leak the
//! future checks itself, and a leak ends the whole run. A bad number with a
//! warning attached still gets read and acted on weeks later; no number at
//! all does not.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum BacktestError {
    #[error("LOOKAHEAD DETECTED — {0}. The run is void; nothing from it may be used.")]
    LookaheadDetected(String),

    #[error("{path}: {why}")]
    File { path: String, why: String },

    #[error("a candle time could not be read: {0}")]
    Time(String),

    #[error("{0}")]
    Settings(String),
}

/// The candles handed to `look` must end at the candle being judged.
pub fn ends_at(window_last: &str, judged: &str) -> Result<(), BacktestError> {
    if window_last != judged {
        return Err(BacktestError::LookaheadDetected(format!(
            "judging {judged} with candles running to {window_last}"
        )));
    }
    Ok(())
}

/// A higher-timeframe candle used to size a zone must have CLOSED by the
/// moment being judged. A 4-hour candle does not exist until its last hour
/// has closed.
pub fn closed_by(closes_at: i64, moment: i64, what: &str) -> Result<(), BacktestError> {
    if closes_at > moment {
        return Err(BacktestError::LookaheadDetected(format!(
            "{what} closes after the moment it was used to judge"
        )));
    }
    Ok(())
}

/// The trade may only be followed from the candle AFTER the one it opened on.
pub fn follows_after(opened: usize, first_looked: usize) -> Result<(), BacktestError> {
    if first_looked <= opened {
        return Err(BacktestError::LookaheadDetected(format!(
            "trade opened on candle {opened} judged from candle {first_looked}"
        )));
    }
    Ok(())
}
