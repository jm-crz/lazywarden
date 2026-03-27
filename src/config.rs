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
