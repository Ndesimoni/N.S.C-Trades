//! How big the position is.
//!
//! **Fix the money, let the size follow.** A 1% risk on $10,000 is $100
//! whether the stop is 5 pips or 50. A wide stop gets a small position, a
//! tight one a big position, and a loss at the stop costs $100 either way.

use super::{NoTrade, Plan};
use rust_decimal::Decimal;

/// Units to trade so that a loss at the stop costs `risk_percent` of
/// `balance`.
///
/// - `quote_in_account` turns one unit of the pair's QUOTE currency into the
///   account currency. GBP/USD and XAU/USD quote in dollars, so on a dollar
///   account it is 1. USD/CAD quotes in Canadian dollars, so it is what one
///   Canadian dollar is worth in US dollars — about 0.73. Get it wrong and
///   every CAD trade risks a third more than it says.
/// - `step` is the smallest amount the broker trades in — 1 ounce of gold,
///   1,000 units of a currency. The size is rounded DOWN to it, never up,
///   so rounding can only ever risk less than asked, never more.
///
/// The driver hands all three in. Nothing here asks a broker.
pub fn size(
    plan: &Plan,
    balance: Decimal,
    risk_percent: Decimal,
    quote_in_account: Decimal,
    step: Decimal,
) -> Result<Decimal, NoTrade> {
    if balance <= Decimal::ZERO {
        return Err(NoTrade::BadNumbers("the balance is zero"));
    }
    if quote_in_account <= Decimal::ZERO {
        return Err(NoTrade::BadNumbers("the exchange rate is zero"));
    }
    if step <= Decimal::ZERO {
        return Err(NoTrade::BadNumbers("the trading step is zero"));
    }

    let at_risk = balance * risk_percent / Decimal::ONE_HUNDRED;
    let per_unit = plan.risk() * quote_in_account;

    let units = at_risk
        .checked_div(per_unit)
        .ok_or(NoTrade::BadNumbers("the stop is on the entry"))?;

    let stepped = (units / step).floor() * step;

    if stepped <= Decimal::ZERO {
        return Err(NoTrade::TooSmall);
    }

    Ok(stepped)
}
