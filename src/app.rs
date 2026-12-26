// GUI PDF Studio (egui/eframe).
use crate::env_check::EnvCheck;
use crate::jobs::{JobId, JobRequest, JobRunner, JobState};
use crate::overwrite::{self, OutputCheck};
use crate::pdf_ops::SplitMode;
use crate::store::{HistoryRecord, HistoryStatus, StoreManager, ThemePreference};
use crate::tools::{JobSpec, Tool, GROUPS};
use eframe::egui;
use std::path::{Path, PathBuf};

#[derive(Clone)]
enum LegacyConfirm {
    Single {
        title: String,
        spec: JobSpec,
    },
    Multi {
        title: String,
        spec: JobSpec,
        conflicts: Vec<PathBuf>,
    },
}

pub struct App {
    env: EnvCheck,
    store: StoreManager,
    tool: Tool,
    inputs: Vec<PathBuf>,
    signature: Option<PathBuf>,
    output: String,
    out_dir: String,
    pages: String,
    order: String,
    ranges: String,
    split_mode: usize,
    chunk: usize,
    rotate_angle: i64,
    pn_pos: usize,
    pn_format: usize,
    start_number: u32,
    text: String,
    subtext: String,
    font_size: f32,
    opacity: f32,
    angle: f32,
    color: [f32; 3],
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    margins: [f32; 4],
    crop_mediabox: bool,
    password: String,
    owner_password: String,
    dpi: u32,
    quality: u8,
    grayscale: bool,
    edit_page: u32,
    sign_page: u32,
    sign_width: f32,
    form_title: String,
    form_fields: String,
    lang: String,
    trans_from: String,
    trans_to: String,
    result: Option<Result<String, String>>,
    jobs: JobRunner,
    toasts: crate::ui::components::toast::ToastQueue,
    pending_confirm: Option<LegacyConfirm>,
    pending_preflight: std::collections::HashMap<JobId, (String, JobSpec)>,
    expanded_jobs: std::collections::HashSet<JobId>,
    storage: crate::ui::shell::sidebar::StorageInfo,
    output_overridden: bool,
    out_dir_overridden: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Komponen UI bersama (toast, konfirmasi, panel job) memakai family Inter
        // bernama; tanpa registrasi ini egui panic saat komponen pertama tampil.
        crate::ui::fonts::install(&cc.egui_ctx);
        let store = StoreManager::load();
        let mode = match store.config.theme {
            ThemePreference::Dark => egui::Theme::Dark,
            ThemePreference::Light => egui::Theme::Light,
            ThemePreference::System => cc.egui_ctx.system_theme().unwrap_or(egui::Theme::Light),
        };
        cc.egui_ctx.set_visuals(match mode {
            egui::Theme::Dark => egui::Visuals::dark(),
            egui::Theme::Light => egui::Visuals::light(),
        });
        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        cc.egui_ctx.set_style(style);
        Self::with_context(&cc.egui_ctx, store)
    }

    pub(crate) fn with_context(ctx: &egui::Context, store: StoreManager) -> Self {
        let storage = crate::ui::shell::sidebar::StorageInfo::from_history(&store.history);

        let mut app = Self {
            env: EnvCheck::start(ctx),
            store,
            tool: Tool::MergePdf,
            inputs: Vec::new(),
            signature: None,
            output: String::new(),
            out_dir: String::new(),
            pages: String::new(),
            order: String::new(),
            ranges: String::new(),
            split_mode: 0,
            chunk: 2,
            rotate_angle: 90,
            pn_pos: 0,
            pn_format: 2,
            start_number: 1,
            text: String::new(),
            subtext: String::new(),
            font_size: 14.0,
            opacity: 0.25,
            angle: 45.0,
            color: [0.5, 0.5, 0.5],
            x: 72.0,
            y: 72.0,
            width: 200.0,
            height: 80.0,
            margins: [20.0; 4],
            crop_mediabox: true,
            password: String::new(),
            owner_password: String::new(),
            dpi: 150,
            quality: 85,
            grayscale: false,
            edit_page: 1,
            sign_page: 0,
            sign_width: 160.0,
            form_title: String::new(),
            form_fields: String::new(),
            lang: String::new(),
            trans_from: "en".to_string(),
            trans_to: "id".to_string(),
            result: None,
            jobs: JobRunner::new(Some(ctx.clone())),
            toasts: crate::ui::components::toast::ToastQueue::new(),
            pending_confirm: None,
            pending_preflight: std::collections::HashMap::new(),
            expanded_jobs: std::collections::HashSet::new(),
            storage,
            output_overridden: false,
            out_dir_overridden: false,
        };
        app.reset_for_tool(Tool::MergePdf);
        app
    }

    fn reset_for_tool(&mut self, tool: Tool) {
        self.tool = tool;
        self.inputs.clear();
        self.signature = None;
        self.output.clear();
        self.out_dir.clear();
        self.pages.clear();
        self.order.clear();
        self.ranges.clear();
        self.text.clear();
        self.subtext.clear();
        self.password.clear();
        self.owner_password.clear();
        self.result = None;
        self.split_mode = 0;
        self.chunk = 2;
        self.rotate_angle = 90;
        self.pn_pos = 0;
        self.pn_format = 2;
        self.start_number = 1;
        self.font_size = 14.0;
        self.opacity = 0.25;
        self.angle = 45.0;
        self.color = [0.5, 0.5, 0.5];
        self.x = 72.0;
        self.y = 72.0;
        self.width = 200.0;
        self.height = 80.0;
        self.margins = [20.0; 4];
        self.crop_mediabox = true;
        self.dpi = 150;
        self.quality = 85;
        self.grayscale = false;
        self.edit_page = 1;
        self.sign_page = 0;
        self.sign_width = 160.0;
        self.form_title = "Formulir".to_string();
        self.form_fields = "Nama Lengkap\nNIK\nAlamat\nNomor Telepon\nTanda Tangan".to_string();
        self.lang = "eng".to_string();
        self.trans_from = "en".to_string();
        self.trans_to = "id".to_string();
        self.output_overridden = false;
        self.out_dir_overridden = false;

        match tool {
            Tool::AddWatermark => {
                self.text = "RAHASIA".to_string();
                self.font_size = 54.0;
                self.opacity = 0.2;
                self.angle = 45.0;
                self.color = [0.6, 0.6, 0.6];
            }
            Tool::AddPageNumbers => {
                self.font_size = 10.0;
            }
            Tool::EditPdf => {
                self.text = "Teks baru".to_string();
                self.font_size = 14.0;
                self.color = [0.0, 0.0, 0.0];
            }
            Tool::CropPdf => {
                self.margins = [20.0, 20.0, 20.0, 20.0];
            }
            Tool::CreateForms => {
                let dir = self
                    .store
                    .config
                    .default_export_folder
                    .as_ref()
                    .map(PathBuf::from)
                    .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
                self.output = dir.join("formulir.pdf").display().to_string();
            }
            _ => {}
        }
    }

    fn refresh_output(&mut self) {
        if self.tool == Tool::ValidatePdf {
            return;
        }
        let default_dir = self
            .store
            .config
            .default_export_folder
            .as_ref()
            .map(PathBuf::from);
        let source_dir = self
            .inputs
            .first()
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf());
        if self.tool == Tool::CreateForms {
            if !self.output_overridden {
                let dir = default_dir
                    .or(source_dir)
                    .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
                self.output = dir.join("formulir.pdf").display().to_string();
            }
            return;
        }
        let Some(first) = self.inputs.first().cloned() else {
            return;
        };
        let source_dir = first.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let dir = default_dir.unwrap_or(source_dir);
        let stem = first
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("dokumen")
            .to_string();
        if self.tool.is_multi_output() {
            if !self.out_dir_overridden {
                self.out_dir = dir.display().to_string();
            }
            return;
        }
        if self.output_overridden {
            return;
        }
        if self.tool == Tool::ComparePdf {
            let stem_b = self
                .inputs
                .get(1)
                .and_then(|p| p.file_stem())
                .and_then(|s| s.to_str())
                .unwrap_or("B");
            self.output = dir
                .join(format!("{stem}_vs_{stem_b}.txt"))
                .display()
                .to_string();
            return;
        }
        let suffix = self.tool.output_suffix();
        let ext = self.tool.output_ext();
        let name = if suffix.is_empty() {
            format!("{stem}.{ext}")
        } else {
            format!("{stem}_{suffix}.{ext}")
        };
        self.output = dir.join(name).display().to_string();
    }

    fn pick_inputs(&mut self, filter: &str, exts: &[&str], multiple: bool) {
        let mut d = rfd::FileDialog::new().add_filter(filter, exts);
        if let Some(dir) = self.inputs.first().and_then(|p| p.parent()) {
            if dir.exists() {
                d = d.set_directory(dir);
            }
        }
        let picked = if multiple {
            d.pick_files().unwrap_or_default()
        } else {
            d.pick_file().map(|p| vec![p]).unwrap_or_default()
        };
        if !picked.is_empty() {
            self.replace_inputs(picked);
        }
    }

    fn replace_inputs(&mut self, picked: Vec<PathBuf>) {
        self.inputs = picked;
        self.result = None;
        // Operasi baru: override lama tidak terbawa.
        self.output_overridden = false;
        self.out_dir_overridden = false;
        self.refresh_output();
    }

    fn first_input(&self) -> Result<PathBuf, String> {
        self.inputs
            .first()
            .cloned()
            .ok_or_else(|| "Pilih file input terlebih dahulu.".to_string())
    }

    fn require_inputs(&self) -> Result<Vec<PathBuf>, String> {
        if self.inputs.is_empty() {
            Err("Pilih minimal satu file input terlebih dahulu.".to_string())
        } else {
            Ok(self.inputs.clone())
        }
    }

    fn out_path(&self) -> Result<PathBuf, String> {
        let s = self.output.trim();
        if s.is_empty() {
            Err("Tentukan lokasi file output terlebih dahulu.".to_string())
        } else {
            Ok(PathBuf::from(s))
        }
    }

    fn out_dir_path(&self) -> Result<PathBuf, String> {
        let s = self.out_dir.trim();
        if s.is_empty() {
            Err("Tentukan folder output terlebih dahulu.".to_string())
        } else {
            Ok(PathBuf::from(s))
        }
    }

    /// Susun parameter pekerjaan dari state form. Urutan validasi (dan pesan error)
    /// sama dengan `execute()` sebelumnya; pemanggilan backend ada di `tools::run_job`.
    fn build_job(&self) -> Result<JobSpec, String> {
        Ok(match self.tool {
            Tool::MergePdf => JobSpec::Merge {
                out: self.out_path()?,
                inputs: self.inputs.clone(),
            },
            Tool::SplitPdf => {
                let input = self.first_input()?;
                let dir = self.out_dir_path()?;
                let mode = match self.split_mode {
                    0 => SplitMode::EachPage,
                    1 => SplitMode::Ranges(self.ranges.clone()),
                    _ => SplitMode::EveryN(self.chunk),
                };
                JobSpec::Split { input, dir, mode }
            }
            Tool::RemovePages => JobSpec::RemovePages {
                input: self.first_input()?,
                out: self.out_path()?,
                pages: self.pages.clone(),
            },
            Tool::ExtractPages => JobSpec::ExtractPages {
                input: self.first_input()?,
                out: self.out_path()?,
                pages: self.pages.clone(),
            },
            Tool::OrganizePdf => JobSpec::Organize {
                input: self.first_input()?,
                out: self.out_path()?,
                order: self.order.clone(),
            },
            Tool::ScanToPdf => JobSpec::ScanToPdf {
                out: self.out_path()?,
                inputs: self.inputs.clone(),
                grayscale: self.grayscale,
            },
            Tool::CompressPdf => JobSpec::Compress {
                input: self.first_input()?,
                out: self.out_path()?,
            },
            Tool::RepairPdf => JobSpec::Repair {
                input: self.first_input()?,
                out: self.out_path()?,
            },
            Tool::OcrPdf => JobSpec::Ocr {
                input: self.first_input()?,
                out: self.out_path()?,
                lang: self.lang.clone(),
            },
            Tool::JpgToPdf => JobSpec::ImagesToPdf {
                out: self.out_path()?,
                inputs: self.inputs.clone(),
            },
            Tool::WordToPdf | Tool::PptToPdf | Tool::ExcelToPdf => JobSpec::OfficeToPdf {
                inputs: self.require_inputs()?,
                out: self.out_path()?,
            },
            Tool::HtmlToPdf => JobSpec::HtmlToPdf {
                inputs: self.require_inputs()?,
                out: self.out_path()?,
            },
            Tool::PdfToJpg => {
                let input = self.first_input()?;
                let dir = self.out_dir_path()?;
                JobSpec::PdfToJpg {
                    input,
                    dir,
                    dpi: self.dpi,
                    quality: self.quality,
                    grayscale: self.grayscale,
                }
            }
            Tool::PdfToWord => JobSpec::PdfToDocx {
                input: self.first_input()?,
                out: self.out_path()?,
            },
            Tool::PdfToPpt => JobSpec::PdfToPptx {
                input: self.first_input()?,
                out: self.out_path()?,
            },
            Tool::PdfToExcel => JobSpec::PdfToXlsx {
                input: self.first_input()?,
                out: self.out_path()?,
            },
            Tool::PdfToPdfA => JobSpec::PdfToPdfA {
                input: self.first_input()?,
                out: self.out_path()?,
            },
            Tool::RotatePdf => JobSpec::Rotate {
                input: self.first_input()?,
                out: self.out_path()?,
                pages: self.pages.clone(),
                angle: self.rotate_angle,
            },
            Tool::AddPageNumbers => JobSpec::PageNumbers {
                input: self.first_input()?,
                out: self.out_path()?,
                pages: self.pages.clone(),
                pos: self.pn_pos,
                format: self.pn_format,
                start: self.start_number,
                size: self.font_size,
            },
            Tool::AddWatermark => JobSpec::Watermark {
                input: self.first_input()?,
                out: self.out_path()?,
                pages: self.pages.clone(),
                text: self.text.clone(),
                size: self.font_size,
                opacity: self.opacity,
                angle: self.angle,
                color: self.color,
            },
            Tool::EditPdf => JobSpec::AddText {
                input: self.first_input()?,
                out: self.out_path()?,
                page: self.edit_page,
                text: self.text.clone(),
                x: self.x,
                y: self.y,
                size: self.font_size,
                color: self.color,
            },
            Tool::CropPdf => JobSpec::Crop {
                input: self.first_input()?,
                out: self.out_path()?,
                pages: self.pages.clone(),
                margins: self.margins,
                crop_mediabox: self.crop_mediabox,
            },
            Tool::UnlockPdf => JobSpec::Unlock {
                input: self.first_input()?,
                out: self.out_path()?,
                password: self.password.clone(),
            },
            Tool::ProtectPdf => JobSpec::Protect {
                input: self.first_input()?,
                out: self.out_path()?,
                user_password: self.password.clone(),
                owner_password: self.owner_password.clone(),
            },
            Tool::SignPdf => {
                let signature = self.signature.clone().ok_or_else(|| {
                    "Pilih gambar tanda tangan (PNG/JPG) terlebih dahulu.".to_string()
                })?;
                let page = if self.sign_page == 0 {
                    None
                } else {
                    Some(self.sign_page)
                };
                JobSpec::Sign {
                    input: self.first_input()?,
                    out: self.out_path()?,
                    signature,
                    page,
                    name: self.subtext.clone(),
                    width: self.sign_width,
                }
            }
            Tool::ComparePdf => {
                let [a, b] = self.inputs.as_slice() else {
                    return Err("Pilih tepat 2 file PDF untuk dibandingkan.".to_string());
                };
                let report = if self.output.trim().is_empty() {
                    None
                } else {
                    Some(PathBuf::from(self.output.trim()))
                };
                JobSpec::Compare {
                    a: a.clone(),
                    b: b.clone(),
                    report,
                }
            }
            Tool::RedactPdf => JobSpec::Redact {
                input: self.first_input()?,
                out: self.out_path()?,
                page: self.edit_page,
                x: self.x,
                y_top: self.y,
                w: self.width,
                h: self.height,
            },
            Tool::CreateForms => {
                let fields: Vec<String> = self.form_fields.lines().map(|l| l.to_string()).collect();
                JobSpec::CreateForm {
                    out: self.out_path()?,
                    title: self.form_title.clone(),
                    fields,
                }
            }
            Tool::ValidatePdf => JobSpec::Validate {
                input: self.first_input()?,
            },
            Tool::TranslatePdf => JobSpec::Translate {
                input: self.first_input()?,
                out: self.out_path()?,
                from: self.trans_from.clone(),
                to: self.trans_to.clone(),
            },
        })
    }

    fn run_tool(&mut self) {
        let spec = match self.build_job() {
            Ok(s) => s,
            Err(e) => {
                self.result = Some(Err(e));
                return;
            }
        };
        // Tujuan dipastikan tersedia dan dapat ditulis sebelum enqueue.
        let target_dir = spec
            .output_file()
            .and_then(|p| p.parent())
            .or_else(|| spec.output_dir());
        if let Some(dir) = target_dir {
            if let Err(e) = crate::store::export::validate_output_dir(dir) {
                self.result = Some(Err(e));
                return;
            }
        }
        // Multi-output: deteksi konflik di worker thread (membaca PDF tidak boleh di UI thread).
        if spec.output_dir().is_some() {
            let title = self.tool.title().to_string();
            let key = format!(
                "legacy-preflight:{}:{:?}",
                self.tool.stable_id(),
                self.inputs
            );
            let preflight_spec = spec.clone();
            let sources: Vec<PathBuf> = spec.input_paths().into_iter().map(PathBuf::from).collect();
            let output_dir = spec.output_dir().map(PathBuf::from);
            let req = JobRequest::task(
                format!("Memeriksa konflik keluaran: {title}"),
                key,
                move || {
                    let paths = overwrite::multi_output_paths(&preflight_spec)?;
                    let conflicts: Vec<PathBuf> =
                        paths.into_iter().filter(|p| p.exists()).collect();
                    serde_json::to_string(&conflicts)
                        .map_err(|e| format!("Gagal membuat rencana konflik: {e}"))
                },
            )
            .with_sources(sources);
            let req = if let Some(d) = output_dir {
                req.with_output(d)
            } else {
                req
            };
            match self.jobs.submit(req) {
                crate::jobs::SubmitOutcome::Accepted(id) => {
                    self.pending_preflight.insert(id, (title, spec));
                    self.result = None;
                }
                crate::jobs::SubmitOutcome::Duplicate(_) => {
                    self.toasts.push(
                        crate::ui::components::toast::ToastKind::Info,
                        "Pemeriksaan konflik sedang berjalan",
                        "Tunggu sebentar.",
                    );
                }
                crate::jobs::SubmitOutcome::QueueFull => {
                    self.toasts.push(
                        crate::ui::components::toast::ToastKind::Error,
                        "Antrean penuh",
                        "Tunggu operasi lain selesai.",
                    );
                }
            }
            return;
        }
        match overwrite::check(&spec) {
            OutputCheck::OverwritesInput(p) => {
                self.result = Some(Err(format!("Operasi diblokir: output sama dengan file sumber '{}'. Pilih lokasi keluaran lain.", p.display())));
            }
            OutputCheck::WouldOverwrite(_) => {
                self.pending_confirm = Some(LegacyConfirm::Single {
                    title: self.tool.title().to_string(),
                    spec,
                });
                self.result = None;
            }
            OutputCheck::Free => self.enqueue_spec(spec),
        }
    }

    fn enqueue_spec(&mut self, spec: JobSpec) {
        let title = self.tool.title().to_string();
        let req = JobRequest::from_spec(title, spec).with_key(format!(
            "legacy:{}:{:?}",
            self.tool.stable_id(),
            self.inputs
        ));
        match self.jobs.submit(req) {
            crate::jobs::SubmitOutcome::Accepted(_) => self.result = None,
            crate::jobs::SubmitOutcome::Duplicate(_) => {
                self.toasts.push(
                    crate::ui::components::toast::ToastKind::Info,
                    "Operasi yang sama masih berjalan",
                    "Tunggu operasi saat ini selesai.",
                );
            }
            crate::jobs::SubmitOutcome::QueueFull => {
                self.toasts.push(
                    crate::ui::components::toast::ToastKind::Error,
                    "Antrean penuh",
                    "Tunggu beberapa operasi selesai.",
                );
            }
        }
    }

    fn submit_multi_with_backup(&mut self, title: &str, spec: JobSpec, conflicts: Vec<PathBuf>) {
        let sources: Vec<PathBuf> = spec.input_paths().into_iter().map(PathBuf::from).collect();
        let output_dir = spec.output_dir().map(PathBuf::from);
        let work_spec = spec.clone();
        let spec_for_outputs = spec.clone();
        let key = format!("legacy:{}:multi:{:?}", self.tool.stable_id(), self.inputs);
        let req = JobRequest::task(title.to_string(), key, move || {
            overwrite::run_with_backups(work_spec, &conflicts)
        })
        .with_sources(sources)
        .with_output_spec(spec_for_outputs);
        let req = if let Some(d) = output_dir {
            req.with_output(d)
        } else {
            req
        };
        match self.jobs.submit(req) {
            crate::jobs::SubmitOutcome::Accepted(_) => self.result = None,
            crate::jobs::SubmitOutcome::Duplicate(_) => {
                self.toasts.push(
                    crate::ui::components::toast::ToastKind::Info,
                    "Operasi yang sama masih berjalan",
                    "Tunggu operasi saat ini selesai.",
                );
            }
            crate::jobs::SubmitOutcome::QueueFull => {
                self.toasts.push(
                    crate::ui::components::toast::ToastKind::Error,
                    "Antrean penuh",
                    "Tunggu beberapa operasi selesai.",
                );
            }
        }
    }

    fn apply_theme_preference(&mut self, ctx: &egui::Context, pref: ThemePreference) {
        let theme = match pref {
            ThemePreference::Dark => egui::Theme::Dark,
            ThemePreference::Light => egui::Theme::Light,
            ThemePreference::System => ctx.system_theme().unwrap_or(egui::Theme::Light),
        };
        ctx.set_visuals(match theme {
            egui::Theme::Dark => egui::Visuals::dark(),
            egui::Theme::Light => egui::Visuals::light(),
        });
        if let Err(e) = self.store.set_theme(pref) {
            self.toasts.push(
                crate::ui::components::toast::ToastKind::Error,
                "Pengaturan tema gagal disimpan",
                e,
            );
        }
        ctx.request_repaint();
    }

    fn finish_job(&mut self, id: JobId) {
        // Job preflight multi-output: bukan operasi pengguna, tidak dicatat di riwayat.
        if let Some((title, spec)) = self.pending_preflight.remove(&id) {
            let Some(pre) = self.jobs.get(id).cloned() else {
                return;
            };
            if pre.state != JobState::Success {
                self.result = Some(Err(pre.message.unwrap_or_default()));
                self.jobs.dismiss(id);
                return;
            }
            let conflicts: Vec<PathBuf> =
                match serde_json::from_str(pre.message.as_deref().unwrap_or("[]")) {
                    Ok(v) => v,
                    Err(e) => {
                        self.result = Some(Err(format!("Rencana output tidak valid: {e}")));
                        self.jobs.dismiss(id);
                        return;
                    }
                };
            self.jobs.dismiss(id);
            if conflicts.is_empty() {
                self.enqueue_spec(spec);
            } else {
                self.pending_confirm = Some(LegacyConfirm::Multi {
                    title,
                    spec,
                    conflicts,
                });
                self.result = None;
            }
            return;
        }
        let Some(j) = self.jobs.get(id).cloned() else {
            return;
        };
        let message = j.message.clone().unwrap_or_default();
        let status = if j.state == JobState::Success {
            HistoryStatus::Success
        } else {
            HistoryStatus::Failed
        };
        let size = if !j.output_files.is_empty() {
            Some(
                j.output_files
                    .iter()
                    .filter_map(|p| std::fs::metadata(p).ok())
                    .map(|m| m.len())
                    .sum(),
            )
        } else {
            j.output
                .as_ref()
                .filter(|p| p.is_file())
                .and_then(|p| std::fs::metadata(p).ok())
                .map(|m| m.len())
        };
        let tool_id = crate::tools::tool_id_for_title(&j.title)
            .map(str::to_string)
            .unwrap_or_else(|| {
                j.key
                    .strip_prefix("legacy:")
                    .and_then(|s| s.split(':').next())
                    .unwrap_or("unknown")
                    .to_string()
            });
        let record = HistoryRecord {
            id: format!("legacy-job-{}", j.id.0),
            tool_id,
            operation_name: j.title.clone(),
            source_name: j
                .sources
                .first()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string()),
            source_path: j.sources.first().map(|p| p.display().to_string()),
            output_path: j.output.as_ref().map(|p| p.display().to_string()),
            output_files: j
                .output_files
                .iter()
                .map(|p| p.display().to_string())
                .collect(),
            status,
            timestamp: chrono::Utc::now().to_rfc3339(),
            output_size_bytes: if status == HistoryStatus::Success {
                size
            } else {
                None
            },
            message: message.clone(),
        };
        if let Err(e) = self.store.add_history(record) {
            self.toasts.push(
                crate::ui::components::toast::ToastKind::Error,
                "Riwayat gagal disimpan",
                e,
            );
        }
        self.storage = crate::ui::shell::sidebar::StorageInfo::from_history(&self.store.history);
        self.result = Some(if status == HistoryStatus::Success {
            Ok(message.clone())
        } else {
            Err(message.clone())
        });
        self.toasts.push(
            if status == HistoryStatus::Success {
                crate::ui::components::toast::ToastKind::Success
            } else {
                crate::ui::components::toast::ToastKind::Error
            },
            format!(
                "{} {}",
                j.title,
                if status == HistoryStatus::Success {
                    "selesai"
                } else {
                    "gagal"
                }
            ),
            message,
        );
    }
}

