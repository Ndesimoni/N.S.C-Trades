//! Head and shoulders.

use super::{close_at, d, fit, flat, s};
use crate::chart::{Chart, shoulders};
use crate::swing::Kind;

fn hs() -> Vec<crate::swing::Swing> {
    vec![
        s(2, "110", Kind::High),
        s(4, "100", Kind::Low),
        s(6, "120", Kind::High),
        s(8, "101", Kind::Low),
        s(10, "110.5", Kind::High),
    ]
}

#[test]
fn a_close_below_the_lower_trough_breaks_it() {
    let mut bars = flat(20, "105");
    close_at(&mut bars, 14, "99");
    let found = shoulders(&bars, &hs(), 14, fit()).unwrap();
    assert_eq!(found.chart, Chart::HeadAndShoulders);
    assert_eq!(found.line, d("100"));
    assert!(!found.up);
}

#[test]
fn a_close_between_the_two_troughs_is_not_yet_a_break() {
    let mut bars = flat(20, "105");
    close_at(&mut bars, 14, "100.5");
    assert!(shoulders(&bars, &hs(), 14, fit()).is_none());
}

#[test]
fn shoulders_too_uneven_are_not_the_pattern() {
    let mut swings = hs();
    swings[4].price = d("115");
    let mut bars = flat(20, "105");
    close_at(&mut bars, 14, "99");
    assert!(shoulders(&bars, &swings, 14, fit()).is_none());
}

#[test]
fn a_head_lower_than_a_shoulder_is_not_a_head() {
    let mut swings = hs();
    swings[2].price = d("109");
    let mut bars = flat(20, "105");
    close_at(&mut bars, 14, "99");
    assert!(shoulders(&bars, &swings, 14, fit()).is_none());
}

#[test]
fn the_inverse_is_a_buy() {
    let swings = vec![
        s(2, "90", Kind::Low),
        s(4, "100", Kind::High),
        s(6, "80", Kind::Low),
        s(8, "99", Kind::High),
        s(10, "89.5", Kind::Low),
    ];
    let mut bars = flat(20, "95");
    close_at(&mut bars, 14, "101");
    let found = shoulders(&bars, &swings, 14, fit()).unwrap();
    assert_eq!(found.chart, Chart::InverseHeadAndShoulders);
    assert!(found.up);
}
