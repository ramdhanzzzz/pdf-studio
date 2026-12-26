// Konversi: Office/HTML -> PDF, PDF -> Word/Excel/PowerPoint.
use crate::create::text_to_pdf;
use crate::pdf_ops::{extract_pages_text, human_size, load_doc};
use std::fs::File;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use xml::reader::{EventReader, XmlEvent};

pub fn xml_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            c if (c as u32) < 0x20 && c != '\n' && c != '\r' && c != '\t' => {}
            c => o.push(c),
        }
    }
    o
}

pub fn decode_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let after = &rest[i..];
        if let Some(semi) = after.find(';') {
            let ent = &after[1..semi];
            let decoded: Option<String> = match ent {
                "amp" => Some("&".into()),
                "lt" => Some("<".into()),
                "gt" => Some(">".into()),
                "quot" => Some("\"".into()),
                "apos" => Some("'".into()),
                "nbsp" => Some(" ".into()),
                _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                    u32::from_str_radix(&ent[2..], 16)
                        .ok()
                        .and_then(char::from_u32)
                        .map(|c| c.to_string())
                }
                _ if ent.starts_with('#') => ent[1..]
                    .parse::<u32>()
                    .ok()
                    .and_then(char::from_u32)
                    .map(|c| c.to_string()),
                _ => None,
            };
            if let Some(d) = decoded {
                out.push_str(&d);
                rest = &after[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = &after[1..];
    }
    out.push_str(rest);
    out
}

fn strip_tags_raw(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

fn clean_lines(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut blank = 0;
    for line in text.replace('\r', "").split('\n') {
        let l = line.trim_end();
        if l.trim().is_empty() {
            blank += 1;
            if blank <= 1 {
                out.push(String::new());
            }
        } else {
            blank = 0;
            out.push(l.to_string());
        }
    }
    out.join("\n").trim().to_string()
}

// ---------- deteksi aplikasi eksternal ----------

pub fn find_soffice() -> Option<PathBuf> {
    for p in [
        r"C:\Program Files\LibreOffice\program\soffice.exe",
        r"C:\Program Files (x86)\LibreOffice\program\soffice.exe",
    ] {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return Some(pb);
        }
    }
    let out = Command::new("where").arg("soffice").output().ok()?;
    if out.status.success() {
        let s = String::from_utf8_lossy(&out.stdout);
        let first = s.lines().next()?.trim();
        if !first.is_empty() {
            return Some(PathBuf::from(first));
        }
    }
    None
}

pub fn find_browser() -> Option<PathBuf> {
    let mut paths: Vec<PathBuf> = Vec::new();
    if let Ok(pf) = std::env::var("ProgramFiles(x86)") {
        paths.push(PathBuf::from(&pf).join(r"Microsoft\Edge\Application\msedge.exe"));
        paths.push(PathBuf::from(&pf).join(r"Google\Chrome\Application\chrome.exe"));
    }
    if let Ok(pf) = std::env::var("ProgramFiles") {
        paths.push(PathBuf::from(&pf).join(r"Microsoft\Edge\Application\msedge.exe"));
        paths.push(PathBuf::from(&pf).join(r"Google\Chrome\Application\chrome.exe"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        paths.push(PathBuf::from(&local).join(r"Google\Chrome\Application\chrome.exe"));
    }
    paths.into_iter().find(|p| p.exists())
}

fn path_to_file_url(input: &Path) -> String {
    let abs = if input.is_absolute() {
        input.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(input)
    };
    let s = abs.to_string_lossy().replace('\\', "/");
    let s = s.trim_start_matches("//?/");
    let mut enc = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' | b':' => {
                enc.push(b as char)
            }
            _ => enc.push_str(&format!("%{b:02X}")),
        }
    }
    format!("file:///{}", enc.trim_start_matches('/'))
}

// ---------- arsip zip ----------

fn read_zip_entry(path: &Path, name: &str) -> Result<String, String> {
    let file = File::open(path).map_err(|e| format!("Gagal membuka '{}': {e}", path.display()))?;
    let mut zip =
        zip::ZipArchive::new(file).map_err(|e| format!("Bukan file Office yang valid: {e}"))?;
    let mut entry = zip
        .by_name(name)
        .map_err(|e| format!("Bagian '{name}' tidak ditemukan: {e}"))?;
    let mut s = String::new();
    entry
        .read_to_string(&mut s)
        .map_err(|e| format!("Gagal membaca '{name}': {e}"))?;
    Ok(s)
}

fn zip_entry_names(path: &Path) -> Result<Vec<String>, String> {
    let file = File::open(path).map_err(|e| format!("Gagal membuka '{}': {e}", path.display()))?;
    let zip =
        zip::ZipArchive::new(file).map_err(|e| format!("Bukan file Office yang valid: {e}"))?;
    Ok(zip.file_names().map(|s| s.to_string()).collect())
}

