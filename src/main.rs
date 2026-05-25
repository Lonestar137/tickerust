use anyhow::Result;
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use tickerust::app::AppState;
use tickerust::config::AppConfig;
use tickerust::data::{DataProvider, yahoo::YahooProvider};
use tickerust::event::run_event_loop;

#[tokio::main]
async fn main() -> Result<()> {
    // Load config (config.toml in CWD, else defaults).
    let cfg_path = PathBuf::from("config.toml");
    let config = if cfg_path.exists() {
        AppConfig::load(&cfg_path).unwrap_or_else(|e| {
            eprintln!("config load error ({e}); using defaults");
            AppConfig::default_config()
        })
    } else {
        AppConfig::default_config()
    };

    let provider: Arc<dyn DataProvider> = Arc::new(YahooProvider::new());
    let mut app = AppState::new(config, provider);

    // Terminal setup.
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_event_loop(&mut terminal, &mut app).await;

    // Teardown (always run).
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}
