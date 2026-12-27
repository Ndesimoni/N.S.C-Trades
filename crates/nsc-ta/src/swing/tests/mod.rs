//! **Swings and trend.**
//!
//! The ones that matter most are the "not yet" tests: a swing must not exist
//! until its right-hand candles have closed. Getting that wrong raises no
//! error — it just makes every backtest look better than the bot can trade.

mod finding;
mod trend;

use nsc_core::candle::Bar;
use rust_decimal::Decimal;

pub(super) fn d(text: &str) -> Decimal {
    text.parse().expect("a number")
}

/// A candle with the high and low given, closing at the middle.
pub(super) fn bar(high: &str, low: &str) -> Bar {
    let (h, l) = (d(high), d(low));
    Bar {
        datetime: "2026-12-27 00:00:00".into(),
        open: l,
        high: h,
        low: l,
        close: (h + l) / Decimal::TWO,
    }
}

pub(super) fn run(rows: &[(&str, &str)]) -> Vec<Bar> {
    rows.iter().map(|(h, l)| bar(h, l)).collect()
}
