use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Padding, Paragraph},
    Frame,
};
use crate::app::Model;

pub fn render_keybindings_modal(frame: &mut Frame, model: &Model) {
    let cfg = &model.ui_config;
    let area = frame.area();
    let modal = centered_rect(52, 36, area);

    frame.render_widget(Clear, modal);

    let block = Block::default()
        .title(" Key Bindings ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(cfg.colors.border_focused_color()))
        .title_style(Style::default().fg(cfg.colors.title_color()).add_modifier(Modifier::BOLD))
        .padding(Padding::new(2, 2, 1, 1));

    let heading = |text: &'static str| -> Line<'static> {
        Line::from(Span::styled(text, Style::default().fg(cfg.colors.title_color()).add_modifier(Modifier::BOLD)))
    };
    let row = |key: &'static str, desc: &'static str| -> Line<'static> {
        Line::from(vec![
            Span::styled(format!("  {:<12}", key), Style::default().fg(cfg.colors.item_selected_color())),
            Span::styled(desc, Style::default().fg(cfg.colors.item_name_color())),
        ])
    };

    let lines = vec![
        heading("Navigation"),
        row("↑ / ↓",      "Navigate items / folders"),
        row("Tab",         "Switch pane"),
        row("Enter",       "Select item"),
        row("Esc",         "Deselect"),
        Line::from(""),
        heading("Vault"),
        row("n",           "New item"),
        row("e",           "Edit selected item"),
        row("d",           "Delete (asks confirmation)"),
        row("r",           "Refresh vault"),
        row("v",           "Reveal / hide password"),
        row("c",           "Copy password"),
        row("u",           "Copy username"),
        Line::from(""),
        heading("Edit Form"),
        row("Tab / S+Tab", "Next / previous field"),
        row("Backspace",   "Delete last character"),
        row("Ctrl+S",      "Save item"),
        row("Ctrl+A",      "Add custom field"),
        row("Ctrl+V",      "Reveal / hide field"),
        row("Esc",         "Cancel edit"),
        Line::from(""),
        heading("Search"),
        row("/",           "Start search"),
        row("Esc / Enter", "Exit search"),
        Line::from(""),
        heading("App"),
        row("Ctrl+K",      "Show / hide this modal"),
        row("q",           "Quit"),
        Line::from(""),
        Line::from(Span::styled(
            "  Press any key to close",
            Style::default().fg(cfg.colors.label_color()),
        )),
    ];

    let para = Paragraph::new(lines).block(block);
    frame.render_widget(para, modal);
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect {
        x,
        y,
        width: width.min(area.width),
        height: height.min(area.height),
    }
}
