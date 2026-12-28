//! **The simulator.** The ones that matter: nothing from the future gets in,
//! a candle that hits both stop and target is never counted as a win, and a
//! loss costs exactly 1% of the account at the time.

mod book;
mod follow;
mod guards;
mod history;
mod ran;

use nsc_core::candle::Bar;
use rust_decimal::Decimal;

pub(super) fn d(text: &str) -> Decimal {
    text.parse().expect("a number")
}

pub(super) fn bar(at: &str, high: &str, low: &str) -> Bar {
    Bar {
        datetime: at.into(),
        open: d(low),
        high: d(high),
        low: d(low),
        close: d(high),
    }
}
