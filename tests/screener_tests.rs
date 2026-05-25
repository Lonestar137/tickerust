use tickerust::data::StockSnapshot;
use tickerust::screener::{Filter, Screener};
use chrono::Utc;

fn make_snap(symbol: &str, price: f64, prev_close: f64, volume: u64) -> StockSnapshot {
    StockSnapshot {
        symbol: symbol.to_string(),
        price,
        open: prev_close,
        high: price * 1.05,
        low: prev_close * 0.95,
        prev_close,
        volume,
        avg_volume: 1_000_000,
        market_cap: None,
        fetched_at: Utc::now(),
    }
}

#[test]
fn test_change_pct_above_50() {
    let snap = make_snap("MOON", 15.0, 10.0, 5_000_000); // +50%
    assert!(Filter::ChangePctAbove(50.0).matches(&snap));
    assert!(!Filter::ChangePctAbove(51.0).matches(&snap));
}

#[test]
fn test_price_below_20() {
    let cheap = make_snap("CHEAP", 19.99, 18.0, 1_000_000);
    let pricey = make_snap("PRICEY", 25.0, 24.0, 1_000_000);
    assert!(Filter::PriceBelow(20.0).matches(&cheap));
    assert!(!Filter::PriceBelow(20.0).matches(&pricey));
}

#[test]
fn test_and_composite_filter() {
    let snap = make_snap("BOTH", 15.0, 10.0, 3_000_000); // +50%, $15
    let screener = Screener::new(
        "50pct_gainer_under_20",
        Filter::And(vec![
            Filter::ChangePctAbove(50.0),
            Filter::PriceBelow(20.0),
        ]),
    );
    assert_eq!(screener.apply(&[snap]).len(), 1);
}

#[test]
fn test_relative_volume() {
    let snap = make_snap("HVOL", 10.0, 9.5, 3_000_000); // 3x avg vol
    assert!(Filter::RelativeVolumeAbove(2.0).matches(&snap));
    assert!(!Filter::RelativeVolumeAbove(4.0).matches(&snap));
}
