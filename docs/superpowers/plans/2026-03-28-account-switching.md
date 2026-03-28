# Account Switching Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Logout on quit + login screen with email field and Remember Me checkbox, enabling account switching from inside lazywarden.

**Architecture:** On quit, `bw logout` is called unconditionally. On next launch, if `bw status` is `unauthenticated`, the unlock screen renders in Login mode (email + password + checkbox). Checked Remember Me saves the email to `config.toml`; unchecked clears it. After a successful login, the mode switches to Unlock for any subsequent auto-lock cycles.

**Tech Stack:** Rust, ratatui 0.29, crossterm 0.28, tokio 1, serde/toml 0.8, mockall 0.13 (tests)

---

## File Map

| File | Change |
|------|--------|
| `src/bw/mod.rs` | Add `login()` and `logout()` to trait + impl |
| `src/config.rs` | Add `AuthConfig`, add `Config::save()` |
| `src/message.rs` | Add 6 new message variants |
| `src/app.rs` | Add `UnlockMode` enum, 4 new model fields, update() handlers, update `Model::new()` |
| `src/ui/unlock.rs` | Render login mode (email + password + checkbox) |
| `src/main.rs` | Remove hard exit, detect mode at startup, login key handling, `LoginSubmit` side effect, logout on quit |

---

### Task 1: Add `login()` and `logout()` to `BwClient`

**Files:**
- Modify: `src/bw/mod.rs`

- [ ] **Step 1: Write the failing tests**

Add to the `tests` module at the bottom of `src/bw/mod.rs`:

```rust
#[tokio::test]
async fn mock_login_returns_token() {
    let mut mock = MockBwClient::new();
    mock.expect_login()
        .with(eq("user@example.com"), eq("mypassword"))
        .returning(|_, _| Ok("session-token-456".into()));
    let token = mock.login("user@example.com", "mypassword").await.unwrap();
    assert_eq!(token, "session-token-456");
}

#[tokio::test]
async fn mock_logout_succeeds() {
    let mut mock = MockBwClient::new();
    mock.expect_logout()
        .returning(|| Ok(()));
    mock.logout().await.unwrap();
}
```

- [ ] **Step 2: Run tests to confirm they fail**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test mock_login_returns_token mock_logout_succeeds 2>&1 | tail -20
```

Expected: compile error — `login` and `logout` methods not found on `MockBwClient`.

- [ ] **Step 3: Add `login()` and `logout()` to the `BwClient` trait**

In `src/bw/mod.rs`, add to the trait (after `get_status`):

```rust
async fn login(&self, email: &str, password: &str) -> Result<SessionToken>;
async fn logout(&self) -> Result<()>;
```

- [ ] **Step 4: Implement `login()` and `logout()` on `RealBwClient`**

Add after the `get_status` impl block:

```rust
async fn login(&self, email: &str, password: &str) -> Result<SessionToken> {
    let output = Command::new("bw")
        .args(["login", email, password, "--raw"])
        .output()
        .await?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        bail!("bw login failed: {}", err.trim());
    }
    let token = String::from_utf8(output.stdout)?.trim().to_string();
    Ok(token)
}

async fn logout(&self) -> Result<()> {
    let output = Command::new("bw")
        .arg("logout")
        .output()
        .await?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        bail!("bw logout failed: {}", err.trim());
    }
    Ok(())
}
```

- [ ] **Step 5: Run tests to confirm they pass**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test 2>&1 | tail -20
```

Expected: all tests pass including the two new ones.

- [ ] **Step 6: Commit**

```bash
cd /home/jm/Projects/Github/lazywarden && git add src/bw/mod.rs && git commit -m "feat(bw): add login() and logout() to BwClient trait"
```

---

### Task 2: Add `AuthConfig` and `Config::save()` to `config.rs`

**Files:**
- Modify: `src/config.rs`

- [ ] **Step 1: Write the failing tests**

Add to the `tests` module at the bottom of `src/config.rs`:

```rust
#[test]
fn auth_config_serializes_and_deserializes_remembered_email() {
    let config = Config {
        auth: AuthConfig { remembered_email: Some("test@example.com".into()) },
        ..Config::default()
    };
    let toml_str = toml::to_string_pretty(&config).unwrap();
    let reloaded: Config = toml::from_str(&toml_str).unwrap();
    assert_eq!(reloaded.auth.remembered_email.as_deref(), Some("test@example.com"));
}

#[test]
fn auth_config_defaults_to_no_remembered_email() {
    let config: Config = toml::from_str("").unwrap();
    assert!(config.auth.remembered_email.is_none());
}
```

