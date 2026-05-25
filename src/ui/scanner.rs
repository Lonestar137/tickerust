use crate::app::AppState;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table};

pub fn draw(f: &mut Frame, app: &AppState) {
    let area = f.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .split(area);

    draw_header(f, app, chunks[0]);
    draw_table(f, app, chunks[1]);
    draw_footer(f, app, chunks[2]);
}

fn draw_header(f: &mut Frame, app: &AppState, area: ratatui::layout::Rect) {
    let screener_tabs: Vec<Span> = app
        .screeners
        .iter()
        .enumerate()
        .flat_map(|(i, s)| {
            let label = format!(" {}:{} ", i + 1, s.name);
            let style = if i == app.active_screener {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            };
            vec![Span::styled(label, style), Span::raw(" ")]
        })
        .collect();

    let header = Paragraph::new(Line::from(screener_tabs)).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" tickerust · scanner "),
    );
    f.render_widget(header, area);
}

fn draw_table(f: &mut Frame, app: &AppState, area: ratatui::layout::Rect) {
    let header_cells = ["Sym", "Price", "Chg%", "Volume", "RelVol", "Range%"]
        .iter()
        .map(|h| {
            Cell::from(*h).style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )
        });
    let header = Row::new(header_cells).height(1);

    let rows: Vec<Row> = app
        .filtered
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let chg = s.change_pct();
            let chg_color = if chg >= 0.0 { Color::Green } else { Color::Red };
            let selected = i == app.selected_row;
            let base = if selected {
                Style::default()
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            Row::new(vec![
                Cell::from(s.symbol.clone()),
                Cell::from(format!("{:.2}", s.price)),
                Cell::from(format!("{:+.2}%", chg)).style(Style::default().fg(chg_color)),
                Cell::from(fmt_volume(s.volume)),
                Cell::from(format!("{:.2}x", s.relative_volume())),
                Cell::from(format!("{:.2}%", s.intraday_range_pct())),
            ])
            .style(base)
        })
        .collect();

    let widths = [
        Constraint::Length(8),
        Constraint::Length(10),
        Constraint::Length(10),
        Constraint::Length(14),
        Constraint::Length(10),
        Constraint::Length(10),
    ];

    let table = Table::new(rows, widths).header(header).block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!(
                " {} match / {} total ",
                app.filtered.len(),
                app.snapshots.len()
            )),
    );
    f.render_widget(table, area);
}

fn draw_footer(f: &mut Frame, app: &AppState, area: ratatui::layout::Rect) {
    let hints = "[q] quit  [↑/↓] nav  [Enter] chart  [Tab/←→] screener  [1-9] preset  [r] refresh";
    let line = Line::from(vec![
        Span::styled(app.status.clone(), Style::default().fg(Color::Cyan)),
        Span::raw("    "),
        Span::styled(hints, Style::default().fg(Color::DarkGray)),
    ]);
    let p = Paragraph::new(line).block(Block::default().borders(Borders::ALL));
    f.render_widget(p, area);
}

fn fmt_volume(v: u64) -> String {
    if v >= 1_000_000_000 {
        format!("{:.2}B", v as f64 / 1e9)
    } else if v >= 1_000_000 {
        format!("{:.2}M", v as f64 / 1e6)
    } else if v >= 1_000 {
        format!("{:.2}K", v as f64 / 1e3)
    } else {
        v.to_string()
    }
}
