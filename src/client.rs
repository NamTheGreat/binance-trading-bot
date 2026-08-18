//! Binance Futures Testnet API client wrapper.
//!
//! This module handles all direct API interactions with Binance Futures Testnet.
//! Handles authentication via API key headers and HMAC-SHA256 signatures.

use hmac::{Hmac, Mac};
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::time::{SystemTime, UNIX_EPOCH};
use thiserror::Error;

type HmacSha256 = Hmac<Sha256>;

pub const DEFAULT_TESTNET_URL: &str = "https://testnet.binancefuture.com";

#[derive(Debug, Error)]
pub enum ClientError {
    #[error("API credentials not found. Please configure BINANCE_API_KEY and BINANCE_API_SECRET in .env file")]
    MissingCredentials,

    #[error("Binance API Error: {0}")]
    BinanceApi(String),

    #[error("HTTP request error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("JSON deserialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Unexpected error: {0}")]
    Other(String),
}

/// Raw Binance API error response structure.
#[derive(Debug, Deserialize, Serialize)]
pub struct BinanceErrorResponse {
    pub code: i64,
    pub msg: String,
}

/// Raw Binance Futures Order API response.
///
/// Supports both `/fapi/v1/order` and `/fapi/v1/algoOrder` response formats.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BinanceOrderResponse {
    #[serde(alias = "algoId", rename = "orderId")]
    pub order_id: Option<i64>,
    pub symbol: Option<String>,
    #[serde(alias = "algoStatus")]
    pub status: Option<String>,
    #[serde(alias = "clientAlgoId", rename = "clientOrderId")]
    pub client_order_id: Option<String>,
    pub price: Option<String>,
    #[serde(rename = "avgPrice")]
    pub avg_price: Option<String>,
    #[serde(alias = "totalQty", rename = "origQty")]
    pub orig_qty: Option<String>,
    #[serde(rename = "executedQty")]
    pub executed_qty: Option<String>,
    #[serde(rename = "cumQuote")]
    pub cum_quote: Option<String>,
    #[serde(rename = "timeInForce")]
    pub time_in_force: Option<String>,
    #[serde(alias = "orderType", rename = "type")]
    pub order_type: Option<String>,
    pub side: Option<String>,
    #[serde(rename = "stopPrice")]
    pub stop_price: Option<String>,
    #[serde(rename = "updateTime")]
    pub update_time: Option<i64>,
}

/// Helper function to format float values cleanly without scientific notation.
pub fn format_float(val: f64) -> String {
    let s = format!("{val:.8}");
    let trimmed = s.trim_end_matches('0');
    if trimmed.ends_with('.') {
        trimmed.trim_end_matches('.').to_string()
    } else {
        trimmed.to_string()
    }
}

/// Binance Futures Testnet client.
pub struct BinanceFuturesClient {
    api_key: String,
    api_secret: String,
    base_url: String,
    http_client: reqwest::Client,
}

impl BinanceFuturesClient {
    /// Initialize client from environment variables (`BINANCE_API_KEY`, `BINANCE_API_SECRET`).
    pub fn from_env() -> Result<Self, ClientError> {
        dotenvy::dotenv().ok();

        let api_key = std::env::var("BINANCE_API_KEY").map_err(|_| ClientError::MissingCredentials)?;
        let api_secret =
            std::env::var("BINANCE_API_SECRET").map_err(|_| ClientError::MissingCredentials)?;

        if api_key.trim().is_empty() || api_secret.trim().is_empty() {
            return Err(ClientError::MissingCredentials);
        }

        Self::new(api_key, api_secret, DEFAULT_TESTNET_URL.to_string())
    }

    /// Initialize client with explicit credentials and custom base URL.
    pub fn new(api_key: String, api_secret: String, base_url: String) -> Result<Self, ClientError> {
        let mut headers = HeaderMap::new();
        headers.insert(
            "X-MBX-APIKEY",
            HeaderValue::from_str(&api_key).map_err(|e| ClientError::Other(e.to_string()))?,
        );
        headers.insert(
            "Content-Type",
            HeaderValue::from_static("application/x-www-form-urlencoded"),
        );

        let http_client = reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .map_err(ClientError::Network)?;

        log::info!("Binance Futures Testnet client initialized");

        Ok(Self {
            api_key,
            api_secret,
            base_url,
            http_client,
        })
    }

    /// Get configured API key.
    pub fn api_key(&self) -> &str {
        &self.api_key
    }

    /// Get configured base URL.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Calculate HMAC-SHA256 signature for a query string.
    pub fn sign_query(&self, query: &str) -> String {
        let mut mac = HmacSha256::new_from_slice(self.api_secret.as_bytes())
            .expect("HMAC can take key of any size");
        mac.update(query.as_bytes());
        let result = mac.finalize();
        hex::encode(result.into_bytes())
    }

