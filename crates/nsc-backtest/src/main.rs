//! **Run his rules over saved history and say how they did.**
//!
//! ```text
//!     cargo run -p nsc-backtest              every pair
//!     cargo run -p nsc-backtest -- XAUUSD    one pair
//! ```
//!
//! Needs `data/history/` filled first — `cargo run -p nsc-work-man --bin
//! history`, with TWS running. After that, no broker is needed: the same
//! files give the same answer every time.

mod report;

use std::path::Path;

use anyhow::{Context, Result};
use nsc_backtest::bands::Higher;
use nsc_backtest::walk::{Inputs, walk};
use nsc_backtest::{book, history, rules};
use nsc_core::levels::{Timeframe, load_pair, load_thickness};

/// The zones are sized off these, as the live bot sizes them.
const HIGHER: [(Timeframe, &str, i64); 3] = [
    (Timeframe::Weekly, "weekly", 10_080),
    (Timeframe::Daily, "daily", 1_440),
    (Timeframe::H4, "4-hour", 240),
];

/// `1h` in config → the file's spelling and the candle's length.
fn timeframe(stored: &str) -> Option<(&'static str, i64)> {
    match stored {
        "5m" => Some(("5-minute", 5)),
        "15m" => Some(("15-minute", 15)),
        "30m" => Some(("30-minute", 30)),
        "1h" => Some(("1-hour", 60)),
        "4h" => Some(("4-hour", 240)),
        "1d" => Some(("daily", 1_440)),
        _ => None,
    }
}

/// Drops every candle from `from` on. Stamps are `YYYY-MM-DD HH:MM:SS`, so
/// comparing the text compares the time.
fn before(mut bars: Vec<nsc_core::candle::Bar>, from: Option<&str>) -> Vec<nsc_core::candle::Bar> {
    if let Some(from) = from {
        bars.retain(|b| b.datetime.as_str() < from);
    }
    bars
}

fn file(plain: &str, spoken: &str) -> String {
    format!("data/history/{plain}-{spoken}.csv")
}

fn main() -> Result<()> {
    let only = std::env::args().nth(1);

    let sim = rules::load(Path::new("config/backtest.toml"))?;
    let trading = nsc_strategy::trade::load(Path::new("config/trading.toml"))?;
    let strength = nsc_ta::swing::load(Path::new("config/swings.toml"))?.strength;
    let strategy = nsc_strategy::load(Path::new("config/strategy.toml"))?;
    let patterns = nsc_ta::pattern::load(Path::new("config/patterns.toml"))?;
    let thickness = load_thickness(Path::new("config/levels.toml"))?;
    let candles = nsc_ta::candle::load(Path::new("config/candles.toml"))?;
    let setups = nsc_strategy::setups::load(Path::new("config/setups.toml"))?;
    let tested = setups.tested()?;

    let mut names: Vec<_> = std::fs::read_dir("config/pairs")
        .context("could not read config/pairs")?
        .filter_map(|e| e.ok()?.path().file_stem()?.to_str().map(String::from))
        .collect();
    names.sort();

    let mut walks = Vec::new();

    for name in names {
        if only
            .as_ref()
            .is_some_and(|o| !o.eq_ignore_ascii_case(&name))
        {
            continue;
        }
        let pair = load_pair(Path::new(&format!("config/pairs/{name}.toml")))?;

        let mut highers = Vec::new();
        for (tf, spoken, minutes) in HIGHER {
            if let Ok(bars) = history::read(Path::new(&file(&name, spoken))) {
                let bars = before(bars, sim.hold_back_from.as_deref());
                highers.push(Higher::new(tf, bars, minutes)?);
            }
        }

        for stored in &sim.timeframes {
            let Some((spoken, minutes)) = timeframe(stored) else {
                eprintln!(
                    "config/backtest.toml: '{stored}' is not 5m, 15m, 30m, 1h, 4h or 1d — skipped"
                );
                continue;
            };
            let path = file(&name, spoken);
            let Ok(bars) = history::read(Path::new(&path)) else {
                println!(
                    "  {} {stored}: no {path} — run --bin history first",
                    pair.symbol
                );
                continue;
            };
            let bars = before(bars, sim.hold_back_from.as_deref());
            if bars.len() <= sim.warmup {
                println!(
                    "  {} {stored}: nothing before {} once the newest months are held back",
                    pair.symbol,
                    sim.hold_back_from.as_deref().unwrap_or("-")
                );
                continue;
            }

            for &strategy_name in &tested {
                let inputs = Inputs {
                    strategy_name,
                    candles: &candles,
                    setups: &setups,
                    pair: &pair,
                    timeframe: stored,
                    minutes,
                    bars: &bars,
                    highers: &highers,
                    thickness,
                    patterns: &patterns,
                    strategy: &strategy,
                    trading: &trading,
                    strength,
                    sim: &sim,
                };
                let walked = walk(&inputs)?;
                let span = (
                    bars.first().map(|b| b.datetime.clone()),
                    bars.last().map(|b| b.datetime.clone()),
                );
                walks.push(report::Walk {
                    strategy: strategy_name,
                    symbol: pair.symbol.clone(),
                    timeframe: stored.clone(),
                    live: thickness.says_setups_on(stored),
                    span,
                    walked,
                });
            }
        }
    }

    report::header(&trading, &sim);

    // **Each strategy on its own account.** Combining them is a later
    // decision; for now each one is measured as if it were the only one.
    for strategy in &tested {
        let mine: Vec<&report::Walk> = walks.iter().filter(|w| w.strategy == *strategy).collect();
        let trades: Vec<_> = mine
            .iter()
            .flat_map(|w| w.walked.trades.iter().cloned())
            .collect();
        let money = book::run(&trades, &trading);
        report::print(*strategy, &mine, &trades, &money);
    }

    report::footer();
    Ok(())
}
