//! Picking the peaks and troughs worth offering.

use nsc_core::candle::Bar;
use rust_decimal::Decimal;

/// One place a trendline could start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchor {
    /// Where it sits in the candles it was found in, oldest first.
    pub at: usize,

    /// The candle's high, or its low. **The candle's own number** — never a
    /// midpoint, never rounded. It is what his chart snapped to when he drew
    /// the line by hand.
    pub price: Decimal,

    pub kind: Kind,
}

/// A high or a low.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    High,
    Low,
}

/// The highest candles, **spread out**.
///
/// ## Why spacing is the whole problem
///
/// The five highest bars on a chart are nearly always five bars of one peak.
/// Offered as five buttons they would be five ways to pick the same point, and
/// the peak he actually wants two hundred candles back would not be on the
/// list at all.
///
/// So it takes the highest, then refuses anything within `apart` candles of
/// something already taken, and keeps going. What comes back is peaks rather
/// than bars.
///
/// **Sorted oldest first**, because that is the order he reads a chart in and
/// the order the letters should run.
pub fn highs(bars: &[&Bar], want: usize, apart: usize) -> Vec<Anchor> {
    pick(bars, want, apart, Kind::High)
}

/// The lowest candles, spread out the same way.
pub fn lows(bars: &[&Bar], want: usize, apart: usize) -> Vec<Anchor> {
    pick(bars, want, apart, Kind::Low)
}

fn pick(bars: &[&Bar], want: usize, apart: usize, kind: Kind) -> Vec<Anchor> {
    let mut candidates: Vec<(usize, Decimal)> = bars
        .iter()
        .enumerate()
        .map(|(at, bar)| {
            let price = match kind {
                Kind::High => bar.high,
                Kind::Low => bar.low,
            };

            (at, price)
        })
        .collect();

    // Best first. **Ties keep the older candle**, so a flat top offers its
    // left edge — which is where the eye puts the peak, and where a line drawn
    // by hand would start.
    candidates.sort_by(|a, b| match kind {
        Kind::High => b.1.cmp(&a.1).then(a.0.cmp(&b.0)),
        Kind::Low => a.1.cmp(&b.1).then(a.0.cmp(&b.0)),
    });

    let mut taken: Vec<Anchor> = Vec::new();

    for (at, price) in candidates {
        if taken.len() == want {
            break;
        }

        if taken.iter().any(|one| one.at.abs_diff(at) < apart) {
            continue;
        }

        taken.push(Anchor { at, price, kind });
    }

    taken.sort_by_key(|one| one.at);
    taken
}
