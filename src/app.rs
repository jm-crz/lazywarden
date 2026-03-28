use crate::bw::types::{Folder, VaultItem};
use crate::clipboard::ClipboardBackend;
use crate::config::Config;
use crate::message::{Message, Pane};
use crate::ui::layout::LayoutMode;
use crate::ui_config::UiConfig;

#[derive(Debug, Clone, PartialEq)]
pub enum AppScreen {
    Unlock,
    Browse,
    Edit,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnlockMode {
    Unlock,
    Login,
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
    pub ui_config: UiConfig,
    pub clipboard: Option<ClipboardBackend>,

    // Auth
    pub password_input: String,
    pub session_token: Option<String>,
    pub unlock_error: Option<String>,
    pub unlock_mode: UnlockMode,
    pub email_input: String,
    pub remember_me: bool,
    pub unlock_active_field: usize,  // 0 = email, 1 = password (login mode only)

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
    pub searching: bool,

    // Detail view
    pub detail_reveal_password: bool,

    // Edit
    pub edit_form: Option<EditFormState>,

    // Layout
    pub layout_mode: LayoutMode,

    // Status bar
    pub status_message: Option<(String, bool)>, // (message, is_error)

    pub should_quit: bool,

    // Bitwarden account info (loaded at startup)
    pub bw_email: Option<String>,
    pub bw_server: Option<String>,
}

impl Model {
    pub fn new(
        config: Config,
        ui_config: UiConfig,
        clipboard: Option<ClipboardBackend>,
        terminal_width: u16,
        bw_email: Option<String>,
        bw_server: Option<String>,
        unlock_mode: UnlockMode,
        remembered_email: String,
        remember_me: bool,
    ) -> Self {
        Self {
            screen: AppScreen::Unlock,
            config,
            ui_config,
            clipboard,
            password_input: String::new(),
            session_token: None,
            unlock_error: None,
            unlock_mode,
            email_input: remembered_email,
            remember_me,
            unlock_active_field: 0,
            items: vec![],
            folders: vec![],
            selected_folder_id: None,
            selected_item_id: None,
            focused_pane: Pane::Items,
            folder_overlay_open: false,
            search_query: String::new(),
            searching: false,
            detail_reveal_password: false,
            edit_form: None,
            layout_mode: LayoutMode::from_width(terminal_width),
            status_message: None,
            should_quit: false,
            bw_email,
            bw_server,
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
            model.detail_reveal_password = false;
        }
        Message::SearchActivate => {
            model.searching = true;
            model.search_query.clear();
            model.selected_item_id = None;
        }
        Message::SearchQueryChanged(q) => {
            model.search_query = q;
            model.selected_item_id = None;
        }
        Message::SearchClear => {
            model.searching = false;
            model.search_query.clear();
            model.selected_item_id = None;
        }
        Message::ToggleDetailReveal => {
            model.detail_reveal_password = !model.detail_reveal_password;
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
        Message::NextItem => {
            let visible = model.visible_items().into_iter().map(|i| i.id.clone()).collect::<Vec<_>>();
            if let Some(current_id) = &model.selected_item_id {
                if let Some(pos) = visible.iter().position(|id| id == current_id) {
                    if pos + 1 < visible.len() {
                        model.selected_item_id = Some(visible[pos + 1].clone());
                    }
                }
            } else if !visible.is_empty() {
                model.selected_item_id = Some(visible[0].clone());
            }
        }
        Message::PrevItem => {
            let visible = model.visible_items().into_iter().map(|i| i.id.clone()).collect::<Vec<_>>();
            if let Some(current_id) = &model.selected_item_id {
                if let Some(pos) = visible.iter().position(|id| id == current_id) {
                    if pos > 0 {
                        model.selected_item_id = Some(visible[pos - 1].clone());
                    }
                }
            }
        }
        Message::OpenCreate => {
            use crate::bw::types::ItemType;
            model.edit_form = Some(EditFormState {
                item: VaultItem {
                    id: String::new(),
                    name: String::new(),
                    folder_id: model.selected_folder_id.clone(),
                    item_type: ItemType::Login,
                    login: Some(crate::bw::types::LoginData {
                        username: Some(String::new()),
                        password: Some(String::new()),
                        uris: Some(vec![]),
                    }),
                    notes: None,
                    fields: Some(vec![]),
                },
                is_new: true,
                active_field: 0,
                revealed_fields: std::collections::HashSet::new(),
            });
            model.screen = AppScreen::Edit;
        }
        Message::OpenEdit(id) => {
            if let Some(item) = model.items.iter().find(|i| i.id == id).cloned() {
                model.edit_form = Some(EditFormState {
                    item,
                    is_new: false,
                    active_field: 0,
                    revealed_fields: std::collections::HashSet::new(),
                });
                model.screen = AppScreen::Edit;
            }
        }
        Message::EditFieldFocus(idx) => {
            if let Some(form) = &mut model.edit_form {
                form.active_field = idx;
            }
        }
        Message::AddCustomField => {
            use crate::bw::types::{CustomField, CustomFieldType};
            if let Some(form) = &mut model.edit_form {
                let fields = form.item.fields.get_or_insert_with(Vec::new);
                fields.push(CustomField { name: Some("New Field".into()), value: Some(String::new()), field_type: CustomFieldType::Text });
            }
        }
        Message::RemoveCustomField(idx) => {
            if let Some(form) = &mut model.edit_form {
                if let Some(fields) = &mut form.item.fields {
                    if idx < fields.len() { fields.remove(idx); }
                }
            }
        }
        Message::MoveCustomFieldUp(idx) => {
            if let Some(form) = &mut model.edit_form {
                if let Some(fields) = &mut form.item.fields {
                    if idx > 0 && idx < fields.len() { fields.swap(idx - 1, idx); }
                }
            }
        }
        Message::MoveCustomFieldDown(idx) => {
            if let Some(form) = &mut model.edit_form {
                if let Some(fields) = &mut form.item.fields {
                    if idx + 1 < fields.len() { fields.swap(idx, idx + 1); }
                }
            }
        }
        Message::ToggleFieldReveal(idx) => {
            if let Some(form) = &mut model.edit_form {
                if form.revealed_fields.contains(&idx) {
                    form.revealed_fields.remove(&idx);
                } else {
                    form.revealed_fields.insert(idx);
                }
            }
        }
        Message::ClearClipboard => {
            // Clipboard is cleared by the side-effect task; this message
            // just updates the status bar if desired.
        }
        Message::NextFolder => {
            // "All Items" is index 0, folders are 1..
            let current_idx = match &model.selected_folder_id {
                None => 0usize,
                Some(id) => model.folders.iter().position(|f| f.id.as_deref() == Some(id.as_str())).map(|i| i + 1).unwrap_or(0),
            };
            let next = (current_idx + 1).min(model.folders.len());
            model.selected_folder_id = if next == 0 { None } else { model.folders.get(next - 1).and_then(|f| f.id.clone()) };
            model.selected_item_id = None;
        }
        Message::PrevFolder => {
            let current_idx = match &model.selected_folder_id {
                None => 0usize,
                Some(id) => model.folders.iter().position(|f| f.id.as_deref() == Some(id.as_str())).map(|i| i + 1).unwrap_or(0),
            };
            if current_idx == 0 {
                // already at "All Items"
            } else if current_idx == 1 {
                model.selected_folder_id = None;
            } else {
                model.selected_folder_id = model.folders.get(current_idx - 2).and_then(|f| f.id.clone());
            }
            model.selected_item_id = None;
        }
        Message::LoginEmailChanged(s) => {
            model.email_input = s;
            model.unlock_error = None;
        }
        Message::ToggleRememberMe => {
            model.remember_me = !model.remember_me;
        }
        Message::LoginSubmit => {
            // Side effect dispatches bw login; nothing in pure update.
        }
        Message::LoginSuccess(token) => {
            model.session_token = Some(token);
            model.password_input.clear();
            model.screen = AppScreen::Browse;
            model.unlock_error = None;
            model.unlock_mode = UnlockMode::Unlock;
        }
        Message::LoginError(e) => {
            model.unlock_error = Some(e);
            model.password_input.clear();
        }
        Message::UnlockFocusField(i) => {
            model.unlock_active_field = i;
        }
        _ => {}
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bw::types::ItemType;
    use crate::ui_config::UiConfig;

    fn default_model() -> Model {
        Model::new(Config::default(), UiConfig::default(), None, 120, None, None, UnlockMode::Unlock, String::new(), false)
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
        let folders = vec![Folder { id: Some("f1".into()), name: "Work".into() }];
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
        assert_eq!(model.layout_mode, LayoutMode::Wide);
        let model = update(model, Message::Resize(200, 24));
        assert_eq!(model.layout_mode, LayoutMode::Wide);
    }

    fn make_item(id: &str, name: &str) -> VaultItem {
        VaultItem {
            id: id.into(), name: name.into(), folder_id: None,
            item_type: ItemType::Login, login: None, notes: None, fields: None,
        }
    }

    #[test]
    fn next_item_advances_selection() {
        let mut model = default_model();
        model.screen = AppScreen::Browse;
        model.items = vec![make_item("1", "A"), make_item("2", "B"), make_item("3", "C")];
        model.selected_item_id = Some("1".into());
        let model = update(model, Message::NextItem);
        assert_eq!(model.selected_item_id.as_deref(), Some("2"));
    }

    #[test]
    fn prev_item_does_not_go_below_zero() {
        let mut model = default_model();
        model.screen = AppScreen::Browse;
        model.items = vec![make_item("1", "A"), make_item("2", "B")];
        model.selected_item_id = Some("1".into());
        let model = update(model, Message::PrevItem);
        assert_eq!(model.selected_item_id.as_deref(), Some("1")); // stays at first
    }

    #[test]
    fn open_edit_populates_form() {
        let mut model = default_model();
        model.screen = AppScreen::Browse;
        model.items = vec![make_item("1", "GitHub")];
        let model = update(model, Message::OpenEdit("1".into()));
        assert_eq!(model.screen, AppScreen::Edit);
        assert!(model.edit_form.is_some());
        assert_eq!(model.edit_form.unwrap().item.name, "GitHub");
    }

    #[test]
    fn open_create_starts_blank_form() {
        let model = default_model();
        let model = update(model, Message::OpenCreate);
        assert_eq!(model.screen, AppScreen::Edit);
        assert!(model.edit_form.as_ref().unwrap().is_new);
    }

    #[test]
    fn next_folder_advances_selection() {
        let mut model = default_model();
        model.folders = vec![
            Folder { id: Some("f1".into()), name: "Work".into() },
            Folder { id: Some("f2".into()), name: "Personal".into() },
        ];
        assert!(model.selected_folder_id.is_none());
        let model = update(model, Message::NextFolder);
        assert_eq!(model.selected_folder_id.as_deref(), Some("f1"));
        let model = update(model, Message::NextFolder);
        assert_eq!(model.selected_folder_id.as_deref(), Some("f2"));
        // At last folder, should not advance further
        let model = update(model, Message::NextFolder);
        assert_eq!(model.selected_folder_id.as_deref(), Some("f2"));
    }

    #[test]
    fn prev_folder_goes_back_to_all_items() {
        let mut model = default_model();
        model.folders = vec![Folder { id: Some("f1".into()), name: "Work".into() }];
        model.selected_folder_id = Some("f1".into());
        let model = update(model, Message::PrevFolder);
        assert!(model.selected_folder_id.is_none()); // back to "All Items"
    }

    #[test]
    fn login_success_transitions_to_browse_and_switches_mode() {
        let mut model = default_model();
        model.unlock_mode = UnlockMode::Login;
        model.email_input = "user@example.com".into();
        model.password_input = "pass".into();
        let model = update(model, Message::LoginSuccess("tok456".into()));
        assert_eq!(model.screen, AppScreen::Browse);
        assert_eq!(model.session_token.as_deref(), Some("tok456"));
        assert!(model.password_input.is_empty());
        assert_eq!(model.unlock_mode, UnlockMode::Unlock);
    }

    #[test]
    fn login_error_clears_password_keeps_email() {
        let mut model = default_model();
        model.unlock_mode = UnlockMode::Login;
        model.email_input = "user@example.com".into();
        model.password_input = "wrong".into();
        let model = update(model, Message::LoginError("Invalid credentials".into()));
        assert!(model.password_input.is_empty());
        assert_eq!(model.email_input, "user@example.com");
        assert_eq!(model.unlock_error.as_deref(), Some("Invalid credentials"));
    }

    #[test]
    fn toggle_remember_me_flips_flag() {
        let model = default_model();
        assert!(!model.remember_me);
        let model = update(model, Message::ToggleRememberMe);
        assert!(model.remember_me);
        let model = update(model, Message::ToggleRememberMe);
        assert!(!model.remember_me);
    }

    #[test]
    fn unlock_focus_field_updates_active_field() {
        let model = default_model();
        assert_eq!(model.unlock_active_field, 0);
        let model = update(model, Message::UnlockFocusField(1));
        assert_eq!(model.unlock_active_field, 1);
        let model = update(model, Message::UnlockFocusField(0));
        assert_eq!(model.unlock_active_field, 0);
    }
}
