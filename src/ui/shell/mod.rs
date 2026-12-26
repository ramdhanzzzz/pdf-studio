// Application shell: sidebar + top bar + area konten + routing + tema + umpan balik job (F4).
// Dijalankan sebagai UI default PDF Studio; `--legacy` memilih UI lama untuk fallback.
use super::assets::Assets;
use super::components::button::UiButton;
use super::components::confirm::{show_confirm, ConfirmChoice, ConfirmDialog, ConfirmOut};
use super::components::divider::divider;
use super::components::job_panel::{job_panel_contents, JobPanelAction};
use super::components::search::search_id;
use super::components::toast::{show_toasts, ToastKind, ToastQueue};
use super::components::track_input_modality;
use super::fonts::{self, rich, size, Weight};
use super::shot::ShotDriver;
use super::theme::{self, Palette, ThemeMode};
use crate::jobs::{summary_text, JobId, JobInfo, JobRequest, JobRunner, JobState, SubmitOutcome};
use crate::overwrite::{self, OutputCheck};
use crate::store::{AppConfig, HistoryRecord, HistoryStatus, StoreManager, ThemePreference};
use crate::tools::JobSpec;
use eframe::egui::{self, Align2, Context, Frame, Id, Key, Margin, Modifiers, Order, Rect, Stroke};
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub mod content;
pub mod demo;
pub mod devpanel;
pub mod page;
pub mod sidebar;
pub mod topbar;

pub use page::Page;

pub const SIDEBAR_W: f32 = 232.0;
pub const TOPBAR_H: f32 = 72.0;
pub const CONTENT_LEFT: i8 = 38;
pub const CONTENT_RIGHT: i8 = 35;
pub const CONTENT_MAX: f32 = 1136.0;
/// Ukuran jendela awal dan minimum (shell).
pub const WINDOW_DEFAULT: [f32; 2] = [1280.0, 800.0];
pub const WINDOW_MIN: [f32; 2] = [900.0, 600.0];

pub struct ShellOptions {
    pub mode: Option<ThemeMode>,
    pub page: Page,
    pub shot: Option<PathBuf>,
    /// Buka popover bantuan sejak awal (untuk screenshot).
    pub help_open: bool,
    /// Job contoh yang dijalankan otomatis saat start (`heavy,quick,fail,panic,overwrite`) — untuk screenshot/uji.
    pub demo: Vec<String>,
    /// Tunda pengambilan screenshot (detik).
    pub shot_delay: f64,
    /// Buka file PDF ini di ruang kerja Edit PDF saat start (`--open=<path>`).
    pub open_pdf: Option<PathBuf>,
}

impl Default for ShellOptions {
    fn default() -> Self {
        Self {
            mode: None,
            page: Page::Dashboard,
            shot: None,
            help_open: false,
            demo: Vec::new(),
            shot_delay: 0.0,
            open_pdf: None,
        }
    }
}

/// Rect elemen-elemen shell pada frame terakhir (untuk tes tata letak).
#[derive(Clone, Debug)]
pub struct LayoutReport {
    pub screen: Rect,
    pub sidebar: sidebar::SidebarOut,
    pub topbar: topbar::TopBarOut,
    pub content: content::ContentOut,
    /// Panel Proses di dasar area kanan (None bila tidak ada job yang ditampilkan).
    pub jobpanel: Option<Rect>,
    pub toasts: Option<Rect>,
    pub confirm: Option<ConfirmOut>,
}

impl Default for LayoutReport {
    fn default() -> Self {
        Self {
            screen: Rect::ZERO,
            sidebar: Default::default(),
            topbar: Default::default(),
            content: Default::default(),
            jobpanel: None,
            toasts: None,
            confirm: None,
        }
    }
}

pub mod editor;
mod workflow;

#[derive(Clone, Debug)]
enum ConfirmKind {
    /// Keluaran sudah ada: `key` opsional untuk deteksi duplikat tombol.
    Overwrite {
        title: String,
        spec: JobSpec,
        key: Option<String>,
        version: workflow::TargetVersion,
    },
    MultiOverwrite {
        title: String,
        spec: JobSpec,
        key: Option<String>,
        conflicts: workflow::ApprovedTargets,
    },
    MergeOverwrite {
        spec: JobSpec,
        version: workflow::TargetVersion,
    },
    /// Menutup aplikasi saat ada job yang masih berjalan/antre.
    Exit,
}

struct PendingConfirm {
    id: String,
    dialog: ConfirmDialog,
    kind: ConfirmKind,
}

#[derive(Clone)]
struct PendingMulti {
    title: String,
    spec: JobSpec,
    key: Option<String>,
}

pub struct Shell {
    pub mode: ThemeMode,
    pub page: Page,
    pub search: String,
    pub help_open: bool,
    /// Fokus pencarian pada frame sebelumnya (egui melepas fokus pada Esc sebelum handler kita jalan).
    search_had_focus: bool,
    search_index: usize,
    assets: Assets,
    storage: sidebar::StorageInfo,
    pub report: LayoutReport,
    shot: ShotDriver,
    /// Job runner (thread pekerja + antrean). `pub(crate)` agar tes bisa memasang executor palsu.
    pub(crate) jobs: JobRunner,
    pub(crate) store: StoreManager,
    pub(crate) toasts: ToastQueue,
    confirm: Option<PendingConfirm>,
    pending_multi: std::collections::HashMap<JobId, PendingMulti>,
    expanded: HashSet<JobId>,
    pending_demo: Vec<String>,
    allow_close: bool,
    frames: u64,
    pub export_selection: crate::store::export::ExportSelection,
    merge: workflow::MergeForm,
    optimize: workflow::OptimizeForm,
    tool_form: Option<crate::app::App>,
    editor: editor::Editor,
    merge_retry: Option<JobSpec>,
    /// Status keseluruhan job pada frame sebelumnya (untuk memperbarui judul jendela hanya saat berubah).
    last_overall: JobState,
}

impl Shell {
    pub fn new(ctx: &Context, opt: ShellOptions) -> Self {
        Self::new_with_store(ctx, opt, StoreManager::load())
    }

    /// Konstruktor dengan store yang disuntikkan (tes terisolasi memakai folder sementara).
    pub(crate) fn new_with_store(ctx: &Context, opt: ShellOptions, store: StoreManager) -> Self {
        fonts::install(ctx);
        let saved = match store.config.theme {
            ThemePreference::System => None,
            ThemePreference::Light => Some(ThemeMode::Light),
            ThemePreference::Dark => Some(ThemeMode::Dark),
        };
        let mode = opt
            .mode
            .or(saved)
            .unwrap_or_else(|| ThemeMode::resolve(None, ctx.system_theme()));
        theme::apply(ctx, &Palette::for_mode(mode));
        let open_pdf = opt.open_pdf.clone();
        let mut shell = Self {
            mode,
            page: opt.page,
            search: String::new(),
            help_open: opt.help_open,
            search_had_focus: false,
            search_index: 0,
            assets: Assets::load(ctx),
            storage: sidebar::StorageInfo::from_history(&store.history),
            report: LayoutReport::default(),
            shot: ShotDriver::new(opt.shot).with_delay(opt.shot_delay),
            jobs: JobRunner::new(Some(ctx.clone())),
            store,
            toasts: ToastQueue::new(),
            confirm: None,
            pending_multi: std::collections::HashMap::new(),
            expanded: HashSet::new(),
            pending_demo: opt.demo,
            allow_close: false,
            frames: 0,
            last_overall: JobState::Idle,
            export_selection: crate::store::export::ExportSelection::default(),
            merge: workflow::MergeForm::default(),
            optimize: workflow::OptimizeForm::default(),
            tool_form: None,
            editor: editor::Editor::default(),
            merge_retry: None,
        };
        if let Some(path) = open_pdf {
            shell.editor.open(ctx, path);
            shell.page = Page::Editor;
        }
        shell
    }

    /// Pindah halaman (routing). Menutup popover bantuan. TIDAK mempengaruhi job yang sedang berjalan.
    pub fn navigate(&mut self, page: Page) {
        if self.page != page {
            self.page = page;
        }
        self.help_open = false;
    }

    pub fn set_theme(&mut self, ctx: &Context, mode: ThemeMode) {
        if self.mode != mode {
            self.mode = mode;
            theme::apply(ctx, &Palette::for_mode(mode));
            ctx.request_repaint();
        }
        let pref = match mode {
            ThemeMode::Light => ThemePreference::Light,
            ThemeMode::Dark => ThemePreference::Dark,
        };
        if let Err(e) = self.store.set_theme(pref) {
            self.toasts.push(
                crate::ui::components::toast::ToastKind::Error,
                "Pengaturan tema gagal disimpan",
                e,
            );
        }
    }

    // ---------- persistence / folder ekspor ----------

    pub fn toggle_favorite(&mut self, tool_id: &str) {
        match self.store.toggle_favorite(tool_id) {
            Ok(true) => {
                let _ = self.toasts.push(
                    crate::ui::components::toast::ToastKind::Success,
                    "Favorit ditambahkan",
                    tool_id.to_string(),
                );
            }
            Ok(false) => {
                let _ = self.toasts.push(
                    crate::ui::components::toast::ToastKind::Success,
                    "Favorit dihapus",
                    tool_id.to_string(),
                );
            }
            Err(e) => {
                let _ = self.toasts.push(
                    crate::ui::components::toast::ToastKind::Error,
                    "Favorit gagal disimpan",
                    e,
                );
            }
        }
    }

    pub fn choose_default_export_folder(&mut self) {
        let start = self
            .store
            .config
            .default_export_folder
            .as_deref()
            .map(std::path::Path::new);
        let mut d = rfd::FileDialog::new();
        if let Some(s) = start {
            d = d.set_directory(s);
        }
        if let Some(p) = d.pick_folder() {
            if let Err(e) = crate::store::export::validate_output_dir(&p) {
                self.toasts.push(
                    crate::ui::components::toast::ToastKind::Error,
                    "Folder default tidak dapat digunakan",
                    e,
                );
                return;
            }
            if let Err(e) = self.store.set_default_export_folder(Some(&p)) {
                self.toasts.push(
                    crate::ui::components::toast::ToastKind::Error,
                    "Folder default gagal disimpan",
                    e,
                );
            } else {
                self.toasts.push(
                    crate::ui::components::toast::ToastKind::Success,
                    "Folder default tersimpan",
                    p.display().to_string(),
                );
            }
        }
    }

    pub fn reset_default_export_folder(&mut self) {
        if let Err(e) = self.store.set_default_export_folder(None) {
            self.toasts.push(
                crate::ui::components::toast::ToastKind::Error,
                "Pengaturan folder gagal disimpan",
                e,
            );
        } else {
            self.toasts.push(
                crate::ui::components::toast::ToastKind::Success,
                "Folder default dikembalikan",
                "Gunakan folder sumber",
            );
        }
    }

    pub fn choose_export_override(&mut self) {
        let mut d = rfd::FileDialog::new();
        if let Some(s) = self.store.config.default_export_folder.as_deref() {
            d = d.set_directory(s);
        }
        if let Some(p) = d.pick_folder() {
            self.export_selection = crate::store::export::ExportSelection {
                mode: crate::store::export::ExportMode::Custom,
                custom_folder: Some(p.display().to_string()),
            };
        }
    }

    pub fn resolve_export_folder(
        &self,
        source_folder: Option<&std::path::Path>,
    ) -> Option<std::path::PathBuf> {
        let def = self
            .store
            .config
            .default_export_folder
            .as_deref()
            .map(std::path::Path::new);
        self.export_selection.resolve(def, source_folder)
    }

    // ---------- job ----------

    fn request_optimization(&mut self, spec: JobSpec) {
        let default = self
            .store
            .config
            .default_export_folder
            .as_deref()
            .map(std::path::Path::new);
        let result = self
            .export_selection
            .apply_to_spec(spec, default)
            .and_then(|plan| {
                let spec = plan.spec;
                if let Some(dir) = spec.output_dir() {
                    let output = workflow::reserve_split_folder(dir)?;
                    let spec = spec.with_output_dir(output.clone());
                    let work = spec.clone();
                    let cleanup = workflow::SplitFolder(output.clone());
                    let req = JobRequest::task("Pisah PDF", "split_pdf", move || {
                        workflow::run_split(work, &cleanup)
                    })
                    .with_sources(spec.input_paths().into_iter().map(PathBuf::from).collect())
                    .with_output(output.clone())
                    .with_output_spec(spec);
                    if !matches!(self.jobs.submit(req), SubmitOutcome::Accepted(_)) {
                        let _ = std::fs::remove_dir(output);
                        return Err("Pisah PDF sedang berjalan atau antrean penuh.".into());
                    }
                } else {
                    let out = spec
                        .output_file()
                        .expect("target Kompres PDF")
                        .to_path_buf();
                    let work = spec.clone();
                    let req = JobRequest::task("Kompres PDF", "compress_pdf", move || {
                        workflow::run_merge(work, None).map_err(|error| {
                            if error == workflow::CONFLICT {
                                "File keluaran sudah ada atau berubah. Pilih folder keluaran lain."
                                    .into()
                            } else {
                                error
                            }
                        })
                    })
                    .with_sources(spec.input_paths().into_iter().map(PathBuf::from).collect())
                    .with_output(out)
                    .with_output_spec(spec);
                    if !matches!(self.jobs.submit(req), SubmitOutcome::Accepted(_)) {
                        return Err("Kompres PDF sedang berjalan atau antrean penuh.".into());
                    }
                }
                self.export_selection = Default::default();
                Ok(())
            });
        if let Err(error) = result {
            self.toasts
                .push(ToastKind::Error, "Operasi belum berjalan", error);
        }
    }

    fn request_merge(&mut self, spec: JobSpec) {
        if self.confirm.is_some() || self.merge.job.is_some() {
            return;
        }
        let default = self
            .store
            .config
            .default_export_folder
            .as_deref()
            .map(std::path::Path::new);
        match self.export_selection.apply_to_spec(spec, default) {
            Ok(plan) => self.preflight_merge(plan.spec),
            Err(e) => {
                self.toasts
                    .push(ToastKind::Error, "Folder keluaran tidak siap", e);
            }
        }
    }

    fn preflight_merge(&mut self, spec: JobSpec) {
        let out = spec.output_file().expect("target Gabung PDF");
        if matches!(overwrite::check(&spec), OutputCheck::OverwritesInput(_)) {
            self.toasts.push(
                ToastKind::Error,
                "Gabung PDF dibatalkan",
                "File keluaran sama dengan file sumber.",
            );
            return;
        }
        match workflow::target_version(out) {
            Ok(None) => self.submit_merge(spec, None),
            Ok(Some(version)) => {
                self.confirm = Some(PendingConfirm {
                    id: "merge-overwrite".into(),
                    dialog: ConfirmDialog {
                        title: "File keluaran sudah ada".into(),
                        message: "Gabung PDF akan mengganti isi file ini. Lanjutkan?".into(),
                        detail: Some(out.display().to_string()),
                        confirm_label: "Timpa file".into(),
                        alt_label: Some("Simpan sebagai nama baru".into()),
                        cancel_label: "Batal".into(),
                        danger: true,
                    },
                    kind: ConfirmKind::MergeOverwrite { spec, version },
                });
            }
            Err(e) => {
                self.toasts
                    .push(ToastKind::Error, "Target keluaran tidak siap", e);
            }
        }
    }

