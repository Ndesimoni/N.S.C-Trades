//! **The money: start at $10,000, risk 1% a trade, stop for the day at 3%.**
//!
//! Trades from every pair and timeframe are put in time order and run
//! through one account, the way the live bot runs one account. The risk of
//! each trade is fixed when it OPENS — 1% of what the account was then — so
//! a winning streak grows the trades and a losing one shrinks them.
//!
//! The day limit is `nsc_strategy::trade::may_open`, the same check the
//! desk makes. Live, hitting it turns auto off until he turns it back on;
//! here, it is assumed he turns it back on the next day.

use std::collections::HashMap;

use nsc_strategy::trade::{Book, NoTrade, Rules, may_open};
use rust_decimal::Decimal;

use crate::walk::Trade;

/// What happened to the account.
#[derive(Debug, Default)]
pub struct Money {
    pub start: Decimal,
    pub end: Decimal,

    /// The balance after each trade closed: (unix seconds, balance).
    pub curve: Vec<(i64, Decimal)>,

    /// Setups the day limit refused.
    pub stopped_for_the_day: usize,

    /// Setups refused because that pair was already in a trade on another
    /// timeframe.
    pub already_in: usize,
}

struct Open {
    closed: i64,
    symbol: String,
    at_risk: Decimal,
    net_r: Decimal,
}

fn day(unix: i64) -> i64 {
    unix.div_euclid(86_400)
}

/// The account as it runs: balance, open trades, and each day's opening
/// balance and losses so far.
struct Account {
    equity: Decimal,
    open: Vec<Open>,
    opening: HashMap<i64, Decimal>,
    lost: HashMap<i64, Decimal>,
    money: Money,
}

impl Account {
    /// Closes every open trade that ended at or before `upto`, oldest first.
    fn settle(&mut self, upto: i64) {
        self.open.sort_by_key(|o| o.closed);
        while self.open.first().is_some_and(|o| o.closed <= upto) {
            let done = self.open.remove(0);
            let today = day(done.closed);
            self.opening.entry(today).or_insert(self.equity);

            let pnl = done.at_risk * done.net_r;
            self.equity += pnl;
            if pnl < Decimal::ZERO {
                *self.lost.entry(today).or_default() -= pnl;
            }
            self.money.curve.push((done.closed, self.equity));
        }
    }
}

pub fn run(trades: &[Trade], rules: &Rules) -> Money {
    let mut order: Vec<&Trade> = trades.iter().filter(|t| t.counts()).collect();
    order.sort_by_key(|t| t.opened);

    let mut a = Account {
        equity: rules.capital,
        open: Vec::new(),
        opening: HashMap::new(),
        lost: HashMap::new(),
        money: Money {
            start: rules.capital,
            ..Money::default()
        },
    };

    for t in order {
        a.settle(t.opened);

        let today = day(t.opened);
        let equity = a.equity;
        let book = Book {
            balance_at_open: *a.opening.entry(today).or_insert(equity),
            lost_today: a.lost.get(&today).copied().unwrap_or_default(),
            open: a.open.iter().map(|o| o.symbol.clone()).collect(),
        };

        match may_open(&t.symbol, &book, rules) {
            Ok(()) => a.open.push(Open {
                closed: t.closed,
                symbol: t.symbol.clone(),
                at_risk: equity * rules.risk_percent / Decimal::ONE_HUNDRED,
                net_r: t.net_r(),
            }),
            Err(NoTrade::DailyLimit) => a.money.stopped_for_the_day += 1,
            Err(_) => a.money.already_in += 1,
        }
    }

    a.settle(i64::MAX);
    a.money.end = a.equity;
    a.money
}
