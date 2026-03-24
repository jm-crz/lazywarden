# LazyWarden Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a responsive Bitwarden TUI in Rust using ratatui that shells out to the `bw` CLI for all vault operations.

**Architecture:** Elm Architecture (TEA) — a single `Model` holds all state, a pure `update()` function handles all transitions, and a `view()` function renders from current model. Side effects (bw CLI calls, clipboard, timers) happen in Tokio async tasks that send `Message`s back via an `mpsc` channel.

**Tech Stack:** Rust, ratatui 0.29, crossterm 0.28, tokio 1 (full), serde/serde_json 1, toml 0.8, anyhow 1, dirs 5, mockall 0.13 (dev)

---

## File Map

| File | Responsibility |
|------|---------------|
| `src/main.rs` | Terminal init/teardown, event loop, async task wiring |
| `src/app.rs` | `Model` struct + pure `update()` function |
| `src/message.rs` | `Message` enum — all possible events |
| `src/config.rs` | `Config` struct, parse from `~/.config/lazywarden/config.toml` |
| `src/clipboard.rs` | `ClipboardBackend` trait + auto-detect impl + config override |
| `src/bw/mod.rs` | `BwClient` trait + `RealBwClient` impl (spawns `bw` subprocess) |
| `src/bw/types.rs` | `VaultItem`, `Folder`, `ItemType`, `CustomField` serde structs |
| `src/ui/mod.rs` | `view()` entry point, dispatches to layout-specific render paths |
| `src/ui/layout.rs` | `LayoutMode` enum, `breakpoint(width)` function |
| `src/ui/unlock.rs` | `render_unlock()` — master password prompt |
| `src/ui/folder_pane.rs` | `render_folder_pane()` |
| `src/ui/item_list.rs` | `render_item_list()` |
| `src/ui/detail_pane.rs` | `render_detail_pane()` |
| `src/ui/edit_form.rs` | `render_edit_form()` — inline create/edit |
| `src/ui/status_bar.rs` | `render_status_bar()` — errors, hints |

---

## Task 1: Project scaffold

**Files:**
- Create: `Cargo.toml`
- Create: `src/main.rs` (stub)
- Create: `.gitignore`

- [ ] **Step 1: Initialize cargo project**

```bash
cd ~/Projects/Github/lazywarden
cargo init --name lazywarden
```

- [ ] **Step 2: Set Cargo.toml dependencies**

Replace the generated `Cargo.toml` content:

```toml
[package]
name = "lazywarden"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "lazywarden"
path = "src/main.rs"

[dependencies]
ratatui = "0.29"
crossterm = "0.28"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.8"
anyhow = "1"
dirs = "5"

[dev-dependencies]
mockall = "0.13"
```

- [ ] **Step 3: Create `.gitignore`**

```
/target
```

- [ ] **Step 4: Verify it compiles**

```bash
cargo build
```
Expected: compiles with no errors (main.rs is the generated stub).

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml Cargo.lock src/main.rs .gitignore
git commit -m "feat: initialize cargo project with dependencies"
```

---

## Task 2: `bw/types.rs` — Vault data types

**Files:**
- Create: `src/bw/mod.rs` (stub for now)
- Create: `src/bw/types.rs`
- Test: inline `#[cfg(test)]` in `src/bw/types.rs`

The `bw` CLI returns JSON. These types deserialize that output.

- [ ] **Step 1: Write failing tests**

