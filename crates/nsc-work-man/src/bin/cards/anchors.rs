//! **A chart he can pick two trendline points from.**
//!
//! Letters above the highs, numbers below the lows. Drawn from the saved
//! candles, so it needs no feed — which is the point of previewing it this
//! way, because the picking has to be judged by eye before anything is stored.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use nsc_core::candle::Bar;
use nsc_core::levels::{Band, Pair};
use nsc_ta::anchor;
use nsc_work_man::card;
use nsc_work_man::places::{OWNER, PREVIEW};
use nsc_work_man::telegram;
use rust_decimal::Decimal;
use std::str::FromStr;

/// Which pair to draw when he does not name one.
///
/// **One he actually watches.** It was AUD/USD, which came off his list on
/// 6 September — so the sample was of a chart he no longer looks at.
const BY_DEFAULT: &str = "XAUUSD";

/// How many of each to offer.
///
/// **Six and six.** More than that and the buttons stop fitting his phone;
/// fewer and the peak he wants is often not among them.
///
/// **How many actually appear depends on the chart**, which is his point: a
/// quiet stretch holds three peaks and offers three. This is a ceiling, not a
/// quota.
const OFFER: usize = 6;

/// How far apart two of them must be, in candles.
///
/// **How far either side a candle must be the highest to count as a peak.**
///
/// Eight on a 4-hour chart is a little over a day each way. Wider and the
/// rising troughs of a staircase stop qualifying — which is exactly the fault
/// he found, where every offered low came from one dip at the left.
const APART: usize = 8;

pub async fn show(client: &reqwest::Client, wanted: Option<&str>) -> Result<()> {
    let stem = wanted.unwrap_or(BY_DEFAULT).replace('/', "").to_uppercase();
    let (all, spoken) = saved(&stem)?;
    let recent: Vec<&Bar> = all.iter().rev().take(200).rev().collect();

    let mut found = anchor::highs(&recent, OFFER, APART);
    found.extend(anchor::lows(&recent, OFFER, APART));

    let symbol = nsc_core::levels::with_slash(&stem);

    let pair = Pair {
        digits: nsc_core::levels::digits_for(&stem),
        symbol,
        nightly_break_minutes: 0,
        approach_share: None,
        levels: Vec::new(),
    };

    let out = PathBuf::from(PREVIEW).join(format!("anchors-{stem}.png"));

    let picture = card::render_marked(
        "chart.html",
        &recent,
        &[] as &[Band],
        &pair.symbol,
        if spoken == "4-hour" { "4h" } else { "1h" },
        pair.digits,
        card::Mark::picking(&found),
        &out,
    )?;

    let words = format!(
        "Pick two points for a trendline on <b>{}</b>, the {spoken} chart.",
        pair.symbol,
    );

    telegram::send_to(client, &OWNER.to_string(), &[picture.as_path()], &words).await?;

    println!("  {} anchors offered", found.len());
    Ok(())
}

/// The saved candles, oldest first, **and which timeframe they turned out to
/// be**.
///
/// **The 4-hour if there is one, the 1-hour otherwise.** Gold has no 4-hour
/// file — it has never been downloaded — and refusing to draw a sample over a
/// missing CSV would be refusing to answer the question he asked.
fn saved(stem: &str) -> Result<(Vec<Bar>, &'static str)> {
    let (file, spoken) = ["4-hour", "1-hour"]
        .iter()
        .map(|which| (format!("data/history/{stem}-{which}.csv"), *which))
        .find(|(file, _)| Path::new(file).exists())
        .with_context(|| format!("no saved candles for {stem} — run --bin history"))?;

    let text = std::fs::read_to_string(Path::new(&file))
        .with_context(|| format!("could not read {file}"))?;
    let mut out = Vec::new();

    for line in text.lines().skip(1) {
        let bits: Vec<&str> = line.split(',').collect();

        if bits.len() < 5 {
            continue;
        }

        let n = |at: usize| Decimal::from_str(bits[at]).unwrap_or_default();

        out.push(Bar {
            datetime: bits[0].to_string(),
            open: n(1),
            high: n(2),
            low: n(3),
            close: n(4),
        });
    }

    Ok((out, spoken))
}
