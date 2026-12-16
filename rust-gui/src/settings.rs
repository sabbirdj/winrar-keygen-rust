use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::platform;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    #[serde(rename = "Username")]
    pub username: String,
    #[serde(rename = "LicenseName")]
    pub license_name: String,
    #[serde(rename = "SelectedEncoding")]
    pub selected_encoding: usize,
    #[serde(rename = "OutputFilePath")]
    pub output_file_path: String,
    #[serde(rename = "ActivateWinRar")]
    pub activate_winrar: bool,
    #[serde(rename = "AutoFillLicenseName")]
    pub auto_fill_license_name: bool,
    #[serde(rename = "BackupExistingKey")]
    pub backup_existing_key: bool,
    #[serde(rename = "IsDarkTheme")]
    pub is_dark_theme: bool,
    #[serde(rename = "ThemeMode")]
    pub theme_mode: String,
    #[serde(rename = "LanguageMode")]
    pub language_mode: String,
    #[serde(rename = "RememberSettings")]
    pub remember_settings: bool,
    #[serde(rename = "CheckForUpdates")]
    pub check_for_updates: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            username: String::new(),
            license_name: "Single PC usage license".to_owned(),
            selected_encoding: 0,
            output_file_path: "rarreg.key".to_owned(),
            activate_winrar: true,
            auto_fill_license_name: true,
            backup_existing_key: true,
            is_dark_theme: false,
            theme_mode: "System".to_owned(),
            language_mode: "System".to_owned(),
            remember_settings: true,
            check_for_updates: true,
        }
    }
}

pub fn normalize_theme_mode(value: &str) -> String {
    match value {
        "Light" => "Light".to_owned(),
        "Dark" => "Dark".to_owned(),
        _ => "System".to_owned(),
    }
}

pub fn normalize_language_mode(value: &str) -> String {
    match value {
        "en-US" => "en-US".to_owned(),
        "zh-CN" => "zh-CN".to_owned(),
        "zh-HK" => "zh-HK".to_owned(),
        _ => "System".to_owned(),
    }
}

impl AppSettings {
    pub fn path() -> PathBuf {
        platform::current_exe_directory().join("winrar-keygen-settings.json")
    }

    pub fn load() -> Self {
        let mut settings = Self::load_raw();
        if !settings.remember_settings {
            return Self {
                remember_settings: false,
                ..Self::default()
            };
        }
        settings.remember_settings = true;
        settings
    }

    pub fn load_raw() -> Self {
        let Ok(text) = std::fs::read_to_string(Self::path()) else {
            return Self::default();
        };
        let text = text.trim_start_matches('\u{feff}');
        let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
            return Self::default();
        };
        let has_theme_mode = value.get("ThemeMode").is_some();
        let Ok(mut settings) = serde_json::from_value::<Self>(value) else {
            return Self::default();
        };

        if !has_theme_mode {
            settings.theme_mode = if settings.is_dark_theme {
                "Dark".to_owned()
            } else {
                "Light".to_owned()
            };
        }
        settings.theme_mode = normalize_theme_mode(&settings.theme_mode);
        settings.language_mode = normalize_language_mode(&settings.language_mode);
        settings
    }

    pub fn reload() -> Self {
        let mut settings = Self::load_raw();
        settings.remember_settings = true;
        settings
    }

    pub fn save(&self) {
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(Self::path(), text);
        }
    }
}
