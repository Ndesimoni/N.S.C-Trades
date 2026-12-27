//! Reading the files `--bin history` writes.
//!
//! ```text
//!   opened_at,open,high,low,close
//!   2025-03-04 13:00:00,2915.23,2921.10,2912.80,2919.55
//! ```
//!
//! Oldest first, as written. A file out of order is refused, not sorted —
//! out of order means something went wrong writing it, and sorting would
//! hide that.

use std::path::Path;

use nsc_core::candle::Bar;

use crate::guards::BacktestError;

pub fn read(path: &Path) -> Result<Vec<Bar>, BacktestError> {
    let shown = path.display().to_string();
    let text = std::fs::read_to_string(path).map_err(|e| BacktestError::File {
        path: shown.clone(),
        why: e.to_string(),
    })?;

    parse(&text).map_err(|why| BacktestError::File { path: shown, why })
}

pub(crate) fn parse(text: &str) -> Result<Vec<Bar>, String> {
    let mut bars: Vec<Bar> = Vec::new();

    for (n, line) in text.lines().enumerate().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        let cells: Vec<&str> = line.split(',').collect();
        let [at, open, high, low, close] = cells[..] else {
            return Err(format!("line {}: expected 5 columns", n + 1));
        };
        let num = |s: &str| {
            s.trim()
                .parse()
                .map_err(|_| format!("line {}: '{s}' is not a price", n + 1))
        };

        let bar = Bar {
            datetime: at.trim().into(),
            open: num(open)?,
            high: num(high)?,
            low: num(low)?,
            close: num(close)?,
        };

        if let Some(before) = bars.last()
            && before.datetime >= bar.datetime
        {
            return Err(format!(
                "line {}: {} is not after {}",
                n + 1,
                bar.datetime,
                before.datetime
            ));
        }
        bars.push(bar);
    }

    Ok(bars)
}