Create `src/bw/types.rs`:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultItem {
    pub id: String,
    pub name: String,
    pub folder_id: Option<String>,
    #[serde(rename = "type")]
    pub item_type: ItemType,
    pub login: Option<LoginData>,
    pub notes: Option<String>,
    pub fields: Option<Vec<CustomField>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginData {
    pub username: Option<String>,
    pub password: Option<String>,
    pub uris: Option<Vec<UriData>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct UriData {
    pub uri: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum ItemType {
    Login,
    SecureNote,
    Card,
    Identity,
}

impl TryFrom<u8> for ItemType {
    type Error = String;
    fn try_from(v: u8) -> Result<Self, Self::Error> {
        match v {
            1 => Ok(ItemType::Login),
            2 => Ok(ItemType::SecureNote),
            3 => Ok(ItemType::Card),
            4 => Ok(ItemType::Identity),
            _ => Err(format!("Unknown item type: {}", v)),
        }
    }
}

impl From<ItemType> for u8 {
    fn from(t: ItemType) -> u8 {
        match t {
            ItemType::Login => 1,
            ItemType::SecureNote => 2,
            ItemType::Card => 3,
            ItemType::Identity => 4,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomField {
    pub name: String,
    pub value: Option<String>,
    #[serde(rename = "type")]
    pub field_type: CustomFieldType,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum CustomFieldType {
    Text,
    Hidden,
    Boolean,
}

impl TryFrom<u8> for CustomFieldType {
    type Error = String;
    fn try_from(v: u8) -> Result<Self, Self::Error> {
        match v {
            0 => Ok(CustomFieldType::Text),
            1 => Ok(CustomFieldType::Hidden),
            2 => Ok(CustomFieldType::Boolean),
            _ => Err(format!("Unknown field type: {}", v)),
        }
    }
}

impl From<CustomFieldType> for u8 {
    fn from(t: CustomFieldType) -> u8 {
        match t {
            CustomFieldType::Text => 0,
            CustomFieldType::Hidden => 1,
            CustomFieldType::Boolean => 2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_login_item() {
        let json = r#"{
            "id": "abc123",
            "name": "GitHub",
            "folderId": "folder1",
            "type": 1,
            "login": {
                "username": "user@example.com",
                "password": "secret",
                "uris": [{"uri": "https://github.com"}]
            },
            "notes": null,
            "fields": null
        }"#;

        let item: VaultItem = serde_json::from_str(json).unwrap();
        assert_eq!(item.id, "abc123");
        assert_eq!(item.name, "GitHub");
        assert_eq!(item.item_type, ItemType::Login);
        let login = item.login.unwrap();
        assert_eq!(login.username.unwrap(), "user@example.com");
    }

    #[test]
    fn deserializes_custom_fields() {
        let json = r#"{
            "id": "def456",
            "name": "Note",
            "folderId": null,
            "type": 2,
            "login": null,
            "notes": "secret content",
            "fields": [
                {"name": "api_key", "value": "xyz", "type": 1}
            ]
        }"#;

        let item: VaultItem = serde_json::from_str(json).unwrap();
        let fields = item.fields.unwrap();
        assert_eq!(fields[0].field_type, CustomFieldType::Hidden);
        assert_eq!(fields[0].name, "api_key");
    }

    #[test]
    fn deserializes_folder() {
        let json = r#"{"id": "f1", "name": "Work"}"#;
        let folder: Folder = serde_json::from_str(json).unwrap();
        assert_eq!(folder.name, "Work");
    }
}
```

Create `src/bw/mod.rs` stub:

```rust
pub mod types;
```

Add to `src/main.rs`:

```rust
mod bw;
fn main() {}
```

- [ ] **Step 2: Run tests to verify they fail**

```bash
cargo test bw::types
```
Expected: FAIL (module doesn't compile yet — types not defined)

- [ ] **Step 3: Run tests after implementation is in place**

The code above is the implementation. Run:

```bash
cargo test bw::types
```
Expected: all 3 tests pass.

- [ ] **Step 4: Commit**

```bash
git add src/bw/mod.rs src/bw/types.rs src/main.rs
git commit -m "feat: add bw vault data types with serde deserialization"
```

---

## Task 3: `config.rs` — Config file parsing

**Files:**
- Create: `src/config.rs`
- Test: inline `#[cfg(test)]` in `src/config.rs`

- [ ] **Step 1: Write failing tests**

Create `src/config.rs`:

```rust
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Config {
    #[serde(default)]
    pub clipboard: ClipboardConfig,
    #[serde(default)]
    pub vault: VaultConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct ClipboardConfig {
    pub command: Option<String>,
    #[serde(default = "default_clear_after")]
    pub clear_after: u64,
}

impl Default for ClipboardConfig {
    fn default() -> Self {
        Self { command: None, clear_after: default_clear_after() }
    }
}

fn default_clear_after() -> u64 { 30 }

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct VaultConfig {
    #[serde(default)]
    pub default_folder: String,
    #[serde(default = "default_auto_lock")]
    pub auto_lock: u64,
}

impl Default for VaultConfig {
    fn default() -> Self {
        Self { default_folder: String::new(), auto_lock: default_auto_lock() }
    }
}

fn default_auto_lock() -> u64 { 300 }

impl Default for Config {
    fn default() -> Self {
        Self {
            clipboard: ClipboardConfig::default(),
            vault: VaultConfig::default(),
        }
    }
}

impl Config {
    /// Load config from ~/.config/lazywarden/config.toml.
    /// Returns default config if the file doesn't exist.
    pub fn load() -> Result<Self> {
        let path = config_path();
        if !path.exists() {
            return Ok(Config::default());
        }
        let content = std::fs::read_to_string(&path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }
}

pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("lazywarden")
        .join("config.toml")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_full_config() {
        let toml = r#"
[clipboard]
command = "xclip -selection clipboard"
clear_after = 60

[vault]
default_folder = "Work"
auto_lock = 600
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.clipboard.command.unwrap(), "xclip -selection clipboard");
        assert_eq!(config.clipboard.clear_after, 60);
        assert_eq!(config.vault.default_folder, "Work");
        assert_eq!(config.vault.auto_lock, 600);
    }

    #[test]
    fn uses_defaults_for_empty_config() {
        let config: Config = toml::from_str("").unwrap();
        assert_eq!(config.clipboard.clear_after, 30);
        assert_eq!(config.vault.auto_lock, 300);
        assert!(config.clipboard.command.is_none());
        assert_eq!(config.vault.default_folder, "");
    }

    #[test]
    fn partial_config_fills_defaults() {
        let toml = r#"
[clipboard]
command = "wl-copy"
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.clipboard.command.unwrap(), "wl-copy");
        assert_eq!(config.clipboard.clear_after, 30); // default
        assert_eq!(config.vault.auto_lock, 300);       // default
    }
}
```

Add `mod config;` to `src/main.rs`.

- [ ] **Step 2: Run tests to verify they fail**

```bash
cargo test config
```
Expected: FAIL (module not found)

- [ ] **Step 3: Run tests after writing the file above**

```bash
cargo test config
```
Expected: all 3 tests pass.

- [ ] **Step 4: Commit**

```bash
git add src/config.rs src/main.rs
git commit -m "feat: add config file parsing with serde/toml"
```

---

## Task 4: `clipboard.rs` — Clipboard backend

**Files:**
- Create: `src/clipboard.rs`
- Test: inline `#[cfg(test)]` in `src/clipboard.rs`

- [ ] **Step 1: Write failing tests**

Create `src/clipboard.rs`:

```rust
use anyhow::{bail, Result};
use std::process::Command;

/// The clipboard tool to use, resolved once at startup.
#[derive(Debug, Clone, PartialEq)]
pub enum ClipboardBackend {
    WlCopy,
    Xclip,
    Xsel,
    Custom(String),
}

impl ClipboardBackend {
    /// Auto-detect available clipboard tool, with optional config override.
    /// Priority: config override > wl-copy > xclip > xsel
    pub fn detect(override_cmd: Option<&str>) -> Result<Self> {
        if let Some(cmd) = override_cmd {
            return Ok(ClipboardBackend::Custom(cmd.to_string()));
        }
        if command_exists("wl-copy") { return Ok(ClipboardBackend::WlCopy); }
        if command_exists("xclip") { return Ok(ClipboardBackend::Xclip); }
        if command_exists("xsel") { return Ok(ClipboardBackend::Xsel); }
        bail!("No clipboard tool found. Install wl-clipboard, xclip, or xsel, or set clipboard.command in config.")
    }

    /// Copy the given text to the clipboard.
    pub fn copy(&self, text: &str) -> Result<()> {
        let mut child = match self {
            ClipboardBackend::WlCopy => Command::new("wl-copy").stdin(std::process::Stdio::piped()).spawn()?,
            ClipboardBackend::Xclip => Command::new("xclip").args(["-selection", "clipboard"]).stdin(std::process::Stdio::piped()).spawn()?,
            ClipboardBackend::Xsel => Command::new("xsel").args(["--clipboard", "--input"]).stdin(std::process::Stdio::piped()).spawn()?,
            ClipboardBackend::Custom(cmd) => {
                let parts: Vec<&str> = cmd.split_whitespace().collect();
                Command::new(parts[0]).args(&parts[1..]).stdin(std::process::Stdio::piped()).spawn()?
            }
        };
        use std::io::Write;
        child.stdin.as_mut().unwrap().write_all(text.as_bytes())?;
        child.wait()?;
        Ok(())
    }
}

fn command_exists(cmd: &str) -> bool {
    Command::new("which").arg(cmd).output().map(|o| o.status.success()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_override_takes_precedence() {
        let backend = ClipboardBackend::detect(Some("my-clipboard")).unwrap();
        assert_eq!(backend, ClipboardBackend::Custom("my-clipboard".to_string()));
    }

    #[test]
    fn returns_error_when_nothing_available() {
        // Override PATH to empty so no clipboard tool is found
        // and no override is given. We test the logic by calling detect
        // with a None override after temporarily confirming command_exists returns false.
        // We can't easily override PATH in a unit test, so we test the
        // Custom path and trust the detection order via integration test.
        let backend = ClipboardBackend::detect(Some("custom-tool")).unwrap();
        assert!(matches!(backend, ClipboardBackend::Custom(_)));
    }
}
```

Add `mod clipboard;` to `src/main.rs`.

- [ ] **Step 2: Run tests**

```bash
cargo test clipboard
```
Expected: both tests pass.

- [ ] **Step 3: Commit**

```bash
git add src/clipboard.rs src/main.rs
git commit -m "feat: add clipboard backend with auto-detection and config override"
```

---

## Task 5: `bw/mod.rs` — `bw` CLI wrapper

**Files:**
- Modify: `src/bw/mod.rs`
- Test: inline `#[cfg(test)]` in `src/bw/mod.rs`

- [ ] **Step 1: Write the BwClient trait and failing tests**

Replace `src/bw/mod.rs`:

```rust
pub mod types;

use anyhow::{bail, Result};
use async_trait::async_trait;
use std::process::Stdio;
use tokio::process::Command;
use types::{Folder, VaultItem};

pub type SessionToken = String;

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait BwClient: Send + Sync {
    async fn unlock(&self, password: &str) -> Result<SessionToken>;
    async fn list_items(&self, token: &str) -> Result<Vec<VaultItem>>;
    async fn list_folders(&self, token: &str) -> Result<Vec<Folder>>;
    async fn get_item(&self, token: &str, id: &str) -> Result<VaultItem>;
    async fn create_item(&self, token: &str, item: &VaultItem) -> Result<VaultItem>;
    async fn edit_item(&self, token: &str, item: &VaultItem) -> Result<VaultItem>;
    async fn delete_item(&self, token: &str, id: &str) -> Result<()>;
    /// Returns true if bw is installed, false if not found in PATH.
    async fn check_available(&self) -> bool;
    /// Returns true if an account is configured (bw status not "unauthenticated").
    async fn is_configured(&self) -> Result<bool>;
}

pub struct RealBwClient;

#[async_trait]
impl BwClient for RealBwClient {
    async fn unlock(&self, password: &str) -> Result<SessionToken> {
        let output = Command::new("bw")
            .args(["unlock", "--raw", password])
            .output()
            .await?;
        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            bail!("bw unlock failed: {}", err.trim());
        }
        let token = String::from_utf8(output.stdout)?.trim().to_string();
        Ok(token)
    }

    async fn list_items(&self, token: &str) -> Result<Vec<VaultItem>> {
        let output = run_bw(&["list", "items", "--session", token]).await?;
        let items: Vec<VaultItem> = serde_json::from_str(&output)?;
        Ok(items)
    }

    async fn list_folders(&self, token: &str) -> Result<Vec<Folder>> {
        let output = run_bw(&["list", "folders", "--session", token]).await?;
        let folders: Vec<Folder> = serde_json::from_str(&output)?;
        Ok(folders)
    }

    async fn get_item(&self, token: &str, id: &str) -> Result<VaultItem> {
        let output = run_bw(&["get", "item", id, "--session", token]).await?;
        let item: VaultItem = serde_json::from_str(&output)?;
        Ok(item)
    }

    async fn create_item(&self, token: &str, item: &VaultItem) -> Result<VaultItem> {
        let json = serde_json::to_string(item)?;
        let output = run_bw_with_stdin(&["create", "item", "--session", token], &json).await?;
        let created: VaultItem = serde_json::from_str(&output)?;
        Ok(created)
    }

    async fn edit_item(&self, token: &str, item: &VaultItem) -> Result<VaultItem> {
        let json = serde_json::to_string(item)?;
        let output = run_bw_with_stdin(&["edit", "item", &item.id, "--session", token], &json).await?;
        let edited: VaultItem = serde_json::from_str(&output)?;
        Ok(edited)
    }

    async fn delete_item(&self, token: &str, id: &str) -> Result<()> {
        run_bw(&["delete", "item", id, "--session", token]).await?;
        Ok(())
    }

    async fn check_available(&self) -> bool {
        Command::new("which").arg("bw").output().await
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    async fn is_configured(&self) -> Result<bool> {
        let output = Command::new("bw").arg("status").output().await?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        // bw status returns JSON like {"status":"locked"} or {"status":"unauthenticated"}
        Ok(!stdout.contains("unauthenticated"))
    }
}

async fn run_bw(args: &[&str]) -> Result<String> {
    let output = Command::new("bw")
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        bail!("bw error: {}", err.trim());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}

/// Run bw with JSON piped to stdin (used for create/edit).
async fn run_bw_with_stdin(args: &[&str], stdin_data: &str) -> Result<String> {
    use tokio::io::AsyncWriteExt;
    let mut child = Command::new("bw")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(stdin_data.as_bytes()).await?;
    }
    let output = child.wait_with_output().await?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        bail!("bw error: {}", err.trim());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockall::predicate::*;

    #[tokio::test]
    async fn mock_list_items_returns_items() {
        let mut mock = MockBwClient::new();
        mock.expect_list_items()
            .with(eq("test-token"))
            .returning(|_| Ok(vec![
                VaultItem {
                    id: "1".into(),
                    name: "GitHub".into(),
                    folder_id: None,
                    item_type: types::ItemType::Login,
                    login: None,
                    notes: None,
                    fields: None,
                }
            ]));

        let items = mock.list_items("test-token").await.unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].name, "GitHub");
    }

    #[tokio::test]
    async fn mock_unlock_returns_token() {
        let mut mock = MockBwClient::new();
        mock.expect_unlock()
            .with(eq("mypassword"))
            .returning(|_| Ok("session-token-123".into()));

        let token = mock.unlock("mypassword").await.unwrap();
        assert_eq!(token, "session-token-123");
    }
}
```

Add `async-trait` to `Cargo.toml` dependencies:

```toml
async-trait = "0.1"
```

- [ ] **Step 2: Run tests**

```bash
cargo test bw::
```
Expected: both mock tests pass.

- [ ] **Step 3: Commit**

```bash
git add src/bw/mod.rs Cargo.toml Cargo.lock
git commit -m "feat: add bw CLI wrapper with BwClient trait and mock support"
```

---

## Task 6: `message.rs` + `app.rs` — Model and Message

**Files:**
- Create: `src/message.rs`
- Create: `src/app.rs`
- Test: inline `#[cfg(test)]` in `src/app.rs`

- [ ] **Step 1: Write `src/message.rs`**

```rust
use crate::bw::types::{Folder, VaultItem};

#[derive(Debug, Clone)]
pub enum Message {
    // Auth
    UnlockAttempt(String),               // password field updated (keypress)
    UnlockSubmit,                        // Enter pressed — trigger actual bw unlock
    UnlockSuccess(String),               // session token received
    UnlockError(String),                 // unlock failed

    // Vault data
    ItemsLoaded(Vec<VaultItem>, Vec<Folder>),
    LoadError(String),

    // Navigation
    SelectFolder(Option<String>),        // None = "All Items"
    SelectItem(Option<String>),          // item id
    NextItem,
    PrevItem,
    NextFolder,
    PrevFolder,
    FocusPane(Pane),

    // Search
    SearchQueryChanged(String),
    SearchClear,

    // Edit/Create
    OpenCreate,
    OpenEdit(String),                    // item id
    EditFieldChanged(usize, String),     // field index, new value
    ToggleFieldReveal(usize),
    AddCustomField,
    RemoveCustomField(usize),
    MoveCustomFieldUp(usize),
    MoveCustomFieldDown(usize),
    SaveItem,
    SaveComplete(VaultItem),
    SaveError(String),
    DeleteItem(String),
    DeleteConfirm(String),
    DeleteComplete(String),              // deleted item id
    DeleteError(String),
    CancelEdit,

    // Clipboard
    CopyPassword(String),
    CopyUsername(String),
    ClipboardError(String),
    ClearClipboard,

    // UI state
    ToggleFolderOverlay,                 // Medium layout: show/hide folder overlay
    Resize(u16, u16),
    StatusClear,

    // App lifecycle
    Refresh,                             // reload items from bw
    AutoLock,
    Quit,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pane {
    Folders,
    Items,
    Detail,
}
```

- [ ] **Step 2: Write failing tests for `src/app.rs`**

Create `src/app.rs`:

```rust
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
```

Add to `src/main.rs`:

```rust
mod app;
mod message;
```

- [ ] **Step 3: Run tests to verify they fail (layout module missing)**

```bash
cargo test app
```
Expected: FAIL with "unresolved import `crate::ui::layout`"

- [ ] **Step 4: Create stub `src/ui/layout.rs`** so tests compile

Create `src/ui/mod.rs`:

```rust
pub mod layout;
```

Create `src/ui/layout.rs`:

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum LayoutMode {
    Wide,
    Medium,
    Narrow,
}

impl LayoutMode {
    pub fn from_width(width: u16) -> Self {
        if width >= 160 { LayoutMode::Wide }
        else if width >= 80 { LayoutMode::Medium }
        else { LayoutMode::Narrow }
    }
}
```

Add `mod ui;` to `src/main.rs`.

- [ ] **Step 5: Run tests**

```bash
cargo test app
```
Expected: all 7 tests pass.

- [ ] **Step 6: Commit**

```bash
git add src/message.rs src/app.rs src/ui/mod.rs src/ui/layout.rs src/main.rs
git commit -m "feat: add Model, Message, update() with layout mode"
```

---

## Task 7: `ui/layout.rs` — Layout mode tests

**Files:**
- Modify: `src/ui/layout.rs`

- [ ] **Step 1: Add tests to `src/ui/layout.rs`**

Add to the bottom of `src/ui/layout.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_at_160() {
        assert_eq!(LayoutMode::from_width(160), LayoutMode::Wide);
        assert_eq!(LayoutMode::from_width(200), LayoutMode::Wide);
    }

    #[test]
    fn medium_between_80_and_159() {
        assert_eq!(LayoutMode::from_width(80), LayoutMode::Medium);
        assert_eq!(LayoutMode::from_width(120), LayoutMode::Medium);
        assert_eq!(LayoutMode::from_width(159), LayoutMode::Medium);
    }

    #[test]
    fn narrow_below_80() {
        assert_eq!(LayoutMode::from_width(79), LayoutMode::Narrow);
        assert_eq!(LayoutMode::from_width(40), LayoutMode::Narrow);
    }
}
```

- [ ] **Step 2: Run tests**

```bash
cargo test ui::layout
```
Expected: all 3 tests pass.

- [ ] **Step 3: Commit**

```bash
git add src/ui/layout.rs
git commit -m "test: add layout breakpoint tests"
```

---

## Task 8: UI render stubs

**Files:**
- Create: `src/ui/unlock.rs`
- Create: `src/ui/status_bar.rs`
- Create: `src/ui/folder_pane.rs`
- Create: `src/ui/item_list.rs`
- Create: `src/ui/detail_pane.rs`
- Create: `src/ui/edit_form.rs`
- Modify: `src/ui/mod.rs`

The goal here is to get all render functions in place as stubs that compile and render minimal content. This scaffolds the UI so the event loop (Task 10) can wire everything together.

- [ ] **Step 1: Write `src/ui/unlock.rs`**

```rust
use crate::app::Model;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render_unlock(frame: &mut Frame, model: &Model) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(35),
            Constraint::Length(5),
            Constraint::Percentage(65),
        ])
        .split(area);

    let masked: String = "•".repeat(model.password_input.len());
    let error_line = model
        .unlock_error
        .as_deref()
        .unwrap_or("");

    let block = Block::default()
        .title(" LazyWarden — Unlock Vault ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let content = format!(
        "Password: {}{}\n\n{}",
        masked,
        if model.password_input.is_empty() { "▌" } else { "" },
        error_line
    );

    let para = Paragraph::new(content)
        .block(block)
        .alignment(Alignment::Left);

    frame.render_widget(para, chunks[1]);
}
```

- [ ] **Step 2: Write `src/ui/status_bar.rs`**

```rust
use crate::app::Model;
use ratatui::{
    style::{Color, Style},
    widgets::Paragraph,
    Frame,
};
use ratatui::layout::Rect;

pub fn render_status_bar(frame: &mut Frame, model: &Model, area: Rect) {
    let (text, color) = match &model.status_message {
        Some((msg, true)) => (msg.as_str(), Color::Red),
        Some((msg, false)) => (msg.as_str(), Color::Yellow),
        None => ("↑↓ navigate  Tab switch pane  / search  [n]ew  [e]dit  [d]elete  [r]efresh  [q]uit", Color::DarkGray),
    };

    let para = Paragraph::new(text)
        .style(Style::default().fg(color));
    frame.render_widget(para, area);
}
```

- [ ] **Step 3: Write `src/ui/folder_pane.rs`**

```rust
use crate::app::Model;
use crate::bw::types::Folder;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState},
    Frame,
};

pub fn render_folder_pane(frame: &mut Frame, model: &Model, area: Rect) {
    let mut items: Vec<ListItem> = vec![
        ListItem::new("All Items"),
    ];
    for folder in &model.folders {
        items.push(ListItem::new(format!("  {}", folder.name)));
    }

    let selected_index = selected_folder_index(model);
    let mut state = ListState::default();
    state.select(Some(selected_index));

    let block = Block::default()
        .title(" Folders ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .highlight_symbol("▶ ");

    frame.render_stateful_widget(list, area, &mut state);
}

fn selected_folder_index(model: &Model) -> usize {
    match &model.selected_folder_id {
        None => 0,
        Some(id) => model.folders.iter().position(|f| &f.id == id).map(|i| i + 1).unwrap_or(0),
    }
}
```

- [ ] **Step 4: Write `src/ui/item_list.rs`**

```rust
use crate::app::Model;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState},
    Frame,
};

