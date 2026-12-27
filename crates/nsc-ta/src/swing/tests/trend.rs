//! Up, down, neither — and the config that says what a swing is.

use super::{bar, d, run};
use crate::swing::{Trend, find, trend};
use nsc_core::candle::Bar;
use rust_decimal::Decimal;

/// Zig-zag: each tuple is a leg, the rows rise or fall between turning
/// points. Built so every turn has two candles either side.
fn rising() -> Vec<Bar> {
    run(&[
        ("11", "10"),
        ("12", "11"),
        ("14", "12"),
        ("13", "11"),
        ("12", "10"), // high 14
        ("11", "9"),
        ("12", "10"),
        ("13", "11"),
        ("16", "13"),
        ("15", "12"), // low 9, high 16
        ("14", "11"),
        ("13", "10"),
        ("14", "11"),
        ("15", "12"),
        ("18", "14"), // low 10
        ("17", "14"),
        ("16", "14"), // high 18
    ])
}

#[test]
fn higher_highs_and_higher_lows_are_an_uptrend() {
    let bars = rising();
    assert_eq!(trend(&bars, &find(&bars, 2)), Trend::Up);
}

#[test]
fn the_mirror_is_a_downtrend() {
    // Flip every price around 30: highs become lows.
    let bars: Vec<Bar> = rising()
        .iter()
        .map(|b| {
            let flip = |p: Decimal| d("30") - p;
            Bar {
                datetime: b.datetime.clone(),
                open: flip(b.open),
                high: flip(b.low),
                low: flip(b.high),
                close: flip(b.close),
            }
        })
        .collect();

    assert_eq!(trend(&bars, &find(&bars, 2)), Trend::Down);
}

#[test]
fn closing_below_the_last_higher_low_ends_the_uptrend_at_once() {
    let mut bars = rising();
    // Crash through the last swing low (10) before any new swing can confirm.
    bars.push(bar("15", "8"));
    bars.last_mut().unwrap().close = d("8.5");

    assert_eq!(trend(&bars, &find(&bars, 2)), Trend::Neither);
}

#[test]
fn too_few_swings_is_no_trend() {
    let bars = run(&[
        ("10", "8"),
        ("12", "9"),
        ("15", "11"),
        ("13", "10"),
        ("11", "9"),
    ]);
    assert_eq!(trend(&bars, &find(&bars, 2)), Trend::Neither);
}

#[test]
fn a_higher_high_with_a_lower_low_is_no_trend() {
    // Widening: high 14 then 16, but low 9 then 7.
    let bars = run(&[
        ("11", "10"),
        ("12", "11"),
        ("14", "12"),
        ("13", "11"),
        ("12", "10"),
        ("11", "9"),
        ("12", "10"),
        ("13", "11"),
        ("16", "13"),
        ("15", "12"),
        ("12", "9"),
        ("10", "7"),
        ("12", "9"),
        ("13", "10"),
        ("14", "11"),
    ]);
    assert_eq!(trend(&bars, &find(&bars, 2)), Trend::Neither);
}

#[test]
fn the_config_file_reads_and_says_two() {
    let rules = crate::swing::load(std::path::Path::new("../../config/swings.toml"))
        .expect("config/swings.toml should read");
    assert_eq!(rules.strength, 2);
}