fn docx_elements(
    zip: &mut zip::ZipArchive<File>,
    part: &str,
    root: &str,
    namespaces: &[&str],
    mut child: impl FnMut(&str, &[xml::attribute::OwnedAttribute]) -> Result<(), String>,
) -> Result<(), String> {
    let entry = zip.by_name(part).map_err(|e| format!("{part}: {e}"))?;
    let mut depth = 0;
    let mut root_namespace = None;
    for event in EventReader::new(entry) {
        match event.map_err(|e| format!("{part}: {e}"))? {
            XmlEvent::StartElement {
                name, attributes, ..
            } => {
                if depth == 0 && root_namespace.is_none() {
                    if name.local_name != root
                        || !name
                            .namespace
                            .as_deref()
                            .is_some_and(|ns| namespaces.contains(&ns))
                    {
                        return Err(format!("Elemen utama {part} bukan {root} yang valid."));
                    }
                    root_namespace = name.namespace;
                } else if depth == 0 {
                    return Err(format!("{part} memiliki lebih dari satu elemen utama."));
                } else if depth == 1 && name.namespace == root_namespace {
                    child(&name.local_name, &attributes)?;
                }
                depth += 1;
            }
            XmlEvent::EndElement { .. } => depth -= 1,
            _ => {}
        }
    }
    if root_namespace.is_none() {
        return Err(format!("{part} kosong."));
    }
    Ok(())
}

fn docx_attr<'a>(attrs: &'a [xml::attribute::OwnedAttribute], key: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|a| a.name.namespace.is_none() && a.name.local_name == key)
        .map(|a| a.value.as_str())
}

fn validate_docx(input: &Path) -> Result<String, String> {
    const OFFICE_DOCUMENT_REL: &[&str] = &[
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument",
        "http://purl.oclc.org/ooxml/officeDocument/relationships/officeDocument",
    ];
    let mut file = File::open(input).map_err(|e| e.to_string())?;
    let mut signature = [0; 4];
    file.read_exact(&mut signature).map_err(|e| e.to_string())?;
    if &signature != b"PK\x03\x04" {
        return Err("Signature ZIP tidak ditemukan.".into());
    }
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("Arsip ZIP rusak: {e}"))?;
    let mut main = None;
    docx_elements(
        &mut zip,
        "_rels/.rels",
        "Relationships",
        &["http://schemas.openxmlformats.org/package/2006/relationships"],
        |name, attrs| {
            if name == "Relationship"
                && docx_attr(attrs, "Type").is_some_and(|kind| OFFICE_DOCUMENT_REL.contains(&kind))
            {
                let target = docx_attr(attrs, "Target").unwrap_or_default();
                let target = target.strip_prefix('/').unwrap_or(target);
                if main.is_some()
                    || docx_attr(attrs, "TargetMode").is_some_and(|mode| mode != "Internal")
                    || target.contains(['\\', ':', '?', '#'])
                    || target
                        .split('/')
                        .any(|piece| matches!(piece, "" | "." | ".."))
                {
                    return Err("Relasi dokumen utama tidak valid.".into());
                }
                main = Some(target.to_owned());
            }
            Ok(())
        },
    )?;
    let main = main.ok_or("Relasi dokumen utama tidak ditemukan.")?;
    let part_name = format!("/{main}");
    let mut content_type = None;
    let mut default_type = None;
    let extension = main.rsplit_once('.').map(|(_, ext)| ext);
    docx_elements(
        &mut zip,
        "[Content_Types].xml",
        "Types",
        &["http://schemas.openxmlformats.org/package/2006/content-types"],
        |name, attrs| {
            if name == "Override" && docx_attr(attrs, "PartName") == Some(&part_name) {
                content_type = docx_attr(attrs, "ContentType").map(str::to_owned);
            } else if name == "Default"
                && extension.is_some()
                && docx_attr(attrs, "Extension") == extension
            {
                default_type = docx_attr(attrs, "ContentType").map(str::to_owned);
            }
            Ok(())
        },
    )?;
    if content_type.or(default_type).as_deref()
        != Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml")
    {
        return Err("Jenis konten dokumen utama bukan Word DOCX.".into());
    }
    let mut body = false;
    docx_elements(
        &mut zip,
        &main,
        "document",
        &[
            "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
            "http://purl.oclc.org/ooxml/wordprocessingml/main",
        ],
        |name, _| {
            if name == "body" && std::mem::replace(&mut body, true) {
                return Err("Dokumen utama memiliki lebih dari satu body.".into());
            }
            Ok(())
        },
    )?;
    if !body {
        return Err("Elemen body tidak ditemukan pada dokumen utama.".into());
    }
    Ok(main)
}

fn write_zip(out: &Path, files: &[(String, String)]) -> Result<(), String> {
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Gagal membuat folder: {e}"))?;
        }
    }
    let file = File::create(out).map_err(|e| format!("Gagal membuat '{}': {e}", out.display()))?;
    let mut zw = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, content) in files {
        zw.start_file(name.clone(), opts)
            .map_err(|e| format!("Gagal menulis zip: {e}"))?;
        zw.write_all(content.as_bytes())
            .map_err(|e| format!("Gagal menulis zip: {e}"))?;
    }
    zw.finish()
        .map_err(|e| format!("Gagal menyelesaikan zip: {e}"))?;
    Ok(())
}

// ---------- ekstraksi teks Office ----------

fn extract_tag_texts(xml: &str, tag: &str) -> Vec<String> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find(&open) {
        let after = &rest[i + open.len()..];
        let Some(gt) = after.find('>') else { break };
        if after[..gt].ends_with('/') {
            rest = &after[gt + 1..];
            continue;
        }
        let content_start = &after[gt + 1..];
        let Some(end) = content_start.find(&close) else {
            break;
        };
        out.push(decode_entities(&strip_tags_raw(&content_start[..end])));
        rest = &content_start[end + close.len()..];
    }
    out
}

