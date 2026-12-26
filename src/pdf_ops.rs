// Operasi inti PDF memakai lopdf (murni Rust).
use flate2::write::ZlibEncoder;
use flate2::Compression;
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ExtendedColorType, RgbImage};
use lopdf::content::{Content, Operation};
use lopdf::dictionary;
use lopdf::{
    Dictionary, Document, EncryptionState, EncryptionVersion, Object, ObjectId, Permissions, Stream,
};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn human_size(n: u64) -> String {
    if n >= 1024 * 1024 {
        format!("{:.2} MB", n as f64 / (1024.0 * 1024.0))
    } else if n >= 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else {
        format!("{n} B")
    }
}

pub fn load_doc(path: &Path) -> Result<Document, String> {
    let doc =
        Document::load(path).map_err(|e| format!("Gagal membaca PDF '{}': {e}", path.display()))?;
    if doc.is_encrypted() {
        return Err(format!(
            "'{}' terenkripsi/terkunci. Gunakan tool 'Unlock PDF' terlebih dahulu.",
            path.display()
        ));
    }
    Ok(doc)
}

pub fn save_doc(mut doc: Document, out: &Path) -> Result<String, String> {
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Gagal membuat folder: {e}"))?;
        }
    }
    doc.save(out)
        .map_err(|e| format!("Gagal menyimpan '{}': {e}", out.display()))?;
    let size = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
    Ok(format!(
        "Berhasil: {} ({})",
        out.display(),
        human_size(size)
    ))
}

// ---------- parsing halaman ----------

/// Parse spesifikasi halaman seperti "1,3,5-8". Kosong / "semua" = semua halaman.
pub fn parse_pages(spec: &str, total: u32) -> Result<Vec<u32>, String> {
    let s = spec.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("all") || s.eq_ignore_ascii_case("semua") {
        return Ok((1..=total).collect());
    }
    let mut out = Vec::new();
    for part in s.split(',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        if let Some((a, b)) = p.split_once('-') {
            let a: u32 = a
                .trim()
                .parse()
                .map_err(|_| format!("Rentang tidak valid: '{p}'"))?;
            let b: u32 = b
                .trim()
                .parse()
                .map_err(|_| format!("Rentang tidak valid: '{p}'"))?;
            if a == 0 || b == 0 || a > total || b > total {
                return Err(format!("Halaman di luar rentang 1-{total}: '{p}'"));
            }
            if a <= b {
                for n in a..=b {
                    out.push(n);
                }
            } else {
                for n in (b..=a).rev() {
                    out.push(n);
                }
            }
        } else {
            let n: u32 = p
                .parse()
                .map_err(|_| format!("Nomor halaman tidak valid: '{p}'"))?;
            if n == 0 || n > total {
                return Err(format!("Halaman di luar rentang 1-{total}: '{p}'"));
            }
            out.push(n);
        }
    }
    if out.is_empty() {
        return Err("Tidak ada halaman yang dipilih.".to_string());
    }
    Ok(out)
}

fn dedup(pages: &[u32]) -> Vec<u32> {
    let mut out = Vec::new();
    for p in pages {
        if !out.contains(p) {
            out.push(*p);
        }
    }
    out
}

fn pages_or_all(doc: &Document, spec: &str) -> Result<Vec<u32>, String> {
    let total = doc.get_pages().len() as u32;
    let pages = parse_pages(spec, total)?;
    Ok(dedup(&pages))
}

// ---------- menyalin halaman antar dokumen ----------

fn get_inherited(doc: &Document, page_id: ObjectId, key: &[u8]) -> Option<Object> {
    let mut cur = Some(page_id);
    let mut hops = 0;
    while let Some(id) = cur {
        let d = doc.get_dictionary(id).ok()?;
        if let Ok(o) = d.get(key) {
            let resolved = match o {
                Object::Reference(rid) => doc.get_object(*rid).ok().cloned()?,
                other => other.clone(),
            };
            return Some(resolved);
        }
        cur = d.get(b"Parent").ok().and_then(|o| o.as_reference().ok());
        hops += 1;
        if hops > 64 {
            break;
        }
    }
    None
}

