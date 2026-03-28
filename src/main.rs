mod app;
mod bw;
mod clipboard;
mod config;
mod message;
mod ui;
mod ui_config;

use anyhow::Result;
use app::{update, AppScreen, Model};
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
    if bw_status.status == "unauthenticated" {
        eprintln!("Error: No Bitwarden account configured. Run 'bw login' first.");
        std::process::exit(1);
    }

    // Set up terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let term_size = terminal.size()?;

    let model = Model::new(config.clone(), ui_config, clipboard, term_size.width, bw_status.user_email, bw_status.server_url);

    let result = run_app(&mut terminal, model, client, config).await;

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

    // Auto-lock timer
    let auto_lock_secs = config.vault.auto_lock;
    if auto_lock_secs > 0 {
        let tx2 = tx.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(auto_lock_secs)).await;
                let _ = tx2.send(Message::AutoLock);
            }
        });
    }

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
            if let Some(msg) = map_event(&model, evt) {
                let msg_clone = msg.clone();
                model = update(model, msg);
                dispatch_side_effect(msg_clone, &model, Arc::clone(&client), tx.clone(), config.clipboard.clear_after);
            }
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

    // Global: Ctrl+K toggles keybindings modal; any key closes it when open
    if modifiers == KeyModifiers::CONTROL && code == KeyCode::Char('k') {
        return Some(Message::ToggleKeybindings);
    }
    if model.show_keybindings {
        return Some(Message::ToggleKeybindings); // any key closes the modal
    }

    match model.screen {
        Unlock => match code {
            KeyCode::Esc => Some(Message::Quit),
            KeyCode::Enter => Some(Message::UnlockSubmit),
            KeyCode::Backspace => {
                let mut pw = model.password_input.clone();
                pw.pop();
                Some(Message::UnlockAttempt(pw))
            }
            // Accept all printable chars (including capitals via SHIFT) into the password field
            KeyCode::Char(c) if modifiers == KeyModifiers::NONE || modifiers == KeyModifiers::SHIFT => {
                let mut pw = model.password_input.clone();
                pw.push(c);
                Some(Message::UnlockAttempt(pw))
            }
            _ => None,
        },
        Browse => {
            // When in search mode, most keys feed the search query
            if model.searching {
                return match (code, modifiers) {
                    (KeyCode::Esc, _) => Some(Message::SearchClear),
                    // Enter or Tab: exit search, keep query, focus Items pane
                    (KeyCode::Enter, _) | (KeyCode::Tab, _) => Some(Message::SearchCommit),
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
                (KeyCode::Char('q'), KeyModifiers::NONE) => Some(Message::Quit),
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
                    _ => Some(Message::PrevItem),
                },
                (KeyCode::Down, _) => match model.focused_pane {
                    Pane::Folders => Some(Message::NextFolder),
                    _ => Some(Message::NextItem),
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
        Edit => match (code, modifiers) {
            (KeyCode::Esc, _) => Some(Message::CancelEdit),
            (KeyCode::Char('s'), KeyModifiers::CONTROL) => Some(Message::SaveItem),
            (KeyCode::Tab, _) => {
                if let Some(form) = &model.edit_form {
                    Some(Message::EditFieldFocus(form.active_field + 1))
                } else { None }
            }
            (KeyCode::BackTab, _) => {
                if let Some(form) = &model.edit_form {
                    Some(Message::EditFieldFocus(form.active_field.saturating_sub(1)))
                } else { None }
            }
            (KeyCode::Char(c), KeyModifiers::NONE) => {
                if let Some(form) = &model.edit_form {
                    Some(Message::EditFieldChanged(form.active_field, c.to_string()))
                } else { None }
            }
            (KeyCode::Char('a'), KeyModifiers::NONE) => Some(Message::AddCustomField),
            _ => None,
        },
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
    clear_after_secs: u64,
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
        Message::CopyPassword(pass) | Message::CopyUsername(pass) => {
            if let Some(clipboard) = model.clipboard.clone() {
                let tx2 = tx.clone();
                tokio::spawn(async move {
                    if let Err(e) = clipboard.copy(&pass) {
                        let _ = tx2.send(Message::ClipboardError(e.to_string()));
                    } else if clear_after_secs > 0 {
                        tokio::time::sleep(Duration::from_secs(clear_after_secs)).await;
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
