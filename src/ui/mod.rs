pub mod chart;
pub mod scanner;

use crate::app::{AppMode, AppState};
use ratatui::Frame;

pub fn draw(f: &mut Frame, app: &AppState) {
    scanner::draw(f, app);
    if matches!(app.mode, AppMode::Chart(_)) {
        chart::draw(f, app);
    }
}
