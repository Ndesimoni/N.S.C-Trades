//! Head and shoulders, and the inverse.
//!
//! ```text
//!              head
//!     left      ╱╲      right       three highs: the middle tallest,
//!      ╱╲      ╱  ╲      ╱╲         the outer two about equal
//!     ╱  ╲────╱    ╲────╱  ╲
//!                           ╲  ← SELL on the first close below the neckline
//! ```
//!
//! **The neckline is the LOWER of the two troughs**, flat. BabyPips draws it
//! as a line through both, which can slope; the lower one is the stricter
//! test — a close below it is below both — and it cannot be fooled by a
//! steep line that price crosses by drifting.

use nsc_core::candle::Bar;

use super::found::{Breakout, Chart, Fit, between, first_close, known};
use crate::swing::{Kind, Swing};

pub fn shoulders(bars: &[Bar], swings: &[Swing], now: usize, fit: Fit) -> Option<Breakout> {
    one_way(bars, swings, now, fit, true).or_else(|| one_way(bars, swings, now, fit, false))
}

fn one_way(bars: &[Bar], swings: &[Swing], now: usize, fit: Fit, top: bool) -> Option<Breakout> {
    let (peak, trough) = if top {
        (Kind::High, Kind::Low)
    } else {
        (Kind::Low, Kind::High)
    };

    let peaks = known(swings, now, peak);
    let [.., left, head, right] = peaks[..] else {
        return None;
    };

    let stands_out = if top {
        head.price > left.price && head.price > right.price
    } else {
        head.price < left.price && head.price < right.price
    };
    if !stands_out || (left.price - right.price).abs() > fit.equal || now - right.at > fit.within {
        return None;
    }

    // A new extreme past the head after the right shoulder undoes it.
    let beyond = bars[right.at + 1..=now].iter().any(|b| {
        if top {
            b.high > head.price
        } else {
            b.low < head.price
        }
    });
    if beyond {
        return None;
    }

    let one = between(swings, now, trough, left.at, head.at)?;
    let two = between(swings, now, trough, head.at, right.at)?;
    let neck = if top { one.min(two) } else { one.max(two) };

    if !first_close(bars, now, neck, !top) {
        return None;
    }

    let chart = if top {
        Chart::HeadAndShoulders
    } else {
        Chart::InverseHeadAndShoulders
    };
    Some(Breakout {
        chart,
        up: !top,
        line: neck,
    })
}
