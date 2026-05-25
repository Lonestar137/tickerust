use crate::data::StockSnapshot;

/// A single screener condition.
#[derive(Debug, Clone)]
pub enum Filter {
    /// % change from prev close >= threshold (e.g. 50.0 for 50% gainer)
    ChangePctAbove(f64),
    /// % change from prev close <= threshold (negative = loser)
    ChangePctBelow(f64),
    /// Current price <= value
    PriceBelow(f64),
    /// Current price >= value
    PriceAbove(f64),
    /// Intraday range % >= threshold (proxy for volatility)
    IntradayRangePctAbove(f64),
    /// Relative volume >= threshold (e.g. 2.0 = 2x avg volume)
    RelativeVolumeAbove(f64),
    /// Absolute volume >= threshold
    VolumeAbove(u64),
    /// Logical AND of multiple filters
    And(Vec<Filter>),
    /// Logical OR of multiple filters
    Or(Vec<Filter>),
}

impl Filter {
    pub fn matches(&self, snap: &StockSnapshot) -> bool {
        match self {
            Filter::ChangePctAbove(threshold) => snap.change_pct() >= *threshold,
            Filter::ChangePctBelow(threshold) => snap.change_pct() <= *threshold,
            Filter::PriceBelow(limit) => snap.price <= *limit,
            Filter::PriceAbove(limit) => snap.price >= *limit,
            Filter::IntradayRangePctAbove(threshold) => snap.intraday_range_pct() >= *threshold,
            Filter::RelativeVolumeAbove(threshold) => snap.relative_volume() >= *threshold,
            Filter::VolumeAbove(threshold) => snap.volume >= *threshold,
            Filter::And(filters) => filters.iter().all(|f| f.matches(snap)),
            Filter::Or(filters) => filters.iter().any(|f| f.matches(snap)),
        }
    }
}

/// A named screener with a set of filters.
#[derive(Debug, Clone)]
pub struct Screener {
    pub name: String,
    pub filter: Filter,
}

impl Screener {
    pub fn new(name: impl Into<String>, filter: Filter) -> Self {
        Self { name: name.into(), filter }
    }

    pub fn apply<'a>(&self, snapshots: &'a [StockSnapshot]) -> Vec<&'a StockSnapshot> {
        snapshots.iter().filter(|s| self.filter.matches(s)).collect()
    }
}
