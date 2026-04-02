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
                if parts.is_empty() {
                    bail!("clipboard.command is empty");
                }
                Command::new(parts[0]).args(&parts[1..]).stdin(std::process::Stdio::piped()).spawn()?
            }
        };
        use std::io::Write;
        let stdin = child.stdin.as_mut().ok_or_else(|| anyhow::anyhow!("failed to open clipboard stdin"))?;
        stdin.write_all(text.as_bytes())?;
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
    fn no_override_returns_error_when_path_empty() {
        // Set PATH to empty so no clipboard tool can be found.
        // detect(None) should return an Err.
        std::env::set_var("PATH", "");
        let result = ClipboardBackend::detect(None);
        // Restore PATH so other tests aren't affected.
        std::env::remove_var("PATH");
        assert!(result.is_err());
    }
}
