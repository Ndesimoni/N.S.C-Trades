//! **Which timeframes say anything**, and which say nothing.
//!
//! Two settings, in two sections of `config/levels.toml`, and they could drift
//! apart — so these read the LIVE file rather than a fixture. A test that
//! passes against settings nobody ships is a test about nothing.

use std::path::Path;

use super::super::{Speaks, Thickness, load_thickness};
use super::support::d;

// ── Which timeframes say anything about a close ───────────────────────────

fn settings(close_cards: Speaks) -> Thickness {
    Thickness {
        weekly: d("0.35"),
        daily: d("0.46"),
        h4: d("0.55"),
        approach_share: d("0.05"),
        kiss_depth: d("0.25"),
        only_breaks: true,
        close_cards,
        setups: Speaks::default(),
    }
}

/// **The daily speaks, and it is the biggest close card the bot sends.**
///
/// Added 31 August 2026 at his word: a daily candle should give a setup, an
/// approach and a close, just as the 4-hour does.
#[test]
fn the_daily_sends_close_cards() {
    assert!(settings(Speaks::default()).says_closes_on("1d"));
}

/// **The 1-hour says nothing about a close, and that is his answer.**
///
/// 31 August 2026: *"we don't want those notifications from the one hour. The
/// only notification we want from the one hour should be a setup."*
///
/// The 1-hour is still watched, still fetched and still judged — a candlestick
/// pattern at a zone is the whole reason it is here. What stops is only the
/// card narrating every candle that closed near a level.
#[test]
fn the_one_hour_does_not_send_close_cards() {
    let settings = settings(Speaks::default());

    assert!(!settings.says_closes_on("1h"), "his call, 31 August");
    assert!(settings.says_closes_on("4h"), "the 4-hour is unchanged");
}

/// **A timeframe nothing watches answers no**, rather than guessing.
///
/// `closes/fetch.rs` says which are watched. A setting for one that is not
/// would be a setting for something that never happens.
#[test]
fn a_timeframe_nothing_watches_says_no() {
    let settings = settings(Speaks::default());

    for never in ["1w", "5m", "15m", "30m", "nonsense", ""] {
        assert!(!settings.says_closes_on(never), "{never} is not watched");
    }
}

/// He can turn the 1-hour back on without touching code.
#[test]
fn he_can_have_the_one_hour_back_if_he_wants_it() {
    let settings = settings(Speaks {
        h1: true,
        ..Default::default()
    });

    assert!(settings.says_closes_on("1h"));
}

/// **A settings file written before this existed gets his answer**, not the
/// old behaviour — because the old behaviour is the thing he asked to stop.
#[test]
fn a_file_without_the_setting_still_silences_the_one_hour() {
    let text = r#"
weekly = 0.35
daily = 0.46
h4 = 0.55
"#;

    let settings: Thickness = toml::from_str(text).expect("a valid settings file");

    assert!(!settings.says_closes_on("1h"));
    assert!(settings.says_closes_on("4h"));
    assert!(settings.says_closes_on("1d"));
}

/// And typing it in is the only way he will ever change it, so the trip
/// through TOML is the part worth pinning.
#[test]
fn the_setting_can_be_typed_into_the_file() {
    let text = r#"
weekly = 0.35
daily = 0.46
h4 = 0.55

[close_cards]
h1 = true
h4 = false
d1 = false
"#;

    let settings: Thickness = toml::from_str(text).expect("a valid settings file");

    assert!(settings.says_closes_on("1h"));
    assert!(!settings.says_closes_on("4h"));
    assert!(!settings.says_closes_on("1d"));
}

// ── Which timeframes say anything at all ───────────────────────────────────

/// **The 1-hour says NOTHING.** His call, 5 September 2026: *"the 1-hour
/// should not send any notification, no matter what it is."*
///
/// It was silent about closes from 31 August and still spoke when a shape
/// printed. Both are off now, and this is the test that says so — the two
/// settings live in different sections and could drift apart.
#[test]
fn the_one_hour_sends_nothing_at_all() {
    let live = load_thickness(Path::new("../../config/levels.toml"))
        .expect("config/levels.toml should read");

    assert!(!live.says_closes_on("1h"), "no close cards");
    assert!(!live.says_setups_on("1h"), "and no setups either");
}

/// **The 4-hour and the daily still say everything.** Turning the 1-hour off
/// must not quietly turn anything else off with it.
#[test]
fn the_four_hour_and_the_daily_still_speak() {
    let live = load_thickness(Path::new("../../config/levels.toml"))
        .expect("config/levels.toml should read");

    for when in ["4h", "1d"] {
        assert!(live.says_closes_on(when), "{when} closes");
        assert!(live.says_setups_on(when), "{when} setups");
    }
}

/// **A timeframe it has not been taught about is silent.**
///
/// The stored spellings are `1h`, `4h`, `1d`. Anything else — a new timeframe,
/// or the feed's own spelling leaking through — must not start sending cards
/// by default. This project has already paid once for two spellings of one
/// timeframe becoming two keys.
#[test]
fn a_timeframe_it_does_not_know_is_silent() {
    let all_on = Speaks {
        m5: true,
        m15: true,
        m30: true,
        h1: true,
        h4: true,
        d1: true,
    };

    assert!(!all_on.says("1hour"), "the feed's spelling, not ours");
    assert!(
        !all_on.says("5min"),
        "the card's spelling, not the stored one"
    );
    assert!(!all_on.says("1w"), "not watched");
    assert!(!all_on.says(""), "nothing at all");
}

/// **The short timeframes are off until he turns them on**, and each one
/// answers to its own switch — a copy-paste putting `m15` under "30m" would
/// read perfectly well by eye.
#[test]
fn the_short_timeframes_are_off_until_switched_on_one_by_one() {
    assert!(!Speaks::default().says("5m"));
    assert!(!Speaks::default().says("15m"));
    assert!(!Speaks::default().says("30m"));

    let only_15 = Speaks {
        m15: true,
        ..Default::default()
    };
    assert!(only_15.says("15m"));
    assert!(!only_15.says("5m"));
    assert!(!only_15.says("30m"));
}
