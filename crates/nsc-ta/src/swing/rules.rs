//! The one number that decides what a swing is, out of `config/swings.toml`.
//!
//! In a file and not in the code, so changing your mind is a restart and not
//! a rebuild.

use std::path::Path;

use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Rules {
    /// Candles each side that must be lower (high) or higher (low).
    pub strength: usize,
}

/// Why the settings could not be read. Both mean "fix the file and restart"
/// — there is nothing to retry.
#[derive(Debug, Error)]
pub enum RulesError {
    #[error("could not read {path}: {detail}")]
    CannotRead { path: String, detail: String },

    #[error("{path} is not swing settings: {detail}")]
    NotRules { path: String, detail: String },
}

pub fn load(path: &Path) -> Result<Rules, RulesError> {
    let text = std::fs::read_to_string(path).map_err(|trouble| RulesError::CannotRead {
        path: path.display().to_string(),
        detail: trouble.to_string(),
    })?;

    toml::from_str(&text).map_err(|trouble| RulesError::NotRules {
        path: path.display().to_string(),
        detail: trouble.to_string(),
    })
}
