// Pembuatan PDF baru: dari gambar, teks, dan formulir.
use crate::pdf_ops::{human_size, pdf_escape_public};
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ExtendedColorType, Rgb, RgbImage};
use lopdf::dictionary;
use lopdf::{Document, Object, Stream};
use std::path::{Path, PathBuf};

pub const A4_W: f32 = 595.28;
pub const A4_H: f32 = 841.89;

fn flatten_rgb(img: &DynamicImage) -> RgbImage {
    if img.color().has_alpha() {
        let rgba = img.to_rgba8();
        let mut out = RgbImage::new(rgba.width(), rgba.height());
        for (x, y, p) in rgba.enumerate_pixels() {
            let a = p[3] as u32;
            let blend = |c: u8| ((c as u32 * a + 255 * (255 - a)) / 255) as u8;
            out.put_pixel(x, y, Rgb([blend(p[0]), blend(p[1]), blend(p[2])]));
        }
        out
    } else {
        img.to_rgb8()
    }
}

fn grayscale_in_place(rgb: &mut RgbImage) {
    for p in rgb.pixels_mut() {
        let l = ((p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000) as u8;
        *p = Rgb([l, l, l]);
    }
}

fn encode_jpeg(rgb: &RgbImage, quality: u8) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    let mut enc = JpegEncoder::new_with_quality(&mut buf, quality.clamp(1, 100));
    enc.encode(
        rgb.as_raw(),
        rgb.width(),
        rgb.height(),
        ExtendedColorType::Rgb8,
    )
    .map_err(|e| format!("Gagal encode JPEG: {e}"))?;
    Ok(buf)
}

struct ImgPage {
    jpeg: Vec<u8>,
    px_w: u32,
    px_h: u32,
    page_w: f32,
    page_h: f32,
    draw_w: f32,
    draw_h: f32,
    draw_x: f32,
    draw_y: f32,
}

fn build_image_pdf(pages: &[ImgPage]) -> Result<Document, String> {
    if pages.is_empty() {
        return Err("Tidak ada gambar untuk dijadikan PDF.".to_string());
    }
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let mut kids: Vec<Object> = Vec::new();
    for p in pages {
        let img_id = doc.add_object(
            Stream::new(
                dictionary! {
                    "Type" => "XObject",
                    "Subtype" => "Image",
                    "Width" => p.px_w as i64,
                    "Height" => p.px_h as i64,
                    "ColorSpace" => "DeviceRGB",
                    "BitsPerComponent" => 8,
                    "Filter" => "DCTDecode",
                },
                p.jpeg.clone(),
            )
            .with_compression(false),
        );
        let res_id = doc.add_object(dictionary! {
            "XObject" => dictionary! { "Im1" => img_id },
        });
        let content = format!(
            "q {:.2} 0 0 {:.2} {:.2} {:.2} cm /Im1 Do Q\n",
            p.draw_w, p.draw_h, p.draw_x, p.draw_y
        );
        let content_id = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![Object::Real(0.0), Object::Real(0.0), Object::Real(p.page_w), Object::Real(p.page_h)],
            "Resources" => res_id,
            "Contents" => content_id,
        });
        kids.push(Object::Reference(page_id));
    }
    let count = kids.len() as i64;
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids,
            "Count" => count,
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);
    Ok(doc)
}

fn save_new(doc: Document, out: &Path) -> Result<String, String> {
    crate::pdf_ops::save_doc(doc, out)
}

