//! Double top and bottom.

use super::{close_at, d, fit, flat, s};
use crate::chart::{Chart, double};
use crate::swing::Kind;

/// Tops at 110 (candle 3) and 110.5 (candle 9), neckline 100 (candle 6).
fn top_setup() -> (Vec<crate::swing::Swing>, Vec<nsc_core::candle::Bar>) {
    let swings = vec![
        s(3, "110", Kind::High),
        s(6, "100", Kind::Low),
        s(9, "110.5", Kind::High),
    ];
    let mut bars = flat(20, "104");
    close_at(&mut bars, 13, "101");
    close_at(&mut bars, 14, "98");
    (swings, bars)
}

#[test]
fn a_close_below_the_neckline_breaks_a_double_top() {
    let (swings, bars) = top_setup();
    let found = double(&bars, &swings, 14, fit()).unwrap();
    assert_eq!(found.chart, Chart::DoubleTop);
    assert!(!found.up);
    assert_eq!(found.line, d("100"));
}

#[test]
fn it_breaks_once_not_on_every_candle_below() {
    let (swings, mut bars) = top_setup();
    close_at(&mut bars, 15, "97");
    assert!(double(&bars, &swings, 15, fit()).is_none());
}

#[test]
fn tops_too_far_apart_in_price_are_not_a_double() {
    let swings = vec![
        s(3, "110", Kind::High),
        s(6, "100", Kind::Low),
        s(9, "115", Kind::High),
    ];
    let (_, bars) = top_setup();
    assert!(double(&bars, &swings, 14, fit()).is_none());
}

#[test]
fn a_second_top_not_yet_known_does_not_count() {
    // The second top at 13 is known at 15. At 14, there is one top.
    let swings = vec![
        s(3, "110", Kind::High),
        s(6, "100", Kind::Low),
        s(13, "110.5", Kind::High),
    ];
    let (_, bars) = top_setup();
    assert!(double(&bars, &swings, 14, fit()).is_none());
}

#[test]
fn a_new_high_after_the_second_top_undoes_it() {
    let (swings, mut bars) = top_setup();
    bars[11].high = d("112");
    assert!(double(&bars, &swings, 14, fit()).is_none());
}

#[test]
fn a_double_bottom_is_the_mirror_and_a_buy() {
    let swings = vec![
        s(3, "90", Kind::Low),
        s(6, "100", Kind::High),
        s(9, "89.5", Kind::Low),
    ];
    let mut bars = flat(20, "96");
    close_at(&mut bars, 13, "99");
    close_at(&mut bars, 14, "102");
    let found = double(&bars, &swings, 14, fit()).unwrap();
    assert_eq!(found.chart, Chart::DoubleBottom);
    assert!(found.up);
}
