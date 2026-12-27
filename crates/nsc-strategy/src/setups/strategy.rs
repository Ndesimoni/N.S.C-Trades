//! The six, by name.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Strategy {
    Zone,
    Wick,
    Fib,
    Double,
    Shoulders,
    Triangle,
}

impl Strategy {
    pub const ALL: [Strategy; 6] = [
        Strategy::Zone,
        Strategy::Wick,
        Strategy::Fib,
        Strategy::Double,
        Strategy::Shoulders,
        Strategy::Triangle,
    ];

    /// Its name in config/setups.toml.
    pub fn key(self) -> &'static str {
        match self {
            Strategy::Zone => "zone",
            Strategy::Wick => "wick",
            Strategy::Fib => "fib",
            Strategy::Double => "double",
            Strategy::Shoulders => "shoulders",
            Strategy::Triangle => "triangle",
        }
    }

    /// What it is, in one line, for the report.
    pub fn spoken(self) -> &'static str {
        match self {
            Strategy::Zone => "his four shapes inside his zones",
            Strategy::Wick => "hammer family, wick in his zone",
            Strategy::Fib => "Fibonacci pullback + candle shape",
            Strategy::Double => "double top / bottom breakout",
            Strategy::Shoulders => "head and shoulders breakout",
            Strategy::Triangle => "triangle breakout",
        }
    }

    pub fn from_key(key: &str) -> Option<Strategy> {
        Strategy::ALL.into_iter().find(|s| s.key() == key)
    }
}
