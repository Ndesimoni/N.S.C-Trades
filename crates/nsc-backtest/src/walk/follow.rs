//! After the entry: which came first, the stop or the target.

use nsc_core::candle::Bar;
use nsc_strategy::trade::{Plan, Side};

use super::Ended;

/// Walks forward from `from` — the candle AFTER the entry — until the stop
/// or the target is touched. Returns where it ended and how.
///
/// A touch is enough: a buy stop at 2,395 is hit by a candle whose low is
/// 2,395, because that is where the order fills.
pub fn follow(bars: &[Bar], from: usize, plan: &Plan) -> (usize, Ended) {
    for (at, bar) in bars.iter().enumerate().skip(from) {
        let (stopped, reached) = match plan.side {
            Side::Buy => (bar.low <= plan.stop, bar.high >= plan.target),
            Side::Sell => (bar.high >= plan.stop, bar.low <= plan.target),
        };

        match (stopped, reached) {
            (true, true) => return (at, Ended::Ambiguous),
            (true, false) => return (at, Ended::Stop),
            (false, true) => return (at, Ended::Target),
            (false, false) => {}
        }
    }

    (bars.len().saturating_sub(1), Ended::StillOpen)
}
