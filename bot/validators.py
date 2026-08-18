"""Input validation for trading bot commands.

All validators raise ValueError with clear messages for invalid input.
This enables fail-fast behavior with user-friendly error messages.
"""

import re
from typing import Optional


class ValidationError(ValueError):
    """Custom exception for validation errors with clear messages."""
    pass


def validate_symbol(symbol: str) -> str:
    """
    Validate trading pair symbol format.
    
    Args:
        symbol: Trading pair symbol (e.g., BTCUSDT)
        
    Returns:
        Uppercase symbol string.
        
    Raises:
        ValidationError: If symbol format is invalid.
    """
    if not symbol:
        raise ValidationError("Symbol is required. Expected format: BTCUSDT")
    
    symbol = symbol.upper().strip()
    
    # Must be alphanumeric and end with USDT for Futures
    if not re.match(r'^[A-Z]{2,10}USDT$', symbol):
        raise ValidationError(
            f"Invalid symbol format: {symbol}. "
            "Expected format: BTCUSDT, ETHUSDT (must end with USDT)"
        )
    
    return symbol


def validate_side(side: str) -> str:
    """
    Validate order side (BUY or SELL).
    
    Args:
        side: Order side.
        
    Returns:
        Uppercase side string.
        
    Raises:
        ValidationError: If side is not BUY or SELL.
    """
    if not side:
        raise ValidationError("Side is required. Must be BUY or SELL")
    
    side = side.upper().strip()
    
    if side not in ('BUY', 'SELL'):
        raise ValidationError(
            f"Invalid side: {side}. Must be BUY or SELL"
        )
    
    return side


def validate_order_type(order_type: str) -> str:
    """
    Validate order type.
    
    Args:
        order_type: Type of order (MARKET, LIMIT, STOP_LIMIT).
        
    Returns:
        Uppercase order type string.
        
    Raises:
        ValidationError: If order type is not supported.
    """
    if not order_type:
        raise ValidationError("Order type is required. Must be MARKET, LIMIT, or STOP_LIMIT")
    
    order_type = order_type.upper().strip()
    valid_types = ('MARKET', 'LIMIT', 'STOP_LIMIT')
    
    if order_type not in valid_types:
        raise ValidationError(
            f"Invalid order type: {order_type}. "
            f"Must be one of: {', '.join(valid_types)}"
        )
    
    return order_type


def validate_quantity(quantity: float) -> float:
    """
    Validate order quantity.
    
    Args:
        quantity: Order quantity.
        
    Returns:
        Validated quantity.
        
    Raises:
        ValidationError: If quantity is not positive.
    """
    if quantity is None:
        raise ValidationError("Quantity is required")
    
    try:
        quantity = float(quantity)
    except (TypeError, ValueError):
        raise ValidationError(f"Invalid quantity: {quantity}. Must be a number")
    
    if quantity <= 0:
        raise ValidationError(
            f"Invalid quantity: {quantity}. Must be greater than 0"
        )
    
    return quantity


def validate_price(price: Optional[float], order_type: str) -> Optional[float]:
    """
    Validate price for LIMIT and STOP_LIMIT orders.
    
    Args:
        price: Order price.
        order_type: Type of order.
        
    Returns:
        Validated price or None for MARKET orders.
        
    Raises:
        ValidationError: If price is required but missing or invalid.
    """
    if order_type == 'MARKET':
        return None
    
    if price is None:
        raise ValidationError(
            f"Price is required for {order_type} orders"
        )
    
    try:
        price = float(price)
    except (TypeError, ValueError):
        raise ValidationError(f"Invalid price: {price}. Must be a number")
    
    if price <= 0:
        raise ValidationError(
            f"Invalid price: {price}. Must be greater than 0"
        )
    
    return price


def validate_stop_price(stop_price: Optional[float], order_type: str) -> Optional[float]:
    """
    Validate stop price for STOP_LIMIT orders.
    
    Args:
        stop_price: Stop trigger price.
        order_type: Type of order.
        
    Returns:
        Validated stop price or None.
        
    Raises:
        ValidationError: If stop price is required but missing or invalid.
    """
    if order_type != 'STOP_LIMIT':
        return None
    
    if stop_price is None:
        raise ValidationError(
            "Stop price is required for STOP_LIMIT orders"
        )
    
    try:
        stop_price = float(stop_price)
    except (TypeError, ValueError):
        raise ValidationError(f"Invalid stop price: {stop_price}. Must be a number")
    
    if stop_price <= 0:
        raise ValidationError(
            f"Invalid stop price: {stop_price}. Must be greater than 0"
        )
    
    return stop_price


def validate_order_inputs(
    symbol: str,
    side: str,
    order_type: str,
    quantity: float,
    price: Optional[float] = None,
    stop_price: Optional[float] = None
) -> dict:
    """
    Validate all order inputs and return validated parameters.
    
    Args:
        symbol: Trading pair symbol.
        side: Order side (BUY/SELL).
        order_type: Order type (MARKET/LIMIT/STOP_LIMIT).
        quantity: Order quantity.
        price: Limit price (required for LIMIT/STOP_LIMIT).
        stop_price: Stop trigger price (required for STOP_LIMIT).
        
    Returns:
        Dict with validated parameters.
        
    Raises:
        ValidationError: If any validation fails.
    """
    validated_type = validate_order_type(order_type)
    
    return {
        'symbol': validate_symbol(symbol),
        'side': validate_side(side),
        'order_type': validated_type,
        'quantity': validate_quantity(quantity),
        'price': validate_price(price, validated_type),
        'stop_price': validate_stop_price(stop_price, validated_type)
    }
