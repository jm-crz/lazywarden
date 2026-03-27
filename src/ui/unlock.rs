use crate::app::Model;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render_unlock(frame: &mut Frame, model: &Model) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(35),
            Constraint::Length(5),
            Constraint::Percentage(65),
        ])
        .split(area);

    let masked: String = "•".repeat(model.password_input.len());
    let error_line = model
        .unlock_error
        .as_deref()
        .unwrap_or("");

    let block = Block::default()
        .title(" LazyWarden — Unlock Vault ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let content = format!(
        "Password: {}{}\n\n{}",
        masked,
        if model.password_input.is_empty() { "▌" } else { "" },
        error_line
    );

    let para = Paragraph::new(content)
        .block(block)
        .alignment(Alignment::Left);

    frame.render_widget(para, chunks[1]);
}
