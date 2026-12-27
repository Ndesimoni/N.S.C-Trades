//! Whether a new trade may open at all.

use super::{NoTrade, Rules};
use rust_decimal::Decimal;

/// What the driver knows about today, handed in. The live bot reads it from
/// IBKR; the simulator keeps its own.
#[derive(Debug, Clone, Default)]
pub struct Book {
    /// The balance at the start of today, in account currency.
    pub balance_at_open: Decimal,

    /// Money lost today on closed trades, as a POSITIVE number. Wins today
    /// do not offset it: three losses and a win is still a day that lost
    /// three times, and the limit is there to stop the third.
    pub lost_today: Decimal,

    /// Symbols with a trade open right now.
    pub open: Vec<String>,
}

/// Yes, or the reason not.
///
/// The daily limit is checked FIRST, so a day that is over says so even on a
/// pair that also happens to be busy — "the day is done" is the thing he
/// needs to hear.
pub fn may_open(symbol: &str, book: &Book, rules: &Rules) -> Result<(), NoTrade> {
    let limit = book.balance_at_open * rules.daily_loss_percent / Decimal::ONE_HUNDRED;

    if book.lost_today >= limit {
        return Err(NoTrade::DailyLimit);
    }

    if rules.one_per_pair && book.open.iter().any(|s| s == symbol) {
        return Err(NoTrade::AlreadyIn);
    }

    Ok(())
}
