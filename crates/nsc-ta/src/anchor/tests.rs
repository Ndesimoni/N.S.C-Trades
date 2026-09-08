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

/// Fewer peaks than asked for is not an error, and neither is none.
///
/// **Two candles hold one peak, not two.** Only one of them can be the higher
/// of the pair, which is the local test working rather than a shortage.
#[test]
fn a_short_chart_offers_what_it_has() {
    let bars = run(&[("10", "8"), ("12", "9")]);
    let held: Vec<&Bar> = bars.iter().collect();

    assert_eq!(highs(&held, 5, 1).len(), 1);
    assert!(highs(&[], 5, 1).is_empty());
}

/// **THE ONE HE FOUND.**
///
/// On a rising chart the lowest lows are all bunched in the dip at the left.
/// Ranked by depth, every offered low comes from there and not one is useful —
/// because an uptrend line is drawn through HIGHER lows, and a higher low is
/// nowhere near being the lowest.
///
/// His words, 8 September 2026: *"there are still so many higher lows that we
/// have not marked."*
#[test]
fn a_rising_chart_offers_its_higher_lows() {
    // A dip, then a staircase up: each trough higher than the last.
    let bars = run(&[
        ("10", "8"),
        ("9", "5"),
        ("10", "7"),
        ("13", "10"),
        ("12", "9"),
        ("15", "12"),
        ("17", "14"),
        ("16", "13"),
        ("19", "16"),
        ("21", "18"),
        ("20", "17"),
        ("23", "20"),
    ]);
    let held: Vec<&Bar> = bars.iter().collect();

    let found = lows(&held, 5, 1);
    let places: Vec<usize> = found.iter().map(|one| one.at).collect();

    assert!(
        places.len() > 1,
        "one deep trough is not a trendline: {places:?}"
    );

    // The rising troughs are at 4, 7 and 10. At least one has to be offered,
    // or a line through higher lows cannot be drawn at all.
    assert!(
        places.iter().any(|at| *at >= 4),
        "the higher lows are the whole point: {places:?}"
    );
}

/// **And the same going the other way.** A falling chart's downtrend line is
/// drawn through LOWER highs, which are not the highest highs.
#[test]
fn a_falling_chart_offers_its_lower_highs() {
    let bars = run(&[
        ("23", "20"),
        ("21", "18"),
        ("22", "19"),
        ("18", "15"),
        ("19", "16"),
        ("15", "12"),
        ("16", "13"),
        ("12", "9"),
    ]);
    let held: Vec<&Bar> = bars.iter().collect();

    let places: Vec<usize> = highs(&held, 5, 1).iter().map(|one| one.at).collect();

    assert!(
        places.iter().any(|at| *at >= 4),
        "a lower high is still a high: {places:?}"
    );
}

/// Spacing wide enough to swallow the chart leaves exactly one — never none,
/// and never a panic.
#[test]
fn spacing_wider_than_the_chart_leaves_one() {
    let bars = run(&[("10", "8"), ("20", "15"), ("12", "9")]);
    let held: Vec<&Bar> = bars.iter().collect();

    assert_eq!(highs(&held, 5, 999).len(), 1);
}

/// **THE SECOND ONE HE CAUGHT.**
///
/// A flat stretch is full of local highs — every little wiggle is the highest
/// within a few candles of itself. Ranked by price they can fill the whole
/// list, while a real swing high further along gets one place.
///
/// Prominence is how much of a peak it actually is: how far price travelled
/// away from it. It is the difference between a candle that IS a local high
/// and one that LOOKS like a high.
#[test]
fn a_real_turn_beats_a_wiggle_in_a_flat_range() {
    // A flat, noisy stretch, then one genuine peak that towers over it.
    let mut rows: Vec<(&str, &str)> = Vec::new();

    for _ in 0..4 {
        rows.extend([("101", "100"), ("100", "99"), ("102", "101"), ("100", "99")]);
    }

    // The real turn: up hard, one top, back down hard.
    rows.extend([
        ("110", "104"),
        ("125", "115"),
        ("140", "128"),
        ("128", "118"),
        ("112", "104"),
    ]);

    let bars = run(&rows);
    let held: Vec<&Bar> = bars.iter().collect();

    let found = highs(&held, 2, 2);
    let places: Vec<usize> = found.iter().map(|one| one.at).collect();

    assert!(
        places.contains(&18),
        "the one real peak has to be offered: {places:?}"
    );
}

/// **A big peak must beat a small sharp one.**
///
/// Prominence measured over the same few candles as the pivot test asks "how
/// tall is this compared with its immediate neighbours" — and a spike out of a
/// tight range wins that against the highest point on the chart, whose
/// neighbours are nearly as tall as it is.
///
/// The peak that dominates the chart is the one a trendline is drawn from.
#[test]
fn the_peak_that_dominates_beats_a_sharp_little_spike() {
    let mut rows: Vec<(&str, &str)> = Vec::new();

    // A tight range with one sharp spike out of it — tall against neighbours.
    for _ in 0..3 {
        rows.extend([("100", "99"), ("101", "100"), ("100", "99")]);
    }
    rows.push(("130", "101"));
    for _ in 0..3 {
        rows.extend([("100", "99"), ("101", "100"), ("100", "99")]);
    }

    // A far bigger peak, approached and left gently — short against its own
    // neighbours, and the highest thing on the chart by a distance.
    for step in [
        "140", "160", "180", "195", "200", "195", "180", "160", "140",
    ] {
        rows.push((step, "99"));
    }

    let bars = run(&rows);
    let held: Vec<&Bar> = bars.iter().collect();

    let places: Vec<usize> = highs(&held, 1, 3).iter().map(|one| one.at).collect();

    assert_eq!(
        places,
        vec![23],
        "the 200 peak dominates the chart; the 130 spike only beats its neighbours"
    );
}
