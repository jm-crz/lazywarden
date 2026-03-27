use crate::bw::types::{Folder, VaultItem};
use crate::clipboard::ClipboardBackend;
use crate::config::Config;
use crate::message::{Message, Pane};
use crate::ui::layout::LayoutMode;

#[derive(Debug, Clone, PartialEq)]
pub enum AppScreen {
    Unlock,
    Browse,
    Edit,
}

#[derive(Debug, Clone)]
pub struct EditFormState {
    pub item: VaultItem,
    pub is_new: bool,
    pub active_field: usize,
    pub revealed_fields: std::collections::HashSet<usize>,
}

#[derive(Debug)]
pub struct Model {
    pub screen: AppScreen,
    pub config: Config,
    pub clipboard: Option<ClipboardBackend>,

    // Auth
    pub password_input: String,
    pub session_token: Option<String>,
    pub unlock_error: Option<String>,

    // Vault data (cached after unlock)
    pub items: Vec<VaultItem>,
    pub folders: Vec<Folder>,

    // Navigation
    pub selected_folder_id: Option<String>,
    pub selected_item_id: Option<String>,
    pub focused_pane: Pane,
    pub folder_overlay_open: bool,

    // Search
    pub search_query: String,

    // Edit
    pub edit_form: Option<EditFormState>,

    // Layout
    pub layout_mode: LayoutMode,

    // Status bar
    pub status_message: Option<(String, bool)>, // (message, is_error)

    pub should_quit: bool,
}

impl Model {
    pub fn new(config: Config, clipboard: Option<ClipboardBackend>, terminal_width: u16) -> Self {
        Self {
            screen: AppScreen::Unlock,
            config,
            clipboard,
            password_input: String::new(),
            session_token: None,
            unlock_error: None,
            items: vec![],
            folders: vec![],
            selected_folder_id: None,
            selected_item_id: None,
            focused_pane: Pane::Items,
            folder_overlay_open: false,
            search_query: String::new(),
            edit_form: None,
            layout_mode: LayoutMode::from_width(terminal_width),
            status_message: None,
            should_quit: false,
        }
    }

    /// Filtered items based on current folder and search query.
    pub fn visible_items(&self) -> Vec<&VaultItem> {
        self.items.iter().filter(|item| {
            // Folder filter
            let folder_match = match &self.selected_folder_id {
                None => true,
                Some(id) => item.folder_id.as_deref() == Some(id.as_str()),
            };
            // Search filter
            let search_match = if self.search_query.is_empty() {
                true
            } else {
                item.name.to_lowercase().contains(&self.search_query.to_lowercase())
            };
            folder_match && search_match
        }).collect()
    }
}