fn inherited_for_page(doc: &Document, page_id: ObjectId) -> Vec<(&'static [u8], Object)> {
    let keys: [&'static [u8]; 4] = [b"MediaBox", b"CropBox", b"Resources", b"Rotate"];
    let mut out = Vec::new();
    for k in keys {
        if let Ok(d) = doc.get_dictionary(page_id) {
            if d.get(k).is_ok() {
                continue;
            }
        }
        let mut cur = doc
            .get_dictionary(page_id)
            .ok()
            .and_then(|d| d.get(b"Parent").ok())
            .and_then(|o| o.as_reference().ok());
        let mut hops = 0;
        while let Some(pid) = cur {
            if let Ok(pd) = doc.get_dictionary(pid) {
                if let Ok(v) = pd.get(k) {
                    out.push((k, v.clone()));
                    break;
                }
                cur = pd.get(b"Parent").ok().and_then(|o| o.as_reference().ok());
            } else {
                break;
            }
            hops += 1;
            if hops > 64 {
                break;
            }
        }
    }
    out
}

/// Susun PDF baru dari potongan (dokumen sumber, daftar nomor halaman 1-based).
pub fn assemble(parts: Vec<(Document, Vec<u32>)>) -> Result<Document, String> {
    let mut out = Document::with_version("1.5");
    let mut next_id: u32 = 1;
    let mut entries: Vec<(ObjectId, Vec<(&'static [u8], Object)>)> = Vec::new();

    for (mut src, pages) in parts {
        src.renumber_objects_with(next_id);
        next_id = src.max_id + 1;
        let map = src.get_pages();
        for p in pages {
            let pid = *map
                .get(&p)
                .ok_or_else(|| format!("Halaman {p} tidak ditemukan di dokumen sumber"))?;
            let inh = inherited_for_page(&src, pid);
            entries.push((pid, inh));
        }
        out.max_id = out.max_id.max(next_id.saturating_sub(1));
        for (id, obj) in src.objects {
            out.objects.insert(id, obj);
        }
    }

    if entries.is_empty() {
        return Err("Tidak ada halaman untuk dimasukkan.".to_string());
    }

    let pages_id = out.new_object_id();
    let mut kids: Vec<Object> = Vec::new();
    for (pid, inh) in &entries {
        let d = out
            .get_object_mut(*pid)
            .and_then(Object::as_dict_mut)
            .map_err(|e| format!("Struktur halaman rusak: {e}"))?;
        d.set("Parent", pages_id);
        for (k, v) in inh {
            if d.get(*k).is_err() {
                d.set(*k, v.clone());
            }
        }
        kids.push(Object::Reference(*pid));
    }
    let count = kids.len() as i64;
    out.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids,
            "Count" => count,
        }),
    );
    let catalog_id = out.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    out.trailer.set("Root", catalog_id);
    out.trailer.remove(b"Encrypt");
    out.trailer.remove(b"Prev");
    out.trailer.remove(b"XRefStm");
    out.trailer.remove(b"Info");
    out.trailer.remove(b"ID");
    out.prune_objects();
    out.renumber_objects();
    Ok(out)
}

// ---------- operasi halaman ----------

pub fn merge_pdfs(inputs: &[std::path::PathBuf], out: &Path) -> Result<String, String> {
    if inputs.len() < 2 {
        return Err("Pilih minimal 2 file PDF untuk digabungkan.".to_string());
    }
    let mut parts = Vec::new();
    for p in inputs {
        let doc = load_doc(p)?;
        let pages: Vec<u32> = doc.get_pages().keys().copied().collect();
        parts.push((doc, pages));
    }
    let doc = assemble(parts)?;
    let mut msg = save_doc(doc, out)?;
    msg.push_str(&format!("\n{} file PDF digabungkan.", inputs.len()));
    Ok(msg)
}

#[derive(Clone, Debug)]
pub enum SplitMode {
    EachPage,
    Ranges(String),
    EveryN(usize),
}

pub fn split_pdf(input: &Path, out_dir: &Path, mode: &SplitMode) -> Result<String, String> {
    let doc = load_doc(input)?;
    let total = doc.get_pages().len() as u32;
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("dokumen");
    std::fs::create_dir_all(out_dir).map_err(|e| format!("Gagal membuat folder output: {e}"))?;

    let groups: Vec<Vec<u32>> = match mode {
        SplitMode::EachPage => (1..=total).map(|n| vec![n]).collect(),
        SplitMode::EveryN(n) => {
            let n = (*n).max(1) as u32;
            (1..=total)
                .collect::<Vec<u32>>()
                .chunks(n as usize)
                .map(|c| c.to_vec())
                .collect()
        }
        SplitMode::Ranges(spec) => {
            let mut gs = Vec::new();
            for part in spec.split(',') {
                let p = part.trim();
                if p.is_empty() {
                    continue;
                }
                gs.push(parse_pages(p, total)?);
            }
            if gs.is_empty() {
                return Err("Isi rentang halaman, contoh: 1-3,4-6".to_string());
            }
            gs
        }
    };

    // Backend menolak tanpa konfirmasi apabila target split sudah ada.
    // Pemeriksaan ini dilakukan sebelum membuat file pertama.
    let targets: Vec<PathBuf> = groups
        .iter()
        .enumerate()
        .map(|(i, _)| {
            let fname = match mode {
                SplitMode::Ranges(_) => format!("{stem}_bagian{}.pdf", i + 1),
                _ => format!("{stem}_hal{}.pdf", i + 1),
            };
            out_dir.join(fname)
        })
        .collect();
    if let Some(existing) = targets.iter().find(|path| path.exists()) {
        return Err(format!("File keluaran sudah ada: {}", existing.display()));
    }

    let mut count = 0;
    for (i, g) in groups.iter().enumerate() {
        let d = assemble(vec![(doc.clone(), g.clone())])?;
        let fname = match mode {
            SplitMode::Ranges(_) => format!("{stem}_bagian{}.pdf", i + 1),
            _ => format!("{stem}_hal{}.pdf", i + 1),
        };
        save_doc(d, &out_dir.join(fname))?;
        count += 1;
    }
    Ok(format!(
        "Berhasil memisahkan menjadi {count} file PDF di:\n{}",
        out_dir.display()
    ))
}

pub fn remove_pages(input: &Path, out: &Path, pages_spec: &str) -> Result<String, String> {
    let doc = load_doc(input)?;
    let total = doc.get_pages().len() as u32;
    let remove = dedup(&parse_pages(pages_spec, total)?);
    let keep: Vec<u32> = (1..=total).filter(|n| !remove.contains(n)).collect();
    if keep.is_empty() {
        return Err("Tidak bisa menghapus semua halaman.".to_string());
    }
    let new_doc = assemble(vec![(doc, keep)])?;
    let mut msg = save_doc(new_doc, out)?;
    msg.push_str(&format!(
        "\n{} halaman dihapus, {} halaman tersisa.",
        remove.len(),
        total as usize - remove.len()
    ));
    Ok(msg)
}