fn docx_to_text(input: &Path, main_part: &str) -> Result<String, String> {
    let xml = read_zip_entry(input, main_part)?;
    let with_breaks = xml
        .replace("</w:p>", "\n")
        .replace("</w:tr>", "\n")
        .replace("<w:tab/>", "\t")
        .replace("<w:br/>", "\n")
        .replace("<w:br />", "\n");
    let text = decode_entities(&strip_tags_raw(&with_breaks));
    Ok(clean_lines(&text))
}

fn pptx_to_slide_texts(input: &Path) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = zip_entry_names(input)?
        .into_iter()
        .filter(|n| {
            n.starts_with("ppt/slides/slide") && n.ends_with(".xml") && !n.contains("_rels")
        })
        .collect();
    names.sort_by_key(|n| {
        n.trim_start_matches("ppt/slides/slide")
            .trim_end_matches(".xml")
            .parse::<u32>()
            .unwrap_or(0)
    });
    if names.is_empty() {
        return Err("Tidak ada slide ditemukan di file PowerPoint.".to_string());
    }
    let mut slides = Vec::new();
    for n in names {
        let xml = read_zip_entry(input, &n)?;
        let texts = extract_tag_texts(&xml, "a:t");
        let page = texts
            .into_iter()
            .map(|t| t.replace('\n', " "))
            .collect::<Vec<_>>()
            .join("\n");
        slides.push(clean_lines(&page));
    }
    Ok(slides)
}

fn xlsx_to_text(input: &Path) -> Result<String, String> {
    let shared: Vec<String> = read_zip_entry(input, "xl/sharedStrings.xml")
        .map(|xml| extract_tag_texts(&xml, "t"))
        .unwrap_or_default();
    let names = zip_entry_names(input)?;
    let sheet = names
        .iter()
        .find(|n| n.starts_with("xl/worksheets/sheet") && n.ends_with(".xml"))
        .cloned()
        .ok_or_else(|| "Worksheet tidak ditemukan di file Excel.".to_string())?;
    let xml = read_zip_entry(input, &sheet)?;
    let mut lines = Vec::new();
    let mut rest = xml.as_str();
    while let Some(i) = rest.find("<row") {
        let after = &rest[i..];
        let Some(gt) = after.find('>') else { break };
        if after[..gt].ends_with('/') {
            rest = &after[gt + 1..];
            continue;
        }
        let row_start = &after[gt + 1..];
        let Some(end) = row_start.find("</row>") else {
            break;
        };
        let row_xml = &row_start[..end];
        rest = &row_start[end + 6..];
        let mut cells = Vec::new();
        let mut r2 = row_xml;
        while let Some(ci) = r2.find("<c") {
            let cafter = &r2[ci..];
            let Some(cgt) = cafter.find('>') else { break };
            let attrs = &cafter[..cgt];
            if attrs.ends_with('/') {
                r2 = &cafter[cgt + 1..];
                continue;
            }
            let cbody = &cafter[cgt + 1..];
            let Some(cend) = cbody.find("</c>") else {
                break;
            };
            let cell_xml = &cbody[..cend];
            r2 = &cbody[cend + 4..];
            let val = if attrs.contains("t=\"s\"") {
                extract_tag_texts(cell_xml, "v")
                    .first()
                    .and_then(|v| v.trim().parse::<usize>().ok())
                    .and_then(|idx| shared.get(idx).cloned())
                    .unwrap_or_default()
            } else if attrs.contains("t=\"inlineStr\"") {
                extract_tag_texts(cell_xml, "t").join(" ")
            } else {
                extract_tag_texts(cell_xml, "v").join(" ")
            };
            cells.push(val);
        }
        let line = cells.join("\t").trim_end().to_string();
        lines.push(line);
    }
    if lines.is_empty() {
        return Ok(clean_lines(&shared.join("\n")));
    }
    Ok(clean_lines(&lines.join("\n")))
}

fn html_to_text(input: &Path) -> Result<String, String> {
    let bytes = std::fs::read(input).map_err(|e| format!("Gagal membaca HTML: {e}"))?;
    let html = String::from_utf8_lossy(&bytes);
    let lower = html.to_ascii_lowercase();
    // Buang script/style secara kasar
    let mut cleaned = String::new();
    let mut i = 0usize;
    while i < html.len() {
        let rest_lower = &lower[i..];
        if rest_lower.starts_with("<script") || rest_lower.starts_with("<style") {
            let is_script = rest_lower.starts_with("<script");
            let close = if is_script { "</script>" } else { "</style>" };
            if let Some(end) = lower[i..].find(close) {
                i += end + close.len();
                continue;
            } else {
                break;
            }
        }
        let ch = html[i..].chars().next().unwrap();
        cleaned.push(ch);
        i += ch.len_utf8();
    }
    let with_breaks = cleaned
        .replace("</p>", "\n")
        .replace("</div>", "\n")
        .replace("</h1>", "\n")
        .replace("</h2>", "\n")
        .replace("</h3>", "\n")
        .replace("</li>", "\n")
        .replace("</tr>", "\n")
        .replace("<br>", "\n")
        .replace("<br/>", "\n")
        .replace("<br />", "\n");
    let text = decode_entities(&strip_tags_raw(&with_breaks));
    Ok(clean_lines(&text))
}

