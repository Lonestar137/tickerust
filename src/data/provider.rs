use anyhow::Result;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A point-in-time snapshot of a single stock's market data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockSnapshot {
    pub symbol: String,
    pub price: f64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub prev_close: f64,
    pub volume: u64,
    pub avg_volume: u64,         // 30-day average volume
    pub market_cap: Option<f64>,
    pub fetched_at: DateTime<Utc>,
}

impl StockSnapshot {
    /// Percentage change from previous close. Positive = up.
    pub fn change_pct(&self) -> f64 {
        if self.prev_close == 0.0 {
            return 0.0;
        }
        ((self.price - self.prev_close) / self.prev_close) * 100.0
    }

    /// Intraday range as a percentage of open.
    pub fn intraday_range_pct(&self) -> f64 {
        if self.open == 0.0 {
            return 0.0;
        }
        ((self.high - self.low) / self.open) * 100.0
    }

    /// Relative volume: current vol / avg vol. > 1.0 = above average.
    pub fn relative_volume(&self) -> f64 {
        if self.avg_volume == 0 {
            return 0.0;
        }
        self.volume as f64 / self.avg_volume as f64
    }
}

/// Historical OHLCV bar for charting.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OhlcvBar {
    pub timestamp: DateTime<Utc>,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: u64,
}

/// Timeframe for historical data requests.
#[derive(Debug, Clone, Copy)]
pub enum Timeframe {
    Intraday1m,
    Intraday5m,
    Intraday15m,
    Daily,
}

/// The adapter trait. Implement this for any data source.
#[async_trait]
pub trait DataProvider: Send + Sync {
    /// Fetch current quote snapshots for the given symbols.
    async fn fetch_quotes(&self, symbols: &[&str]) -> Result<Vec<StockSnapshot>>;

    /// Fetch historical OHLCV bars for charting.
    async fn fetch_history(
        &self,
        symbol: &str,
        timeframe: Timeframe,
        bars: usize,
    ) -> Result<Vec<OhlcvBar>>;
}
