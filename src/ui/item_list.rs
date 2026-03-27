use crate::app::Model;
use crate::message::Pane;
use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState, Padding},
    Frame,
};

pub fn render_item_list(frame: &mut Frame, model: &Model, area: Rect) {
    let cfg = &model.ui_config;
    let focused = model.focused_pane == Pane::Items;
    let border_color = if focused {
        cfg.colors.border_focused_color()
    } else {
        cfg.colors.border_unfocused_color()
    };
    let p = &cfg.padding;

    let visible = model.visible_items();

    let items: Vec<ListItem> = visible
        .iter()
        .map(|item| ListItem::new(item.name.clone()).style(Style::default().fg(cfg.colors.item_name_color())))
        .collect();

    let selected_index = visible
        .iter()
        .position(|i| Some(&i.id) == model.selected_item_id.as_ref());

    let mut state = ListState::default();
    state.select(selected_index);

    let title = if model.searching {
        format!(" Items ({}) [/{}▌] ", visible.len(), model.search_query)
    } else if !model.search_query.is_empty() {
        format!(" Items ({}) [/{}] ", visible.len(), model.search_query)
    } else {
        format!(" Items ({}) ", visible.len())
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .padding(Padding::new(p.left, p.right, p.top, p.bottom));

    let list = List::new(items)
        .block(block)
        .highlight_style(
            Style::default()
                .fg(cfg.colors.item_selected_color())
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");

    frame.render_stateful_widget(list, area, &mut state);
}
