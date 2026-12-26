// Rendering PDF dengan pdfium (DLL dimuat dinamis) + tool berbasis render.
use crate::create::images_to_pdf_from_images;
use crate::pdf_ops::{human_size, load_doc};
use image::{DynamicImage, Rgb, RgbImage};
use pdfium_render::prelude::{PdfRenderConfig, Pdfium};
use std::path::{Path, PathBuf};

pub fn pdfium_candidates() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            v.push(dir.join("pdfium.dll"));
            v.push(dir.join("assets").join("bin").join("pdfium.dll"));
            if let Some(p) = dir.parent() {
                v.push(p.join("assets").join("bin").join("pdfium.dll"));
                v.push(p.join("pdfium.dll"));
            }
            if let Some(p) = dir.parent().and_then(|p| p.parent()) {
                v.push(p.join("assets").join("bin").join("pdfium.dll"));
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        v.push(cwd.join("assets").join("bin").join("pdfium.dll"));
        v.push(cwd.join("pdfium.dll"));
        v.push(cwd.join("..").join("assets").join("bin").join("pdfium.dll"));
    }
    v
}

pub fn pdfium_path() -> Option<PathBuf> {
    pdfium_candidates().into_iter().find(|p| p.exists())
}

pub fn with_pdfium<T>(f: impl FnOnce(&Pdfium) -> Result<T, String>) -> Result<T, String> {
    let path = pdfium_path().ok_or_else(|| {
        "pdfium.dll tidak ditemukan. Letakkan pdfium.dll di folder aplikasi atau folder assets/bin proyek.".to_string()
    })?;
    let bindings =
        Pdfium::bind_to_library(&path).map_err(|e| format!("Gagal memuat pdfium.dll: {e}"))?;
    let pdfium = Pdfium::new(bindings);
    f(&pdfium)
}

/// Render semua halaman PDF menjadi gambar. `scale` = 1.0 berarti 72 DPI.
pub fn render_pages(path: &Path, scale: f32) -> Result<Vec<DynamicImage>, String> {
    with_pdfium(|pdfium| {
        let doc = pdfium
            .load_pdf_from_file(path, None)
            .map_err(|e| format!("Gagal membuka PDF '{}': {e}", path.display()))?;
        let n = doc.pages().len();
        let mut out = Vec::with_capacity(n.max(0) as usize);
        for i in 0..n {
            let page = doc
                .pages()
                .get(i)
                .map_err(|e| format!("Halaman {}: {e}", i + 1))?;
            let cfg = PdfRenderConfig::new()
                .scale_page_by_factor(scale)
                .render_form_data(true);
            let img = page
                .render_with_config(&cfg)
                .map_err(|e| format!("Gagal merender halaman {}: {e}", i + 1))?
                .as_image();
            out.push(img);
        }
        Ok(out)
    })
}

pub fn pdf_to_jpg(
    input: &Path,
    out_dir: &Path,
    dpi: u32,
    quality: u8,
    grayscale: bool,
) -> Result<String, String> {
    // Validasi dulu dengan lopdf agar pesan error jelas untuk PDF rusak.
    let doc = load_doc(input)?;
    let total = doc.get_pages().len();
    if total == 0 {
        return Err("PDF tidak memiliki halaman.".to_string());
    }
    drop(doc);
    let scale = dpi.clamp(36, 600) as f32 / 72.0;
    let images = render_pages(input, scale)?;
    std::fs::create_dir_all(out_dir).map_err(|e| format!("Gagal membuat folder output: {e}"))?;
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("dokumen");
    let outputs: Vec<PathBuf> = (1..=images.len())
        .map(|i| out_dir.join(format!("{stem}_hal{i:02}.jpg")))
        .collect();
    let conflicts: Vec<String> = outputs
        .iter()
        .filter(|p| p.exists())
        .map(|p| p.display().to_string())
        .collect();
    if !conflicts.is_empty() {
        return Err(format!("{} file JPG sudah ada; tidak ada file yang ditimpa. Konfirmasi atau pilih folder lain:\n{}", conflicts.len(), conflicts.join("\n")));
    }
    let mut bytes_total = 0u64;
    for (i, img) in images.iter().enumerate() {
        let mut rgb: RgbImage = img.to_rgb8();
        if grayscale {
            for p in rgb.pixels_mut() {
                let l = ((p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000) as u8;
                *p = Rgb([l, l, l]);
            }
        }
        let out = &outputs[i];
        let file = std::fs::File::create(&out)
            .map_err(|e| format!("Gagal membuat '{}': {e}", out.display()))?;
        let mut w = std::io::BufWriter::new(file);
        let mut enc =
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut w, quality.clamp(1, 100));
        enc.encode(
            rgb.as_raw(),
            rgb.width(),
            rgb.height(),
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| format!("Gagal encode JPEG: {e}"))?;
        bytes_total += std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
    }
    Ok(format!(
        "Berhasil: {} halaman dikonversi ke JPG ({} DPI) di:\n{}\nTotal ukuran: {}",
        images.len(),
        dpi,
        out_dir.display(),
        human_size(bytes_total)
    ))
}

