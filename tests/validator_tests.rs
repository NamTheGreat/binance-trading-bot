use binance_trading_bot::validators::{
    validate_order_inputs, validate_order_type, validate_price, validate_quantity, validate_side,
    validate_stop_price, validate_symbol, OrderType, Side,
};

#[test]
fn test_validate_symbol_valid() {
    assert_eq!(validate_symbol("BTCUSDT").unwrap(), "BTCUSDT");
    assert_eq!(validate_symbol("btcusdt").unwrap(), "BTCUSDT");
    assert_eq!(validate_symbol(" ETHUSDT ").unwrap(), "ETHUSDT");
    assert_eq!(validate_symbol("DOGEUSDT").unwrap(), "DOGEUSDT");
}

#[test]
fn test_validate_symbol_invalid() {
    assert!(validate_symbol("").is_err());
    assert!(validate_symbol("   ").is_err());
    assert!(validate_symbol("BTC").is_err());
    assert!(validate_symbol("BTCBUSD").is_err());
    assert!(validate_symbol("INVALID_123_USDT").is_err());
    assert!(validate_symbol("A").is_err());
}

#[test]
fn test_validate_side_valid() {
    assert_eq!(validate_side("BUY").unwrap(), Side::Buy);
    assert_eq!(validate_side("buy").unwrap(), Side::Buy);
    assert_eq!(validate_side("SELL").unwrap(), Side::Sell);
    assert_eq!(validate_side("sell").unwrap(), Side::Sell);
    assert_eq!(validate_side(" Buy ").unwrap(), Side::Buy);
}

#[test]
fn test_validate_side_invalid() {
    assert!(validate_side("").is_err());
    assert!(validate_side("HOLD").is_err());
    assert!(validate_side("123").is_err());
}

#[test]
fn test_validate_order_type_valid() {
    assert_eq!(validate_order_type("MARKET").unwrap(), OrderType::Market);
    assert_eq!(validate_order_type("market").unwrap(), OrderType::Market);
    assert_eq!(validate_order_type("LIMIT").unwrap(), OrderType::Limit);
    assert_eq!(validate_order_type("limit").unwrap(), OrderType::Limit);
    assert_eq!(
        validate_order_type("STOP_LIMIT").unwrap(),
        OrderType::StopLimit
    );
    assert_eq!(
        validate_order_type("stop_limit").unwrap(),
        OrderType::StopLimit
    );
}

#[test]
fn test_validate_order_type_invalid() {
    assert!(validate_order_type("").is_err());
    assert!(validate_order_type("TRAILING_STOP").is_err());
    assert!(validate_order_type("UNKNOWN").is_err());
}

#[test]
fn test_validate_quantity_valid() {
    assert_eq!(validate_quantity(0.01).unwrap(), 0.01);
    assert_eq!(validate_quantity(100.0).unwrap(), 100.0);
}

#[test]
fn test_validate_quantity_invalid() {
    assert!(validate_quantity(0.0).is_err());
    assert!(validate_quantity(-1.5).is_err());
    assert!(validate_quantity(f64::NAN).is_err());
}

#[test]
fn test_validate_price() {
    // Market orders don't need price
    assert_eq!(validate_price(None, OrderType::Market).unwrap(), None);
    assert_eq!(validate_price(Some(100.0), OrderType::Market).unwrap(), None);

    // Limit orders require price > 0
    assert_eq!(
        validate_price(Some(3500.0), OrderType::Limit).unwrap(),
        Some(3500.0)
    );
    assert!(validate_price(None, OrderType::Limit).is_err());
    assert!(validate_price(Some(0.0), OrderType::Limit).is_err());
    assert!(validate_price(Some(-10.0), OrderType::Limit).is_err());

    // Stop-limit orders require price > 0
    assert_eq!(
        validate_price(Some(43000.0), OrderType::StopLimit).unwrap(),
        Some(43000.0)
    );
    assert!(validate_price(None, OrderType::StopLimit).is_err());
}

#[test]
fn test_validate_stop_price() {
    // Market and Limit don't need stop price
    assert_eq!(validate_stop_price(None, OrderType::Market).unwrap(), None);
    assert_eq!(validate_stop_price(None, OrderType::Limit).unwrap(), None);

    // Stop-limit requires stop price > 0
    assert_eq!(
        validate_stop_price(Some(42500.0), OrderType::StopLimit).unwrap(),
        Some(42500.0)
    );
    assert!(validate_stop_price(None, OrderType::StopLimit).is_err());
    assert!(validate_stop_price(Some(0.0), OrderType::StopLimit).is_err());
    assert!(validate_stop_price(Some(-100.0), OrderType::StopLimit).is_err());
}

#[test]
fn test_validate_order_inputs_success() {
    let market = validate_order_inputs("btcusdt", "buy", "market", 0.01, None, None).unwrap();
    assert_eq!(market.symbol, "BTCUSDT");
    assert_eq!(market.side, Side::Buy);
    assert_eq!(market.order_type, OrderType::Market);
    assert_eq!(market.quantity, 0.01);
    assert_eq!(market.price, None);
    assert_eq!(market.stop_price, None);

    let limit =
        validate_order_inputs("ethusdt", "sell", "limit", 0.5, Some(3500.0), None).unwrap();
    assert_eq!(limit.symbol, "ETHUSDT");
    assert_eq!(limit.side, Side::Sell);
    assert_eq!(limit.order_type, OrderType::Limit);
    assert_eq!(limit.price, Some(3500.0));

    let stop_limit = validate_order_inputs(
        "btcusdt",
        "sell",
        "stop_limit",
        0.01,
        Some(43000.0),
        Some(42500.0),
    )
    .unwrap();
    assert_eq!(stop_limit.order_type, OrderType::StopLimit);
    assert_eq!(stop_limit.price, Some(43000.0));
    assert_eq!(stop_limit.stop_price, Some(42500.0));
}
