//! Quick smoke test for the Yahoo adapter. Run with:
//!   cargo run --example yahoo_smoke

use tickerust::data::{DataProvider, Timeframe, yahoo::YahooProvider};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let p = YahooProvider::new();
    let snaps = p.fetch_quotes(&["AAPL", "NVDA", "TSLA"]).await?;
    for s in &snaps {
        println!(
            "{:5} ${:>8.2}  chg {:+.2}%  vol {:>12}  relvol {:.2}x",
            s.symbol,
            s.price,
            s.change_pct(),
            s.volume,
            s.relative_volume()
        );
    }
    let bars = p
        .fetch_history("AAPL", Timeframe::Intraday5m, 5)
        .await?;
    println!("\nLast {} 5m bars for AAPL:", bars.len());
    for b in &bars {
        println!(
            "  {}  O {:.2}  H {:.2}  L {:.2}  C {:.2}  V {}",
            b.timestamp, b.open, b.high, b.low, b.close, b.volume
        );
    }
    Ok(())
}
