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

    let folder_list = model.visible_folder_list();

    let items: Vec<ListItem> = folder_list.iter().map(|entry| {
        let indent = "  ".repeat(entry.depth);
        let icon = if entry.has_children {
            if entry.is_expanded { "▾ " } else { "▸ " }
        } else {
            ""
        };
        // Extra indent for leaf children so they align past the parent's icon
        let leaf_pad = if !entry.has_children && entry.depth > 0 { "  " } else { "" };
        let label = format!("{}{}{}{}", indent, icon, leaf_pad, entry.display_name);
        ListItem::new(label).style(Style::default().fg(cfg.colors.item_name_color()))
    }).collect();

    let selected_index = folder_list.iter().position(|e| e.id == model.selected_folder_id);

    let mut state = ListState::default();
    state.select(selected_index);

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
