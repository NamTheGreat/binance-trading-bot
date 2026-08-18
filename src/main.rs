//! Binance Futures Trading Bot CLI in Rust.
//!
//! Command-line interface for placing orders on Binance Futures Testnet.
//! This module handles user interaction, argument parsing, and formatted output.

use clap::Parser;
use std::process::ExitCode;

use binance_trading_bot::client::BinanceFuturesClient;
use binance_trading_bot::logging::init_logger;
use binance_trading_bot::orders::{create_order, OrderResult};

#[derive(Parser, Debug)]
#[command(
    name = "trading_bot",
    about = "Binance Futures Trading Bot (Testnet)",
    after_help = r#"Examples:
  Market Order:
    cargo run -- --symbol BTCUSDT --side BUY --type MARKET --quantity 0.01

  Limit Order:
    cargo run -- --symbol ETHUSDT --side SELL --type LIMIT --quantity 0.05 --price 3500

  Stop-Limit Order:
    cargo run -- --symbol BTCUSDT --side SELL --type STOP_LIMIT --quantity 0.01 --price 43000 --stop-price 42500
"#
)]
struct Args {
    /// Trading pair symbol (e.g., BTCUSDT, ETHUSDT)
    #[arg(long)]
    symbol: String,

    /// Order side: BUY or SELL
    #[arg(long)]
    side: String,

    /// Order type: MARKET, LIMIT, or STOP_LIMIT
    #[arg(long = "type")]
    order_type: String,

    /// Order quantity (e.g., 0.01 for BTC)
    #[arg(long)]
    quantity: f64,

    /// Limit price (required for LIMIT and STOP_LIMIT orders)
    #[arg(long)]
    price: Option<f64>,

    /// Stop trigger price (required for STOP_LIMIT orders)
    #[arg(long = "stop-price")]
    stop_price: Option<f64>,
}

fn print_order_request(args: &Args) {
    println!("\nPlacing Order:");
    println!("Symbol: {}", args.symbol.to_uppercase());
    println!("Side: {}", args.side.to_uppercase());
    println!("Type: {}", args.order_type.to_uppercase());
    println!("Quantity: {}", args.quantity);

    if let Some(price) = args.price {
        println!("Price: {price}");
    }

    if let Some(stop_price) = args.stop_price {
        println!("Stop Price: {stop_price}");
    }

    println!();
}

fn print_order_success(result: &OrderResult) {
    println!("Order Placed Successfully!");
    if let Some(id) = result.order_id {
        println!("Order ID: {id}");
    }
    if let Some(status) = &result.status {
        println!("Status: {status}");
    }
    if let Some(qty) = result.executed_qty {
        println!("Executed Quantity: {qty}");
    }

    if let Some(avg_price) = result.avg_price {
        println!("Average Price: {avg_price}");
    } else {
        println!("Average Price: N/A");
    }
}

fn print_order_error(result: &OrderResult) {
    println!("Order Failed!");
    if let Some(error) = &result.error {
        println!("Reason: {error}");
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    // Initialize logging (logs to logs/trading_bot.log)
    let _ = init_logger();

    let args = Args::parse();

    // Print order request details
    print_order_request(&args);

    // Initialize client (reads .env)
    let client_res = BinanceFuturesClient::from_env();

    // Execute order
    let result = create_order(
        client_res,
        &args.symbol,
        &args.side,
        &args.order_type,
        args.quantity,
        args.price,
        args.stop_price,
    )
    .await;

    // Print result
    if result.success {
        print_order_success(&result);
        ExitCode::SUCCESS
    } else {
        print_order_error(&result);
        ExitCode::FAILURE
    }
}