// ---------- helper UI ----------

fn section(ui: &mut egui::Ui, text: &str) {
    ui.add_space(8.0);
    ui.label(egui::RichText::new(text).strong().size(15.0));
}

fn hint(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).weak().size(12.0));
}

impl App {
    fn input_picker(
        &mut self,
        ui: &mut egui::Ui,
        btn: &str,
        filter: &str,
        exts: &[&str],
        multiple: bool,
    ) {
        if ui.button(btn).clicked() {
            self.pick_inputs(filter, exts, multiple);
        }
        if self.inputs.is_empty() {
            ui.weak("Belum ada file dipilih.");
        } else {
            for (i, p) in self.inputs.iter().enumerate() {
                ui.monospace(format!("{}. {}", i + 1, p.display()));
            }
        }
    }

    fn output_row(&mut self, ui: &mut egui::Ui, label: &str) {
        ui.horizontal(|ui| {
            ui.label(label);
            let w = (ui.available_width() - 80.0).max(160.0);
            let resp = ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(w));
            if resp.changed() {
                self.output_overridden = true;
            }
            if ui.button("Ubah...").clicked() {
                let ext = self.tool.output_ext();
                let mut d = rfd::FileDialog::new().add_filter(ext.to_uppercase(), &[ext]);
                if let Some(name) = Path::new(&self.output).file_name().and_then(|s| s.to_str()) {
                    d = d.set_file_name(name);
                }
                if let Some(dir) = Path::new(&self.output).parent() {
                    if dir.exists() {
                        d = d.set_directory(dir);
                    }
                }
                if let Some(p) = d.save_file() {
                    self.output = p.display().to_string();
                    self.output_overridden = true;
                }
            }
        });
    }

    fn out_dir_row(&mut self, ui: &mut egui::Ui, label: &str) {
        ui.horizontal(|ui| {
            ui.label(label);
            let w = (ui.available_width() - 110.0).max(160.0);
            let resp = ui.add(egui::TextEdit::singleline(&mut self.out_dir).desired_width(w));
            if resp.changed() {
                self.out_dir_overridden = true;
            }
            if ui.button("Pilih Folder...").clicked() {
                let mut d = rfd::FileDialog::new();
                if Path::new(&self.out_dir).exists() {
                    d = d.set_directory(&self.out_dir);
                }
                if let Some(p) = d.pick_folder() {
                    self.out_dir = p.display().to_string();
                    self.out_dir_overridden = true;
                }
            }
        });
    }

    fn pages_row(&mut self, ui: &mut egui::Ui, label: &str, hint_text: &str) {
        ui.horizontal(|ui| {
            ui.label(label);
            ui.add(
                egui::TextEdit::singleline(&mut self.pages)
                    .hint_text(hint_text)
                    .desired_width(220.0),
            );
        });
        hint(ui, "Kosongkan untuk semua halaman. Contoh: 1,3,5-8");
    }

    pub(crate) fn shell_tool(
        &mut self,
        ui: &mut egui::Ui,
        tool: Tool,
    ) -> Option<Result<JobSpec, String>> {
        if self.tool != tool {
            self.reset_for_tool(tool);
        }
        self.show_tool_fields(ui).then(|| self.build_job())
    }

    fn show_tool(&mut self, ui: &mut egui::Ui) {
        if self.show_tool_fields(ui) {
            self.run_tool();
        }
        self.show_tool_result(ui);
    }

    fn show_tool_fields(&mut self, ui: &mut egui::Ui) -> bool {
        ui.heading(self.tool.title());
        ui.add_space(2.0);
        ui.label(self.tool.desc());
        ui.separator();

        match self.tool {
            Tool::MergePdf => {
                section(ui, "File PDF (minimal 2)");
                self.input_picker(ui, "Pilih Beberapa PDF...", "PDF", &["pdf"], true);
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
                hint(
                    ui,
                    "Urutan penggabungan mengikuti urutan file yang dipilih.",
                );
            }
            Tool::SplitPdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Mode pemisahan");
                egui::ComboBox::from_id_source("split_mode")
                    .selected_text(match self.split_mode {
                        0 => "Setiap halaman jadi 1 file",
                        1 => "Berdasarkan rentang halaman",
                        _ => "Setiap N halaman",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.split_mode, 0, "Setiap halaman jadi 1 file");
                        ui.selectable_value(&mut self.split_mode, 1, "Berdasarkan rentang halaman");
                        ui.selectable_value(&mut self.split_mode, 2, "Setiap N halaman");
                    });
                if self.split_mode == 1 {
                    ui.horizontal(|ui| {
                        ui.label("Rentang:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.ranges)
                                .hint_text("1-3,4-6")
                                .desired_width(200.0),
                        );
                    });
                    hint(ui, "Setiap rentang dipisah koma menjadi satu file.");
                } else if self.split_mode == 2 {
                    ui.horizontal(|ui| {
                        ui.label("N:");
                        ui.add(
                            egui::DragValue::new(&mut self.chunk)
                                .range(1..=500)
                                .suffix(" halaman"),
                        );
                    });
                }
                section(ui, "Output");
                self.out_dir_row(ui, "Folder output:");
                hint(ui, "File hasil: <nama>_hal1.pdf, <nama>_hal2.pdf, ...");
            }
            Tool::RemovePages | Tool::ExtractPages => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Halaman");
                self.pages_row(ui, "Halaman:", "contoh: 2,4,6-8");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::OrganizePdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Urutan halaman baru");
                ui.horizontal(|ui| {
                    ui.label("Urutan:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.order)
                            .hint_text("contoh: 3,1,2,4-6")
                            .desired_width(220.0),
                    );
                });
                hint(ui, "Tulis nomor halaman sesuai urutan yang diinginkan. Rentang (a-b) diperbolehkan.");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::ScanToPdf => {
                section(ui, "File gambar hasil scan");
                self.input_picker(
                    ui,
                    "Pilih Satu atau Beberapa Gambar...",
                    "Gambar",
                    &["jpg", "jpeg", "png", "bmp", "webp", "tif", "tiff"],
                    true,
                );
                ui.checkbox(&mut self.grayscale, "Efek scan hitam-putih (grayscale)");
                hint(
                    ui,
                    "Pilih beberapa gambar sekaligus (Ctrl/Shift) untuk digabung menjadi satu PDF. Setiap gambar diletakkan di halaman A4 dengan margin 24 pt, mengikuti urutan file.",
                );
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::CompressPdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
                hint(ui, "Kompresi lossless: stream di-flate ulang dengan kompresi maksimal, objek tak terpakai & metadata dibuang.");
            }
            Tool::RepairPdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
                hint(ui, "Cocok untuk PDF yang gagal dibuka karena tabel xref/objek rusak ringan. PDF dengan password tidak bisa diperbaiki di sini.");
            }
            Tool::OcrPdf => {
                section(ui, "File PDF hasil scan");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                ui.horizontal(|ui| {
                    ui.label("Bahasa OCR:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.lang)
                            .hint_text("eng / ind / eng+ind")
                            .desired_width(160.0),
                    );
                });
                hint(ui, "Kode bahasa Tesseract, contoh: eng, ind, eng+ind.");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
                hint(ui, "Butuh Tesseract OCR terpasang di komputer (gratis, lokal). Jika belum ada, aplikasi akan menampilkan panduan pemasangan.");
            }
            Tool::JpgToPdf => {
                section(ui, "File gambar");
                self.input_picker(
                    ui,
                    "Pilih Satu atau Beberapa Gambar...",
                    "Gambar",
                    &["jpg", "jpeg", "png", "bmp", "webp"],
                    true,
                );
                hint(
                    ui,
                    "Pilih beberapa gambar sekaligus (Ctrl/Shift) untuk digabung menjadi satu PDF. Setiap gambar menjadi satu halaman.",
                );
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::WordToPdf => {
                section(ui, "File Word");
                self.input_picker(
                    ui,
                    "Pilih Satu atau Beberapa Dokumen Word...",
                    "Word",
                    &["docx", "doc"],
                    true,
                );
                hint(
                    ui,
                    "Pilih beberapa file sekaligus (Ctrl/Shift) untuk digabung menjadi satu PDF sesuai urutan file.",
                );
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
                hint(ui, "Jika LibreOffice terpasang, konversi mempertahankan format. Jika tidak, teks diekstrak ke PDF sederhana.");
            }
            Tool::PptToPdf => {
                section(ui, "File PowerPoint");
                self.input_picker(
                    ui,
                    "Pilih Satu atau Beberapa Presentasi...",
                    "PowerPoint",
                    &["pptx", "ppt"],
                    true,
                );
                hint(
                    ui,
                    "Pilih beberapa file sekaligus (Ctrl/Shift) untuk digabung menjadi satu PDF sesuai urutan file.",
                );
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
                hint(ui, "Jika LibreOffice terpasang, konversi mempertahankan format. Jika tidak, teks per slide diekstrak ke PDF sederhana.");
            }
            Tool::ExcelToPdf => {
                section(ui, "File Excel");
                self.input_picker(
                    ui,
                    "Pilih Satu atau Beberapa Spreadsheet...",
                    "Excel",
                    &["xlsx", "xls"],
                    true,
                );
                hint(
                    ui,
                    "Pilih beberapa file sekaligus (Ctrl/Shift) untuk digabung menjadi satu PDF sesuai urutan file.",
                );
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
                hint(ui, "Jika LibreOffice terpasang, konversi mempertahankan format. Jika tidak, teks sel diekstrak ke PDF sederhana.");
            }
            Tool::HtmlToPdf => {
                section(ui, "File HTML");
                self.input_picker(
                    ui,
                    "Pilih Satu atau Beberapa File HTML...",
                    "HTML",
                    &["html", "htm"],
                    true,
                );
                hint(
                    ui,
                    "Pilih beberapa file sekaligus (Ctrl/Shift) untuk digabung menjadi satu PDF sesuai urutan file.",
                );
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
                hint(ui, "Memakai Microsoft Edge/Google Chrome mode headless (tanpa membuka jendela). Fallback: teks biasa.");
            }
            Tool::PdfToJpg => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Pengaturan gambar");
                ui.horizontal(|ui| {
                    ui.label("Resolusi:");
                    ui.add(
                        egui::DragValue::new(&mut self.dpi)
                            .range(36..=600)
                            .suffix(" DPI"),
                    );
                    ui.label("Kualitas JPG:");
                    ui.add(
                        egui::DragValue::new(&mut self.quality)
                            .range(1..=100)
                            .suffix(" %"),
                    );
                });
                ui.checkbox(&mut self.grayscale, "Hitam-putih (grayscale)");
                section(ui, "Output");
                self.out_dir_row(ui, "Folder output:");
                hint(ui, "File hasil: <nama>_hal01.jpg, <nama>_hal02.jpg, ...");
            }
            Tool::PdfToWord | Tool::PdfToPpt | Tool::PdfToExcel => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
                hint(ui, "Konversi ini mengekspor teks (hasil ekstraksi lopdf). Gambar, tabel, dan tata letak asli tidak dipertahankan.");
            }
            Tool::PdfToPdfA => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
                hint(ui, "Memerlukan Ghostscript (PDF_STUDIO_GHOSTSCRIPT). Gunakan validator PDF/A-1b untuk memeriksa konformitas dokumen hasil.");
            }
            Tool::RotatePdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Pengaturan rotasi");
                self.pages_row(ui, "Halaman:", "kosong = semua");
                ui.horizontal(|ui| {
                    ui.label("Putar:");
                    egui::ComboBox::from_id_source("rotate_angle")
                        .selected_text(format!("{}° searah jarum jam", self.rotate_angle))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.rotate_angle, 90, "90°");
                            ui.selectable_value(&mut self.rotate_angle, 180, "180°");
                            ui.selectable_value(&mut self.rotate_angle, 270, "270°");
                        });
                });
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::AddPageNumbers => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Pengaturan nomor halaman");
                self.pages_row(ui, "Halaman:", "kosong = semua");
                ui.horizontal(|ui| {
                    egui::ComboBox::new("pn_pos", "Posisi:")
                        .selected_text(
                            ["Bawah tengah", "Bawah kanan", "Atas tengah", "Atas kanan"]
                                [self.pn_pos.min(3)],
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.pn_pos, 0, "Bawah tengah");
                            ui.selectable_value(&mut self.pn_pos, 1, "Bawah kanan");
                            ui.selectable_value(&mut self.pn_pos, 2, "Atas tengah");
                            ui.selectable_value(&mut self.pn_pos, 3, "Atas kanan");
                        });
                });
                ui.horizontal(|ui| {
                    egui::ComboBox::new("pn_format", "Format:")
                        .selected_text(
                            ["1", "Halaman 1", "1 / N", "Halaman 1 dari N"][self.pn_format.min(3)],
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.pn_format, 0, "1");
                            ui.selectable_value(&mut self.pn_format, 1, "Halaman 1");
                            ui.selectable_value(&mut self.pn_format, 2, "1 / N");
                            ui.selectable_value(&mut self.pn_format, 3, "Halaman 1 dari N");
                        });
                });
                ui.horizontal(|ui| {
                    ui.label("Mulai dari:");
                    ui.add(egui::DragValue::new(&mut self.start_number).range(0..=100000));
                    ui.label("Ukuran font:");
                    ui.add(
                        egui::DragValue::new(&mut self.font_size)
                            .range(4.0..=72.0)
                            .speed(0.5)
                            .suffix(" pt"),
                    );
                });
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::AddWatermark => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Pengaturan watermark");
                self.pages_row(ui, "Halaman:", "kosong = semua");
                ui.horizontal(|ui| {
                    ui.label("Teks:");
                    ui.add(egui::TextEdit::singleline(&mut self.text).desired_width(280.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Ukuran font:");
                    ui.add(
                        egui::DragValue::new(&mut self.font_size)
                            .range(8.0..=200.0)
                            .speed(0.5)
                            .suffix(" pt"),
                    );
                    ui.label("Warna:");
                    ui.color_edit_button_rgb(&mut self.color);
                });
                ui.add(
                    egui::Slider::new(&mut self.opacity, 0.05..=1.0)
                        .text("Transparansi (0 = transparan, 1 = pekat)"),
                );
                ui.add(
                    egui::Slider::new(&mut self.angle, 0.0..=90.0)
                        .text("Sudut miring")
                        .suffix("°"),
                );
                hint(ui, "Sudut 0° = teks horizontal di tengah halaman. Sudut lain = teks miring diagonal.");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::EditPdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Teks yang ditambahkan");
                ui.horizontal(|ui| {
                    ui.label("Halaman:");
                    ui.add(egui::DragValue::new(&mut self.edit_page).range(1..=100000));
                });
                ui.add(
                    egui::TextEdit::multiline(&mut self.text)
                        .desired_rows(3)
                        .desired_width(f32::INFINITY),
                );
                ui.horizontal(|ui| {
                    ui.label("Posisi X:");
                    ui.add(
                        egui::DragValue::new(&mut self.x)
                            .range(0.0..=5000.0)
                            .suffix(" pt"),
                    );
                    ui.label("Y (dari bawah):");
                    ui.add(
                        egui::DragValue::new(&mut self.y)
                            .range(0.0..=5000.0)
                            .suffix(" pt"),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Ukuran font:");
                    ui.add(
                        egui::DragValue::new(&mut self.font_size)
                            .range(4.0..=200.0)
                            .speed(0.5)
                            .suffix(" pt"),
                    );
                    ui.label("Warna:");
                    ui.color_edit_button_rgb(&mut self.color);
                });
                hint(ui, "Titik (0,0) adalah sudut kiri bawah halaman. Teks memakai font Helvetica (karakter non-ASCII diganti '?').");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::CropPdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Margin yang dipangkas (point; 72 pt = 1 inci)");
                self.pages_row(ui, "Halaman:", "kosong = semua");
                egui::Grid::new("crop_grid")
                    .num_columns(2)
                    .spacing([16.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("Kiri:");
                        ui.add(
                            egui::DragValue::new(&mut self.margins[0])
                                .range(0.0..=2000.0)
                                .suffix(" pt"),
                        );
                        ui.end_row();
                        ui.label("Bawah:");
                        ui.add(
                            egui::DragValue::new(&mut self.margins[1])
                                .range(0.0..=2000.0)
                                .suffix(" pt"),
                        );
                        ui.end_row();
                        ui.label("Kanan:");
                        ui.add(
                            egui::DragValue::new(&mut self.margins[2])
                                .range(0.0..=2000.0)
                                .suffix(" pt"),
                        );
                        ui.end_row();
                        ui.label("Atas:");
                        ui.add(
                            egui::DragValue::new(&mut self.margins[3])
                                .range(0.0..=2000.0)
                                .suffix(" pt"),
                        );
                        ui.end_row();
                    });
                ui.checkbox(
                    &mut self.crop_mediabox,
                    "Pangkas MediaBox juga (bukan hanya CropBox)",
                );
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::UnlockPdf => {
                section(ui, "File PDF terkunci");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Password");
                ui.horizontal(|ui| {
                    ui.label("Password:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.password)
                            .password(true)
                            .desired_width(240.0),
                    );
                });
                hint(ui, "Masukkan password user atau owner yang benar. Hasil berupa PDF tanpa enkripsi.");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::ProtectPdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Password");
                ui.horizontal(|ui| {
                    ui.label("Password pengguna:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.password)
                            .password(true)
                            .desired_width(240.0),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Password owner (opsional):");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.owner_password)
                            .password(true)
                            .desired_width(200.0),
                    );
                });
                hint(ui, "Enkripsi RC4 128-bit (PDF 1.4). Password pengguna diperlukan untuk membuka file.");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::SignPdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(
                    ui,
                    "Tanda tangan (gambar PNG/JPG, latar transparan lebih bagus)",
                );
                if ui.button("Pilih Gambar Tanda Tangan...").clicked() {
                    let mut d =
                        rfd::FileDialog::new().add_filter("Gambar", &["png", "jpg", "jpeg"]);
                    if let Some(dir) = self.inputs.first().and_then(|p| p.parent()) {
                        if dir.exists() {
                            d = d.set_directory(dir);
                        }
                    }
                    if let Some(p) = d.pick_file() {
                        self.signature = Some(p);
                    }
                }
                if let Some(sig) = &self.signature {
                    ui.monospace(sig.display().to_string());
                } else {
                    ui.weak("Belum ada gambar tanda tangan dipilih.");
                }
                ui.horizontal(|ui| {
                    ui.label("Halaman (0 = terakhir):");
                    ui.add(egui::DragValue::new(&mut self.sign_page).range(0..=100000));
                    ui.label("Lebar:");
                    ui.add(
                        egui::DragValue::new(&mut self.sign_width)
                            .range(30.0..=600.0)
                            .suffix(" pt"),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Nama (opsional):");
                    ui.add(egui::TextEdit::singleline(&mut self.subtext).desired_width(240.0));
                });
                hint(ui, "Tanda tangan ditempatkan di kanan bawah halaman. Ini tanda tangan visual, bukan tanda tangan digital tersertifikasi (PKI).");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::ComparePdf => {
                section(ui, "Dua file PDF");
                self.input_picker(ui, "Pilih 2 PDF...", "PDF", &["pdf"], true);
                section(ui, "Laporan");
                self.output_row(ui, "Simpan laporan ke:");
                hint(ui, "Perbandingan berbasis teks hasil ekstraksi (bukan perbandingan piksel). Perbedaan ditampilkan di bawah dan disimpan ke file .txt.");
            }
            Tool::RedactPdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Area yang dihitamkan");
                ui.horizontal(|ui| {
                    ui.label("Halaman:");
                    ui.add(egui::DragValue::new(&mut self.edit_page).range(1..=100000));
                });
                egui::Grid::new("redact_grid")
                    .num_columns(2)
                    .spacing([16.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("X (dari kiri):");
                        ui.add(
                            egui::DragValue::new(&mut self.x)
                                .range(0.0..=5000.0)
                                .suffix(" pt"),
                        );
                        ui.end_row();
                        ui.label("Y (dari atas):");
                        ui.add(
                            egui::DragValue::new(&mut self.y)
                                .range(0.0..=5000.0)
                                .suffix(" pt"),
                        );
                        ui.end_row();
                        ui.label("Lebar:");
                        ui.add(
                            egui::DragValue::new(&mut self.width)
                                .range(1.0..=5000.0)
                                .suffix(" pt"),
                        );
                        ui.end_row();
                        ui.label("Tinggi:");
                        ui.add(
                            egui::DragValue::new(&mut self.height)
                                .range(1.0..=5000.0)
                                .suffix(" pt"),
                        );
                        ui.end_row();
                    });
                hint(ui, "PDF hasil dirasterisasi (disimpan sebagai gambar) agar teks di bawah kotak hitam benar-benar terhapus. Ukuran file bisa membesar dan teks tidak lagi bisa dipilih.");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::CreateForms => {
                section(ui, "Isi formulir");
                ui.horizontal(|ui| {
                    ui.label("Judul:");
                    ui.add(egui::TextEdit::singleline(&mut self.form_title).desired_width(320.0));
                });
                ui.label("Nama field (satu per baris):");
                ui.add(
                    egui::TextEdit::multiline(&mut self.form_fields)
                        .desired_rows(7)
                        .desired_width(f32::INFINITY),
                );
                hint(ui, "Menghasilkan formulir PDF statis berisi label dan kotak isian kosong (belum field interaktif yang bisa diketik di PDF viewer).");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::ValidatePdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                hint(
                    ui,
                    "Tidak perlu file output. Hasil validasi ditampilkan di bawah.",
                );
            }
            Tool::TranslatePdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Bahasa");
                ui.horizontal(|ui| {
                    ui.label("Dari:");
                    egui::ComboBox::from_id_source("trans_from")
                        .selected_text(if self.trans_from == "en" {
                            "Inggris (en)"
                        } else {
                            "Indonesia (id)"
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.trans_from,
                                "en".to_string(),
                                "Inggris (en)",
                            );
                            ui.selectable_value(
                                &mut self.trans_from,
                                "id".to_string(),
                                "Indonesia (id)",
                            );
                        });
                    if ui.button("⇄ Tukar").clicked() {
                        std::mem::swap(&mut self.trans_from, &mut self.trans_to);
                    }
                    ui.label("Ke:");
                    egui::ComboBox::from_id_source("trans_to")
                        .selected_text(if self.trans_to == "id" {
                            "Indonesia (id)"
                        } else {
                            "Inggris (en)"
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.trans_to,
                                "id".to_string(),
                                "Indonesia (id)",
                            );
                            ui.selectable_value(
                                &mut self.trans_to,
                                "en".to_string(),
                                "Inggris (en)",
                            );
                        });
                });
                if self.trans_from == self.trans_to {
                    ui.colored_label(
                        egui::Color32::from_rgb(255, 170, 120),
                        "Bahasa sumber dan tujuan sama — pilih bahasa berbeda.",
                    );
                }
                let argos_ok = self.env.status().argos == Some(true);
                if argos_ok {
                    hint(ui, "Mesin: Argos Translate offline (terdeteksi). Model bahasa terpasang: en ↔ id.");
                } else {
                    ui.colored_label(
                        egui::Color32::from_rgb(255, 160, 120),
                        "Argos Translate tidak terdeteksi. Pasang sesuai README (folder C:\\Users\\<nama>\\pdf-studio-tools\\argos).",
                    );
                }
                hint(ui, "Teks PDF diekstrak, diterjemahkan offline, lalu ditulis ke PDF baru. Tata letak, gambar, dan format asli tidak dipertahankan. Untuk PDF hasil scan, jalankan OCR PDF dulu.");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
        }

        ui.add_space(14.0);
        let btn = egui::Button::new(egui::RichText::new("Jalankan").strong().size(16.0))
            .min_size(egui::vec2(180.0, 40.0));
        ui.add(btn).clicked()
    }

    fn show_tool_result(&self, ui: &mut egui::Ui) {
        if let Some(res) = &self.result {
            ui.add_space(10.0);
            ui.separator();
            let (color, title, body) = match res {
                Ok(msg) => (
                    egui::Color32::from_rgb(120, 230, 140),
                    "Berhasil",
                    msg.as_str(),
                ),
                Err(e) => (egui::Color32::from_rgb(255, 130, 130), "Gagal", e.as_str()),
            };
            ui.label(egui::RichText::new(title).strong().color(color).size(15.0));
            egui::Frame::group(ui.style()).show(ui, |ui| {
                egui::ScrollArea::both().max_height(320.0).show(ui, |ui| {
                    ui.monospace(body);
                });
            });
        }
    }
}

