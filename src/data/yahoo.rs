use crate::data::provider::{DataProvider, OhlcvBar, StockSnapshot, Timeframe};
use anyhow::{anyhow, Context, Result};
use async_trait::async_trait;
use chrono::{DateTime, TimeZone, Utc};
use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;

const USER_AGENT: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) tickerust/0.1";

pub struct YahooProvider {
    client: Client,
}

impl YahooProvider {
    pub fn new() -> Self {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(10))
            .build()
            .expect("reqwest client build");
        Self { client }
    }

    async fn fetch_chart(
        &self,
        symbol: &str,
        interval: &str,
        range: &str,
    ) -> Result<ChartResult> {
        let url = format!(
            "https://query1.finance.yahoo.com/v8/finance/chart/{symbol}?interval={interval}&range={range}"
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .with_context(|| format!("HTTP request failed for {symbol}"))?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(anyhow!("Yahoo returned HTTP {status} for {symbol}: {text}"));
        }
        let parsed: ChartResponse = serde_json::from_str(&text)
            .with_context(|| format!("parse Yahoo JSON for {symbol}"))?;
        if let Some(err) = parsed.chart.error {
            return Err(anyhow!("Yahoo API error for {symbol}: {}", err.description));
        }
        parsed
            .chart
            .result
            .and_then(|mut v| v.pop())
            .ok_or_else(|| anyhow!("Yahoo returned empty result for {symbol}"))
    }
}

impl Default for YahooProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl DataProvider for YahooProvider {
    async fn fetch_quotes(&self, symbols: &[&str]) -> Result<Vec<StockSnapshot>> {
        let mut out = Vec::with_capacity(symbols.len());
        for sym in symbols {
            match self.fetch_chart(sym, "1d", "1mo").await {
                Ok(result) => {
                    if let Some(snap) = result_to_snapshot(sym, &result) {
                        out.push(snap);
                    }
                }
                Err(e) => {
                    eprintln!("[yahoo] {sym}: {e}");
                }
            }
        }
        Ok(out)
    }

    async fn fetch_history(
        &self,
        symbol: &str,
        timeframe: Timeframe,
        bars: usize,
    ) -> Result<Vec<OhlcvBar>> {
        let (interval, range) = match timeframe {
            Timeframe::Intraday1m => ("1m", "1d"),
            Timeframe::Intraday5m => ("5m", "5d"),
            Timeframe::Intraday15m => ("15m", "5d"),
            Timeframe::Daily => ("1d", "3mo"),
        };
        let result = self.fetch_chart(symbol, interval, range).await?;
        let bars_out = result_to_bars(&result);
        let len = bars_out.len();
        Ok(if len > bars {
            bars_out[len - bars..].to_vec()
        } else {
            bars_out
        })
    }
}

fn result_to_snapshot(symbol: &str, r: &ChartResult) -> Option<StockSnapshot> {
    let meta = &r.meta;
    let price = meta.regular_market_price?;
    let prev_close = meta
        .chart_previous_close
        .or(meta.previous_close)
        .unwrap_or(price);
    let bars = result_to_bars(r);
    // Use last bar (today) for OHLC if present, fall back to meta.
    let (open, high, low, volume) = if let Some(last) = bars.last() {
        (last.open, last.high, last.low, last.volume)
    } else {
        (
            meta.regular_market_open.unwrap_or(price),
            meta.regular_market_day_high.unwrap_or(price),
            meta.regular_market_day_low.unwrap_or(price),
            meta.regular_market_volume.unwrap_or(0),
        )
    };
    // Average volume over the prior bars (excluding today).
    let avg_volume = if bars.len() > 1 {
        let prior = &bars[..bars.len() - 1];
        let sum: u64 = prior.iter().map(|b| b.volume).sum();
        sum / prior.len() as u64
    } else {
        volume.max(1)
    };
    Some(StockSnapshot {
        symbol: symbol.to_string(),
        price,
        open,
        high,
        low,
        prev_close,
        volume,
        avg_volume,
        market_cap: None,
        fetched_at: Utc::now(),
    })
}

fn result_to_bars(r: &ChartResult) -> Vec<OhlcvBar> {
    let ts = match &r.timestamp {
        Some(v) => v,
        None => return vec![],
    };
    let quote = match r.indicators.quote.first() {
        Some(q) => q,
        None => return vec![],
    };
    let mut out = Vec::with_capacity(ts.len());
    for (i, &t) in ts.iter().enumerate() {
        let open = quote.open.get(i).copied().flatten();
        let high = quote.high.get(i).copied().flatten();
        let low = quote.low.get(i).copied().flatten();
        let close = quote.close.get(i).copied().flatten();
        let volume = quote.volume.get(i).copied().flatten();
        if let (Some(o), Some(h), Some(l), Some(c)) = (open, high, low, close) {
            out.push(OhlcvBar {
                timestamp: ts_to_dt(t),
                open: o,
                high: h,
                low: l,
                close: c,
                volume: volume.unwrap_or(0),
            });
        }
    }
    out
}

fn ts_to_dt(secs: i64) -> DateTime<Utc> {
    Utc.timestamp_opt(secs, 0).single().unwrap_or_else(Utc::now)
}

// ---- Yahoo JSON shapes ----

#[derive(Debug, Deserialize)]
struct ChartResponse {
    chart: Chart,
}

#[derive(Debug, Deserialize)]
struct Chart {
    result: Option<Vec<ChartResult>>,
    error: Option<ChartError>,
}

#[derive(Debug, Deserialize)]
struct ChartError {
    #[allow(dead_code)]
    code: String,
    description: String,
}

#[derive(Debug, Deserialize)]
struct ChartResult {
    meta: Meta,
    timestamp: Option<Vec<i64>>,
    indicators: Indicators,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Meta {
    regular_market_price: Option<f64>,
    chart_previous_close: Option<f64>,
    previous_close: Option<f64>,
    regular_market_open: Option<f64>,
    regular_market_day_high: Option<f64>,
    regular_market_day_low: Option<f64>,
    regular_market_volume: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct Indicators {
    quote: Vec<Quote>,
}

#[derive(Debug, Deserialize)]
struct Quote {
    #[serde(default)]
    open: Vec<Option<f64>>,
    #[serde(default)]
    high: Vec<Option<f64>>,
    #[serde(default)]
    low: Vec<Option<f64>>,
    #[serde(default)]
    close: Vec<Option<f64>>,
    #[serde(default)]
    volume: Vec<Option<u64>>,
}
