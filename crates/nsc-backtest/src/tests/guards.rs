//! Each guard stops the run when the future leaks in.

use crate::guards::{BacktestError, closed_by, ends_at, follows_after};

fn is_lookahead<T>(r: Result<T, BacktestError>) -> bool {
    matches!(r, Err(BacktestError::LookaheadDetected(_)))
}

#[test]
fn candles_past_the_one_judged_are_caught() {
    assert!(ends_at("2025-01-01 10:00:00", "2025-01-01 10:00:00").is_ok());
    assert!(is_lookahead(ends_at(
        "2025-01-01 11:00:00",
        "2025-01-01 10:00:00"
    )));
}

#[test]
fn a_higher_candle_still_running_is_caught() {
    assert!(closed_by(100, 100, "x").is_ok());
    assert!(is_lookahead(closed_by(101, 100, "x")));
}

#[test]
fn following_from_the_entry_candle_is_caught() {
    assert!(follows_after(5, 6).is_ok());
    assert!(is_lookahead(follows_after(5, 5)));
}