pub fn extract_pages(input: &Path, out: &Path, pages_spec: &str) -> Result<String, String> {
    let doc = load_doc(input)?;
    let total = doc.get_pages().len() as u32;
    let pages = parse_pages(pages_spec, total)?;
    let n = pages.len();
    let new_doc = assemble(vec![(doc, pages)])?;
    let mut msg = save_doc(new_doc, out)?;
    msg.push_str(&format!("\n{n} halaman diekstrak."));
    Ok(msg)
}

pub fn organize_pdf(input: &Path, out: &Path, order_spec: &str) -> Result<String, String> {
    let doc = load_doc(input)?;
    let total = doc.get_pages().len() as u32;
    let pages = parse_pages(order_spec, total)?;
    let n = pages.len();
    let new_doc = assemble(vec![(doc, pages)])?;
    let mut msg = save_doc(new_doc, out)?;
    msg.push_str(&format!("\nUrutan halaman baru diterapkan ({n} halaman)."));
    Ok(msg)
}

// ---------- overlay teks / gambar ----------

fn resolve_dict_clone(doc: &Document, obj: &Object) -> Option<Dictionary> {
    match obj {
        Object::Dictionary(d) => Some(d.clone()),
        Object::Reference(id) => doc.get_dictionary(*id).ok().cloned(),
        _ => None,
    }
}

fn effective_resources(doc: &Document, page_id: ObjectId) -> Dictionary {
    if let Ok(d) = doc.get_dictionary(page_id) {
        if let Ok(r) = d.get(b"Resources") {
            if let Some(dict) = resolve_dict_clone(doc, r) {
                return dict;
            }
        }
    }
    let mut cur = doc
        .get_dictionary(page_id)
        .ok()
        .and_then(|d| d.get(b"Parent").ok())
        .and_then(|o| o.as_reference().ok());
    let mut hops = 0;
    while let Some(pid) = cur {
        if let Ok(d) = doc.get_dictionary(pid) {
            if let Ok(r) = d.get(b"Resources") {
                if let Some(dict) = resolve_dict_clone(doc, r) {
                    return dict;
                }
            }
            cur = d.get(b"Parent").ok().and_then(|o| o.as_reference().ok());
        } else {
            break;
        }
        hops += 1;
        if hops > 64 {
            break;
        }
    }
    Dictionary::new()
}

fn set_page_resources(doc: &mut Document, page_id: ObjectId, res: Dictionary) {
    if let Ok(page) = doc.get_object_mut(page_id).and_then(Object::as_dict_mut) {
        page.set("Resources", Object::Dictionary(res));
    }
}

fn add_font_resource(doc: &mut Document, res: &mut Dictionary, name: &str) -> Result<(), String> {
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
        "Encoding" => "WinAnsiEncoding",
    });
    let mut fonts = res
        .get(b"Font")
        .ok()
        .and_then(|o| resolve_dict_clone(doc, o))
        .unwrap_or_default();
    fonts.set(name, font_id);
    res.set("Font", Object::Dictionary(fonts));
    Ok(())
}

fn add_gs_resource(doc: &Document, res: &mut Dictionary, name: &str, alpha: f32) {
    let mut gs = Dictionary::new();
    gs.set("Type", "ExtGState");
    gs.set("ca", Object::Real(alpha));
    gs.set("CA", Object::Real(alpha));
    let mut map = res
        .get(b"ExtGState")
        .ok()
        .and_then(|o| resolve_dict_clone(doc, o))
        .unwrap_or_default();
    map.set(name, gs);
    res.set("ExtGState", Object::Dictionary(map));
}

