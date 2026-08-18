//! Order business logic layer.
//!
//! This module contains pure order logic. It:
//! - Calls the API client
//! - Parses responses into structured data
//! - Returns clean result structs
//!
//! It does NOT print or handle CLI concerns directly.

use serde::{Deserialize, Serialize};

use crate::client::{BinanceFuturesClient, BinanceOrderResponse, ClientError};
use crate::validators::{validate_order_inputs, Side, ValidationError};

/// Structured result of an order placement attempt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderResult {
    pub success: bool,
    pub order_id: Option<i64>,
    pub status: Option<String>,
    pub executed_qty: Option<f64>,
    pub avg_price: Option<f64>,
    pub symbol: Option<String>,
    pub side: Option<String>,
    pub order_type: Option<String>,
    pub original_qty: Option<f64>,
    pub price: Option<String>,
    pub stop_price: Option<String>,
    pub time_in_force: Option<String>,
    pub error: Option<String>,
}

impl OrderResult {
    /// Create a success result from a Binance order response.
    pub fn success(response: BinanceOrderResponse) -> Self {
        let avg_price = response
            .avg_price
            .as_deref()
            .and_then(|p| p.parse::<f64>().ok())
            .filter(|&p| p > 0.0);

        let executed_qty = response
            .executed_qty
            .as_deref()
            .and_then(|q| q.parse::<f64>().ok())
            .unwrap_or(0.0);

        let original_qty = response
            .orig_qty
            .as_deref()
            .and_then(|q| q.parse::<f64>().ok())
            .unwrap_or(0.0);

        Self {
            success: true,
            order_id: response.order_id,
            status: response.status,
            executed_qty: Some(executed_qty),
            avg_price,
            symbol: response.symbol,
            side: response.side,
            order_type: response.order_type,
            original_qty: Some(original_qty),
            price: response.price,
            stop_price: response.stop_price,
            time_in_force: response.time_in_force,
            error: None,
        }
    }

    /// Create an error result from an error message.
    pub fn error(error_message: impl Into<String>) -> Self {
        Self {
            success: false,
            order_id: None,
            status: None,
            executed_qty: None,
            avg_price: None,
            symbol: None,
            side: None,
            order_type: None,
            original_qty: None,
            price: None,
            stop_price: None,
            time_in_force: None,
            error: Some(error_message.into()),
        }
    }
}

/// Create a market order.
pub async fn create_market_order(
    client: &BinanceFuturesClient,
    symbol: &str,
    side: Side,
    quantity: f64,
) -> OrderResult {
    match client
        .place_market_order(symbol, &side.to_string(), quantity)
        .await
    {
        Ok(resp) => OrderResult::success(resp),
        Err(ClientError::BinanceApi(msg)) => OrderResult::error(format!("Binance API Error: {msg}")),
        Err(e) => OrderResult::error(format!("Unexpected error: {e}")),
    }
}

/// Create a limit order.
pub async fn create_limit_order(
    client: &BinanceFuturesClient,
    symbol: &str,
    side: Side,
    quantity: f64,
    price: f64,
) -> OrderResult {
    match client
        .place_limit_order(symbol, &side.to_string(), quantity, price)
        .await
    {
        Ok(resp) => OrderResult::success(resp),
        Err(ClientError::BinanceApi(msg)) => OrderResult::error(format!("Binance API Error: {msg}")),
        Err(e) => OrderResult::error(format!("Unexpected error: {e}")),
    }
}

/// Create a stop-limit order.
pub async fn create_stop_limit_order(
    client: &BinanceFuturesClient,
    symbol: &str,
    side: Side,
    quantity: f64,
    price: f64,
    stop_price: f64,
) -> OrderResult {
    match client
        .place_stop_limit_order(symbol, &side.to_string(), quantity, price, stop_price)
        .await
    {
        Ok(resp) => OrderResult::success(resp),
        Err(ClientError::BinanceApi(msg)) => OrderResult::error(format!("Binance API Error: {msg}")),
        Err(e) => OrderResult::error(format!("Unexpected error: {e}")),
    }
}

/// Create an order of any supported type after validating inputs.
///
/// This is the main entry point for order execution.
pub async fn create_order(
    client_res: Result<BinanceFuturesClient, ClientError>,
    symbol: &str,
    side: &str,
    order_type: &str,
    quantity: f64,
    price: Option<f64>,
    stop_price: Option<f64>,
) -> OrderResult {
    // 1. Validate inputs first (Fail Fast)
    let validated = match validate_order_inputs(symbol, side, order_type, quantity, price, stop_price) {
        Ok(params) => params,
        Err(ValidationError::Message(msg)) => return OrderResult::error(msg),
    };

    // 2. Check client initialization
    let client = match client_res {
        Ok(c) => c,
        Err(ClientError::MissingCredentials) => {
            return OrderResult::error(
                "API credentials not found. Please configure BINANCE_API_KEY and BINANCE_API_SECRET in .env file",
            );
        }
        Err(e) => return OrderResult::error(format!("Failed to initialize client: {e}")),
    };

    // 3. Delegate to specific order type handler
    match validated.order_type {
        crate::validators::OrderType::Market => {
            create_market_order(&client, &validated.symbol, validated.side, validated.quantity).await
        }
        crate::validators::OrderType::Limit => {
            create_limit_order(
                &client,
                &validated.symbol,
                validated.side,
                validated.quantity,
                validated.price.unwrap(),
            )
            .await
        }
        crate::validators::OrderType::StopLimit => {
            create_stop_limit_order(
                &client,
                &validated.symbol,
                validated.side,
                validated.quantity,
                validated.price.unwrap(),
                validated.stop_price.unwrap(),
            )
            .await
        }
    }
}
