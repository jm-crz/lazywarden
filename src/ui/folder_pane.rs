use crate::app::Model;
use crate::message::Pane;
use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState, Padding},
    Frame,
};

pub fn render_folder_pane(frame: &mut Frame, model: &Model, area: Rect) {
    let cfg = &model.ui_config;
    let focused = model.focused_pane == Pane::Folders;
    let border_color = if focused {
        cfg.colors.border_focused_color()
    } else {
        cfg.colors.border_unfocused_color()
    };
    let p = &cfg.padding;

    let mut items: Vec<ListItem> = vec![ListItem::new("All Items")];
    for folder in &model.folders {
        items.push(ListItem::new(format!("  {}", folder.name)));
    }

    let selected_index = selected_folder_index(model);
    let mut state = ListState::default();
    state.select(Some(selected_index));

    let block = Block::default()
        .title(" Folders ")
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

fn selected_folder_index(model: &Model) -> usize {
    match &model.selected_folder_id {
        None => 0,
        Some(id) => model
            .folders
            .iter()
            .position(|f| f.id.as_deref() == Some(id.as_str()))
            .map(|i| i + 1)
            .unwrap_or(0),
    }
}
