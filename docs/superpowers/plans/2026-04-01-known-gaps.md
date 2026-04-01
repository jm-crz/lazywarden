# Known Gaps Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fix edit form text input/backspace, add delete confirmation modal, add loading indicator in status bar, and apply DarkGray hint label styling throughout.

**Architecture:** TEA (Elm Architecture) — all state lives in `Model`, `update()` is pure, side effects are dispatched from `main.rs`. New UI state (`confirm_delete`, `loading_message`) follows the existing `confirm_quit` pattern. Key handling in `map_key()` in `main.rs` is extended for the Edit screen and delete intercept.

**Tech Stack:** Rust, ratatui 0.29, crossterm 0.28, tokio 1

---

## File Map

| File | Role |
|---|---|
| `src/message.rs` | Add `DeleteCancel` variant |
| `src/app.rs` | Add `confirm_delete`, `loading_message` to Model; implement `EditFieldChanged`, `DeleteItem`, `DeleteCancel`, loading state in `update()` |
| `src/main.rs` | Fix Edit branch in `map_key`: append/backspace/SHIFT/Ctrl+A; add `confirm_delete` intercept; add `DeleteCancel` to key handler |
| `src/ui/status_bar.rs` | Show `loading_message` when set |
| `src/ui/unlock.rs` | Show `loading_message` below form; DarkGray Remember Me hint |
| `src/ui/detail_pane.rs` | DarkGray hint labels |
| `src/ui/quit_modal.rs` | DarkGray hint line |
| `src/ui/edit_form.rs` | DarkGray hint line; Ctrl+A label |
| `src/ui/delete_modal.rs` | New — delete confirmation modal |
| `src/ui/mod.rs` | Wire in `delete_modal`; import `DeleteCancel` |
| `src/ui/keybindings_modal.rs` | Add Edit section; update Ctrl+A for add custom field |

---

## Task 1: Handle EditFieldChanged in update()

**Files:**
- Modify: `src/app.rs`

The `EditFieldChanged(usize, String)` message is currently unhandled (falls to `_ => {}`). The `usize` is the field index matching `form_fields()` order. The `String` is the **complete new value** (not a single char — the caller pre-builds the full string). Field index mapping varies by item type:

- `ItemType::Login`: 0=Name, 1=Username, 2=Password, 3=URL (first URI), 4=Notes, 5+=custom fields
- `ItemType::SecureNote` / `Card` / `Identity`: 0=Name, 1=Notes, 2+=custom fields

- [ ] **Step 1: Write failing tests** in `src/app.rs` tests module

```rust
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
```

