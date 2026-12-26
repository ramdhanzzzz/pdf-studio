use crate::jobs::{JobId, JobInfo, JobState};
use crate::tools::{run_job, JobSpec};
use crate::ui::components::{button::UiButton, card::Card};
use crate::ui::theme::Palette;
use eframe::egui::{self, Ui};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::SystemTime;

pub const CONFLICT: &str = "Target berubah sejak pemeriksaan. Periksa kembali sebelum menimpa.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetVersion {
    len: u64,
    modified: SystemTime,
    created: Option<SystemTime>,
    contents: Arc<[u8]>,
}

pub fn target_version(path: &Path) -> Result<Option<TargetVersion>, String> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_file() => Ok(Some(TargetVersion {
            len: m.len(),
            modified: m.modified().map_err(|e| e.to_string())?,
            created: m.created().ok(),
            contents: fs::read(path)
                .map_err(|e| format!("Isi target tidak dapat diperiksa '{}': {e}", path.display()))?
                .into(),
        })),
        Ok(_) => Err(format!("Target bukan file biasa: {}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Target tidak dapat diperiksa: {e}")),
    }
}

fn finish_publication(
    published: Result<(), String>,
    backup: &Path,
    out: &Path,
) -> Result<(), String> {
    if published.is_err() && backup.exists() {
        if let Err(e) = fs::hard_link(backup, out) {
            return Err(format!(
                "{} File lama disimpan di {}: {e}",
                published.unwrap_err(),
                backup.display()
            ));
        }
    }
    let _ = fs::remove_file(backup);
    published
}

/// Publish without replacing a path that appeared while the backend was running.
pub fn run_merge(spec: JobSpec, approved: Option<TargetVersion>) -> Result<String, String> {
    let compression_size = if let JobSpec::Compress { input, .. } = &spec {
        Some(fs::metadata(input).map_err(|e| e.to_string())?.len())
    } else {
        None
    };
    let out = spec.output_file().ok_or("Target keluaran tidak tersedia")?;
    let parent = out.parent().ok_or("Folder keluaran tidak tersedia")?;
    let parent = fs::canonicalize(parent).map_err(|e| format!("Folder keluaran: {e}"))?;
    let out = parent.join(out.file_name().ok_or("Nama keluaran tidak valid")?);
    let spec = spec.with_output_file(out.clone());
    if matches!(
        crate::overwrite::check(&spec),
        crate::overwrite::OutputCheck::OverwritesInput(_)
    ) {
        return Err("File keluaran sama dengan file sumber.".into());
    }
    if target_version(&out)? != approved {
        return Err(CONFLICT.into());
    }

    static NEXT_STAGE: AtomicU64 = AtomicU64::new(0);
    let stage = loop {
        let dir = parent.join(format!(
            ".pdfstudio-output-{}-{}",
            std::process::id(),
            NEXT_STAGE.fetch_add(1, Ordering::Relaxed)
        ));
        match fs::create_dir(&dir) {
            Ok(()) => break dir,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("Folder keluaran tidak dapat ditulisi: {e}")),
        }
    };
    crate::cleanup::register(&stage);
    let mut staged = stage.join("hasil");
    if let Some(extension) = out.extension() {
        staged.set_extension(extension);
    }
    let backup = stage.join("file-lama.pdf");
    let is_merge = matches!(spec, JobSpec::Merge { .. });
    let result = (|| {
        let backend_message = run_job(spec.with_output_file(staged.clone()))?;
        if crate::cleanup::is_shutting_down() {
            return Err("Dibatalkan karena aplikasi ditutup.".into());
        }
        let size = fs::metadata(&staged).map_err(|e| e.to_string())?.len();
        if size == 0 {
            return Err("File keluaran kosong.".into());
        }
        if target_version(&out)? != approved {
            return Err(CONFLICT.into());
        }
        if approved.is_some() {
            fs::rename(&out, &backup)
                .map_err(|e| format!("File lama tidak dapat diamankan: {e}"))?;
        }
        let published = (|| {
            if approved.is_some() && target_version(&backup)? != approved {
                return Err(CONFLICT.into());
            }
            fs::hard_link(&staged, &out).map_err(|e| {
                if e.kind() == std::io::ErrorKind::AlreadyExists {
                    CONFLICT.into()
                } else {
                    format!("File keluaran tidak dapat disimpan: {e}")
                }
            })
        })();
        finish_publication(published, &backup, &out)?;
        if !out.is_file() {
            return Err("File keluaran tidak ditemukan setelah penyimpanan.".into());
        }
        if let Some(before) = compression_size {
            return Ok(format!(
                "Kompresi lossless: {before} byte â†’ {size} byte. {}",
                out.display()
            ));
        }
        if !is_merge {
            return Ok(
                backend_message.replace(&staged.display().to_string(), &out.display().to_string())
            );
        }
        Ok(format!(
            "PDF gabungan disimpan: {} ({})",
            out.display(),
            crate::pdf_ops::human_size(size)
        ))
    })();
    let _ = fs::remove_file(staged);
    let _ = fs::remove_dir(&stage);
    if !stage.exists() {
        crate::cleanup::unregister(&stage);
    }
    result
}

