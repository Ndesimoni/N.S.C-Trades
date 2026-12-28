//! The walk: look, plan, follow, repeat.

use std::collections::BTreeMap;

use nsc_core::candle::{Bar, normal_candle};
use nsc_core::levels::{Pair, Thickness};
use nsc_strategy::setups::{self, Context, Strategy, find};
use nsc_strategy::trade::{self, Side, plan};
use nsc_ta::{candle, pattern, swing};
use rust_decimal::Decimal;

use super::{Ended, Trade, excursion, follow};
use crate::bands::{Higher, as_of, closing_times};
use crate::guards::{BacktestError, ends_at, follows_after};
use crate::rules::Rules;

const NORMAL_OVER: usize = 14;

/// How many candles past the entry to keep measuring how far price ran in
/// his favour. A trade still not stopped out after this has said its piece.
const LOOK_PAST: usize = 500;

/// Everything one walk needs, handed in.
pub struct Inputs<'a> {
    pub pair: &'a Pair,
    pub timeframe: &'a str,
    pub minutes: i64,
    pub bars: &'a [Bar],
    pub highers: &'a [Higher],
    pub thickness: Thickness,
    pub strategy_name: Strategy,
    pub patterns: &'a pattern::Rules,
    pub candles: &'a candle::Rules,
    pub setups: &'a setups::Rules,
    pub strategy: &'a nsc_strategy::Rules,
    pub trading: &'a trade::Rules,
    pub strength: usize,
    pub sim: &'a Rules,
}

/// The trades, and every setup that did not become one, counted by reason.
#[derive(Debug, Default)]
pub struct Walked {
    pub trades: Vec<Trade>,
    pub refused: BTreeMap<String, usize>,
}

pub fn walk(i: &Inputs) -> Result<Walked, BacktestError> {
    let bars = i.bars;
    let closes = closing_times(bars, i.minutes)?;

    // Found once over the whole file. That is safe because every swing says
    // which candle it became known on, and `plan` only uses ones known by
    // the candle being judged.
    let swings = swing::find(bars, i.strength);

    let mut out = Walked::default();
    let mut busy_until = 0usize;

    for at in i.sim.warmup.max(1)..bars.len() {
        // One trade at a time on this pair, as live.
        if at <= busy_until && !out.trades.is_empty() {
            continue;
        }

        let from = (at + 1).saturating_sub(i.sim.window);
        let window: Vec<&Bar> = bars[from..=at].iter().collect();
        ends_at(&window[window.len() - 1].datetime, &bars[at].datetime)?;

        let Some(normal) = normal_candle(&window, NORMAL_OVER) else {
            continue;
        };
        let bands = as_of(i.pair, i.thickness, i.highers, closes[at])?;

        // **Cut at `at`.** The strategy is handed nothing after this candle.
        let context = Context {
            bars: &bars[..=at],
            window: &window,
            swings: &swings,
            normal,
            bands: &bands,
            patterns: i.patterns,
            candles: i.candles,
            zone: i.strategy,
            setups: i.setups,
        };
        let Some(setup) = find(i.strategy_name, &context) else {
            continue;
        };

        let side = if setup.up { Side::Buy } else { Side::Sell };
        let planned = match plan(side, bars[at].close, &swings, at, normal, i.trading) {
            Ok(p) => p,
            Err(why) => {
                // Grouped by KIND — "too far" carries its distance, and a
                // line per distance is a list nobody reads.
                let kind = match why {
                    trade::NoTrade::StopTooFar { .. } => format!(
                        "the stop would be over {} normal candles away",
                        i.trading.max_stop
                    ),
                    other => other.to_string(),
                };
                *out.refused.entry(kind).or_default() += 1;
                continue;
            }
        };

        follows_after(at, at + 1)?;
        let (exit, ended) = follow(bars, at + 1, &planned);
        let ran = excursion(bars, at + 1, exit, &planned, LOOK_PAST);

        let gross_r = match ended {
            Ended::Target => i.trading.reward,
            Ended::Stop => -Decimal::ONE,
            Ended::Ambiguous | Ended::StillOpen => Decimal::ZERO,
        };
        let cost_r = (i.sim.cost * normal)
            .checked_div(planned.risk())
            .unwrap_or_default();

        out.trades.push(Trade {
            strategy: i.strategy_name,
            symbol: i.pair.symbol.clone(),
            timeframe: i.timeframe.into(),
            side,
            opened: closes[at],
            closed: closes[exit],
            ended,
            gross_r,
            cost_r,
            ran,
        });
        busy_until = exit;
    }

    Ok(out)
}
