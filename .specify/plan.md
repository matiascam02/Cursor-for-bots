# Implementation Plan: BotForge

**Branch**: `001-botforge-core` | **Date**: 2025-12-30 | **Spec**: `.specify/spec.md`
**Input**: Feature specification from `.specify/spec.md`

## Summary

BotForge is a high-performance, Rust-based algorithmic trading framework for Polymarket. It implements a strict "Recorder -> Replay -> Paper -> Live" workflow. The architecture leverages **Tokio** for async I/O, **Axum** for API/control planes, **Parquet** for high-efficiency columnar data storage, and **Wasmtime** to sandbox strategies. It includes a GPU-accelerated parameter optimization layer and a rigorous Risk Engine.

## Technical Context

**Language/Version**: Rust 1.75+ (Stable)
**Primary Dependencies**:
- **Runtime**: `tokio` (Async I/O), `axum` (HTTP/WebSocket Server)
- **Data**: `parquet` / `arrow` (Columnar Storage), `serde`
- **Plugin System**: `wasmtime` (Strategy Sandbox)
- **Compute**: `wgpu` or `cuda` (Optional, for Parameter Search)
- **Networking**: `tokio-tungstenite`, `reqwest`
- **Observability**: `tracing`, `metrics`
**Storage**:
- **Recordings**: Apache Parquet (Time-partitioned)
- **Config**: TOML/JSON
**Target Platform**: Linux/macOS (CLI + Local Server)
**Performance Goals**:
- <1ms internal event latency.
- Deterministic replay at >100x real-time.
- Safe sandboxing of user strategies.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **Rust-first**: Compliant (Core + Host).
- **Deterministic Replay**: Compliant (Parquet + Event Loop).
- **No Profit Promise**: Compliant.
- **Secrets Management**: Compliant (Env vars + Sandbox isolation).

## Project Structure

### Documentation

```text
.specify/
├── spec.md
├── plan.md
└── tasks/
```

### Source Code (Cargo Workspace)

```text
BotForge/
├── Cargo.toml
├── core/                   # Shared types (MarketEvent, Order, Trade), Traits
├── engine/                 # Main Event Loop, Risk Engine, Exchange Traits
├── recorder/               # Parquet Writer, Data Ingestion
├── simulator/              # Paper Exchange (Depth + Latency models)
├── host/                   # Wasmtime Host implementation (Strategy Runner)
├── sdk/                    # Rust SDK for writing WASM Strategies
├── optimizer/              # Parameter Search (GPU/Parallel CPU)
├── api/                    # Axum Server (Control Plane, Metrics)
└── cli/                    # CLI Entrypoint (wraps engine & api)
```

**Structure Decision**:
- **Core**: Lightweight definitions used by all crates and the SDK.
- **Engine**: The "brain" that orchestrates data flow.
- **Host**: Isolates strategy logic for safety and hot-reloading.
- **SDK**: Public-facing crate for strategy developers.

## Phases

### Phase 1: Core & Recorder (Parquet)
- Define Arrow schemas for `MarketEvent`, `OrderBook`, `Trade`.
- Implement `recorder` to ingest WS data and write to Parquet files.
- Ensure efficient compression (Snappy/Zstd) and partitioning.

### Phase 2: WASM Host & SDK
- Create `botforge-sdk` for strategy authors.
- Implement `host` to load `.wasm` files.
- Define host functions (imports) for `place_order`, `log`, etc.
- Verify basic strategy execution in sandbox.

### Phase 3: Engine, Replay & Simulator
- Implement `engine` event loop.
- Create `ReplayExchange` (reads Parquet) and `PaperExchange`.
- Implement **Depth Simulation** (matching against recorded book).
- Implement **Latency Simulation** (delayed acks).
- Verify deterministic replay output.

### Phase 4: Risk Engine & Live
- Implement `RiskEngine` middleware (Pre-trade checks).
- Implement `LiveExchange` adapter (Polymarket API).
- Integrate `api` (Axum) for real-time monitoring/control.
- Final "Live Mode" CLI with safety gates.

### Phase 5: Optimization (GPU/Parallel)
- Implement `optimizer` crate.
- Create parallel replay runner.
- (Optional) Implement GPU-based matching engine for massive search space.

## Data Schema (Parquet)

**Events Table**:
- `timestamp` (Int64, ns)
- `market_id` (String)
- `event_type` (Enum/Int8)
- `price` (Float64/Decimal)
- `size` (Float64/Decimal)
- `side` (Enum/Int8)
- `extra_json` (String, nullable)

## API Design (Axum)

- `GET /status`: Health and current state.
- `POST /strategy/load`: Hot-load a new WASM strategy.
- `POST /backtest`: Trigger a backtest job.
- `WS /stream`: Real-time event/log stream for UI.