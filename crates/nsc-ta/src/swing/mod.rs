//! **Swing highs, swing lows, and the trend they make.**
//!
//! Brought back on 27 December 2026, at his word, to carry Fibonacci and the
//! chart patterns. Built to BabyPips' definition so it can be checked against
//! the lesson rather than against our memory of it:
//!
//! > A swing high is a candle with at least two lower highs on both the left
//! > and the right of itself. A swing low is a candle with at least two higher
//! > lows on both sides.
//!
//! ```text
//!              ▲ swing high: two lower highs each side
//!          │   │   │
//!        │ │   │   │ │
//!   ─────────────────────
//!      L2 L1  SH  R1 R2     known only once R2 has CLOSED
//! ```
//!
//! **A swing is not known when it prints.** It is known when the second
//! candle to its right closes, because those two candles are what prove it.
//! Every swing carries `known_at` — the candle it became visible on — and the
//! finder can only ever report a swing whose right-hand candles exist in what
//! it was handed. Hand it candles up to now, and nothing from the future can
//! get in. That is rule 2 of the project, held by construction.
//!
//! **This is a different thing from `anchor/`.** Anchors are candidates for
//! a picture he picks from. Swings feed decisions, which is why they follow a
//! published definition exactly and carry the candle they became known on.
//!
//! ```text
//!   finding.rs   the swings themselves
//!   trend.rs     up, down, or neither — from the last two of each
//!   rules.rs     `strength`, out of config/swings.toml
//! ```

mod finding;
mod rules;
mod trend;

#[cfg(test)]
mod tests;

pub use crate::anchor::Kind;
pub use finding::{Swing, find};
pub use rules::{Rules, RulesError, load};
pub use trend::{Trend, trend};
