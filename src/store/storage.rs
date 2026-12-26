use crate::store::HistoryStore;

pub const SOFT_QUOTA_BYTES: u64 = 1024 * 1024 * 1024;

/// Hitung ukuran file hasil yang masih benar-benar ada.
/// Sumber kebenaran: `output_files` (file nyata yang dihasilkan job). Untuk record lama tanpa
/// daftar itu, hanya `output_path` yang berupa file tunggal yang dihitung; folder tanpa daftar
/// file tidak dihitung agar file lain di folder tersebut tidak ikut terhitung.
pub fn used_bytes(history: &HistoryStore) -> u64 {
    let mut unique = std::collections::HashSet::new();
    let mut used = 0u64;
    let mut add_file = |p: &std::path::Path| {
        if p.is_file() {
            let key = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
            if unique.insert(key) {
                used = used.saturating_add(std::fs::metadata(p).ok().map(|m| m.len()).unwrap_or(0));
            }
        }
    };
    for r in &history.records {
        if r.status != super::HistoryStatus::Success {
            continue;
        }
        if !r.output_files.is_empty() {
            for f in &r.output_files {
                add_file(std::path::Path::new(f));
            }
        } else if let Some(out) = r.output_path.as_ref() {
            add_file(std::path::Path::new(out));
        }
    }
    used
}

pub fn fraction(history: &HistoryStore) -> f32 {
    (used_bytes(history) as f64 / SOFT_QUOTA_BYTES as f64).clamp(0.0, 1.0) as f32
}

pub fn label(history: &HistoryStore) -> String {
    let u = used_bytes(history);
    if u == 0 {
        "Belum ada file hasil".to_string()
    } else {
        format!("{} / 1 GB", crate::pdf_ops::human_size(u))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::HistoryRecord;

    fn rec(path: &str, status: super::super::HistoryStatus) -> HistoryRecord {
        HistoryRecord {
            id: format!("{}-{}", path, status as u8),
            status,
            output_path: Some(path.to_string()),
            ..Default::default()
        }
    }

    #[test]
    fn missing_output_is_not_counted() {
        let h = HistoryStore {
            records: vec![rec(
                "C:\\tidak-ada-xyz.pdf",
                super::super::HistoryStatus::Success,
            )],
            ..Default::default()
        };
        assert_eq!(used_bytes(&h), 0);
        assert_eq!(label(&h), "Belum ada file hasil");
    }

    #[test]
    fn existing_output_file_is_counted_once_not_by_record_count() {
        let d = std::env::temp_dir().join(format!("pdfstudio_storage_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("hasil.pdf");
        std::fs::write(&f, vec![7u8; 4096]).unwrap();
        let ps = f.display().to_string();
        let h = HistoryStore {
            records: vec![
                rec(&ps, super::super::HistoryStatus::Success),
                rec(&ps, super::super::HistoryStatus::Success),
            ],
            ..Default::default()
        };
        assert_eq!(used_bytes(&h), 4096);
        assert!(fraction(&h) > 0.0);
        assert!(label(&h).contains("/ 1 GB"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn folder_only_counts_files_explicitly_produced_not_unrelated_files() {
        let d = std::env::temp_dir().join(format!("pdfstudio_storage_dir_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let a = d.join("a.jpg");
        let b = d.join("b.jpg");
        std::fs::write(&a, vec![1u8; 100]).unwrap();
        std::fs::write(&b, vec![2u8; 200]).unwrap();
        std::fs::write(d.join("unrelated.bin"), vec![3u8; 9999]).unwrap();
        let mut ok = rec(
            &d.display().to_string(),
            super::super::HistoryStatus::Success,
        );
        ok.output_files = vec![a.display().to_string(), b.display().to_string()];
        let failed = rec(
            &d.display().to_string(),
            super::super::HistoryStatus::Failed,
        );
        let h = HistoryStore {
            records: vec![ok, failed],
            ..Default::default()
        };
        assert_eq!(used_bytes(&h), 300);
        // Record lama yang hanya menyimpan path folder tanpa daftar file tidak menghitung
        // file asing di folder tersebut.
        let legacy = rec(
            &d.display().to_string(),
            super::super::HistoryStatus::Success,
        );
        let h2 = HistoryStore {
            records: vec![legacy],
            ..Default::default()
        };
        assert_eq!(used_bytes(&h2), 0);
        // File yang sudah dihapus tidak dihitung lagi.
        std::fs::remove_file(&a).unwrap();
        let h3 = HistoryStore {
            records: vec![HistoryRecord {
                output_path: Some(d.display().to_string()),
                output_files: vec![a.display().to_string(), b.display().to_string()],
                status: super::super::HistoryStatus::Success,
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(used_bytes(&h3), 200);
        let _ = std::fs::remove_dir_all(&d);
    }
}
