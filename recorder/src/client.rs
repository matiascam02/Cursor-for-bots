use botforge_core::MarketEvent;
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
        info!("Connecting to WebSocket: {}", self.url);
        let (ws_stream, _) = connect_async(Url::parse(&self.url)?).await?;
        info!("Connected to {}", self.url);

        let (mut write, mut read) = ws_stream.split();

        // Subscribe message for CLOB (Token ID / Asset ID)
        // Trying 'assets_ids' which is standard for the Clob WS
        let subscribe_msg = serde_json::json!({
            "type": "subscribe",
            "channels": ["level2", "trades"],
            "assets_ids": [self.market_id]
        });

        write.send(Message::Text(subscribe_msg.to_string())).await?;
        info!("Subscribed to asset {}", self.market_id);

        while let Some(msg) = read.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    info!("Received raw WS message: {}", text); // DEBUG: Log everything
                    
                    // Try to parse as generic JSON first to check for errors/structure
                    match serde_json::from_str::<Value>(&text) {
                        Ok(v) => {
                             // Check if it's an error message
                             if let Some(err_msg) = v.get("error") {
                                 error!("Received API error: {}", err_msg);
                                 continue;
                             }

                             // Attempt to parse as MarketEvent
                             if let Ok(event) = serde_json::from_value::<MarketEvent>(v.clone()) {
                                 callback(event);
                             } else {
                                 // Optional: Debug log unparsed messages if needed
                                 // warn!("Unparsed: {}", text); 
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