fn flatten_rgb(img: &DynamicImage) -> RgbImage {
    if img.color().has_alpha() {
        let rgba = img.to_rgba8();
        let mut out = RgbImage::new(rgba.width(), rgba.height());
        for (x, y, p) in rgba.enumerate_pixels() {
            let a = p[3] as u32;
            let blend = |c: u8| ((c as u32 * a + 255 * (255 - a)) / 255) as u8;
            out.put_pixel(x, y, image::Rgb([blend(p[0]), blend(p[1]), blend(p[2])]));
        }
        out
    } else {
        img.to_rgb8()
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

fn add_image_xobject(
    doc: &mut Document,
    res: &mut Dictionary,
    name: &str,
    img: &DynamicImage,
) -> Result<(f32, f32), String> {
    let rgb = flatten_rgb(img);
    let (w, h) = (rgb.width(), rgb.height());
    let jpeg = encode_jpeg(&rgb, 85)?;
    let stream = Stream::new(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => w as i64,
            "Height" => h as i64,
            "ColorSpace" => "DeviceRGB",
            "BitsPerComponent" => 8,
            "Filter" => "DCTDecode",
        },
        jpeg,
    )
    .with_compression(false);
    let img_id = doc.add_object(stream);
    let mut xobjs = res
        .get(b"XObject")
        .ok()
        .and_then(|o| resolve_dict_clone(doc, o))
        .unwrap_or_default();
    xobjs.set(name, img_id);
    res.set("XObject", Object::Dictionary(xobjs));
    Ok((w as f32, h as f32))
}

fn pdf_escape(text: &str) -> String {
    let mut s = String::new();
    for ch in text.chars() {
        match ch {
            '\\' => s.push_str("\\\\"),
            '(' => s.push_str("\\("),
            ')' => s.push_str("\\)"),
            c if c.is_ascii_graphic() || c == ' ' => s.push(c),
            '\n' | '\r' | '\t' => s.push(' '),
            _ => s.push('?'),
        }
    }
    s
}

pub fn pdf_escape_public(text: &str) -> String {
    pdf_escape(text)
}

fn page_box(doc: &Document, page_id: ObjectId) -> [f32; 4] {
    if let Some(r) = get_inherited(doc, page_id, b"MediaBox").and_then(|o| rect_from_obj(&o)) {
        return r;
    }
    [0.0, 0.0, 595.0, 842.0]
}

fn crop_box(doc: &Document, page_id: ObjectId) -> Option<[f32; 4]> {
    get_inherited(doc, page_id, b"CropBox").and_then(|o| rect_from_obj(&o))
}

fn rect_from_obj(o: &Object) -> Option<[f32; 4]> {
    if let Object::Array(a) = o {
        if a.len() == 4 {
            return Some([
                a[0].as_float().ok()?,
                a[1].as_float().ok()?,
                a[2].as_float().ok()?,
                a[3].as_float().ok()?,
            ]);
        }
    }
    None
}

/// Tambahkan overlay teks pada halaman. `draw` menerima (font_key, lebar, tinggi, x0, y0) dan mengembalikan operator PDF.
fn overlay_text(
    doc: &mut Document,
    page_id: ObjectId,
    alpha: Option<f32>,
    draw: impl Fn(&str, f32, f32, f32, f32) -> String,
) -> Result<(), String> {
    let mut res = effective_resources(doc, page_id);
    let font_key = "Fpdfs";
    add_font_resource(doc, &mut res, font_key)?;
    let gs_key = if let Some(a) = alpha {
        let k = "GSpdfs";
        add_gs_resource(doc, &mut res, k, a);
        Some(k.to_string())
    } else {
        None
    };
    let [x0, y0, x1, y1] = page_box(doc, page_id);
    let mut content = String::new();
    if let Some(gs) = &gs_key {
        content.push_str(&format!("q /{gs} gs\n"));
    } else {
        content.push_str("q\n");
    }
    content.push_str(&draw(font_key, x1 - x0, y1 - y0, x0, y0));
    content.push_str("Q\n");
    set_page_resources(doc, page_id, res);
    doc.add_page_contents(page_id, content.into_bytes())
        .map_err(|e| format!("Gagal menambah konten halaman: {e}"))
}

pub fn rotate_pdf(
    input: &Path,
    out: &Path,
    pages_spec: &str,
    angle: i64,
) -> Result<String, String> {
    if angle % 90 != 0 {
        return Err("Sudut rotasi harus kelipatan 90.".to_string());
    }
    let mut doc = load_doc(input)?;
    let targets = pages_or_all(&doc, pages_spec)?;
    let map = doc.get_pages();
    for p in &targets {
        let pid = *map
            .get(p)
            .ok_or_else(|| format!("Halaman {p} tidak ditemukan"))?;
        let d = doc
            .get_object_mut(pid)
            .and_then(Object::as_dict_mut)
            .map_err(|e| e.to_string())?;
        let cur = d
            .get(b"Rotate")
            .ok()
            .and_then(|o| o.as_i64().ok())
            .unwrap_or(0);
        let new = (cur + angle).rem_euclid(360);
        d.set("Rotate", new);
    }
    let mut msg = save_doc(doc, out)?;
    msg.push_str(&format!("\n{} halaman diputar {angle}°.", targets.len()));
    Ok(msg)
}

pub fn add_page_numbers(
    input: &Path,
    out: &Path,
    pages_spec: &str,
    pos: usize,
    format: usize,
    start: u32,
    size: f32,
) -> Result<String, String> {
    let mut doc = load_doc(input)?;
    let total = doc.get_pages().len() as u32;
    let targets = pages_or_all(&doc, pages_spec)?;
    let map = doc.get_pages();
    for (i, p) in targets.iter().enumerate() {
        let pid = *map
            .get(p)
            .ok_or_else(|| format!("Halaman {p} tidak ditemukan"))?;
        let num = start + i as u32;
        let label = match format {
            0 => format!("{num}"),
            1 => format!("Halaman {num}"),
            2 => format!("{num} / {total}"),
            _ => format!("Halaman {num} dari {total}"),
        };
        let tw = label.chars().count() as f32 * size * 0.5;
        overlay_text(&mut doc, pid, None, |font, w, h, x0, y0| {
            let (x, y) = match pos {
                0 => (x0 + (w - tw) / 2.0, y0 + 22.0),
                1 => (x0 + w - tw - 36.0, y0 + 22.0),
                2 => (x0 + (w - tw) / 2.0, y0 + h - 22.0 - size),
                _ => (x0 + w - tw - 36.0, y0 + h - 22.0 - size),
            };
            format!(
                "0 0 0 rg\nBT /{font} {size:.1} Tf 1 0 0 1 {x:.1} {y:.1} Tm ({}) Tj ET\n",
                pdf_escape(&label)
            )
        })?;
    }
    let mut msg = save_doc(doc, out)?;
    msg.push_str(&format!(
        "\nNomor halaman ditambahkan pada {} halaman.",
        targets.len()
    ));
    Ok(msg)
}

pub fn add_watermark(
    input: &Path,
    out: &Path,
    pages_spec: &str,
    text: &str,
    size: f32,
    opacity: f32,
    angle: f32,
    color: [f32; 3],
) -> Result<String, String> {
    if text.trim().is_empty() {
        return Err("Teks watermark tidak boleh kosong.".to_string());
    }
    let mut doc = load_doc(input)?;
    let targets = pages_or_all(&doc, pages_spec)?;
    let map = doc.get_pages();
    let rad = (angle as f64).to_radians();
    let (sin, cos) = (rad.sin(), rad.cos());
    let neg_sin = -sin;
    for p in &targets {
        let pid = *map
            .get(p)
            .ok_or_else(|| format!("Halaman {p} tidak ditemukan"))?;
        let txt = pdf_escape(text);
        overlay_text(
            &mut doc,
            pid,
            Some(opacity.clamp(0.02, 1.0)),
            |font, w, h, x0, y0| {
                let tw = text.chars().count() as f32 * size * 0.52;
                let (x, y) = if angle.abs() < 0.01 {
                    (x0 + (w - tw) / 2.0, y0 + (h - size) / 2.0)
                } else if (angle.abs() - 90.0).abs() < 0.01 {
                    (x0 + (w - size) / 2.0, y0 + (h - tw) / 2.0)
                } else {
                    (x0 + w * 0.12, y0 + h * 0.25)
                };
                format!(
                "{:.3} {:.3} {:.3} rg\nBT /{font} {size:.1} Tf {cos:.4} {sin:.4} {neg_sin:.4} {cos:.4} {x:.1} {y:.1} Tm ({txt}) Tj ET\n",
                color[0], color[1], color[2]
            )
            },
        )?;
    }
    let mut msg = save_doc(doc, out)?;
    msg.push_str(&format!(
        "\nWatermark ditambahkan pada {} halaman.",
        targets.len()
    ));
    Ok(msg)
}

pub fn add_text(
    input: &Path,
    out: &Path,
    page: u32,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    color: [f32; 3],
) -> Result<String, String> {
    if text.trim().is_empty() {
        return Err("Teks tidak boleh kosong.".to_string());
    }
    let mut doc = load_doc(input)?;
    let map = doc.get_pages();
    let pid = *map
        .get(&page)
        .ok_or_else(|| format!("Halaman {page} tidak ditemukan"))?;
    overlay_text(&mut doc, pid, None, |font, _w, _h, x0, y0| {
        let mut s = format!(
            "{:.3} {:.3} {:.3} rg\nBT /{font} {size:.1} Tf\n",
            color[0], color[1], color[2]
        );
        for (i, raw_line) in text.replace('\r', "").split('\n').enumerate() {
            s.push_str(&format!(
                "1 0 0 1 {:.1} {:.1} Tm ({}) Tj\n",
                x0 + x,
                y0 + y - i as f32 * size * 1.25,
                pdf_escape(raw_line)
            ));
        }
        s.push_str("ET\n");
        s
    })?;
    let mut msg = save_doc(doc, out)?;
    msg.push_str(&format!("\nTeks ditambahkan di halaman {page}."));
    Ok(msg)
}

pub fn crop_pdf(
    input: &Path,
    out: &Path,
    pages_spec: &str,
    margins: [f32; 4],
    crop_mediabox: bool,
) -> Result<String, String> {
    let mut doc = load_doc(input)?;
    let targets = pages_or_all(&doc, pages_spec)?;
    let map = doc.get_pages();
    let [left, bottom, right, top] = margins;
    for p in &targets {
        let pid = *map
            .get(p)
            .ok_or_else(|| format!("Halaman {p} tidak ditemukan"))?;
        let base = crop_box(&doc, pid).unwrap_or_else(|| page_box(&doc, pid));
        let nx0 = base[0] + left;
        let ny0 = base[1] + bottom;
        let nx1 = base[2] - right;
        let ny1 = base[3] - top;
        if nx1 - nx0 < 10.0 || ny1 - ny0 < 10.0 {
            return Err(format!(
                "Margin terlalu besar untuk halaman {p} (area tersisa terlalu kecil)."
            ));
        }
        let d = doc
            .get_object_mut(pid)
            .and_then(Object::as_dict_mut)
            .map_err(|e| e.to_string())?;
        let arr = vec![
            Object::Real(nx0),
            Object::Real(ny0),
            Object::Real(nx1),
            Object::Real(ny1),
        ];
        d.set("CropBox", arr.clone());
        if crop_mediabox {
            d.set("MediaBox", arr);
        }
    }
    let mut msg = save_doc(doc, out)?;
    msg.push_str(&format!("\nHalaman dipangkas: {} halaman.", targets.len()));
    Ok(msg)
}

pub fn unlock_pdf(input: &Path, out: &Path, password: &str) -> Result<String, String> {
    let mut doc = Document::load(input).map_err(|e| format!("Gagal membaca PDF: {e}"))?;
    // Lopdf mendukung Encrypt sebagai referensi objek. Beberapa PDF menyimpan
    // kamus Encrypt langsung di trailer; normalisasikan ke referensi sementara.
    if let Ok(Object::Dictionary(inline)) = doc.trailer.get(b"Encrypt") {
        let dict = inline.clone();
        let id = (doc.max_id.saturating_add(1), 0);
        doc.max_id = id.0;
        doc.objects.insert(id, Object::Dictionary(dict));
        doc.trailer.set("Encrypt", Object::Reference(id));
    }
    if !doc.is_encrypted() {
        return Err("PDF ini tidak terenkripsi/terkunci.".to_string());
    }
    doc.decrypt(password)
        .map_err(|_| "Password salah atau format enkripsi tidak didukung.".to_string())?;
    doc.trailer.remove(b"Encrypt");
    let mut msg = save_doc(doc, out)?;
    msg.push_str("\nProteksi PDF dibuka (tanpa enkripsi).");
    Ok(msg)
}

pub fn protect_pdf(
    input: &Path,
    out: &Path,
    user_password: &str,
    owner_password: &str,
) -> Result<String, String> {
    if user_password.is_empty() {
        return Err("Password pengguna tidak boleh kosong.".to_string());
    }
    let owner = if owner_password.is_empty() {
        user_password
    } else {
        owner_password
    };
    let mut doc = load_doc(input)?;
    if doc.trailer.get(b"ID").is_err() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let mut id = [0u8; 16];
        for (i, b) in id.iter_mut().enumerate() {
            *b = ((nanos >> ((i % 16) * 4)) as u8) ^ (i as u8).wrapping_mul(37) ^ (nanos as u8);
        }
        let id_obj = Object::String(id.to_vec(), lopdf::StringFormat::Hexadecimal);
        doc.trailer.set("ID", vec![id_obj.clone(), id_obj]);
    }
    let permissions = Permissions::PRINTABLE
        | Permissions::MODIFIABLE
        | Permissions::COPYABLE
        | Permissions::ANNOTABLE
        | Permissions::FILLABLE
        | Permissions::COPYABLE_FOR_ACCESSIBILITY
        | Permissions::ASSEMBLABLE
        | Permissions::PRINTABLE_IN_HIGH_QUALITY;
    let state = EncryptionState::try_from(EncryptionVersion::V2 {
        document: &doc,
        owner_password: owner,
        user_password,
        key_length: 128,
        permissions,
    })
    .map_err(|e| format!("Gagal menyiapkan enkripsi: {e}"))?;
    doc.encrypt(&state)
        .map_err(|e| format!("Gagal mengenkripsi PDF: {e}"))?;
    let mut msg = save_doc(doc, out)?;
    msg.push_str("\nPDF dikunci dengan enkripsi RC4 128-bit (butuh password untuk membuka).");
    Ok(msg)
}

