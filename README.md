# lazywarden

A terminal UI for [Bitwarden](https://bitwarden.com), built with Rust and [ratatui](https://github.com/ratatui-org/ratatui).

Browse, search, edit, and copy credentials from your vault — without leaving the terminal.

---

## Requirements

- [Bitwarden CLI (`bw`)](https://bitwarden.com/help/cli/) installed and in `PATH`
- A clipboard tool: `wl-clipboard` (Wayland), `xclip`, or `xsel` (X11)
- Rust toolchain (if building from source)

---

## Installation

### Build from source

```bash
git clone https://github.com/yourusername/lazywarden
cd lazywarden
cargo build --release
```

The binary is at `target/release/lazywarden`.

### Run from anywhere

Copy or symlink the binary to a directory in your `PATH`:

```bash
# Option A: copy
cp target/release/lazywarden ~/.local/bin/

# Option B: symlink
ln -s "$(pwd)/target/release/lazywarden" ~/.local/bin/lazywarden
```

---

## Usage

```bash
lazywarden
```

On first launch, lazywarden reads your `bw` CLI status. If you are not logged in, it shows a login form. If you are already logged in, it asks for your master password to unlock the vault.

---

## Keybindings

### Navigation

| Key | Action |
|-----|--------|
| `↑` / `↓` | Navigate items / folders |
| `Tab` | Switch pane |
| `Enter` | Select item |
| `Esc` | Deselect |

### Vault

| Key | Action |
|-----|--------|
| `n` | New item |
| `e` | Edit selected item |
| `d` | Delete (asks confirmation) |
| `r` | Refresh vault |
| `v` | Reveal / hide password |
| `c` | Copy password |
| `u` | Copy username |

### Edit Form

| Key | Action |
|-----|--------|
| `Tab` / `Shift+Tab` | Next / previous field |
| `Backspace` | Delete last character |
| `Ctrl+S` | Save item |
| `Ctrl+A` | Add custom field |
| `Ctrl+V` | Reveal / hide field |
| `x` | Delete custom field (when on a custom field) |
| `Alt+↑` / `Alt+↓` | Reorder custom fields |
| `Esc` | Cancel edit |

### Search

| Key | Action |
|-----|--------|
| `/` | Start search |
| `Esc` / `Enter` | Exit search |

### App

| Key | Action |
|-----|--------|
| `Ctrl+K` | Show / hide keybindings modal |
| `q` | Quit |

---

## Configuration

Config files live in `~/.config/lazywarden/`.

### `config.toml` — vault and clipboard settings

```toml
[clipboard]
# Override auto-detected clipboard tool.
# command = "wl-copy"

# Seconds before clipboard is cleared after copying. Set to 0 to disable.
clear_after = 30

[vault]
# Seconds of inactivity before the vault auto-locks. Set to 0 to disable.
auto_lock = 300

[auth]
# Email to pre-fill on the login screen (set automatically when Remember Me is checked).
# remembered_email = "you@example.com"
```

### `ui.conf` — colors and padding

```toml
[colors]
border_focused   = "cyan"
border_unfocused = "dark_gray"
item_name        = "white"
item_selected    = "cyan"
label            = "dark_gray"
password         = "yellow"
title            = "cyan"

[padding]
top    = 1
right  = 2
bottom = 1
left   = 2
```

Colors accept named values (`red`, `green`, `cyan`, `dark_gray`, etc.) or hex codes (`#ff8800`).

---

## Security Notes

- Passwords are passed to the `bw` CLI via stdin, not command-line arguments.
- The session token is held in memory only and never written to disk.
- `config.toml` is created with `0600` permissions (owner read/write only).
- Clipboard is cleared automatically after `clear_after` seconds (default 30).
- The vault auto-locks after `auto_lock` seconds of inactivity (default 5 minutes).

---

## Project Structure

```
src/
  main.rs          — entry point, event loop, key mapping, side effects
  app.rs           — Model struct, pure update() function (Elm architecture)
  message.rs       — Message enum
  config.rs        — config.toml loading/saving
  ui_config.rs     — ui.conf loading, color parsing
  clipboard.rs     — clipboard backend detection and copy
  bw/
    mod.rs         — BwClient trait and RealBwClient (shells out to bw CLI)
    types.rs       — VaultItem, Folder, LoginData, CustomField, etc.
  ui/
    mod.rs         — top-level view(), layout splitting
    unlock.rs      — login / unlock screen
    folder_pane.rs — folder tree panel
    item_list.rs   — item list panel
    detail_pane.rs — item detail panel
    edit_form.rs   — new/edit item overlay
    search_bar.rs  — search input
    status_bar.rs  — status / loading messages
    delete_modal.rs     — delete confirmation modal
    quit_modal.rs       — quit confirmation modal
    keybindings_modal.rs — keybindings help modal
    layout.rs      — wide/narrow layout mode
```

---

## Future Features

See [FUTURE_FEATURES.md](FUTURE_FEATURES.md) for the planned backlog.
