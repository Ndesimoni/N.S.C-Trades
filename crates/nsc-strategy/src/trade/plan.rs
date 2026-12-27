//! Where the stop and the target go.

use super::{NoTrade, Rules};
use nsc_ta::swing::{Kind, Swing};
use rust_decimal::Decimal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

/// A trade before it has a size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan {
    pub side: Side,
    pub entry: Decimal,
    pub stop: Decimal,
    pub target: Decimal,
}

impl Plan {
    /// How far the stop is from the entry, in price. Always positive.
    pub fn risk(&self) -> Decimal {
        (self.entry - self.stop).abs()
    }
}

/// The plan for a trade entered at `entry`, analysing the candle at index
/// `now`.
///
/// ## The stop: past the last swing
///
/// BabyPips' wide stop. A buy puts it below the most recent swing low that
/// sits under the entry; a sell above the most recent swing high over it.
/// Then `stop_buffer` normal candles further, because the swing itself is
/// where everybody's stop is and price pokes through it before turning.
///
/// **Only swings known by `now`.** A swing low that is only confirmed two
/// candles from now cannot hold today's stop.
///
/// ## Too close and too far
///
/// Closer than `min_stop` normal candles, the stop is moved OUT to that —
/// a 3-pip stop is stopped by noise and makes a position ten times too big.
/// Further than `max_stop`, the trade is refused, not shrunk.
///
/// ## The target
///
/// `reward` times the risk, on the other side. 2 means a $100 risk aims at
/// $200.
pub fn plan(
    side: Side,
    entry: Decimal,
    swings: &[Swing],
    now: usize,
    normal: Decimal,
    rules: &Rules,
) -> Result<Plan, NoTrade> {
    if normal <= Decimal::ZERO {
        return Err(NoTrade::BadNumbers("the normal candle size is zero"));
    }

    let (want, side_word) = match side {
        Side::Buy => (Kind::Low, "below"),
        Side::Sell => (Kind::High, "above"),
    };

    let behind = swings
        .iter()
        .rev()
        .filter(|s| s.known_at <= now && s.kind == want)
        .find(|s| match side {
            Side::Buy => s.price < entry,
            Side::Sell => s.price > entry,
        })
        .ok_or(NoTrade::NoSwing { side: side_word })?;

    let buffer = rules.stop_buffer * normal;
    let past_swing = (entry - behind.price).abs() + buffer;
    let distance = past_swing.max(rules.min_stop * normal);

    let in_candles = (distance / normal).round_dp(2);
    if in_candles > rules.max_stop {
        return Err(NoTrade::StopTooFar {
            normal_candles: in_candles,
        });
    }

    let reach = distance * rules.reward;
    let (stop, target) = match side {
        Side::Buy => (entry - distance, entry + reach),
        Side::Sell => (entry + distance, entry - reach),
    };

    Ok(Plan {
        side,
        entry,
        stop,
        target,
    })
}
