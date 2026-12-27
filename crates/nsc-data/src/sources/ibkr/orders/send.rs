//! Talking to IBKR about money: sending a trade, the balance, positions.

use ibapi::accounts::types::AccountGroup;
use ibapi::accounts::{AccountSummaryResult, AccountSummaryTags, PositionUpdate};
use ibapi::orders::{Action, Order};
use rust_decimal::Decimal;
use std::time::Duration;

use super::Bracket;
use crate::sources::ibkr::{IbkrConnection, IbkrError, contract};

const PATIENCE: Duration = Duration::from_secs(15);

/// One open position, by his pair name.
#[derive(Debug, Clone)]
pub struct Held {
    pub symbol: String,
    pub units: f64,
}

fn refused(symbol: &str, why: impl ToString) -> IbkrError {
    IbkrError::Refused {
        symbol: symbol.into(),
        why: why.to_string(),
    }
}

impl IbkrConnection {
    /// Sends one bracket. Returns the entry order's id.
    pub async fn place(&self, bracket: &Bracket) -> Result<i32, IbkrError> {
        let contract = contract::for_symbol(&bracket.symbol)?;
        let first = self.client.next_order_id();

        // Three ids in a row, taken now, so nothing else can be handed one.
        let _ = self.client.next_order_id();
        let _ = self.client.next_order_id();

        let orders = bracket
            .orders(first)
            .ok_or_else(|| refused(&bracket.symbol, "a price or size would not convert"))?;

        for order in &orders {
            self.client
                .submit_order(order.order_id, &contract, order)
                .await
                .map_err(|e| refused(&bracket.symbol, e))?;
        }

        Ok(first)
    }

    /// The account's value right now, in its base currency — cash plus every
    /// open trade at today's price.
    pub async fn balance(&self) -> Result<Decimal, IbkrError> {
        let group = AccountGroup("All".into());
        let tags = [AccountSummaryTags::NET_LIQUIDATION];

        let mut answers =
            tokio::time::timeout(PATIENCE, self.client.account_summary(&group, &tags))
                .await
                .map_err(|_| IbkrError::Silence {
                    symbol: "the balance".into(),
                    seconds: 15,
                })?
                .map_err(|e| refused("the balance", e))?;

        while let Ok(Some(next)) = tokio::time::timeout(PATIENCE, answers.next()).await {
            match next {
                Ok(AccountSummaryResult::Summary(row)) if row.tag == tags[0] => {
                    return row
                        .value
                        .parse()
                        .map_err(|_| refused("the balance", row.value));
                }
                Ok(AccountSummaryResult::End) => break,
                _ => {}
            }
        }

        Err(refused("the balance", "IBKR sent no NetLiquidation"))
    }

    /// Every position that is not flat, named the way his config names it.
    pub async fn held(&self) -> Result<Vec<Held>, IbkrError> {
        let mut answers = tokio::time::timeout(PATIENCE, self.client.positions())
            .await
            .map_err(|_| IbkrError::Silence {
                symbol: "positions".into(),
                seconds: 15,
            })?
            .map_err(|e| refused("positions", e))?;

        let mut held = Vec::new();

        while let Ok(Some(next)) = tokio::time::timeout(PATIENCE, answers.next()).await {
            match next {
                Ok(PositionUpdate::Position(p)) if p.position != 0.0 => held.push(Held {
                    symbol: named(
                        &p.contract.symbol.to_string(),
                        &p.contract.currency.to_string(),
                    ),
                    units: p.position,
                }),
                Ok(PositionUpdate::PositionEnd) => break,
                _ => {}
            }
        }

        Ok(held)
    }

    /// **The kill switch.** Cancels every working order, then closes every
    /// position at market. Returns how many positions it closed.
    pub async fn close_everything(&self) -> Result<usize, IbkrError> {
        self.client
            .global_cancel()
            .await
            .map_err(|e| refused("cancel all", e))?;

        let held = self.held().await?;

        for one in &held {
            let contract = contract::for_symbol(&one.symbol)?;
            let order = Order {
                action: if one.units > 0.0 {
                    Action::Sell
                } else {
                    Action::Buy
                },
                order_type: "MKT".into(),
                total_quantity: one.units.abs(),
                ..Order::default()
            };
            let id = self.client.next_order_id();
            self.client
                .submit_order(id, &contract, &order)
                .await
                .map_err(|e| refused(&one.symbol, e))?;
        }

        Ok(held.len())
    }
}

/// `GBP` + `USD` → `GBP/USD`; gold comes back as `XAUUSD` + `USD`.
pub(super) fn named(symbol: &str, currency: &str) -> String {
    match symbol.strip_suffix(currency) {
        Some(base) if !base.is_empty() => format!("{base}/{currency}"),
        _ => format!("{symbol}/{currency}"),
    }
}
