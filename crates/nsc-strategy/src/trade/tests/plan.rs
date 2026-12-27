//! Where the stop and target go.

use super::{d, rules, swing};
use crate::trade::{NoTrade, Side, plan};
use nsc_ta::swing::Kind;

#[test]
fn a_buy_stops_past_the_last_swing_low_and_aims_at_two_r() {
    // Entry 100, swing low 98, normal candle 2: buffer 0.25 × 2 = 0.5.
    // Stop 97.5 — 2.5 away. Target 2 × 2.5 = 5 above: 105.
    let swings = [swing(3, "98", Kind::Low)];
    let p = plan(Side::Buy, d("100"), &swings, 10, d("2"), &rules()).unwrap();

    assert_eq!(p.stop, d("97.5"));
    assert_eq!(p.target, d("105"));
}

#[test]
fn a_sell_is_the_mirror() {
    let swings = [swing(3, "102", Kind::High)];
    let p = plan(Side::Sell, d("100"), &swings, 10, d("2"), &rules()).unwrap();

    assert_eq!(p.stop, d("102.5"));
    assert_eq!(p.target, d("95"));
}

#[test]
fn a_swing_not_yet_known_cannot_hold_the_stop() {
    // The swing at 9 is known at 11. Analysing candle 10, it does not exist.
    let swings = [swing(9, "98", Kind::Low)];
    let answer = plan(Side::Buy, d("100"), &swings, 10, d("2"), &rules());

    assert_eq!(answer, Err(NoTrade::NoSwing { side: "below" }));
}

#[test]
fn it_uses_the_most_recent_swing_below_not_the_lowest() {
    let swings = [swing(1, "90", Kind::Low), swing(5, "98", Kind::Low)];
    let p = plan(Side::Buy, d("100"), &swings, 10, d("2"), &rules()).unwrap();

    assert_eq!(p.stop, d("97.5"));
}

#[test]
fn a_swing_above_the_entry_cannot_hold_a_buy_stop() {
    let swings = [swing(5, "101", Kind::Low)];
    let answer = plan(Side::Buy, d("100"), &swings, 10, d("2"), &rules());

    assert_eq!(answer, Err(NoTrade::NoSwing { side: "below" }));
}

#[test]
fn a_stop_too_close_is_moved_out_to_the_minimum() {
    // Swing 0.1 under: 0.1 + 0.5 buffer = 0.6, under min 0.5 × 2 = 1.0.
    let swings = [swing(5, "99.9", Kind::Low)];
    let p = plan(Side::Buy, d("100"), &swings, 10, d("2"), &rules()).unwrap();

    assert_eq!(p.stop, d("99"));
    assert_eq!(p.target, d("102"));
}

#[test]
fn a_stop_too_far_is_refused_not_shrunk() {
    // 20 under + 0.5 = 20.5, or 10.25 normal candles. Max is 4.
    let swings = [swing(5, "80", Kind::Low)];
    let answer = plan(Side::Buy, d("100"), &swings, 10, d("2"), &rules());

    assert!(matches!(answer, Err(NoTrade::StopTooFar { .. })));
}
