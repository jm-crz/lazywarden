use crate::app::{EditFormState, Model};
use crate::bw::types::CustomFieldType;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub fn render_edit_form(frame: &mut Frame, model: &Model, area: Rect) {
    let Some(form) = &model.edit_form else { return };

    // Clear the background for the form overlay
    frame.render_widget(Clear, area);

    let title = if form.is_new { " New Item " } else { " Edit Item " };
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let mut lines: Vec<Line> = vec![];
    let fields = form_fields(form);

    for (i, (label, value, masked)) in fields.iter().enumerate() {
        let is_active = i == form.active_field;
        let is_revealed = form.revealed_fields.contains(&i);
        let display_value = if *masked && !is_revealed {
            "•".repeat(value.len())
        } else {
            value.clone()
        };
        let cursor = if is_active { "▌" } else { "" };

        let label_style = if is_active {
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        };

        lines.push(Line::from(vec![
            Span::styled(format!("{:<12}", label), label_style),
            Span::raw(format!("{}{}", display_value, cursor)),
        ]));
    }

    // Custom fields section
    if let Some(custom_fields) = &form.item.fields {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("Custom Fields", Style::default().fg(Color::DarkGray).add_modifier(Modifier::UNDERLINED)),
        ]));
        let base_index = fields.len();
        for (ci, field) in custom_fields.iter().enumerate() {
            let fi = base_index + ci;
            let is_active = fi == form.active_field;
            let is_revealed = form.revealed_fields.contains(&fi);
            let display = if field.field_type == CustomFieldType::Hidden && !is_revealed {
                "•".repeat(field.value.as_deref().unwrap_or("").len())
            } else {
                field.value.clone().unwrap_or_default()
            };
            let cursor = if is_active { "▌" } else { "" };
            lines.push(Line::from(vec![
                Span::styled(format!("{:<12}", field.name.as_deref().unwrap_or("")), Style::default().fg(Color::DarkGray)),
                Span::raw(format!("{}{}", display, cursor)),
                Span::styled(
                    "  [x] del  [Alt+↑] up  [Alt+↓] down",
                    Style::default().fg(Color::DarkGray),
                ),
            ]));
        }
        lines.push(Line::from(vec![
            Span::styled("[Ctrl+A] Add custom field", Style::default().fg(Color::DarkGray)),
        ]));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("Tab next  Shift+Tab prev  Ctrl+S save  Esc cancel  Ctrl+V reveal", Style::default().fg(Color::DarkGray)),
    ]));

    let para = Paragraph::new(lines).block(block);
    frame.render_widget(para, area);
}

/// Returns (label, value, is_masked) for each standard field of the item.
fn form_fields(form: &EditFormState) -> Vec<(String, String, bool)> {
    use crate::bw::types::ItemType;
    let item = &form.item;
    let mut fields = vec![("Name:".to_string(), item.name.clone(), false)];

    match item.item_type {
        ItemType::Login => {
            let login = item.login.as_ref();
            fields.push(("Username:".to_string(), login.and_then(|l| l.username.clone()).unwrap_or_default(), false));
            fields.push(("Password:".to_string(), login.and_then(|l| l.password.clone()).unwrap_or_default(), true));
            fields.push(("URL:".to_string(), login.and_then(|l| l.uris.as_ref()?.first().and_then(|u| u.uri.clone())).unwrap_or_default(), false));
            fields.push(("Notes:".to_string(), item.notes.clone().unwrap_or_default(), false));
        }
        ItemType::SecureNote => {
            fields.push(("Notes:".to_string(), item.notes.clone().unwrap_or_default(), false));
        }
        ItemType::Card | ItemType::Identity => {
            fields.push(("Notes:".to_string(), item.notes.clone().unwrap_or_default(), false));
        }
    }
    fields
}
