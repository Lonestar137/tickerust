use anyhow::Result;
use serde::Deserialize;
use std::path::Path;
use crate::screener::{Filter, Screener};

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

impl ScreenerConfig {
    pub fn to_screener(&self) -> Screener {
        let filters: Vec<Filter> = self.filters.iter().map(|f| f.to_filter()).collect();
        let filter = if filters.len() == 1 {
            filters.into_iter().next().unwrap()
        } else {
            Filter::And(filters)
        };
        Screener::new(self.name.clone(), filter)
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
            screeners: vec![
                ScreenerConfig {
                    name: "all".to_string(),
                    filters: vec![],
                },
                ScreenerConfig {
                    name: "gainers".to_string(),
                    filters: vec![FilterConfig::ChangePctAbove { value: 1.0 }],
                },
                ScreenerConfig {
                    name: "losers".to_string(),
                    filters: vec![FilterConfig::ChangePctBelow { value: -1.0 }],
                },
            ],
        }
    }

    pub fn screeners_as_runtime(&self) -> Vec<Screener> {
        if self.screeners.is_empty() {
            return vec![Screener::new("all", Filter::And(vec![]))];
        }
        self.screeners.iter().map(|s| s.to_screener()).collect()
    }
}