- [ ] **Step 2: Run tests to confirm they fail**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test auth_config 2>&1 | tail -20
```

Expected: compile error — `AuthConfig` not defined.

- [ ] **Step 3: Add `AuthConfig` struct and wire it into `Config`**

Add after the `VaultConfig` block in `src/config.rs`:

```rust
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Default)]
pub struct AuthConfig {
    pub remembered_email: Option<String>,
}
```

Add to the `Config` struct:

```rust
#[serde(default)]
pub auth: AuthConfig,
```

Add to the `Config::default()` impl:

```rust
auth: AuthConfig::default(),
```

- [ ] **Step 4: Add `Config::save()`**

Add after the `Config::load()` method:

```rust
pub fn save(&self) -> Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let content = toml::to_string_pretty(self)?;
    std::fs::write(&path, content)?;
    Ok(())
}
```

- [ ] **Step 5: Run tests to confirm they pass**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test 2>&1 | tail -20
```

Expected: all tests pass including the two new ones.

- [ ] **Step 6: Commit**

```bash
cd /home/jm/Projects/Github/lazywarden && git add src/config.rs && git commit -m "feat(config): add AuthConfig with remembered_email and Config::save()"
```

---

### Task 3: Add new message variants to `message.rs`

**Files:**
- Modify: `src/message.rs`

- [ ] **Step 1: Add the new variants to the `Message` enum**

In `src/message.rs`, add after the existing `// Auth` block:

```rust
// Auth (login mode)
LoginEmailChanged(String),     // email field keypress
ToggleRememberMe,              // Space toggles the Remember Me checkbox
LoginSubmit,                   // Enter pressed in login mode
LoginSuccess(String),          // bw login succeeded — carries session token
LoginError(String),            // bw login failed
UnlockFocusField(usize),       // Tab switches between email (0) and password (1)
```

- [ ] **Step 2: Verify it compiles**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo build 2>&1 | tail -20
```

Expected: compiles cleanly (new variants have no consumers yet, so no match exhaustiveness errors).

- [ ] **Step 3: Commit**

```bash
cd /home/jm/Projects/Github/lazywarden && git add src/message.rs && git commit -m "feat(message): add login mode message variants"
```

---

### Task 4: Add `UnlockMode`, new model fields, and `update()` handlers in `app.rs`

**Files:**
- Modify: `src/app.rs`

- [ ] **Step 1: Write the failing tests**

Add to the `tests` module in `src/app.rs`:

```rust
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
```

- [ ] **Step 2: Run tests to confirm they fail**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test login_success_transitions login_error_clears toggle_remember unlock_focus 2>&1 | tail -20
```

Expected: compile errors — `UnlockMode`, `email_input`, `remember_me`, `unlock_active_field` not defined.

- [ ] **Step 3: Add the `UnlockMode` enum**

Add near the top of `src/app.rs`, after `AppScreen`:

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum UnlockMode {
    Unlock,
    Login,
}
```

- [ ] **Step 4: Add new fields to `Model`**

Add to the `Model` struct after `unlock_error`:

```rust
pub unlock_mode: UnlockMode,
pub email_input: String,
pub remember_me: bool,
pub unlock_active_field: usize,  // 0 = email, 1 = password (login mode only)
```

- [ ] **Step 5: Update `Model::new()` to accept and initialize the new fields**

Update the signature:

```rust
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
```

Add to the `Self { ... }` initializer block (after `unlock_error: None`):

```rust
unlock_mode,
email_input: remembered_email,
remember_me,
unlock_active_field: 0,
```

- [ ] **Step 6: Update `default_model()` in tests**

Change the helper at the bottom of `src/app.rs`:

```rust
fn default_model() -> Model {
    Model::new(Config::default(), UiConfig::default(), None, 120, None, None, UnlockMode::Unlock, String::new(), false)
}
```

- [ ] **Step 7: Add `update()` arms for the new messages**

In the `update()` function, add after the `Message::UnlockError` arm:

```rust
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
```

- [ ] **Step 8: Run tests to confirm all pass**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test 2>&1 | tail -20
```

