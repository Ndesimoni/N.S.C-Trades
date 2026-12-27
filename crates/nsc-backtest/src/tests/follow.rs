//! Which came first.

use super::{bar, d};
use crate::walk::{Ended, follow};
use nsc_strategy::trade::{Plan, Side};

fn buy() -> Plan {
    Plan {
        side: Side::Buy,
        entry: d("100"),
        stop: d("98"),
        target: d("104"),
    }
}

#[test]
fn a_touch_of_the_target_is_a_win() {
    let bars = [
        bar("t0", "100", "99"),
        bar("t1", "102", "99"),
        bar("t2", "104", "101"),
    ];
    assert_eq!(follow(&bars, 1, &buy()), (2, Ended::Target));
}

#[test]
fn a_touch_of_the_stop_is_a_loss() {
    let bars = [bar("t0", "100", "99"), bar("t1", "101", "98")];
    assert_eq!(follow(&bars, 1, &buy()), (1, Ended::Stop));
}

#[test]
fn stop_and_target_in_one_candle_is_ambiguous_never_a_win() {
    let bars = [bar("t0", "100", "99"), bar("t1", "105", "97")];
    assert_eq!(follow(&bars, 1, &buy()), (1, Ended::Ambiguous));
}

#[test]
fn the_entry_candle_itself_is_never_read() {
    // The entry candle dipped to 97, but that was before the trade existed.
    let bars = [bar("t0", "100", "97"), bar("t1", "104", "99")];
    assert_eq!(follow(&bars, 1, &buy()), (1, Ended::Target));
}

#[test]
fn a_sell_is_the_mirror() {
    let sell = Plan {
        side: Side::Sell,
        entry: d("100"),
        stop: d("102"),
        target: d("96"),
    };
    let bars = [bar("t0", "100", "99"), bar("t1", "101", "96")];
    assert_eq!(follow(&bars, 1, &sell), (1, Ended::Target));
}

#[test]
fn history_running_out_leaves_it_open() {
    let bars = [bar("t0", "100", "99"), bar("t1", "101", "99")];
    assert_eq!(follow(&bars, 1, &buy()).1, Ended::StillOpen);
}
