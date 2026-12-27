//! The trading settings, out of `config/trading.toml`.
//!
//! **Checked when read.** A risk of 30% where 3.0 was meant, or a reward of
//! zero, is refused at start with the reason — not discovered on the first
//! trade.

use std::path::Path;

use rust_decimal::Decimal;
use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Rules {
    pub auto: bool,
    pub capital: Decimal,
    pub risk_percent: Decimal,
    pub max_risk_percent: Decimal,
    pub reward: Decimal,
    pub stop_buffer: Decimal,
    pub min_stop: Decimal,
    pub max_stop: Decimal,
    pub daily_loss_percent: Decimal,
    pub one_per_pair: bool,
}

#[derive(Debug, Error)]
pub enum RulesError {
    #[error("could not read {path}: {detail}")]
    CannotRead { path: String, detail: String },

    #[error("{path} is not trading settings: {detail}")]
    NotRules { path: String, detail: String },

    #[error("{0}")]
    OutOfRange(String),
}

impl Rules {
    /// Every setting in a range that makes sense. Also used by `/risk`, so
    /// the command and the file refuse the same things.
    pub fn check(&self) -> Result<(), RulesError> {
        let zero = Decimal::ZERO;
        let bad = |why: &str| Err(RulesError::OutOfRange(why.into()));

        if self.risk_percent <= zero || self.risk_percent > self.max_risk_percent {
            return bad("risk_percent must be above 0 and no more than max_risk_percent");
        }
        if self.max_risk_percent > Decimal::TEN {
            return bad("max_risk_percent above 10 is not a risk limit");
        }
        if self.reward <= zero {
            return bad("reward must be above 0");
        }
        if self.stop_buffer < zero || self.min_stop <= zero || self.max_stop < self.min_stop {
            return bad("stop_buffer >= 0, min_stop > 0, and max_stop >= min_stop");
        }
        if self.daily_loss_percent <= zero || self.capital <= zero {
            return bad("daily_loss_percent and capital must be above 0");
        }
        Ok(())
    }
}

pub fn load(path: &Path) -> Result<Rules, RulesError> {
    let text = std::fs::read_to_string(path).map_err(|trouble| RulesError::CannotRead {
        path: path.display().to_string(),
        detail: trouble.to_string(),
    })?;

    let rules: Rules = toml::from_str(&text).map_err(|trouble| RulesError::NotRules {
        path: path.display().to_string(),
        detail: trouble.to_string(),
    })?;

    rules.check()?;
    Ok(rules)
}