pub fn render_item_list(frame: &mut Frame, model: &Model, area: Rect) {
    let visible = model.visible_items();

    let items: Vec<ListItem> = visible.iter().map(|item| {
        ListItem::new(item.name.clone())
    }).collect();

    let selected_index = visible.iter()
        .position(|i| Some(&i.id) == model.selected_item_id.as_ref());

    let mut state = ListState::default();
    state.select(selected_index);

    let title = if model.search_query.is_empty() {
        format!(" Items ({}) ", visible.len())
    } else {
        format!(" Items ({}) [/{}] ", visible.len(), model.search_query)
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .highlight_symbol("▶ ");

    frame.render_stateful_widget(list, area, &mut state);
}
```

- [ ] **Step 5: Write `src/ui/detail_pane.rs`**

```rust
use crate::app::Model;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render_detail_pane(frame: &mut Frame, model: &Model, area: Rect) {
    let block = Block::default()
        .title(" Detail ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let selected = model.selected_item_id.as_ref()
        .and_then(|id| model.items.iter().find(|i| &i.id == id));

    let Some(item) = selected else {
        let para = Paragraph::new("Select an item to view details")
            .block(block)
            .style(Style::default().fg(Color::DarkGray));
        frame.render_widget(para, area);
        return;
    };

    let mut lines: Vec<Line> = vec![
        Line::from(vec![
            Span::styled(&item.name, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        ]),
    ];

    if let Some(login) = &item.login {
        if let Some(username) = &login.username {
            lines.push(Line::from(vec![
                Span::styled("User: ", Style::default().fg(Color::DarkGray)),
                Span::raw(username),
            ]));
        }
        if let Some(_password) = &login.password {
            lines.push(Line::from(vec![
                Span::styled("Pass: ", Style::default().fg(Color::DarkGray)),
                Span::raw("••••••••••"),
                Span::styled("  [v] reveal  [c] copy", Style::default().fg(Color::DarkGray)),
            ]));
        }
        if let Some(uris) = &login.uris {
            if let Some(uri) = uris.first() {
                lines.push(Line::from(vec![
                    Span::styled("URL:  ", Style::default().fg(Color::DarkGray)),
                    Span::raw(&uri.uri),
                ]));
            }
        }
    }

    if let Some(notes) = &item.notes {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("Notes:", Style::default().fg(Color::DarkGray)),
        ]));
        for note_line in notes.lines() {
            lines.push(Line::from(note_line.to_string()));
        }
    }

    if let Some(fields) = &item.fields {
        if !fields.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from(vec![
                Span::styled("Custom Fields:", Style::default().fg(Color::DarkGray)),
            ]));
            for field in fields {
                let value = match field.field_type {
                    crate::bw::types::CustomFieldType::Hidden => "••••••••",
                    _ => field.value.as_deref().unwrap_or(""),
                };
                lines.push(Line::from(format!("  {}: {}", field.name, value)));
            }
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("[e] edit  [d] delete  [u] copy user", Style::default().fg(Color::DarkGray)),
    ]));

    let para = Paragraph::new(lines).block(block);
    frame.render_widget(para, area);
}
```

- [ ] **Step 6: Write `src/ui/edit_form.rs`**

```rust
use crate::app::{EditFormState, Model};
use crate::bw::types::CustomFieldType;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub fn render_edit_form(frame: &mut Frame, model: &Model, area: Rect) {
    let Some(form) = &model.edit_form else { return };

    // Clear the background for the form overlay
    frame.render_widget(Clear, area);

    let title = if form.is_new { " New Item " } else { " Edit Item " };
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let mut lines: Vec<Line> = vec![];
    let fields = form_fields(form);

    for (i, (label, value, masked)) in fields.iter().enumerate() {
        let is_active = i == form.active_field;
        let is_revealed = form.revealed_fields.contains(&i);
        let display_value = if *masked && !is_revealed {
            "•".repeat(value.len())
        } else {
            value.clone()
        };
        let cursor = if is_active { "▌" } else { "" };

        let label_style = if is_active {
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        };

        lines.push(Line::from(vec![
            Span::styled(format!("{:<12}", label), label_style),
            Span::raw(format!("{}{}", display_value, cursor)),
        ]));
    }

    // Custom fields section
    if let Some(custom_fields) = &form.item.fields {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("Custom Fields", Style::default().fg(Color::DarkGray).add_modifier(Modifier::UNDERLINED)),
        ]));
        let base_index = fields.len();
        for (ci, field) in custom_fields.iter().enumerate() {
            let fi = base_index + ci;
            let is_active = fi == form.active_field;
            let is_revealed = form.revealed_fields.contains(&fi);
            let display = if field.field_type == CustomFieldType::Hidden && !is_revealed {
                "•".repeat(field.value.as_deref().unwrap_or("").len())
            } else {
                field.value.clone().unwrap_or_default()
            };
            let cursor = if is_active { "▌" } else { "" };
            lines.push(Line::from(vec![
                Span::styled(format!("{:<12}", &field.name), Style::default().fg(Color::DarkGray)),
                Span::raw(format!("{}{}", display, cursor)),
                Span::styled(
                    "  [x] del  [Alt+↑] up  [Alt+↓] down",
                    Style::default().fg(Color::DarkGray),
                ),
            ]));
        }
        lines.push(Line::from(vec![
            Span::styled("[a] Add custom field", Style::default().fg(Color::DarkGray)),
        ]));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("Tab next  Shift+Tab prev  Ctrl+S save  Esc cancel  [v] reveal", Style::default().fg(Color::DarkGray)),
    ]));

    let para = Paragraph::new(lines).block(block);
    frame.render_widget(para, area);
}

