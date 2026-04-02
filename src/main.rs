mod app;
mod bw;
mod clipboard;
mod config;
mod message;
mod ui;
mod ui_config;

use anyhow::Result;
use app::{update, AppScreen, Model, UnlockMode};
use bw::{BwClient, RealBwClient};
use clipboard::ClipboardBackend;
use config::Config;
use ui_config::UiConfig;
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use message::{Message, Pane};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{io, sync::Arc, time::Duration};
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::load()?;
    let ui_config = UiConfig::load()?;
    let clipboard = ClipboardBackend::detect(config.clipboard.command.as_deref()).ok();
    let client: Arc<dyn BwClient> = Arc::new(RealBwClient);

    // Check bw is available
    if !client.check_available().await {
        eprintln!("Error: 'bw' (Bitwarden CLI) not found in PATH. Please install it first.");
        std::process::exit(1);
    }

    // Check an account is configured and load server/email info
    let bw_status = client.get_status().await?;
    let unlock_mode = if bw_status.status == "unauthenticated" {
        UnlockMode::Login
    } else {
        UnlockMode::Unlock
    };
    let remembered_email = config.auth.remembered_email.clone().unwrap_or_default();
    let remember_me = config.auth.remembered_email.is_some();

    // Set up terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let term_size = terminal.size()?;

    let model = Model::new(
        config.clone(), ui_config, clipboard, term_size.width,
        bw_status.user_email, bw_status.server_url,
        unlock_mode, remembered_email, remember_me,
    );

    let result = run_app(&mut terminal, model, Arc::clone(&client), config).await;

    // Logout on quit so the next launch always starts with a fresh login prompt
    client.logout().await.ok();

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    mut model: Model,
    client: Arc<dyn BwClient>,
    config: Config,
) -> Result<()> {
    let (tx, mut rx) = mpsc::unbounded_channel::<Message>();

    let auto_lock_secs = config.vault.auto_lock;
    let mut last_activity = std::time::Instant::now();

    loop {
        terminal.draw(|f| ui::view(f, &model))?;

        if model.should_quit {
            break;
        }

        // Drain all pending messages first
        while let Ok(msg) = rx.try_recv() {
            model = update(model, msg);
        }

        // Poll for terminal events (10ms timeout so async msgs are responsive)
        if event::poll(Duration::from_millis(10))? {
            let evt = event::read()?;
            // Reset idle timer on any key press
            if matches!(evt, Event::Key(_)) {
                last_activity = std::time::Instant::now();
            }
            if let Some(msg) = map_event(&model, evt) {
                let msg_clone = msg.clone();
                model = update(model, msg);
                dispatch_side_effect(msg_clone, &model, Arc::clone(&client), tx.clone(), config.clone());
            }
        }

        // Auto-lock on idle: only fires when the vault is unlocked and user has been idle
        if auto_lock_secs > 0
            && model.session_token.is_some()
            && last_activity.elapsed().as_secs() >= auto_lock_secs
        {
            model = update(model, Message::AutoLock);
            last_activity = std::time::Instant::now(); // reset so it doesn't re-fire immediately
        }

        // Drain messages produced by side effects
        while let Ok(msg) = rx.try_recv() {
            model = update(model, msg);
        }
    }

    Ok(())
}

/// Map a crossterm Event to a Message.
fn map_event(model: &Model, event: Event) -> Option<Message> {
    match event {
        Event::Resize(w, h) => Some(Message::Resize(w, h)),
        Event::Key(KeyEvent { code, modifiers, .. }) => map_key(model, code, modifiers),
        _ => None,
    }
}

