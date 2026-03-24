# LazyWarden Design Spec

**Date:** 2026-03-24
**Project:** LazyWarden — a Bitwarden TUI client built in Rust with ratatui

---

## Overview

LazyWarden is a terminal UI for Bitwarden that shells out to the official `bw` CLI for all vault operations. It provides a responsive three-pane interface for browsing, searching, creating, editing, and deleting vault items, with full folder/collection organization and secure notes support.

---

## Architecture

LazyWarden follows the **Elm Architecture (TEA)**:

- A single `Model` struct holds all application state.
- A `Message` enum represents every possible event (keypresses, CLI responses, resize, errors, timers).
- A pure `update(model, message) -> Model` function handles all state transitions — no side effects.
- A `view(&model) -> Frame` function renders the UI from the current model.
- Side effects (spawning `bw` CLI calls, clipboard writes, timers) happen in async Tokio tasks that send `Message`s back to the main loop via an `mpsc` channel.

Terminal events and async task results both feed into the same channel, so `update()` sees them uniformly.

---

## Module Structure

```
lazywarden/
├── src/
│   ├── main.rs          — event loop, terminal setup/teardown
│   ├── app.rs           — Model struct + update() function
│   ├── message.rs       — Message enum (all events)
│   ├── config.rs        — config file (~/.config/lazywarden/config.toml)
│   ├── clipboard.rs     — auto-detect wl-copy/xclip/xsel, config override
│   ├── bw/
│   │   ├── mod.rs       — bw CLI wrapper (spawn + parse JSON output)
│   │   └── types.rs     — VaultItem, Folder, ItemType, CustomField enums/structs
│   └── ui/
│       ├── mod.rs       — view() entry point + responsive layout dispatch
│       ├── layout.rs    — breakpoint logic (Wide/Medium/Narrow)
│       ├── unlock.rs    — master password prompt screen
│       ├── folder_pane.rs
│       ├── item_list.rs
│       ├── detail_pane.rs
│       ├── edit_form.rs — inline create/edit form with ratatui input widgets
│       └── status_bar.rs — errors, hints, keybindings
├── Cargo.toml
└── README.md
```

`bw/mod.rs` is the only module that shells out to the CLI. All other modules work with typed Rust structs, keeping the `bw` coupling isolated and testable.

---

## Responsive Layout

`layout.rs` checks `terminal.size()` on every render and returns a `LayoutMode`:

| Mode | Width | Behavior |
|------|-------|----------|
| `Wide` | ≥ 160 cols | Three-pane: folders (20%) \| items (35%) \| detail (45%) |
| `Medium` | 80–159 cols | Two-pane: items (40%) \| detail (60%); folders via `[f]` overlay |
| `Narrow` | < 80 cols | Single-pane with navigation stack; `Esc` pops back |

Terminal resize triggers `Message::Resize(width, height)`, updating the model and re-evaluating the mode. Pane focus is preserved across transitions where possible.

---

## `bw` CLI Integration & Authentication

`bw/mod.rs` exposes async functions that spawn `bw` as a subprocess and parse its JSON output:

| Function | CLI call |
|----------|----------|
| `unlock(password)` | `bw unlock` — captures session token |
| `list_items(token)` | `bw list items --session <token>` |
| `list_folders(token)` | `bw list folders --session <token>` |
| `get_item(token, id)` | `bw get item <id> --session <token>` |
| `create_item(token, item)` | serializes to JSON, pipes into `bw create item` |
| `edit_item(token, item)` | pipes into `bw edit item <id>` |
| `delete_item(token, id)` | `bw delete item <id>` |

**Auth flow:** On launch, the app runs `bw status`. If locked, the unlock screen prompts for the master password. If no account is configured at all (never logged in), LazyWarden exits immediately with a clear fatal error directing the user to run `bw login` first — it does not attempt to handle account creation or API key login. A successful unlock stores the session token in `Model` — in-memory only, never written to disk. The token is passed to every subsequent `bw` call.

Items are loaded once after unlock and cached in `Model`. `[r]` manually refreshes from `bw`.

---

## Edit Form & Item Types

The inline edit form (`edit_form.rs`) uses ratatui `Paragraph` widgets with cursor position tracked in `Model`. Tab/Shift-Tab moves between fields. `Ctrl+S` or a confirm button submits.

Fields by item type:

- **Login**: Name, Username, Password (masked; `[v]` to reveal), URL, Notes, Custom Fields
- **Secure Note**: Name, Notes (multi-line, scrollable), Custom Fields
- **Card / Identity**: their respective fields + Custom Fields

**Custom Fields** (shown for all item types):
- Types: Text, Hidden (masked), Boolean (checkbox)
- Can be added (`[a]`), removed (`[x]`), and reordered (`Alt+↑` / `Alt+↓`)
- Hidden fields follow the same mask/reveal toggle as passwords

A confirmation dialog is shown before delete (`[d]`). Passwords and hidden custom fields are never shown in plain text by default.

The form is used for both creating new items (`[n]`) and editing existing ones (`[e]`). On submit, the item is sent to `bw create` or `bw edit` via an async task, dispatching `Message::SaveComplete` or `Message::SaveError` on completion.

---

## Config & Clipboard

Config file: `~/.config/lazywarden/config.toml`

```toml
[clipboard]
# Optional override — if unset, auto-detects wl-copy → xclip → xsel
command = "wl-copy"
# Seconds before clipboard is cleared after copying (0 = never)
clear_after = 30

[vault]
# Default folder shown on launch ("" = All Items)
default_folder = ""
# Inactivity auto-lock in seconds (0 = never)
# When triggered, the session token is cleared and the unlock screen is shown
auto_lock = 300
```

`clipboard.rs` detects available tools at startup in order: `wl-copy` → `xclip` → `xsel`. The result is stored in `Model` and reused. If none are found and no override is set, copying shows an error in the status bar. The `clear_after` timer is a `tokio::time::sleep` task that dispatches `Message::ClearClipboard`.

---

## Error Handling

- All `bw` CLI errors produce `Message::Error(String)` — displayed in the status bar (red), auto-cleared after 5 seconds via `Message::ClearError`
- Unlock failures shown inline on the unlock screen with a retry prompt
- If `bw` is not found in `PATH`, a clear fatal error is shown before TUI initialization
- The app never panics on CLI failures

---

## Testing

- `update()` is a pure function — unit tests cover all state transitions without a terminal
- `bw/mod.rs` exposes a `BwClient` trait, enabling a `MockBwClient` in tests with fixture data
- Integration tests (behind `--features integration`) require a real `bw` CLI and test vault
- `clipboard.rs` and `config.rs` are unit-tested independently