impl eframe::App for App {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.jobs.shutdown(std::time::Duration::from_millis(2000));
        crate::cleanup::remove_all_registered();
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        for id in self.jobs.poll() {
            self.finish_job(id);
        }
        if self.jobs.is_busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(33));
        }
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(225.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_space(6.0);
                    ui.heading("PDF Studio");
                    ui.label(
                        egui::RichText::new("Lokal • Rust • Gratis")
                            .weak()
                            .size(12.0),
                    );
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Tema").weak().size(10.0));
                        for (label, pref) in [
                            ("System", ThemePreference::System),
                            ("Light", ThemePreference::Light),
                            ("Dark", ThemePreference::Dark),
                        ] {
                            let selected = self.store.config.theme == pref;
                            if ui.selectable_label(selected, label).clicked() && !selected {
                                self.apply_theme_preference(ui.ctx(), pref);
                            }
                        }
                    });
                    let folder_label = self
                        .store
                        .config
                        .default_export_folder
                        .as_deref()
                        .unwrap_or("Folder sumber");
                    ui.label(
                        egui::RichText::new(format!("Simpan ke: {folder_label}"))
                            .weak()
                            .size(10.0),
                    );
                    let storage_caption = self.storage.caption.clone();
                    ui.label(
                        egui::RichText::new(format!("Penyimpanan olahan: {storage_caption}"))
                            .weak()
                            .size(10.0),
                    );
                    if ui.small_button("Folder ekspor default...").clicked() {
                        let mut d = rfd::FileDialog::new();
                        if let Some(path) = self.store.config.default_export_folder.as_deref() {
                            d = d.set_directory(path);
                        }
                        if let Some(path) = d.pick_folder() {
                            if let Err(e) = crate::store::export::validate_output_dir(&path) {
                                self.result = Some(Err(e));
                            } else if let Err(e) = self.store.set_default_export_folder(Some(&path))
                            {
                                self.result = Some(Err(e));
                            } else {
                                self.refresh_output();
                            }
                        }
                    }
                    if ui.small_button("Gunakan folder sumber").clicked() {
                        if let Err(e) = self.store.set_default_export_folder(None) {
                            self.result = Some(Err(e));
                        } else {
                            self.refresh_output();
                        }
                    }
                    ui.separator();
                    let mut clicked: Option<Tool> = None;
                    for (group, tools) in GROUPS {
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(*group)
                                .strong()
                                .color(egui::Color32::from_rgb(130, 180, 255)),
                        );
                        for t in tools.iter() {
                            let selected = self.tool == *t;
                            if ui.selectable_label(selected, t.title()).clicked() {
                                clicked = Some(*t);
                            }
                        }
                    }
                    ui.add_space(12.0);
                    ui.separator();
                    // Status komponen dari cache (dideteksi sekali di thread latar).
                    let env = self.env.status();
                    let status = [
                        ("pdfium.dll", env.pdfium),
                        ("Tesseract (OCR)", env.tesseract),
                        ("LibreOffice (Office)", env.soffice),
                        ("Argos (Translate)", env.argos),
                    ];
                    for (name, found) in status {
                        let (text, color) = match found {
                            None => (format!("{name}: memeriksa..."), egui::Color32::GRAY),
                            Some(true) => (
                                format!("{name}: OK"),
                                egui::Color32::from_rgb(120, 220, 140),
                            ),
                            Some(false) => (
                                format!("{name}: tidak ada"),
                                egui::Color32::from_rgb(255, 160, 120),
                            ),
                        };
                        ui.label(egui::RichText::new(text).size(11.0).color(color));
                    }
                    if ui.small_button("Cek ulang").clicked() {
                        self.env.refresh(ui.ctx());
                    }
                    if let Some(t) = clicked {
                        if t != self.tool {
                            self.reset_for_tool(t);
                        }
                    }
                });
            });
        // JobPanel (F4) di legacy UI: operasi 32 tool kini memakai worker thread.
        let job_refs = self.jobs.jobs();
        let mut job_actions = Vec::new();
        let mut jobpanel_h = 0.0;
        let palette = if ctx.style().visuals.dark_mode {
            crate::ui::theme::Palette::dark()
        } else {
            crate::ui::theme::Palette::light()
        };
        if !job_refs.is_empty() {
            egui::TopBottomPanel::bottom("legacy_job_panel")
                .resizable(false)
                .exact_height(190.0)
                .show(ctx, |ui| {
                    jobpanel_h = ui.max_rect().height();
                    job_actions = crate::ui::components::job_panel::job_panel_contents(
                        ui,
                        &palette,
                        &job_refs,
                        &self.expanded_jobs,
                        std::time::Instant::now(),
                    )
                    .actions;
                });
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.show_tool(ui);
                    ui.add_space(24.0);
                });
        });

        for action in job_actions {
            match action {
                crate::ui::components::job_panel::JobPanelAction::Dismiss(id) => {
                    self.jobs.dismiss(id);
                    self.expanded_jobs.remove(&id);
                }
                crate::ui::components::job_panel::JobPanelAction::DismissAllFinished => {
                    self.jobs.dismiss_finished();
                    self.expanded_jobs.clear();
                }
                crate::ui::components::job_panel::JobPanelAction::RemoveQueued(id) => {
                    self.jobs.remove_queued(id);
                }
                crate::ui::components::job_panel::JobPanelAction::Reveal(path) => {
                    if let Err(e) = crate::platform::reveal_in_explorer(&path) {
                        self.toasts.push(
                            crate::ui::components::toast::ToastKind::Error,
                            "Tidak bisa menampilkan lokasi",
                            e,
                        );
                    }
                }
                crate::ui::components::job_panel::JobPanelAction::CopyMessage(m) => {
                    ctx.copy_text(m);
                }
                crate::ui::components::job_panel::JobPanelAction::ToggleDetail(id) => {
                    if !self.expanded_jobs.remove(&id) {
                        self.expanded_jobs.insert(id);
                    }
                }
            }
        }

        if let Some(pending) = self.pending_confirm.clone() {
            use crate::ui::components::confirm::{ConfirmChoice, ConfirmDialog};
            let (dialog_id, dialog) = match &pending {
                LegacyConfirm::Single { title, spec } => {
                    let path = spec
                        .output_file()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default();
                    (
                        "legacy-overwrite",
                        ConfirmDialog {
                            title: "File keluaran sudah ada".into(),
                            message: format!("“{title}” akan mengganti file yang sudah ada. Tindakan ini tidak bisa dibatalkan."),
                            detail: Some(path),
                            confirm_label: "Timpa file".into(),
                            alt_label: Some("Simpan sebagai nama baru".into()),
                            cancel_label: "Batal".into(),
                            danger: true,
                        },
                    )
                }
                LegacyConfirm::Multi {
                    title, conflicts, ..
                } => {
                    let lines = conflicts
                        .iter()
                        .take(8)
                        .map(|p| p.display().to_string())
                        .collect::<Vec<_>>()
                        .join("\n");
                    let more = if conflicts.len() > 8 {
                        format!("\n… dan {} file lainnya", conflicts.len() - 8)
                    } else {
                        String::new()
                    };
                    (
                        "legacy-multi-overwrite",
                        ConfirmDialog {
                            title: "Beberapa file keluaran sudah ada".into(),
                            message: format!(
                                "{} file akan tertimpa oleh operasi “{}”. Pilih tindakan.",
                                conflicts.len(),
                                title
                            ),
                            detail: Some(format!("{lines}{more}")),
                            confirm_label: "Timpa semua".into(),
                            alt_label: Some("Folder baru".into()),
                            cancel_label: "Batal".into(),
                            danger: true,
                        },
                    )
                }
            };
            if let Some(choice) =
                crate::ui::components::confirm::show_confirm(ctx, &palette, dialog_id, &dialog)
                    .choice
            {
                self.pending_confirm = None;
                match (pending, choice) {
                    (LegacyConfirm::Single { spec, .. }, ConfirmChoice::Confirm) => {
                        self.enqueue_spec(spec)
                    }
                    (LegacyConfirm::Single { spec, .. }, ConfirmChoice::Alt) => {
                        if let Some(p) = spec.output_file().map(overwrite::unique_path) {
                            self.enqueue_spec(spec.with_output_file(p));
                        }
                    }
                    (LegacyConfirm::Single { .. }, ConfirmChoice::Cancel) => {}
                    (
                        LegacyConfirm::Multi {
                            title,
                            spec,
                            conflicts,
                        },
                        ConfirmChoice::Confirm,
                    ) => self.submit_multi_with_backup(&title, spec, conflicts),
                    (LegacyConfirm::Multi { spec, .. }, ConfirmChoice::Alt) => {
                        if let Some(dir) = spec.output_dir().map(overwrite::unique_directory) {
                            let parent_ok = dir
                                .parent()
                                .map(crate::store::export::validate_output_dir)
                                .unwrap_or(Ok(()));
                            if let Err(e) = parent_ok {
                                self.result = Some(Err(e));
                            } else {
                                self.enqueue_spec(spec.with_output_dir(dir));
                            }
                        }
                    }
                    (LegacyConfirm::Multi { .. }, ConfirmChoice::Cancel) => {
                        self.toasts.push(
                            crate::ui::components::toast::ToastKind::Info,
                            "Dibatalkan",
                            "File keluaran yang sudah ada tidak diubah.",
                        );
                    }
                }
            }
        }
        crate::ui::components::toast::show_toasts(ctx, &palette, &mut self.toasts, jobpanel_h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_page_numbers_custom_config_maps_exactly_to_job_spec() {
        let dir =
            std::env::temp_dir().join(format!("pdfstudio_page_numbers_job_{}", std::process::id()));
        let store = StoreManager::load_from(dir.clone());
        let mut app = App::with_context(&egui::Context::default(), store);
        app.reset_for_tool(Tool::AddPageNumbers);
        app.replace_inputs(vec![dir.join("custom.pdf")]);
        app.pages = "2".into();
        app.pn_pos = 3;
        app.pn_format = 1;
        app.start_number = 7;
        app.font_size = 10.0;
        app.output_overridden = true;
        app.output = dir.join("custom_nomor.pdf").to_string_lossy().into_owned();

        match app.build_job().unwrap() {
            JobSpec::PageNumbers {
                pages,
                pos,
                format,
                start,
                size,
                ..
            } => {
                assert_eq!(pages, "2");
                assert_eq!(pos, 3);
                assert_eq!(format, 1);
                assert_eq!(start, 7);
                assert_eq!(size, 10.0);
            }
            other => panic!("unexpected JobSpec: {other:?}"),
        }
    }

    #[test]
    fn compare_rejects_picker_selection_with_more_than_two_files() {
        let dir = std::env::temp_dir().join(format!("pdfstudio_compare_{}", std::process::id()));
        let store = StoreManager::load_from(dir.clone());
        let mut app = App::with_context(&egui::Context::default(), store);
        app.reset_for_tool(Tool::ComparePdf);
        app.replace_inputs(vec![dir.join("a.pdf"), dir.join("b.pdf")]);
        assert!(app.build_job().is_ok());
        app.replace_inputs(vec![
            dir.join("a.pdf"),
            dir.join("b.pdf"),
            dir.join("c.pdf"),
        ]);
        assert_eq!(
            app.build_job().err().as_deref(),
            Some("Pilih tepat 2 file PDF untuk dibandingkan.")
        );
    }

    #[test]
    fn word_and_html_multiselect_map_to_combined_jobspec_in_order() {
        let dir =
            std::env::temp_dir().join(format!("pdfstudio_multiselect_{}", std::process::id()));
        let store = StoreManager::load_from(dir.clone());
        let mut app = App::with_context(&egui::Context::default(), store);

        for (tool, ext) in [
            (Tool::WordToPdf, "docx"),
            (Tool::PptToPdf, "pptx"),
            (Tool::ExcelToPdf, "xlsx"),
            (Tool::HtmlToPdf, "html"),
        ] {
            app.reset_for_tool(tool);
            assert!(
                app.build_job().is_err(),
                "{tool:?} tanpa input harus ditolak"
            );
            let picked: Vec<PathBuf> = (1..=8)
                .map(|i| dir.join(format!("berkas_{i}.{ext}")))
                .collect();
            app.replace_inputs(picked.clone());
            let spec = app.build_job().unwrap();
            match (tool, spec) {
                (Tool::HtmlToPdf, JobSpec::HtmlToPdf { inputs, out }) => {
                    assert_eq!(inputs, picked);
                    assert!(out.to_string_lossy().ends_with("berkas_1.pdf"));
                }
                (
                    Tool::WordToPdf | Tool::PptToPdf | Tool::ExcelToPdf,
                    JobSpec::OfficeToPdf { inputs, out },
                ) => {
                    assert_eq!(inputs, picked);
                    assert!(out.to_string_lossy().ends_with("berkas_1.pdf"));
                }
                (_, other) => panic!("{tool:?} menghasilkan JobSpec tak terduga: {other:?}"),
            }
        }
    }
}