fn map_key(model: &Model, code: KeyCode, modifiers: KeyModifiers) -> Option<Message> {
    use AppScreen::*;

    // Quit confirmation modal intercepts everything
    if model.confirm_quit {
        return match code {
            KeyCode::Char('y') | KeyCode::Enter => Some(Message::QuitConfirm),
            _ => Some(Message::QuitCancel),
        };
    }

    // Global quit
    if modifiers == KeyModifiers::CONTROL
        && (code == KeyCode::Char('c') || code == KeyCode::Char('q'))
    {
        return Some(Message::QuitRequest);
    }

    // Global: Ctrl+K toggles keybindings modal; any key closes it when open
    if modifiers == KeyModifiers::CONTROL && code == KeyCode::Char('k') {
        return Some(Message::ToggleKeybindings);
    }
    if model.show_keybindings {
        return Some(Message::ToggleKeybindings); // any key closes the modal
    }

    // Delete confirmation modal intercepts all keys
    if let Some(id) = &model.confirm_delete {
        return match code {
            KeyCode::Char('y') | KeyCode::Enter => Some(Message::DeleteConfirm(id.clone())),
            _ => Some(Message::DeleteCancel),
        };
    }

    match model.screen {
        Unlock => match model.unlock_mode {
            UnlockMode::Login => match (code, modifiers) {
                (KeyCode::Esc, _) => Some(Message::QuitRequest),
                (KeyCode::Enter, _) => Some(Message::LoginSubmit),
                (KeyCode::Tab, _) => Some(Message::UnlockFocusField((model.unlock_active_field + 1) % 4)),
                (KeyCode::Char(' '), KeyModifiers::NONE) if model.unlock_active_field == 3 => Some(Message::ToggleRememberMe),
                (KeyCode::Backspace, _) => {
                    match model.unlock_active_field {
                        0 => {
                            let mut s = model.server_input.clone();
                            s.pop();
                            Some(Message::LoginServerChanged(s))
                        }
                        1 => {
                            let mut s = model.email_input.clone();
                            s.pop();
                            Some(Message::LoginEmailChanged(s))
                        }
                        _ => {
                            let mut pw = model.password_input.clone();
                            pw.pop();
                            Some(Message::UnlockAttempt(pw))
                        }
                    }
                }
                (KeyCode::Char(c), KeyModifiers::NONE) | (KeyCode::Char(c), KeyModifiers::SHIFT) => {
                    match model.unlock_active_field {
                        0 => {
                            let mut s = model.server_input.clone();
                            s.push(c);
                            Some(Message::LoginServerChanged(s))
                        }
                        1 => {
                            let mut s = model.email_input.clone();
                            s.push(c);
                            Some(Message::LoginEmailChanged(s))
                        }
                        2 => {
                            let mut pw = model.password_input.clone();
                            pw.push(c);
                            Some(Message::UnlockAttempt(pw))
                        }
                        _ => None, // field 3 = Remember Me, no text input
                    }
                }
                _ => None,
            },
            UnlockMode::Unlock => match code {
                KeyCode::Esc => Some(Message::QuitRequest),
                KeyCode::Enter => Some(Message::UnlockSubmit),
                KeyCode::Backspace => {
                    let mut pw = model.password_input.clone();
                    pw.pop();
                    Some(Message::UnlockAttempt(pw))
                }
                KeyCode::Char(c) if modifiers == KeyModifiers::NONE || modifiers == KeyModifiers::SHIFT => {
                    let mut pw = model.password_input.clone();
                    pw.push(c);
                    Some(Message::UnlockAttempt(pw))
                }
                _ => None,
            },
        },
        Browse => {
            // When in search mode, most keys feed the search query
            if model.searching {
                return match (code, modifiers) {
                    (KeyCode::Esc, _) => Some(Message::SearchClear),
                    // Enter or Tab: keep query active, move focus to Folders pane
                    (KeyCode::Enter, _) | (KeyCode::Tab, _) => Some(Message::SearchCommit),
                    // Up/Down navigate the filtered panels while still in search input
                    (KeyCode::Up, _) => match model.focused_pane {
                        Pane::Folders => Some(Message::PrevFolder),
                        Pane::Detail  => Some(Message::DetailScrollUp),
                        Pane::Items   => Some(Message::PrevItem),
                    },
                    (KeyCode::Down, _) => match model.focused_pane {
                        Pane::Folders => Some(Message::NextFolder),
                        Pane::Detail  => Some(Message::DetailScrollDown),
                        Pane::Items   => Some(Message::NextItem),
                    },
                    (KeyCode::Backspace, _) => {
                        let mut q = model.search_query.clone();
                        q.pop();
                        Some(Message::SearchQueryChanged(q))
                    }
                    // Accept uppercase (SHIFT) and lowercase (NONE) characters
                    (KeyCode::Char(c), KeyModifiers::NONE) | (KeyCode::Char(c), KeyModifiers::SHIFT) => {
                        let mut q = model.search_query.clone();
                        q.push(c);
                        Some(Message::SearchQueryChanged(q))
                    }
                    _ => None,
                };
            }
            match (code, modifiers) {
                (KeyCode::Char('q'), KeyModifiers::NONE) => Some(Message::QuitRequest),
                (KeyCode::Char('n'), KeyModifiers::NONE) => Some(Message::OpenCreate),
                (KeyCode::Char('e'), KeyModifiers::NONE) => model.selected_item_id.clone().map(Message::OpenEdit),
                (KeyCode::Char('d'), KeyModifiers::NONE) => model.selected_item_id.clone().map(Message::DeleteItem),
                (KeyCode::Char('r'), KeyModifiers::NONE) => Some(Message::Refresh),
                (KeyCode::Char('v'), KeyModifiers::NONE) => Some(Message::ToggleDetailReveal),
                (KeyCode::Char('c'), KeyModifiers::NONE) => {
                    let pass = model.selected_item_id.as_ref()
                        .and_then(|id| model.items.iter().find(|i| &i.id == id))
                        .and_then(|i| i.login.as_ref())
                        .and_then(|l| l.password.clone());
                    pass.map(Message::CopyPassword)
                }
                (KeyCode::Char('u'), KeyModifiers::NONE) => {
                    let user = model.selected_item_id.as_ref()
                        .and_then(|id| model.items.iter().find(|i| &i.id == id))
                        .and_then(|i| i.login.as_ref())
                        .and_then(|l| l.username.clone());
                    user.map(Message::CopyUsername)
                }
                (KeyCode::Char('/'), KeyModifiers::NONE) => Some(Message::SearchActivate),
                (KeyCode::Char('f'), KeyModifiers::NONE) => Some(Message::ToggleFolderOverlay),
                (KeyCode::Up, _) => match model.focused_pane {
                    Pane::Folders => Some(Message::PrevFolder),
                    Pane::Detail => Some(Message::DetailScrollUp),
                    Pane::Items => Some(Message::PrevItem),
                },
                (KeyCode::Down, _) => match model.focused_pane {
                    Pane::Folders => Some(Message::NextFolder),
                    Pane::Detail => Some(Message::DetailScrollDown),
                    Pane::Items => Some(Message::NextItem),
                },
                (KeyCode::Tab, _) => Some(Message::FocusPane(next_pane(&model.focused_pane, &model.layout_mode))),
                (KeyCode::Enter, _) => {
                    match model.focused_pane {
                        Pane::Folders => {
                            // Toggle expansion if the focused folder has children
                            if let Some(id) = &model.selected_folder_id {
                                let list = model.visible_folder_list();
                                if list.iter().any(|e| e.id.as_ref() == Some(id) && e.has_children) {
                                    return Some(Message::ToggleFolderExpand(id.clone()));
                                }
                            }
                            None
                        }
                        _ => {
                            let visible = model.visible_items();
                            let next_id = if model.selected_item_id.is_none() {
                                visible.first().map(|i| i.id.clone())
                            } else { None };
                            next_id.map(|id| Message::SelectItem(Some(id)))
                        }
                    }
                }
                (KeyCode::Esc, _) => Some(Message::SelectItem(None)),
                _ => None,
            }
        }
        Edit => {
            // Helper: read the current value of the active field from the form
            let current_field_value = |form: &crate::app::EditFormState| -> String {
                use crate::bw::types::ItemType;
                let idx = form.active_field;
                let item = &form.item;
                match item.item_type {
                    ItemType::Login => match idx {
                        0 => item.name.clone(),
                        1 => item.login.as_ref().and_then(|l| l.username.clone()).unwrap_or_default(),
                        2 => item.login.as_ref().and_then(|l| l.password.clone()).unwrap_or_default(),
                        3 => item.login.as_ref()
                            .and_then(|l| l.uris.as_ref())
                            .and_then(|u| u.first())
                            .and_then(|u| u.uri.clone())
                            .unwrap_or_default(),
                        4 => item.notes.clone().unwrap_or_default(),
                        ci => item.fields.as_ref()
                            .and_then(|f| f.get(ci - 5))
                            .and_then(|f| f.value.clone())
                            .unwrap_or_default(),
                    },
                    _ => match idx {
                        0 => item.name.clone(),
                        1 => item.notes.clone().unwrap_or_default(),
                        ci => item.fields.as_ref()
                            .and_then(|f| f.get(ci - 2))
                            .and_then(|f| f.value.clone())
                            .unwrap_or_default(),
                    },
                }
            };

            match (code, modifiers) {
                (KeyCode::Esc, _) => Some(Message::CancelEdit),
                (KeyCode::Char('s'), KeyModifiers::CONTROL) => Some(Message::SaveItem),
                (KeyCode::Char('a'), KeyModifiers::CONTROL) => Some(Message::AddCustomField),
                (KeyCode::Char('v'), KeyModifiers::CONTROL) => {
                    if let Some(form) = &model.edit_form {
                        Some(Message::ToggleFieldReveal(form.active_field))
                    } else { None }
                }
                (KeyCode::Tab, _) => {
                    if let Some(form) = &model.edit_form {
                        use crate::bw::types::ItemType;
                        let standard = match form.item.item_type {
                            ItemType::Login => 5,
                            _ => 2,
                        };
                        let custom = form.item.fields.as_ref().map(|f| f.len()).unwrap_or(0);
                        let total = standard + custom;
                        let next = if total == 0 { 0 } else { (form.active_field + 1) % total };
                        Some(Message::EditFieldFocus(next))
                    } else { None }
                }
                (KeyCode::BackTab, _) => {
                    if let Some(form) = &model.edit_form {
                        Some(Message::EditFieldFocus(form.active_field.saturating_sub(1)))
                    } else { None }
                }
                (KeyCode::Backspace, _) => {
                    if let Some(form) = &model.edit_form {
                        let mut val = current_field_value(form);
                        val.pop();
                        Some(Message::EditFieldChanged(form.active_field, val))
                    } else { None }
                }
                (KeyCode::Up, KeyModifiers::ALT) => {
                    if let Some(form) = &model.edit_form {
                        use crate::bw::types::ItemType;
                        let standard = match form.item.item_type { ItemType::Login => 5, _ => 2 };
                        if form.active_field >= standard {
                            Some(Message::MoveCustomFieldUp(form.active_field - standard))
                        } else { None }
                    } else { None }
                }
                (KeyCode::Down, KeyModifiers::ALT) => {
                    if let Some(form) = &model.edit_form {
                        use crate::bw::types::ItemType;
                        let standard = match form.item.item_type { ItemType::Login => 5, _ => 2 };
                        if form.active_field >= standard {
                            Some(Message::MoveCustomFieldDown(form.active_field - standard))
                        } else { None }
                    } else { None }
                }
                (KeyCode::Char('x'), KeyModifiers::NONE) => {
                    if let Some(form) = &model.edit_form {
                        use crate::bw::types::ItemType;
                        let standard = match form.item.item_type { ItemType::Login => 5, _ => 2 };
                        if form.active_field >= standard {
                            Some(Message::RemoveCustomField(form.active_field - standard))
                        } else {
                            let mut val = current_field_value(form);
                            val.push('x');
                            Some(Message::EditFieldChanged(form.active_field, val))
                        }
                    } else { None }
                }
                (KeyCode::Char(c), KeyModifiers::NONE) | (KeyCode::Char(c), KeyModifiers::SHIFT) => {
                    if let Some(form) = &model.edit_form {
                        let mut val = current_field_value(form);
                        val.push(c);
                        Some(Message::EditFieldChanged(form.active_field, val))
                    } else { None }
                }
                _ => None,
            }
        }
    }
}