pub enum MergeAction {
    Pick,
    Submit(JobSpec),
    Reveal(PathBuf),
}

#[derive(Default)]
pub struct OptimizeForm {
    input: Option<PathBuf>,
    ranges: String,
    mode: usize,
    chunk: usize,
}

pub fn reserve_split_folder(parent: &Path) -> Result<PathBuf, String> {
    for index in 1.. {
        let folder = parent.join(format!("Pisah PDF {index}"));
        match fs::create_dir(&folder) {
            Ok(()) => return Ok(folder),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("Folder hasil tidak dapat dibuat: {error}")),
        }
    }
    unreachable!()
}

pub struct SplitFolder(pub PathBuf);

impl Drop for SplitFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir(&self.0);
    }
}

pub fn run_split(spec: JobSpec, folder: &SplitFolder) -> Result<String, String> {
    let outputs = crate::overwrite::multi_output_paths(&spec)?;
    if outputs.is_empty() {
        return Err("Tidak ada halaman atau rentang untuk dipisahkan.".into());
    }
    let stage = reserve_split_folder(&folder.0)?;
    crate::cleanup::register(&stage);
    let result = (|| {
        if crate::cleanup::is_shutting_down() {
            return Err("Dibatalkan karena aplikasi ditutup.".into());
        }
        run_job(spec.with_output_dir(stage.clone()))?;
        if crate::cleanup::is_shutting_down() {
            return Err("Dibatalkan karena aplikasi ditutup.".into());
        }
        for path in &outputs {
            let staged = stage.join(path.file_name().ok_or("Nama hasil tidak valid")?);
            crate::pdf_ops::load_doc(&staged)?;
        }
        let mut published = Vec::new();
        for path in &outputs {
            let staged = stage.join(path.file_name().ok_or("Nama hasil tidak valid")?);
            if let Err(error) = fs::hard_link(staged, path) {
                for created in published {
                    let _ = fs::remove_file(created);
                }
                return Err(format!(
                    "Hasil gagal disimpan di {}: {error}",
                    path.display()
                ));
            }
            published.push(path);
        }
        Ok(format!(
            "{} PDF disimpan di {}",
            outputs.len(),
            folder.0.display()
        ))
    })();
    let _ = fs::remove_dir_all(&stage);
    if !stage.exists() {
        crate::cleanup::unregister(&stage);
    }
    result
}

pub type ApprovedTargets = Vec<(PathBuf, TargetVersion)>;

