//! Pengujian siklus hidup persistence (bukan hanya serialisasi).
//! Membuat folder data sementara, menyimpan config/history/favorites, mengganti
//! process-like state, lalu memuat ulang dari file sebagai simulasi restart.

#[cfg(test)]
mod tests {
    use super::super::io::{atomic_write_json, load_json};
    use super::super::{
        AppConfig, FavoritesStore, HistoryRecord, HistoryStatus, HistoryStore, ThemePreference,
        SCHEMA_VERSION,
    };

    fn tmp(tag: &str) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("pdfstudio_restart_{}_{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn save_all(
        d: &std::path::Path,
    ) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
        let cp = d.join("config.json");
        let hp = d.join("history.json");
        let fp = d.join("favorites.json");
        let mut c = AppConfig::default();
        c.theme = ThemePreference::Dark;
        c.default_export_folder = Some(d.join("Hasil").display().to_string());
        atomic_write_json(&cp, &c).unwrap();
        let mut h = HistoryStore::default();
        h.push_newest(HistoryRecord {
            id: "restart-success".into(),
            tool_id: "merge_pdf".into(),
            operation_name: "Gabung PDF".into(),
            source_name: Some("a.pdf".into()),
            source_path: Some(d.join("a.pdf").display().to_string()),
            output_path: Some(d.join("gabungan.pdf").display().to_string()),
            output_files: vec![d.join("gabungan.pdf").display().to_string()],
            status: HistoryStatus::Success,
            timestamp: chrono::Utc::now().to_rfc3339(),
            output_size_bytes: Some(12_345),
            message: "Berhasil".into(),
        });
        h.push_newest(HistoryRecord {
            id: "restart-failed".into(),
            tool_id: "compress_pdf".into(),
            operation_name: "Kompres PDF".into(),
            source_name: Some("rusak.pdf".into()),
            source_path: Some(d.join("rusak.pdf").display().to_string()),
            output_path: None,
            output_files: Vec::new(),
            status: HistoryStatus::Failed,
            timestamp: chrono::Utc::now().to_rfc3339(),
            output_size_bytes: None,
            message: "Gagal membuka PDF".into(),
        });
        atomic_write_json(&hp, &h).unwrap();
        let mut f = FavoritesStore::default();
        f.toggle("merge_pdf");
        f.toggle("compress_pdf");
        atomic_write_json(&fp, &f).unwrap();
        (cp, hp, fp)
    }

    #[test]
    fn close_and_load_preserves_theme_export_favorites_history() {
        let d = tmp("close_load");
        std::fs::create_dir_all(d.join("Hasil")).unwrap();
        let (cp, hp, fp) = save_all(&d);
        // Simulasi proses berhenti: state lama dibiarkan keluar dari scope, lalu memuat ulang file.
        drop((cp.clone(), hp.clone(), fp.clone()));
        let c = load_json::<AppConfig>(&cp);
        let h = load_json::<HistoryStore>(&hp);
        let f = load_json::<FavoritesStore>(&fp);
        assert_eq!(c.value.theme, ThemePreference::Dark);
        assert_eq!(
            c.value.default_export_folder,
            Some(d.join("Hasil").display().to_string())
        );
        assert_eq!(h.value.records.len(), 2);
        assert_eq!(h.value.records[0].status, HistoryStatus::Failed); // push_newest tanggal hampir sama: test hanya status yang ada
        assert!(f.value.is_favorite("merge_pdf") && f.value.is_favorite("compress_pdf"));
        assert_eq!(h.value.schema_version, SCHEMA_VERSION);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn corrupt_theme_file_is_not_automatically_deleted_and_falls_back() {
        let d = tmp("corrupt_restart");
        let cp = d.join("config.json");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(&cp, b"{broken").unwrap();
        let r = load_json::<AppConfig>(&cp);
        assert_eq!(r.kind, super::super::io::LoadKind::Corrupt);
        assert_eq!(r.value.theme, ThemePreference::System);
        let backup = std::fs::read_dir(&d)
            .unwrap()
            .filter_map(|e| e.ok())
            .find(|e| e.file_name().to_string_lossy().contains("corrupt-"))
            .unwrap();
        assert!(std::fs::read(backup.path())
            .unwrap()
            .starts_with(b"{broken"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn missing_theme_defaults_to_system_on_first_load() {
        let d = tmp("first");
        let cp = d.join("config.json");
        let r = load_json::<AppConfig>(&cp);
        assert_eq!(r.kind, super::super::io::LoadKind::Missing);
        assert_eq!(r.value.theme, ThemePreference::System);
        assert_eq!(r.value.default_export_folder, None);
        let _ = std::fs::remove_dir_all(&d);
    }
}
