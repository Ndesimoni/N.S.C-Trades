//! How far price ran, and what it says about the target and stop.

use super::{bar, d};
use crate::ran::{close_calls, if_target};
use crate::walk::{Ended, Excursion, Trade, excursion};
use nsc_strategy::trade::{Plan, Side};
use rust_decimal::Decimal;

fn buy() -> Plan {
    Plan {
        side: Side::Buy,
        entry: d("100"),
        stop: d("98"),
        target: d("104"),
    }
}

#[test]
fn best_is_measured_past_the_target_until_the_stop() {
    // Risk 2. Up to 106 (+3R), then down through the stop.
    let bars = [
        bar("t0", "100", "99"),
        bar("t1", "104", "99"),
        bar("t2", "106", "101"),
        bar("t3", "101", "97"),
    ];
    let ran = excursion(&bars, 1, 1, &buy(), 500);
    assert_eq!(ran.best, d("3"));
}

#[test]
fn the_candle_that_hits_the_stop_counts_nothing_in_his_favour() {
    // t1 reaches 108 AND 97. Which came first is unknown: best stays at 0.
    let bars = [bar("t0", "100", "99"), bar("t1", "108", "97")];
    assert_eq!(excursion(&bars, 1, 1, &buy(), 500).best, d("0"));
}

#[test]
fn worst_is_how_close_the_stop_came_before_the_exit() {
    // Dipped to 98.5 (0.75R against), then hit the target.
    let bars = [
        bar("t0", "100", "99"),
        bar("t1", "101", "98.5"),
        bar("t2", "104", "100"),
    ];
    assert_eq!(excursion(&bars, 1, 2, &buy(), 500).worst, d("0.75"));
}

fn trade(best: &str, worst: &str, won: bool) -> Trade {
    Trade {
        strategy: nsc_strategy::setups::Strategy::Zone,
        symbol: "A".into(),
        timeframe: "4h".into(),
        side: Side::Buy,
        opened: 0,
        closed: 1,
        ended: if won { Ended::Target } else { Ended::Stop },
        gross_r: if won { d("2") } else { -Decimal::ONE },
        cost_r: Decimal::ZERO,
        ran: Excursion {
            best: d(best),
            worst: d(worst),
        },
    }
}

#[test]
fn each_target_is_scored_on_how_far_the_trades_ran() {
    // Bests of 0.5, 1.2, 2.5 and 4: a 1R target is hit 3 times in 4.
    let t = [
        trade("0.5", "1", false),
        trade("1.2", "1", false),
        trade("2.5", "0", true),
        trade("4", "0", true),
    ];
    let at = if_target(&t, &[d("1"), d("3")]);
    assert_eq!(at[0].reached, d("75"));
    assert_eq!(at[0].average_r, d("0.5")); // (3×1 − 1) / 4
    assert_eq!(at[1].reached, d("25"));
    assert_eq!(at[1].average_r, d("0")); // (1×3 − 3) / 4
}

#[test]
fn close_calls_are_counted() {
    let t = [
        trade("2", "0.8", true),
        trade("2", "0.1", true),
        trade("1.5", "1", false),
        trade("0.2", "1", false),
    ];
    let c = close_calls(&t);
    assert_eq!(c.winners_nearly_stopped, d("50"));
    assert_eq!(c.losers_once_ahead, d("50"));
}
