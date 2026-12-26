//! Test `permission/I/O` yang tidak bergantung pada hak Windows administrator.
//! Jika directory dibuat sebagai file, semua read pada path itu menghasilkan I/O error
//! dan load_json tidak boleh menghapus/menimpa apa pun.

#[cfg(test)]
mod tests {
    use super::super::io::{load_json, LoadKind};
    use super::super::{AppConfig, HistoryStore};

    fn tmp(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!(
            "pdfstudio_permission_{}_{}",
            std::process::id(),
            tag
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn read_error_from_directory_is_not_mistaken_for_missing_or_corrupt() {
        let d = tmp("dir");
        // path adalah directory; read() menghasilkan error bukan NotFound
        let r = load_json::<AppConfig>(&d);
        assert_eq!(r.kind, LoadKind::ReadError);
        assert!(r.warning.unwrap().contains("Gagal membaca"));
        assert!(
            d.is_dir(),
            "fallback tidak boleh menghapus atau mengganti path yang gagal dibaca"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn read_error_does_not_backup_or_delete_existing_data() {
        let d = tmp("path_as_file");
        let bad = d.join("history.json");
        std::fs::write(&bad, b"data lama yang tidak boleh ditimpa").unwrap();
        // buang akses via directory? Windows: kita tidak bisa menjamin ACL, jadi gunakan
        // IsADirectory untuk menguji pemisahan I/O secara deterministik.
        let r = load_json::<HistoryStore>(&d); // d adalah directory -> read error
        assert_eq!(r.kind, LoadKind::ReadError);
        assert_eq!(
            std::fs::read(&bad).unwrap(),
            b"data lama yang tidak boleh ditimpa"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(windows)]
    fn current_user() -> String {
        let user = std::env::var("USERNAME").unwrap_or_default();
        match std::env::var("USERDOMAIN") {
            Ok(domain) if !domain.is_empty() => format!("{domain}\\{user}"),
            _ => user,
        }
    }

    #[cfg(windows)]
    fn icacls(args: &[&str]) -> bool {
        match std::process::Command::new("icacls").args(args).output() {
            Ok(o) => o.status.success(),
            Err(_) => false,
        }
    }

    /// Menjaga agar ACL selalu dipulihkan walaupun tes gagal di tengah jalan.
    #[cfg(windows)]
    struct AclGuard {
        path: std::path::PathBuf,
        user: String,
    }

    #[cfg(windows)]
    impl Drop for AclGuard {
        fn drop(&mut self) {
            let p = self.path.display().to_string();
            let _ = icacls(&[&p, "/remove:d", &self.user]);
        }
    }

    #[cfg(windows)]
    #[test]
    fn acl_denied_read_is_read_error_and_never_overwritten_by_default() {
        use super::super::{ReadIssue, StoreManager};
        use std::path::Path;

        let d = tmp("acl_read");
        let f = d.join("config.json");
        let original =
            br#"{"schema_version":1,"theme":"Dark","default_export_folder":"C:\\hasil"}"#;
        std::fs::write(&f, original).unwrap();
        let user = current_user();
        let fs_path = f.display().to_string();
        if !icacls(&[&fs_path, "/deny", &format!("{user}:(R)")]) {
            let _ = std::fs::remove_dir_all(&d);
            return; // icacls tidak tersedia di lingkungan ini
        }
        let _guard = AclGuard {
            path: f.clone(),
            user: user.clone(),
        };
        // Benar-benar tidak bisa dibaca (bukan hanya NotFound).
        assert!(std::fs::read(&f).is_err());

        let mut m = StoreManager::load_from(d.clone());
        assert_eq!(m.status.config, ReadIssue::ReadError);
        assert!(m
            .status
            .warning
            .as_deref()
            .unwrap_or("")
            .contains("Gagal membaca"));
        // Fallback in-memory untuk sesi ini, tetapi file lama tidak boleh ditimpa.
        assert_eq!(m.config.theme, super::super::ThemePreference::System);
        assert_eq!(m.config.default_export_folder, None);
        let err = m
            .set_theme(super::super::ThemePreference::Light)
            .unwrap_err();
        assert!(err.contains("permission/I/O"), "{err}");
        let err2 = m
            .set_default_export_folder(Some(Path::new("C:\\baru")))
            .unwrap_err();
        assert!(err2.contains("permission/I/O"), "{err2}");
        // Tidak ada file sementara/backup yang ditinggalkan.
        let names: Vec<String> = std::fs::read_dir(&d)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec!["config.json".to_string()], "{names:?}");

        drop(_guard);
        assert_eq!(std::fs::read(&f).unwrap(), original);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(windows)]
    #[test]
    fn acl_denied_write_reports_error_and_keeps_original_file() {
        use super::super::{ReadIssue, StoreManager};

        let d = tmp("acl_write");
        let f = d.join("config.json");
        let original = br#"{"schema_version":1,"theme":"dark"}"#;
        std::fs::write(&f, original).unwrap();
        let user = current_user();
        let dir_path = d.display().to_string();
        if !icacls(&[&dir_path, "/deny", &format!("{user}:(W)")]) {
            let _ = std::fs::remove_dir_all(&d);
            return;
        }
        let _guard = AclGuard {
            path: d.clone(),
            user: user.clone(),
        };
        let mut m = StoreManager::load_from(d.clone());
        assert_eq!(m.status.config, ReadIssue::None);
        assert_eq!(m.config.theme, super::super::ThemePreference::Dark);
        let err = m
            .set_theme(super::super::ThemePreference::Light)
            .unwrap_err();
        assert!(err.contains("Gagal menulis"), "{err}");
        // Gagal tulis tidak boleh merusak file lama.
        let raw = std::fs::read(&f).unwrap();
        assert_eq!(raw, original);
        drop(_guard);
        // Setelah izin dipulihkan, penyimpanan berhasil.
        m.status.config = ReadIssue::None;
        let mut m2 = StoreManager::load_from(d.clone());
        m2.set_theme(super::super::ThemePreference::Light).unwrap();
        let m3 = StoreManager::load_from(d.clone());
        assert_eq!(m3.config.theme, super::super::ThemePreference::Light);
        let _ = std::fs::remove_dir_all(&d);
    }
}
