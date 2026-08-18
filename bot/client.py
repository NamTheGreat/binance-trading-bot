"""Binance Futures Testnet API client wrapper.

This module handles all direct API interactions with Binance.
It does NOT validate inputs or format outputs - just API calls.
"""

import os
from typing import Optional
from dotenv import load_dotenv
from binance.client import Client
from binance.exceptions import BinanceAPIException

from .logging_config import logger


class BinanceFuturesClient:
    """
    Wrapper for Binance Futures Testnet API.
    
    Handles authentication and raw API calls.
    Returns raw API responses without formatting.
    """
    
    # Binance Futures Testnet endpoints
    TESTNET_URL = 'https://testnet.binancefuture.com'
    
    def __init__(self):
        """
        Initialize the Binance Futures Testnet client.
        
        Loads API credentials from .env file.
        
        Raises:
            ValueError: If API credentials are not configured.
        """
        load_dotenv()
        
        api_key = os.getenv('BINANCE_API_KEY')
        api_secret = os.getenv('BINANCE_API_SECRET')
        
        if not api_key or not api_secret:
            raise ValueError(
                "API credentials not found. "
                "Please configure BINANCE_API_KEY and BINANCE_API_SECRET in .env file"
            )
        
        # Initialize client with testnet configuration
        self.client = Client(api_key, api_secret, testnet=True)
        
        # Set futures testnet base URL
        self.client.FUTURES_URL = self.TESTNET_URL + '/fapi'
        
        logger.info("Binance Futures Testnet client initialized")
    
    def place_market_order(
        self,
        symbol: str,
        side: str,
        quantity: float
    ) -> dict:
        """
        Place a market order on Binance Futures.
        
        Args:
            symbol: Trading pair (e.g., BTCUSDT).
            side: Order side (BUY or SELL).
            quantity: Order quantity.
            
        Returns:
            Raw API response dict.
            
        Raises:
            BinanceAPIException: If API call fails.
        """
        logger.info(f"Request: MARKET {side} {symbol} qty={quantity}")
        
        try:
            response = self.client.futures_create_order(
                symbol=symbol,
                side=side,
                type='MARKET',
                quantity=quantity
            )
            
            logger.info(
                f"Response: orderId={response.get('orderId')} "
                f"status={response.get('status')} "
                f"executedQty={response.get('executedQty')} "
                f"avgPrice={response.get('avgPrice')}"
            )
            
            return response
            
        except BinanceAPIException as e:
            logger.error(f"API Error: {e.message}")
            raise
    
    def place_limit_order(
        self,
        symbol: str,
        side: str,
        quantity: float,
        price: float
    ) -> dict:
        """
        Place a limit order on Binance Futures.
        
        Args:
            symbol: Trading pair (e.g., BTCUSDT).
            side: Order side (BUY or SELL).
            quantity: Order quantity.
            price: Limit price.
            
        Returns:
            Raw API response dict.
            
        Raises:
            BinanceAPIException: If API call fails.
        """
        logger.info(f"Request: LIMIT {side} {symbol} qty={quantity} price={price}")
        
        try:
            response = self.client.futures_create_order(
                symbol=symbol,
                side=side,
                type='LIMIT',
                quantity=quantity,
                price=price,
                timeInForce='GTC'  # Good Till Cancelled
            )
            
            logger.info(
                f"Response: orderId={response.get('orderId')} "
                f"status={response.get('status')}"
            )
            
            return response
            
        except BinanceAPIException as e:
            logger.error(f"API Error: {e.message}")
            raise
    
    def place_stop_limit_order(
        self,
        symbol: str,
        side: str,
        quantity: float,
        price: float,
        stop_price: float
    ) -> dict:
        """
        Place a stop-limit order on Binance Futures.
        
        Args:
            symbol: Trading pair (e.g., BTCUSDT).
            side: Order side (BUY or SELL).
            quantity: Order quantity.
            price: Limit price (execution price).
            stop_price: Stop trigger price.
            
        Returns:
            Raw API response dict.
            
        Raises:
            BinanceAPIException: If API call fails.
        """
        logger.info(
            f"Request: STOP_LIMIT {side} {symbol} "
            f"qty={quantity} price={price} stopPrice={stop_price}"
        )
        
        try:
            response = self.client.futures_create_order(
                symbol=symbol,
                side=side,
                type='STOP',
                quantity=quantity,
                price=price,
                stopPrice=stop_price,
                timeInForce='GTC'
            )
            
            logger.info(
                f"Response: orderId={response.get('orderId')} "
                f"status={response.get('status')}"
            )
            
            return response
            
        except BinanceAPIException as e:
            logger.error(f"API Error: {e.message}")
            raise
    
    def get_account_balance(self) -> list:
        """
        Get futures account balance.
        
        Returns:
            List of balance dicts.
        """
        return self.client.futures_account_balance()
    
    def get_symbol_price(self, symbol: str) -> dict:
        """
        Get current price for a symbol.
        
        Args:
            symbol: Trading pair (e.g., BTCUSDT).
            
        Returns:
            Price ticker dict.
        """
        return self.client.futures_symbol_ticker(symbol=symbol)
