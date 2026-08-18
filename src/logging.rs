//! Centralized logging configuration for the trading bot.
//!
//! Writes logs to `logs/trading_bot.log` in the format:
//! `YYYY-MM-DD HH:MM:SS | LEVEL | Message`

use chrono::Local;
use log::{Level, LevelFilter, Log, Metadata, Record, SetLoggerError};
use std::fs::{create_dir_all, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

struct FileLogger {
    file: Mutex<std::fs::File>,
}

impl Log for FileLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= Level::Info
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            let now = Local::now().format("%Y-%m-%d %H:%M:%S");
            let line = format!("{} | {} | {}\n", now, record.level(), record.args());
            if let Ok(mut file) = self.file.lock() {
                let _ = file.write_all(line.as_bytes());
                let _ = file.flush();
            }
        }
    }

    fn flush(&self) {
        if let Ok(mut file) = self.file.lock() {
            let _ = file.flush();
        }
    }
}

/// Initialize file logger pointing to `logs/trading_bot.log`.
pub fn init_logger() -> Result<(), SetLoggerError> {
    let logs_dir = Path::new("logs");
    let _ = create_dir_all(logs_dir);
    let log_path: PathBuf = logs_dir.join("trading_bot.log");

    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(true)
        .open(log_path)
        .unwrap_or_else(|_| {
            OpenOptions::new()
                .create(true)
                .write(true)
                .open("trading_bot.log")
                .expect("Failed to create log file")
        });

    let logger = FileLogger {
        file: Mutex::new(file),
    };

    log::set_boxed_logger(Box::new(logger))?;
    log::set_max_level(LevelFilter::Info);
    Ok(())
}
