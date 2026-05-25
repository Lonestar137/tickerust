use crate::data::provider::{DataProvider, OhlcvBar, StockSnapshot, Timeframe};
use anyhow::Result;
use async_trait::async_trait;

pub struct YahooProvider;

#[async_trait]
impl DataProvider for YahooProvider {
    async fn fetch_quotes(&self, _symbols: &[&str]) -> Result<Vec<StockSnapshot>> {
        todo!("implement in Task 5")
    }
    async fn fetch_history(&self, _symbol: &str, _tf: Timeframe, _bars: usize) -> Result<Vec<OhlcvBar>> {
        todo!("implement in Task 5")
    }
}
