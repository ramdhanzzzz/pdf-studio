// Definisi tool PDF Studio + eksekusi pekerjaan (job) tanpa ketergantungan pada UI.
//
// `Tool`, `GROUPS`, dan metodenya dipindahkan apa adanya dari app.rs (F1).
// `JobSpec` + `run_job` menggantikan isi `App::execute()` agar pekerjaan bisa
// dijalankan di thread terpisah pada fase berikutnya. Pemanggilan fungsi backend
// (pdf_ops/create/convert/render) TIDAK diubah.
use crate::convert;
use crate::create;
use crate::pdf_ops::{self, SplitMode};
use crate::render;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    MergePdf,
    SplitPdf,
    RemovePages,
    ExtractPages,
    OrganizePdf,
    ScanToPdf,
    CompressPdf,
    RepairPdf,
    OcrPdf,
    JpgToPdf,
    WordToPdf,
    PptToPdf,
    ExcelToPdf,
    HtmlToPdf,
    PdfToJpg,
    PdfToWord,
    PdfToPpt,
    PdfToExcel,
    PdfToPdfA,
    RotatePdf,
    AddPageNumbers,
    AddWatermark,
    EditPdf,
    CropPdf,
    UnlockPdf,
    ProtectPdf,
    SignPdf,
    ComparePdf,
    RedactPdf,
    CreateForms,
    ValidatePdf,
    TranslatePdf,
}

pub const GROUPS: &[(&str, &[Tool])] = &[
    (
        "Organize PDF",
        &[
            Tool::MergePdf,
            Tool::SplitPdf,
            Tool::RemovePages,
            Tool::ExtractPages,
            Tool::OrganizePdf,
            Tool::ScanToPdf,
        ],
    ),
    (
        "Optimize PDF",
        &[Tool::CompressPdf, Tool::RepairPdf, Tool::OcrPdf],
    ),
    (
        "Convert to PDF",
        &[
            Tool::JpgToPdf,
            Tool::WordToPdf,
            Tool::PptToPdf,
            Tool::ExcelToPdf,
            Tool::HtmlToPdf,
        ],
    ),
    (
        "Convert from PDF",
        &[
            Tool::PdfToJpg,
            Tool::PdfToWord,
            Tool::PdfToPpt,
            Tool::PdfToExcel,
            Tool::PdfToPdfA,
        ],
    ),
    (
        "Edit PDF",
        &[
            Tool::RotatePdf,
            Tool::AddPageNumbers,
            Tool::AddWatermark,
            Tool::EditPdf,
            Tool::CropPdf,
            Tool::UnlockPdf,
            Tool::ProtectPdf,
            Tool::SignPdf,
        ],
    ),
    (
        "Additional Tools",
        &[
            Tool::ComparePdf,
            Tool::RedactPdf,
            Tool::CreateForms,
            Tool::ValidatePdf,
            Tool::TranslatePdf,
        ],
    ),
];

/// Semua ID tool stabil yang dikenal aplikasi (dipakai validasi favorit).
pub fn is_known_tool_id(id: &str) -> bool {
    GROUPS
        .iter()
        .flat_map(|(_, ts)| ts.iter())
        .any(|t| t.stable_id() == id)
}

/// Cari ID stabil dari judul tampilan tool (untuk riwayat job yang hanya membawa judul).
pub fn tool_id_for_title(title: &str) -> Option<&'static str> {
    GROUPS
        .iter()
        .flat_map(|(_, ts)| ts.iter())
        .find(|t| t.title() == title)
        .map(|t| t.stable_id())
}

