use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadKind {
    Missing,
    Loaded,
    Corrupt,
    ReadError,
}

#[derive(Clone, Debug)]
pub struct LoadResult<T> {
    pub kind: LoadKind,
    pub value: T,
    pub warning: Option<String>,
}

/// Membaca JSON. File corrupt dipindahkan ke nama `.corrupt-*` agar tidak langsung dihapus.
pub fn load_json<T: DeserializeOwned + Default>(path: &Path) -> LoadResult<T> {
    match fs::read(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => LoadResult {
            kind: LoadKind::Missing,
            value: T::default(),
            warning: None,
        },
        Err(e) => LoadResult {
            kind: LoadKind::ReadError,
            value: T::default(),
            warning: Some(format!("Gagal membaca '{}': {e}", path.display())),
        },
        Ok(bytes) => match serde_json::from_slice::<T>(&bytes) {
            Ok(v) => LoadResult {
                kind: LoadKind::Loaded,
                value: v,
                warning: None,
            },
            Err(e) => {
                let warning = format!(
                    "JSON '{}' corrupt: {e}. File lama dipertahankan sebagai cadangan.",
                    path.display()
                );
                let backup = super::corrupt_backup_path(path);
                if fs::rename(path, &backup).is_err() {
                    // Jika rename gagal, tetap TIDAK menghapus file lama.
                }
                LoadResult {
                    kind: LoadKind::Corrupt,
                    value: T::default(),
                    warning: Some(warning),
                }
            }
        },
    }
}

/// Atomic write: file sementara unik di folder yang sama, flush, sync_all, rename.
/// Windows: jika target ada, rename() tidak selalu menggantikan. Hapus target hanya setelah
/// sementara sudah lengkap; itu masih atomic secara isi tetapi tidak atomic sebagai replace.
pub fn atomic_write_json<T: Serialize>(path: &Path, value: &T) -> Result<PathBuf, String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Gagal membuat folder '{}': {e}", parent.display()))?;
    }
    let data = serde_json::to_vec_pretty(value)
        .map_err(|e| format!("Gagal serialisasi JSON '{}': {e}", path.display()))?;
    let nonce = chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default();
    let tmp = path.with_extension(format!("tmp-{}", nonce));
    fs::write(&tmp, &data)
        .map_err(|e| format!("Gagal menulis file sementara '{}': {e}", tmp.display()))?;
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&tmp)
        .map_err(|e| format!("Gagal membuka file sementara untuk sinkron: {e}"))?;
    file.sync_all()
        .map_err(|e| format!("Gagal sinkron file sementara '{}': {e}", tmp.display()))?;
    drop(file);

    if fs::rename(&tmp, path).is_ok() {
        return Ok(path.to_path_buf());
    }

    // Windows: replace target yang ada secara aman hanya setelah tmp selesai ditulis.
    #[cfg(windows)]
    {
        let bak = path.with_extension(format!("old-{}", nonce));
        if path.exists() {
            fs::rename(path, &bak)
                .map_err(|e| format!("Gagal memindahkan target lama '{}': {e}", path.display()))?;
        }
        match fs::rename(&tmp, path) {
            Ok(_) => {
                let _ = fs::remove_file(&bak);
                Ok(path.to_path_buf())
            }
            Err(e) => {
                // rollback target lama bila perlu
                if bak.exists() && !path.exists() {
                    let _ = fs::rename(&bak, path);
                }
                Err(format!(
                    "Gagal mengganti '{}' secara atomik: {e}",
                    path.display()
                ))
            }
        }
    }
    #[cfg(not(windows))]
    {
        Err(format!(
            "Gagal mengganti '{}' secara atomik",
            path.display()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{AppConfig, FavoritesStore, HistoryStore};

    fn tmp(tag: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("pdfstudio_storeio_{}_{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn missing_load_returns_default() {
        let d = tmp("missing");
        let p = d.join("config.json");
        let r = load_json::<AppConfig>(&p);
        assert_eq!(r.kind, LoadKind::Missing);
        assert_eq!(r.value.schema_version, super::super::SCHEMA_VERSION);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn atomic_write_and_roundtrip_config() {
        let d = tmp("roundtrip");
        let p = d.join("config.json");
        let mut c = AppConfig::default();
        c.theme = super::super::config::ThemePreference::Dark;
        c.default_export_folder = Some(d.join("Hasil").display().to_string());
        atomic_write_json(&p, &c).unwrap();
        let r = load_json::<AppConfig>(&p);
        assert_eq!(r.kind, LoadKind::Loaded);
        assert_eq!(r.value.theme, c.theme);
        assert_eq!(r.value.default_export_folder, c.default_export_folder);
        assert_eq!(
            fs::read_to_string(&p)
                .unwrap()
                .contains("\"schema_version\""),
            true
        );
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn corrupt_json_is_backed_up_not_deleted() {
        let d = tmp("corrupt");
        let p = d.join("history.json");
        fs::write(&p, b"{ definitely not json").unwrap();
        let r = load_json::<HistoryStore>(&p);
        assert_eq!(r.kind, LoadKind::Corrupt);
        assert!(r
            .warning
            .unwrap()
            .contains("dipertahankan sebagai cadangan"));
        assert!(!p.exists());
        let backups: Vec<_> = fs::read_dir(&d)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains("corrupt-"))
            .collect();
        assert_eq!(backups.len(), 1);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn corrupt_favorites_falls_back_and_preserves_backup() {
        let d = tmp("fav_corrupt");
        let p = d.join("favorites.json");
        fs::write(&p, b"[").unwrap();
        let r = load_json::<FavoritesStore>(&p);
        assert_eq!(r.kind, LoadKind::Corrupt);
        assert!(r.value.favorites.is_empty());
        assert!(fs::read_dir(&d).unwrap().count() >= 1);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn atomic_write_overwrites_existing_file_with_new_data() {
        let d = tmp("replace");
        let p = d.join("config.json");
        let mut c = AppConfig::default();
        c.theme = super::super::config::ThemePreference::Light;
        atomic_write_json(&p, &c).unwrap();
        c.theme = super::super::config::ThemePreference::Dark;
        atomic_write_json(&p, &c).unwrap();
        let r = load_json::<AppConfig>(&p);
        assert_eq!(r.value.theme, super::super::config::ThemePreference::Dark);
        let _ = fs::remove_dir_all(&d);
    }
}
