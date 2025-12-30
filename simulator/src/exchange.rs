use botforge_core::{Exchange, Order, OrderRequest, MarketEvent, Side, OrderType};
use rust_decimal::Decimal;
use std::collections::HashMap;
use async_trait::async_trait;
use anyhow::Result;
use uuid::Uuid;
use std::sync::Mutex;

pub struct PaperExchange {
    orders: Mutex<HashMap<String, Order>>,
    balances: Mutex<HashMap<String, Decimal>>,
    fills: Mutex<Vec<(String, Decimal, Decimal)>>, // OrderID, Price, Size
}

impl PaperExchange {
    pub fn new() -> Self {
        Self {
            orders: Mutex::new(HashMap::new()),
            balances: Mutex::new(HashMap::new()),
            fills: Mutex::new(Vec::new()),
        }
    }

    pub fn on_event(&self, event: &MarketEvent) {
        match event {
            MarketEvent::Trade(trade) => {
                self.check_fills(trade.price);
            },
            MarketEvent::L2Update { bids, asks, .. } | MarketEvent::Snapshot { bids, asks, .. } => {
                // Simple assumption: check against best bid/ask
                if let Some((best_bid, _)) = bids.first() {
                    self.check_fills(*best_bid);
                }
                if let Some((best_ask, _)) = asks.first() {
                    self.check_fills(*best_ask);
                }
            },
            _ => {}
        }
    }

    fn check_fills(&self, market_price: Decimal) {
        let mut orders = self.orders.lock().unwrap();
        let mut filled_ids = Vec::new();

        for (id, order) in orders.iter() {
            let should_fill = match order.side {
                Side::Buy => market_price <= order.price,
                Side::Sell => market_price >= order.price,
            };

            if should_fill {
                let mut fills = self.fills.lock().unwrap();
                fills.push((id.clone(), order.price, order.size));
                filled_ids.push(id.clone());
            }
        }

        for id in filled_ids {
            orders.remove(&id);
        }
    }
}

#[async_trait]
impl Exchange for PaperExchange {
    async fn place_order(&self, req: OrderRequest) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        let order = Order {
            id: id.clone(),
            market_id: req.market_id,
            side: req.side,
            price: req.price,
            size: req.size,
            order_type: req.order_type,
            created_at: chrono::Utc::now(),
        };

        let mut orders = self.orders.lock().unwrap();
        orders.insert(id.clone(), order);
        Ok(id)
    }

    async fn cancel_order(&self, order_id: &str) -> Result<()> {
        let mut orders = self.orders.lock().unwrap();
        orders.remove(order_id);
        Ok(())
    }

    async fn get_balance(&self, asset: &str) -> Result<Decimal> {
        let balances = self.balances.lock().unwrap();
        Ok(*balances.get(asset).unwrap_or(&Decimal::ZERO))
    }
}