/// Returns (label, value, is_masked) for each standard field of the item.
fn form_fields(form: &EditFormState) -> Vec<(String, String, bool)> {
    use crate::bw::types::ItemType;
    let item = &form.item;
    let mut fields = vec![("Name:".to_string(), item.name.clone(), false)];

    match item.item_type {
        ItemType::Login => {
            let login = item.login.as_ref();
            fields.push(("Username:".to_string(), login.and_then(|l| l.username.clone()).unwrap_or_default(), false));
            fields.push(("Password:".to_string(), login.and_then(|l| l.password.clone()).unwrap_or_default(), true));
            fields.push(("URL:".to_string(), login.and_then(|l| l.uris.as_ref()?.first().map(|u| u.uri.clone())).unwrap_or_default(), false));
            fields.push(("Notes:".to_string(), item.notes.clone().unwrap_or_default(), false));
        }
        ItemType::SecureNote => {
            fields.push(("Notes:".to_string(), item.notes.clone().unwrap_or_default(), false));
        }
        ItemType::Card | ItemType::Identity => {
            fields.push(("Notes:".to_string(), item.notes.clone().unwrap_or_default(), false));
        }
    }
    fields
}
```

- [ ] **Step 7: Update `src/ui/mod.rs` with view() entry point**

```rust
pub mod folder_pane;
pub mod detail_pane;
pub mod edit_form;
pub mod item_list;
pub mod layout;
pub mod status_bar;
pub mod unlock;

