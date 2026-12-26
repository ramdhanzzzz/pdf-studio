use super::SCHEMA_VERSION;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    System,
    Light,
    Dark,
}

impl Default for ThemePreference {
    fn default() -> Self {
        ThemePreference::System
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AfterDone {
    Nothing,
    ShowLocation,
    OpenFolder,
}

impl Default for AfterDone {
    fn default() -> Self {
        AfterDone::ShowLocation
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub schema_version: u32,
    pub theme: ThemePreference,
    pub default_export_folder: Option<String>,
    pub confirm_overwrite: bool,
    pub after_done: AfterDone,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            theme: ThemePreference::System,
            default_export_folder: None,
            confirm_overwrite: true,
            after_done: AfterDone::ShowLocation,
        }
    }
}

impl AppConfig {
    pub fn normalize(&mut self) {
        if self.schema_version == 0 {
            self.schema_version = SCHEMA_VERSION;
        }
        // schema yang lebih baru tidak pernah diturunkan menjadi default; data tetap dibaca
        // dengan field yang dikenali dan field tidak dikenal diabaikan oleh serde.
        if self
            .default_export_folder
            .as_deref()
            .is_some_and(|s| s.trim().is_empty())
        {
            self.default_export_folder = None;
        }
    }
}