pub fn run_multi(spec: JobSpec, approved: ApprovedTargets) -> Result<String, String> {
    let dir = spec.output_dir().ok_or("Folder keluaran tidak tersedia")?;
    let stage = reserve_split_folder(dir)?;
    crate::cleanup::register(&stage);
    let result = (|| {
        let staged_spec = spec.clone().with_output_dir(stage.clone());
        let staged = crate::overwrite::multi_output_paths(&staged_spec)?;
        let targets = crate::overwrite::multi_output_paths(&spec)?;
        if crate::cleanup::is_shutting_down() {
            return Err("Dibatalkan karena aplikasi ditutup.".into());
        }
        run_job(staged_spec)?;
        if crate::cleanup::is_shutting_down() {
            return Err("Dibatalkan karena aplikasi ditutup.".into());
        }
        if staged.is_empty()
            || staged.len() != targets.len()
            || staged.iter().any(|path| !path.is_file())
        {
            return Err("Daftar file keluaran berubah atau tidak lengkap.".into());
        }
        for target in &targets {
            let expected = approved
                .iter()
                .find(|(path, _)| path == target)
                .map(|(_, version)| version);
            if target_version(target)?.as_ref() != expected {
                return Err(CONFLICT.into());
            }
        }
        let mut backups = Vec::new();
        let mut published = Vec::new();
        let publication = (|| {
            for (index, (source, target)) in staged.iter().zip(&targets).enumerate() {
                let expected = approved
                    .iter()
                    .find(|(path, _)| path == target)
                    .map(|(_, version)| version);
                if target_version(target)?.as_ref() != expected {
                    return Err(CONFLICT.to_string());
                }
                if expected.is_some() {
                    let backup = stage.join(format!(".backup-{index}"));
                    fs::rename(target, &backup).map_err(|e| e.to_string())?;
                    backups.push((target, backup.clone()));
                    if target_version(&backup)?.as_ref() != expected {
                        return Err(CONFLICT.to_string());
                    }
                }
                fs::hard_link(source, target).map_err(|e| format!("{}: {e}", target.display()))?;
                published.push(target);
            }
            Ok(())
        })();
        if let Err(mut error) = publication {
            for target in published {
                if let Err(e) = fs::remove_file(target) {
                    error.push_str(&format!(" Keluaran parsial {}: {e}", target.display()));
                }
            }
            for (target, backup) in backups {
                if fs::hard_link(&backup, target).is_ok() {
                    let _ = fs::remove_file(backup);
                } else {
                    error.push_str(&format!(" Cadangan tersimpan di {}.", backup.display()));
                }
            }
            return Err(error);
        }
        for (_, backup) in backups {
            let _ = fs::remove_file(backup);
        }
        Ok(format!(
            "{} file disimpan di {}",
            targets.len(),
            dir.display()
        ))
    })();
    if let Ok(entries) = fs::read_dir(&stage) {
        for entry in entries.flatten() {
            if !entry.file_name().to_string_lossy().starts_with(".backup-") {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
    let _ = fs::remove_dir(&stage);
    if !stage.exists() {
        crate::cleanup::unregister(&stage);
    }
    result
}

impl OptimizeForm {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        p: &Palette,
        tool: crate::tools::Tool,
        destination: impl FnOnce(&mut Ui),
    ) -> Option<JobSpec> {
        use crate::pdf_ops::SplitMode;
        use crate::ui::fonts::{rich, size, Weight};
        let width = ui.available_width();
        let mut pick = false;
        Card::new()
            .padding(16)
            .min_size(egui::vec2(width, 0.0))
            .show(ui, p, |ui, t| {
                ui.label(rich(
                    "File sumber",
                    Weight::SemiBold,
                    size::TITLE_S,
                    t.title,
                ));
                ui.label(self.input.as_ref().map_or_else(
                    || "Belum ada PDF yang dipilih".into(),
                    |path| path.display().to_string(),
                ));
                pick = UiButton::primary("Pilih PDF").show(ui, p).clicked();
            });
        if pick {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("PDF", &["pdf"])
                .pick_file()
            {
                self.input = Some(path);
            }
        }
        let split = tool == crate::tools::Tool::SplitPdf;
        ui.add_space(8.0);
        let mut mode = SplitMode::EachPage;
        Card::new()
            .padding(16)
            .min_size(egui::vec2(width, 0.0))
            .show(ui, p, |ui, t| {
                if !split {
                    ui.label(rich(
                        "Kompresi lossless",
                        Weight::SemiBold,
                        size::TITLE_S,
                        t.title,
                    ));
                    ui.label("Ukuran hasil bisa sama atau lebih besar.");
                    return;
                }
                ui.label(rich(
                    "Metode pemisahan",
                    Weight::SemiBold,
                    size::TITLE_S,
                    t.title,
                ));
                let range_label = ui.radio_value(&mut self.mode, 0, "Rentang halaman");
                ui.radio_value(&mut self.mode, 1, "Setiap halaman");
                ui.radio_value(&mut self.mode, 2, "Setiap N halaman");
                mode = match self.mode {
                    0 => {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.ranges)
                                .hint_text("Contoh: 1-3,4-6"),
                        )
                        .labelled_by(range_label.id);
                        SplitMode::Ranges(self.ranges.clone())
                    }
                    1 => SplitMode::EachPage,
                    _ => {
                        self.chunk = self.chunk.max(1);
                        ui.add(egui::DragValue::new(&mut self.chunk).range(1..=u32::MAX as usize));
                        SplitMode::EveryN(self.chunk)
                    }
                };
            });
        destination(ui);
        let ready =
            self.input.is_some() && (!split || self.mode != 0 || !self.ranges.trim().is_empty());
        if !UiButton::primary(if split { "Pisah PDF" } else { "Kompres PDF" })
            .enabled(ready)
            .show(ui, p)
            .clicked()
        {
            return None;
        }
        let input = self.input.clone()?;
        let dir = input.parent()?.to_path_buf();
        if split {
            Some(JobSpec::Split { input, dir, mode })
        } else {
            let stem = input.file_stem()?.to_string_lossy();
            let out = dir.join(format!("{stem}_kompres.pdf"));
            Some(JobSpec::Compress { input, out })
        }
    }
}