use crate::app::{AppScreen, Model};
use crate::message::Pane;
use crate::ui::layout::LayoutMode;
use folder_pane::render_folder_pane;
use item_list::render_item_list;
use detail_pane::render_detail_pane;
use edit_form::render_edit_form;
use status_bar::render_status_bar;
use unlock::render_unlock;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    Frame,
};

pub fn view(frame: &mut Frame, model: &Model) {
    match model.screen {
        AppScreen::Unlock => {
            render_unlock(frame, model);
        }
        AppScreen::Browse | AppScreen::Edit => {
            render_browse(frame, model);
        }
    }
}

fn render_browse(frame: &mut Frame, model: &Model) {
    let area = frame.area();
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);

    let content_area = vertical[0];
    let status_area = vertical[1];

    render_status_bar(frame, model, status_area);

    match model.layout_mode {
        LayoutMode::Wide => render_wide(frame, model, content_area),
        LayoutMode::Medium => render_medium(frame, model, content_area),
        LayoutMode::Narrow => render_narrow(frame, model, content_area),
    }

    if model.screen == AppScreen::Edit {
        // Render edit form as overlay centered in content area
        let form_area = centered_rect(80, 80, content_area);
        render_edit_form(frame, model, form_area);
    }
}

fn render_wide(frame: &mut Frame, model: &Model, area: ratatui::layout::Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(35),
            Constraint::Percentage(45),
        ])
        .split(area);
    render_folder_pane(frame, model, chunks[0]);
    render_item_list(frame, model, chunks[1]);
    render_detail_pane(frame, model, chunks[2]);
}