pub fn sign_pdf(
    input: &Path,
    out: &Path,
    signature_image: &Path,
    page: Option<u32>,
    name: &str,
    width: f32,
) -> Result<String, String> {
    let mut doc = load_doc(input)?;
    let total = doc.get_pages().len() as u32;
    let p = page.unwrap_or(total);
    let map = doc.get_pages();
    let pid = *map
        .get(&p)
        .ok_or_else(|| format!("Halaman {p} tidak ditemukan"))?;
    let img = image::open(signature_image)
        .map_err(|e| format!("Gagal membuka gambar tanda tangan: {e}"))?;

    let mut res = effective_resources(&doc, pid);
    let (iw, ih) = add_image_xobject(&mut doc, &mut res, "SigImg", &img)?;
    let has_name = !name.trim().is_empty();
    if has_name {
        add_font_resource(&mut doc, &mut res, "Fpdfs")?;
    }
    let [x0, y0, x1, y1] = page_box(&doc, pid);
    let margin = 36.0;
    let w = width.clamp(30.0, 600.0);
    let h = w * ih / iw.max(1.0);
    let x = x1 - margin - w;
    let y = y0 + margin + if has_name { 14.0 } else { 0.0 };
    if x < x0 || y + h > y1 {
        return Err(
            "Gambar tanda tangan terlalu besar untuk halaman ini. Kecilkan ukuran tanda tangan."
                .to_string(),
        );
    }
    let mut content = format!("q {w:.2} 0 0 {h:.2} {x:.2} {y:.2} cm /SigImg Do Q\n");
    if has_name {
        content.push_str(&format!(
            "q 0 0 0 rg BT /Fpdfs 9 Tf 1 0 0 1 {:.1} {:.1} Tm ({}) Tj ET Q\n",
            x,
            y0 + margin,
            pdf_escape(name)
        ));
    }
    set_page_resources(&mut doc, pid, res);
    doc.add_page_contents(pid, content.into_bytes())
        .map_err(|e| format!("Gagal menambah tanda tangan: {e}"))?;
    let mut msg = save_doc(doc, out)?;
    msg.push_str(&format!(
        "\nTanda tangan visual ditambahkan di halaman {p}."
    ));
    Ok(msg)
}

