//! Double top and double bottom.
//!
//! ```text
//!     top 1        top 2          two highs about equal
//!      ╱╲          ╱╲
//!     ╱  ╲        ╱  ╲            the lowest low between them
//!         ╲──────╱    ╲           is the neckline
//!                      ╲  ← SELL on the first close below it
//! ```

use nsc_core::candle::Bar;

use super::found::{Breakout, Chart, Fit, between, first_close, known};
use crate::swing::{Kind, Swing};

pub fn double(bars: &[Bar], swings: &[Swing], now: usize, fit: Fit) -> Option<Breakout> {
    top_or_bottom(bars, swings, now, fit, true)
        .or_else(|| top_or_bottom(bars, swings, now, fit, false))
}

fn top_or_bottom(
    bars: &[Bar],
    swings: &[Swing],
    now: usize,
    fit: Fit,
    top: bool,
) -> Option<Breakout> {
    let (peak, trough) = if top {
        (Kind::High, Kind::Low)
    } else {
        (Kind::Low, Kind::High)
    };

    let peaks = known(swings, now, peak);
    let [.., first, second] = peaks[..] else {
        return None;
    };

    if (first.price - second.price).abs() > fit.equal || now - second.at > fit.within {
        return None;
    }

    // Price went past both tops after the second: that is a new high, not
    // a double top.
    let extreme = if top {
        first.price.max(second.price)
    } else {
        first.price.min(second.price)
    };
    let beyond = bars[second.at + 1..=now].iter().any(|b| {
        if top {
            b.high > extreme
        } else {
            b.low < extreme
        }
    });
    if beyond {
        return None;
    }

    let neck = between(swings, now, trough, first.at, second.at)?;
    if !first_close(bars, now, neck, !top) {
        return None;
    }

    let chart = if top {
        Chart::DoubleTop
    } else {
        Chart::DoubleBottom
    };
    Some(Breakout {
        chart,
        up: !top,
        line: neck,
    })
}
