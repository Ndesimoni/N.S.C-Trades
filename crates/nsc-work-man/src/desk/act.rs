//! One signal into one trade — or the reason it is not one, said out loud.

use anyhow::{Context, Result, anyhow};
use chrono::Utc;
use nsc_core::candle::Bar;
use nsc_data::source::{Interval, MarketDataSource};
use nsc_data::sources::ibkr::{Bracket, IbkrConnection, step_for};
use nsc_strategy::trade::{Book, Side, may_open, plan, size};
use nsc_ta::swing;
use rust_decimal::Decimal;

use super::state::with;
use crate::telegram;

/// Called after a setup card is sent. Does nothing unless auto is on.
///
/// `history` is oldest first and ENDS at the candle that made the signal.
/// The entry is that candle's close; the order itself goes in at market.
pub async fn on_signal(
    ibkr: &IbkrConnection,
    client: &reqwest::Client,
    symbol: &str,
    up: bool,
    history: &[&Bar],
    normal: Decimal,
) {
    let Some(desk) = with(|d| d.clone()) else {
        return;
    };
    if !desk.auto {
        return;
    }

    let words = match trade(ibkr, symbol, up, history, normal, &desk).await {
        Ok(done) => done,
        Err(why) => format!("<b>{symbol}</b> · not traded: {why:#}"),
    };

    println!("TRADE — {words}");
    let owner = crate::places::OWNER.to_string();
    if let Err(trouble) = telegram::send_words(client, &owner, &words).await {
        eprintln!("Could not tell him about the trade: {trouble}");
    }
}

async fn trade(
    ibkr: &IbkrConnection,
    symbol: &str,
    up: bool,
    history: &[&Bar],
    normal: Decimal,
    desk: &super::state::Desk,
) -> Result<String> {
    let bars: Vec<Bar> = history.iter().map(|b| (*b).clone()).collect();
    let last = bars.last().context("no candles")?;
    let side = if up { Side::Buy } else { Side::Sell };

    let swings = swing::find(&bars, desk.strength);
    let planned = plan(
        side,
        last.close,
        &swings,
        bars.len() - 1,
        normal,
        &desk.rules,
    )?;

    // ── Today, from the broker ──
    let balance = ibkr.balance().await?;
    let today = Utc::now().date_naive();
    let opening = with(|d| {
        if d.day != Some(today) {
            d.day = Some(today);
            d.opening = balance;
        }
        d.opening
    })
    .unwrap_or(balance);

    let book = Book {
        balance_at_open: opening,
        lost_today: (opening - balance).max(Decimal::ZERO),
        open: ibkr.held().await?.into_iter().map(|h| h.symbol).collect(),
    };

    if let Err(why) = may_open(symbol, &book, &desk.rules) {
        if why == nsc_strategy::trade::NoTrade::DailyLimit {
            with(|d| d.auto = false);
            return Err(anyhow!("{why}. Auto is now OFF — /auto on to start again"));
        }
        return Err(why.into());
    }

    let rate = quote_in_account(ibkr, symbol, last.close).await?;
    let units = size(&planned, balance, desk.risk, rate, step_for(symbol))?;

    let id = ibkr
        .place(&Bracket {
            symbol: symbol.into(),
            buy: up,
            units,
            stop: planned.stop,
            target: planned.target,
        })
        .await?;

    let at_risk = (balance * desk.risk / Decimal::ONE_HUNDRED).round_dp(2);
    Ok(format!(
        "<b>{} {symbol}</b> · {units} units at market (order {id})\n\
         stop {} · target {} · risking ${at_risk} ({}%)",
        if up { "BOUGHT" } else { "SOLD" },
        planned.stop.round_dp(5),
        planned.target.round_dp(5),
        desk.risk,
    ))
}

/// What one unit of the pair's QUOTE currency is worth in dollars.
///
/// **Assumes a US-dollar account.** XAU/USD and GBP/USD: 1. USD/CAD: one
/// over the price itself. CAD/CHF: one over the latest USD/CHF close,
/// fetched now. Refused rather than guessed when that will not come — a
/// wrong rate is a wrong size, and a wrong size is a risk he never chose.
async fn quote_in_account(ibkr: &IbkrConnection, symbol: &str, price: Decimal) -> Result<Decimal> {
    let (base, quote) = symbol.split_once('/').context("pair has no slash")?;

    if quote == "USD" {
        return Ok(Decimal::ONE);
    }
    if base == "USD" {
        return Decimal::ONE.checked_div(price).context("price is zero");
    }

    let cross = format!("USD/{quote}");
    let bars = ibkr
        .candles(&cross, Interval::H1, 2)
        .await
        .context("could not fetch the exchange rate")?;
    let close = bars.first().context("no exchange rate came back")?.close;
    Decimal::ONE
        .checked_div(close)
        .context("exchange rate is zero")
}
