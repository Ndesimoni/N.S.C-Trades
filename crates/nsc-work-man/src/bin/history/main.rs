//! Pull years of candles once, and keep them on disk.
//!
//! ```text
//!     cargo run -p nsc-work-man --bin history
//!     cargo run -p nsc-work-man --bin history -- XAU/USD 4h
//! ```
//!
//! **TWS or IB Gateway has to be running.**
//!
//! **Fetched once, read many times.** Working on a detector means running it
//! over the same three years fifty times, and asking IBKR fifty times for
//! candles that have not changed is both slow and rude — sixty requests in ten
//! minutes is the limit, and it paces rather than refusing when you go over.
//!
//! **This is not the Postgres backfill.** That is designed in
//! `docs/worksheets/database.md` and does not exist. This is a file per pair
//! and timeframe, so a detector can be worked on before the database lands.

mod long;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use nsc_core::levels;
use nsc_data::source::{Interval, MarketDataSource};
use nsc_data::sources::ibkr::IbkrConnection;
use nsc_work_man::places::PAIRS;
use nsc_work_man::retry::keep_trying;

/// Where the files go.
pub const HISTORY: &str = "data/history";

/// **Every timeframe he draws on.**
///
/// It was the 1-hour and the 4-hour only, which was right while the record
/// existed to work on detectors. It is not enough for a TRENDLINE: he anchors
/// one to a candle's high or low on the chart he drew it on, and the bot has
/// to look that candle up. No weekly candles means no weekly trendline can
/// snap to anything.
///
/// **The 5, 15 and 30 minute joined on 27 December 2026.** Pulled every
/// time, whether or not they are switched on live — the simulator needs
/// their history to say whether switching them on is worth it.
const PULL: [Interval; 7] = [
    Interval::Min5,
    Interval::Min15,
    Interval::Min30,
    Interval::H1,
    Interval::H4,
    Interval::Day,
    Interval::Week,
];

/// **How long to wait between requests.**
///
/// IBKR paces at sixty requests in ten minutes — one every ten seconds — and
/// **it paces by NOT ANSWERING**, not by refusing. There is no error to read;
/// the request simply sits there until the timeout gives up on it.
///
/// This binary's own module doc has said so since it was written, and the code
/// asked as fast as it could anyway. On 7 September 2026 that meant most pairs
/// timing out while a couple got through, differently on every run — which
/// reads exactly like a flaky connection and is nothing of the kind.
///
/// Twelve seconds, a little over the limit, because the cost of being slightly
/// too polite is a download that takes three minutes instead of two.
const BETWEEN: std::time::Duration = std::time::Duration::from_secs(12);

/// How many to ask for, **by timeframe**.
///
/// **More than needed, deliberately.** IBKR serves what it has and stops, so
/// asking for too many costs nothing and asking for too few silently gives a
/// shorter history than the one you thought you had. Measured on 27 August:
/// 20,000 asked on the 1-hour returned 28,865 going back to April 2023.
///
/// **But not the same number for every timeframe**, and that is the point of
/// the match. `span` turns a COUNT into a stretch of time, so 30,000 weekly
/// candles asks IBKR for five hundred and seventy-six years — and it answers
/// *"durations longer than 52 weeks must be made in years"* or simply refuses.
/// The counts below are each about twenty years of that timeframe.
fn ask_for(interval: Interval) -> usize {
    match interval {
        Interval::Week => 1_000,
        Interval::Day => 5_000,

        // **Less for the short ones, and NOT MEASURED YET.** IBKR keeps far
        // less fine-grained history, and a request reaching past what it
        // keeps can be refused outright rather than cut short. These are
        // roughly two weeks, three months and seven months — check what comes
        // back the first time they run, and raise them if IBKR allows.
        Interval::Min5 => 5_000,
        Interval::Min15 => 10_000,
        Interval::Min30 => 10_000,

        _ => 30_000,
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    nsc_work_man::secrets::load();

    // **Either argument on its own, in either order.** A pair name and a
    // timeframe cannot be confused for each other, so there is no reason to
    // make him type an empty string to skip one — which silently matched no
    // pair at all and downloaded nothing, on 7 September 2026.
    let (mut only, mut only_interval) = (None, None);

    for arg in std::env::args().skip(1) {
        if PULL.iter().any(|i| i.spoken().eq_ignore_ascii_case(&arg)) {
            only_interval = Some(arg);
        } else {
            only = Some(arg);
        }
    }

    let ibkr = IbkrConnection::connect().await?;
    let folder = Path::new(PAIRS);

    std::fs::create_dir_all(HISTORY).context("could not make data/history")?;

    for name in levels::known(folder) {
        let Ok(pair) = levels::load_pair(&folder.join(format!("{name}.toml"))) else {
            continue;
        };

        if let Some(wanted) = &only
            && !pair.symbol.eq_ignore_ascii_case(wanted)
            && !name.eq_ignore_ascii_case(wanted)
        {
            continue;
        }

        for interval in PULL {
            if let Some(wanted) = &only_interval
                && !interval.spoken().eq_ignore_ascii_case(wanted)
            {
                continue;
            }

            if let Err(trouble) = one(&ibkr, &pair.symbol, interval).await {
                eprintln!("{} {}: {trouble:#}", pair.symbol, interval.spoken());
            }

            // **Every request, not only the ones that worked.** A request that
            // went unanswered still counted against the limit — pacing is
            // about what was ASKED, not what came back.
            tokio::time::sleep(BETWEEN).await;
        }
    }

    Ok(())
}

/// One pair, one timeframe, written to its own file.
async fn one(ibkr: &IbkrConnection, symbol: &str, interval: Interval) -> Result<()> {
    // **The 1-hour and 4-hour go their own way** — see long.rs.
    let bars = if matches!(interval, Interval::H1 | Interval::H4) {
        long::fetch(ibkr, symbol, interval, BETWEEN).await?
    } else {
        let mut bars = keep_trying(3, || ibkr.candles(symbol, interval, ask_for(interval)))
            .await
            .context("could not fetch")?;

        // Newest first from the feed. Oldest first is how everything reads,
        // and it is how a file wants to be written.
        bars.reverse();
        bars
    };

    let path = file_for(symbol, interval);

    // **Written as text, one candle a line.** Not because a format was needed
    // but because this file gets looked at by eye when a detector says
    // something surprising, and a binary one cannot be.
    let mut out = String::with_capacity(bars.len() * 64);
    out.push_str("opened_at,open,high,low,close\n");

    for bar in &bars {
        out.push_str(&format!(
            "{},{},{},{},{}\n",
            bar.datetime, bar.open, bar.high, bar.low, bar.close
        ));
    }

    std::fs::write(&path, out).with_context(|| format!("could not write {}", path.display()))?;

    let first = bars.first().map_or("—", |bar| bar.datetime.as_str());
    let last = bars.last().map_or("—", |bar| bar.datetime.as_str());

    println!(
        "  {:9} {:6} {:>7} candles   {}  ->  {}",
        symbol,
        interval.spoken(),
        bars.len(),
        first,
        last
    );

    Ok(())
}

/// `data/history/XAUUSD-4h.csv`
pub fn file_for(symbol: &str, interval: Interval) -> PathBuf {
    let plain: String = symbol.chars().filter(char::is_ascii_alphanumeric).collect();

    PathBuf::from(HISTORY).join(format!("{plain}-{}.csv", interval.spoken()))
}
