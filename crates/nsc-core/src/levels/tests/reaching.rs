//! **How far into a zone a candle reached**, and whether it GAPPED in.
//!
//! Two questions the card asks that `what_it_did` does not: a candle that
//! grazed the edge and one that crossed the whole band both "closed inside",
//! and only one of them is worth looking at.

use rust_decimal::Decimal;

use super::super::{AtZone, gapped_in, how_deep, what_it_did};
use super::support::{candle, d, gold_band as gold};

// ── How deep it went ──

#[test]
fn a_candle_across_the_whole_band_is_all_of_it() {
    assert_eq!(
        how_deep(&gold(), &candle("4200", "4210", "4000", "4010")).round_dp(2),
        d("1.00")
    );
}

#[test]
fn a_candle_that_grazed_the_edge_is_barely_any_of_it() {
    // Dipped one point past the top of a band 77 thick.
    let deep = how_deep(&gold(), &candle("4160", "4165", "4131.57", "4155"));

    assert!(deep < d("0.02"), "barely in: {deep}");
    assert!(deep > Decimal::ZERO, "but in");
}

#[test]
fn a_candle_that_missed_went_no_depth_at_all() {
    assert_eq!(
        how_deep(&gold(), &candle("4200", "4220", "4150", "4210")),
        Decimal::ZERO
    );
}

// ── Gapping in ──

// All week the open IS the last close, so this is false and there is no
// "a candle opened in the zone" message. A gap is the only version that
// carries anything he did not already have.
#[test]
fn walking_into_the_zone_is_not_a_gap() {
    let band = gold();
    let before = candle("4160", "4165", "4140", "4150");
    let now = candle("4150", "4155", "4120", "4125");

    assert_eq!(what_it_did(&band, &now), AtZone::ClosedInside);
    assert!(!gapped_in(&band, &before, &now), "it walked in");
}

// Sunday's open, or gold's hour off. Price jumped into his level instead of
// walking there, and that is worth knowing.
#[test]
fn jumping_into_the_zone_over_a_break_is_a_gap() {
    let band = gold();
    let before = candle("4160", "4170", "4150", "4165");
    let now = candle("4120", "4130", "4110", "4118");

    assert!(gapped_in(&band, &before, &now));
}

#[test]
fn opening_outside_is_never_a_gap_in() {
    let band = gold();
    let before = candle("4110", "4130", "4100", "4120");
    let now = candle("4200", "4210", "4190", "4205");

    assert!(!gapped_in(&band, &before, &now));
}
