use binance_trading_bot::client::{BinanceFuturesClient, BinanceOrderResponse, ClientError};
use binance_trading_bot::orders::{create_order, OrderResult};

#[test]
fn test_order_result_success_parsing() {
    let raw = BinanceOrderResponse {
        order_id: Some(123456789),
        symbol: Some("BTCUSDT".to_string()),
        status: Some("FILLED".to_string()),
        client_order_id: Some("test_id".to_string()),
        price: Some("0".to_string()),
        avg_price: Some("43125.50".to_string()),
        orig_qty: Some("0.01".to_string()),
        executed_qty: Some("0.01".to_string()),
        cum_quote: Some("431.255".to_string()),
        time_in_force: Some("GTC".to_string()),
        order_type: Some("MARKET".to_string()),
        side: Some("BUY".to_string()),
        stop_price: Some("0".to_string()),
        update_time: Some(1700000000000),
    };

    let result = OrderResult::success(raw);
    assert!(result.success);
    assert_eq!(result.order_id, Some(123456789));
    assert_eq!(result.status, Some("FILLED".to_string()));
    assert_eq!(result.avg_price, Some(43125.50));
    assert_eq!(result.executed_qty, Some(0.01));
    assert_eq!(result.error, None);
}

#[test]
fn test_order_result_zero_avg_price_parsing() {
    let raw = BinanceOrderResponse {
        order_id: Some(987654),
        symbol: Some("ETHUSDT".to_string()),
        status: Some("NEW".to_string()),
        client_order_id: Some("test_id".to_string()),
        price: Some("3500.00".to_string()),
        avg_price: Some("0".to_string()),
        orig_qty: Some("0.05".to_string()),
        executed_qty: Some("0".to_string()),
        cum_quote: Some("0".to_string()),
        time_in_force: Some("GTC".to_string()),
        order_type: Some("LIMIT".to_string()),
        side: Some("SELL".to_string()),
        stop_price: Some("0".to_string()),
        update_time: Some(1700000000000),
    };

    let result = OrderResult::success(raw);
    assert!(result.success);
    assert_eq!(result.avg_price, None); // Should normalize 0 to None (N/A)
    assert_eq!(result.executed_qty, Some(0.0));
}

#[tokio::test]
async fn test_create_order_validation_fail_fast() {
    // Should fail validation before even attempting client actions
    let client_res: Result<BinanceFuturesClient, ClientError> =
        Err(ClientError::MissingCredentials);

    let result = create_order(
        client_res,
        "INVALID",
        "BUY",
        "MARKET",
        0.01,
        None,
        None,
    )
    .await;

    assert!(!result.success);
    assert!(result
        .error
        .unwrap()
        .contains("Invalid symbol format: INVALID"));
}

#[tokio::test]
async fn test_create_order_missing_credentials() {
    let client_res: Result<BinanceFuturesClient, ClientError> =
        Err(ClientError::MissingCredentials);

    let result = create_order(
        client_res,
        "BTCUSDT",
        "BUY",
        "MARKET",
        0.01,
        None,
        None,
    )
    .await;

    assert!(!result.success);
    assert!(result
        .error
        .unwrap()
        .contains("API credentials not found"));
}
