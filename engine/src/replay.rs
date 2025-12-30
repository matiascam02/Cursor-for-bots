use anyhow::{Result, anyhow};
use botforge_core::{MarketEvent, Trade, Side};
use tokio::fs::File;
use parquet::arrow::ParquetRecordBatchStreamBuilder;
use futures::StreamExt;
use arrow::array::{StringArray, Float64Array, Int64Array};
use arrow::record_batch::RecordBatch;
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use chrono::{DateTime, Utc};
use std::collections::VecDeque;

pub struct ParquetReplay {
    stream: futures::stream::BoxStream<'static, Result<RecordBatch>>,
    current_batch: VecDeque<MarketEvent>,
}

impl ParquetReplay {
    pub async fn new(path: &str) -> Result<Self> {
        let file = File::open(path).await?;
        let builder = ParquetRecordBatchStreamBuilder::new(file).await?;
        let stream = builder.build()?;
        
        // Map parquet errors to anyhow
        let stream = stream.map(|res| res.map_err(|e| anyhow!(e)));

        Ok(Self {
            stream: Box::pin(stream),
            current_batch: VecDeque::new(),
        })
    }

    pub async fn next_event(&mut self) -> Result<Option<MarketEvent>> {
        loop {
            if let Some(event) = self.current_batch.pop_front() {
                return Ok(Some(event));
            }

            match self.stream.next().await {
                Some(Ok(batch)) => {
                    self.process_batch(&batch)?;
                }
                Some(Err(e)) => return Err(e),
                None => return Ok(None), // End of stream
            }
        }
    }

    fn process_batch(&mut self, batch: &RecordBatch) -> Result<()> {
        let timestamps = batch.column(0).as_any().downcast_ref::<Int64Array>().unwrap();
        let market_ids = batch.column(1).as_any().downcast_ref::<StringArray>().unwrap();
        let event_types = batch.column(2).as_any().downcast_ref::<StringArray>().unwrap();
        let prices = batch.column(3).as_any().downcast_ref::<Float64Array>().unwrap();
        let sizes = batch.column(4).as_any().downcast_ref::<Float64Array>().unwrap();
        let sides = batch.column(5).as_any().downcast_ref::<StringArray>().unwrap();
        let json_data = batch.column(6).as_any().downcast_ref::<StringArray>().unwrap();

        for i in 0..batch.num_rows() {
            let timestamp = DateTime::<Utc>::from_timestamp_nanos(timestamps.value(i));
            let market_id = market_ids.value(i).to_string();
            let event_type = event_types.value(i);

            let event = match event_type {
                "trade" => {
                    let price = Decimal::from_f64(prices.value(i)).unwrap_or_default();
                    let size = Decimal::from_f64(sizes.value(i)).unwrap_or_default();
                    let side_str = sides.value(i);
                    let side = if side_str.contains("Buy") { Side::Buy } else { Side::Sell };
                    
                    MarketEvent::Trade(Trade {
                        id: format!("{}-{}", timestamp.timestamp_nanos_opt().unwrap_or(0), i), // Synthetic ID
                        market_id,
                        side,
                        price,
                        size,
                        timestamp,
                        maker_order_id: None,
                        taker_order_id: None,
                    })
                },
                "snapshot" => {
                    let json_str = json_data.value(i);
                    let data: serde_json::Value = serde_json::from_str(json_str)?;
                    let bids = serde_json::from_value(data["bids"].clone())?;
                    let asks = serde_json::from_value(data["asks"].clone())?;
                    MarketEvent::Snapshot { market_id, bids, asks, timestamp }
                },
                "l2update" => {
                    let json_str = json_data.value(i);
                    let data: serde_json::Value = serde_json::from_str(json_str)?;
                    let bids = serde_json::from_value(data["bids"].clone())?;
                    let asks = serde_json::from_value(data["asks"].clone())?;
                    MarketEvent::L2Update { market_id, bids, asks, timestamp }
                },
                "order_update" => {
                    let json_str = json_data.value(i);
                    let data: serde_json::Value = serde_json::from_str(json_str)?;
                    MarketEvent::OrderUpdate {
                        order_id: data["order_id"].as_str().unwrap_or("").to_string(),
                        status: data["status"].as_str().unwrap_or("").to_string(),
                        timestamp
                    }
                },
                _ => continue,
            };
            self.current_batch.push_back(event);
        }
        Ok(())
    }
}