//! Asking one strategy about one candle.

use nsc_core::candle::Bar;
use nsc_core::levels::Band;
use nsc_ta::chart::{self, Fit};
use nsc_ta::swing::{Swing, trend};
use nsc_ta::{candle, fib, pattern, turn};
use rust_decimal::Decimal;

use super::{Rules, Strategy};
use crate::{Standing, look, traded};

/// Everything a strategy may look at, as of candle `now`. **Nothing after
/// `now` is in here** — `bars` is cut at it by the caller.
pub struct Context<'a> {
    /// Oldest first, ending AT `now`.
    pub bars: &'a [Bar],
    /// The last few hundred of `bars`, as the live bot hands `look`.
    pub window: &'a [&'a Bar],
    pub swings: &'a [Swing],
    pub normal: Decimal,
    pub bands: &'a [Band],
    pub patterns: &'a pattern::Rules,
    pub candles: &'a candle::Rules,
    pub zone: &'a crate::Rules,
    pub setups: &'a Rules,
}

/// A strategy said yes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setup {
    pub strategy: Strategy,
    pub up: bool,
    /// One sentence: what it saw.
    pub why: String,
}

pub fn find(strategy: Strategy, c: &Context) -> Option<Setup> {
    let now = c.bars.len().checked_sub(1)?;
    let bar = &c.bars[now];
    let say = |up: bool, why: String| Some(Setup { strategy, up, why });

    // The trend BEFORE this candle — it must not vote on its own trend.
    let before = trend(&c.bars[..now], c.swings);

    match strategy {
        Strategy::Zone => {
            let signal = look(c.window, c.bands, c.normal, c.patterns, c.zone).ok()?;
            if !matches!(signal.standing, Standing::Inside { .. }) {
                return None;
            }
            say(
                signal.shape.up(),
                format!("{:?} inside a zone", signal.shape),
            )
        }

        Strategy::Wick => {
            let t = turn::turning(bar, c.normal, c.candles, before)?;
            let wick = if t.up() { bar.low } else { bar.high };
            c.bands.iter().any(|b| b.holds(wick)).then_some(())?;
            say(t.up(), format!("{} with its wick in a zone", t.spoken()))
        }

        Strategy::Fib => {
            let leg = fib::leg(c.swings, now, before)?;
            let ratio = leg.touched(bar, &c.setups.fib.ratios, c.setups.fib.touch * c.normal)?;
            let shape = shape_going(c, leg.up)?;
            say(
                leg.up,
                format!(
                    "pullback to {}% with a {shape}",
                    (ratio * Decimal::ONE_HUNDRED).normalize()
                ),
            )
        }

        Strategy::Double | Strategy::Shoulders | Strategy::Triangle => {
            let fit = Fit {
                equal: c.setups.chart.equal * c.normal,
                within: c.setups.chart.within,
            };
            let read = match strategy {
                Strategy::Double => chart::double,
                Strategy::Shoulders => chart::shoulders,
                _ => chart::triangle,
            };
            let broke = read(c.bars, c.swings, now, fit)?;
            say(
                broke.up,
                format!(
                    "{} broke {}",
                    broke.chart.spoken(),
                    if broke.up { "up" } else { "down" }
                ),
            )
        }
    }
}

/// A candle shape on `now` pointing `up` (or down): one of his four, or a
/// hammer-family turn. BabyPips' Fib entry wants the candle to confirm it.
fn shape_going(c: &Context, up: bool) -> Option<String> {
    if let Some(found) = pattern::ending_at(c.window, c.normal, c.patterns).and_then(traded)
        && found.up() == up
    {
        return Some(format!("{found:?}"));
    }

    let before = trend(&c.bars[..c.bars.len() - 1], c.swings);
    let t = turn::turning(c.bars.last()?, c.normal, c.candles, before)?;
    (t.up() == up).then(|| t.spoken().to_string())
}
