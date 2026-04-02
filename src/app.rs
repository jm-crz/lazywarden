use crate::bw::types::{Folder, VaultItem};
use std::collections::HashSet;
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

/// One visible row in the folder tree panel.
#[derive(Debug, Clone)]
pub struct FolderEntry {
    pub id: Option<String>,       // None = "All Items"
    pub name: String,             // full Bitwarden name (used for child-prefix matching)
    pub display_name: String,     // last segment shown in the list
    pub depth: usize,
    pub has_children: bool,
    pub is_expanded: bool,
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
    pub server_input: String,        // editable server URL (login mode)
    pub email_input: String,
    pub remember_me: bool,
    pub unlock_active_field: usize,  // 0=server, 1=email, 2=password, 3=remember_me (login mode)

    // Vault data (cached after unlock)
    pub items: Vec<VaultItem>,
    pub folders: Vec<Folder>,

    // Navigation
    pub selected_folder_id: Option<String>,
    pub selected_item_id: Option<String>,
    pub focused_pane: Pane,
    pub folder_overlay_open: bool,
    pub expanded_folders: HashSet<String>,

    // Search
    pub search_query: String,
    pub searching: bool,

    // Detail view
    pub detail_reveal_password: bool,
    pub detail_scroll: u16,

    // Edit
    pub edit_form: Option<EditFormState>,

    // Layout
    pub layout_mode: LayoutMode,

    // Status bar
    pub status_message: Option<(String, bool)>, // (message, is_error)
    pub loading_message: Option<String>,

    // Keybindings modal
    pub show_keybindings: bool,

    // Bitwarden account info (loaded at startup)
    pub bw_email: Option<String>,
    pub bw_server: Option<String>,

    pub confirm_quit: bool,
    pub should_quit: bool,
    pub confirm_delete: Option<String>,    // item id pending delete confirmation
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
        let server_input = bw_server.as_deref().unwrap_or("https://bitwarden.com").to_string();
        Self {
            screen: AppScreen::Unlock,
            config,
            ui_config,
            clipboard,
            password_input: String::new(),
            session_token: None,
            unlock_error: None,
            unlock_mode,
            server_input,
            email_input: remembered_email,
            remember_me,
            unlock_active_field: 0,
            items: vec![],
            folders: vec![],
            selected_folder_id: None,
            selected_item_id: None,
            focused_pane: Pane::Items,
            folder_overlay_open: false,
            expanded_folders: HashSet::new(),
            search_query: String::new(),
            searching: false,
            detail_reveal_password: false,
            detail_scroll: 0,
            edit_form: None,
            layout_mode: LayoutMode::from_width(terminal_width),
            status_message: None,
            loading_message: None,
            show_keybindings: false,
            bw_email,
            bw_server,
            confirm_quit: false,
            should_quit: false,
            confirm_delete: None,
        }
    }

    /// Build the folder list for the left panel.
    /// Index 0 is always "All Items" (id = None).
    /// While search is active, returns a flat list filtered to folders matching the query.
    pub fn visible_folder_list(&self) -> Vec<FolderEntry> {
        let mut result = vec![FolderEntry {
            id: None,
            name: String::new(),
            display_name: "All Items".to_string(),
            depth: 0,
            has_children: false,
            is_expanded: false,
        }];

        if !self.search_query.is_empty() {
            let q = self.search_query.to_lowercase();
            for folder in &self.folders {
                if folder.name.to_lowercase().contains(&q) {
                    result.push(FolderEntry {
                        id: folder.id.clone(),
                        name: folder.name.clone(),
                        display_name: folder.name.clone(), // full name — no tree nesting in search
                        depth: 0,
                        has_children: false,
                        is_expanded: false,
                    });
                }
            }
        } else {
            collect_folder_entries(&self.folders, &self.expanded_folders, None, 0, &mut result);
        }

        result
    }

    /// Filtered items based on current folder and search query.
    pub fn visible_items(&self) -> Vec<&VaultItem> {
        self.items.iter().filter(|item| {
            // Folder filter
            let folder_match = match &self.selected_folder_id {
                None => true,
                Some(id) => item.folder_id.as_deref() == Some(id.as_str()),
            };
            // Search filter — matches item name or the folder it belongs to
            let search_match = if self.search_query.is_empty() {
                true
            } else {
                let q = self.search_query.to_lowercase();
                let name_hit = item.name.to_lowercase().contains(&q);
                let folder_hit = item.folder_id.as_ref()
                    .and_then(|fid| self.folders.iter().find(|f| f.id.as_deref() == Some(fid)))
                    .map(|f| f.name.to_lowercase().contains(&q))
                    .unwrap_or(false);
                name_hit || folder_hit
            };
            folder_match && search_match
        }).collect()
    }
}

