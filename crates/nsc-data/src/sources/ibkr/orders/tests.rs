//! The orders, without a broker. What matters: the stop always goes in, the
//! last order is the only one that transmits, and no rounding adds risk.

use super::Bracket;
use super::send::named;
use super::tick::{onto_grid, step_for};
use rust_decimal::Decimal;

fn d(text: &str) -> Decimal {
    text.parse().expect("a number")
}

fn gold_buy() -> Bracket {
    Bracket {
        symbol: "XAU/USD".into(),
        buy: true,
        units: d("20"),
        stop: d("2395.004"),
        target: d("2410.009"),
    }
}

#[test]
fn a_bracket_is_entry_target_and_stop_in_that_order() {
    let orders = gold_buy().orders(100).unwrap();

    assert_eq!(orders.len(), 3);
    assert_eq!(orders[0].order_type, "MKT");
    assert_eq!(orders[1].order_type, "LMT");
    assert_eq!(orders[2].order_type, "STP");
    assert_eq!(orders[1].parent_id, 100);
    assert_eq!(orders[2].parent_id, 100);
}

#[test]
fn only_the_last_order_transmits_so_none_goes_alone() {
    let orders = gold_buy().orders(100).unwrap();
    assert_eq!(
        orders.iter().map(|o| o.transmit).collect::<Vec<_>>(),
        [false, false, true]
    );
}

#[test]
fn rounding_moves_the_stop_toward_the_entry_never_away() {
    // Buy stop below the entry: 2395.004 rounds UP to 2395.01.
    assert_eq!(
        onto_grid("XAU/USD", d("2395.004"), true, true),
        d("2395.01")
    );
    // Sell stop above: 1.37003 rounds DOWN to 1.37000.
    assert_eq!(
        onto_grid("GBP/USD", d("1.37003"), false, true),
        d("1.37000")
    );
}

#[test]
fn rounding_moves_the_target_toward_the_entry_too() {
    assert_eq!(
        onto_grid("XAU/USD", d("2410.009"), true, false),
        d("2410.00")
    );
    assert_eq!(
        onto_grid("USD/JPY", d("150.0012"), false, false),
        d("150.005")
    );
}

#[test]
fn gold_trades_in_ounces_and_currencies_in_thousands() {
    assert_eq!(step_for("XAU/USD"), d("1"));
    assert_eq!(step_for("GBP/USD"), d("1000"));
}

#[test]
fn positions_come_back_under_his_names() {
    assert_eq!(named("GBP", "USD"), "GBP/USD");
    assert_eq!(named("XAUUSD", "USD"), "XAU/USD");
}