/// Pure state transition function.
pub fn update(mut model: Model, msg: Message) -> Model {
    match msg {
        Message::UnlockAttempt(pw) => {
            model.password_input = pw;
            model.unlock_error = None;
        }
        Message::UnlockSubmit => {
            // Side effect dispatches the actual bw unlock; nothing to do in pure update.
        }
        Message::UnlockSuccess(token) => {
            model.session_token = Some(token);
            model.password_input.clear();
            model.screen = AppScreen::Browse;
            model.unlock_error = None;
        }
        Message::UnlockError(e) => {
            model.unlock_error = Some(e);
            model.password_input.clear();
        }
        Message::ItemsLoaded(items, folders) => {
            model.items = items;
            model.folders = folders;
        }
        Message::SelectFolder(id) => {
            model.selected_folder_id = id;
            model.selected_item_id = None;
            model.folder_overlay_open = false;
        }
        Message::SelectItem(id) => {
            model.selected_item_id = id;
        }
        Message::SearchQueryChanged(q) => {
            model.search_query = q;
            model.selected_item_id = None;
        }
        Message::SearchClear => {
            model.search_query.clear();
            model.selected_item_id = None;
        }
        Message::FocusPane(pane) => {
            model.focused_pane = pane;
        }
        Message::ToggleFolderOverlay => {
            model.folder_overlay_open = !model.folder_overlay_open;
        }
        Message::Resize(w, _h) => {
            model.layout_mode = LayoutMode::from_width(w);
        }
        Message::StatusClear => {
            model.status_message = None;
        }
        Message::LoadError(e) | Message::SaveError(e) | Message::DeleteError(e)
        | Message::ClipboardError(e) => {
            model.status_message = Some((e, true));
        }
        Message::SaveComplete(item) => {
            if let Some(pos) = model.items.iter().position(|i| i.id == item.id) {
                model.items[pos] = item;
            } else {
                model.items.push(item);
            }
            model.edit_form = None;
            model.screen = AppScreen::Browse;
        }
        Message::DeleteComplete(id) => {
            model.items.retain(|i| i.id != id);
            model.selected_item_id = None;
        }
        Message::CancelEdit => {
            model.edit_form = None;
            model.screen = AppScreen::Browse;
        }
        Message::AutoLock => {
            model.session_token = None;
            model.items.clear();
            model.folders.clear();
            model.screen = AppScreen::Unlock;
            model.status_message = Some(("Vault locked due to inactivity.".into(), false));
        }
        Message::Quit => {
            model.should_quit = true;
        }
        _ => {}
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bw::types::ItemType;

    fn default_model() -> Model {
        Model::new(Config::default(), None, 120)
    }

    #[test]
    fn unlock_success_transitions_to_browse() {
        let model = default_model();
        assert_eq!(model.screen, AppScreen::Unlock);
        let model = update(model, Message::UnlockSuccess("tok123".into()));
        assert_eq!(model.screen, AppScreen::Browse);
        assert_eq!(model.session_token.unwrap(), "tok123");
        assert!(model.password_input.is_empty());
    }

    #[test]
    fn unlock_error_clears_password() {
        let model = default_model();
        let model = update(model, Message::UnlockAttempt("wrong".into()));
        let model = update(model, Message::UnlockError("Invalid password".into()));
        assert!(model.password_input.is_empty());
        assert_eq!(model.unlock_error.unwrap(), "Invalid password");
    }

    #[test]
    fn items_loaded_populates_model() {
        let model = default_model();
        let items = vec![make_item("1", "GitHub"), make_item("2", "Gmail")];
        let folders = vec![Folder { id: "f1".into(), name: "Work".into() }];
        let model = update(model, Message::ItemsLoaded(items, folders));
        assert_eq!(model.items.len(), 2);
        assert_eq!(model.folders.len(), 1);
    }

    #[test]
    fn visible_items_filters_by_search() {
        let mut model = default_model();
        model.items = vec![make_item("1", "GitHub"), make_item("2", "Gmail"), make_item("3", "AWS")];
        model.search_query = "git".into();
        let visible = model.visible_items();
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].name, "GitHub");
    }

    #[test]
    fn visible_items_filters_by_folder() {
        let mut model = default_model();
        model.items = vec![
            VaultItem { id: "1".into(), name: "Work item".into(), folder_id: Some("f1".into()),
                item_type: ItemType::Login, login: None, notes: None, fields: None },
            VaultItem { id: "2".into(), name: "Personal item".into(), folder_id: Some("f2".into()),
                item_type: ItemType::Login, login: None, notes: None, fields: None },
        ];
        model.selected_folder_id = Some("f1".into());
        let visible = model.visible_items();
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].name, "Work item");
    }

    #[test]
    fn auto_lock_clears_session_and_returns_to_unlock() {
        let mut model = default_model();
        model.session_token = Some("tok".into());
        model.screen = AppScreen::Browse;
        model.items = vec![make_item("1", "GitHub")];
        let model = update(model, Message::AutoLock);
        assert_eq!(model.screen, AppScreen::Unlock);
        assert!(model.session_token.is_none());
        assert!(model.items.is_empty());
    }

    #[test]
    fn resize_updates_layout_mode() {
        let model = default_model();
        let model = update(model, Message::Resize(60, 24));
        assert_eq!(model.layout_mode, LayoutMode::Narrow);
        let model = update(model, Message::Resize(100, 24));
        assert_eq!(model.layout_mode, LayoutMode::Medium);
        let model = update(model, Message::Resize(200, 24));
        assert_eq!(model.layout_mode, LayoutMode::Wide);
    }

    fn make_item(id: &str, name: &str) -> VaultItem {
        VaultItem {
            id: id.into(), name: name.into(), folder_id: None,
            item_type: ItemType::Login, login: None, notes: None, fields: None,
        }
    }
}