/// Recursively collect visible folder tree entries.
fn collect_folder_entries(
    folders: &[Folder],
    expanded: &HashSet<String>,
    parent_name: Option<&str>,
    depth: usize,
    result: &mut Vec<FolderEntry>,
) {
    let prefix = parent_name.map(|p| format!("{}/", p));

    for folder in folders {
        let name = folder.name.as_str();
        let is_direct_child = match &prefix {
            None => !name.contains('/'),
            Some(p) => name.starts_with(p.as_str()) && !name[p.len()..].contains('/'),
        };
        if !is_direct_child {
            continue;
        }

        let display_name = match &prefix {
            None => folder.name.clone(),
            Some(p) => name[p.len()..].to_string(),
        };

        let child_prefix = format!("{}/", folder.name);
        let has_children = folders.iter().any(|f| f.name.starts_with(&child_prefix));
        let id = folder.id.clone();
        let is_expanded = id.as_ref().map(|i| expanded.contains(i)).unwrap_or(false);

        result.push(FolderEntry { id: id.clone(), name: folder.name.clone(), display_name, depth, has_children, is_expanded });

        if is_expanded {
            collect_folder_entries(folders, expanded, Some(&folder.name), depth + 1, result);
        }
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
            model.loading_message = Some("Unlocking vault…".into());
        }
        Message::UnlockSuccess(token) => {
            model.session_token = Some(token);
            model.password_input.clear();
            model.screen = AppScreen::Browse;
            model.unlock_error = None;
            model.loading_message = None;
        }
        Message::UnlockError(e) => {
            model.unlock_error = Some(e);
            model.password_input.clear();
            model.loading_message = None;
        }
        Message::ItemsLoaded(items, folders) => {
            model.items = items;
            model.folders = folders;
            model.loading_message = None;
        }
        Message::SelectFolder(id) => {
            model.selected_folder_id = id;
            model.selected_item_id = None;
            model.folder_overlay_open = false;
        }
        Message::SelectItem(id) => {
            model.selected_item_id = id;
            model.detail_reveal_password = false;
            model.detail_scroll = 0;
        }
        Message::SearchActivate => {
            model.searching = true;
            model.search_query.clear();
            model.selected_item_id = None;
        }
        Message::SearchQueryChanged(q) => {
            model.search_query = q;
            model.selected_item_id = None;
            // Auto-select the first folder from the filtered list (skipping "All Items")
            if !model.search_query.is_empty() {
                let first = model.visible_folder_list().into_iter().find(|e| e.id.is_some());
                model.selected_folder_id = first.and_then(|e| e.id);
            }
        }
        Message::SearchCommit => {
            model.searching = false;
            model.focused_pane = Pane::Folders;
        }
        Message::SearchClear => {
            model.searching = false;
            model.search_query.clear();
            model.selected_item_id = None;
            model.selected_folder_id = None; // restore "All Items"
        }
        Message::ToggleDetailReveal => {
            model.detail_reveal_password = !model.detail_reveal_password;
        }
        Message::DetailScrollDown => {
            model.detail_scroll = model.detail_scroll.saturating_add(1);
        }
        Message::DetailScrollUp => {
            model.detail_scroll = model.detail_scroll.saturating_sub(1);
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
            model.loading_message = None;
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
        Message::DeleteItem(id) => {
            model.confirm_delete = Some(id);
        }
        Message::DeleteCancel => {
            model.confirm_delete = None;
        }
        Message::DeleteComplete(id) => {
            model.items.retain(|i| i.id != id);
            model.selected_item_id = None;
            model.confirm_delete = None;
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
        Message::QuitRequest => {
            model.confirm_quit = true;
        }
        Message::QuitConfirm => {
            model.should_quit = true;
        }
        Message::QuitCancel => {
            model.confirm_quit = false;
        }
        Message::Quit => {
            model.should_quit = true;
        }
        Message::ToggleKeybindings => {
            model.show_keybindings = !model.show_keybindings;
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
        Message::EditFieldChanged(idx, new_val) => {
            if let Some(form) = &mut model.edit_form {
                use crate::bw::types::ItemType;
                match form.item.item_type {
                    ItemType::Login => {
                        let standard_count = 5; // Name, Username, Password, URL, Notes
                        match idx {
                            0 => form.item.name = new_val,
                            1 => {
                                if let Some(l) = form.item.login.as_mut() { l.username = Some(new_val); }
                            }
                            2 => {
                                if let Some(l) = form.item.login.as_mut() { l.password = Some(new_val); }
                            }
                            3 => {
                                if let Some(l) = form.item.login.as_mut() {
                                    let uris = l.uris.get_or_insert_with(Vec::new);
                                    if uris.is_empty() {
                                        uris.push(crate::bw::types::UriData { uri: Some(new_val) });
                                    } else {
                                        uris[0].uri = Some(new_val);
                                    }
                                }
                            }
                            4 => form.item.notes = if new_val.is_empty() { None } else { Some(new_val) },
                            ci => {
                                let fi = ci - standard_count;
                                if let Some(fields) = form.item.fields.as_mut() {
                                    if fi < fields.len() { fields[fi].value = Some(new_val); }
                                }
                            }
                        }
                    }
                    _ => {
                        let standard_count = 2;
                        match idx {
                            0 => form.item.name = new_val,
                            1 => form.item.notes = if new_val.is_empty() { None } else { Some(new_val) },
                            ci => {
                                let fi = ci - standard_count;
                                if let Some(fields) = form.item.fields.as_mut() {
                                    if fi < fields.len() { fields[fi].value = Some(new_val); }
                                }
                            }
                        }
                    }
                }
            }
        }
        Message::ClearClipboard => {
            // Clipboard is cleared by the side-effect task; this message
            // just updates the status bar if desired.
        }
        Message::NextFolder => {
            let list = model.visible_folder_list();
            if !list.is_empty() {
                let cur = list.iter().position(|e| e.id == model.selected_folder_id).unwrap_or(0);
                let next = (cur + 1).min(list.len().saturating_sub(1));
                model.selected_folder_id = list[next].id.clone();
                model.selected_item_id = None;
            }
        }
        Message::PrevFolder => {
            let list = model.visible_folder_list();
            if !list.is_empty() {
                let cur = list.iter().position(|e| e.id == model.selected_folder_id).unwrap_or(0);
                let prev = cur.saturating_sub(1);
                model.selected_folder_id = list[prev].id.clone();
                model.selected_item_id = None;
            }
        }
        Message::ToggleFolderExpand(id) => {
            if model.expanded_folders.contains(&id) {
                model.expanded_folders.remove(&id);
                // If the selected folder is now hidden, move selection to the collapsed parent
                let visible = model.visible_folder_list();
                if let Some(sel_id) = model.selected_folder_id.clone() {
                    if !visible.iter().any(|e| e.id.as_deref() == Some(sel_id.as_str())) {
                        model.selected_folder_id = Some(id);
                        model.selected_item_id = None;
                    }
                }
            } else {
                model.expanded_folders.insert(id);
            }
        }
        Message::LoginServerChanged(s) => {
            model.server_input = s;
            model.unlock_error = None;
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
            model.loading_message = Some("Logging in…".into());
        }
        Message::LoginSuccess(token) => {
            model.session_token = Some(token);
            model.password_input.clear();
            model.screen = AppScreen::Browse;
            model.unlock_error = None;
            model.unlock_mode = UnlockMode::Unlock;
            model.loading_message = None;
        }
        Message::LoginError(e) => {
            model.unlock_error = Some(e);
            model.password_input.clear();
            model.loading_message = None;
        }
        Message::UnlockFocusField(i) => {
            model.unlock_active_field = i;
        }
        Message::Refresh => {
            model.loading_message = Some("Refreshing…".into());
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

    #[test]
    fn edit_field_changed_updates_name() {
        let mut model = default_model();
        model.screen = AppScreen::Edit;
        model.items = vec![make_item("1", "GitHub")];
        let model = update(model, Message::OpenEdit("1".into()));
        let model = update(model, Message::EditFieldChanged(0, "GitLab".into()));
        assert_eq!(model.edit_form.unwrap().item.name, "GitLab");
    }

    #[test]
    fn edit_field_changed_updates_username() {
        let mut model = default_model();
        model.screen = AppScreen::Edit;
        model.items = vec![VaultItem {
            id: "1".into(), name: "Test".into(), folder_id: None,
            item_type: ItemType::Login,
            login: Some(crate::bw::types::LoginData {
                username: Some("old".into()), password: Some("pw".into()), uris: Some(vec![]),
            }),
            notes: None, fields: None,
        }];
        let model = update(model, Message::OpenEdit("1".into()));
        let model = update(model, Message::EditFieldChanged(1, "new_user".into()));
        let form = model.edit_form.unwrap();
        assert_eq!(form.item.login.unwrap().username, Some("new_user".into()));
    }

    #[test]
    fn edit_field_changed_updates_notes_on_login_item() {
        let mut model = default_model();
        model.screen = AppScreen::Edit;
        model.items = vec![VaultItem {
            id: "1".into(), name: "Test".into(), folder_id: None,
            item_type: ItemType::Login,
            login: Some(crate::bw::types::LoginData {
                username: Some("u".into()), password: Some("p".into()), uris: Some(vec![]),
            }),
            notes: None, fields: None,
        }];
        let model = update(model, Message::OpenEdit("1".into()));
        let model = update(model, Message::EditFieldChanged(4, "my notes".into()));
        assert_eq!(model.edit_form.unwrap().item.notes, Some("my notes".into()));
    }

    #[test]
    fn delete_item_sets_confirm_delete() {
        let mut model = default_model();
        model.items = vec![make_item("1", "GitHub")];
        model.selected_item_id = Some("1".into());
        let model = update(model, Message::DeleteItem("1".into()));
        assert_eq!(model.confirm_delete.as_deref(), Some("1"));
    }

    #[test]
    fn delete_cancel_clears_confirm_delete() {
        let mut model = default_model();
        model.confirm_delete = Some("1".into());
        let model = update(model, Message::DeleteCancel);
        assert!(model.confirm_delete.is_none());
    }

    #[test]
    fn delete_complete_clears_confirm_delete() {
        let mut model = default_model();
        model.items = vec![make_item("1", "GitHub")];
        model.confirm_delete = Some("1".into());
        let model = update(model, Message::DeleteComplete("1".into()));
        assert!(model.confirm_delete.is_none());
        assert!(model.items.is_empty());
    }

    #[test]
    fn loading_message_set_on_unlock_submit() {
        let model = default_model();
        let model = update(model, Message::UnlockSubmit);
        assert!(model.loading_message.is_some());
    }

    #[test]
    fn loading_message_cleared_on_unlock_success() {
        let mut model = default_model();
        model.loading_message = Some("Unlocking vault…".into());
        let model = update(model, Message::UnlockSuccess("tok".into()));
        assert!(model.loading_message.is_none());
    }

    #[test]
    fn loading_message_cleared_on_unlock_error() {
        let mut model = default_model();
        model.loading_message = Some("Unlocking vault…".into());
        let model = update(model, Message::UnlockError("bad pw".into()));
        assert!(model.loading_message.is_none());
    }

    #[test]
    fn loading_message_set_on_refresh() {
        let mut model = default_model();
        model.screen = AppScreen::Browse;
        let model = update(model, Message::Refresh);
        assert!(model.loading_message.is_some());
    }

    #[test]
    fn loading_message_cleared_on_items_loaded() {
        let mut model = default_model();
        model.loading_message = Some("Refreshing…".into());
        let model = update(model, Message::ItemsLoaded(vec![], vec![]));
        assert!(model.loading_message.is_none());
    }

    #[test]
    fn edit_field_changed_updates_custom_field_value() {
        use crate::bw::types::{CustomField, CustomFieldType};
        let mut model = default_model();
        model.screen = AppScreen::Edit;
        model.items = vec![VaultItem {
            id: "1".into(), name: "Test".into(), folder_id: None,
            item_type: ItemType::Login,
            login: Some(crate::bw::types::LoginData {
                username: Some("u".into()), password: Some("p".into()), uris: Some(vec![]),
            }),
            notes: None,
            fields: Some(vec![CustomField { name: Some("Token".into()), value: Some("old".into()), field_type: CustomFieldType::Text }]),
        }];
        let model = update(model, Message::OpenEdit("1".into()));
        // index 5 = first custom field on a Login item (0=Name,1=User,2=Pass,3=URL,4=Notes,5=custom[0])
        let model = update(model, Message::EditFieldChanged(5, "new_token".into()));
        let form = model.edit_form.unwrap();
        assert_eq!(form.item.fields.unwrap()[0].value, Some("new_token".into()));
    }
}
