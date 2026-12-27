//! The daily limit, one trade per pair, and the settings check.

use super::{d, rules};
use crate::trade::{Book, NoTrade, may_open};

fn book(lost: &str, open: &[&str]) -> Book {
    Book {
        balance_at_open: d("10000"),
        lost_today: d(lost),
        open: open.iter().map(|s| s.to_string()).collect(),
    }
}

#[test]
fn a_fresh_day_may_trade() {
    assert_eq!(may_open("XAU/USD", &book("0", &[]), &rules()), Ok(()));
}

#[test]
fn three_percent_lost_ends_the_day() {
    // 3% of 10,000 is 300.
    assert_eq!(may_open("XAU/USD", &book("299", &[]), &rules()), Ok(()));
    assert_eq!(
        may_open("XAU/USD", &book("300", &[]), &rules()),
        Err(NoTrade::DailyLimit)
    );
}

#[test]
fn a_pair_already_in_a_trade_is_refused_and_others_are_not() {
    let b = book("0", &["XAU/USD"]);
    assert_eq!(may_open("XAU/USD", &b, &rules()), Err(NoTrade::AlreadyIn));
    assert_eq!(may_open("GBP/USD", &b, &rules()), Ok(()));
}

#[test]
fn the_shipped_settings_start_with_auto_off() {
    assert!(!rules().auto);
}

#[test]
fn a_risk_above_the_cap_is_refused() {
    let mut r = rules();
    r.risk_percent = d("30");
    assert!(r.check().is_err());

    r.risk_percent = d("3");
    assert!(r.check().is_ok());
}