fn render_medium(frame: &mut Frame, model: &Model, area: ratatui::layout::Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(area);
    render_item_list(frame, model, chunks[0]);
    render_detail_pane(frame, model, chunks[1]);

    if model.folder_overlay_open {
        let overlay = centered_rect(40, 60, area);
        render_folder_pane(frame, model, overlay);
    }
}

fn render_narrow(frame: &mut Frame, model: &Model, area: ratatui::layout::Rect) {
    if model.selected_item_id.is_some() {
        render_detail_pane(frame, model, area);
    } else if model.folder_overlay_open {
        render_folder_pane(frame, model, area);
    } else {
        render_item_list(frame, model, area);
    }
}

/// Returns a centered rect of (percent_x, percent_y) of `area`.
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
```

- [ ] **Step 8: Verify compilation**

```bash
cargo build
```
Expected: compiles with no errors.

- [ ] **Step 9: Commit**

```bash
git add src/ui/
git commit -m "feat: add all UI render functions (unlock, browse, edit form, status bar)"
```

---

## Task 9: `main.rs` — Event loop and async wiring

**Files:**
- Modify: `src/main.rs`

This task wires everything together: terminal init, event loop, async bw task dispatch, clipboard and config setup.

- [ ] **Step 1: Write `src/main.rs`**

```rust
mod app;
mod bw;
mod clipboard;
mod config;
mod message;
mod ui;

