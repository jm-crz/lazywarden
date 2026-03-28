use crate::app::Model;
use ratatui::{
    layout::Rect,
    style::Style,
    widgets::Paragraph,
    Frame,
};

pub fn render_status_bar(frame: &mut Frame, model: &Model, area: Rect) {
    let (text, color) = match &model.status_message {
        Some((msg, true)) => (msg.as_str(), ratatui::style::Color::Red),
        Some((msg, false)) => (msg.as_str(), ratatui::style::Color::Yellow),
        None => ("", ratatui::style::Color::Reset),
    };

    let para = Paragraph::new(text).style(Style::default().fg(color));
    frame.render_widget(para, area);
}
