use crate::app::{AppMode, AppState};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::symbols;
use ratatui::text::Span;
use ratatui::widgets::{Axis, Block, Borders, Chart, Clear, Dataset, GraphType, Sparkline};

pub fn draw(f: &mut Frame, app: &AppState) {
    let sym = match &app.mode {
        AppMode::Chart(s) => s.clone(),
        _ => return,
    };

    let area = centered_rect(80, 70, f.area());
    f.render_widget(Clear, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(format!(" {sym} · 5m bars · [Esc] close "))
        .style(Style::default().bg(Color::Black));
    let inner = block.inner(area);
    f.render_widget(block, area);

    if app.chart_bars.is_empty() {
        return;
    }

    // Compute Y range and label width up-front so the volume sparkline can
    // be inset to match the price chart's plot area.
    let closes: Vec<f64> = app.chart_bars.iter().map(|b| b.close).collect();
    let (lo, hi) = match min_max(&closes) {
        Some(v) => v,
        None => return,
    };
    let pad = (hi - lo).abs() * 0.05 + 0.01;
    let y_min = lo - pad;
    let y_max = hi + pad;
    let y_mid = (y_min + y_max) / 2.0;

    let labels = [
        format!("{:.2}", y_min),
        format!("{:.2}", y_mid),
        format!("{:.2}", y_max),
    ];
    // Chart reserves: max label width + 1 column for the y-axis line itself.
    let y_label_width = labels.iter().map(|s| s.len()).max().unwrap_or(0) as u16 + 1;

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(6)])
        .split(inner);

    draw_price(f, app, chunks[0], y_min, y_max, &labels);
    draw_volume(f, app, chunks[1], y_label_width);
}

fn draw_price(
    f: &mut Frame,
    app: &AppState,
    area: Rect,
    y_min: f64,
    y_max: f64,
    labels: &[String; 3],
) {
    let points: Vec<(f64, f64)> = app
        .chart_bars
        .iter()
        .enumerate()
        .map(|(i, b)| (i as f64, b.close))
        .collect();
    let x_max = (points.len().saturating_sub(1)).max(1) as f64;

    let datasets = vec![
        Dataset::default()
            .name("close")
            .marker(symbols::Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(Color::Cyan))
            .data(&points),
    ];

    let chart = Chart::new(datasets)
        .block(Block::default().title(" price "))
        .x_axis(
            Axis::default()
                .style(Style::default().fg(Color::DarkGray))
                .bounds([0.0, x_max]),
        )
        .y_axis(
            Axis::default()
                .style(Style::default().fg(Color::DarkGray))
                .bounds([y_min, y_max])
                .labels(
                    labels
                        .iter()
                        .map(|l| {
                            Span::styled(
                                l.clone(),
                                Style::default().add_modifier(Modifier::DIM),
                            )
                        })
                        .collect::<Vec<_>>(),
                ),
        );
    f.render_widget(chart, area);
}

fn draw_volume(f: &mut Frame, app: &AppState, area: Rect, y_label_width: u16) {
    // Split the volume row so the bars start at the same column as the
    // price chart's plot area (i.e. after the price chart's y-axis gutter).
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(y_label_width), Constraint::Min(1)])
        .split(area);

    // Title sits on top of the modal-wide row (outside the inset) so it
    // visually labels the section; bars render only in the inset region.
    let title = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(" volume ");
    f.render_widget(title, area);

    // Reserve the top row for the title border; bars go below.
    let bars_area = Rect {
        x: cols[1].x,
        y: cols[1].y.saturating_add(1),
        width: cols[1].width,
        height: cols[1].height.saturating_sub(1),
    };

    let data = bucketed_volumes(app, bars_area.width as usize, 2);
    let sparkline = Sparkline::default()
        .data(&data)
        .style(Style::default().fg(Color::Magenta));
    f.render_widget(sparkline, bars_area);
}

/// Downsample `chart_bars` volumes into `total_cells / bar_width` buckets,
/// then repeat each bucket value `bar_width` times so each visual bar
/// occupies `bar_width` columns and the series fills the full width.
fn bucketed_volumes(app: &AppState, total_cells: usize, bar_width: usize) -> Vec<u64> {
    let bar_width = bar_width.max(1);
    let n_buckets = (total_cells / bar_width).max(1);
    let n = app.chart_bars.len();
    if n == 0 || total_cells == 0 {
        return Vec::new();
    }
    let mut buckets = Vec::with_capacity(n_buckets);
    for i in 0..n_buckets {
        let start = i * n / n_buckets;
        let end = ((i + 1) * n / n_buckets).max(start + 1).min(n);
        let slice = &app.chart_bars[start..end];
        let sum: u64 = slice.iter().map(|b| b.volume).sum();
        let avg = sum / slice.len() as u64;
        for _ in 0..bar_width {
            buckets.push(avg);
        }
    }
    buckets
}

fn min_max(xs: &[f64]) -> Option<(f64, f64)> {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for &x in xs {
        if x.is_finite() {
            if x < lo {
                lo = x;
            }
            if x > hi {
                hi = x;
            }
        }
    }
    if lo.is_finite() && hi.is_finite() {
        Some((lo, hi))
    } else {
        None
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vert[1])[1]
}
