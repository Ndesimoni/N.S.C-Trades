//! His zones, sized the way they were at the moment being judged.
//!
//! A zone's thickness is a share of a normal weekly, daily or 4-hour candle.
//! Sized off TODAY's candles, a 2023 zone would be measured against a market
//! that had not happened yet. So each moment gets the higher-timeframe
//! candles that had closed by then, and only those.

use nsc_core::candle::{Bar, normal_candle};
use nsc_core::levels::{Band, Pair, Thickness, Timeframe};

use crate::guards::{BacktestError, closed_by};

const NORMAL_OVER: usize = 14;

/// One higher timeframe's candles, with when each one CLOSES (unix seconds).
pub struct Higher {
    pub timeframe: Timeframe,
    pub bars: Vec<Bar>,
    pub closes: Vec<i64>,
}

impl Higher {
    pub fn new(timeframe: Timeframe, bars: Vec<Bar>, minutes: i64) -> Result<Self, BacktestError> {
        let closes = closing_times(&bars, minutes)?;
        Ok(Higher {
            timeframe,
            bars,
            closes,
        })
    }
}

/// When each candle closes: opened + its own length.
pub fn closing_times(bars: &[Bar], minutes: i64) -> Result<Vec<i64>, BacktestError> {
    bars.iter()
        .map(|b| {
            b.opened_at()
                .map(|t| t.timestamp() + minutes * 60)
                .map_err(|_| BacktestError::Time(b.datetime.clone()))
        })
        .collect()
}

/// The pair's bands as of `moment` (unix seconds).
pub fn as_of(
    pair: &Pair,
    thickness: Thickness,
    highers: &[Higher],
    moment: i64,
) -> Result<Vec<Band>, BacktestError> {
    let mut sizes = Vec::new();

    for higher in highers {
        // How many had closed by now. Everything from here on is the future.
        let done = higher.closes.partition_point(|&c| c <= moment);
        if done < 2 {
            continue;
        }
        closed_by(higher.closes[done - 1], moment, "a higher-timeframe candle")?;

        let from = done.saturating_sub(NORMAL_OVER + 1);
        let held: Vec<&Bar> = higher.bars[from..done].iter().collect();

        if let Some(size) = normal_candle(&held, NORMAL_OVER) {
            sizes.push((higher.timeframe, size));
        }
    }

    Ok(pair.bands(thickness, &sizes))
}
