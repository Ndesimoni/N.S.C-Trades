//! Naming the turn.

use nsc_core::candle::Bar;
use rust_decimal::Decimal;

use crate::candle::{Named, Rules, Shape};
use crate::swing::Trend;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    Hammer,
    HangingMan,
    ShootingStar,
    InvertedHammer,
}

impl Turn {
    /// Bullish — a buy.
    pub fn up(self) -> bool {
        matches!(self, Turn::Hammer | Turn::InvertedHammer)
    }

    pub fn spoken(self) -> &'static str {
        match self {
            Turn::Hammer => "hammer",
            Turn::HangingMan => "hanging man",
            Turn::ShootingStar => "shooting star",
            Turn::InvertedHammer => "inverted hammer",
        }
    }
}

/// What `bar` is, given the trend that came BEFORE it. `None` for any
/// candle that is not a long-wick one, and for any candle with no trend
/// before it — with no trend there is nothing for it to turn.
pub fn turning(bar: &Bar, normal: Decimal, rules: &Rules, before: Trend) -> Option<Turn> {
    let named = Shape::of(bar, normal)?.named(rules);

    match (named, before) {
        (Named::LongLowerWick, Trend::Down) => Some(Turn::Hammer),
        (Named::LongLowerWick, Trend::Up) => Some(Turn::HangingMan),
        (Named::LongUpperWick, Trend::Up) => Some(Turn::ShootingStar),
        (Named::LongUpperWick, Trend::Down) => Some(Turn::InvertedHammer),
        _ => None,
    }
}
