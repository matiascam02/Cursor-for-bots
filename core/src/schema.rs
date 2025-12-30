use arrow::datatypes::{DataType, Field, Schema, TimeUnit};
use std::sync::Arc;

pub fn market_event_schema() -> Arc<Schema> {
    Arc::new(Schema::new(vec![
        Field::new("timestamp", DataType::Int64, false), // Nanoseconds since epoch
        Field::new("market_id", DataType::Utf8, false),
        Field::new("event_type", DataType::Utf8, false), // "trade", "snapshot", "l2update", "order_update"
        Field::new("price", DataType::Float64, true),    // Nullable for non-price events
        Field::new("size", DataType::Float64, true),     // Nullable
        Field::new("side", DataType::Utf8, true),        // "buy", "sell", or null
        Field::new("json_data", DataType::Utf8, true),   // JSON dump for complex structures (bids/asks)
    ]))
}
