# Binance Futures Trading Bot (Testnet) - Rust Edition

A high-performance, type-safe, asynchronous CLI trading bot written in **Rust** for the **Binance Futures Testnet (USDT-M Perpetual Contracts)**.

---

## Key Highlights & Rust-Specific Improvements

Migrated from Python to Rust to deliver sub-millisecond execution, zero runtime dependencies, and strict type safety:

- **Single Static Binary**: Compiles to a self-contained executable (`target/release/trading_bot`) — no Python interpreter, virtual environment, or pip dependencies required.
- **Native Async I/O with Tokio**: Built on top of `tokio` multi-threaded runtime and `reqwest` (with `rustls-tls`) for non-blocking HTTP requests.
- **Binance Algo Order Protocol Integration**: Fully compliant with Binance Futures' conditional order API (`/fapi/v1/algoOrder` with `triggerPrice`) alongside legacy fallback.
- **Compile-Time Domain Safety**: Strongly typed domain models (`Side`, `OrderType`, `ValidatedOrderParams`) eliminate runtime type errors and null pointer exceptions.
- **Non-Scientific Float Serialization**: Custom formatting ensures low-satoshi quantities and prices never emit scientific notation (e.g. `1e-7`), preventing Binance `-1100` malformed number errors.
- **Cryptographic HMAC-SHA256**: Zero-allocation signature generation using `hmac` and `sha2` crates.
- **Thread-Safe Audit Logging**: Custom mutex-buffered file logging preserving the `YYYY-MM-DD HH:MM:SS | LEVEL | Message` format in `logs/trading_bot.log`.
- **Comprehensive Test Suite**: 21 automated unit and integration tests powered by `wiremock`.

