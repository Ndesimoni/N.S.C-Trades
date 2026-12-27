//! config/setups.toml.

use std::path::Path;

use rust_decimal::Decimal;
use serde::Deserialize;
use thiserror::Error;

use super::Strategy;

#[derive(Debug, Clone, Deserialize)]
pub struct Rules {
    pub test: Vec<String>,
    pub fib: Fib,
    pub chart: Chart,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Fib {
    pub ratios: Vec<Decimal>,
    /// In normal candles.
    pub touch: Decimal,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Chart {
    /// In normal candles.
    pub equal: Decimal,
    pub within: usize,
}

#[derive(Debug, Error)]
pub enum RulesError {
    #[error("could not read {path}: {detail}")]
    CannotRead { path: String, detail: String },

    #[error("{path} is not strategy settings: {detail}")]
    NotRules { path: String, detail: String },

    #[error("config/setups.toml: '{0}' is not one of zone, wick, fib, double, shoulders, triangle")]
    Unknown(String),
}

impl Rules {
    /// The strategies to test, refusing a misspelt one rather than quietly
    /// testing five when he asked for six.
    pub fn tested(&self) -> Result<Vec<Strategy>, RulesError> {
        self.test
            .iter()
            .map(|k| Strategy::from_key(k).ok_or_else(|| RulesError::Unknown(k.clone())))
            .collect()
    }
}

pub fn load(path: &Path) -> Result<Rules, RulesError> {
    let shown = path.display().to_string();
    let text = std::fs::read_to_string(path).map_err(|e| RulesError::CannotRead {
        path: shown.clone(),
        detail: e.to_string(),
    })?;
    let rules: Rules = toml::from_str(&text).map_err(|e| RulesError::NotRules {
        path: shown,
        detail: e.to_string(),
    })?;
    rules.tested()?;
    Ok(rules)
}
