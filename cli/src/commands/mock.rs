use anyhow::Result;
use botforge_core::{MarketEvent, Trade, Side, OrderType};
use chrono::Utc;
use rust_decimal::Decimal;
use std::str::FromStr;
use recorder::ParquetWriter;

pub async fn generate_mock_data(output_file: &str, count: usize) -> Result<()> {
    let mut writer = ParquetWriter::new(output_file, 1000).await?;
    
    println!("Generating {} mock events to {}...", count, output_file);
    
    let start_price = Decimal::from_str("0.50").unwrap();
    let mut current_price = start_price;
    let market_id = "mock_market_123".to_string();

    for i in 0..count {
        // Random-ish walk
        let change = if i % 2 == 0 { Decimal::from_str("0.01").unwrap() } else { Decimal::from_str("-0.01").unwrap() };
        current_price += change;

        let event = MarketEvent::Trade(Trade {
            id: format!("trade_{}", i),
            market_id: market_id.clone(),
            side: if i % 2 == 0 { Side::Buy } else { Side::Sell },
            price: current_price,
            size: Decimal::from(100),
            timestamp: Utc::now(),
            maker_order_id: None,
            taker_order_id: None,
        });

        writer.record(event).await?;
    }

    writer.close().await?;
    println!("Done!");
    Ok(())
}
