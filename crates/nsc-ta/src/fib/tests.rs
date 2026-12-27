//! The levels, the leg, and never a swing before its time.

use super::leg;
use crate::swing::{Kind, Swing, Trend};
use nsc_core::candle::Bar;
use rust_decimal::Decimal;

fn d(t: &str) -> Decimal {
    t.parse().unwrap()
}

fn s(at: usize, price: &str, kind: Kind) -> Swing {
    Swing {
        at,
        known_at: at + 2,
        price: d(price),
        kind,
    }
}

fn bar(high: &str, low: &str) -> Bar {
    Bar {
        datetime: "t".into(),
        open: d(low),
        high: d(high),
        low: d(low),
        close: d(high),
    }
}

fn up_leg() -> super::Leg {
    leg(
        &[s(2, "100", Kind::Low), s(6, "200", Kind::High)],
        10,
        Trend::Up,
    )
    .unwrap()
}

#[test]
fn the_levels_are_measured_back_from_the_high() {
    let l = up_leg();
    assert_eq!(l.level(d("0.382")), d("161.8"));
    assert_eq!(l.level(d("0.5")), d("150"));
    assert_eq!(l.level(d("0.618")), d("138.2"));
}

#[test]
fn a_downtrend_is_measured_up_from_the_low() {
    let l = leg(
        &[s(2, "200", Kind::High), s(6, "100", Kind::Low)],
        10,
        Trend::Down,
    )
    .unwrap();
    assert_eq!(l.level(d("0.618")), d("161.8"));
}

#[test]
fn a_high_not_yet_known_is_not_the_end_of_the_leg() {
    // The 250 high at 9 is known at 11; at candle 10 the leg still ends at 200.
    let swings = [
        s(2, "100", Kind::Low),
        s(6, "200", Kind::High),
        s(9, "250", Kind::High),
    ];
    assert_eq!(leg(&swings, 10, Trend::Up).unwrap().end.price, d("200"));
}

#[test]
fn a_pullback_touching_fifty_percent_is_found() {
    let r = [d("0.382"), d("0.5"), d("0.618")];
    assert_eq!(
        up_leg().touched(&bar("155", "149"), &r, d("2")),
        Some(d("0.5"))
    );
}

#[test]
fn a_candle_that_never_came_back_touches_nothing() {
    let r = [d("0.382"), d("0.5"), d("0.618")];
    assert_eq!(up_leg().touched(&bar("199", "180"), &r, d("1")), None);
}

#[test]
fn a_fall_through_the_start_of_the_move_is_no_pullback() {
    let r = [d("0.618")];
    assert_eq!(up_leg().touched(&bar("140", "99"), &r, d("1")), None);
}

#[test]
fn no_trend_no_leg() {
    assert!(
        leg(
            &[s(2, "100", Kind::Low), s(6, "200", Kind::High)],
            10,
            Trend::Neither
        )
        .is_none()
    );
}