impl Tool {
    /// ID stabil untuk favorites/history/telemetri. Jangan gunakan label tampilan (yang bisa berubah bahasa).
    pub fn stable_id(self) -> &'static str {
        match self {
            Tool::MergePdf => "merge_pdf",
            Tool::SplitPdf => "split_pdf",
            Tool::RemovePages => "remove_pages",
            Tool::ExtractPages => "extract_pages",
            Tool::OrganizePdf => "organize_pdf",
            Tool::ScanToPdf => "scan_to_pdf",
            Tool::CompressPdf => "compress_pdf",
            Tool::RepairPdf => "repair_pdf",
            Tool::OcrPdf => "ocr_pdf",
            Tool::JpgToPdf => "jpg_to_pdf",
            Tool::WordToPdf => "word_to_pdf",
            Tool::PptToPdf => "ppt_to_pdf",
            Tool::ExcelToPdf => "excel_to_pdf",
            Tool::HtmlToPdf => "html_to_pdf",
            Tool::PdfToJpg => "pdf_to_jpg",
            Tool::PdfToWord => "pdf_to_word",
            Tool::PdfToPpt => "pdf_to_ppt",
            Tool::PdfToExcel => "pdf_to_excel",
            Tool::PdfToPdfA => "pdf_to_pdfa",
            Tool::RotatePdf => "rotate_pdf",
            Tool::AddPageNumbers => "add_page_numbers",
            Tool::AddWatermark => "add_watermark",
            Tool::EditPdf => "edit_pdf",
            Tool::CropPdf => "crop_pdf",
            Tool::UnlockPdf => "unlock_pdf",
            Tool::ProtectPdf => "protect_pdf",
            Tool::SignPdf => "sign_pdf",
            Tool::ComparePdf => "compare_pdf",
            Tool::RedactPdf => "redact_pdf",
            Tool::CreateForms => "create_forms",
            Tool::ValidatePdf => "validate_pdf",
            Tool::TranslatePdf => "translate_pdf",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Tool::MergePdf => "Merge PDF",
            Tool::SplitPdf => "Split PDF",
            Tool::RemovePages => "Remove Pages",
            Tool::ExtractPages => "Extract Pages",
            Tool::OrganizePdf => "Organize PDF",
            Tool::ScanToPdf => "Scan to PDF",
            Tool::CompressPdf => "Compress PDF",
            Tool::RepairPdf => "Repair PDF",
            Tool::OcrPdf => "OCR PDF",
            Tool::JpgToPdf => "JPG to PDF",
            Tool::WordToPdf => "Word to PDF",
            Tool::PptToPdf => "PowerPoint to PDF",
            Tool::ExcelToPdf => "Excel to PDF",
            Tool::HtmlToPdf => "HTML to PDF",
            Tool::PdfToJpg => "PDF to JPG",
            Tool::PdfToWord => "PDF to Word",
            Tool::PdfToPpt => "PDF to PowerPoint",
            Tool::PdfToExcel => "PDF to Excel",
            Tool::PdfToPdfA => "PDF to PDF/A",
            Tool::RotatePdf => "Rotate PDF",
            Tool::AddPageNumbers => "Add Page Numbers",
            Tool::AddWatermark => "Add Watermark",
            Tool::EditPdf => "Edit PDF",
            Tool::CropPdf => "Crop PDF",
            Tool::UnlockPdf => "Unlock PDF",
            Tool::ProtectPdf => "Protect PDF",
            Tool::SignPdf => "Sign PDF",
            Tool::ComparePdf => "Compare PDF",
            Tool::RedactPdf => "Redact PDF",
            Tool::CreateForms => "Create PDF Forms",
            Tool::ValidatePdf => "Validate PDF",
            Tool::TranslatePdf => "Translate PDF",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Tool::MergePdf => "Gabungkan beberapa file PDF menjadi satu dokumen.",
            Tool::SplitPdf => "Pisahkan PDF menjadi beberapa file: per halaman, per rentang, atau setiap N halaman.",
            Tool::RemovePages => "Hapus halaman tertentu dari PDF.",
            Tool::ExtractPages => "Ambil halaman tertentu menjadi PDF baru.",
            Tool::OrganizePdf => "Atur ulang urutan halaman PDF sesuai urutan yang Anda tentukan.",
            Tool::ScanToPdf => "Ubah hasil scan (gambar JPG/PNG) menjadi PDF ukuran A4, opsional efek hitam-putih.",
            Tool::CompressPdf => "Kecilkan ukuran PDF secara lossless dengan mengoptimalkan ulang stream dan membuang objek tak terpakai.",
            Tool::RepairPdf => "Coba perbaiki PDF rusak dengan memuat ulang dan menulis ulang struktur file.",
            Tool::OcrPdf => "Jadikan PDF hasil scan bisa dicari (searchable) memakai Tesseract OCR lokal.",
            Tool::JpgToPdf => "Konversi gambar JPG/PNG/BMP/WebP menjadi satu PDF.",
            Tool::WordToPdf => "Konversi dokumen Word (.docx/.doc) menjadi PDF.",
            Tool::PptToPdf => "Konversi presentasi PowerPoint (.pptx/.ppt) menjadi PDF.",
            Tool::ExcelToPdf => "Konversi spreadsheet Excel (.xlsx/.xls) menjadi PDF.",
            Tool::HtmlToPdf => "Konversi file HTML menjadi PDF memakai Edge/Chrome headless.",
            Tool::PdfToJpg => "Render setiap halaman PDF menjadi gambar JPG.",
            Tool::PdfToWord => "Ekstrak teks PDF menjadi dokumen Word (.docx).",
            Tool::PdfToPpt => "Ekstrak teks PDF menjadi slide PowerPoint (.pptx).",
            Tool::PdfToExcel => "Ekstrak teks PDF menjadi spreadsheet Excel (.xlsx).",
            Tool::PdfToPdfA => "Konversi PDF dengan profil PDF/A-1b melalui Ghostscript.",
            Tool::RotatePdf => "Putar halaman PDF sebesar 90Â°, 180Â°, atau 270Â°.",
            Tool::AddPageNumbers => "Tambahkan nomor halaman pada PDF.",
            Tool::AddWatermark => "Tambahkan watermark teks (transparan, bisa miring) pada halaman.",
            Tool::EditPdf => "Tambahkan teks baru pada posisi tertentu di halaman PDF.",
            Tool::CropPdf => "Pangkas margin halaman PDF.",
            Tool::UnlockPdf => "Buka PDF yang terkunci/terenkripsi (perlu password).",
            Tool::ProtectPdf => "Kunci PDF dengan password (enkripsi RC4 128-bit).",
            Tool::SignPdf => "Tambahkan tanda tangan visual (gambar PNG/JPG) pada halaman.",
            Tool::ComparePdf => "Bandingkan teks dua PDF halaman per halaman dan tampilkan perbedaannya.",
            Tool::RedactPdf => "Tutup area sensitif dengan kotak hitam permanen (halaman dirasterisasi).",
            Tool::CreateForms => "Buat formulir PDF statis dengan kotak isian yang bisa dicetak/diisi manual.",
            Tool::ValidatePdf => "Periksa struktur PDF: versi, jumlah halaman, objek rusak, dan peringatan.",
            Tool::TranslatePdf => "Terjemahkan teks PDF secara offline (Inggris â†” Indonesia) memakai Argos Translate lokal. Hasil berupa PDF teks baru.",
        }
    }

    pub fn output_ext(self) -> &'static str {
        match self {
            Tool::PdfToWord => "docx",
            Tool::PdfToPpt => "pptx",
            Tool::PdfToExcel => "xlsx",
            Tool::ComparePdf => "txt",
            _ => "pdf",
        }
    }

    pub fn output_suffix(self) -> &'static str {
        match self {
            Tool::MergePdf => "gabungan",
            Tool::RemovePages => "hapus",
            Tool::ExtractPages => "ekstrak",
            Tool::OrganizePdf => "urut",
            Tool::ScanToPdf => "scan",
            Tool::CompressPdf => "kompres",
            Tool::RepairPdf => "perbaikan",
            Tool::OcrPdf => "ocr",
            Tool::JpgToPdf => "gambar",
            Tool::PdfToJpg => "jpg",
            Tool::PdfToPdfA => "pdfa",
            Tool::RotatePdf => "rotasi",
            Tool::AddPageNumbers => "nomor",
            Tool::AddWatermark => "watermark",
            Tool::EditPdf => "edit",
            Tool::CropPdf => "crop",
            Tool::UnlockPdf => "terbuka",
            Tool::ProtectPdf => "terkunci",
            Tool::SignPdf => "ttd",
            Tool::RedactPdf => "redaksi",
            Tool::TranslatePdf => "terjemahan",
            _ => "",
        }
    }

    pub fn is_multi_output(self) -> bool {
        matches!(self, Tool::SplitPdf | Tool::PdfToJpg)
    }
}

