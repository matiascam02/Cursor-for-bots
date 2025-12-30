pub mod replay;
pub mod stats;

use anyhow::Result;
use botforge_core::RunConfig;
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
        exchange.on_event(&event);
        bot.on_event(&event)?;
        
        stats.events_processed += 1;
        // In real impl, we'd query exchange for PnL and Open Orders
        // stats.pnl = exchange.get_pnl();
        
        if stats.events_processed % 100 == 0 {
            on_progress(&stats);
        }
    }

    info!("Backtest complete. {:?}", stats);
    Ok(())
}