#[cfg(test)]
mod html_tests {
    use super::*;

    #[test]
    fn html_fallback_reports_source_read_error() {
        let input =
            std::env::temp_dir().join(format!("pdfstudio_missing_html_{}", std::process::id()));
        let result = html_to_text(&input);
        assert!(result.unwrap_err().starts_with("Gagal membaca HTML:"));
    }
}

// ---------- Office / HTML -> PDF ----------

pub fn office_to_pdf(input: &Path, out: &Path) -> Result<String, String> {
    let ext = input
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if crate::cleanup::is_shutting_down() {
        return Err("Dibatalkan karena aplikasi ditutup.".into());
    }
    let docx_main = (ext == "docx")
        .then(|| {
            validate_docx(input)
                .map_err(|e| format!("File DOCX tidak valid atau tidak dapat dibaca: {e}"))
        })
        .transpose()?;
    let out_parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let _ = std::fs::create_dir_all(out_parent);

    if let Some(soffice) = find_soffice() {
        let work_dir = std::env::temp_dir().join(format!("pdfstudio_lo_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&work_dir);
        let _ = std::fs::create_dir_all(&work_dir);
        crate::cleanup::register(&work_dir);
        // Temp internal LibreOffice (pola lu*.tmp) diarahkan ke folder kerja
        // agar tidak tertinggal di TEMP bila proses dihentikan saat aktif.
        let lo_tmp = work_dir.join("tmp");
        let _ = std::fs::create_dir_all(&lo_tmp);
        let res = Command::new(&soffice)
            .env("TMP", &lo_tmp)
            .env("TEMP", &lo_tmp)
            .arg("--headless")
            .arg("--norestore")
            .arg(format!(
                "-env:UserInstallation={}",
                path_to_file_url(&work_dir.join("profile"))
            ))
            .arg("--convert-to")
            .arg("pdf")
            .arg("--outdir")
            .arg(&work_dir)
            .arg(input)
            .output();
        if crate::cleanup::is_shutting_down() {
            return Err("Dibatalkan karena aplikasi ditutup.".into());
        }
        if let Ok(o) = res {
            let produced = work_dir.join(format!(
                "{}.pdf",
                input
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("dokumen")
            ));
            if o.status.success() && produced.exists() {
                std::fs::copy(&produced, out).map_err(|e| format!("Gagal menyalin hasil: {e}"))?;
                let _ = std::fs::remove_dir_all(&work_dir);
                if !work_dir.exists() {
                    crate::cleanup::unregister(&work_dir);
                }
                let size = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
                return Ok(format!(
                    "Berhasil (LibreOffice): {} ({})",
                    out.display(),
                    human_size(size)
                ));
            }
        }
        let _ = std::fs::remove_dir_all(&work_dir);
        if !work_dir.exists() {
            crate::cleanup::unregister(&work_dir);
        }
    }

    // Fallback tanpa LibreOffice: ekstraksi teks ke PDF sederhana
    let pages: Vec<String> = match ext.as_str() {
        "pptx" => pptx_to_slide_texts(input)?,
        "xlsx" => vec![xlsx_to_text(input)?],
        "doc" | "ppt" | "xls" => {
            return Err(
                "LibreOffice tidak terpasang dan format Office lama (.doc/.ppt/.xls) tidak bisa dibaca tanpa itu.\nSimpan ulang file sebagai .docx/.pptx/.xlsx atau install LibreOffice.".to_string(),
            )
        }
        _ => match docx_main {
            Some(part) => vec![docx_to_text(input, &part)?],
            None => return Err(format!("Format '.{ext}' tidak didukung untuk konversi ini.")),
        },
    };
    let mut msg = text_to_pdf(&pages, out)?;
    msg.push_str("\nCatatan: LibreOffice tidak terdeteksi, jadi konversi memakai ekstraksi teks (tata letak, gambar, tabel, dan format tidak dipertahankan).");
    Ok(msg)
}

pub fn html_to_pdf(input: &Path, out: &Path) -> Result<String, String> {
    if let Some(browser) = find_browser() {
        let profile =
            std::env::temp_dir().join(format!("pdfstudio_browser_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&profile);
        crate::cleanup::register(&profile);
        if let Some(parent) = out.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        let _ = std::fs::remove_file(out);
        let res = Command::new(&browser)
            .arg("--headless=new")
            .arg("--disable-gpu")
            .arg("--no-first-run")
            .arg("--no-default-browser-check")
            .arg("--no-pdf-header-footer")
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg(format!("--print-to-pdf={}", out.display()))
            .arg(path_to_file_url(input))
            .output();
        if crate::cleanup::is_shutting_down() {
            return Err("Dibatalkan karena aplikasi ditutup.".into());
        }
        let ok = res.map(|o| o.status.success()).unwrap_or(false);
        if ok && out.exists() {
            let _ = std::fs::remove_dir_all(&profile);
            if !profile.exists() {
                crate::cleanup::unregister(&profile);
            }
            let size = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
            let bname = browser
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("browser");
            return Ok(format!(
                "Berhasil (render {bname}): {} ({})",
                out.display(),
                human_size(size)
            ));
        }
        let _ = std::fs::remove_dir_all(&profile);
        if !profile.exists() {
            crate::cleanup::unregister(&profile);
        }
    }
    let text = html_to_text(input)?;
    let mut msg = text_to_pdf(&[text], out)?;
    msg.push_str("\nCatatan: browser headless gagal/tidak ditemukan, jadi HTML diubah menjadi teks biasa (CSS/gambar tidak dipertahankan).");
    Ok(msg)
}

/// Ghostscript pdfwrite performs the font, color, and metadata conversion.
pub fn pdf_to_pdfa(input: &Path, out: &Path) -> Result<String, String> {
    let pages = load_doc(input)?.get_pages().len();
    if pages == 0 {
        return Err("PDF tidak memiliki halaman.".into());
    }
    let ghostscript = std::env::var_os("PDF_STUDIO_GHOSTSCRIPT")
        .filter(|path| !path.is_empty())
        .ok_or("PDF/A-1b memerlukan Ghostscript. Atur PDF_STUDIO_GHOSTSCRIPT ke gswin64c.exe (lihat README).")?;
    let ghostscript = std::fs::canonicalize(ghostscript)
        .map_err(|e| format!("Ghostscript tidak ditemukan: {e}"))?;
    let profile = ghostscript
        .parent()
        .and_then(Path::parent)
        .ok_or("Folder Ghostscript tidak valid.")?
        .join("iccprofiles")
        .join("srgb.icc");

    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = loop {
        let path = std::env::temp_dir().join(format!(
            "pdfstudio_pdfa_{}_{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match std::fs::create_dir(&path) {
            Ok(()) => break path,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("Gagal membuat folder kerja PDF/A: {e}")),
        }
    };
    crate::cleanup::register(&dir);
    let result = (|| {
        std::fs::copy(input, dir.join("input.pdf"))
            .map_err(|e| format!("Gagal menyiapkan sumber PDF/A: {e}"))?;
        std::fs::copy(profile, dir.join("srgb.icc"))
            .map_err(|e| format!("Profil ICC sRGB Ghostscript tidak dapat dibaca: {e}"))?;
        std::fs::write(
            dir.join("intent.ps"),
            b"%!\n\
            [/_objdef {icc} /type /stream /OBJ pdfmark\n\
            [{icc} << /N 3 >> /PUT pdfmark\n\
            [{icc} (srgb.icc) (r) file /PUT pdfmark\n\
            [{Catalog} << /OutputIntents [ << /Type /OutputIntent /S /GTS_PDFA1\n\
                /DestOutputProfile {icc} /OutputConditionIdentifier (sRGB) >> ] >> /PUT pdfmark\n",
        )
        .map_err(|e| format!("Gagal menyiapkan output intent: {e}"))?;
        let run = Command::new(ghostscript)
            .current_dir(&dir)
            .env_remove("GS_OPTIONS")
            .args([
                "-dSAFER",
                "-dBATCH",
                "-dNOPAUSE",
                "-dPDFSTOPONERROR",
                "-sDEVICE=pdfwrite",
                "-dPDFA=1",
                "-dPDFACompatibilityPolicy=2",
                "-sColorConversionStrategy=RGB",
                "-dEmbedAllFonts=true",
                "--permit-file-read=srgb.icc",
                "-sOutputFile=converted.pdf",
                "intent.ps",
                "input.pdf",
            ])
            .output()
            .map_err(|e| format!("Ghostscript gagal dijalankan: {e}"))?;
        if !run.status.success() {
            return Err(format!(
                "Ghostscript gagal membuat PDF/A-1b ({}): {} {}",
                run.status,
                String::from_utf8_lossy(&run.stderr).trim(),
                String::from_utf8_lossy(&run.stdout).trim()
            ));
        }
        let converted = dir.join("converted.pdf");
        let doc = load_doc(&converted)?;
        if doc.get_pages().len() != pages {
            return Err("Jumlah halaman hasil PDF/A berbeda dari sumber.".into());
        }
        let catalog = doc.catalog().map_err(|e| e.to_string())?;
        if !catalog.has(b"OutputIntents") || !catalog.has(b"Metadata") {
            return Err(
                "Output intent atau metadata PDF/A tidak ditemukan; hasil tidak disimpan.".into(),
            );
        }
        if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(|e| format!("Gagal membuat folder: {e}"))?;
        }
        let size =
            std::fs::copy(converted, out).map_err(|e| format!("Gagal menyimpan hasil: {e}"))?;
        Ok(format!(
            "Berhasil (Ghostscript, profil PDF/A-1b): {} ({}).\nKonformitas dokumen ini belum diverifikasi oleh validator independen.",
            out.display(), human_size(size)
        ))
    })();
    let _ = std::fs::remove_dir_all(&dir);
    if !dir.exists() {
        crate::cleanup::unregister(&dir);
    }
    result
}

// ---------- PDF -> Word ----------

pub fn pdf_to_docx(input: &Path, out: &Path) -> Result<String, String> {
    let doc = load_doc(input)?;
    let pages = extract_pages_text(&doc);
    let mut body = String::new();
    let mut nonempty = 0usize;
    for (i, page) in pages.iter().enumerate() {
        if i > 0 {
            body.push_str(r#"<w:p><w:r><w:br w:type="page"/></w:r></w:p>"#);
        }
        let mut had = false;
        for line in page.replace('\r', "").split('\n') {
            if !line.trim().is_empty() {
                had = true;
                nonempty += 1;
            }
            body.push_str(&format!(
                r#"<w:p><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
                xml_escape(line)
            ));
        }
        if !had {
            body.push_str("<w:p/>");
        }
    }
    let document_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{}<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440"/></w:sectPr></w:body></w:document>"#,
        body
    );
    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;
    let rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
    write_zip(
        out,
        &[
            ("[Content_Types].xml".to_string(), content_types.to_string()),
            ("_rels/.rels".to_string(), rels.to_string()),
            ("word/document.xml".to_string(), document_xml),
        ],
    )?;
    let size = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
    Ok(format!(
        "Berhasil: {} ({}).\n{} halaman teks ({} baris) diekspor ke Word. Hanya teks yang diekspor; gambar/tata letak asli tidak dipertahankan.",
        out.display(),
        human_size(size),
        pages.len(),
        nonempty
    ))
}

// ---------- PDF -> Excel ----------

pub fn pdf_to_xlsx(input: &Path, out: &Path) -> Result<String, String> {
    let doc = load_doc(input)?;
    let pages = extract_pages_text(&doc);
    let mut sheet_rows = String::new();
    let mut row_num = 0usize;
    for (pi, page) in pages.iter().enumerate() {
        row_num += 1;
        sheet_rows.push_str(&format!(
            r#"<row r="{row_num}"><c r="A{row_num}" t="inlineStr"><is><t xml:space="preserve">=== Halaman {} ===</t></is></c></row>"#,
            pi + 1
        ));
        for line in page.replace('\r', "").split('\n') {
            row_num += 1;
            sheet_rows.push_str(&format!(
                r#"<row r="{row_num}"><c r="A{row_num}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c></row>"#,
                xml_escape(line)
            ));
        }
    }
    if row_num == 0 {
        row_num = 1;
        sheet_rows.push_str(r#"<row r="1"><c r="A1" t="inlineStr"><is><t></t></is></c></row>"#);
    }
    let sheet_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><cols><col min="1" max="1" width="100" customWidth="1"/></cols><sheetData>{sheet_rows}</sheetData></worksheet>"#
    );
    let workbook = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Teks PDF" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
    let wb_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#;
    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#;
    let rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
    write_zip(
        out,
        &[
            ("[Content_Types].xml".to_string(), content_types.to_string()),
            ("_rels/.rels".to_string(), rels.to_string()),
            ("xl/workbook.xml".to_string(), workbook.to_string()),
            (
                "xl/_rels/workbook.xml.rels".to_string(),
                wb_rels.to_string(),
            ),
            ("xl/worksheets/sheet1.xml".to_string(), sheet_xml),
        ],
    )?;
    let size = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
    Ok(format!(
        "Berhasil: {} ({}).\nTeks {} halaman diekspor ke Excel ({} baris, kolom A). Hanya teks yang diekspor.",
        out.display(),
        human_size(size),
        pages.len(),
        row_num
    ))
}

// ---------- PDF -> PowerPoint ----------

const PPT_NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;

fn ppt_sp_tree(shape: &str) -> String {
    format!(
        r#"<p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>{shape}</p:spTree>"#
    )
}

fn ppt_slide_xml(lines: &[String]) -> String {
    let mut paras = String::new();
    for line in lines {
        paras.push_str(&format!(
            r#"<a:p><a:r><a:rPr lang="id-ID" sz="1600" dirty="0"/><a:t>{}</a:t></a:r></a:p>"#,
            xml_escape(line)
        ));
    }
    if paras.is_empty() {
        paras.push_str(r#"<a:p><a:r><a:rPr lang="id-ID" sz="1600"/><a:t></a:t></a:r></a:p>"#);
    }
    let shape = format!(
        r#"<p:sp><p:nvSpPr><p:cNvPr id="2" name="Teks PDF"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="457200" y="457200"/><a:ext cx="8229600" cy="5943600"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/></p:spPr><p:txBody><a:bodyPr wrap="square"><a:normAutofit/></a:bodyPr><a:lstStyle/>{paras}</p:txBody></p:sp>"#
    );
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sld {PPT_NS}><p:cSld>{}</p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>"#,
        ppt_sp_tree(&shape)
    )
}

fn ppt_theme_xml() -> String {
    let solid = r#"<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>"#;
    let ln = r#"<a:ln w="9525"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln>"#;
    let eff = r#"<a:effectStyle><a:effectLst/></a:effectStyle>"#;
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Office Theme"><a:themeElements><a:clrScheme name="Office"><a:dk1><a:sysClr val="windowText" lastClr="000000"/></a:dk1><a:lt1><a:sysClr val="window" lastClr="FFFFFF"/></a:lt1><a:dk2><a:srgbClr val="44546A"/></a:dk2><a:lt2><a:srgbClr val="E7E6E6"/></a:lt2><a:accent1><a:srgbClr val="4472C4"/></a:accent1><a:accent2><a:srgbClr val="ED7D31"/></a:accent2><a:accent3><a:srgbClr val="A5A5A5"/></a:accent3><a:accent4><a:srgbClr val="FFC000"/></a:accent4><a:accent5><a:srgbClr val="5B9BD5"/></a:accent5><a:accent6><a:srgbClr val="70AD47"/></a:accent6><a:hlink><a:srgbClr val="0563C1"/></a:hlink><a:folHlink><a:srgbClr val="954F72"/></a:folHlink></a:clrScheme><a:fontScheme name="Office"><a:majorFont><a:latin typeface="Calibri Light"/><a:ea typeface=""/><a:cs typeface=""/></a:majorFont><a:minorFont><a:latin typeface="Calibri"/><a:ea typeface=""/><a:cs typeface=""/></a:minorFont></a:fontScheme><a:fmtScheme name="Office"><a:fillStyleLst>{solid}{solid}{solid}</a:fillStyleLst><a:lnStyleLst>{ln}{ln}{ln}</a:lnStyleLst><a:effectStyleLst>{eff}{eff}{eff}</a:effectStyleLst><a:bgFillStyleLst>{solid}{solid}{solid}</a:bgFillStyleLst></a:fmtScheme></a:themeElements><a:objectDefaults/><a:extraClrSchemeLst/></a:theme>"#
    )
}

pub fn pdf_to_pptx(input: &Path, out: &Path) -> Result<String, String> {
    let doc = load_doc(input)?;
    let pages = extract_pages_text(&doc);
    let mut slides: Vec<Vec<String>> = Vec::new();
    for page in &pages {
        let lines: Vec<String> = page
            .replace('\r', "")
            .split('\n')
            .map(|l| l.trim_end().to_string())
            .filter(|l| !l.is_empty())
            .take(24)
            .map(|l| {
                if l.chars().count() > 120 {
                    l.chars().take(117).collect::<String>() + "..."
                } else {
                    l
                }
            })
            .collect();
        slides.push(lines);
    }
    if slides.is_empty() {
        slides.push(vec![]);
    }
    let n = slides.len();
    let mut files: Vec<(String, String)> = Vec::new();

    let mut ct = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/><Override PartName="/ppt/slideMasters/slideMaster1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml"/><Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml"/><Override PartName="/ppt/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>"#,
    );
    for i in 1..=n {
        ct.push_str(&format!(
            r#"<Override PartName="/ppt/slides/slide{i}.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>"#
        ));
    }
    ct.push_str("</Types>");
    files.push(("[Content_Types].xml".into(), ct));
    files.push((
        "_rels/.rels".into(),
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/></Relationships>"#
            .into(),
    ));

    let mut pres_rels = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="slideMasters/slideMaster1.xml"/>"#,
    );
    let mut sld_ids = String::new();
    for i in 1..=n {
        let rid = format!("rId{}", i + 1);
        pres_rels.push_str(&format!(
            r#"<Relationship Id="{rid}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/slide{i}.xml"/>"#
        ));
        sld_ids.push_str(&format!(r#"<p:sldId id="{}" r:id="{rid}"/>"#, 255 + i));
    }
    pres_rels.push_str("</Relationships>");
    files.push(("ppt/_rels/presentation.xml.rels".into(), pres_rels));
    files.push((
        "ppt/presentation.xml".into(),
        format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:presentation {PPT_NS} saveSubsetFonts="1"><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst><p:sldIdLst>{sld_ids}</p:sldIdLst><p:sldSz cx="9144000" cy="6858000"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>"#
        ),
    ));

    files.push((
        "ppt/slideMasters/slideMaster1.xml".into(),
        format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldMaster {PPT_NS}><p:cSld><p:bg><p:bgRef idx="1001"><a:schemeClr val="bg1"/></p:bgRef></p:bg>{}</p:cSld><p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/><p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst><p:txStyles><p:titleStyle><a:lvl1pPr algn="l"><a:defRPr sz="4400"/></a:lvl1pPr></p:titleStyle><p:bodyStyle><a:lvl1pPr><a:defRPr sz="3200"/></a:lvl1pPr></p:bodyStyle><p:otherStyle><a:lvl1pPr><a:defRPr sz="1800"/></a:lvl1pPr></p:otherStyle></p:txStyles></p:sldMaster>"#,
            ppt_sp_tree("")
        ),
    ));
    files.push((
        "ppt/slideMasters/_rels/slideMaster1.xml.rels".into(),
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="../theme/theme1.xml"/></Relationships>"#
            .into(),
    ));
    files.push((
        "ppt/slideLayouts/slideLayout1.xml".into(),
        format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldLayout {PPT_NS} type="blank" preserve="1"><p:cSld name="Blank">{}</p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>"#,
            ppt_sp_tree("")
        ),
    ));
    files.push((
        "ppt/slideLayouts/_rels/slideLayout1.xml.rels".into(),
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="../slideMasters/slideMaster1.xml"/></Relationships>"#
            .into(),
    ));
    files.push(("ppt/theme/theme1.xml".into(), ppt_theme_xml()));

    for (i, lines) in slides.iter().enumerate() {
        let idx = i + 1;
        files.push((format!("ppt/slides/slide{idx}.xml"), ppt_slide_xml(lines)));
        files.push((
            format!("ppt/slides/_rels/slide{idx}.xml.rels"),
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/></Relationships>"#
                .into(),
        ));
    }

    write_zip(out, &files)?;
    let size = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
    Ok(format!(
        "Berhasil: {} ({}).\n{} halaman teks diekspor menjadi {} slide PowerPoint. Hanya teks yang diekspor (gambar/grafik tidak dipertahankan).",
        out.display(),
        human_size(size),
        pages.len(),
        n
    ))
}