/// Buat PDF dari daftar file gambar.
/// `fit_a4 = true` (mode scan): setiap gambar masuk halaman A4 dengan margin.
/// `fit_a4 = false` (JPG to PDF): ukuran halaman mengikuti gambar (96 px = 72 pt).
pub fn images_to_pdf(
    inputs: &[PathBuf],
    out: &Path,
    fit_a4: bool,
    margin: f32,
    grayscale: bool,
) -> Result<String, String> {
    if inputs.is_empty() {
        return Err("Pilih minimal satu gambar.".to_string());
    }
    let mut pages = Vec::new();
    for path in inputs {
        let img = image::open(path)
            .map_err(|e| format!("Gagal membuka gambar '{}': {e}", path.display()))?;
        let mut rgb = flatten_rgb(&img);
        if grayscale {
            grayscale_in_place(&mut rgb);
        }
        let jpeg = encode_jpeg(&rgb, 85)?;
        let (px_w, px_h) = (rgb.width(), rgb.height());
        let (page_w, page_h, draw_w, draw_h, draw_x, draw_y) = if fit_a4 {
            let m = margin.clamp(0.0, 150.0);
            let avail_w = A4_W - 2.0 * m;
            let avail_h = A4_H - 2.0 * m;
            let s = (avail_w / px_w as f32).min(avail_h / px_h as f32);
            let dw = px_w as f32 * s;
            let dh = px_h as f32 * s;
            (A4_W, A4_H, dw, dh, (A4_W - dw) / 2.0, (A4_H - dh) / 2.0)
        } else {
            let pt_per_px = 72.0 / 96.0;
            let pw = px_w as f32 * pt_per_px;
            let ph = px_h as f32 * pt_per_px;
            (pw, ph, pw, ph, 0.0, 0.0)
        };
        pages.push(ImgPage {
            jpeg,
            px_w,
            px_h,
            page_w,
            page_h,
            draw_w,
            draw_h,
            draw_x,
            draw_y,
        });
    }
    let n = pages.len();
    let doc = build_image_pdf(&pages)?;
    let mut msg = save_new(doc, out)?;
    msg.push_str(&format!("\n{n} gambar dikonversi menjadi PDF."));
    Ok(msg)
}

/// Dipakai oleh redaksi: gambar hasil render (px_per_pt = skala render) disusun ulang menjadi PDF.
pub fn images_to_pdf_from_images(
    images: &[DynamicImage],
    out: &Path,
    px_per_pt: f32,
    quality: u8,
) -> Result<String, String> {
    let mut pages = Vec::new();
    for img in images {
        let rgb = flatten_rgb(img);
        let jpeg = encode_jpeg(&rgb, quality)?;
        let (px_w, px_h) = (rgb.width(), rgb.height());
        let page_w = px_w as f32 / px_per_pt;
        let page_h = px_h as f32 / px_per_pt;
        pages.push(ImgPage {
            jpeg,
            px_w,
            px_h,
            page_w,
            page_h,
            draw_w: page_w,
            draw_h: page_h,
            draw_x: 0.0,
            draw_y: 0.0,
        });
    }
    let doc = build_image_pdf(&pages)?;
    let mut msg = save_new(doc, out)?;
    msg.push_str(&format!(
        "\n{} halaman ditulis ulang sebagai gambar.",
        images.len()
    ));
    Ok(msg)
}

fn wrap_line(line: &str, max_chars: usize) -> Vec<String> {
    if line.chars().count() <= max_chars {
        return vec![line.to_string()];
    }
    let mut out = Vec::new();
    let mut cur = String::new();
    for word in line.split_whitespace() {
        let wlen = word.chars().count();
        if cur.is_empty() {
            if wlen <= max_chars {
                cur.push_str(word);
            } else {
                let mut chunk = String::new();
                for ch in word.chars() {
                    chunk.push(ch);
                    if chunk.chars().count() >= max_chars {
                        out.push(std::mem::take(&mut chunk));
                    }
                }
                cur = chunk;
            }
        } else if cur.chars().count() + 1 + wlen <= max_chars {
            cur.push(' ');
            cur.push_str(word);
        } else {
            out.push(std::mem::take(&mut cur));
            cur.push_str(word);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Buat PDF teks sederhana (A4) dari daftar halaman teks.
pub fn text_to_pdf(pages: &[String], out: &Path) -> Result<String, String> {
    let font_size = 11.0f32;
    let leading = 15.5f32;
    let margin = 50.0f32;
    let max_lines = ((A4_H - 2.0 * margin) / leading).floor() as usize;
    let max_chars = 92usize;

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding",
    });
    let res_id = doc.add_object(dictionary! { "Font" => dictionary! { "F1" => font_id } });
    let mut kids: Vec<Object> = Vec::new();
    let mut page_lines: Vec<Vec<String>> = Vec::new();
    if pages.is_empty() {
        page_lines.push(vec![]);
    }
    for page in pages {
        let mut lines: Vec<String> = Vec::new();
        for raw in page.replace('\r', "").split('\n') {
            for l in wrap_line(raw.trim_end(), max_chars) {
                lines.push(l);
            }
        }
        if lines.is_empty() {
            lines.push(String::new());
        }
        for chunk in lines.chunks(max_lines) {
            page_lines.push(chunk.to_vec());
        }
    }
    for lines in &page_lines {
        let mut content = String::new();
        content.push_str("BT\n");
        content.push_str(&format!("/F1 {font_size} Tf\n"));
        for (i, line) in lines.iter().enumerate() {
            let y = A4_H - margin - font_size - i as f32 * leading;
            content.push_str(&format!(
                "1 0 0 1 {margin:.1} {y:.1} Tm ({}) Tj\n",
                pdf_escape_public(line)
            ));
        }
        content.push_str("ET\n");
        let content_id = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![Object::Real(0.0), Object::Real(0.0), Object::Real(A4_W), Object::Real(A4_H)],
            "Resources" => res_id,
            "Contents" => content_id,
        });
        kids.push(Object::Reference(page_id));
    }
    let count = kids.len() as i64;
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }),
    );
    let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog_id);
    let mut msg = save_new(doc, out)?;
    msg.push_str(&format!("\n{} halaman teks ditulis.", page_lines.len()));
    Ok(msg)
}

