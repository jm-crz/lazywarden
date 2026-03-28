use crate::app::Model;
use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph},
    Frame,
};

pub fn render_search_bar(frame: &mut Frame, model: &Model, area: Rect) {
    let cfg = &model.ui_config;
    let p = &cfg.padding;

    let border_color = if model.searching {
        cfg.colors.border_focused_color()
    } else {
        cfg.colors.border_unfocused_color()
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .padding(Padding::new(p.left, p.right, 0, 0));

    let content = if model.searching {
        Line::from(vec![
            Span::raw(&model.search_query),
            Span::styled("▌", Style::default().add_modifier(Modifier::BOLD).fg(cfg.colors.border_focused_color())),
        ])
    } else if !model.search_query.is_empty() {
        Line::from(vec![
            Span::styled(&model.search_query, Style::default().fg(cfg.colors.item_name_color())),
            Span::styled("  (press / to search again, Esc to clear)", Style::default().fg(cfg.colors.label_color())),
        ])
    } else {
        Line::from(Span::styled(
            "Press / to search",
            Style::default().fg(cfg.colors.label_color()),
        ))
    };

    let para = Paragraph::new(content).block(block);
    frame.render_widget(para, area);
}
