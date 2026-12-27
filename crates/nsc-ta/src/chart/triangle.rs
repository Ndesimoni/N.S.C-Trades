//! Triangles: ascending, descending, symmetrical.
//!
//! ```text
//!   ascending      descending      symmetrical
//!   ────────       ╲               ╲
//!     ╱              ╲ ╲             ╲ ╱
//!    ╱  ╱           ────────          ╱ ╲
//! flat top,       falling top,     falling top,
//! rising floor    flat floor       rising floor
//! ```
//!
//! Drawn through the last two known swing highs and the last two known
//! swing lows. BabyPips trades them both ways — the signal is whichever line
//! the first close goes through.

use nsc_core::candle::Bar;
use rust_decimal::Decimal;

use super::found::{Breakout, Chart, Fit, first_close, known};
use crate::swing::{Kind, Swing};

/// The line through two swings, read at candle `x`.
fn at(a: Swing, b: Swing, x: usize) -> Option<Decimal> {
    let run = Decimal::from(b.at.checked_sub(a.at)?);
    if run.is_zero() {
        return None;
    }
    let along = Decimal::from(x) - Decimal::from(a.at);
    Some(a.price + (b.price - a.price) * along / run)
}

pub fn triangle(bars: &[Bar], swings: &[Swing], now: usize, fit: Fit) -> Option<Breakout> {
    let highs = known(swings, now, Kind::High);
    let lows = known(swings, now, Kind::Low);
    let ([.., h1, h2], [.., l1, l2]) = (&highs[..], &lows[..]) else {
        return None;
    };
    let (h1, h2, l1, l2) = (*h1, *h2, *l1, *l2);

    let latest = h2.at.max(l2.at);
    if now < 1 || now - latest > fit.within {
        return None;
    }

    let top_flat = (h2.price - h1.price).abs() <= fit.equal;
    let floor_flat = (l2.price - l1.price).abs() <= fit.equal;
    let top_falls = h2.price < h1.price;
    let floor_rises = l2.price > l1.price;

    let chart = match (top_flat, floor_flat) {
        (true, false) if floor_rises => Chart::AscendingTriangle,
        (false, true) if top_falls => Chart::DescendingTriangle,
        (false, false) if top_falls && floor_rises => Chart::SymmetricalTriangle,
        _ => return None,
    };

    // The two lines must not have met yet — past the point, it is no
    // triangle, just two lines that crossed.
    let (upper, lower) = (at(h1, h2, now)?, at(l1, l2, now)?);
    if upper <= lower {
        return None;
    }

    if first_close(bars, now, upper, true) && at(h1, h2, now - 1)? >= bars[now - 1].close {
        return Some(Breakout {
            chart,
            up: true,
            line: upper,
        });
    }
    if first_close(bars, now, lower, false) && at(l1, l2, now - 1)? <= bars[now - 1].close {
        return Some(Breakout {
            chart,
            up: false,
            line: lower,
        });
    }
    None
}
