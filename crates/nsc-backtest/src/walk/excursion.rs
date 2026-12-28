//! **How far price ran, each way, in R.**
//!
//! Two numbers per trade, and between them they answer "is my target too
//! far, or my stop too tight?" without guessing:
//!
//! - **best** — how far price went in his favour BEFORE the stop was hit,
//!   followed past the target. A trade that hit 2R and kept going to 4R says
//!   4. It is what any other target would have done on the same trade.
//! - **worst** — how far price went against him before the trade CLOSED. A
//!   winner at 0.9 came within a tenth of being a loss.
//!
//! **A candle that touches the stop gives nothing in his favour.** It does
//! not say whether the high came before the low, and counting the high would
//! be guessing in his favour — which this project never does.

use nsc_core::candle::Bar;
use nsc_strategy::trade::{Plan, Side};
use rust_decimal::Decimal;

/// How far each way, in R.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Excursion {
    pub best: Decimal,
    pub worst: Decimal,
}

/// Followed from `from` (the candle after the entry). `exit` is where the
/// trade actually closed; `cap` is how many candles past the entry to look
/// for `best` before giving up — a trade nobody stopped out of in a year has
/// told us all it is going to.
pub fn excursion(bars: &[Bar], from: usize, exit: usize, plan: &Plan, cap: usize) -> Excursion {
    let risk = plan.risk();
    if risk <= Decimal::ZERO {
        return Excursion::default();
    }

    let in_r = |price: Decimal| match plan.side {
        Side::Buy => (price - plan.entry) / risk,
        Side::Sell => (plan.entry - price) / risk,
    };

    let mut out = Excursion::default();
    let end = (from + cap).min(bars.len());

    for (at, bar) in bars.iter().enumerate().take(end).skip(from) {
        let (good, bad) = match plan.side {
            Side::Buy => (bar.high, bar.low),
            Side::Sell => (bar.low, bar.high),
        };
        let against = -in_r(bad);

        if at <= exit {
            out.worst = out.worst.max(against.min(Decimal::ONE));
        }

        // The stop is hit: nothing on this candle counts in his favour.
        if against >= Decimal::ONE {
            break;
        }
        out.best = out.best.max(in_r(good));
    }

    out.best = out.best.round_dp(2);
    out.worst = out.worst.round_dp(2);
    out
}
