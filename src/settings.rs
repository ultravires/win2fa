use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use slint::language::ColorScheme;
use std::fs;

const SETTINGS_PATH: &str = "settings.json";

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemeSetting {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Language {
    #[default]
    ZhCn,
    ZhTw,
    En,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct AppSettings {
    #[serde(default)]
    pub theme: ThemeSetting,
    #[serde(default)]
    pub language: Language,
}

impl ThemeSetting {
    pub fn to_color_scheme(self) -> ColorScheme {
        match self {
            ThemeSetting::System => ColorScheme::Unknown,
            ThemeSetting::Light => ColorScheme::Light,
            ThemeSetting::Dark => ColorScheme::Dark,
        }
    }

    pub fn from_color_scheme(cs: ColorScheme) -> Self {
        match cs {
            ColorScheme::Light => ThemeSetting::Light,
            ColorScheme::Dark => ThemeSetting::Dark,
            ColorScheme::Unknown => ThemeSetting::System,
            _ => ThemeSetting::System,
        }
    }
}

impl AppSettings {
    pub fn load() -> Self {
        if fs::metadata(SETTINGS_PATH).is_err() {
            return Self::default();
        }
        let raw = match fs::read_to_string(SETTINGS_PATH) {
            Ok(s) => s,
            Err(_) => return Self::default(),
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save(&self) -> Result<()> {
        let json = serde_json::to_string_pretty(self).context("Failed to serialize settings")?;
        fs::write(SETTINGS_PATH, json).context("Failed to write settings.json")?;
        Ok(())
    }
}
