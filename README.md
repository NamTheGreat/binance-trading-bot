# Binance Futures Trading Bot (Testnet) - Rust Edition

A high-performance, type-safe CLI trading bot written in **Rust** for the **Binance Futures Testnet (USDT-M Perpetual Contracts)**.

---

## Features

- **Market Orders**: Execute immediately at current market price.
- **Limit Orders**: Execute at a specified limit price or better.
- **Stop-Limit Orders**: Trigger a limit order when the specified stop price is crossed.
- **Fail-Fast Input Validation**: Validates symbol format, order sides, quantities, and prices before hitting the network.
- **HMAC-SHA256 Authentication**: High-performance cryptographic signing for Binance Futures REST endpoints.
- **Centralized File Logging**: Automatic timestamped audit logs saved to `logs/trading_bot.log`.
- **Zero-Unwrap Clean Error Handling**: Formatted user-friendly output and standard process exit codes (0 for success, 1 for failure).
- **Extensive Test Coverage**: Unit tests and mock server integration tests.

---

## Prerequisites

- **Rust toolchain** (Rust 1.75+ and Cargo)
- **Binance Futures Testnet account**
- API keys from [testnet.binancefuture.com](https://testnet.binancefuture.com)

---

## Setup

### 1. Clone the Repository

```bash
git clone https://github.com/NamTheGreat/binance-trading-bot.git
cd binance-trading-bot
```

### 2. Configure API Keys

Copy the example environment file and add your Binance Futures Testnet credentials:

```bash
cp .env.example .env
```

Edit `.env`:
```env
BINANCE_API_KEY=your_testnet_api_key_here
BINANCE_API_SECRET=your_testnet_api_secret_here
```

> ⚠️ **Important**: Never commit your `.env` file or share your API secret keys.

### 3. Build the Project

```bash
cargo build --release
```

---

## Usage

You can run the bot using `cargo run --` or directly using the compiled binary at `./target/release/trading_bot`.

### 1. Market Order

Execute immediately at market price:

```bash
cargo run -- --symbol BTCUSDT --side BUY --type MARKET --quantity 0.01
```

Or using the release binary:
```bash
./target/release/trading_bot --symbol BTCUSDT --side BUY --type MARKET --quantity 0.01
```

### 2. Limit Order

Place a limit order with a specified price:

```bash
cargo run -- --symbol ETHUSDT --side SELL --type LIMIT --quantity 0.05 --price 3500
```

### 3. Stop-Limit Order

Trigger a limit order when stop price is reached:

```bash
cargo run -- --symbol BTCUSDT --side SELL --type STOP_LIMIT --quantity 0.01 --price 43000 --stop-price 42500
```

### 4. CLI Help

View all flags and parameters:

```bash
cargo run -- --help
```

---

## Architecture & Project Structure

The project adheres to a clean layered architecture with separation of concerns:

```
binance-trading-bot/
├── Cargo.toml               # Rust manifest and dependencies
├── src/
│   ├── main.rs              # CLI entry point (clap argument parsing & formatted output)
│   ├── lib.rs               # Library crate root and public API
│   ├── client.rs            # Binance Futures Testnet REST API client & HMAC-SHA256 signer
│   ├── orders.rs            # Order business logic and result models
│   ├── validators.rs        # Input validation & domain types (Fail Fast)
│   └── logging.rs           # Centralized file logging to logs/trading_bot.log
├── tests/
│   ├── validator_tests.rs   # Comprehensive validation test suite
│   ├── order_tests.rs       # Order response parsing and error handling tests
│   └── client_tests.rs      # HMAC signing & WireMock integration tests
├── logs/
│   └── trading_bot.log      # Timestamped audit logs
├── .env.example             # Environment template
├── .gitignore               # Git exclusions
└── README.md                # Documentation
```

### Layer Responsibilities

| Layer | Module | Responsibility |
|-------|--------|----------------|
| **CLI** | `src/main.rs` | User interaction, parsing CLI flags, rendering human-friendly output, exit codes |
| **Validation** | `src/validators.rs` | Fail-fast validation with explicit error types before network calls |
| **Business Logic** | `src/orders.rs` | Orchestrates client calls, parses responses into normalized `OrderResult` |
| **API Client** | `src/client.rs` | Raw HTTP client, HMAC-SHA256 request signing, and endpoint handling |
| **Logging** | `src/logging.rs` | Thread-safe formatted logging to `logs/trading_bot.log` |

---

## Running Tests

Run the full test suite (20 unit and integration tests):

```bash
cargo test
```

All tests run asynchronously with mocked Binance endpoints and deterministic assertions.

---

## Output Examples

### Successful Order Output

```
Placing Order:
Symbol: BTCUSDT
Side: BUY
Type: MARKET
Quantity: 0.01

Order Placed Successfully!
Order ID: 123456789
Status: FILLED
Executed Quantity: 0.01
Average Price: 43125.50
```

### Failed Validation / Error Output

```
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

All requests, responses, and errors are appended to `logs/trading_bot.log`:

```
2026-08-18 13:32:45 | INFO | Binance Futures Testnet client initialized
2026-08-18 13:32:45 | INFO | Request: MARKET BUY BTCUSDT qty=0.01
2026-08-18 13:32:46 | INFO | Response: orderId=123456789 status=FILLED executedQty=0.01 avgPrice=43125.50
```

---

## License

MIT License
