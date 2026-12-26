// Job contoh untuk membuktikan job runner & umpan balik (F4). BUKAN fitur pengguna: dipakai panel uji
// sementara di halaman placeholder dan opsi `--demo=` untuk screenshot. Semua operasi memakai backend
// asli lewat `JobSpec`/`run_job` (PDF dibuat dengan `create::text_to_pdf`, dirender dengan PDFium).
use crate::create;
use crate::jobs::JobRequest;
use crate::tools::{run_job, JobSpec};
use std::path::PathBuf;

pub const KEY_HEAVY: &str = "demo:heavy";
pub const KEY_QUICK: &str = "demo:quick";
pub const KEY_FAIL: &str = "demo:fail";
pub const KEY_PANIC: &str = "demo:panic";
pub const KEY_OVERWRITE: &str = "demo:overwrite";

pub fn demo_dir() -> PathBuf {
    std::env::temp_dir().join("pdfstudio_f4_demo")
}

/// Teks satu halaman contoh (cukup padat agar render PDFium tidak sepele).
fn page_text(n: usize) -> String {
    (0..44).map(|l| format!("Halaman {n} baris {l}: PDF Studio memproses dokumen secara lokal di perangkat ini.")).collect::<Vec<_>>().join("\n")
}

/// Buat PDF contoh `pages` halaman. Dipanggil dari thread pekerja untuk ukuran besar.
pub fn make_sample_pdf(path: &std::path::Path, pages: usize) -> Result<String, String> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("Gagal membuat folder contoh: {e}"))?;
    }
    let texts: Vec<String> = (1..=pages).map(page_text).collect();
    create::text_to_pdf(&texts, path)
}

/// Operasi BERAT: buat PDF `pages` halaman lalu render semuanya ke JPG (`dpi`) lewat backend asli.
pub fn heavy_request(pages: usize, dpi: u32) -> JobRequest {
    let dir = demo_dir().join("heavy_out");
    let out_dir = dir.clone();
    JobRequest::task(
        format!("Render {pages} halaman → JPG ({dpi} DPI)"),
        KEY_HEAVY,
        move || {
            let input = demo_dir().join(format!("heavy_{pages}.pdf"));
            make_sample_pdf(&input, pages)?;
            let _ = std::fs::remove_dir_all(&dir);
            run_job(JobSpec::PdfToJpg {
                input,
                dir,
                dpi,
                quality: 85,
                grayscale: false,
            })
        },
    )
    .with_output(out_dir)
}

/// Satu PDF kecil (dibuat sinkron: beberapa milidetik).
pub fn ensure_small_sample() -> Result<PathBuf, String> {
    let p = demo_dir().join("contoh_kecil.pdf");
    if !p.exists() {
        make_sample_pdf(&p, 2)?;
    }
    Ok(p)
}

/// Operasi CEPAT yang sukses: validasi PDF contoh (laporan multi-baris dari backend).
pub fn quick_request() -> Result<JobRequest, String> {
    let input = ensure_small_sample()?;
    Ok(
        JobRequest::from_spec("Validasi PDF contoh", JobSpec::Validate { input })
            .with_key(KEY_QUICK)
            .with_output(demo_dir()),
    )
}

/// Operasi yang GAGAL di backend: file sumber tidak ada → pesan error asli backend.
pub fn fail_request() -> JobRequest {
    let input = demo_dir().join("tidak_ada.pdf");
    let out = demo_dir().join("tidak_ada_kompres.pdf");
    JobRequest::from_spec(
        "Kompres PDF (file tidak ada)",
        JobSpec::Compress { input, out },
    )
    .with_key(KEY_FAIL)
}

/// Worker PANIC sengaja (uji ketahanan): aplikasi harus tetap berjalan.
pub fn panic_request() -> JobRequest {
    JobRequest::task("Uji panic worker", KEY_PANIC, || {
        panic!("panic sengaja untuk menguji ketahanan worker")
    })
}

/// Spec kompres yang keluarannya SUDAH ADA (memicu dialog konfirmasi timpa).
pub fn overwrite_spec() -> Result<JobSpec, String> {
    let input = ensure_small_sample()?;
    let out = demo_dir().join("contoh_kecil_kompres.pdf");
    if !out.exists() {
        std::fs::write(&out, b"%PDF-1.4 berkas contoh yang akan ditimpa")
            .map_err(|e| format!("Gagal menyiapkan file contoh: {e}"))?;
    }
    Ok(JobSpec::Compress { input, out })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_sample_and_quick_job_work_with_real_backend() {
        let p = ensure_small_sample().unwrap();
        assert!(p.exists());
        let msg = run_job(JobSpec::Validate { input: p }).unwrap();
        assert!(msg.contains("Jumlah halaman: 2"), "{msg}");
    }

    #[test]
    fn overwrite_spec_points_to_existing_output() {
        let s = overwrite_spec().unwrap();
        assert!(matches!(
            crate::overwrite::check(&s),
            crate::overwrite::OutputCheck::WouldOverwrite(_)
        ));
    }

    #[test]
    fn fail_request_error_is_the_backend_message() {
        let direct = run_job(JobSpec::Compress {
            input: demo_dir().join("tidak_ada.pdf"),
            out: demo_dir().join("tidak_ada_kompres.pdf"),
        })
        .unwrap_err();
        assert!(!direct.is_empty());
    }
}
