//! Triangles.

use super::{close_at, fit, flat, s};
use crate::chart::{Chart, triangle};
use crate::swing::Kind;

#[test]
fn flat_top_rising_floor_is_ascending_and_breaks_up() {
    let swings = vec![
        s(2, "110", Kind::High),
        s(4, "95", Kind::Low),
        s(8, "110.2", Kind::High),
        s(10, "100", Kind::Low),
    ];
    let mut bars = flat(20, "105");
    close_at(&mut bars, 14, "112");
    let found = triangle(&bars, &swings, 14, fit()).unwrap();
    assert_eq!(found.chart, Chart::AscendingTriangle);
    assert!(found.up);
}

#[test]
fn falling_top_flat_floor_is_descending_and_can_break_down() {
    let swings = vec![
        s(2, "120", Kind::High),
        s(4, "100", Kind::Low),
        s(8, "112", Kind::High),
        s(10, "100.3", Kind::Low),
    ];
    let mut bars = flat(20, "104");
    close_at(&mut bars, 14, "98");
    let found = triangle(&bars, &swings, 14, fit()).unwrap();
    assert_eq!(found.chart, Chart::DescendingTriangle);
    assert!(!found.up);
}

#[test]
fn both_converging_is_symmetrical() {
    let swings = vec![
        s(2, "120", Kind::High),
        s(4, "90", Kind::Low),
        s(8, "115", Kind::High),
        s(10, "95", Kind::Low),
    ];
    let mut bars = flat(20, "105");
    close_at(&mut bars, 14, "115");
    assert_eq!(
        triangle(&bars, &swings, 14, fit()).unwrap().chart,
        Chart::SymmetricalTriangle
    );
}

#[test]
fn a_widening_shape_is_no_triangle() {
    let swings = vec![
        s(2, "110", Kind::High),
        s(4, "95", Kind::Low),
        s(8, "115", Kind::High),
        s(10, "90", Kind::Low),
    ];
    let mut bars = flat(20, "105");
    close_at(&mut bars, 14, "120");
    assert!(triangle(&bars, &swings, 14, fit()).is_none());
}

#[test]
fn closing_inside_is_no_breakout() {
    let swings = vec![
        s(2, "110", Kind::High),
        s(4, "95", Kind::Low),
        s(8, "110.2", Kind::High),
        s(10, "100", Kind::Low),
    ];
    let bars = flat(20, "105");
    assert!(triangle(&bars, &swings, 14, fit()).is_none());
}
