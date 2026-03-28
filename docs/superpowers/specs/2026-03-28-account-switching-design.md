# Account Switching Design

**Date:** 2026-03-28
**Feature:** Logout-on-quit + login screen with Remember Me

---

## Overview

Currently lazywarden exits with an error if `bw status` is `unauthenticated`, and the unlock screen only supports `bw unlock` (password only). There is no way to switch accounts from inside the app.

**Goal:** When the user quits lazywarden, it automatically runs `bw logout`. On the next launch, the unlock screen detects the unauthenticated state and shows a full login form (email + password + Remember Me checkbox), allowing the user to log in as any account.

**Tradeoff accepted:** Every quit requires a fresh `bw login` on next launch. If Remember Me is checked, the email is pre-filled so only the password needs to be typed.

---

## Architecture

No new screens or modes are introduced. The existing `AppScreen::Unlock` gains awareness of whether the user is authenticated or not, and renders differently based on a new `unlock_mode` field on the Model.

---

## Changes by File

### `config.rs`

Add an `[auth]` section to persist the remembered email across launches:

```toml
[auth]
remembered_email = "user@example.com"
```

- New `AuthConfig { remembered_email: Option<String> }` struct with `#[serde(default)]`
- Add `remembered_email` field to `Config`
- Add `Config::save()` method that writes back to `~/.config/lazywarden/config.toml`

### `bw/mod.rs`

Add two methods to the `BwClient` trait (and `RealBwClient` impl):

- `async fn login(&self, email: &str, password: &str) -> Result<SessionToken>`
  Runs `bw login <email> <password> --raw`. Returns session token on success.
- `async fn logout(&self) -> Result<()>`
  Runs `bw logout`.

Both get mock implementations via `mockall` automatically.

### `message.rs`

New messages:

```rust
// Auth (login mode)
LoginEmailChanged(String),     // email field keypress
ToggleRememberMe,              // Space on checkbox
LoginSubmit,                   // Enter in login mode
LoginSuccess(String),          // session token received (reuses UnlockSuccess flow)
LoginError(String),            // login failed

// Unlock screen field focus
UnlockFocusField(usize),       // 0 = email, 1 = password (login mode only)
```

### `app.rs`

New `UnlockMode` enum:

```rust
pub enum UnlockMode {
    Unlock,  // authenticated, just need password
    Login,   // unauthenticated, need email + password
}
```

New fields on `Model`:

```rust
pub unlock_mode: UnlockMode,
pub email_input: String,          // login mode only
pub remember_me: bool,
pub unlock_active_field: usize,   // 0 = email, 1 = password (login mode)
```

`Model::new()` gains `unlock_mode: UnlockMode` and `remember_me: bool` parameters.

New `update()` arms:

- `LoginEmailChanged(s)` → set `email_input = s`
- `ToggleRememberMe` → toggle `remember_me`
- `LoginSubmit` → no-op in pure update (side effect dispatched)
- `LoginSuccess(token)` → same as `UnlockSuccess`: set token, clear inputs, go to Browse
- `LoginError(e)` → set `unlock_error`, clear password
- `UnlockFocusField(i)` → set `unlock_active_field = i`

### `ui/unlock.rs`

When `model.unlock_mode == UnlockMode::Login`, render three rows instead of two:

```
Server:   https://bitwarden.com
Email:    user@example.com▌        ← cursor when active_field == 0
Password: ••••••••                 ← cursor when active_field == 1

[x] Remember Me

<error line>
```

When `unlock_mode == UnlockMode::Unlock`, render the existing layout (server + email static, password field only). No Remember Me shown since no switching is happening mid-session.

### `main.rs`

**Startup:** Remove the hard exit on `unauthenticated`. Instead:

```rust
let bw_status = client.get_status().await?;
let unlock_mode = if bw_status.status == "unauthenticated" {
    UnlockMode::Login
} else {
    UnlockMode::Unlock
};
let remembered_email = config.auth.remembered_email.clone().unwrap_or_default();
```

**Logout-on-quit:** After `run_app` returns, call `client.logout().await.ok()` before restoring the terminal. This is unconditional — every quit logs out.

**Save remembered email:** In `dispatch_side_effect`, on `LoginSubmit` success path: if `model.remember_me`, save `model.email_input` to `config.auth.remembered_email` and call `config.save()`. If not, clear it.

**Key handling — Unlock screen (Login mode):**

| Key | Action |
|-----|--------|
| `Tab` | `UnlockFocusField((active + 1) % 2)` |
| `Space` | `ToggleRememberMe` |
| `Enter` | `LoginSubmit` |
| `Backspace` | pop from active field (email or password) |
| `Char(c)` | append to active field |
| `Esc` | `Quit` |

**Key handling — Unlock screen (Unlock mode):** unchanged from current behavior.

---

## Error Handling

- `bw login` failure (wrong password, network error) → `LoginError` → shown in error line on unlock screen
- `bw logout` failure on quit → silently ignored (`.ok()`) — not worth blocking quit
- `Config::save()` failure → silently ignored — remembered email is a convenience, not critical

---

## Testing

New unit tests in `app.rs`:
- `login_success_transitions_to_browse` — mirrors existing `unlock_success_transitions_to_browse`
- `login_error_clears_password_keeps_email`
- `toggle_remember_me_flips_flag`
- `unlock_focus_field_updates_active_field`

New unit tests in `config.rs`:
- `saves_and_reloads_remembered_email`
- `save_clears_remembered_email_when_none`

Mock tests in `bw/mod.rs`:
- `mock_login_returns_token`
- `mock_logout_succeeds`
