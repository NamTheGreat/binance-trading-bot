# Binance Futures Trading Bot (Testnet)

A CLI-based Python trading bot for Binance Futures Testnet (USDT-M perpetual contracts).

## Overview

This bot provides a clean command-line interface for placing orders on the Binance Futures Testnet. It supports:
- **Market Orders** - Execute immediately at current market price
- **Limit Orders** - Execute at specified price or better
- **Stop-Limit Orders** - Trigger limit order when stop price is reached

## Prerequisites

- Python 3.9+
- Binance Futures Testnet account
- API keys from [testnet.binancefuture.com](https://testnet.binancefuture.com)

## Setup

### 1. Clone the Repository

```bash
git clone <repository-url>
cd trading_bot
```

### 2. Create Virtual Environment (Recommended)

```bash
python -m venv venv
# Windows
venv\Scripts\activate
# macOS/Linux
source venv/bin/activate
```

### 3. Install Dependencies

```bash
pip install -r requirements.txt
```

### 4. Configure API Keys

Copy the example environment file and add your testnet API keys:

```bash
cp .env.example .env
```

Edit `.env` and add your keys:
```
BINANCE_API_KEY=your_testnet_api_key_here
BINANCE_API_SECRET=your_testnet_api_secret_here
```

> ⚠️ **Important**: Never commit your `.env` file or share your API keys.

## Usage

### Market Order

Execute immediately at the current market price:

```bash
python cli.py --symbol BTCUSDT --side BUY --type MARKET --quantity 0.01
```

### Limit Order

Execute at a specified price or better:

```bash
python cli.py --symbol ETHUSDT --side SELL --type LIMIT --quantity 0.05 --price 3500
```

### Stop-Limit Order (Bonus Feature)

Trigger a limit order when the stop price is reached:

```bash
python cli.py --symbol BTCUSDT --side SELL --type STOP_LIMIT --quantity 0.01 --price 43000 --stop-price 42500
```

### Help

View all available options:

```bash
python cli.py --help
```

## Project Structure

```
trading_bot/
├── bot/
│   ├── __init__.py          # Package initialization
│   ├── client.py             # Binance API wrapper (testnet)
│   ├── orders.py             # Order business logic (pure functions)
│   ├── validators.py         # Input validation with clear errors
│   └── logging_config.py     # Centralized logging setup
├── logs/
│   └── trading_bot.log       # Order logs (generated at runtime)
├── cli.py                    # CLI entry point (argparse)
├── .env                      # API keys (gitignored)
├── .env.example              # Environment template
├── .gitignore                # Git exclusions
├── README.md                 # This file
└── requirements.txt          # Python dependencies
```

## Architecture

The bot follows a clean layered architecture:

| Layer | Module | Responsibility |
|-------|--------|----------------|
| CLI | `cli.py` | User interaction only |
| Validation | `validators.py` | Fail fast with clear errors |
| Business Logic | `orders.py` | Pure order logic |
| API Client | `client.py` | Binance API wrapper |

**No mixing concerns** — each layer has a single responsibility.

## Logging

All orders are logged to `logs/trading_bot.log` with timestamps:

```
2026-02-03 14:32:10 | INFO | Request: MARKET BUY BTCUSDT qty=0.01
2026-02-03 14:32:11 | INFO | Response: orderId=123456 status=FILLED executedQty=0.01 avgPrice=43125.50
2026-02-03 14:35:22 | INFO | Request: LIMIT SELL ETHUSDT qty=0.05 price=3500.00
2026-02-03 14:35:23 | INFO | Response: orderId=987654 status=NEW
```

## Output Format

### Successful Order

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

### Failed Order

```
Placing Order:
Symbol: INVALID
Side: BUY
Type: MARKET
Quantity: 0.01

Order Failed!
Reason: Invalid symbol format: INVALID. Expected format: BTCUSDT, ETHUSDT (must end with USDT)
```

## Assumptions

- **Testnet only**: This bot is configured for Binance Futures Testnet and will not work with real funds
- **USDT-M Futures**: Only USDT-margined perpetual contracts are supported
- **Order types**: MARKET, LIMIT, and STOP_LIMIT orders only
- **Time in Force**: LIMIT and STOP_LIMIT orders use GTC (Good Till Cancelled)

## Error Handling

The bot validates all inputs before sending to the API:
- Symbol must be valid format (e.g., BTCUSDT)
- Side must be BUY or SELL
- Quantity must be positive
- Price required for LIMIT orders
- Stop price required for STOP_LIMIT orders

Clear error messages are displayed for all validation failures.

## Dependencies

- `python-binance==1.0.19` - Official Binance API client
- `python-dotenv==1.0.0` - Environment variable management

## License

MIT License
