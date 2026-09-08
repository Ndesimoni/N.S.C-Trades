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

/// The peaks, **wherever they sit on the chart**.
///
/// ## Not the highest candles, and that is the whole point
///
/// It was the highest candles once, spread out by a spacing rule. He saw the
/// picture on 8 September 2026 and named what was wrong with it:
///
/// > *"There are still so many higher lows that we have not marked."*
///
/// On a rising chart the five LOWEST lows are all bunched in the dip at the
/// left. Every one of them is offered and not one is useful, because an
/// uptrend line is drawn through HIGHER lows — and a higher low is nowhere
/// near being the lowest.
///
/// So a candle is a peak when it is the highest **within `apart` candles of
/// itself**, wherever that is on the page. A peak halfway up a rally counts,
/// even though a dozen candles to its right are taller.
///
/// ## And that also solves the original problem
///
/// The five highest BARS are nearly always five bars of one peak — five ways
/// to press the same point. A local test cannot do that: only one candle in
/// any window is the highest in it.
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
    let reach = apart.max(1);

    let price_at = |at: usize| match kind {
        Kind::High => bars[at].high,
        Kind::Low => bars[at].low,
    };

    // ── EVERY LOCAL PEAK, WHEREVER IT SITS ──
    //
    // Highest within `reach` candles either side. A tie keeps the OLDER
    // candle — a flat top reads as a peak at its left edge, which is where a
    // hand-drawn line starts — so the test to the left is strict and the one
    // to the right allows equals.
    let mut found: Vec<Anchor> = Vec::new();

    for at in 0..bars.len() {
        let price = price_at(at);
        let from = at.saturating_sub(reach);
        let to = (at + reach + 1).min(bars.len());

        let stands = (from..to).all(|other| {
            if other == at {
                return true;
            }

            let theirs = price_at(other);

            match (kind, other < at) {
                (Kind::High, true) => theirs < price,
                (Kind::High, false) => theirs <= price,
                (Kind::Low, true) => theirs > price,
                (Kind::Low, false) => theirs >= price,
            }
        });

        if stands {
            found.push(Anchor { at, price, kind });
        }
    }

    // ── TOO MANY IS A PHONE FULL OF BUTTONS, SO THE MOST PROMINENT SURVIVE ──
    //
    // **Not the highest, and that is the second thing he caught.** Ranked by
    // price, gold's ten lows came back as five small wiggles in the flat range
    // at the left — lowest in absolute terms only because the chart rose
    // afterwards — while every real turn in the rally got one each.
    //
    // PROMINENCE IS HOW MUCH OF A PEAK IT ACTUALLY IS: how far price travelled
    // away from it before turning back. A wiggle in a flat stretch has almost
    // none. A swing high at the top of a rally has a lot. It is the difference
    // between a candle that IS a local high and one that LOOKS like a high,
    // which is what he was pointing at.
    if found.len() > want {
        let stands_out = |one: &Anchor| {
            let from = one.at.saturating_sub(reach);
            let to = (one.at + reach + 1).min(bars.len());

            match kind {
                Kind::High => {
                    let floor = (from..to).map(|at| bars[at].low).min();
                    floor.map(|low| one.price - low)
                }
                Kind::Low => {
                    let roof = (from..to).map(|at| bars[at].high).max();
                    roof.map(|high| high - one.price)
                }
            }
            .unwrap_or_default()
        };

        found.sort_by(|a, b| stands_out(b).cmp(&stands_out(a)).then(a.at.cmp(&b.at)));

        found.truncate(want);
    }

    found.sort_by_key(|one| one.at);
    found
}