fn next_pane(current: &Pane, layout: &ui::layout::LayoutMode) -> Pane {
    use ui::layout::LayoutMode::*;
    match (current, layout) {
        (Pane::Folders, Wide) => Pane::Items,
        (Pane::Items, Wide) => Pane::Detail,
        (Pane::Detail, Wide) => Pane::Folders,
        (Pane::Folders, Narrow) => Pane::Items,
        (Pane::Items, Narrow) => Pane::Detail,
        (Pane::Detail, Narrow) => Pane::Folders,
    }
}

/// Fire-and-forget side effects triggered by a message.
fn dispatch_side_effect(
    msg: Message,
    model: &Model,
    client: Arc<dyn BwClient>,
    tx: mpsc::UnboundedSender<Message>,
    config: Config,
) {
    match msg {
        Message::UnlockSubmit => {
            let pw = model.password_input.clone();
            if pw.is_empty() { return; }
            let tx2 = tx.clone();
            tokio::spawn(async move {
                match client.unlock(&pw).await {
                    Ok(token) => {
                        let _ = tx2.send(Message::UnlockSuccess(token.clone()));
                        // Load items after unlock
                        match tokio::join!(client.list_items(&token), client.list_folders(&token)) {
                            (Ok(items), Ok(folders)) => { let _ = tx2.send(Message::ItemsLoaded(items, folders)); }
                            (Err(e), _) | (_, Err(e)) => { let _ = tx2.send(Message::LoadError(e.to_string())); }
                        }
                    }
                    Err(e) => { let _ = tx2.send(Message::UnlockError(e.to_string())); }
                }
            });
        }
        Message::LoginSubmit => {
            let server = model.server_input.clone();
            let email = model.email_input.clone();
            let pw = model.password_input.clone();
            if email.is_empty() || pw.is_empty() { return; }
            let remember = model.remember_me;
            let mut cfg = config.clone();
            let tx2 = tx.clone();
            tokio::spawn(async move {
                match client.login(&server, &email, &pw).await {
                    Ok(token) => {
                        if remember {
                            cfg.auth.remembered_email = Some(email.clone());
                        } else {
                            cfg.auth.remembered_email = None;
                        }
                        cfg.save().ok();
                        // Sync vault after fresh login — local cache is empty until synced
                        if let Err(e) = client.sync(&token).await {
                            let _ = tx2.send(Message::LoginError(format!("sync failed: {e}")));
                            return;
                        }
                        let _ = tx2.send(Message::LoginSuccess(token.clone()));
                        match tokio::join!(client.list_items(&token), client.list_folders(&token)) {
                            (Ok(items), Ok(folders)) => { let _ = tx2.send(Message::ItemsLoaded(items, folders)); }
                            (Err(e), _) | (_, Err(e)) => { let _ = tx2.send(Message::LoadError(e.to_string())); }
                        }
                    }
                    Err(e) => { let _ = tx2.send(Message::LoginError(e.to_string())); }
                }
            });
        }
        Message::CopyPassword(pass) | Message::CopyUsername(pass) => {
            if let Some(clipboard) = model.clipboard.clone() {
                let tx2 = tx.clone();
                tokio::spawn(async move {
                    if let Err(e) = clipboard.copy(&pass) {
                        let _ = tx2.send(Message::ClipboardError(e.to_string()));
                    } else if config.clipboard.clear_after > 0 {
                        tokio::time::sleep(Duration::from_secs(config.clipboard.clear_after)).await;
                        let _ = tx2.send(Message::ClearClipboard);
                    }
                });
            }
        }
        Message::SaveItem => {
            if let (Some(form), Some(token)) = (model.edit_form.clone(), model.session_token.clone()) {
                let tx2 = tx.clone();
                tokio::spawn(async move {
                    let result = if form.is_new {
                        client.create_item(&token, &form.item).await
                    } else {
                        client.edit_item(&token, &form.item).await
                    };
                    match result {
                        Ok(item) => { let _ = tx2.send(Message::SaveComplete(item)); }
                        Err(e) => { let _ = tx2.send(Message::SaveError(e.to_string())); }
                    }
                });
            }
        }
        Message::Refresh => {
            if let Some(token) = model.session_token.clone() {
                let tx2 = tx.clone();
                tokio::spawn(async move {
                    match tokio::join!(client.list_items(&token), client.list_folders(&token)) {
                        (Ok(items), Ok(folders)) => { let _ = tx2.send(Message::ItemsLoaded(items, folders)); }
                        (Err(e), _) | (_, Err(e)) => { let _ = tx2.send(Message::LoadError(e.to_string())); }
                    }
                });
            }
        }
        Message::DeleteConfirm(id) => {
            if let Some(token) = model.session_token.clone() {
                let tx2 = tx.clone();
                tokio::spawn(async move {
                    match client.delete_item(&token, &id).await {
                        Ok(()) => { let _ = tx2.send(Message::DeleteComplete(id)); }
                        Err(e) => { let _ = tx2.send(Message::DeleteError(e.to_string())); }
                    }
                });
            }
        }
        _ => {}
    }
}
