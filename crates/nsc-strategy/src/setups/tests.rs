//! **The strategies.** Each detector has its own tests in nsc-ta; these
//! check the joins — the right names, the config, and that a strategy reads
//! only what it was handed.

use super::{Context, Strategy, find, load};
use nsc_core::candle::Bar;
use nsc_ta::swing::{Kind, Swing};
use rust_decimal::Decimal;
use std::path::Path;

fn d(t: &str) -> Decimal {
    t.parse().unwrap()
}

fn flat(n: usize, close: &str) -> Vec<Bar> {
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

fn s(at: usize, price: &str, kind: Kind) -> Swing {
    Swing {
        at,
        known_at: at + 2,
        price: d(price),
        kind,
    }
}

#[test]
fn every_name_in_the_config_is_a_strategy() {
    let rules = load(Path::new("../../config/setups.toml")).unwrap();
    assert_eq!(rules.tested().unwrap(), Strategy::ALL.to_vec());
}

#[test]
fn a_misspelt_strategy_is_refused_not_skipped() {
    let mut rules = load(Path::new("../../config/setups.toml")).unwrap();
    rules.test.push("tirangle".into());
    assert!(rules.tested().is_err());
}

#[test]
fn a_double_top_breaking_is_a_sell_through_the_strategy_layer() {
    let patterns = nsc_ta::pattern::load(Path::new("../../config/patterns.toml")).unwrap();
    let candles = nsc_ta::candle::load(Path::new("../../config/candles.toml")).unwrap();
    let zone = crate::load(Path::new("../../config/strategy.toml")).unwrap();
    let setups = load(Path::new("../../config/setups.toml")).unwrap();

    let swings = [
        s(3, "110", Kind::High),
        s(6, "100", Kind::Low),
        s(9, "110.5", Kind::High),
    ];
    let mut bars = flat(15, "104");
    bars[14] = Bar {
        datetime: "t".into(),
        open: d("98"),
        high: d("99"),
        low: d("97"),
        close: d("98"),
    };
    let window: Vec<&Bar> = bars.iter().collect();

    let c = Context {
        bars: &bars,
        window: &window,
        swings: &swings,
        normal: d("2"),
        bands: &[],
        patterns: &patterns,
        candles: &candles,
        zone: &zone,
        setups: &setups,
    };

    let found = find(Strategy::Double, &c).unwrap();
    assert!(!found.up);
    assert!(found.why.contains("double top"));

    // And nothing else fires on it: there are no zones, no trend.
    assert!(find(Strategy::Zone, &c).is_none());
    assert!(find(Strategy::Wick, &c).is_none());
}
