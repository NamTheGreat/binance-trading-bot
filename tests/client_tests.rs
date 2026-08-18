use binance_trading_bot::client::{format_float, BinanceFuturesClient};
use binance_trading_bot::validators::Side;
use binance_trading_bot::{create_limit_order, create_market_order, create_stop_limit_order};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[test]
fn test_format_float() {
    assert_eq!(format_float(0.01), "0.01");
    assert_eq!(format_float(3500.0), "3500");
    assert_eq!(format_float(0.00000001), "0.00000001");
    assert_eq!(format_float(43125.5), "43125.5");
}

#[test]
fn test_signature_generation() {
    let client = BinanceFuturesClient::new(
        "test_api_key".to_string(),
        "test_api_secret".to_string(),
        "http://localhost".to_string(),
    )
    .unwrap();

    let query = "symbol=BTCUSDT&side=BUY&type=MARKET&quantity=0.01&timestamp=1675432330000";
    let sig = client.sign_query(query);

    // Verify deterministic HMAC-SHA256
    assert!(!sig.is_empty());
    assert_eq!(sig.len(), 64);
    assert_eq!(client.sign_query(query), sig);
}

#[tokio::test]
async fn test_place_market_order_mock() {
    let mock_server = MockServer::start().await;

    let mock_response_json = r#"{
        "orderId": 987654321,
        "symbol": "BTCUSDT",
        "status": "FILLED",
        "clientOrderId": "test_order",
        "price": "0",
        "avgPrice": "43125.50",
        "origQty": "0.01",
        "executedQty": "0.01",
        "cumQuote": "431.255",
        "timeInForce": "GTC",
        "type": "MARKET",
        "side": "BUY",
        "stopPrice": "0",
        "updateTime": 1700000000000
    }"#;

    Mock::given(method("POST"))
        .and(path("/fapi/v1/order"))
        .and(query_param("symbol", "BTCUSDT"))
        .and(query_param("side", "BUY"))
        .and(query_param("type", "MARKET"))
        .and(query_param("quantity", "0.01"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(mock_response_json)
                .insert_header("content-type", "application/json"),
        )
        .mount(&mock_server)
        .await;

    let client = BinanceFuturesClient::new(
        "mock_key".to_string(),
        "mock_secret".to_string(),
        mock_server.uri(),
    )
    .unwrap();

    let result = create_market_order(&client, "BTCUSDT", Side::Buy, 0.01).await;
    assert!(result.success);
    assert_eq!(result.order_id, Some(987654321));
    assert_eq!(result.status, Some("FILLED".to_string()));
    assert_eq!(result.avg_price, Some(43125.50));
    assert_eq!(result.executed_qty, Some(0.01));
}

#[tokio::test]
async fn test_place_limit_order_mock() {
    let mock_server = MockServer::start().await;

    let mock_response_json = r#"{
        "orderId": 11223344,
        "symbol": "ETHUSDT",
        "status": "NEW",
        "clientOrderId": "test_limit",
        "price": "3500.00",
        "avgPrice": "0",
        "origQty": "0.05",
        "executedQty": "0",
        "cumQuote": "0",
        "timeInForce": "GTC",
        "type": "LIMIT",
        "side": "SELL",
        "stopPrice": "0",
        "updateTime": 1700000000000
    }"#;

    Mock::given(method("POST"))
        .and(path("/fapi/v1/order"))
        .and(query_param("symbol", "ETHUSDT"))
        .and(query_param("side", "SELL"))
        .and(query_param("type", "LIMIT"))
        .and(query_param("quantity", "0.05"))
        .and(query_param("price", "3500"))
        .and(query_param("timeInForce", "GTC"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(mock_response_json)
                .insert_header("content-type", "application/json"),
        )
        .mount(&mock_server)
        .await;

    let client = BinanceFuturesClient::new(
        "mock_key".to_string(),
        "mock_secret".to_string(),
        mock_server.uri(),
    )
    .unwrap();

    let result = create_limit_order(&client, "ETHUSDT", Side::Sell, 0.05, 3500.0).await;
    assert!(result.success);
    assert_eq!(result.order_id, Some(11223344));
    assert_eq!(result.status, Some("NEW".to_string()));
    assert_eq!(result.avg_price, None);
}

#[tokio::test]
async fn test_place_stop_limit_order_algo_mock() {
    let mock_server = MockServer::start().await;

    let mock_response_json = r#"{
        "algoId": 1000000171276506,
        "clientAlgoId": "test_algo",
        "algoStatus": "NEW",
        "symbol": "BTCUSDT",
        "side": "SELL",
        "type": "STOP",
        "price": "59000.00",
        "triggerPrice": "60000.00",
        "totalQty": "0.01",
        "executedQty": "0",
        "timeInForce": "GTC"
    }"#;

    Mock::given(method("POST"))
        .and(path("/fapi/v1/algoOrder"))
        .and(query_param("algoType", "CONDITIONAL"))
        .and(query_param("symbol", "BTCUSDT"))
        .and(query_param("side", "SELL"))
        .and(query_param("type", "STOP"))
        .and(query_param("quantity", "0.01"))
        .and(query_param("price", "59000"))
        .and(query_param("triggerPrice", "60000"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(mock_response_json)
                .insert_header("content-type", "application/json"),
        )
        .mount(&mock_server)
        .await;

    let client = BinanceFuturesClient::new(
        "mock_key".to_string(),
        "mock_secret".to_string(),
        mock_server.uri(),
    )
    .unwrap();

    let result =
        create_stop_limit_order(&client, "BTCUSDT", Side::Sell, 0.01, 59000.0, 60000.0).await;
    assert!(result.success);
    assert_eq!(result.order_id, Some(1000000171276506));
    assert_eq!(result.status, Some("NEW".to_string()));
}

#[tokio::test]
async fn test_binance_api_error_response() {
    let mock_server = MockServer::start().await;

    let mock_error_json = r#"{
        "code": -1121,
        "msg": "Invalid symbol."
    }"#;

    Mock::given(method("POST"))
        .and(path("/fapi/v1/order"))
        .respond_with(
            ResponseTemplate::new(400)
                .set_body_string(mock_error_json)
                .insert_header("content-type", "application/json"),
        )
        .mount(&mock_server)
        .await;

    let client = BinanceFuturesClient::new(
        "mock_key".to_string(),
        "mock_secret".to_string(),
        mock_server.uri(),
    )
    .unwrap();

    let result = create_market_order(&client, "BTCUSDT", Side::Buy, 0.01).await;
    assert!(!result.success);
    assert_eq!(result.error, Some("Binance API Error: Invalid symbol.".to_string()));
}
