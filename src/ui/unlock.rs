use crate::app::{Model, UnlockMode};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph},
    Frame,
};

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect {
        x,
        y,
        width: width.min(area.width),
        height: height.min(area.height),
    }
}

pub fn render_unlock(frame: &mut Frame, model: &Model) {
    let cfg = &model.ui_config;
    let area = frame.area();
    let pad = cfg.padding.top; // equal padding on all sides

    let label      = Style::default().fg(Color::White);
    let value      = Style::default().fg(cfg.colors.password_color());
    let error_sty  = Style::default().fg(Color::Red);
    let dim        = Style::default().fg(cfg.colors.label_color());
    let hint_sty   = Style::default().fg(Color::DarkGray);

    let server = model.server_input.as_str();

    let mut lines: Vec<Line> = match model.unlock_mode {
        UnlockMode::Unlock => {
            let email  = model.bw_email.as_deref().unwrap_or("—");
            let masked = "•".repeat(model.password_input.len());
            let cursor = if model.password_input.is_empty() { "▌" } else { "" };
            let mut v = vec![
                Line::from(vec![Span::styled("Server:   ", label), Span::styled(server.to_string(), value)]),
                Line::from(vec![Span::styled("User:     ", label), Span::styled(email.to_string(), value)]),
                Line::from(vec![Span::styled("Password: ", label), Span::styled(format!("{}{}", masked, cursor), value)]),
            ];
            if let Some(err) = &model.unlock_error {
                v.push(Line::from(""));
                v.push(Line::from(Span::styled(err.clone(), error_sty)));
            } else if let Some(loading) = &model.loading_message {
                v.push(Line::from(""));
                v.push(Line::from(Span::styled(loading.clone(), Style::default().fg(Color::White))));
            }
            v
        }
        UnlockMode::Login => {
            let sc = if model.unlock_active_field == 0 { "▌" } else { "" };
            let ec = if model.unlock_active_field == 1 { "▌" } else { "" };
            let pc = if model.unlock_active_field == 2 { "▌" } else { "" };
            let masked = "•".repeat(model.password_input.len());
            let (rb, rs) = if model.remember_me {
                ("[x]", Style::default().fg(cfg.colors.password_color()))
            } else {
                ("[ ]", dim)
            };
            let mut v = vec![
                Line::from(vec![Span::styled("Server:   ", label), Span::styled(format!("{}{}", server, sc), value)]),
                Line::from(vec![Span::styled("Email:    ", label), Span::styled(format!("{}{}", model.email_input, ec), value)]),
                Line::from(vec![Span::styled("Password: ", label), Span::styled(format!("{}{}", masked, pc), value)]),
                Line::from(""),
                Line::from(vec![
                    Span::styled(rb.to_string(), rs),
                    Span::styled(" Remember Me", hint_sty),
                ]),
            ];
            if let Some(err) = &model.unlock_error {
                v.push(Line::from(""));
                v.push(Line::from(Span::styled(err.clone(), error_sty)));
            } else if let Some(loading) = &model.loading_message {
                v.push(Line::from(""));
                v.push(Line::from(Span::styled(loading.clone(), Style::default().fg(Color::White))));
            }
            v
        }
    };

    // Derive box size from content so there is no dead space
    let max_content = lines.iter()
        .map(|l| l.spans.iter().map(|s| s.content.chars().count()).sum::<usize>())
        .max()
        .unwrap_or(20);

    // +6 gives 3 chars of breathing room on each side; borders=2; padding=pad*2
    let box_width  = (max_content as u16 + pad * 2 + 2 + 6).min(area.width);
    let box_height = (lines.len() as u16 + pad * 2 + 2).min(area.height);

    // Center the field block horizontally within the box
    let inner_width = box_width.saturating_sub(2 + pad * 2) as usize;
    let left_pad    = inner_width.saturating_sub(max_content) / 2;
    if left_pad > 0 {
        let indent = Span::raw(" ".repeat(left_pad));
        for line in &mut lines {
            if line.spans.iter().any(|s| !s.content.is_empty()) {
                line.spans.insert(0, indent.clone());
            }
        }
    }

    let rect = centered_rect(box_width, box_height, area);

    let block = Block::default()
        .title(" LazyWarden ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(cfg.colors.border_focused_color()))
        .title_style(Style::default().fg(cfg.colors.title_color()).add_modifier(Modifier::BOLD))
        .padding(Padding::uniform(pad));

    frame.render_widget(Paragraph::new(lines).block(block), rect);
}
