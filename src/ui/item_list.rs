use crate::app::Model;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState},
    Frame,
};

pub fn render_item_list(frame: &mut Frame, model: &Model, area: Rect) {
    let visible = model.visible_items();

    let items: Vec<ListItem> = visible.iter().map(|item| {
        ListItem::new(item.name.clone())
    }).collect();

    let selected_index = visible.iter()
        .position(|i| Some(&i.id) == model.selected_item_id.as_ref());

    let mut state = ListState::default();
    state.select(selected_index);

    let title = if model.search_query.is_empty() {
        format!(" Items ({}) ", visible.len())
    } else {
        format!(" Items ({}) [/{}] ", visible.len(), model.search_query)
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .highlight_symbol("▶ ");

    frame.render_stateful_widget(list, area, &mut state);
}
