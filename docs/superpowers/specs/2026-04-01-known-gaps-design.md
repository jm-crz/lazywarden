# lazywarden — Known Gaps Design

**Date:** 2026-04-01
**Scope:** Fix three known gaps: edit form text input, delete confirmation modal, loading indicator. Also: DarkGray hint labels throughout the UI.

---

## 1. Edit Form Text Input + Backspace

### Problem
`EditFieldChanged` is defined in `message.rs` and emitted by `map_key`, but is never handled in `update()` (falls to `_ => {}`). Additionally, the `Edit` branch of `map_key` has no `Backspace` handler, and does not handle `SHIFT` characters. The `'a'` key conflicts with `AddCustomField`, swallowing the character.

### Design

**`map_key` — Edit branch:**
- Char handler: read the current field value from `model.edit_form`, push `c` onto it, send `EditFieldChanged(idx, full_new_value)`. Handle both `KeyModifiers::NONE` and `KeyModifiers::SHIFT`.
- Add `KeyCode::Backspace`: pop last char from current field value, send `EditFieldChanged(idx, truncated_value)`.
- Change `AddCustomField` trigger from `KeyCode::Char('a'), NONE` to `KeyCode::Char('a'), CONTROL` (`Ctrl+A`), so `a` can be typed into fields.

**`update()` — `EditFieldChanged(idx, new_value)` handler:**
Fields map to `form_fields()` order (mirrors `edit_form.rs`):
- 0 → `item.name`
- 1 → `item.login.username`
- 2 → `item.login.password`
- 3 → `item.login.uris[0].uri`
- 4 → `item.notes`
- 5+ → `item.fields[idx - 5].value`

Each branch replaces the field value with `new_value` (full replacement, not append — the caller pre-builds the string).

**`edit_form.rs` hint line:** Update `[a] Add custom field` → `[Ctrl+A] Add custom field`.

---

## 2. Delete Confirmation Modal

### Problem
`DeleteItem(id)` is emitted when `d` is pressed, but is not handled anywhere — it falls to `_ => {}` in both `update()` and `dispatch_side_effect`. `DeleteConfirm(id)` already exists and correctly triggers the bw CLI delete side effect.

### Design

**New message:** `DeleteCancel` added to `message.rs`.

**Model:** Add `confirm_delete: Option<String>` — holds the item id awaiting confirmation, `None` when no confirmation is pending.

**`update()`:**
- `DeleteItem(id)` → `confirm_delete = Some(id)`
- `DeleteCancel` → `confirm_delete = None`
- `DeleteComplete(_)` → also clear `confirm_delete = None`

**`map_key`:** At the top, after the `confirm_quit` intercept block, add a `confirm_delete` intercept: if `confirm_delete.is_some()`, `y`/`Enter` emits `DeleteConfirm(id.clone())`, any other key emits `DeleteCancel`.

**New file `src/ui/delete_modal.rs`:** Renders a centered modal. Shows:
```
┌─ Delete Item ─────────────────┐
│                               │
│  Delete "ItemName"?           │
│                               │
│  [y] confirm   any key cancel │
│                               │
└───────────────────────────────┘
```
- Border: `Color::Red`
- Item name: white bold
- Hint line: `DarkGray`
- Width: dynamic based on item name length (min 36 cols), height: 6 rows
- Centered on screen

**`src/ui/mod.rs`:** Render delete modal overlay when `model.confirm_delete.is_some()`. Needs the item name — look it up from `model.items` by id.

---

## 3. Loading Indicator in Status Bar

### Problem
No loading state exists. During unlock, login, and refresh, the screen is static with no feedback.

### Design

**Model:** Add `loading_message: Option<String>`.

**`update()` — set loading:**
- `UnlockSubmit` → `loading_message = Some("Unlocking vault…")`
- `LoginSubmit` → `loading_message = Some("Logging in…")`
- `Refresh` → `loading_message = Some("Refreshing…")`

**`update()` — clear loading:**
- `UnlockSuccess`, `UnlockError`, `LoginSuccess`, `LoginError`, `ItemsLoaded`, `LoadError` → `loading_message = None`

**`status_bar.rs`:** Priority order for what to display:
1. `loading_message` (if `Some`) — rendered in white/gray (not red)
2. `status_message` (existing error/info messages)
3. Default status line (email, server, keybinding hints)

Loading message does not overwrite `status_message` in the model — they are independent fields. The status bar rendering simply prefers showing loading state when active.

**Unlock screen:** The status bar may not render during `AppScreen::Unlock`. `render_unlock()` already renders `unlock_error` below the form — add rendering of `loading_message` in the same area (below the form fields, in white, replacing the error slot when no error is present).

---

## 4. DarkGray Hint Labels

Keybinding hints and UI action labels throughout the app are inconsistently styled. All such labels will be set to `Color::DarkGray`.

**Affected locations:**
- `src/ui/edit_form.rs` — hint line at bottom (`Tab next  Shift+Tab prev  Ctrl+S save  Esc cancel  [v] reveal`)
- `src/ui/unlock.rs` — `[ ] Remember Me` checkbox label and any hint text
- `src/ui/detail_pane.rs` — `[v] reveal`, `[c] copy`, `[u] copy username` hint labels
- `src/ui/quit_modal.rs` — `[y] confirm  any key cancel` hint line (if not already DarkGray)
- `src/ui/delete_modal.rs` — `[y] confirm  any key cancel` hint line (new file, designed DarkGray from the start)
- `src/ui/keybindings_modal.rs` — update edit form section: `Ctrl+A` for add custom field

---

## Files Changed

| File | Change |
|---|---|
| `src/message.rs` | Add `DeleteCancel` |
| `src/app.rs` | Add `confirm_delete: Option<String>`, `loading_message: Option<String>` to Model; handle `EditFieldChanged`, `DeleteItem`, `DeleteCancel`, loading state in `update()` |
| `src/main.rs` | Edit branch: full string append/backspace, `Ctrl+A` for add custom field, `SHIFT` chars; `DeleteCancel` in key handler; intercept `confirm_delete` |
| `src/ui/edit_form.rs` | Update hint line (`Ctrl+A`), DarkGray hints |
| `src/ui/unlock.rs` | DarkGray for `[ ] Remember Me` and any hint text |
| `src/ui/detail_pane.rs` | DarkGray for `[v]`/`[c]`/`[u]` hints |
| `src/ui/quit_modal.rs` | DarkGray hint line if not already |
| `src/ui/status_bar.rs` | Render `loading_message` with priority over default status |
| `src/ui/delete_modal.rs` | New file — delete confirmation modal |
| `src/ui/mod.rs` | Wire in delete modal rendering |
| `src/ui/keybindings_modal.rs` | Update edit form keybindings (`Ctrl+A`) |

---

## Testing

New/updated unit tests in `src/app.rs`:
- `edit_field_changed_updates_name` — `EditFieldChanged(0, "foo")` sets `item.name`
- `edit_field_backspace_via_replacement` — send truncated value, verify field updated
- `delete_item_sets_confirm_delete` — `DeleteItem("id")` sets `confirm_delete = Some("id")`
- `delete_cancel_clears_confirm_delete` — `DeleteCancel` clears it
- `delete_complete_clears_confirm_delete` — `DeleteComplete` clears it
- `loading_message_set_on_unlock_submit` — `UnlockSubmit` sets `loading_message`
- `loading_message_cleared_on_unlock_success` — `UnlockSuccess` clears it
- `loading_message_cleared_on_items_loaded` — `ItemsLoaded` clears it
