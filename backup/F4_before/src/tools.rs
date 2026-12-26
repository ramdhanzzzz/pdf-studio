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
use std::path::PathBuf;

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
        &[Tool::MergePdf, Tool::SplitPdf, Tool::RemovePages, Tool::ExtractPages, Tool::OrganizePdf, Tool::ScanToPdf],
    ),
    ("Optimize PDF", &[Tool::CompressPdf, Tool::RepairPdf, Tool::OcrPdf]),
    (
        "Convert to PDF",
        &[Tool::JpgToPdf, Tool::WordToPdf, Tool::PptToPdf, Tool::ExcelToPdf, Tool::HtmlToPdf],
    ),
    (
        "Convert from PDF",
        &[Tool::PdfToJpg, Tool::PdfToWord, Tool::PdfToPpt, Tool::PdfToExcel, Tool::PdfToPdfA],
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
        &[Tool::ComparePdf, Tool::RedactPdf, Tool::CreateForms, Tool::ValidatePdf, Tool::TranslatePdf],
    ),
];

impl Tool {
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
            Tool::PdfToPdfA => "Konversi PDF ke PDF/A (best-effort, belum sertifikasi penuh).",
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
    Merge { inputs: Vec<PathBuf>, out: PathBuf },
    Split { input: PathBuf, dir: PathBuf, mode: SplitMode },
    RemovePages { input: PathBuf, out: PathBuf, pages: String },
    ExtractPages { input: PathBuf, out: PathBuf, pages: String },
    Organize { input: PathBuf, out: PathBuf, order: String },
    /// Scan to PDF: halaman A4, margin 24 pt.
    ScanToPdf { inputs: Vec<PathBuf>, out: PathBuf, grayscale: bool },
    Compress { input: PathBuf, out: PathBuf },
    Repair { input: PathBuf, out: PathBuf },
    Ocr { input: PathBuf, out: PathBuf, lang: String },
    /// JPG to PDF: ukuran halaman mengikuti gambar.
    ImagesToPdf { inputs: Vec<PathBuf>, out: PathBuf },
    /// Word/PowerPoint/Excel ke PDF.
    OfficeToPdf { input: PathBuf, out: PathBuf },
    HtmlToPdf { input: PathBuf, out: PathBuf },
    PdfToJpg { input: PathBuf, dir: PathBuf, dpi: u32, quality: u8, grayscale: bool },
    PdfToDocx { input: PathBuf, out: PathBuf },
    PdfToPptx { input: PathBuf, out: PathBuf },
    PdfToXlsx { input: PathBuf, out: PathBuf },
    PdfToPdfA { input: PathBuf, out: PathBuf },
    Rotate { input: PathBuf, out: PathBuf, pages: String, angle: i64 },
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
    Crop { input: PathBuf, out: PathBuf, pages: String, margins: [f32; 4], crop_mediabox: bool },
    Unlock { input: PathBuf, out: PathBuf, password: String },
    Protect { input: PathBuf, out: PathBuf, user_password: String, owner_password: String },
    Sign {
        input: PathBuf,
        out: PathBuf,
        signature: PathBuf,
        page: Option<u32>,
        name: String,
        width: f32,
    },
    Compare { a: PathBuf, b: PathBuf, report: Option<PathBuf> },
    Redact { input: PathBuf, out: PathBuf, page: u32, x: f32, y_top: f32, w: f32, h: f32 },
    CreateForm { out: PathBuf, title: String, fields: Vec<String> },
    Validate { input: PathBuf },
    Translate { input: PathBuf, out: PathBuf, from: String, to: String },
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
        JobSpec::ScanToPdf { inputs, out, grayscale } => create::images_to_pdf(&inputs, &out, true, 24.0, grayscale),
        JobSpec::Compress { input, out } => pdf_ops::compress_pdf(&input, &out),
        JobSpec::Repair { input, out } => pdf_ops::repair_pdf(&input, &out),
        JobSpec::Ocr { input, out, lang } => render::ocr_pdf(&input, &out, &lang),
        JobSpec::ImagesToPdf { inputs, out } => create::images_to_pdf(&inputs, &out, false, 0.0, false),
        JobSpec::OfficeToPdf { input, out } => convert::office_to_pdf(&input, &out),
        JobSpec::HtmlToPdf { input, out } => convert::html_to_pdf(&input, &out),
        JobSpec::PdfToJpg { input, dir, dpi, quality, grayscale } => render::pdf_to_jpg(&input, &dir, dpi, quality, grayscale),
        JobSpec::PdfToDocx { input, out } => convert::pdf_to_docx(&input, &out),
        JobSpec::PdfToPptx { input, out } => convert::pdf_to_pptx(&input, &out),
        JobSpec::PdfToXlsx { input, out } => convert::pdf_to_xlsx(&input, &out),
        JobSpec::PdfToPdfA { input, out } => pdf_ops::pdf_to_pdfa(&input, &out),
        JobSpec::Rotate { input, out, pages, angle } => pdf_ops::rotate_pdf(&input, &out, &pages, angle),
        JobSpec::PageNumbers { input, out, pages, pos, format, start, size } => {
            pdf_ops::add_page_numbers(&input, &out, &pages, pos, format, start, size)
        }
        JobSpec::Watermark { input, out, pages, text, size, opacity, angle, color } => {
            pdf_ops::add_watermark(&input, &out, &pages, &text, size, opacity, angle, color)
        }
        JobSpec::AddText { input, out, page, text, x, y, size, color } => {
            pdf_ops::add_text(&input, &out, page, &text, x, y, size, color)
        }
        JobSpec::Crop { input, out, pages, margins, crop_mediabox } => {
            pdf_ops::crop_pdf(&input, &out, &pages, margins, crop_mediabox)
        }
        JobSpec::Unlock { input, out, password } => pdf_ops::unlock_pdf(&input, &out, &password),
        JobSpec::Protect { input, out, user_password, owner_password } => {
            pdf_ops::protect_pdf(&input, &out, &user_password, &owner_password)
        }
        JobSpec::Sign { input, out, signature, page, name, width } => {
            pdf_ops::sign_pdf(&input, &out, &signature, page, &name, width)
        }
        JobSpec::Compare { a, b, report } => pdf_ops::compare_pdfs(&a, &b, report.as_deref()),
        JobSpec::Redact { input, out, page, x, y_top, w, h } => render::redact_pdf(&input, &out, page, x, y_top, w, h),
        JobSpec::CreateForm { out, title, fields } => create::create_form_pdf(&out, &title, &fields),
        JobSpec::Validate { input } => pdf_ops::validate_pdf(&input),
        JobSpec::Translate { input, out, from, to } => convert::translate_pdf(&input, &out, &from, &to),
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
        let msg = run_job(JobSpec::Merge { inputs: vec![a.clone(), b.clone()], out: merged.clone() }).unwrap();
        assert!(!msg.is_empty());
        assert_eq!(load_doc(&merged).unwrap().get_pages().len(), 3);

