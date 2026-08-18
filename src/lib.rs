//! Binance Futures Trading Bot (Testnet) Library.
//!
//! Provides a modular, high-performance client and order orchestration library for Binance USDT-M Futures.

pub mod client;
pub mod logging;
pub mod orders;
pub mod validators;

pub use client::{BinanceFuturesClient, ClientError};
pub use orders::{create_limit_order, create_market_order, create_order, create_stop_limit_order, OrderResult};
pub use validators::{
    validate_order_inputs, validate_order_type, validate_price, validate_quantity, validate_side,
    validate_stop_price, validate_symbol, OrderType, Side, ValidatedOrderParams, ValidationError,
};
