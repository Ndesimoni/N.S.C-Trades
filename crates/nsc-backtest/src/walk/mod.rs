//! **One pair, one timeframe, candle by candle.**
//!
//! ```text
//!   trade.rs    Trade, and how it ended
//!   follow.rs   after the entry: stop first, target first, or both at once
//!   excursion.rs  how far price ran each way, in R
//!   run.rs      the walk itself — look, plan, follow, repeat
//! ```
//!
//! Results here are in **R** — multiples of the risk. A stop is −1R, a 2R
//! target is +2R, whatever the pair. The money is `book.rs`'s job.

mod excursion;
mod follow;
mod run;
mod trade;

pub use excursion::{Excursion, excursion};
pub use follow::follow;
pub use run::{Inputs, Walked, walk};
pub use trade::{Ended, Trade};
