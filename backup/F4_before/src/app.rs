// GUI PDF Studio (egui/eframe).
use crate::env_check::EnvCheck;
use crate::pdf_ops::SplitMode;
use crate::tools::{run_job, JobSpec, Tool, GROUPS};
use eframe::egui;
use std::path::{Path, PathBuf};

pub struct App {
    env: EnvCheck,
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
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        cc.egui_ctx.set_style(style);

        let mut app = Self {
            env: EnvCheck::start(&cc.egui_ctx),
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
                self.output = std::env::current_dir()
                    .unwrap_or_default()
                    .join("formulir.pdf")
                    .display()
                    .to_string();
            }
            _ => {}
        }
    }

    fn refresh_output(&mut self) {
        match self.tool {
            Tool::CreateForms | Tool::ValidatePdf => return,
            _ => {}
        }
        let Some(first) = self.inputs.first().cloned() else { return };
        let dir = first.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let stem = first.file_stem().and_then(|s| s.to_str()).unwrap_or("dokumen").to_string();
        if self.tool.is_multi_output() {
            self.out_dir = dir.display().to_string();
            return;
        }
        if self.tool == Tool::ComparePdf {
            let stem_b = self
                .inputs
                .get(1)
                .and_then(|p| p.file_stem())
                .and_then(|s| s.to_str())
                .unwrap_or("B");
            self.output = dir.join(format!("{stem}_vs_{stem_b}.txt")).display().to_string();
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
            if self.tool == Tool::ComparePdf {
                self.inputs = picked.into_iter().take(2).collect();
            } else {
                self.inputs = picked;
            }
            self.result = None;
            self.refresh_output();
        }
    }

    fn first_input(&self) -> Result<PathBuf, String> {
        self.inputs
            .first()
            .cloned()
            .ok_or_else(|| "Pilih file input terlebih dahulu.".to_string())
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
            Tool::MergePdf => JobSpec::Merge { out: self.out_path()?, inputs: self.inputs.clone() },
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
            Tool::RemovePages => {
                JobSpec::RemovePages { input: self.first_input()?, out: self.out_path()?, pages: self.pages.clone() }
            }
            Tool::ExtractPages => {
                JobSpec::ExtractPages { input: self.first_input()?, out: self.out_path()?, pages: self.pages.clone() }
            }
            Tool::OrganizePdf => {
                JobSpec::Organize { input: self.first_input()?, out: self.out_path()?, order: self.order.clone() }
            }
            Tool::ScanToPdf => {
                JobSpec::ScanToPdf { out: self.out_path()?, inputs: self.inputs.clone(), grayscale: self.grayscale }
            }
            Tool::CompressPdf => JobSpec::Compress { input: self.first_input()?, out: self.out_path()? },
            Tool::RepairPdf => JobSpec::Repair { input: self.first_input()?, out: self.out_path()? },
            Tool::OcrPdf => JobSpec::Ocr { input: self.first_input()?, out: self.out_path()?, lang: self.lang.clone() },
            Tool::JpgToPdf => JobSpec::ImagesToPdf { out: self.out_path()?, inputs: self.inputs.clone() },
            Tool::WordToPdf | Tool::PptToPdf | Tool::ExcelToPdf => {
                JobSpec::OfficeToPdf { input: self.first_input()?, out: self.out_path()? }
            }
            Tool::HtmlToPdf => JobSpec::HtmlToPdf { input: self.first_input()?, out: self.out_path()? },
            Tool::PdfToJpg => {
                let input = self.first_input()?;
                let dir = self.out_dir_path()?;
                JobSpec::PdfToJpg { input, dir, dpi: self.dpi, quality: self.quality, grayscale: self.grayscale }
            }
            Tool::PdfToWord => JobSpec::PdfToDocx { input: self.first_input()?, out: self.out_path()? },
            Tool::PdfToPpt => JobSpec::PdfToPptx { input: self.first_input()?, out: self.out_path()? },
            Tool::PdfToExcel => JobSpec::PdfToXlsx { input: self.first_input()?, out: self.out_path()? },
            Tool::PdfToPdfA => JobSpec::PdfToPdfA { input: self.first_input()?, out: self.out_path()? },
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
            Tool::UnlockPdf => {
                JobSpec::Unlock { input: self.first_input()?, out: self.out_path()?, password: self.password.clone() }
            }
            Tool::ProtectPdf => JobSpec::Protect {
                input: self.first_input()?,
                out: self.out_path()?,
                user_password: self.password.clone(),
                owner_password: self.owner_password.clone(),
            },
            Tool::SignPdf => {
                let signature = self
                    .signature
                    .clone()
                    .ok_or_else(|| "Pilih gambar tanda tangan (PNG/JPG) terlebih dahulu.".to_string())?;
                let page = if self.sign_page == 0 { None } else { Some(self.sign_page) };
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
                if self.inputs.len() < 2 {
                    return Err("Pilih tepat 2 file PDF untuk dibandingkan.".to_string());
                }
                let report = if self.output.trim().is_empty() { None } else { Some(PathBuf::from(self.output.trim())) };
                JobSpec::Compare { a: self.inputs[0].clone(), b: self.inputs[1].clone(), report }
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
                JobSpec::CreateForm { out: self.out_path()?, title: self.form_title.clone(), fields }
            }
            Tool::ValidatePdf => JobSpec::Validate { input: self.first_input()? },
            Tool::TranslatePdf => JobSpec::Translate {
                input: self.first_input()?,
                out: self.out_path()?,
                from: self.trans_from.clone(),
                to: self.trans_to.clone(),
            },
        })
    }

    fn run_tool(&mut self) {
        // Masih sinkron (UI lama); job runner berbasis thread menyusul di F4.
        let res = self.build_job().and_then(run_job);
        self.result = Some(res);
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
    fn input_picker(&mut self, ui: &mut egui::Ui, btn: &str, filter: &str, exts: &[&str], multiple: bool) {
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
            ui.add(egui::TextEdit::singleline(&mut self.output).desired_width(w));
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
                }
            }
        });
    }

    fn out_dir_row(&mut self, ui: &mut egui::Ui, label: &str) {
        ui.horizontal(|ui| {
            ui.label(label);
            let w = (ui.available_width() - 110.0).max(160.0);
            ui.add(egui::TextEdit::singleline(&mut self.out_dir).desired_width(w));
            if ui.button("Pilih Folder...").clicked() {
                let mut d = rfd::FileDialog::new();
                if Path::new(&self.out_dir).exists() {
                    d = d.set_directory(&self.out_dir);
                }
                if let Some(p) = d.pick_folder() {
                    self.out_dir = p.display().to_string();
                }
            }
        });
    }

    fn pages_row(&mut self, ui: &mut egui::Ui, label: &str, hint_text: &str) {
        ui.horizontal(|ui| {
            ui.label(label);
            ui.add(egui::TextEdit::singleline(&mut self.pages).hint_text(hint_text).desired_width(220.0));
        });
        hint(ui, "Kosongkan untuk semua halaman. Contoh: 1,3,5-8");
    }

    fn show_tool(&mut self, ui: &mut egui::Ui) {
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
                hint(ui, "Urutan penggabungan mengikuti urutan file yang dipilih.");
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
                        ui.add(egui::TextEdit::singleline(&mut self.ranges).hint_text("1-3,4-6").desired_width(200.0));
                    });
                    hint(ui, "Setiap rentang dipisah koma menjadi satu file.");
                } else if self.split_mode == 2 {
                    ui.horizontal(|ui| {
                        ui.label("N:");
                        ui.add(egui::DragValue::new(&mut self.chunk).range(1..=500).suffix(" halaman"));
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
                    ui.add(egui::TextEdit::singleline(&mut self.order).hint_text("contoh: 3,1,2,4-6").desired_width(220.0));
                });
                hint(ui, "Tulis nomor halaman sesuai urutan yang diinginkan. Rentang (a-b) diperbolehkan.");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::ScanToPdf => {
                section(ui, "File gambar hasil scan");
                self.input_picker(ui, "Pilih Gambar...", "Gambar", &["jpg", "jpeg", "png", "bmp", "webp", "tif", "tiff"], true);
                ui.checkbox(&mut self.grayscale, "Efek scan hitam-putih (grayscale)");
                hint(ui, "Setiap gambar diletakkan di halaman A4 dengan margin 24 pt, mengikuti urutan file.");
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
                    ui.add(egui::TextEdit::singleline(&mut self.lang).hint_text("eng / ind / eng+ind").desired_width(160.0));
                });
                hint(ui, "Kode bahasa Tesseract, contoh: eng, ind, eng+ind.");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
                hint(ui, "Butuh Tesseract OCR terpasang di komputer (gratis, lokal). Jika belum ada, aplikasi akan menampilkan panduan pemasangan.");
            }
            Tool::JpgToPdf => {
                section(ui, "File gambar");
                self.input_picker(ui, "Pilih Gambar...", "Gambar", &["jpg", "jpeg", "png", "bmp", "webp"], true);
                hint(ui, "Setiap gambar menjadi satu halaman PDF dengan ukuran mengikuti gambar.");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::WordToPdf => {
                section(ui, "File Word");
                self.input_picker(ui, "Pilih Dokumen Word...", "Word", &["docx", "doc"], false);
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
                hint(ui, "Jika LibreOffice terpasang, konversi mempertahankan format. Jika tidak, teks diekstrak ke PDF sederhana.");
            }
            Tool::PptToPdf => {
                section(ui, "File PowerPoint");
                self.input_picker(ui, "Pilih Presentasi...", "PowerPoint", &["pptx", "ppt"], false);
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
                hint(ui, "Jika LibreOffice terpasang, konversi mempertahankan format. Jika tidak, teks per slide diekstrak ke PDF sederhana.");
            }
            Tool::ExcelToPdf => {
                section(ui, "File Excel");
                self.input_picker(ui, "Pilih Spreadsheet...", "Excel", &["xlsx", "xls"], false);
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
                hint(ui, "Jika LibreOffice terpasang, konversi mempertahankan format. Jika tidak, teks sel diekstrak ke PDF sederhana.");
            }
            Tool::HtmlToPdf => {
                section(ui, "File HTML");
                self.input_picker(ui, "Pilih File HTML...", "HTML", &["html", "htm"], false);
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
                    ui.add(egui::DragValue::new(&mut self.dpi).range(36..=600).suffix(" DPI"));
                    ui.label("Kualitas JPG:");
                    ui.add(egui::DragValue::new(&mut self.quality).range(1..=100).suffix(" %"));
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
                hint(ui, "Best-effort: versi 1.4 + metadata XMP PDF/A-1b. Bukan konversi PDF/A tersertifikasi (font tidak di-embed ulang).");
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
                    ui.label("Posisi:");
                    egui::ComboBox::from_id_source("pn_pos")
                        .selected_text(["Bawah tengah", "Bawah kanan", "Atas tengah", "Atas kanan"][self.pn_pos.min(3)])
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.pn_pos, 0, "Bawah tengah");
                            ui.selectable_value(&mut self.pn_pos, 1, "Bawah kanan");
                            ui.selectable_value(&mut self.pn_pos, 2, "Atas tengah");
                            ui.selectable_value(&mut self.pn_pos, 3, "Atas kanan");
                        });
                });
                ui.horizontal(|ui| {
                    ui.label("Format:");
                    egui::ComboBox::from_id_source("pn_format")
                        .selected_text(["1", "Halaman 1", "1 / N", "Halaman 1 dari N"][self.pn_format.min(3)])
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
                    ui.add(egui::DragValue::new(&mut self.font_size).range(4.0..=72.0).speed(0.5).suffix(" pt"));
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
                    ui.add(egui::DragValue::new(&mut self.font_size).range(8.0..=200.0).speed(0.5).suffix(" pt"));
                    ui.label("Warna:");
                    ui.color_edit_button_rgb(&mut self.color);
                });
                ui.add(egui::Slider::new(&mut self.opacity, 0.05..=1.0).text("Transparansi (0 = transparan, 1 = pekat)"));
                ui.add(egui::Slider::new(&mut self.angle, 0.0..=90.0).text("Sudut miring").suffix("°"));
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
                ui.add(egui::TextEdit::multiline(&mut self.text).desired_rows(3).desired_width(f32::INFINITY));
                ui.horizontal(|ui| {
                    ui.label("Posisi X:");
                    ui.add(egui::DragValue::new(&mut self.x).range(0.0..=5000.0).suffix(" pt"));
                    ui.label("Y (dari bawah):");
                    ui.add(egui::DragValue::new(&mut self.y).range(0.0..=5000.0).suffix(" pt"));
                });
                ui.horizontal(|ui| {
                    ui.label("Ukuran font:");
                    ui.add(egui::DragValue::new(&mut self.font_size).range(4.0..=200.0).speed(0.5).suffix(" pt"));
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
                egui::Grid::new("crop_grid").num_columns(2).spacing([16.0, 8.0]).show(ui, |ui| {
                    ui.label("Kiri:");
                    ui.add(egui::DragValue::new(&mut self.margins[0]).range(0.0..=2000.0).suffix(" pt"));
                    ui.end_row();
                    ui.label("Bawah:");
                    ui.add(egui::DragValue::new(&mut self.margins[1]).range(0.0..=2000.0).suffix(" pt"));
                    ui.end_row();
                    ui.label("Kanan:");
                    ui.add(egui::DragValue::new(&mut self.margins[2]).range(0.0..=2000.0).suffix(" pt"));
                    ui.end_row();
                    ui.label("Atas:");
                    ui.add(egui::DragValue::new(&mut self.margins[3]).range(0.0..=2000.0).suffix(" pt"));
                    ui.end_row();
                });
                ui.checkbox(&mut self.crop_mediabox, "Pangkas MediaBox juga (bukan hanya CropBox)");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::UnlockPdf => {
                section(ui, "File PDF terkunci");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Password");
                ui.horizontal(|ui| {
                    ui.label("Password:");
                    ui.add(egui::TextEdit::singleline(&mut self.password).password(true).desired_width(240.0));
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
                    ui.add(egui::TextEdit::singleline(&mut self.password).password(true).desired_width(240.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Password owner (opsional):");
                    ui.add(egui::TextEdit::singleline(&mut self.owner_password).password(true).desired_width(200.0));
                });
                hint(ui, "Enkripsi RC4 128-bit (PDF 1.4). Password pengguna diperlukan untuk membuka file.");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::SignPdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Tanda tangan (gambar PNG/JPG, latar transparan lebih bagus)");
                if ui.button("Pilih Gambar Tanda Tangan...").clicked() {
                    let mut d = rfd::FileDialog::new().add_filter("Gambar", &["png", "jpg", "jpeg"]);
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
                    ui.add(egui::DragValue::new(&mut self.sign_width).range(30.0..=600.0).suffix(" pt"));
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
                egui::Grid::new("redact_grid").num_columns(2).spacing([16.0, 8.0]).show(ui, |ui| {
                    ui.label("X (dari kiri):");
                    ui.add(egui::DragValue::new(&mut self.x).range(0.0..=5000.0).suffix(" pt"));
                    ui.end_row();
                    ui.label("Y (dari atas):");
                    ui.add(egui::DragValue::new(&mut self.y).range(0.0..=5000.0).suffix(" pt"));
                    ui.end_row();
                    ui.label("Lebar:");
                    ui.add(egui::DragValue::new(&mut self.width).range(1.0..=5000.0).suffix(" pt"));
                    ui.end_row();
                    ui.label("Tinggi:");
                    ui.add(egui::DragValue::new(&mut self.height).range(1.0..=5000.0).suffix(" pt"));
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
                ui.add(egui::TextEdit::multiline(&mut self.form_fields).desired_rows(7).desired_width(f32::INFINITY));
                hint(ui, "Menghasilkan formulir PDF statis berisi label dan kotak isian kosong (belum field interaktif yang bisa diketik di PDF viewer).");
                section(ui, "Output");
                self.output_row(ui, "Simpan ke:");
            }
            Tool::ValidatePdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                hint(ui, "Tidak perlu file output. Hasil validasi ditampilkan di bawah.");
            }
            Tool::TranslatePdf => {
                section(ui, "File PDF");
                self.input_picker(ui, "Pilih PDF...", "PDF", &["pdf"], false);
                section(ui, "Bahasa");
                ui.horizontal(|ui| {
                    ui.label("Dari:");
                    egui::ComboBox::from_id_source("trans_from")
                        .selected_text(if self.trans_from == "en" { "Inggris (en)" } else { "Indonesia (id)" })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.trans_from, "en".to_string(), "Inggris (en)");
                            ui.selectable_value(&mut self.trans_from, "id".to_string(), "Indonesia (id)");
                        });
                    if ui.button("⇄ Tukar").clicked() {
                        std::mem::swap(&mut self.trans_from, &mut self.trans_to);
                    }
                    ui.label("Ke:");
                    egui::ComboBox::from_id_source("trans_to")
                        .selected_text(if self.trans_to == "id" { "Indonesia (id)" } else { "Inggris (en)" })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.trans_to, "id".to_string(), "Indonesia (id)");
                            ui.selectable_value(&mut self.trans_to, "en".to_string(), "Inggris (en)");
                        });
                });
                if self.trans_from == self.trans_to {
                    ui.colored_label(egui::Color32::from_rgb(255, 170, 120), "Bahasa sumber dan tujuan sama — pilih bahasa berbeda.");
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
        let btn = egui::Button::new(egui::RichText::new("Jalankan").strong().size(16.0)).min_size(egui::vec2(180.0, 40.0));
        if ui.add(btn).clicked() {
            self.run_tool();
        }

        if let Some(res) = &self.result {
            ui.add_space(10.0);
            ui.separator();
            let (color, title, body) = match res {
                Ok(msg) => (egui::Color32::from_rgb(120, 230, 140), "Berhasil", msg.as_str()),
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
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(225.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_space(6.0);
                    ui.heading("PDF Studio");
                    ui.label(egui::RichText::new("Lokal • Rust • Gratis").weak().size(12.0));
                    ui.separator();
                    let mut clicked: Option<Tool> = None;
                    for (group, tools) in GROUPS {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new(*group).strong().color(egui::Color32::from_rgb(130, 180, 255)));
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
                            Some(true) => (format!("{name}: OK"), egui::Color32::from_rgb(120, 220, 140)),
                            Some(false) => (format!("{name}: tidak ada"), egui::Color32::from_rgb(255, 160, 120)),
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
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                self.show_tool(ui);
                ui.add_space(24.0);
            });
        });
    }
}
