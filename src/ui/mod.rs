pub mod folder_pane;
pub mod detail_pane;
pub mod edit_form;
pub mod item_list;
pub mod layout;
pub mod status_bar;
pub mod unlock;

use crate::app::{AppScreen, Model};
use crate::message::Pane;
use crate::ui::layout::LayoutMode;
use folder_pane::render_folder_pane;
use item_list::render_item_list;
use detail_pane::render_detail_pane;
use edit_form::render_edit_form;
use status_bar::render_status_bar;
use unlock::render_unlock;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    Frame,
};

pub fn view(frame: &mut Frame, model: &Model) {
    match model.screen {
        AppScreen::Unlock => {
            render_unlock(frame, model);
        }
        AppScreen::Browse | AppScreen::Edit => {
            render_browse(frame, model);
        }
    }
}

fn render_browse(frame: &mut Frame, model: &Model) {
    let area = frame.area();
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);

    let content_area = vertical[0];
    let status_area = vertical[1];

    render_status_bar(frame, model, status_area);

    match model.layout_mode {
        LayoutMode::Wide => render_wide(frame, model, content_area),
        LayoutMode::Medium => render_medium(frame, model, content_area),
        LayoutMode::Narrow => render_narrow(frame, model, content_area),
    }

    if model.screen == AppScreen::Edit {
        // Render edit form as overlay centered in content area
        let form_area = centered_rect(80, 80, content_area);
        render_edit_form(frame, model, form_area);
    }
}

fn render_wide(frame: &mut Frame, model: &Model, area: ratatui::layout::Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(35),
            Constraint::Percentage(45),
        ])
        .split(area);
    render_folder_pane(frame, model, chunks[0]);
    render_item_list(frame, model, chunks[1]);
    render_detail_pane(frame, model, chunks[2]);
}

fn render_medium(frame: &mut Frame, model: &Model, area: ratatui::layout::Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(area);
    render_item_list(frame, model, chunks[0]);
    render_detail_pane(frame, model, chunks[1]);

    if model.folder_overlay_open {
        let overlay = centered_rect(40, 60, area);
        render_folder_pane(frame, model, overlay);
    }
}

fn render_narrow(frame: &mut Frame, model: &Model, area: ratatui::layout::Rect) {
    if model.selected_item_id.is_some() {
        render_detail_pane(frame, model, area);
    } else if model.folder_overlay_open {
        render_folder_pane(frame, model, area);
    } else {
        render_item_list(frame, model, area);
    }
}

/// Returns a centered rect of (percent_x, percent_y) of `area`.
fn centered_rect(percent_x: u16, percent_y: u16, area: ratatui::layout::Rect) -> ratatui::layout::Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}
