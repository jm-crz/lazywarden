use crate::app::Model;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::Paragraph,
    Frame,
};

pub fn render_status_bar(frame: &mut Frame, model: &Model, area: Rect) {
    let (text, color) = if let Some(msg) = &model.loading_message {
        (msg.as_str(), Color::White)
    } else {
        match &model.status_message {
            Some((msg, true)) => (msg.as_str(), Color::Red),
            Some((msg, false)) => (msg.as_str(), Color::Yellow),
            None => ("", Color::Reset),
        }
    };

    let para = Paragraph::new(text).style(Style::default().fg(color));
    frame.render_widget(para, area);
}
