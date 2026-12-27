//! Where things are — his inbox, the settings, and where cards are drawn.
//!
//! **One place, because these were written out by hand wherever they were
//! needed.** His chat id sat in three files and `config/pairs` in five. None
//! of them disagreed, which is the only reason nobody noticed: two copies of
//! the same string agree right up until the day one of them is changed.
//!
//! Moving a settings file then means finding every copy, and the one that gets
//! missed does not fail to compile. It reads a folder that is not there and
//! reports no levels — which looks exactly like a pair he never drew on.

/// Only he may write levels, and everything the bot works out loud goes here.
///
/// **Channel posts carry no sender at all** — Telegram strips it, because a
/// post is from the channel rather than from a person. So the private chat is
/// the only place the bot can tell who is talking.
///
/// It is also where alerts and charts go. **Alerts are not signals**, and
/// mixing the two turns the signal channel into a scratchpad.
pub const OWNER: i64 = 6089491075;

/// One file per pair. **The file is why the pair is watched** — take it out of
/// this folder and the pair stops.
pub const PAIRS: &str = "config/pairs";

/// How thick a band is, how close counts as near, where a graze ends.
pub const THICKNESS: &str = "config/levels.toml";

/// The trading day, the silent days, and when the heartbeat is due.
pub const CALENDAR: &str = "config/when.toml";

/// The economic calendar — where the week's file comes from, which ratings
/// earn a message, and how long before one to say so.
///
/// **Not the same thing as `CALENDAR` above**, which is the trading week. This
/// one is rate decisions and payrolls.
pub const NEWS: &str = "config/news.toml";

/// Rung 3 — how far outside a band still counts as at it.
pub const STRATEGY: &str = "config/strategy.toml";

/// How a run of candles is named — needed to find a shape at all.
pub const PATTERNS: &str = "config/patterns.toml";

/// Where cards are drawn, so the design can be opened in a browser.
pub const PREVIEW: &str = "preview";

/// Risk, reward, stop placement and the day limit.
pub const TRADING: &str = "config/trading.toml";

/// What a swing high and low are. The stop sits behind one.
pub const SWINGS: &str = "config/swings.toml";
