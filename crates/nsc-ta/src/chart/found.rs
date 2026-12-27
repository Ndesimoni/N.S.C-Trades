//! What every pattern answers, and the shared test of a breakout.

use nsc_core::candle::Bar;
use rust_decimal::Decimal;

use crate::swing::{Kind, Swing};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chart {
    DoubleTop,
    DoubleBottom,
    HeadAndShoulders,
    InverseHeadAndShoulders,
    AscendingTriangle,
    DescendingTriangle,
    SymmetricalTriangle,
}

impl Chart {
    pub fn spoken(self) -> &'static str {
        match self {
            Chart::DoubleTop => "double top",
            Chart::DoubleBottom => "double bottom",
            Chart::HeadAndShoulders => "head and shoulders",
            Chart::InverseHeadAndShoulders => "inverse head and shoulders",
            Chart::AscendingTriangle => "ascending triangle",
            Chart::DescendingTriangle => "descending triangle",
            Chart::SymmetricalTriangle => "symmetrical triangle",
        }
    }
}

/// A pattern that broke on the candle being judged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Breakout {
    pub chart: Chart,
    /// Broke upward — a buy.
    pub up: bool,
    /// The line it closed through.
    pub line: Decimal,
}

/// How loosely a pattern may be drawn. Out of config/setups.toml.
#[derive(Debug, Clone, Copy)]
pub struct Fit {
    /// How far apart two "equal" tops (or shoulders) may be, in price.
    pub equal: Decimal,
    /// The most candles between the pattern's last swing and the breakout.
    /// Later than this and it is not a breakout of that pattern any more.
    pub within: usize,
}

/// Known swings of one kind, oldest first.
pub(super) fn known(swings: &[Swing], now: usize, kind: Kind) -> Vec<Swing> {
    swings
        .iter()
        .filter(|s| s.known_at <= now && s.kind == kind)
        .copied()
        .collect()
}

/// The lowest known swing low (or highest high) strictly between two candles.
pub(super) fn between(
    swings: &[Swing],
    now: usize,
    kind: Kind,
    after: usize,
    before: usize,
) -> Option<Decimal> {
    let inside = known(swings, now, kind)
        .into_iter()
        .filter(|s| s.at > after && s.at < before)
        .map(|s| s.price);
    match kind {
        Kind::Low => inside.min(),
        Kind::High => inside.max(),
    }
}

/// Did candle `now` make the FIRST close through `line`, going `up`?
pub(super) fn first_close(bars: &[Bar], now: usize, line: Decimal, up: bool) -> bool {
    let Some(before) = now.checked_sub(1) else {
        return false;
    };
    let (was, is) = (bars[before].close, bars[now].close);
    if up {
        was <= line && is > line
    } else {
        was >= line && is < line
    }
}
