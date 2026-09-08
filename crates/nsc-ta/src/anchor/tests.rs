//! **What a trendline is allowed to start from.**
//!
//! The one that matters is spacing. Everything else here is arithmetic; the
//! spacing test is the reason the file exists.

use super::{Kind, highs, lows};
use nsc_core::candle::Bar;
use rust_decimal::Decimal;

fn d(text: &str) -> Decimal {
    text.parse().expect("a number")
}

/// A candle with the high and low given, and a body that fits inside them.
fn bar(high: &str, low: &str) -> Bar {
    Bar {
        datetime: "2026-09-08 00:00:00".into(),
        open: d(low),
        high: d(high),
        low: d(low),
        close: d(high),
    }
}

/// A run of candles from a list of (high, low).
fn run(rows: &[(&str, &str)]) -> Vec<Bar> {
    rows.iter().map(|(h, l)| bar(h, l)).collect()
}

#[test]
fn it_finds_the_highest_candle() {
    let bars = run(&[("10", "8"), ("14", "11"), ("11", "9")]);
    let held: Vec<&Bar> = bars.iter().collect();

    let found = highs(&held, 1, 1);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].at, 1);
    assert_eq!(found[0].price, d("14"));
    assert_eq!(found[0].kind, Kind::High);
}

/// **THE ONE THAT MATTERS.**
///
/// The five highest bars on a chart are nearly always five bars of one peak.
/// Without spacing, five buttons would be five ways to pick the same point —
/// and the peak two hundred candles back, which is the one he wants for a
/// trendline, would not be offered at all.
#[test]
fn it_offers_peaks_rather_than_bars_of_one_peak() {
    // One tall peak at 1..4, and a second, lower one far to the right.
    let bars = run(&[
        ("10", "8"),
        ("19", "15"),
        ("20", "16"),
        ("19", "15"),
        ("18", "14"),
        ("11", "9"),
        ("10", "8"),
        ("11", "9"),
        ("10", "8"),
        ("15", "12"),
        ("16", "13"),
        ("15", "12"),
    ]);
    let held: Vec<&Bar> = bars.iter().collect();

    let found = highs(&held, 2, 4);

    assert_eq!(found.len(), 2, "two peaks, not two bars of the first");
    assert_eq!(found[0].at, 2, "the top of the tall one");
    assert_eq!(found[1].at, 10, "and the top of the far one");
}

#[test]
fn it_finds_the_lowest_candle() {
    let bars = run(&[("10", "8"), ("9", "4"), ("11", "9")]);
    let held: Vec<&Bar> = bars.iter().collect();

    let found = lows(&held, 1, 1);

    assert_eq!(found[0].at, 1);
    assert_eq!(found[0].price, d("4"));
    assert_eq!(found[0].kind, Kind::Low);
}

/// **Oldest first**, because that is the order he reads a chart in and the
/// order the letters have to run. The search finds them best-first, so this is
/// a real reordering rather than luck.
#[test]
fn they_come_back_in_chart_order() {
    let bars = run(&[
        ("12", "9"),
        ("10", "8"),
        ("20", "15"),
        ("9", "7"),
        ("16", "12"),
    ]);
    let held: Vec<&Bar> = bars.iter().collect();

    let found = highs(&held, 3, 1);
    let places: Vec<usize> = found.iter().map(|one| one.at).collect();

    assert_eq!(places, vec![0, 2, 4], "chart order, not tallest first");
}

/// **A flat top offers its left edge.** That is where the eye puts the peak,
/// and where a line drawn by hand would start.
#[test]
fn a_tie_keeps_the_older_candle() {
    let bars = run(&[("10", "8"), ("20", "15"), ("20", "15"), ("10", "8")]);
    let held: Vec<&Bar> = bars.iter().collect();

    assert_eq!(highs(&held, 1, 1)[0].at, 1);
}

/// Fewer candles than asked for is not an error, and neither is none.
#[test]
fn a_short_chart_offers_what_it_has() {
    let bars = run(&[("10", "8"), ("12", "9")]);
    let held: Vec<&Bar> = bars.iter().collect();

    assert_eq!(highs(&held, 5, 1).len(), 2);
    assert!(highs(&[], 5, 1).is_empty());
}

/// Spacing wide enough to swallow the chart leaves exactly one — never none,
/// and never a panic.
#[test]
fn spacing_wider_than_the_chart_leaves_one() {
    let bars = run(&[("10", "8"), ("20", "15"), ("12", "9")]);
    let held: Vec<&Bar> = bars.iter().collect();

    assert_eq!(highs(&held, 5, 999).len(), 1);
}
