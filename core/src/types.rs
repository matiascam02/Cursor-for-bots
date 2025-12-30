use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrderType {
    Limit,
    Market,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: String,
    pub market_id: String,
    pub side: Side,
    pub price: Decimal,
    pub size: Decimal,
    pub order_type: OrderType,
    pub created_at: DateTime<Utc>,
}

impl Order {
    pub fn new_limit(market_id: String, side: Side, price: Decimal, size: Decimal) -> Self {
        Self {
            id: "".to_string(),
            market_id,
            side,
            price,
            size,
            order_type: OrderType::Limit,
            created_at: DateTime::<Utc>::from_timestamp(0, 0).unwrap_or_default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub id: String,
    pub market_id: String,
    pub side: Side,
    pub price: Decimal,
    pub size: Decimal,
    pub timestamp: DateTime<Utc>,
    pub maker_order_id: Option<String>,
    pub taker_order_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum MarketEvent {
    Snapshot {
        market_id: String,
        bids: Vec<(Decimal, Decimal)>, // Price, Size
        asks: Vec<(Decimal, Decimal)>,
        timestamp: DateTime<Utc>,
    },
    L2Update {
        market_id: String,
        bids: Vec<(Decimal, Decimal)>,
        asks: Vec<(Decimal, Decimal)>,
        timestamp: DateTime<Utc>,
    },
    Trade(Trade),
    OrderUpdate {
        order_id: String,
        status: String, // Filled, Canceled, etc.
        timestamp: DateTime<Utc>,
    },
}