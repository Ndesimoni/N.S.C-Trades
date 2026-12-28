//! One simulated trade.

use nsc_strategy::setups::Strategy;
use nsc_strategy::trade::Side;
use rust_decimal::Decimal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    Target,
    Stop,

    /// **Stop AND target inside one candle.** A candle does not say which
    /// came first. Guessing the target would flatter every result, so it is
    /// left out of the numbers entirely and only counted.
    Ambiguous,

    /// Still open when the history ran out. Left out too.
    StillOpen,
}

#[derive(Debug, Clone)]
pub struct Trade {
    pub strategy: Strategy,
    pub symbol: String,
    pub timeframe: String,
    pub side: Side,

    /// Unix seconds: when the signal candle closed (the entry), and when the
    /// exit candle closed.
    pub opened: i64,
    pub closed: i64,

    pub ended: Ended,

    /// What the result was in R, BEFORE costs. +reward or −1.
    pub gross_r: Decimal,

    /// What the spread cost, in R. A tight stop makes the same spread a
    /// bigger share of the risk.
    pub cost_r: Decimal,

    /// How far price ran each way — see excursion.rs.
    pub ran: super::Excursion,
}

impl Trade {
    /// After costs. Only meaningful for Target and Stop.
    pub fn net_r(&self) -> Decimal {
        self.gross_r - self.cost_r
    }

    /// Whether it goes into the numbers.
    pub fn counts(&self) -> bool {
        matches!(self.ended, Ended::Target | Ended::Stop)
    }
}