// ---------- PDF -> Terjemahan (Argos Translate lokal) ----------

/// Cari executable CLI Argos Translate: env ARGOS_TRANSLATE, lokasi standar
/// pemasangan di PC ini, atau PATH.
pub fn find_argos() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("ARGOS_TRANSLATE") {
        let pb = PathBuf::from(p.trim().trim_matches('"'));
        if pb.exists() {
            return Some(pb);
        }
    }
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Ok(home) = std::env::var("USERPROFILE") {
        cands
            .push(PathBuf::from(&home).join(r"pdf-studio-tools\argos\Scripts\argos-translate.exe"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        cands.push(
            PathBuf::from(&local).join(r"Programs\argos-translate\Scripts\argos-translate.exe"),
        );
    }
    if let Some(p) = cands.into_iter().find(|p| p.exists()) {
        return Some(p);
    }
    let out = Command::new("where").arg("argos-translate").output().ok()?;
    if out.status.success() {
        let s = String::from_utf8_lossy(&out.stdout);
        let first = s.lines().next()?.trim();
        if !first.is_empty() {
            return Some(PathBuf::from(first));
        }
    }
    None
}

fn argos_lang_name(code: &str) -> &'static str {
    match code {
        "en" => "Inggris",
        "id" => "Indonesia",
        _ => "?",
    }
}