> 💡 **Legacy Version**: The previous Python implementation is preserved in the [`py-backup`](https://github.com/NamTheGreat/binance-trading-bot/tree/py-backup) branch.

---

## Supported Order Types

- **Market Orders (`MARKET`)**: Instant execution at current testnet market price.
- **Limit Orders (`LIMIT`)**: Post orders to order book at a target price or better with `timeInForce: GTC`.
- **Stop-Limit Orders (`STOP_LIMIT`)**: Conditional orders triggered when market price crosses `stopPrice` / `triggerPrice`.

---

## Prerequisites

- **Rust toolchain** (Rust 1.75+ and Cargo)
- **Binance Futures Testnet Account**
- API keys generated from [testnet.binancefuture.com](https://testnet.binancefuture.com)

---

## Setup & Configuration

### 1. Clone the Repository

```bash
git clone https://github.com/NamTheGreat/binance-trading-bot.git
cd binance-trading-bot
```

### 2. Configure Environment Variables

Create your `.env` file from the template:

```bash
cp .env.example .env
```

Set your Binance Futures Testnet credentials in `.env`:

```env
BINANCE_API_KEY=your_testnet_api_key_here
BINANCE_API_SECRET=your_testnet_api_secret_here
```

> ⚠️ **Important**: Never commit your `.env` file or expose your API secrets.

---

## Building the Project

### Release Build (Optimized)

```bash
cargo build --release
```

The compiled binary will be placed at `./target/release/trading_bot`.

### Local Installation (Optional)

To install the binary to your Cargo binary path (`~/.cargo/bin`):

```bash
cargo install --path .
```

---

## Usage

You can execute orders either via `cargo run --` or directly using the release binary.

### 1. Market Order

Execute a market buy for 0.01 BTC:

```bash
# Using cargo
cargo run -- --symbol BTCUSDT --side BUY --type MARKET --quantity 0.01

# Using compiled binary
./target/release/trading_bot --symbol BTCUSDT --side BUY --type MARKET --quantity 0.01
```

### 2. Limit Order

Place a limit sell order for 0.05 ETH at $3,500:

```bash
cargo run -- --symbol ETHUSDT --side SELL --type LIMIT --quantity 0.05 --price 3500
```

### 3. Stop-Limit Order

Place a conditional stop-limit sell order (trigger at $60,000, execute limit at $59,000):

```bash
cargo run -- --symbol BTCUSDT --side SELL --type STOP_LIMIT --quantity 0.01 --price 59000 --stop-price 60000
```

### 4. CLI Help

Inspect all supported CLI options and flag aliases:

```bash
cargo run -- --help
```

---

## Architecture & Project Structure

The codebase is organized into modular layers following clean architecture principles:

```
binance-trading-bot/
├── Cargo.toml               # Rust package manifest & dependencies
├── Cargo.lock               # Deterministic dependency lockfile
├── src/
│   ├── main.rs              # CLI entrypoint (clap argument parsing & user output)
│   ├── lib.rs               # Library root and public module exports
│   ├── client.rs            # Binance REST client, HMAC signing, & Algo endpoint routing
│   ├── orders.rs            # Business logic, order dispatching, and response models
│   ├── validators.rs        # Fail-fast validation rules and domain enums
│   └── logging.rs           # Centralized file logging to logs/trading_bot.log
├── tests/
│   ├── validator_tests.rs   # Unit tests for domain validation rules
│   ├── order_tests.rs       # Tests for order orchestration & error mapping
│   └── client_tests.rs      # WireMock mock server tests & HMAC verification
├── logs/
│   └── trading_bot.log      # Timestamped runtime logs
├── .env.example             # Environment variable template
├── .gitignore               # Rust build artifacts and environment exclusions
└── README.md                # Project documentation
```

### Layer Responsibilities

| Module | Purpose | Key Dependencies |
| :--- | :--- | :--- |
| [`src/main.rs`](src/main.rs) | CLI entry point, argument parsing, output formatting, exit codes | `clap` |
| [`src/validators.rs`](src/validators.rs) | Fail-fast input validation (symbols, sides, order types, prices) | `regex`, `thiserror` |
| [`src/orders.rs`](src/orders.rs) | Order business logic, execution orchestration, normalized `OrderResult` | `serde` |
| [`src/client.rs`](src/client.rs) | Binance Futures Testnet REST API client, HMAC-SHA256 signing, Algo routing | `reqwest`, `hmac`, `sha2`, `hex`, `dotenvy` |
| [`src/logging.rs`](src/logging.rs) | Thread-safe file logging into `logs/trading_bot.log` | `log`, `chrono` |

---

## Crate Dependencies

| Crate | Version | Purpose |
| :--- | :--- | :--- |
| [`clap`](https://crates.io/crates/clap) | `4.5` | Type-safe declarative CLI argument parsing |
| [`reqwest`](https://crates.io/crates/reqwest) | `0.12` | Async HTTP client with `rustls-tls` backend |
| [`tokio`](https://crates.io/crates/tokio) | `1.40` | Multi-threaded async runtime |
| [`serde`](https://crates.io/crates/serde) / [`serde_json`](https://crates.io/crates/serde_json) | `1.0` | High-performance JSON serialization and deserialization |
| [`hmac`](https://crates.io/crates/hmac) / [`sha2`](https://crates.io/crates/sha2) | `0.12` / `0.10` | Cryptographic HMAC-SHA256 request signature computation |
| [`hex`](https://crates.io/crates/hex) | `0.4` | Hexadecimal encoding for query signatures |
| [`dotenvy`](https://crates.io/crates/dotenvy) | `0.15` | Modern environment variable loading |
| [`chrono`](https://crates.io/crates/chrono) | `0.4` | Date/time management and log timestamp formatting |
| [`regex`](https://crates.io/crates/regex) | `1.10` | Symbol pattern matching (`^[A-Z]{2,10}USDT$`) |
| [`thiserror`](https://crates.io/crates/thiserror) | `1.0` | Custom error types derivation |
| [`wiremock`](https://crates.io/crates/wiremock) | `0.6` *(dev)* | HTTP mocking server for deterministic integration tests |

---

## Testing

The project contains 21 unit and integration tests covering input validation, HMAC signature verification, response parsing, and mock network calls.

Run all tests:

```bash
cargo test
```

Run tests with verbose stdout output:

```bash
cargo test -- --nocapture
```

---

## Output Examples

### Successful Order

```text
Placing Order:
Symbol: BTCUSDT
Side: BUY
Type: MARKET
Quantity: 0.01

Order Placed Successfully!
Order ID: 28545388698
Status: NEW
Executed Quantity: 0
Average Price: N/A
```

### Validation Failure (Fail-Fast)

```text
Placing Order:
Symbol: INVALID
Side: BUY
Type: MARKET
Quantity: 0.01

Order Failed!
Reason: Invalid symbol format: INVALID. Expected format: BTCUSDT, ETHUSDT (must end with USDT)
```

---

## Logging Format

All requests, server responses, and API errors are logged to `logs/trading_bot.log`:

```text
2026-08-18 13:38:23 | INFO | Binance Futures Testnet client initialized
2026-08-18 13:38:23 | INFO | Request: MARKET BUY BTCUSDT qty=0.001
2026-08-18 13:38:24 | INFO | Response: orderId=28545388698 status=NEW
2026-08-18 13:41:14 | INFO | Request: STOP_LIMIT SELL BTCUSDT qty=0.001 price=59000 stopPrice=60000
2026-08-18 13:41:15 | INFO | Response: orderId=1000000171276506 status=NEW
```

---

## License

MIT License
