pub mod replay;
pub mod stats;

use anyhow::Result;
use botforge_core::{RunConfig, Exchange}; 
use host::BotRunner;
use replay::ParquetReplay;
use simulator::PaperExchange;
use tracing::info;
use stats::BacktestStats;

pub async fn run_backtest<F>(config: RunConfig, bot: &mut BotRunner, mut on_progress: F) -> Result<()> 
where F: FnMut(&BacktestStats)
{
    let data_path = config.data_source.ok_or_else(|| anyhow::anyhow!("No data source provided for backtest"))?;
    
    info!("Initializing backtest with data from: {}", data_path);
    let mut replay = ParquetReplay::new(&data_path).await?;
    let exchange = PaperExchange::new(); 
    
    let mut stats = BacktestStats::default();

    while let Some(event) = replay.next_event().await? {
        // 1. Update Exchange State
        exchange.on_event(&event);

        // 2. Run Bot
        let orders = bot.on_event(&event)?;

        // 3. Execute Bot Orders
        for order_req in orders {
            exchange.place_order(order_req).await?;
            stats.open_orders += 1;
        }
        
        // 4. Check Fills & Update Stats
        let fills = exchange.drain_fills();
        if !fills.is_empty() {
            stats.trades_count += fills.len();
            stats.open_orders -= fills.len(); 
            
            // Very naive PnL: just counting trades for now
            // To do PnL properly, we need a Position Manager in the Simulator
        }
        
        stats.events_processed += 1;
        
        if stats.events_processed % 100 == 0 {
            on_progress(&stats);
        }
    }

    info!("Backtest complete. {:?}", stats);
    Ok(())
}