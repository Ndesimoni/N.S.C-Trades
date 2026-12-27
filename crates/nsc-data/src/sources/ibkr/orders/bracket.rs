//! One trade as three orders.

use ibapi::orders::{Action, Order, TimeInForce};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;

use super::tick;

/// A trade, as the strategy planned it. Plain numbers, so this crate needs
/// nothing from `nsc-strategy`.
#[derive(Debug, Clone)]
pub struct Bracket {
    pub symbol: String,
    pub buy: bool,
    pub units: Decimal,
    pub stop: Decimal,
    pub target: Decimal,
}

impl Bracket {
    /// The three orders, with ids `first`, `first+1`, `first+2`.
    ///
    /// - **Entry: market.** The signal is on a candle that has closed; the
    ///   price has moved on by the time the order lands. A limit at the old
    ///   close would often never fill, and a missed trade is a strategy the
    ///   simulation measured and the bot did not run.
    /// - **Stop and target: good until cancelled.** A day order would lapse
    ///   at the close and leave the trade naked overnight.
    /// - Only the LAST order transmits, and that sends all three together.
    pub fn orders(&self, first: i32) -> Option<Vec<Order>> {
        let units = self.units.to_f64()?;
        let stop = tick::onto_grid(&self.symbol, self.stop, self.buy, true).to_f64()?;
        let target = tick::onto_grid(&self.symbol, self.target, self.buy, false).to_f64()?;

        let (open, close) = if self.buy {
            (Action::Buy, Action::Sell)
        } else {
            (Action::Sell, Action::Buy)
        };

        let entry = Order {
            order_id: first,
            action: open,
            order_type: "MKT".into(),
            total_quantity: units,
            transmit: false,
            ..Order::default()
        };

        let take = Order {
            order_id: first + 1,
            action: close,
            order_type: "LMT".into(),
            total_quantity: units,
            limit_price: Some(target),
            parent_id: first,
            tif: TimeInForce::GoodTilCanceled,
            transmit: false,
            ..Order::default()
        };

        let stop = Order {
            order_id: first + 2,
            action: close,
            order_type: "STP".into(),
            total_quantity: units,
            aux_price: Some(stop),
            parent_id: first,
            tif: TimeInForce::GoodTilCanceled,
            transmit: true,
            ..Order::default()
        };

        Some(vec![entry, take, stop])
    }
}
