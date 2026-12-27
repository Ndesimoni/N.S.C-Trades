//! **Chart patterns.** Hand-built swings and candles, so each test says
//! exactly which shape it is. The ones that matter: a breakout fires once,
//! on the first close through the line, and never off a swing not yet known.

mod double;
mod shoulders;
mod triangle;

use crate::chart::Fit;
use crate::swing::{Kind, Swing};
use nsc_core::candle::Bar;
use rust_decimal::Decimal;

pub(super) fn d(t: &str) -> Decimal {
    t.parse().unwrap()
}

pub(super) fn s(at: usize, price: &str, kind: Kind) -> Swing {
    Swing {
        at,
        known_at: at + 2,
        price: d(price),
        kind,
    }
}

pub(super) fn fit() -> Fit {
    Fit {
        equal: d("1"),
        within: 30,
    }
}

/// `n` candles all closing at `close`, high and low one either side.
pub(super) fn flat(n: usize, close: &str) -> Vec<Bar> {
    let c = d(close);
    (0..n)
        .map(|_| Bar {
            datetime: "t".into(),
            open: c,
            high: c + Decimal::ONE,
            low: c - Decimal::ONE,
            close: c,
        })
        .collect()
}

/// Sets candle `at` to close at `close`.
pub(super) fn close_at(bars: &mut [Bar], at: usize, close: &str) {
    let c = d(close);
    bars[at] = Bar {
        datetime: "t".into(),
        open: c,
        high: c + Decimal::ONE,
        low: c - Decimal::ONE,
        close: c,
    };
}
