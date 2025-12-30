use std::sync::Arc;
use tokio::fs::File;
use tokio::sync::Mutex;
use botforge_core::{MarketEvent, market_event_schema};
use arrow::array::{
    Float64Builder, Int64Builder, StringBuilder, RecordBatch,
};
use arrow::datatypes::SchemaRef;
use parquet::arrow::AsyncArrowWriter;
use parquet::file::properties::WriterProperties;
use anyhow::Result;
use tracing::info;

pub struct ParquetRecorder {
    writer: Arc<Mutex<Option<AsyncArrowWriter<File>>>>,
    batch_buffer: Vec<MarketEvent>,
    batch_size: usize,
    schema: SchemaRef,
}

impl ParquetRecorder {
    pub async fn new(path: &str, batch_size: usize) -> Result<Self> {
        let file = File::create(path).await?;
        let schema = market_event_schema();
        let props = WriterProperties::builder().build();
        
        let writer = AsyncArrowWriter::try_new(file, schema.clone(), Some(props))?;

        Ok(Self {
            writer: Arc::new(Mutex::new(Some(writer))),
            batch_buffer: Vec::with_capacity(batch_size),
            batch_size,
            schema,
        })
    }

    pub async fn record(&mut self, event: MarketEvent) -> Result<()> {
        self.batch_buffer.push(event);

        if self.batch_buffer.len() >= self.batch_size {
            self.flush().await?;
        }
        Ok(())
    }

    pub async fn flush(&mut self) -> Result<()> {
        if self.batch_buffer.is_empty() {
            return Ok(());
        }

        let batch = self.create_batch()?;
        let mut writer_guard = self.writer.lock().await;
        if let Some(writer) = writer_guard.as_mut() {
            writer.write(&batch).await?;
            writer.flush().await?;
            info!("Flushed {} events to parquet", self.batch_buffer.len());
        }
        
        self.batch_buffer.clear();
        Ok(())
    }

    pub async fn close(&mut self) -> Result<()> {
        self.flush().await?;
        let mut writer_guard = self.writer.lock().await;
        if let Some(writer) = writer_guard.take() {
            writer.close().await?;
        }
        Ok(())
    }

    fn create_batch(&self) -> Result<RecordBatch> {
        let len = self.batch_buffer.len();
        
        let mut timestamps = Int64Builder::with_capacity(len);
        let mut market_ids = StringBuilder::with_capacity(len, len * 50);
        let mut event_types = StringBuilder::with_capacity(len, len * 20);
        let mut prices = Float64Builder::with_capacity(len);
        let mut sizes = Float64Builder::with_capacity(len);
        let mut sides = StringBuilder::with_capacity(len, len * 5);
        let mut json_data = StringBuilder::with_capacity(len, len * 200);

        for event in &self.batch_buffer {
            match event {
                MarketEvent::Trade(t) => {
                    timestamps.append_value(t.timestamp.timestamp_nanos_opt().unwrap_or(0));
                    market_ids.append_value(&t.market_id);
                    event_types.append_value("trade");
                    prices.append_value(t.price.try_into().unwrap_or(0.0));
                    sizes.append_value(t.size.try_into().unwrap_or(0.0));
                    sides.append_value(format!("{:?}", t.side)); // Buy/Sell
                    json_data.append_null();
                },
                MarketEvent::Snapshot { market_id, bids, asks, timestamp } => {
                    timestamps.append_value(timestamp.timestamp_nanos_opt().unwrap_or(0));
                    market_ids.append_value(market_id);
                    event_types.append_value("snapshot");
                    prices.append_null();
                    sizes.append_null();
                    sides.append_null();
                    // Serialize bids/asks to JSON
                    let data = serde_json::json!({ "bids": bids, "asks": asks });
                    json_data.append_value(data.to_string());
                },
                MarketEvent::L2Update { market_id, bids, asks, timestamp } => {
                    timestamps.append_value(timestamp.timestamp_nanos_opt().unwrap_or(0));
                    market_ids.append_value(market_id);
                    event_types.append_value("l2update");
                    prices.append_null();
                    sizes.append_null();
                    sides.append_null();
                    let data = serde_json::json!({ "bids": bids, "asks": asks });
                    json_data.append_value(data.to_string());
                },
                MarketEvent::OrderUpdate { order_id, status, timestamp } => {
                    timestamps.append_value(timestamp.timestamp_nanos_opt().unwrap_or(0));
                    market_ids.append_value(""); // Or null if strictly following schema, but using empty string for non-null field
                    event_types.append_value("order_update");
                    prices.append_null();
                    sizes.append_null();
                    sides.append_null();
                    let data = serde_json::json!({ "order_id": order_id, "status": status });
                    json_data.append_value(data.to_string());
                }
            }
        }

        let batch = RecordBatch::try_new(
            self.schema.clone(),
            vec![
                Arc::new(timestamps.finish()),
                Arc::new(market_ids.finish()),
                Arc::new(event_types.finish()),
                Arc::new(prices.finish()),
                Arc::new(sizes.finish()),
                Arc::new(sides.finish()),
                Arc::new(json_data.finish()),
            ],
        )?;

        Ok(batch)
    }
}