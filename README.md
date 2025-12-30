# BotForge

**BotForge** is a high-performance, Rust-based framework for building, testing, and running algorithmic trading bots for [Polymarket](https://polymarket.com). It emphasizes safety and determinism through a strict development lifecycle: **Builder** -> **Recorder** -> **Replay** -> **Live**.

## Features

- **Rust-First**: Core logic and strategies are written in Rust for speed and safety.
- **Wasm Sandboxing**: Strategies are compiled to WebAssembly (Wasm) and run in a secure sandbox using `wasmtime`, preventing memory leaks and unsafe operations.
- **Deterministic Replay**: Record live market data to Parquet files and replay it to verify your bot's behavior exactly.
- **Paper Trading**: Simulate execution against recorded or live data without risking real funds.
- **CLI Builder**: Scaffold new bot projects in seconds.

## Prerequisites

- **Rust**: Latest stable version (install via [rustup.rs](https://rustup.rs/)).
- **Wasm Target**: `rustup target add wasm32-unknown-unknown`

## Quick Start

### 1. Installation

Clone the repository and build the CLI tool:

```bash
git clone https://github.com/matiascam02/Cursor-for-bots.git
cd Cursor-for-bots
cargo build --release --bin cli
```

*(Optional) Alias the binary:*
```bash
alias botforge='./target/release/cli'
```

### 2. Create a New Bot

Use the CLI to scaffold a new strategy project:

```bash
cargo run --bin cli -- new my_strategy
cd my_strategy
```

### 3. Build Your Strategy

Compile your strategy logic into a Wasm module:

```bash
cargo build --target wasm32-unknown-unknown --release
```

### 4. Record Data

Capture live data from a Polymarket market (CLOB) to creating a testing dataset. You need a valid Market ID (Token ID).

```bash
# From the project root
cargo run --bin cli -- record \
    --market-id <MARKET_ID> \
    --output test_data.parquet
```

*Press `Ctrl+C` to stop recording.*

### 5. Run Backtest

Feed the recorded data into your bot to verify its logic:

```bash
cargo run --bin cli -- run \
    --strategy my_strategy/target/wasm32-unknown-unknown/release/my_strategy.wasm \
    --data test_data.parquet
```

## Project Structure

- **`cli`**: Command-line interface entry point.
- **`core`**: Shared data types (`MarketEvent`, `Order`) and traits.
- **`sdk`**: Helper crate for writing strategies.
- **`host`**: Wasmtime runtime environment for executing bots.
- **`engine`**: Event loop and replay logic.
- **`recorder`**: Data capture service (Parquet writer).
- **`simulator`**: Paper exchange matching engine.

## License

MIT