/// Redaksi sejati: rasterisasi halaman lalu tutup area dengan kotak hitam,
/// sehingga teks/objek di bawahnya benar-benar hilang dari PDF hasil.
pub fn redact_pdf(
    input: &Path,
    out: &Path,
    page: u32,
    x: f32,
    y_top: f32,
    w: f32,
    h: f32,
) -> Result<String, String> {
    let doc = load_doc(input)?;
    let total = doc.get_pages().len() as u32;
    if page == 0 || page > total {
        return Err(format!("Halaman {page} di luar rentang 1-{total}."));
    }
    drop(doc);
    if w <= 0.0 || h <= 0.0 {
        return Err("Lebar dan tinggi area redaksi harus lebih dari 0.".to_string());
    }
    let scale = 2.0f32;
    let mut images = render_pages(input, scale)?;
    let target = images
        .get_mut((page - 1) as usize)
        .ok_or_else(|| "Halaman target tidak ditemukan saat render.".to_string())?;
    let mut rgb = target.to_rgb8();
    let (iw, ih) = (rgb.width() as i64, rgb.height() as i64);
    let px0 = ((x * scale).floor() as i64).clamp(0, iw);
    let py0 = ((y_top * scale).floor() as i64).clamp(0, ih);
    let px1 = (((x + w) * scale).ceil() as i64).clamp(0, iw);
    let py1 = (((y_top + h) * scale).ceil() as i64).clamp(0, ih);
    if px0 >= px1 || py0 >= py1 {
        return Err("Area redaksi tidak beririsan dengan halaman target.".to_string());
    }
    for py in py0..py1 {
        for px in px0..px1 {
            rgb.put_pixel(px as u32, py as u32, Rgb([0, 0, 0]));
        }
    }
    images[(page - 1) as usize] = DynamicImage::ImageRgb8(rgb);
    let msg = images_to_pdf_from_images(&images, out, 2.0, 90)?;
    Ok(format!(
        "{msg}\nRedaksi diterapkan pada halaman {page} (area {x:.0},{y_top:.0} {w:.0}x{h:.0} pt). PDF hasil dirasterisasi sehingga konten di bawah kotak hitam benar-benar terhapus."
    ))
}

pub fn find_tesseract() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("TESSERACT_PATH") {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return Some(pb);
        }
    }
    for p in [
        r"C:\Program Files\Tesseract-OCR\tesseract.exe",
        r"C:\Program Files (x86)\Tesseract-OCR\tesseract.exe",
    ] {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return Some(pb);
        }
    }
    let out = ocr_command("where").arg("tesseract").output().ok()?;
    if out.status.success() {
        let s = String::from_utf8_lossy(&out.stdout);
        let first = s.lines().next()?.trim();
        if !first.is_empty() {
            return Some(PathBuf::from(first));
        }
    }
    None
}

fn ocr_command(program: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
    let mut command = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Tesseract is a console executable; a new console can steal shell input on each page.
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    command
}

/// OCR PDF: render tiap halaman ke PNG, jalankan Tesseract (harus terpasang) untuk
/// menghasilkan PDF searchable per halaman, lalu gabungkan.
pub fn ocr_pdf(input: &Path, out: &Path, lang: &str) -> Result<String, String> {
    let tess = find_tesseract().ok_or_else(|| {
        "OCR membutuhkan Tesseract OCR yang belum terpasang.\n\nCara memasang (gratis, lokal):\n1. Unduh installer Tesseract untuk Windows dari https://github.com/UB-Mannheim/tesseract/wiki\n2. Install (centang bahasa Indonesia jika perlu)\n3. Jalankan ulang PDF Studio\n\nAlternatif: set environment variable TESSERACT_PATH ke lokasi tesseract.exe".to_string()
    })?;
    let doc = load_doc(input)?;
    let total = doc.get_pages().len();
    drop(doc);
    let images = render_pages(input, 300.0 / 72.0)?;
    let tmp = std::env::temp_dir().join(format!("pdfstudio_ocr_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|e| format!("Gagal membuat folder sementara: {e}"))?;
    crate::cleanup::register(&tmp);
    let lang_arg = if lang.trim().is_empty() {
        "eng"
    } else {
        lang.trim()
    };
    let mut pdfs: Vec<PathBuf> = Vec::new();
    for (i, img) in images.iter().enumerate() {
        if crate::cleanup::is_shutting_down() {
            return Err("Dibatalkan karena aplikasi ditutup.".into());
        }
        let png = tmp.join(format!("page{}.png", i + 1));
        img.save(&png)
            .map_err(|e| format!("Gagal menyimpan gambar halaman: {e}"))?;
        let out_base = tmp.join(format!("page{}", i + 1));
        let status = ocr_command(&tess)
            .arg(&png)
            .arg(&out_base)
            .arg("-l")
            .arg(lang_arg)
            .arg("pdf")
            .output()
            .map_err(|e| format!("Gagal menjalankan Tesseract: {e}"))?;
        if crate::cleanup::is_shutting_down() {
            return Err("Dibatalkan karena aplikasi ditutup.".into());
        }
        if !status.status.success() {
            return Err(format!(
                "Tesseract gagal pada halaman {}: {}",
                i + 1,
                String::from_utf8_lossy(&status.stderr).trim()
            ));
        }
        pdfs.push(tmp.join(format!("page{}.pdf", i + 1)));
    }
    let mut parts = Vec::new();
    for p in &pdfs {
        let d = lopdf::Document::load(p).map_err(|e| format!("Gagal membaca hasil OCR: {e}"))?;
        let pages: Vec<u32> = d.get_pages().keys().copied().collect();
        parts.push((d, pages));
    }
    let merged = crate::pdf_ops::assemble(parts)?;
    let msg = crate::pdf_ops::save_doc(merged, out)?;
    let _ = std::fs::remove_dir_all(&tmp);
    if !tmp.exists() {
        crate::cleanup::unregister(&tmp);
    }
    Ok(format!("{msg}\nOCR selesai untuk {total} halaman (bahasa: {lang_arg}). PDF hasil memiliki lapisan teks yang bisa dicari."))
}
