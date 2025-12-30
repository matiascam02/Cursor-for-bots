# Feature Specification: BotForge

**Feature Branch**: `001-botforge-core`
**Created**: 2025-12-30
**Status**: Draft
**Input**: User description: "Cursor-like builder for Polymarket trading bots. Recorder->Replay->Param Search->Paper->Live."

## User Scenarios & Testing

### User Story 1 - Recorder (Priority: P1)

As a bot developer, I want to record market data and manual interaction events from Polymarket so that I have a ground-truth dataset for developing and testing my bots.

**Why this priority**: Essential for deterministic replay and backtesting. Without data, we cannot test safely.

**Independent Test**: Can run the recorder against a live Polymarket API/WS feed and produce a persisted log file (e.g., JSONL/SQLite) that accurately reflects the session.

**Acceptance Scenarios**:
1. **Given** a configured market ID, **When** I start the recorder, **Then** the system captures orderbook updates and trades to a local file.
2. **Given** a recording session, **When** I stop the recorder, **Then** the file is finalized and readable.

### User Story 2 - Deterministic Replay (Priority: P2)

As a bot developer, I want to replay recorded market sessions deterministically so that I can verify my bot's logic behaves exactly the same way given the same inputs.

**Why this priority**: Core value proposition. Enables "time travel" debugging and regression testing.

**Independent Test**: Replaying a known recording into a dummy bot results in identical output logs every time.

**Acceptance Scenarios**:
1. **Given** a recorded session file, **When** I run the replay engine, **Then** the bot receives events at the original speed (or accelerated).
2. **Given** a specific timestamp in a recording, **When** I seek/start replay, **Then** the state is reconstructed correctly.

### User Story 3 - Paper-Live Trading (Priority: P3)

As a bot developer, I want to run my bot against live market data but with virtual execution (paper trading) so that I can validate performance without risking real funds.

**Why this priority**: Safe transition from backtest to live. Verifies API connectivity and latency handling without financial risk.

**Independent Test**: Bot connects to live WS feed but sends orders to a local "Paper Exchange" mock instead of the real exchange.

**Acceptance Scenarios**:
1. **Given** a bot strategy, **When** I enable "Paper Mode", **Then** all generated orders are intercepted and simulated.
2. **Given** a paper trade, **When** the market moves, **Then** the paper exchange tracks PnL based on theoretical fills.

### User Story 4 - Parameter Search (Priority: P4)

As a bot developer, I want to run my strategy against recorded data with varying parameters (e.g., spread, size, thresholds) to identify the most stable configuration.

**Why this priority**: Optimization is key for trading efficiency.

**Independent Test**: Running a search job outputs a matrix of results (PnL, drawdowns) for each parameter set.

**Acceptance Scenarios**:
1. **Given** a strategy and a parameter range (e.g., spread 1-5%), **When** I run the search, **Then** the system executes parallel backtests.
2. **Given** the results, **When** I review the report, **Then** I can identify the optimal parameter set.

### User Story 5 - Live Trading (Gated) (Priority: P5)

As a bot developer, I want to deploy my bot to live trading with strict safety gates (e.g., max drawdown, max position size) to execute real trades safely.

**Why this priority**: The ultimate goal, but must be gated by previous steps.

**Independent Test**: Bot places a real limit order on Polymarket when conditions are met, and halts immediately if safety limits are breached.

**Acceptance Scenarios**:
1. **Given** a valid API key (env var) and passed safety checks, **When** I enable "Live Mode", **Then** orders are sent to the exchange.
2. **Given** a live bot, **When** a safety gate is triggered (e.g., daily loss limit), **Then** the bot attempts to close positions and shuts down.

---

### Edge Cases

- What happens when the websocket connection drops during recording/live? (Auto-reconnect + gap filling or safe shutdown)
- How does the system handle API rate limits? (Backoff + queueing)
- What happens if the local system clock drifts during replay? (Replay relies on recorded logical time, not system time)

## Requirements

### Functional Requirements

- **FR-001**: System MUST support **Rust-first** development for core logic and strategies.
- **FR-002**: System MUST provide **Shock-hunter**, **Full-set Arb**, and **Market Maker** strategy templates.
- **FR-003**: System MUST NOT store or log private keys; keys must be injected via environment variables only.
- **FR-004**: System MUST default to **Paper Trading** mode unless explicitly overridden with a confirmation flag.
- **FR-005**: System MUST implement **Safety Gates** (Max Drawdown, Max Open Orders, Kill Switch) that operate independently of the strategy logic.
- **FR-006**: System MUST provide observability metrics (latency, order counts, error rates) in standard formats (e.g., logs, Prometheus).

### Key Entities

- **Session**: A collection of market events (ticks, trades) bounded by time.
- **Strategy**: The user-defined logic (Shock-hunter, Arb, MM) that consumes events and produces Actions.
- **SafetyGate**: A middleware that inspects Actions and approves/rejects them based on risk rules.
- **PaperExchange**: A simulator that matches Strategy Actions against Market Data to estimate fills.

## Success Criteria

### Measurable Outcomes

- **SC-001**: **Testability**: 100% of strategy logic can be unit tested using deterministic replay without network IO.
- **SC-002**: **Safety**: Safety Gates MUST trigger within 1 event cycle of a violation.
- **SC-003**: **Reliability**: Recorder captures >99.9% of sequence-numbered messages from the exchange (if available) or handles gaps gracefully.
- **SC-004**: **Observability**: All order lifecycle events (New -> Open -> Filled/Canceled) are logged with correlation IDs.

## Non-Goals

- **NG-001**: Predicting market direction or promising profit.
- **NG-002**: High-frequency trading (HFT) competition (microseconds). Focus is on reliability and correctness (milliseconds).
- **NG-003**: Web-based UI (initially). CLI and TUI (Terminal UI) are the priority.
