//! What the run prints: the settings once, a section per strategy, and the
//! warning at the bottom.

use std::collections::BTreeMap;

use nsc_backtest::book::Money;
use nsc_backtest::ran::{close_calls, if_target};
use nsc_backtest::rules::Rules;
use nsc_backtest::tally::{stats, worst_drawdown};
use nsc_backtest::walk::{Trade, Walked};
use nsc_strategy::setups::Strategy;
use rust_decimal::Decimal;

pub struct Walk {
    pub strategy: Strategy,
    pub symbol: String,
    pub timeframe: String,
    pub live: bool,
    pub span: (Option<String>, Option<String>),
    pub walked: Walked,
}

fn day(stamp: &Option<String>) -> &str {
    stamp.as_deref().and_then(|s| s.get(..10)).unwrap_or("—")
}

pub fn header(trading: &nsc_strategy::trade::Rules, sim: &Rules) {
    println!(
        "\nEVERY STRATEGY: stop past the last swing (+{} normal candle) · target {}R · {}% risk · cost {} normal candle a trade",
        trading.stop_buffer, trading.reward, trading.risk_percent, sim.cost
    );
    println!(
        "Each strategy runs on its own $ account. \"live\" = the bot trades that timeframe today."
    );
}

pub fn print(strategy: Strategy, walks: &[&Walk], trades: &[Trade], money: &Money) {
    let live = if strategy == Strategy::Zone {
        "LIVE"
    } else {
        "simulator only"
    };
    println!(
        "\n━━ {} — {} ({live}) ━━",
        strategy.key().to_uppercase(),
        strategy.spoken()
    );
    println!(
        "{:<9} {:<3} {:<5} {:>6} {:>6} {:>7} {:>8} {:>6} {:>5}  history",
        "pair", "tf", "live", "trades", "win%", "avg R", "total R", "worst", "amb."
    );

    for w in walks {
        let s = stats(&w.walked.trades);
        println!(
            "{:<9} {:<3} {:<5} {:>6} {:>6} {:>7} {:>8} {:>6} {:>5}  {} → {}",
            w.symbol,
            w.timeframe,
            if w.live { "yes" } else { "no" },
            s.trades,
            s.win_rate,
            s.average_r,
            s.total_r,
            s.worst_run,
            s.ambiguous,
            day(&w.span.0),
            day(&w.span.1),
        );
    }

    let all = stats(trades);
    let gain = if money.start > Decimal::ZERO {
        ((money.end - money.start) * Decimal::ONE_HUNDRED / money.start).round_dp(1)
    } else {
        Decimal::ZERO
    };

    println!(
        "ALL       {} trades · {}% won · {} R a trade · worst losing run {}",
        all.trades, all.win_rate, all.average_r, all.worst_run
    );
    println!(
        "MONEY     ${} → ${} ({gain}%) · worst drawdown {}% · {} stopped by the day limit · {} pair already in",
        money.start.round_dp(0),
        money.end.round_dp(0),
        worst_drawdown(money.start, &money.curve),
        money.stopped_for_the_day,
        money.already_in,
    );

    // ── What the trades say about the target and the stop ──
    let targets: Vec<Decimal> = ["1", "1.5", "2", "3"]
        .iter()
        .filter_map(|t| t.parse().ok())
        .collect();
    let line: Vec<String> = if_target(trades, &targets)
        .iter()
        .map(|t| format!("{}R: {}% hit, {} R", t.target, t.reached, t.average_r))
        .collect();
    if !line.is_empty() {
        println!("IF TARGET {}", line.join(" · "));
        let c = close_calls(trades);
        println!(
            "STOP      {}% of winners came within ¼R of the stop · {}% of losers were 1R up first",
            c.winners_nearly_stopped, c.losers_once_ahead
        );
    }

    let mut refused: BTreeMap<&str, usize> = BTreeMap::new();
    for w in walks {
        for (why, n) in &w.walked.refused {
            *refused.entry(why).or_default() += n;
        }
    }
    for (why, n) in refused {
        println!("          {n} setups not taken: {why}");
    }
    if all.ambiguous + all.still_open > 0 {
        println!(
            "          {} ambiguous and {} still open, left out",
            all.ambiguous, all.still_open
        );
    }
    if all.trades < 100 {
        println!("          FEWER THAN 100 TRADES — too few to tell this from luck.");
    }
}

pub fn footer() {
    println!(
        "\nREAD THIS BEFORE TRUSTING ZONE AND WICK: his levels were drawn recently, by someone who could\n\
         see this history. A level where price turned in 2024 looks good in 2024. Treat those two as the\n\
         best case. Fib, double, shoulders and triangle use no hand-drawn levels, so they do not carry\n\
         this bias — their numbers are the fairer test."
    );
}
