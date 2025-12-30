use botforge_core::{MarketEvent, Trade, Side, OrderType};
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use futures::{StreamExt, SinkExt};
use anyhow::Result;
use url::Url;
use tracing::{info, error, warn};
use serde_json::Value;

pub struct PolymarketClient {
    url: String,
    market_id: String,
}

impl PolymarketClient {
    pub fn new(url: &str, market_id: &str) -> Self {
        Self {
            url: url.to_string(),
            market_id: market_id.to_string(),
        }
    }

    pub async fn connect_and_stream<F>(&self, callback: F) -> Result<()>
    where
        F: Fn(MarketEvent) -> () + Send + Sync + 'static,
    {
        let (ws_stream, _) = connect_async(Url::parse(&self.url)?).await?;
        info!("Connected to {}", self.url);

        let (mut write, mut read) = ws_stream.split();

        // Subscribe message (Generic CLOB format example)
        let subscribe_msg = serde_json::json!({
            "type": "subscribe",
            "channels": ["level2", "trades"],
            "market_ids": [self.market_id]
        });

        write.send(Message::Text(subscribe_msg.to_string())).await?;
        info!("Subscribed to market {}", self.market_id);

        while let Some(msg) = read.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    // Parse text to MarketEvent
                    // For now, we'll just log generic parsing logic or attempt strict parse
                    // In a real app, we map specific JSON fields to MarketEvent
                    match serde_json::from_str::<Value>(&text) {
                        Ok(v) => {
                             // Placeholder: Convert `v` to `MarketEvent`
                             // This requires knowing the exact schema.
                             // For this prototype, we'll try to deserialize directly or ignore.
                             if let Ok(event) = serde_json::from_value::<MarketEvent>(v.clone()) {
                                 callback(event);
                             } else {
                                 // Warn but don't crash
                                 // warn!("Failed to parse as MarketEvent: {}", text);
                             }
                        },
                        Err(e) => error!("JSON error: {}", e),
                    }
                }
                Ok(Message::Close(_)) => {
                    warn!("Connection closed");
                    break;
                }
                Err(e) => error!("WS Error: {}", e),
                _ => {}
            }
        }

        Ok(())
    }
}
