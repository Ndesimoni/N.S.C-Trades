//! Finding swings, and never before their time.

use super::{d, run};
use crate::swing::{Kind, find};

#[test]
fn it_finds_the_babypips_swing_high() {
    // Two lower highs each side of the 15.
    let bars = run(&[
        ("10", "8"),
        ("12", "9"),
        ("15", "11"),
        ("13", "10"),
        ("11", "9"),
    ]);

    let highs: Vec<_> = find(&bars, 2)
        .into_iter()
        .filter(|s| s.kind == Kind::High)
        .collect();

    assert_eq!(highs.len(), 1);
    assert_eq!(highs[0].at, 2);
    assert_eq!(highs[0].price, d("15"));
    assert_eq!(highs[0].known_at, 4);
}

#[test]
fn it_finds_the_swing_low_off_the_wick() {
    let bars = run(&[
        ("12", "9"),
        ("11", "8"),
        ("10", "5"),
        ("11", "7"),
        ("12", "8"),
    ]);

    let lows: Vec<_> = find(&bars, 2)
        .into_iter()
        .filter(|s| s.kind == Kind::Low)
        .collect();

    assert_eq!(lows.len(), 1);
    assert_eq!(lows[0].price, d("5"));
}

#[test]
fn a_swing_does_not_exist_until_its_second_right_candle_closes() {
    // The 15 has only ONE candle after it. It may well become a swing high —
    // but on this candle, nobody can know that yet.
    let bars = run(&[("10", "8"), ("12", "9"), ("15", "11"), ("13", "10")]);

    assert!(find(&bars, 2).iter().all(|s| s.at != 2));
}

#[test]
fn adding_later_candles_never_changes_an_earlier_answer() {
    // Whatever is found on the first N candles must still be found, the
    // same, on N+more. If it is not, the finder read the future.
    let bars = run(&[
        ("10", "8"),
        ("12", "9"),
        ("15", "11"),
        ("13", "10"),
        ("11", "9"),
        ("9", "6"),
        ("10", "7"),
        ("12", "9"),
        ("14", "11"),
        ("13", "10"),
        ("12", "9"),
        ("16", "12"),
        ("14", "11"),
    ]);

    let full = find(&bars, 2);

    for upto in 1..=bars.len() {
        let early = find(&bars[..upto], 2);
        for swing in &early {
            assert!(
                full.contains(swing),
                "{swing:?} vanished once more candles arrived"
            );
            assert!(
                swing.known_at < upto,
                "{swing:?} was reported before it was known"
            );
        }
    }
}

#[test]
fn one_lower_candle_on_a_side_is_not_enough() {
    // Only one lower high on the left.
    let bars = run(&[
        ("16", "8"),
        ("12", "9"),
        ("15", "11"),
        ("13", "10"),
        ("11", "9"),
    ]);

    assert!(
        find(&bars, 2)
            .iter()
            .all(|s| !(s.at == 2 && s.kind == Kind::High))
    );
}

#[test]
fn a_flat_top_is_one_swing_at_its_left_edge() {
    let bars = run(&[
        ("10", "8"),
        ("12", "9"),
        ("15", "11"),
        ("15", "11"),
        ("13", "10"),
        ("11", "9"),
    ]);

    let highs: Vec<_> = find(&bars, 2)
        .into_iter()
        .filter(|s| s.kind == Kind::High)
        .collect();

    assert_eq!(highs.len(), 1);
    assert_eq!(highs[0].at, 2);
}