- [ ] **Step 2: Run tests to verify they fail**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test edit_field_changed 2>&1 | tail -20
```

Expected: 4 failures — `EditFieldChanged` not handled.

- [ ] **Step 3: Implement EditFieldChanged handler in update()**

In `src/app.rs`, inside `update()`, add the following arm **before** the `_ => {}` catch-all:

```rust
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
                                uris.push(crate::bw::types::UriData { uri: Some(new_val), r#match: None });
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
                // SecureNote, Card, Identity: 0=Name, 1=Notes, 2+=custom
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
```

Also check `src/bw/types.rs` for the `UriData` struct name — adjust if it differs.

- [ ] **Step 4: Run tests to verify they pass**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test edit_field_changed 2>&1 | tail -20
```

Expected: 4 tests pass.

- [ ] **Step 5: Run full test suite**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test 2>&1 | tail -10
```

Expected: all tests pass.

- [ ] **Step 6: Commit**

```bash
cd /home/jm/Projects/Github/lazywarden && git add src/app.rs && git commit -m "feat: handle EditFieldChanged in update() — fixes edit form text input"
```

---

## Task 2: Fix map_key Edit branch (append, backspace, SHIFT, Ctrl+A)

**Files:**
- Modify: `src/main.rs`

The Edit branch currently sends a single char as the value and has no Backspace handler. We need to: read the current field value, append/pop, then send the full new value. Also `'a'` must be rekeyed to `Ctrl+A` for `AddCustomField` so it doesn't swallow the character.

- [ ] **Step 1: Check the UriData struct name**

```bash
cd /home/jm/Projects/Github/lazywarden && grep -n "struct Uri\|UriData\|pub uri" src/bw/types.rs
```

Note the exact struct name — you'll need it in Task 1 Step 3 if you haven't done it yet.

- [ ] **Step 2: Replace the entire Edit branch in map_key**

In `src/main.rs`, find this block (lines ~320–341):

```rust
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
```

Replace it with:

```rust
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
        (KeyCode::Backspace, _) => {
            if let Some(form) = &model.edit_form {
                let mut val = current_field_value(form);
                val.pop();
                Some(Message::EditFieldChanged(form.active_field, val))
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
```

- [ ] **Step 3: Compile**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo build 2>&1 | grep -E "^error"
```

Expected: no errors. Fix any type mismatches (e.g. URI struct field name).

- [ ] **Step 4: Run full test suite**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test 2>&1 | tail -10
```

Expected: all tests pass.

- [ ] **Step 5: Commit**

```bash
cd /home/jm/Projects/Github/lazywarden && git add src/main.rs && git commit -m "feat: fix edit form key handling — append/backspace/shift chars, Ctrl+A for custom field"
```

---

## Task 3: Delete confirmation — message, model, update()

**Files:**
- Modify: `src/message.rs`
- Modify: `src/app.rs`

- [ ] **Step 1: Add DeleteCancel to message.rs**

In `src/message.rs`, add `DeleteCancel` after `DeleteError`:

```rust
DeleteCancel,                           // user dismissed delete confirmation
```

- [ ] **Step 2: Add confirm_delete to Model in app.rs**

In `src/app.rs`, add to the `Model` struct after `confirm_quit`:

```rust
pub confirm_delete: Option<String>,    // item id pending delete confirmation
```

In `Model::new()`, add to the `Self { ... }` block after `confirm_quit: false`:

```rust
confirm_delete: None,
```

- [ ] **Step 3: Write failing tests**

```rust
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
```

- [ ] **Step 4: Run tests to verify they fail**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test delete_ 2>&1 | tail -20
```

Expected: compile errors (DeleteCancel unknown) or test failures.

- [ ] **Step 5: Handle DeleteItem, DeleteCancel, DeleteComplete in update()**

In `src/app.rs` `update()`, add before `_ => {}`:

```rust
Message::DeleteItem(id) => {
    model.confirm_delete = Some(id);
}
Message::DeleteCancel => {
    model.confirm_delete = None;
}
```

Also update the existing `Message::DeleteComplete(id)` arm to clear `confirm_delete`:

```rust
Message::DeleteComplete(id) => {
    model.items.retain(|i| i.id != id);
    model.selected_item_id = None;
    model.confirm_delete = None;
}
```

- [ ] **Step 6: Run tests to verify they pass**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test delete_ 2>&1 | tail -20
```

Expected: all delete tests pass.

- [ ] **Step 7: Run full test suite**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test 2>&1 | tail -10
```

Expected: all tests pass.

- [ ] **Step 8: Commit**

```bash
cd /home/jm/Projects/Github/lazywarden && git add src/message.rs src/app.rs && git commit -m "feat: add delete confirmation state — DeleteItem sets confirm_delete, DeleteCancel clears it"
```

---

## Task 4: Delete modal UI + map_key intercept

**Files:**
- Create: `src/ui/delete_modal.rs`
- Modify: `src/ui/mod.rs`
- Modify: `src/main.rs`

- [ ] **Step 1: Create src/ui/delete_modal.rs**

```rust
use crate::app::Model;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub fn render_delete_modal(frame: &mut Frame, model: &Model) {
    let Some(item_id) = &model.confirm_delete else { return };

    let item_name = model.items.iter()
        .find(|i| &i.id == item_id)
        .map(|i| i.name.as_str())
        .unwrap_or("this item");

    let area = frame.area();

    // Dynamic width: "  Delete \"<name>\"?  " + borders (min 36)
    let content_width = (item_name.len() as u16 + 12).max(34);
    let width = (content_width + 2).min(area.width);
    let height = 5u16.min(area.height);
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    let rect = Rect { x, y, width, height };

    let block = Block::default()
        .title(" Delete Item ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Red))
        .title_style(Style::default().fg(Color::Red).add_modifier(Modifier::BOLD));

    let text = format!(
        "Delete \"{}\"?\n\n[y] confirm   any key cancel",
        item_name
    );

    frame.render_widget(Clear, rect);
    frame.render_widget(
        Paragraph::new(text)
            .block(block)
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::White)),
        rect,
    );
}
```

- [ ] **Step 2: Wire delete_modal into src/ui/mod.rs**

Add the module declaration at the top with the other `pub mod` lines:

```rust
pub mod delete_modal;
```

Add the import with the other `use` lines:

```rust
use delete_modal::render_delete_modal;
```

Add the render call at the end of `view()`, after the `confirm_quit` block:

```rust
if model.confirm_delete.is_some() {
    render_delete_modal(frame, model);
}
```

- [ ] **Step 3: Add confirm_delete intercept to map_key in main.rs**

In `src/main.rs` `map_key()`, after the `confirm_quit` intercept block (around line 143) and before the global Ctrl+C/Ctrl+Q check, add:

```rust
// Delete confirmation modal intercepts everything
if let Some(id) = &model.confirm_delete {
    return match code {
        KeyCode::Char('y') | KeyCode::Enter => Some(Message::DeleteConfirm(id.clone())),
        _ => Some(Message::DeleteCancel),
    };
}
```

Also add `Message::DeleteCancel` to the existing import use in the file — check that `DeleteCancel` is accessible from `message::Message`.

- [ ] **Step 4: Compile and run tests**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test 2>&1 | tail -10
```

Expected: all tests pass.

- [ ] **Step 5: Commit**

```bash
cd /home/jm/Projects/Github/lazywarden && git add src/ui/delete_modal.rs src/ui/mod.rs src/main.rs && git commit -m "feat: add delete confirmation modal with [y] confirm / any key cancel"
```

---

## Task 5: Loading indicator — model + update()

**Files:**
- Modify: `src/app.rs`

- [ ] **Step 1: Add loading_message to Model**

In the `Model` struct in `src/app.rs`, add after `status_message`:

```rust
pub loading_message: Option<String>,
```

In `Model::new()`, add after `status_message: None`:

```rust
loading_message: None,
```

- [ ] **Step 2: Write failing tests**

```rust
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
```

- [ ] **Step 3: Run tests to verify they fail**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test loading_message 2>&1 | tail -20
```

Expected: compile error (field doesn't exist yet) or test failures.

- [ ] **Step 4: Handle loading messages in update()**

In `src/app.rs` `update()`:

Update `Message::UnlockSubmit` arm:

```rust
Message::UnlockSubmit => {
    model.loading_message = Some("Unlocking vault…".into());
}
```

Update `Message::LoginSubmit` arm:

```rust
Message::LoginSubmit => {
    model.loading_message = Some("Logging in…".into());
}
```

Update `Message::Refresh` arm (currently missing from update — add it before `_ => {}`):

```rust
Message::Refresh => {
    model.loading_message = Some("Refreshing…".into());
}
```

Update `Message::UnlockSuccess` arm — add `model.loading_message = None;` inside it.

Update `Message::UnlockError` arm — add `model.loading_message = None;`.

Update `Message::LoginSuccess` arm — add `model.loading_message = None;`.

Update `Message::LoginError` arm — add `model.loading_message = None;`.

Update `Message::ItemsLoaded` arm — add `model.loading_message = None;`.

Update the `Message::LoadError` arm in the multi-pattern match:

```rust
Message::LoadError(e) | Message::SaveError(e) | Message::DeleteError(e)
| Message::ClipboardError(e) => {
    model.status_message = Some((e, true));
    model.loading_message = None;
}
```

- [ ] **Step 5: Run tests to verify they pass**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test loading_message 2>&1 | tail -20
```

Expected: all 5 pass.

- [ ] **Step 6: Run full test suite**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test 2>&1 | tail -10
```

Expected: all tests pass.

- [ ] **Step 7: Commit**

```bash
cd /home/jm/Projects/Github/lazywarden && git add src/app.rs && git commit -m "feat: add loading_message to Model — set on submit/refresh, cleared on result"
```

---

## Task 6: Loading indicator — UI rendering

**Files:**
- Modify: `src/ui/status_bar.rs`
- Modify: `src/ui/unlock.rs`

- [ ] **Step 1: Update status_bar.rs to show loading_message**

Replace the entire file content:

```rust
use crate::app::Model;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::Paragraph,
    Frame,
};

pub fn render_status_bar(frame: &mut Frame, model: &Model, area: Rect) {
    let (text, color) = if let Some(msg) = &model.loading_message {
        (msg.as_str(), Color::White)
    } else {
        match &model.status_message {
            Some((msg, true)) => (msg.as_str(), Color::Red),
            Some((msg, false)) => (msg.as_str(), Color::Yellow),
            None => ("", Color::Reset),
        }
    };

    let para = Paragraph::new(text).style(Style::default().fg(color));
    frame.render_widget(para, area);
}
```

- [ ] **Step 2: Update render_unlock to show loading_message below the form**

In `src/ui/unlock.rs`, inside `render_unlock()`, after the `if let Some(err) = &model.unlock_error { ... }` blocks (there are two — one inside `UnlockMode::Unlock` and one inside `UnlockMode::Login`), add loading message display. The loading message should only show if there is no error.

For both `UnlockMode::Unlock` and `UnlockMode::Login` branches, the pattern at the end of each `vec!` is:

```rust
if let Some(err) = &model.unlock_error {
    v.push(Line::from(""));
    v.push(Line::from(Span::styled(err.clone(), error_sty)));
} else if let Some(loading) = &model.loading_message {
    v.push(Line::from(""));
    v.push(Line::from(Span::styled(loading.clone(), Style::default().fg(Color::White))));
}
```

Apply this change to both `UnlockMode::Unlock` and `UnlockMode::Login` branches.

- [ ] **Step 3: Compile**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo build 2>&1 | grep "^error"
```

Expected: no errors.

- [ ] **Step 4: Run full test suite**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test 2>&1 | tail -10
```

Expected: all tests pass.

- [ ] **Step 5: Commit**

```bash
cd /home/jm/Projects/Github/lazywarden && git add src/ui/status_bar.rs src/ui/unlock.rs && git commit -m "feat: show loading_message in status bar and unlock form"
```

---

## Task 7: DarkGray hint labels

**Files:**
- Modify: `src/ui/detail_pane.rs`
- Modify: `src/ui/unlock.rs`
- Modify: `src/ui/quit_modal.rs`
- Modify: `src/ui/edit_form.rs`

- [ ] **Step 1: detail_pane.rs — DarkGray hint labels**

In `src/ui/detail_pane.rs`, the password row has a hint span using `label_style` (White). Change it to `DarkGray`:

Find:
```rust
let hint = if model.detail_reveal_password { "  [v] hide  [c] copy" } else { "  [v] reveal  [c] copy" };
lines.push(Line::from(vec![
    Span::styled("Password: ", label_style),
    Span::styled(pass_display, value_style),
    Span::styled(hint, label_style),
]));
```

Change the hint span style to `DarkGray`:
```rust
Span::styled(hint, Style::default().fg(Color::DarkGray)),
```

Also update the bottom action line. Find:
```rust
lines.push(Line::from(Span::styled(
    "[e] edit  [d] delete  [u] copy user  [c] copy pass",
    label_style,
)));
```

Change to:
```rust
lines.push(Line::from(Span::styled(
    "[e] edit  [d] delete  [u] copy user  [c] copy pass",
    Style::default().fg(Color::DarkGray),
)));
```

- [ ] **Step 2: unlock.rs — DarkGray Remember Me**

In `src/ui/unlock.rs`, inside the `UnlockMode::Login` branch, the Remember Me line uses `rs` (which is either `password_color()` or `dim`). Change the unchecked state to explicitly use `DarkGray`, and the hint text portion to `DarkGray`:

Find:
```rust
let (rb, rs) = if model.remember_me {
    ("[x]", Style::default().fg(cfg.colors.password_color()))
} else {
    ("[ ]", dim)
};
```

Add a `hint_sty` variable after this block:
```rust
let hint_sty = Style::default().fg(Color::DarkGray);
```

Find the Remember Me line:
```rust
Line::from(Span::styled(format!("{} Remember Me", rb), rs)),
```

Replace with two spans — checkbox in its current color, text in DarkGray:
```rust
Line::from(vec![
    Span::styled(rb.to_string(), rs),
    Span::styled(" Remember Me", hint_sty),
]),
```

- [ ] **Step 3: quit_modal.rs — DarkGray hint line**

In `src/ui/quit_modal.rs`, the modal text is a single string. Split it so the hint portion is DarkGray. Replace the `text` variable and render call:

Find:
```rust
let text = "Quit LazyWarden?\n\n[y] Yes   [any key] No";

frame.render_widget(Clear, rect);
frame.render_widget(
    Paragraph::new(text).block(block).alignment(Alignment::Center),
    rect,
);
```

Replace with:
```rust
use ratatui::text::{Line, Span};
let lines = vec![
    Line::from(Span::styled("Quit LazyWarden?", Style::default().fg(Color::White))),
    Line::from(""),
    Line::from(Span::styled("[y] Yes   [any key] No", Style::default().fg(Color::DarkGray))),
];

frame.render_widget(Clear, rect);
frame.render_widget(
    Paragraph::new(lines).block(block).alignment(Alignment::Center),
    rect,
);
```

Also add `Color` to the imports at the top if not already present:
```rust
use ratatui::style::{Color, Modifier, Style};
```

- [ ] **Step 4: edit_form.rs — DarkGray hint line + Ctrl+A label**

In `src/ui/edit_form.rs`, find the hint line at the bottom:
```rust
lines.push(Line::from(vec![
    Span::styled("Tab next  Shift+Tab prev  Ctrl+S save  Esc cancel  [v] reveal", Style::default().fg(Color::DarkGray)),
]));
```

If it's not already `DarkGray`, change it. Also update the `[a] Add custom field` label to `[Ctrl+A] Add custom field`:

Find:
```rust
lines.push(Line::from(vec![
    Span::styled("[a] Add custom field", Style::default().fg(Color::DarkGray)),
]));
```

Change to:
```rust
lines.push(Line::from(vec![
    Span::styled("[Ctrl+A] Add custom field", Style::default().fg(Color::DarkGray)),
]));
```

- [ ] **Step 5: Compile**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo build 2>&1 | grep "^error"
```

Expected: no errors.

- [ ] **Step 6: Run full test suite**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test 2>&1 | tail -10
```

Expected: all tests pass.

- [ ] **Step 7: Commit**

```bash
cd /home/jm/Projects/Github/lazywarden && git add src/ui/detail_pane.rs src/ui/unlock.rs src/ui/quit_modal.rs src/ui/edit_form.rs && git commit -m "style: DarkGray hint labels in detail pane, unlock form, quit modal, edit form"
```

---

## Task 8: Update keybindings modal

**Files:**
- Modify: `src/ui/keybindings_modal.rs`

- [ ] **Step 1: Add Edit section and fix Ctrl+A**

In `src/ui/keybindings_modal.rs`, find the `lines` vec. After the `heading("Vault")` section, add a new `heading("Edit Form")` section, and update the existing `"d"` entry to note confirmation. Replace the lines vec:

```rust
let lines = vec![
    heading("Navigation"),
    row("↑ / ↓",      "Navigate items / folders"),
    row("Tab",         "Switch pane"),
    row("Enter",       "Select item"),
    row("Esc",         "Deselect"),
    Line::from(""),
    heading("Vault"),
    row("n",           "New item"),
    row("e",           "Edit selected item"),
    row("d",           "Delete (asks confirmation)"),
    row("r",           "Refresh vault"),
    row("v",           "Reveal / hide password"),
    row("c",           "Copy password"),
    row("u",           "Copy username"),
    Line::from(""),
    heading("Edit Form"),
    row("Tab / S+Tab", "Next / previous field"),
    row("Backspace",   "Delete last character"),
    row("Ctrl+S",      "Save item"),
    row("Ctrl+A",      "Add custom field"),
    row("Esc",         "Cancel edit"),
    Line::from(""),
    heading("Search"),
    row("/",           "Start search"),
    row("Esc / Enter", "Exit search"),
    Line::from(""),
    heading("App"),
    row("Ctrl+K",      "Show / hide this modal"),
    row("q",           "Quit"),
    Line::from(""),
    Line::from(Span::styled(
        "  Press any key to close",
        Style::default().fg(cfg.colors.label_color()),
    )),
];
```

Since we added more rows, increase the modal height. Find:
```rust
let modal = centered_rect(52, 28, area);
```

Change to:
```rust
let modal = centered_rect(52, 36, area);
```

- [ ] **Step 2: Compile**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo build 2>&1 | grep "^error"
```

Expected: no errors.

- [ ] **Step 3: Run full test suite**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test 2>&1 | tail -10
```

Expected: all tests pass, count ≥ 41 (33 original + 8 new).

- [ ] **Step 4: Commit**

```bash
cd /home/jm/Projects/Github/lazywarden && git add src/ui/keybindings_modal.rs && git commit -m "feat: update keybindings modal — add Edit Form section, Ctrl+A, delete confirmation note"
```

---

## Self-Review Checklist

- [x] **Spec coverage:**
  - Edit form text input + backspace → Tasks 1 & 2
  - Delete confirmation modal → Tasks 3 & 4
  - Loading indicator (status bar + unlock screen) → Tasks 5 & 6
  - DarkGray hint labels → Task 7
  - Keybindings modal updated → Task 8
- [x] **No placeholders** — all steps have actual code
- [x] **Type consistency** — `EditFieldChanged(usize, String)` used consistently across Tasks 1 & 2; `confirm_delete: Option<String>` consistent across Tasks 3 & 4; `loading_message: Option<String>` consistent across Tasks 5 & 6
- [x] **UriData struct** — Step 1 of Task 2 verifies the actual struct name before Task 1 Step 3 uses it
