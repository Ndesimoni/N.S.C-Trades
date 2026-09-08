//! **Where a trendline is allowed to start.**
//!
//! He draws a trendline by clicking two points on his chart, and those points
//! are never arbitrary — they are a candle's high, or a candle's low. So the
//! bot marks the notable ones with a letter, he taps two, and the line is
//! drawn between them.
//!
//! ```text
//!         Ⓒ
//!    Ⓐ   ╱╲              Ⓔ
//!    ╱╲  ╱  ╲   Ⓑ       ╱╲          highs, above the candles
//!   ╱  ╲╱    ╲ ╱  ╲    ╱  ╲
//!  ╱          ╲    ╲──╱    ╲
//!       ⓵            ⓷       ⓸      lows, below
//! ```
//!
//! **THIS IS NOT SWINGS COMING BACK.** Swings were taken out on 29 August 2026
//! at his word, and they went because they fed chart patterns — the bot
//! deciding, from geometry, that something was worth a message.
//!
//! Nothing here ever reaches a decision. It picks candidates for a picture, he
//! chooses between them, and what he chooses is a level he drew himself. The
//! bot's opinion of which peaks matter never leaves the keyboard.
//!
//! ```text
//!   finding.rs   the peaks and troughs worth offering
//! ```

mod finding;

#[cfg(test)]
mod tests;

pub use finding::{Anchor, Kind, highs, lows};
