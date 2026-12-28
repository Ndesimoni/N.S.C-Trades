//! **The 1-hour and 4-hour, in as few requests as IBKR will answer.**
//!
//! His plan, 28 December 2026, after seven years in one request kept
//! timing out:
//!
//! ```text
//!   1. three years in one request
//!   2. if IBKR will not answer that: two years ending now,
//!   3. and two more years ending where those began
//! ```
//!
//! **Each step is asked ONCE, not retried.** A request IBKR is slow to
//! answer is still being built after we stop waiting; asking again stacks a
//! second one behind it, and every request after that times out too. That is
//! exactly how the morning of 28 December went.

use anyhow::{Context, Result};
use nsc_core::candle::Bar;
use nsc_data::source::Interval;
use nsc_data::sources::ibkr::IbkrConnection;
use std::time::Duration;

/// Oldest first, no candle twice.
pub async fn fetch(
    ibkr: &IbkrConnection,
    symbol: &str,
    interval: Interval,
    pause: Duration,
) -> Result<Vec<Bar>> {
    match ibkr.stretch(symbol, interval, 3, None).await {
        Ok(bars) if !bars.is_empty() => {
            println!(
                "    {} {}: three years in one request",
                symbol,
                interval.spoken()
            );
            return Ok(bars);
        }
        Ok(_) => println!(
            "    {} {}: three years came back empty — two at a time",
            symbol,
            interval.spoken()
        ),
        Err(trouble) => println!(
            "    {} {}: three years at once failed ({trouble}) — two at a time",
            symbol,
            interval.spoken()
        ),
    }

    tokio::time::sleep(pause).await;
    let recent = ibkr
        .stretch(symbol, interval, 2, None)
        .await
        .context("the most recent two years would not come either")?;

    let Some(first) = recent.first() else {
        return Ok(recent);
    };
    let began = first
        .opened_at()
        .context("the oldest candle's time would not read")?
        .timestamp();

    tokio::time::sleep(pause).await;
    let older = match ibkr.stretch(symbol, interval, 2, Some(began)).await {
        Ok(older) => older,
        Err(trouble) => {
            // Two years is still a usable history. Say so and keep it.
            println!(
                "    {} {}: the older two years failed ({trouble}) — keeping two",
                symbol,
                interval.spoken()
            );
            Vec::new()
        }
    };

    Ok(joined(older, recent))
}

/// Older stretch then newer, the overlap dropped, in time order.
fn joined(older: Vec<Bar>, recent: Vec<Bar>) -> Vec<Bar> {
    let mut all: Vec<Bar> = older.into_iter().chain(recent).collect();
    all.sort_by(|a, b| a.datetime.cmp(&b.datetime));
    all.dedup_by(|a, b| a.datetime == b.datetime);
    all
}

#[cfg(test)]
mod tests {
    use super::joined;
    use nsc_core::candle::Bar;

    fn at(t: &str) -> Bar {
        Bar {
            datetime: t.into(),
            open: 1.into(),
            high: 1.into(),
            low: 1.into(),
            close: 1.into(),
        }
    }

    #[test]
    fn the_seam_between_two_stretches_appears_once() {
        let older = vec![at("2023-01-01 00:00:00"), at("2023-01-01 01:00:00")];
        let recent = vec![at("2023-01-01 01:00:00"), at("2023-01-01 02:00:00")];
        let all = joined(older, recent);
        let times: Vec<_> = all.iter().map(|b| b.datetime.as_str()).collect();
        assert_eq!(
            times,
            [
                "2023-01-01 00:00:00",
                "2023-01-01 01:00:00",
                "2023-01-01 02:00:00"
            ]
        );
    }
}
