//! The money.

use super::d;
use crate::book::run;
use crate::tally::{stats, worst_drawdown};
use crate::walk::{Ended, Trade};
use nsc_strategy::trade::Side;
use rust_decimal::Decimal;

fn rules() -> nsc_strategy::trade::Rules {
    nsc_strategy::trade::load(std::path::Path::new("../../config/trading.toml")).unwrap()
}

/// A trade on `symbol` opening at hour `open` and closing at hour `close`.
fn trade(symbol: &str, open: i64, close: i64, win: bool) -> Trade {
    Trade {
        strategy: nsc_strategy::setups::Strategy::Zone,
        symbol: symbol.into(),
        timeframe: "4h".into(),
        side: Side::Buy,
        opened: open * 3600,
        closed: close * 3600,
        ended: if win { Ended::Target } else { Ended::Stop },
        gross_r: if win { d("2") } else { -Decimal::ONE },
        cost_r: Decimal::ZERO,
        ran: Default::default(),
    }
}

#[test]
fn a_win_then_a_loss_compounds_at_one_percent() {
    // 10,000 + 2% = 10,200. Then 1% of 10,200 = 102 lost: 10,098.
    let m = run(&[trade("A", 0, 1, true), trade("A", 2, 3, false)], &rules());
    assert_eq!(m.end, d("10098"));
}

#[test]
fn the_day_limit_stops_the_fifth_loss_of_a_day() {
    // Four 1% losses in one day = 3.94%, past the 3% limit. The fifth waits.
    let day: Vec<Trade> = (0..5)
        .map(|n| trade(&format!("P{n}"), n * 2, n * 2 + 1, false))
        .collect();
    let m = run(&day, &rules());
    assert_eq!(m.stopped_for_the_day, 1);
}

#[test]
fn the_limit_resets_the_next_day() {
    let mut trades: Vec<Trade> = (0..4)
        .map(|n| trade(&format!("P{n}"), n * 2, n * 2 + 1, false))
        .collect();
    trades.push(trade("P9", 30, 31, true));
    assert_eq!(run(&trades, &rules()).stopped_for_the_day, 0);
}

#[test]
fn two_timeframes_on_one_pair_cannot_both_be_in() {
    let m = run(&[trade("A", 0, 10, true), trade("A", 2, 3, true)], &rules());
    assert_eq!(m.already_in, 1);
}

#[test]
fn ambiguous_trades_are_left_out_of_everything() {
    let mut odd = trade("A", 0, 1, true);
    odd.ended = Ended::Ambiguous;
    let s = stats(&[odd.clone(), trade("A", 2, 3, false)]);
    assert_eq!((s.trades, s.ambiguous, s.wins), (1, 1, 0));
    assert_eq!(run(&[odd], &rules()).end, d("10000"));
}

#[test]
fn win_rate_average_and_worst_run() {
    let t = [
        trade("A", 0, 1, true),
        trade("A", 2, 3, false),
        trade("A", 4, 5, false),
        trade("A", 6, 7, true),
    ];
    let s = stats(&t);
    assert_eq!(s.win_rate, d("50"));
    assert_eq!(s.average_r, d("0.5"));
    assert_eq!(s.worst_run, 2);
}

#[test]
fn drawdown_is_measured_from_the_peak() {
    let curve = [(1, d("12000")), (2, d("9000")), (3, d("13000"))];
    assert_eq!(worst_drawdown(d("10000"), &curve), d("25"));
}