    fn submit_merge(&mut self, spec: JobSpec, version: Option<workflow::TargetVersion>) {
        let out = spec.output_file().expect("target Gabung PDF").to_path_buf();
        let sources = spec.input_paths().into_iter().map(PathBuf::from).collect();
        let work = spec.clone();
        let request = JobRequest::task("Gabung PDF", "merge_pdf", move || {
            workflow::run_merge(work, version)
        })
        .with_sources(sources)
        .with_output(out)
        .with_output_spec(spec.clone());
        match self.jobs.submit(request) {
            SubmitOutcome::Accepted(id) => {
                self.merge.job = Some(id);
                self.merge_retry = Some(spec);
                self.merge.finished = None;
                self.export_selection = Default::default();
            }
            SubmitOutcome::Duplicate(_) | SubmitOutcome::QueueFull => {
                self.toasts.push(
                    ToastKind::Error,
                    "Gabung PDF belum masuk antrean",
                    "Tunggu operasi lain selesai lalu coba lagi.",
                );
            }
        }
    }

    /// Kirim job ke runner dan beri umpan balik untuk hasil `submit` (duplikat / antrean penuh).
    pub fn submit_job(&mut self, req: JobRequest) {
        let title = req.title.clone();
        match self.jobs.submit(req) {
            SubmitOutcome::Accepted(_) => {}
            SubmitOutcome::Duplicate(_) => {
                self.toasts.push(
                    ToastKind::Info,
                    "Operasi yang sama masih berjalan",
                    format!(
                        "“{title}” sudah diproses atau menunggu antrean. Tunggu hingga selesai."
                    ),
                );
            }
            SubmitOutcome::QueueFull => {
                self.toasts.push(
                    ToastKind::Error,
                    "Antrean penuh",
                    "Terlalu banyak operasi menunggu. Tunggu beberapa selesai lalu coba lagi.",
                );
            }
        }
    }

    /// Titik masuk standar untuk menjalankan operasi PDF dari halaman: memeriksa risiko menimpa
    /// file sebelum job dikirim.
    pub fn request_job(&mut self, title: &str, spec: JobSpec) {
        self.request_job_keyed(title, spec, None);
    }

    pub fn request_job_keyed(&mut self, title: &str, spec: JobSpec, key: Option<&str>) {
        // Destination is snapshotted now: later config/override changes cannot affect a running job.
        let default = self
            .store
            .config
            .default_export_folder
            .as_deref()
            .map(std::path::Path::new);
        let plan = match self.export_selection.apply_to_spec(spec, default) {
            Ok(p) => p,
            Err(e) => {
                self.toasts
                    .push(ToastKind::Error, "Folder keluaran tidak siap", e);
                return;
            }
        };
        let spec = plan.spec;
        if let Some(dir) = spec.output_dir().map(PathBuf::from) {
            // Multi-output preflight berlangsung di worker thread: tidak menghambat UI.
            let preflight_key = format!(
                "multi-preflight:{}",
                key.unwrap_or(&format!("{title}:{spec:?}"))
            );
            let preflight_spec = spec.clone();
            let req = JobRequest::task(
                format!("Memeriksa konflik keluaran: {title}"),
                preflight_key.clone(),
                move || {
                    let paths = overwrite::multi_output_paths(&preflight_spec)?;
                    let conflicts: Vec<PathBuf> =
                        paths.into_iter().filter(|p| p.exists()).collect();
                    serde_json::to_string(&conflicts)
                        .map_err(|e| format!("Gagal membuat rencana konflik: {e}"))
                },
            )
            .with_output(dir)
            .with_sources(spec.input_paths().into_iter().map(PathBuf::from).collect());
            match self.jobs.submit(req) {
                SubmitOutcome::Accepted(id) => {
                    self.pending_multi.insert(
                        id,
                        PendingMulti {
                            title: title.to_string(),
                            spec,
                            key: key.map(str::to_string),
                        },
                    );
                    // Override hanya berlaku untuk operasi ini; default Settings tidak berubah.
                    self.export_selection = crate::store::export::ExportSelection::default();
                }
                SubmitOutcome::Duplicate(_) => {
                    self.toasts.push(
                        ToastKind::Info,
                        "Pemeriksaan konflik sedang berjalan",
                        "Tunggu sebentar.",
                    );
                }
                SubmitOutcome::QueueFull => {
                    self.toasts.push(
                        ToastKind::Error,
                        "Antrean penuh",
                        "Tunggu operasi lain selesai.",
                    );
                }
            }
            return;
        }
        match overwrite::check(&spec) {
            OutputCheck::Free => {
                self.submit_single_output(title, spec, key, None);
                self.export_selection = crate::store::export::ExportSelection::default();
            }
            OutputCheck::OverwritesInput(p) => {
                self.toasts.push(
                    ToastKind::Error,
                    format!("{title} dibatalkan"),
                    format!("Hasil akan menimpa file sumber ({}). Pilih nama atau folder keluaran yang berbeda.", p.display()),
                );
            }
            OutputCheck::WouldOverwrite(p) => {
                let version = match workflow::target_version(&p) {
                    Ok(Some(version)) => version,
                    Ok(None) => {
                        self.submit_single_output(title, spec, key, None);
                        self.export_selection = Default::default();
                        return;
                    }
                    Err(error) => {
                        self.toasts
                            .push(ToastKind::Error, "Target keluaran tidak siap", error);
                        return;
                    }
                };
                if self.confirm.is_some() {
                    self.toasts.push(
                        ToastKind::Info,
                        "Selesaikan konfirmasi yang sedang terbuka",
                        "",
                    );
                    return;
                }
                self.confirm = Some(PendingConfirm {
                    id: format!("overwrite:{}", p.display()),
                    dialog: ConfirmDialog {
                        title: "File keluaran sudah ada".into(),
                        message: format!("“{title}” akan menulis ke file yang sudah ada. Menimpa akan mengganti isi lamanya dan tidak bisa dikembalikan."),
                        detail: Some(p.display().to_string()),
                        confirm_label: "Timpa file".into(),
                        alt_label: Some("Simpan sebagai nama baru".into()),
                        cancel_label: "Batal".into(),
                        danger: true,
                    },
                    kind: ConfirmKind::Overwrite {
                        title: title.to_string(),
                        spec,
                        key: key.map(|s| s.to_string()),
                        version,
                    },
                });
                // Tujuan sudah di-snapshot di `spec`; override tidak terbawa ke operasi berikutnya.
                self.export_selection = crate::store::export::ExportSelection::default();
            }
        }
    }

    fn submit_multi_with_backup(
        &mut self,
        title: &str,
        spec: JobSpec,
        key: Option<String>,
        conflicts: workflow::ApprovedTargets,
    ) {
        let title_owned = title.to_string();
        let source_paths: Vec<PathBuf> =
            spec.input_paths().into_iter().map(PathBuf::from).collect();
        let output_dir = spec.output_dir().map(PathBuf::from);
        let work_spec = spec.clone();
        let spec_for_outputs = spec.clone();
        let req_key = key.clone().unwrap_or_else(|| format!("multi:{spec:?}"));
        let req = JobRequest::task(title_owned.clone(), req_key, move || {
            workflow::run_multi(work_spec, conflicts)
        })
        .with_sources(source_paths)
        .with_output_spec(spec_for_outputs);
        let req = if let Some(dir) = output_dir {
            req.with_output(dir)
        } else {
            req
        };
        match self.jobs.submit(req) {
            SubmitOutcome::Accepted(_) => {}
            SubmitOutcome::Duplicate(_) => {
                self.toasts.push(
                    ToastKind::Info,
                    "Operasi yang sama masih berjalan",
                    "Tunggu hingga selesai.",
                );
            }
            SubmitOutcome::QueueFull => {
                self.toasts.push(
                    ToastKind::Error,
                    "Antrean penuh",
                    "Tunggu operasi lain selesai.",
                );
            }
        }
    }

    fn submit_keyed(&mut self, title: &str, spec: JobSpec, key: Option<&str>) {
        let mut req = JobRequest::from_spec(title, spec);
        if let Some(k) = key {
            req = req.with_key(k);
        }
        self.submit_job(req);
    }

    fn submit_single_output(
        &mut self,
        title: &str,
        spec: JobSpec,
        key: Option<&str>,
        version: Option<workflow::TargetVersion>,
    ) {
        let Some(path) = spec.output_file().map(PathBuf::from) else {
            self.submit_keyed(title, spec, key);
            return;
        };
        let work = spec.clone();
        let request = JobRequest::task(
            title,
            key.map(str::to_owned)
                .unwrap_or_else(|| format!("single:{spec:?}")),
            move || workflow::run_merge(work, version),
        )
        .with_sources(spec.input_paths().into_iter().map(PathBuf::from).collect())
        .with_output(path)
        .with_output_spec(spec);
        self.submit_job(request);
    }

