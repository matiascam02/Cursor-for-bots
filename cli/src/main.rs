mod commands;

use clap::{Parser, Subcommand};
use recorder::{run_recorder, RecorderConfig};
use engine::{run_backtest, stats::BacktestStats};
use host::BotRunner;
use botforge_core::{RunConfig, RunMode};
use commands::new::create_new_bot;
use tracing::Level;
use tracing_subscriber::FmtSubscriber;
use anyhow::Result;
use std::path::Path;
use std::io::Write;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new bot strategy
    New {
        /// Name of the bot
        name: String,
    },
    /// Record market data to a file
    Record {
        #[arg(short, long)]
        market_id: String,

        #[arg(short, long, default_value = "recording.parquet")]
        output: String,

        #[arg(long, default_value = "wss://ws-subscriptions-clob.polymarket.com/ws/market")]
        url: String,
    },
    /// Run a strategy against recorded data
    Run {
        #[arg(short, long)]
        strategy: String, // Path to .wasm

        #[arg(short, long)]
        data: String, // Path to .parquet

        #[arg(short, long, default_value = "")]
        config: String, // Bot config string
    },
    /// Generate mock data for testing
    Mock {
        #[arg(short, long, default_value = "test_data.parquet")]
        output: String,

        #[arg(short, long, default_value = "1000")]
        count: usize,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let cli = Cli::parse();

    match cli.command {
        Commands::New { name } => {
            create_new_bot(&name)?;
        },
        Commands::Record { market_id, output, url } => {
            let config = RecorderConfig {
                market_id,
                output_file: output,
                ws_url: url,
            };
            run_recorder(config).await?;
        },
        Commands::Mock { output, count } => {
            commands::mock::generate_mock_data(&output, count).await?;
        },
        Commands::Run { strategy, data, config } => {
            let run_config = RunConfig {
                mode: RunMode::Replay,
                market_id: "backtest".to_string(),
                data_source: Some(data),
            };

            let wasm_path = Path::new(&strategy);
            let mut bot = BotRunner::new(wasm_path, &config)?;
            
            run_backtest(run_config, &mut bot, |stats: &BacktestStats| {
                print!("\rProcessed: {} events | PnL: {}\n", stats.events_processed, stats.pnl);
                std::io::stdout().flush().unwrap();
            }).await?;
            println!(); // Newline at end
        }
    }

    Ok(())
}
