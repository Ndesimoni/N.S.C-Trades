//! Finding the swings.

use super::Kind;
use nsc_core::candle::Bar;
use rust_decimal::Decimal;

/// One swing high or swing low.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Swing {
    /// The candle that IS the swing, oldest first.
    pub at: usize,

    /// The first candle on which the swing can be used: `at + strength`.
    /// Analysing any candle before this one, the swing does not exist yet.
    pub known_at: usize,

    /// The candle's high for a swing high, its low for a swing low. The
    /// wick, not the body — BabyPips measures Fibonacci off the wicks.
    pub price: Decimal,

    pub kind: Kind,
}

/// Every swing high and low in `bars`, oldest first.
///
/// `strength` is how many candles each side must be lower (for a high) or
/// higher (for a low). BabyPips says 2. Zero is treated as 1, because a
/// "swing" with nothing either side of it is every candle.
///
/// ## Flat tops
///
/// Two candles with the same high side by side would, read literally, stop
/// either of them being a swing — and a double top drawn to the pip is
/// exactly the shape we need to see. So a tie keeps the LEFT candle: the
/// candles to the left must be strictly lower, the ones to the right may be
/// equal. The same rule `anchor/` uses, so the two never disagree on where a
/// peak is.
///
/// ## Nothing from the future
///
/// A candle within `strength` of the end of `bars` cannot be a swing yet,
/// because its right-hand candles have not closed. It is not skipped by
/// accident — it is unknowable, and the finder treats it that way.
pub fn find(bars: &[Bar], strength: usize) -> Vec<Swing> {
    let side = strength.max(1);
    let mut found = Vec::new();

    if bars.len() < side * 2 + 1 {
        return found;
    }

    for at in side..bars.len() - side {
        if stands(bars, at, side, Kind::High) {
            found.push(Swing {
                at,
                known_at: at + side,
                price: bars[at].high,
                kind: Kind::High,
            });
        }

        // A single huge candle can be both — the highest high AND the lowest
        // low around it. Both are true, so both are reported.
        if stands(bars, at, side, Kind::Low) {
            found.push(Swing {
                at,
                known_at: at + side,
                price: bars[at].low,
                kind: Kind::Low,
            });
        }
    }

    found
}

fn stands(bars: &[Bar], at: usize, side: usize, kind: Kind) -> bool {
    let price = |i: usize| match kind {
        Kind::High => bars[i].high,
        Kind::Low => bars[i].low,
    };
    let here = price(at);

    let left = (at - side..at).all(|i| match kind {
        Kind::High => price(i) < here,
        Kind::Low => price(i) > here,
    });

    let right = (at + 1..=at + side).all(|i| match kind {
        Kind::High => price(i) <= here,
        Kind::Low => price(i) >= here,
    });

    left && right
}
