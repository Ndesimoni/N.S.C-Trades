//! The move the levels are drawn on, and where each level sits.

use nsc_core::candle::Bar;
use rust_decimal::Decimal;

use crate::swing::{Kind, Swing, Trend};

/// The last completed move: a swing low and the high after it (up), or a
/// swing high and the low after it (down).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Leg {
    pub up: bool,
    pub start: Swing,
    pub end: Swing,
}

impl Leg {
    /// The price at `ratio` of the way back. 0.5 is halfway.
    pub fn level(&self, ratio: Decimal) -> Decimal {
        let size = (self.end.price - self.start.price).abs();
        if self.up {
            self.end.price - size * ratio
        } else {
            self.end.price + size * ratio
        }
    }

    /// The first of `ratios` that `bar` reached, within `tolerance` in price.
    ///
    /// A pullback "reaches" a level when the candle's range touches it: the
    /// low dips to it in an uptrend, the high rises to it in a downtrend.
    /// **A candle beyond the START of the move is no pullback** — the move
    /// has been undone, and BabyPips' trend has ended.
    pub fn touched(&self, bar: &Bar, ratios: &[Decimal], tolerance: Decimal) -> Option<Decimal> {
        let undone = if self.up {
            bar.low <= self.start.price
        } else {
            bar.high >= self.start.price
        };
        if undone {
            return None;
        }

        ratios.iter().copied().find(|&r| {
            let at = self.level(r);
            bar.low <= at + tolerance && bar.high >= at - tolerance
        })
    }
}

/// The leg as of candle `now`, in the direction of `trend`.
///
/// Up: the most recent known swing high, and the last known swing low
/// BEFORE it. Down: the mirror. `None` with no trend, or no such pair.
pub fn leg(swings: &[Swing], now: usize, trend: Trend) -> Option<Leg> {
    let (up, end_kind, start_kind) = match trend {
        Trend::Up => (true, Kind::High, Kind::Low),
        Trend::Down => (false, Kind::Low, Kind::High),
        Trend::Neither => return None,
    };

    let known = || swings.iter().filter(move |s| s.known_at <= now);
    let end = *known().filter(|s| s.kind == end_kind).next_back()?;
    let start = *known()
        .filter(|s| s.kind == start_kind && s.at < end.at)
        .next_back()?;

    Some(Leg { up, start, end })
}