    fn on_job_finished(&mut self, id: JobId) {
        if let Some(pending) = self.pending_multi.remove(&id) {
            let Some(preflight) = self.jobs.get(id).cloned() else {
                return;
            };
            if preflight.state != JobState::Success {
                self.toasts.push(
                    ToastKind::Error,
                    "Tidak dapat memeriksa konflik output",
                    preflight.message.unwrap_or_default(),
                );
                self.jobs.dismiss(id);
                return;
            }
            let conflicts: Vec<PathBuf> =
                match serde_json::from_str(preflight.message.as_deref().unwrap_or("[]")) {
                    Ok(v) => v,
                    Err(e) => {
                        self.toasts.push(
                            ToastKind::Error,
                            "Rencana output tidak valid",
                            e.to_string(),
                        );
                        self.jobs.dismiss(id);
                        return;
                    }
                };
            self.jobs.dismiss(id);
            if conflicts.is_empty() {
                self.submit_multi_with_backup(
                    &pending.title,
                    pending.spec,
                    pending.key,
                    Vec::new(),
                );
            } else if self.confirm.is_none() {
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
                let approved = conflicts
                    .iter()
                    .map(|path| {
                        let version = workflow::target_version(path)?.ok_or(workflow::CONFLICT)?;
                        Ok::<_, String>((path.clone(), version))
                    })
                    .collect::<Result<Vec<_>, _>>();
                let approved = match approved {
                    Ok(approved) => approved,
                    Err(error) => {
                        self.toasts
                            .push(ToastKind::Error, "Target keluaran tidak siap", error);
                        return;
                    }
                };
                self.confirm = Some(PendingConfirm {
                    id: format!("multi:{}", id.0),
                    dialog: ConfirmDialog {
                        title: "Beberapa file keluaran sudah ada".into(),
                        message: format!(
                            "{} file akan tertimpa oleh operasi “{}”. Pilih tindakan.",
                            conflicts.len(),
                            pending.title
                        ),
                        detail: Some(format!("{lines}{more}")),
                        confirm_label: "Timpa semua".into(),
                        alt_label: Some("Folder baru".into()),
                        cancel_label: "Batal".into(),
                        danger: true,
                    },
                    kind: ConfirmKind::MultiOverwrite {
                        title: pending.title,
                        spec: pending.spec,
                        key: pending.key,
                        conflicts: approved,
                    },
                });
            }
            return;
        }
        let Some(mut j) = self.jobs.get(id).cloned() else {
            return;
        };
        if self.merge.job == Some(id) {
            self.merge.job = None;
            if j.state == JobState::Success && !j.output.as_ref().is_some_and(|p| p.is_file()) {
                j.state = JobState::Failed;
                j.message = Some("PDF keluaran tidak ditemukan.".into());
            }
            if j.state == JobState::Failed {
                j.output = None;
                j.output_files.clear();
            }
            self.merge.finished = Some(j.clone());
            if j.message.as_deref() == Some(workflow::CONFLICT) {
                if let Some(spec) = self.merge_retry.take() {
                    if self.confirm.is_none() {
                        self.preflight_merge(spec);
                    }
                }
            } else {
                self.merge_retry = None;
            }
        }
        let msg = j.message.clone().unwrap_or_default();
        // Log diagnostik opsional untuk uji manual: PDFSTUDIO_JOBLOG=<file> mencatat hasil tiap job.
        if let Ok(path) = std::env::var("PDFSTUDIO_JOBLOG") {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                let _ = writeln!(
                    f,
                    "{:?} | {} | {} ms | panic={}",
                    j.state,
                    j.title,
                    j.elapsed.map(|d| d.as_millis()).unwrap_or(0),
                    j.panicked
                );
            }
        }
        let status = match j.state {
            JobState::Success => HistoryStatus::Success,
            JobState::Failed => HistoryStatus::Failed,
            _ => return,
        };
        let output = j.output.as_ref().map(|p| p.display().to_string());
        let output_size = if j.output_files.is_empty() {
            j.output
                .as_ref()
                .filter(|p| p.is_file())
                .and_then(|p| std::fs::metadata(p).ok())
                .map(|m| m.len())
        } else {
            Some(
                j.output_files
                    .iter()
                    .filter_map(|p| std::fs::metadata(p).ok())
                    .map(|m| m.len())
                    .sum(),
            )
        };
        let tool_id = crate::tools::tool_id_for_title(&j.title)
            .map(str::to_string)
            .unwrap_or_else(|| j.key.clone());
        let is_validation = tool_id == "validate_pdf";
        let record = HistoryRecord {
            id: format!("job-{}", j.id.0),
            tool_id,
            operation_name: j.title.clone(),
            source_name: j
                .sources
                .first()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string()),
            source_path: j.sources.first().map(|p| p.display().to_string()),
            output_path: output,
            output_files: j
                .output_files
                .iter()
                .map(|p| p.display().to_string())
                .collect(),
            status,
            timestamp: chrono::Utc::now().to_rfc3339(),
            output_size_bytes: if status == HistoryStatus::Success {
                output_size
            } else {
                None
            },
            message: msg.clone(),
        };
        if let Err(e) = self.store.add_history(record) {
            self.toasts
                .push(ToastKind::Error, "Riwayat tidak bisa disimpan", e);
        }
        self.storage = sidebar::StorageInfo::from_history(&self.store.history);

        match j.state {
            JobState::Success => {
                let summary = if is_validation {
                    msg.lines()
                        .filter_map(|line| line.split_once(':'))
                        .find(|(label, _)| label.trim() == "Status")
                        .map(|(_, status)| status.trim().to_owned())
                        .unwrap_or_else(|| summary_text(&msg))
                } else {
                    summary_text(&msg)
                };
                self.toasts
                    .push(ToastKind::Success, format!("{} selesai", j.title), summary);
            }
            JobState::Failed => {
                let title = if j.panicked {
                    format!("{} berhenti tak terduga", j.title)
                } else {
                    format!("{} gagal", j.title)
                };
                self.toasts.push(ToastKind::Error, title, msg);
                self.expanded.insert(id); // pesan error asli langsung terlihat penuh di panel
            }
            _ => {}
        }
    }

    fn run_demo(&mut self, name: &str) {
        match name.trim().to_ascii_lowercase().as_str() {
            "heavy" => self.submit_job(demo::heavy_request(
                devpanel::HEAVY_PAGES,
                devpanel::HEAVY_DPI,
            )),
            "quick" => match demo::quick_request() {
                Ok(r) => self.submit_job(r),
                Err(e) => {
                    self.toasts
                        .push(ToastKind::Error, "Gagal menyiapkan contoh", e);
                }
            },
            "fail" => self.submit_job(demo::fail_request()),
            "panic" => self.submit_job(demo::panic_request()),
            "overwrite" => match demo::overwrite_spec() {
                Ok(spec) => {
                    self.request_job_keyed("Kompres PDF contoh", spec, Some(demo::KEY_OVERWRITE))
                }
                Err(e) => {
                    self.toasts
                        .push(ToastKind::Error, "Gagal menyiapkan contoh", e);
                }
            },
            _ => {}
        }
    }

    fn handle_job_panel_action(&mut self, ctx: &Context, a: JobPanelAction) {
        match a {
            JobPanelAction::Dismiss(id) => {
                self.jobs.dismiss(id);
                self.expanded.remove(&id);
            }
            JobPanelAction::DismissAllFinished => {
                self.jobs.dismiss_finished();
                self.expanded.clear();
            }
            JobPanelAction::RemoveQueued(id) => {
                if self.jobs.remove_queued(id) && self.merge.job == Some(id) {
                    self.merge.job = None;
                    self.merge_retry = None;
                }
            }
            JobPanelAction::Reveal(path) => {
                let is_merge_output = self
                    .jobs
                    .jobs()
                    .iter()
                    .any(|job| job.key == "merge_pdf" && job.output.as_ref() == Some(&path));
                let result = if is_merge_output && !path.is_file() {
                    Err(format!("File hasil tidak ditemukan: {}", path.display()))
                } else {
                    crate::platform::reveal_in_explorer(&path)
                };
                if let Err(e) = result {
                    self.toasts
                        .push(ToastKind::Error, "Tidak bisa menampilkan lokasi", e);
                }
            }
            JobPanelAction::CopyMessage(m) => {
                ctx.copy_text(m);
                self.toasts.push(
                    ToastKind::Info,
                    "Pesan disalin",
                    "Pesan error lengkap ada di clipboard.",
                );
            }
            JobPanelAction::ToggleDetail(id) => {
                if !self.expanded.remove(&id) {
                    self.expanded.insert(id);
                }
            }
        }
    }

    /// Panel Proses di dasar area kanan; hanya tampil bila ada job (berjalan/antre/selesai).
    fn job_panel(&mut self, ctx: &Context, p: &Palette) -> (Option<Rect>, Vec<JobPanelAction>) {
        let jobs: Vec<&JobInfo> = self.jobs.jobs();
        if jobs.is_empty() {
            return (None, Vec::new());
        }
        let mut actions = Vec::new();
        // Panel bawah egui tidak tumbuh mengikuti isi yang ada di ScrollArea: tinggi dihitung dari ukuran isi
        // yang diukur pada frame sebelumnya (dibatasi 45% tinggi layar; sisanya bisa digulir).
        const V_MARGIN: f32 = 28.0;
        let hid = Id::new("jobpanel_content_h");
        let prev: f32 = ctx.data(|d| d.get_temp(hid)).unwrap_or(150.0);
        let cap = (ctx.screen_rect().height() * 0.45).max(150.0);
        let h = (prev + V_MARGIN).clamp(96.0, cap);
        let mut measured = prev;
        let resp = egui::TopBottomPanel::bottom("shell_jobpanel")
            .resizable(false)
            .exact_height(h)
            .show_separator_line(false)
            .frame(Frame::new().fill(p.surface).inner_margin(Margin {
                left: CONTENT_LEFT,
                right: CONTENT_RIGHT,
                top: 14,
                bottom: 14,
            }))
            .show(ctx, |ui| {
                let out = job_panel_contents(ui, p, &jobs, &self.expanded, Instant::now());
                measured = out.content_height;
                actions = out.actions;
            });
        ctx.data_mut(|d| d.insert_temp(hid, measured));
        if ((measured + V_MARGIN).clamp(96.0, cap) - h).abs() > 0.5 {
            ctx.request_repaint();
        }
        let r = resp.response.rect;
        ctx.layer_painter(egui::LayerId::new(
            Order::Foreground,
            Id::new("jobpanel_border"),
        ))
        .line_segment(
            [
                r.left_top() + egui::vec2(0.0, 0.5),
                r.right_top() + egui::vec2(0.0, 0.5),
            ],
            Stroke::new(1.0_f32, p.border),
        );
        (Some(r), actions)
    }

    fn handle_confirm(&mut self, ctx: &Context, p: &Palette) -> Option<ConfirmOut> {
        let pc = self.confirm.as_ref()?;
        let out = show_confirm(ctx, p, &pc.id, &pc.dialog);
        let Some(choice) = out.choice else {
            return Some(out);
        };
        let pc = self.confirm.take()?;
        match (pc.kind, choice) {
            (ConfirmKind::MergeOverwrite { spec, version }, ConfirmChoice::Confirm) => {
                self.submit_merge(spec, Some(version));
            }
            (ConfirmKind::MergeOverwrite { spec, .. }, ConfirmChoice::Alt) => {
                let target = overwrite::unique_path(spec.output_file().expect("target Gabung PDF"));
                self.preflight_merge(spec.with_output_file(target));
            }
            (ConfirmKind::MergeOverwrite { .. }, ConfirmChoice::Cancel) => {
                self.toasts
                    .push(ToastKind::Info, "Dibatalkan", "Tidak ada file yang diubah.");
            }
            (
                ConfirmKind::Overwrite {
                    title,
                    spec,
                    key,
                    version,
                },
                ConfirmChoice::Confirm,
            ) => self.submit_single_output(&title, spec, key.as_deref(), Some(version)),
            (
                ConfirmKind::MultiOverwrite {
                    title,
                    spec,
                    key,
                    conflicts,
                },
                ConfirmChoice::Confirm,
            ) => {
                self.submit_multi_with_backup(&title, spec, key, conflicts);
            }
            (
                ConfirmKind::MultiOverwrite {
                    title, spec, key, ..
                },
                ConfirmChoice::Alt,
            ) => {
                if let Some(dir) = spec.output_dir().map(overwrite::unique_directory) {
                    let parent_ok = dir
                        .parent()
                        .map(crate::store::export::validate_output_dir)
                        .unwrap_or(Ok(()));
                    match parent_ok
                        .and_then(|()| std::fs::create_dir(&dir).map_err(|e| e.to_string()))
                    {
                        Ok(()) => {
                            self.submit_multi_with_backup(
                                &title,
                                spec.with_output_dir(dir),
                                key,
                                Vec::new(),
                            );
                        }
                        Err(e) => {
                            self.toasts
                                .push(ToastKind::Error, "Folder keluaran tidak siap", e);
                        }
                    }
                }
            }
            (ConfirmKind::MultiOverwrite { .. }, ConfirmChoice::Cancel) => {
                self.toasts.push(
                    ToastKind::Info,
                    "Dibatalkan",
                    "File keluaran yang sudah ada tidak diubah.",
                );
            }
            (
                ConfirmKind::Overwrite {
                    title, spec, key, ..
                },
                ConfirmChoice::Alt,
            ) => {
                let new_out = spec.output_file().map(overwrite::unique_path);
                let spec = match new_out {
                    Some(o) => spec.with_output_file(o),
                    None => spec,
                };
                self.submit_single_output(&title, spec, key.as_deref(), None);
            }
            (ConfirmKind::Overwrite { .. }, ConfirmChoice::Cancel) => {
                self.toasts
                    .push(ToastKind::Info, "Dibatalkan", "Tidak ada file yang diubah.");
            }
            (ConfirmKind::Exit, ConfirmChoice::Confirm) => {
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            (ConfirmKind::Exit, _) => {}
        }
        Some(out)
    }

    /// Cegah penutupan jendela saat ada operasi berjalan/antre: tanyakan dulu.
    fn guard_close(&mut self, ctx: &Context) {
        if !ctx.input(|i| i.viewport().close_requested()) || self.allow_close {
            return;
        }
        if self.jobs.is_busy() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if self.confirm.is_none() {
                self.confirm = Some(PendingConfirm {
                    id: "exit".into(),
                    dialog: ConfirmDialog {
                        title: "Operasi masih berjalan".into(),
                        message: "Menutup aplikasi sekarang akan menghentikan proses yang sedang berjalan dan dapat menyisakan file hasil yang tidak lengkap.".into(),
                        detail: None,
                        confirm_label: "Tutup aplikasi".into(),
                        alt_label: None,
                        cancel_label: "Tetap di aplikasi".into(),
                        danger: true,
                    },
                    kind: ConfirmKind::Exit,
                });
            }
        }
    }

    /// Satu frame UI shell. Dipisah dari `eframe::App::update` agar bisa diuji headless.
    pub fn ui(&mut self, ctx: &Context) {
        track_input_modality(ctx);
        let p = Palette::for_mode(self.mode);
        self.frames += 1;

        // job contoh dari CLI (setelah frame pertama agar tata letak sudah ada)
        if self.frames == 3 && !self.pending_demo.is_empty() {
            for d in std::mem::take(&mut self.pending_demo) {
                self.run_demo(&d);
            }
        }
        // hasil dari thread pekerja (non-blocking)
        for id in self.jobs.poll() {
            self.on_job_finished(id);
        }
        self.guard_close(ctx);

        // pintasan keyboard
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K)) {
            ctx.memory_mut(|m| m.request_focus(search_id()));
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.help_open {
                self.help_open = false;
            } else if self.search_had_focus || ctx.memory(|m| m.has_focus(search_id())) {
                self.search.clear();
                ctx.memory_mut(|m| m.surrender_focus(search_id()));
            }
        }

        let sb = sidebar::show(ctx, &p, &self.assets, self.page, &self.storage);
        let tb = topbar::show(
            ctx,
            &p,
            self.page,
            &mut self.search,
            self.mode,
            self.help_open,
        );
        let (jp_rect, jp_actions) = self.job_panel(ctx, &p);
        let mut dev_actions: Vec<devpanel::DevAction> = Vec::new();
        let mut merge_action = None;
        let mut optimize_action = None;
        let mut tool_action = None;
        let folder = self.resolve_export_folder(self.merge.source_folder());
        let locked = self.merge.job.is_some() || self.confirm.is_some();
        let (ct, settings_actions) = {
            let jobs = &self.jobs;
            content::show(
                ctx,
                &p,
                self.page,
                self.mode,
                &self.store,
                |ui, actions| {
                    if self.page == Page::Convert {
                        actions.extend(content::export_destination_body(
                            ui,
                            &p,
                            &self.store,
                            &self.export_selection,
                        ));
                        return;
                    }
                    if matches!(
                        self.page,
                        Page::Editor | Page::Tool(crate::tools::Tool::EditPdf)
                    ) {
                        let store = &self.store;
                        let selection = &self.export_selection;
                        tool_action = self
                            .editor
                            .show(ui, &p, actions, |ui, actions| {
                                actions.extend(content::export_destination_body(
                                    ui, &p, store, selection,
                                ));
                            })
                            .map(|spec| (crate::tools::Tool::EditPdf, Ok(spec)));
                        return;
                    }
                    if let Page::Tool(
                        tool @ (crate::tools::Tool::SplitPdf | crate::tools::Tool::CompressPdf),
                    ) = self.page
                    {
                        optimize_action = self.optimize.show(ui, &p, tool, |ui| {
                            actions.extend(content::export_destination_body(
                                ui,
                                &p,
                                &self.store,
                                &self.export_selection,
                            ));
                        });
                        return;
                    }
                    if let Page::Tool(tool) = self.page {
                        if tool != crate::tools::Tool::MergePdf {
                            let form = self.tool_form.get_or_insert_with(|| {
                                crate::app::App::with_context(
                                    ctx,
                                    StoreManager::load_from(self.store.dir.clone()),
                                )
                            });
                            if tool != crate::tools::Tool::ValidatePdf
                                && tool != crate::tools::Tool::ComparePdf
                            {
                                actions.extend(content::export_destination_body(
                                    ui,
                                    &p,
                                    &self.store,
                                    &self.export_selection,
                                ));
                            }
                            tool_action = form.shell_tool(ui, tool).map(|spec| (tool, spec));
                            return;
                        }
                    }
                    merge_action = self.merge.show(
                        ui,
                        &p,
                        self.merge.job.and_then(|id| jobs.get(id)),
                        folder.as_deref(),
                        locked,
                        |ui| {
                            actions.extend(content::export_destination_body(
                                ui,
                                &p,
                                &self.store,
                                &self.export_selection,
                            ));
                        },
                    );
                },
                |ui| {
                    if cfg!(debug_assertions) {
                        dev_actions = devpanel::show(ui, &p, jobs);
                    }
                },
            )
        };
        if let Some(spec) = optimize_action {
            self.request_optimization(spec);
        }
        if let Some((tool, spec)) = tool_action {
            match spec {
                Ok(spec) => self.request_job_keyed(tool.title(), spec, Some(tool.stable_id())),
                Err(error) => {
                    self.toasts.push(ToastKind::Error, "Periksa input", error);
                }
            };
        }
        match merge_action {
            Some(workflow::MergeAction::Pick) => {
                if let Some(paths) = rfd::FileDialog::new()
                    .add_filter("PDF", &["pdf"])
                    .pick_files()
                {
                    self.merge.add(paths);
                }
            }
            Some(workflow::MergeAction::Submit(spec)) => self.request_merge(spec),
            Some(workflow::MergeAction::Reveal(path)) => {
                let result = if !path.is_file() {
                    Err(format!("File hasil tidak ditemukan: {}", path.display()))
                } else {
                    crate::platform::reveal_in_explorer(path.parent().unwrap_or(&path))
                };
                if let Err(e) = result {
                    self.toasts
                        .push(ToastKind::Error, "Lokasi tidak bisa dibuka", e);
                }
            }
            None => {}
        }

        if let Some(m) = tb.new_theme {
            self.set_theme(ctx, m);
        }
        if let Some(pg) = sb.navigate {
            self.navigate(pg);
        }
        if tb.help_clicked {
            self.help_open = !self.help_open;
        }
        if self.help_open {
            self.help_popover(ctx, &p, tb.help);
        }
        for a in jp_actions {
            self.handle_job_panel_action(ctx, a);
        }
        for a in settings_actions {
            match a {
                content::ContentAction::ChooseDefaultFolder => self.choose_default_export_folder(),
                content::ContentAction::ResetDefaultFolder => self.reset_default_export_folder(),
                content::ContentAction::ThemeSystem => {
                    if let Err(e) = self.store.set_theme(ThemePreference::System) {
                        self.toasts.push(
                            crate::ui::components::toast::ToastKind::Error,
                            "Pengaturan tema gagal disimpan",
                            e,
                        );
                    } else if let Some(t) = ctx.system_theme() {
                        let mode = match t {
                            egui::Theme::Light => ThemeMode::Light,
                            egui::Theme::Dark => ThemeMode::Dark,
                        };
                        self.set_theme(ctx, mode);
                        // set_theme menyimpan Light/Dark lagi, sehingga pilihan System tidak persisten.
                        let _ = self.store.set_theme(ThemePreference::System);
                    } else {
                        self.set_theme(ctx, ThemeMode::Light);
                        let _ = self.store.set_theme(ThemePreference::System);
                    }
                }
                content::ContentAction::ThemeLight => self.set_theme(ctx, ThemeMode::Light),
                content::ContentAction::ThemeDark => self.set_theme(ctx, ThemeMode::Dark),
                content::ContentAction::RemoveFavorite(id) => {
                    if let Err(e) = self.store.remove_favorite(&id) {
                        self.toasts.push(
                            crate::ui::components::toast::ToastKind::Error,
                            "Favorit gagal disimpan",
                            e,
                        );
                    }
                }
                content::ContentAction::ToggleFavorite(id) => self.toggle_favorite(&id),
                content::ContentAction::NavigateTool(tool) => self.navigate(Page::Tool(tool)),
                content::ContentAction::Navigate(page) => self.navigate(page),
                content::ContentAction::OpenPdf => {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("PDF", &["pdf"])
                        .pick_file()
                    {
                        self.editor.open(ctx, path);
                        self.navigate(Page::Editor);
                    }
                }
                content::ContentAction::ChooseExportOverride => self.choose_export_override(),
                content::ContentAction::UseDefaultExport => {
                    self.export_selection = crate::store::export::ExportSelection::default();
                }
                content::ContentAction::UseSourceFolder => {
                    self.export_selection = crate::store::export::ExportSelection {
                        mode: crate::store::export::ExportMode::Source,
                        custom_folder: None,
                    };
                }
            }
        }
        for a in dev_actions {
            let name = match a {
                devpanel::DevAction::Heavy => "heavy",
                devpanel::DevAction::Quick => "quick",
                devpanel::DevAction::Fail => "fail",
                devpanel::DevAction::Panic => "panic",
                devpanel::DevAction::Overwrite => "overwrite",
            };
            self.run_demo(name);
        }

        let toast_rect = show_toasts(
            ctx,
            &p,
            &mut self.toasts,
            jp_rect.map(|r| r.height()).unwrap_or(0.0),
        );
        let confirm_out = self.handle_confirm(ctx, &p);

        // judul jendela menandai pekerjaan aktif (terlihat juga di taskbar)
        let overall = self.jobs.overall();
        let active = |s: JobState| matches!(s, JobState::Running | JobState::Queued);
        if active(overall) != active(self.last_overall) {
            let title = if active(overall) {
                "PDF Studio — memproses…"
            } else {
                "PDF Studio"
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.to_string()));
        }
        self.last_overall = overall;

        // animasi spinner/bar/waktu berjalan selama ada job aktif
        if self.jobs.is_busy() {
            ctx.request_repaint_after(Duration::from_millis(33));
        }

        let search_was_focused = self.search_had_focus;
        self.search_had_focus = ctx.memory(|m| m.has_focus(search_id()));
        let search_enter = ctx.input(|i| i.key_pressed(Key::Enter));
        if (self.search_had_focus || (search_was_focused && search_enter))
            && !self.search.trim().is_empty()
        {
            let query = self.search.trim().to_lowercase();
            let matches: Vec<_> = crate::tools::GROUPS
                .iter()
                .flat_map(|(_, tools)| tools.iter().copied())
                .filter(|tool| {
                    tool.title().to_lowercase().contains(&query)
                        || tool.desc().to_lowercase().contains(&query)
                })
                .collect();
            self.search_index = self.search_index.min(matches.len().saturating_sub(1));
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) {
                self.search_index = (self.search_index + 1).min(matches.len().saturating_sub(1));
            }
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) {
                self.search_index = self.search_index.saturating_sub(1);
            }
            let mut selected = if ctx.input(|i| i.key_pressed(Key::Enter)) {
                matches.get(self.search_index).copied()
            } else {
                None
            };
            egui::Area::new(egui::Id::new("tool-search-results"))
                .order(egui::Order::Foreground)
                .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 70.0))
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        if matches.is_empty() {
                            ui.label("Alat tidak ditemukan");
                        }
                        let start = self.search_index.saturating_sub(5);
                        for (index, tool) in matches.iter().enumerate().skip(start).take(6) {
                            if ui
                                .selectable_label(index == self.search_index, tool.title())
                                .clicked()
                            {
                                selected = Some(*tool);
                            }
                        }
                    });
                });
            if let Some(tool) = selected {
                self.search.clear();
                self.search_index = 0;
                ctx.memory_mut(|m| m.surrender_focus(search_id()));
                self.navigate(Page::Tool(tool));
            }
        }
        self.report = LayoutReport {
            screen: ctx.screen_rect(),
            sidebar: sb,
            topbar: tb,
            content: ct,
            jobpanel: jp_rect,
            toasts: toast_rect,
            confirm: confirm_out,
        };
    }

    fn help_popover(&mut self, ctx: &Context, p: &Palette, anchor: Rect) {
        let meta = self.page.meta();
        let mut go_about = false;
        let area = egui::Area::new(Id::new("shell_help_popover"))
            .order(Order::Foreground)
            .fixed_pos(egui::pos2(anchor.right(), anchor.bottom() + 8.0))
            .pivot(Align2::RIGHT_TOP)
            .show(ctx, |ui| {
                Frame::popup(ui.style())
                    .inner_margin(egui::Margin::same(16))
                    .show(ui, |ui| {
                        ui.set_width(300.0);
                        ui.spacing_mut().item_spacing.y = 8.0;
                        ui.add(
                            egui::Label::new(rich(
                                format!("Bantuan — {}", meta.name),
                                Weight::SemiBold,
                                size::BODY,
                                p.text_primary,
                            ))
                            .wrap(),
                        );
                        ui.add(
                            egui::Label::new(rich(
                                meta.help.clone(),
                                Weight::Regular,
                                size::BODY_S,
                                p.text_secondary,
                            ))
                            .wrap(),
                        );
                        divider(ui, p);
                        ui.add(egui::Label::new(rich(
                            "Ctrl + K   cari alat atau file",
                            Weight::Regular,
                            size::CAPTION,
                            p.text_muted,
                        )));
                        ui.add(egui::Label::new(rich(
                            "Esc   tutup panel ini",
                            Weight::Regular,
                            size::CAPTION,
                            p.text_muted,
                        )));
                        if UiButton::link("Tentang PDF Studio")
                            .arrow()
                            .show(ui, p)
                            .clicked()
                        {
                            go_about = true;
                        }
                    });
            });
        // klik di luar popover (dan di luar tombol "?") menutupnya
        let clicked_outside = ctx.input(|i| {
            i.pointer.any_pressed()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|pos| !area.response.rect.contains(pos) && !anchor.contains(pos))
        });
        if go_about {
            self.navigate(Page::About);
        } else if clicked_outside {
            self.help_open = false;
        }
    }
}

