//! What the caption says about a chart that holds none of his levels.

use std::path::PathBuf;

use nsc_core::levels::{Pair, Timeframe};

use super::asked::caption;
use crate::review::Drawn;

fn pair() -> Pair {
    Pair {
        symbol: "USD/CAD".into(),
        digits: 5,
        nightly_break_minutes: 0,
        approach_share: None,
        levels: Vec::new(),
    }
}

fn drawn(on_it: usize, altogether: usize) -> Drawn {
    Drawn {
        picture: PathBuf::from("preview/asked-for.png"),
        on_it,
        altogether,
    }
}

#[test]
fn every_level_on_the_chart_says_nothing_extra() {
    let words = caption(&pair(), Timeframe::Weekly, &drawn(3, 3));

    assert_eq!(words, "📈 <b>USD/CAD</b> — the weekly chart.");
}

/// **The one this exists for.** A 4-hour chart is twenty-five days wide and his
/// weekly levels are years apart, so it draws perfectly and comes out empty.
/// Saying nothing would leave it looking like the bands broke.
#[test]
fn an_empty_chart_says_so_rather_than_looking_broken() {
    let words = caption(&pair(), Timeframe::H4, &drawn(0, 3));

    assert!(
        words.contains("None of your 3 levels reach this far in"),
        "{words}"
    );
    assert!(words.contains("4-hour"), "{words}");
}

#[test]
fn one_level_off_the_chart_is_not_called_levels() {
    let words = caption(&pair(), Timeframe::H4, &drawn(0, 1));

    assert!(words.contains("Your level is outside"), "{words}");
}

#[test]
fn some_on_it_says_how_many() {
    let words = caption(&pair(), Timeframe::Daily, &drawn(1, 3));

    assert!(words.contains("1 of your 3 levels is on it"), "{words}");
}

#[test]
fn more_than_one_on_it_reads_as_plural() {
    let words = caption(&pair(), Timeframe::Daily, &drawn(2, 3));

    assert!(words.contains("2 of your 3 levels are on it"), "{words}");
}

/// **"None of your 0 levels reach this far in" is nonsense**, and that is what
/// nought of nought used to say.
///
/// The first fix made it silent instead, and silence was worse — he could not
/// tell an empty pair from one with every level on screen. It says what is
/// actually true now: there are none yet.
#[test]
fn a_pair_with_no_levels_is_not_told_none_reached() {
    let words = caption(&pair(), Timeframe::Weekly, &drawn(0, 0));

    assert!(
        !words.contains("reach this far in"),
        "a level that was never drawn did not fail to reach: {words}"
    );
    assert!(
        !words.contains(" 0 "),
        "and never counts nought of them: {words}"
    );
}

/// **A pair with no levels has to say so.**
///
/// He found this on 8 September 2026: asking for a chart of a pair he had not
/// drawn on came back as a plain picture that said nothing.
///
/// Nought on the chart out of nought altogether used to read as "all of them
/// are on it" — arithmetically true, and the one case where something is
/// missing was the one case he could not see.
#[test]
fn a_pair_with_no_levels_says_so() {
    let words = caption(&pair(), Timeframe::Weekly, &drawn(0, 0));

    assert!(
        words.contains("no levels"),
        "it has to name the thing that is missing: {words}"
    );
    assert!(
        words.contains("/level"),
        "and say how to fix it, since he is on his phone: {words}"
    );
}

/// **It must not read as a chart with everything on it.**
///
/// That is what it did, and the two are indistinguishable from the sofa. This
/// pins the difference rather than the wording.
#[test]
fn no_levels_does_not_look_like_all_levels() {
    let none = caption(&pair(), Timeframe::Weekly, &drawn(0, 0));
    let all = caption(&pair(), Timeframe::Weekly, &drawn(3, 3));

    assert_ne!(
        none, all,
        "these were the same sentence, and that was the bug"
    );
}
