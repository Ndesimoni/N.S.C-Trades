//! **What the trades say about the stop and the target.**
//!
//! Read off how far price ran each way (`walk::excursion`):
//!
//! - **Every target at once.** A trade whose best was 2.4R would have hit a
//!   1R, 1.5R or 2R target and missed a 3R one. So one run answers what
//!   each target WOULD have earned on the same trades — no rerun, no
//!   guessing.
//! - **Close calls.** Winners that came within a quarter of R of the stop say
//!   the stop is tight. Losers that were 1R up first say the target is far.

use rust_decimal::Decimal;

use crate::walk::Trade;

/// One target, measured on trades already taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IfTarget {
    pub target: Decimal,
    /// Percent of trades that reached it before the stop.
    pub reached: Decimal,
    /// Average R a trade at that target, after costs.
    pub average_r: Decimal,
}

/// What each of `targets` would have made on `trades`. Only trades that
/// finished cleanly count — ambiguous and still-open ones are left out, as
/// they are everywhere else.
///
/// **The same entries, not the same trades.** A nearer target closes trades
/// sooner, which would have freed the pair for setups this run skipped. That
/// effect is not in here; this says only how these entries would have ended.
pub fn if_target(trades: &[Trade], targets: &[Decimal]) -> Vec<IfTarget> {
    let done: Vec<&Trade> = trades.iter().filter(|t| t.counts()).collect();
    if done.is_empty() {
        return Vec::new();
    }
    let n = Decimal::from(done.len());
    let cost: Decimal = done.iter().map(|t| t.cost_r).sum::<Decimal>() / n;

    targets
        .iter()
        .map(|&target| {
            let hit = Decimal::from(done.iter().filter(|t| t.ran.best >= target).count());
            let missed = n - hit;
            IfTarget {
                target,
                reached: (hit * Decimal::ONE_HUNDRED / n).round_dp(1),
                average_r: ((hit * target - missed) / n - cost).round_dp(2),
            }
        })
        .collect()
}

/// The close calls, as percents.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CloseCalls {
    /// Winners that came within a quarter R of the stop.
    pub winners_nearly_stopped: Decimal,
    /// Losers that were at least 1R up before the stop.
    pub losers_once_ahead: Decimal,
}

pub fn close_calls(trades: &[Trade]) -> CloseCalls {
    use crate::walk::Ended;

    let share = |of: Vec<&Trade>, test: &dyn Fn(&Trade) -> bool| {
        if of.is_empty() {
            return Decimal::ZERO;
        }
        let yes = of.iter().filter(|t| test(t)).count();
        (Decimal::from(yes) * Decimal::ONE_HUNDRED / Decimal::from(of.len())).round_dp(1)
    };

    let winners: Vec<&Trade> = trades.iter().filter(|t| t.ended == Ended::Target).collect();
    let losers: Vec<&Trade> = trades.iter().filter(|t| t.ended == Ended::Stop).collect();

    CloseCalls {
        winners_nearly_stopped: share(winners, &|t| t.ran.worst >= Decimal::new(75, 2)),
        losers_once_ahead: share(losers, &|t| t.ran.best >= Decimal::ONE),
    }
}