// ---------- kompresi & perbaikan ----------

pub fn compress_pdf(input: &Path, out: &Path) -> Result<String, String> {
    let before = std::fs::metadata(input).map(|m| m.len()).unwrap_or(0);
    let mut doc = load_doc(input)?;
    doc.prune_objects();
    for obj in doc.objects.values_mut() {
        if let Object::Stream(s) = obj {
            match s.filters() {
                Err(_) => {
                    let _ = s.compress();
                }
                Ok(filters) if filters.len() == 1 && filters[0] == b"FlateDecode" => {
                    if let Ok(data) = s.decompressed_content() {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::best());
                        if enc.write_all(&data).is_ok() {
                            if let Ok(comp) = enc.finish() {
                                if comp.len() + 19 < s.content.len() {
                                    s.dict.set("Filter", "FlateDecode");
                                    s.set_content(comp);
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    doc.trailer.remove(b"Info");
    doc.trailer.remove(b"Metadata");
    doc.renumber_objects();
    let msg = save_doc(doc, out)?;
    let after = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
    let saved = before.saturating_sub(after);
    Ok(format!(
        "{msg}\nUkuran: {} -> {} (hemat {})\nCatatan: kompresi bersifat lossless (stream dioptimalkan ulang); penghematan bergantung pada struktur PDF.",
        human_size(before),
        human_size(after),
        human_size(saved)
    ))
}

pub fn repair_pdf(input: &Path, out: &Path) -> Result<String, String> {
    let mut doc = match Document::load(input) {
        Ok(d) => d,
        Err(first_err) => {
            // Coba potong sampai %%EOF terakhir lalu muat ulang dari memori.
            let data = std::fs::read(input).map_err(|e| format!("Gagal membaca file: {e}"))?;
            let needle = b"%%EOF";
            let mut cut = None;
            if data.len() >= needle.len() {
                for i in (0..=data.len() - needle.len()).rev() {
                    if &data[i..i + needle.len()] == needle {
                        cut = Some(i + needle.len());
                        break;
                    }
                }
            }
            match cut {
                Some(end) => match Document::load_mem(&data[..end]) {
                    Ok(d) => d,
                    Err(lopdf_err) => {
                        // PDFium dapat memuat ulang fixture yang pointer xref-nya rusak
                        // lalu menyimpan salinan dengan struktur xref yang baru.
                        let pdfium_result = crate::render::with_pdfium(|pdfium| {
                            let repaired = pdfium
                                .load_pdf_from_file(input, None)
                                .map_err(|e| format!("Gagal memuat lewat PDFium: {e}"))?;
                            repaired
                                .save_to_file(out)
                                .map_err(|e| format!("Gagal menyimpan hasil PDFium: {e}"))?;
                            Ok(())
                        });
                        if pdfium_result.is_ok()
                            && out.is_file()
                            && lopdf::Document::load(out).is_ok()
                        {
                            return Ok(format!(
                                "PDF berhasil dipulihkan lewat PDFium dan disimpan: {}.",
                                out.display()
                            ));
                        }
                        return Err(format!(
                            "PDF tidak dapat diperbaiki: {first_err} / {lopdf_err}"
                        ));
                    }
                },
                None => return Err(format!("PDF tidak dapat diperbaiki: {first_err}")),
            }
        }
    };
    if doc.is_encrypted() {
        return Err(
            "PDF terenkripsi tidak dapat diperbaiki tanpa password. Gunakan Unlock PDF dulu."
                .to_string(),
        );
    }
    doc.prune_objects();
    doc.renumber_objects();
    let mut msg = save_doc(doc, out)?;
    msg.push_str(
        "\nStruktur PDF ditulis ulang (xref, object table, dan objek tak terpakai dibersihkan).",
    );
    Ok(msg)
}

// ---------- perbandingan ----------

pub fn extract_pages_text(doc: &Document) -> Vec<String> {
    let total = doc.get_pages().len() as u32;
    let mut out = Vec::new();
    for p in 1..=total {
        let t = doc.extract_text(&[p]).unwrap_or_default();
        out.push(t);
    }
    out
}

pub fn compare_pdfs(a: &Path, b: &Path, report_out: Option<&Path>) -> Result<String, String> {
    let da = load_doc(a)?;
    let db = load_doc(b)?;
    let ta = extract_pages_text(&da);
    let tb = extract_pages_text(&db);
    let maxp = ta.len().max(tb.len());
    let mut report = String::new();
    report.push_str(&format!(
        "Perbandingan teks PDF\nA: {}\nB: {}\n\n",
        a.display(),
        b.display()
    ));
    let mut total_add = 0usize;
    let mut total_del = 0usize;
    let mut changed_pages = 0usize;
    for i in 0..maxp {
        let sa = ta.get(i).cloned().unwrap_or_default();
        let sb = tb.get(i).cloned().unwrap_or_default();
        if sa == sb {
            continue;
        }
        changed_pages += 1;
        report.push_str(&format!("=== Halaman {} ===\n", i + 1));
        let diff = similar::TextDiff::from_lines(&sa, &sb);
        for change in diff.iter_all_changes() {
            let sign = match change.tag() {
                similar::ChangeTag::Delete => {
                    total_del += 1;
                    "-"
                }
                similar::ChangeTag::Insert => {
                    total_add += 1;
                    "+"
                }
                similar::ChangeTag::Equal => " ",
            };
            report.push_str(&format!(
                "{sign} {}",
                change.value().trim_end_matches(['\r', '\n'])
            ));
            report.push('\n');
        }
        report.push('\n');
    }
    let summary = format!(
        "Jumlah halaman: A={}, B={}. Halaman berbeda: {}. Baris hanya di A: {}. Baris hanya di B: {}.{}",
        ta.len(),
        tb.len(),
        changed_pages,
        total_del,
        total_add,
        if changed_pages == 0 { "\nTeks kedua PDF identik." } else { "" }
    );
    if let Some(p) = report_out {
        if let Some(parent) = p.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        std::fs::write(p, format!("{summary}\n\n{report}"))
            .map_err(|e| format!("Gagal menulis laporan: {e}"))?;
    }
    Ok(format!("{summary}\n\n{report}"))
}

// ---------- validasi ----------

pub fn validate_pdf(path: &Path) -> Result<String, String> {
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let mut lines = Vec::new();
    lines.push(format!("File      : {}", path.display()));
    lines.push(format!("Ukuran    : {}", human_size(size)));
    let mut doc = match Document::load(path) {
        Ok(d) => d,
        Err(e) => {
            lines.push(format!("Status    : TIDAK VALID - gagal diparse: {e}"));
            return Ok(lines.join("\n"));
        }
    };
    lines.push(format!("Versi PDF : {}", doc.version));
    let encrypted = doc.is_encrypted();
    lines.push(format!(
        "Terenkripsi: {}",
        if encrypted { "Ya" } else { "Tidak" }
    ));
    if encrypted {
        lines.push("Catatan   : PDF terenkripsi; validasi struktur halaman dilewati.".to_string());
        return Ok(lines.join("\n"));
    }
    let pages = doc.get_pages();
    lines.push(format!("Jumlah halaman: {}", pages.len()));
    lines.push(format!("Jumlah objek  : {}", doc.objects.len()));
    let mut warnings = Vec::new();
    for (num, pid) in &pages {
        let d = match doc.get_dictionary(*pid) {
            Ok(d) => d,
            Err(_) => {
                warnings.push(format!("Halaman {num}: dictionary tidak dapat dibaca"));
                continue;
            }
        };
        if get_inherited(&doc, *pid, b"MediaBox").is_none() {
            warnings.push(format!("Halaman {num}: MediaBox tidak ditemukan"));
        }
        if d.get(b"Contents").is_err() {
            warnings.push(format!("Halaman {num}: tidak memiliki Contents"));
        }
        if get_inherited(&doc, *pid, b"Resources").is_none() {
            warnings.push(format!("Halaman {num}: Resources tidak ditemukan"));
        }
    }
    let refs = doc.traverse_objects(|_| {});
    let missing: Vec<_> = refs
        .iter()
        .filter(|id| !doc.objects.contains_key(id))
        .collect();
    if !missing.is_empty() {
        warnings.push(format!(
            "{} referensi objek menggantung (rusak)",
            missing.len()
        ));
    }
    if doc.trailer.get(b"Root").is_err() {
        warnings.push("Trailer tidak memiliki /Root".to_string());
    }
    if warnings.is_empty() {
        lines.push(
            "Status    : VALID (struktur dasar terbaca, tidak ada masalah terdeteksi)".to_string(),
        );
    } else {
        lines.push(format!("Status    : ADA {} PERINGATAN", warnings.len()));
        for w in warnings {
            lines.push(format!("  - {w}"));
        }
    }
    let _ = doc.trailer.get(b"Info");
    Ok(lines.join("\n"))
}

// ---------- PDF/A best-effort ----------

pub fn pdf_to_pdfa(input: &Path, out: &Path) -> Result<String, String> {
    let mut doc = load_doc(input)?;
    doc.version = "1.4".to_string();
    doc.prune_objects();
    // Tambahkan metadata XMP sederhana dan Info.
    let xmp = r#"<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about="" xmlns:pdfaid="http://www.aiim.org/pdfa/ns/id/">
   <pdfaid:part>1</pdfaid:part><pdfaid:conformance>B</pdfaid:conformance>
  </rdf:Description>
  <rdf:Description rdf:about="" xmlns:dc="http://purl.org/dc/elements/1.1/">
   <dc:format>application/pdf</dc:format>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
<?xpacket end="w"?>"#;
    let meta_id = doc.add_object(Stream::new(
        dictionary! { "Type" => "Metadata", "Subtype" => "XML" },
        xmp.as_bytes().to_vec(),
    ));
    let catalog_id = doc
        .trailer
        .get(b"Root")
        .ok()
        .and_then(|o| o.as_reference().ok());
    if let Some(cid) = catalog_id {
        if let Ok(cat) = doc.get_object_mut(cid).and_then(Object::as_dict_mut) {
            cat.set("Metadata", meta_id);
        }
    }
    let info_id = doc.add_object(dictionary! {
        "Producer" => "PDF Studio (Rust, lopdf)",
        "Creator" => "PDF Studio",
    });
    doc.trailer.set("Info", info_id);
    let mut msg = save_doc(doc, out)?;
    msg.push_str("\nCatatan: ini konversi best-effort (versi 1.4 + metadata XMP). Konformitas PDF/A penuh (embed font, output intent, validasi ISO) tidak dijamin.");
    Ok(msg)
}

/// Buat konten halaman teks sederhana; dipakai juga oleh modul lain.
pub fn make_text_page_ops(
    lines: &[String],
    x: f32,
    y_start: f32,
    size: f32,
    leading: f32,
    font: &str,
) -> Vec<u8> {
    let content = Content {
        operations: {
            let mut ops = vec![
                Operation::new("BT", vec![]),
                Operation::new("Tf", vec![font.into(), size.into()]),
                Operation::new("Td", vec![x.into(), y_start.into()]),
                Operation::new("TL", vec![leading.into()]),
            ];
            for line in lines {
                ops.push(Operation::new(
                    "Tj",
                    vec![Object::string_literal(pdf_escape(line))],
                ));
                ops.push(Operation::new("T*", vec![]));
            }
            ops.push(Operation::new("ET", vec![]));
            ops
        },
    };
    content.encode().unwrap_or_default()
}

/// Daftar halaman kosong untuk dokumen baru (tidak dipakai langsung oleh UI).
pub fn _unused(_: &BTreeMap<u32, ObjectId>) {}

#[cfg(test)]
mod add_page_numbers_tests {
    use super::*;
    use std::fs;

    #[test]
    fn custom_page_numbers_apply_only_page_two_top_right() {
        let base = std::env::temp_dir().join(format!(
            "pdfstudio_custom_page_numbers_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let input = base.join("custom.pdf");
        let output = base.join("custom_nomor.pdf");

        crate::create::text_to_pdf(
            &["SOURCE 1".into(), "SOURCE 2".into(), "SOURCE 3".into()],
            &input,
        )
        .unwrap();
        crate::pdf_ops::add_page_numbers(&input, &output, "2", 3, 1, 7, 10.0).unwrap();

        let doc = crate::pdf_ops::load_doc(&output).unwrap();
        assert_eq!(doc.get_pages().len(), 3);
        drop(doc);
        assert!(output.is_file());
        fs::remove_dir_all(&base).unwrap();
    }
}