// ---------- JobSpec & run_job ----------

/// Parameter lengkap satu pekerjaan. Semua field dimiliki (owned) sehingga aman
/// dikirim ke thread (`Send`). Satu varian per pemanggilan fungsi backend.
#[derive(Clone, Debug)]
pub enum JobSpec {
    Merge {
        inputs: Vec<PathBuf>,
        out: PathBuf,
    },
    Split {
        input: PathBuf,
        dir: PathBuf,
        mode: SplitMode,
    },
    RemovePages {
        input: PathBuf,
        out: PathBuf,
        pages: String,
    },
    ExtractPages {
        input: PathBuf,
        out: PathBuf,
        pages: String,
    },
    Organize {
        input: PathBuf,
        out: PathBuf,
        order: String,
    },
    /// Scan to PDF: halaman A4, margin 24 pt.
    ScanToPdf {
        inputs: Vec<PathBuf>,
        out: PathBuf,
        grayscale: bool,
    },
    Compress {
        input: PathBuf,
        out: PathBuf,
    },
    Repair {
        input: PathBuf,
        out: PathBuf,
    },
    Ocr {
        input: PathBuf,
        out: PathBuf,
        lang: String,
    },
    /// JPG to PDF: ukuran halaman mengikuti gambar.
    ImagesToPdf {
        inputs: Vec<PathBuf>,
        out: PathBuf,
    },
    /// Word/PowerPoint/Excel ke PDF. Beberapa file digabung menjadi satu PDF.
    OfficeToPdf {
        inputs: Vec<PathBuf>,
        out: PathBuf,
    },
    /// HTML ke PDF. Beberapa file digabung menjadi satu PDF.
    HtmlToPdf {
        inputs: Vec<PathBuf>,
        out: PathBuf,
    },
    PdfToJpg {
        input: PathBuf,
        dir: PathBuf,
        dpi: u32,
        quality: u8,
        grayscale: bool,
    },
    PdfToDocx {
        input: PathBuf,
        out: PathBuf,
    },
    PdfToPptx {
        input: PathBuf,
        out: PathBuf,
    },
    PdfToXlsx {
        input: PathBuf,
        out: PathBuf,
    },
    PdfToPdfA {
        input: PathBuf,
        out: PathBuf,
    },
    Rotate {
        input: PathBuf,
        out: PathBuf,
        pages: String,
        angle: i64,
    },
    PageNumbers {
        input: PathBuf,
        out: PathBuf,
        pages: String,
        pos: usize,
        format: usize,
        start: u32,
        size: f32,
    },
    Watermark {
        input: PathBuf,
        out: PathBuf,
        pages: String,
        text: String,
        size: f32,
        opacity: f32,
        angle: f32,
        color: [f32; 3],
    },
    AddText {
        input: PathBuf,
        out: PathBuf,
        page: u32,
        text: String,
        x: f32,
        y: f32,
        size: f32,
        color: [f32; 3],
    },
    Crop {
        input: PathBuf,
        out: PathBuf,
        pages: String,
        margins: [f32; 4],
        crop_mediabox: bool,
    },
    Unlock {
        input: PathBuf,
        out: PathBuf,
        password: String,
    },
    Protect {
        input: PathBuf,
        out: PathBuf,
        user_password: String,
        owner_password: String,
    },
    Sign {
        input: PathBuf,
        out: PathBuf,
        signature: PathBuf,
        page: Option<u32>,
        name: String,
        width: f32,
    },
    Compare {
        a: PathBuf,
        b: PathBuf,
        report: Option<PathBuf>,
    },
    Redact {
        input: PathBuf,
        out: PathBuf,
        page: u32,
        x: f32,
        y_top: f32,
        w: f32,
        h: f32,
    },
    CreateForm {
        out: PathBuf,
        title: String,
        fields: Vec<String>,
    },
    Validate {
        input: PathBuf,
    },
    Translate {
        input: PathBuf,
        out: PathBuf,
        from: String,
        to: String,
    },
    /// Editor PDF: salin/urutkan/putar halaman + overlay teks, gambar, bentuk, tautan.
    EditDocument {
        input: PathBuf,
        out: PathBuf,
        plan: crate::edit::EditPlan,
    },
}