struct Source {
    path: PathBuf,
    size: u64,
}

pub struct MergeForm {
    sources: Vec<Source>,
    name: String,
    error: Option<String>,
    pub job: Option<JobId>,
    pub finished: Option<JobInfo>,
}

impl Default for MergeForm {
    fn default() -> Self {
        Self {
            sources: Vec::new(),
            name: "gabungan.pdf".into(),
            error: None,
            job: None,
            finished: None,
        }
    }
}

fn source_size(path: &Path) -> Result<u64, String> {
    let mut file = fs::File::open(path).map_err(|e| e.to_string())?;
    let metadata = file.metadata().map_err(|e| e.to_string())?;
    let mut header = [0; 5];
    if !metadata.is_file() || file.read_exact(&mut header).is_err() || &header != b"%PDF-" {
        return Err("Format bukan PDF atau file tidak dapat dibaca.".into());
    }
    Ok(metadata.len())
}

impl MergeForm {
    pub fn add(&mut self, paths: Vec<PathBuf>) {
        let mut errors = Vec::new();
        for path in paths {
            match fs::canonicalize(&path)
                .map_err(|e| e.to_string())
                .and_then(|path| source_size(&path).map(|size| (path, size)))
            {
                Ok((path, size)) if !self.sources.iter().any(|s| s.path == path) => {
                    self.sources.push(Source { path, size })
                }
                Ok(_) => errors.push(format!("{} sudah ada dalam daftar.", path.display())),
                Err(e) => errors.push(format!("{}: {e}", path.display())),
            }
        }
        self.error = (!errors.is_empty()).then(|| errors.join("\n"));
    }