Expected: all tests pass (29 total, 4 new).

- [ ] **Step 9: Commit**

```bash
cd /home/jm/Projects/Github/lazywarden && git add src/app.rs && git commit -m "feat(app): add UnlockMode, login model fields, and update() handlers"
```

---

### Task 5: Update `ui/unlock.rs` to render login mode

**Files:**
- Modify: `src/ui/unlock.rs`

- [ ] **Step 1: Replace the contents of `render_unlock()`**

Replace the entire function in `src/ui/unlock.rs` with:

```rust
use crate::app::{Model, UnlockMode};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Modifier, Style},
    widgets::{Block, Borders, Padding, Paragraph},
    Frame,
};

pub fn render_unlock(frame: &mut Frame, model: &Model) {
    let cfg = &model.ui_config;
    let p = &cfg.padding;
    let area = frame.area();

    let box_height = match model.unlock_mode {
        UnlockMode::Login => 11,
        UnlockMode::Unlock => 9,
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(30),
            Constraint::Length(box_height),
            Constraint::Percentage(70),
        ])
        .split(area);

    let server = model.bw_server.as_deref().unwrap_or("https://bitwarden.com");
    let error_line = model.unlock_error.as_deref().unwrap_or("");

    let content = match model.unlock_mode {
        UnlockMode::Unlock => {
            let email = model.bw_email.as_deref().unwrap_or("—");
            let masked: String = "•".repeat(model.password_input.len());
            let cursor = if model.password_input.is_empty() { "▌" } else { "" };
            format!(
                "Server:   {}\nUser:     {}\nPassword: {}{}\n\n{}",
                server, email, masked, cursor, error_line
            )
        }
        UnlockMode::Login => {
            let email_cursor = if model.unlock_active_field == 0 { "▌" } else { "" };
            let pw_cursor = if model.unlock_active_field == 1 { "▌" } else { "" };
            let masked: String = "•".repeat(model.password_input.len());
            let remember = if model.remember_me { "[x]" } else { "[ ]" };
            format!(
                "Server:   {}\nEmail:    {}{}\nPassword: {}{}\n\n{} Remember Me\n\n{}",
                server, model.email_input, email_cursor, masked, pw_cursor, remember, error_line
            )
        }
    };

    let block = Block::default()
        .title(" LazyWarden ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(cfg.colors.border_focused_color()))
        .title_style(Style::default().fg(cfg.colors.title_color()).add_modifier(Modifier::BOLD))
        .padding(Padding::new(p.left, p.right, p.top, p.bottom));

    let para = Paragraph::new(content)
        .block(block)
        .alignment(Alignment::Left);

    frame.render_widget(para, chunks[1]);
}
```

- [ ] **Step 2: Verify it compiles**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo build 2>&1 | tail -20
```

Expected: clean compile.

- [ ] **Step 3: Run all tests**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test 2>&1 | tail -20
```

Expected: all tests pass.

- [ ] **Step 4: Commit**

```bash
cd /home/jm/Projects/Github/lazywarden && git add src/ui/unlock.rs && git commit -m "feat(ui): render email field and Remember Me checkbox in login mode"
```

---

### Task 6: Update `main.rs` — startup, key handling, side effects, logout on quit

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Update the import line in `main.rs`**

Change:

```rust
use app::{update, AppScreen, Model};
```

To:

```rust
use app::{update, AppScreen, Model, UnlockMode};
```

- [ ] **Step 2: Replace the hard-exit on unauthenticated with mode detection**

In `main()`, replace:

```rust
if bw_status.status == "unauthenticated" {
    eprintln!("Error: No Bitwarden account configured. Run 'bw login' first.");
    std::process::exit(1);
}
```

With:

```rust
let unlock_mode = if bw_status.status == "unauthenticated" {
    UnlockMode::Login
} else {
    UnlockMode::Unlock
};
let remembered_email = config.auth.remembered_email.clone().unwrap_or_default();
let remember_me = config.auth.remembered_email.is_some();
```

- [ ] **Step 3: Update `Model::new()` call in `main()`**

Replace:

```rust
let model = Model::new(config.clone(), ui_config, clipboard, term_size.width, bw_status.user_email, bw_status.server_url);
```

With:

```rust
let model = Model::new(
    config.clone(), ui_config, clipboard, term_size.width,
    bw_status.user_email, bw_status.server_url,
    unlock_mode, remembered_email, remember_me,
);
```

