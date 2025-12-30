pub mod client;
pub mod writer;

use client::PolymarketClient;
use writer::ParquetRecorder;
use tracing::{info, error};
use std::sync::Arc;
use tokio::sync::Mutex;
use anyhow::Result;

pub struct RecorderConfig {
    pub market_id: String,
    pub output_file: String,
    pub ws_url: String,
}

pub async fn run_recorder(config: RecorderConfig) -> Result<()> {
    info!("Starting recorder for market {} -> {}", config.market_id, config.output_file);

    // Default batch size 1000
    let recorder = Arc::new(Mutex::new(ParquetRecorder::new(&config.output_file, 1000).await?));
    let client = PolymarketClient::new(&config.ws_url, &config.market_id);

    // Clone for the closure
    let recorder_for_callback = recorder.clone();
    
    client.connect_and_stream(move |event| {
        let recorder = recorder_for_callback.clone();
        tokio::spawn(async move {
            let mut rec = recorder.lock().await;
            if let Err(e) = rec.record(event).await {
                error!("Failed to record event: {}", e);
            }
        });
    }).await?;

    // Close and flush remains
    let mut rec = recorder.lock().await;
    rec.close().await?;

    Ok(())
}
