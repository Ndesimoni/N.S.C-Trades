//! A loss at the stop costs exactly the risk — never more.

use super::d;
use crate::trade::{NoTrade, Plan, Side, size};

fn buy(entry: &str, stop: &str) -> Plan {
    Plan {
        side: Side::Buy,
        entry: d(entry),
        stop: d(stop),
        target: d("0"),
    }
}

#[test]
fn one_percent_of_ten_thousand_is_a_hundred_dollars_at_the_stop() {
    // Gold: $5 stop, dollar-quoted, 1 ounce steps. $100 / $5 = 20 ounces.
    let units = size(&buy("2400", "2395"), d("10000"), d("1"), d("1"), d("1")).unwrap();
    assert_eq!(units, d("20"));
}

#[test]
fn a_wider_stop_is_a_smaller_position_for_the_same_money() {
    let tight = size(&buy("2400", "2395"), d("10000"), d("1"), d("1"), d("1")).unwrap();
    let wide = size(&buy("2400", "2390"), d("10000"), d("1"), d("1"), d("1")).unwrap();

    assert_eq!(wide * d("2"), tight);
}

#[test]
fn rounding_only_ever_risks_less() {
    // $100 / $3 = 33.33 ounces. 33, not 34 — 34 would risk $102.
    let units = size(&buy("2400", "2397"), d("10000"), d("1"), d("1"), d("1")).unwrap();
    assert_eq!(units, d("33"));
    assert!(units * d("3") <= d("100"));
}

#[test]
fn a_cad_quoted_pair_is_converted_to_dollars() {
    // USD/CAD, 50-pip stop = 0.0050 CAD a unit, CAD at 0.73 USD.
    // $100 / (0.005 × 0.73) = 27,397 units → 27,000 in 1,000 steps.
    let units = size(
        &buy("1.3700", "1.3650"),
        d("10000"),
        d("1"),
        d("0.73"),
        d("1000"),
    )
    .unwrap();
    assert_eq!(units, d("27000"));
    assert!(units * d("0.005") * d("0.73") <= d("100"));
}

#[test]
fn too_small_an_account_for_the_stop_is_refused() {
    // $1 at risk, $5 a unit: rounds to nothing.
    let answer = size(&buy("2400", "2395"), d("100"), d("1"), d("1"), d("1"));
    assert_eq!(answer, Err(NoTrade::TooSmall));
}

#[test]
fn a_stop_on_the_entry_is_refused_not_infinite() {
    let answer = size(&buy("2400", "2400"), d("10000"), d("1"), d("1"), d("1"));
    assert!(matches!(answer, Err(NoTrade::BadNumbers(_))));
}