/// Formulir PDF statis: judul + label + kotak isian kosong (bisa dicetak/diisi manual).
pub fn create_form_pdf(out: &Path, title: &str, fields: &[String]) -> Result<String, String> {
    let fields: Vec<String> = fields
        .iter()
        .map(|f| f.trim().to_string())
        .filter(|f| !f.is_empty())
        .collect();
    if fields.is_empty() {
        return Err("Isi minimal satu nama field (satu per baris).".to_string());
    }
    let margin = 56.0f32;
    let row_h = 54.0f32;
    let title_h = 70.0f32;
    let avail = A4_H - 2.0 * margin - title_h;
    let per_page = (avail / row_h).floor().max(1.0) as usize;

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding",
    });
    let res_id = doc.add_object(dictionary! { "Font" => dictionary! { "F1" => font_id } });
    let mut kids: Vec<Object> = Vec::new();
    let chunks: Vec<&[String]> = fields.chunks(per_page).collect();
    let total_pages = chunks.len();
    for (pi, chunk) in chunks.iter().enumerate() {
        let mut c = String::new();
        // Judul
        c.push_str("0.12 0.25 0.45 rg\n");
        c.push_str(&format!(
            "BT /F1 20 Tf 1 0 0 1 {margin:.1} {:.1} Tm ({}) Tj ET\n",
            A4_H - margin - 22.0,
            pdf_escape_public(title)
        ));
        c.push_str("0.3 0.3 0.3 RG 0.8 w\n");
        c.push_str(&format!(
            "{margin:.1} {:.1} m {:.1} {:.1} l S\n",
            A4_H - margin - 34.0,
            A4_W - margin,
            A4_H - margin - 34.0
        ));
        c.push_str("0 0 0 rg\n");
        let mut y = A4_H - margin - title_h - 8.0;
        for field in *chunk {
            c.push_str(&format!(
                "BT /F1 11 Tf 1 0 0 1 {margin:.1} {:.1} Tm ({}) Tj ET\n",
                y,
                pdf_escape_public(field)
            ));
            let box_y = y - 32.0;
            c.push_str("0.25 0.25 0.25 RG 0.8 w\n");
            c.push_str(&format!(
                "{margin:.1} {box_y:.1} {:.1} 26 re S\n",
                A4_W - 2.0 * margin
            ));
            y -= row_h;
        }
        c.push_str("0.4 0.4 0.4 rg\n");
        c.push_str(&format!(
            "BT /F1 9 Tf 1 0 0 1 {margin:.1} {:.1} Tm (Halaman {} dari {total_pages} - dibuat dengan PDF Studio) Tj ET\n",
            margin - 18.0,
            pi + 1,
        ));
        let content_id = doc.add_object(Stream::new(dictionary! {}, c.into_bytes()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![Object::Real(0.0), Object::Real(0.0), Object::Real(A4_W), Object::Real(A4_H)],
            "Resources" => res_id,
            "Contents" => content_id,
        });
        kids.push(Object::Reference(page_id));
    }
    let count = kids.len() as i64;
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }),
    );
    let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog_id);
    let mut msg = save_new(doc, out)?;
    let size = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
    msg.push_str(&format!(
        "\nFormulir statis dibuat ({} field, {} halaman, {}).",
        fields.len(),
        total_pages,
        human_size(size)
    ));
    Ok(msg)
}
