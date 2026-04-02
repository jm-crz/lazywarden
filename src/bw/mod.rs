pub mod types;

pub use types::BwStatusInfo;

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
    /// Returns server URL and user email from bw status.
    async fn get_status(&self) -> Result<BwStatusInfo>;
    async fn login(&self, server: &str, email: &str, password: &str) -> Result<SessionToken>;
    async fn logout(&self) -> Result<()>;
    async fn sync(&self, token: &str) -> Result<()>;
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
            bail!("bw unlock failed: {}", clean_bw_error(&err));
        }
        let token = String::from_utf8(output.stdout)?.trim().to_string();
        Ok(token)
    }

    async fn list_items(&self, token: &str) -> Result<Vec<VaultItem>> {
        let output = run_bw(&["list", "items", "--session", token]).await?;
        let items: Vec<VaultItem> = serde_json::from_str(&output)
            .map_err(|e| anyhow::anyhow!("items parse error: {e} — snippet: {:?}", &output[e.column().saturating_sub(40)..e.column().min(output.len())]))?;
        Ok(items)
    }

    async fn list_folders(&self, token: &str) -> Result<Vec<Folder>> {
        let output = run_bw(&["list", "folders", "--session", token]).await?;
        let folders: Vec<Folder> = serde_json::from_str(&output)
            .map_err(|e| anyhow::anyhow!("folders parse error: {e} — snippet: {:?}", &output[e.column().saturating_sub(40)..e.column().min(output.len())]))?;
        // Filter out the null-id "No Folder" sentinel — we represent that with selected_folder_id: None
        Ok(folders.into_iter().filter(|f| f.id.is_some()).collect())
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
        let info = self.get_status().await?;
        Ok(info.status != "unauthenticated")
    }

    async fn get_status(&self) -> Result<BwStatusInfo> {
        let output = Command::new("bw").arg("status").output().await?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let info: BwStatusInfo = serde_json::from_str(stdout.trim())?;
        Ok(info)
    }

    async fn login(&self, server: &str, email: &str, password: &str) -> Result<SessionToken> {
        // bw login doesn't accept --server; must configure it separately first
        let cfg = Command::new("bw")
            .args(["config", "server", server])
            .output()
            .await?;
        if !cfg.status.success() {
            let err = String::from_utf8_lossy(&cfg.stderr);
            bail!("bw config server failed: {}", clean_bw_error(&err));
        }
        let output = Command::new("bw")
            .args(["login", email, password, "--raw"])
            .output()
            .await?;
        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            bail!("bw login failed: {}", clean_bw_error(&err));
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

    async fn sync(&self, token: &str) -> Result<()> {
        run_bw(&["sync", "--session", token]).await?;
        Ok(())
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

/// Strip Node.js deprecation warnings from bw stderr so the real error is visible.
fn clean_bw_error(stderr: &str) -> String {
    let lines: Vec<&str> = stderr.lines()
        .filter(|l| !l.starts_with("(node:") && !l.trim_start().starts_with("(Use `node"))
        .collect();
    let msg = lines.join(" ").trim().to_string();
    if msg.is_empty() { stderr.trim().to_string() } else { msg }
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

    #[tokio::test]
    async fn mock_login_returns_token() {
        let mut mock = MockBwClient::new();
        mock.expect_login()
            .with(eq("https://bitwarden.com"), eq("user@example.com"), eq("mypassword"))
            .returning(|_, _, _| Ok("session-token-456".into()));
        let token = mock.login("https://bitwarden.com", "user@example.com", "mypassword").await.unwrap();
        assert_eq!(token, "session-token-456");
    }

    #[tokio::test]
    async fn mock_logout_succeeds() {
        let mut mock = MockBwClient::new();
        mock.expect_logout()
            .returning(|| Ok(()));
        mock.logout().await.unwrap();
    }
}