        // Split per halaman: 3 file
        let sdir = d.join("split");
        run_job(JobSpec::Split { input: merged.clone(), dir: sdir.clone(), mode: SplitMode::EachPage }).unwrap();
        assert_eq!(std::fs::read_dir(&sdir).unwrap().count(), 3);

        // Hapus halaman 2 -> 2 halaman
        let removed = d.join("removed.pdf");
        run_job(JobSpec::RemovePages { input: merged.clone(), out: removed.clone(), pages: "2".into() }).unwrap();
        assert_eq!(load_doc(&removed).unwrap().get_pages().len(), 2);

        // Rotate, Compress, Validate, Compare, CreateForm
        let rot = d.join("rot.pdf");
        run_job(JobSpec::Rotate { input: a.clone(), out: rot.clone(), pages: String::new(), angle: 90 }).unwrap();
        assert!(rot.exists());
        let comp = d.join("comp.pdf");
        run_job(JobSpec::Compress { input: merged.clone(), out: comp.clone() }).unwrap();
        assert_eq!(load_doc(&comp).unwrap().get_pages().len(), 3);
        let report = run_job(JobSpec::Validate { input: a.clone() }).unwrap();
        assert!(!report.is_empty());
        let cmp = run_job(JobSpec::Compare { a: a.clone(), b: b.clone(), report: Some(d.join("cmp.txt")) }).unwrap();
        assert!(!cmp.is_empty());
        assert!(d.join("cmp.txt").exists());
        let form = d.join("form.pdf");
        run_job(JobSpec::CreateForm { out: form.clone(), title: "Formulir".into(), fields: vec!["Nama".into(), "NIK".into()] })
            .unwrap();
        assert!(form.exists());

        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn run_job_propagates_backend_errors() {
        let d = tmp("errors");
        let missing = d.join("tidak_ada.pdf");
        // validate_pdf sengaja mengembalikan Ok(laporan "TIDAK VALID") untuk file yang tak bisa dibuka.
        let rep = run_job(JobSpec::Validate { input: missing.clone() }).unwrap();
        assert!(rep.contains("TIDAK VALID"), "laporan: {rep}");
        assert!(run_job(JobSpec::Compress { input: missing.clone(), out: d.join("o.pdf") }).is_err());
        assert!(run_job(JobSpec::Merge { inputs: vec![missing], out: d.join("m.pdf") }).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}