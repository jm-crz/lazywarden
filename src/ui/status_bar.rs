use crate::app::Model;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::Paragraph,
    Frame,
};

pub fn render_status_bar(frame: &mut Frame, model: &Model, area: Rect) {
    let (text, color) = match &model.status_message {
        Some((msg, true)) => (msg.as_str(), Color::Red),
        Some((msg, false)) => (msg.as_str(), Color::Yellow),
        None => ("↑↓ navigate  Tab switch pane  / search  [n]ew  [e]dit  [d]elete  [r]efresh  [q]uit", Color::DarkGray),
    };

    let para = Paragraph::new(text)
        .style(Style::default().fg(color));
    frame.render_widget(para, area);
}