impl eframe::App for Shell {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.ui(ctx);
        self.shot.drive(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // Hentikan child aktif (Tesseract/LibreOffice/Argos), tunggu worker
        // membersihkan staging, lalu bersihkan folder sementara terdaftar.
        self.jobs.shutdown(std::time::Duration::from_millis(4000));
        crate::cleanup::remove_all_registered();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Executor;
    use eframe::egui::{vec2, Event, PointerButton, Pos2, RawInput, Vec2};
    use std::sync::Arc;

    #[test]
    fn optimization_writes_real_outputs_to_history() {
        let mut h = Harness::new(
            ThemeMode::Dark,
            Page::Tool(crate::tools::Tool::SplitPdf),
            vec2(900.0, 600.0),
        );
        let dir = h.shell.store.dir.clone();
        let input = dir.join("source.pdf");
        crate::create::text_to_pdf(&["ALPHA".into(), "BRAVO".into(), "CHARLIE".into()], &input)
            .unwrap();
        for (mode, expected) in [
            (
                crate::pdf_ops::SplitMode::Ranges("2-3".into()),
                vec![vec!["BRAVO", "CHARLIE"]],
            ),
            (
                crate::pdf_ops::SplitMode::EachPage,
                vec![vec!["ALPHA"], vec!["BRAVO"], vec!["CHARLIE"]],
            ),
            (
                crate::pdf_ops::SplitMode::EveryN(2),
                vec![vec!["ALPHA", "BRAVO"], vec!["CHARLIE"]],
            ),
        ] {
            h.shell.request_optimization(JobSpec::Split {
                input: input.clone(),
                dir: dir.clone(),
                mode,
            });
            wait_idle(&mut h, 10);
            let store = StoreManager::load_from(dir.clone());
            let record = &store.history.records[0];
            assert_eq!(record.tool_id, "split_pdf");
            assert_eq!(record.output_files.len(), expected.len());
            for (path, pages) in record.output_files.iter().zip(expected) {
                let document = lopdf::Document::load(path).unwrap();
                assert_eq!(document.get_pages().len(), pages.len());
                for (index, text) in pages.iter().enumerate() {
                    assert!(document
                        .extract_text(&[index as u32 + 1])
                        .unwrap()
                        .contains(text));
                }
            }
        }
        h.shell.request_optimization(JobSpec::Split {
            input: input.clone(),
            dir: dir.clone(),
            mode: crate::pdf_ops::SplitMode::Ranges("4-5".into()),
        });
        wait_idle(&mut h, 10);
        let store = StoreManager::load_from(dir.clone());
        assert_eq!(store.history.records[0].status, HistoryStatus::Failed);
        assert!(store.history.records[0].output_files.is_empty());
        let out = dir.join("compressed.pdf");
        h.shell.request_optimization(JobSpec::Compress {
            input: input.clone(),
            out: out.clone(),
        });
        wait_idle(&mut h, 10);
        assert_eq!(lopdf::Document::load(&out).unwrap().get_pages().len(), 3);
        let store = StoreManager::load_from(dir);
        assert_eq!(store.history.records[0].tool_id, "compress_pdf");
        assert_eq!(
            store.history.records[0].output_size_bytes,
            Some(std::fs::metadata(out).unwrap().len())
        );
    }

    #[test]
    fn merge_workflow_snapshot_order_and_restart() {
        use crate::tools::Tool;
        let page = Page::Tool(Tool::MergePdf);
        let mut h = Harness::new(ThemeMode::Dark, page, vec2(900.0, 600.0));
        let dir = h.shell.store.dir.clone();
        let custom = dir.join("custom");
        let default = dir.join("default");
        std::fs::create_dir(&custom).unwrap();
        std::fs::create_dir(&default).unwrap();
        h.shell.store.config.default_export_folder = Some(default.display().to_string());
        let a = dir.join("a.pdf");
        let b = dir.join("b.pdf");
        let c = dir.join("c.pdf");
        for (path, text) in [(&a, "ALPHA"), (&b, "BRAVO"), (&c, "CHARLIE")] {
            crate::create::text_to_pdf(&[text.into()], path).unwrap();
        }
        h.shell.export_selection = crate::store::export::ExportSelection {
            mode: crate::store::export::ExportMode::Custom,
            custom_folder: Some(custom.display().to_string()),
        };
        let spec = JobSpec::Merge {
            inputs: vec![c, a.clone(), b],
            out: "hasil.pdf".into(),
        };
        h.shell.request_merge(spec.clone());
        let id = h.shell.merge.job.unwrap();
        h.shell.request_merge(spec.clone());
        assert_eq!(h.shell.merge.job, Some(id));
        h.shell.navigate(Page::Settings);
        wait_idle(&mut h, 10);
        let out = custom.join("hasil.pdf");
        let pdf = lopdf::Document::load(&out).unwrap();
        assert_eq!(pdf.get_pages().len(), 3);
        for (page, text) in [(1, "CHARLIE"), (2, "ALPHA"), (3, "BRAVO")] {
            assert!(pdf.extract_text(&[page]).unwrap().contains(text));
        }
        assert_eq!(h.shell.merge.finished.as_ref().unwrap().id, id);
        let store = StoreManager::load_from(dir.clone());
        let row = &store.history.records[0];
        assert_eq!(row.tool_id, "merge_pdf");
        assert_eq!(row.output_path.as_deref(), out.to_str());
        assert_eq!(row.output_size_bytes, Some(out.metadata().unwrap().len()));
        assert_eq!(
            h.shell.store.config.default_export_folder.as_deref(),
            default.to_str()
        );

        h.shell.request_merge(spec.clone());
        wait_idle(&mut h, 10);
        assert!(default.join("hasil.pdf").is_file());
        h.shell.store.config.default_export_folder = None;
        h.shell.request_merge(spec.clone());
        wait_idle(&mut h, 10);
        assert!(dir.join("hasil.pdf").is_file());
        h.shell.request_merge(spec.with_output_file(a));
        assert!(h.shell.merge.job.is_none());
    }

    struct Harness {
        ctx: Context,
        shell: Shell,
        size: Vec2,
        t: f64,
    }

    impl Harness {
        fn new(mode: ThemeMode, page: Page, size: Vec2) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let ctx = Context::default();
            let dir = std::env::temp_dir().join(format!(
                "pdfstudio_shell_store_{}_{}",
                std::process::id(),
                SEQ.fetch_add(1, Ordering::Relaxed)
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let store = StoreManager::load_from(dir);
            let shell = Shell::new_with_store(
                &ctx,
                ShellOptions {
                    mode: Some(mode),
                    page,
                    ..Default::default()
                },
                store,
            );
            let mut h = Harness {
                ctx,
                shell,
                size,
                t: 0.0,
            };
            h.frame(vec![]);
            h.frame(vec![]);
            h
        }
        /// Pasang job runner dengan executor palsu (tes) yang tetap memakai thread pekerja sungguhan.
        fn with_exec(mut self, exec: Executor) -> Self {
            self.shell.jobs = JobRunner::with_executor(Some(self.ctx.clone()), exec);
            self
        }
        fn frame(&mut self, events: Vec<Event>) -> Duration {
            self.t += 0.1;
            let raw = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                time: Some(self.t),
                events,
                ..Default::default()
            };
            let shell = &mut self.shell;
            let t0 = Instant::now();
            let _ = self.ctx.run(raw, |ctx| shell.ui(ctx));
            t0.elapsed()
        }
        fn click(&mut self, pos: Pos2) {
            self.frame(vec![Event::PointerMoved(pos)]);
            self.frame(vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            }]);
            self.frame(vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }]);
            self.frame(vec![]);
        }
    }

    const SIZES: [(f32, f32); 6] = [
        (900.0, 600.0),
        (1000.0, 650.0),
        (1120.0, 780.0),
        (1280.0, 800.0),
        (1440.0, 900.0),
        (1920.0, 1080.0),
    ];

    fn assert_no_overlap(name_a: &str, a: Rect, name_b: &str, b: Rect) {
        assert!(
            a.right() <= b.left() + 0.5
                || b.right() <= a.left() + 0.5
                || a.bottom() <= b.top() + 0.5
                || b.bottom() <= a.top() + 0.5,
            "{name_a} {a:?} bertumpuk dengan {name_b} {b:?}"
        );
    }

    fn slow_exec(ms: u64) -> Executor {
        Arc::new(move |s| {
            std::thread::sleep(Duration::from_millis(ms));
            Ok(format!("Berhasil: {s:?}"))
        })
    }

    fn wait_idle(h: &mut Harness, secs: u64) {
        let t0 = Instant::now();
        while h.shell.jobs.is_busy() {
            h.frame(vec![]);
            assert!(
                t0.elapsed() < Duration::from_secs(secs),
                "job tidak selesai"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        h.frame(vec![]);
    }

    #[test]
    fn layout_has_no_overlap_or_overflow_at_all_sizes_pages_and_themes() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            for (w, hgt) in SIZES {
                let mut pages: Vec<Page> = Page::figma_pages().to_vec();
                pages.push(Page::Favorites);
                for (tool, _) in Page::all_tools_with_stable_ids() {
                    let page = Page::Tool(tool);
                    if !pages.contains(&page) {
                        pages.push(page);
                    }
                }
                for page in pages {
                    let h = Harness::new(mode, page, vec2(w, hgt));
                    let r = &h.shell.report;
                    let ctxt = format!("{mode:?} {w}x{hgt} {page:?}");
                    assert_eq!(r.sidebar.rect.width(), SIDEBAR_W, "{ctxt}");
                    assert_eq!(r.topbar.rect.height(), TOPBAR_H, "{ctxt}");
                    assert!(
                        (r.topbar.rect.left() - SIDEBAR_W).abs() < 0.5,
                        "{ctxt}: top bar harus mulai setelah sidebar"
                    );
                    assert!(r.content.rect.top() >= TOPBAR_H - 0.5, "{ctxt}");
                    for (n, rc) in [
                        ("sidebar", r.sidebar.rect),
                        ("topbar", r.topbar.rect),
                        ("content", r.content.rect),
                    ] {
                        assert!(
                            r.screen.expand(0.5).contains_rect(rc),
                            "{ctxt}: {n} {rc:?} keluar layar {:?}",
                            r.screen
                        );
                    }
                    let tb = &r.topbar;
                    assert_no_overlap("breadcrumb", tb.breadcrumb, "search", tb.search);
                    assert_no_overlap("search", tb.search, "help", tb.help);
                    assert_no_overlap("help", tb.help, "theme", tb.theme);
                    for (n, rc) in [
                        ("breadcrumb", tb.breadcrumb),
                        ("search", tb.search),
                        ("help", tb.help),
                        ("theme", tb.theme),
                    ] {
                        assert!(
                            tb.rect.expand(0.5).contains_rect(rc),
                            "{ctxt}: {n} {rc:?} keluar top bar {:?}",
                            tb.rect
                        );
                    }
                    assert!(tb.theme.right() <= r.screen.right() + 0.5, "{ctxt}");
                    assert_eq!(r.sidebar.nav_rects.len(), 4, "{ctxt}");
                    for i in 0..4 {
                        assert!(
                            r.sidebar.rect.contains_rect(r.sidebar.nav_rects[i]),
                            "{ctxt}"
                        );
                        for j in (i + 1)..4 {
                            assert_no_overlap(
                                "nav",
                                r.sidebar.nav_rects[i],
                                "nav",
                                r.sidebar.nav_rects[j],
                            );
                        }
                    }
                    let last_nav = r.sidebar.nav_rects[3];
                    assert!(last_nav.bottom() <= r.sidebar.storage_rect.top(), "{ctxt}");
                    assert_no_overlap(
                        "storage",
                        r.sidebar.storage_rect,
                        "footer",
                        r.sidebar.footer_rect,
                    );
                    assert!(
                        r.sidebar.footer_rect.bottom() <= r.sidebar.rect.bottom() + 0.5,
                        "{ctxt}: footer keluar sidebar"
                    );
                    assert!(
                        r.content.body.width() <= CONTENT_MAX + 0.5,
                        "{ctxt}: {}",
                        r.content.body.width()
                    );
                    assert!(
                        r.content.body.right() <= r.content.rect.right() + 0.5,
                        "{ctxt}: body {:?} content {:?}",
                        r.content.body,
                        r.content.rect
                    );
                }
            }
        }
    }

    #[test]
    fn topbar_layout_is_stable_when_search_has_text_and_focus() {
        for (w, hgt) in SIZES {
            let mut h = Harness::new(ThemeMode::Light, Page::AllTools, vec2(w, hgt));
            let before = h.shell.report.topbar.clone();
            h.shell.search = "gabung pdf panjang sekali untuk menguji pemotongan teks".into();
            let ctrl = Modifiers {
                ctrl: true,
                command: true,
                ..Default::default()
            };
            h.frame(vec![Event::Key {
                key: Key::K,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: ctrl,
            }]);
            h.frame(vec![]);
            h.frame(vec![]);
            assert!(h.ctx.memory(|m| m.has_focus(search_id())), "{w}x{hgt}");
            let after = &h.shell.report.topbar;
            for (n, a, b) in [
                ("search", before.search, after.search),
                ("help", before.help, after.help),
                ("theme", before.theme, after.theme),
            ] {
                assert!(
                    (a.min - b.min).length() < 0.5 && (a.size() - b.size()).length() < 0.5,
                    "{w}x{hgt}: {n} bergeser {a:?} -> {b:?}"
                );
            }
            assert_no_overlap("search", after.search, "help", after.help);
            assert_no_overlap("help", after.help, "theme", after.theme);
        }
    }

    #[test]
    fn clicking_each_sidebar_item_routes_and_sets_active_state() {
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0));
        for (i, nav) in page::NAV_ITEMS.iter().enumerate() {
            let pos = h.shell.report.sidebar.nav_rects[i].center();
            h.click(pos);
            assert_eq!(h.shell.page, nav.target(), "klik {:?}", nav);
            assert_eq!(h.shell.page.nav(), Some(*nav));
        }
    }

    #[test]
    fn logo_returns_to_dashboard_and_gear_opens_settings() {
        let mut h = Harness::new(ThemeMode::Light, Page::Recent, vec2(1280.0, 800.0));
        h.click(Pos2::new(25.0 + 17.0, 25.0 + 17.0));
        assert_eq!(h.shell.page, Page::Dashboard);
        let gear = Pos2::new(
            SIDEBAR_W - 30.0,
            h.shell.report.sidebar.footer_rect.center().y,
        );
        h.click(gear);
        assert_eq!(h.shell.page, Page::Settings);
        assert_eq!(h.shell.page.nav(), None);
    }

    #[test]
    fn theme_switch_click_changes_theme_and_visuals_both_ways() {
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0));
        assert!(!h.ctx.style().visuals.dark_mode);
        let theme_rect = h.shell.report.topbar.theme;
        let (_, dark_seg) = super::super::components::theme_switch::segment_rects(theme_rect);
        h.click(dark_seg.center());
        assert_eq!(h.shell.mode, ThemeMode::Dark);
        assert!(h.ctx.style().visuals.dark_mode);
        assert_eq!(h.ctx.style().visuals.panel_fill, Palette::dark().canvas);
        let (light_seg, _) =
            super::super::components::theme_switch::segment_rects(h.shell.report.topbar.theme);
        h.click(light_seg.center());
        assert_eq!(h.shell.mode, ThemeMode::Light);
        assert!(!h.ctx.style().visuals.dark_mode);
        assert_eq!(h.ctx.style().visuals.panel_fill, Palette::light().canvas);
    }

    #[test]
    fn clicking_the_already_active_theme_segment_does_nothing() {
        let mut h = Harness::new(ThemeMode::Dark, Page::Dashboard, vec2(1280.0, 800.0));
        let (_, dark_seg) =
            super::super::components::theme_switch::segment_rects(h.shell.report.topbar.theme);
        h.click(dark_seg.center());
        assert_eq!(h.shell.mode, ThemeMode::Dark);
    }

    #[test]
    fn help_button_toggles_popover_and_link_goes_to_about() {
        let mut h = Harness::new(ThemeMode::Light, Page::AllTools, vec2(1280.0, 800.0));
        assert!(!h.shell.help_open);
        let help = h.shell.report.topbar.help.center();
        h.click(help);
        assert!(h.shell.help_open);
        h.click(help);
        assert!(!h.shell.help_open);
        h.click(help);
        assert!(h.shell.help_open);
        h.frame(vec![Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }]);
        assert!(!h.shell.help_open);
    }

    fn tooltip_layers(ctx: &Context) -> usize {
        ctx.memory(|m| {
            m.areas()
                .visible_layer_ids()
                .iter()
                .filter(|l| l.order == Order::Tooltip)
                .count()
        })
    }

    #[test]
    fn tooltip_appears_after_hover_delay_and_disappears_when_pointer_leaves() {
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0));
        let help = h.shell.report.topbar.help.center();
        assert_eq!(tooltip_layers(&h.ctx), 0);
        h.frame(vec![Event::PointerMoved(help)]);
        for _ in 0..12 {
            h.frame(vec![]);
        }
        assert!(
            tooltip_layers(&h.ctx) >= 1,
            "tooltip harus muncul setelah hover diam"
        );
        let rects: Vec<Rect> = h.ctx.memory(|m| {
            m.areas()
                .visible_layer_ids()
                .iter()
                .filter(|l| l.order == Order::Tooltip)
                .filter_map(|l| m.area_rect(l.id))
                .collect()
        });
        for r in &rects {
            assert!(
                r.width() > 20.0 && r.height() > 10.0,
                "tooltip terlalu kecil: {r:?}"
            );
            assert!(
                h.shell.report.screen.contains_rect(*r),
                "tooltip keluar layar: {r:?}"
            );
        }
        h.frame(vec![Event::PointerMoved(Pos2::new(700.0, 600.0))]);
        h.frame(vec![]);
        assert_eq!(
            tooltip_layers(&h.ctx),
            0,
            "tooltip harus hilang setelah pointer pergi"
        );
    }

    #[test]
    fn navigating_closes_help_and_keeps_theme() {
        let mut h = Harness::new(ThemeMode::Dark, Page::Dashboard, vec2(1280.0, 800.0));
        h.shell.help_open = true;
        h.shell.navigate(Page::Settings);
        assert!(!h.shell.help_open);
        assert_eq!(h.shell.mode, ThemeMode::Dark);
    }

    #[test]
    fn ctrl_k_focuses_search_and_escape_clears_it() {
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0));
        let ctrl = Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        };
        h.frame(vec![Event::Key {
            key: Key::K,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: ctrl,
        }]);
        h.frame(vec![]);
        assert!(
            h.ctx.memory(|m| m.has_focus(search_id())),
            "Ctrl+K harus memfokuskan pencarian"
        );
        h.shell.search = "gabung".into();
        h.frame(vec![Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }]);
        h.frame(vec![]);
        assert!(h.shell.search.is_empty());
        assert!(!h.ctx.memory(|m| m.has_focus(search_id())));
    }

    #[test]
    fn window_constants_match_decision() {
        assert_eq!(WINDOW_DEFAULT, [1280.0, 800.0]);
        assert!(WINDOW_MIN[0] <= 900.0 && WINDOW_MIN[1] <= 600.0);
        let usable = WINDOW_MIN[0] - SIDEBAR_W - (CONTENT_LEFT + CONTENT_RIGHT) as f32;
        assert!(usable >= 560.0, "{usable}");
    }

    // ================= F4: job runner & umpan balik =================

    #[test]
    fn ui_stays_interactive_while_a_slow_job_runs_and_result_arrives_via_toast_and_panel() {
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0))
            .with_exec(slow_exec(900));
        let spec = JobSpec::Validate {
            input: PathBuf::from("lambat.pdf"),
        };
        h.shell.request_job("Validasi lambat", spec);
        h.frame(vec![]);
        assert_eq!(h.shell.jobs.overall(), JobState::Running);
        assert!(
            h.shell.report.jobpanel.is_some(),
            "JobPanel harus tampil saat job berjalan"
        );

        // selagi Running: pindah halaman, buka Pengaturan, ganti tema, fokus pencarian
        let mut worst = Duration::ZERO;
        let nav_recent = h.shell.report.sidebar.nav_rects[2].center();
        h.click(nav_recent);
        assert_eq!(
            h.shell.page,
            Page::Recent,
            "pindah halaman harus bekerja saat job berjalan"
        );
        assert_eq!(
            h.shell.jobs.overall(),
            JobState::Running,
            "job masih berjalan"
        );
        let gear = Pos2::new(
            SIDEBAR_W - 30.0,
            h.shell.report.sidebar.footer_rect.center().y,
        );
        h.click(gear);
        assert_eq!(
            h.shell.page,
            Page::Settings,
            "Pengaturan harus bisa dibuka saat job berjalan"
        );
        let (_, dark) =
            super::super::components::theme_switch::segment_rects(h.shell.report.topbar.theme);
        h.click(dark.center());
        assert_eq!(
            h.shell.mode,
            ThemeMode::Dark,
            "tema harus bisa diganti saat job berjalan"
        );
        assert_eq!(h.shell.jobs.overall(), JobState::Running);
        for _ in 0..10 {
            worst = worst.max(h.frame(vec![]));
        }
        assert!(
            worst < Duration::from_millis(150),
            "frame terlalu lambat saat job berjalan: {worst:?}"
        );

        // selesai: hasil sampai lewat channel, toast + panel menampilkan hasil
        wait_idle(&mut h, 15);
        let j = h.shell.jobs.jobs()[0].clone();
        assert_eq!(j.state, JobState::Success);
        assert!(h
            .shell
            .toasts
            .items()
            .iter()
            .any(|t| t.kind == ToastKind::Success && t.title.contains("Validasi lambat selesai")));
        assert!(
            h.shell.report.jobpanel.is_some(),
            "hasil tetap bisa diakses di panel setelah selesai"
        );
    }

    #[test]
    fn validation_completion_toast_shows_document_verdict() {
        let message =
            "File: fixture.pdf\nUkuran: 40 B\nStatus    : TIDAK VALID - invalid file header";
        let executor: Executor = Arc::new(move |_| Ok(message.to_string()));
        let mut h =
            Harness::new(ThemeMode::Light, Page::Dashboard, vec2(900.0, 600.0)).with_exec(executor);
        h.shell.request_job(
            crate::tools::Tool::ValidatePdf.title(),
            JobSpec::Validate {
                input: PathBuf::from("fixture.pdf"),
            },
        );
        wait_idle(&mut h, 10);
        assert!(h
            .shell
            .toasts
            .items()
            .iter()
            .any(|toast| { toast.message == "TIDAK VALID - invalid file header" }));
        assert_eq!(h.shell.jobs.jobs()[0].message.as_deref(), Some(message));
    }

    #[test]
    fn failed_job_shows_original_backend_message_in_toast_and_panel() {
        let original = "Gagal membuka PDF 'rusak.pdf': header tidak valid";
        let exec: Executor = Arc::new(move |_| Err(original.to_string()));
        let mut h =
            Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0)).with_exec(exec);
        h.shell.request_job(
            "Kompres PDF",
            JobSpec::Validate {
                input: PathBuf::from("rusak.pdf"),
            },
        );
        wait_idle(&mut h, 10);
        let j = h.shell.jobs.jobs()[0].clone();
        assert_eq!(j.state, JobState::Failed);
        assert_eq!(j.message.as_deref(), Some(original));
        let toast = h
            .shell
            .toasts
            .items()
            .iter()
            .find(|t| t.kind == ToastKind::Error)
            .expect("toast error");
        assert!(toast.title.contains("Kompres PDF gagal"));
        assert_eq!(
            toast.message, original,
            "toast memuat pesan backend apa adanya"
        );
        assert!(
            h.shell.expanded.contains(&j.id),
            "pesan penuh langsung terlihat di panel"
        );
        assert_eq!(h.shell.jobs.overall(), JobState::Failed);
    }

    #[test]
    fn panicking_worker_does_not_crash_ui_and_next_job_still_runs() {
        let exec: Executor = Arc::new(|s| {
            if format!("{s:?}").contains("boom") {
                panic!("worker meledak");
            }
            Ok("lanjut".into())
        });
        let mut h =
            Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0)).with_exec(exec);
        h.shell.request_job(
            "Panik",
            JobSpec::Validate {
                input: PathBuf::from("boom.pdf"),
            },
        );
        wait_idle(&mut h, 10);
        let bad = h.shell.jobs.jobs()[0].clone();
        assert!(bad.panicked && bad.state == JobState::Failed);
        assert!(bad.message.as_deref().unwrap().contains("worker meledak"));
        assert!(h
            .shell
            .toasts
            .items()
            .iter()
            .any(|t| t.kind == ToastKind::Error && t.title.contains("berhenti tak terduga")));
        // UI tetap hidup
        h.click(h.shell.report.sidebar.nav_rects[1].center());
        assert_eq!(h.shell.page, Page::AllTools);
        h.shell.request_job(
            "Normal",
            JobSpec::Validate {
                input: PathBuf::from("ok.pdf"),
            },
        );
        wait_idle(&mut h, 10);
        assert!(h
            .shell
            .jobs
            .jobs()
            .iter()
            .any(|j| j.title == "Normal" && j.state == JobState::Success));
    }

    #[test]
    fn repeated_clicks_on_run_button_submit_only_one_job_and_user_is_told() {
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let c = calls.clone();
        let exec: Executor = Arc::new(move |_| {
            c.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(400));
            Ok("ok".into())
        });
        let mut h =
            Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0)).with_exec(exec);
        for _ in 0..15 {
            h.shell.request_job(
                "Gabung PDF",
                JobSpec::Validate {
                    input: PathBuf::from("a.pdf"),
                },
            );
        }
        h.frame(vec![]);
        assert_eq!(
            h.shell.jobs.running_count() + h.shell.jobs.queued_count(),
            1
        );
        assert!(
            h.shell
                .toasts
                .items()
                .iter()
                .any(|t| t.kind == ToastKind::Info && t.title.contains("masih berjalan")),
            "pengguna harus diberi tahu"
        );
        wait_idle(&mut h, 10);
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[test]
    fn two_jobs_back_to_back_show_running_and_queued_then_both_finish() {
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0))
            .with_exec(slow_exec(250));
        h.shell.request_job(
            "Pertama",
            JobSpec::Validate {
                input: PathBuf::from("1.pdf"),
            },
        );
        h.shell.request_job(
            "Kedua",
            JobSpec::Validate {
                input: PathBuf::from("2.pdf"),
            },
        );
        h.frame(vec![]);
        let states: Vec<(String, JobState)> = h
            .shell
            .jobs
            .jobs()
            .iter()
            .map(|j| (j.title.clone(), j.state))
            .collect();
        assert_eq!(
            states,
            vec![
                ("Pertama".into(), JobState::Running),
                ("Kedua".into(), JobState::Queued)
            ]
        );
        wait_idle(&mut h, 10);
        let done: Vec<JobState> = h.shell.jobs.jobs().iter().map(|j| j.state).collect();
        assert_eq!(done, vec![JobState::Success, JobState::Success]);
    }

    #[test]
    fn job_panel_and_toasts_never_break_layout_at_any_size() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            for (w, hgt) in SIZES {
                let exec: Executor = Arc::new(|s| {
                    if format!("{s:?}").contains("gagal") {
                        Err("Gagal membuka PDF 'x.pdf': ".to_string()
                            + &"pesan error yang sangat panjang ".repeat(12))
                    } else {
                        std::thread::sleep(Duration::from_millis(400));
                        Ok("Berhasil: selesai\nbaris dua\nbaris tiga".into())
                    }
                });
                let mut h = Harness::new(mode, Page::Convert, vec2(w, hgt)).with_exec(exec);
                h.shell.request_job(
                    "A gagal",
                    JobSpec::Validate {
                        input: PathBuf::from("gagal.pdf"),
                    },
                );
                wait_idle(&mut h, 10);
                h.shell.request_job(
                    "B berjalan",
                    JobSpec::Validate {
                        input: PathBuf::from("b.pdf"),
                    },
                );
                h.shell.request_job(
                    "C antre",
                    JobSpec::Validate {
                        input: PathBuf::from("c.pdf"),
                    },
                );
                h.frame(vec![]);
                h.frame(vec![]);
                let r = h.shell.report.clone();
                let ctxt = format!("{mode:?} {w}x{hgt}");
                let jp = r.jobpanel.expect("panel Proses tampil");
                assert!(
                    r.screen.expand(0.5).contains_rect(jp),
                    "{ctxt}: panel keluar layar {jp:?}"
                );
                assert!(
                    (jp.left() - SIDEBAR_W).abs() < 0.5,
                    "{ctxt}: panel harus mulai setelah sidebar"
                );
                assert!(
                    jp.top() >= r.topbar.rect.bottom() - 0.5,
                    "{ctxt}: panel menimpa top bar"
                );
                assert_no_overlap("jobpanel", jp, "content", r.content.rect);
                assert!(
                    r.content.rect.height() >= 90.0,
                    "{ctxt}: konten terhimpit ({})",
                    r.content.rect.height()
                );
                assert_no_overlap("jobpanel", jp, "sidebar", r.sidebar.rect);
                if let Some(tr) = r.toasts {
                    assert!(
                        r.screen.expand(0.5).contains_rect(tr),
                        "{ctxt}: toast keluar layar {tr:?}"
                    );
                    assert!(
                        tr.bottom() <= jp.top() + 0.5,
                        "{ctxt}: toast menimpa panel Proses {tr:?} vs {jp:?}"
                    );
                }
                wait_idle(&mut h, 10);
            }
        }
    }

    #[test]
    fn job_panel_grows_with_rows_and_is_capped_by_screen_height() {
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0))
            .with_exec(slow_exec(2500));
        h.shell.request_job(
            "A",
            JobSpec::Validate {
                input: PathBuf::from("a.pdf"),
            },
        );
        for _ in 0..5 {
            h.frame(vec![]);
        }
        let h1 = h.shell.report.jobpanel.unwrap().height();
        for n in ["b", "c", "d", "e", "f", "g"] {
            h.shell.request_job(
                n,
                JobSpec::Validate {
                    input: PathBuf::from(format!("{n}.pdf")),
                },
            );
        }
        for _ in 0..8 {
            h.frame(vec![]);
        }
        let h7 = h.shell.report.jobpanel.unwrap().height();
        assert!(
            h7 > h1 + 100.0,
            "panel harus tumbuh mengikuti jumlah baris: {h1} -> {h7}"
        );
        assert!(
            h7 <= 800.0 * 0.45 + 1.0,
            "panel dibatasi 45% tinggi layar: {h7}"
        );
        // konten tetap punya ruang
        assert!(h.shell.report.content.rect.height() >= 300.0);
        h.shell.jobs.dismiss_finished();
        wait_idle(&mut h, 40);
    }

    // ----- konfirmasi timpa & keluar -----

    fn sample_files(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
        let d =
            std::env::temp_dir().join(format!("pdfstudio_f4_shell_{}_{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let input = d.join("sumber.pdf");
        let out = d.join("hasil.pdf");
        std::fs::write(&input, b"sumber").unwrap();
        std::fs::write(&out, b"ISI-LAMA").unwrap();
        (d, input, out)
    }

    fn recording_exec(log: Arc<std::sync::Mutex<Vec<JobSpec>>>) -> Executor {
        Arc::new(move |s| {
            log.lock().unwrap().push(s);
            Ok("ok".into())
        })
    }

    #[test]
    fn overwrite_needs_confirmation_and_cancel_runs_nothing() {
        let (d, input, out) = sample_files("cancel");
        let log = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0))
            .with_exec(recording_exec(log.clone()));
        h.shell.request_job(
            "Kompres PDF",
            JobSpec::Compress {
                input,
                out: out.clone(),
            },
        );
        h.frame(vec![]);
        h.frame(vec![]);
        assert!(h.shell.confirm.is_some(), "dialog konfirmasi harus terbuka");
        assert_eq!(
            h.shell.jobs.jobs().len(),
            0,
            "job tidak boleh dikirim sebelum konfirmasi"
        );
        let cancel = h
            .shell
            .report
            .confirm
            .as_ref()
            .unwrap()
            .cancel_rect
            .center();
        h.click(cancel);
        assert!(h.shell.confirm.is_none());
        std::thread::sleep(Duration::from_millis(100));
        h.frame(vec![]);
        assert!(
            log.lock().unwrap().is_empty(),
            "Batal: backend tidak boleh dipanggil"
        );
        assert_eq!(
            std::fs::read(&out).unwrap(),
            b"ISI-LAMA",
            "file lama tidak berubah"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn overwrite_confirm_runs_with_original_output_and_alt_uses_new_name() {
        let (d, input, out) = sample_files("confirm");
        crate::create::text_to_pdf(&["Overwrite fixture".into()], &input).unwrap();
        let mut h = Harness::new(ThemeMode::Dark, Page::Dashboard, vec2(1280.0, 800.0));
        h.shell.request_job(
            "Kompres PDF",
            JobSpec::Compress {
                input: input.clone(),
                out: out.clone(),
            },
        );
        h.frame(vec![]);
        h.frame(vec![]);
        let ok = h
            .shell
            .report
            .confirm
            .as_ref()
            .unwrap()
            .confirm_rect
            .center();
        h.click(ok);
        wait_idle(&mut h, 10);
        let replaced = std::fs::read(&out).unwrap();
        assert_ne!(replaced, b"ISI-LAMA");
        assert_eq!(lopdf::Document::load(&out).unwrap().get_pages().len(), 1);
        // "Simpan sebagai nama baru": output jadi 'hasil (2).pdf', file lama tidak disentuh
        h.shell.request_job(
            "Kompres PDF",
            JobSpec::Compress {
                input,
                out: out.clone(),
            },
        );
        h.frame(vec![]);
        h.frame(vec![]);
        let alt = h
            .shell
            .report
            .confirm
            .as_ref()
            .unwrap()
            .alt_rect
            .unwrap()
            .center();
        h.click(alt);
        wait_idle(&mut h, 10);
        assert_eq!(
            lopdf::Document::load(d.join("hasil (2).pdf"))
                .unwrap()
                .get_pages()
                .len(),
            1
        );
        assert_eq!(std::fs::read(&out).unwrap(), replaced);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn overwrite_confirmation_does_not_replace_a_changed_generic_target() {
        let (_dir, input, out) = sample_files("stale-generic");
        crate::create::text_to_pdf(&["Fixture".into()], &input).unwrap();
        let mut h = Harness::new(ThemeMode::Dark, Page::Dashboard, vec2(1280.0, 800.0));
        h.shell.request_job(
            "Kompres PDF",
            JobSpec::Compress {
                input,
                out: out.clone(),
            },
        );
        h.frame(vec![]);
        h.frame(vec![]);
        let confirm = h
            .shell
            .report
            .confirm
            .as_ref()
            .unwrap()
            .confirm_rect
            .center();
        std::fs::write(&out, b"ISI-BARU").unwrap();
        h.click(confirm);
        wait_idle(&mut h, 10);
        assert_eq!(std::fs::read(&out).unwrap(), b"ISI-BARU");
        assert_eq!(h.shell.jobs.jobs()[0].state, JobState::Failed);
    }

    #[test]
    fn output_equal_to_input_is_blocked_without_running() {
        let (d, input, _out) = sample_files("same");
        let log = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0))
            .with_exec(recording_exec(log.clone()));
        h.shell.request_job(
            "Kompres PDF",
            JobSpec::Compress {
                input: input.clone(),
                out: input,
            },
        );
        h.frame(vec![]);
        assert!(h.shell.confirm.is_none());
        assert_eq!(h.shell.jobs.jobs().len(), 0);
        let t = h
            .shell
            .toasts
            .items()
            .iter()
            .find(|t| t.kind == ToastKind::Error)
            .expect("toast");
        assert!(t.message.contains("menimpa file sumber"));
        assert!(log.lock().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn closing_window_while_job_runs_asks_for_confirmation() {
        use eframe::egui::{ViewportEvent, ViewportId, ViewportInfo};
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0))
            .with_exec(slow_exec(700));
        // tanpa job: penutupan tidak ditahan
        let close = || {
            let mut raw_vp = std::collections::HashMap::new();
            raw_vp.insert(
                ViewportId::ROOT,
                ViewportInfo {
                    events: vec![ViewportEvent::Close],
                    ..Default::default()
                },
            );
            raw_vp
        };
        let mut raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)),
            time: Some(50.0),
            ..Default::default()
        };
        raw.viewports = close().into_iter().collect();
        let shell = &mut h.shell;
        let _ = h.ctx.run(raw, |ctx| shell.ui(ctx));
        assert!(
            h.shell.confirm.is_none(),
            "tanpa job aktif, tidak ada dialog keluar"
        );

        h.shell.request_job(
            "Berat",
            JobSpec::Validate {
                input: PathBuf::from("x.pdf"),
            },
        );
        h.frame(vec![]);
        let mut raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)),
            time: Some(51.0),
            ..Default::default()
        };
        raw.viewports = close().into_iter().collect();
        let shell = &mut h.shell;
        let _ = h.ctx.run(raw, |ctx| shell.ui(ctx));
        h.frame(vec![]);
        assert!(
            h.shell.confirm.is_some(),
            "dialog keluar harus muncul saat job berjalan"
        );
        let stay = h
            .shell
            .report
            .confirm
            .as_ref()
            .unwrap()
            .cancel_rect
            .center();
        h.click(stay);
        assert!(h.shell.confirm.is_none());
        assert!(!h.shell.allow_close);
        wait_idle(&mut h, 10);
    }

    // ----- BUKTI UTAMA: UI responsif saat operasi PDF NYATA berjalan -----

    #[test]
    fn ui_stays_responsive_during_a_real_heavy_pdf_operation() {
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0));
        // backend asli: buat PDF lalu render semua halaman ke JPG lewat PDFium (JobSpec::PdfToJpg)
        let pages = 24;
        let dpi = 200;
        h.shell.submit_job(demo::heavy_request(pages, dpi));
        let start = Instant::now();
        let mut frame_times: Vec<Duration> = Vec::new();
        let mut running_frames = 0u32;
        let mut ui_actions_while_running = 0u32;
        let mut pages_seen: Vec<Page> = Vec::new();
        let mut step = 0u32;
        let mut dark_while_running = false;
        let mut max_gap = Duration::ZERO;
        let mut last_frame_end = Instant::now();
        loop {
            // waktu nyata (bukan sintetis) agar animasi/elapsed realistis
            let t = start.elapsed().as_secs_f64() + 100.0;
            let mut events = vec![];
            let busy = h.shell.jobs.is_busy();
            if busy {
                running_frames += 1;
                // jadwal interaksi pengguna selama job berjalan
                match running_frames {
                    8 => events.push(Event::PointerMoved(
                        h.shell.report.sidebar.nav_rects[2].center(),
                    )),
                    10 => events.push(Event::PointerButton {
                        pos: h.shell.report.sidebar.nav_rects[2].center(),
                        button: PointerButton::Primary,
                        pressed: true,
                        modifiers: Default::default(),
                    }),
                    11 => events.push(Event::PointerButton {
                        pos: h.shell.report.sidebar.nav_rects[2].center(),
                        button: PointerButton::Primary,
                        pressed: false,
                        modifiers: Default::default(),
                    }),
                    20 => events.push(Event::PointerMoved(Pos2::new(
                        SIDEBAR_W - 30.0,
                        h.shell.report.sidebar.footer_rect.center().y,
                    ))),
                    22 => events.push(Event::PointerButton {
                        pos: Pos2::new(
                            SIDEBAR_W - 30.0,
                            h.shell.report.sidebar.footer_rect.center().y,
                        ),
                        button: PointerButton::Primary,
                        pressed: true,
                        modifiers: Default::default(),
                    }),
                    23 => events.push(Event::PointerButton {
                        pos: Pos2::new(
                            SIDEBAR_W - 30.0,
                            h.shell.report.sidebar.footer_rect.center().y,
                        ),
                        button: PointerButton::Primary,
                        pressed: false,
                        modifiers: Default::default(),
                    }),
                    32 => {
                        let (_, dk) = super::super::components::theme_switch::segment_rects(
                            h.shell.report.topbar.theme,
                        );
                        events.push(Event::PointerMoved(dk.center()));
                    }
                    34 | 35 => {
                        let (_, dk) = super::super::components::theme_switch::segment_rects(
                            h.shell.report.topbar.theme,
                        );
                        events.push(Event::PointerButton {
                            pos: dk.center(),
                            button: PointerButton::Primary,
                            pressed: running_frames == 34,
                            modifiers: Default::default(),
                        });
                    }
                    _ => {}
                }
            }
            let raw = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, h.size)),
                time: Some(t),
                events,
                ..Default::default()
            };
            let shell = &mut h.shell;
            let gap = last_frame_end.elapsed();
            let t0 = Instant::now();
            let _ = h.ctx.run(raw, |ctx| shell.ui(ctx));
            let ft = t0.elapsed();
            last_frame_end = Instant::now();
            frame_times.push(ft);
            if busy {
                max_gap = max_gap.max(gap);
                if !pages_seen.contains(&h.shell.page) {
                    pages_seen.push(h.shell.page);
                }
                if h.shell.page == Page::Recent || h.shell.page == Page::Settings {
                    ui_actions_while_running += 1;
                }
                if h.shell.mode == ThemeMode::Dark && h.shell.jobs.is_busy() {
                    dark_while_running = true;
                }
            }
            step += 1;
            if !h.shell.jobs.is_busy() && step > 5 {
                break;
            }
            assert!(
                start.elapsed() < Duration::from_secs(240),
                "job nyata tidak selesai dalam 240 dtk"
            );
            std::thread::sleep(Duration::from_millis(8));
        }
        let job = h.shell.jobs.jobs()[0].clone();
        let job_secs = job.elapsed.unwrap().as_secs_f64();
        let max_frame = frame_times.iter().max().copied().unwrap();
        let mut sorted = frame_times.clone();
        sorted.sort();
        let p95 = sorted[(sorted.len() as f64 * 0.95) as usize - 1];
        eprintln!(
            "RESPONSIVE: job nyata {} hal @{} DPI = {:.2} dtk | frame: {} total, {} saat berjalan | max frame {:?}, p95 {:?} | jeda antar frame maks {:?} | halaman dikunjungi saat berjalan: {:?}",
            pages, dpi, job_secs, frame_times.len(), running_frames, max_frame, p95, max_gap, pages_seen
        );
        assert_eq!(job.state, JobState::Success, "{:?}", job.message);
        assert!(
            job.message
                .as_deref()
                .unwrap()
                .contains(&format!("{pages} halaman")),
            "{:?}",
            job.message
        );
        let out = job.output.clone().unwrap();
        assert!(
            std::fs::read_dir(&out).unwrap().count() >= pages,
            "semua halaman harus menjadi file JPG"
        );
        // job benar-benar berjalan bersamaan dengan UI (bukan selesai instan)
        assert!(running_frames >= 40, "UI hanya sempat menggambar {running_frames} frame saat job berjalan; job terlalu singkat ({job_secs:.2}s)");
        // pengguna dapat berinteraksi selama job berjalan
        assert!(
            pages_seen.contains(&Page::Recent) && pages_seen.contains(&Page::Settings),
            "navigasi saat job berjalan: {pages_seen:?}"
        );
        assert!(
            ui_actions_while_running > 0 && dark_while_running,
            "pergantian halaman/tema saat job berjalan"
        );
        // UI tidak macet: tidak ada frame yang mendekati durasi job (bila dijalankan di UI thread, 1 frame = seluruh durasi job)
        assert!(
            max_frame < Duration::from_millis(250),
            "frame terlalu lambat: {max_frame:?}"
        );
        assert!(
            max_frame.as_secs_f64() * 8.0 < job_secs,
            "frame terpanjang {max_frame:?} tidak jauh lebih kecil dari durasi job {job_secs:.2}s"
        );
        assert!(
            max_gap < Duration::from_millis(400),
            "jeda antar frame terlalu besar: {max_gap:?}"
        );
        let _ = std::fs::remove_dir_all(demo::demo_dir().join("heavy_out"));
    }

    // ----- F5: folder ekspor, favorit, konflik multi-output -----

    fn f5_dirs(tag: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
        let root =
            std::env::temp_dir().join(format!("pdfstudio_f5_shell_{}_{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&root);
        let def = root.join("default");
        let custom = root.join("custom");
        let src = root.join("source");
        std::fs::create_dir_all(&def).unwrap();
        std::fs::create_dir_all(&custom).unwrap();
        std::fs::create_dir_all(&src).unwrap();
        (root, def, custom, src)
    }

    #[test]
    fn export_priority_override_then_default_then_source_and_default_unchanged() {
        use crate::store::export::{ExportMode, ExportSelection};
        let (root, def, custom, src) = f5_dirs("priority");
        let input = src.join("in.pdf");
        crate::create::text_to_pdf(&["Fixture".into()], &input).unwrap();
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0));
        h.shell.store.set_default_export_folder(Some(&def)).unwrap();
        let spec = || JobSpec::Compress {
            input: input.clone(),
            out: src.join("in_kompres.pdf"),
        };
        // 1) Override per operasi menang atas default.
        h.shell.export_selection = ExportSelection {
            mode: ExportMode::Custom,
            custom_folder: Some(custom.display().to_string()),
        };
        h.shell.request_job("Compress PDF", spec());
        wait_idle(&mut h, 10);
        assert!(custom.join("in_kompres.pdf").is_file());
        // default Settings tidak berubah dan override tidak terbawa operasi berikutnya.
        assert_eq!(
            h.shell.store.config.default_export_folder.as_deref(),
            Some(def.display().to_string().as_str())
        );
        assert_eq!(h.shell.export_selection.mode, ExportMode::Default);
        // 2) Tanpa override: default Settings dipakai.
        h.shell.request_job("Compress PDF", spec());
        wait_idle(&mut h, 10);
        assert!(def.join("in_kompres.pdf").is_file());
        // 3) Mode sumber: folder file sumber dipakai meski default ada.
        h.shell.export_selection = ExportSelection {
            mode: ExportMode::Source,
            custom_folder: None,
        };
        h.shell.request_job("Compress PDF", spec());
        wait_idle(&mut h, 10);
        assert!(src.join("in_kompres.pdf").is_file());
        std::fs::remove_file(src.join("in_kompres.pdf")).unwrap();
        // 4) Default dihapus: jatuh ke folder sumber (prioritas terakhir).
        h.shell.store.set_default_export_folder(None).unwrap();
        h.shell.request_job("Compress PDF", spec());
        wait_idle(&mut h, 10);
        assert!(src.join("in_kompres.pdf").is_file());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn real_backend_writes_to_priority_folder_and_storage_counts_actual_output() {
        use crate::store::export::{ExportMode, ExportSelection};
        let (root, def, custom, src) = f5_dirs("real_priority");
        let input = src.join("dok.pdf");
        let pages: Vec<String> = vec!["Halaman satu\nIsi dokumen uji".into()];
        crate::create::text_to_pdf(&pages, &input).unwrap();
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0));
        h.shell.store.set_default_export_folder(Some(&def)).unwrap();
        let spec = || JobSpec::Rotate {
            input: input.clone(),
            out: src.join("dok_putar.pdf"),
            pages: String::new(),
            angle: 90,
        };
        // 1) Override per operasi → backend menulis ke folder custom.
        h.shell.export_selection = ExportSelection {
            mode: ExportMode::Custom,
            custom_folder: Some(custom.display().to_string()),
        };
        h.shell.request_job("Rotate PDF", spec());
        wait_idle(&mut h, 20);
        let out_custom = custom.join("dok_putar.pdf");
        assert!(out_custom.is_file(), "output harus ada di folder override");
        assert!(std::fs::read(&out_custom).unwrap().starts_with(b"%PDF"));
        assert!(!def.join("dok_putar.pdf").exists());
        assert!(!src.join("dok_putar.pdf").exists());
        let rec = h.shell.store.history.records.first().expect("riwayat");
        assert_eq!(rec.tool_id, "rotate_pdf");
        assert_eq!(rec.status, HistoryStatus::Success);
        assert_eq!(rec.output_files, vec![out_custom.display().to_string()]);
        let size = std::fs::metadata(&out_custom).unwrap().len();
        assert_eq!(rec.output_size_bytes, Some(size));
        // Storage widget menghitung file nyata yang dihasilkan backend.
        assert_eq!(
            crate::store::storage::used_bytes(&h.shell.store.history),
            size
        );
        assert_eq!(h.shell.report.sidebar.rect.width(), SIDEBAR_W);
        // 2) Tanpa override → default Settings dipakai backend.
        h.shell.request_job("Rotate PDF", spec());
        wait_idle(&mut h, 20);
        let out_def = def.join("dok_putar.pdf");
        assert!(out_def.is_file(), "output harus ada di folder default");
        assert!(!src.join("dok_putar.pdf").exists());
        // 3) Mode sumber → folder sumber dipakai meski default ada.
        h.shell.export_selection = ExportSelection {
            mode: ExportMode::Source,
            custom_folder: None,
        };
        h.shell.request_job("Rotate PDF", spec());
        wait_idle(&mut h, 20);
        let out_src = src.join("dok_putar.pdf");
        assert!(out_src.is_file(), "output harus ada di folder sumber");
        // Total storage = jumlah tiga file nyata (tanpa duplikasi).
        let total = size
            + std::fs::metadata(&out_def).unwrap().len()
            + std::fs::metadata(&out_src).unwrap().len();
        assert_eq!(
            crate::store::storage::used_bytes(&h.shell.store.history),
            total
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn editor_workspace_click_text_type_and_save_exports_real_pdf() {
        let root =
            std::env::temp_dir().join(format!("pdfstudio_editor_e2e_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let src = root.join("src");
        let out_dir = root.join("out");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&out_dir).unwrap();
        let input = src.join("dok.pdf");
        crate::create::text_to_pdf(
            &[
                "Halaman satu\nIsi dokumen uji".to_string(),
                "Halaman dua".to_string(),
            ],
            &input,
        )
        .unwrap();
        let mut h = Harness::new(ThemeMode::Light, Page::Editor, vec2(1280.0, 800.0));
        h.shell
            .store
            .set_default_export_folder(Some(&out_dir))
            .unwrap();
        h.shell.editor.open(&h.ctx, input.clone());
        h.shell.navigate(Page::Editor);
        // Tunggu thread pemuat metadata + segmen teks selesai.
        let t0 = Instant::now();
        while !h.shell.editor.is_loaded() {
            h.frame(vec![]);
            assert!(
                t0.elapsed() < Duration::from_secs(20),
                "editor tidak selesai memuat PDF"
            );
            std::thread::sleep(Duration::from_millis(15));
        }
        for _ in 0..3 {
            h.frame(vec![]);
        }
        let cont = h.shell.report.content.rect;
        let er = Rect::from_min_size(cont.min, vec2(cont.width().min(CONTENT_MAX), cont.height()));
        assert!(
            er.width() >= 900.0 && er.width() < 1000.0,
            "lebar editor tak terduga: {er:?}"
        );

        // 1) Klik ikon alat Teks di rail kiri (item kedua, 30x30, mulai y=8 + 36*i).
        let rail_text = Pos2::new(
            er.left() + 19.0,
            er.top() + editor::TOOLBAR_H + 8.0 + 36.0 + 15.0,
        );
        h.click(rail_text);

        // 2) Klik tengah halaman di kanvas -> buat kotak teks baru + fokus panel properti.
        let body_top = er.top() + editor::TOOLBAR_H;
        let (left_w, right_w) = (196.0_f32, 212.0_f32);
        let canvas_cx = er.left() + 38.0 + left_w + (er.width() - 38.0 - left_w - right_w) / 2.0;
        let canvas_cy = body_top + (er.bottom() - body_top - editor::STATUS_H) / 2.0;
        h.click(Pos2::new(canvas_cx, canvas_cy));

        // 3) Ketik ke kotak teks yang baru dibuat (fokus otomatis dari panel properti).
        h.frame(vec![Event::Text("Halo Editor".into())]);
        h.frame(vec![]);

        // 4) Klik tombol "Simpan salinan PDF" di toolbar kanan atas.
        let label = "Simpan salinan PDF";
        let gw = h.ctx.fonts(|f| {
            f.layout_no_wrap(
                label.into(),
                crate::ui::fonts::font(
                    crate::ui::fonts::Weight::SemiBold,
                    crate::ui::fonts::size::SMALL,
                ),
                eframe::egui::Color32::WHITE,
            )
            .size()
            .x
        });
        let save_w = (gw + 36.0 + 23.0).ceil();
        let save_pos = Pos2::new(er.right() - 10.0 - save_w / 2.0, er.top() + 22.0);
        h.click(save_pos);

        // Job nyata lewat antrean Shell (bukan executor palsu).
        wait_idle(&mut h, 60);
        for _ in 0..3 {
            h.frame(vec![]);
        }
        let out = out_dir.join("dok_edit.pdf");
        assert!(
            out.is_file(),
            "PDF hasil edit harus ada di folder ekspor default: {}",
            out.display()
        );
        let rec = h
            .shell
            .store
            .history
            .records
            .first()
            .expect("riwayat job edit");
        assert_eq!(rec.tool_id, "edit_pdf");
        assert_eq!(rec.status, HistoryStatus::Success);
        let info = crate::edit::inspect_document(&out).unwrap();
        assert_eq!(info.len(), 2);
        let segs = crate::edit::extract_source_segments(&out, &info).unwrap();
        let text: String = segs
            .iter()
            .flatten()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("Halaman satu"), "{text}");
        assert!(text.contains("Halaman dua"), "{text}");
        assert!(text.contains("Halo Editor"), "{text}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn export_destination_snapshot_and_invalid_folder_has_no_silent_fallback() {
        use crate::store::export::{ExportMode, ExportSelection};
        let (root, def, custom, src) = f5_dirs("snapshot");
        let input = src.join("in.pdf");
        crate::create::text_to_pdf(&["Fixture".into()], &input).unwrap();
        let mut h = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0));
        h.shell.store.set_default_export_folder(Some(&def)).unwrap();
        // Tujuan di-snapshot saat request; perubahan setting setelahnya tidak memengaruhi job.
        h.shell.request_job(
            "Compress PDF",
            JobSpec::Compress {
                input: input.clone(),
                out: src.join("in_kompres.pdf"),
            },
        );
        h.shell
            .store
            .set_default_export_folder(Some(&custom))
            .unwrap();
        wait_idle(&mut h, 10);
        assert!(def.join("in_kompres.pdf").is_file());
        assert!(!custom.join("in_kompres.pdf").exists());
        assert_eq!(
            h.shell.store.config.default_export_folder.as_deref(),
            Some(custom.display().to_string().as_str())
        );
        // Job berikutnya memakai default baru.
        h.shell.request_job(
            "Compress PDF",
            JobSpec::Compress {
                input: input.clone(),
                out: src.join("in_kompres.pdf"),
            },
        );
        wait_idle(&mut h, 10);
        assert!(custom.join("in_kompres.pdf").is_file());

        // Folder override tidak ada: gagal eksplisit, tidak fallback diam-diam ke default/sumber.
        let mut h2 = Harness::new(ThemeMode::Light, Page::Dashboard, vec2(1280.0, 800.0));
        h2.shell
            .store
            .set_default_export_folder(Some(&def))
            .unwrap();
        h2.shell.export_selection = ExportSelection {
            mode: ExportMode::Custom,
            custom_folder: Some(root.join("tidak-ada").display().to_string()),
        };
        h2.shell.request_job(
            "Compress PDF",
            JobSpec::Compress {
                input: input.clone(),
                out: src.join("in_kompres.pdf"),
            },
        );
        wait_idle(&mut h2, 5);
        assert!(h2.shell.jobs.jobs().is_empty());
        let err = h2
            .shell
            .toasts
            .items()
            .iter()
            .find(|t| t.kind == ToastKind::Error)
            .expect("toast error folder");
        assert!(err.message.contains("tidak tersedia"), "{}", err.message);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn favorite_toggle_and_remove_visible_immediately_and_survive_reload() {
        let mut h = Harness::new(ThemeMode::Light, Page::Favorites, vec2(1280.0, 800.0));
        let dir = h.shell.store.dir.clone();
        h.shell.toggle_favorite("merge_pdf");
        h.frame(vec![]);
        assert!(h.shell.store.favorites.is_favorite("merge_pdf"));
        let reloaded = StoreManager::load_from(dir.clone());
        assert!(reloaded.favorites.is_favorite("merge_pdf"));
        // Hapus: langsung hilang dari state dan dari file.
        h.shell.toggle_favorite("merge_pdf");
        h.frame(vec![]);
        assert!(!h.shell.store.favorites.is_favorite("merge_pdf"));
        let reloaded2 = StoreManager::load_from(dir.clone());
        assert!(!reloaded2.favorites.is_favorite("merge_pdf"));
        let raw = std::fs::read_to_string(dir.join("favorites.json")).unwrap();
        assert!(!raw.contains("merge_pdf"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn all_tools_page_layout_tabs_navigation_and_favorites() {
        use super::content::{
            active_tool_tab, ToolTab, ALL_TOOLS_CARD_H, ALL_TOOLS_CARD_W, ALL_TOOLS_FILTER_H,
            ALL_TOOLS_GAP_X, ALL_TOOLS_GAP_Y, TOOL_CARDS,
        };
        let mut h = Harness::new(ThemeMode::Light, Page::AllTools, vec2(1440.0, 900.0));
        let layout = h
            .shell
            .report
            .content
            .all_tools
            .clone()
            .expect("layout Semua Alat");
        assert!(
            (layout.filter_rect.width() - 1136.0).abs() <= 1.0,
            "lebar baris filter {}",
            layout.filter_rect.width()
        );
        assert_eq!(layout.filter_rect.height(), ALL_TOOLS_FILTER_H);
        assert_eq!(layout.tabs.len(), 5);
        assert_eq!(layout.tabs[0].0, ToolTab::Semua);
        for i in 1..layout.tabs.len() {
            assert!(
                (layout.tabs[i].1.left() - layout.tabs[i - 1].1.left() - 130.0).abs() < 0.5,
                "jarak tab {}",
                i
            );
        }
        // Tab "Semua": 12 kartu unggulan 4 kolom × 3 baris, ukuran & jarak persis desain.
        assert_eq!(layout.cards.len(), 12);
        let first = layout.cards[0].1;
        assert!(
            (first.width() - ALL_TOOLS_CARD_W).abs() < 0.05,
            "width {}",
            first.width()
        );
        assert!((first.height() - ALL_TOOLS_CARD_H).abs() < 0.05);
        assert_eq!(layout.cards[0].0, crate::tools::Tool::MergePdf);
        assert_eq!(layout.cards[11].0, crate::tools::Tool::ProtectPdf);
        assert!(
            (first.top() - layout.filter_rect.bottom() - 26.0).abs() < 0.75,
            "jarak filter→grid {}",
            first.top() - layout.filter_rect.bottom()
        );
        assert!(
            (layout.cards[1].1.left() - first.right() - ALL_TOOLS_GAP_X).abs() < 0.75,
            "jarak horizontal {}",
            layout.cards[1].1.left() - first.right()
        );
        assert!(
            (layout.cards[4].1.top() - first.bottom() - ALL_TOOLS_GAP_Y).abs() < 0.75,
            "jarak vertikal {}",
            layout.cards[4].1.top() - first.bottom()
        );
        for (i, (_, a)) in layout.cards.iter().enumerate() {
            assert!(
                h.shell.report.content.rect.expand(0.5).contains_rect(*a),
                "kartu {i} keluar konten: {a:?}"
            );
            for (_, b) in layout.cards.iter().skip(i + 1) {
                assert_no_overlap("card", *a, "card", *b);
            }
        }
        let tab_rect = |t: ToolTab| layout.tabs.iter().find(|(x, _)| *x == t).expect("tab").1;
        // Klik tab kategori menyaring grid; semua tool backend tetap terjangkau.
        for (tab, expected_count) in [
            (ToolTab::Organisasi, 7usize),
            (ToolTab::Optimasi, 3),
            (ToolTab::Konversi, 10),
            (ToolTab::EditKeamanan, 12),
        ] {
            let r = tab_rect(tab);
            h.click(Pos2::new(r.left() + 12.0, r.center().y));
            assert_eq!(active_tool_tab(&h.ctx), tab, "tab {tab:?}");
            assert_eq!(h.shell.page, Page::AllTools);
            let filtered = h.shell.report.content.all_tools.clone().unwrap();
            let expected: Vec<_> = TOOL_CARDS
                .iter()
                .filter(|c| c.tab == tab)
                .map(|c| c.tool)
                .collect();
            let got: Vec<_> = filtered.cards.iter().map(|(t, _)| *t).collect();
            assert_eq!(got, expected, "isi tab {tab:?}");
            assert_eq!(got.len(), expected_count, "jumlah tab {tab:?}");
        }
        // Kembali ke Semua lalu uji favorit (bintang) dan navigasi kartu.
        let r = tab_rect(ToolTab::Semua);
        h.click(Pos2::new(r.left() + 12.0, r.center().y));
        assert_eq!(active_tool_tab(&h.ctx), ToolTab::Semua);
        let all = h.shell.report.content.all_tools.clone().unwrap();
        let card = all.cards[0].1;
        h.frame(vec![Event::PointerMoved(card.center())]);
        let star = Pos2::new(card.right() - 19.0, card.top() + 19.0);
        h.click(star);
        assert!(h.shell.store.favorites.is_favorite("merge_pdf"));
        assert_eq!(h.shell.page, Page::AllTools, "bintang tidak membuka tool");
        h.click(star);
        assert!(!h.shell.store.favorites.is_favorite("merge_pdf"));
        assert_eq!(h.shell.page, Page::AllTools);
        h.click(card.center());
        assert_eq!(h.shell.page, Page::Tool(crate::tools::Tool::MergePdf));
    }

    #[test]
    fn multi_output_conflict_confirm_cancel_alt_and_overwrite_with_real_backend() {
        let (root, _def, _custom, src) = f5_dirs("multi_confirm");
        let input = src.join("dok.pdf");
        let pages: Vec<String> = (1..=2).map(|i| format!("Halaman {i}\nIsi uji")).collect();
        crate::create::text_to_pdf(&pages, &input).unwrap();
        let out = src.clone();
        let hal1 = out.join("dok_hal1.pdf");
        let hal2 = out.join("dok_hal2.pdf");
        std::fs::write(&hal1, b"OLD-HAL1").unwrap();
        let mut h = Harness::new(ThemeMode::Dark, Page::Dashboard, vec2(1280.0, 800.0));
        let split_spec = || JobSpec::Split {
            input: input.clone(),
            dir: out.clone(),
            mode: crate::pdf_ops::SplitMode::EachPage,
        };
        // 1) Konflik terdeteksi di worker; dialog muncul; Batal tidak mengubah apa pun.
        h.shell
            .request_job_keyed("Split PDF", split_spec(), Some("f5-split"));
        wait_idle(&mut h, 15);
        assert!(
            h.shell.confirm.is_some(),
            "dialog multi-output harus muncul"
        );
        assert_eq!(std::fs::read(&hal1).unwrap(), b"OLD-HAL1");
        assert!(!hal2.exists());
        let cancel = h
            .shell
            .report
            .confirm
            .as_ref()
            .unwrap()
            .cancel_rect
            .center();
        h.click(cancel);
        std::thread::sleep(Duration::from_millis(50));
        h.frame(vec![]);
        assert!(h.shell.confirm.is_none());
        assert_eq!(std::fs::read(&hal1).unwrap(), b"OLD-HAL1");
        assert!(!hal2.exists());
        // 2) Timpa semua: file lama diganti hasil baru, hal2 dibuat, backup dibersihkan.
        h.shell
            .request_job_keyed("Split PDF", split_spec(), Some("f5-split"));
        wait_idle(&mut h, 15);
        assert!(h.shell.confirm.is_some());
        let ok = h
            .shell
            .report
            .confirm
            .as_ref()
            .unwrap()
            .confirm_rect
            .center();
        h.click(ok);
        wait_idle(&mut h, 20);
        assert!(h.shell.confirm.is_none());
        assert!(std::fs::read(&hal1).unwrap().starts_with(b"%PDF"));
        assert!(std::fs::read(&hal2).unwrap().starts_with(b"%PDF"));
        let backups: Vec<_> = std::fs::read_dir(&out)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains("pdfstudio-backup"))
            .collect();
        assert!(backups.is_empty());
        // Riwayat mencatat kedua file output nyata (bukan seluruh isi folder).
        let rec = h.shell.store.history.records.first().expect("riwayat");
        assert_eq!(rec.tool_id, "split_pdf");
        assert_eq!(rec.status, HistoryStatus::Success);
        assert_eq!(rec.output_files.len(), 2);
        // 3) Folder baru: file lama tidak disentuh, hasil masuk folder unik.
        h.shell
            .request_job_keyed("Split PDF", split_spec(), Some("f5-split"));
        wait_idle(&mut h, 15);
        assert!(h.shell.confirm.is_some());
        let alt = h
            .shell
            .report
            .confirm
            .as_ref()
            .unwrap()
            .alt_rect
            .unwrap()
            .center();
        h.click(alt);
        wait_idle(&mut h, 20);
        assert!(h.shell.confirm.is_none());
        let new_dir = root.join("source (2)");
        assert!(
            new_dir.is_dir(),
            "folder baru harus dibuat: {}",
            new_dir.display()
        );
        assert!(new_dir.join("dok_hal1.pdf").is_file());
        assert!(new_dir.join("dok_hal2.pdf").is_file());
        let _ = std::fs::remove_dir_all(&root);
    }
}
