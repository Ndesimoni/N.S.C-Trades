//! Which timeframes speak — send a card, and so let the desk trade.

use serde::Deserialize;

/// Which timeframes speak.
///
/// **One type, used twice** — once for close cards and once for setups. They
/// were the same fields written out twice, and two copies of a shape agree
/// right up until one is changed.
///
/// **A struct rather than a list**, because `Thickness` is `Copy` and gets
/// passed by value everywhere.
///
/// **The 5, 15 and 30 minute joined on 27 December 2026**, at his word, and
/// they are OFF unless he turns them on. Switching one on here is also what
/// makes the watcher FETCH it — `closes/fetch.rs::watched` — so a timeframe
/// he has not asked for costs no IBKR request at all.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Speaks {
    #[serde(default)]
    pub m5: bool,

    #[serde(default)]
    pub m15: bool,

    #[serde(default)]
    pub m30: bool,

    /// **Off, and that is his answer rather than a default nobody chose.**
    ///
    /// It was off for close cards on 31 August, when the 1-hour still sent
    /// setups. It went off for those too on 5 September: *"the 1-hour should
    /// not send any notification, no matter what it is."*
    #[serde(default)]
    pub h1: bool,

    #[serde(default = "yes")]
    pub h4: bool,

    /// **The daily, added 31 August 2026 at his word.** A daily candle closing
    /// at a level is the biggest close card the bot sends.
    #[serde(default = "yes")]
    pub d1: bool,
}

fn yes() -> bool {
    true
}

impl Default for Speaks {
    fn default() -> Self {
        Speaks {
            m5: false,
            m15: false,
            m30: false,
            h1: false,
            h4: true,
            d1: true,
        }
    }
}

impl Speaks {
    /// Does this timeframe speak, by its stored spelling — `5m`, `15m`,
    /// `30m`, `1h`, `4h`, `1d`?
    ///
    /// **Anything else is silence.** A timeframe this has not been taught
    /// about must not start sending cards because a spelling changed.
    pub fn says(&self, stored: &str) -> bool {
        match stored {
            "5m" => self.m5,
            "15m" => self.m15,
            "30m" => self.m30,
            "1h" => self.h1,
            "4h" => self.h4,
            "1d" => self.d1,
            _ => false,
        }
    }
}
