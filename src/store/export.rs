use crate::tools::JobSpec;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportMode {
    /// Per-job custom folder (when selected), otherwise app default then source.
    Default,
    Custom,
    Source,
}
impl Default for ExportMode {
    fn default() -> Self {
        Self::Default
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ExportSelection {
    pub mode: ExportMode,
    pub custom_folder: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ExportPlan {
    pub spec: JobSpec,
    pub target_dir: Option<PathBuf>,
}

impl ExportSelection {
    /// Priority: per-export override > Settings default > source directory.
    pub fn resolve(
        &self,
        default_folder: Option<&Path>,
        source_folder: Option<&Path>,
    ) -> Option<PathBuf> {
        match self.mode {
            ExportMode::Custom => self.custom_folder.as_ref().map(PathBuf::from),
            ExportMode::Source => source_folder.map(Path::to_path_buf),
            ExportMode::Default => default_folder
                .map(Path::to_path_buf)
                .or_else(|| source_folder.map(Path::to_path_buf)),
        }
    }

    /// Apply folder selection to any output-producing JobSpec. Output filename/stem is retained.
    /// Return the original spec if it has no output target.
    pub fn apply_to_spec(
        &self,
        spec: JobSpec,
        default_folder: Option<&Path>,
    ) -> Result<ExportPlan, String> {
        let output_folder = spec.output_file().and_then(|p| p.parent());
        let source_folder = spec
            .input_paths()
            .first()
            .and_then(|p| p.parent())
            .or(output_folder);
        let selected = self.resolve(default_folder, source_folder);
        let has_multi_dir = spec.output_dir().is_some();
        let has_single_file = spec.output_file().is_some();
        if !has_multi_dir && !has_single_file {
            return Ok(ExportPlan {
                spec,
                target_dir: None,
            });
        }
        let Some(dir) = selected else {
            return Err("Tidak dapat menentukan folder keluaran: pilih folder atau pastikan file sumber memiliki lokasi.".into());
        };
        validate_output_dir(&dir)?;
        let spec = if has_multi_dir {
            spec.with_output_dir(dir.clone())
        } else {
            let old = spec
                .output_file()
                .expect("single output path")
                .to_path_buf();
            let name = old
                .file_name()
                .ok_or_else(|| format!("Nama file keluaran tidak valid: {}", old.display()))?
                .to_os_string();
            spec.with_output_file(dir.join(name))
        };
        Ok(ExportPlan {
            spec,
            target_dir: Some(dir),
        })
    }
}

/// Validasi folder tanpa diam-diam beralih ke tujuan lain. Probe kecil dibuat lalu dihapus.
pub fn validate_output_dir(dir: &Path) -> Result<(), String> {
    if !dir.is_dir() {
        return Err(format!("Folder keluaran tidak tersedia: {}", dir.display()));
    }
    let probe = dir.join(format!(".pdfstudio-write-test-{}", std::process::id()));
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
    {
        Ok(f) => {
            drop(f);
            let _ = std::fs::remove_file(probe);
            Ok(())
        }
        Err(e) => Err(format!(
            "Folder keluaran tidak dapat ditulisi '{}': {e}",
            dir.display()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf_ops::SplitMode;

    fn dirs(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
        let d =
            std::env::temp_dir().join(format!("pdfstudio_export_{}_{}", std::process::id(), tag));
        let def = d.join("default");
        let src = d.join("source");
        let custom = d.join("custom");
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&def).unwrap();
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&custom).unwrap();
        (def, src, custom)
    }

    #[test]
    fn priority_default_override_source_and_source_mode() {
        let (def, src, custom) = dirs("priority");
        let s = JobSpec::Compress {
            input: src.join("in.pdf"),
            out: src.join("in_kompres.pdf"),
        };
        let default = ExportSelection::default()
            .apply_to_spec(s.clone(), Some(&def))
            .unwrap();
        assert_eq!(default.target_dir.as_deref(), Some(def.as_path()));
        assert_eq!(
            default.spec.output_file(),
            Some(def.join("in_kompres.pdf").as_path())
        );
        let custom_sel = ExportSelection {
            mode: ExportMode::Custom,
            custom_folder: Some(custom.display().to_string()),
        };
        assert_eq!(
            custom_sel
                .apply_to_spec(s.clone(), Some(&def))
                .unwrap()
                .target_dir,
            Some(custom.clone())
        );
        let source_sel = ExportSelection {
            mode: ExportMode::Source,
            custom_folder: None,
        };
        assert_eq!(
            source_sel
                .apply_to_spec(s.clone(), Some(&def))
                .unwrap()
                .target_dir,
            Some(src.clone())
        );
        // default absent -> source
        assert_eq!(
            ExportSelection::default()
                .apply_to_spec(s, None)
                .unwrap()
                .target_dir,
            Some(src.clone())
        );
        let _ = std::fs::remove_dir_all(def.parent().unwrap());
    }

    #[test]
    fn multi_output_and_outputless_specs() {
        let (def, src, _) = dirs("multi");
        let split = JobSpec::Split {
            input: src.join("in.pdf"),
            dir: src.clone(),
            mode: SplitMode::EachPage,
        };
        let p = ExportSelection::default()
            .apply_to_spec(split, Some(&def))
            .unwrap();
        assert_eq!(p.spec.output_dir(), Some(def.as_path()));
        assert_eq!(p.target_dir, Some(def.clone()));
        let val = JobSpec::Validate {
            input: src.join("in.pdf"),
        };
        assert_eq!(
            ExportSelection::default()
                .apply_to_spec(val, Some(&def))
                .unwrap()
                .target_dir,
            None
        );
        let _ = std::fs::remove_dir_all(def.parent().unwrap());
    }

    #[test]
    fn invalid_or_unwritable_destination_fails_without_fallback() {
        let (_def, src, _) = dirs("invalid");
        let input = src.join("in.pdf");
        let spec = JobSpec::Compress {
            input,
            out: src.join("x.pdf"),
        };
        let missing = src.join("missing");
        let sel = ExportSelection {
            mode: ExportMode::Custom,
            custom_folder: Some(missing.display().to_string()),
        };
        assert!(sel
            .apply_to_spec(spec.clone(), None)
            .unwrap_err()
            .contains("tidak tersedia"));
        // directory-as-file yields a deterministic write-permission error
        let file = src.join("not_a_folder");
        std::fs::write(&file, b"x").unwrap();
        let sel = ExportSelection {
            mode: ExportMode::Custom,
            custom_folder: Some(file.display().to_string()),
        };
        assert!(sel
            .apply_to_spec(spec, None)
            .unwrap_err()
            .contains("tidak tersedia"));
        let _ = std::fs::remove_dir_all(src.parent().unwrap());
    }
}