/// Konversi satu atau beberapa file menjadi satu PDF. Satu file dikonversi langsung
/// ke `out`. Untuk beberapa file, setiap file dikonversi berurutan ke PDF sementara
/// lalu semua bagian digabung menjadi satu PDF sesuai urutan input.
pub(crate) fn convert_many_to_pdf<F>(
    inputs: &[PathBuf],
    out: &Path,
    mut convert: F,
) -> Result<String, String>
where
    F: FnMut(&Path, &Path) -> Result<String, String>,
{
    if inputs.is_empty() {
        return Err("Pilih minimal satu file terlebih dahulu.".to_string());
    }
    if inputs.len() == 1 {
        return convert(&inputs[0], out);
    }
    if crate::cleanup::is_shutting_down() {
        return Err("Dibatalkan karena aplikasi ditutup.".into());
    }
    static NEXT_COMBINE: AtomicU64 = AtomicU64::new(0);
    let work_dir = loop {
        let dir = std::env::temp_dir().join(format!(
            "pdfstudio_combine_{}_{}",
            std::process::id(),
            NEXT_COMBINE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        match std::fs::create_dir_all(&dir) {
            Ok(()) => break dir,
            Err(e) => return Err(format!("Folder kerja konversi tidak dapat dibuat: {e}")),
        }
    };
    crate::cleanup::register(&work_dir);
    let result = (|| {
        let mut parts = Vec::with_capacity(inputs.len());
        for (index, input) in inputs.iter().enumerate() {
            if crate::cleanup::is_shutting_down() {
                return Err("Dibatalkan karena aplikasi ditutup.".into());
            }
            let part = work_dir.join(format!("{:03}.pdf", index + 1));
            convert(input, &part)
                .map_err(|e| format!("Gagal mengonversi {}: {e}", input.display()))?;
            if crate::cleanup::is_shutting_down() {
                return Err("Dibatalkan karena aplikasi ditutup.".into());
            }
            let size = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
            if size == 0 {
                return Err(format!("Hasil konversi kosong untuk {}.", input.display()));
            }
            parts.push(part);
        }
        let parent = out
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Folder keluaran tidak dapat dibuat: {e}"))?;
        pdf_ops::merge_pdfs(&parts, out)?;
        if crate::cleanup::is_shutting_down() {
            return Err("Dibatalkan karena aplikasi ditutup.".into());
        }
        let size = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
        Ok(format!(
            "Berhasil menggabungkan {} file menjadi 1 PDF: {} ({})",
            inputs.len(),
            out.display(),
            pdf_ops::human_size(size)
        ))
    })();
    let _ = std::fs::remove_dir_all(&work_dir);
    if !work_dir.exists() {
        crate::cleanup::unregister(&work_dir);
    }
    result
}

/// Jalankan satu pekerjaan. Sinkron, tidak menyentuh state UI.
/// Pemetaan ke backend identik dengan `App::execute()` versi sebelumnya.
pub fn run_job(spec: JobSpec) -> Result<String, String> {
    match spec {
        JobSpec::Merge { inputs, out } => pdf_ops::merge_pdfs(&inputs, &out),
        JobSpec::Split { input, dir, mode } => pdf_ops::split_pdf(&input, &dir, &mode),
        JobSpec::RemovePages { input, out, pages } => pdf_ops::remove_pages(&input, &out, &pages),
        JobSpec::ExtractPages { input, out, pages } => pdf_ops::extract_pages(&input, &out, &pages),
        JobSpec::Organize { input, out, order } => pdf_ops::organize_pdf(&input, &out, &order),
        JobSpec::ScanToPdf {
            inputs,
            out,
            grayscale,
        } => create::images_to_pdf(&inputs, &out, true, 24.0, grayscale),
        JobSpec::Compress { input, out } => pdf_ops::compress_pdf(&input, &out),
        JobSpec::Repair { input, out } => pdf_ops::repair_pdf(&input, &out),
        JobSpec::Ocr { input, out, lang } => render::ocr_pdf(&input, &out, &lang),
        JobSpec::ImagesToPdf { inputs, out } => {
            create::images_to_pdf(&inputs, &out, false, 0.0, false)
        }
        JobSpec::OfficeToPdf { inputs, out } => {
            convert_many_to_pdf(&inputs, &out, convert::office_to_pdf)
        }
        JobSpec::HtmlToPdf { inputs, out } => {
            convert_many_to_pdf(&inputs, &out, convert::html_to_pdf)
        }
        JobSpec::PdfToJpg {
            input,
            dir,
            dpi,
            quality,
            grayscale,
        } => render::pdf_to_jpg(&input, &dir, dpi, quality, grayscale),
        JobSpec::PdfToDocx { input, out } => convert::pdf_to_docx(&input, &out),
        JobSpec::PdfToPptx { input, out } => convert::pdf_to_pptx(&input, &out),
        JobSpec::PdfToXlsx { input, out } => convert::pdf_to_xlsx(&input, &out),
        JobSpec::PdfToPdfA { input, out } => convert::pdf_to_pdfa(&input, &out),
        JobSpec::Rotate {
            input,
            out,
            pages,
            angle,
        } => pdf_ops::rotate_pdf(&input, &out, &pages, angle),
        JobSpec::PageNumbers {
            input,
            out,
            pages,
            pos,
            format,
            start,
            size,
        } => pdf_ops::add_page_numbers(&input, &out, &pages, pos, format, start, size),
        JobSpec::Watermark {
            input,
            out,
            pages,
            text,
            size,
            opacity,
            angle,
            color,
        } => pdf_ops::add_watermark(&input, &out, &pages, &text, size, opacity, angle, color),
        JobSpec::AddText {
            input,
            out,
            page,
            text,
            x,
            y,
            size,
            color,
        } => pdf_ops::add_text(&input, &out, page, &text, x, y, size, color),
        JobSpec::Crop {
            input,
            out,
            pages,
            margins,
            crop_mediabox,
        } => pdf_ops::crop_pdf(&input, &out, &pages, margins, crop_mediabox),
        JobSpec::Unlock {
            input,
            out,
            password,
        } => pdf_ops::unlock_pdf(&input, &out, &password),
        JobSpec::Protect {
            input,
            out,
            user_password,
            owner_password,
        } => pdf_ops::protect_pdf(&input, &out, &user_password, &owner_password),
        JobSpec::Sign {
            input,
            out,
            signature,
            page,
            name,
            width,
        } => pdf_ops::sign_pdf(&input, &out, &signature, page, &name, width),
        JobSpec::Compare { a, b, report } => pdf_ops::compare_pdfs(&a, &b, report.as_deref()),
        JobSpec::Redact {
            input,
            out,
            page,
            x,
            y_top,
            w,
            h,
        } => render::redact_pdf(&input, &out, page, x, y_top, w, h),
        JobSpec::CreateForm { out, title, fields } => {
            create::create_form_pdf(&out, &title, &fields)
        }
        JobSpec::Validate { input } => pdf_ops::validate_pdf(&input),
        JobSpec::Translate {
            input,
            out,
            from,
            to,
        } => convert::translate_pdf(&input, &out, &from, &to),
        JobSpec::EditDocument { input, out, plan } => {
            crate::edit::export_edit_plan(&input, &out, &plan)
        }
    }
}

// ---------- metadata path pada JobSpec (untuk job runner & konfirmasi timpa) ----------

impl JobSpec {
    /// Semua file/folder input yang dibaca pekerjaan ini.
    pub fn input_paths(&self) -> Vec<&std::path::Path> {
        use std::path::Path;
        match self {
            JobSpec::Merge { inputs, .. }
            | JobSpec::ScanToPdf { inputs, .. }
            | JobSpec::ImagesToPdf { inputs, .. }
            | JobSpec::OfficeToPdf { inputs, .. }
            | JobSpec::HtmlToPdf { inputs, .. } => inputs.iter().map(|p| p.as_path()).collect(),
            JobSpec::Split { input, .. }
            | JobSpec::RemovePages { input, .. }
            | JobSpec::ExtractPages { input, .. }
            | JobSpec::Organize { input, .. }
            | JobSpec::Compress { input, .. }
            | JobSpec::Repair { input, .. }
            | JobSpec::Ocr { input, .. }
            | JobSpec::PdfToJpg { input, .. }
            | JobSpec::PdfToDocx { input, .. }
            | JobSpec::PdfToPptx { input, .. }
            | JobSpec::PdfToXlsx { input, .. }
            | JobSpec::PdfToPdfA { input, .. }
            | JobSpec::Rotate { input, .. }
            | JobSpec::PageNumbers { input, .. }
            | JobSpec::Watermark { input, .. }
            | JobSpec::AddText { input, .. }
            | JobSpec::Crop { input, .. }
            | JobSpec::Unlock { input, .. }
            | JobSpec::Protect { input, .. }
            | JobSpec::Redact { input, .. }
            | JobSpec::Validate { input, .. }
            | JobSpec::Translate { input, .. }
            | JobSpec::EditDocument { input, .. } => vec![input.as_path()],
            JobSpec::Sign {
                input, signature, ..
            } => vec![input.as_path(), signature.as_path()],
            JobSpec::Compare { a, b, .. } => vec![a.as_path(), b.as_path()],
            JobSpec::CreateForm { .. } => Vec::<&Path>::new(),
        }
    }

    /// File keluaran tunggal (None untuk tool berkeluaran folder / tanpa file).
    pub fn output_file(&self) -> Option<&std::path::Path> {
        match self {
            JobSpec::Merge { out, .. }
            | JobSpec::RemovePages { out, .. }
            | JobSpec::ExtractPages { out, .. }
            | JobSpec::Organize { out, .. }
            | JobSpec::ScanToPdf { out, .. }
            | JobSpec::Compress { out, .. }
            | JobSpec::Repair { out, .. }
            | JobSpec::Ocr { out, .. }
            | JobSpec::ImagesToPdf { out, .. }
            | JobSpec::OfficeToPdf { out, .. }
            | JobSpec::HtmlToPdf { out, .. }
            | JobSpec::PdfToDocx { out, .. }
            | JobSpec::PdfToPptx { out, .. }
            | JobSpec::PdfToXlsx { out, .. }
            | JobSpec::PdfToPdfA { out, .. }
            | JobSpec::Rotate { out, .. }
            | JobSpec::PageNumbers { out, .. }
            | JobSpec::Watermark { out, .. }
            | JobSpec::AddText { out, .. }
            | JobSpec::Crop { out, .. }
            | JobSpec::Unlock { out, .. }
            | JobSpec::Protect { out, .. }
            | JobSpec::Sign { out, .. }
            | JobSpec::Redact { out, .. }
            | JobSpec::CreateForm { out, .. }
            | JobSpec::Translate { out, .. }
            | JobSpec::EditDocument { out, .. } => Some(out.as_path()),
            JobSpec::Compare { report, .. } => report.as_deref(),
            JobSpec::Split { .. } | JobSpec::PdfToJpg { .. } | JobSpec::Validate { .. } => None,
        }
    }

    /// Folder keluaran (Split, PDF→JPG).
    pub fn output_dir(&self) -> Option<&std::path::Path> {
        match self {
            JobSpec::Split { dir, .. } | JobSpec::PdfToJpg { dir, .. } => Some(dir.as_path()),
            _ => None,
        }
    }

    /// Target yang berguna untuk "Tampilkan lokasi": file keluaran, atau folder keluaran.
    pub fn output_target(&self) -> Option<PathBuf> {
        self.output_file()
            .or_else(|| self.output_dir())
            .map(|p| p.to_path_buf())
    }

    /// File-file keluaran nyata setelah job sukses. Untuk multi-output (Split/PDF→JPG),
    /// daftar nama dihitung dari input dan hanya file yang benar-benar ada yang dikembalikan.
    /// Dipanggil di worker thread (bukan UI thread) karena dapat membaca dokumen PDF.
    pub fn produced_output_files(&self) -> Vec<PathBuf> {
        if let Some(f) = self.output_file() {
            return vec![f.to_path_buf()];
        }
        if self.output_dir().is_some() {
            return crate::overwrite::multi_output_paths(self)
                .unwrap_or_default()
                .into_iter()
                .filter(|p| p.is_file())
                .collect();
        }
        Vec::new()
    }

    /// Ganti folder keluaran multi-file.
    pub fn with_output_dir(mut self, new_dir: PathBuf) -> Self {
        match &mut self {
            JobSpec::Split { dir, .. } | JobSpec::PdfToJpg { dir, .. } => *dir = new_dir,
            _ => {}
        }
        self
    }

    /// Salinan dengan file keluaran diganti (mis. nama baru agar tidak menimpa). Tidak berpengaruh
    /// pada tool tanpa file keluaran tunggal.
    pub fn with_output_file(mut self, new_out: PathBuf) -> Self {
        match &mut self {
            JobSpec::Merge { out, .. }
            | JobSpec::RemovePages { out, .. }
            | JobSpec::ExtractPages { out, .. }
            | JobSpec::Organize { out, .. }
            | JobSpec::ScanToPdf { out, .. }
            | JobSpec::Compress { out, .. }
            | JobSpec::Repair { out, .. }
            | JobSpec::Ocr { out, .. }
            | JobSpec::ImagesToPdf { out, .. }
            | JobSpec::OfficeToPdf { out, .. }
            | JobSpec::HtmlToPdf { out, .. }
            | JobSpec::PdfToDocx { out, .. }
            | JobSpec::PdfToPptx { out, .. }
            | JobSpec::PdfToXlsx { out, .. }
            | JobSpec::PdfToPdfA { out, .. }
            | JobSpec::Rotate { out, .. }
            | JobSpec::PageNumbers { out, .. }
            | JobSpec::Watermark { out, .. }
            | JobSpec::AddText { out, .. }
            | JobSpec::Crop { out, .. }
            | JobSpec::Unlock { out, .. }
            | JobSpec::Protect { out, .. }
            | JobSpec::Sign { out, .. }
            | JobSpec::Redact { out, .. }
            | JobSpec::CreateForm { out, .. }
            | JobSpec::Translate { out, .. }
            | JobSpec::EditDocument { out, .. } => *out = new_out,
            JobSpec::Compare { report, .. } => {
                if report.is_some() {
                    *report = Some(new_out);
                }
            }
            JobSpec::Split { .. } | JobSpec::PdfToJpg { .. } | JobSpec::Validate { .. } => {}
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf_ops::load_doc;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("pdfstudio_f1_{}_{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn groups_cover_all_32_tools_once() {
        let mut seen: Vec<Tool> = Vec::new();
        for (_, tools) in GROUPS {
            for t in tools.iter() {
                assert!(!seen.contains(t), "tool ganda: {:?}", t);
                seen.push(*t);
            }
        }
        assert_eq!(seen.len(), 32);
    }

    #[test]
    fn run_job_dispatches_to_backend() {
        let d = tmp("dispatch");
        let a = d.join("a.pdf");
        let b = d.join("b.pdf");
        create::text_to_pdf(&["Halaman satu".to_string(), "Halaman dua".to_string()], &a).unwrap();
        create::text_to_pdf(&["Dokumen B".to_string()], &b).unwrap();

        // Merge: 2 + 1 halaman = 3
        let merged = d.join("merged.pdf");
        let msg = run_job(JobSpec::Merge {
            inputs: vec![a.clone(), b.clone()],
            out: merged.clone(),
        })
        .unwrap();
        assert!(!msg.is_empty());
        assert_eq!(load_doc(&merged).unwrap().get_pages().len(), 3);

        // Split per halaman: 3 file
        let sdir = d.join("split");
        run_job(JobSpec::Split {
            input: merged.clone(),
            dir: sdir.clone(),
            mode: SplitMode::EachPage,
        })
        .unwrap();
        assert_eq!(std::fs::read_dir(&sdir).unwrap().count(), 3);

        // Hapus halaman 2 -> 2 halaman
        let removed = d.join("removed.pdf");
        run_job(JobSpec::RemovePages {
            input: merged.clone(),
            out: removed.clone(),
            pages: "2".into(),
        })
        .unwrap();
        assert_eq!(load_doc(&removed).unwrap().get_pages().len(), 2);

        // Rotate, Compress, Validate, Compare, CreateForm
        let rot = d.join("rot.pdf");
        run_job(JobSpec::Rotate {
            input: a.clone(),
            out: rot.clone(),
            pages: String::new(),
            angle: 90,
        })
        .unwrap();
        assert!(rot.exists());
        let comp = d.join("comp.pdf");
        run_job(JobSpec::Compress {
            input: merged.clone(),
            out: comp.clone(),
        })
        .unwrap();
        assert_eq!(load_doc(&comp).unwrap().get_pages().len(), 3);
        let report = run_job(JobSpec::Validate { input: a.clone() }).unwrap();
        assert!(!report.is_empty());
        let cmp = run_job(JobSpec::Compare {
            a: a.clone(),
            b: b.clone(),
            report: Some(d.join("cmp.txt")),
        })
        .unwrap();
        assert!(!cmp.is_empty());
        assert!(d.join("cmp.txt").exists());
        let form = d.join("form.pdf");
        run_job(JobSpec::CreateForm {
            out: form.clone(),
            title: "Formulir".into(),
            fields: vec!["Nama".into(), "NIK".into()],
        })
        .unwrap();
        let form_doc = load_doc(&form).unwrap();
        assert_eq!(form_doc.get_pages().len(), 1);
        assert!(form_doc
            .extract_text(&[1])
            .unwrap()
            .contains("Halaman 1 dari 1"));

        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn run_job_propagates_backend_errors() {
        let d = tmp("errors");
        let missing = d.join("tidak_ada.pdf");
        // validate_pdf sengaja mengembalikan Ok(laporan "TIDAK VALID") untuk file yang tak bisa dibuka.
        let rep = run_job(JobSpec::Validate {
            input: missing.clone(),
        })
        .unwrap();
        assert!(rep.contains("TIDAK VALID"), "laporan: {rep}");
        assert!(run_job(JobSpec::Compress {
            input: missing.clone(),
            out: d.join("o.pdf")
        })
        .is_err());
        assert!(run_job(JobSpec::Merge {
            inputs: vec![missing],
            out: d.join("m.pdf")
        })
        .is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn jobspec_path_helpers() {
        let a = PathBuf::from("a.pdf");
        let s = JobSpec::Compress {
            input: a.clone(),
            out: PathBuf::from("o.pdf"),
        };
        assert_eq!(s.input_paths(), vec![a.as_path()]);
        assert_eq!(s.output_file(), Some(std::path::Path::new("o.pdf")));
        assert_eq!(s.output_target(), Some(PathBuf::from("o.pdf")));
        let s2 = s.clone().with_output_file(PathBuf::from("baru.pdf"));
        assert_eq!(s2.output_file(), Some(std::path::Path::new("baru.pdf")));
        assert_eq!(s2.input_paths(), vec![a.as_path()]); // input tidak berubah
        let split = JobSpec::Split {
            input: a.clone(),
            dir: PathBuf::from("d"),
            mode: SplitMode::EachPage,
        };
        assert_eq!(
            (split.output_file(), split.output_dir()),
            (None, Some(std::path::Path::new("d")))
        );
        assert_eq!(split.output_target(), Some(PathBuf::from("d")));
        assert_eq!(
            split
                .clone()
                .with_output_file(PathBuf::from("x"))
                .output_dir(),
            Some(std::path::Path::new("d"))
        );
        let v = JobSpec::Validate { input: a.clone() };
        assert_eq!(v.output_target(), None);
        let m = JobSpec::Merge {
            inputs: vec![a.clone(), PathBuf::from("b.pdf")],
            out: PathBuf::from("m.pdf"),
        };
        assert_eq!(m.input_paths().len(), 2);
        let cmp = JobSpec::Compare {
            a: a.clone(),
            b: PathBuf::from("b.pdf"),
            report: None,
        };
        assert_eq!(cmp.output_file(), None);
        assert_eq!(
            cmp.clone()
                .with_output_file(PathBuf::from("r.txt"))
                .output_file(),
            None
        ); // tanpa laporan tetap tanpa laporan
    }

    #[test]
    fn convert_many_combines_eight_files_into_one_pdf_in_order() {
        let d = tmp("combine8");
        let inputs: Vec<PathBuf> = (1..=8)
            .map(|i| {
                let p = d.join(format!("dokumen_{i}.docx"));
                std::fs::write(&p, format!("Isi dokumen {i}")).unwrap();
                p
            })
            .collect();
        let out = d.join("gabungan.pdf");
        let mut part_dirs = Vec::new();
        let msg = convert_many_to_pdf(&inputs, &out, |input, part| {
            part_dirs.push(part.parent().unwrap().to_path_buf());
            let text = std::fs::read_to_string(input).unwrap();
            create::text_to_pdf(&[text], part)
        })
        .unwrap();
        assert!(msg.contains("8 file"), "{msg}");
        assert!(msg.contains("gabungan.pdf"), "{msg}");
        let doc = load_doc(&out).unwrap();
        assert_eq!(doc.get_pages().len(), 8);
        for i in 1..=8u32 {
            let text = doc.extract_text(&[i]).unwrap_or_default();
            assert!(
                text.contains(&format!("Isi dokumen {i}")),
                "halaman {i}: {text}"
            );
        }
        assert_eq!(part_dirs.len(), 8);
        for dir in part_dirs {
            assert!(
                !dir.exists(),
                "folder kerja sementara tidak dibersihkan: {dir:?}"
            );
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn convert_many_single_file_uses_direct_conversion() {
        let d = tmp("combine1");
        let input = d.join("satu.docx");
        std::fs::write(&input, "Satu").unwrap();
        let out = d.join("satu.pdf");
        let msg = convert_many_to_pdf(std::slice::from_ref(&input), &out, |input, out| {
            let text = std::fs::read_to_string(input).unwrap();
            create::text_to_pdf(&[text], out)
        })
        .unwrap();
        assert!(
            msg.contains("satu.pdf") || msg.contains("berhasil"),
            "{msg}"
        );
        assert_eq!(load_doc(&out).unwrap().get_pages().len(), 1);
        let err = convert_many_to_pdf(&[], &out, |_, _| Ok(String::new())).unwrap_err();
        assert!(err.contains("minimal satu file"), "{err}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn convert_many_failure_cleans_up_and_creates_no_output() {
        let d = tmp("combine_fail");
        let inputs: Vec<PathBuf> = (1..=3)
            .map(|i| {
                let p = d.join(format!("file_{i}.docx"));
                std::fs::write(&p, format!("{i}")).unwrap();
                p
            })
            .collect();
        let out = d.join("gagal.pdf");
        let mut part_dirs = Vec::new();
        let err = convert_many_to_pdf(&inputs, &out, |input, part| {
            part_dirs.push(part.parent().unwrap().to_path_buf());
            let name = input.file_name().unwrap().to_string_lossy().into_owned();
            if name == "file_2.docx" {
                return Err("rusak".into());
            }
            let text = std::fs::read_to_string(input).unwrap();
            create::text_to_pdf(&[text], part)
        })
        .unwrap_err();
        assert!(err.contains("file_2.docx"), "{err}");
        assert!(err.contains("rusak"), "{err}");
        assert!(!out.exists());
        assert!(part_dirs.iter().all(|dir| !dir.exists()), "temp tertinggal");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn office_and_html_jobspecs_track_all_selected_inputs() {
        let a = PathBuf::from("a.docx");
        let b = PathBuf::from("b.docx");
        let office = JobSpec::OfficeToPdf {
            inputs: vec![a.clone(), b.clone()],
            out: PathBuf::from("gabungan.pdf"),
        };
        assert_eq!(office.input_paths(), vec![a.as_path(), b.as_path()]);
        assert_eq!(
            office.output_file(),
            Some(std::path::Path::new("gabungan.pdf"))
        );
        let renamed = office.clone().with_output_file(PathBuf::from("baru.pdf"));
        assert_eq!(renamed.input_paths(), vec![a.as_path(), b.as_path()]);
        assert_eq!(
            renamed.output_file(),
            Some(std::path::Path::new("baru.pdf"))
        );

        let h1 = PathBuf::from("satu.html");
        let h2 = PathBuf::from("dua.htm");
        let html = JobSpec::HtmlToPdf {
            inputs: vec![h1.clone(), h2.clone()],
            out: PathBuf::from("html.pdf"),
        };
        assert_eq!(html.input_paths(), vec![h1.as_path(), h2.as_path()]);
        assert_eq!(
            html.produced_output_files(),
            vec![PathBuf::from("html.pdf")]
        );
    }
}
