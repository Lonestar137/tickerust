use crate::data::provider::{DataProvider, OhlcvBar, StockSnapshot, Timeframe};
use anyhow::Result;
use async_trait::async_trait;
use chrono::Utc;

pub struct MockProvider;

#[async_trait]
impl DataProvider for MockProvider {
    async fn fetch_quotes(&self, symbols: &[&str]) -> Result<Vec<StockSnapshot>> {
        Ok(symbols.iter().enumerate().map(|(i, &sym)| StockSnapshot {
            symbol: sym.to_string(),
            price: 10.0 + i as f64 * 5.0,
            open: 9.5 + i as f64 * 5.0,
            high: 11.0 + i as f64 * 5.0,
            low: 9.0 + i as f64 * 5.0,
            prev_close: 9.0 + i as f64 * 5.0,
            volume: 1_000_000 + i as u64 * 100_000,
            avg_volume: 900_000,
            market_cap: Some(500_000_000.0),
            fetched_at: Utc::now(),
        }).collect())
    }

    async fn fetch_history(&self, _symbol: &str, _tf: Timeframe, bars: usize) -> Result<Vec<OhlcvBar>> {
        let now = Utc::now();
        Ok((0..bars).map(|i| OhlcvBar {
            timestamp: now - chrono::Duration::minutes(i as i64 * 5),
            open: 10.0 + (i as f64 * 0.1).sin(),
            high: 10.5 + (i as f64 * 0.1).sin(),
            low: 9.5 + (i as f64 * 0.1).sin(),
            close: 10.2 + (i as f64 * 0.1).sin(),
            volume: 100_000,
        }).collect())
    }
}
