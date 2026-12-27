//! Up, down, or neither.

use super::{Kind, Swing};
use nsc_core::candle::Bar;

/// Which way the market is going, read from its swings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trend {
    /// Higher highs AND higher lows.
    Up,
    /// Lower highs AND lower lows.
    Down,
    /// Mixed, too few swings, or a trend that has just been broken. **No
    /// trend trades here** — that is the point of having this answer.
    Neither,
}

/// The trend as of the LAST candle in `bars`.
///
/// BabyPips' rule, in two parts:
///
/// 1. **Up** is the last swing high above the one before it, and the last
///    swing low above the one before it. **Down** is both lower.
/// 2. **An uptrend is in question once price goes below the last higher
///    low.** So a candle CLOSING below the latest swing low ends the uptrend
///    on the spot, before a new swing has had time to confirm it. Without
///    this, the bot would keep calling "up" for two candles after the floor
///    gave way, and buy into it.
///
/// Only swings already known at the last candle are used. Hand it candles up
/// to "now" and it answers for "now" — nothing later can get in.
pub fn trend(bars: &[Bar], swings: &[Swing]) -> Trend {
    let Some(last) = bars.len().checked_sub(1) else {
        return Trend::Neither;
    };

    let known: Vec<&Swing> = swings.iter().filter(|s| s.known_at <= last).collect();
    let pair = |kind: Kind| {
        let mut of_kind = known.iter().filter(|s| s.kind == kind).rev();
        match (of_kind.next(), of_kind.next()) {
            (Some(newer), Some(older)) => Some((older.price, newer.price)),
            _ => None,
        }
    };

    let (Some((high_was, high_now)), Some((low_was, low_now))) =
        (pair(Kind::High), pair(Kind::Low))
    else {
        return Trend::Neither;
    };

    let close = bars[last].close;

    if high_now > high_was && low_now > low_was {
        if close < low_now {
            return Trend::Neither;
        }
        return Trend::Up;
    }

    if high_now < high_was && low_now < low_was {
        if close > high_now {
            return Trend::Neither;
        }
        return Trend::Down;
    }

    Trend::Neither
}