- [ ] **Step 4: Add logout-on-quit after `run_app`**

In `main()`, the `run_app` call currently reads:

```rust
let result = run_app(&mut terminal, model, client, config).await;
```

Change it to keep a reference to client for logout, and add the logout call:

```rust
let result = run_app(&mut terminal, model, Arc::clone(&client), config).await;

// Logout on quit so the next launch always starts with a fresh login prompt
client.logout().await.ok();
```

- [ ] **Step 5: Update `dispatch_side_effect` signature to accept full `Config`**

Change the signature from:

```rust
fn dispatch_side_effect(
    msg: Message,
    model: &Model,
    client: Arc<dyn BwClient>,
    tx: mpsc::UnboundedSender<Message>,
    clear_after_secs: u64,
)
```

To:

```rust
fn dispatch_side_effect(
    msg: Message,
    model: &Model,
    client: Arc<dyn BwClient>,
    tx: mpsc::UnboundedSender<Message>,
    config: Config,
)
```

Inside the function, replace every use of `clear_after_secs` with `config.clipboard.clear_after`.

Update the call site in `run_app`:

```rust
dispatch_side_effect(msg_clone, &model, Arc::clone(&client), tx.clone(), config.clone());
```

(Remove the old `config.clipboard.clear_after` argument.)

- [ ] **Step 6: Add `LoginSubmit` side effect in `dispatch_side_effect`**

Add after the `Message::UnlockSubmit` arm:

```rust
Message::LoginSubmit => {
    let email = model.email_input.clone();
    let pw = model.password_input.clone();
    if email.is_empty() || pw.is_empty() { return; }
    let remember = model.remember_me;
    let mut cfg = config.clone();
    let tx2 = tx.clone();
    tokio::spawn(async move {
        match client.login(&email, &pw).await {
            Ok(token) => {
                if remember {
                    cfg.auth.remembered_email = Some(email.clone());
                } else {
                    cfg.auth.remembered_email = None;
                }
                cfg.save().ok();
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
```

- [ ] **Step 7: Update key handling in `map_key` for the Unlock screen**

Replace the existing `Unlock => match code { ... }` arm with:

```rust
Unlock => match model.unlock_mode {
    UnlockMode::Login => match (code, modifiers) {
        (KeyCode::Esc, _) => Some(Message::Quit),
        (KeyCode::Enter, _) => Some(Message::LoginSubmit),
        (KeyCode::Tab, _) => Some(Message::UnlockFocusField((model.unlock_active_field + 1) % 2)),
        (KeyCode::Char(' '), KeyModifiers::NONE) => Some(Message::ToggleRememberMe),
        (KeyCode::Backspace, _) => {
            if model.unlock_active_field == 0 {
                let mut s = model.email_input.clone();
                s.pop();
                Some(Message::LoginEmailChanged(s))
            } else {
                let mut pw = model.password_input.clone();
                pw.pop();
                Some(Message::UnlockAttempt(pw))
            }
        }
        (KeyCode::Char(c), KeyModifiers::NONE) | (KeyCode::Char(c), KeyModifiers::SHIFT) => {
            if model.unlock_active_field == 0 {
                let mut s = model.email_input.clone();
                s.push(c);
                Some(Message::LoginEmailChanged(s))
            } else {
                let mut pw = model.password_input.clone();
                pw.push(c);
                Some(Message::UnlockAttempt(pw))
            }
        }
        _ => None,
    },
    UnlockMode::Unlock => match code {
        KeyCode::Esc => Some(Message::Quit),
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
```

- [ ] **Step 8: Build and run all tests**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test 2>&1 | tail -30
```

Expected: all tests pass (29 or more).

- [ ] **Step 9: Commit**

```bash
cd /home/jm/Projects/Github/lazywarden && git add src/main.rs && git commit -m "feat(main): login mode startup, key handling, LoginSubmit side effect, logout on quit"
```

---

## Final Verification

- [ ] **Build in release mode**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo build --release 2>&1 | tail -10
```

Expected: clean build, binary at `target/release/lazywarden`.

- [ ] **Run full test suite**

```bash
cd /home/jm/Projects/Github/lazywarden && cargo test 2>&1
```

Expected: all tests pass, no warnings about unused variants.
