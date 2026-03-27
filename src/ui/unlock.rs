use crate::app::Model;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Modifier, Style},
    widgets::{Block, Borders, Padding, Paragraph},
    Frame,
};

pub fn render_unlock(frame: &mut Frame, model: &Model) {
    let cfg = &model.ui_config;
    let p = &cfg.padding;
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
    let error_line = model.unlock_error.as_deref().unwrap_or("");

    let block = Block::default()
        .title(" LazyWarden — Unlock Vault ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(cfg.colors.border_focused_color()))
        .title_style(Style::default().fg(cfg.colors.title_color()).add_modifier(Modifier::BOLD))
        .padding(Padding::new(p.left, p.right, p.top, p.bottom));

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
