// Pemeriksaan sebelum menulis file keluaran: menimpa file lain, atau menimpa file sumber sendiri.
// Backend (save_doc dkk.) tetap menimpa tanpa bertanya; pengecekan ini dilakukan di sisi UI
// SEBELUM job dikirim, sehingga backend tidak diubah.
use crate::tools::JobSpec;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutputCheck {
    /// Aman: tidak ada file yang akan tertimpa (atau tool tidak punya file keluaran tunggal).
    Free,
    /// File keluaran sudah ada dan akan ditimpa.
    WouldOverwrite(PathBuf),
    /// File keluaran sama dengan salah satu file sumber: menulis akan merusak sumber.
    OverwritesInput(PathBuf),
}

fn same_file(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

pub fn check(spec: &JobSpec) -> OutputCheck {
    let Some(out) = spec.output_file() else {
        return OutputCheck::Free;
    };
    if spec.input_paths().iter().any(|i| same_file(i, out)) {
        return OutputCheck::OverwritesInput(out.to_path_buf());
    }
    if out.exists() {
        OutputCheck::WouldOverwrite(out.to_path_buf())
    } else {
        OutputCheck::Free
    }
}

/// `nama.pdf` → `nama (2).pdf`, `nama (3).pdf`, ... (yang pertama belum ada).
pub fn multi_output_paths(spec: &JobSpec) -> Result<Vec<PathBuf>, String> {
    match spec {
        JobSpec::Split { input, dir, mode } => {
            let doc = crate::pdf_ops::load_doc(input)?;
            let total = doc.get_pages().len() as u32;
            let stem = input
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("dokumen");
            let count = match mode {
                crate::pdf_ops::SplitMode::EachPage => total as usize,
                crate::pdf_ops::SplitMode::EveryN(n) => {
                    let n = (*n).max(1);
                    (total as usize).div_ceil(n)
                }
                crate::pdf_ops::SplitMode::Ranges(r) => {
                    r.split(',').filter(|s| !s.trim().is_empty()).count()
                }
            };
            let ranges = matches!(mode, crate::pdf_ops::SplitMode::Ranges(_));
            Ok((1..=count)
                .map(|i| {
                    let suffix = if ranges { "bagian" } else { "hal" };
                    dir.join(format!("{stem}_{suffix}{i}.pdf"))
                })
                .collect())
        }
        JobSpec::PdfToJpg { input, dir, .. } => {
            let doc = crate::pdf_ops::load_doc(input)?;
            let total = doc.get_pages().len();
            let stem = input
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("dokumen");
            Ok((1..=total)
                .map(|i| dir.join(format!("{stem}_hal{i:02}.jpg")))
                .collect())
        }
        _ => Ok(Vec::new()),
    }
}

/// Jalankan operasi multi-output dengan konfirmasi "Timpa": file lama diamankan dulu (rename
/// sementara), job dijalankan, lalu backup dihapus bila sukses. Bila gagal, output baru dibersihkan
/// dan backup dikembalikan sehingga file lama tidak rusak. Dipanggil di worker thread.
pub fn run_with_backups(spec: JobSpec, conflicts: &[PathBuf]) -> Result<String, String> {
    let all = multi_output_paths(&spec)?;
    let mut backups: Vec<(PathBuf, PathBuf)> = Vec::new();
    for (i, old) in conflicts.iter().enumerate() {
        if !old.exists() {
            continue;
        }
        let backup = old.with_file_name(format!(
            ".pdfstudio-backup-{}-{}-{i}",
            std::process::id(),
            chrono::Utc::now().timestamp_millis()
        ));
        if let Err(e) = std::fs::rename(old, &backup) {
            for (src, bak) in backups.iter().rev() {
                let _ = std::fs::rename(bak, src);
            }
            return Err(format!(
                "Tidak bisa mengamankan file lama '{}': {e}",
                old.display()
            ));
        }
        backups.push((old.clone(), backup));
    }
    match crate::tools::run_job(spec) {
        Ok(msg) => {
            for (_, bak) in &backups {
                let _ = std::fs::remove_file(bak);
            }
            Ok(msg)
        }
        Err(e) => {
            for p in &all {
                if !conflicts.contains(p) {
                    let _ = std::fs::remove_file(p);
                }
            }
            for (src, bak) in backups.iter().rev() {
                let _ = std::fs::rename(bak, src);
            }
            Err(e)
        }
    }
}

pub fn check_multi_output(dir: &Path, names: &[String]) -> Vec<PathBuf> {
    names
        .iter()
        .map(|n| dir.join(n))
        .filter(|p| p.exists())
        .collect()
}

pub fn unique_directory(p: &Path) -> PathBuf {
    if !p.exists() {
        return p.to_path_buf();
    }
    let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("hasil");
    let parent = p.parent().unwrap_or_else(|| Path::new("."));
    for i in 2..10_000 {
        let c = parent.join(format!("{name} ({i})"));
        if !c.exists() {
            return c;
        }
    }
    p.to_path_buf()
}

pub fn unique_path(p: &Path) -> PathBuf {
    if !p.exists() {
        return p.to_path_buf();
    }
    let dir = p.parent().map(|d| d.to_path_buf()).unwrap_or_default();
    let stem = p
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("hasil")
        .to_string();
    let ext = p
        .extension()
        .and_then(|s| s.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();
    for n in 2..10_000 {
        let cand = dir.join(format!("{stem} ({n}){ext}"));
        if !cand.exists() {
            return cand;
        }
    }
    p.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("pdfstudio_ow_{}_{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn detects_existing_output_and_same_as_input() {
        let d = tmp("check");
        let a = d.join("a.pdf");
        std::fs::write(&a, b"x").unwrap();
        let out_new = d.join("baru.pdf");
        let free = JobSpec::Compress {
            input: a.clone(),
            out: out_new.clone(),
        };
        assert_eq!(check(&free), OutputCheck::Free);

        std::fs::write(&out_new, b"y").unwrap();
        assert_eq!(check(&free), OutputCheck::WouldOverwrite(out_new.clone()));

        let same = JobSpec::Compress {
            input: a.clone(),
            out: a.clone(),
        };
        assert_eq!(check(&same), OutputCheck::OverwritesInput(a.clone()));

        // folder-keluaran dan tool tanpa file keluaran: tidak dicek
        let split = JobSpec::Split {
            input: a.clone(),
            dir: d.clone(),
            mode: crate::pdf_ops::SplitMode::EachPage,
        };
        assert_eq!(check(&split), OutputCheck::Free);
        assert_eq!(
            check(&JobSpec::Validate { input: a.clone() }),
            OutputCheck::Free
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn same_input_detected_through_different_spelling() {
        let d = tmp("spell");
        let a = d.join("a.pdf");
        std::fs::write(&a, b"x").unwrap();
        let alias = d.join(".").join("a.pdf");
        let s = JobSpec::Compress {
            input: a.clone(),
            out: alias,
        };
        assert!(matches!(check(&s), OutputCheck::OverwritesInput(_)));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn multi_output_lists_each_existing_name_only() {
        let d = tmp("multi");
        std::fs::write(d.join("hal1.jpg"), b"1").unwrap();
        std::fs::write(d.join("hal3.jpg"), b"3").unwrap();
        let conflicts = check_multi_output(
            &d,
            &["hal1.jpg".into(), "hal2.jpg".into(), "hal3.jpg".into()],
        );
        assert_eq!(conflicts, vec![d.join("hal1.jpg"), d.join("hal3.jpg")]);
        let _ = std::fs::remove_dir_all(&d);
    }

    fn real_pdf(d: &Path, name: &str, pages: usize) -> PathBuf {
        let p = d.join(name);
        let pages_txt: Vec<String> = (1..=pages)
            .map(|i| format!("Halaman {i} dari dokumen uji\nIsi baris kedua {i}"))
            .collect();
        crate::create::text_to_pdf(&pages_txt, &p).unwrap();
        p
    }

    #[test]
    fn multi_output_paths_match_backend_and_backend_refuses_unconfirmed_overwrite() {
        let d = tmp("multi_paths");
        let input = real_pdf(&d, "dok.pdf", 3);
        let out = d.join("out");
        std::fs::create_dir_all(&out).unwrap();
        let spec = JobSpec::Split {
            input: input.clone(),
            dir: out.clone(),
            mode: crate::pdf_ops::SplitMode::EachPage,
        };
        let paths = multi_output_paths(&spec).unwrap();
        assert_eq!(
            paths,
            vec![
                out.join("dok_hal1.pdf"),
                out.join("dok_hal2.pdf"),
                out.join("dok_hal3.pdf")
            ]
        );
        // PdfToJpg memakai pola nama yang sama dengan render.rs.
        let jpg = JobSpec::PdfToJpg {
            input: input.clone(),
            dir: out.clone(),
            dpi: 72,
            quality: 80,
            grayscale: false,
        };
        let jpaths = multi_output_paths(&jpg).unwrap();
        assert_eq!(jpaths[0], out.join("dok_hal01.jpg"));
        assert_eq!(jpaths.len(), 3);

        // Backend menolak tanpa konfirmasi dan tidak menulis file apa pun (termasuk yang belum ada).
        std::fs::write(out.join("dok_hal1.pdf"), b"OLD1").unwrap();
        std::fs::write(out.join("dok_hal3.pdf"), b"OLD3").unwrap();
        let input_before = std::fs::read(&input).unwrap();
        let err = crate::tools::run_job(spec.clone()).unwrap_err();
        assert!(err.contains("sudah ada"), "{err}");
        assert_eq!(std::fs::read(out.join("dok_hal1.pdf")).unwrap(), b"OLD1");
        assert_eq!(std::fs::read(out.join("dok_hal3.pdf")).unwrap(), b"OLD3");
        assert!(!out.join("dok_hal2.pdf").exists());
        assert_eq!(std::fs::read(&input).unwrap(), input_before);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn run_with_backups_overwrites_after_confirmation_and_restores_on_failure() {
        let d = tmp("multi_backup");
        let input = real_pdf(&d, "dok.pdf", 3);
        let out = d.join("out");
        std::fs::create_dir_all(&out).unwrap();
        let spec = JobSpec::Split {
            input: input.clone(),
            dir: out.clone(),
            mode: crate::pdf_ops::SplitMode::EachPage,
        };
        let paths = multi_output_paths(&spec).unwrap();
        std::fs::write(&paths[0], b"OLD1").unwrap();
        std::fs::write(&paths[2], b"OLD3").unwrap();
        let conflicts: Vec<PathBuf> = paths.iter().filter(|p| p.exists()).cloned().collect();
        assert_eq!(conflicts.len(), 2);
        crate::overwrite::run_with_backups(spec, &conflicts).unwrap();
        for p in &paths {
            assert!(p.is_file(), "{} harus ada", p.display());
            assert!(std::fs::read(p).unwrap().starts_with(b"%PDF"));
        }
        let leftovers: Vec<_> = std::fs::read_dir(&out)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains("pdfstudio-backup"))
            .collect();
        assert!(leftovers.is_empty(), "backup sementara harus dibersihkan");

        // Gagal di backend setelah backup: file lama dikembalikan, file baru dibersihkan.
        let out2 = d.join("out2");
        std::fs::create_dir_all(&out2).unwrap();
        let failing = JobSpec::Split {
            input: input.clone(),
            dir: out2.clone(),
            mode: crate::pdf_ops::SplitMode::Ranges("99".into()),
        };
        let old = out2.join("dok_bagian1.pdf");
        std::fs::write(&old, b"OLD-BAGIAN").unwrap();
        let err = crate::overwrite::run_with_backups(failing, &[old.clone()]).unwrap_err();
        assert!(!err.is_empty());
        assert_eq!(std::fs::read(&old).unwrap(), b"OLD-BAGIAN");
        let leftovers2: Vec<_> = std::fs::read_dir(&out2)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains("pdfstudio-backup"))
            .collect();
        assert!(leftovers2.is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn unique_path_numbers_without_touching_existing() {
        let d = tmp("uniq");
        let p = d.join("hasil.pdf");
        assert_eq!(unique_path(&p), p); // belum ada
        std::fs::write(&p, b"1").unwrap();
        let p2 = unique_path(&p);
        assert_eq!(p2, d.join("hasil (2).pdf"));
        std::fs::write(&p2, b"2").unwrap();
        assert_eq!(unique_path(&p), d.join("hasil (3).pdf"));
        assert_eq!(std::fs::read(&p).unwrap(), b"1"); // file asli tidak berubah
        let _ = std::fs::remove_dir_all(&d);
    }
}
