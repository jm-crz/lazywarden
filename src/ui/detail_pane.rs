use crate::app::Model;
use crate::message::Pane;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render_detail_pane(frame: &mut Frame, model: &Model, area: Rect) {
    let focused = model.focused_pane == Pane::Detail;
    let border_color = if focused { Color::Cyan } else { Color::DarkGray };

    let block = Block::default()
        .title(" Detail ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color));

    let selected = model.selected_item_id.as_ref()
        .and_then(|id| model.items.iter().find(|i| &i.id == id));

    let Some(item) = selected else {
        let para = Paragraph::new("Select an item to view details")
            .block(block)
            .style(Style::default().fg(Color::DarkGray));
        frame.render_widget(para, area);
        return;
    };

    let mut lines: Vec<Line> = vec![
        Line::from(vec![
            Span::styled(&item.name, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        ]),
    ];

    if let Some(login) = &item.login {
        if let Some(username) = &login.username {
            lines.push(Line::from(vec![
                Span::styled("User: ", Style::default().fg(Color::DarkGray)),
                Span::raw(username),
            ]));
        }
        if let Some(password) = &login.password {
            let (pass_display, hint) = if model.detail_reveal_password {
                (password.as_str(), "  [v] hide  [c] copy")
            } else {
                ("••••••••••", "  [v] reveal  [c] copy")
            };
            lines.push(Line::from(vec![
                Span::styled("Pass: ", Style::default().fg(Color::DarkGray)),
                Span::raw(pass_display),
                Span::styled(hint, Style::default().fg(Color::DarkGray)),
            ]));
        }
        if let Some(uris) = &login.uris {
            if let Some(uri) = uris.first() {
                lines.push(Line::from(vec![
                    Span::styled("URL:  ", Style::default().fg(Color::DarkGray)),
                    Span::raw(uri.uri.as_deref().unwrap_or("")),
                ]));
            }
        }
    }

    if let Some(notes) = &item.notes {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("Notes:", Style::default().fg(Color::DarkGray)),
        ]));
        for note_line in notes.lines() {
            lines.push(Line::from(note_line.to_string()));
        }
    }

    if let Some(fields) = &item.fields {
        if !fields.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from(vec![
                Span::styled("Custom Fields:", Style::default().fg(Color::DarkGray)),
            ]));
            for field in fields {
                let value = match field.field_type {
                    crate::bw::types::CustomFieldType::Hidden if !model.detail_reveal_password => "••••••••",
                    _ => field.value.as_deref().unwrap_or(""),
                };
                lines.push(Line::from(format!("  {}: {}", field.name.as_deref().unwrap_or(""), value)));
            }
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("[e] edit  [d] delete  [u] copy user  [c] copy pass", Style::default().fg(Color::DarkGray)),
    ]));

    let para = Paragraph::new(lines).block(block);
    frame.render_widget(para, area);
}
