use serde::{Serialize, Deserialize};
use async_trait::async_trait;
use crate::types::{Order, Side, OrderType};
use rust_decimal::Decimal;
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderRequest {
    pub market_id: String,
    pub side: Side,
    pub price: Decimal,
    pub size: Decimal,
    pub order_type: OrderType,
}

#[async_trait]
pub trait Exchange: Send + Sync {
    async fn place_order(&self, req: OrderRequest) -> Result<String>; // Returns order_id
    async fn cancel_order(&self, order_id: &str) -> Result<()>;
    async fn get_balance(&self, asset: &str) -> Result<Decimal>;
}
