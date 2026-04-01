use crate::app::{Model, UnlockMode};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph},
    Frame,
};

pub fn render_unlock(frame: &mut Frame, model: &Model) {
    let cfg = &model.ui_config;
    let p = &cfg.padding;
    let area = frame.area();

    let box_height = match model.unlock_mode {
        UnlockMode::Login => 11,
        UnlockMode::Unlock => 9,
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(30),
            Constraint::Length(box_height),
            Constraint::Percentage(70),
        ])
        .split(area);

    let server = model.bw_server.as_deref().unwrap_or("https://bitwarden.com");
    let status_line = if let Some(err) = &model.unlock_error {
        err.as_str()
    } else if let Some(loading) = &model.loading_message {
        loading.as_str()
    } else {
        ""
    };

    let block = Block::default()
        .title(" LazyWarden ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(cfg.colors.border_focused_color()))
        .title_style(Style::default().fg(cfg.colors.title_color()).add_modifier(Modifier::BOLD))
        .padding(Padding::new(p.left, p.right, p.top, p.bottom));

    let hint_sty = Style::default().fg(Color::DarkGray);

    match model.unlock_mode {
        UnlockMode::Unlock => {
            let email = model.bw_email.as_deref().unwrap_or("—");
            let masked: String = "•".repeat(model.password_input.len());
            let cursor = if model.password_input.is_empty() { "▌" } else { "" };
            let content = format!(
                "Server:   {}\nUser:     {}\nPassword: {}{}\n\n{}",
                server, email, masked, cursor, status_line
            );
            let para = Paragraph::new(content)
                .block(block)
                .alignment(Alignment::Left);
            frame.render_widget(para, chunks[1]);
        }
        UnlockMode::Login => {
            let email_cursor = if model.unlock_active_field == 0 { "▌" } else { "" };
            let pw_cursor = if model.unlock_active_field == 1 { "▌" } else { "" };
            let masked: String = "•".repeat(model.password_input.len());
            let (rb, rs) = if model.remember_me {
                ("[x]", Style::default().fg(cfg.colors.password_color()))
            } else {
                ("[ ]", hint_sty)
            };
            let lines = vec![
                Line::from(format!("Server:   {}", server)),
                Line::from(format!("Email:    {}{}", model.email_input, email_cursor)),
                Line::from(format!("Password: {}{}", masked, pw_cursor)),
                Line::from(""),
                Line::from(vec![
                    Span::styled(rb.to_string(), rs),
                    Span::styled(" Remember Me", hint_sty),
                ]),
                Line::from(""),
                Line::from(Span::styled(status_line, Style::default())),
            ];
            let para = Paragraph::new(lines)
                .block(block)
                .alignment(Alignment::Left);
            frame.render_widget(para, chunks[1]);
        }
    }
}
