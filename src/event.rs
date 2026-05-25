use crate::app::{AppMode, AppState};
use crate::ui;
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::Terminal;
use ratatui::backend::Backend;
use std::time::{Duration, Instant};

pub async fn run_event_loop<B: Backend>(
    terminal: &mut Terminal<B>,
    app: &mut AppState,
) -> Result<()> {
    // Initial fetch.
    app.refresh().await?;

    let tick_rate = Duration::from_millis(250);
    let refresh_interval = Duration::from_secs(app.config.refresh_interval_secs.max(5));
    let mut last_tick = Instant::now();
    let mut last_refresh = Instant::now();

    loop {
        terminal.draw(|f| ui::draw(f, app))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or(Duration::ZERO);

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    handle_key(key, app).await?;
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            last_tick = Instant::now();
        }

        if last_refresh.elapsed() >= refresh_interval {
            app.refresh().await?;
            last_refresh = Instant::now();
        }

        if app.should_quit {
            return Ok(());
        }
    }
}

async fn handle_key(key: KeyEvent, app: &mut AppState) -> Result<()> {
    // Ctrl-C always quits.
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        app.should_quit = true;
        return Ok(());
    }

    match &app.mode {
        AppMode::Scanner => match key.code {
            KeyCode::Char('q') => app.should_quit = true,
            KeyCode::Down | KeyCode::Char('j') => app.select_next(),
            KeyCode::Up | KeyCode::Char('k') => app.select_prev(),
            KeyCode::Enter => app.open_chart().await?,
            KeyCode::Char('r') => app.refresh().await?,
            KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => app.cycle_screener(true),
            KeyCode::BackTab | KeyCode::Left | KeyCode::Char('h') => app.cycle_screener(false),
            KeyCode::Char(c) if c.is_ascii_digit() && c != '0' => {
                let idx = (c as u8 - b'1') as usize;
                app.set_screener(idx);
            }
            _ => {}
        },
        AppMode::Chart(_) => match key.code {
            KeyCode::Char('q') | KeyCode::Esc | KeyCode::Backspace => app.close_chart(),
            _ => {}
        },
    }
    Ok(())
}
