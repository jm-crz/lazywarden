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
            Constraint::Percentage(30),
            Constraint::Length(9),
            Constraint::Percentage(70),
        ])
        .split(area);

    let server = model.bw_server.as_deref().unwrap_or("https://bitwarden.com");
    let email = model.bw_email.as_deref().unwrap_or("—");
    let masked: String = "•".repeat(model.password_input.len());
    let cursor = if model.password_input.is_empty() { "▌" } else { "" };
    let error_line = model.unlock_error.as_deref().unwrap_or("");

    let block = Block::default()
        .title(" LazyWarden ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(cfg.colors.border_focused_color()))
        .title_style(Style::default().fg(cfg.colors.title_color()).add_modifier(Modifier::BOLD))
        .padding(Padding::new(p.left, p.right, p.top, p.bottom));

    let content = format!(
        "Server:   {}\nUser:     {}\nPassword: {}{}\n\n{}",
        server, email, masked, cursor, error_line
    );

    let para = Paragraph::new(content)
        .block(block)
        .alignment(Alignment::Left);

    frame.render_widget(para, chunks[1]);
}