    fn output_name(&self) -> Option<String> {
        let name = self.name.trim();
        let stem = name.split('.').next()?.trim_end().to_ascii_uppercase();
        if stem.is_empty()
            || name.ends_with('.')
            || name
                .chars()
                .any(|c| c.is_control() || "<>:\"/\\|?*".contains(c))
            || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || ["COM", "LPT"].iter().any(|prefix| {
                stem.strip_prefix(prefix).is_some_and(|suffix| {
                    matches!(
                        suffix,
                        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "Â¹" | "Â²" | "Â³"
                    )
                })
            })
        {
            return None;
        }
        Some(if name.to_ascii_lowercase().ends_with(".pdf") {
            name.into()
        } else {
            format!("{name}.pdf")
        })
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        p: &Palette,
        job: Option<&JobInfo>,
        folder: Option<&Path>,
        locked: bool,
        export: impl FnOnce(&mut Ui),
    ) -> Option<MergeAction> {
        let mut action = None;
        let width = ui.available_width();
        let hover = ui.input(|i| !i.raw.hovered_files.is_empty());
        let zone = Card::new()
            .radius(12)
            .padding(24)
            .min_size(egui::vec2(width, 0.0))
            .show(ui, p, |ui, _| {
                ui.horizontal_top(|ui| {
                    let (tile, _) =
                        ui.allocate_exact_size(egui::vec2(48.0, 48.0), egui::Sense::hover());
                    ui.painter().rect_filled(tile, 12, p.accent_tint);
                    ui.painter().text(
                        tile.center(),
                        egui::Align2::CENTER_CENTER,
                        "â†‘",
                        egui::FontId::proportional(24.0),
                        p.accent,
                    );
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.heading(if hover {
                            "Lepaskan file PDF di sini"
                        } else {
                            "Seret file PDF ke sini"
                        });
                        ui.label("atau pilih beberapa file dari komputer");
                        ui.add_space(8.0);
                        if UiButton::primary("Pilih file PDF")
                            .min_size(egui::vec2(136.0, 38.0))
                            .show(ui, p)
                            .clicked()
                        {
                            action = Some(MergeAction::Pick);
                        }
                        ui.label("Format yang didukung: PDF");
                    });
                });
            });
        let dropped = ui.input(|i| {
            if i.pointer
                .latest_pos()
                .is_none_or(|pos| zone.response.rect.intersect(ui.clip_rect()).contains(pos))
            {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect()
            } else {
                Vec::new()
            }
        });
        if !dropped.is_empty() {
            self.add(dropped);
        }
        ui.add_space(12.0);
        ui.heading("Daftar file");
        ui.label(format!("{} file dipilih Â· minimal 2", self.sources.len()));
        let mut remove = None;
        let mut reorder = None;
        Card::new()
            .padding(16)
            .min_size(egui::vec2(width, 0.0))
            .show(ui, p, |ui, _| {
                if self.sources.is_empty() {
                    ui.label("Belum ada file yang ditambahkan");
                    ui.label("Pilih atau seret beberapa file PDF untuk memulai.");
                }
                for (i, source) in self.sources.iter().enumerate() {
                    ui.push_id(i, |ui| {
                        ui.add(
                            egui::Label::new(format!(
                                "{}. {} Â· {}",
                                i + 1,
                                source
                                    .path
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy(),
                                crate::pdf_ops::human_size(source.size)
                            ))
                            .wrap(),
                        )
                        .on_hover_text(source.path.display().to_string());
                        ui.horizontal_wrapped(|ui| {
                            if UiButton::secondary("â†‘ Naik")
                                .enabled(i > 0)
                                .show(ui, p)
                                .clicked()
                            {
                                reorder = Some((i, i - 1));
                            }
                            if UiButton::secondary("â†“ Turun")
                                .enabled(i + 1 < self.sources.len())
                                .show(ui, p)
                                .clicked()
                            {
                                reorder = Some((i, i + 1));
                            }
                            if UiButton::link("Hapus").show(ui, p).clicked() {
                                remove = Some(i);
                            }
                        });
                    });
                }
            });
        if let Some(i) = remove {
            self.sources.remove(i);
            self.error = None;
        }
        if let Some((a, b)) = reorder {
            self.sources.swap(a, b);
        }
        if let Some(error) = &self.error {
            ui.colored_label(p.error, error);
        }
        ui.label("Nama file hasil");
        ui.text_edit_singleline(&mut self.name);
        let name = self.output_name();
        if name.is_none() {
            ui.colored_label(p.error, "Masukkan nama file yang valid tanpa path.");
        }
        if let Some(folder) = folder {
            ui.label(format!("Simpan hasil ke: {}", folder.display()));
        }
        export(ui);
        if UiButton::primary("Gabungkan PDF")
            .min_size(egui::vec2(176.0, 38.0))
            .enabled(!locked && self.sources.len() >= 2 && name.is_some())
            .show(ui, p)
            .clicked()
        {
            let inputs: Vec<_> = self.sources.iter().map(|s| s.path.clone()).collect();
            if let Some(error) = inputs.iter().find_map(|path| {
                source_size(path)
                    .err()
                    .map(|e| format!("{}: {e}", path.display()))
            }) {
                self.error = Some(error);
            } else if let Some(name) = name {
                self.error = None;
                action = Some(MergeAction::Submit(JobSpec::Merge {
                    inputs,
                    out: name.into(),
                }));
            }
        }
        if let Some(job) = job.or(self.finished.as_ref()) {
            ui.separator();
            match job.state {
                JobState::Queued => {
                    ui.label("Menunggu antrean");
                }
                JobState::Running => {
                    ui.spinner();
                    ui.label("Menggabungkan PDFâ€¦");
                }
                JobState::Success => {
                    if let Some((path, metadata)) = job
                        .output
                        .as_ref()
                        .and_then(|p| fs::metadata(p).ok().filter(|m| m.is_file()).map(|m| (p, m)))
                    {
                        ui.colored_label(p.success, "Gabung PDF berhasil");
                        ui.label(format!(
                            "{} Â· {}",
                            path.file_name().unwrap_or_default().to_string_lossy(),
                            crate::pdf_ops::human_size(metadata.len())
                        ));
                        ui.label(path.display().to_string());
                        if UiButton::secondary("Buka folder hasil")
                            .show(ui, p)
                            .clicked()
                        {
                            action = Some(MergeAction::Reveal(path.clone()));
                        }
                    } else {
                        ui.colored_label(p.error, "File hasil tidak ditemukan. File mungkin sudah dipindahkan atau dihapus.");
                    }
                }
                JobState::Failed => {
                    ui.colored_label(
                        p.error,
                        job.message.as_deref().unwrap_or("Gabung PDF gagal."),
                    );
                }
                JobState::Idle => {}
            }
        }
        action
    }

    pub fn source_folder(&self) -> Option<&Path> {
        self.sources.first()?.path.parent()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multi_output_rejects_changed_target_without_publishing_other_files() {
        let dir =
            std::env::temp_dir().join(format!("pdfstudio_multi_stale_{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let input = dir.join("source.pdf");
        crate::create::text_to_pdf(&["First".into(), "Second".into()], &input).unwrap();
        let target = dir.join("source_hal2.pdf");
        fs::write(&target, b"original").unwrap();
        let version = target_version(&target).unwrap().unwrap();
        fs::write(&target, b"modified").unwrap();
        let spec = JobSpec::Split {
            input,
            dir: dir.clone(),
            mode: crate::pdf_ops::SplitMode::EachPage,
        };
        assert_eq!(
            run_multi(spec, vec![(target.clone(), version)]).unwrap_err(),
            CONFLICT
        );
        assert_eq!(fs::read(target).unwrap(), b"modified");
        assert!(!dir.join("source_hal1.pdf").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn same_size_edit_with_restored_timestamp_changes_target_version() {
        let path =
            std::env::temp_dir().join(format!("pdfstudio_merge_version_{}", std::process::id()));
        fs::write(&path, b"alpha").unwrap();
        let before = target_version(&path).unwrap().unwrap();
        fs::write(&path, b"bravo").unwrap();
        fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(before.modified)
            .unwrap();
        let after = target_version(&path).unwrap().unwrap();
        assert_eq!(before.len, after.len);
        assert_eq!(before.modified, after.modified);
        assert_eq!(before.created, after.created);
        assert_ne!(before, after);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn failed_publication_restores_backup_or_keeps_it_when_target_is_occupied() {
        let dir =
            std::env::temp_dir().join(format!("pdfstudio_merge_rollback_{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let out = dir.join("out.pdf");
        let backup = dir.join("backup.pdf");
        fs::write(&backup, b"old").unwrap();
        assert_eq!(
            finish_publication(Err("publication failed".into()), &backup, &out).unwrap_err(),
            "publication failed"
        );
        assert_eq!(fs::read(&out).unwrap(), b"old");
        assert!(!backup.exists());
        fs::rename(&out, &backup).unwrap();
        fs::write(&out, b"new arrival").unwrap();
        let error = finish_publication(Err(CONFLICT.into()), &backup, &out).unwrap_err();
        assert!(error.contains(&backup.display().to_string()));
        assert_eq!(fs::read(&out).unwrap(), b"new arrival");
        assert_eq!(fs::read(&backup).unwrap(), b"old");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn merge_never_replaces_an_unapproved_or_changed_target() {
        let dir =
            std::env::temp_dir().join(format!("pdfstudio_merge_conflict_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.pdf");
        let b = dir.join("b.pdf");
        let out = dir.join("out.pdf");
        for (path, text) in [(&a, "ALPHA"), (&b, "BRAVO")] {
            crate::create::text_to_pdf(&[text.into()], path).unwrap();
        }
        let spec = JobSpec::Merge {
            inputs: vec![a.clone(), b.clone()],
            out: out.clone(),
        };
        fs::write(&out, b"existing").unwrap();
        assert_eq!(run_merge(spec.clone(), None).unwrap_err(), CONFLICT);
        let approved = target_version(&out).unwrap();
        fs::write(&out, b"changed target").unwrap();
        assert_eq!(run_merge(spec.clone(), approved).unwrap_err(), CONFLICT);
        assert_eq!(fs::read(&out).unwrap(), b"changed target");
        run_merge(spec, target_version(&out).unwrap()).unwrap();
        let pdf = lopdf::Document::load(&out).unwrap();
        assert_eq!(pdf.get_pages().len(), 2);
        assert!(pdf.extract_text(&[1]).unwrap().contains("ALPHA"));
        assert!(pdf.extract_text(&[2]).unwrap().contains("BRAVO"));

        let mut form = MergeForm::default();
        form.add(vec![a.clone(), a, b, dir.join("missing.pdf")]);
        assert_eq!(form.sources.len(), 2);
        assert!(form.error.is_some());
        form.name = "../keluar".into();
        assert!(form.output_name().is_none());
        fs::remove_dir_all(dir).unwrap();
    }
}
