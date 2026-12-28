//! **A stretch of history that ENDS at a given moment.**
//!
//! `candles` always asks for history ending NOW. That is right for the live
//! bot and wrong for a long download: on 28 December 2026 IBKR would not
//! build seven years of 1-hour candles in one go, and two years at a time —
//! the second two ending where the first began — is the way round it.
//!
//! Asked in YEARS, not candles. A candle count has to be turned into a span
//! of time by guessing how many weekends it crosses, and the guess asks for
//! more than was meant. A year is a year.

use ibapi::market_data::TradingHours;
use ibapi::market_data::historical::{ToDuration, WhatToShow};
use nsc_core::candle::Bar;
use time::OffsetDateTime;

use super::candles::{bar_size, into_bar, patience};
use super::connect::IbkrConnection;
use super::contract;
use super::error::IbkrError;
use crate::source::Interval;

impl IbkrConnection {
    /// `years` of `interval` candles ending at `end` (unix seconds), or now
    /// when `end` is `None`. **Oldest first**, as a file is written.
    pub async fn stretch(
        &self,
        symbol: &str,
        interval: Interval,
        years: i32,
        end: Option<i64>,
    ) -> Result<Vec<Bar>, IbkrError> {
        let contract = contract::for_symbol(symbol)?;
        let until = match end {
            Some(unix) => Some(OffsetDateTime::from_unix_timestamp(unix).map_err(|e| {
                IbkrError::Setup(format!(
                    "{unix} is not a moment IBKR can be asked about: {e}"
                ))
            })?),
            None => None,
        };

        let wait = patience();
        let answer = tokio::time::timeout(
            wait,
            self.client.historical_data(
                &contract,
                until,
                years.max(1).years(),
                bar_size(interval),
                Some(WhatToShow::MidPoint),
                TradingHours::Extended,
            ),
        )
        .await
        .map_err(|_| IbkrError::Silence {
            symbol: symbol.to_string(),
            seconds: wait.as_secs(),
        })?
        .map_err(|e| IbkrError::Refused {
            symbol: symbol.to_string(),
            why: e.to_string(),
        })?;

        answer.bars.iter().map(into_bar).collect()
    }
}
