// Tes otomatis untuk memverifikasi operasi inti tanpa GUI.
use crate::{convert, create, pdf_ops, render};
use image::{Rgb, RgbImage};
use lopdf::Document;
use std::path::{Path, PathBuf};

fn tmpdir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("pdfstudio_test_{}_{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn sample_pdf(dir: &Path, name: &str, pages: usize) -> PathBuf {
    let pages_txt: Vec<String> = (0..pages)
        .map(|i| {
            format!(
                "Halaman {} dari dokumen {}\nBaris kedua halaman {}\nHalo dunia PDF Studio",
                i + 1,
                name,
                i + 1
            )
        })
        .collect();
    let out = dir.join(name);
    create::text_to_pdf(&pages_txt, &out).unwrap();
    out
}

fn page_count(p: &Path) -> usize {
    Document::load(p).unwrap().get_pages().len()
}

#[test]
fn word_conversion_rejects_invalid_docx_before_creating_output() {
    use std::io::Write;

    let dir = tmpdir("invalid_docx");
    let input = dir.join("fixture.docx");
    let output = dir.join("output.pdf");
    for data in [b"plain text".as_slice(), b"PK\x03\x04broken archive"] {
        std::fs::write(&input, data).unwrap();
        assert!(convert::office_to_pdf(&input, &output)
            .unwrap_err()
            .contains("DOCX"));
        assert!(!output.exists());
    }

    let mut zip = zip::ZipWriter::new(std::fs::File::create(&input).unwrap());
    zip.start_file("_rels/.rels", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#).unwrap();
    zip.start_file(
        "[Content_Types].xml",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    zip.write_all(br#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#).unwrap();
    zip.finish().unwrap();
    assert!(convert::office_to_pdf(&input, &output)
        .unwrap_err()
        .contains("word/document.xml"));
    assert!(!output.exists());
}

#[test]
fn test_core_pdf_operations() {
    let dir = tmpdir("core");
    let a = sample_pdf(&dir, "a.pdf", 3);
    let b = sample_pdf(&dir, "b.pdf", 2);

    // validate
    let v = pdf_ops::validate_pdf(&a).unwrap();
    assert!(v.contains("VALID"), "validate: {v}");

    // extract
    let out = dir.join("extract.pdf");
    pdf_ops::extract_pages(&a, &out, "1,3").unwrap();
    assert_eq!(page_count(&out), 2);

    // merge
    let out = dir.join("merge.pdf");
    pdf_ops::merge_pdfs(&[a.clone(), b.clone()], &out).unwrap();
    assert_eq!(page_count(&out), 5);

    // remove
    let out = dir.join("remove.pdf");
    pdf_ops::remove_pages(&a, &out, "2").unwrap();
    assert_eq!(page_count(&out), 2);

    // organize
    let out = dir.join("organize.pdf");
    pdf_ops::organize_pdf(&a, &out, "3,1").unwrap();
    let d = Document::load(&out).unwrap();
    assert_eq!(d.get_pages().len(), 2);
    let t = d.extract_text(&[1]).unwrap();
    assert!(t.contains("Halaman 3"), "organize text: {t}");

    // split each page
    let sdir = dir.join("split_each");
    let msg = pdf_ops::split_pdf(&a, &sdir, &pdf_ops::SplitMode::EachPage).unwrap();
    assert!(msg.contains("3 file"), "{msg}");
    assert_eq!(std::fs::read_dir(&sdir).unwrap().count(), 3);
    // split ranges
    let sdir2 = dir.join("split_ranges");
    pdf_ops::split_pdf(&a, &sdir2, &pdf_ops::SplitMode::Ranges("1-2,3".into())).unwrap();
    assert_eq!(std::fs::read_dir(&sdir2).unwrap().count(), 2);
    // split every N
    let sdir3 = dir.join("split_n");
    pdf_ops::split_pdf(&a, &sdir3, &pdf_ops::SplitMode::EveryN(2)).unwrap();
    assert_eq!(std::fs::read_dir(&sdir3).unwrap().count(), 2);

    // rotate
    let out = dir.join("rotate.pdf");
    pdf_ops::rotate_pdf(&a, &out, "", 90).unwrap();
    let d = Document::load(&out).unwrap();
    let pid = *d.get_pages().get(&1).unwrap();
    let rot = d
        .get_dictionary(pid)
        .unwrap()
        .get(b"Rotate")
        .unwrap()
        .as_i64()
        .unwrap();
    assert_eq!(rot, 90);

    // page numbers
    let out = dir.join("numbers.pdf");
    pdf_ops::add_page_numbers(&a, &out, "", 2, 3, 1, 10.0).unwrap();
    let d = Document::load(&out).unwrap();
    assert_eq!(d.get_pages().len(), 3);
    let txt = d.extract_text(&[1]).unwrap_or_default();
    assert!(
        txt.contains("Halaman 1 dari 3"),
        "page number text: {txt:?}"
    );

    // watermark
    let out = dir.join("watermark.pdf");
    pdf_ops::add_watermark(&a, &out, "1-2", "RAHASIA", 54.0, 0.2, 45.0, [0.5, 0.5, 0.5]).unwrap();
    let d = Document::load(&out).unwrap();
    assert_eq!(d.get_pages().len(), 3);
    let txt = d.extract_text(&[1]).unwrap_or_default();
    assert!(txt.contains("RAHASIA"), "watermark text: {txt:?}");

    // edit: add text
    let out = dir.join("edit.pdf");
    pdf_ops::add_text(
        &a,
        &out,
        2,
        "Teks Tambahan\nBaris dua",
        72.0,
        400.0,
        14.0,
        [0.0, 0.0, 0.0],
    )
    .unwrap();
    let d = Document::load(&out).unwrap();
    let txt = d.extract_text(&[2]).unwrap_or_default();
    assert!(txt.contains("Teks Tambahan"), "edit text: {txt:?}");

    // crop
    let out = dir.join("crop.pdf");
    pdf_ops::crop_pdf(&a, &out, "1", [20.0, 30.0, 40.0, 50.0], true).unwrap();
    let d = Document::load(&out).unwrap();
    let pid = *d.get_pages().get(&1).unwrap();
    let mb = d.get_dictionary(pid).unwrap().get(b"MediaBox").unwrap();
    assert!(matches!(mb, lopdf::Object::Array(_)));

    // compress
    let out = dir.join("compress.pdf");
    let msg = pdf_ops::compress_pdf(&a, &out).unwrap();
    assert!(out.exists(), "{msg}");
    assert_eq!(page_count(&out), 3);

    // repair
    let out = dir.join("repair.pdf");
    pdf_ops::repair_pdf(&a, &out).unwrap();
    assert_eq!(page_count(&out), 3);

    if crate::render::pdfium_path().is_some() {
        let damaged = dir.join("damaged-xref.pdf");
        let mut bytes = std::fs::read(&a).unwrap();
        let start = bytes.windows(9).rposition(|w| w == b"startxref").unwrap();
        bytes.truncate(start);
        bytes.extend_from_slice(b"startxref\n0\n%%EOF\n");
        std::fs::write(&damaged, &bytes).unwrap();
        assert!(Document::load(&damaged).is_err());
        let recovered = dir.join("recovered.pdf");
        pdf_ops::repair_pdf(&damaged, &recovered).unwrap();
        let original = Document::load(&a).unwrap();
        assert_eq!(page_count(&recovered), 3);
        assert_eq!(
            pdf_ops::extract_pages_text(&Document::load(&recovered).unwrap()),
            pdf_ops::extract_pages_text(&original)
        );
        assert_eq!(std::fs::read(damaged).unwrap(), bytes);
    }

    // pdf/a
    let out = dir.join("pdfa.pdf");
    if std::env::var_os("PDF_STUDIO_GHOSTSCRIPT").is_some() {
        convert::pdf_to_pdfa(&a, &out).unwrap();
        let converted = Document::load(&out).unwrap();
        assert!(converted.catalog().unwrap().has(b"OutputIntents"));
        assert_eq!(converted.get_pages().len(), 3);
        render::with_pdfium(|pdfium| {
            let original = pdfium.load_pdf_from_file(&a, None).unwrap();
            let archival = pdfium.load_pdf_from_file(&out, None).unwrap();
            for index in 0..3 {
                let original = original.pages().get(index).unwrap();
                let archival = archival.pages().get(index).unwrap();
                assert_eq!(
                    original.text().unwrap().all(),
                    archival.text().unwrap().all()
                );
            }
            Ok(())
        })
        .unwrap();
    } else {
        assert!(convert::pdf_to_pdfa(&a, &out)
            .unwrap_err()
            .contains("Ghostscript"));
        assert!(!out.exists());
    }

    // compare
    let rep = dir.join("report.txt");
    let c = pdf_ops::compare_pdfs(&a, &b, Some(&rep)).unwrap();
    assert!(c.contains("Perbandingan"), "{c}");
    assert!(rep.exists());

    // protect + unlock
    let locked = dir.join("locked.pdf");
    pdf_ops::protect_pdf(&a, &locked, "rahasia123", "owner456").unwrap();
    let mut d = Document::load(&locked).unwrap();
    assert!(d.is_encrypted());
    let inline = dir.join("locked-inline.pdf");
    let dictionary = d.get_encrypted().unwrap().clone();
    d.trailer.set("Encrypt", dictionary);
    d.save(&inline).unwrap();
    let inline_unlocked = dir.join("unlocked-inline.pdf");
    assert!(pdf_ops::unlock_pdf(&inline, &inline_unlocked, "salah").is_err());
    assert!(!inline_unlocked.exists());
    pdf_ops::unlock_pdf(&inline, &inline_unlocked, "rahasia123").unwrap();
    let opened = Document::load(&inline_unlocked).unwrap();
    assert!(!opened.is_encrypted());
    assert_eq!(
        opened.extract_text(&[1]).unwrap(),
        Document::load(&a).unwrap().extract_text(&[1]).unwrap()
    );
    let unlocked = dir.join("unlocked.pdf");
    assert!(pdf_ops::unlock_pdf(&locked, &unlocked, "salah").is_err());
    pdf_ops::unlock_pdf(&locked, &unlocked, "rahasia123").unwrap();
    let d = Document::load(&unlocked).unwrap();
    assert!(!d.is_encrypted());
    assert_eq!(d.get_pages().len(), 3);

    // create forms
    let form = dir.join("form.pdf");
    create::create_form_pdf(
        &form,
        "Formulir Pendaftaran",
        &["Nama".into(), "NIM".into(), "Jurusan".into()],
    )
    .unwrap();
    assert_eq!(page_count(&form), 1);

    println!("SEMUA TES OPERASI INTI LULUS");
}

#[test]
fn test_images_render_redact_sign() {
    let dir = tmpdir("img");
    // buat 2 gambar uji
    let mut img1 = RgbImage::new(640, 480);
    for (x, y, p) in img1.enumerate_pixels_mut() {
        *p = Rgb([(x % 256) as u8, (y % 256) as u8, 120]);
    }
    let p1 = dir.join("foto1.png");
    img1.save(&p1).unwrap();
    let p2 = dir.join("foto2.jpg");
    img1.save(&p2).unwrap();

    // jpg to pdf
    let jpdf = dir.join("gambar.pdf");
    create::images_to_pdf(&[p1.clone(), p2.clone()], &jpdf, false, 0.0, false).unwrap();
    assert_eq!(page_count(&jpdf), 2);

    // scan to pdf
    let spdf = dir.join("scan.pdf");
    create::images_to_pdf(&[p1.clone(), p2.clone()], &spdf, true, 24.0, true).unwrap();
    assert_eq!(page_count(&spdf), 2);

    // pdfium should be available in project assets
    assert!(
        render::pdfium_path().is_some(),
        "pdfium.dll tidak ditemukan"
    );

    // pdf to jpg
    let jdir = dir.join("jpg_out");
    let msg = render::pdf_to_jpg(&spdf, &jdir, 72, 80, false).unwrap();
    assert!(msg.contains("2 halaman"), "{msg}");
    assert_eq!(std::fs::read_dir(&jdir).unwrap().count(), 2);

    // redact
    let red = dir.join("redacted.pdf");
    let outside = dir.join("outside.pdf");
    let error = render::redact_pdf(&spdf, &outside, 1, 5000.0, 50.0, 200.0, 80.0).unwrap_err();
    assert!(error.contains("tidak beririsan") && !outside.exists());
    render::redact_pdf(&spdf, &red, 1, 50.0, 50.0, 200.0, 80.0).unwrap();
    assert_eq!(page_count(&red), 2);
    // piksel di area redaksi harus hitam
    let imgs = render::render_pages(&red, 2.0).unwrap();
    let rgb = imgs[0].to_rgb8();
    let px = rgb.get_pixel(150, 150);
    assert_eq!(
        (px[0], px[1], px[2]),
        (0, 0, 0),
        "area redaksi tidak hitam: {px:?}"
    );

    // sign
    let sigpdf = dir.join("signed.pdf");
    let sig = dir.join("ttd.png");
    let mut simg = RgbImage::new(200, 80);
    for p in simg.pixels_mut() {
        *p = Rgb([10, 30, 200]);
    }
    simg.save(&sig).unwrap();
    pdf_ops::sign_pdf(&spdf, &sigpdf, &sig, None, "Ramdhan", 120.0).unwrap();
    assert_eq!(page_count(&sigpdf), 2);

    // ocr: bila Tesseract terpasang harus berhasil; bila tidak, harus error dengan panduan
    if render::find_tesseract().is_some() {
        let ocr_out = dir.join("ocr.pdf");
        let msg = render::ocr_pdf(&spdf, &ocr_out, "eng").unwrap();
        assert!(ocr_out.exists(), "{msg}");
        assert_eq!(page_count(&ocr_out), 2);
    } else {
        let e = render::ocr_pdf(&spdf, &dir.join("ocr.pdf"), "eng").unwrap_err();
        assert!(e.contains("Tesseract"), "pesan OCR: {e}");
    }
    println!("SEMUA TES GAMBAR/RENDER/REDAKSI/TTD LULUS");
}

#[test]
fn test_conversions() {
    let dir = tmpdir("conv");
    let a = sample_pdf(&dir, "doc.pdf", 2);

    // PDF -> Word/Excel/PowerPoint
    let docx = dir.join("hasil.docx");
    convert::pdf_to_docx(&a, &docx).unwrap();
    assert!(docx.exists());
    let xlsx = dir.join("hasil.xlsx");
    convert::pdf_to_xlsx(&a, &xlsx).unwrap();
    assert!(xlsx.exists());
    let pptx = dir.join("hasil.pptx");
    convert::pdf_to_pptx(&a, &pptx).unwrap();
    assert!(pptx.exists());
    // pastikan zip bisa dibuka
    for p in [&docx, &xlsx, &pptx] {
        let f = std::fs::File::open(p).unwrap();
        let z = zip::ZipArchive::new(f).unwrap();
        assert!(z.len() >= 3, "zip {p:?} terlalu sedikit entri");
    }

    // Office -> PDF (LibreOffice bila terpasang; fallback teks bila tidak)
    let lo = convert::find_soffice().is_some();
    let back = dir.join("word_kembali.pdf");
    let msg = convert::office_to_pdf(&docx, &back).unwrap();
    println!("DOCX->PDF: {msg}");
    assert!(back.exists(), "{msg}");
    assert!(page_count(&back) >= 1);
    if lo {
        assert!(
            msg.contains("LibreOffice"),
            "LibreOffice gagal mengonversi docx: {msg}"
        );
    }
    let back2 = dir.join("ppt_kembali.pdf");
    let msg = convert::office_to_pdf(&pptx, &back2).unwrap();
    println!("PPTX->PDF: {msg}");
    assert!(back2.exists(), "{msg}");
    assert!(page_count(&back2) >= 1);
    if lo {
        assert!(
            msg.contains("LibreOffice"),
            "LibreOffice gagal mengonversi pptx: {msg}"
        );
    }
    let back3 = dir.join("excel_kembali.pdf");
    let msg = convert::office_to_pdf(&xlsx, &back3).unwrap();
    println!("XLSX->PDF: {msg}");
    assert!(back3.exists(), "{msg}");
    assert!(page_count(&back3) >= 1);
    if lo {
        assert!(
            msg.contains("LibreOffice"),
            "LibreOffice gagal mengonversi xlsx: {msg}"
        );
    }

    // HTML -> PDF
    let html = dir.join("halo.html");
    std::fs::write(
        &html,
        "<html><body><h1>Halo PDF Studio</h1><p>Ini uji konversi HTML ke PDF.</p></body></html>",
    )
    .unwrap();
    let hpdf = dir.join("halo.pdf");
    let msg = convert::html_to_pdf(&html, &hpdf).unwrap();
    assert!(hpdf.exists(), "{msg}");
    assert!(page_count(&hpdf) >= 1, "{msg}");
    println!("HTML msg: {msg}");

    println!("SEMUA TES KONVERSI LULUS");
}

#[test]
fn test_multiple_word_and_html_files_combine_to_one_pdf() {
    use crate::tools::{run_job, JobSpec};

    let dir = tmpdir("combine_multi");
    // 8 file Word (.docx) valid dibuat dari PDF 1 halaman.
    let mut words = Vec::new();
    for i in 1..=8 {
        let pdf = sample_pdf(&dir, &format!("word_{i}.pdf"), 1);
        let docx = dir.join(format!("word_{i}.docx"));
        convert::pdf_to_docx(&pdf, &docx).unwrap();
        words.push(docx);
    }
    let word_out = dir.join("8_word_jadi_1.pdf");
    let msg = run_job(JobSpec::OfficeToPdf {
        inputs: words,
        out: word_out.clone(),
    })
    .unwrap();
    println!("8 DOCX -> 1 PDF: {msg}");
    assert!(msg.contains("8 file"), "{msg}");
    assert!(word_out.exists(), "{msg}");
    assert_eq!(
        page_count(&word_out),
        8,
        "8 dokumen Word harus menjadi 8 halaman dalam 1 PDF"
    );
    // Tidak boleh ada sisa folder kerja sementara dari penggabungan.
    let leftovers: Vec<_> = std::fs::read_dir(std::env::temp_dir())
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with(&format!("pdfstudio_combine_{}_", std::process::id()))
        })
        .collect();
    assert!(
        leftovers.is_empty(),
        "folder kerja sementara tertinggal: {leftovers:?}"
    );

    // Dua file HTML menjadi satu PDF.
    let h1 = dir.join("satu.html");
    let h2 = dir.join("dua.html");
    std::fs::write(&h1, "<html><body><h1>Satu</h1></body></html>").unwrap();
    std::fs::write(&h2, "<html><body><h1>Dua</h1></body></html>").unwrap();
    let html_out = dir.join("2_html_jadi_1.pdf");
    let msg = run_job(JobSpec::HtmlToPdf {
        inputs: vec![h1, h2],
        out: html_out.clone(),
    })
    .unwrap();
    println!("2 HTML -> 1 PDF: {msg}");
    assert!(msg.contains("2 file"), "{msg}");
    assert!(html_out.exists(), "{msg}");
    assert!(
        page_count(&html_out) >= 2,
        "dua HTML harus menjadi minimal 2 halaman"
    );
}

#[test]
fn test_translate_and_ocr_when_installed() {
    let dir = tmpdir("tools");

    // Translate PDF via Argos Translate (bila terpasang)
    if convert::find_argos().is_some() {
        let en = dir.join("english.pdf");
        create::text_to_pdf(
            &[
                "Hello world. This is an offline translation test. How are you today?".to_string(),
                "Good morning. The quick brown fox jumps over the lazy dog.".to_string(),
            ],
            &en,
        )
        .unwrap();
        let id_out = dir.join("terjemahan_id.pdf");
        let msg = convert::translate_pdf(&en, &id_out, "en", "id").unwrap();
        println!("TRANSLATE en->id: {msg}");
        let d = Document::load(&id_out).unwrap();
        assert_eq!(d.get_pages().len(), 2, "jumlah halaman harus dipertahankan");
        let t1 = d.extract_text(&[1]).unwrap_or_default();
        let t2 = d.extract_text(&[2]).unwrap_or_default();
        println!("  hal 1: {t1}");
        println!("  hal 2: {t2}");
        assert!(!t1.trim().is_empty() && !t2.trim().is_empty());
        assert_ne!(
            t1.trim(),
            "Hello world. This is an offline translation test. How are you today?"
        );
        let low = t1.to_lowercase();
        assert!(
            low.contains("dunia") || low.contains("halo") || low.contains("tes"),
            "hasil terjemahan aneh: {t1}"
        );

        let id_src = dir.join("indonesia.pdf");
        create::text_to_pdf(
            &["Selamat pagi, apa kabar? Saya sedang belajar membuat aplikasi PDF.".to_string()],
            &id_src,
        )
        .unwrap();
        let en_out = dir.join("translated_en.pdf");
        let msg = convert::translate_pdf(&id_src, &en_out, "id", "en").unwrap();
        println!("TRANSLATE id->en: {msg}");
        let d = Document::load(&en_out).unwrap();
        let t = d.extract_text(&[1]).unwrap_or_default();
        println!("  hal 1: {t}");
        assert!(!t.trim().is_empty());
        let low = t.to_lowercase();
        assert!(
            low.contains("morning") || low.contains("good"),
            "hasil terjemahan aneh: {t}"
        );

        // bahasa sama harus error
        assert!(convert::translate_pdf(&en, &dir.join("x.pdf"), "en", "en").is_err());
    } else {
        println!("SKIP translate: Argos Translate tidak terpasang");
    }

    // OCR PDF via Tesseract (bila terpasang)
    if render::find_tesseract().is_some() {
        let src = dir.join("teks_untuk_ocr.pdf");
        create::text_to_pdf(&["Halo OCR PDF Studio 2026".to_string()], &src).unwrap();
        let out = dir.join("ocr_hasil.pdf");
        let msg = render::ocr_pdf(&src, &out, "eng+ind").unwrap();
        println!("OCR: {msg}");
        assert!(out.exists());
        let d = Document::load(&out).unwrap();
        assert_eq!(d.get_pages().len(), 1);
        let size = std::fs::metadata(&out).unwrap().len();
        assert!(size > 5000, "PDF hasil OCR terlalu kecil: {size} byte");
    } else {
        println!("SKIP OCR: Tesseract tidak terpasang");
    }
}
