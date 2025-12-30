use botforge_core::{Exchange, Order, OrderRequest, MarketEvent, Side, OrderType};
use rust_decimal::Decimal;
use std::collections::HashMap;
use async_trait::async_trait;
use anyhow::Result;
use uuid::Uuid;
use std::sync::Mutex;

// OrderID, Price, Size, Side
type Fill = (String, Decimal, Decimal, Side);

pub struct PaperExchange {
    orders: Mutex<HashMap<String, Order>>,
    balances: Mutex<HashMap<String, Decimal>>,
    fills: Mutex<Vec<Fill>>, 
    // Simple PnL tracking (Realized)
    pnl: Mutex<Decimal>,
}

impl PaperExchange {
    pub fn new() -> Self {
        Self {
            orders: Mutex::new(HashMap::new()),
            balances: Mutex::new(HashMap::new()),
            fills: Mutex::new(Vec::new()),
            pnl: Mutex::new(Decimal::ZERO),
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
        let mut new_fills = Vec::new();

        for (id, order) in orders.iter() {
            let should_fill = match order.side {
                Side::Buy => market_price <= order.price,
                Side::Sell => market_price >= order.price,
            };

            if should_fill {
                new_fills.push((id.clone(), order.price, order.size, order.side.clone()));
                filled_ids.push(id.clone());
            }
        }

        // Drop lock before acquiring next
        drop(orders);

        if !new_fills.is_empty() {
            let mut fills = self.fills.lock().unwrap();
            let mut orders = self.orders.lock().unwrap(); // Re-acquire
            
            for (id, price, size, side) in new_fills {
                fills.push((id.clone(), price, size, side));
                orders.remove(&id);
            }
        }
    }

    // Retrieve recent fills and clear buffer
    pub fn drain_fills(&self) -> Vec<(Decimal, Decimal, Side)> {
        let mut fills = self.fills.lock().unwrap();
        let result = fills.iter().map(|(_, p, s, side)| (*p, *s, side.clone())).collect();
        fills.clear();
        result
    }
}

#[async_trait]
impl Exchange for PaperExchange {
    async fn place_order(&self, req: OrderRequest) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        let mut order = Order::new_limit(req.market_id, req.side, req.price, req.size);
        order.id = id.clone();
        order.order_type = req.order_type;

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