fn argos_translate_text(argos: &Path, text: &str, from: &str, to: &str) -> Result<String, String> {
    let mut cmd = Command::new(argos);
    cmd.arg("--from-lang")
        .arg(from)
        .arg("--to-lang")
        .arg(to)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("PYTHONUTF8", "1")
        .env("PYTHONIOENCODING", "utf-8")
        .env("ARGOS_DEVICE_TYPE", "cpu")
        .env("KMP_DUPLICATE_LIB_OK", "TRUE");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Gagal menjalankan Argos Translate: {e}"))?;
    let write_res = match child.stdin.take() {
        Some(mut stdin) => stdin.write_all(text.as_bytes()),
        None => Ok(()),
    };
    let output = child
        .wait_with_output()
        .map_err(|e| format!("Gagal menunggu Argos Translate: {e}"))?;
    if crate::cleanup::is_shutting_down() {
        return Err("Dibatalkan karena aplikasi ditutup.".into());
    }
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let lines: Vec<&str> = err.lines().collect();
        let tail = lines[lines.len().saturating_sub(8)..].join("\n");
        return Err(format!(
            "Argos Translate gagal ({} → {}):\n{}\nPastikan paket bahasa sudah terpasang (lihat README).",
            from, to, tail
        ));
    }
    if let Err(e) = write_res {
        return Err(format!("Gagal mengirim teks ke Argos: {e}"));
    }
    let translated = String::from_utf8_lossy(&output.stdout)
        .trim_end_matches(['\r', '\n'])
        .to_string();
    if translated.trim().is_empty() && !text.trim().is_empty() {
        return Err("Argos Translate mengembalikan teks kosong.".to_string());
    }
    Ok(translated)
}

