//! **Turning a signal into a trade.**
//!
//! The money tests matter most: a loss at the stop must cost what the
//! setting says, never more — on every pair, whatever the stop.

mod guard;
mod plan;
mod size;

use crate::trade::Rules;
use nsc_ta::swing::{Kind, Swing};
use rust_decimal::Decimal;

pub(super) fn d(text: &str) -> Decimal {
    text.parse().expect("a number")
}

/// The settings as config/trading.toml ships them.
pub(super) fn rules() -> Rules {
    crate::trade::load(std::path::Path::new("../../config/trading.toml"))
        .expect("config/trading.toml should read")
}

pub(super) fn swing(at: usize, price: &str, kind: Kind) -> Swing {
    Swing {
        at,
        known_at: at + 2,
        price: d(price),
        kind,
    }
}
