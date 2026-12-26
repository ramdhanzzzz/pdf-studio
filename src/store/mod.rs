// Persistensi lokal F5: konfigurasi, riwayat, dan favorit.
//
// Aturan:
// - semua JSON berada di `%APPDATA%\PDF Studio\` (fallback ke `%TEMP%\PDF Studio\` bila APPDATA tidak ada);
// - schema punya nomor versi, field baru bersifat additive;
// - tidak ada konten PDF yang disimpan;
// - penulisan dilakukan via file `.tmp` lalu rename/replace atomik;
// - file corrupt tidak dihapus; di-rename ke `.corrupt-<timestamp>.json` bila aman;
// - riwayat dibatasi 100 record; timestamp RFC3339 dari chrono;
// - fallback default bila file gagal dibaca.

pub mod config;
pub mod export;
pub mod favorites;
pub mod history;
pub mod io;
pub mod manager;
mod permission_test;
mod restart_test;
pub mod storage;

pub use manager::{ReadIssue, StoreManager, StoreStatus};

pub use config::{AfterDone, AppConfig, ThemePreference};
pub use favorites::{FavoriteTool, FavoritesStore};
pub use history::{HistoryRecord, HistoryStatus, HistoryStore};

use std::path::{Path, PathBuf};

pub const SCHEMA_VERSION: u32 = 1;
pub const APP_DIR_NAME: &str = "PDF Studio";

/// Folder penyimpanan aplikasi; fallback ke TEMP bila APPDATA tidak tersedia.
pub fn app_dir() -> PathBuf {
    if let Some(base) = std::env::var_os("APPDATA") {
        return PathBuf::from(base).join(APP_DIR_NAME);
    }
    if let Some(base) = std::env::var_os("TEMP") {
        return PathBuf::from(base).join(APP_DIR_NAME);
    }
    std::env::temp_dir().join(APP_DIR_NAME)
}

pub fn ensure_app_dir() -> Result<PathBuf, String> {
    let d = app_dir();
    std::fs::create_dir_all(&d)
        .map_err(|e| format!("Gagal membuat folder konfigurasi '{}': {e}", d.display()))?;
    Ok(d)
}

pub fn config_path() -> Result<PathBuf, String> {
    Ok(app_dir().join("config.json"))
}
pub fn history_path() -> Result<PathBuf, String> {
    Ok(app_dir().join("history.json"))
}
pub fn favorites_path() -> Result<PathBuf, String> {
    Ok(app_dir().join("favorites.json"))
}

/// Nama file fallback untuk JSON yang rusak: tidak menghapus berkas lama.
pub fn corrupt_backup_path(path: &Path) -> PathBuf {
    let ts = chrono::Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("data.json");
    path.with_file_name(format!("{name}.corrupt-{ts}"))
}