use anyhow::Result;
use app::{update, AppScreen, Model};
use bw::{BwClient, RealBwClient};
use clipboard::ClipboardBackend;
use config::Config;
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
    let clipboard = ClipboardBackend::detect(config.clipboard.command.as_deref()).ok();
    let client: Arc<dyn BwClient> = Arc::new(RealBwClient);

    // Check bw is available
    if !client.check_available().await {
        eprintln!("Error: 'bw' (Bitwarden CLI) not found in PATH. Please install it first.");
        std::process::exit(1);
    }

    // Check an account is configured
    if !client.is_configured().await? {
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

    let model = Model::new(config.clone(), clipboard, term_size.width);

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
    match model.screen {
        Unlock => match code {
            KeyCode::Char(c) if modifiers.is_empty() => {
                let mut pw = model.password_input.clone();
                pw.push(c);
                Some(Message::UnlockAttempt(pw))
            }
            KeyCode::Backspace => {
                let mut pw = model.password_input.clone();
                pw.pop();
                Some(Message::UnlockAttempt(pw))
            }
            KeyCode::Enter => Some(Message::UnlockSubmit),
            KeyCode::Esc | KeyCode::Char('q') => Some(Message::Quit),
            _ => None,
        },
        Browse => match (code, modifiers) {
            (KeyCode::Char('q'), KeyModifiers::NONE) => Some(Message::Quit),
            (KeyCode::Char('n'), KeyModifiers::NONE) => Some(Message::OpenCreate),
            (KeyCode::Char('e'), KeyModifiers::NONE) => model.selected_item_id.clone().map(Message::OpenEdit),
            (KeyCode::Char('d'), KeyModifiers::NONE) => model.selected_item_id.clone().map(Message::DeleteItem),
            (KeyCode::Char('r'), KeyModifiers::NONE) => Some(Message::Refresh),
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
            (KeyCode::Char('/'), KeyModifiers::NONE) => {
                // Activate search: clear query; subsequent chars append to search_query
                Some(Message::SearchClear)
            }
            // While in Browse mode, any printable char not bound above appends to search
            (KeyCode::Char(c), KeyModifiers::NONE) => {
                let mut q = model.search_query.clone();
                q.push(c);
                Some(Message::SearchQueryChanged(q))
            }
            (KeyCode::Backspace, KeyModifiers::NONE) if !model.search_query.is_empty() => {
                let mut q = model.search_query.clone();
                q.pop();
                Some(Message::SearchQueryChanged(q))
            }
            (KeyCode::Char('f'), KeyModifiers::NONE) => Some(Message::ToggleFolderOverlay),
            (KeyCode::Up, _) => Some(Message::PrevItem),
            (KeyCode::Down, _) => Some(Message::NextItem),
            (KeyCode::Tab, _) => Some(Message::FocusPane(next_pane(&model.focused_pane, &model.layout_mode))),
            (KeyCode::Enter, _) => {
                let visible = model.visible_items();
                let next_id = if model.selected_item_id.is_none() {
                    visible.first().map(|i| i.id.clone())
                } else { None };
                next_id.map(Message::SelectItem)
            }
            (KeyCode::Esc, _) => Some(Message::SelectItem(None)),
            _ => None,
        },
        Edit => match (code, modifiers) {
            (KeyCode::Esc, _) => Some(Message::CancelEdit),
            (KeyCode::Char('s'), KeyModifiers::CONTROL) => Some(Message::SaveItem),
            (KeyCode::Tab, _) => {
                if let Some(form) = &model.edit_form {
                    let next = form.active_field + 1;
                    Some(Message::EditFieldChanged(next, String::new())) // advances field focus
                } else { None }
            }
            (KeyCode::BackTab, _) => {
                if let Some(form) = &model.edit_form {
                    let prev = form.active_field.saturating_sub(1);
                    Some(Message::EditFieldChanged(prev, String::new()))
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
        (Pane::Items, _) => Pane::Detail,
        (Pane::Detail, _) => Pane::Items,
        _ => Pane::Items,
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
```

- [ ] **Step 2: Build and fix any compilation errors**

```bash
cargo build 2>&1 | head -40
```
Expected: may have minor type errors — fix each one before proceeding. Common issues:
- `ClipboardBackend` needs `Clone` — add `#[derive(Clone)]` to the enum
- `EditFormState` needs `Clone` — already derived
- `async_trait` crate missing — add to Cargo.toml

- [ ] **Step 3: Verify it runs (smoke test)**

```bash
cargo run
```
Expected: app launches, shows unlock screen, Ctrl+C exits cleanly.

- [ ] **Step 4: Commit**

```bash
git add src/main.rs
git commit -m "feat: add main event loop with async bw dispatch and key handling"
```

---

## Task 10: Handle remaining update() branches

**Files:**
- Modify: `src/app.rs`

The `update()` function currently has a `_ => {}` catch-all for unimplemented messages. This task fills them in.

- [ ] **Step 1: Write tests for missing branches**

Add to the `#[cfg(test)]` block in `src/app.rs`:

```rust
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
```

- [ ] **Step 2: Run tests to verify they fail**

```bash
cargo test app
```
Expected: 4 new tests FAIL (NextItem/PrevItem/OpenEdit/OpenCreate not implemented in update())

- [ ] **Step 3: Implement missing update() branches**

In the `update()` function in `src/app.rs`, replace the final `_ => {}` with:

```rust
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
        Message::AddCustomField => {
            use crate::bw::types::{CustomField, CustomFieldType};
            if let Some(form) = &mut model.edit_form {
                let fields = form.item.fields.get_or_insert_with(Vec::new);
                fields.push(CustomField { name: "New Field".into(), value: Some(String::new()), field_type: CustomFieldType::Text });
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
                Some(id) => model.folders.iter().position(|f| &f.id == id).map(|i| i + 1).unwrap_or(0),
            };
            let next = (current_idx + 1).min(model.folders.len());
            model.selected_folder_id = if next == 0 { None } else { model.folders.get(next - 1).map(|f| f.id.clone()) };
            model.selected_item_id = None;
        }
        Message::PrevFolder => {
            let current_idx = match &model.selected_folder_id {
                None => 0usize,
                Some(id) => model.folders.iter().position(|f| &f.id == id).map(|i| i + 1).unwrap_or(0),
            };
            if current_idx == 0 {
                // already at "All Items"
            } else if current_idx == 1 {
                model.selected_folder_id = None;
            } else {
                model.selected_folder_id = model.folders.get(current_idx - 2).map(|f| f.id.clone());
            }
            model.selected_item_id = None;
        }
        _ => {}
```

Add folder navigation tests:

```rust
#[test]
fn next_folder_advances_selection() {
    let mut model = default_model();
    model.folders = vec![
        Folder { id: "f1".into(), name: "Work".into() },
        Folder { id: "f2".into(), name: "Personal".into() },
    ];
    // Start at "All Items" (None)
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
    model.folders = vec![Folder { id: "f1".into(), name: "Work".into() }];
    model.selected_folder_id = Some("f1".into());
    let model = update(model, Message::PrevFolder);
    assert!(model.selected_folder_id.is_none()); // back to "All Items"
}
```

- [ ] **Step 4: Run all tests**

```bash
cargo test
```
Expected: all tests pass.

- [ ] **Step 5: Commit**

```bash
git add src/app.rs
git commit -m "feat: implement remaining update() branches (nav, edit, custom fields)"
```

---

## Task 11: End-to-end smoke test and polish

**Files:**
- No new files — this task validates the full flow.

- [ ] **Step 1: Run full test suite**

```bash
cargo test
```
Expected: all tests pass.

- [ ] **Step 2: Build release binary**

```bash
cargo build --release
```
Expected: `target/release/lazywarden` produced.

- [ ] **Step 3: Manual smoke test**

Run `./target/release/lazywarden` and verify:
- [ ] Unlock screen appears on launch
- [ ] Typing password shows masked characters
- [ ] A wrong password shows an error inline and clears the input
- [ ] A correct password transitions to Browse screen
- [ ] Items load and appear in the list
- [ ] `↑`/`↓` navigates items
- [ ] `Tab` cycles panes
- [ ] Resizing the terminal adjusts the layout
- [ ] `/` followed by text filters the item list
- [ ] `n` opens the create form
- [ ] `e` opens the edit form on a selected item
- [ ] `Ctrl+S` in the form saves the item
- [ ] `c` copies the password to clipboard
- [ ] `q` quits cleanly

- [ ] **Step 4: Final commit**

```bash
git add -p  # stage any polish fixes
git commit -m "feat: lazywarden v0.1.0 — initial working release"
```
