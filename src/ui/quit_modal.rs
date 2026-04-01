use crate::app::Model;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub fn render_quit_modal(frame: &mut Frame, _model: &Model) {
    let area = frame.area();

    let width = 34u16.min(area.width);
    let height = 5u16.min(area.height);
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    let rect = Rect { x, y, width, height };

    let block = Block::default()
        .title(" Quit ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));

    let lines = vec![
        Line::from(Span::styled("Quit LazyWarden?", Style::default().fg(Color::White))),
        Line::from(""),
        Line::from(Span::styled("[y] Yes   [any key] No", Style::default().fg(Color::DarkGray))),
    ];

    frame.render_widget(Clear, rect);
    frame.render_widget(
        Paragraph::new(lines).block(block).alignment(Alignment::Center),
        rect,
    );
}