    /// Get current UNIX timestamp in milliseconds.
    pub fn current_timestamp_ms() -> u128 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards")
            .as_millis()
    }

    /// Place a MARKET order.
    pub async fn place_market_order(
        &self,
        symbol: &str,
        side: &str,
        quantity: f64,
    ) -> Result<BinanceOrderResponse, ClientError> {
        log::info!("Request: MARKET {side} {symbol} qty={quantity}");

        let qty_str = format_float(quantity);
        let timestamp = Self::current_timestamp_ms();
        let query = format!(
            "symbol={symbol}&side={side}&type=MARKET&quantity={qty_str}&recvWindow=5000&timestamp={timestamp}"
        );
        let signature = self.sign_query(&query);
        let full_query = format!("{query}&signature={signature}");

        let url = format!("{}/fapi/v1/order?{full_query}", self.base_url);
        self.send_order_post(&url).await
    }

    /// Place a LIMIT order.
    pub async fn place_limit_order(
        &self,
        symbol: &str,
        side: &str,
        quantity: f64,
        price: f64,
    ) -> Result<BinanceOrderResponse, ClientError> {
        log::info!("Request: LIMIT {side} {symbol} qty={quantity} price={price}");

        let qty_str = format_float(quantity);
        let price_str = format_float(price);
        let timestamp = Self::current_timestamp_ms();
        let query = format!(
            "symbol={symbol}&side={side}&type=LIMIT&quantity={qty_str}&price={price_str}&timeInForce=GTC&recvWindow=5000&timestamp={timestamp}"
        );
        let signature = self.sign_query(&query);
        let full_query = format!("{query}&signature={signature}");

        let url = format!("{}/fapi/v1/order?{full_query}", self.base_url);
        self.send_order_post(&url).await
    }

    /// Place a STOP_LIMIT order.
    ///
    /// Automatically routes conditional orders to `/fapi/v1/algoOrder` (Binance Futures Algo Order Service)
    /// with fallback to `/fapi/v1/order`.
    pub async fn place_stop_limit_order(
        &self,
        symbol: &str,
        side: &str,
        quantity: f64,
        price: f64,
        stop_price: f64,
    ) -> Result<BinanceOrderResponse, ClientError> {
        log::info!(
            "Request: STOP_LIMIT {side} {symbol} qty={quantity} price={price} stopPrice={stop_price}"
        );

        let qty_str = format_float(quantity);
        let price_str = format_float(price);
        let stop_price_str = format_float(stop_price);
        let timestamp = Self::current_timestamp_ms();

        // 1. Try Algo Order API with triggerPrice (Mandated by Binance Futures since late 2025 for conditional orders)
        let algo_query = format!(
            "algoType=CONDITIONAL&symbol={symbol}&side={side}&type=STOP&quantity={qty_str}&price={price_str}&triggerPrice={stop_price_str}&stopPrice={stop_price_str}&timeInForce=GTC&recvWindow=5000&timestamp={timestamp}"
        );
        let algo_sig = self.sign_query(&algo_query);
        let full_algo_query = format!("{algo_query}&signature={algo_sig}");
        let algo_url = format!("{}/fapi/v1/algoOrder?{full_algo_query}", self.base_url);

        match self.send_order_post(&algo_url).await {
            Ok(resp) => Ok(resp),
            Err(algo_err) => {
                // 2. Fallback to standard endpoint if needed
                let legacy_query = format!(
                    "symbol={symbol}&side={side}&type=STOP&quantity={qty_str}&price={price_str}&stopPrice={stop_price_str}&timeInForce=GTC&recvWindow=5000&timestamp={timestamp}"
                );
                let legacy_sig = self.sign_query(&legacy_query);
                let full_legacy_query = format!("{legacy_query}&signature={legacy_sig}");
                let legacy_url = format!("{}/fapi/v1/order?{full_legacy_query}", self.base_url);

                match self.send_order_post(&legacy_url).await {
                    Ok(resp) => Ok(resp),
                    Err(_) => Err(algo_err),
                }
            }
        }
    }

    /// Internal POST helper for order placement.
    async fn send_order_post(&self, url: &str) -> Result<BinanceOrderResponse, ClientError> {
        let response = self.http_client.post(url).send().await?;

        let status = response.status();
        let body = response.text().await?;

        if !status.is_success() {
            if let Ok(err_resp) = serde_json::from_str::<BinanceErrorResponse>(&body) {
                log::error!("API Error: {}", err_resp.msg);
                return Err(ClientError::BinanceApi(err_resp.msg));
            } else {
                log::error!("API Error: {}", body);
                return Err(ClientError::BinanceApi(format!(
                    "HTTP {status} - {body}"
                )));
            }
        }

        let order_response: BinanceOrderResponse = serde_json::from_str(&body)?;

        let avg_price_str = order_response.avg_price.as_deref().unwrap_or("0");
        let avg_price_f64: f64 = avg_price_str.parse().unwrap_or(0.0);

        if avg_price_f64 > 0.0 {
            log::info!(
                "Response: orderId={} status={} executedQty={} avgPrice={}",
                order_response.order_id.unwrap_or(0),
                order_response.status.as_deref().unwrap_or("UNKNOWN"),
                order_response.executed_qty.as_deref().unwrap_or("0"),
                avg_price_str
            );
        } else {
            log::info!(
                "Response: orderId={} status={}",
                order_response.order_id.unwrap_or(0),
                order_response.status.as_deref().unwrap_or("UNKNOWN")
            );
        }

        Ok(order_response)
    }

    /// Get current server time from Binance Futures.
    pub async fn get_server_time(&self) -> Result<u64, ClientError> {
        #[derive(Deserialize)]
        struct ServerTimeResponse {
            #[serde(rename = "serverTime")]
            server_time: u64,
        }

        let url = format!("{}/fapi/v1/time", self.base_url);
        let res = self
            .http_client
            .get(&url)
            .send()
            .await?
            .json::<ServerTimeResponse>()
            .await?;
        Ok(res.server_time)
    }
}
