use crate::app::Model;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub fn render_delete_modal(frame: &mut Frame, model: &Model) {
    let Some(item_id) = &model.confirm_delete else { return };

    let item_name = model.items.iter()
        .find(|i| &i.id == item_id)
        .map(|i| i.name.as_str())
        .unwrap_or("this item");

    let area = frame.area();

    // Dynamic width based on item name length (min 36)
    let content_width = (item_name.len() as u16 + 12).max(34);
    let width = (content_width + 2).min(area.width);
    let height = 5u16.min(area.height);
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    let rect = Rect { x, y, width, height };

    let block = Block::default()
        .title(" Delete Item ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Red))
        .title_style(Style::default().fg(Color::Red).add_modifier(Modifier::BOLD));

    let text = format!(
        "Delete \"{}\"?\n\n[y] confirm   any key cancel",
        item_name
    );

    frame.render_widget(Clear, rect);
    frame.render_widget(
        Paragraph::new(text)
            .block(block)
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::White)),
        rect,
    );
}