/// Terjemahkan teks PDF secara offline memakai Argos Translate, lalu tulis
/// sebagai PDF teks baru (tata letak/gambar asli tidak dipertahankan).
pub fn translate_pdf(input: &Path, out: &Path, from: &str, to: &str) -> Result<String, String> {
    if from == to {
        return Err("Bahasa sumber dan bahasa tujuan sama. Pilih bahasa yang berbeda.".to_string());
    }
    if !matches!(from, "en" | "id") || !matches!(to, "en" | "id") {
        return Err("Bahasa yang didukung saat ini: Inggris (en) dan Indonesia (id).".to_string());
    }
    let argos = find_argos().ok_or_else(|| {
        "Argos Translate tidak ditemukan.\nPasang sesuai README (folder C:\\Users\\<nama>\\pdf-studio-tools\\argos) atau set environment variable ARGOS_TRANSLATE ke argos-translate.exe.".to_string()
    })?;
    let doc = load_doc(input)?;
    let pages = extract_pages_text(&doc);
    if pages.is_empty() {
        return Err("PDF tidak memiliki halaman.".to_string());
    }
    let nonempty = pages.iter().filter(|p| !p.trim().is_empty()).count();
    if nonempty == 0 {
        return Err(
            "PDF ini tidak berisi teks yang bisa diterjemahkan (kemungkinan hasil scan/gambar).\nJalankan OCR PDF terlebih dahulu, lalu terjemahkan PDF hasil OCR tersebut.".to_string(),
        );
    }
    let mut translated_pages: Vec<String> = Vec::with_capacity(pages.len());
    for page in &pages {
        if page.trim().is_empty() {
            translated_pages.push(String::new());
        } else {
            let t = argos_translate_text(&argos, page, from, to).map_err(|e| {
                format!(
                    "{e}\n(Halaman {} dari {})",
                    translated_pages.len() + 1,
                    pages.len()
                )
            })?;
            translated_pages.push(t);
        }
    }
    let mut msg = text_to_pdf(&translated_pages, out)?;
    msg.push_str(&format!(
        "\nDiterjemahkan {} halaman teks ({} → {}) memakai Argos Translate offline.\nCatatan: hasil berupa PDF teks baru; tata letak, gambar, dan format asli tidak dipertahankan.",
        nonempty,
        argos_lang_name(from),
        argos_lang_name(to)
    ));
    Ok(msg)
}

#[allow(dead_code)]
fn _keep_cursor_import() -> Cursor<Vec<u8>> {
    Cursor::new(Vec::new())
}
