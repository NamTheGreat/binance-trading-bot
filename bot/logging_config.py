"""Centralized logging configuration for the trading bot."""

import logging
import os
from pathlib import Path


def setup_logger() -> logging.Logger:
    """
    Set up and configure the trading bot logger.
    
    Returns:
        logging.Logger: Configured logger instance.
    """
    logger = logging.getLogger('trading_bot')
    
    # Avoid adding handlers multiple times
    if logger.handlers:
        return logger
    
    logger.setLevel(logging.INFO)
    
    # Ensure logs directory exists
    logs_dir = Path(__file__).parent.parent / 'logs'
    logs_dir.mkdir(exist_ok=True)
    
    # File handler
    log_file = logs_dir / 'trading_bot.log'
    file_handler = logging.FileHandler(log_file, encoding='utf-8')
    file_handler.setLevel(logging.INFO)
    
    # Format: timestamp | level | message
    formatter = logging.Formatter(
        '%(asctime)s | %(levelname)s | %(message)s',
        datefmt='%Y-%m-%d %H:%M:%S'
    )
    file_handler.setFormatter(formatter)
    
    logger.addHandler(file_handler)
    
    return logger


# Global logger instance
logger = setup_logger()
