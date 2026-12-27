//! **The numbers that say whether a strategy is worth trading.**
//!
//! Win rate alone misleads: 70% wins can still lose money if the wins are
//! small. The number that matters is the AVERAGE R per trade after costs —
//! above zero, the strategy makes money; below, it does not, whatever the
//! win rate says.

use rust_decimal::Decimal;

use crate::walk::{Ended, Trade};

#[derive(Debug, Default, Clone)]
pub struct Stats {
    pub trades: usize,
    pub wins: usize,
    pub losses: usize,
    pub win_rate: Decimal,

    /// Average result per trade, in R, after costs.
    pub average_r: Decimal,
    pub total_r: Decimal,

    /// The most losses in a row.
    pub worst_run: usize,

    /// Stop and target in one candle — left out of everything above.
    pub ambiguous: usize,
    pub still_open: usize,
}

pub fn stats<'a>(trades: impl IntoIterator<Item = &'a Trade>) -> Stats {
    let mut s = Stats::default();
    let mut run = 0usize;

    let mut sorted: Vec<&Trade> = trades.into_iter().collect();
    sorted.sort_by_key(|t| t.opened);

    for t in sorted {
        match t.ended {
            Ended::Ambiguous => s.ambiguous += 1,
            Ended::StillOpen => s.still_open += 1,
            Ended::Target | Ended::Stop => {
                s.trades += 1;
                s.total_r += t.net_r();
                if t.ended == Ended::Target {
                    s.wins += 1;
                    run = 0;
                } else {
                    s.losses += 1;
                    run += 1;
                    s.worst_run = s.worst_run.max(run);
                }
            }
        }
    }

    if s.trades > 0 {
        let n = Decimal::from(s.trades);
        s.win_rate = (Decimal::from(s.wins) * Decimal::ONE_HUNDRED / n).round_dp(1);
        s.average_r = (s.total_r / n).round_dp(2);
    }
    s.total_r = s.total_r.round_dp(2);
    s
}

/// The deepest fall from a high point, as a percent of that high.
///
/// This is the number that says whether he could live through the bad
/// stretch. A strategy that makes 40% a year after first losing 35% is one
/// most people abandon at minus 25.
pub fn worst_drawdown(start: Decimal, curve: &[(i64, Decimal)]) -> Decimal {
    let mut peak = start;
    let mut worst = Decimal::ZERO;

    for &(_, balance) in curve {
        peak = peak.max(balance);
        if peak > Decimal::ZERO {
            worst = worst.max((peak - balance) * Decimal::ONE_HUNDRED / peak);
        }
    }

    worst.round_dp(1)
}
