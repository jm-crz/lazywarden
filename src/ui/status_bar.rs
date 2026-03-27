use crate::app::Model;
use ratatui::{
    layout::Rect,
    style::Style,
    widgets::Paragraph,
    Frame,
};

pub fn render_status_bar(frame: &mut Frame, model: &Model, area: Rect) {
    let cfg = &model.ui_config;
    let (text, color) = match &model.status_message {
        Some((msg, true)) => (msg.as_str(), ratatui::style::Color::Red),
        Some((msg, false)) => (msg.as_str(), ratatui::style::Color::Yellow),
        None if model.searching => ("/ search mode — type to filter, Enter or Esc to exit", cfg.colors.item_selected_color()),
        None => ("↑↓ navigate  Tab switch pane  / search  [n]ew  [e]dit  [d]elete  [r]efresh  [q]uit", cfg.colors.label_color()),
    };

    let para = Paragraph::new(text).style(Style::default().fg(color));
    frame.render_widget(para, area);
}
