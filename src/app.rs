use crate::config::AppConfig;
use crate::data::{DataProvider, OhlcvBar, StockSnapshot, Timeframe};
use crate::screener::Screener;
use anyhow::Result;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppMode {
    Scanner,
    Chart(String),
}

pub struct AppState {
    pub mode: AppMode,
    pub config: AppConfig,
    pub provider: Arc<dyn DataProvider>,
    pub screeners: Vec<Screener>,
    pub active_screener: usize,
    pub snapshots: Vec<StockSnapshot>,
    pub filtered: Vec<StockSnapshot>,
    pub selected_row: usize,
    pub chart_bars: Vec<OhlcvBar>,
    pub status: String,
    pub should_quit: bool,
}

impl AppState {
    pub fn new(config: AppConfig, provider: Arc<dyn DataProvider>) -> Self {
        let screeners = config.screeners_as_runtime();
        Self {
            mode: AppMode::Scanner,
            config,
            provider,
            screeners,
            active_screener: 0,
            snapshots: Vec::new(),
            filtered: Vec::new(),
            selected_row: 0,
            chart_bars: Vec::new(),
            status: "starting…".into(),
            should_quit: false,
        }
    }

    /// Fetch fresh quotes for the watchlist.
    pub async fn refresh(&mut self) -> Result<()> {
        let syms: Vec<&str> = self.config.watchlist.iter().map(|s| s.as_str()).collect();
        self.status = format!("fetching {} symbols…", syms.len());
        match self.provider.fetch_quotes(&syms).await {
            Ok(snaps) => {
                self.snapshots = snaps;
                self.apply_screener();
                self.status = format!(
                    "{} symbols • screener: {}",
                    self.snapshots.len(),
                    self.active_screener_name()
                );
            }
            Err(e) => {
                self.status = format!("fetch error: {e}");
            }
        }
        Ok(())
    }

    pub fn apply_screener(&mut self) {
        if let Some(scr) = self.screeners.get(self.active_screener) {
            self.filtered = scr
                .apply(&self.snapshots)
                .into_iter()
                .cloned()
                .collect();
        } else {
            self.filtered = self.snapshots.clone();
        }
        if self.selected_row >= self.filtered.len() {
            self.selected_row = self.filtered.len().saturating_sub(1);
        }
    }

    pub fn active_screener_name(&self) -> &str {
        self.screeners
            .get(self.active_screener)
            .map(|s| s.name.as_str())
            .unwrap_or("(none)")
    }

    pub fn select_next(&mut self) {
        if self.filtered.is_empty() {
            return;
        }
        self.selected_row = (self.selected_row + 1) % self.filtered.len();
    }

    pub fn select_prev(&mut self) {
        if self.filtered.is_empty() {
            return;
        }
        if self.selected_row == 0 {
            self.selected_row = self.filtered.len() - 1;
        } else {
            self.selected_row -= 1;
        }
    }

    pub fn cycle_screener(&mut self, forward: bool) {
        if self.screeners.is_empty() {
            return;
        }
        if forward {
            self.active_screener = (self.active_screener + 1) % self.screeners.len();
        } else if self.active_screener == 0 {
            self.active_screener = self.screeners.len() - 1;
        } else {
            self.active_screener -= 1;
        }
        self.apply_screener();
    }

    pub fn set_screener(&mut self, idx: usize) {
        if idx < self.screeners.len() {
            self.active_screener = idx;
            self.apply_screener();
        }
    }

    pub fn selected_symbol(&self) -> Option<String> {
        self.filtered
            .get(self.selected_row)
            .map(|s| s.symbol.clone())
    }

    pub async fn open_chart(&mut self) -> Result<()> {
        if let Some(sym) = self.selected_symbol() {
            self.status = format!("loading chart for {sym}…");
            match self
                .provider
                .fetch_history(&sym, Timeframe::Intraday5m, 78)
                .await
            {
                Ok(bars) => {
                    self.chart_bars = bars;
                    self.mode = AppMode::Chart(sym.clone());
                    self.status = format!("chart: {sym}");
                }
                Err(e) => {
                    self.status = format!("chart error: {e}");
                }
            }
        }
        Ok(())
    }

    pub fn close_chart(&mut self) {
        self.mode = AppMode::Scanner;
        self.chart_bars.clear();
    }
}
