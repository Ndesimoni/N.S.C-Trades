//! What the desk holds while the bot runs.
//!
//! **One copy for the whole bot**, because two parts need it: the inbox
//! changes it when he types /auto or /risk, and the watcher reads it when a
//! setup prints. A lock rather than a message, because both only ever need
//! the latest value and hold it for a moment.

use chrono::NaiveDate;
use nsc_strategy::trade::Rules;
use rust_decimal::Decimal;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone)]
pub struct Desk {
    pub rules: Rules,
    pub strength: usize,
    pub auto: bool,
    pub risk: Decimal,

    /// The day `opening` was taken on, in UTC.
    pub day: Option<NaiveDate>,

    /// The balance the first time a trade was considered today. Today's
    /// loss is this minus the balance now — open trades included, so a day
    /// with three trades underwater counts as a day that is losing.
    pub opening: Decimal,
}

static DESK: OnceLock<Mutex<Desk>> = OnceLock::new();

/// Reads the settings and starts the desk, once, at startup.
///
/// **Said out loud either way.** A desk that did not start means /auto on
/// answers "not set up" — never that it silently trades on defaults.
pub fn open() {
    let read = || -> anyhow::Result<(Rules, usize)> {
        let rules = nsc_strategy::trade::load(Path::new(crate::places::TRADING))?;
        let swings = nsc_ta::swing::load(Path::new(crate::places::SWINGS))?;
        Ok((rules, swings.strength))
    };

    match read() {
        Ok((rules, strength)) => {
            start(rules, strength);
            println!(
                "Trading desk ready — auto OFF, risk {}%, target {}R. /auto on to trade.",
                rules.risk_percent, rules.reward
            );
        }
        Err(trouble) => eprintln!("No trading: {trouble:#}. Fix the config and restart."),
    }
}

/// **Auto off, whatever the file says** — see mod.rs.
pub fn start(rules: Rules, strength: usize) {
    let desk = Desk {
        rules,
        strength,
        auto: false,
        risk: rules.risk_percent,
        day: None,
        opening: Decimal::ZERO,
    };

    let _ = DESK.set(Mutex::new(desk));
}

/// Runs `f` on the desk. `None` when the desk was never started, which
/// means trading is not set up — and so nothing trades.
pub fn with<R>(f: impl FnOnce(&mut Desk) -> R) -> Option<R> {
    let lock = DESK.get()?;
    let mut desk = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    Some(f(&mut desk))
}
