#!/usr/bin/env python3
"""
Binance Futures Trading Bot CLI

Command-line interface for placing orders on Binance Futures Testnet.
This module handles ONLY user interaction - all logic is delegated.

Usage:
    python cli.py --symbol BTCUSDT --side BUY --type MARKET --quantity 0.01
    python cli.py --symbol ETHUSDT --side SELL --type LIMIT --quantity 0.05 --price 3500
    python cli.py --symbol BTCUSDT --side SELL --type STOP_LIMIT --quantity 0.01 --price 43000 --stop-price 42500
"""

import argparse
import sys

from bot.orders import create_order


def print_order_request(args: argparse.Namespace) -> None:
    """Print formatted order request details."""
    print("\nPlacing Order:")
    print(f"Symbol: {args.symbol.upper()}")
    print(f"Side: {args.side.upper()}")
    print(f"Type: {args.type.upper()}")
    print(f"Quantity: {args.quantity}")
    
    if args.price:
        print(f"Price: {args.price}")
    
    if args.stop_price:
        print(f"Stop Price: {args.stop_price}")
    
    print()  # Empty line before result


def print_order_success(result: dict) -> None:
    """Print formatted success response."""
    print("Order Placed Successfully!")
    print(f"Order ID: {result['order_id']}")
    print(f"Status: {result['status']}")
    print(f"Executed Quantity: {result['executed_qty']}")
    
    if result['avg_price']:
        print(f"Average Price: {result['avg_price']}")
    else:
        print("Average Price: N/A")


def print_order_error(result: dict) -> None:
    """Print formatted error response."""
    print("Order Failed!")
    print(f"Reason: {result['error']}")


def create_parser() -> argparse.ArgumentParser:
    """Create and configure argument parser."""
    parser = argparse.ArgumentParser(
        description='Binance Futures Trading Bot (Testnet)',
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog='''
Examples:
  Market Order:
    python cli.py --symbol BTCUSDT --side BUY --type MARKET --quantity 0.01

  Limit Order:
    python cli.py --symbol ETHUSDT --side SELL --type LIMIT --quantity 0.05 --price 3500

  Stop-Limit Order:
    python cli.py --symbol BTCUSDT --side SELL --type STOP_LIMIT --quantity 0.01 --price 43000 --stop-price 42500
        '''
    )
    
    parser.add_argument(
        '--symbol',
        required=True,
        help='Trading pair symbol (e.g., BTCUSDT, ETHUSDT)'
    )
    
    parser.add_argument(
        '--side',
        required=True,
        choices=['BUY', 'SELL', 'buy', 'sell'],
        help='Order side: BUY or SELL'
    )
    
    parser.add_argument(
        '--type',
        required=True,
        choices=['MARKET', 'LIMIT', 'STOP_LIMIT', 'market', 'limit', 'stop_limit'],
        help='Order type: MARKET, LIMIT, or STOP_LIMIT'
    )
    
    parser.add_argument(
        '--quantity',
        type=float,
        required=True,
        help='Order quantity (e.g., 0.01 for BTC)'
    )
    
    parser.add_argument(
        '--price',
        type=float,
        help='Limit price (required for LIMIT and STOP_LIMIT orders)'
    )
    
    parser.add_argument(
        '--stop-price',
        type=float,
        dest='stop_price',
        help='Stop trigger price (required for STOP_LIMIT orders)'
    )
    
    return parser


def main() -> int:
    """
    Main CLI entry point.
    
    Returns:
        Exit code (0 for success, 1 for error).
    """
    parser = create_parser()
    args = parser.parse_args()
    
    # Print order request details
    print_order_request(args)
    
    # Execute order
    result = create_order(
        symbol=args.symbol,
        side=args.side,
        order_type=args.type,
        quantity=args.quantity,
        price=args.price,
        stop_price=args.stop_price
    )
    
    # Print result
    if result['success']:
        print_order_success(result)
        return 0
    else:
        print_order_error(result)
        return 1


if __name__ == '__main__':
    sys.exit(main())
