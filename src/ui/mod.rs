pub mod delete_modal;
pub mod folder_pane;
pub mod detail_pane;
pub mod edit_form;
pub mod item_list;
pub mod keybindings_modal;
pub mod layout;
pub mod quit_modal;
pub mod search_bar;
pub mod status_bar;
pub mod unlock;

use crate::app::{AppScreen, Model};
use crate::ui::layout::LayoutMode;
use delete_modal::render_delete_modal;
use folder_pane::render_folder_pane;
use item_list::render_item_list;
use detail_pane::render_detail_pane;
use edit_form::render_edit_form;
use keybindings_modal::render_keybindings_modal;
use quit_modal::render_quit_modal;
use search_bar::render_search_bar;
use status_bar::render_status_bar;
use unlock::render_unlock;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    Frame,
};

pub fn view(frame: &mut Frame, model: &Model) {
    match model.screen {
        AppScreen::Unlock => render_unlock(frame, model),
        AppScreen::Browse | AppScreen::Edit => render_browse(frame, model),
    }
    if model.show_keybindings {
        render_keybindings_modal(frame, model);
    }
    if model.confirm_quit {
        render_quit_modal(frame, model);
    }
    if model.confirm_delete.is_some() {
        render_delete_modal(frame, model);
    }
}

fn render_browse(frame: &mut Frame, model: &Model) {
    let area = frame.area();

    // Reserve bottom: search box (3 lines) then status/warning (1 line)
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(3), Constraint::Length(1)])
        .split(area);

    render_search_bar(frame, model, vertical[1]);
    render_status_bar(frame, model, vertical[2]);
    let content = vertical[0];

    match model.layout_mode {
        LayoutMode::Wide => render_wide(frame, model, content),
        LayoutMode::Narrow => render_narrow(frame, model, content),
    }

    if model.screen == AppScreen::Edit {
        let form_area = centered_rect(80, 80, content);
        render_edit_form(frame, model, form_area);
    }
}

/// Wide layout: folders on left, items+detail stacked on right.
fn render_wide(frame: &mut Frame, model: &Model, area: ratatui::layout::Rect) {
    // Horizontal split: folders | right_column
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(22), Constraint::Percentage(78)])
        .split(area);

    render_folder_pane(frame, model, columns[0]);

    // Right column: items on top, detail on bottom
    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(columns[1]);

    render_item_list(frame, model, right[0]);
    render_detail_pane(frame, model, right[1]);
}

/// Narrow layout: all three panes stacked vertically.
fn render_narrow(frame: &mut Frame, model: &Model, area: ratatui::layout::Rect) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(35),
            Constraint::Percentage(40),
        ])
        .split(area);

    render_folder_pane(frame, model, rows[0]);
    render_item_list(frame, model, rows[1]);
    render_detail_pane(frame, model, rows[2]);
}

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
