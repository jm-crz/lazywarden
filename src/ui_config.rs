use anyhow::Result;
use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UiConfig {
    #[serde(default)]
    pub padding: PaddingConfig,
    #[serde(default)]
    pub colors: ColorConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PaddingConfig {
    #[serde(default = "default_pad_top")]
    pub top: u16,
    #[serde(default = "default_pad_right")]
    pub right: u16,
    #[serde(default = "default_pad_bottom")]
    pub bottom: u16,
    #[serde(default = "default_pad_left")]
    pub left: u16,
}

fn default_pad_top() -> u16 { 1 }
fn default_pad_right() -> u16 { 2 }
fn default_pad_bottom() -> u16 { 1 }
fn default_pad_left() -> u16 { 2 }

impl Default for PaddingConfig {
    fn default() -> Self {
        Self { top: default_pad_top(), right: default_pad_right(), bottom: default_pad_bottom(), left: default_pad_left() }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ColorConfig {
    #[serde(default = "default_border_focused")]
    pub border_focused: String,
    #[serde(default = "default_border_unfocused")]
    pub border_unfocused: String,
    #[serde(default = "default_item_name")]
    pub item_name: String,
    #[serde(default = "default_item_selected")]
    pub item_selected: String,
    #[serde(default = "default_label")]
    pub label: String,
    #[serde(default = "default_password")]
    pub password: String,
    #[serde(default = "default_title")]
    pub title: String,
}

fn default_border_focused() -> String { "cyan".to_string() }
fn default_border_unfocused() -> String { "dark_gray".to_string() }
fn default_item_name() -> String { "white".to_string() }
fn default_item_selected() -> String { "cyan".to_string() }
fn default_label() -> String { "dark_gray".to_string() }
fn default_password() -> String { "yellow".to_string() }
fn default_title() -> String { "cyan".to_string() }

impl Default for ColorConfig {
    fn default() -> Self {
        Self {
            border_focused: default_border_focused(),
            border_unfocused: default_border_unfocused(),
            item_name: default_item_name(),
            item_selected: default_item_selected(),
            label: default_label(),
            password: default_password(),
            title: default_title(),
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self { padding: PaddingConfig::default(), colors: ColorConfig::default() }
    }
}

impl UiConfig {
    pub fn load() -> Result<Self> {
        let path = ui_config_path();
        if !path.exists() {
            return Ok(UiConfig::default());
        }
        let content = std::fs::read_to_string(&path)?;
        let config: UiConfig = toml::from_str(&content)?;
        Ok(config)
    }
}

pub fn ui_config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("lazywarden")
        .join("ui.conf")
}

impl ColorConfig {
    pub fn border_focused_color(&self) -> Color { parse_color(&self.border_focused) }
    pub fn border_unfocused_color(&self) -> Color { parse_color(&self.border_unfocused) }
    pub fn item_name_color(&self) -> Color { parse_color(&self.item_name) }
    pub fn item_selected_color(&self) -> Color { parse_color(&self.item_selected) }
    pub fn label_color(&self) -> Color { parse_color(&self.label) }
    pub fn password_color(&self) -> Color { parse_color(&self.password) }
    pub fn title_color(&self) -> Color { parse_color(&self.title) }
}

pub fn parse_color(s: &str) -> Color {
    match s.to_lowercase().as_str() {
        "black" => Color::Black,
        "red" => Color::Red,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "blue" => Color::Blue,
        "magenta" => Color::Magenta,
        "cyan" => Color::Cyan,
        "white" => Color::White,
        "dark_gray" | "darkgray" | "dark_grey" | "darkgrey" => Color::DarkGray,
        "gray" | "grey" => Color::Gray,
        "light_red" | "lightred" => Color::LightRed,
        "light_green" | "lightgreen" => Color::LightGreen,
        "light_yellow" | "lightyellow" => Color::LightYellow,
        "light_blue" | "lightblue" => Color::LightBlue,
        "light_magenta" | "lightmagenta" => Color::LightMagenta,
        "light_cyan" | "lightcyan" => Color::LightCyan,
        s if s.starts_with('#') && s.len() == 7 => {
            let r = u8::from_str_radix(&s[1..3], 16).unwrap_or(255);
            let g = u8::from_str_radix(&s[3..5], 16).unwrap_or(255);
            let b = u8::from_str_radix(&s[5..7], 16).unwrap_or(255);
            Color::Rgb(r, g, b)
        }
        _ => Color::Reset,
    }
}
