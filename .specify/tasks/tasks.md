# Tasks: BotForge MVP

**Input**: `.specify/plan.md`
**Focus**: MVP (BotSpec, Recorder, Replay, Paper, CLI)

## Phase 1: Foundation & Schemas (Core)

**Goal**: Establish the data models and configuration schemas required for the entire system.

- [ ] **T001: Workspace & Crate Structure**
    - **Goal**: Initialize new crates (`host`, `sdk`, `engine`, `optimizer`, `api`) and clean up old ones.
    - **Files**: `Cargo.toml`, `host/`, `sdk/`, `engine/`.
    - **Test**: `cargo build` passes for all members.

- [ ] **T002: Core Data Models (Arrow/Parquet)**
    - **Goal**: Define `MarketEvent` struct and its mapping to Arrow Schema for Parquet.
    - **Files**: `core/src/types.rs`, `core/src/schema.rs`.
    - **Test**: Unit test serializing/deserializing `MarketEvent` to Arrow RecordBatch.

- [ ] **T003: BotSpec Configuration Schema**
    - **Goal**: Define `BotManifest` and `RunConfig` structs (TOML) for defining bots and execution parameters.
    - **Files**: `core/src/config.rs`.
    - **Test**: Unit test parsing a sample `bot.toml` file.

## Phase 2: Recorder (Parquet)

**Goal**: Capture live market data into efficient Parquet files for replay.

- [x] **T004: Polymarket WebSocket Client**
    - **Goal**: reliable WS connection handling (already partially done, need to adapt to new Core).
    - **Files**: `recorder/src/client.rs`.
    - **Test**: Integration test connecting to a public WS feed and receiving messages.

- [x] **T005: Parquet Writer Service**
    - **Goal**: Asynchronously batch and write events to Parquet files.
    - **Files**: `recorder/src/writer.rs`.
    - **Test**: Write a stream of 10k events, read back with `parquet-tools` or `pandas` to verify integrity.

- [x] **T006: CLI `record` Command**
    - **Goal**: User-facing command to start recording.
    - **Files**: `cli/src/commands/record.rs`.
    - **Test**: `botforge record --market-id X` creates a `.parquet` file.

## Phase 3: Strategy Sandbox (Wasmtime)

**Goal**: Run user strategies safely and deterministically using WebAssembly.

- [x] **T007: BotForge SDK (Guest)**
    - **Goal**: Rust crate for users to write strategies. Exports `on_tick`, `on_trade`.
    - **Files**: `sdk/src/lib.rs`.
    - **Test**: Compile a dummy strategy to `strategy.wasm`.

- [x] **T008: Wasm Host Implementation**
    - **Goal**: Load `.wasm` files and expose host functions (logging, placing orders).
    - **Files**: `host/src/lib.rs`.
    - **Test**: Host loads dummy strategy and successfully invokes `on_tick`.

## Phase 4: Deterministic Replay & Engine

**Goal**: Replay Parquet data and feed it into the Strategy Sandbox.

- [x] **T009: Parquet Replay Iterator**
    - **Goal**: Read Parquet files row-by-row, reconstructing `MarketEvent`s sorted by time.
    - **Files**: `engine/src/replay.rs`.
    - **Test**: Read a recorded file and assert events come out in timestamp order.

- [x] **T010: Core Event Loop (The Engine)**
    - **Goal**: Orchestrate data -> strategy -> exchange.
    - **Files**: `engine/src/lib.rs`.
    - **Test**: Run the loop with a mock data source and mock strategy; verify event flow.

## Phase 5: Paper Exchange & Execution

**Goal**: Simulate order execution logic.

- [x] **T011: Paper Exchange (Basic)**
    - **Goal**: In-memory order book to match strategy orders against market events (taker fills).
    - **Files**: `simulator/src/exchange.rs`.
    - **Test**: Place a buy order, feed a lower sell trade event, verify order fills.

- [x] **T012: CLI `run` Command (Replay Mode)**
    - **Goal**: Execute a strategy against a recording.
    - **Files**: `cli/src/commands/run.rs`.
    - **Test**: `botforge run --strategy my_bot.wasm --data recording.parquet` outputs PnL.

## Phase 6: User Interface

**Goal**: Provide feedback during execution.

- [x] **T013: Basic TUI/Dashboard**
    - **Goal**: Display PnL, Position, and recent logs in the terminal.
    - **Files**: `cli/src/ui.rs` (Integrated into `cli/src/main.rs`).
    - **Test**: Run a simulation and verify UI updates without flickering/crashing.