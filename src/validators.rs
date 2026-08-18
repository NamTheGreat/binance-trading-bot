//! Input validation for trading bot commands.
//!
//! All validators return a `Result` with `ValidationError` for invalid input.
//! This enables fail-fast behavior with user-friendly error messages matching the original Python bot.

use regex::Regex;
use std::fmt;
use std::sync::LazyLock;
use thiserror::Error;

/// Custom error type for validation failures.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ValidationError {
    #[error("{0}")]
    Message(String),
}

impl ValidationError {
    pub fn new(msg: impl Into<String>) -> Self {
        ValidationError::Message(msg.into())
    }
}

/// Order side: BUY or SELL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Side {
    Buy,
    Sell,
}

impl fmt::Display for Side {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Side::Buy => write!(f, "BUY"),
            Side::Sell => write!(f, "SELL"),
        }
    }
}

/// Order type: MARKET, LIMIT, or STOP_LIMIT.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OrderType {
    Market,
    Limit,
    StopLimit,
}

impl fmt::Display for OrderType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderType::Market => write!(f, "MARKET"),
            OrderType::Limit => write!(f, "LIMIT"),
            OrderType::StopLimit => write!(f, "STOP_LIMIT"),
        }
    }
}

/// Validated order parameters ready for submission.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidatedOrderParams {
    pub symbol: String,
    pub side: Side,
    pub order_type: OrderType,
    pub quantity: f64,
    pub price: Option<f64>,
    pub stop_price: Option<f64>,
}

static SYMBOL_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Z]{2,10}USDT$").expect("Invalid static regex pattern"));

/// Validate trading pair symbol format.
///
/// Must be alphanumeric, 2-10 characters, and end with USDT.
pub fn validate_symbol(symbol: &str) -> Result<String, ValidationError> {
    let trimmed = symbol.trim();
    if trimmed.is_empty() {
        return Err(ValidationError::new(
            "Symbol is required. Expected format: BTCUSDT",
        ));
    }

    let upper = trimmed.to_uppercase();

    if !SYMBOL_REGEX.is_match(&upper) {
        return Err(ValidationError::new(format!(
            "Invalid symbol format: {upper}. Expected format: BTCUSDT, ETHUSDT (must end with USDT)"
        )));
    }

    Ok(upper)
}

/// Validate order side (BUY or SELL, case-insensitive).
pub fn validate_side(side: &str) -> Result<Side, ValidationError> {
    let trimmed = side.trim();
    if trimmed.is_empty() {
        return Err(ValidationError::new("Side is required. Must be BUY or SELL"));
    }

    match trimmed.to_uppercase().as_str() {
        "BUY" => Ok(Side::Buy),
        "SELL" => Ok(Side::Sell),
        other => Err(ValidationError::new(format!(
            "Invalid side: {other}. Must be BUY or SELL"
        ))),
    }
}

/// Validate order type (MARKET, LIMIT, STOP_LIMIT, case-insensitive).
pub fn validate_order_type(order_type: &str) -> Result<OrderType, ValidationError> {
    let trimmed = order_type.trim();
    if trimmed.is_empty() {
        return Err(ValidationError::new(
            "Order type is required. Must be MARKET, LIMIT, or STOP_LIMIT",
        ));
    }

    match trimmed.to_uppercase().as_str() {
        "MARKET" => Ok(OrderType::Market),
        "LIMIT" => Ok(OrderType::Limit),
        "STOP_LIMIT" | "STOPLIMIT" | "STOP-LIMIT" => Ok(OrderType::StopLimit),
        other => Err(ValidationError::new(format!(
            "Invalid order type: {other}. Must be one of: MARKET, LIMIT, STOP_LIMIT"
        ))),
    }
}

/// Validate order quantity (must be > 0).
pub fn validate_quantity(quantity: f64) -> Result<f64, ValidationError> {
    if quantity.is_nan() || quantity.is_infinite() {
        return Err(ValidationError::new(
            "Invalid quantity: NaN/Infinite. Must be a valid positive number",
        ));
    }

    if quantity <= 0.0 {
        return Err(ValidationError::new(format!(
            "Invalid quantity: {quantity}. Must be greater than 0"
        )));
    }

    Ok(quantity)
}

/// Validate price for LIMIT and STOP_LIMIT orders.
pub fn validate_price(
    price: Option<f64>,
    order_type: OrderType,
) -> Result<Option<f64>, ValidationError> {
    match order_type {
        OrderType::Market => Ok(None),
        OrderType::Limit | OrderType::StopLimit => match price {
            None => Err(ValidationError::new(format!(
                "Price is required for {order_type} orders"
            ))),
            Some(p) if p.is_nan() || p.is_infinite() || p <= 0.0 => Err(ValidationError::new(
                format!("Invalid price: {p}. Must be greater than 0"),
            )),
            Some(p) => Ok(Some(p)),
        },
    }
}

/// Validate stop price for STOP_LIMIT orders.
pub fn validate_stop_price(
    stop_price: Option<f64>,
    order_type: OrderType,
) -> Result<Option<f64>, ValidationError> {
    match order_type {
        OrderType::Market | OrderType::Limit => Ok(None),
        OrderType::StopLimit => match stop_price {
            None => Err(ValidationError::new(
                "Stop price is required for STOP_LIMIT orders",
            )),
            Some(p) if p.is_nan() || p.is_infinite() || p <= 0.0 => Err(ValidationError::new(
                format!("Invalid stop price: {p}. Must be greater than 0"),
            )),
            Some(p) => Ok(Some(p)),
        },
    }
}

/// Validate all order inputs and return validated parameters.
pub fn validate_order_inputs(
    symbol: &str,
    side: &str,
    order_type: &str,
    quantity: f64,
    price: Option<f64>,
    stop_price: Option<f64>,
) -> Result<ValidatedOrderParams, ValidationError> {
    let valid_symbol = validate_symbol(symbol)?;
    let valid_side = validate_side(side)?;
    let valid_type = validate_order_type(order_type)?;
    let valid_qty = validate_quantity(quantity)?;
    let valid_price = validate_price(price, valid_type)?;
    let valid_stop_price = validate_stop_price(stop_price, valid_type)?;

    Ok(ValidatedOrderParams {
        symbol: valid_symbol,
        side: valid_side,
        order_type: valid_type,
        quantity: valid_qty,
        price: valid_price,
        stop_price: valid_stop_price,
    })
}
