//! The same candle, two names, decided by the trend.

use super::{Turn, turning};
use crate::swing::Trend;
use nsc_core::candle::Bar;
use rust_decimal::Decimal;

fn d(t: &str) -> Decimal {
    t.parse().unwrap()
}

fn rules() -> crate::candle::Rules {
    crate::candle::load(std::path::Path::new("../../config/candles.toml")).unwrap()
}

/// Body at the top (20% of the range), long tail down to 90.
fn long_lower() -> Bar {
    Bar {
        datetime: "t".into(),
        open: d("97.5"),
        high: d("100"),
        low: d("90"),
        close: d("99.5"),
    }
}

fn long_upper() -> Bar {
    Bar {
        datetime: "t".into(),
        open: d("92.5"),
        high: d("100"),
        low: d("90"),
        close: d("90.5"),
    }
}

#[test]
fn a_long_lower_wick_after_a_fall_is_a_hammer() {
    assert_eq!(
        turning(&long_lower(), d("10"), &rules(), Trend::Down),
        Some(Turn::Hammer)
    );
}

#[test]
fn the_same_candle_after_a_rise_is_a_hanging_man() {
    assert_eq!(
        turning(&long_lower(), d("10"), &rules(), Trend::Up),
        Some(Turn::HangingMan)
    );
}

#[test]
fn a_long_upper_wick_after_a_rise_is_a_shooting_star() {
    assert_eq!(
        turning(&long_upper(), d("10"), &rules(), Trend::Up),
        Some(Turn::ShootingStar)
    );
}

#[test]
fn and_after_a_fall_an_inverted_hammer() {
    assert_eq!(
        turning(&long_upper(), d("10"), &rules(), Trend::Down),
        Some(Turn::InvertedHammer)
    );
}

#[test]
fn with_no_trend_there_is_nothing_to_turn() {
    assert_eq!(
        turning(&long_lower(), d("10"), &rules(), Trend::Neither),
        None
    );
}

#[test]
fn hammers_and_inverted_hammers_are_the_buys() {
    assert!(Turn::Hammer.up() && Turn::InvertedHammer.up());
    assert!(!Turn::HangingMan.up() && !Turn::ShootingStar.up());
}
