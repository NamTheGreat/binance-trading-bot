"""Order business logic layer.

This module contains pure order logic. It:
- Calls the API client
- Parses responses into structured data
- Returns clean result dicts

It does NOT print or handle CLI concerns.
"""

from typing import Optional
from binance.exceptions import BinanceAPIException

from .client import BinanceFuturesClient
from .validators import validate_order_inputs, ValidationError


def _parse_order_response(response: dict) -> dict:
    """
    Parse raw API response into clean order result.
    
    Args:
        response: Raw API response dict.
        
    Returns:
        Structured order result dict.
    """
    # Handle average price (may be missing or '0' for pending orders)
    avg_price = response.get('avgPrice', '0')
    if avg_price and float(avg_price) > 0:
        avg_price = float(avg_price)
    else:
        avg_price = None
    
    return {
        'success': True,
        'order_id': response.get('orderId'),
        'status': response.get('status'),
        'executed_qty': float(response.get('executedQty', 0)),
        'avg_price': avg_price,
        'symbol': response.get('symbol'),
        'side': response.get('side'),
        'type': response.get('type'),
        'original_qty': float(response.get('origQty', 0)),
        'price': response.get('price'),
        'stop_price': response.get('stopPrice'),
        'time_in_force': response.get('timeInForce'),
    }


def _create_error_result(error_message: str) -> dict:
    """
    Create error result dict.
    
    Args:
        error_message: Error description.
        
    Returns:
        Error result dict.
    """
    return {
        'success': False,
        'error': error_message
    }


def create_market_order(
    symbol: str,
    side: str,
    quantity: float
) -> dict:
    """
    Create a market order.
    
    Args:
        symbol: Trading pair (e.g., BTCUSDT).
        side: Order side (BUY or SELL).
        quantity: Order quantity.
        
    Returns:
        Order result dict with success status and order details.
    """
    try:
        # Validate inputs
        validated = validate_order_inputs(
            symbol=symbol,
            side=side,
            order_type='MARKET',
            quantity=quantity
        )
        
        # Execute order
        client = BinanceFuturesClient()
        response = client.place_market_order(
            symbol=validated['symbol'],
            side=validated['side'],
            quantity=validated['quantity']
        )
        
        return _parse_order_response(response)
        
    except ValidationError as e:
        return _create_error_result(str(e))
    except BinanceAPIException as e:
        return _create_error_result(f"Binance API Error: {e.message}")
    except Exception as e:
        return _create_error_result(f"Unexpected error: {str(e)}")


def create_limit_order(
    symbol: str,
    side: str,
    quantity: float,
    price: float
) -> dict:
    """
    Create a limit order.
    
    Args:
        symbol: Trading pair (e.g., BTCUSDT).
        side: Order side (BUY or SELL).
        quantity: Order quantity.
        price: Limit price.
        
    Returns:
        Order result dict with success status and order details.
    """
    try:
        # Validate inputs
        validated = validate_order_inputs(
            symbol=symbol,
            side=side,
            order_type='LIMIT',
            quantity=quantity,
            price=price
        )
        
        # Execute order
        client = BinanceFuturesClient()
        response = client.place_limit_order(
            symbol=validated['symbol'],
            side=validated['side'],
            quantity=validated['quantity'],
            price=validated['price']
        )
        
        return _parse_order_response(response)
        
    except ValidationError as e:
        return _create_error_result(str(e))
    except BinanceAPIException as e:
        return _create_error_result(f"Binance API Error: {e.message}")
    except Exception as e:
        return _create_error_result(f"Unexpected error: {str(e)}")


def create_stop_limit_order(
    symbol: str,
    side: str,
    quantity: float,
    price: float,
    stop_price: float
) -> dict:
    """
    Create a stop-limit order.
    
    Args:
        symbol: Trading pair (e.g., BTCUSDT).
        side: Order side (BUY or SELL).
        quantity: Order quantity.
        price: Limit price (execution price).
        stop_price: Stop trigger price.
        
    Returns:
        Order result dict with success status and order details.
    """
    try:
        # Validate inputs
        validated = validate_order_inputs(
            symbol=symbol,
            side=side,
            order_type='STOP_LIMIT',
            quantity=quantity,
            price=price,
            stop_price=stop_price
        )
        
        # Execute order
        client = BinanceFuturesClient()
        response = client.place_stop_limit_order(
            symbol=validated['symbol'],
            side=validated['side'],
            quantity=validated['quantity'],
            price=validated['price'],
            stop_price=validated['stop_price']
        )
        
        return _parse_order_response(response)
        
    except ValidationError as e:
        return _create_error_result(str(e))
    except BinanceAPIException as e:
        return _create_error_result(f"Binance API Error: {e.message}")
    except Exception as e:
        return _create_error_result(f"Unexpected error: {str(e)}")


def create_order(
    symbol: str,
    side: str,
    order_type: str,
    quantity: float,
    price: Optional[float] = None,
    stop_price: Optional[float] = None
) -> dict:
    """
    Create an order of any supported type.
    
    This is the main entry point for order creation.
    Delegates to specific order type functions.
    
    Args:
        symbol: Trading pair (e.g., BTCUSDT).
        side: Order side (BUY or SELL).
        order_type: Order type (MARKET, LIMIT, STOP_LIMIT).
        quantity: Order quantity.
        price: Limit price (required for LIMIT/STOP_LIMIT).
        stop_price: Stop trigger price (required for STOP_LIMIT).
        
    Returns:
        Order result dict with success status and order details.
    """
    order_type = order_type.upper().strip()
    
    if order_type == 'MARKET':
        return create_market_order(symbol, side, quantity)
    elif order_type == 'LIMIT':
        return create_limit_order(symbol, side, quantity, price)
    elif order_type == 'STOP_LIMIT':
        return create_stop_limit_order(symbol, side, quantity, price, stop_price)
    else:
        return _create_error_result(
            f"Invalid order type: {order_type}. "
            "Must be MARKET, LIMIT, or STOP_LIMIT"
        )
