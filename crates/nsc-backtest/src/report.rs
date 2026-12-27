//! What the run prints. Plain words, one table, the warning at the bottom.

use std::collections::BTreeMap;

use nsc_backtest::book::Money;
use nsc_backtest::tally::{stats, worst_drawdown};
use nsc_backtest::walk::{Trade, Walked};
use rust_decimal::Decimal;

pub struct Walk {
    pub symbol: String,
    pub timeframe: String,
    pub live: bool,
    pub span: (Option<String>, Option<String>),
    pub walked: Walked,
}

pub fn print(
    walks: &[Walk],
    trades: &[Trade],
    money: &Money,
    trading: &nsc_strategy::trade::Rules,
    sim: &nsc_backtest::rules::Rules,
) {
    println!("\nSTRATEGY: one of his four shapes, inside one of his zones");
    println!(
        "Stop past the last swing (+{} normal candle) · target {}R · {}% risk · cost {} normal candle a trade\n",
        trading.stop_buffer, trading.reward, trading.risk_percent, sim.cost
    );
    println!(
        "{:<9} {:<3} {:<5} {:>6} {:>6} {:>8} {:>8} {:>6} {:>5}  history",
        "pair", "tf", "live", "trades", "win%", "avg R", "total R", "worst", "amb."
    );

    for w in walks {
        let s = stats(&w.walked.trades);
        let from = w.span.0.as_deref().unwrap_or("—").get(..10).unwrap_or("—");
        let to = w.span.1.as_deref().unwrap_or("—").get(..10).unwrap_or("—");
        println!(
            "{:<9} {:<3} {:<5} {:>6} {:>6} {:>8} {:>8} {:>6} {:>5}  {from} → {to}",
            w.symbol,
            w.timeframe,
            if w.live { "yes" } else { "no" },
            s.trades,
            s.win_rate,
            s.average_r,
            s.total_r,
            s.worst_run,
            s.ambiguous
        );
    }

    let all = stats(trades);
    println!(
        "\nALL       {} trades · {}% won · {} R a trade · {} R total · worst losing run {}",
        all.trades, all.win_rate, all.average_r, all.total_r, all.worst_run
    );

    let gain = if money.start > Decimal::ZERO {
        ((money.end - money.start) * Decimal::ONE_HUNDRED / money.start).round_dp(1)
    } else {
        Decimal::ZERO
    };
    println!(
        "MONEY     ${} → ${} ({gain}%) · worst drawdown {}% · {} stopped by the day limit · {} skipped, pair already in a trade",
        money.start.round_dp(0),
        money.end.round_dp(0),
        worst_drawdown(money.start, &money.curve),
        money.stopped_for_the_day,
        money.already_in
    );
    println!(
        "          {} ambiguous (stop and target in one candle) and {} still open are left out.",
        all.ambiguous, all.still_open
    );

    let mut refused: BTreeMap<&str, usize> = BTreeMap::new();
    for w in walks {
        for (why, n) in &w.walked.refused {
            *refused.entry(why).or_default() += n;
        }
    }
    if !refused.is_empty() {
        println!("\nSETUPS NOT TAKEN");
        for (why, n) in refused {
            println!("  {n:>5}  {why}");
        }
    }

    if all.trades < 100 {
        println!("\nFEWER THAN 100 TRADES. That is too few to tell a strategy from luck.");
    }
    println!(
        "\nREAD THIS BEFORE TRUSTING IT: his levels were drawn recently, by someone who could see\n\
         this history. A level drawn where price turned in 2024 will look good in 2024. Treat this as\n\
         the best case. The real test is forward — live, or on candles after the levels were drawn."
    );
}
