// StoreManager = pemisah baca/tulis persistence dari UI thread.
//
// Aturan:
// - GET: file kecil dibaca sekali saat App/Shell dibuat (tidak berat);
// - SAVE: panggilan JSON dilakukan sinkron hanya di operasi kecil; untuk hasil job
//   UI boleh memanggil save_* langsung atau melalui thread runner berikutnya. F5 tidak
//   menyimpan isi PDF, jadi file JSON hanya beberapa KB–ratus KB.
// - Corrupt: backup `.corrupt-*`, lalu fallback default untuk sesi ini.
// - Permission/I/O: tetap fallback in-memory, tetapi status read_failed mencegah write otomatis.
use super::config::{AppConfig, ThemePreference};
use super::favorites::FavoritesStore;
use super::history::{HistoryRecord, HistoryStatus, HistoryStore};
use super::io::{atomic_write_json, load_json, LoadKind};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadIssue {
    None,
    Missing,
    Corrupt,
    ReadError,
}

#[derive(Clone, Debug)]
pub struct StoreStatus {
    pub config: ReadIssue,
    pub history: ReadIssue,
    pub favorites: ReadIssue,
    pub warning: Option<String>,
}

impl Default for StoreStatus {
    fn default() -> Self {
        Self {
            config: ReadIssue::None,
            history: ReadIssue::None,
            favorites: ReadIssue::None,
            warning: None,
        }
    }
}

pub struct StoreManager {
    pub config: AppConfig,
    pub history: HistoryStore,
    pub favorites: FavoritesStore,
    pub status: StoreStatus,
    pub dir: PathBuf,
}

impl StoreManager {
    pub fn load() -> Self {
        let dir = super::ensure_app_dir().unwrap_or_else(|_| super::app_dir());
        Self::load_from(dir)
    }

    /// Muat store dari folder tertentu (dipakai tes terisolasi; tidak menyentuh `%APPDATA%`).
    pub fn load_from(dir: PathBuf) -> Self {
        let cp = dir.join("config.json");
        let hp = dir.join("history.json");
        let fp = dir.join("favorites.json");

        let cr = load_json::<AppConfig>(&cp);
        let hr = load_json::<HistoryStore>(&hp);
        let fr = load_json::<FavoritesStore>(&fp);

        let mut config = cr.value;
        config.normalize();
        let mut history = hr.value;
        history.normalize();
        let mut favorites = fr.value;
        favorites.normalize();

        let ci = match cr.kind {
            LoadKind::Missing => ReadIssue::Missing,
            LoadKind::Loaded => ReadIssue::None,
            LoadKind::Corrupt => ReadIssue::Corrupt,
            LoadKind::ReadError => ReadIssue::ReadError,
        };
        let hi = match hr.kind {
            LoadKind::Missing => ReadIssue::Missing,
            LoadKind::Loaded => ReadIssue::None,
            LoadKind::Corrupt => ReadIssue::Corrupt,
            LoadKind::ReadError => ReadIssue::ReadError,
        };
        let fi = match fr.kind {
            LoadKind::Missing => ReadIssue::Missing,
            LoadKind::Loaded => ReadIssue::None,
            LoadKind::Corrupt => ReadIssue::Corrupt,
            LoadKind::ReadError => ReadIssue::ReadError,
        };

        let warning = [cr.warning, hr.warning, fr.warning]
            .into_iter()
            .flatten()
            .next();
        let status = StoreStatus {
            config: ci,
            history: hi,
            favorites: fi,
            warning,
        };
        Self {
            config,
            history,
            favorites,
            status,
            dir,
        }
    }

    pub fn save_config(&mut self) -> Result<(), String> {
        // Permission/I/O read failure tidak boleh ditimpa otomatis oleh save.
        if self.status.config == ReadIssue::ReadError {
            return Err("Konfigurasi tidak bisa dibaca karena permission/I/O; data lama tidak ditimpa otomatis.".into());
        }
        self.config.normalize();
        let p = self.dir.join("config.json");
        atomic_write_json(&p, &self.config).map(|_| ())
    }

    pub fn save_history(&mut self) -> Result<(), String> {
        if self.status.history == ReadIssue::ReadError {
            return Err("Riwayat tidak bisa dibaca karena permission/I/O; data lama tidak ditimpa otomatis.".into());
        }
        self.history.normalize();
        let p = self.dir.join("history.json");
        atomic_write_json(&p, &self.history).map(|_| ())
    }

    pub fn save_favorites(&mut self) -> Result<(), String> {
        if self.status.favorites == ReadIssue::ReadError {
            return Err("Favorit tidak bisa dibaca karena permission/I/O; data lama tidak ditimpa otomatis.".into());
        }
        self.favorites.normalize();
        let p = self.dir.join("favorites.json");
        atomic_write_json(&p, &self.favorites).map(|_| ())
    }

    pub fn set_theme(&mut self, theme: ThemePreference) -> Result<(), String> {
        self.config.theme = theme;
        self.save_config()
    }

    pub fn set_default_export_folder(
        &mut self,
        folder: Option<&std::path::Path>,
    ) -> Result<(), String> {
        self.config.default_export_folder = folder.map(|p| p.display().to_string());
        self.save_config()
    }

    pub fn toggle_favorite(&mut self, tool_id: &str) -> Result<bool, String> {
        let favorited = self.favorites.toggle(tool_id);
        self.save_favorites()?;
        Ok(favorited)
    }

    pub fn remove_favorite(&mut self, tool_id: &str) -> Result<(), String> {
        self.favorites.remove(tool_id);
        self.save_favorites()
    }

    pub fn add_history(&mut self, record: HistoryRecord) -> Result<(), String> {
        self.history.push_newest(record);
        self.save_history()
    }

    pub fn mark_history_status(
        &mut self,
        id: &str,
        status: HistoryStatus,
        size: Option<u64>,
    ) -> Result<(), String> {
        self.history.set_status_and_size(id, status, size);
        self.save_history()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_issue_separation_is_explicit() {
        assert_ne!(ReadIssue::Missing, ReadIssue::Corrupt);
        assert_ne!(ReadIssue::Corrupt, ReadIssue::ReadError);
        assert_ne!(ReadIssue::Missing, ReadIssue::ReadError);
    }
}
