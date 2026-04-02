use crate::app::Model;
use crate::message::Pane;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph},
    Frame,
};

pub fn render_detail_pane(frame: &mut Frame, model: &Model, area: Rect) {
    let cfg = &model.ui_config;
    let focused = model.focused_pane == Pane::Detail;
    let border_color = if focused {
        cfg.colors.border_focused_color()
    } else {
        cfg.colors.border_unfocused_color()
    };
    let p = &cfg.padding;

    let block = Block::default()
        .title(" Detail ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .padding(Padding::new(p.left, p.right, p.top, p.bottom));

    let selected = model
        .selected_item_id
        .as_ref()
        .and_then(|id| model.items.iter().find(|i| &i.id == id));

    let Some(item) = selected else {
        let para = Paragraph::new("Select an item to view details")
            .block(block)
            .style(Style::default().fg(cfg.colors.label_color()));
        frame.render_widget(para, area);
        return;
    };

    let label_style = Style::default().fg(Color::White);
    let value_style = Style::default().fg(cfg.colors.password_color());
    let heading_style = Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD);

    // Title: "Folder / Item Name" or just "Item Name" if no folder
    let folder_name = item.folder_id.as_ref()
        .and_then(|fid| model.folders.iter().find(|f| f.id.as_deref() == Some(fid.as_str())))
        .map(|f| f.name.as_str());
    let title_text = match folder_name {
        Some(folder) => format!("{}/{}", folder, item.name),
        None => item.name.clone(),
    };

    let mut lines: Vec<Line> = vec![
        Line::from(Span::styled(title_text, heading_style)),
        Line::from(""), // gap between title and fields
    ];

    if let Some(login) = &item.login {
        if let Some(username) = &login.username {
            lines.push(Line::from(vec![
                Span::styled("User:     ", label_style),
                Span::styled(username.as_str(), value_style),
            ]));
        }
        if let Some(password) = &login.password {
            let pass_display = if model.detail_reveal_password { password.as_str() } else { "••••••••••" };
            let hint = if model.detail_reveal_password { "  [v] hide  [c] copy" } else { "  [v] reveal  [c] copy" };
            lines.push(Line::from(vec![
                Span::styled("Pass: ", Style::default().fg(Color::White)),
                Span::styled(pass_display, Style::default().fg(cfg.colors.password_color())),
                Span::styled(hint, Style::default().fg(Color::DarkGray)),
            ]));
        }
        if let Some(uris) = &login.uris {
            if let Some(uri) = uris.first() {
                lines.push(Line::from(vec![
                    Span::styled("URL:      ", label_style),
                    Span::styled(uri.uri.as_deref().unwrap_or(""), value_style),
                ]));
            }
        }
    }

    if let Some(notes) = &item.notes {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled("Notes:", label_style)));
        for note_line in notes.lines() {
            lines.push(Line::from(Span::styled(note_line.to_string(), value_style)));
        }
    }

    if let Some(fields) = &item.fields {
        if !fields.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled("Custom Fields:", heading_style)));
            lines.push(Line::from(""));
            for field in fields {
                let value = match field.field_type {
                    crate::bw::types::CustomFieldType::Hidden if !model.detail_reveal_password => "••••••••",
                    _ => field.value.as_deref().unwrap_or(""),
                };
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("{}: ", field.name.as_deref().unwrap_or("")),
                        label_style,
                    ),
                    Span::styled(value, value_style),
                ]));
            }
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "[e] edit  [d] delete  [u] copy user  [c] copy pass",
        Style::default().fg(Color::DarkGray),
    )));

    let para = Paragraph::new(lines)
        .block(block)
        .scroll((model.detail_scroll, 0));
    frame.render_widget(para, area);
}
