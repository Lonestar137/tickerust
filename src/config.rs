use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;
use crate::screener::Filter;

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub watchlist: Vec<String>,
    pub refresh_interval_secs: u64,
    pub screeners: Vec<ScreenerConfig>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ScreenerConfig {
    pub name: String,
    pub filters: Vec<FilterConfig>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FilterConfig {
    ChangePctAbove { value: f64 },
    ChangePctBelow { value: f64 },
    PriceBelow { value: f64 },
    PriceAbove { value: f64 },
    IntradayRangePctAbove { value: f64 },
    RelativeVolumeAbove { value: f64 },
    VolumeAbove { value: u64 },
}

impl FilterConfig {
    pub fn to_filter(&self) -> Filter {
        match self {
            FilterConfig::ChangePctAbove { value } => Filter::ChangePctAbove(*value),
            FilterConfig::ChangePctBelow { value } => Filter::ChangePctBelow(*value),
            FilterConfig::PriceBelow { value } => Filter::PriceBelow(*value),
            FilterConfig::PriceAbove { value } => Filter::PriceAbove(*value),
            FilterConfig::IntradayRangePctAbove { value } => Filter::IntradayRangePctAbove(*value),
            FilterConfig::RelativeVolumeAbove { value } => Filter::RelativeVolumeAbove(*value),
            FilterConfig::VolumeAbove { value } => Filter::VolumeAbove(*value),
        }
    }
}

impl AppConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let contents = std::fs::read_to_string(path)?;
        Ok(toml::from_str(&contents)?)
    }

    pub fn default_config() -> Self {
        Self {
            watchlist: vec![
                "AAPL".to_string(), "TSLA".to_string(), "NVDA".to_string(),
                "AMD".to_string(), "SPY".to_string(),
            ],
            refresh_interval_secs: 30,
            screeners: vec![],
        }
    }
}
